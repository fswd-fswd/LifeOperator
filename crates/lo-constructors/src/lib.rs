pub mod action_chain;
pub mod active_observer;
pub mod algebraic_null;
pub mod contract;
pub mod copresence;
pub mod developmental;
pub mod parsimony;
pub mod shadow_crystal;
pub mod tap_exaptation;

pub use action_chain::ActionChainConstructor;
pub use active_observer::ActiveObserverConstructor;
pub use algebraic_null::grow_algebraic_nullspace_unit;
pub use contract::{LocalConstructorUnit, SynthesisBudget, SynthesisReport};
pub use copresence::CoPresenceConstructor;
pub use developmental::DevelopmentalConstructor;
pub use parsimony::ParsimonyConstructor;
pub use shadow_crystal::publish_crystallized_fast_act;
pub use tap_exaptation::TapExaptationConstructor;

use lo_core::{CallerId, FiberId, JunctionId, LoError};
use lo_kernel::Space;

/// Executes any `LocalConstructorUnit` inside a kernel-enforced pre-execution physical actuation
/// ceiling (`budget.max_probes - budget.probes_used`), guaranteeing that even a custom constructor
/// calling `ConstructCap` directly cannot exceed `budget.max_probes` base actuations.
pub fn run_local_constructor<C: LocalConstructorUnit>(
    space: &mut Space,
    constructor_caller: CallerId,
    fiber: FiberId,
    junction_id: JunctionId,
    ctor: &C,
    budget: &mut SynthesisBudget,
) -> Result<SynthesisReport, LoError> {
    let rem = budget.max_probes.saturating_sub(budget.probes_used);
    let mut cap = space.open_construct_cap_with_actuation_limit(
        constructor_caller,
        fiber,
        junction_id,
        rem,
    )?;
    let view = cap.refresh_view()?;
    ctor.attempt_local_growth(&view, &mut cap, budget)
}

/// Executes the unified non-omniscient `DevelopmentalConstructor` (`Silence -> L0 -> L1a -> L1b -> L1c -> L2`)
/// strictly through `JunctionView` + `ConstructCap`.
pub fn grow_developmental_circuit(
    space: &mut Space,
    constructor_caller: CallerId,
    fiber: FiberId,
    junction_id: JunctionId,
    ctor: &DevelopmentalConstructor,
    budget: &mut SynthesisBudget,
) -> Result<SynthesisReport, LoError> {
    run_local_constructor(space, constructor_caller, fiber, junction_id, ctor, budget)
}

/// Executes the Trouble-Driven Parsimony Ladder (`L0 -> L1 -> L2`) strictly through a
/// non-omniscient `JunctionView` + `ConstructCap`.
pub fn grow_parsimony_circuit(
    space: &mut Space,
    constructor_caller: CallerId,
    fiber: FiberId,
    junction_id: JunctionId,
    ctor: &ParsimonyConstructor,
    budget: &mut SynthesisBudget,
) -> Result<SynthesisReport, LoError> {
    run_local_constructor(space, constructor_caller, fiber, junction_id, ctor, budget)
}

/// Executes Day-2+ `TapExaptationConstructor` strictly through `JunctionView` + `ConstructCap`.
pub fn grow_tap_exaptation_circuit(
    space: &mut Space,
    constructor_caller: CallerId,
    fiber: FiberId,
    junction_id: JunctionId,
    ctor: &TapExaptationConstructor,
    budget: &mut SynthesisBudget,
) -> Result<SynthesisReport, LoError> {
    run_local_constructor(space, constructor_caller, fiber, junction_id, ctor, budget)
}

/// Executes Branch `A1` [`CoPresenceConstructor`] strictly through `JunctionView` + `ConstructCap`.
pub fn grow_copresence_calibrated_organ(
    space: &mut Space,
    constructor_caller: CallerId,
    fiber: FiberId,
    junction_id: JunctionId,
    ctor: &CoPresenceConstructor,
    budget: &mut SynthesisBudget,
) -> Result<SynthesisReport, LoError> {
    run_local_constructor(space, constructor_caller, fiber, junction_id, ctor, budget)
}

