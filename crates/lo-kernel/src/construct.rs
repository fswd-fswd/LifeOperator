use std::collections::BTreeMap;

use lo_core::{
    ActPortId, CallerId, CellId, FiberId, JunctionId, LoError, ObservePortId, TraceSample, UnitId,
    Value,
};
use lo_ir::{ClosedLoopActionIr, EffectContract, ReactiveObserveIr, SemanticAnchor};
use serde::{Deserialize, Serialize};

use crate::scheduler::{DownwardFeedbackSample, JunctionEncounter};
use crate::snapshot::SpaceSnapshot;
use crate::space::Space;

/// Public-only summary of an `ObservePort` visible inside a `JunctionView`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PublicObservePortSummary {
    pub id: ObservePortId,
    pub unit_id: UnitId,
    pub name: String,
    pub anchor: SemanticAnchor,
    pub raw_tap_cell: Option<CellId>,
}

/// Public-only summary of an `ActPort` visible inside a `JunctionView`.
///
/// `ClosedLoopActionIr` / `RuleStmt` internals are intentionally omitted so constructors cannot
/// peek at a neighbor `Unit`'s private implementation or `0/1` encoding.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PublicActPortSummary {
    pub id: ActPortId,
    pub unit_id: UnitId,
    pub name: String,
    pub revision: u64,
    pub is_probe_safe: bool,
    pub accepted_args_hint: Vec<Value>,
    pub effect_contract: Option<EffectContract>,
}

/// Strictly local, non-omniscient snapshot of a `Junction` at `now_ms`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct JunctionView {
    pub junction_id: JunctionId,
    pub junction_name: String,
    pub member_units: Vec<UnitId>,
    pub now_ms: f64,
    pub trace_window_ms: f64,
    pub frustration_count: u64,
    pub remaining_state_quota: usize,
    pub cell_names: BTreeMap<CellId, String>,
    pub passive_status_cells: Vec<CellId>,
    pub stimulus_cells: Vec<CellId>,
    pub outcome_cells: Vec<CellId>,
    pub allocated_state_cells: Vec<CellId>,
    pub intermediate_tap_cells: Vec<CellId>,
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
    pub surviving_stimuli: Vec<(CellId, TraceSample)>,
    pub arrived_cells: Vec<(CellId, Value)>,
    /// True if executing this exploratory trial violated any pinned `Promise` in the sandbox!
    pub violated_promise: bool,
}

/// Opaque linear checkpoint token returned by [`ConstructCap::begin_shadow_trial`].
///
/// Wrapping [`SpaceSnapshot`] in a private field (without `Clone`, `Serialize`, or field-printing
/// `Debug`) guarantees at compile time that external constructors cannot inspect private neighbor
/// cells or global `Space` internals via shadow-trial checkpoints.
#[must_use = "a ShadowTrialToken must be passed to `ConstructCap::rollback_shadow_trial`"]
pub struct ShadowTrialToken(pub(crate) SpaceSnapshot);

impl std::fmt::Debug for ShadowTrialToken {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("ShadowTrialToken(..)")
    }
}

/// Capability-attenuated construction handle scoped strictly to `(FiberId, JunctionId)`.
///
/// Fields are module-private to `lo-kernel` so external constructors can never extract `&mut Space`.
pub struct ConstructCap<'a> {
    pub(crate) space: &'a mut Space,
    pub(crate) caller: CallerId,
    pub(crate) fiber: FiberId,
    pub(crate) junction_id: JunctionId,
    pub(crate) hard_actuation_ceiling: Option<(u64, u64)>,
}

impl<'a> ConstructCap<'a> {
    pub fn junction_id(&self) -> JunctionId {
        self.junction_id
    }

    pub fn caller(&self) -> CallerId {
        self.caller
    }

    /// Total base physical `ActPort` actuations executed so far on the underlying `Space`
    /// (including active probes triggered inside inherited `ObservePort` evaluations).
    pub fn physical_actuations_used(&self) -> u64 {
        self.space.meter.physical_actuations
    }

