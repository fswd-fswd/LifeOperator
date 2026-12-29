//! Human-readable `.lo` decompiler for inspectable maintenance & Git freezing (`lifeop inspect / freeze`).
//!
//! Renders any runtime-grown or hand-mounted `ObservePort`, `ActPort`, `RuleStmt`, and `OpGraph`
//! as clean, deterministic `.lo` source text so engineers never face an opaque black box.

use std::collections::BTreeMap;

use lo_core::{ActPortId, CellId, ObservePortId, Value};

use crate::graph::{IrOp, NodeId, OpGraph};
use crate::reactive::{
    BindingPolicy, ClosedLoopActionIr, EffectContract, ReactiveObserveIr, RuleStmt, SignalTrigger,
};

pub struct SymbolTable {
    pub cells: BTreeMap<CellId, String>,
    pub obs_ports: BTreeMap<ObservePortId, String>,
    pub act_ports: BTreeMap<ActPortId, String>,
}

impl SymbolTable {
    pub fn cell(&self, id: CellId) -> String {
        self.cells
            .get(&id)
            .cloned()
            .unwrap_or_else(|| format!("cell_{}", id.0))
    }

    pub fn obs(&self, id: ObservePortId) -> String {
        self.obs_ports
            .get(&id)
            .cloned()
            .unwrap_or_else(|| format!("obs_{}", id.0))
    }

    pub fn act(&self, id: ActPortId) -> String {
        self.act_ports
            .get(&id)
            .cloned()
            .unwrap_or_else(|| format!("act_{}", id.0))
    }
}

pub fn format_value_lo(v: &Value) -> String {
    match v {
        Value::Unbound => "0".into(),
        Value::Bool(b) => b.to_string(),
        Value::ExactInt(n) => n.to_string(),
        Value::Float(x) => {
            if x.fract() == 0.0 {
                format!("{x:.1}")
            } else {
                format!("{x}")
            }
        }
        Value::Text(s) => format!("\"{s}\""),
        Value::Vector(xs) => format!("{xs:?}"),
        Value::Relation(r) => r.to_string(),
        Value::Field { .. } => "/* active field requires a snapshot */ Unbound".into(),
        Value::Record(m) => format!("{m:?}"),
        Value::Relay { .. } => "/* runtime relay requires a snapshot */ Unbound".into(),
        Value::Conflict { claims } => format!("\"CONFLICT_{}\"", claims.len()),
    }
}

pub fn render_graph_expr(g: &OpGraph, syms: &SymbolTable) -> String {
    let Some(&out) = g.outputs.first() else {
        return "0".into();
    };
    render_node(g, out, syms)
}

fn render_node(g: &OpGraph, nid: NodeId, syms: &SymbolTable) -> String {
    let Some(op) = g.nodes.get(nid.0) else {
        return "0".into();
    };
    match op {
        IrOp::Input(c) => {
            let base = syms.cell(c.cell);
            if c.lag == 0 {
                base
            } else {
                format!("{base}[-{}]", c.lag)
            }
        }
        IrOp::Arg => "arg".into(),
        IrOp::RecordGet { record, pointer } if matches!(g.nodes.get(record.0), Some(IrOp::Arg)) => {
            pointer.trim_start_matches('/').into()
        }
        IrOp::Const(v) => format_value_lo(v),
        IrOp::Relation { op, args } => {
            let inputs = args
                .iter()
                .map(|id| render_node(g, *id, syms))
                .collect::<Vec<_>>();
            format!("{}({})", op.name(), inputs.join(", "))
        }
        IrOp::Add(a, b) => format!(
            "({} + {})",
            render_node(g, *a, syms),
            render_node(g, *b, syms)
        ),
        IrOp::Sub(a, b) => format!(
            "({} - {})",
            render_node(g, *a, syms),
            render_node(g, *b, syms)
        ),
        IrOp::Mul(a, b) => format!(
            "({} * {})",
            render_node(g, *a, syms),
            render_node(g, *b, syms)
        ),
        IrOp::Scale(a, k) => format!("({k} * {})", render_node(g, *a, syms)),
        IrOp::Eq { a, b, .. } => {
            format!(
                "{} == {}",
                render_node(g, *a, syms),
                render_node(g, *b, syms)
            )
        }
        IrOp::Lt(a, b) => format!(
            "{} < {}",
            render_node(g, *a, syms),
            render_node(g, *b, syms)
        ),
        other => format!("/* {other:?} */ 0"),
    }
}

