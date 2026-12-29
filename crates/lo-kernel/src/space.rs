use std::collections::{BTreeMap, BTreeSet};

use lo_core::{
    ActPortId, BudId, CallerId, CellId, Charter, FiberId, JunctionId, LoError, MeterLedger,
    ObservePortId, OpId, PortId, PromiseId, ProvenanceCone, Rights, SideEffectClass, TemporalTrace,
    UnitId, Value,
};
use lo_ir::{
    CoordRef, CrystallizedTree, DenseMat, GuardedEvalResult, IrEnv, OpGraph, SemanticAnchor,
};
use serde::{Deserialize, Serialize};

use crate::bud::BudPocket;
use crate::device::BoundaryDevice;
use crate::governance::{
    ActionDecision, CandidateDrive, GovernanceGate, HesitationReason, HesitationReport,
};
use crate::scheduler::{Junction, ScheduledMessage};
use crate::unit::{ActPort, ActReceipt, ObservePort, ResponsivenessPromise, Unit, UnitOrigin};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CellSpec {
    pub id: CellId,
    pub name: String,
    pub sealed: bool,
    pub trace_capacity: usize,
}

#[derive(Copy, Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Maturity {
    /// Human-authored exact skeleton rule (`kappa = infinity`).
    Rigid,
    /// Online plastic circuit updated locally along causal provenance.
    Plastic,
    /// Guarded fast operator crystallized from verified shadow exploration (survives Tutor detachment).
    Crystallized,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum OperatorBody {
    Graph(OpGraph),
    Guarded(CrystallizedTree),
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct OperatorEntry {
    pub id: OpId,
    pub name: String,
    pub owner: CallerId,
    pub maturity: Maturity,
    pub body: OperatorBody,
    pub output_cells: Vec<CellId>,
    pub promises_upheld: Vec<PromiseId>,
    pub invocations: u64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PromiseEntry {
    pub id: PromiseId,
    pub owner: CallerId,
    pub name: String,
    /// Graph evaluating residual vector `r(X)` which must equal `target_values` within `tolerance`.
    pub residual_graph: OpGraph,
    pub target_values: Vec<f64>,
    /// Optional bit-exact `i128` targets preserving integer commitments above `2^53`.
    pub exact_int_targets: Option<Vec<i128>>,
    pub tolerance: f64,
    pub pinned: bool,
}

/// An emergent sensing & control port condensed from the commitment nullspace `ker(J_P)`
/// (`J_P * v = 0, J_Y * v != 0`), enabling new callers to read and steer an organ without
/// breaking existing promises.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct EmergentPort {
    pub id: PortId,
    pub name: String,
    pub coords: Vec<CoordRef>,
    /// Unit tangent generator `v in ker(J_P)`.
    pub unit_direction: Vec<f64>,
    /// Optional integer-scaled generator (e.g. `[-2, -1, 0]`) for bit-exact integer lattice moves.
    pub integer_lattice_step: Option<Vec<i64>>,
    pub reference_point: Vec<f64>,
    pub singular_gain: f64,
    pub promises_preserved: Vec<PromiseId>,
}

/// Cached active-probe echo stored per `(FiberId, ObservePortId)` for concurrent active-`observe()`
/// echo-window arbitration without firing colliding duplicate physical probes.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct CachedActiveObserve {
    pub settled_at_ms: f64,
    pub non_observer_epoch_marker: u64,
    pub raw_echo: Value,
    pub sensed: Value,
}

/// Per-experience isolated dynamic wave state. Multiple concurrent `Fiber`s share slow
/// structural operators and promises with `0.0%` cross-fiber temporal trace leakage.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct FiberState {
    pub id: FiberId,
    pub owner: CallerId,
    pub charter: Charter,
    pub epoch: u64,
    /// Monotonic counter incremented whenever a non-observer-tap/sense cell is mutated, ensuring
    /// active-`observe()` echo caches invalidate immediately on any partner or world state write.
    #[serde(default)]
    pub non_observer_epoch: u64,
    pub clock_ms: f64,
    pub traces: BTreeMap<CellId, TemporalTrace>,
    pub pending_messages: Vec<ScheduledMessage>,
    /// Relay instances, including captures and lifecycle counters, travel with the fiber.
    #[serde(default, skip_serializing_if = "crate::relay::RelayBook::is_pristine")]
    pub relays: crate::relay::RelayBook,
    #[serde(default, skip_serializing_if = "crate::field::FieldBook::is_empty")]
    pub fields: crate::field::FieldBook,
    pub last_act_invoked: Option<(ActPortId, Value)>,
    /// Optional coalescing micro-window (in ms) for active-probe `ObservePort`s; `0.0` (default)
    /// coalesces only within explicit concurrent waves (`Space::eval_concurrent_observe_ports`).
    #[serde(default)]
    pub active_observe_coalesce_ms: f64,
    #[serde(default)]
    pub in_concurrent_observe_wave: bool,
    #[serde(default)]
    pub active_observe_cache: BTreeMap<ObservePortId, CachedActiveObserve>,
}

