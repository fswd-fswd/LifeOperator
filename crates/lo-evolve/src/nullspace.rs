use std::collections::BTreeSet;

use lo_core::{FiberId, LoError, PortId, PromiseId};
use lo_ir::{CoordRef, DenseMat, OpGraph};
use lo_kernel::{EmergentPort, OperatorBody, Space};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum GenesisDiagnosis {
    /// One or more controllable/observable ports were condensed directly from `ker(J_P)`.
    PortsBorn(Vec<PortId>),
    /// Unresolved target variation exists, yet `||J_Y * P_null|| == 0`: topological expansion
    /// (longer temporal trace lag or new neighbor coupling) is mathematically required.
    RankDeficientNeedsTopology,
    /// Residual variation is uncorrelated with expanded local degrees of freedom:
    /// irreducible noise -> programmed apoptosis prevents structural cancer.
    IrreducibleNoiseApoptosis,
}

/// Attempts to recover a small integer lattice vector `v_int` proportional to unit vector `v`
/// (e.g. `[-0.894427, -0.447213, 0.0]` -> `[2, 1, 0]`) so integer domains support bit-exact
/// 64-bit emergent control steps even above IEEE-754 `2^53`.
pub fn try_rationalize_integer_direction(v: &[f64], jp: &DenseMat) -> Option<Vec<i64>> {
    let min_nonzero = v
        .iter()
        .copied()
        .map(|x| x.abs())
        .filter(|&x| x > 1e-4)
        .fold(f64::INFINITY, f64::min);
    if !min_nonzero.is_finite() {
        return None;
    }

    for mult in 1..=12 {
        let scale = (mult as f64) / min_nonzero;
        let mut cand_i64 = Vec::with_capacity(v.len());
        let mut all_close = true;
        for &x in v {
            let scaled = x * scale;
            let rounded = scaled.round();
            if (scaled - rounded).abs() > 1e-5 {
                all_close = false;
                break;
            }
            cand_i64.push(rounded as i64);
        }
        if all_close && cand_i64.iter().any(|&z| z != 0) {
            let cand_f64: Vec<f64> = cand_i64.iter().map(|&z| z as f64).collect();
            let resid = jp.matvec(&cand_f64);
            let err: f64 = resid.iter().map(|r| r * r).sum::<f64>().sqrt();
            if err <= 1e-8 {
                return Some(cand_i64);
            }
        }
    }
    None
}

#[allow(clippy::too_many_arguments)]
fn project_and_register_ports(
    space: &mut Space,
    coords: &[CoordRef],
    x: &[f64],
    jp: &DenseMat,
    jy: &DenseMat,
    active_promises: &[PromiseId],
    port_name_prefix: &str,
    birth_singular_threshold: f64,
    observed_target_variance: f64,
) -> GenesisDiagnosis {
    let p_null = if jp.rows == 0 {
        DenseMat::identity(coords.len())
    } else {
        jp.nullspace_projector(1e-8)
    };

    // Route batch nullspace projection through `lo_cuda::AccelBackend` when dimension >= 16,
    // keeping CPU and CUDA paths strictly aligned.
    let projected = if coords.len() >= 16 && jy.rows > 0 {
        let backend = lo_cuda::AccelBackend::detect();
        let flat = lo_cuda::batch_nullspace_project(
            backend,
            &jy.data,
            &p_null.data,
            1,
            jy.rows,
            coords.len(),
        );
        DenseMat::from_rows(jy.rows, coords.len(), flat)
    } else {
        jy.matmul(&p_null)
    };

    space.meter.adaptation_ops += (coords.len() * coords.len() * 6) as u64;

    if projected.frobenius_norm() <= birth_singular_threshold {
        return if observed_target_variance > birth_singular_threshold {
            GenesisDiagnosis::RankDeficientNeedsTopology
        } else {
            GenesisDiagnosis::IrreducibleNoiseApoptosis
        };
    }

    let svd = projected.svd(birth_singular_threshold);
    let mut born_ports = Vec::new();

    for (idx, (_u, sigma, col_idx)) in svd.active_modes.iter().enumerate() {
        let raw_dir = svd.v.col(*col_idx);
        let mut clean_dir = p_null.matvec(&raw_dir);
        let norm: f64 = clean_dir.iter().map(|z| z * z).sum::<f64>().sqrt();
        if norm <= 1e-9 {
            continue;
        }
        for z in &mut clean_dir {
            *z /= norm;
        }

        let int_step = try_rationalize_integer_direction(&clean_dir, jp);
        let port = EmergentPort {
            id: PortId(0),
            name: format!("{port_name_prefix}_{idx}"),
            coords: coords.to_vec(),
            unit_direction: clean_dir,
            integer_lattice_step: int_step,
            reference_point: x.to_vec(),
            singular_gain: *sigma,
            promises_preserved: active_promises.to_vec(),
        };
        let pid = space.register_emergent_port(port);
        born_ports.push(pid);
    }

    if born_ports.is_empty() {
        if observed_target_variance > birth_singular_threshold {
            GenesisDiagnosis::RankDeficientNeedsTopology
        } else {
            GenesisDiagnosis::IrreducibleNoiseApoptosis
        }
    } else {
        GenesisDiagnosis::PortsBorn(born_ports)
    }
}

