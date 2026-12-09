use lo_core::{ActPortId, CellId, LoError, ObservePortId, Value};
use lo_ir::SemanticAnchor;
use lo_kernel::{ConstructCap, JunctionView, ProbeObservation};
use serde::{Deserialize, Serialize};

/// Bounded exploratory resource budget for local circuit growth at a `Junction`.
///
/// Enforces a single unified, kernel-gated physical actuation ceiling (`max_probes`): both direct
/// exploratory trials (`issue_probe_counted`) and physical probes triggered indirectly inside
/// inherited `ObservePort` evaluations (`eval_observer_counted`) install a pre-execution ceiling
/// in `lo-kernel` and charge every executed base `MountedPackage` actuation against
/// `probes_used = exploratory_trials + inherited_sensor_actuations`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SynthesisBudget {
    pub max_probes: usize,
    pub probes_used: usize,
    pub exploratory_trials: usize,
    pub inherited_sensor_actuations: usize,
    pub max_state_cells: usize,
    pub state_cells_allocated: usize,
}

impl SynthesisBudget {
    pub fn new(max_probes: usize, max_state_cells: usize) -> Self {
        Self {
            max_probes,
            probes_used: 0,
            exploratory_trials: 0,
            inherited_sensor_actuations: 0,
            max_state_cells,
            state_cells_allocated: 0,
        }
    }

    pub fn consume_probe(&mut self) -> Result<(), LoError> {
        if self.probes_used >= self.max_probes {
            return Err(LoError::QuotaExceeded {
                resource: "constructor_physical_actuations".into(),
                limit: self.max_probes as u64,
            });
        }
        self.probes_used += 1;
        self.exploratory_trials += 1;
        Ok(())
    }

    /// Issues an exploratory `ActPort` probe under a kernel-enforced pre-execution actuation
    /// ceiling, charging the exact delta of executed base `MountedPackage` actuations to
    /// `exploratory_trials` and `probes_used`. When remaining budget is `0`, `0` physical
    /// actuations are emitted.
    pub fn issue_probe_counted(
        &mut self,
        cap: &mut ConstructCap<'_>,
        act_port: ActPortId,
        payload: Value,
    ) -> Result<ProbeObservation, LoError> {
        let rem = self.max_probes.saturating_sub(self.probes_used);
        if rem == 0 {
            return Err(LoError::QuotaExceeded {
                resource: "constructor_physical_actuations".into(),
                limit: self.max_probes as u64,
            });
        }
        let prev_ceiling = cap.actuation_ceiling();
        let phys_before = cap.physical_actuations_used();
        let local_ceiling = (
            phys_before.saturating_add(rem as u64),
            self.max_probes as u64,
        );
        let effective = match prev_ceiling {
            Some((c, l)) if c <= local_ceiling.0 => (c, l),
            _ => local_ceiling,
        };
        cap.set_raw_actuation_ceiling(Some(effective));
        let res = cap.issue_probe(act_port, payload);
        cap.set_raw_actuation_ceiling(prev_ceiling);
        let delta = cap.physical_actuations_used().saturating_sub(phys_before) as usize;
        if delta > 0 {
            self.probes_used += delta;
            self.exploratory_trials += delta;
        }
        res
    }