/// Structured audit & visualization trace event emitted by `Space` operations.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum TraceEvent {
    CellInjected {
        fiber: FiberId,
        cell: CellId,
        cell_name: String,
        value: Value,
        timestamp_ms: f64,
    },
    OperatorFired {
        fiber: FiberId,
        op: OpId,
        op_name: String,
        maturity: Maturity,
        outputs: Vec<(CellId, Value)>,
        tension: f64,
    },
    OperatorSideExit {
        fiber: FiberId,
        op: OpId,
        op_name: String,
        failed_fragment: String,
        observed: Value,
    },
    EmergentPortBorn {
        port: PortId,
        name: String,
        direction: Vec<f64>,
        singular_gain: f64,
        promises_preserved: Vec<PromiseId>,
    },
    EmergentPortSteered {
        fiber: FiberId,
        port: PortId,
        delta: f64,
        max_promise_residual: f64,
    },
    ShadowForked {
        parent_fiber: FiberId,
        caller: CallerId,
    },
    OperatorCrystallized {
        op: OpId,
        name: String,
        fragments: usize,
    },
    TutorDetached {
        tutor_name: String,
    },
    ActionEvaluated {
        fiber: FiberId,
        device: String,
        decision: ActionDecision,
    },
    CopyOnConflictForked {
        caller: CallerId,
        conflicting_promise: PromiseId,
        relaxed_in_fork: bool,
    },
    UnitMounted {
        unit: UnitId,
        name: String,
        origin: UnitOrigin,
    },
    JunctionAllocatedState {
        junction: JunctionId,
        cell: CellId,
        label: String,
    },
    ObservePortPublished {
        junction: JunctionId,
        unit: UnitId,
        port: ObservePortId,
        name: String,
        anchor: SemanticAnchor,
    },
    ActPortPublished {
        junction: JunctionId,
        unit: UnitId,
        port: ActPortId,
        name: String,
        public_intent: Option<String>,
    },
    ActPortInvoked {
        fiber: FiberId,
        caller: CallerId,
        port: ActPortId,
        port_name: String,
        arg: Value,
        receipt: ActReceipt,
    },
    UnitLesioned {
        unit: UnitId,
        name: String,
        active: bool,
    },
    ActiveObserveCoalesced {
        fiber: FiberId,
        caller: CallerId,
        port: ObservePortId,
        value: Value,
    },
    BudPocketOpened {
        bud: BudId,
        name: String,
        parent_units: Vec<UnitId>,
    },
    BudPocketPromoted {
        bud: BudId,
        applied_cells: usize,
        activated_units: Vec<UnitId>,
        retired_units: Vec<UnitId>,
    },
    BudPocketRejected {
        bud: BudId,
        violated_promise: PromiseId,
        residual: String,
    },
    BudPocketDiscarded {
        bud: BudId,
    },
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum SteerOutcome {
    Applied {
        new_coords: Vec<f64>,
        max_promise_residual: f64,
    },
    ConflictWithPromise {
        violated_promise: PromiseId,
        owner: CallerId,
        residual: f64,
    },
}

pub(crate) struct FiberIrView<'a> {
    pub(crate) fiber: &'a FiberState,
    pub(crate) cells: &'a BTreeMap<CellId, CellSpec>,
}

impl<'a> IrEnv for FiberIrView<'a> {
    fn read_coord(&self, coord: CoordRef) -> (Value, ProvenanceCone) {
        if !self.fiber.charter.facet.can_observe_cell(coord.cell) {
            return (Value::Unbound, ProvenanceCone::default());
        }
        let Some(trace) = self.fiber.traces.get(&coord.cell) else {
            return (Value::Unbound, ProvenanceCone::default());
        };
        let Some(sample) = trace.lag(coord.lag) else {
            return (Value::Unbound, ProvenanceCone::default());
        };
        let attenuated = self.fiber.charter.facet.attenuate_value(&sample.value);
        let projected = match &attenuated {
            Value::Vector(xs) if self.cells.get(&coord.cell).is_some() => {
                // Only extract component scalar if explicitly requested (`component > 0` or scalar tap)
                if coord.component < xs.len() && xs.len() > 1 {
                    Value::Float(xs[coord.component])
                } else {
                    attenuated
                }
            }
            _ => attenuated,
        };
        (projected, sample.provenance.clone())
    }
}

/// The central living runtime container managing persistent state cells, transparent operators,
/// promises, emergent ports, isolated fibers, shadow sandboxes, and boundary devices.
pub struct Space {
    pub name: String,
    pub charter: Charter,
    pub caller_charters: BTreeMap<CallerId, Charter>,
    pub cells: BTreeMap<CellId, CellSpec>,
    pub operators: BTreeMap<OpId, OperatorEntry>,
    pub promises: BTreeMap<PromiseId, PromiseEntry>,
    pub emergent_ports: BTreeMap<PortId, EmergentPort>,
    pub units: BTreeMap<UnitId, Unit>,
    pub observe_ports: BTreeMap<ObservePortId, ObservePort>,
    pub act_ports: BTreeMap<ActPortId, ActPort>,
    pub responsiveness_promises: BTreeMap<PromiseId, ResponsivenessPromise>,
    pub junctions: BTreeMap<JunctionId, Junction>,
    pub bud_pockets: BTreeMap<BudId, BudPocket>,
    pub fibers: BTreeMap<FiberId, FiberState>,
    pub devices: BTreeMap<String, Box<dyn BoundaryDevice>>,
    pub governance: GovernanceGate,
    pub meter: MeterLedger,
    pub event_log: Vec<TraceEvent>,
    /// Operators crystallized by an active `TutorSession` that has NOT yet been physically
    /// detached (`TutorSession::detach`). Invoking a tethered operator continues charging
    /// `meter.tutor_calls` until ownership of the Tutor is dropped.
    pub tethered_tutor_ops: BTreeSet<OpId>,
    pub is_shadow: bool,
    pub(crate) shadow_trial_depth: usize,
    pub(crate) live_tx_depth: usize,
    /// Optional kernel-enforced pre-execution ceiling `(max_physical_actuations_meter, reported_budget_limit)`
    /// active while a `ConstructCap` / `SynthesisBudget` operation is executing.
    pub(crate) active_actuation_ceiling: Option<(u64, u64)>,
    pub(crate) next_cell_id: u32,
    pub(crate) next_op_id: u32,
    pub(crate) next_promise_id: u32,
    pub(crate) next_port_id: u32,
    pub(crate) next_unit_id: u32,
    pub(crate) next_obs_port_id: u32,
    pub(crate) next_act_port_id: u32,
    pub(crate) next_junction_id: u32,
    pub(crate) next_bud_id: u32,
    pub(crate) next_msg_seq: u64,
    pub(crate) next_fiber_id: u64,
}

impl Space {
    pub fn new(name: impl Into<String>, charter: Charter) -> Self {
        let thresh = charter.hesitation_tension_threshold;
        let mut caller_charters = BTreeMap::new();
        caller_charters.insert(charter.owner, charter.clone());
        Self {
            name: name.into(),
            charter,
            caller_charters,
            cells: BTreeMap::new(),
            operators: BTreeMap::new(),
            promises: BTreeMap::new(),
            emergent_ports: BTreeMap::new(),
            units: BTreeMap::new(),
            observe_ports: BTreeMap::new(),
            act_ports: BTreeMap::new(),
            responsiveness_promises: BTreeMap::new(),
            junctions: BTreeMap::new(),
            bud_pockets: BTreeMap::new(),
            fibers: BTreeMap::new(),
            devices: BTreeMap::new(),
            governance: GovernanceGate::new(0.15, thresh.max(0.55)),
            meter: MeterLedger::default(),
            event_log: Vec::new(),
            tethered_tutor_ops: BTreeSet::new(),
            is_shadow: false,
            shadow_trial_depth: 0,
            live_tx_depth: 0,
            active_actuation_ceiling: None,
            next_cell_id: 0,
            next_op_id: 0,
            next_promise_id: 0,
            next_port_id: 0,
            next_unit_id: 0,
            next_obs_port_id: 0,
            next_act_port_id: 0,
            next_junction_id: 0,
            next_bud_id: 0,
            next_msg_seq: 1,
            next_fiber_id: 1,
        }
    }

