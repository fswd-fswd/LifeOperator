use lo_core::{ActPortId, CellId, ObservePortId, OpId, PortId, Value};
use serde::{Deserialize, Serialize};

use crate::graph::OpGraph;

/// Public meaning / anchoring status of an `ObservePort`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum SemanticAnchor {
    /// Grounded in an externally checkable consequence or shared protocol predicate.
    Anchored {
        public_concept: String,
        true_witness_outcome: Value,
        false_witness_outcome: Value,
    },
    /// Reliably separates future dynamics locally, but has no shared external label yet
    /// (open for human naming or downstream calibration).
    DistinguishableUnanchored { separation_gain: f64 },
}

/// Transparent executable representation for a passive, memory-latched, active-probing,
/// or exapted `ObservePort`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum ReactiveObserveIr {
    /// Stateless or lagged algebraic/record evaluation over reachable cells.
    GraphEval { graph: OpGraph },
    /// Parsimony Level 1: Stateful temporal latch holding an earlier transient signal inside an
    /// explicitly allocated local memory cell (`0` active probes at runtime).
    TemporalLatch {
        trigger_cell: CellId,
        set_when_equals: Value,
        clear_cell: CellId,
        clear_when_equals: Value,
        allocated_latch_cell: CellId,
    },
    /// Stateful relative-order detector (`first` observed before `second` within active trace window).
    EventOrder {
        cell_a: CellId,
        val_a: Value,
        cell_b: CellId,
        val_b: Value,
        allocated_order_cell: CellId,
    },
    /// Parsimony Level 2: Active Sensing ("Action as a New Sense Organ").
    /// Fires an authorized non-destructive micro-action on `probe_act`, stores the raw arriving
    /// echo inside `raw_echo_tap_cell` (enabling future exaptation by later programs!), and writes
    /// `1` if the echo matches `positive_echoes` else `0` into `allocated_sense_cell`.
    ActiveProbeEcho {
        probe_act: ActPortId,
        probe_payload: Value,
        echo_cell: CellId,
        raw_echo_tap_cell: CellId,
        positive_echoes: Vec<Value>,
        allocated_sense_cell: CellId,
    },
    /// Exapted observer grown on Day 2+ by tapping directly into an existing active-probe organ's
    /// intermediate `raw_echo_tap_cell` to extract a finer distinction without re-discovering
    /// safe non-destructive probe actions from scratch!
    TapExaptation {
        upstream_obs: ObservePortId,
        raw_echo_tap_cell: CellId,
        positive_echoes: Vec<Value>,
        allocated_sense_cell: CellId,
    },
    /// Hierarchical Stateful Composition (`EdgeToggle` / 1-bit edge-triggered T-flip-flop):
    /// Evaluates `upstream_obs`; whenever `upstream_obs` transitions from `edge_from` to `edge_to`
    /// (compared against `allocated_prev_cell`), toggles the 1-bit internal state cell
    /// `allocated_toggle_cell` (`0 <-> 1`). Outputs `1` iff `upstream == pass_upstream` AND
    /// `allocated_toggle_cell == active_phase` (else `0`), written into `allocated_sense_cell`.
    EdgeToggle {
        upstream_obs: ObservePortId,
        pass_upstream: Value,
        edge_from: Value,
        edge_to: Value,
        active_phase: i64,
        allocated_prev_cell: CellId,
        allocated_toggle_cell: CellId,
        allocated_sense_cell: CellId,
    },
}

/// Externally verifiable effect specification used by third-party callers to verify, pin, or
/// follow an `ActPort` regardless of a partner's private internal encoding.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct EffectContract {
    pub public_intent: String,
    pub witness_cell: CellId,
    pub witness_pointer: Option<String>,
    pub expected_witness: Value,
}

/// Explicit cross-unit dependency & evolution policy (`pin` vs `follow`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum BindingPolicy {
    /// "Keep running the exact audited revision I inspected" (zero self-modification).
    /// When `verify_witness` is true, checks the port's `EffectContract` after execution and
    /// immediately raises `ActReceipt::AssumptionInvalidated` if the external partner drifted!
    Pin {
        target_port: ActPortId,
        pinned_revision: u64,
        verify_witness: bool,
    },
    /// "Keep this real-world effect true" — follows the latest verified revision for
    /// `required_intent`, safely braking (`Hesitate`) and re-calibrating in `ShadowSpace` if
    /// the partner changes.
    Follow { required_intent: String },
}

/// Select a label, an outgoing neighborhood, or an incoming neighborhood.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum FieldAxis {
    Label,
    From,
    Into,
}