pub fn render_rule_stmts(stmts: &[RuleStmt], syms: &SymbolTable, indent: usize) -> String {
    let pad = " ".repeat(indent);
    let mut lines = Vec::new();
    for st in stmts {
        match st {
            RuleStmt::OpenField { target } => {
                lines.push(format!("{pad}open_field {}", syms.cell(*target)))
            }
            RuleStmt::Support {
                field,
                slot,
                label,
                pairs,
            } => lines.push(format!(
                "{pad}support {}({}, {}, {})",
                render_graph_expr(field, syms),
                render_graph_expr(slot, syms),
                render_graph_expr(label, syms),
                render_graph_expr(pairs, syms)
            )),
            RuleStmt::Watch {
                target,
                field,
                axis,
                key,
            } => lines.push(format!(
                "{pad}watch {} = {}{}({})",
                syms.cell(*target),
                render_graph_expr(field, syms),
                match axis {
                    crate::FieldAxis::Label => "",
                    crate::FieldAxis::From => " from",
                    crate::FieldAxis::Into => " into",
                },
                render_graph_expr(key, syms)
            )),
            RuleStmt::Unwatch { target } => {
                lines.push(format!("{pad}unwatch {}", syms.cell(*target)))
            }
            RuleStmt::Form {
                target,
                once,
                captures,
                body,
            } => {
                let life = if *once { " once" } else { "" };
                let bindings = captures
                    .iter()
                    .map(|(key, expr)| format!("{key} = {}", render_graph_expr(expr, syms)))
                    .collect::<Vec<_>>()
                    .join(", ");
                lines.push(format!(
                    "{pad}form {}{life} ({bindings}) {{",
                    syms.cell(*target)
                ));
                lines.push(render_rule_stmts(body, syms, indent + 2));
                lines.push(format!("{pad}}}"));
            }
            RuleStmt::Post {
                port,
                payload,
                reply,
                delay_ms,
            } => {
                let back = reply
                    .as_ref()
                    .map(|g| format!(" reply {}", render_graph_expr(g, syms)))
                    .unwrap_or_default();
                lines.push(format!(
                    "{pad}post {}({}){back} after {delay_ms}ms",
                    render_graph_expr(port, syms),
                    render_graph_expr(payload, syms)
                ));
            }
            RuleStmt::Retire { port } => {
                lines.push(format!("{pad}retire {}", render_graph_expr(port, syms)))
            }
            RuleStmt::SetCell { target, expr } => {
                lines.push(format!(
                    "{pad}set {} = {}",
                    syms.cell(*target),
                    render_graph_expr(expr, syms)
                ));
            }
            RuleStmt::EmitDelayed {
                target,
                expr,
                delay_ms,
            } => {
                lines.push(format!(
                    "{pad}emit {} = {} after {:.1}ms",
                    syms.cell(*target),
                    render_graph_expr(expr, syms),
                    delay_ms
                ));
            }
            RuleStmt::If {
                cond,
                then_branch,
                else_branch,
            } => {
                lines.push(format!("{pad}if {} {{", render_graph_expr(cond, syms)));
                lines.push(render_rule_stmts(then_branch, syms, indent + 2));
                if !else_branch.is_empty() {
                    lines.push(format!("{pad}}} else {{"));
                    lines.push(render_rule_stmts(else_branch, syms, indent + 2));
                }
                lines.push(format!("{pad}}}"));
            }
            RuleStmt::HesitateIf { cond, reason } => {
                lines.push(format!(
                    "{pad}hesitate_if {} \"{reason}\"",
                    render_graph_expr(cond, syms)
                ));
            }
            RuleStmt::InvokeBound { binding, arg_expr } => {
                let arg_s = render_graph_expr(arg_expr, syms);
                match binding {
                    BindingPolicy::Follow { required_intent } => {
                        lines.push(format!(
                            "{pad}invoke follow(\"{required_intent}\", {arg_s})"
                        ));
                    }
                    BindingPolicy::Pin {
                        target_port,
                        pinned_revision,
                        ..
                    } => {
                        lines.push(format!(
                            "{pad}invoke pin({}, rev = {pinned_revision}, {arg_s})",
                            syms.act(*target_port)
                        ));
                    }
                }
            }
            RuleStmt::Repeat { count, body } => {
                lines.push(format!("{pad}repeat {count} {{"));
                lines.push(render_rule_stmts(body, syms, indent + 2));
                lines.push(format!("{pad}}}"));
            }
        }
    }
    lines.join("\n")
}

