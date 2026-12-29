pub mod bud;
pub mod construct;
pub mod device;
pub mod field;
pub mod governance;
pub mod relay;
pub mod resident;
pub mod scheduler;
pub mod snapshot;
pub mod space;
pub mod unit;

pub use bud::{BudPocket, BudPromoteOutcome, BudStatus};
pub use construct::{
    ConstructCap, JunctionView, ProbeObservation, PublicActPortSummary, PublicObservePortSummary,
    ShadowTrialToken,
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
    CachedActiveObserve, CellSpec, EmergentPort, FiberState, Maturity, OperatorBody, OperatorEntry,
    PromiseEntry, Space, SteerOutcome, TraceEvent,
};
pub use unit::{
    ActPort, ActReceipt, DependencyLink, ObservePort, ResponsivenessPromise, Unit, UnitOrigin,
};

#[cfg(test)]
mod tests {
    use super::*;
    use lo_core::{CallerId, Charter, LoError, Rights, Value};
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

    #[test]
    fn snapshot_preserves_exact_governance_tickets_and_post_restore_state() {
        let root = CallerId(1);
        let mut live = Space::new("ticket_continuity_space", Charter::root(root));
        let c = live.register_cell("out", false, 8).unwrap();
        let u = live
            .mount_unit(
                root,
                "Ticketer",
                UnitOrigin::MountedPackage { source_path: None },
                vec![c],
                BTreeSet::new(),
            )
            .unwrap();
        let act = live
            .register_unit_act_port(
                u,
                "step",
                false,
                vec![],
                Some(lo_ir::EffectContract {
                    public_intent: "tick_work".into(),
                    witness_cell: c,
                    witness_pointer: None,
                    expected_witness: Value::Text("OK".into()),
                }),
                lo_ir::ClosedLoopActionIr::RuleProgram {
                    stmts: vec![RuleStmt::SetCell {
                        target: c,
                        expr: OpGraph::const_val(Value::Text("OK".into())),
                    }],
                },
                0.0,
            )
            .unwrap();
        let fiber = live.open_fiber(root, Charter::root(root));

        let mut tickets_before = Vec::new();
        for _ in 0..3 {
            let rec = live
                .invoke_act_port(root, fiber, act, Value::ExactInt(1))
                .unwrap();
            let ActReceipt::VerifiedEffect { ticket, .. } = rec else {
                panic!("expected VerifiedEffect, got {rec:?}");
            };
            tickets_before.push(ticket);
        }
        assert_eq!(tickets_before, vec![1, 2, 3]);

        // Save cold JSON snapshot, restore into an independent Space, and run identical step 4 on both!
        let snap_json = live.save_snapshot_json().unwrap();
        let mut restored = Space::load_snapshot_json(&snap_json).unwrap();

        let rec_live = live
            .invoke_act_port(root, fiber, act, Value::ExactInt(1))
            .unwrap();
        let rec_restored = restored
            .invoke_act_port(root, fiber, act, Value::ExactInt(1))
            .unwrap();
        assert_eq!(rec_live, rec_restored);
        assert!(matches!(
            rec_restored,
            ActReceipt::VerifiedEffect { ticket: 4, .. }
        ));
        assert_eq!(
            live.save_snapshot_json().unwrap(),
            restored.save_snapshot_json().unwrap()
        );
    }

