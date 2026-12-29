use std::collections::{BTreeMap, BTreeSet};

use lo_core::{
    values_agree, ActPortId, CallerId, CellId, FiberId, JunctionId, LoError, ObservePortId,
    PromiseId, ProvenanceCone, Rights, TemporalTrace, TraceSample, UnitId, Value,
};
use lo_ir::{
    BindingPolicy, ClosedLoopActionIr, CoordRef, EffectContract, IrEnv, OpGraph, ReactiveObserveIr,
    RuleStmt, SemanticAnchor, SignalTrigger,
};

use crate::construct::{
    ConstructCap, JunctionView, ProbeObservation, PublicActPortSummary, PublicObservePortSummary,
};
use crate::scheduler::{
    ContactCoupling, DownwardFeedbackSample, Junction, JunctionEncounter, ScheduledMessage,
};
use crate::space::{
    CachedActiveObserve, CellSpec, FiberIrView, FiberState, Maturity, Space, SteerOutcome,
    TraceEvent,
};
use crate::unit::{
    ActPort, ActReceipt, DependencyLink, ObservePort, ResponsivenessPromise, Unit, UnitOrigin,
};

struct UnitRuleIrView<'a> {
    fiber: &'a FiberState,
    cells: &'a BTreeMap<CellId, CellSpec>,
    unit_private_cells: &'a BTreeSet<CellId>,
    all_private_cells: &'a BTreeSet<CellId>,
    arg: &'a Value,
}

impl<'a> IrEnv for UnitRuleIrView<'a> {
    fn read_coord(&self, coord: CoordRef) -> (Value, ProvenanceCone) {
        // A Unit can read its OWN private cells and any public cell, never another Unit's private cells!
        if self.all_private_cells.contains(&coord.cell)
            && !self.unit_private_cells.contains(&coord.cell)
        {
            return (Value::Unbound, ProvenanceCone::default());
        }
        let Some(trace) = self.fiber.traces.get(&coord.cell) else {
            return (Value::Unbound, ProvenanceCone::default());
        };
        let Some(sample) = trace.lag(coord.lag) else {
            return (Value::Unbound, ProvenanceCone::default());
        };
        let projected = match &sample.value {
            Value::Vector(xs) if self.cells.contains_key(&coord.cell) => {
                if coord.component < xs.len() && xs.len() > 1 {
                    Value::Float(xs[coord.component])
                } else {
                    sample.value.clone()
                }
            }
            other => other.clone(),
        };
        (projected, sample.provenance.clone())
    }

    fn read_arg(&self) -> Value {
        self.arg.clone()
    }
}

enum StmtFlow {
    Continue,
    EarlyExit(ActReceipt),
}

impl Space {
    /// Collects all private internal cells across mounted `Unit`s.
    pub fn all_private_cells(&self) -> BTreeSet<CellId> {
        let mut set = BTreeSet::new();
        for u in self.units.values() {
            for &cid in &u.private_cells {
                set.insert(cid);
            }
        }
        set
    }

    /// Evaluates all pinned `PromiseEntry` commitments on `fiber` and returns `Err(PromiseViolation)`
    /// if any invariant residual exceeds `tolerance`.
    pub fn check_pinned_promises_ok(&self, fiber: FiberId) -> Result<(), LoError> {
        let f = self
            .fibers
            .get(&fiber)
            .ok_or_else(|| LoError::NotFound(format!("{fiber}")))?;
        let view = FiberIrView {
            fiber: f,
            cells: &self.cells,
        };
        for p in self.promises.values().filter(|p| p.pinned) {
            if let Some(exact_ts) = &p.exact_int_targets {
                if let Some(vals_128) = p.residual_graph.eval_exact_i128(&[], &[], &view) {
                    for (r, &v128) in vals_128.iter().enumerate() {
                        let t128 = exact_ts.get(r).copied().unwrap_or(0);
                        let diff = (v128 - t128).unsigned_abs() as f64;
                        if diff > p.tolerance {
                            return Err(LoError::PromiseViolation {
                                promise: p.id,
                                residual: format!("exact residual {diff} > {}", p.tolerance),
                            });
                        }
                    }
                    continue;
                }
            }
            let (outs, _, _) = p.residual_graph.eval(&view, None)?;
            for (r, out_v) in outs.iter().enumerate() {
                let actual = out_v.to_numeric_scalar().unwrap_or(0.0);
                let target = p.target_values.get(r).copied().unwrap_or(0.0);
                let err = (actual - target).abs();
                if err > p.tolerance {
                    return Err(LoError::PromiseViolation {
                        promise: p.id,
                        residual: format!("{err:.3e} > {}", p.tolerance),
                    });
                }
            }
        }
        Ok(())
    }

    /// Mounts a first-class `Unit` (either from a `.lo` package or grown at a junction).
    pub fn mount_unit(
        &mut self,
        owner: CallerId,
        name: impl Into<String>,
        origin: UnitOrigin,
        owned_cells: Vec<CellId>,
        private_cells: BTreeSet<CellId>,
    ) -> Result<UnitId, LoError> {
        let id = UnitId(self.next_unit_id);
        self.next_unit_id += 1;
        let name_str = name.into();
        self.event_log.push(TraceEvent::UnitMounted {
            unit: id,
            name: name_str.clone(),
            origin: origin.clone(),
        });
        self.units.insert(
            id,
            Unit {
                id,
                name: name_str,
                owner,
                origin,
                active: true,
                owned_cells,
                private_cells,
                signal_triggers: Vec::new(),
                observe_ports: Vec::new(),
                act_ports: Vec::new(),
                promises_upheld: Vec::new(),
                responsiveness_promises: Vec::new(),
                dependencies: Vec::new(),
            },
        );
        Ok(id)
    }

    pub fn register_unit_signal_trigger(
        &mut self,
        unit_id: UnitId,
        trigger: SignalTrigger,
    ) -> Result<(), LoError> {
        let u = self
            .units
            .get_mut(&unit_id)
            .ok_or_else(|| LoError::NotFound(format!("{unit_id}")))?;
        u.signal_triggers.push(trigger);
        Ok(())
    }

    /// Surgically disables (`active = false`) or restores (`active = true`) a `Unit` in place.
    pub fn set_unit_active(&mut self, unit_id: UnitId, active: bool) -> Result<(), LoError> {
        let u = self
            .units
            .get_mut(&unit_id)
            .ok_or_else(|| LoError::NotFound(format!("{unit_id}")))?;
        u.active = active;
        let name = u.name.clone();
        self.event_log.push(TraceEvent::UnitLesioned {
            unit: unit_id,
            name,
            active,
        });
        Ok(())
    }

    /// Allows a `Unit` owner to mutate a cell inside their own authority domain (used to simulate
    /// live in-place partner configuration/polarity drift or owner reservation arrival without
    /// restarting `Space`).
    pub fn owner_write_unit_cell(
        &mut self,
        owner: CallerId,
        fiber: FiberId,
        unit_id: UnitId,
        cell: CellId,
        value: Value,
    ) -> Result<(), LoError> {
        let u = self
            .units
            .get(&unit_id)
            .ok_or_else(|| LoError::NotFound(format!("{unit_id}")))?;
        if owner != u.owner && owner != self.charter.owner {
            return Err(LoError::PermissionDenied {
                caller: owner,
                required: Rights::INJECT,
                held: Rights::NONE,
            });
        }
        if !u.owned_cells.contains(&cell) {
            return Err(LoError::SealedCellAccess {
                caller: owner,
                cell,
            });
        }
        let now = self
            .fibers
            .get(&fiber)
            .ok_or_else(|| LoError::NotFound(format!("{fiber}")))?
            .clock_ms;
        self.write_cell_internal(fiber, cell, value, now)
    }

    pub fn register_unit_observe_port(
        &mut self,
        unit_id: UnitId,
        name: impl Into<String>,
        anchor: SemanticAnchor,
        body: ReactiveObserveIr,
    ) -> Result<ObservePortId, LoError> {
        if !self.units.contains_key(&unit_id) {
            return Err(LoError::NotFound(format!("{unit_id}")));
        }
        let raw_tap_cell = match &body {
            ReactiveObserveIr::ActiveProbeEcho {
                raw_echo_tap_cell, ..
            } => Some(*raw_echo_tap_cell),
            ReactiveObserveIr::TapExaptation {
                raw_echo_tap_cell, ..
            } => Some(*raw_echo_tap_cell),
            ReactiveObserveIr::EdgeToggle { upstream_obs, .. } => self
                .observe_ports
                .get(upstream_obs)
                .and_then(|o| o.raw_tap_cell),
            _ => None,
        };
        let id = ObservePortId(self.next_obs_port_id);
        self.next_obs_port_id += 1;
        self.observe_ports.insert(
            id,
            ObservePort {
                id,
                unit_id,
                name: name.into(),
                revision: 1,
                anchor,
                body,
                raw_tap_cell,
                invocations: 0,
            },
        );
        if let Some(u) = self.units.get_mut(&unit_id) {
            u.observe_ports.push(id);
        }
        Ok(id)
    }

    #[allow(clippy::too_many_arguments)]
    pub fn register_unit_act_port(
        &mut self,
        unit_id: UnitId,
        name: impl Into<String>,
        is_probe_safe: bool,
        accepted_args_hint: Vec<Value>,
        effect_contract: Option<EffectContract>,
        body: ClosedLoopActionIr,
        delivery_delay_ms: f64,
    ) -> Result<ActPortId, LoError> {
        if !self.units.contains_key(&unit_id) {
            return Err(LoError::NotFound(format!("{unit_id}")));
        }
        let id = ActPortId(self.next_act_port_id);
        self.next_act_port_id += 1;

        let mut deps = Vec::new();
        self.collect_action_dependencies(unit_id, &body, &mut deps);

        let mut pinned_revisions = BTreeMap::new();
        pinned_revisions.insert(1, body.clone());

        self.act_ports.insert(
            id,
            ActPort {
                id,
                unit_id,
                name: name.into(),
                revision: 1,
                pinned_revisions,
                is_probe_safe,
                accepted_args_hint,
                effect_contract,
                body,
                delivery_delay_ms: delivery_delay_ms.max(0.0),
                invocations: 0,
                downward_misses: 0,
            },
        );
        if let Some(u) = self.units.get_mut(&unit_id) {
            u.act_ports.push(id);
            u.dependencies.extend(deps);
        }
        Ok(id)
    }

    fn collect_action_dependencies(
        &self,
        unit_id: UnitId,
        body: &ClosedLoopActionIr,
        deps: &mut Vec<DependencyLink>,
    ) {
        match body {
            ClosedLoopActionIr::OpenLoopCalibratedSequence {
                prep_act,
                commit_act,
            } => {
                if let Some((paid, _)) = prep_act {
                    if let Some(ap) = self.act_ports.get(paid) {
                        if ap.unit_id != unit_id {
                            deps.push(DependencyLink {
                                provider_unit: ap.unit_id,
                                via_observe_port: None,
                                via_act_port: Some(*paid),
                                relation: "open_loop_prep".into(),
                            });
                        }
                    }
                }
                if let Some(ap) = self.act_ports.get(commit_act) {
                    if ap.unit_id != unit_id {
                        deps.push(DependencyLink {
                            provider_unit: ap.unit_id,
                            via_observe_port: None,
                            via_act_port: Some(*commit_act),
                            relation: "open_loop_commit".into(),
                        });
                    }
                }
            }
            ClosedLoopActionIr::GuardedActionSequence {
                window_obs,
                prep_act,
                commit_act,
                ..
            } => {
                if let Some(obs) = self.observe_ports.get(window_obs) {
                    if obs.unit_id != unit_id {
                        deps.push(DependencyLink {
                            provider_unit: obs.unit_id,
                            via_observe_port: Some(*window_obs),
                            via_act_port: None,
                            relation: "safe_window_guard".into(),
                        });
                    }
                }
                if let Some((paid, _)) = prep_act {
                    if let Some(ap) = self.act_ports.get(paid) {
                        if ap.unit_id != unit_id {
                            deps.push(DependencyLink {
                                provider_unit: ap.unit_id,
                                via_observe_port: None,
                                via_act_port: Some(*paid),
                                relation: "guarded_prep".into(),
                            });
                        }
                    }
                }
                if let Some(ap) = self.act_ports.get(commit_act) {
                    if ap.unit_id != unit_id {
                        deps.push(DependencyLink {
                            provider_unit: ap.unit_id,
                            via_observe_port: None,
                            via_act_port: Some(*commit_act),
                            relation: "guarded_commit".into(),
                        });
                    }
                }
            }
            ClosedLoopActionIr::PreconditionFeedbackChain {
                busy_avoid_obs,
                readiness_obs,
                prep_act,
                commit_act,
                ..
            } => {
                if let Some((bobs, _)) = busy_avoid_obs {
                    if let Some(obs) = self.observe_ports.get(bobs) {
                        if obs.unit_id != unit_id {
                            deps.push(DependencyLink {
                                provider_unit: obs.unit_id,
                                via_observe_port: Some(*bobs),
                                via_act_port: None,
                                relation: "busy_guard_sense".into(),
                            });
                        }
                    }
                }
                if let Some(obs) = self.observe_ports.get(readiness_obs) {
                    if obs.unit_id != unit_id {
                        deps.push(DependencyLink {
                            provider_unit: obs.unit_id,
                            via_observe_port: Some(*readiness_obs),
                            via_act_port: None,
                            relation: "precondition_sense".into(),
                        });
                    }
                }
                if let Some((paid, _)) = prep_act {
                    if let Some(ap) = self.act_ports.get(paid) {
                        if ap.unit_id != unit_id {
                            deps.push(DependencyLink {
                                provider_unit: ap.unit_id,
                                via_observe_port: None,
                                via_act_port: Some(*paid),
                                relation: "precondition_prep".into(),
                            });
                        }
                    }
                }
                if let Some(ap) = self.act_ports.get(commit_act) {
                    if ap.unit_id != unit_id {
                        deps.push(DependencyLink {
                            provider_unit: ap.unit_id,
                            via_observe_port: None,
                            via_act_port: Some(*commit_act),
                            relation: "gated_commit".into(),
                        });
                    }
                }
            }
            ClosedLoopActionIr::RuleProgram { stmts } => {
                self.collect_rule_dependencies(unit_id, stmts, deps);
            }
            _ => {}
        }
    }