    pub fn register_cell(
        &mut self,
        name: impl Into<String>,
        sealed: bool,
        trace_capacity: usize,
    ) -> Result<CellId, LoError> {
        if self.cells.len() >= self.charter.quota.max_cells {
            return Err(LoError::QuotaExceeded {
                resource: "cells".into(),
                limit: self.charter.quota.max_cells as u64,
            });
        }
        let id = CellId(self.next_cell_id);
        self.next_cell_id += 1;
        if sealed {
            self.charter.facet.sealed_cells.insert(id);
        }
        self.cells.insert(
            id,
            CellSpec {
                id,
                name: name.into(),
                sealed,
                trace_capacity: trace_capacity.max(1),
            },
        );
        for f in self.fibers.values_mut() {
            f.traces
                .insert(id, TemporalTrace::new(trace_capacity.max(1)));
            if sealed && f.owner != self.charter.owner {
                f.charter.facet.sealed_cells.insert(id);
            }
        }
        Ok(id)
    }

    pub fn register_device(&mut self, device: Box<dyn BoundaryDevice>) {
        self.devices.insert(device.name().to_string(), device);
    }

    /// Delegates a monotonically attenuated capability `Charter` from `granter` to `delegate`,
    /// automatically sealing all `Sealed` cells in this `Space`.
    pub fn grant_caller_charter(
        &mut self,
        granter: CallerId,
        delegate: CallerId,
        granted_rights: Rights,
        extra_sealed: &[CellId],
    ) -> Result<Charter, LoError> {
        let base = self
            .caller_charters
            .get(&granter)
            .ok_or(LoError::PermissionDenied {
                caller: granter,
                required: granted_rights,
                held: Rights::NONE,
            })?
            .clone();
        if !base.rights.contains(granted_rights) {
            return Err(LoError::PermissionDenied {
                caller: granter,
                required: granted_rights,
                held: base.rights,
            });
        }
        let mut all_sealed: Vec<CellId> = self
            .cells
            .values()
            .filter(|c| c.sealed)
            .map(|c| c.id)
            .collect();
        all_sealed.extend_from_slice(extra_sealed);
        let attenuated = base.attenuate(delegate, granted_rights, &all_sealed);
        self.caller_charters.insert(delegate, attenuated.clone());
        Ok(attenuated)
    }

    pub fn open_fiber(&mut self, caller: CallerId, charter: Charter) -> FiberId {
        self.caller_charters
            .entry(caller)
            .or_insert_with(|| charter.clone());
        let id = FiberId(self.next_fiber_id);
        self.next_fiber_id += 1;
        let mut traces = BTreeMap::new();
        for (cid, spec) in &self.cells {
            traces.insert(*cid, TemporalTrace::new(spec.trace_capacity));
        }
        self.fibers.insert(
            id,
            FiberState {
                id,
                owner: caller,
                charter,
                epoch: 0,
                non_observer_epoch: 0,
                clock_ms: 0.0,
                traces,
                pending_messages: Vec::new(),
                relays: Default::default(),
                fields: Default::default(),
                last_act_invoked: None,
                active_observe_coalesce_ms: 0.0,
                in_concurrent_observe_wave: false,
                active_observe_cache: BTreeMap::new(),
            },
        );
        id
    }

    /// Transfers an in-flight temporal experience (`Fiber`) from `from_caller` to `to_caller`
    /// with attenuated capability rights and automatic sealing of secret cells.
    pub fn handoff_fiber(
        &mut self,
        fiber: FiberId,
        from_caller: CallerId,
        to_caller: CallerId,
        granted_rights: Rights,
    ) -> Result<FiberId, LoError> {
        let f = self
            .fibers
            .get_mut(&fiber)
            .ok_or_else(|| LoError::NotFound(format!("{fiber}")))?;
        if f.owner != from_caller || !f.charter.rights.contains(Rights::HANDOFF) {
            return Err(LoError::PermissionDenied {
                caller: from_caller,
                required: Rights::HANDOFF,
                held: f.charter.rights,
            });
        }
        let sealed: Vec<CellId> = self
            .cells
            .values()
            .filter(|c| c.sealed)
            .map(|c| c.id)
            .collect();
        f.owner = to_caller;
        f.charter = f.charter.attenuate(to_caller, granted_rights, &sealed);
        self.caller_charters.insert(to_caller, f.charter.clone());
        self.meter.bytes_hops += (f.traces.len() as u64) * 16;
        Ok(fiber)
    }

    pub fn inject(
        &mut self,
        caller: CallerId,
        fiber: FiberId,
        cell: CellId,
        value: Value,
        timestamp_ms: f64,
    ) -> Result<(), LoError> {
        let spec = self
            .cells
            .get(&cell)
            .ok_or_else(|| LoError::NotFound(format!("{cell}")))?
            .clone();
        let f = self
            .fibers
            .get_mut(&fiber)
            .ok_or_else(|| LoError::NotFound(format!("{fiber}")))?;
        if !f.charter.rights.contains(Rights::INJECT) {
            return Err(LoError::PermissionDenied {
                caller,
                required: Rights::INJECT,
                held: f.charter.rights,
            });
        }
        if spec.sealed && caller != self.charter.owner {
            return Err(LoError::SealedCellAccess { caller, cell });
        }
        f.epoch += 1;
        f.non_observer_epoch += 1;
        let prov = ProvenanceCone::from_cell(cell, f.epoch);
        f.traces
            .entry(cell)
            .or_insert_with(|| TemporalTrace::new(spec.trace_capacity))
            .push(timestamp_ms, value.clone(), prov);

        self.meter.bytes_hops += 16;
        self.event_log.push(TraceEvent::CellInjected {
            fiber,
            cell,
            cell_name: spec.name,
            value,
            timestamp_ms,
        });
        Ok(())
    }

    pub fn read_cell(
        &self,
        caller: CallerId,
        fiber: FiberId,
        cell: CellId,
    ) -> Result<Value, LoError> {
        self.read_cell_lag(caller, fiber, cell, 0)
    }