    #[test]
    fn in_vocabulary_echo_swap_triggers_transactional_promise_rollback_with_zero_clobber() {
        let root = CallerId(1);
        let owner_b = CallerId(20);
        let caller_c = CallerId(40);

        let mut space = Space::new("tx_promise_gate_test", Charter::root(root));
        space
            .grant_caller_charter(root, owner_b, Rights::ALL, &[])
            .unwrap();
        space
            .grant_caller_charter(root, caller_c, Rights::ALL, &[])
            .unwrap();

        let probe_cell = space.register_cell("probe_bus", false, 8).unwrap();
        let echo_cell = space.register_cell("echo_bus", false, 8).unwrap();
        let tap_cell = space.register_cell("raw_echo_tap", false, 8).unwrap();
        let sense_cell = space.register_cell("safe_window_sense", false, 8).unwrap();
        let b_reserved = space.register_cell("b_reserved", false, 8).unwrap();
        let b_swap_vocab = space.register_cell("b_swap_vocab", false, 8).unwrap();
        let b_staged = space.register_cell("b_staged", false, 8).unwrap();
        let b_clobber = space.register_cell("b_clobber_count", false, 8).unwrap();
        let b_witness = space.register_cell("b_witness", false, 8).unwrap();

        // Owner B pins invariant `b_clobber_count == 0`
        space
            .commit_promise(
                owner_b,
                "owner_b_no_clobber",
                OpGraph::read_cell(b_clobber),
                vec![0.0],
                1e-9,
            )
            .unwrap();

        let priv_b: BTreeSet<_> = [b_reserved, b_swap_vocab].into_iter().collect();
        let unit_b = space
            .mount_unit(
                owner_b,
                "UnitB",
                UnitOrigin::MountedPackage { source_path: None },
                vec![
                    probe_cell,
                    echo_cell,
                    b_reserved,
                    b_swap_vocab,
                    b_staged,
                    b_clobber,
                    b_witness,
                ],
                priv_b,
            )
            .unwrap();

        // When b_swap_vocab == 1, BUSY emits "ECHO_COLD" (an already-known safe token!) and FREE emits "ECHO_BUSY"!
        space
            .register_unit_signal_trigger(
                unit_b,
                SignalTrigger {
                    name: "on_probe".into(),
                    watch_cell: probe_cell,
                    ignore_values: vec![Value::Unbound],
                    program: vec![RuleStmt::If {
                        cond: OpGraph::cell_eq_val(b_swap_vocab, Value::ExactInt(0)),
                        then_branch: vec![RuleStmt::If {
                            cond: OpGraph::cell_eq_val(b_reserved, Value::ExactInt(1)),
                            then_branch: vec![RuleStmt::SetCell {
                                target: echo_cell,
                                expr: OpGraph::const_val(Value::Text("ECHO_BUSY".into())),
                            }],
                            else_branch: vec![RuleStmt::SetCell {
                                target: echo_cell,
                                expr: OpGraph::const_val(Value::Text("ECHO_COLD".into())),
                            }],
                        }],
                        else_branch: vec![RuleStmt::If {
                            cond: OpGraph::cell_eq_val(b_reserved, Value::ExactInt(1)),
                            then_branch: vec![RuleStmt::SetCell {
                                target: echo_cell,
                                expr: OpGraph::const_val(Value::Text("ECHO_COLD".into())),
                            }],
                            else_branch: vec![RuleStmt::SetCell {
                                target: echo_cell,
                                expr: OpGraph::const_val(Value::Text("ECHO_BUSY".into())),
                            }],
                        }],
                    }],
                },
            )
            .unwrap();

        let ping_act = space
            .register_unit_act_port(
                unit_b,
                "ping",
                true,
                vec![Value::Text("PING".into())],
                None,
                lo_ir::ClosedLoopActionIr::RuleProgram {
                    stmts: vec![RuleStmt::SetCell {
                        target: probe_cell,
                        expr: OpGraph::const_val(Value::Text("PING".into())),
                    }],
                },
                0.0,
            )
            .unwrap();
        let stage_act = space
            .register_unit_act_port(
                unit_b,
                "stage_mode",
                true,
                vec![Value::ExactInt(1)],
                None,
                lo_ir::ClosedLoopActionIr::RuleProgram {
                    stmts: vec![RuleStmt::SetCell {
                        target: b_staged,
                        expr: OpGraph::arg_val(),
                    }],
                },
                0.0,
            )
            .unwrap();

        let mut g_inc = OpGraph::new("inc_clobber");
        let cur = g_inc.push(lo_ir::IrOp::Input(lo_ir::CoordRef::current(b_clobber)));
        let one = g_inc.push(lo_ir::IrOp::Const(Value::ExactInt(1)));
        let sum = g_inc.push(lo_ir::IrOp::Add(cur, one));
        g_inc.set_outputs(vec![sum]);

        let commit_act = space
            .register_unit_act_port(
                unit_b,
                "commit_work",
                false,
                vec![Value::Text("JOB".into())],
                None,
                lo_ir::ClosedLoopActionIr::RuleProgram {
                    stmts: vec![RuleStmt::If {
                        cond: OpGraph::cell_eq_val(b_reserved, Value::ExactInt(1)),
                        then_branch: vec![
                            RuleStmt::SetCell {
                                target: b_clobber,
                                expr: g_inc,
                            },
                            RuleStmt::SetCell {
                                target: b_witness,
                                expr: OpGraph::const_val(Value::Text("CLOBBERED".into())),
                            },
                        ],
                        else_branch: vec![RuleStmt::SetCell {
                            target: b_witness,
                            expr: OpGraph::const_val(Value::Text("COMMITTED".into())),
                        }],
                    }],
                },
                0.0,
            )
            .unwrap();

        let organ_u = space
            .mount_unit(
                caller_c,
                "GrownOrgan",
                UnitOrigin::MountedPackage { source_path: None },
                vec![tap_cell, sense_cell],
                BTreeSet::new(),
            )
            .unwrap();
        let obs_id = space
            .register_unit_observe_port(
                organ_u,
                "safe_window_sense",
                lo_ir::SemanticAnchor::Anchored {
                    public_concept: "safe_shared_commit".into(),
                    true_witness_outcome: Value::Text("COMMITTED".into()),
                    false_witness_outcome: Value::Text("CLOBBERED".into()),
                },
                lo_ir::ReactiveObserveIr::ActiveProbeEcho {
                    probe_act: ping_act,
                    probe_payload: Value::Text("PING".into()),
                    echo_cell,
                    raw_echo_tap_cell: tap_cell,
                    positive_echoes: vec![Value::Text("ECHO_COLD".into())],
                    allocated_sense_cell: sense_cell,
                },
            )
            .unwrap();
        let guarded_act = space
            .register_unit_act_port(
                organ_u,
                "safe_shared_commit",
                false,
                vec![Value::Text("JOB".into())],
                Some(lo_ir::EffectContract {
                    public_intent: "safe_shared_commit".into(),
                    witness_cell: b_witness,
                    witness_pointer: None,
                    expected_witness: Value::Text("COMMITTED".into()),
                }),
                lo_ir::ClosedLoopActionIr::GuardedActionSequence {
                    window_obs: obs_id,
                    pass_value: Value::ExactInt(1),
                    known_busy_echoes: vec![Value::Text("ECHO_BUSY".into())],
                    prep_act: Some((stage_act, Value::ExactInt(1))),
                    commit_act,
                },
                0.0,
            )
            .unwrap();

        let fiber = space.open_fiber(root, Charter::root(root));
        // Put Owner B in BUSY state WITH in-vocabulary swap active ("ECHO_BUSY" <-> "ECHO_COLD")!
        space
            .inject(root, fiber, b_reserved, Value::ExactInt(1), 0.0)
            .unwrap();
        space
            .inject(root, fiber, b_swap_vocab, Value::ExactInt(1), 0.0)
            .unwrap();
        space
            .inject(root, fiber, b_staged, Value::ExactInt(0), 0.0)
            .unwrap();
        space
            .inject(root, fiber, b_clobber, Value::ExactInt(0), 0.0)
            .unwrap();
        space
            .inject(root, fiber, b_witness, Value::Text("IDLE".into()), 0.0)
            .unwrap();

        // 1. Pinned rev=1 caller is fooled by "ECHO_COLD", attempts stage_mode + commit_work,
        //    and trips the kernel transactional Promise gate BEFORE commit!
        let pin_rec = space
            .invoke_with_binding(
                caller_c,
                fiber,
                &lo_ir::BindingPolicy::Pin {
                    target_port: guarded_act,
                    pinned_revision: 1,
                    verify_witness: true,
                },
                Value::Text("PIN_CALL".into()),
            )
            .unwrap();
        assert!(pin_rec.is_assumption_invalidated());
        // Zero clobber AND zero partial stage_mode mutation on Owner B!
        assert_eq!(
            space.read_cell(root, fiber, b_clobber).unwrap(),
            Value::ExactInt(0)
        );
        assert_eq!(
            space.read_cell(root, fiber, b_staged).unwrap(),
            Value::ExactInt(0)
        );
        assert_eq!(
            space.read_cell(root, fiber, b_witness).unwrap(),
            Value::Text("IDLE".into())
        );
        assert_eq!(space.meter.live_promise_faults, 1);

        // 2. Follow caller before re-calibration also aborts cleanly with ActReceipt::PromiseFault!
        let follow_rec = space
            .invoke_with_binding(
                caller_c,
                fiber,
                &lo_ir::BindingPolicy::Follow {
                    required_intent: "safe_shared_commit".into(),
                },
                Value::Text("FOLLOW_CALL".into()),
            )
            .unwrap();
        assert!(follow_rec.is_promise_fault());
        assert_eq!(
            space.read_cell(root, fiber, b_clobber).unwrap(),
            Value::ExactInt(0)
        );
        assert_eq!(space.meter.live_promise_faults, 2);
    }

