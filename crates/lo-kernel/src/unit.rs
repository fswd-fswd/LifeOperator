use std::collections::{BTreeMap, BTreeSet};

use lo_core::{ActPortId, CallerId, CellId, JunctionId, ObservePortId, PromiseId, UnitId, Value};
use lo_ir::{ClosedLoopActionIr, EffectContract, ReactiveObserveIr, SemanticAnchor, SignalTrigger};
use serde::{Deserialize, Serialize};

/// Provenance of how a `Unit` came into existence inside `Space`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum UnitOrigin {
    /// Mounted from an independently authored `.lo` package or host module.
    MountedPackage { source_path: Option<String> },
    /// Autonomously grown across authority boundaries at a contact junction.
    GrownAtJunction {
        junction: JunctionId,
        parent_units: Vec<UnitId>,
        constructor_name: String,
    },
}

/// Directed structural dependency link between `Unit`s.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DependencyLink {
    pub provider_unit: UnitId,
    pub via_observe_port: Option<ObservePortId>,
    pub via_act_port: Option<ActPortId>,
    pub relation: String,
}

/// First-class runtime entity in LifeOperator `v0.3+`.
///
/// Separates **Authority Boundaries** (`owner`, `private_cells`) from **Functional Organ Boundaries**
/// (`GrownAtJunction` units spanning across independent packages via public ports and local state).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Unit {
    pub id: UnitId,
    pub name: String,
    pub owner: CallerId,
    pub origin: UnitOrigin,
    pub active: bool,
    pub owned_cells: Vec<CellId>,
    pub private_cells: BTreeSet<CellId>,
    pub signal_triggers: Vec<SignalTrigger>,
    pub observe_ports: Vec<ObservePortId>,
    pub act_ports: Vec<ActPortId>,
    pub promises_upheld: Vec<PromiseId>,
    pub responsiveness_promises: Vec<PromiseId>,
    pub dependencies: Vec<DependencyLink>,
}

/// First-class observation port exported by a `Unit`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ObservePort {
    pub id: ObservePortId,
    pub unit_id: UnitId,
    pub name: String,
    pub revision: u64,
    pub anchor: SemanticAnchor,
    pub body: ReactiveObserveIr,
    /// Optional intermediate raw-echo tap cell exposed by an active-probe organ so Day-2+ programs
    /// can branch finer distinctions without re-searching safe probe actions from scratch.
    pub raw_tap_cell: Option<CellId>,
    pub invocations: u64,
}

/// First-class action port exported by a `Unit`, supporting explicit `Pin` (frozen revision +
/// witness assumption check) and `Follow` (live re-calibrated revision) semantics.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ActPort {
    pub id: ActPortId,
    pub unit_id: UnitId,
    pub name: String,
    pub revision: u64,
    /// Immutable historical snapshots of earlier revisions (`rev -> ClosedLoopActionIr`) so
    /// `BindingPolicy::Pin` callers never experience silent code mutation.
    pub pinned_revisions: BTreeMap<u64, ClosedLoopActionIr>,
    pub is_probe_safe: bool,
    pub accepted_args_hint: Vec<Value>,
    pub effect_contract: Option<EffectContract>,
    pub body: ClosedLoopActionIr,
    pub delivery_delay_ms: f64,
    pub invocations: u64,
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
        revision_used: u64,
        witness_cell: CellId,
        evidence: Value,
        elapsed_ms: f64,
        ops_charged: u64,
    },
    Hesitated {
        ticket: u64,
        reason: String,
    },
    /// Raised by `BindingPolicy::Pin` when the pinned code ran unchanged, but the external partner
    /// violated the expected witness assumption (preventing silent inverted results!).
    AssumptionInvalidated {
        pinned_port: ActPortId,
        pinned_revision: u64,
        observed_witness: Value,
        expected_witness: Value,
    },
    /// Raised when a live action trips the kernel's transactional `Promise` gate:
    /// `FiberState` mutations are atomically rolled back before commit (`0` damage to co-resident
    /// owners), while charging `meter.live_promise_faults += 1`.
    PromiseFault {
        ticket: u64,
        violated_promise: PromiseId,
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

    pub fn is_assumption_invalidated(&self) -> bool {
        matches!(self, ActReceipt::AssumptionInvalidated { .. })
    }

    pub fn is_promise_fault(&self) -> bool {
        matches!(self, ActReceipt::PromiseFault { .. })
    }
}

/// Dynamic responsiveness commitment ensuring an original owner can actively change targets and
/// observe faithful tracking without interference from newly grown circuits.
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