    fn collect_rule_dependencies(
        &self,
        unit_id: UnitId,
        stmts: &[RuleStmt],
        deps: &mut Vec<DependencyLink>,
    ) {
        for st in stmts {
            match st {
                RuleStmt::InvokeBound { binding, .. } => match binding {
                    BindingPolicy::Pin { target_port, .. } => {
                        if let Some(ap) = self.act_ports.get(target_port) {
                            if ap.unit_id != unit_id {
                                deps.push(DependencyLink {
                                    provider_unit: ap.unit_id,
                                    via_observe_port: None,
                                    via_act_port: Some(*target_port),
                                    relation: "pinned_call".into(),
                                });
                            }
                        }
                    }
                    BindingPolicy::Follow { required_intent } => {
                        if let Ok(aid) = self.resolve_act_port_by_intent(required_intent) {
                            if let Some(ap) = self.act_ports.get(&aid) {
                                if ap.unit_id != unit_id {
                                    deps.push(DependencyLink {
                                        provider_unit: ap.unit_id,
                                        via_observe_port: None,
                                        via_act_port: Some(aid),
                                        relation: format!("follow:{required_intent}"),
                                    });
                                }
                            }
                        }
                    }
                },
                RuleStmt::If {
                    then_branch,
                    else_branch,
                    ..
                } => {
                    self.collect_rule_dependencies(unit_id, then_branch, deps);
                    self.collect_rule_dependencies(unit_id, else_branch, deps);
                }
                RuleStmt::Repeat { body, .. } | RuleStmt::Form { body, .. } => {
                    self.collect_rule_dependencies(unit_id, body, deps);
                }
                _ => {}
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub fn commit_responsiveness_promise(
        &mut self,
        unit_id: UnitId,
        owner: CallerId,
        name: impl Into<String>,
        setpoint_act: ActPortId,
        readout_cell: CellId,
        test_setpoints: Vec<Value>,
        max_settling_ms: f64,
        tolerance: f64,
    ) -> Result<PromiseId, LoError> {
        if !self.units.contains_key(&unit_id) {
            return Err(LoError::NotFound(format!("{unit_id}")));
        }
        let id = PromiseId(self.next_promise_id);
        self.next_promise_id += 1;
        self.responsiveness_promises.insert(
            id,
            ResponsivenessPromise {
                id,
                unit_id,
                owner,
                name: name.into(),
                setpoint_act,
                readout_cell,
                test_setpoints,
                max_settling_ms,
                tolerance,
            },
        );
        if let Some(u) = self.units.get_mut(&unit_id) {
            u.responsiveness_promises.push(id);
        }
        Ok(id)
    }

    #[allow(clippy::too_many_arguments)]
    pub fn register_junction(
        &mut self,
        name: impl Into<String>,
        constructor_caller: CallerId,
        member_units: Vec<UnitId>,
        visible_cells: Vec<CellId>,
        passive_status_cells: Vec<CellId>,
        stimulus_cells: Vec<CellId>,
        outcome_cells: Vec<CellId>,
        couplings: Vec<ContactCoupling>,
        observable_ports: Vec<ObservePortId>,
        callable_acts: Vec<ActPortId>,
        trace_window_ms: f64,
        transport_delay_ms: f64,
    ) -> Result<JunctionId, LoError> {
        let privates = self.all_private_cells();
        for &cid in visible_cells
            .iter()
            .chain(passive_status_cells.iter())
            .chain(stimulus_cells.iter())
            .chain(outcome_cells.iter())
        {
            let spec = self
                .cells
                .get(&cid)
                .ok_or_else(|| LoError::NotFound(format!("{cid}")))?;
            if spec.sealed || privates.contains(&cid) {
                return Err(LoError::SealedCellAccess {
                    caller: constructor_caller,
                    cell: cid,
                });
            }
        }

        let id = JunctionId(self.next_junction_id);
        self.next_junction_id += 1;
        let w = trace_window_ms.max(0.1);
        for f in self.fibers.values_mut() {
            for &sc in &stimulus_cells {
                if let Some(tr) = f.traces.get_mut(&sc) {
                    tr.retention_window_ms = Some(w);
                }
            }
        }

        self.junctions.insert(
            id,
            Junction {
                id,
                name: name.into(),
                constructor_caller,
                member_units,
                visible_cells,
                passive_status_cells,
                stimulus_cells,
                outcome_cells,
                couplings,
                observable_ports,
                callable_acts,
                trace_window_ms: w,
                transport_delay_ms: transport_delay_ms.max(0.0),
                allocated_state_cells: Vec::new(),
                intermediate_tap_cells: Vec::new(),
                grown_unit: None,
                frustration_count: 0,
                encounter_log: Vec::new(),
                downward_feedback_log: Vec::new(),
            },
        );
        Ok(id)
    }

    fn ensure_junction_trace_windows(&mut self, fiber: FiberId) {
        let Some(f) = self.fibers.get_mut(&fiber) else {
            return;
        };
        for j in self.junctions.values() {
            for &sc in &j.stimulus_cells {
                if let Some(tr) = f.traces.get_mut(&sc) {
                    tr.retention_window_ms = Some(j.trace_window_ms);
                }
            }
        }
    }

    pub(crate) fn write_cell_internal(
        &mut self,
        fiber: FiberId,
        cell: CellId,
        value: Value,
        timestamp_ms: f64,
    ) -> Result<(), LoError> {
        self.write_cell_with_epoch_policy(fiber, cell, value, timestamp_ms, true)
    }

    fn write_observer_sense_cell_internal(
        &mut self,
        fiber: FiberId,
        cell: CellId,
        value: Value,
        timestamp_ms: f64,
    ) -> Result<(), LoError> {
        self.write_cell_with_epoch_policy(fiber, cell, value, timestamp_ms, false)
    }

    fn write_cell_with_epoch_policy(
        &mut self,
        fiber: FiberId,
        cell: CellId,
        value: Value,
        timestamp_ms: f64,
        bump_non_observer_epoch: bool,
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
        f.epoch += 1;
        if bump_non_observer_epoch {
            f.non_observer_epoch += 1;
        }
        f.clock_ms = f.clock_ms.max(timestamp_ms);
        let prov = ProvenanceCone::from_cell(cell, f.epoch);
        let tr = f
            .traces
            .entry(cell)
            .or_insert_with(|| TemporalTrace::new(spec.trace_capacity));
        tr.push(timestamp_ms, value.clone(), prov);
        tr.prune_expired_at(timestamp_ms);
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

    fn read_cell_raw(&self, fiber: FiberId, cell: CellId) -> Value {
        self.fibers
            .get(&fiber)
            .and_then(|f| f.traces.get(&cell))
            .and_then(|t| t.current())
            .map(|s| s.value.clone())
            .unwrap_or(Value::Unbound)
    }

    #[allow(clippy::too_many_arguments)]
    pub fn schedule_delayed_signal(
        &mut self,
        fiber: FiberId,
        from_unit: UnitId,
        target_cell: CellId,
        payload: Value,
        delay_ms: f64,
        stimulus_cell: Option<CellId>,
        notify_junction: Option<JunctionId>,
    ) -> Result<f64, LoError> {
        let seq = self.next_msg_seq;
        self.next_msg_seq += 1;
        let f = self
            .fibers
            .get_mut(&fiber)
            .ok_or_else(|| LoError::NotFound(format!("{fiber}")))?;
        let emitted_at_ms = f.clock_ms;
        let deliver_at_ms = emitted_at_ms + delay_ms.max(0.0);
        f.pending_messages.push(ScheduledMessage {
            seq,
            emitted_at_ms,
            deliver_at_ms,
            from_unit,
            target_cell,
            payload,
            stimulus_cell,
            notify_junction,
            relay: None,
            field_wake: false,
        });
        Ok(deliver_at_ms)
    }

    /// Drains all in-flight messages on `fiber` (advancing virtual clock as chained reactions emit
    /// new messages, up to a 64-hop causal bound to prevent infinite oscillation).
    pub fn drain_pending_messages(&mut self, fiber: FiberId) -> Result<(), LoError> {
        for _hop in 0..64 {
            let max_t = {
                let f = self
                    .fibers
                    .get(&fiber)
                    .ok_or_else(|| LoError::NotFound(format!("{fiber}")))?;
                if f.pending_messages.is_empty() {
                    break;
                }
                f.pending_messages
                    .iter()
                    .map(|m| m.deliver_at_ms)
                    .fold(f.clock_ms, f64::max)
            };
            self.advance_until(fiber, max_t)?;
        }
        Ok(())
    }

    /// Advances virtual physical time on `fiber` to `target_ms`, physically evicting expired
    /// `TemporalTrace` samples (`age > W`) *before* delivering arriving delayed messages (`d`).
    pub fn advance_until(&mut self, fiber: FiberId, target_ms: f64) -> Result<(), LoError> {
        self.ensure_junction_trace_windows(fiber);
        loop {
            let next_idx = {
                let f = self
                    .fibers
                    .get(&fiber)
                    .ok_or_else(|| LoError::NotFound(format!("{fiber}")))?;
                f.pending_messages
                    .iter()
                    .enumerate()
                    // Preserve the legacy cell tolerance. A positive-delay
                    // relay must never run before its own deadline.
                    .filter(|(_, m)| {
                        m.deliver_at_ms <= target_ms
                            || (m.relay.is_none()
                                && !m.field_wake
                                && m.deliver_at_ms <= target_ms + 1e-9)
                    })
                    .min_by(|(_, a), (_, b)| {
                        a.deliver_at_ms
                            .partial_cmp(&b.deliver_at_ms)
                            .unwrap_or(std::cmp::Ordering::Equal)
                            .then_with(|| a.seq.cmp(&b.seq))
                    })
                    .map(|(idx, _)| idx)
            };

            let Some(idx) = next_idx else {
                break;
            };

            let mut msg = {
                let f = self.fibers.get_mut(&fiber).unwrap();
                let m = f.pending_messages.remove(idx);
                f.clock_ms = f.clock_ms.max(m.deliver_at_ms);
                // Physical finite-window eviction runs BEFORE delivery!
                for tr in f.traces.values_mut() {
                    tr.prune_expired_at(m.deliver_at_ms);
                }
                m
            };

            if msg.field_wake {
                let Some(value) = self.sample_view(fiber, msg.target_cell) else {
                    continue;
                };
                msg.payload = value;
            }
            if let Some(address) = msg.relay {
                if let Some((uid, owner, frame, body)) =
                    self.receive_relay(fiber, address, msg.payload)?
                {
                    self.exec_rule_stmts(owner, fiber, uid, &frame, &body)?;
                }
                continue;
            }
            self.write_cell_internal(
                fiber,
                msg.target_cell,
                msg.payload.clone(),
                msg.deliver_at_ms,
            )?;

            let watching_junctions: Vec<JunctionId> = self
                .junctions
                .values()
                .filter(|j| {
                    msg.notify_junction == Some(j.id) || j.outcome_cells.contains(&msg.target_cell)
                })
                .map(|j| j.id)
                .collect();

            for jid in watching_junctions {
                let encounter = {
                    let f = self.fibers.get(&fiber).unwrap();
                    let j = &self.junctions[&jid];
                    let passive_status_snapshot: Vec<(CellId, Value)> = j
                        .passive_status_cells
                        .iter()
                        .map(|&cid| {
                            let v = f
                                .traces
                                .get(&cid)
                                .and_then(|t| t.current())
                                .map(|s| s.value.clone())
                                .unwrap_or(Value::Unbound);
                            (cid, v)
                        })
                        .collect();

                    let mut retained_stimulus = None;
                    let candidate_stim_cells: Vec<CellId> = if let Some(sc) = msg.stimulus_cell {
                        vec![sc]
                    } else {
                        j.stimulus_cells.clone()
                    };
                    for sc in candidate_stim_cells {
                        if let Some(sample) = f.traces.get(&sc).and_then(|t| t.current()) {
                            retained_stimulus =
                                Some((sc, sample.value.clone(), sample.timestamp_ms));
                            break;
                        }
                    }

                    JunctionEncounter {
                        arrival_ms: msg.deliver_at_ms,
                        arrived_cell: msg.target_cell,
                        arrived_value: msg.payload.clone(),
                        passive_status_snapshot,
                        retained_stimulus,
                        preceding_act: f.last_act_invoked.clone(),
                    }
                };
                if let Some(j_mut) = self.junctions.get_mut(&jid) {
                    j_mut.encounter_log.push(encounter);
                }
            }

            self.fire_unit_signal_triggers(fiber, msg.target_cell, &msg.payload)?;
            self.trigger_contact_couplings(fiber, msg.target_cell, &msg.payload)?;
        }

        let f = self
            .fibers
            .get_mut(&fiber)
            .ok_or_else(|| LoError::NotFound(format!("{fiber}")))?;
        f.clock_ms = f.clock_ms.max(target_ms);
        for tr in f.traces.values_mut() {
            tr.prune_expired_at(target_ms);
        }
        Ok(())
    }

    fn fire_unit_signal_triggers(
        &mut self,
        fiber: FiberId,
        written_cell: CellId,
        written_val: &Value,
    ) -> Result<(), LoError> {
        let matching: Vec<(UnitId, CallerId, Vec<RuleStmt>)> = self
            .units
            .values()
            .filter(|u| u.active)
            .flat_map(|u| {
                let uid = u.id;
                let owner = u.owner;
                u.signal_triggers
                    .iter()
                    .filter(|t| {
                        t.watch_cell == written_cell
                            && !matches!(written_val, Value::Unbound)
                            && !t
                                .ignore_values
                                .iter()
                                .any(|ig| values_agree(ig, written_val, 1e-9))
                    })
                    .map(move |t| (uid, owner, t.program.clone()))
            })
            .collect();

        for (uid, owner, prog) in matching {
            let _ = self.exec_rule_stmts(owner, fiber, uid, written_val, &prog)?;
        }
        Ok(())
    }

    fn trigger_contact_couplings(
        &mut self,
        fiber: FiberId,
        written_cell: CellId,
        written_val: &Value,
    ) -> Result<(), LoError> {
        let triggered: Vec<(JunctionId, f64, Option<CellId>, Option<ActPortId>)> = self
            .junctions
            .values()
            .flat_map(|j| {
                j.couplings
                    .iter()
                    .filter(|c| {
                        c.trigger_cell == written_cell
                            && c.trigger_match
                                .as_ref()
                                .map(|m| values_agree(m, written_val, 1e-9))
                                .unwrap_or(!matches!(written_val, Value::Unbound))
                    })
                    .map(move |c| {
                        (
                            j.id,
                            j.transport_delay_ms,
                            c.forward_to_cell,
                            c.responder_act,
                        )
                    })
            })
            .collect();

        for (jid, transport_delay_ms, fwd_cell, resp_act) in triggered {
            if let Some(dst_cell) = fwd_cell {
                let from_u = self
                    .junctions
                    .get(&jid)
                    .and_then(|j| j.member_units.first().copied())
                    .unwrap_or(UnitId(0));
                self.schedule_delayed_signal(
                    fiber,
                    from_u,
                    dst_cell,
                    written_val.clone(),
                    transport_delay_ms,
                    Some(written_cell),
                    Some(jid),
                )?;
            }
            if let Some(aid) = resp_act {
                if transport_delay_ms > 0.0 {
                    let cur_t = self.fibers[&fiber].clock_ms;
                    self.advance_until(fiber, cur_t + transport_delay_ms)?;
                }
                let caller = self.junctions[&jid].constructor_caller;
                let _ = self.invoke_act_port(caller, fiber, aid, written_val.clone())?;
            }
        }
        Ok(())
    }

    fn eval_unit_graph(
        &mut self,
        fiber: FiberId,
        unit_id: UnitId,
        arg: &Value,
        graph: &OpGraph,
    ) -> Result<Value, LoError> {
        let all_priv = self.all_private_cells();
        let unit_priv = self
            .units
            .get(&unit_id)
            .map(|u| u.private_cells.clone())
            .unwrap_or_default();
        let (outs, ops) = {
            let f = self
                .fibers
                .get(&fiber)
                .ok_or_else(|| LoError::NotFound(format!("{fiber}")))?;
            let view = UnitRuleIrView {
                fiber: f,
                cells: &self.cells,
                unit_private_cells: &unit_priv,
                all_private_cells: &all_priv,
                arg,
            };
            let (outs, _, ops) = graph.eval(&view, None)?;
            (outs, ops)
        };
        self.meter.steady_eval_ops += ops;
        Ok(outs.into_iter().next().unwrap_or(Value::Unbound))
    }

    fn value_is_truthy(v: &Value) -> bool {
        match v {
            Value::Bool(b) => *b,
            Value::ExactInt(n) => *n != 0,
            Value::Float(x) => x.abs() > 1e-12,
            _ => false,
        }
    }

    fn exec_rule_stmts(
        &mut self,
        caller: CallerId,
        fiber: FiberId,
        unit_id: UnitId,
        arg: &Value,
        stmts: &[RuleStmt],
    ) -> Result<StmtFlow, LoError> {
        for st in stmts {
            match st {
                RuleStmt::OpenField { target } => self.open_field(fiber, unit_id, *target)?,
                RuleStmt::Support {
                    field,
                    slot,
                    label,
                    pairs,
                } => {
                    let address = self.eval_unit_graph(fiber, unit_id, arg, field)?;
                    let key = self
                        .eval_unit_graph(fiber, unit_id, arg, slot)?
                        .as_exact_int()
                        .ok_or_else(|| {
                            LoError::TypeError("support slot must be an exact integer".into())
                        })?;
                    let p = self
                        .eval_unit_graph(fiber, unit_id, arg, label)?
                        .as_exact_int()
                        .ok_or_else(|| {
                            LoError::TypeError("support label must be an exact integer".into())
                        })?;
                    let Value::Relation(r) = self.eval_unit_graph(fiber, unit_id, arg, pairs)?
                    else {
                        return Err(LoError::TypeError("support expects a relation".into()));
                    };
                    self.support_field(fiber, unit_id, address, key, p, r)?;
                }
                RuleStmt::Watch {
                    target,
                    field,
                    axis,
                    key,
                } => {
                    let address = self.eval_unit_graph(fiber, unit_id, arg, field)?;
                    let p = self
                        .eval_unit_graph(fiber, unit_id, arg, key)?
                        .as_exact_int()
                        .ok_or_else(|| {
                            LoError::TypeError("watch key must be an exact integer".into())
                        })?;
                    self.bind_view(fiber, unit_id, *target, Some((address, *axis, p)))?;
                }
                RuleStmt::Unwatch { target } => self.bind_view(fiber, unit_id, *target, None)?,
                RuleStmt::Form {
                    target,
                    once,
                    captures,
                    body,
                } => {
                    let mut bindings = BTreeMap::new();
                    for (key, graph) in captures {
                        bindings.insert(
                            key.clone(),
                            self.eval_unit_graph(fiber, unit_id, arg, graph)?,
                        );
                    }
                    self.form_relay(fiber, unit_id, *target, *once, bindings, body)?;
                }
                RuleStmt::Post {
                    port,
                    payload,
                    reply,
                    delay_ms,
                } => {
                    let address = self.eval_unit_graph(fiber, unit_id, arg, port)?;
                    let value = self.eval_unit_graph(fiber, unit_id, arg, payload)?;
                    let back = reply
                        .as_ref()
                        .map(|g| self.eval_unit_graph(fiber, unit_id, arg, g))
                        .transpose()?;
                    self.post_relay(fiber, unit_id, address, value, back, *delay_ms)?;
                }
                RuleStmt::Retire { port } => {
                    let address = self.eval_unit_graph(fiber, unit_id, arg, port)?;
                    self.retire_relay(fiber, unit_id, &address)?;
                }
                RuleStmt::SetCell { target, expr } => {
                    let val = self.eval_unit_graph(fiber, unit_id, arg, expr)?;
                    let now = self.fibers[&fiber].clock_ms;
                    self.write_cell_internal(fiber, *target, val.clone(), now)?;
                    // Synchronously update any Rigid derived Graph operators owned by this unit
                    // that directly depend on `*target` (using sequential write rather than
                    // concurrent same-timestamp claim merging).
                    let dependent_ops: Vec<(OpGraph, Vec<CellId>)> =
                        self.operators
                            .values()
                            .filter_map(|o| {
                                if o.maturity != Maturity::Rigid {
                                    return None;
                                }
                                if !self.units[&unit_id]
                                    .owned_cells
                                    .iter()
                                    .any(|c| o.output_cells.contains(c))
                                {
                                    return None;
                                }
                                let crate::OperatorBody::Graph(g) = &o.body else {
                                    return None;
                                };
                                let reads_target = g.nodes.iter().any(
                                    |n| matches!(n, lo_ir::IrOp::Input(c) if c.cell == *target),
                                );
                                if reads_target {
                                    Some((g.clone(), o.output_cells.clone()))
                                } else {
                                    None
                                }
                            })
                            .collect();
                    for (dep_g, out_cells) in dependent_ops {
                        let derived = self.eval_unit_graph(fiber, unit_id, arg, &dep_g)?;
                        for oc in out_cells {
                            self.write_cell_internal(fiber, oc, derived.clone(), now)?;
                        }
                    }
                    self.fire_unit_signal_triggers(fiber, *target, &val)?;
                    self.trigger_contact_couplings(fiber, *target, &val)?;
                }
                RuleStmt::EmitDelayed {
                    target,
                    expr,
                    delay_ms,
                } => {
                    let val = self.eval_unit_graph(fiber, unit_id, arg, expr)?;
                    let watching_j = self
                        .junctions
                        .values()
                        .find(|j| j.visible_cells.contains(target))
                        .map(|j| j.id);
                    self.schedule_delayed_signal(
                        fiber, unit_id, *target, val, *delay_ms, None, watching_j,
                    )?;
                }
                RuleStmt::If {
                    cond,
                    then_branch,
                    else_branch,
                } => {
                    let cval = self.eval_unit_graph(fiber, unit_id, arg, cond)?;
                    let branch = if Self::value_is_truthy(&cval) {
                        then_branch
                    } else {
                        else_branch
                    };
                    if let StmtFlow::EarlyExit(rec) =
                        self.exec_rule_stmts(caller, fiber, unit_id, arg, branch)?
                    {
                        return Ok(StmtFlow::EarlyExit(rec));
                    }
                }
                RuleStmt::HesitateIf { cond, reason } => {
                    let cval = self.eval_unit_graph(fiber, unit_id, arg, cond)?;
                    if Self::value_is_truthy(&cval) {
                        let ticket = self.governance.mint_ticket();
                        return Ok(StmtFlow::EarlyExit(ActReceipt::Hesitated {
                            ticket,
                            reason: reason.clone(),
                        }));
                    }
                }
                RuleStmt::InvokeBound { binding, arg_expr } => {
                    let sub_arg = self.eval_unit_graph(fiber, unit_id, arg, arg_expr)?;
                    let rec = self.invoke_with_binding(caller, fiber, binding, sub_arg)?;
                    if matches!(
                        rec,
                        ActReceipt::Hesitated { .. }
                            | ActReceipt::AssumptionInvalidated { .. }
                            | ActReceipt::PromiseFault { .. }
                            | ActReceipt::Failed { .. }
                    ) {
                        return Ok(StmtFlow::EarlyExit(rec));
                    }
                }
                RuleStmt::Repeat { count, body } => {
                    for _ in 0..*count {
                        if let StmtFlow::EarlyExit(rec) =
                            self.exec_rule_stmts(caller, fiber, unit_id, arg, body)?
                        {
                            return Ok(StmtFlow::EarlyExit(rec));
                        }
                    }
                }
            }
        }
        Ok(StmtFlow::Continue)
    }

    /// Configures an active-`observe()` coalescing micro-window (`window_ms`) on `fiber`.
    pub fn set_active_observe_coalesce_window(
        &mut self,
        fiber: FiberId,
        window_ms: f64,
    ) -> Result<(), LoError> {
        let f = self
            .fibers
            .get_mut(&fiber)
            .ok_or_else(|| LoError::NotFound(format!("{fiber}")))?;
        f.active_observe_coalesce_ms = window_ms.max(0.0);
        Ok(())
    }

    /// Evaluates a batch of simultaneous `ObservePort` reads arriving in the same concurrent wave
    /// on `fiber`, arbitrating active-probe organs so each distinct upstream active probe fires at
    /// most once per wave (zero probe collisions and zero redundant physical actuations).
    pub fn eval_concurrent_observe_ports(
        &mut self,
        fiber: FiberId,
        requests: &[(CallerId, ObservePortId)],
    ) -> Result<Vec<Value>, LoError> {
        {
            let f = self
                .fibers
                .get_mut(&fiber)
                .ok_or_else(|| LoError::NotFound(format!("{fiber}")))?;
            f.in_concurrent_observe_wave = true;
            f.active_observe_cache.clear();
        }
        let mut results = Vec::with_capacity(requests.len());
        let mut err_opt: Option<LoError> = None;
        for &(caller, obs_id) in requests {
            match self.eval_observe_port(caller, fiber, obs_id) {
                Ok(v) => results.push(v),
                Err(e) => {
                    err_opt = Some(e);
                    break;
                }
            }
        }
        if let Some(f) = self.fibers.get_mut(&fiber) {
            f.in_concurrent_observe_wave = false;
        }
        if let Some(e) = err_opt {
            return Err(e);
        }
        Ok(results)
    }

    /// Evaluates a first-class `ObservePort` on `fiber`.
    pub fn eval_observe_port(
        &mut self,
        caller: CallerId,
        fiber: FiberId,
        obs_id: ObservePortId,
    ) -> Result<Value, LoError> {
        let obs = self
            .observe_ports
            .get(&obs_id)
            .ok_or_else(|| LoError::NotFound(format!("{obs_id}")))?
            .clone();
        let unit = self
            .units
            .get(&obs.unit_id)
            .ok_or_else(|| LoError::NotFound(format!("{}", obs.unit_id)))?;
        if !unit.active {
            return Err(LoError::NotFound(format!(
                "observe port {} belongs to lesioned/inactive unit {}",
                obs.name, unit.name
            )));
        }

        let res = match &obs.body {
            ReactiveObserveIr::GraphEval { graph } => {
                self.eval_unit_graph(fiber, obs.unit_id, &Value::Unbound, graph)
            }
            ReactiveObserveIr::TemporalLatch {
                trigger_cell,
                set_when_equals,
                clear_cell,
                clear_when_equals,
                allocated_latch_cell,
            } => {
                let now = self.fibers[&fiber].clock_ms;
                if let Some(f) = self.fibers.get_mut(&fiber) {
                    for tr in f.traces.values_mut() {
                        tr.prune_expired_at(now);
                    }
                }
                let cur_trig = self.read_cell_raw(fiber, *trigger_cell);
                let cur_clr = self.read_cell_raw(fiber, *clear_cell);
                let mut state = self.read_cell_raw(fiber, *allocated_latch_cell);
                if matches!(state, Value::Unbound) {
                    state = Value::ExactInt(0);
                }
                if values_agree(&cur_clr, clear_when_equals, 1e-9) {
                    state = Value::ExactInt(0);
                }
                if values_agree(&cur_trig, set_when_equals, 1e-9) {
                    state = Value::ExactInt(1);
                }
                self.write_cell_internal(fiber, *allocated_latch_cell, state.clone(), now)?;
                self.meter.steady_eval_ops += 3;
                Ok(state)
            }
            ReactiveObserveIr::EventOrder {
                cell_a,
                val_a,
                cell_b,
                val_b,
                allocated_order_cell,
            } => {
                let (ts_a, ts_b, now) = {
                    let f = self
                        .fibers
                        .get(&fiber)
                        .ok_or_else(|| LoError::NotFound(format!("{fiber}")))?;
                    let find_ts = |cid: CellId, target: &Value| -> Option<f64> {
                        f.traces.get(&cid).and_then(|tr| {
                            tr.samples
                                .iter()
                                .find(|s| values_agree(&s.value, target, 1e-9))
                                .map(|s| s.timestamp_ms)
                        })
                    };
                    (find_ts(*cell_a, val_a), find_ts(*cell_b, val_b), f.clock_ms)
                };
                let ordered = match (ts_a, ts_b) {
                    (Some(ta), Some(tb)) if ta <= tb => Value::ExactInt(1),
                    _ => Value::ExactInt(0),
                };
                self.write_cell_internal(fiber, *allocated_order_cell, ordered.clone(), now)?;
                self.meter.steady_eval_ops += 4;
                Ok(ordered)
            }
            ReactiveObserveIr::ActiveProbeEcho {
                probe_act,
                probe_payload,
                echo_cell,
                raw_echo_tap_cell,
                positive_echoes,
                allocated_sense_cell,
            } => {
                // Concurrent Active-`observe()` Echo-Window Arbitration:
                // If an active concurrent observation wave is open (or an explicit coalescing
                // micro-window is active) and no non-observer state cell has mutated since the
                // in-window probe settled, share the verified echo instead of colliding probes!
                let coalesced_hit = {
                    let f = self
                        .fibers
                        .get(&fiber)
                        .ok_or_else(|| LoError::NotFound(format!("{fiber}")))?;
                    f.active_observe_cache.get(&obs_id).and_then(|cached| {
                        let epoch_clean = cached.non_observer_epoch_marker == f.non_observer_epoch;
                        let within_window = f.in_concurrent_observe_wave
                            || (f.active_observe_coalesce_ms > 0.0
                                && (f.clock_ms - cached.settled_at_ms).abs()
                                    <= f.active_observe_coalesce_ms + 1e-9);
                        if epoch_clean && within_window {
                            Some(cached.sensed.clone())
                        } else {
                            None
                        }
                    })
                };
                if let Some(shared_val) = coalesced_hit {
                    self.meter.coalesced_active_observes += 1;
                    self.meter.steady_eval_ops += 1;
                    self.event_log.push(TraceEvent::ActiveObserveCoalesced {
                        fiber,
                        caller,
                        port: obs_id,
                        value: shared_val.clone(),
                    });
                    if let Some(o_mut) = self.observe_ports.get_mut(&obs_id) {
                        o_mut.invocations += 1;
                    }
                    return Ok(shared_val);
                }

                self.ensure_junction_trace_windows(fiber);
                let epoch_before = self
                    .fibers
                    .get(&fiber)
                    .ok_or_else(|| LoError::NotFound(format!("{fiber}")))?
                    .epoch;

                let probe_receipt =
                    self.invoke_act_port(caller, fiber, *probe_act, probe_payload.clone())?;
                if let ActReceipt::Hesitated { reason, .. } = probe_receipt {
                    return Err(LoError::QuotaExceeded {
                        resource: format!("active_probe_hesitated:{reason}"),
                        limit: 1,
                    });
                }

                self.drain_pending_messages(fiber)?;

                // Verify causal stimulus trace did NOT expire before the echo arrived!
                if let UnitOrigin::GrownAtJunction { junction, .. } =
                    &self.units[&obs.unit_id].origin
                {
                    let j = &self.junctions[junction];
                    if !j.stimulus_cells.is_empty() {
                        let f = &self.fibers[&fiber];
                        let stimulus_alive = j.stimulus_cells.iter().any(|sc| {
                            f.traces
                                .get(sc)
                                .and_then(|tr| tr.current())
                                .map(|s| s.provenance.epoch > epoch_before)
                                .unwrap_or(false)
                        });
                        if !stimulus_alive {
                            return Err(LoError::TraceExpired(format!(
                                "probe stimulus at {junction} expired before echo arrived at t={:.2}ms (window W={:.2}ms)",
                                f.clock_ms, j.trace_window_ms
                            )));
                        }
                    }
                }

                let arrived_echo = {
                    let f = &self.fibers[&fiber];
                    f.traces
                        .get(echo_cell)
                        .and_then(|tr| tr.current())
                        .filter(|s| s.provenance.epoch > epoch_before)
                        .map(|s| s.value.clone())
                        .unwrap_or(Value::Unbound)
                };
                let now = self.fibers[&fiber].clock_ms;
                // Record raw echo into the accessible intermediate tap cell for future Day-2 exaptation!
                self.write_observer_sense_cell_internal(
                    fiber,
                    *raw_echo_tap_cell,
                    arrived_echo.clone(),
                    now,
                )?;

                let is_pos = positive_echoes
                    .iter()
                    .any(|pe| values_agree(&arrived_echo, pe, 1e-9));
                let sensed = if is_pos {
                    Value::ExactInt(1)
                } else {
                    Value::ExactInt(0)
                };
                self.write_observer_sense_cell_internal(
                    fiber,
                    *allocated_sense_cell,
                    sensed.clone(),
                    now,
                )?;
                if let Some(f_mut) = self.fibers.get_mut(&fiber) {
                    let marker = f_mut.non_observer_epoch;
                    f_mut.active_observe_cache.insert(
                        obs_id,
                        CachedActiveObserve {
                            settled_at_ms: now,
                            non_observer_epoch_marker: marker,
                            raw_echo: arrived_echo,
                            sensed: sensed.clone(),
                        },
                    );
                }
                self.meter.steady_eval_ops += 3;
                Ok(sensed)
            }
            ReactiveObserveIr::TapExaptation {
                upstream_obs,
                raw_echo_tap_cell,
                positive_echoes,
                allocated_sense_cell,
            } => {
                // Re-triggers (or coalesces onto!) the already-verified safe upstream active probe organ,
                // then classifies the finer distinction directly from its intermediate `raw_echo_tap_cell`!
                let _ = self.eval_observe_port(caller, fiber, *upstream_obs)?;
                let tap_val = self.read_cell_raw(fiber, *raw_echo_tap_cell);
                let is_pos = positive_echoes
                    .iter()
                    .any(|pe| values_agree(&tap_val, pe, 1e-9));
                let sensed = if is_pos {
                    Value::ExactInt(1)
                } else {
                    Value::ExactInt(0)
                };
                let now = self.fibers[&fiber].clock_ms;
                self.write_observer_sense_cell_internal(
                    fiber,
                    *allocated_sense_cell,
                    sensed.clone(),
                    now,
                )?;
                self.meter.steady_eval_ops += 2;
                Ok(sensed)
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
            } => {
                let cur_up = self.eval_observe_port(caller, fiber, *upstream_obs)?;
                let prev_up = self.read_cell_raw(fiber, *allocated_prev_cell);
                let mut tog = match self.read_cell_raw(fiber, *allocated_toggle_cell) {
                    Value::ExactInt(b) => b & 1,
                    Value::Bool(b) => i64::from(b),
                    _ => 0,
                };
                if !matches!(prev_up, Value::Unbound)
                    && values_agree(&prev_up, edge_from, 1e-9)
                    && values_agree(&cur_up, edge_to, 1e-9)
                {
                    tog = 1 - tog;
                }
                let now = self.fibers[&fiber].clock_ms;
                self.write_observer_sense_cell_internal(
                    fiber,
                    *allocated_prev_cell,
                    cur_up.clone(),
                    now,
                )?;
                self.write_observer_sense_cell_internal(
                    fiber,
                    *allocated_toggle_cell,
                    Value::ExactInt(tog),
                    now,
                )?;
                let sensed =
                    if values_agree(&cur_up, pass_upstream, 1e-9) && tog == (*active_phase & 1) {
                        Value::ExactInt(1)
                    } else {
                        Value::ExactInt(0)
                    };
                self.write_observer_sense_cell_internal(
                    fiber,
                    *allocated_sense_cell,
                    sensed.clone(),
                    now,
                )?;
                self.meter.steady_eval_ops += 4;
                Ok(sensed)
            }
        };
        if res.is_ok() {
            if let Some(o_mut) = self.observe_ports.get_mut(&obs_id) {
                o_mut.invocations += 1;
            }
        }
        res
    }

    fn verify_effect_contract(
        &self,
        fiber: FiberId,
        contract: &EffectContract,
    ) -> (Option<Value>, Value) {
        let raw = self.read_cell_raw(fiber, contract.witness_cell);
        let target_val = if let Some(ptr) = &contract.witness_pointer {
            raw.get_pointer(ptr).cloned().unwrap_or(Value::Unbound)
        } else {
            raw
        };
        if values_agree(&target_val, &contract.expected_witness, 1e-9) {
            (Some(target_val.clone()), target_val)
        } else {
            (None, target_val)
        }
    }

    /// Dynamically resolves the active `ActPort` best fulfilling `public_intent`:
    /// prefers an active junction-grown `Unit` when healthy; falls back to base `Unit` providers
    /// before growth or under Surgical Lesion.
    pub fn resolve_act_port_by_intent(&self, public_intent: &str) -> Result<ActPortId, LoError> {
        let mut best_grown: Option<ActPortId> = None;
        let mut best_base: Option<ActPortId> = None;

        for ap in self.act_ports.values() {
            let Some(ec) = &ap.effect_contract else {
                continue;
            };
            if ec.public_intent != public_intent {
                continue;
            }
            let Some(u) = self.units.get(&ap.unit_id) else {
                continue;
            };
            if !u.active {
                continue;
            }
            match &u.origin {
                UnitOrigin::GrownAtJunction { .. } => best_grown = Some(ap.id),
                UnitOrigin::MountedPackage { .. } => best_base = Some(ap.id),
            }
        }

        best_grown.or(best_base).ok_or_else(|| {
            LoError::NotFound(format!("no active ActPort for intent '{public_intent}'"))
        })
    }

    fn record_junction_frustration_for_port(&mut self, act_id: ActPortId) {
        let Some(ap) = self.act_ports.get(&act_id) else {
            return;
        };
        let witness_opt = ap.effect_contract.as_ref().map(|e| e.witness_cell);
        let uid = ap.unit_id;
        for j in self.junctions.values_mut() {
            let related = j.callable_acts.contains(&act_id)
                || j.grown_unit == Some(uid)
                || witness_opt
                    .map(|wc| j.visible_cells.contains(&wc) || j.outcome_cells.contains(&wc))
                    .unwrap_or(false);
            if related {
                j.frustration_count += 1;
            }
        }
    }

    /// Dispatches a call under explicit `BindingPolicy` (`Pin` vs `Follow`).
    pub fn invoke_with_binding(
        &mut self,
        caller: CallerId,
        fiber: FiberId,
        binding: &BindingPolicy,
        arg: Value,
    ) -> Result<ActReceipt, LoError> {
        match binding {
            BindingPolicy::Follow { required_intent } => {
                self.invoke_by_effect_intent(caller, fiber, required_intent, arg)
            }
            BindingPolicy::Pin {
                target_port,
                pinned_revision,
                verify_witness,
            } => self.invoke_act_port_revision(
                caller,
                fiber,
                *target_port,
                Some((*pinned_revision, *verify_witness)),
                arg,
            ),
        }
    }

    pub fn invoke_by_effect_intent(
        &mut self,
        caller: CallerId,
        fiber: FiberId,
        public_intent: &str,
        arg: Value,
    ) -> Result<ActReceipt, LoError> {
        let act_id = self.resolve_act_port_by_intent(public_intent)?;
        self.invoke_act_port(caller, fiber, act_id, arg)
    }

    pub fn invoke_act_port(
        &mut self,
        caller: CallerId,
        fiber: FiberId,
        act_id: ActPortId,
        arg: Value,
    ) -> Result<ActReceipt, LoError> {
        self.invoke_act_port_revision(caller, fiber, act_id, None, arg)
    }

    fn invoke_act_port_revision(
        &mut self,
        caller: CallerId,
        fiber: FiberId,
        act_id: ActPortId,
        pinned_spec: Option<(u64, bool)>,
        arg: Value,
    ) -> Result<ActReceipt, LoError> {
        self.ensure_junction_trace_windows(fiber);
        let ap = self
            .act_ports
            .get(&act_id)
            .ok_or_else(|| LoError::NotFound(format!("{act_id}")))?
            .clone();
        let unit_origin = {
            let u = self
                .units
                .get(&ap.unit_id)
                .ok_or_else(|| LoError::NotFound(format!("{}", ap.unit_id)))?;
            if !u.active {
                return Err(LoError::NotFound(format!(
                    "act port {} belongs to lesioned/inactive unit {}",
                    ap.name, u.name
                )));
            }
            u.origin.clone()
        };

        let (selected_rev, selected_body, is_pinned_witness_checked) =
            if let Some((pin_rev, check_wit)) = pinned_spec {
                let body = ap.pinned_revisions.get(&pin_rev).cloned().ok_or_else(|| {
                    LoError::NotFound(format!("pinned revision {pin_rev} on {act_id}"))
                })?;
                (pin_rev, body, check_wit)
            } else {
                (ap.revision, ap.body.clone(), false)
            };

        let ops_before = self.meter.steady_eval_ops;
        let completed_before = self.meter.completed_requests;
        let t_start = self
            .fibers
            .get(&fiber)
            .ok_or_else(|| LoError::NotFound(format!("{fiber}")))?
            .clock_ms;

        if matches!(unit_origin, UnitOrigin::MountedPackage { .. }) {
            if let Some((ceiling, reported_limit)) = self.active_actuation_ceiling {
                if self.meter.physical_actuations >= ceiling {
                    return Err(LoError::QuotaExceeded {
                        resource: "constructor_physical_actuations".into(),
                        limit: reported_limit,
                    });
                }
            }
            self.meter.physical_actuations += 1;
        }
        if let Some(ap_mut) = self.act_ports.get_mut(&act_id) {
            ap_mut.invocations += 1;
        }

        let is_outermost_live_tx =
            !self.is_shadow && self.shadow_trial_depth == 0 && self.live_tx_depth == 0;
        let promises_ok_before = if is_outermost_live_tx {
            self.check_pinned_promises_ok(fiber).is_ok()
        } else {
            false
        };
        let pre_tx_fiber = if is_outermost_live_tx && promises_ok_before {
            self.fibers.get(&fiber).cloned()
        } else {
            None
        };

        if let Some(f_mut) = self.fibers.get_mut(&fiber) {
            f_mut.last_act_invoked = Some((act_id, arg.clone()));
        }

        self.live_tx_depth += 1;
        let body_res = self.exec_selected_act_body(
            caller,
            fiber,
            &ap,
            &selected_body,
            selected_rev,
            is_pinned_witness_checked,
            &arg,
            t_start,
            ops_before,
        );
        self.live_tx_depth = self.live_tx_depth.saturating_sub(1);

        let mut receipt = body_res?;

        // Transactional OS-style Promise Commit Gate (TxOS / Speculator model):
        // If a live action transaction tripped any co-resident owner's pinned Promise, atomically
        // roll back FiberState traces & pending messages before commit (0 damage to co-resident
        // owners!) while charging a live_promise_faults penalty.
        if is_outermost_live_tx && promises_ok_before {
            if let Err(LoError::PromiseViolation { promise, residual }) =
                self.check_pinned_promises_ok(fiber)
            {
                let (observed_before_rollback, expected_wit) = if let Some(ec) = &ap.effect_contract
                {
                    let (_, obs) = self.verify_effect_contract(fiber, ec);
                    (obs, ec.expected_witness.clone())
                } else {
                    (
                        Value::Text(format!("PROMISE_FAULT:{promise}")),
                        Value::ExactInt(0),
                    )
                };

                if let Some(mut saved_f) = pre_tx_fiber {
                    if let Some(cur_f) = self.fibers.get(&fiber) {
                        saved_f.clock_ms = saved_f.clock_ms.max(cur_f.clock_ms);
                        saved_f.epoch = saved_f.epoch.max(cur_f.epoch);
                    }
                    self.fibers.insert(fiber, saved_f);
                }
                self.meter.completed_requests = completed_before;
                self.meter.live_promise_faults += 1;

                receipt = if is_pinned_witness_checked {
                    ActReceipt::AssumptionInvalidated {
                        pinned_port: ap.id,
                        pinned_revision: selected_rev,
                        observed_witness: observed_before_rollback,
                        expected_witness: expected_wit,
                    }
                } else {
                    let ticket = self.governance.mint_ticket();
                    ActReceipt::PromiseFault {
                        ticket,
                        violated_promise: promise,
                        reason: residual,
                    }
                };
            }
        }

        if matches!(
            receipt,
            ActReceipt::Failed { .. }
                | ActReceipt::AssumptionInvalidated { .. }
                | ActReceipt::PromiseFault { .. }
        ) {
            self.record_junction_frustration_for_port(act_id);
        }

        if let UnitOrigin::GrownAtJunction { junction, .. } = unit_origin {
            let ok = receipt.is_verified();
            if !ok {
                if let Some(ap_mut) = self.act_ports.get_mut(&act_id) {
                    ap_mut.downward_misses += 1;
                }
                // Even a precondition miss on `Follow` due to partner drift counts as junction frustration
                // unless it was an intentional busy/overload hesitation!
                if let ActReceipt::Hesitated { reason, .. } = &receipt {
                    if reason.contains("still not ready") {
                        if let Some(j_mut) = self.junctions.get_mut(&junction) {
                            j_mut.frustration_count += 1;
                        }
                    }
                }
            }
            let now = self.fibers[&fiber].clock_ms;
            if let Some(j_mut) = self.junctions.get_mut(&junction) {
                j_mut.downward_feedback_log.push(DownwardFeedbackSample {
                    timestamp_ms: now,
                    caller,
                    act_port: act_id,
                    verified: ok,
                    note: if ok {
                        format!("verified@rev{selected_rev}")
                    } else {
                        format!("{receipt:?}")
                    },
                });
            }
        }

        self.event_log.push(TraceEvent::ActPortInvoked {
            fiber,
            caller,
            port: act_id,
            port_name: ap.name,
            arg,
            receipt: receipt.clone(),
        });
        Ok(receipt)
    }

    #[allow(clippy::too_many_arguments)]
    fn exec_selected_act_body(
        &mut self,
        caller: CallerId,
        fiber: FiberId,
        ap: &ActPort,
        selected_body: &ClosedLoopActionIr,
        selected_rev: u64,
        is_pinned_witness_checked: bool,
        arg: &Value,
        t_start: f64,
        ops_before: u64,
    ) -> Result<ActReceipt, LoError> {
        let receipt = match selected_body {
            ClosedLoopActionIr::RuleProgram { stmts } => {
                match self.exec_rule_stmts(caller, fiber, ap.unit_id, arg, stmts)? {
                    StmtFlow::EarlyExit(early) => early,
                    StmtFlow::Continue => {
                        if ap.delivery_delay_ms > 0.0 {
                            let cur_t = self.fibers[&fiber].clock_ms;
                            self.advance_until(fiber, cur_t + ap.delivery_delay_ms)?;
                        }
                        self.drain_pending_messages(fiber)?;
                        self.finalize_action_witness(
                            fiber,
                            ap,
                            selected_rev,
                            is_pinned_witness_checked,
                            t_start,
                            ops_before,
                        )
                    }
                }
            }
            ClosedLoopActionIr::OpenLoopCalibratedSequence {
                prep_act,
                commit_act,
            } => {
                let mut early = None;
                if let Some((paid, parg)) = prep_act {
                    let prec = self.invoke_act_port(caller, fiber, *paid, parg.clone())?;
                    if matches!(
                        prec,
                        ActReceipt::Hesitated { .. }
                            | ActReceipt::PromiseFault { .. }
                            | ActReceipt::Failed { .. }
                    ) {
                        early = Some(prec);
                    }
                }
                if let Some(e) = early {
                    e
                } else {
                    let _ = self.invoke_act_port(caller, fiber, *commit_act, arg.clone())?;
                    self.drain_pending_messages(fiber)?;
                    self.finalize_action_witness(
                        fiber,
                        ap,
                        selected_rev,
                        is_pinned_witness_checked,
                        t_start,
                        ops_before,
                    )
                }
            }
            ClosedLoopActionIr::GuardedActionSequence {
                window_obs,
                pass_value,
                known_busy_echoes,
                prep_act,
                commit_act,
            } => match self.eval_observe_port(caller, fiber, *window_obs) {
                Err(LoError::QuotaExceeded { resource, limit })
                    if resource == "constructor_physical_actuations" =>
                {
                    return Err(LoError::QuotaExceeded { resource, limit });
                }
                Err(e) => {
                    let ticket = self.governance.mint_ticket();
                    ActReceipt::Hesitated {
                        ticket,
                        reason: format!("window guard observation blocked: {e}"),
                    }
                }
                Ok(sensed) => {
                    if !values_agree(&sensed, pass_value, 1e-9) {
                        let raw_tap_val = self
                            .observe_ports
                            .get(window_obs)
                            .and_then(|op| op.raw_tap_cell)
                            .map(|tc| self.read_cell_raw(fiber, tc));
                        let is_known_busy = match (&raw_tap_val, known_busy_echoes.is_empty()) {
                            (_, true) => true,
                            (Some(tv), false) => known_busy_echoes
                                .iter()
                                .any(|be| values_agree(tv, be, 1e-9)),
                            (None, false) => false,
                        };
                        if !is_known_busy && is_pinned_witness_checked {
                            let exp = ap
                                .effect_contract
                                .as_ref()
                                .map(|e| e.expected_witness.clone())
                                .unwrap_or_else(|| pass_value.clone());
                            ActReceipt::AssumptionInvalidated {
                                pinned_port: ap.id,
                                pinned_revision: selected_rev,
                                observed_witness: raw_tap_val.unwrap_or(sensed),
                                expected_witness: exp,
                            }
                        } else {
                            let ticket = self.governance.mint_ticket();
                            let reason = if is_known_busy {
                                "shared window busy/unavailable; non-clobbering guard hesitated"
                                    .into()
                            } else {
                                "unrecognized partner echo still not ready; braking before mutation"
                                    .into()
                            };
                            ActReceipt::Hesitated { ticket, reason }
                        }
                    } else {
                        let mut early = None;
                        if let Some((paid, parg)) = prep_act {
                            let prec = self.invoke_act_port(caller, fiber, *paid, parg.clone())?;
                            if matches!(
                                prec,
                                ActReceipt::Hesitated { .. }
                                    | ActReceipt::PromiseFault { .. }
                                    | ActReceipt::Failed { .. }
                            ) {
                                early = Some(prec);
                            }
                        }
                        if let Some(e) = early {
                            e
                        } else {
                            let _ =
                                self.invoke_act_port(caller, fiber, *commit_act, arg.clone())?;
                            self.drain_pending_messages(fiber)?;
                            self.finalize_action_witness(
                                fiber,
                                ap,
                                selected_rev,
                                is_pinned_witness_checked,
                                t_start,
                                ops_before,
                            )
                        }
                    }
                }
            },
            ClosedLoopActionIr::PreconditionFeedbackChain {
                busy_avoid_obs,
                readiness_obs,
                ready_value,
                prep_act,
                commit_act,
                timeout_ms,
            } => {
                let mut blocked_receipt: Option<ActReceipt> = None;
                if let Some((b_obs, b_val)) = busy_avoid_obs {
                    match self.eval_observe_port(caller, fiber, *b_obs) {
                        Ok(sv) if values_agree(&sv, b_val, 1e-9) => {
                            let ticket = self.governance.mint_ticket();
                            blocked_receipt = Some(ActReceipt::Hesitated {
                                ticket,
                                reason: "shared unit reserved by co-resident owner; non-clobbering brake engaged".into(),
                            });
                        }
                        Err(LoError::QuotaExceeded { resource, limit })
                            if resource == "constructor_physical_actuations" =>
                        {
                            return Err(LoError::QuotaExceeded { resource, limit });
                        }
                        Err(e) => {
                            let ticket = self.governance.mint_ticket();
                            blocked_receipt = Some(ActReceipt::Hesitated {
                                ticket,
                                reason: format!("shared occupancy probe blocked: {e}"),
                            });
                        }
                        Ok(_) => {}
                    }
                }

                if let Some(h) = blocked_receipt {
                    h
                } else {
                    match self.eval_observe_port(caller, fiber, *readiness_obs) {
                        Err(LoError::QuotaExceeded { resource, limit })
                            if resource == "constructor_physical_actuations" =>
                        {
                            return Err(LoError::QuotaExceeded { resource, limit });
                        }
                        Err(e) => {
                            let ticket = self.governance.mint_ticket();
                            ActReceipt::Hesitated {
                                ticket,
                                reason: format!("readiness observation blocked: {e}"),
                            }
                        }
                        Ok(sensed) => {
                            let mut ready_ok = values_agree(&sensed, ready_value, 1e-9);
                            let mut prep_blocked: Option<ActReceipt> = None;

                            if !ready_ok {
                                if let Some((paid, parg)) = prep_act {
                                    let prec =
                                        self.invoke_act_port(caller, fiber, *paid, parg.clone())?;
                                    if matches!(
                                        prec,
                                        ActReceipt::Hesitated { .. }
                                            | ActReceipt::PromiseFault { .. }
                                            | ActReceipt::Failed { .. }
                                    ) {
                                        prep_blocked = Some(prec);
                                    } else {
                                        match self.eval_observe_port(caller, fiber, *readiness_obs)
                                        {
                                            Ok(v2) => {
                                                ready_ok = values_agree(&v2, ready_value, 1e-9);
                                            }
                                            Err(LoError::QuotaExceeded { resource, limit })
                                                if resource
                                                    == "constructor_physical_actuations" =>
                                            {
                                                return Err(LoError::QuotaExceeded {
                                                    resource,
                                                    limit,
                                                });
                                            }
                                            Err(e) => {
                                                let ticket = self.governance.mint_ticket();
                                                prep_blocked = Some(ActReceipt::Hesitated {
                                                    ticket,
                                                    reason: format!(
                                                        "post-prep verification blocked: {e}"
                                                    ),
                                                });
                                            }
                                        }
                                    }
                                }
                            }

                            if let Some(h) = prep_blocked {
                                h
                            } else if !ready_ok {
                                if is_pinned_witness_checked {
                                    let exp = ap
                                        .effect_contract
                                        .as_ref()
                                        .map(|e| e.expected_witness.clone())
                                        .unwrap_or_else(|| ready_value.clone());
                                    ActReceipt::AssumptionInvalidated {
                                        pinned_port: ap.id,
                                        pinned_revision: selected_rev,
                                        observed_witness: sensed,
                                        expected_witness: exp,
                                    }
                                } else {
                                    let ticket = self.governance.mint_ticket();
                                    ActReceipt::Hesitated {
                                        ticket,
                                        reason:
                                            "closed-loop precondition still not ready after prep"
                                                .into(),
                                    }
                                }
                            } else if self.fibers[&fiber].clock_ms - t_start > *timeout_ms {
                                let ticket = self.governance.mint_ticket();
                                ActReceipt::Hesitated {
                                    ticket,
                                    reason: format!(
                                        "precondition chain exceeded timeout {timeout_ms}ms"
                                    ),
                                }
                            } else {
                                let _ =
                                    self.invoke_act_port(caller, fiber, *commit_act, arg.clone())?;
                                self.drain_pending_messages(fiber)?;
                                self.finalize_action_witness(
                                    fiber,
                                    ap,
                                    selected_rev,
                                    is_pinned_witness_checked,
                                    t_start,
                                    ops_before,
                                )
                            }
                        }
                    }
                }
            }
            ClosedLoopActionIr::AlgebraicNullspace { port_id } => {
                let delta = arg.to_numeric_scalar().unwrap_or(0.0);
                match self.steer_emergent_port(caller, fiber, *port_id, delta)? {
                    SteerOutcome::Applied { .. } => {
                        let ticket = self.governance.mint_ticket();
                        ActReceipt::Accepted {
                            ticket,
                            elapsed_ms: 0.0,
                        }
                    }
                    SteerOutcome::ConflictWithPromise {
                        violated_promise,
                        residual,
                        ..
                    } => {
                        let ticket = self.governance.mint_ticket();
                        ActReceipt::Hesitated {
                            ticket,
                            reason: format!(
                                "promise {violated_promise} conflict (residual={residual:.3e})"
                            ),
                        }
                    }
                }
            }
            ClosedLoopActionIr::GuardedFastPath { op_id, .. } => {
                let (outs, _, side_exit) = self.fire_operator(fiber, *op_id, t_start)?;
                if side_exit {
                    let ticket = self.governance.mint_ticket();
                    ActReceipt::Hesitated {
                        ticket,
                        reason: format!("guarded fast path {op_id} took side-exit"),
                    }
                } else {
                    let ticket = self.governance.mint_ticket();
                    let out_cell = self.operators[op_id]
                        .output_cells
                        .first()
                        .copied()
                        .unwrap_or(CellId(0));
                    ActReceipt::VerifiedEffect {
                        ticket,
                        revision_used: selected_rev,
                        witness_cell: out_cell,
                        evidence: outs.into_iter().next().unwrap_or(Value::Unbound),
                        elapsed_ms: 0.0,
                        ops_charged: self.meter.steady_eval_ops - ops_before,
                    }
                }
            }
        };
        Ok(receipt)
    }

    fn finalize_action_witness(
        &mut self,
        fiber: FiberId,
        ap: &ActPort,
        selected_rev: u64,
        is_pinned_witness_checked: bool,
        t_start: f64,
        ops_before: u64,
    ) -> ActReceipt {
        let now = self.fibers[&fiber].clock_ms;
        if let Some(ec) = &ap.effect_contract {
            let (hit, observed) = self.verify_effect_contract(fiber, ec);
            if let Some(ev) = hit {
                self.meter.completed_requests += 1;
                let ticket = self.governance.mint_ticket();
                ActReceipt::VerifiedEffect {
                    ticket,
                    revision_used: selected_rev,
                    witness_cell: ec.witness_cell,
                    evidence: ev,
                    elapsed_ms: now - t_start,
                    ops_charged: self.meter.steady_eval_ops - ops_before,
                }
            } else if is_pinned_witness_checked {
                ActReceipt::AssumptionInvalidated {
                    pinned_port: ap.id,
                    pinned_revision: selected_rev,
                    observed_witness: observed,
                    expected_witness: ec.expected_witness.clone(),
                }
            } else {
                ActReceipt::Failed {
                    reason: format!(
                        "effect contract '{}' missed: observed {}",
                        ec.public_intent, observed
                    ),
                }
            }
        } else {
            let ticket = self.governance.mint_ticket();
            ActReceipt::Accepted {
                ticket,
                elapsed_ms: now - t_start,
            }
        }
    }

    pub fn verify_responsiveness_promises(&mut self, fiber: FiberId) -> Result<(), LoError> {
        if self.responsiveness_promises.is_empty() {
            return Ok(());
        }
        let saved_fiber = self
            .fibers
            .get(&fiber)
            .ok_or_else(|| LoError::NotFound(format!("{fiber}")))?
            .clone();
        let saved_meter = self.meter;
        let saved_log_len = self.event_log.len();
        let saved_ceiling = self.active_actuation_ceiling.take();

        let promises: Vec<ResponsivenessPromise> =
            self.responsiveness_promises.values().cloned().collect();
        let mut check_res = Ok(());

        'outer: for rp in promises {
            for target in &rp.test_setpoints {
                if let Err(e) =
                    self.invoke_act_port(rp.owner, fiber, rp.setpoint_act, target.clone())
                {
                    check_res = Err(e);
                    break 'outer;
                }
                let cur_t = self.fibers[&fiber].clock_ms;
                if rp.max_settling_ms > 0.0 {
                    if let Err(e) = self.advance_until(fiber, cur_t + rp.max_settling_ms) {
                        check_res = Err(e);
                        break 'outer;
                    }
                }
                let observed = self.read_cell_raw(fiber, rp.readout_cell);
                if !values_agree(&observed, target, rp.tolerance) {
                    check_res = Err(LoError::PromiseViolation {
                        promise: rp.id,
                        residual: format!(
                            "responsiveness promise '{}' failed: target={}, observed={}",
                            rp.name, target, observed
                        ),
                    });
                    break 'outer;
                }
            }
        }

        self.fibers.insert(fiber, saved_fiber);
        self.meter = saved_meter;
        self.meter.adaptation_ops += 6;
        self.event_log.truncate(saved_log_len);
        self.active_actuation_ceiling = saved_ceiling;
        check_res
    }

    pub fn open_construct_cap(
        &mut self,
        caller: CallerId,
        fiber: FiberId,
        junction_id: JunctionId,
    ) -> Result<ConstructCap<'_>, LoError> {
        let charter = self
            .caller_charters
            .get(&caller)
            .ok_or(LoError::PermissionDenied {
                caller,
                required: Rights::CONSTRUCT,
                held: Rights::NONE,
            })?;
        if !charter.rights.contains(Rights::CONSTRUCT) {
            return Err(LoError::PermissionDenied {
                caller,
                required: Rights::CONSTRUCT,
                held: charter.rights,
            });
        }
        if !self.junctions.contains_key(&junction_id) {
            return Err(LoError::NotFound(format!("{junction_id}")));
        }
        if !self.fibers.contains_key(&fiber) {
            return Err(LoError::NotFound(format!("{fiber}")));
        }
        Ok(ConstructCap {
            space: self,
            caller,
            fiber,
            junction_id,
            hard_actuation_ceiling: None,
        })
    }

    /// Opens a `ConstructCap` permanently bounded by an unforgeable kernel-enforced pre-execution
    /// physical actuation ceiling (`max_physical_actuations`) for its entire lifetime.
    pub fn open_construct_cap_with_actuation_limit(
        &mut self,
        caller: CallerId,
        fiber: FiberId,
        junction_id: JunctionId,
        max_physical_actuations: usize,
    ) -> Result<ConstructCap<'_>, LoError> {
        let mut cap = self.open_construct_cap(caller, fiber, junction_id)?;
        let hard = (
            cap.space
                .meter
                .physical_actuations
                .saturating_add(max_physical_actuations as u64),
            max_physical_actuations as u64,
        );
        cap.hard_actuation_ceiling = Some(hard);
        cap.space.active_actuation_ceiling = Some(hard);
        Ok(cap)
    }

    pub(crate) fn build_junction_view(
        &mut self,
        caller: CallerId,
        fiber: FiberId,
        junction_id: JunctionId,
    ) -> Result<JunctionView, LoError> {
        self.ensure_junction_trace_windows(fiber);
        let charter = self
            .caller_charters
            .get(&caller)
            .ok_or(LoError::PermissionDenied {
                caller,
                required: Rights::OBSERVE | Rights::CONSTRUCT,
                held: Rights::NONE,
            })?
            .clone();
        if !charter.rights.contains(Rights::CONSTRUCT) {
            return Err(LoError::PermissionDenied {
                caller,
                required: Rights::CONSTRUCT,
                held: charter.rights,
            });
        }

        let privates = self.all_private_cells();
        let j = self
            .junctions
            .get(&junction_id)
            .ok_or_else(|| LoError::NotFound(format!("{junction_id}")))?
            .clone();

        let now_ms = {
            let f = self
                .fibers
                .get_mut(&fiber)
                .ok_or_else(|| LoError::NotFound(format!("{fiber}")))?;
            for tr in f.traces.values_mut() {
                tr.prune_expired_at(f.clock_ms);
            }
            f.clock_ms
        };

        let f = &self.fibers[&fiber];
        let mut visible_traces: BTreeMap<CellId, Vec<TraceSample>> = BTreeMap::new();
        let mut cell_names = BTreeMap::new();

        for &cid in j
            .visible_cells
            .iter()
            .chain(j.allocated_state_cells.iter())
            .chain(j.intermediate_tap_cells.iter())
        {
            if privates.contains(&cid) {
                continue;
            }
            let Some(spec) = self.cells.get(&cid) else {
                continue;
            };
            if spec.sealed || !charter.facet.can_observe_cell(cid) {
                continue;
            }
            cell_names.insert(cid, spec.name.clone());
            let samples: Vec<TraceSample> = f
                .traces
                .get(&cid)
                .map(|tr| {
                    tr.samples
                        .iter()
                        .filter(|s| now_ms - s.timestamp_ms <= j.trace_window_ms + 1e-9)
                        .cloned()
                        .collect()
                })
                .unwrap_or_default();
            visible_traces.insert(cid, samples);
        }

        let available_observe_ports: Vec<PublicObservePortSummary> = j
            .observable_ports
            .iter()
            .filter_map(|oid| self.observe_ports.get(oid))
            .filter(|op| {
                self.units
                    .get(&op.unit_id)
                    .map(|u| u.active)
                    .unwrap_or(false)
            })
            .map(|op| PublicObservePortSummary {
                id: op.id,
                unit_id: op.unit_id,
                name: op.name.clone(),
                anchor: op.anchor.clone(),
                raw_tap_cell: op.raw_tap_cell,
            })
            .collect();

        let available_act_ports: Vec<PublicActPortSummary> = j
            .callable_acts
            .iter()
            .filter_map(|aid| self.act_ports.get(aid))
            .filter(|ap| {
                self.units
                    .get(&ap.unit_id)
                    .map(|u| u.active)
                    .unwrap_or(false)
            })
            .map(|ap| PublicActPortSummary {
                id: ap.id,
                unit_id: ap.unit_id,
                name: ap.name.clone(),
                revision: ap.revision,
                is_probe_safe: ap.is_probe_safe,
                accepted_args_hint: ap.accepted_args_hint.clone(),
                effect_contract: ap.effect_contract.clone(),
            })
            .collect();

        let remaining_state_quota = charter
            .quota
            .max_junction_state_allocs
            .saturating_sub(j.allocated_state_cells.len());

        Ok(JunctionView {
            junction_id,
            junction_name: j.name,
            member_units: j.member_units,
            now_ms,
            trace_window_ms: j.trace_window_ms,
            frustration_count: j.frustration_count,
            remaining_state_quota,
            cell_names,
            passive_status_cells: j.passive_status_cells,
            stimulus_cells: j.stimulus_cells,
            outcome_cells: j.outcome_cells,
            allocated_state_cells: j.allocated_state_cells,
            intermediate_tap_cells: j.intermediate_tap_cells,
            visible_traces,
            encounters: j.encounter_log,
            downward_feedback: j.downward_feedback_log,
            available_observe_ports,
            available_act_ports,
        })
    }

    pub(crate) fn junction_alloc_local_state(
        &mut self,
        caller: CallerId,
        fiber: FiberId,
        junction_id: JunctionId,
        label: &str,
        initial_value: Value,
        expose_as_tap: bool,
    ) -> Result<CellId, LoError> {
        let limit = self
            .caller_charters
            .get(&caller)
            .ok_or(LoError::PermissionDenied {
                caller,
                required: Rights::CONSTRUCT,
                held: Rights::NONE,
            })?
            .quota
            .max_junction_state_allocs;
        let cur_allocs = self
            .junctions
            .get(&junction_id)
            .ok_or_else(|| LoError::NotFound(format!("{junction_id}")))?
            .allocated_state_cells
            .len();
        if cur_allocs >= limit {
            return Err(LoError::QuotaExceeded {
                resource: "junction_state_allocs".into(),
                limit: limit as u64,
            });
        }

        let j_name = self.junctions[&junction_id].name.clone();
        let base_name = format!("{j_name}::{label}");
        let existing_same = self
            .cells
            .values()
            .filter(|c| c.name == base_name || c.name.starts_with(&format!("{base_name}_rev")))
            .count();
        let full_name = if existing_same == 0 {
            base_name
        } else {
            format!("{base_name}_rev{}", existing_same + 1)
        };
        let cell_id = self.register_cell(full_name.clone(), false, 16)?;
        let now = self
            .fibers
            .get(&fiber)
            .ok_or_else(|| LoError::NotFound(format!("{fiber}")))?
            .clock_ms;
        self.write_cell_internal(fiber, cell_id, initial_value, now)?;
        self.meter.adaptation_ops += 4;

        let grown_u = self.ensure_junction_grown_unit(caller, junction_id, "junction_alloc")?;
        if let Some(u_mut) = self.units.get_mut(&grown_u) {
            u_mut.owned_cells.push(cell_id);
        }
        if let Some(j_mut) = self.junctions.get_mut(&junction_id) {
            j_mut.allocated_state_cells.push(cell_id);
            if expose_as_tap && !j_mut.intermediate_tap_cells.contains(&cell_id) {
                j_mut.intermediate_tap_cells.push(cell_id);
            }
        }
        self.event_log.push(TraceEvent::JunctionAllocatedState {
            junction: junction_id,
            cell: cell_id,
            label: full_name,
        });
        Ok(cell_id)
    }

    pub(crate) fn junction_issue_probe(
        &mut self,
        caller: CallerId,
        fiber: FiberId,
        junction_id: JunctionId,
        act_port: ActPortId,
        payload: Value,
    ) -> Result<ProbeObservation, LoError> {
        let j = self
            .junctions
            .get(&junction_id)
            .ok_or_else(|| LoError::NotFound(format!("{junction_id}")))?
            .clone();
        if !j.callable_acts.contains(&act_port) {
            return Err(LoError::PermissionDenied {
                caller,
                required: Rights::CONSTRUCT,
                held: Rights::OBSERVE,
            });
        }

        let (emitted_at_ms, epoch_before) = {
            let f = self
                .fibers
                .get(&fiber)
                .ok_or_else(|| LoError::NotFound(format!("{fiber}")))?;
            (f.clock_ms, f.epoch)
        };
        self.meter.adaptation_ops += 3;
        let _ = self.invoke_act_port(caller, fiber, act_port, payload)?;
        self.drain_pending_messages(fiber)?;
        let settled_at_ms = self.fibers[&fiber].clock_ms;

        let violated_promise = self.check_pinned_promises_ok(fiber).is_err();

        let f = &self.fibers[&fiber];
        let mut surviving_stimuli = Vec::new();
        for &sc in &j.stimulus_cells {
            if let Some(tr) = f.traces.get(&sc) {
                for s in &tr.samples {
                    if s.provenance.epoch > epoch_before {
                        surviving_stimuli.push((sc, s.clone()));
                    }
                }
            }
        }

        let mut arrived_cells = Vec::new();
        for &vc in j
            .visible_cells
            .iter()
            .chain(j.intermediate_tap_cells.iter())
        {
            if let Some(tr) = f.traces.get(&vc) {
                if let Some(cur) = tr.current() {
                    if cur.provenance.epoch > epoch_before {
                        arrived_cells.push((vc, cur.value.clone()));
                    }
                }
            }
        }

        self.advance_until(fiber, settled_at_ms + 1.0)?;

        Ok(ProbeObservation {
            emitted_at_ms,
            settled_at_ms,
            surviving_stimuli,
            arrived_cells,
            violated_promise,
        })
    }

    pub(crate) fn junction_eval_observe_port(
        &mut self,
        caller: CallerId,
        fiber: FiberId,
        junction_id: JunctionId,
        obs_id: ObservePortId,
    ) -> Result<Value, LoError> {
        let j = self
            .junctions
            .get(&junction_id)
            .ok_or_else(|| LoError::NotFound(format!("{junction_id}")))?;
        if !j.observable_ports.contains(&obs_id) {
            return Err(LoError::PermissionDenied {
                caller,
                required: Rights::OBSERVE,
                held: Rights::NONE,
            });
        }
        self.eval_observe_port(caller, fiber, obs_id)
    }

    fn ensure_junction_grown_unit(
        &mut self,
        caller: CallerId,
        junction_id: JunctionId,
        constructor_name: &str,
    ) -> Result<UnitId, LoError> {
        if let Some(uid) = self.junctions.get(&junction_id).and_then(|j| j.grown_unit) {
            return Ok(uid);
        }
        let j = self.junctions[&junction_id].clone();
        let uid = self.mount_unit(
            caller,
            format!("{}_grown_unit", j.name),
            UnitOrigin::GrownAtJunction {
                junction: junction_id,
                parent_units: j.member_units.clone(),
                constructor_name: constructor_name.to_string(),
            },
            Vec::new(),
            BTreeSet::new(),
        )?;
        if let Some(j_mut) = self.junctions.get_mut(&junction_id) {
            j_mut.grown_unit = Some(uid);
        }
        Ok(uid)
    }

    fn verify_junction_observe_locality(
        &self,
        caller: CallerId,
        junction_id: JunctionId,
        ir: &ReactiveObserveIr,
    ) -> Result<(), LoError> {
        let j = self
            .junctions
            .get(&junction_id)
            .ok_or_else(|| LoError::NotFound(format!("{junction_id}")))?;
        let allowed_cells: BTreeSet<CellId> = j
            .visible_cells
            .iter()
            .chain(j.allocated_state_cells.iter())
            .chain(j.intermediate_tap_cells.iter())
            .copied()
            .collect();
        let privates = self.all_private_cells();

        let check_cell = |cid: CellId| -> Result<(), LoError> {
            if privates.contains(&cid) || !allowed_cells.contains(&cid) {
                return Err(LoError::SealedCellAccess { caller, cell: cid });
            }
            Ok(())
        };

        match ir {
            ReactiveObserveIr::GraphEval { graph } => {
                for node in &graph.nodes {
                    if let lo_ir::IrOp::Input(c) = node {
                        check_cell(c.cell)?;
                    }
                }
            }
            ReactiveObserveIr::TemporalLatch {
                trigger_cell,
                clear_cell,
                allocated_latch_cell,
                ..
            } => {
                check_cell(*trigger_cell)?;
                check_cell(*clear_cell)?;
                check_cell(*allocated_latch_cell)?;
            }
            ReactiveObserveIr::EventOrder {
                cell_a,
                cell_b,
                allocated_order_cell,
                ..
            } => {
                check_cell(*cell_a)?;
                check_cell(*cell_b)?;
                check_cell(*allocated_order_cell)?;
            }
            ReactiveObserveIr::ActiveProbeEcho {
                probe_act,
                echo_cell,
                raw_echo_tap_cell,
                allocated_sense_cell,
                ..
            } => {
                if !j.callable_acts.contains(probe_act) {
                    return Err(LoError::PermissionDenied {
                        caller,
                        required: Rights::CONSTRUCT,
                        held: Rights::OBSERVE,
                    });
                }
                check_cell(*echo_cell)?;
                check_cell(*raw_echo_tap_cell)?;
                check_cell(*allocated_sense_cell)?;
            }
            ReactiveObserveIr::TapExaptation {
                upstream_obs,
                raw_echo_tap_cell,
                allocated_sense_cell,
                ..
            } => {
                if !j.observable_ports.contains(upstream_obs) {
                    return Err(LoError::PermissionDenied {
                        caller,
                        required: Rights::CONSTRUCT,
                        held: Rights::OBSERVE,
                    });
                }
                check_cell(*raw_echo_tap_cell)?;
                check_cell(*allocated_sense_cell)?;
            }
            ReactiveObserveIr::EdgeToggle {
                upstream_obs,
                allocated_prev_cell,
                allocated_toggle_cell,
                allocated_sense_cell,
                ..
            } => {
                if !j.observable_ports.contains(upstream_obs) {
                    return Err(LoError::PermissionDenied {
                        caller,
                        required: Rights::CONSTRUCT,
                        held: Rights::OBSERVE,
                    });
                }
                check_cell(*allocated_prev_cell)?;
                check_cell(*allocated_toggle_cell)?;
                check_cell(*allocated_sense_cell)?;
            }
        }
        Ok(())
    }

    #[allow(clippy::too_many_arguments)]
    pub(crate) fn junction_publish_observe_port(
        &mut self,
        caller: CallerId,
        fiber: FiberId,
        junction_id: JunctionId,
        constructor_name: &str,
        port_name: &str,
        anchor: SemanticAnchor,
        ir: ReactiveObserveIr,
    ) -> Result<ObservePortId, LoError> {
        self.verify_junction_observe_locality(caller, junction_id, &ir)?;
        self.check_pinned_promises_ok(fiber)?;
        self.verify_responsiveness_promises(fiber)?;

        let uid = self.ensure_junction_grown_unit(caller, junction_id, constructor_name)?;

        // Allocate an immutable ObservePortId per revision so `Pin` callers pinned to earlier
        // ActPort revisions keep referencing the exact frozen observer body they audited!
        let prev_count = self.units[&uid]
            .observe_ports
            .iter()
            .filter(|oid| {
                let n = &self.observe_ports[oid].name;
                n == port_name || n.starts_with(&format!("{port_name}_rev"))
            })
            .count();

        let (published_name, rev_num) = if prev_count == 0 {
            (port_name.to_string(), 1u64)
        } else {
            let r = (prev_count + 1) as u64;
            (format!("{port_name}_rev{r}"), r)
        };

        let obs_id = self.register_unit_observe_port(uid, &published_name, anchor.clone(), ir)?;
        if let Some(op_mut) = self.observe_ports.get_mut(&obs_id) {
            op_mut.revision = rev_num;
        }

        if let Some(j_mut) = self.junctions.get_mut(&junction_id) {
            if !j_mut.observable_ports.contains(&obs_id) {
                j_mut.observable_ports.push(obs_id);
            }
        }
        self.meter.adaptation_ops += 8;
        self.event_log.push(TraceEvent::ObservePortPublished {
            junction: junction_id,
            unit: uid,
            port: obs_id,
            name: port_name.to_string(),
            anchor,
        });
        Ok(obs_id)
    }

    #[allow(clippy::too_many_arguments)]
    pub(crate) fn junction_publish_act_port(
        &mut self,
        caller: CallerId,
        fiber: FiberId,
        junction_id: JunctionId,
        constructor_name: &str,
        port_name: &str,
        effect_contract: Option<EffectContract>,
        ir: ClosedLoopActionIr,
    ) -> Result<ActPortId, LoError> {
        {
            let j = self
                .junctions
                .get(&junction_id)
                .ok_or_else(|| LoError::NotFound(format!("{junction_id}")))?;
            match &ir {
                ClosedLoopActionIr::OpenLoopCalibratedSequence {
                    prep_act,
                    commit_act,
                } => {
                    if let Some((paid, _)) = prep_act {
                        if !j.callable_acts.contains(paid) {
                            return Err(LoError::PermissionDenied {
                                caller,
                                required: Rights::CONSTRUCT,
                                held: Rights::OBSERVE,
                            });
                        }
                    }
                    if !j.callable_acts.contains(commit_act) {
                        return Err(LoError::PermissionDenied {
                            caller,
                            required: Rights::CONSTRUCT,
                            held: Rights::OBSERVE,
                        });
                    }
                }
                ClosedLoopActionIr::GuardedActionSequence {
                    window_obs,
                    prep_act,
                    commit_act,
                    ..
                } => {
                    if !j.observable_ports.contains(window_obs)
                        || !j.callable_acts.contains(commit_act)
                    {
                        return Err(LoError::PermissionDenied {
                            caller,
                            required: Rights::CONSTRUCT,
                            held: Rights::OBSERVE,
                        });
                    }
                    if let Some((paid, _)) = prep_act {
                        if !j.callable_acts.contains(paid) {
                            return Err(LoError::PermissionDenied {
                                caller,
                                required: Rights::CONSTRUCT,
                                held: Rights::OBSERVE,
                            });
                        }
                    }
                }
                ClosedLoopActionIr::PreconditionFeedbackChain {
                    busy_avoid_obs,
                    readiness_obs,
                    prep_act,
                    commit_act,
                    ..
                } => {
                    if let Some((bobs, _)) = busy_avoid_obs {
                        if !j.observable_ports.contains(bobs) {
                            return Err(LoError::PermissionDenied {
                                caller,
                                required: Rights::CONSTRUCT,
                                held: Rights::OBSERVE,
                            });
                        }
                    }
                    if !j.observable_ports.contains(readiness_obs)
                        || !j.callable_acts.contains(commit_act)
                    {
                        return Err(LoError::PermissionDenied {
                            caller,
                            required: Rights::CONSTRUCT,
                            held: Rights::OBSERVE,
                        });
                    }
                    if let Some((paid, _)) = prep_act {
                        if !j.callable_acts.contains(paid) {
                            return Err(LoError::PermissionDenied {
                                caller,
                                required: Rights::CONSTRUCT,
                                held: Rights::OBSERVE,
                            });
                        }
                    }
                }
                ClosedLoopActionIr::RuleProgram { stmts } => {
                    let allowed_cells: BTreeSet<CellId> = j
                        .visible_cells
                        .iter()
                        .chain(j.allocated_state_cells.iter())
                        .chain(j.intermediate_tap_cells.iter())
                        .copied()
                        .collect();
                    let privates = self.all_private_cells();
                    self.verify_junction_rule_locality(
                        caller,
                        j,
                        &allowed_cells,
                        &privates,
                        stmts,
                    )?;
                }
                _ => {}
            }
            if let Some(ec) = &effect_contract {
                if self.all_private_cells().contains(&ec.witness_cell)
                    || !j.visible_cells.contains(&ec.witness_cell)
                {
                    return Err(LoError::SealedCellAccess {
                        caller,
                        cell: ec.witness_cell,
                    });
                }
            }
        }

        self.check_pinned_promises_ok(fiber)?;
        self.verify_responsiveness_promises(fiber)?;

        let uid = self.ensure_junction_grown_unit(caller, junction_id, constructor_name)?;
        let public_intent = effect_contract.as_ref().map(|e| e.public_intent.clone());

        // Check if an `ActPort` with `port_name` already exists on `uid`:
        // if so, bump `revision` and preserve all `pinned_revisions` so `Pin` callers stay frozen!
        let existing_act = self.units[&uid]
            .act_ports
            .iter()
            .copied()
            .find(|aid| self.act_ports[aid].name == port_name);

        let act_id = if let Some(aid) = existing_act {
            let ap_mut = self.act_ports.get_mut(&aid).unwrap();
            ap_mut.revision += 1;
            let new_rev = ap_mut.revision;
            ap_mut.pinned_revisions.insert(new_rev, ir.clone());
            ap_mut.body = ir;
            if effect_contract.is_some() {
                ap_mut.effect_contract = effect_contract;
            }
            aid
        } else {
            self.register_unit_act_port(
                uid,
                port_name,
                false,
                Vec::new(),
                effect_contract,
                ir,
                0.0,
            )?
        };

        if let Some(j_mut) = self.junctions.get_mut(&junction_id) {
            if !j_mut.callable_acts.contains(&act_id) {
                j_mut.callable_acts.push(act_id);
            }
            // Reset frustration counter after successful verified growth/re-calibration
            j_mut.frustration_count = 0;
        }
        self.meter.adaptation_ops += 10;
        self.event_log.push(TraceEvent::ActPortPublished {
            junction: junction_id,
            unit: uid,
            port: act_id,
            name: port_name.to_string(),
            public_intent,
        });
        Ok(act_id)
    }

    fn verify_junction_rule_locality(
        &self,
        caller: CallerId,
        j: &Junction,
        allowed_cells: &BTreeSet<CellId>,
        privates: &BTreeSet<CellId>,
        stmts: &[RuleStmt],
    ) -> Result<(), LoError> {
        let check_cell = |cid: CellId| -> Result<(), LoError> {
            if privates.contains(&cid) || !allowed_cells.contains(&cid) {
                return Err(LoError::SealedCellAccess { caller, cell: cid });
            }
            Ok(())
        };
        let check_graph = |g: &OpGraph| -> Result<(), LoError> {
            for c in g.referenced_coords() {
                check_cell(c.cell)?;
            }
            Ok(())
        };

        for st in stmts {
            match st {
                // Constructor sandboxes have a fixed set of allowed cells and actions.
                // A dynamic recipient could escape that set.
                RuleStmt::OpenField { .. }
                | RuleStmt::Support { .. }
                | RuleStmt::Watch { .. }
                | RuleStmt::Unwatch { .. } => {
                    return Err(LoError::TypeError(
                        "field statements require a mounted unit".into(),
                    ));
                }
                RuleStmt::Form { .. } | RuleStmt::Post { .. } | RuleStmt::Retire { .. } => {
                    return Err(LoError::TypeError(
                        "relay statements require a mounted unit, outside junction constructors"
                            .into(),
                    ));
                }
                RuleStmt::SetCell { target, expr } => {
                    check_cell(*target)?;
                    check_graph(expr)?;
                }
                RuleStmt::EmitDelayed { target, expr, .. } => {
                    check_cell(*target)?;
                    check_graph(expr)?;
                }
                RuleStmt::If {
                    cond,
                    then_branch,
                    else_branch,
                } => {
                    check_graph(cond)?;
                    self.verify_junction_rule_locality(
                        caller,
                        j,
                        allowed_cells,
                        privates,
                        then_branch,
                    )?;
                    self.verify_junction_rule_locality(
                        caller,
                        j,
                        allowed_cells,
                        privates,
                        else_branch,
                    )?;
                }
                RuleStmt::HesitateIf { cond, .. } => {
                    check_graph(cond)?;
                }
                RuleStmt::InvokeBound { binding, arg_expr } => {
                    check_graph(arg_expr)?;
                    match binding {
                        BindingPolicy::Pin { target_port, .. } => {
                            let own_grown = self
                                .act_ports
                                .get(target_port)
                                .map(|ap| Some(ap.unit_id) == j.grown_unit)
                                .unwrap_or(false);
                            if !j.callable_acts.contains(target_port) && !own_grown {
                                return Err(LoError::PermissionDenied {
                                    caller,
                                    required: Rights::CONSTRUCT,
                                    held: Rights::OBSERVE,
                                });
                            }
                        }
                        BindingPolicy::Follow { required_intent } => {
                            let allowed_intent = self.act_ports.values().any(|ap| {
                                (j.callable_acts.contains(&ap.id)
                                    || Some(ap.unit_id) == j.grown_unit)
                                    && ap
                                        .effect_contract
                                        .as_ref()
                                        .map(|e| &e.public_intent == required_intent)
                                        .unwrap_or(false)
                            });
                            if !allowed_intent {
                                return Err(LoError::PermissionDenied {
                                    caller,
                                    required: Rights::CONSTRUCT,
                                    held: Rights::OBSERVE,
                                });
                            }
                        }
                    }
                }
                RuleStmt::Repeat { body, .. } => {
                    self.verify_junction_rule_locality(caller, j, allowed_cells, privates, body)?;
                }
            }
        }
        Ok(())
    }
}