pub fn render_signal_trigger(trig: &SignalTrigger, syms: &SymbolTable, indent: usize) -> String {
    let pad = " ".repeat(indent);
    let mut out = format!("{pad}on_signal {} {{\n", syms.cell(trig.watch_cell));
    out.push_str(&render_rule_stmts(&trig.program, syms, indent + 2));
    out.push_str(&format!("\n{pad}}}"));
    out
}

pub fn render_observe_ir_comment(name: &str, ir: &ReactiveObserveIr, syms: &SymbolTable) -> String {
    match ir {
        ReactiveObserveIr::GraphEval { graph } => {
            format!("  observe {name} = {}", render_graph_expr(graph, syms))
        }
        ReactiveObserveIr::TemporalLatch {
            trigger_cell,
            set_when_equals,
            clear_cell,
            clear_when_equals,
            allocated_latch_cell,
        } => format!(
            "  observe {name} temporal_latch(trigger = {}, set = {}, clear = {}, reset = {}, out = {})",
            syms.cell(*trigger_cell),
            format_value_lo(set_when_equals),
            syms.cell(*clear_cell),
            format_value_lo(clear_when_equals),
            syms.cell(*allocated_latch_cell),
        ),
        ReactiveObserveIr::EventOrder {
            cell_a,
            val_a,
            cell_b,
            val_b,
            allocated_order_cell,
        } => format!(
            "  observe {name} event_order(first_cell = {}, first_val = {}, second_cell = {}, second_val = {}, out = {})",
            syms.cell(*cell_a),
            format_value_lo(val_a),
            syms.cell(*cell_b),
            format_value_lo(val_b),
            syms.cell(*allocated_order_cell),
        ),
        ReactiveObserveIr::ActiveProbeEcho {
            probe_act,
            probe_payload,
            echo_cell,
            raw_echo_tap_cell,
            positive_echoes,
            allocated_sense_cell,
        } => {
            let pos: Vec<String> = positive_echoes.iter().map(format_value_lo).collect();
            format!(
                "  observe {name} active_probe(probe = {}, payload = {}, echo = {}, tap = {}, positive = [{}], out = {})",
                syms.act(*probe_act),
                format_value_lo(probe_payload),
                syms.cell(*echo_cell),
                syms.cell(*raw_echo_tap_cell),
                pos.join(", "),
                syms.cell(*allocated_sense_cell),
            )
        }
        ReactiveObserveIr::TapExaptation {
            upstream_obs,
            raw_echo_tap_cell,
            positive_echoes,
            allocated_sense_cell,
        } => {
            let pos: Vec<String> = positive_echoes.iter().map(format_value_lo).collect();
            format!(
                "  observe {name} tap_exapt(upstream = {}, tap = {}, positive = [{}], out = {})",
                syms.obs(*upstream_obs),
                syms.cell(*raw_echo_tap_cell),
                pos.join(", "),
                syms.cell(*allocated_sense_cell),
            )
        }
        ReactiveObserveIr::EdgeToggle {
            upstream_obs,
            pass_upstream,
            edge_from,
            edge_to,
            active_phase,
            allocated_prev_cell,
            allocated_toggle_cell,
            allocated_sense_cell,
        } => format!(
            "  observe {name} edge_toggle(upstream = {}, pass = {}, from = {}, to = {}, phase = {active_phase}, prev = {}, toggle = {}, out = {})",
            syms.obs(*upstream_obs),
            format_value_lo(pass_upstream),
            format_value_lo(edge_from),
            format_value_lo(edge_to),
            syms.cell(*allocated_prev_cell),
            syms.cell(*allocated_toggle_cell),
            syms.cell(*allocated_sense_cell),
        ),
    }
}

