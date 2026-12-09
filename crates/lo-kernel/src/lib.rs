pub mod construct;
pub mod device;
pub mod governance;
pub mod resident;
pub mod scheduler;
pub mod snapshot;
pub mod space;
pub mod unit;

pub use construct::{
    ConstructCap, JunctionView, ProbeObservation, PublicActPortSummary, PublicObservePortSummary,
};
pub use device::{BoundaryDevice, ExactRegisterDevice};
pub use governance::{
    ActionDecision, CandidateDrive, GovernanceGate, HesitationReason, HesitationReport,
};
pub use scheduler::{
    ContactCoupling, DownwardFeedbackSample, Junction, JunctionEncounter, ScheduledMessage,
};
pub use snapshot::{RecordedStep, ReplayTape, SpaceSnapshot};
pub use space::{
    CellSpec, EmergentPort, FiberState, Maturity, OperatorBody, OperatorEntry, PromiseEntry, Space,
    SteerOutcome, TraceEvent,
};
pub use unit::{
    ActPort, ActReceipt, DependencyLink, ObservePort, ResponsivenessPromise, Unit, UnitOrigin,
};

#[cfg(test)]
mod tests {
    use super::*;
    use lo_core::{CallerId, Charter, Rights, Value};
    use lo_ir::{OpGraph, RuleStmt, SignalTrigger};
    use std::collections::BTreeSet;

    #[test]
    fn fiber_isolation_and_sealed_secret_protection() {
        let root_caller = CallerId(1);
        let guest_caller = CallerId(2);
        let mut space = Space::new("test_space", Charter::root(root_caller));

        let public_cell = space.register_cell("public_signal", false, 8).unwrap();
        let secret_cell = space.register_cell("api_private_key", true, 4).unwrap();

        let fiber_1 = space.open_fiber(root_caller, Charter::root(root_caller));
        let fiber_2 = space.open_fiber(root_caller, Charter::root(root_caller));

        space
            .inject(root_caller, fiber_1, public_cell, Value::ExactInt(42), 1.0)
            .unwrap();
        space
            .inject(
                root_caller,
                fiber_1,
                secret_cell,
                Value::Text("TOP_SECRET".into()),
                1.0,
            )
            .unwrap();

        assert_eq!(
            space.read_cell(root_caller, fiber_2, public_cell).unwrap(),
            Value::Unbound
        );

        space
            .handoff_fiber(
                fiber_1,
                root_caller,
                guest_caller,
                Rights::OBSERVE | Rights::SPAWN_SHADOW,
            )
            .unwrap();
        assert_eq!(
            space.read_cell(guest_caller, fiber_1, public_cell).unwrap(),
            Value::ExactInt(42)
        );
        assert!(space.read_cell(guest_caller, fiber_1, secret_cell).is_err());

        let shadow = space.fork_shadow(guest_caller, fiber_1).unwrap();
        assert!(!shadow.cells.contains_key(&secret_cell));
    }

    #[test]
    fn governance_synonym_immunity_and_scale_invariance() {
        let mut gate = GovernanceGate::new(0.15, 0.55);

        let mut synonyms = Vec::new();
        for i in 0..5 {
            synonyms.push(CandidateDrive {
                action_index: i,
                consequence_id: 10,
                drive: 0.80,
                payload: Value::ExactInt(10),
                requires_explicit_consent: false,
                context_signature: "ctx".into(),
            });
        }
        synonyms.push(CandidateDrive {
            action_index: 5,
            consequence_id: 20,
            drive: 0.10,
            payload: Value::ExactInt(20),
            requires_explicit_consent: false,
            context_signature: "ctx".into(),
        });
        let (_, cid1, clash1) = gate
            .arbitrate("dev", &synonyms)
            .expect("must commit cleanly");
        assert_eq!(cid1, 10);

        let scaled: Vec<CandidateDrive> = synonyms
            .iter()
            .map(|c| {
                let mut x = c.clone();
                x.drive *= 50.0;
                x
            })
            .collect();
        let (_, cid2, clash2) = gate
            .arbitrate("dev", &scaled)
            .expect("must remain scale-invariant");
        assert_eq!(cid2, 10);
        assert!((clash1 - clash2).abs() < 1e-12);
    }