    pub fn read_cell_lag(
        &self,
        caller: CallerId,
        fiber: FiberId,
        cell: CellId,
        lag: usize,
    ) -> Result<Value, LoError> {
        let f = self
            .fibers
            .get(&fiber)
            .ok_or_else(|| LoError::NotFound(format!("{fiber}")))?;
        if !f.charter.rights.contains(Rights::OBSERVE) {
            return Err(LoError::PermissionDenied {
                caller,
                required: Rights::OBSERVE,
                held: f.charter.rights,
            });
        }
        let spec = self
            .cells
            .get(&cell)
            .ok_or_else(|| LoError::NotFound(format!("{cell}")))?;
        if (spec.sealed && caller != self.charter.owner) || !f.charter.facet.can_observe_cell(cell)
        {
            return Err(LoError::SealedCellAccess { caller, cell });
        }
        let val = f
            .traces
            .get(&cell)
            .and_then(|t| t.lag(lag))
            .map(|s| f.charter.facet.attenuate_value(&s.value))
            .unwrap_or(Value::Unbound);
        Ok(val)
    }

    pub fn register_operator(
        &mut self,
        owner: CallerId,
        name: impl Into<String>,
        maturity: Maturity,
        body: OperatorBody,
        output_cells: Vec<CellId>,
        promises_upheld: Vec<PromiseId>,
    ) -> Result<OpId, LoError> {
        if self.operators.len() >= self.charter.quota.max_operators {
            return Err(LoError::QuotaExceeded {
                resource: "operators".into(),
                limit: self.charter.quota.max_operators as u64,
            });
        }
        let id = OpId(self.next_op_id);
        self.next_op_id += 1;
        let name_str = name.into();
        if let (Maturity::Crystallized, OperatorBody::Guarded(tree)) = (&maturity, &body) {
            self.event_log.push(TraceEvent::OperatorCrystallized {
                op: id,
                name: name_str.clone(),
                fragments: tree.fragment_count(),
            });
        }
        self.operators.insert(
            id,
            OperatorEntry {
                id,
                name: name_str,
                owner,
                maturity,
                body,
                output_cells,
                promises_upheld,
                invocations: 0,
            },
        );
        Ok(id)
    }

    pub fn commit_promise(
        &mut self,
        owner: CallerId,
        name: impl Into<String>,
        residual_graph: OpGraph,
        target_values: Vec<f64>,
        tolerance: f64,
    ) -> Result<PromiseId, LoError> {
        let id = PromiseId(self.next_promise_id);
        self.next_promise_id += 1;
        self.promises.insert(
            id,
            PromiseEntry {
                id,
                owner,
                name: name.into(),
                residual_graph,
                target_values,
                exact_int_targets: None,
                tolerance,
                pinned: true,
            },
        );
        Ok(id)
    }

    /// Commits a bit-exact integer `Promise` whose target invariants are checked in `i128`
    /// without IEEE-754 `f64` rounding (preserving exact integers arbitrarily above `2^53`).
    pub fn commit_exact_int_promise(
        &mut self,
        owner: CallerId,
        name: impl Into<String>,
        residual_graph: OpGraph,
        exact_targets: Vec<i128>,
        tolerance: f64,
    ) -> Result<PromiseId, LoError> {
        let id = PromiseId(self.next_promise_id);
        self.next_promise_id += 1;
        let target_values = exact_targets.iter().map(|&v| v as f64).collect();
        self.promises.insert(
            id,
            PromiseEntry {
                id,
                owner,
                name: name.into(),
                residual_graph,
                target_values,
                exact_int_targets: Some(exact_targets),
                tolerance,
                pinned: true,
            },
        );
        Ok(id)
    }

    pub fn register_emergent_port(&mut self, mut port: EmergentPort) -> PortId {
        let id = PortId(self.next_port_id);
        self.next_port_id += 1;
        port.id = id;
        self.event_log.push(TraceEvent::EmergentPortBorn {
            port: id,
            name: port.name.clone(),
            direction: port.unit_direction.clone(),
            singular_gain: port.singular_gain,
            promises_preserved: port.promises_preserved.clone(),
        });
        self.emergent_ports.insert(id, port);
        id
    }

    /// Evaluates one operator on `fiber`, merging claims into its target cells and returning
    /// `(outputs, local_tension, side_exit_occurred)`.
    pub fn fire_operator(
        &mut self,
        fiber: FiberId,
        op_id: OpId,
        timestamp_ms: f64,
    ) -> Result<(Vec<Value>, f64, bool), LoError> {
        let op_entry = self
            .operators
            .get(&op_id)
            .ok_or_else(|| LoError::NotFound(format!("{op_id}")))?
            .clone();

        let eval_outcome = {
            let f = self
                .fibers
                .get(&fiber)
                .ok_or_else(|| LoError::NotFound(format!("{fiber}")))?;
            let view = FiberIrView {
                fiber: f,
                cells: &self.cells,
            };
            match &op_entry.body {
                OperatorBody::Graph(g) => {
                    let (outs, prov, ops) = g.eval(&view, Some(op_id))?;
                    Ok((Some((outs, prov, ops)), None))
                }
                OperatorBody::Guarded(tree) => match tree.eval_guarded(&view, Some(op_id))? {
                    GuardedEvalResult::Hit {
                        outputs,
                        provenance,
                        ops_executed,
                        ..
                    } => Ok((Some((outputs, provenance, ops_executed)), None)),
                    GuardedEvalResult::SideExit(rep) => Ok((None, Some(rep))),
                },
            }
        }?;

        if let Some(side_rep) = eval_outcome.1 {
            self.meter.adaptation_ops += 4;
            self.event_log.push(TraceEvent::OperatorSideExit {
                fiber,
                op: op_id,
                op_name: op_entry.name,
                failed_fragment: side_rep.fragment_name,
                observed: side_rep.observed_value,
            });
            return Ok((Vec::new(), 1.0, true));
        }

        let (outs, prov, ops_count) = eval_outcome.0.unwrap();
        if self.tethered_tutor_ops.contains(&op_id) {
            self.meter.tutor_calls += 1;
        }
        self.meter.steady_eval_ops += ops_count;
        self.meter.completed_requests += 1;
        if let Some(entry_mut) = self.operators.get_mut(&op_id) {
            entry_mut.invocations += 1;
        }

        let stiffness = match op_entry.maturity {
            Maturity::Rigid | Maturity::Crystallized => f64::INFINITY,
            Maturity::Plastic => 1.0,
        };

        let mut total_tension = 0.0;
        let mut logged_outputs = Vec::new();
        let f_mut = self.fibers.get_mut(&fiber).unwrap();
        f_mut.epoch += 1;
        f_mut.non_observer_epoch += 1;

        for (cell_id, out_val) in op_entry.output_cells.iter().zip(outs.iter()) {
            let trace = f_mut
                .traces
                .entry(*cell_id)
                .or_insert_with(|| TemporalTrace::new(16));
            let same_ts = trace
                .current()
                .map(|s| (s.timestamp_ms - timestamp_ms).abs() < 1e-9)
                .unwrap_or(false);

            let final_val = if same_ts {
                let existing = &trace.current().unwrap().value;
                let (merged, t) = Value::merge_claim(
                    (existing, None, stiffness),
                    (out_val.clone(), Some(op_id), stiffness),
                    1e-9,
                );
                total_tension += t;
                merged
            } else {
                out_val.clone()
            };

            trace.push(timestamp_ms, final_val.clone(), prov.clone());
            logged_outputs.push((*cell_id, final_val));
        }

        self.event_log.push(TraceEvent::OperatorFired {
            fiber,
            op: op_id,
            op_name: op_entry.name,
            maturity: op_entry.maturity,
            outputs: logged_outputs,
            tension: total_tension,
        });

        Ok((outs, total_tension, false))
    }

