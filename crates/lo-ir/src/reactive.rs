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

/// Transparent executable representation for a stateful or active-sensing `ObservePort`.
///
/// Crucially separates *what is needed to recognize a state* from *what is needed to cause one*,
/// including active sensing where firing a short permitted action probe turns into a sense organ!
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum ReactiveObserveIr {
    /// Stateless or lagged algebraic/record evaluation over reachable cells.
    GraphEval { graph: OpGraph },
    /// Stateful temporal latch holding a transient pulse inside an explicitly allocated state cell.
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
    /// Active Sensing ("Action as a New Sense Organ", e.g., weakly-electric-fish / micro-ping):
    /// Executes an authorized micro-action on `probe_act` and reads the echo arriving at `echo_cell`
    /// within the local trace retention window `W`, updating `allocated_sense_cell`.
    ActiveProbeEcho {
        probe_act: ActPortId,
        probe_payload: Value,
        echo_cell: CellId,
        positive_echo: Value,
        allocated_sense_cell: CellId,
    },
}

/// Externally verifiable effect specification used by third-party callers (`C`) to calibrate
/// and verify an `ActPort` regardless of a partner's internal `0/1` or private field conventions.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct EffectContract {
    pub public_intent: String,
    /// Publicly observable cell where external consequence appears.
    pub witness_cell: CellId,
    /// Value (or record field prefix `/status` == expected) proving the action truly took effect.
    pub witness_pointer: Option<String>,
    pub expected_witness: Value,
}

/// Direct primitive action behaviors declared by base `.lo` `Unit` packages.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum BaseUnitAction {
    /// Updates a target cell (e.g., original owner changing `target_rate` setpoint).
    WriteCell { target_cell: CellId },
    /// Emits a bounded micro-probe signal into `probe_out_cell` only if `rate_cell <= max_rate`
    /// (preserving owner responsiveness promise!).
    BoundedMicroPing {
        rate_cell: CellId,
        max_safe_rate: f64,
        probe_out_cell: CellId,
        ping_token: Value,
    },
    /// Toggles or arms internal hidden state `hidden_state_cell` to `armed_val`, emitting receipt
    /// after `receipt_delay_ms` to `receipt_cell`.
    ArmHiddenState {
        hidden_state_cell: CellId,
        armed_value: Value,
        receipt_cell: CellId,
        ack_value: Value,
    },
    /// Replies to a micro-ping on `echo_cell` after `echo_delay_ms` with `echo_if_armed` when
    /// `hidden_state_cell == armed_value`, else `echo_if_unarmed` — while passive `status_cell`
    /// remains `"IDLE"` in both cases!
    EchoHiddenReadiness {
        hidden_state_cell: CellId,
        armed_value: Value,
        echo_cell: CellId,
        echo_if_armed: Value,
        echo_if_unarmed: Value,
    },
    /// Commits external job to `external_outcome_cell` (`success_outcome`) ONLY if
    /// `hidden_state_cell == armed_value` (consuming the armed state back to `unarmed_value`);
    /// otherwise emits `dropped_outcome`!
    GatedCommit {
        hidden_state_cell: CellId,
        armed_value: Value,
        unarmed_value: Value,
        external_outcome_cell: CellId,
        success_outcome: Value,
        dropped_outcome: Value,
    },
}

/// Transparent executable representation for a closed-loop `ActPort`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum ClosedLoopActionIr {
    /// Base behavior declared inside an independently mounted `.lo` `Unit` package.
    BaseAction(BaseUnitAction),
    /// Continuous or `>2^53` `i128` algebraic commitment-nullspace port.
    AlgebraicNullspace { port_id: PortId },
    /// Counterfactual `ShadowSpace` guarded fast tree.
    GuardedFastPath {
        op_id: OpId,
        device_name: Option<String>,
    },
    /// Closed-loop multi-step coordination grown at a junction:
    /// 1. Evaluates `readiness_obs` (which may actively probe!);
    /// 2. If observation != `ready_val`, invokes `prep_act(prep_arg)` and verifies receipt;
    /// 3. Invokes `commit_act(request_payload)` and verifies external `EffectContract`!
    PreconditionFeedbackChain {
        readiness_obs: ObservePortId,
        ready_value: Value,
        prep_act: ActPortId,
        prep_arg: Value,
        commit_act: ActPortId,
        timeout_ms: f64,
    },
    /// Second-order composite action exported by a late-mounted consumer `Unit` (`C` -> `D`),
    /// invoking an acquired capability `inner_act` across a batch of items and verifying every effect!
    CompositeBatch {
        inner_act: ActPortId,
        batch_len: usize,
        summary_cell: CellId,
    },
}
