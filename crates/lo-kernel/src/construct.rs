use std::collections::BTreeMap;

use lo_core::{
    ActPortId, CallerId, CellId, FiberId, JunctionId, LoError, ObservePortId, TraceSample, UnitId,
    Value,
};
use lo_ir::{ClosedLoopActionIr, EffectContract, ReactiveObserveIr, SemanticAnchor};
use serde::{Deserialize, Serialize};

use crate::scheduler::{DownwardFeedbackSample, JunctionEncounter};
use crate::space::Space;

/// Public-only summary of an `ObservePort` visible inside a `JunctionView`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PublicObservePortSummary {
    pub id: ObservePortId,
    pub unit_id: UnitId,
    pub name: String,
    pub anchor: SemanticAnchor,
}

/// Public-only summary of an `ActPort` visible inside a `JunctionView`.
///
/// Notice what is **absent**: `ClosedLoopActionIr` / `BaseUnitAction` is intentionally omitted so
/// constructors cannot inspect a neighbor `Unit`'s private implementation or `0/1` encoding!
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PublicActPortSummary {
    pub id: ActPortId,
    pub unit_id: UnitId,
    pub name: String,
    pub is_probe_safe: bool,
    pub accepted_args_hint: Vec<Value>,
    pub effect_contract: Option<EffectContract>,
}

/// Strictly local, non-omniscient snapshot of a `Junction` at `now_ms`.
///
/// Contains **no** reference to `Space`, **no** private or `Sealed` cells, and **no** expired
/// trace samples (`age > trace_window_ms`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct JunctionView {
    pub junction_id: JunctionId,
    pub junction_name: String,
    pub member_units: Vec<UnitId>,
    pub now_ms: f64,
    pub trace_window_ms: f64,
    pub remaining_state_quota: usize,
    pub cell_names: BTreeMap<CellId, String>,
    pub passive_status_cells: Vec<CellId>,
    pub stimulus_cells: Vec<CellId>,
    pub outcome_cells: Vec<CellId>,
    pub allocated_state_cells: Vec<CellId>,
    /// Un-evicted local trace samples (`now_ms - sample.timestamp_ms <= trace_window_ms`).
    pub visible_traces: BTreeMap<CellId, Vec<TraceSample>>,
    pub encounters: Vec<JunctionEncounter>,
    pub downward_feedback: Vec<DownwardFeedbackSample>,
    pub available_observe_ports: Vec<PublicObservePortSummary>,
    pub available_act_ports: Vec<PublicActPortSummary>,
}

/// Local observation returned after issuing a permitted action or micro-probe via `ConstructCap`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ProbeObservation {
    pub emitted_at_ms: f64,
    pub settled_at_ms: f64,
    /// Un-evicted stimulus samples still alive in `stimulus_cells` at `settled_at_ms`.
    /// Empty if `transport_delay_ms > trace_window_ms` (physical trace expiry!).
    pub surviving_stimuli: Vec<(CellId, TraceSample)>,
    /// Newly arrived samples observed on `visible_cells` during `(emitted_at_ms, settled_at_ms]`.
    pub arrived_cells: Vec<(CellId, Value)>,
}

/// Capability-attenuated construction handle scoped strictly to a single `(FiberId, JunctionId)`.
///
/// All fields are module-private to `lo-kernel` so external crates (`lo-constructors`, guest WASM
/// constructors, FFI plugins) can **never** extract `&mut Space` or bypass locality checks.
pub struct ConstructCap<'a> {
    pub(crate) space: &'a mut Space,
    pub(crate) caller: CallerId,
    pub(crate) fiber: FiberId,
    pub(crate) junction_id: JunctionId,
}

impl<'a> ConstructCap<'a> {
    pub fn junction_id(&self) -> JunctionId {
        self.junction_id
    }

    pub fn caller(&self) -> CallerId {
        self.caller
    }

    /// Re-Builds a fresh, non-omniscient `JunctionView` at the fiber's current virtual clock.
    pub fn refresh_view(&mut self) -> Result<JunctionView, LoError> {
        self.space
            .build_junction_view(self.caller, self.fiber, self.junction_id)
    }

    /// Allocates 1 persistent state cell inside this `Junction`, subject to `Rights::CONSTRUCT`
    /// and `Quota::max_junction_state_allocs`.
    pub fn alloc_local_state(
        &mut self,
        label: &str,
        initial_value: Value,
    ) -> Result<CellId, LoError> {
        self.space.junction_alloc_local_state(
            self.caller,
            self.fiber,
            self.junction_id,
            label,
            initial_value,
        )
    }

    /// Issues an authorized action or micro-probe on `act_port` (which must belong to this
    /// junction's `callable_acts`), advances physical transport time on `fiber` (triggering real
    /// trace window eviction!), and returns only the locally visible surviving stimuli and arrivals.
    pub fn issue_probe(
        &mut self,
        act_port: ActPortId,
        payload: Value,
    ) -> Result<ProbeObservation, LoError> {
        self.space.junction_issue_probe(
            self.caller,
            self.fiber,
            self.junction_id,
            act_port,
            payload,
        )
    }

    /// Evaluates a candidate or published `ObservePort` locally inside the junction (used to
    /// validate held-out episodes before or during action-chain synthesis).
    pub fn eval_observe_port(&mut self, obs_id: ObservePortId) -> Result<Value, LoError> {
        self.space
            .junction_eval_observe_port(self.caller, self.fiber, self.junction_id, obs_id)
    }

    /// Publishes a newly synthesized `ObservePort` onto this junction's grown `Unit` after
    /// verifying strict cell/port locality, static `Promise` invariants, and dynamic
    /// `ResponsivenessPromise`s.
    pub fn publish_observe_port(
        &mut self,
        constructor_name: &str,
        port_name: &str,
        anchor: SemanticAnchor,
        ir: ReactiveObserveIr,
    ) -> Result<ObservePortId, LoError> {
        self.space.junction_publish_observe_port(
            self.caller,
            self.fiber,
            self.junction_id,
            constructor_name,
            port_name,
            anchor,
            ir,
        )
    }

    /// Publishes a newly synthesized closed-loop `ActPort` onto this junction's grown `Unit` after
    /// verifying strict cell/port locality, static `Promise` invariants, and dynamic
    /// `ResponsivenessPromise`s.
    pub fn publish_act_port(
        &mut self,
        constructor_name: &str,
        port_name: &str,
        effect_contract: Option<EffectContract>,
        ir: ClosedLoopActionIr,
    ) -> Result<ActPortId, LoError> {
        self.space.junction_publish_act_port(
            self.caller,
            self.fiber,
            self.junction_id,
            constructor_name,
            port_name,
            effect_contract,
            ir,
        )
    }
}