    /// Returns the currently active kernel-enforced pre-execution physical actuation ceiling
    /// `(max_meter_value, reported_budget_limit)`, if any.
    pub fn actuation_ceiling(&self) -> Option<(u64, u64)> {
        self.space.active_actuation_ceiling
    }

    /// Executes `f` under a temporary physical actuation sub-limit (`sub_remaining` above the
    /// current `physical_actuations_used()` meter), **monotonically intersecting** (`min`) with any
    /// host-installed `hard_actuation_ceiling` or outer scope ceiling and restoring the outer
    /// ceiling upon return.
    ///
    /// Because `ConstructCap` exposes no method to clear or raise an outer ceiling, even an
    /// untrusted third-party Rust `LocalConstructorUnit` cannot widen or bypass the host's quota.
    pub fn with_tightened_actuation_limit<R>(
        &mut self,
        sub_remaining: usize,
        reported_limit: usize,
        f: impl FnOnce(&mut Self) -> R,
    ) -> R {
        let prev = self.space.active_actuation_ceiling;
        let requested = (
            self.space
                .meter
                .physical_actuations
                .saturating_add(sub_remaining as u64),
            reported_limit as u64,
        );
        let min_pair = |a: (u64, u64), b: (u64, u64)| if a.0 <= b.0 { a } else { b };
        let outer = match (self.hard_actuation_ceiling, prev) {
            (Some(h), Some(p)) => Some(min_pair(h, p)),
            (Some(h), None) => Some(h),
            (None, Some(p)) => Some(p),
            (None, None) => None,
        };
        let effective = match outer {
            Some(o) => min_pair(o, requested),
            None => requested,
        };
        self.space.active_actuation_ceiling = Some(effective);
        let out = f(self);
        self.space.active_actuation_ceiling = outer;
        out
    }

    pub fn refresh_view(&mut self) -> Result<JunctionView, LoError> {
        self.space
            .build_junction_view(self.caller, self.fiber, self.junction_id)
    }

    /// Takes an isolated, opaque `ShadowSpace` checkpoint token so exploratory candidate actions
    /// (such as Parsimony Level-0 open-loop trials) can be tested for `Promise` violations and
    /// rolled back cleanly without ever corrupting live co-resident owners' state or leaking
    /// private neighbor cells to the constructor.
    pub fn begin_shadow_trial(&mut self) -> ShadowTrialToken {
        let snap = self.space.checkpoint();
        self.space.shadow_trial_depth += 1;
        ShadowTrialToken(snap)
    }

    /// Restores the pre-trial checkpoint while preserving accumulated `adaptation_ops`,
    /// `shadow_probes`, `physical_actuations`, and any active actuation ceiling.
    pub fn rollback_shadow_trial(&mut self, token: ShadowTrialToken) {
        let adapt_ops = self.space.meter.adaptation_ops;
        let probes = self.space.meter.shadow_probes + 1;
        let phys_acts = self.space.meter.physical_actuations;
        let ceiling = self.space.active_actuation_ceiling;
        self.space.restore_checkpoint(token.0);
        self.space.meter.adaptation_ops = adapt_ops;
        self.space.meter.shadow_probes = probes;
        self.space.meter.physical_actuations = phys_acts;
        self.space.active_actuation_ceiling = ceiling;
    }

    pub fn alloc_local_state(
        &mut self,
        label: &str,
        initial_value: Value,
        expose_as_tap: bool,
    ) -> Result<CellId, LoError> {
        self.space.junction_alloc_local_state(
            self.caller,
            self.fiber,
            self.junction_id,
            label,
            initial_value,
            expose_as_tap,
        )
    }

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

    pub fn eval_observe_port(&mut self, obs_id: ObservePortId) -> Result<Value, LoError> {
        self.space
            .junction_eval_observe_port(self.caller, self.fiber, self.junction_id, obs_id)
    }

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

    /// Publishes a newly grown `ActPort` (or increments `revision` on an existing grown `ActPort`
    /// with matching `port_name`, preserving `pinned_revisions` for `Pin` callers while updating
    /// `Follow` callers!).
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

impl Drop for ConstructCap<'_> {
    fn drop(&mut self) {
        self.space.shadow_trial_depth = 0;
        self.space.active_actuation_ceiling = None;
    }
}