/// Domain-agnostic target-machine statement executed inside `.lo` `act` and `on_signal` handlers.
///
/// Notice: zero demo-specific opcodes (`ArmHiddenState`, `GatedCommit`, etc.) exist in the IR.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum RuleStmt {
    /// Allocate or reopen the field at an owned cell.
    OpenField {
        target: CellId,
    },
    /// Replace this unit's slot. An empty relation withdraws the slot.
    Support {
        field: OpGraph,
        slot: OpGraph,
        label: OpGraph,
        pairs: OpGraph,
    },
    /// Follow one predicate into an owned result cell until detached.
    Watch {
        target: CellId,
        field: OpGraph,
        axis: FieldAxis,
        key: OpGraph,
    },
    Unwatch {
        target: CellId,
    },
    /// Allocate a receiver at runtime. Captures are evaluated once, in the creating frame.
    Form {
        target: CellId,
        once: bool,
        captures: Vec<(String, OpGraph)>,
        body: Vec<RuleStmt>,
    },
    /// Address a receiver by value, optionally passing another receiver as a return path.
    Post {
        port: OpGraph,
        payload: OpGraph,
        reply: Option<OpGraph>,
        delay_ms: f64,
    },
    /// Only the receiver's defining unit may retire it.
    Retire {
        port: OpGraph,
    },
    /// Evaluates `expr` and writes `target` immediately.
    SetCell {
        target: CellId,
        expr: OpGraph,
    },
    /// Evaluates `expr` now and schedules physical delivery to `target` after `delay_ms`.
    EmitDelayed {
        target: CellId,
        expr: OpGraph,
        delay_ms: f64,
    },
    /// Conditional branch (`Bool(true)` or nonzero numeric scalar).
    If {
        cond: OpGraph,
        then_branch: Vec<RuleStmt>,
        else_branch: Vec<RuleStmt>,
    },
    /// Local governance brake: halts execution with `ActReceipt::Hesitated` before mutating state
    /// if `cond` evaluates to true.
    HesitateIf {
        cond: OpGraph,
        reason: String,
    },
    /// Invokes a bound port under explicit `Pin` or `Follow` semantics.
    InvokeBound {
        binding: BindingPolicy,
        arg_expr: OpGraph,
    },
    /// Bounded loop (`count` iterations).
    Repeat {
        count: usize,
        body: Vec<RuleStmt>,
    },
}

/// Resident event-driven handler triggered whenever a non-ignored value lands on `watch_cell`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SignalTrigger {
    pub name: String,
    pub watch_cell: CellId,
    pub ignore_values: Vec<Value>,
    pub program: Vec<RuleStmt>,
}

/// Transparent executable representation for a first-class `ActPort`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum ClosedLoopActionIr {
    /// General `.lo` statement program (covers all user-authored actions and composite batches).
    RuleProgram { stmts: Vec<RuleStmt> },
    /// Parsimony Level 0: Zero-sensor open-loop calibrated sequence (`0` state cells, `~5` ops).
    /// Selected automatically when open-loop actuation satisfies `EffectContract` across all
    /// states without violating any co-resident `Promise`.
    OpenLoopCalibratedSequence {
        prep_act: Option<(ActPortId, Value)>,
        commit_act: ActPortId,
    },
    /// Parsimony Level 1 / Level 2 safe-window guarded action sequence (`1` boolean `ObservePort`
    /// plus `1` intermediate `raw_echo_tap_cell` when backed by `ActiveProbeEcho`).
    ///
    /// Evaluates `window_obs`; if it does NOT match `pass_value`, immediately brakes with
    /// `ActReceipt::Hesitated` (zero `prep_act`, zero `commit_act`, zero clobbering of co-resident
    /// owners!). When `window_obs == pass_value`, runs optional `prep_act` followed by `commit_act`.
    GuardedActionSequence {
        window_obs: ObservePortId,
        pass_value: Value,
        known_busy_echoes: Vec<Value>,
        prep_act: Option<(ActPortId, Value)>,
        commit_act: ActPortId,
    },
    /// Parsimony Level 1 / Level 2: State-respecting closed-loop feedback chain.
    /// - If `busy_avoid_obs == Some((obs, busy_val))` senses `busy_val`, immediately returns
    ///   `ActReceipt::Hesitated` so a co-resident owner's in-flight work is NEVER clobbered!
    /// - If `readiness_obs != ready_value`, runs `prep_act(prep_arg)` and re-verifies readiness.
    /// - Executes `commit_act(arg)` and verifies `EffectContract`.
    PreconditionFeedbackChain {
        busy_avoid_obs: Option<(ObservePortId, Value)>,
        readiness_obs: ObservePortId,
        ready_value: Value,
        prep_act: Option<(ActPortId, Value)>,
        commit_act: ActPortId,
        timeout_ms: f64,
    },
    /// Continuous or `>2^53` `i128` algebraic commitment-nullspace port (`ker(J_P)`).
    AlgebraicNullspace { port_id: PortId },
    /// Counterfactual `ShadowSpace` guarded fast tree surviving `TutorSession::detach`.
    GuardedFastPath {
        op_id: OpId,
        device_name: Option<String>,
    },
}