    /// Reads the current numeric coordinate vector `X` for a slice of `CoordRef`s in `fiber`.
    pub fn extract_coord_vector(
        &self,
        fiber: FiberId,
        coords: &[CoordRef],
    ) -> Result<Vec<f64>, LoError> {
        let f = self
            .fibers
            .get(&fiber)
            .ok_or_else(|| LoError::NotFound(format!("{fiber}")))?;
        let mut out = Vec::with_capacity(coords.len());
        for c in coords {
            let val = f
                .traces
                .get(&c.cell)
                .and_then(|t| t.lag(c.lag))
                .map(|s| &s.value);
            let scalar = match val {
                Some(Value::Vector(xs)) => xs.get(c.component).copied().unwrap_or(0.0),
                Some(other) => other.to_numeric_scalar().unwrap_or(0.0),
                None => 0.0,
            };
            out.push(scalar);
        }
        Ok(out)
    }

    /// Evaluates an arbitrary `OpGraph` value and exact dual-number Jacobian `J(x)` inside
    /// `fiber`'s capability-attenuated live environment (`FiberIrView`), ensuring non-steered
    /// context cells (such as calibration multipliers or flags) take their true live values.
    pub fn evaluate_graph_jacobian(
        &self,
        fiber: FiberId,
        graph: &OpGraph,
        coords: &[CoordRef],
        x: &[f64],
    ) -> Result<(Vec<f64>, DenseMat), LoError> {
        let f = self
            .fibers
            .get(&fiber)
            .ok_or_else(|| LoError::NotFound(format!("{fiber}")))?;
        let view = FiberIrView {
            fiber: f,
            cells: &self.cells,
        };
        Ok(graph.eval_jacobian(coords, x, &view))
    }

    fn extract_exact_int_vector(&self, fiber: FiberId, coords: &[CoordRef]) -> Option<Vec<i64>> {
        let f = self.fibers.get(&fiber)?;
        let mut out = Vec::with_capacity(coords.len());
        for c in coords {
            let val = f
                .traces
                .get(&c.cell)
                .and_then(|t| t.lag(c.lag))
                .map(|s| &s.value)?;
            match val {
                Value::ExactInt(v) => out.push(*v),
                _ => return None,
            }
        }
        Some(out)
    }

    /// Evaluates stacked promise residuals `P(x) - p*` and combined Jacobian `J_P(x)`
    /// across all pinned promises in this `Space`.
    #[allow(clippy::type_complexity)]
    pub fn evaluate_promises_and_jacobian(
        &self,
        fiber: FiberId,
        coords: &[CoordRef],
        x: &[f64],
    ) -> Result<(Vec<(PromiseId, f64)>, Vec<f64>, DenseMat), LoError> {
        let f = self
            .fibers
            .get(&fiber)
            .ok_or_else(|| LoError::NotFound(format!("{fiber}")))?;
        let view = FiberIrView {
            fiber: f,
            cells: &self.cells,
        };

        let mut per_promise_max = Vec::new();
        let mut stacked_residuals = Vec::new();
        let mut stacked_rows = Vec::new();

        for p in self.promises.values().filter(|p| p.pinned) {
            let (vals, jac) = p.residual_graph.eval_jacobian(coords, x, &view);
            let mut max_err: f64 = 0.0;
            for (r, v) in vals.iter().enumerate() {
                let target = p.target_values.get(r).copied().unwrap_or(0.0);
                let err = *v - target;
                max_err = max_err.max(err.abs());
                stacked_residuals.push(err);
                for c in 0..coords.len() {
                    stacked_rows.push(jac.get(r, c));
                }
            }
            per_promise_max.push((p.id, max_err));
        }

        let total_rows = stacked_residuals.len();
        let mat = DenseMat::from_rows(total_rows, coords.len(), stacked_rows);
        Ok((per_promise_max, stacked_residuals, mat))
    }

    /// Reads the projected scalar coordinate of an `EmergentPort` on `fiber`.
    pub fn sense_emergent_port(&self, fiber: FiberId, port_id: PortId) -> Result<f64, LoError> {
        let port = self
            .emergent_ports
            .get(&port_id)
            .ok_or_else(|| LoError::NotFound(format!("{port_id}")))?;
        let x = self.extract_coord_vector(fiber, &port.coords)?;
        if let Some(int_step) = &port.integer_lattice_step {
            let norm_sq: f64 = int_step.iter().map(|v| (*v as f64).powi(2)).sum();
            let dot: f64 = x
                .iter()
                .zip(port.reference_point.iter())
                .zip(int_step.iter())
                .map(|((xi, x0), vi)| (xi - x0) * (*vi as f64))
                .sum();
            return Ok(dot / norm_sq.max(1e-12));
        }
        let proj: f64 = x
            .iter()
            .zip(port.reference_point.iter())
            .zip(port.unit_direction.iter())
            .map(|((xi, x0), vi)| (xi - x0) * vi)
            .sum();
        Ok(proj)
    }