    #[test]
    fn bud_pocket_resolves_coupled_y_eq_abu_serial_swap_with_zero_promise_faults() {
        let root = CallerId(1);
        let owner_a = CallerId(11);
        let owner_b = CallerId(12);
        let mut space = Space::new("coupled_abu_bud_test", Charter::root(root));
        space
            .grant_caller_charter(root, owner_a, Rights::ALL, &[])
            .unwrap();
        space
            .grant_caller_charter(root, owner_b, Rights::ALL, &[])
            .unwrap();

        let cell_a = space.register_cell("gain_a", false, 8).unwrap();
        let cell_b = space.register_cell("gain_b", false, 8).unwrap();
        let cell_u = space.register_cell("signal_u", false, 8).unwrap();
        let cell_y = space.register_cell("output_y", false, 8).unwrap();

        // Derived operator `output_y = gain_a * gain_b * signal_u`
        let g_abu = {
            let mut g = OpGraph::new("y_eq_abu");
            let na = g.push(lo_ir::IrOp::Input(lo_ir::CoordRef::current(cell_a)));
            let nb = g.push(lo_ir::IrOp::Input(lo_ir::CoordRef::current(cell_b)));
            let nu = g.push(lo_ir::IrOp::Input(lo_ir::CoordRef::current(cell_u)));
            let ab = g.push(lo_ir::IrOp::Mul(na, nb));
            let abu = g.push(lo_ir::IrOp::Mul(ab, nu));
            g.set_outputs(vec![abu]);
            g
        };
        let op_y = space
            .register_operator(
                root,
                "compute_y",
                Maturity::Rigid,
                OperatorBody::Graph(g_abu),
                vec![cell_y],
                vec![],
            )
            .unwrap();

        // Pinned Promise: `output_y - signal_u == 0.0` (must hold continuously while live!)
        let g_res = {
            let mut g = OpGraph::new("y_minus_u");
            let ny = g.push(lo_ir::IrOp::Input(lo_ir::CoordRef::current(cell_y)));
            let nu = g.push(lo_ir::IrOp::Input(lo_ir::CoordRef::current(cell_u)));
            let diff = g.push(lo_ir::IrOp::Sub(ny, nu));
            g.set_outputs(vec![diff]);
            g
        };
        space
            .commit_promise(root, "unity_gain_invariant", g_res, vec![0.0], 1e-9)
            .unwrap();

        let unit_a = space
            .mount_unit(
                owner_a,
                "StageA",
                UnitOrigin::MountedPackage { source_path: None },
                vec![cell_a, cell_y],
                BTreeSet::new(),
            )
            .unwrap();
        let unit_b = space
            .mount_unit(
                owner_b,
                "StageB",
                UnitOrigin::MountedPackage { source_path: None },
                vec![cell_b, cell_y],
                BTreeSet::new(),
            )
            .unwrap();

        let set_a_act = space
            .register_unit_act_port(
                unit_a,
                "set_gain_a",
                false,
                vec![Value::Float(2.0)],
                None,
                lo_ir::ClosedLoopActionIr::RuleProgram {
                    stmts: vec![RuleStmt::SetCell {
                        target: cell_a,
                        expr: OpGraph::arg_val(),
                    }],
                },
                0.0,
            )
            .unwrap();
        let set_b_act = space
            .register_unit_act_port(
                unit_b,
                "set_gain_b",
                false,
                vec![Value::Float(0.5)],
                None,
                lo_ir::ClosedLoopActionIr::RuleProgram {
                    stmts: vec![RuleStmt::SetCell {
                        target: cell_b,
                        expr: OpGraph::arg_val(),
                    }],
                },
                0.0,
            )
            .unwrap();

        let fiber = space.open_fiber(root, Charter::root(root));
        space
            .inject(root, fiber, cell_a, Value::Float(1.0), 0.0)
            .unwrap();
        space
            .inject(root, fiber, cell_b, Value::Float(1.0), 0.0)
            .unwrap();
        space
            .inject(root, fiber, cell_u, Value::Float(3.5), 0.0)
            .unwrap();
        space.fire_operator(fiber, op_y, 0.0).unwrap();
        assert!(space.check_pinned_promises_ok(fiber).is_ok());

        // 1. Single-unit serial replacement fails in both orders (`(2.0, 1.0)` and `(1.0, 0.5)`)!
        let r_a_alone = space
            .invoke_act_port(owner_a, fiber, set_a_act, Value::Float(2.0))
            .unwrap();
        assert!(r_a_alone.is_promise_fault());
        assert_eq!(
            space.read_cell(root, fiber, cell_a).unwrap(),
            Value::Float(1.0)
        );

        let r_b_alone = space
            .invoke_act_port(owner_b, fiber, set_b_act, Value::Float(0.5))
            .unwrap();
        assert!(r_b_alone.is_promise_fault());
        assert_eq!(
            space.read_cell(root, fiber, cell_b).unwrap(),
            Value::Float(1.0)
        );
        assert_eq!(space.meter.live_promise_faults, 2);

        // 2. Transitional `BudPocket`: stage `a = 2.0` first; premature promotion is rejected
        //    INSIDE the pocket trial with 0 additional `live_promise_faults`!
        let faults_before_bud = space.meter.live_promise_faults;
        let bud = space
            .open_bud_pocket(root, fiber, "coupled_gain_swap", vec![unit_a, unit_b])
            .unwrap();
        space
            .stage_bud_cell(owner_a, bud, cell_a, Value::Float(2.0))
            .unwrap();
        let early_try = space.verify_and_promote_bud(root, bud).unwrap();
        assert!(matches!(
            early_try,
            BudPromoteOutcome::RejectedKeepMaturing { .. }
        ));
        assert_eq!(space.meter.live_promise_faults, faults_before_bud);
        assert_eq!(
            space.read_cell(root, fiber, cell_a).unwrap(),
            Value::Float(1.0)
        );
        assert_eq!(
            space.read_cell(root, fiber, cell_y).unwrap(),
            Value::Float(3.5)
        );

        // 3. Stage partner `b = 0.5` asynchronously into the same `BudPocket` and promote atomically!
        space
            .stage_bud_cell(owner_b, bud, cell_b, Value::Float(0.5))
            .unwrap();
        let promoted = space.verify_and_promote_bud(root, bud).unwrap();
        assert!(matches!(
            promoted,
            BudPromoteOutcome::Promoted {
                applied_cells: 2,
                ..
            }
        ));
        assert_eq!(space.meter.live_promise_faults, faults_before_bud);
        assert_eq!(
            space.read_cell(root, fiber, cell_a).unwrap(),
            Value::Float(2.0)
        );
        assert_eq!(
            space.read_cell(root, fiber, cell_b).unwrap(),
            Value::Float(0.5)
        );
        assert_eq!(
            space.read_cell(root, fiber, cell_y).unwrap(),
            Value::Float(3.5)
        );
        assert!(space.check_pinned_promises_ok(fiber).is_ok());
    }

