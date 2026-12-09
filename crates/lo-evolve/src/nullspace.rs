use lo_core::{FiberId, LoError, PortId, PromiseId};
use lo_ir::{CoordRef, DenseMat, IrEnv, OpGraph};
use lo_kernel::{EmergentPort, Space};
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

struct DummyZeroEnv;
impl IrEnv for DummyZeroEnv {
    fn read_coord(&self, c: CoordRef) -> (lo_core::Value, lo_core::ProvenanceCone) {
        (
            lo_core::Value::Float(0.0),
            lo_core::ProvenanceCone::from_cell(c.cell, 0),
        )
    }
}

/// Attempts to recover a small integer lattice vector `v_int` proportional to unit vector `v`
/// (e.g. `[-0.894427, -0.447213, 0.0]` -> `[2, 1, 0]` or `[-2, -1, 0]`) so integer domains
/// support bit-exact 64-bit emergent control steps.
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

/// Discovers and registers new `EmergentPort`s inside `space` by projecting consequence
/// Jacobian `J_Y` onto the joint commitment nullspace `ker(J_P)` (`J_P v = 0, J_Y v != 0`).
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

    let p_null = if jp.rows == 0 {
        DenseMat::identity(coords.len())
    } else {
        jp.nullspace_projector(1e-8)
    };

    let (_, jy) = consequence_graph.eval_jacobian(coords, &x, &DummyZeroEnv);
    let projected = jy.matmul(&p_null);
    space.meter.adaptation_ops += (coords.len() * coords.len() * 6) as u64;

    if projected.frobenius_norm() <= birth_singular_threshold {
        if observed_target_variance > birth_singular_threshold {
            return Ok(GenesisDiagnosis::RankDeficientNeedsTopology);
        } else {
            return Ok(GenesisDiagnosis::IrreducibleNoiseApoptosis);
        }
    }

    let svd = projected.svd(birth_singular_threshold);
    let mut born_ports = Vec::new();

    for (idx, (_u, sigma, col_idx)) in svd.active_modes.iter().enumerate() {
        let raw_dir = svd.v.col(*col_idx);
        // Re-project through `p_null` and normalize to guarantee machine-precision `J_P * v = 0`
        let mut clean_dir = p_null.matvec(&raw_dir);
        let norm: f64 = clean_dir.iter().map(|z| z * z).sum::<f64>().sqrt();
        if norm <= 1e-9 {
            continue;
        }
        for z in &mut clean_dir {
            *z /= norm;
        }

        let int_step = try_rationalize_integer_direction(&clean_dir, &jp);
        let port = EmergentPort {
            id: PortId(0),
            name: format!("{port_name_prefix}_{idx}"),
            coords: coords.to_vec(),
            unit_direction: clean_dir,
            integer_lattice_step: int_step,
            reference_point: x.clone(),
            singular_gain: *sigma,
            promises_preserved: active_promises.clone(),
        };
        let pid = space.register_emergent_port(port);
        born_ports.push(pid);
    }

    if born_ports.is_empty() {
        if observed_target_variance > birth_singular_threshold {
            Ok(GenesisDiagnosis::RankDeficientNeedsTopology)
        } else {
            Ok(GenesisDiagnosis::IrreducibleNoiseApoptosis)
        }
    } else {
        Ok(GenesisDiagnosis::PortsBorn(born_ports))
    }
}