    /// Steers an `EmergentPort` by `delta`, enforcing caller capability `Charter` rights,
    /// preserving bit-exact `i64/i128` arithmetic above `2^53` on integer-lattice ports, and
    /// applying Gauss-Newton retraction on continuous manifolds so ALL pinned promises hold.
    pub fn steer_emergent_port(
        &mut self,
        caller: CallerId,
        fiber: FiberId,
        port_id: PortId,
        delta: f64,
    ) -> Result<SteerOutcome, LoError> {
        let port = self
            .emergent_ports
            .get(&port_id)
            .ok_or_else(|| LoError::NotFound(format!("{port_id}")))?
            .clone();

        // 1. Capability & Charter authorization check
        {
            let f = self
                .fibers
                .get(&fiber)
                .ok_or_else(|| LoError::NotFound(format!("{fiber}")))?;
            let caller_charter = if caller == f.owner {
                &f.charter
            } else if let Some(cc) = self.caller_charters.get(&caller) {
                cc
            } else {
                return Err(LoError::PermissionDenied {
                    caller,
                    required: Rights::WISH,
                    held: Rights::NONE,
                });
            };

            let caller_can_steer = caller_charter.rights.contains(Rights::WISH)
                || caller_charter.rights.contains(Rights::INJECT);
            let fiber_can_steer = f.charter.rights.contains(Rights::WISH)
                || f.charter.rights.contains(Rights::INJECT);
            if !caller_can_steer || !fiber_can_steer {
                return Err(LoError::PermissionDenied {
                    caller,
                    required: Rights::WISH,
                    held: caller_charter.rights,
                });
            }
            for c in &port.coords {
                let spec = self
                    .cells
                    .get(&c.cell)
                    .ok_or_else(|| LoError::NotFound(format!("{}", c.cell)))?;
                if (spec.sealed && caller != self.charter.owner)
                    || !caller_charter.facet.can_observe_cell(c.cell)
                    || !f.charter.facet.can_observe_cell(c.cell)
                {
                    return Err(LoError::SealedCellAccess {
                        caller,
                        cell: c.cell,
                    });
                }
            }
        }

        // 2. Bit-exact `i64 / i128` lattice path (zero `f64` conversion even above `2^53`)
        if delta.is_finite() && delta.fract() == 0.0 && delta.abs() <= 9_007_199_254_740_992.0 {
            if let (Some(orig_ints), Some(int_step)) = (
                self.extract_exact_int_vector(fiber, &port.coords),
                &port.integer_lattice_step,
            ) {
                let step_k = delta as i128;
                let mut cand_i128 = Vec::with_capacity(orig_ints.len());
                let mut cand_i64 = Vec::with_capacity(orig_ints.len());
                let mut overflow = false;
                for (&orig_v, &si) in orig_ints.iter().zip(int_step.iter()) {
                    if let Some(nv) =
                        (orig_v as i128).checked_add(step_k.saturating_mul(si as i128))
                    {
                        if let Ok(nv64) = i64::try_from(nv) {
                            cand_i128.push(nv);
                            cand_i64.push(nv64);
                            continue;
                        }
                    }
                    overflow = true;
                    break;
                }

                if !overflow {
                    let x_cand_f64: Vec<f64> = cand_i64.iter().map(|&v| v as f64).collect();
                    let mut max_residual = 0.0_f64;
                    {
                        let f = self.fibers.get(&fiber).unwrap();
                        let view = FiberIrView {
                            fiber: f,
                            cells: &self.cells,
                        };
                        for p in self.promises.values().filter(|p| p.pinned) {
                            let err = if let Some(vals_128) =
                                p.residual_graph
                                    .eval_exact_i128(&port.coords, &cand_i128, &view)
                            {
                                let mut p_max = 0.0_f64;
                                for (r, &v128) in vals_128.iter().enumerate() {
                                    let t_opt = if let Some(exact_ts) = &p.exact_int_targets {
                                        exact_ts.get(r).copied()
                                    } else {
                                        p.target_values.get(r).and_then(|&tf| {
                                            if tf.is_finite()
                                                && tf.fract() == 0.0
                                                && tf.abs() <= 9_007_199_254_740_992.0
                                            {
                                                Some(tf as i128)
                                            } else {
                                                None
                                            }
                                        })
                                    };
                                    if let Some(t128) = t_opt {
                                        p_max = p_max.max((v128 - t128).unsigned_abs() as f64);
                                    } else {
                                        let (vf, _) = p.residual_graph.eval_jacobian(
                                            &port.coords,
                                            &x_cand_f64,
                                            &view,
                                        );
                                        let tf = p.target_values.get(r).copied().unwrap_or(0.0);
                                        p_max = p_max.max((vf[r] - tf).abs());
                                    }
                                }
                                p_max
                            } else {
                                let (vf, _) = p.residual_graph.eval_jacobian(
                                    &port.coords,
                                    &x_cand_f64,
                                    &view,
                                );
                                vf.iter()
                                    .enumerate()
                                    .map(|(r, &v)| {
                                        (v - p.target_values.get(r).copied().unwrap_or(0.0)).abs()
                                    })
                                    .fold(0.0_f64, f64::max)
                            };

                            max_residual = max_residual.max(err);
                            if err > p.tolerance {
                                return Ok(SteerOutcome::ConflictWithPromise {
                                    violated_promise: p.id,
                                    owner: p.owner,
                                    residual: err,
                                });
                            }
                        }
                    }

                    if step_k != 0 && cand_i64 == orig_ints {
                        if let Some(blocking) = self
                            .promises
                            .values()
                            .rev()
                            .find(|p| p.pinned && !port.promises_preserved.contains(&p.id))
                        {
                            return Ok(SteerOutcome::ConflictWithPromise {
                                violated_promise: blocking.id,
                                owner: blocking.owner,
                                residual: delta.abs(),
                            });
                        }
                    }

                    self.write_back_exact_ints(fiber, &port.coords, &cand_i64)?;
                    self.meter.adaptation_ops += (port.coords.len() as u64) * 4;
                    self.event_log.push(TraceEvent::EmergentPortSteered {
                        fiber,
                        port: port_id,
                        delta,
                        max_promise_residual: max_residual,
                    });
                    return Ok(SteerOutcome::Applied {
                        new_coords: x_cand_f64,
                        max_promise_residual: max_residual,
                    });
                }
            }
        }

        // 3. Continuous manifold path with Gauss-Newton retraction
        let x_orig = self.extract_coord_vector(fiber, &port.coords)?;
        let mut x_cand = x_orig.clone();
        for (xi, vi) in x_cand.iter_mut().zip(port.unit_direction.iter()) {
            *xi += delta * *vi;
        }

        if delta != 0.0 {
            for _iter in 0..8 {
                let (_, res, jp) =
                    self.evaluate_promises_and_jacobian(fiber, &port.coords, &x_cand)?;
                let max_r = res.iter().map(|r| r.abs()).fold(0.0_f64, f64::max);
                if max_r <= 1e-11 || jp.rows == 0 {
                    break;
                }
                let pinv = jp.pseudoinverse(1e-9);
                let corr = pinv.matvec(&res);
                for (xi, ci) in x_cand.iter_mut().zip(corr.iter()) {
                    *xi -= *ci;
                }
            }
        }

        // Verify every pinned promise holds within tolerance AND movement wasn't annihilated
        let (per_p, _, _) = self.evaluate_promises_and_jacobian(fiber, &port.coords, &x_cand)?;
        let mut max_residual = 0.0_f64;
        for (pid, err) in per_p {
            max_residual = max_residual.max(err);
            let p_entry = &self.promises[&pid];
            if err > p_entry.tolerance {
                return Ok(SteerOutcome::ConflictWithPromise {
                    violated_promise: pid,
                    owner: p_entry.owner,
                    residual: err,
                });
            }
        }

        let moved_norm: f64 = x_cand
            .iter()
            .zip(x_orig.iter())
            .map(|(a, b)| (a - b).powi(2))
            .sum::<f64>()
            .sqrt();
        if delta.abs() > 1e-9 && moved_norm <= 1e-8 {
            if let Some(blocking) = self
                .promises
                .values()
                .rev()
                .find(|p| p.pinned && !port.promises_preserved.contains(&p.id))
            {
                return Ok(SteerOutcome::ConflictWithPromise {
                    violated_promise: blocking.id,
                    owner: blocking.owner,
                    residual: delta.abs(),
                });
            }
        }

        if delta != 0.0 {
            self.write_back_coords(fiber, &port.coords, &x_cand, false)?;
        }
        self.meter.adaptation_ops += (port.coords.len() as u64) * 4;
        self.event_log.push(TraceEvent::EmergentPortSteered {
            fiber,
            port: port_id,
            delta,
            max_promise_residual: max_residual,
        });

        Ok(SteerOutcome::Applied {
            new_coords: x_cand,
            max_promise_residual: max_residual,
        })
    }