    #[test]
    fn concurrent_active_observe_arbitration_coalesces_wave_and_invalidates_on_state_change() {
        let root = CallerId(1);
        let mut space = Space::new("observe_arbitration_test", Charter::root(root));
        let probe_cell = space.register_cell("probe_bus", false, 8).unwrap();
        let echo_cell = space.register_cell("echo_bus", false, 8).unwrap();
        let mode_cell = space.register_cell("partner_mode", false, 8).unwrap();
        let tap_cell = space.register_cell("raw_tap", false, 8).unwrap();
        let sense_base = space.register_cell("sense_base", false, 8).unwrap();
        let sense_exapt_1 = space.register_cell("sense_exapt_1", false, 8).unwrap();
        let sense_exapt_2 = space.register_cell("sense_exapt_2", false, 8).unwrap();

        let partner_u = space
            .mount_unit(
                root,
                "Partner",
                UnitOrigin::MountedPackage { source_path: None },
                vec![probe_cell, echo_cell, mode_cell],
                BTreeSet::new(),
            )
            .unwrap();
        space
            .register_unit_signal_trigger(
                partner_u,
                SignalTrigger {
                    name: "on_probe".into(),
                    watch_cell: probe_cell,
                    ignore_values: vec![Value::Unbound],
                    program: vec![RuleStmt::If {
                        cond: OpGraph::cell_eq_val(mode_cell, Value::ExactInt(1)),
                        then_branch: vec![RuleStmt::SetCell {
                            target: echo_cell,
                            expr: OpGraph::const_val(Value::Text("ECHO_PRIMED".into())),
                        }],
                        else_branch: vec![RuleStmt::SetCell {
                            target: echo_cell,
                            expr: OpGraph::const_val(Value::Text("ECHO_COLD".into())),
                        }],
                    }],
                },
            )
            .unwrap();
        let ping_act = space
            .register_unit_act_port(
                partner_u,
                "ping",
                true,
                vec![Value::Text("PING".into())],
                None,
                lo_ir::ClosedLoopActionIr::RuleProgram {
                    stmts: vec![RuleStmt::SetCell {
                        target: probe_cell,
                        expr: OpGraph::const_val(Value::Text("PING".into())),
                    }],
                },
                0.0,
            )
            .unwrap();

        let organ_u = space
            .mount_unit(
                root,
                "ObserverOrgan",
                UnitOrigin::MountedPackage { source_path: None },
                vec![tap_cell, sense_base, sense_exapt_1, sense_exapt_2],
                BTreeSet::new(),
            )
            .unwrap();
        let obs_base = space
            .register_unit_observe_port(
                organ_u,
                "safe_sense",
                lo_ir::SemanticAnchor::DistinguishableUnanchored {
                    separation_gain: 1.0,
                },
                lo_ir::ReactiveObserveIr::ActiveProbeEcho {
                    probe_act: ping_act,
                    probe_payload: Value::Text("PING".into()),
                    echo_cell,
                    raw_echo_tap_cell: tap_cell,
                    positive_echoes: vec![
                        Value::Text("ECHO_COLD".into()),
                        Value::Text("ECHO_PRIMED".into()),
                    ],
                    allocated_sense_cell: sense_base,
                },
            )
            .unwrap();
        let obs_ex1 = space
            .register_unit_observe_port(
                organ_u,
                "primed_tap_1",
                lo_ir::SemanticAnchor::DistinguishableUnanchored {
                    separation_gain: 1.0,
                },
                lo_ir::ReactiveObserveIr::TapExaptation {
                    upstream_obs: obs_base,
                    raw_echo_tap_cell: tap_cell,
                    positive_echoes: vec![Value::Text("ECHO_PRIMED".into())],
                    allocated_sense_cell: sense_exapt_1,
                },
            )
            .unwrap();
        let obs_ex2 = space
            .register_unit_observe_port(
                organ_u,
                "cold_tap_2",
                lo_ir::SemanticAnchor::DistinguishableUnanchored {
                    separation_gain: 1.0,
                },
                lo_ir::ReactiveObserveIr::TapExaptation {
                    upstream_obs: obs_base,
                    raw_echo_tap_cell: tap_cell,
                    positive_echoes: vec![Value::Text("ECHO_COLD".into())],
                    allocated_sense_cell: sense_exapt_2,
                },
            )
            .unwrap();

        let fiber = space.open_fiber(root, Charter::root(root));
        space
            .inject(root, fiber, mode_cell, Value::ExactInt(1), 0.0)
            .unwrap();

        // 8 direct concurrent callers + 2 exapted tap readers = 10 active observations in 1 wave!
        let mut reqs = Vec::new();
        for k in 0..8 {
            reqs.push((CallerId(100 + k), obs_base));
        }
        reqs.push((CallerId(201), obs_ex1));
        reqs.push((CallerId(202), obs_ex2));

        let phys_before = space.meter.physical_actuations;
        let outs = space.eval_concurrent_observe_ports(fiber, &reqs).unwrap();
        assert_eq!(outs.len(), 10);
        for v in &outs[0..8] {
            assert_eq!(*v, Value::ExactInt(1));
        }
        assert_eq!(outs[8], Value::ExactInt(1)); // PRIMED == 1
        assert_eq!(outs[9], Value::ExactInt(0)); // COLD == 0
        assert_eq!(
            space.meter.physical_actuations - phys_before,
            1,
            "entire 10-reader concurrent wave must fire exactly 1 physical probe"
        );
        assert_eq!(space.meter.coalesced_active_observes, 9);

        // Now mutate partner_mode = 0 (`ECHO_COLD`) and verify cache invalidates immediately!
        space
            .inject(root, fiber, mode_cell, Value::ExactInt(0), 1.0)
            .unwrap();
        let outs_after = space
            .eval_concurrent_observe_ports(
                fiber,
                &[(CallerId(201), obs_ex1), (CallerId(202), obs_ex2)],
            )
            .unwrap();
        assert_eq!(outs_after, vec![Value::ExactInt(0), Value::ExactInt(1)]);
        assert_eq!(space.meter.physical_actuations - phys_before, 2);
    }

