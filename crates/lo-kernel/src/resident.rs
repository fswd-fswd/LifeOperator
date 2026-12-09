use std::collections::{BTreeMap, BTreeSet};

use lo_core::{
    values_agree, ActPortId, CallerId, CellId, FiberId, JunctionId, LoError, ObservePortId,
    PromiseId, ProvenanceCone, Rights, TemporalTrace, TraceSample, UnitId, Value,
};
use lo_ir::{
    BaseUnitAction, ClosedLoopActionIr, EffectContract, ReactiveObserveIr, SemanticAnchor,
};

use crate::construct::{
    ConstructCap, JunctionView, ProbeObservation, PublicActPortSummary, PublicObservePortSummary,
};
use crate::scheduler::{
    ContactCoupling, DownwardFeedbackSample, Junction, JunctionEncounter, ScheduledMessage,
};
use crate::space::{FiberIrView, Maturity, Space, SteerOutcome, TraceEvent};
use crate::unit::{
    ActPort, ActReceipt, DependencyLink, ObservePort, ResponsivenessPromise, Unit, UnitOrigin,
};

impl Space {
    /// Collects all private internal cells across mounted `Unit`s so junctions and external
    /// callers can never inspect or bind to a `Unit`'s encapsulated representation.
    pub fn all_private_cells(&self) -> BTreeSet<CellId> {
        let mut set = BTreeSet::new();
        for u in self.units.values() {
            for &cid in &u.private_cells {
                set.insert(cid);
            }
        }
        set
    }