    fn write_back_exact_ints(
        &mut self,
        fiber: FiberId,
        coords: &[CoordRef],
        values: &[i64],
    ) -> Result<(), LoError> {
        let f = self
            .fibers
            .get_mut(&fiber)
            .ok_or_else(|| LoError::NotFound(format!("{fiber}")))?;
        for (c, &new_i) in coords.iter().zip(values.iter()) {
            if let Some(trace) = f.traces.get_mut(&c.cell) {
                if let Some(sample) = trace.samples.get_mut(c.lag) {
                    sample.value = Value::ExactInt(new_i);
                }
            }
        }
        Ok(())
    }

    fn write_back_coords(
        &mut self,
        fiber: FiberId,
        coords: &[CoordRef],
        values: &[f64],
        preserve_exact_int: bool,
    ) -> Result<(), LoError> {
        let f = self
            .fibers
            .get_mut(&fiber)
            .ok_or_else(|| LoError::NotFound(format!("{fiber}")))?;
        for (c, &new_v) in coords.iter().zip(values.iter()) {
            let Some(trace) = f.traces.get_mut(&c.cell) else {
                continue;
            };
            let Some(sample) = trace.samples.get_mut(c.lag) else {
                continue;
            };
            match &mut sample.value {
                Value::ExactInt(xi) if preserve_exact_int && new_v.fract() == 0.0 => {
                    *xi = new_v as i64;
                }
                Value::Vector(xs) if c.component < xs.len() => {
                    xs[c.component] = new_v;
                }
                other => {
                    if preserve_exact_int && new_v.fract() == 0.0 {
                        *other = Value::ExactInt(new_v as i64);
                    } else {
                        *other = Value::Float(new_v);
                    }
                }
            }
        }
        Ok(())
    }

    /// Copy-on-Conflict Speciation (`Fork`): creates a derived `Space` + `Fiber` for `caller`
    /// where `conflicting_promise` owned by another tenant is unpinned while `caller`'s base
    /// promises and learned operators remain intact, leaving the original `Space` 100% unperturbed.
    pub fn fork_on_conflict(
        &mut self,
        caller: CallerId,
        fiber: FiberId,
        conflicting_promise: PromiseId,
    ) -> Result<(Space, FiberId), LoError> {
        let f = self
            .fibers
            .get(&fiber)
            .ok_or_else(|| LoError::NotFound(format!("{fiber}")))?
            .clone();
        if !f.charter.rights.contains(Rights::DERIVE_FORK) {
            return Err(LoError::PermissionDenied {
                caller,
                required: Rights::DERIVE_FORK,
                held: f.charter.rights,
            });
        }

        let mut child = Space::new(
            format!("{}_fork_{}", self.name, caller.0),
            f.charter.clone(),
        );
        child.caller_charters = self.caller_charters.clone();
        child.caller_charters.insert(caller, f.charter.clone());
        child.cells = self.cells.clone();
        child.operators = self.operators.clone();
        child.promises = self.promises.clone();
        if let Some(p) = child.promises.get_mut(&conflicting_promise) {
            p.pinned = false;
        }
        child.emergent_ports = self.emergent_ports.clone();
        child.units = self.units.clone();
        child.observe_ports = self.observe_ports.clone();
        child.act_ports = self.act_ports.clone();
        child.responsiveness_promises = self.responsiveness_promises.clone();
        child.junctions = self.junctions.clone();
        child.governance = self.governance.clone();
        child.next_cell_id = self.next_cell_id;
        child.next_op_id = self.next_op_id;
        child.next_promise_id = self.next_promise_id;
        child.next_port_id = self.next_port_id;
        child.next_unit_id = self.next_unit_id;
        child.next_obs_port_id = self.next_obs_port_id;
        child.next_act_port_id = self.next_act_port_id;
        child.next_junction_id = self.next_junction_id;
        child.next_msg_seq = self.next_msg_seq;
        child.next_fiber_id = self.next_fiber_id + 1;
        for (name, dev) in &self.devices {
            if let Some(cloned_dev) = dev.fork_shadow() {
                child.devices.insert(name.clone(), cloned_dev);
            }
        }
        child.fibers.insert(fiber, f);

        self.event_log.push(TraceEvent::CopyOnConflictForked {
            caller,
            conflicting_promise,
            relaxed_in_fork: true,
        });
        Ok((child, fiber))
    }

