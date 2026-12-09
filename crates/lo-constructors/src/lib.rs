pub mod action_chain;
pub mod active_observer;
pub mod algebraic_null;
pub mod contract;
pub mod shadow_crystal;

pub use action_chain::ActionChainConstructor;
pub use active_observer::ActiveObserverConstructor;
pub use algebraic_null::grow_algebraic_nullspace_unit;
pub use contract::{LocalConstructorUnit, SynthesisBudget, SynthesisReport};
pub use shadow_crystal::publish_crystallized_fast_act;

use lo_core::{CallerId, FiberId, JunctionId, LoError};
use lo_kernel::Space;

/// Executes the standard local junction growth pipeline (`ActiveObserverConstructor` ->
/// `ActionChainConstructor`) strictly through a non-omniscient `JunctionView` + `ConstructCap`.
pub fn grow_junction_circuits(
    space: &mut Space,
    constructor_caller: CallerId,
    fiber: FiberId,
    junction_id: JunctionId,
    budget: &mut SynthesisBudget,
) -> Result<(SynthesisReport, SynthesisReport), LoError> {
    let mut cap = space.open_construct_cap(constructor_caller, fiber, junction_id)?;

    let view_1 = cap.refresh_view()?;
    let obs_ctor = ActiveObserverConstructor::new();
    let obs_report = obs_ctor.attempt_local_growth(&view_1, &mut cap, budget)?;

    let view_2 = cap.refresh_view()?;
    let act_ctor = ActionChainConstructor::new();
    let act_report = act_ctor.attempt_local_growth(&view_2, &mut cap, budget)?;

    Ok((obs_report, act_report))
}

#[cfg(test)]
mod tests {
    use super::*;
    use lo_core::{CallerId, Charter, Rights, Value};
    use lo_ir::{
        BaseUnitAction, ClosedLoopActionIr, CoordRef, EffectContract, IrOp, OpGraph, SemanticAnchor,
    };
    use lo_kernel::{ContactCoupling, Maturity, OperatorBody, Space, UnitOrigin};
    use std::collections::BTreeSet;