    /// Mounts a first-class `Unit` (either from an independent `.lo` package or grown at a junction).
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
                observe_ports: Vec::new(),
                act_ports: Vec::new(),
                promises_upheld: Vec::new(),
                responsiveness_promises: Vec::new(),
                dependencies: Vec::new(),
            },
        );
        Ok(id)
    }

    /// Surgically disables (`active = false`) or restores (`active = true`) a `Unit` in place
    /// without altering neighbor `Unit`s, inputs, or budgets (used for Surgical Lesion ablation).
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
        let id = ObservePortId(self.next_obs_port_id);
        self.next_obs_port_id += 1;
        self.observe_ports.insert(
            id,
            ObservePort {
                id,
                unit_id,
                name: name.into(),
                anchor,
                body,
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
        // Record cross-unit dependencies automatically when an action composes other ports
        let mut deps = Vec::new();
        match &body {
            ClosedLoopActionIr::PreconditionFeedbackChain {
                readiness_obs,
                prep_act,
                commit_act,
                ..
            } => {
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
                for (aid, rel) in [
                    (*prep_act, "precondition_prep"),
                    (*commit_act, "gated_commit"),
                ] {
                    if let Some(ap) = self.act_ports.get(&aid) {
                        if ap.unit_id != unit_id {
                            deps.push(DependencyLink {
                                provider_unit: ap.unit_id,
                                via_observe_port: None,
                                via_act_port: Some(aid),
                                relation: rel.into(),
                            });
                        }
                    }
                }
            }
            ClosedLoopActionIr::CompositeBatch { inner_act, .. } => {
                if let Some(ap) = self.act_ports.get(inner_act) {
                    if ap.unit_id != unit_id {
                        deps.push(DependencyLink {
                            provider_unit: ap.unit_id,
                            via_observe_port: None,
                            via_act_port: Some(*inner_act),
                            relation: "composite_batch_delegate".into(),
                        });
                    }
                }
            }
            _ => {}
        }

        self.act_ports.insert(
            id,
            ActPort {
                id,
                unit_id,
                name: name.into(),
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

    /// Registers a physical contact surface (`Junction`) between member `Unit`s.
    /// Rejects any attempt to include a `Sealed` cell or any `Unit`'s `private_cells`.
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
                grown_unit: None,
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

    fn write_cell_internal(
        &mut self,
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
        f.epoch += 1;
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
    fn schedule_message(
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
        });
        Ok(deliver_at_ms)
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
                    .filter(|(_, m)| m.deliver_at_ms <= target_ms + 1e-9)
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

            let msg = {
                let f = self.fibers.get_mut(&fiber).unwrap();
                let m = f.pending_messages.remove(idx);
                f.clock_ms = f.clock_ms.max(m.deliver_at_ms);
                // Physical finite-window eviction runs BEFORE delivery!
                for tr in f.traces.values_mut() {
                    tr.prune_expired_at(m.deliver_at_ms);
                }
                m
            };

            self.write_cell_internal(
                fiber,
                msg.target_cell,
                msg.payload.clone(),
                msg.deliver_at_ms,
            )?;

            // Record strictly local encounter observations on any junction watching `msg.target_cell`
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

                    // Check ONLY non-expired stimulus samples still physically retained in `f.traces`!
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

    fn trigger_contact_couplings(
        &mut self,
        fiber: FiberId,
        written_cell: CellId,
        written_val: &Value,
    ) -> Result<(), LoError> {
        let triggered: Vec<(JunctionId, f64, ActPortId)> = self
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
                    .map(move |c| (j.id, j.transport_delay_ms, c.responder_act))
            })
            .collect();

        for (jid, transport_delay_ms, responder_act) in triggered {
            let Some(ap) = self.act_ports.get(&responder_act).cloned() else {
                continue;
            };
            let Some(unit) = self.units.get(&ap.unit_id) else {
                continue;
            };
            if !unit.active {
                continue;
            }
            if let ClosedLoopActionIr::BaseAction(BaseUnitAction::EchoHiddenReadiness {
                hidden_state_cell,
                armed_value,
                echo_cell,
                echo_if_armed,
                echo_if_unarmed,
            }) = &ap.body
            {
                let cur_hidden = self.read_cell_raw(fiber, *hidden_state_cell);
                let echo_payload = if values_agree(&cur_hidden, armed_value, 1e-9) {
                    echo_if_armed.clone()
                } else {
                    echo_if_unarmed.clone()
                };
                self.meter.steady_eval_ops += 2;
                self.schedule_message(
                    fiber,
                    ap.unit_id,
                    *echo_cell,
                    echo_payload,
                    transport_delay_ms,
                    Some(written_cell),
                    Some(jid),
                )?;
            }
        }
        Ok(())
    }

    /// Evaluates a first-class `ObservePort` on `fiber` (supporting active sensing where firing a
    /// safe probe action turns into a sense organ!).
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

        if let Some(o_mut) = self.observe_ports.get_mut(&obs_id) {
            o_mut.invocations += 1;
        }

        match &obs.body {
            ReactiveObserveIr::GraphEval { graph } => {
                let (outs, ops) = {
                    let f = self
                        .fibers
                        .get(&fiber)
                        .ok_or_else(|| LoError::NotFound(format!("{fiber}")))?;
                    let view = FiberIrView {
                        fiber: f,
                        cells: &self.cells,
                    };
                    let (outs, _, ops) = graph.eval(&view, None)?;
                    (outs, ops)
                };
                self.meter.steady_eval_ops += ops;
                Ok(outs.into_iter().next().unwrap_or(Value::Unbound))
            }
            ReactiveObserveIr::TemporalLatch {
                trigger_cell,
                set_when_equals,
                clear_cell,
                clear_when_equals,
                allocated_latch_cell,
            } => {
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
                let now = self.fibers[&fiber].clock_ms;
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
                positive_echo,
                allocated_sense_cell,
            } => {
                self.ensure_junction_trace_windows(fiber);
                let t_before = self
                    .fibers
                    .get(&fiber)
                    .ok_or_else(|| LoError::NotFound(format!("{fiber}")))?
                    .clock_ms;

                let probe_receipt =
                    self.invoke_act_port(caller, fiber, *probe_act, probe_payload.clone())?;
                if let ActReceipt::Hesitated { reason, .. } = probe_receipt {
                    return Err(LoError::QuotaExceeded {
                        resource: format!("active_probe_hesitated:{reason}"),
                        limit: 1,
                    });
                }

                // Advance until any scheduled echo from this probe lands on `fiber`
                let max_pending = self.fibers[&fiber]
                    .pending_messages
                    .iter()
                    .map(|m| m.deliver_at_ms)
                    .fold(t_before, f64::max);
                if max_pending > t_before {
                    self.advance_until(fiber, max_pending)?;
                }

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
                                .map(|s| s.timestamp_ms >= t_before - 1e-9)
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
                        .filter(|s| s.timestamp_ms >= t_before - 1e-9)
                        .map(|s| s.value.clone())
                        .unwrap_or(Value::Unbound)
                };
                let sensed = if values_agree(&arrived_echo, positive_echo, 1e-9) {
                    Value::ExactInt(1)
                } else {
                    Value::ExactInt(0)
                };
                let now = self.fibers[&fiber].clock_ms;
                self.write_cell_internal(fiber, *allocated_sense_cell, sensed.clone(), now)?;
                self.meter.steady_eval_ops += 3;
                Ok(sensed)
            }
        }
    }

    fn verify_effect_contract(&self, fiber: FiberId, contract: &EffectContract) -> Option<Value> {
        let raw = self.read_cell_raw(fiber, contract.witness_cell);
        let target_val = if let Some(ptr) = &contract.witness_pointer {
            raw.get_pointer(ptr)?.clone()
        } else {
            raw
        };
        if values_agree(&target_val, &contract.expected_witness, 1e-9) {
            Some(target_val)
        } else {
            None
        }
    }

    /// Dynamically resolves the active `ActPort` best fulfilling `public_intent`:
    /// prefers an active junction-grown closed-loop `Unit` when healthy; automatically falls back
    /// to base `Unit` providers if the grown `Unit` has not formed yet or was surgically lesioned!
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

    /// Invokes an effect-bound capability by `public_intent` (used by late-mounted consumers like
    /// `03_consumer_c.lo` so they require zero knowledge of private neighbor internals).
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

    /// Executes a first-class `ActPort` on `fiber`, advancing physical delays, checking effect
    /// contracts, and propagating downward usage feedback into parent junctions.
    pub fn invoke_act_port(
        &mut self,
        caller: CallerId,
        fiber: FiberId,
        act_id: ActPortId,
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

        let ops_before = self.meter.steady_eval_ops;
        let t_start = self
            .fibers
            .get(&fiber)
            .ok_or_else(|| LoError::NotFound(format!("{fiber}")))?
            .clock_ms;

        if let Some(ap_mut) = self.act_ports.get_mut(&act_id) {
            ap_mut.invocations += 1;
        }
        if let Some(f_mut) = self.fibers.get_mut(&fiber) {
            f_mut.last_act_invoked = Some((act_id, arg.clone()));
        }

        let receipt = match &ap.body {
            ClosedLoopActionIr::BaseAction(base) => match base {
                BaseUnitAction::WriteCell { target_cell } => {
                    self.write_cell_internal(fiber, *target_cell, arg.clone(), t_start)?;
                    // Fire Rigid operators owned by this unit so internal tracking updates immediately
                    let unit_ops: Vec<_> = self
                        .operators
                        .values()
                        .filter(|o| {
                            o.maturity == Maturity::Rigid
                                && self.units[&ap.unit_id]
                                    .owned_cells
                                    .iter()
                                    .any(|c| o.output_cells.contains(c))
                        })
                        .map(|o| o.id)
                        .collect();
                    for oid in unit_ops {
                        let _ = self.fire_operator(fiber, oid, t_start)?;
                    }
                    self.meter.steady_eval_ops += 2;
                    let ticket = self.governance.mint_ticket();
                    ActReceipt::Accepted {
                        ticket,
                        elapsed_ms: 0.0,
                    }
                }
                BaseUnitAction::BoundedMicroPing {
                    rate_cell,
                    max_safe_rate,
                    probe_out_cell,
                    ping_token,
                } => {
                    let cur_rate = self
                        .read_cell_raw(fiber, *rate_cell)
                        .to_numeric_scalar()
                        .unwrap_or(0.0);
                    if cur_rate > *max_safe_rate {
                        let ticket = self.governance.mint_ticket();
                        ActReceipt::Hesitated {
                            ticket,
                            reason: format!(
                                "unit rate {cur_rate:.1} exceeds safe micro_ping ceiling {max_safe_rate:.1}"
                            ),
                        }
                    } else {
                        self.write_cell_internal(
                            fiber,
                            *probe_out_cell,
                            ping_token.clone(),
                            t_start,
                        )?;
                        self.trigger_contact_couplings(fiber, *probe_out_cell, ping_token)?;
                        self.meter.steady_eval_ops += 2;
                        let ticket = self.governance.mint_ticket();
                        ActReceipt::Accepted {
                            ticket,
                            elapsed_ms: 0.0,
                        }
                    }
                }
                BaseUnitAction::ArmHiddenState {
                    hidden_state_cell,
                    armed_value,
                    receipt_cell,
                    ack_value,
                } => {
                    let next_hidden = if matches!(arg, Value::Unbound) {
                        armed_value.clone()
                    } else {
                        arg.clone()
                    };
                    self.write_cell_internal(fiber, *hidden_state_cell, next_hidden, t_start)?;
                    let deliver_at = self.schedule_message(
                        fiber,
                        ap.unit_id,
                        *receipt_cell,
                        ack_value.clone(),
                        ap.delivery_delay_ms,
                        None,
                        None,
                    )?;
                    self.advance_until(fiber, deliver_at)?;
                    self.meter.steady_eval_ops += 2;
                    let ticket = self.governance.mint_ticket();
                    ActReceipt::Accepted {
                        ticket,
                        elapsed_ms: deliver_at - t_start,
                    }
                }
                BaseUnitAction::EchoHiddenReadiness {
                    hidden_state_cell,
                    armed_value,
                    echo_cell,
                    echo_if_armed,
                    echo_if_unarmed,
                } => {
                    let cur = self.read_cell_raw(fiber, *hidden_state_cell);
                    let echo_val = if values_agree(&cur, armed_value, 1e-9) {
                        echo_if_armed.clone()
                    } else {
                        echo_if_unarmed.clone()
                    };
                    let deliver_at = self.schedule_message(
                        fiber,
                        ap.unit_id,
                        *echo_cell,
                        echo_val,
                        ap.delivery_delay_ms,
                        None,
                        None,
                    )?;
                    self.advance_until(fiber, deliver_at)?;
                    self.meter.steady_eval_ops += 2;
                    let ticket = self.governance.mint_ticket();
                    ActReceipt::Accepted {
                        ticket,
                        elapsed_ms: deliver_at - t_start,
                    }
                }
                BaseUnitAction::GatedCommit {
                    hidden_state_cell,
                    armed_value,
                    unarmed_value,
                    external_outcome_cell,
                    success_outcome,
                    dropped_outcome,
                } => {
                    let cur_hidden = self.read_cell_raw(fiber, *hidden_state_cell);
                    let is_armed = values_agree(&cur_hidden, armed_value, 1e-9);
                    let out_val = if is_armed {
                        // Consume single-shot readiness back to unarmed state
                        self.write_cell_internal(
                            fiber,
                            *hidden_state_cell,
                            unarmed_value.clone(),
                            t_start,
                        )?;
                        success_outcome.clone()
                    } else {
                        dropped_outcome.clone()
                    };
                    let deliver_at = self.schedule_message(
                        fiber,
                        ap.unit_id,
                        *external_outcome_cell,
                        out_val.clone(),
                        ap.delivery_delay_ms,
                        None,
                        None,
                    )?;
                    self.advance_until(fiber, deliver_at)?;
                    self.meter.steady_eval_ops += 3;

                    if let Some(ec) = &ap.effect_contract {
                        if let Some(ev) = self.verify_effect_contract(fiber, ec) {
                            self.meter.completed_requests += 1;
                            let ticket = self.governance.mint_ticket();
                            ActReceipt::VerifiedEffect {
                                ticket,
                                witness_cell: ec.witness_cell,
                                evidence: ev,
                                elapsed_ms: deliver_at - t_start,
                                ops_charged: self.meter.steady_eval_ops - ops_before,
                            }
                        } else {
                            ActReceipt::Failed {
                                reason: format!(
                                    "effect contract '{}' missed: observed {}",
                                    ec.public_intent, out_val
                                ),
                            }
                        }
                    } else {
                        let ticket = self.governance.mint_ticket();
                        ActReceipt::Accepted {
                            ticket,
                            elapsed_ms: deliver_at - t_start,
                        }
                    }
                }
            },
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
                        witness_cell: out_cell,
                        evidence: outs.into_iter().next().unwrap_or(Value::Unbound),
                        elapsed_ms: 0.0,
                        ops_charged: self.meter.steady_eval_ops - ops_before,
                    }
                }
            }
            ClosedLoopActionIr::PreconditionFeedbackChain {
                readiness_obs,
                ready_value,
                prep_act,
                prep_arg,
                commit_act,
                timeout_ms,
            } => match self.eval_observe_port(caller, fiber, *readiness_obs) {
                Err(e) => {
                    let ticket = self.governance.mint_ticket();
                    ActReceipt::Hesitated {
                        ticket,
                        reason: format!("readiness observation blocked: {e}"),
                    }
                }
                Ok(Value::Unbound) => {
                    let ticket = self.governance.mint_ticket();
                    ActReceipt::Hesitated {
                        ticket,
                        reason: "readiness sense unbound".into(),
                    }
                }
                Ok(sensed)
                    if matches!(
                        sensed,
                        Value::ExactInt(_) | Value::Text(_) | Value::Float(_)
                    ) =>
                {
                    let mut ready_ok = values_agree(&sensed, ready_value, 1e-9);
                    let mut prep_hesitated: Option<ActReceipt> = None;

                    if !ready_ok {
                        let prep_rec =
                            self.invoke_act_port(caller, fiber, *prep_act, prep_arg.clone())?;
                        if matches!(
                            prep_rec,
                            ActReceipt::Hesitated { .. } | ActReceipt::Failed { .. }
                        ) {
                            prep_hesitated = Some(prep_rec);
                        } else {
                            // Closed-loop verification: re-sense readiness after actuation!
                            match self.eval_observe_port(caller, fiber, *readiness_obs) {
                                Ok(v2) => {
                                    ready_ok = values_agree(&v2, ready_value, 1e-9);
                                }
                                Err(e) => {
                                    let ticket = self.governance.mint_ticket();
                                    prep_hesitated = Some(ActReceipt::Hesitated {
                                        ticket,
                                        reason: format!(
                                            "post-prep readiness verification blocked: {e}"
                                        ),
                                    });
                                }
                            }
                        }
                    }

                    if let Some(h) = prep_hesitated {
                        h
                    } else if !ready_ok {
                        let ticket = self.governance.mint_ticket();
                        ActReceipt::Hesitated {
                            ticket,
                            reason: "closed-loop precondition still not ready after prep".into(),
                        }
                    } else if self.fibers[&fiber].clock_ms - t_start > *timeout_ms {
                        let ticket = self.governance.mint_ticket();
                        ActReceipt::Hesitated {
                            ticket,
                            reason: format!("precondition chain exceeded timeout {timeout_ms}ms"),
                        }
                    } else {
                        let commit_rec =
                            self.invoke_act_port(caller, fiber, *commit_act, arg.clone())?;
                        if let Some(ec) = &ap.effect_contract {
                            if let Some(ev) = self.verify_effect_contract(fiber, ec) {
                                let ticket = self.governance.mint_ticket();
                                ActReceipt::VerifiedEffect {
                                    ticket,
                                    witness_cell: ec.witness_cell,
                                    evidence: ev,
                                    elapsed_ms: self.fibers[&fiber].clock_ms - t_start,
                                    ops_charged: self.meter.steady_eval_ops - ops_before,
                                }
                            } else {
                                ActReceipt::Failed {
                                    reason: format!(
                                        "closed-loop effect contract '{}' failed after commit",
                                        ec.public_intent
                                    ),
                                }
                            }
                        } else {
                            commit_rec
                        }
                    }
                }
                Ok(_) => {
                    let ticket = self.governance.mint_ticket();
                    ActReceipt::Hesitated {
                        ticket,
                        reason: "unexpected readiness representation".into(),
                    }
                }
            },
            ClosedLoopActionIr::CompositeBatch {
                inner_act,
                batch_len,
                summary_cell,
            } => {
                // If `inner_act` carries an `EffectContract`, resolve dynamically by intent so
                // late-mounted composite units (`C -> D`) participate cleanly in Surgical Lesion!
                let intent_opt = self
                    .act_ports
                    .get(inner_act)
                    .and_then(|p| p.effect_contract.as_ref())
                    .map(|ec| ec.public_intent.clone());

                let mut verified_count = 0usize;
                let mut fail_reason = None;
                for idx in 0..*batch_len {
                    let item_arg = Value::Text(format!("{arg}::item_{idx}"));
                    let rec = if let Some(intent) = &intent_opt {
                        self.invoke_by_effect_intent(caller, fiber, intent, item_arg)?
                    } else {
                        self.invoke_act_port(caller, fiber, *inner_act, item_arg)?
                    };
                    if rec.is_verified() {
                        verified_count += 1;
                    } else if fail_reason.is_none() {
                        fail_reason = Some(format!("batch item {idx} did not verify: {rec:?}"));
                    }
                }
                let now = self.fibers[&fiber].clock_ms;
                self.write_cell_internal(
                    fiber,
                    *summary_cell,
                    Value::ExactInt(verified_count as i64),
                    now,
                )?;
                if verified_count == *batch_len {
                    let ticket = self.governance.mint_ticket();
                    ActReceipt::VerifiedEffect {
                        ticket,
                        witness_cell: *summary_cell,
                        evidence: Value::ExactInt(verified_count as i64),
                        elapsed_ms: now - t_start,
                        ops_charged: self.meter.steady_eval_ops - ops_before,
                    }
                } else {
                    ActReceipt::Failed {
                        reason: fail_reason.unwrap_or_else(|| "batch incomplete".into()),
                    }
                }
            }
        };

        // Downward causation: record how upper-layer callers exercised a junction-grown `ActPort`
        if let UnitOrigin::GrownAtJunction { junction, .. } = unit_origin {
            let ok = receipt.is_verified();
            if !ok {
                if let Some(ap_mut) = self.act_ports.get_mut(&act_id) {
                    ap_mut.downward_misses += 1;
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
                        "verified".into()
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

    /// Verifies that every registered `ResponsivenessPromise` still holds on an isolated clone of
    /// `fiber` (ensuring original owners can actively vary targets and observe faithful tracking!).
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

        let promises: Vec<ResponsivenessPromise> =
            self.responsiveness_promises.values().cloned().collect();
        let mut check_res = Ok(());

        'outer: for rp in promises {
            for target in &rp.test_setpoints {
                let _ = self.invoke_act_port(rp.owner, fiber, rp.setpoint_act, target.clone())?;
                let cur_t = self.fibers[&fiber].clock_ms;
                if rp.max_settling_ms > 0.0 {
                    self.advance_until(fiber, cur_t + rp.max_settling_ms)?;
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

        // Restore live fiber state after shadow responsiveness sweep
        self.fibers.insert(fiber, saved_fiber);
        self.meter = saved_meter;
        self.meter.adaptation_ops += 6;
        self.event_log.truncate(saved_log_len);
        check_res
    }

    /// Opens a capability-scoped `ConstructCap` for `caller` on `(fiber, junction_id)`.
    /// Requires `Rights::CONSTRUCT` in `caller`'s `Charter`.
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
        })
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

        for &cid in j.visible_cells.iter().chain(j.allocated_state_cells.iter()) {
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
            remaining_state_quota,
            cell_names,
            passive_status_cells: j.passive_status_cells,
            stimulus_cells: j.stimulus_cells,
            outcome_cells: j.outcome_cells,
            allocated_state_cells: j.allocated_state_cells,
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
        let full_name = format!("{j_name}::{label}");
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

        let emitted_at_ms = self
            .fibers
            .get(&fiber)
            .ok_or_else(|| LoError::NotFound(format!("{fiber}")))?
            .clock_ms;
        self.meter.adaptation_ops += 3;
        let _ = self.invoke_act_port(caller, fiber, act_port, payload)?;

        let settle_target = self.fibers[&fiber]
            .pending_messages
            .iter()
            .map(|m| m.deliver_at_ms)
            .fold(self.fibers[&fiber].clock_ms, f64::max);
        if settle_target > self.fibers[&fiber].clock_ms {
            self.advance_until(fiber, settle_target)?;
        }
        let settled_at_ms = self.fibers[&fiber].clock_ms;

        let f = &self.fibers[&fiber];
        let mut surviving_stimuli = Vec::new();
        for &sc in &j.stimulus_cells {
            if let Some(tr) = f.traces.get(&sc) {
                for s in &tr.samples {
                    if s.timestamp_ms >= emitted_at_ms - 1e-9 {
                        surviving_stimuli.push((sc, s.clone()));
                    }
                }
            }
        }

        let mut arrived_cells = Vec::new();
        for &vc in &j.visible_cells {
            if let Some(tr) = f.traces.get(&vc) {
                if let Some(cur) = tr.current() {
                    if cur.timestamp_ms >= emitted_at_ms - 1e-9 {
                        arrived_cells.push((vc, cur.value.clone()));
                    }
                }
            }
        }

        // Advance virtual clock slightly between exploratory probes so successive trials don't alias timestamps
        self.advance_until(fiber, settled_at_ms + 1.0)?;

        Ok(ProbeObservation {
            emitted_at_ms,
            settled_at_ms,
            surviving_stimuli,
            arrived_cells,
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
        self.verify_responsiveness_promises(fiber)?;

        let uid = self.ensure_junction_grown_unit(caller, junction_id, constructor_name)?;
        let obs_id = self.register_unit_observe_port(uid, port_name, anchor.clone(), ir)?;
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
            if let ClosedLoopActionIr::PreconditionFeedbackChain {
                readiness_obs,
                prep_act,
                commit_act,
                ..
            } = &ir
            {
                if !j.observable_ports.contains(readiness_obs)
                    || !j.callable_acts.contains(prep_act)
                    || !j.callable_acts.contains(commit_act)
                {
                    return Err(LoError::PermissionDenied {
                        caller,
                        required: Rights::CONSTRUCT,
                        held: Rights::OBSERVE,
                    });
                }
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

        self.verify_responsiveness_promises(fiber)?;

        let uid = self.ensure_junction_grown_unit(caller, junction_id, constructor_name)?;
        let public_intent = effect_contract.as_ref().map(|e| e.public_intent.clone());
        let act_id = self.register_unit_act_port(
            uid,
            port_name,
            false,
            Vec::new(),
            effect_contract,
            ir,
            0.0,
        )?;
        if let Some(j_mut) = self.junctions.get_mut(&junction_id) {
            if !j_mut.callable_acts.contains(&act_id) {
                j_mut.callable_acts.push(act_id);
            }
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
}
