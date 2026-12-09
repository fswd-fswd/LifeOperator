use lo_core::{ActPortId, CellId, LoError, ObservePortId};
use lo_ir::SemanticAnchor;
use lo_kernel::{ConstructCap, JunctionView};
use serde::{Deserialize, Serialize};

/// Bounded exploratory resource budget for local circuit growth at a `Junction`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SynthesisBudget {
    pub max_probes: usize,
    pub probes_used: usize,
    pub max_state_cells: usize,
    pub state_cells_allocated: usize,
}

impl SynthesisBudget {
    pub fn new(max_probes: usize, max_state_cells: usize) -> Self {
        Self {
            max_probes,
            probes_used: 0,
            max_state_cells,
            state_cells_allocated: 0,
        }
    }

    pub fn consume_probe(&mut self) -> Result<(), LoError> {
        if self.probes_used >= self.max_probes {
            return Err(LoError::QuotaExceeded {
                resource: "constructor_probes".into(),
                limit: self.max_probes as u64,
            });
        }
        self.probes_used += 1;
        Ok(())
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

/// Auditable report describing what a `LocalConstructorUnit` grew at a `Junction`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct SynthesisReport {
    pub constructor_name: String,
    /// Selected level on the Trouble-Driven Parsimony Ladder (`Some(0)` = zero-sensor open-loop,
    /// `Some(1)` = passive local trace latch, `Some(2)` = active probe sense organ + raw tap).
    pub parsimony_level: Option<u8>,
    pub allocated_cells: Vec<CellId>,
    pub published_observe_ports: Vec<ObservePortId>,
    pub published_act_ports: Vec<ActPortId>,
    pub probes_issued: usize,
    pub causal_anchor: Option<SemanticAnchor>,
    pub notes: Vec<String>,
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
