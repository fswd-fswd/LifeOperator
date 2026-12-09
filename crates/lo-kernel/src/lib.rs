pub mod device;
pub mod governance;
pub mod space;

pub use device::{BoundaryDevice, ExactRegisterDevice};
pub use governance::{
    ActionDecision, CandidateDrive, GovernanceGate, HesitationReason, HesitationReport,
};
pub use space::{
    CellSpec, EmergentPort, FiberState, Maturity, OperatorBody, OperatorEntry, PromiseEntry, Space,
    SteerOutcome, TraceEvent,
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
}