    #[test]
    fn general_rules_physical_trace_expiry_and_midflight_cold_snapshot_restore() {
        let owner_a = CallerId(10);
        let owner_b = CallerId(20);
        let j_caller = CallerId(30);

        let mut space = Space::new("v03_kernel_test", Charter::root(CallerId(1)));
        space
            .grant_caller_charter(
                CallerId(1),
                j_caller,
                Rights::OBSERVE | Rights::CONSTRUCT | Rights::INJECT,
                &[],
            )
            .unwrap();

        let a_probe = space.register_cell("a_probe_out", false, 8).unwrap();
        let b_in = space.register_cell("b_probe_in", false, 8).unwrap();
        let b_private_phase = space.register_cell("b_private_phase", false, 8).unwrap();
        let b_status = space.register_cell("b_status", false, 8).unwrap();
        let b_echo = space.register_cell("b_echo_out", false, 8).unwrap();

        let unit_a = space
            .mount_unit(
                owner_a,
                "UnitA",
                UnitOrigin::MountedPackage { source_path: None },
                vec![a_probe],
                BTreeSet::new(),
            )
            .unwrap();
        let mut priv_b = BTreeSet::new();
        priv_b.insert(b_private_phase);
        let unit_b = space
            .mount_unit(
                owner_b,
                "UnitB",
                UnitOrigin::MountedPackage { source_path: None },
                vec![b_in, b_private_phase, b_status, b_echo],
                priv_b,
            )
            .unwrap();

        // Register general `on_signal b_probe_in` rule on UnitB (zero hardcoded demo enums!)
        space
            .register_unit_signal_trigger(
                unit_b,
                SignalTrigger {
                    name: "on_probe".into(),
                    watch_cell: b_in,
                    ignore_values: vec![Value::Text("NONE".into())],
                    program: vec![RuleStmt::If {
                        cond: OpGraph::cell_eq_val(b_private_phase, Value::ExactInt(1)),
                        then_branch: vec![RuleStmt::EmitDelayed {
                            target: b_echo,
                            expr: OpGraph::const_val(Value::Text("ECHO_HI".into())),
                            delay_ms: 4.0,
                        }],
                        else_branch: vec![RuleStmt::EmitDelayed {
                            target: b_echo,
                            expr: OpGraph::const_val(Value::Text("ECHO_LO".into())),
                            delay_ms: 4.0,
                        }],
                    }],
                },
            )
            .unwrap();

        // Test 1: Mid-flight Chandy-Lamport snapshot & cold restore while a delayed message is in flight!
        let fiber = space.open_fiber(CallerId(1), Charter::root(CallerId(1)));
        space
            .inject(CallerId(1), fiber, b_private_phase, Value::ExactInt(1), 0.0)
            .unwrap();
        space
            .schedule_delayed_signal(
                fiber,
                unit_a,
                b_in,
                Value::Text("PULSE".into()),
                10.0,
                None,
                None,
            )
            .unwrap();
        // Advance only halfway (t = 5.0 ms): message is still mid-flight in Q_uv!
        space.advance_until(fiber, 5.0).unwrap();
        assert_eq!(space.fibers[&fiber].pending_messages.len(), 1);

        let json_snap = space.save_snapshot_json().unwrap();
        drop(space); // Destroy live Space completely!

        let mut cold_restored = Space::load_snapshot_json(&json_snap).unwrap();
        assert_eq!(cold_restored.fibers[&fiber].pending_messages.len(), 1);
        // Finish advancing across t = 10.0ms (triggers on_signal) + 4.0ms echo emission = 14.0ms!
        cold_restored.drain_pending_messages(fiber).unwrap();
        assert_eq!(
            cold_restored.read_cell(CallerId(1), fiber, b_echo).unwrap(),
            Value::Text("ECHO_HI".into())
        );

        // Test 2: Physical trace expiry when wire delay (32ms) + echo delay (4ms) = 36ms > W = 20ms
        let ping_act = cold_restored
            .register_unit_act_port(
                unit_a,
                "ping",
                true,
                vec![Value::Text("PULSE".into())],
                None,
                lo_ir::ClosedLoopActionIr::RuleProgram {
                    stmts: vec![RuleStmt::SetCell {
                        target: a_probe,
                        expr: OpGraph::arg_val(),
                    }],
                },
                0.0,
            )
            .unwrap();
        let j_exp = cold_restored
            .register_junction(
                "J_exp",
                j_caller,
                vec![unit_a, unit_b],
                vec![a_probe, b_in, b_status, b_echo],
                vec![b_status],
                vec![a_probe],
                vec![b_echo],
                vec![ContactCoupling {
                    trigger_cell: a_probe,
                    trigger_match: Some(Value::Text("PULSE".into())),
                    forward_to_cell: Some(b_in),
                    responder_act: None,
                }],
                vec![],
                vec![ping_act],
                20.0,
                32.0,
            )
            .unwrap();
        let mut cap = cold_restored
            .open_construct_cap(j_caller, fiber, j_exp)
            .unwrap();
        let obs = cap
            .issue_probe(ping_act, Value::Text("PULSE".into()))
            .unwrap();
        assert!(obs.surviving_stimuli.is_empty());
    }
}
