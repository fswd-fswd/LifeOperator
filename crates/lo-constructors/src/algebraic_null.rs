use std::collections::BTreeSet;

use lo_core::{ActPortId, CallerId, FiberId, LoError, PortId, UnitId, Value};
use lo_evolve::{
    discover_commitment_preserving_ports, discover_emergent_ports_from_space, GenesisDiagnosis,
};
use lo_ir::{ClosedLoopActionIr, CoordRef, OpGraph};
use lo_kernel::{Space, UnitOrigin};

/// Bridges continuous and `>2^53` `i128` commitment-nullspace ports (`ker(J_P)`) into first-class
/// `Unit` `ActPort`s (`ClosedLoopActionIr::AlgebraicNullspace`).
pub fn grow_algebraic_nullspace_unit(
    space: &mut Space,
    owner: CallerId,
    unit_name: &str,
    fiber: FiberId,
    explicit_target: Option<(&[CoordRef], &OpGraph)>,
) -> Result<(UnitId, Vec<(PortId, ActPortId)>), LoError> {
    let diag = if let Some((coords, observable_graph)) = explicit_target {
        discover_commitment_preserving_ports(
            space,
            fiber,
            coords,
            observable_graph,
            unit_name,
            1e-7,
            1e-6,
        )?
    } else {
        discover_emergent_ports_from_space(space, fiber, unit_name, 1e-6)?
    };

    let uid = space.mount_unit(
        owner,
        unit_name,
        UnitOrigin::MountedPackage { source_path: None },
        Vec::new(),
        BTreeSet::new(),
    )?;

    let mut pairs = Vec::new();
    if let GenesisDiagnosis::PortsBorn(pids) = diag {
        for pid in pids {
            let port_name = space.emergent_ports[&pid].name.clone();
            let aid = space.register_unit_act_port(
                uid,
                format!("{port_name}_act"),
                false,
                vec![Value::Float(1.0)],
                None,
                ClosedLoopActionIr::AlgebraicNullspace { port_id: pid },
                0.0,
            )?;
            pairs.push((pid, aid));
        }
    }
    Ok((uid, pairs))
}