    /// Forks an isolated `ShadowSpace` from `fiber` for safe counterfactual `Tutor` exploration:
    /// - Strips all `Sealed` secret cells (`Facet` attenuation);
    /// - Clones `Shadowable` boundary devices so zero real-world side effects can leak.
    pub fn fork_shadow(&mut self, caller: CallerId, fiber: FiberId) -> Result<Space, LoError> {
        let f = self
            .fibers
            .get(&fiber)
            .ok_or_else(|| LoError::NotFound(format!("{fiber}")))?;
        if !f.charter.rights.contains(Rights::SPAWN_SHADOW) {
            return Err(LoError::PermissionDenied {
                caller,
                required: Rights::SPAWN_SHADOW,
                held: f.charter.rights,
            });
        }

        let mut shadow_fiber = f.clone();
        for (cid, spec) in &self.cells {
            if spec.sealed || !f.charter.facet.can_observe_cell(*cid) {
                shadow_fiber.traces.remove(cid);
            } else if let Some(tr) = shadow_fiber.traces.get_mut(cid) {
                for s in &mut tr.samples {
                    s.value = f.charter.facet.attenuate_value(&s.value);
                }
            }
        }

        let mut shadow = Space::new(format!("{}_shadow", self.name), f.charter.clone());
        shadow.is_shadow = true;
        shadow.cells = self
            .cells
            .iter()
            .filter(|(_, spec)| !spec.sealed)
            .map(|(k, v)| (*k, v.clone()))
            .collect();
        shadow.operators = self.operators.clone();
        shadow.promises = self.promises.clone();
        shadow.emergent_ports = self.emergent_ports.clone();
        shadow.units = self.units.clone();
        shadow.observe_ports = self.observe_ports.clone();
        shadow.act_ports = self.act_ports.clone();
        shadow.responsiveness_promises = self.responsiveness_promises.clone();
        shadow.junctions = self.junctions.clone();
        shadow.governance = self.governance.clone();
        shadow.next_cell_id = self.next_cell_id;
        shadow.next_op_id = self.next_op_id;
        shadow.next_promise_id = self.next_promise_id;
        shadow.next_port_id = self.next_port_id;
        shadow.next_unit_id = self.next_unit_id;
        shadow.next_obs_port_id = self.next_obs_port_id;
        shadow.next_act_port_id = self.next_act_port_id;
        shadow.next_junction_id = self.next_junction_id;
        shadow.next_msg_seq = self.next_msg_seq;
        for (dname, dev) in &self.devices {
            if let Some(cloned) = dev.fork_shadow() {
                shadow.devices.insert(dname.clone(), cloned);
            }
        }
        shadow.fibers.insert(fiber, shadow_fiber);

        self.event_log.push(TraceEvent::ShadowForked {
            parent_fiber: fiber,
            caller,
        });
        Ok(shadow)
    }

    /// Dispatches candidate drives to a boundary device through the `GovernanceGate`.
    /// On irreversible devices, conflicts, low confidence, unconsented privileges, or guard
    /// side-exits physically trap into `ActionDecision::Hesitate` before touching the device.
    pub fn act_on_device(
        &mut self,
        fiber: FiberId,
        device_name: &str,
        candidates: &[CandidateDrive],
        had_guard_side_exit: bool,
    ) -> Result<ActionDecision, LoError> {
        let side_effect = self
            .devices
            .get(device_name)
            .ok_or_else(|| LoError::NotFound(format!("device {device_name}")))?
            .side_effect_class();

        if had_guard_side_exit && side_effect == SideEffectClass::Irreversible && !self.is_shadow {
            let ticket_id = self.governance.mint_ticket();
            let decision = ActionDecision::Hesitate(HesitationReport {
                ticket_id,
                device_name: device_name.to_string(),
                reason: HesitationReason::GuardSideExit {
                    detail:
                        "crystallized operator hit unmapped guard side-exit on irreversible device"
                            .into(),
                },
                proposed_payload: candidates
                    .first()
                    .map(|c| c.payload.clone())
                    .unwrap_or(Value::Unbound),
            });
            self.event_log.push(TraceEvent::ActionEvaluated {
                fiber,
                device: device_name.to_string(),
                decision: decision.clone(),
            });
            return Ok(decision);
        }

        match self.governance.arbitrate(device_name, candidates) {
            Err(rep) if side_effect == SideEffectClass::Irreversible && !self.is_shadow => {
                let decision = ActionDecision::Hesitate(rep);
                self.event_log.push(TraceEvent::ActionEvaluated {
                    fiber,
                    device: device_name.to_string(),
                    decision: decision.clone(),
                });
                Ok(decision)
            }
            Err(rep) => {
                // Even on shadowable devices, genuine ambiguity/low-ignition hesitates safely.
                let decision = ActionDecision::Hesitate(rep);
                self.event_log.push(TraceEvent::ActionEvaluated {
                    fiber,
                    device: device_name.to_string(),
                    decision: decision.clone(),
                });
                Ok(decision)
            }
            Ok((chosen_action_index, consequence_id, clash_energy)) => {
                if side_effect == SideEffectClass::Irreversible && !self.is_shadow {
                    if let Err(LoError::PromiseViolation { promise, residual }) =
                        self.check_pinned_promises_ok(fiber)
                    {
                        let ticket_id = self.governance.mint_ticket();
                        let decision = ActionDecision::Hesitate(HesitationReport {
                            ticket_id,
                            device_name: device_name.to_string(),
                            reason: HesitationReason::GuardSideExit {
                                detail: format!(
                                    "pinned promise {promise} violated before irreversible device output: {residual}"
                                ),
                            },
                            proposed_payload: candidates
                                .first()
                                .map(|c| c.payload.clone())
                                .unwrap_or(Value::Unbound),
                        });
                        self.event_log.push(TraceEvent::ActionEvaluated {
                            fiber,
                            device: device_name.to_string(),
                            decision: decision.clone(),
                        });
                        return Ok(decision);
                    }
                }
                let chosen = candidates
                    .iter()
                    .find(|c| c.action_index == chosen_action_index)
                    .unwrap();
                if self.is_shadow {
                    self.meter.shadow_probes += 1;
                }
                let dev = self.devices.get_mut(device_name).unwrap();
                let res = dev.execute(&chosen.payload)?;
                let decision = ActionDecision::Commit {
                    chosen_action_index,
                    consequence_id,
                    clash_energy,
                    result: res,
                };
                self.event_log.push(TraceEvent::ActionEvaluated {
                    fiber,
                    device: device_name.to_string(),
                    decision: decision.clone(),
                });
                Ok(decision)
            }
        }
    }
}