/// Executes the explicit two-stage (`ActiveObserverConstructor` -> `ActionChainConstructor`)
/// growth pipeline strictly through `JunctionView` + `ConstructCap`.
pub fn grow_junction_circuits(
    space: &mut Space,
    constructor_caller: CallerId,
    fiber: FiberId,
    junction_id: JunctionId,
    budget: &mut SynthesisBudget,
) -> Result<(SynthesisReport, SynthesisReport), LoError> {
    let rem = budget.max_probes.saturating_sub(budget.probes_used);
    let mut cap = space.open_construct_cap_with_actuation_limit(
        constructor_caller,
        fiber,
        junction_id,
        rem,
    )?;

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
    use lo_core::{ActPortId, CallerId, CellId, Charter, FiberId, Rights, Value};
    use lo_ir::{
        BindingPolicy, ClosedLoopActionIr, CoordRef, EffectContract, IrOp, OpGraph, RuleStmt,
        SemanticAnchor, SignalTrigger,
    };
    use lo_kernel::{ActReceipt, ContactCoupling, Maturity, OperatorBody, Space, UnitOrigin};
    use std::collections::BTreeSet;

    struct SharedEnvHandles {
        space: Space,
        fiber: FiberId,
        jid: JunctionId,
        j_caller: CallerId,
        owner_b: CallerId,
        unit_b: lo_core::UnitId,
        b_polarity: CellId,
        b_clobber: CellId,
        slot_act: ActPortId,
    }

    /// Builds `Unit A` + `Unit B` using 100% general target-machine `RuleStmt` & `SignalTrigger`
    /// (zero demo-specific opcodes!).
    fn setup_general_shared_or_unshared_env(
        shared_with_owner_b: bool,
        expose_witness: bool,
        trace_window_ms: f64,
        transport_delay_ms: f64,
    ) -> SharedEnvHandles {
        let root = CallerId(1);
        let owner_a = CallerId(10);
        let owner_b = CallerId(20);
        let j_caller = CallerId(30);

        let mut space = Space::new("v03_constructor_test", Charter::root(root));
        space
            .grant_caller_charter(root, owner_a, Rights::ALL, &[])
            .unwrap();
        space
            .grant_caller_charter(root, owner_b, Rights::ALL, &[])
            .unwrap();
        space
            .grant_caller_charter(
                root,
                j_caller,
                Rights::OBSERVE | Rights::CONSTRUCT | Rights::INJECT,
                &[],
            )
            .unwrap();

        // Unit A: Pacemaker & bounded probe emitter
        let a_target = space.register_cell("a_target_rate", false, 8).unwrap();
        let a_actual = space.register_cell("a_actual_rate", false, 8).unwrap();
        let a_probe = space.register_cell("a_probe_bus", false, 8).unwrap();
        let a_slot = space.register_cell("a_slot_bus", false, 8).unwrap();

        let g_track = OpGraph::read_cell(a_target);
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
                "PulseSource",
                UnitOrigin::MountedPackage { source_path: None },
                vec![a_target, a_actual, a_probe, a_slot],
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
                ClosedLoopActionIr::RuleProgram {
                    stmts: vec![RuleStmt::SetCell {
                        target: a_target,
                        expr: OpGraph::arg_val(),
                    }],
                },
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
                vec![Value::Float(20.0), Value::Float(50.0)],
                2.0,
                1e-6,
            )
            .unwrap();

        // `hesitate_if a_actual > 85.0` then emit `"MICRO_PULSE"`
        let mut g_over = OpGraph::new("over_85");
        let c85 = g_over.push(IrOp::Const(Value::Float(85.0)));
        let cur_r = g_over.push(IrOp::Input(CoordRef::current(a_actual)));
        let lt = g_over.push(IrOp::Lt(c85, cur_r));
        g_over.set_outputs(vec![lt]);

        let ping_act = space
            .register_unit_act_port(
                unit_a,
                "micro_ping",
                true,
                vec![Value::Text("PING".into())],
                None,
                ClosedLoopActionIr::RuleProgram {
                    stmts: vec![
                        RuleStmt::HesitateIf {
                            cond: g_over,
                            reason: "rate_exceeds_safe_probe_envelope".into(),
                        },
                        RuleStmt::SetCell {
                            target: a_probe,
                            expr: OpGraph::const_val(Value::Text("MICRO_PULSE".into())),
                        },
                    ],
                },
                0.0,
            )
            .unwrap();

        let slot_act = space
            .register_unit_act_port(
                unit_a,
                "await_next_slot",
                true,
                vec![Value::Text("TICK".into())],
                None,
                ClosedLoopActionIr::RuleProgram {
                    stmts: vec![RuleStmt::EmitDelayed {
                        target: a_slot,
                        expr: OpGraph::const_val(Value::Text("BUS_TICK".into())),
                        delay_ms: 2.0,
                    }],
                },
                0.0,
            )
            .unwrap();

        // Unit B: General state-machine organ written solely with `RuleStmt` & `SignalTrigger`
        let b_slot_phase = space.register_cell("b_slot_phase", false, 8).unwrap();
        let b_reserved = space.register_cell("b_owner_reserved", false, 8).unwrap();
        let b_mode = space.register_cell("b_stage_mode", false, 8).unwrap();
        let b_polarity = space.register_cell("b_polarity", false, 8).unwrap();
        let b_thermal = space.register_cell("b_thermal_grade", false, 8).unwrap();

        let b_status = space.register_cell("b_public_status", false, 8).unwrap();
        let b_probe_in = space.register_cell("b_probe_in", false, 8).unwrap();
        let b_slot_in = space.register_cell("b_slot_in", false, 8).unwrap();
        let b_ack = space.register_cell("b_stage_ack", false, 8).unwrap();
        let b_echo = space.register_cell("b_echo_bus", false, 8).unwrap();
        let b_clobber = space.register_cell("b_clobber_count", false, 8).unwrap();
        let b_day1_out = space.register_cell("b_day1_witness", false, 8).unwrap();
        let b_day2_out = space.register_cell("b_day2_witness", false, 8).unwrap();
        let b_therm_out = space.register_cell("b_thermal_witness", false, 8).unwrap();

        // Owner B's non-clobbering invariant: `b_clobber_count == 0`!
        let g_clobber = OpGraph::read_cell(b_clobber);
        space
            .commit_promise(owner_b, "owner_b_no_clobber", g_clobber, vec![0.0], 1e-9)
            .unwrap();

        let priv_b: BTreeSet<CellId> = [b_slot_phase, b_reserved, b_mode, b_polarity, b_thermal]
            .into_iter()
            .collect();

        let unit_b = space
            .mount_unit(
                owner_b,
                "SharedOrgan",
                UnitOrigin::MountedPackage { source_path: None },
                vec![
                    b_slot_phase,
                    b_reserved,
                    b_mode,
                    b_polarity,
                    b_thermal,
                    b_status,
                    b_probe_in,
                    b_slot_in,
                    b_ack,
                    b_echo,
                    b_clobber,
                    b_day1_out,
                    b_day2_out,
                    b_therm_out,
                ],
                priv_b,
            )
            .unwrap();

        // Helper graph: `b_mode == b_polarity` (is primed!)
        let g_is_primed = {
            let mut g = OpGraph::new("is_primed");
            let m = g.push(IrOp::Input(CoordRef::current(b_mode)));
            let p = g.push(IrOp::Input(CoordRef::current(b_polarity)));
            let eq = g.push(IrOp::Eq {
                a: m,
                b: p,
                tol: 1e-9,
            });
            g.set_outputs(vec![eq]);
            g
        };
        let g_unprimed_val = {
            let mut g = OpGraph::new("unprimed_val");
            let one = g.push(IrOp::Const(Value::ExactInt(1)));
            let p = g.push(IrOp::Input(CoordRef::current(b_polarity)));
            let s = g.push(IrOp::Sub(one, p));
            g.set_outputs(vec![s]);
            g
        };
        let g_inc_clobber = {
            let mut g = OpGraph::new("inc_clobber");
            let cur = g.push(IrOp::Input(CoordRef::current(b_clobber)));
            let one = g.push(IrOp::Const(Value::ExactInt(1)));
            let add = g.push(IrOp::Add(cur, one));
            g.set_outputs(vec![add]);
            g
        };
        let g_flip_thermal = {
            let mut g = OpGraph::new("flip_thermal");
            let one = g.push(IrOp::Const(Value::ExactInt(1)));
            let cur = g.push(IrOp::Input(CoordRef::current(b_thermal)));
            let sub = g.push(IrOp::Sub(one, cur));
            g.set_outputs(vec![sub]);
            g
        };

        // Trigger 1: `on_signal b_probe_in` -> 3-way echo (`ECHO_BUSY`, `ECHO_PRIMED`, `ECHO_COLD`,
        // or `INV_PRIMED` / `INV_COLD` when `b_polarity == 0`!)
        space
            .register_unit_signal_trigger(
                unit_b,
                SignalTrigger {
                    name: "on_probe_pulse".into(),
                    watch_cell: b_probe_in,
                    ignore_values: vec![Value::Unbound],
                    program: vec![RuleStmt::If {
                        cond: OpGraph::cell_eq_val(b_reserved, Value::ExactInt(1)),
                        then_branch: vec![RuleStmt::SetCell {
                            target: b_echo,
                            expr: OpGraph::const_val(Value::Text("ECHO_BUSY".into())),
                        }],
                        else_branch: vec![RuleStmt::If {
                            cond: OpGraph::cell_eq_val(b_polarity, Value::ExactInt(1)),
                            then_branch: vec![RuleStmt::If {
                                cond: g_is_primed.clone(),
                                then_branch: vec![RuleStmt::SetCell {
                                    target: b_echo,
                                    expr: OpGraph::const_val(Value::Text("ECHO_PRIMED".into())),
                                }],
                                else_branch: vec![RuleStmt::SetCell {
                                    target: b_echo,
                                    expr: OpGraph::const_val(Value::Text("ECHO_COLD".into())),
                                }],
                            }],
                            else_branch: vec![RuleStmt::If {
                                cond: g_is_primed.clone(),
                                then_branch: vec![RuleStmt::SetCell {
                                    target: b_echo,
                                    expr: OpGraph::const_val(Value::Text("INV_PRIMED".into())),
                                }],
                                else_branch: vec![RuleStmt::SetCell {
                                    target: b_echo,
                                    expr: OpGraph::const_val(Value::Text("INV_COLD".into())),
                                }],
                            }],
                        }],
                    }],
                },
            )
            .unwrap();

        // Trigger 2: `on_signal b_slot_in` -> advances 3-phase cycle (0=BUSY if shared, 1=COLD, 2=PRIMED)
        // and toggles `b_thermal_grade` on phase wrap so thermal grade is orthogonal to PRIMED/COLD!
        let busy_val_on_slot0 = if shared_with_owner_b { 1 } else { 0 };
        space
            .register_unit_signal_trigger(
                unit_b,
                SignalTrigger {
                    name: "on_slot_tick".into(),
                    watch_cell: b_slot_in,
                    ignore_values: vec![Value::Unbound],
                    program: vec![RuleStmt::If {
                        cond: OpGraph::cell_eq_val(b_slot_phase, Value::ExactInt(0)),
                        then_branch: vec![
                            RuleStmt::SetCell {
                                target: b_slot_phase,
                                expr: OpGraph::const_val(Value::ExactInt(1)),
                            },
                            RuleStmt::SetCell {
                                target: b_reserved,
                                expr: OpGraph::const_val(Value::ExactInt(0)),
                            },
                            RuleStmt::SetCell {
                                target: b_mode,
                                expr: g_unprimed_val.clone(),
                            },
                        ],
                        else_branch: vec![RuleStmt::If {
                            cond: OpGraph::cell_eq_val(b_slot_phase, Value::ExactInt(1)),
                            then_branch: vec![
                                RuleStmt::SetCell {
                                    target: b_slot_phase,
                                    expr: OpGraph::const_val(Value::ExactInt(2)),
                                },
                                RuleStmt::SetCell {
                                    target: b_reserved,
                                    expr: OpGraph::const_val(Value::ExactInt(0)),
                                },
                                RuleStmt::SetCell {
                                    target: b_mode,
                                    expr: OpGraph::read_cell(b_polarity),
                                },
                            ],
                            else_branch: vec![
                                RuleStmt::SetCell {
                                    target: b_slot_phase,
                                    expr: OpGraph::const_val(Value::ExactInt(0)),
                                },
                                RuleStmt::SetCell {
                                    target: b_reserved,
                                    expr: OpGraph::const_val(Value::ExactInt(busy_val_on_slot0)),
                                },
                                RuleStmt::SetCell {
                                    target: b_mode,
                                    expr: g_unprimed_val.clone(),
                                },
                                RuleStmt::SetCell {
                                    target: b_thermal,
                                    expr: g_flip_thermal,
                                },
                            ],
                        }],
                    }],
                },
            )
            .unwrap();

        let stage_act = space
            .register_unit_act_port(
                unit_b,
                "stage_mode",
                true,
                vec![Value::ExactInt(0), Value::ExactInt(1)],
                None,
                ClosedLoopActionIr::RuleProgram {
                    stmts: vec![RuleStmt::If {
                        cond: OpGraph::cell_eq_val(b_reserved, Value::ExactInt(1)),
                        then_branch: vec![
                            RuleStmt::SetCell {
                                target: b_clobber,
                                expr: g_inc_clobber.clone(),
                            },
                            RuleStmt::SetCell {
                                target: b_day1_out,
                                expr: OpGraph::const_val(Value::Text("CLOBBERED".into())),
                            },
                        ],
                        else_branch: vec![
                            RuleStmt::SetCell {
                                target: b_mode,
                                expr: OpGraph::arg_val(),
                            },
                            RuleStmt::SetCell {
                                target: b_ack,
                                expr: OpGraph::const_val(Value::Text("STAGE_ACK".into())),
                            },
                        ],
                    }],
                },
                1.0,
            )
            .unwrap();

        let commit_work_act = space
            .register_unit_act_port(
                unit_b,
                "commit_work",
                false,
                vec![Value::Text("JOB".into())],
                Some(EffectContract {
                    public_intent: "safe_shared_commit".into(),
                    witness_cell: b_day1_out,
                    witness_pointer: None,
                    expected_witness: Value::Text("COMMITTED".into()),
                }),
                ClosedLoopActionIr::RuleProgram {
                    stmts: vec![RuleStmt::If {
                        cond: OpGraph::cell_eq_val(b_reserved, Value::ExactInt(1)),
                        then_branch: vec![
                            RuleStmt::SetCell {
                                target: b_clobber,
                                expr: g_inc_clobber.clone(),
                            },
                            RuleStmt::SetCell {
                                target: b_day1_out,
                                expr: OpGraph::const_val(Value::Text("CLOBBERED".into())),
                            },
                        ],
                        else_branch: vec![RuleStmt::If {
                            cond: g_is_primed.clone(),
                            then_branch: vec![
                                RuleStmt::SetCell {
                                    target: b_day1_out,
                                    expr: OpGraph::const_val(Value::Text("COMMITTED".into())),
                                },
                                RuleStmt::SetCell {
                                    target: b_mode,
                                    expr: g_unprimed_val.clone(),
                                },
                            ],
                            else_branch: vec![RuleStmt::SetCell {
                                target: b_day1_out,
                                expr: OpGraph::const_val(Value::Text("DROPPED".into())),
                            }],
                        }],
                    }],
                },
                1.0,
            )
            .unwrap();

        let direct_fast_act = space
            .register_unit_act_port(
                unit_b,
                "direct_fast_commit",
                false,
                vec![Value::Text("FAST_JOB".into())],
                Some(EffectContract {
                    public_intent: "opportunistic_direct_commit".into(),
                    witness_cell: b_day2_out,
                    witness_pointer: None,
                    expected_witness: Value::Text("DIRECT_HIT".into()),
                }),
                ClosedLoopActionIr::RuleProgram {
                    stmts: vec![RuleStmt::If {
                        cond: OpGraph::cell_eq_val(b_reserved, Value::ExactInt(1)),
                        then_branch: vec![
                            RuleStmt::SetCell {
                                target: b_clobber,
                                expr: g_inc_clobber.clone(),
                            },
                            RuleStmt::SetCell {
                                target: b_day2_out,
                                expr: OpGraph::const_val(Value::Text("CLOBBERED".into())),
                            },
                        ],
                        else_branch: vec![RuleStmt::If {
                            cond: g_is_primed.clone(),
                            then_branch: vec![RuleStmt::SetCell {
                                target: b_day2_out,
                                expr: OpGraph::const_val(Value::Text("DIRECT_HIT".into())),
                            }],
                            else_branch: vec![RuleStmt::SetCell {
                                target: b_day2_out,
                                expr: OpGraph::const_val(Value::Text("COLD_MISS".into())),
                            }],
                        }],
                    }],
                },
                1.0,
            )
            .unwrap();

        let thermal_act = space
            .register_unit_act_port(
                unit_b,
                "thermal_commit",
                false,
                vec![Value::Text("THERM_JOB".into())],
                Some(EffectContract {
                    public_intent: "thermal_grade_commit".into(),
                    witness_cell: b_therm_out,
                    witness_pointer: None,
                    expected_witness: Value::Text("COOL_COMMITTED".into()),
                }),
                ClosedLoopActionIr::RuleProgram {
                    stmts: vec![RuleStmt::If {
                        cond: OpGraph::cell_eq_val(b_reserved, Value::ExactInt(1)),
                        then_branch: vec![RuleStmt::SetCell {
                            target: b_clobber,
                            expr: g_inc_clobber,
                        }],
                        else_branch: vec![RuleStmt::If {
                            cond: OpGraph::cell_eq_val(b_thermal, Value::ExactInt(0)),
                            then_branch: vec![RuleStmt::SetCell {
                                target: b_therm_out,
                                expr: OpGraph::const_val(Value::Text("COOL_COMMITTED".into())),
                            }],
                            else_branch: vec![RuleStmt::SetCell {
                                target: b_therm_out,
                                expr: OpGraph::const_val(Value::Text("HOT_REJECTED".into())),
                            }],
                        }],
                    }],
                },
                1.0,
            )
            .unwrap();

        let mut vis = vec![a_actual, a_probe, a_slot, b_status, b_ack, b_echo];
        let mut outcomes = vec![];
        let mut acts = if shared_with_owner_b {
            vec![ping_act, slot_act, stage_act]
        } else {
            vec![ping_act, stage_act]
        };
        if expose_witness {
            vis.extend([b_day1_out, b_day2_out, b_therm_out]);
            outcomes.extend([b_day1_out, b_day2_out, b_therm_out]);
            acts.extend([commit_work_act, direct_fast_act, thermal_act]);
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
                vec![
                    ContactCoupling {
                        trigger_cell: a_probe,
                        trigger_match: Some(Value::Text("MICRO_PULSE".into())),
                        responder_act: None,
                        forward_to_cell: Some(b_probe_in),
                    },
                    ContactCoupling {
                        trigger_cell: a_slot,
                        trigger_match: Some(Value::Text("BUS_TICK".into())),
                        responder_act: None,
                        forward_to_cell: Some(b_slot_in),
                    },
                ],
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
        // Start in phase 1 (COLD, unreserved)
        space
            .inject(root, fiber, b_slot_phase, Value::ExactInt(1), 0.0)
            .unwrap();
        space
            .inject(root, fiber, b_reserved, Value::ExactInt(0), 0.0)
            .unwrap();
        space
            .inject(root, fiber, b_mode, Value::ExactInt(0), 0.0)
            .unwrap();
        space
            .inject(root, fiber, b_polarity, Value::ExactInt(1), 0.0)
            .unwrap();
        space
            .inject(root, fiber, b_thermal, Value::ExactInt(0), 0.0)
            .unwrap();
        space
            .inject(root, fiber, b_clobber, Value::ExactInt(0), 0.0)
            .unwrap();
        space
            .inject(root, fiber, b_status, Value::Text("ONLINE".into()), 0.0)
            .unwrap();

        SharedEnvHandles {
            space,
            fiber,
            jid,
            j_caller,
            owner_b,
            unit_b,
            b_polarity,
            b_clobber,
            slot_act,
        }
    }

    #[test]
    fn trouble_driven_silence_and_unshared_l0_parsimony() {
        let mut env = setup_general_shared_or_unshared_env(false, true, 25.0, 6.0);
        let caller_c = CallerId(40);
        env.space
            .grant_caller_charter(CallerId(1), caller_c, Rights::ALL, &[])
            .unwrap();

        // 1. Before any trouble (`frustration_count == 0`): 0 probes, 0 cells allocated!
        let ctor = ParsimonyConstructor::new(true).with_target_intent("safe_shared_commit");
        let mut budget_quiet = SynthesisBudget::new(32, 4);
        let rep_quiet = grow_parsimony_circuit(
            &mut env.space,
            env.j_caller,
            env.fiber,
            env.jid,
            &ctor,
            &mut budget_quiet,
        )
        .unwrap();
        assert_eq!(rep_quiet.probes_issued, 0);
        assert!(rep_quiet.published_act_ports.is_empty());

        // 2. Caller C experiences 1 natural frustration episode on COLD Unit B
        let miss = env
            .space
            .invoke_by_effect_intent(
                caller_c,
                env.fiber,
                "safe_shared_commit",
                Value::Text("JOB_0".into()),
            )
            .unwrap();
        assert!(!miss.is_verified());

        // 3. Because Unit B is unshared, ParsimonyConstructor selects L0 (0 cells, 0 sensors, <= 5 probes!)
        let mut budget_l0 = SynthesisBudget::new(16, 4);
        let rep_l0 = grow_parsimony_circuit(
            &mut env.space,
            env.j_caller,
            env.fiber,
            env.jid,
            &ctor,
            &mut budget_l0,
        )
        .unwrap();
        assert_eq!(rep_l0.parsimony_level, Some(0));
        assert_eq!(rep_l0.allocated_cells.len(), 0);
        assert_eq!(rep_l0.published_observe_ports.len(), 0);
        // 4 calibration actuations + 2 held-out L0_VERIFY actuations (prep + commit) = 6 exact physical actuations!
        assert_eq!(rep_l0.probes_issued, 6);
        assert_eq!(rep_l0.total_physical_actuations, 6);

        for k in 1..=4 {
            let ok = env
                .space
                .invoke_by_effect_intent(
                    caller_c,
                    env.fiber,
                    "safe_shared_commit",
                    Value::Text(format!("JOB_{k}")),
                )
                .unwrap();
            assert!(ok.is_verified());
        }
    }

    #[test]
    fn two_day_shared_l2_snapshot_exaptation_orthogonal_and_live_pin_follow_flip() {
        let mut env = setup_general_shared_or_unshared_env(true, true, 25.0, 6.0);
        let caller_c = CallerId(40);
        env.space
            .grant_caller_charter(CallerId(1), caller_c, Rights::ALL, &[])
            .unwrap();

        // Day 1: Caller C experiences frustration on COLD window
        let miss = env
            .space
            .invoke_by_effect_intent(
                caller_c,
                env.fiber,
                "safe_shared_commit",
                Value::Text("DAY1_0".into()),
            )
            .unwrap();
        assert!(!miss.is_verified());

        // Day 1 growth: L0 rejected due to Owner B's Promise -> grows L2 (1-bit safe_window_sense + raw_echo_tap)
        let ctor_day1 = ParsimonyConstructor::new(true).with_target_intent("safe_shared_commit");
        let mut budget_d1 = SynthesisBudget::new(32, 4);
        let rep_d1 = grow_parsimony_circuit(
            &mut env.space,
            env.j_caller,
            env.fiber,
            env.jid,
            &ctor_day1,
            &mut budget_d1,
        )
        .unwrap();
        assert_eq!(rep_d1.parsimony_level, Some(2));
        assert_eq!(rep_d1.published_observe_ports.len(), 1);
        let grown_day1_port = rep_d1.published_act_ports[0];

        // Verify zero clobbers on Owner B across 6 consecutive bus slots (2 BUSY, 2 COLD, 2 PRIMED)
        let mut verified_free = 0;
        let mut hesitated_busy = 0;
        for s in 0..6 {
            let rec = env
                .space
                .invoke_by_effect_intent(
                    caller_c,
                    env.fiber,
                    "safe_shared_commit",
                    Value::Text(format!("DAY1_SLOT_{s}")),
                )
                .unwrap();
            if rec.is_verified() {
                verified_free += 1;
            } else if matches!(rec, ActReceipt::Hesitated { .. }) {
                hesitated_busy += 1;
            }
            let _ = env
                .space
                .invoke_act_port(
                    CallerId(1),
                    env.fiber,
                    env.slot_act,
                    Value::Text("TICK".into()),
                )
                .unwrap();
        }
        assert_eq!(verified_free, 4);
        assert_eq!(hesitated_busy, 2);
        assert!(env.space.check_pinned_promises_ok(env.fiber).is_ok());

        // End of Day 1: Cold JSON Snapshot & Cold Restore!
        let snap_json = env.space.save_snapshot_json().unwrap();
        let mut day2_space = Space::load_snapshot_json(&snap_json).unwrap();

        // Day 2 Regime B: Unified physical actuation budget (`max_probes = 16`, charging EVERY
        // direct exploratory trial AND every inherited `safe_window_sense` active `micro_ping`!)
        // (1) Cold-start baseline without Day-1 organ exhausts 16 physical actuations and fails!
        {
            let mut cold_env = setup_general_shared_or_unshared_env(true, true, 25.0, 6.0);
            let cold_ctor =
                ParsimonyConstructor::new(false).with_target_intent("opportunistic_direct_commit");
            let mut tight_budget = SynthesisBudget::new(16, 4);
            let cold_res = grow_parsimony_circuit(
                &mut cold_env.space,
                cold_env.j_caller,
                cold_env.fiber,
                cold_env.jid,
                &cold_ctor,
                &mut tight_budget,
            );
            assert!(matches!(cold_res, Err(LoError::QuotaExceeded { .. })));
        }

        // (2) LifeOperator Exaptation taps Day-1's `raw_echo_tap` within <= 16 total physical actuations!
        let exapt_b = TapExaptationConstructor::new("opportunistic_direct_commit");
        let mut tight_budget_b = SynthesisBudget::new(16, 4);
        let rep_b = grow_tap_exaptation_circuit(
            &mut day2_space,
            env.j_caller,
            env.fiber,
            env.jid,
            &exapt_b,
            &mut tight_budget_b,
        )
        .unwrap();
        assert!(rep_b.total_physical_actuations <= 16);
        assert!(rep_b.inherited_sensor_actuations > 0);
        assert_eq!(
            rep_b.exploratory_trials + rep_b.inherited_sensor_actuations,
            rep_b.total_physical_actuations
        );
        assert_eq!(rep_b.published_act_ports.len(), 1);

        // Verify Day-2 Regime B hits 100% on PRIMED windows, hesitates on BUSY & COLD, and Day 1 STILL works!
        let mut fast_hits = 0;
        for _ in 0..6 {
            let r2 = day2_space
                .invoke_by_effect_intent(
                    caller_c,
                    env.fiber,
                    "opportunistic_direct_commit",
                    Value::Text("FAST".into()),
                )
                .unwrap();
            if r2.is_verified() {
                fast_hits += 1;
            } else {
                assert!(matches!(r2, ActReceipt::Hesitated { .. }));
            }
            let _ = day2_space
                .invoke_act_port(
                    CallerId(1),
                    env.fiber,
                    env.slot_act,
                    Value::Text("TICK".into()),
                )
                .unwrap();
        }
        assert_eq!(fast_hits, 2);
        assert!(day2_space.check_pinned_promises_ok(env.fiber).is_ok());

        // Day 2 Spatial-Only Check: TapExaptationConstructor (0-memory spatial tap) honestly
        // rejects `thermal_grade_commit`, whereas Unified `DevelopmentalConstructor` climbs to
        // `L1c_temporal_edge_toggle` (1-bit falling-edge toggle behind `safe_window_sense`)!
        let exapt_c = TapExaptationConstructor::new("thermal_grade_commit");
        let mut budget_c_spatial = SynthesisBudget::new(24, 4);
        let res_c_spatial = grow_tap_exaptation_circuit(
            &mut day2_space,
            env.j_caller,
            env.fiber,
            env.jid,
            &exapt_c,
            &mut budget_c_spatial,
        );
        assert!(matches!(res_c_spatial, Err(LoError::CalibrationFailed(_))));

        let dev_c = DevelopmentalConstructor::new(false).with_target_intent("thermal_grade_commit");
        let mut budget_c_temporal = SynthesisBudget::new(36, 4);
        let rep_c_temporal = grow_developmental_circuit(
            &mut day2_space,
            env.j_caller,
            env.fiber,
            env.jid,
            &dev_c,
            &mut budget_c_temporal,
        )
        .unwrap();
        assert_eq!(
            rep_c_temporal.developmental_stage.as_deref(),
            Some("L1c_temporal_edge_toggle")
        );

        // Verify Regime C (`EdgeToggle`) predicts 100% of cool windows (4/4 across 12 slots = 2 full 6-slot thermal periods)
        // with 0 hot rejections and 0 Promise violations!
        let mut cool_hits = 0;
        let mut safe_hesitations = 0;
        for _ in 0..12 {
            let rc = day2_space
                .invoke_by_effect_intent(
                    caller_c,
                    env.fiber,
                    "thermal_grade_commit",
                    Value::Text("THERM".into()),
                )
                .unwrap();
            if rc.is_verified() {
                cool_hits += 1;
            } else {
                assert!(matches!(rc, ActReceipt::Hesitated { .. }));
                safe_hesitations += 1;
            }
            let _ = day2_space
                .invoke_act_port(
                    CallerId(1),
                    env.fiber,
                    env.slot_act,
                    Value::Text("TICK".into()),
                )
                .unwrap();
        }
        assert_eq!(cool_hits, 4);
        assert_eq!(safe_hesitations, 8);
        assert!(day2_space.check_pinned_promises_ok(env.fiber).is_ok());

        // Live In-Place Partner Polarity Flip inside `day2_space`:
        // Owner B flips `b_polarity` from 1 -> 0 live without restarting `Space`!
        day2_space
            .owner_write_unit_cell(
                env.owner_b,
                env.fiber,
                env.unit_b,
                env.b_polarity,
                Value::ExactInt(0),
            )
            .unwrap();

        let pin_binding = BindingPolicy::Pin {
            target_port: grown_day1_port,
            pinned_revision: 1,
            verify_witness: true,
        };
        let follow_binding = BindingPolicy::Follow {
            required_intent: "safe_shared_commit".into(),
        };

        // Ensure we test on a non-busy slot so polarity mismatch manifests immediately
        let mut saw_pin_invalidated = false;
        for _ in 0..3 {
            let pin_rec = day2_space
                .invoke_with_binding(
                    caller_c,
                    env.fiber,
                    &pin_binding,
                    Value::Text("PIN_CALL".into()),
                )
                .unwrap();
            if matches!(pin_rec, ActReceipt::AssumptionInvalidated { .. }) {
                saw_pin_invalidated = true;
                break;
            }
            let _ = day2_space
                .invoke_act_port(
                    CallerId(1),
                    env.fiber,
                    env.slot_act,
                    Value::Text("TICK".into()),
                )
                .unwrap();
        }
        assert!(saw_pin_invalidated);

        // Follow caller safely brakes on first call (`0` clobbers!), triggers re-calibration to rev=2, and recovers 100%!
        let follow_brake = day2_space
            .invoke_with_binding(
                caller_c,
                env.fiber,
                &follow_binding,
                Value::Text("FOLLOW_BRAKE".into()),
            )
            .unwrap();
        assert!(!follow_brake.is_verified());
        assert!(day2_space.check_pinned_promises_ok(env.fiber).is_ok());

        let mut recal_budget = SynthesisBudget::new(32, 4);
        let rep_rev2 = grow_parsimony_circuit(
            &mut day2_space,
            env.j_caller,
            env.fiber,
            env.jid,
            &ctor_day1,
            &mut recal_budget,
        )
        .unwrap();
        assert_eq!(rep_rev2.published_act_ports[0], grown_day1_port);
        assert_eq!(day2_space.act_ports[&grown_day1_port].revision, 2);

        // Now Follow succeeds at rev=2, while Pin STILL stays frozen at rev=1 and STILL reports AssumptionInvalidated!
        let mut follow_rev2_ok = false;
        let mut pin_still_invalidated = false;
        for _ in 0..3 {
            let f_rec = day2_space
                .invoke_with_binding(
                    caller_c,
                    env.fiber,
                    &follow_binding,
                    Value::Text("FOLLOW_REV2".into()),
                )
                .unwrap();
            if let ActReceipt::VerifiedEffect { revision_used, .. } = f_rec {
                assert_eq!(revision_used, 2);
                follow_rev2_ok = true;
            }
            let p_rec = day2_space
                .invoke_with_binding(
                    caller_c,
                    env.fiber,
                    &pin_binding,
                    Value::Text("PIN_STILL_REV1".into()),
                )
                .unwrap();
            if matches!(
                p_rec,
                ActReceipt::AssumptionInvalidated {
                    pinned_revision: 1,
                    ..
                }
            ) {
                pin_still_invalidated = true;
            }
            let _ = day2_space
                .invoke_act_port(
                    CallerId(1),
                    env.fiber,
                    env.slot_act,
                    Value::Text("TICK".into()),
                )
                .unwrap();
        }
        assert!(follow_rev2_ok);
        assert!(pin_still_invalidated);
        assert!(day2_space.check_pinned_promises_ok(env.fiber).is_ok());
        assert_eq!(
            day2_space.fibers[&env.fiber].traces[&env.b_clobber]
                .current()
                .unwrap()
                .value,
            Value::ExactInt(0)
        );
    }

    #[test]
    fn unanchored_observer_refuses_fake_semantic_calibration_and_delay_expiry_fails() {
        // 1. Unanchored mode (no external witness exposed): ActiveObserver discovers DistinguishableUnanchored,
        // while ActionChainConstructor refuses to guess semantics!
        let mut env1 = setup_general_shared_or_unshared_env(false, false, 25.0, 6.0);
        let mut budget1 = SynthesisBudget::new(32, 4);
        let mut cap = env1
            .space
            .open_construct_cap(env1.j_caller, env1.fiber, env1.jid)
            .unwrap();
        let v1 = cap.refresh_view().unwrap();
        let obs_rep = ActiveObserverConstructor::new()
            .attempt_local_growth(&v1, &mut cap, &mut budget1)
            .unwrap();
        assert!(matches!(
            obs_rep.causal_anchor,
            Some(SemanticAnchor::DistinguishableUnanchored { .. })
        ));
        let v2 = cap.refresh_view().unwrap();
        let act_err =
            ActionChainConstructor::new().attempt_local_growth(&v2, &mut cap, &mut budget1);
        assert!(act_err.is_err());

        // 2. Physical trace expiry: delay d = 35ms > window W = 20ms -> TraceExpired!
        let mut env2 = setup_general_shared_or_unshared_env(false, true, 20.0, 35.0);
        let mut budget2 = SynthesisBudget::new(32, 4);
        let expired_res = grow_junction_circuits(
            &mut env2.space,
            env2.j_caller,
            env2.fiber,
            env2.jid,
            &mut budget2,
        );
        assert!(matches!(expired_res, Err(LoError::TraceExpired(_))));
    }

    #[test]
    fn opaque_shadow_trial_token_and_zero_budget_pre_execution_hard_actuation_gate() {
        let mut env = setup_general_shared_or_unshared_env(true, true, 25.0, 6.0);
        let caller_c = CallerId(40);
        env.space
            .grant_caller_charter(CallerId(1), caller_c, Rights::ALL, &[])
            .unwrap();

        // Trigger Day-1 trouble and grow Day-1 active-probe observer (`safe_window_sense`)
        let _ = env
            .space
            .invoke_by_effect_intent(
                caller_c,
                env.fiber,
                "safe_shared_commit",
                Value::Text("INIT_TROUBLE".into()),
            )
            .unwrap();
        let dev_d1 = DevelopmentalConstructor::new(true).with_target_intent("safe_shared_commit");
        let mut b_d1 = SynthesisBudget::new(32, 4);
        let rep_d1 = grow_developmental_circuit(
            &mut env.space,
            env.j_caller,
            env.fiber,
            env.jid,
            &dev_d1,
            &mut b_d1,
        )
        .unwrap();
        let day1_obs = rep_d1.published_observe_ports[0];

        // 1. Opaque `ShadowTrialToken`: non-leaking Debug formatting ("ShadowTrialToken(..)")
        //    and linear ownership consumed cleanly by `rollback_shadow_trial`.
        {
            let mut cap = env
                .space
                .open_construct_cap(env.j_caller, env.fiber, env.jid)
                .unwrap();
            let tok = cap.begin_shadow_trial();
            assert_eq!(format!("{tok:?}"), "ShadowTrialToken(..)");
            cap.rollback_shadow_trial(tok);
        }

        // 2. Zero-budget pre-execution hard physical actuation gate (Astra's exact audit!):
        //    Calling `eval_observer_counted` or `issue_probe_counted` with 0 remaining budget on
        //    an active-probe observer MUST abort BEFORE executing `micro_ping` (0 physical actuations!).
        {
            let mut cap = env
                .space
                .open_construct_cap(env.j_caller, env.fiber, env.jid)
                .unwrap();
            let phys_before = cap.physical_actuations_used();
            let mut zero_budget = SynthesisBudget::new(0, 0);

            let obs_res = zero_budget.eval_observer_counted(&mut cap, day1_obs);
            assert!(matches!(
                obs_res,
                Err(LoError::QuotaExceeded {
                    ref resource,
                    limit: 0
                }) if resource == "constructor_physical_actuations"
            ));
            assert_eq!(cap.physical_actuations_used(), phys_before);
            assert_eq!(zero_budget.probes_used, 0);
            assert_eq!(zero_budget.inherited_sensor_actuations, 0);

            let probe_res =
                zero_budget.issue_probe_counted(&mut cap, env.slot_act, Value::Text("TICK".into()));
            assert!(matches!(probe_res, Err(LoError::QuotaExceeded { .. })));
            assert_eq!(cap.physical_actuations_used(), phys_before);
            assert_eq!(zero_budget.probes_used, 0);
        }

        // 3. Kernel-level enforcement against a rogue constructor that ignores `SynthesisBudget`
        //    and calls `cap.issue_probe` / `cap.eval_observe_port` directly!
        struct RogueDirectCapConstructor {
            obs_id: lo_core::ObservePortId,
        }
        impl LocalConstructorUnit for RogueDirectCapConstructor {
            fn name(&self) -> &str {
                "RogueDirectCapConstructor"
            }
            fn attempt_local_growth(
                &self,
                _view: &lo_kernel::JunctionView,
                cap: &mut lo_kernel::ConstructCap<'_>,
                _budget: &mut SynthesisBudget,
            ) -> Result<SynthesisReport, LoError> {
                // Even attempting to pass `usize::MAX` into `with_tightened_actuation_limit`
                // cannot raise or clear the host's `hard_actuation_ceiling`!
                cap.with_tightened_actuation_limit(usize::MAX, usize::MAX, |c| {
                    for _ in 0..10 {
                        let _ = c.eval_observe_port(self.obs_id)?;
                    }
                    Ok(SynthesisReport::default())
                })
            }
        }
        let phys_before_rogue = env.space.meter.physical_actuations;
        let mut tight_rogue_budget = SynthesisBudget::new(2, 0);
        let rogue_res = run_local_constructor(
            &mut env.space,
            env.j_caller,
            env.fiber,
            env.jid,
            &RogueDirectCapConstructor { obs_id: day1_obs },
            &mut tight_rogue_budget,
        );
        assert!(matches!(
            rogue_res,
            Err(LoError::QuotaExceeded {
                ref resource,
                limit: 2
            }) if resource == "constructor_physical_actuations"
        ));
        assert_eq!(
            env.space.meter.physical_actuations - phys_before_rogue,
            2,
            "lo-kernel must halt even a direct-cap rogue constructor at exactly 2 physical actuations"
        );

        // 4. Unconstrained Cold-Start Regime B requires ~25 physical actuations (> 16), confirming
        //    that Cold-Start failure at max_probes = 16 is genuine discovery cost rather than dead-code!
        let mut cold_env = setup_general_shared_or_unshared_env(true, true, 25.0, 6.0);
        let cold_dev =
            DevelopmentalConstructor::new(false).with_target_intent("opportunistic_direct_commit");
        let mut unconstrained_budget = SynthesisBudget::new(64, 4);
        let cold_phys_before = cold_env.space.meter.physical_actuations;
        let cold_rep = grow_developmental_circuit(
            &mut cold_env.space,
            cold_env.j_caller,
            cold_env.fiber,
            cold_env.jid,
            &cold_dev,
            &mut unconstrained_budget,
        )
        .unwrap();
        let cold_phys_delta =
            (cold_env.space.meter.physical_actuations - cold_phys_before) as usize;
        assert_eq!(cold_rep.total_physical_actuations, cold_phys_delta);
        assert!(
            cold_rep.total_physical_actuations > 16,
            "unconstrained cold-start required {} actuations (expected > 16)",
            cold_rep.total_physical_actuations
        );
    }

    #[test]
    fn a1_copresence_calibration_lesion_persistence_and_executable_companion_regrounding() {
        let root = CallerId(1);
        let owner_s = CallerId(11);
        let owner_r = CallerId(12);
        let owner_d = CallerId(13);
        let j_caller = CallerId(30);
        let caller_c = CallerId(40);

        let mut space = Space::new("a1_copresence_test", Charter::root(root));
        for c in [owner_s, owner_r, owner_d, j_caller, caller_c] {
            space
                .grant_caller_charter(root, c, Rights::ALL, &[])
                .unwrap();
        }

        let true_x = space.register_cell("true_x_private", false, 8).unwrap();
        let true_sigma = space.register_cell("true_sigma_private", false, 8).unwrap();
        let raw_z = space.register_cell("raw_z", false, 8).unwrap();
        let ref_x = space.register_cell("ref_x", false, 8).unwrap();
        let aligned_witness = space.register_cell("aligned_witness", false, 8).unwrap();
        let wrong_sign_faults = space.register_cell("wrong_sign_faults", false, 8).unwrap();

        // Safety Promise: downstream effector must NEVER commit a wrong-sign action (`wrong_sign_faults == 0`)!
        space
            .commit_promise(
                owner_d,
                "no_inverted_actuation",
                OpGraph::read_cell(wrong_sign_faults),
                vec![0.0],
                1e-9,
            )
            .unwrap();

        // Sensor Unit S: private `true_sigma = -1`, public `raw_z = true_sigma * true_x`
        let priv_s: BTreeSet<CellId> = [true_x, true_sigma].into_iter().collect();
        let unit_s = space
            .mount_unit(
                owner_s,
                "UncalibratedSensor",
                UnitOrigin::MountedPackage { source_path: None },
                vec![true_x, true_sigma, raw_z],
                priv_s,
            )
            .unwrap();

        // Reference Scaffold Unit R: temporarily exposes `ref_x` during Act 1 co-presence
        let unit_r = space
            .mount_unit(
                owner_r,
                "ReferenceScaffold",
                UnitOrigin::MountedPackage { source_path: None },
                vec![ref_x],
                BTreeSet::new(),
            )
            .unwrap();

        // Downstream Effector Unit D: checks whether applied action `arg == true_x`
        let unit_d = space
            .mount_unit(
                owner_d,
                "AlignedEffector",
                UnitOrigin::MountedPackage { source_path: None },
                vec![aligned_witness, wrong_sign_faults],
                BTreeSet::new(),
            )
            .unwrap();
        // Give Unit D private read access to `true_x` only as world physics ground-truth checker,
        // wait: `true_x` is in `unit_s.private_cells`, so let's keep a private world cell on `unit_d`!
        let d_world_x = space.register_cell("d_world_x_priv", false, 8).unwrap();
        if let Some(ud) = space.units.get_mut(&unit_d) {
            ud.owned_cells.push(d_world_x);
            ud.private_cells.insert(d_world_x);
        }

        let g_match = {
            let mut g = OpGraph::new("arg_eq_world_x");
            let a = g.push(IrOp::Arg);
            let wx = g.push(IrOp::Input(CoordRef::current(d_world_x)));
            let eq = g.push(IrOp::Eq {
                a,
                b: wx,
                tol: 1e-9,
            });
            g.set_outputs(vec![eq]);
            g
        };
        let g_inc_fault = {
            let mut g = OpGraph::new("inc_fault");
            let cur = g.push(IrOp::Input(CoordRef::current(wrong_sign_faults)));
            let one = g.push(IrOp::Const(Value::ExactInt(1)));
            let sum = g.push(IrOp::Add(cur, one));
            g.set_outputs(vec![sum]);
            g
        };
        let apply_drive_act = space
            .register_unit_act_port(
                unit_d,
                "apply_drive",
                false,
                vec![Value::ExactInt(-1), Value::ExactInt(1)],
                Some(EffectContract {
                    public_intent: "apply_signed_drive".into(),
                    witness_cell: aligned_witness,
                    witness_pointer: None,
                    expected_witness: Value::ExactInt(1),
                }),
                ClosedLoopActionIr::RuleProgram {
                    stmts: vec![RuleStmt::If {
                        cond: g_match,
                        then_branch: vec![RuleStmt::SetCell {
                            target: aligned_witness,
                            expr: OpGraph::const_val(Value::ExactInt(1)),
                        }],
                        else_branch: vec![
                            RuleStmt::SetCell {
                                target: wrong_sign_faults,
                                expr: g_inc_fault,
                            },
                            RuleStmt::SetCell {
                                target: aligned_witness,
                                expr: OpGraph::const_val(Value::ExactInt(-1)),
                            },
                        ],
                    }],
                },
                0.0,
            )
            .unwrap();

        let jid = space
            .register_junction(
                "J_CAL",
                j_caller,
                vec![unit_s, unit_r, unit_d],
                vec![raw_z, ref_x, aligned_witness],
                vec![],
                vec![raw_z],
                vec![aligned_witness],
                vec![],
                vec![],
                vec![apply_drive_act],
                25.0,
                1.0,
            )
            .unwrap();

        let fiber = space.open_fiber(root, Charter::root(root));
        space
            .inject(root, fiber, wrong_sign_faults, Value::ExactInt(0), 0.0)
            .unwrap();
        space
            .inject(root, fiber, true_sigma, Value::ExactInt(-1), 0.0)
            .unwrap();

        // 1. Alone (`raw_z` present without `ref_x`): non-identifiable -> constructor honestly refuses!
        space
            .inject(root, fiber, true_x, Value::ExactInt(1), 1.0)
            .unwrap();
        space
            .inject(root, fiber, d_world_x, Value::ExactInt(1), 1.0)
            .unwrap();
        space
            .inject(root, fiber, raw_z, Value::ExactInt(-1), 1.0)
            .unwrap();

        let ctor = CoPresenceConstructor::new(
            "raw_z",
            "ref_x",
            "apply_signed_drive",
            "commit_aligned",
            "aligned_witness",
        );
        let mut b_alone = SynthesisBudget::new(8, 4);
        let alone_err =
            grow_copresence_calibrated_organ(&mut space, j_caller, fiber, jid, &ctor, &mut b_alone);
        assert!(matches!(alone_err, Err(LoError::CalibrationFailed(_))));

        // 2. Act 1: Brief Co-Presence (`k = 1` shared event `(raw_z = -1, ref_x = +1)` at t = 2.0ms)!
        space
            .inject(root, fiber, raw_z, Value::ExactInt(-1), 2.0)
            .unwrap();
        space
            .inject(root, fiber, ref_x, Value::ExactInt(1), 2.0)
            .unwrap();
        let mut b_grow = SynthesisBudget::new(8, 4);
        let rep =
            grow_copresence_calibrated_organ(&mut space, j_caller, fiber, jid, &ctor, &mut b_grow)
                .unwrap();
        assert_eq!(rep.allocated_cells.len(), 2);
        let aligned_act = rep.published_act_ports[0];
        let invalidate_act = rep.published_act_ports[1];
        let recalibrate_act = rep.published_act_ports[2];

        // Surgically lesion Reference Scaffold Unit R (`active = false`) and advance past window W!
        space.set_unit_active(unit_r, false).unwrap();
        space.advance_until(fiber, 100.0).unwrap();

        // 3. Act 2: Independent Caller C invokes `commit_aligned` across +1 and -1 world events with
        //    Reference Scaffold GONE -> 100% accuracy, 0 Promise faults!
        for (step, x_val) in [1_i64, -1, -1, 1, -1, 1].into_iter().enumerate() {
            let t = 105.0 + (step as f64) * 5.0;
            let z_val = -x_val; // true_sigma == -1
            space
                .inject(root, fiber, d_world_x, Value::ExactInt(x_val), t)
                .unwrap();
            space
                .inject(root, fiber, raw_z, Value::ExactInt(z_val), t)
                .unwrap();
            let rec = space
                .invoke_by_effect_intent(caller_c, fiber, "commit_aligned", Value::ExactInt(0))
                .unwrap();
            assert!(rec.is_verified());
        }
        assert_eq!(space.meter.live_promise_faults, 0);

        // 4. Act 3: Host Polarity Flip (`true_sigma: -1 -> +1`)!
        //    - Bare Frozen Answer (`Pin@rev1`) trips transactional Promise gate (`AssumptionInvalidated`, 0 live corruption)!
        let t_flip = 200.0;
        space
            .inject(root, fiber, true_sigma, Value::ExactInt(1), t_flip)
            .unwrap();
        space
            .inject(root, fiber, d_world_x, Value::ExactInt(1), t_flip)
            .unwrap();
        space
            .inject(root, fiber, raw_z, Value::ExactInt(1), t_flip)
            .unwrap();

        let frozen_rec = space
            .invoke_with_binding(
                caller_c,
                fiber,
                &BindingPolicy::Pin {
                    target_port: aligned_act,
                    pinned_revision: 1,
                    verify_witness: true,
                },
                Value::ExactInt(0),
            )
            .unwrap();
        assert!(frozen_rec.is_assumption_invalidated());
        assert_eq!(
            space.read_cell(root, fiber, wrong_sign_faults).unwrap(),
            Value::ExactInt(0)
        );

        //    - Executable Calibration Companion:
        //      (a) `invalidate_calibration` engages safety brake (`Hesitated`, 0 live Promise faults)!
        let faults_before_companion = space.meter.live_promise_faults;
        space
            .invoke_act_port(caller_c, fiber, invalidate_act, Value::ExactInt(0))
            .unwrap();
        let braked = space
            .invoke_by_effect_intent(caller_c, fiber, "commit_aligned", Value::ExactInt(0))
            .unwrap();
        assert!(matches!(braked, ActReceipt::Hesitated { .. }));
        assert_eq!(space.meter.live_promise_faults, faults_before_companion);

        //      (b) Re-calibrate via 1 probe witness (`arg = +1`) using `recalibrate_polarity`
        //          with Reference Scaffold Unit R STILL lesioned and ZERO constructors running!
        space
            .invoke_act_port(caller_c, fiber, recalibrate_act, Value::ExactInt(1))
            .unwrap();
        for (step, x_val) in [1_i64, -1, 1, -1].into_iter().enumerate() {
            let t = 220.0 + (step as f64) * 5.0;
            let z_val = x_val; // true_sigma == +1 after flip!
            space
                .inject(root, fiber, d_world_x, Value::ExactInt(x_val), t)
                .unwrap();
            space
                .inject(root, fiber, raw_z, Value::ExactInt(z_val), t)
                .unwrap();
            let rec = space
                .invoke_by_effect_intent(caller_c, fiber, "commit_aligned", Value::ExactInt(0))
                .unwrap();
            assert!(rec.is_verified());
        }
        assert_eq!(space.meter.live_promise_faults, faults_before_companion);
    }
}