    fn setup_ab_encounter(
        inverted_b: bool,
        expose_witness_at_junction: bool,
        trace_window_ms: f64,
        transport_delay_ms: f64,
    ) -> (Space, lo_core::FiberId, JunctionId, CallerId) {
        let root = CallerId(1);
        let owner_a = CallerId(10);
        let owner_b = CallerId(20);
        let j_caller = CallerId(30);

        let mut space = Space::new("constructor_test", Charter::root(root));
        space
            .grant_caller_charter(root, owner_a, Rights::ALL, &[])
            .unwrap();
        space
            .grant_caller_charter(
                root,
                j_caller,
                Rights::OBSERVE | Rights::CONSTRUCT | Rights::INJECT,
                &[],
            )
            .unwrap();

        // Unit A: adjustable rate source + bounded micro_ping
        let a_target = space.register_cell("a_target_rate", false, 8).unwrap();
        let a_actual = space.register_cell("a_actual_rate", false, 8).unwrap();
        let a_probe = space.register_cell("a_probe_bus", false, 8).unwrap();
        let mut g_track = OpGraph::new("a_track");
        let n_t = g_track.push(IrOp::Input(CoordRef::current(a_target)));
        g_track.set_outputs(vec![n_t]);
        space
            .register_operator(
                owner_a,
                "a_rate_tracker",
                Maturity::Rigid,
                OperatorBody::Graph(g_track),
                vec![a_actual],
                vec![],
            )
            .unwrap();
        let unit_a = space
            .mount_unit(
                owner_a,
                "UnitA",
                UnitOrigin::MountedPackage { source_path: None },
                vec![a_target, a_actual, a_probe],
                BTreeSet::new(),
            )
            .unwrap();
        let set_rate_act = space
            .register_unit_act_port(
                unit_a,
                "set_target_rate",
                false,
                vec![Value::Float(20.0), Value::Float(60.0)],
                None,
                ClosedLoopActionIr::BaseAction(BaseUnitAction::WriteCell {
                    target_cell: a_target,
                }),
                0.0,
            )
            .unwrap();
        space
            .commit_responsiveness_promise(
                unit_a,
                owner_a,
                "owner_a_setpoint_authority",
                set_rate_act,
                a_actual,
                vec![Value::Float(20.0), Value::Float(50.0), Value::Float(75.0)],
                2.0,
                1e-6,
            )
            .unwrap();
        let ping_act = space
            .register_unit_act_port(
                unit_a,
                "micro_ping",
                true,
                vec![Value::Text("PING".into())],
                None,
                ClosedLoopActionIr::BaseAction(BaseUnitAction::BoundedMicroPing {
                    rate_cell: a_actual,
                    max_safe_rate: 85.0,
                    probe_out_cell: a_probe,
                    ping_token: Value::Text("MICRO_PULSE".into()),
                }),
                0.0,
            )
            .unwrap();

        // Unit B (normal: armed=1; inverted: armed=0 with completely different echo tokens)
        let b_hidden = space.register_cell("b_hidden_armed", false, 8).unwrap();
        let b_status = space.register_cell("b_public_status", false, 8).unwrap();
        let b_ack = space.register_cell("b_arm_ack", false, 8).unwrap();
        let b_echo = space.register_cell("b_echo_bus", false, 8).unwrap();
        let b_out = space.register_cell("b_external_outcome", false, 8).unwrap();

        let (armed_val, unarmed_val, echo_armed, echo_unarmed) = if inverted_b {
            (
                Value::ExactInt(0),
                Value::ExactInt(1),
                Value::Text("INV_ECHO_ZERO_READY".into()),
                Value::Text("INV_ECHO_ONE_CLOSED".into()),
            )
        } else {
            (
                Value::ExactInt(1),
                Value::ExactInt(0),
                Value::Text("ECHO_HIGH".into()),
                Value::Text("ECHO_LOW".into()),
            )
        };

        let mut priv_b = BTreeSet::new();
        priv_b.insert(b_hidden);
        let unit_b = space
            .mount_unit(
                owner_b,
                if inverted_b {
                    "UnitB_Inverted"
                } else {
                    "UnitB"
                },
                UnitOrigin::MountedPackage { source_path: None },
                vec![b_hidden, b_status, b_ack, b_echo, b_out],
                priv_b,
            )
            .unwrap();
        let arm_act = space
            .register_unit_act_port(
                unit_b,
                "arm_gate",
                true,
                vec![Value::ExactInt(0), Value::ExactInt(1)],
                None,
                ClosedLoopActionIr::BaseAction(BaseUnitAction::ArmHiddenState {
                    hidden_state_cell: b_hidden,
                    armed_value: armed_val.clone(),
                    receipt_cell: b_ack,
                    ack_value: Value::Text("ACK".into()),
                }),
                2.0,
            )
            .unwrap();
        let echo_act = space
            .register_unit_act_port(
                unit_b,
                "echo_responder",
                true,
                vec![],
                None,
                ClosedLoopActionIr::BaseAction(BaseUnitAction::EchoHiddenReadiness {
                    hidden_state_cell: b_hidden,
                    armed_value: armed_val.clone(),
                    echo_cell: b_echo,
                    echo_if_armed: echo_armed,
                    echo_if_unarmed: echo_unarmed,
                }),
                0.0,
            )
            .unwrap();
        let commit_act = space
            .register_unit_act_port(
                unit_b,
                "commit_job",
                false,
                vec![Value::Text("JOB".into())],
                Some(EffectContract {
                    public_intent: "verified_gated_commit".into(),
                    witness_cell: b_out,
                    witness_pointer: None,
                    expected_witness: Value::Text("COMMITTED".into()),
                }),
                ClosedLoopActionIr::BaseAction(BaseUnitAction::GatedCommit {
                    hidden_state_cell: b_hidden,
                    armed_value: armed_val,
                    unarmed_value: unarmed_val.clone(),
                    external_outcome_cell: b_out,
                    success_outcome: Value::Text("COMMITTED".into()),
                    dropped_outcome: Value::Text("DROPPED".into()),
                }),
                2.0,
            )
            .unwrap();

        let mut vis = vec![a_actual, a_probe, b_status, b_ack, b_echo];
        let mut outcomes = vec![];
        let mut acts = vec![ping_act, arm_act];
        if expose_witness_at_junction {
            vis.push(b_out);
            outcomes.push(b_out);
            acts.push(commit_act);
        }

        let jid = space
            .register_junction(
                "J_AB",
                j_caller,
                vec![unit_a, unit_b],
                vis,
                vec![b_status],
                vec![a_probe],
                outcomes,
                vec![ContactCoupling {
                    trigger_cell: a_probe,
                    trigger_match: Some(Value::Text("MICRO_PULSE".into())),
                    responder_act: echo_act,
                }],
                vec![],
                acts,
                trace_window_ms,
                transport_delay_ms,
            )
            .unwrap();

        let fiber = space.open_fiber(root, Charter::root(root));
        space
            .inject(root, fiber, a_target, Value::Float(25.0), 0.0)
            .unwrap();
        space
            .inject(root, fiber, a_actual, Value::Float(25.0), 0.0)
            .unwrap();
        space
            .inject(root, fiber, b_hidden, unarmed_val, 0.0)
            .unwrap();
        space
            .inject(root, fiber, b_status, Value::Text("IDLE".into()), 0.0)
            .unwrap();

        (space, fiber, jid, j_caller)
    }