/// Discovers and registers new `EmergentPort`s inside `space` by projecting consequence
/// Jacobian `J_Y` onto the combined commitment nullspace `ker(J_P)` (`J_P v = 0, J_Y v != 0`).
///
/// Evaluates `consequence_graph` inside `fiber`'s live capability-attenuated environment so
/// non-steered context parameters (e.g., calibration gains or flags) take their true live values.
pub fn discover_commitment_preserving_ports(
    space: &mut Space,
    fiber: FiberId,
    coords: &[CoordRef],
    consequence_graph: &OpGraph,
    port_name_prefix: &str,
    birth_singular_threshold: f64,
    observed_target_variance: f64,
) -> Result<GenesisDiagnosis, LoError> {
    let x = space.extract_coord_vector(fiber, coords)?;
    let (per_p, _, jp) = space.evaluate_promises_and_jacobian(fiber, coords, &x)?;
    let active_promises: Vec<PromiseId> = per_p.into_iter().map(|(pid, _)| pid).collect();
    let (_, jy) = space.evaluate_graph_jacobian(fiber, consequence_graph, coords, &x)?;

    Ok(project_and_register_ports(
        space,
        coords,
        &x,
        &jp,
        &jy,
        &active_promises,
        port_name_prefix,
        birth_singular_threshold,
        observed_target_variance,
    ))
}

/// Autonomous `Space` Coupling Scan: discovers emergent commitment-preserving ports directly
/// from the promises and downstream operators already mounted inside `space`, WITHOUT requiring
/// any human caller to hand-specify coordinate lists or a bespoke `consequence_graph`.
///
/// Specifically:
/// 1. Collects all non-sealed state coordinates constrained by pinned `Promise`s (so movements
///    operate over the shared constrained substrate rather than trivially mutating unconstrained
///    ambient parameters or output sinks);
/// 2. Stacks the live Jacobians `J_op(x)` of all registered `OperatorBody::Graph` operators in
///    `space` as the emergent downstream consequence map `J_Y`;
/// 3. Condenses and registers every orthogonal freedom satisfying `J_P v = 0` and `||J_Y v|| > tol`.
pub fn discover_emergent_ports_from_space(
    space: &mut Space,
    fiber: FiberId,
    port_name_prefix: &str,
    birth_singular_threshold: f64,
) -> Result<GenesisDiagnosis, LoError> {
    let f = space
        .fibers
        .get(&fiber)
        .ok_or_else(|| LoError::NotFound(format!("{fiber}")))?;

    let mut coord_set = BTreeSet::new();
    for p in space.promises.values().filter(|p| p.pinned) {
        for c in p.residual_graph.referenced_coords() {
            let is_sealed = space.cells.get(&c.cell).map(|s| s.sealed).unwrap_or(true);
            if !is_sealed && f.charter.facet.can_observe_cell(c.cell) {
                coord_set.insert(c);
            }
        }
    }

    if coord_set.is_empty() {
        return Ok(GenesisDiagnosis::IrreducibleNoiseApoptosis);
    }
    let coords: Vec<CoordRef> = coord_set.into_iter().collect();
    let x = space.extract_coord_vector(fiber, &coords)?;
    let (per_p, _, jp) = space.evaluate_promises_and_jacobian(fiber, &coords, &x)?;
    let active_promises: Vec<PromiseId> = per_p.into_iter().map(|(pid, _)| pid).collect();

    let graphs: Vec<OpGraph> = space
        .operators
        .values()
        .filter_map(|op| match &op.body {
            OperatorBody::Graph(g) => Some(g.clone()),
            OperatorBody::Guarded(_) => None,
        })
        .collect();

    let mut stacked_rows = Vec::new();
    let mut total_rows = 0usize;
    for g in &graphs {
        let (_, jac) = space.evaluate_graph_jacobian(fiber, g, &coords, &x)?;
        total_rows += jac.rows;
        stacked_rows.extend_from_slice(&jac.data);
    }
    let jy = DenseMat::from_rows(total_rows, coords.len(), stacked_rows);

    Ok(project_and_register_ports(
        space,
        &coords,
        &x,
        &jp,
        &jy,
        &active_promises,
        port_name_prefix,
        birth_singular_threshold,
        1.0,
    ))
}