pub fn render_act_port_lo(
    name: &str,
    revision: u64,
    contract: Option<&EffectContract>,
    ir: &ClosedLoopActionIr,
    syms: &SymbolTable,
) -> String {
    let hdr = if let Some(ec) = contract {
        format!(
            "  act {name} (/* rev={revision} */ effect_intent = \"{}\", witness = {}, expected = {}) {{",
            ec.public_intent,
            syms.cell(ec.witness_cell),
            format_value_lo(&ec.expected_witness)
        )
    } else {
        format!("  act {name} (/* rev={revision} */) {{")
    };

    let body = match ir {
        ClosedLoopActionIr::RuleProgram { stmts } => render_rule_stmts(stmts, syms, 4),
        ClosedLoopActionIr::OpenLoopCalibratedSequence {
            prep_act,
            commit_act,
        } => {
            let mut lines = Vec::new();
            lines.push("    // [Parsimony L0: Zero-Sensor Open-Loop Calibrated Sequence]".into());
            if let Some((paid, parg)) = prep_act {
                lines.push(format!(
                    "    open_loop_sequence(prep = {}, prep_arg = {}, commit = {})",
                    syms.act(*paid),
                    format_value_lo(parg),
                    syms.act(*commit_act)
                ));
            } else {
                lines.push(format!(
                    "    open_loop_sequence(commit = {})",
                    syms.act(*commit_act)
                ));
            }
            lines.join("\n")
        }
        ClosedLoopActionIr::GuardedActionSequence {
            window_obs,
            pass_value,
            known_busy_echoes,
            prep_act,
            commit_act,
        } => {
            let busy_s: Vec<String> = known_busy_echoes.iter().map(format_value_lo).collect();
            let mut lines = Vec::new();
            lines.push("    // [Synthesized Safe-Window Guarded Action Sequence]".into());
            if let Some((paid, parg)) = prep_act {
                lines.push(format!(
                    "    guarded_sequence(obs = {}, pass = {}, busy = [{}], prep = {}, prep_arg = {}, commit = {})",
                    syms.obs(*window_obs),
                    format_value_lo(pass_value),
                    busy_s.join(", "),
                    syms.act(*paid),
                    format_value_lo(parg),
                    syms.act(*commit_act)
                ));
            } else {
                lines.push(format!(
                    "    guarded_sequence(obs = {}, pass = {}, busy = [{}], commit = {})",
                    syms.obs(*window_obs),
                    format_value_lo(pass_value),
                    busy_s.join(", "),
                    syms.act(*commit_act)
                ));
            }
            lines.join("\n")
        }
        ClosedLoopActionIr::PreconditionFeedbackChain {
            busy_avoid_obs,
            readiness_obs,
            ready_value,
            prep_act,
            commit_act,
            ..
        } => {
            let mut lines = Vec::new();
            lines.push(
                "    // [Synthesized Closed-Loop Precondition & Non-Clobbering Chain]".into(),
            );
            let busy_part = if let Some((bobs, bval)) = busy_avoid_obs {
                format!(
                    "busy_obs = {}, busy_val = {}, ",
                    syms.obs(*bobs),
                    format_value_lo(bval)
                )
            } else {
                String::new()
            };
            if let Some((paid, parg)) = prep_act {
                lines.push(format!(
                    "    precondition_chain({busy_part}obs = {}, ready = {}, prep = {}, prep_arg = {}, commit = {})",
                    syms.obs(*readiness_obs),
                    format_value_lo(ready_value),
                    syms.act(*paid),
                    format_value_lo(parg),
                    syms.act(*commit_act)
                ));
            } else {
                lines.push(format!(
                    "    precondition_chain({busy_part}obs = {}, ready = {}, commit = {})",
                    syms.obs(*readiness_obs),
                    format_value_lo(ready_value),
                    syms.act(*commit_act)
                ));
            }
            lines.join("\n")
        }
        ClosedLoopActionIr::AlgebraicNullspace { port_id } => {
            format!(
                "    // steer algebraic commitment-nullspace port_{}",
                port_id.0
            )
        }
        ClosedLoopActionIr::GuardedFastPath { op_id, .. } => {
            format!(
                "    // fire shadow-crystallized guarded tree op_{}",
                op_id.0
            )
        }
    };

    format!("{hdr}\n{body}\n  }}")
}