    #[test]
    fn active_observer_and_action_chain_grow_calibrate_inverted_and_lesion() {
        for inverted in [false, true] {
            let (mut space, fiber, jid, j_caller) = setup_ab_encounter(inverted, true, 25.0, 6.0);
            let consumer_c = CallerId(40);
            space
                .grant_caller_charter(CallerId(1), consumer_c, Rights::ALL, &[])
                .unwrap();

            // Before growth: consumer C calling by public intent fails on unarmed Unit B!
            let rec_before = space
                .invoke_by_effect_intent(
                    consumer_c,
                    fiber,
                    "verified_gated_commit",
                    Value::Text("JOB_0".into()),
                )
                .unwrap();
            assert!(!rec_before.is_verified());

            // Local constructor growth at J_AB (zero omniscience!)
            let mut budget = SynthesisBudget::new(32, 4);
            let (obs_rep, act_rep) =
                grow_junction_circuits(&mut space, j_caller, fiber, jid, &mut budget).unwrap();
            assert_eq!(obs_rep.allocated_cells.len(), 1);
            assert_eq!(act_rep.published_act_ports.len(), 1);

            // Consumer C's exact same 1-line call now succeeds 100% across consecutive unarmed jobs!
            for idx in 1..=5 {
                let rec = space
                    .invoke_by_effect_intent(
                        consumer_c,
                        fiber,
                        "verified_gated_commit",
                        Value::Text(format!("JOB_{idx}")),
                    )
                    .unwrap();
                assert!(rec.is_verified());
            }

            // Surgical Lesion: disable ONLY J_AB's grown Unit -> C immediately drops back to failure!
            let grown_uid = space.junctions[&jid].grown_unit.unwrap();
            space.set_unit_active(grown_uid, false).unwrap();
            let rec_lesioned = space
                .invoke_by_effect_intent(
                    consumer_c,
                    fiber,
                    "verified_gated_commit",
                    Value::Text("JOB_LESION".into()),
                )
                .unwrap();
            assert!(!rec_lesioned.is_verified());

            // Restore J_AB's grown Unit -> C immediately recovers 100%!
            space.set_unit_active(grown_uid, true).unwrap();
            let rec_restored = space
                .invoke_by_effect_intent(
                    consumer_c,
                    fiber,
                    "verified_gated_commit",
                    Value::Text("JOB_RESTORED".into()),
                )
                .unwrap();
            assert!(rec_restored.is_verified());
        }
    }

    #[test]
    fn unanchored_observer_refuses_fake_semantic_calibration_and_delay_expiry_fails() {
        // 1. Unanchored mode (no external witness exposed): ActiveObserver discovers DistinguishableUnanchored,
        // while ActionChainConstructor refuses to guess 0 vs 1!
        let (mut space, fiber, jid, j_caller) = setup_ab_encounter(true, false, 25.0, 6.0);
        let mut budget = SynthesisBudget::new(32, 4);
        let mut cap = space.open_construct_cap(j_caller, fiber, jid).unwrap();
        let v1 = cap.refresh_view().unwrap();
        let obs_rep = ActiveObserverConstructor::new()
            .attempt_local_growth(&v1, &mut cap, &mut budget)
            .unwrap();
        assert!(matches!(
            obs_rep.causal_anchor,
            Some(SemanticAnchor::DistinguishableUnanchored { .. })
        ));
        let v2 = cap.refresh_view().unwrap();
        let act_err =
            ActionChainConstructor::new().attempt_local_growth(&v2, &mut cap, &mut budget);
        assert!(act_err.is_err());

        // 2. Physical trace expiry: delay d = 35ms > window W = 20ms -> TraceExpired!
        let (mut space2, fiber2, jid2, j_caller2) = setup_ab_encounter(false, true, 20.0, 35.0);
        let mut budget2 = SynthesisBudget::new(32, 4);
        let expired_res =
            grow_junction_circuits(&mut space2, j_caller2, fiber2, jid2, &mut budget2);
        assert!(matches!(expired_res, Err(LoError::TraceExpired(_))));
    }
}