    /// Evaluates an existing `ObservePort` under a kernel-enforced pre-execution actuation ceiling,
    /// charging any underlying base `ActPort` physical actuations (such as active `micro_ping`
    /// pulses) to `inherited_sensor_actuations` and `probes_used`. When remaining budget is `0`
    /// and the observer requires a physical actuation, `lo-kernel` aborts **before** executing the
    /// probe (`0` physical actuations emitted).
    pub fn eval_observer_counted(
        &mut self,
        cap: &mut ConstructCap<'_>,
        obs_id: ObservePortId,
    ) -> Result<Value, LoError> {
        let rem = self.max_probes.saturating_sub(self.probes_used);
        let prev_ceiling = cap.actuation_ceiling();
        let phys_before = cap.physical_actuations_used();
        let local_ceiling = (
            phys_before.saturating_add(rem as u64),
            self.max_probes as u64,
        );
        let effective = match prev_ceiling {
            Some((c, l)) if c <= local_ceiling.0 => (c, l),
            _ => local_ceiling,
        };
        cap.set_raw_actuation_ceiling(Some(effective));
        let res = cap.eval_observe_port(obs_id);
        cap.set_raw_actuation_ceiling(prev_ceiling);
        let delta = cap.physical_actuations_used().saturating_sub(phys_before) as usize;
        if delta > 0 {
            self.probes_used += delta;
            self.inherited_sensor_actuations += delta;
        }
        let val = res?;
        if self.probes_used > self.max_probes {
            return Err(LoError::QuotaExceeded {
                resource: "constructor_physical_actuations".into(),
                limit: self.max_probes as u64,
            });
        }
        Ok(val)
    }

    pub fn consume_state_cell(&mut self) -> Result<(), LoError> {
        if self.state_cells_allocated >= self.max_state_cells {
            return Err(LoError::QuotaExceeded {
                resource: "constructor_state_cells".into(),
                limit: self.max_state_cells as u64,
            });
        }
        self.state_cells_allocated += 1;
        Ok(())
    }
}

/// Auditable report describing what a `LocalConstructorUnit` grew at a `Junction`, including a
/// transparent two-column breakdown of physical actuations (`exploratory_trials` +
/// `inherited_sensor_actuations` = `total_physical_actuations`).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct SynthesisReport {
    pub constructor_name: String,
    /// Selected level on the Developmental / Parsimony Ladder:
    /// - `Some(0)`: zero-sensor open-loop sequence (`0` cells)
    /// - `Some(1)`: passive status / direct reuse / spatial tap / temporal edge toggle over existing sensor
    /// - `Some(2)`: de novo active probe sense organ + intermediate `raw_echo_tap`
    pub parsimony_level: Option<u8>,
    /// Fine-grained developmental stage tag (e.g. `"quiet"`, `"L0_open_loop"`, `"L1a_direct_reuse"`,
    /// `"L1b_spatial_tap"`, `"L1c_temporal_edge_toggle"`, `"L2_active_probe"`).
    pub developmental_stage: Option<String>,
    pub allocated_cells: Vec<CellId>,
    pub published_observe_ports: Vec<ObservePortId>,
    pub published_act_ports: Vec<ActPortId>,
    /// Unified total physical actuations consumed (`exploratory_trials + inherited_sensor_actuations`).
    pub probes_issued: usize,
    pub exploratory_trials: usize,
    pub inherited_sensor_actuations: usize,
    pub total_physical_actuations: usize,
    pub causal_anchor: Option<SemanticAnchor>,
    pub notes: Vec<String>,
}

impl SynthesisReport {
    pub fn record_budget_delta(
        &mut self,
        budget: &SynthesisBudget,
        probes_before: usize,
        exp_before: usize,
        inh_before: usize,
    ) {
        let total = budget.probes_used.saturating_sub(probes_before);
        self.probes_issued = total;
        self.exploratory_trials = budget.exploratory_trials.saturating_sub(exp_before);
        self.inherited_sensor_actuations = budget
            .inherited_sensor_actuations
            .saturating_sub(inh_before);
        self.total_physical_actuations = total;
    }
}

/// Strict zero-omniscience constructor interface.
///
/// Notice that `attempt_local_growth` receives **only** an attenuated `JunctionView` and a
/// capability-checked `ConstructCap<'_>` — never `&Space` or `&mut Space`.
pub trait LocalConstructorUnit {
    fn name(&self) -> &str;

    fn attempt_local_growth(
        &self,
        view: &JunctionView,
        cap: &mut ConstructCap<'_>,
        budget: &mut SynthesisBudget,
    ) -> Result<SynthesisReport, LoError>;
}
