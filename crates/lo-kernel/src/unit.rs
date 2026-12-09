use std::collections::BTreeSet;

use lo_core::{ActPortId, CallerId, CellId, JunctionId, ObservePortId, PromiseId, UnitId, Value};
use lo_ir::{ClosedLoopActionIr, EffectContract, ReactiveObserveIr, SemanticAnchor};
use serde::{Deserialize, Serialize};

/// Provenance of how a `Unit` came into existence inside `Space`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum UnitOrigin {
    /// Mounted from an independently authored `.lo` package or host module.
    MountedPackage { source_path: Option<String> },
    /// Autonomously grown at a contact junction between existing `Unit`s.
    GrownAtJunction {
        junction: JunctionId,
        parent_units: Vec<UnitId>,
        constructor_name: String,
    },
}

/// Directed structural dependency link between `Unit`s (enabling cross-scale inheritance audits
/// and downward usage-pressure propagation).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DependencyLink {
    pub provider_unit: UnitId,
    pub via_observe_port: Option<ObservePortId>,
    pub via_act_port: Option<ActPortId>,
    pub relation: String,
}

/// First-class runtime entity in LifeOperator `v0.2+`.
///
/// Crucially, an independently authored `.lo` package (`Unit A`, `Unit B`, `Unit C`, `Unit D`)
/// and a circuit autonomously grown at a contact junction (`J_AB`) are the **exact same**
/// runtime object (`Unit`), allowing grown circuits to be bound, composed, audited, or
/// surgically lesioned without special-case host glue.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Unit {
    pub id: UnitId,
    pub name: String,
    pub owner: CallerId,
    pub origin: UnitOrigin,
    /// If set to `false` via `Space::lesion_unit`, this `Unit`'s ports become inactive while
    /// leaving all neighbor and consumer `Unit`s untouched (used for Surgical Lesion falsification).
    pub active: bool,
    pub owned_cells: Vec<CellId>,
    /// Internal cells encapsulated inside this `Unit` (e.g., `Unit B`'s hidden readiness bit).
    /// Private cells are invisible to `JunctionView` and external constructors.
    pub private_cells: BTreeSet<CellId>,
    pub observe_ports: Vec<ObservePortId>,
    pub act_ports: Vec<ActPortId>,
    pub promises_upheld: Vec<PromiseId>,
    pub responsiveness_promises: Vec<PromiseId>,
    pub dependencies: Vec<DependencyLink>,
}

/// First-class observation port exported by a `Unit` (either passive/stateful or active-probing).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ObservePort {
    pub id: ObservePortId,
    pub unit_id: UnitId,
    pub name: String,
    pub anchor: SemanticAnchor,
    pub body: ReactiveObserveIr,
    pub invocations: u64,
}

/// First-class closed-loop or base action port exported by a `Unit`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ActPort {
    pub id: ActPortId,
    pub unit_id: UnitId,
    pub name: String,
    /// True if this action is declared safe for bounded exploratory probing at a contact junction.
    pub is_probe_safe: bool,
    /// Candidate argument values advertised on the public interface (e.g. `[0, 1]` or `["PING"]`),
    /// without revealing internal state semantics.
    pub accepted_args_hint: Vec<Value>,
    pub effect_contract: Option<EffectContract>,
    pub body: ClosedLoopActionIr,
    /// Physical transport / actuation delay before receipts or echoes arrive on public cells.
    pub delivery_delay_ms: f64,
    pub invocations: u64,
    /// Count of invocations by upper-layer consumers that hesitated or missed their effect contract
    /// (providing downward usage pressure back into the junction).
    pub downward_misses: u64,
}

/// Structured outcome receipt returned by invoking an `ActPort`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum ActReceipt {
    Accepted {
        ticket: u64,
        elapsed_ms: f64,
    },
    VerifiedEffect {
        ticket: u64,
        witness_cell: CellId,
        evidence: Value,
        elapsed_ms: f64,
        ops_charged: u64,
    },
    Hesitated {
        ticket: u64,
        reason: String,
    },
    Failed {
        reason: String,
    },
}

impl ActReceipt {
    pub fn is_verified(&self) -> bool {
        matches!(self, ActReceipt::VerifiedEffect { .. })
    }
}

/// Dynamic responsiveness commitment: guarantees that `owner` can actively vary targets via
/// `setpoint_act` across `test_setpoints` and still observe `readout_cell` track each target
/// within `tolerance` inside `max_settling_ms` (preventing grown circuits from satisfying
/// invariants merely by freezing or jamming a parent `Unit`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ResponsivenessPromise {
    pub id: PromiseId,
    pub unit_id: UnitId,
    pub owner: CallerId,
    pub name: String,
    pub setpoint_act: ActPortId,
    pub readout_cell: CellId,
    pub test_setpoints: Vec<Value>,
    pub max_settling_ms: f64,
    pub tolerance: f64,
}