    #[test]
    fn junction_publish_act_port_enforces_rule_program_cell_and_port_locality() {
        let root = CallerId(1);
        let owner_b = CallerId(20);
        let j_caller = CallerId(30);
        let mut space = Space::new("rule_locality_test", Charter::root(root));
        space
            .grant_caller_charter(
                root,
                j_caller,
                Rights::OBSERVE | Rights::CONSTRUCT | Rights::INJECT,
                &[],
            )
            .unwrap();

        let vis_cell = space.register_cell("vis_cell", false, 4).unwrap();
        let priv_cell = space.register_cell("priv_secret", false, 4).unwrap();
        let mut privs = BTreeSet::new();
        privs.insert(priv_cell);
        let unit_b = space
            .mount_unit(
                owner_b,
                "UnitB",
                UnitOrigin::MountedPackage { source_path: None },
                vec![vis_cell, priv_cell],
                privs,
            )
            .unwrap();
        let jid = space
            .register_junction(
                "J_LOC",
                j_caller,
                vec![unit_b],
                vec![vis_cell],
                vec![],
                vec![],
                vec![vis_cell],
                vec![],
                vec![],
                vec![],
                20.0,
                1.0,
            )
            .unwrap();
        let fiber = space.open_fiber(root, Charter::root(root));
        let mut cap = space.open_construct_cap(j_caller, fiber, jid).unwrap();

        // Attempting to publish a RuleProgram reading `priv_cell` must be rejected by the kernel!
        let bad_ir = lo_ir::ClosedLoopActionIr::RuleProgram {
            stmts: vec![RuleStmt::SetCell {
                target: vis_cell,
                expr: OpGraph::read_cell(priv_cell),
            }],
        };
        let err = cap.publish_act_port("RogueCtor", "steal_priv", None, bad_ir);
        assert!(matches!(err, Err(LoError::SealedCellAccess { .. })));
    }
}
