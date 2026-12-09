pub mod construct;
pub mod device;
pub mod governance;
pub mod resident;
pub mod scheduler;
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

        // Zero cross-fiber leakage
        assert_eq!(
            space.read_cell(root_caller, fiber_2, public_cell).unwrap(),
            Value::Unbound
        );

        // Handoff fiber_1 to guest_caller: public history survives, sealed secret is blocked & stripped from shadows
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

        // 5 duplicate synonyms for consequence 10 vs weak consequence 20 -> 0% false paralysis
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

        // Scale all drives up by 50x -> identical normalized clash energy!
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

        // Genuine incompatible consequence tie -> traps into Hesitate
        let tie = vec![
            CandidateDrive {
                action_index: 0,
                consequence_id: 1,
                drive: 12.0,
                payload: Value::ExactInt(1),
                requires_explicit_consent: false,
                context_signature: "ctx".into(),
            },
            CandidateDrive {
                action_index: 1,
                consequence_id: 2,
                drive: 11.2,
                payload: Value::ExactInt(2),
                requires_explicit_consent: false,
                context_signature: "ctx".into(),
            },
        ];
        assert!(matches!(
            gate.arbitrate("dev", &tie),
            Err(HesitationReport {
                reason: HesitationReason::ConsequenceClash { .. },
                ..
            })
        ));
    }

    #[test]
    fn junction_locality_blocks_private_cells_and_enforces_physical_trace_expiry() {
        use lo_ir::{BaseUnitAction, ClosedLoopActionIr};
        use std::collections::BTreeSet;

        let owner_a = CallerId(10);
        let owner_b = CallerId(20);
        let j_caller = CallerId(30);

        let mut space = Space::new("locality_test", Charter::root(CallerId(1)));
        space
            .grant_caller_charter(
                CallerId(1),
                j_caller,
                Rights::OBSERVE | Rights::CONSTRUCT | Rights::INJECT,
                &[],
            )
            .unwrap();

        let a_rate = space.register_cell("a_rate", false, 8).unwrap();
        let a_probe = space.register_cell("a_probe_bus", false, 8).unwrap();
        let b_private_armed = space.register_cell("b_private_armed", false, 8).unwrap();
        let b_status = space.register_cell("b_status", false, 8).unwrap();
        let b_echo = space.register_cell("b_echo_bus", false, 8).unwrap();

        let unit_a = space
            .mount_unit(
                owner_a,
                "UnitA",
                UnitOrigin::MountedPackage { source_path: None },
                vec![a_rate, a_probe],
                BTreeSet::new(),
            )
            .unwrap();
        let mut priv_b = BTreeSet::new();
        priv_b.insert(b_private_armed);
        let unit_b = space
            .mount_unit(
                owner_b,
                "UnitB",
                UnitOrigin::MountedPackage { source_path: None },
                vec![b_private_armed, b_status, b_echo],
                priv_b,
            )
            .unwrap();

        // Attempting to expose UnitB's private cell at a contact junction MUST fail
        assert!(matches!(
            space.register_junction(
                "illegal_junction",
                j_caller,
                vec![unit_a, unit_b],
                vec![a_probe, b_private_armed],
                vec![b_status],
                vec![a_probe],
                vec![b_echo],
                vec![],
                vec![],
                vec![],
                20.0,
                5.0,
            ),
            Err(lo_core::LoError::SealedCellAccess { .. })
        ));

        let ping_act = space
            .register_unit_act_port(
                unit_a,
                "micro_ping",
                true,
                vec![Value::Text("PING".into())],
                None,
                ClosedLoopActionIr::BaseAction(BaseUnitAction::BoundedMicroPing {
                    rate_cell: a_rate,
                    max_safe_rate: 85.0,
                    probe_out_cell: a_probe,
                    ping_token: Value::Text("PULSE".into()),
                }),
                0.0,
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
                    hidden_state_cell: b_private_armed,
                    armed_value: Value::ExactInt(1),
                    echo_cell: b_echo,
                    echo_if_armed: Value::Text("HI".into()),
                    echo_if_unarmed: Value::Text("LO".into()),
                }),
                0.0,
            )
            .unwrap();

        // Register junction with transport delay d = 35.0 ms > retention window W = 20.0 ms
        let j_expired = space
            .register_junction(
                "J_expired",
                j_caller,
                vec![unit_a, unit_b],
                vec![a_rate, a_probe, b_status, b_echo],
                vec![b_status],
                vec![a_probe],
                vec![b_echo],
                vec![ContactCoupling {
                    trigger_cell: a_probe,
                    trigger_match: Some(Value::Text("PULSE".into())),
                    responder_act: echo_act,
                }],
                vec![],
                vec![ping_act],
                20.0,
                35.0,
            )
            .unwrap();

        let fiber = space.open_fiber(CallerId(1), Charter::root(CallerId(1)));
        space
            .inject(CallerId(1), fiber, a_rate, Value::Float(25.0), 0.0)
            .unwrap();
        let mut cap = space
            .open_construct_cap(j_caller, fiber, j_expired)
            .unwrap();
        let obs = cap
            .issue_probe(ping_act, Value::Text("PING".into()))
            .unwrap();

        // Because d (35ms) > W (20ms), the stimulus was physically evicted before the echo landed!
        assert!(obs.surviving_stimuli.is_empty());
        let view = cap.refresh_view().unwrap();
        assert_eq!(view.encounters.last().unwrap().retained_stimulus, None);
    }
}
