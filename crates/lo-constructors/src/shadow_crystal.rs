use lo_core::{ActPortId, LoError, OpId, UnitId, Value};
use lo_ir::ClosedLoopActionIr;
use lo_kernel::Space;

/// Wraps a `ShadowSpace`-crystallized fast operator (`OpId`) into a first-class `Unit` `ActPort`
/// (`ClosedLoopActionIr::GuardedFastPath`) surviving `TutorSession::detach`.
pub fn publish_crystallized_fast_act(
    space: &mut Space,
    unit_id: UnitId,
    act_name: &str,
    op_id: OpId,
    device_name: Option<String>,
) -> Result<ActPortId, LoError> {
    space.register_unit_act_port(
        unit_id,
        act_name,
        false,
        vec![Value::Unbound],
        None,
        ClosedLoopActionIr::GuardedFastPath { op_id, device_name },
        0.0,
    )
}
