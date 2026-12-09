use std::collections::{BTreeMap, BTreeSet};

use lo_core::{values_agree, ActPortId, CellId, LoError, Value};
use lo_ir::{ClosedLoopActionIr, EffectContract, OpGraph, ReactiveObserveIr, SemanticAnchor};
use lo_kernel::{ConstructCap, JunctionView, PublicActPortSummary};

use crate::active_observer::ActiveObserverConstructor;
use crate::contract::{LocalConstructorUnit, SynthesisBudget, SynthesisReport};

/// Trouble-Driven Parsimony Ladder Constructor (`L0 -> L1 -> L2`).
///
/// Strictly non-omniscient (`&JunctionView` + `&mut ConstructCap`, zero `Space` access):
/// - **Quiet when untroubled**: if `require_frustration && view.frustration_count == 0`, performs
///   `0` probes and allocates `0` cells.
/// - **Level 0 (`OpenLoopCalibratedSequence`)**: if a zero-sensor open-loop sequence satisfies
///   `EffectContract` across reachable states in `ShadowSpace` without violating any co-resident
///   `Promise`, publishes a `0`-cell, `0`-sensor open-loop port (`~5` ops).
/// - **Level 1 (`GraphEval` / Passive Local History)**: if passive visible traces already separate
///   safe/ready outcomes, publishes a passive guard (`0` runtime active probes).
/// - **Level 2 (`ActiveProbeEcho` + `raw_echo_tap`)**: only when blind actuation violates a
///   co-resident `Promise` (or fails outcomes) AND passive status is blind, discovers a
///   non-destructive active probe ($d \le W$), exposes `raw_echo_tap` for future Day-2 exaptation,
///   and publishes a `1`-bit `ObservePort` + `GuardedActionSequence`.
#[derive(Clone, Debug)]
pub struct ParsimonyConstructor {
    pub require_frustration: bool,
    pub target_intent: Option<String>,
    pub published_act_name: Option<String>,
}

impl Default for ParsimonyConstructor {
    fn default() -> Self {
        Self {
            require_frustration: true,
            target_intent: None,
            published_act_name: None,
        }
    }
}

impl ParsimonyConstructor {
    pub fn new(require_frustration: bool) -> Self {
        Self {
            require_frustration,
            target_intent: None,
            published_act_name: None,
        }
    }

    pub fn with_target_intent(mut self, intent: impl Into<String>) -> Self {
        self.target_intent = Some(intent.into());
        self
    }

    pub fn with_published_name(mut self, name: impl Into<String>) -> Self {
        self.published_act_name = Some(name.into());
        self
    }

    fn find_target_commit_act(
        &self,
        view: &JunctionView,
    ) -> Result<(PublicActPortSummary, EffectContract), LoError> {
        let base_acts: Vec<&PublicActPortSummary> = view
            .available_act_ports
            .iter()
            .filter(|a| view.member_units.contains(&a.unit_id) && a.effect_contract.is_some())
            .collect();

        let chosen = if let Some(intent) = &self.target_intent {
            base_acts
                .into_iter()
                .find(|a| {
                    a.effect_contract
                        .as_ref()
                        .map(|e| &e.public_intent == intent)
                        .unwrap_or(false)
                })
                .cloned()
        } else {
            base_acts.into_iter().next().cloned()
        }
        .ok_or_else(|| {
            LoError::NotFound(
                "no base Unit ActPort with matching EffectContract at junction".into(),
            )
        })?;

        let ec = chosen.effect_contract.clone().unwrap();
        if !view.cell_names.contains_key(&ec.witness_cell) {
            return Err(LoError::CalibrationFailed(format!(
                "cannot ground EffectContract '{}' without visible witness cell {:?}",
                ec.public_intent, ec.witness_cell
            )));
        }
        Ok((chosen, ec))
    }

    #[allow(clippy::too_many_arguments)]
    fn try_level0_open_loop(
        &self,
        view: &JunctionView,
        cap: &mut ConstructCap<'_>,
        budget: &mut SynthesisBudget,
        commit_act: &PublicActPortSummary,
        ec: &EffectContract,
        modulators: &[PublicActPortSummary],
        non_stimulus_steppers: &[PublicActPortSummary],
        out_name: &str,
        probes_before: usize,
        exp_before: usize,
        inh_before: usize,
    ) -> Result<Option<SynthesisReport>, LoError> {
        // Candidate open-loop sequences: `(Some((mod_id, arg)), commit)` or `(None, commit)`
        let mut candidates: Vec<Option<(ActPortId, Value)>> = Vec::new();
        for m in modulators {
            for arg in &m.accepted_args_hint {
                candidates.push(Some((m.id, arg.clone())));
            }
        }
        if candidates.is_empty() {
            candidates.push(None);
        }

        for cand_prep in candidates {
            let snap = cap.begin_shadow_trial();
            let mut ok_everywhere = true;

            // Test on current live state first
            if let Some((paid, parg)) = &cand_prep {
                let p_obs = match budget.issue_probe_counted(cap, *paid, parg.clone()) {
                    Ok(o) => o,
                    Err(e) => {
                        cap.rollback_shadow_trial(snap);
                        return Err(e);
                    }
                };
                if p_obs.violated_promise {
                    // Blind preparatory mutation immediately violated a co-resident Promise!
                    cap.rollback_shadow_trial(snap);
                    return Ok(None);
                }
            }
            let c_obs = match budget.issue_probe_counted(
                cap,
                commit_act.id,
                Value::Text("L0_TRIAL".into()),
            ) {
                Ok(o) => o,
                Err(e) => {
                    cap.rollback_shadow_trial(snap);
                    return Err(e);
                }
            };
            let hit = !c_obs.violated_promise
                && c_obs
                    .arrived_cells
                    .iter()
                    .find(|(c, _)| *c == ec.witness_cell)
                    .map(|(_, v)| values_agree(v, &ec.expected_witness, 1e-9))
                    .unwrap_or(false);
            if c_obs.violated_promise {
                cap.rollback_shadow_trial(snap);
                return Ok(None);
            }
            if !hit {
                cap.rollback_shadow_trial(snap);
                continue;
            }

            // If environment slot-steppers exist, verify open-loop safety across 3 stepped windows
            if let Some(stepper) = non_stimulus_steppers.first() {
                let s_arg = stepper
                    .accepted_args_hint
                    .first()
                    .cloned()
                    .unwrap_or_else(|| Value::Text("TICK".into()));
                for _slot in 0..3 {
                    if let Err(e) = budget.issue_probe_counted(cap, stepper.id, s_arg.clone()) {
                        cap.rollback_shadow_trial(snap);
                        return Err(e);
                    }
                    if let Some((paid, parg)) = &cand_prep {
                        let p2 = match budget.issue_probe_counted(cap, *paid, parg.clone()) {
                            Ok(o) => o,
                            Err(e) => {
                                cap.rollback_shadow_trial(snap);
                                return Err(e);
                            }
                        };
                        if p2.violated_promise {
                            ok_everywhere = false;
                            break;
                        }
                    }
                    let c2 = match budget.issue_probe_counted(
                        cap,
                        commit_act.id,
                        Value::Text("L0_SLOT_TRIAL".into()),
                    ) {
                        Ok(o) => o,
                        Err(e) => {
                            cap.rollback_shadow_trial(snap);
                            return Err(e);
                        }
                    };
                    let hit2 = !c2.violated_promise
                        && c2
                            .arrived_cells
                            .iter()
                            .find(|(c, _)| *c == ec.witness_cell)
                            .map(|(_, v)| values_agree(v, &ec.expected_witness, 1e-9))
                            .unwrap_or(false);
                    if !hit2 {
                        ok_everywhere = false;
                        break;
                    }
                }
            }

            cap.rollback_shadow_trial(snap);

            if ok_everywhere {
                let ir = ClosedLoopActionIr::OpenLoopCalibratedSequence {
                    prep_act: cand_prep.clone(),
                    commit_act: commit_act.id,
                };
                let act_id = cap.publish_act_port(self.name(), out_name, Some(ec.clone()), ir)?;

                // Held-out shadow verification (charges every executed base actuation!)
                let v_snap = cap.begin_shadow_trial();
                let v_obs = match budget.issue_probe_counted(
                    cap,
                    act_id,
                    Value::Text("L0_VERIFY".into()),
                ) {
                    Ok(o) => o,
                    Err(e) => {
                        cap.rollback_shadow_trial(v_snap);
                        return Err(e);
                    }
                };
                cap.rollback_shadow_trial(v_snap);

                let v_ok = !v_obs.violated_promise
                    && v_obs
                        .arrived_cells
                        .iter()
                        .find(|(c, _)| *c == ec.witness_cell)
                        .map(|(_, v)| values_agree(v, &ec.expected_witness, 1e-9))
                        .unwrap_or(false);
                if v_ok {
                    let mut report = SynthesisReport {
                        constructor_name: self.name().to_string(),
                        parsimony_level: Some(0),
                        developmental_stage: Some("L0_open_loop".into()),
                        published_act_ports: vec![act_id],
                        notes: vec![format!(
                            "Parsimony Level 0 selected on {}: zero-sensor OpenLoopCalibratedSequence '{}' (0 state cells)",
                            view.junction_name, out_name
                        )],
                        ..Default::default()
                    };
                    report.record_budget_delta(budget, probes_before, exp_before, inh_before);
                    if let Some((paid, parg)) = cand_prep {
                        report
                            .notes
                            .push(format!("calibrated open-loop prep {:?}({})", paid, parg));
                    }
                    return Ok(Some(report));
                }
            } else {
                // Co-resident Promise hazard encountered across windows -> open-loop is unsafe!
                return Ok(None);
            }
        }

        Ok(None)
    }

    #[allow(clippy::too_many_arguments)]
    fn try_level1_passive_status(
        &self,
        view: &JunctionView,
        cap: &mut ConstructCap<'_>,
        budget: &SynthesisBudget,
        commit_act: &PublicActPortSummary,
        ec: &EffectContract,
        modulators: &[PublicActPortSummary],
        out_name: &str,
        probes_before: usize,
        exp_before: usize,
        inh_before: usize,
    ) -> Result<Option<SynthesisReport>, LoError> {
        if !ActiveObserverConstructor::passive_status_separates_outcomes(view) {
            return Ok(None);
        }
        let Some(&p_cell) = view.passive_status_cells.first() else {
            return Ok(None);
        };

        // Extract passive value preceding expected_witness
        let mut pos_val: Option<Value> = None;
        let mut neg_val: Option<Value> = None;
        for enc in &view.encounters {
            if enc.arrived_cell != ec.witness_cell {
                continue;
            }
            if let Some((_, pv)) = enc
                .passive_status_snapshot
                .iter()
                .find(|(c, _)| *c == p_cell)
            {
                if values_agree(&enc.arrived_value, &ec.expected_witness, 1e-9) {
                    pos_val = Some(pv.clone());
                } else {
                    neg_val = Some(pv.clone());
                }
            }
        }
        let (Some(pv), Some(nv)) = (pos_val, neg_val) else {
            return Ok(None);
        };
        if values_agree(&pv, &nv, 1e-9) {
            return Ok(None);
        }

        let g = OpGraph::cell_eq_val(p_cell, pv.clone());
        let anchor = SemanticAnchor::Anchored {
            public_concept: ec.public_intent.clone(),
            true_witness_outcome: ec.expected_witness.clone(),
            false_witness_outcome: nv,
        };
        let obs_id = cap.publish_observe_port(
            self.name(),
            "passive_window_sense",
            anchor.clone(),
            ReactiveObserveIr::GraphEval { graph: g },
        )?;

        let prep_opt = modulators
            .first()
            .and_then(|m| m.accepted_args_hint.first().map(|a| (m.id, a.clone())));
        let act_id = cap.publish_act_port(
            self.name(),
            out_name,
            Some(ec.clone()),
            ClosedLoopActionIr::GuardedActionSequence {
                window_obs: obs_id,
                pass_value: Value::Bool(true),
                known_busy_echoes: Vec::new(),
                prep_act: prep_opt,
                commit_act: commit_act.id,
            },
        )?;

        let mut rep = SynthesisReport {
            constructor_name: self.name().to_string(),
            parsimony_level: Some(1),
            developmental_stage: Some("L1_passive_status".into()),
            published_observe_ports: vec![obs_id],
            published_act_ports: vec![act_id],
            causal_anchor: Some(anchor),
            notes: vec![format!(
                "Parsimony Level 1 selected: passive cell {:?} == {} guards '{}' (0 runtime probes)",
                p_cell, pv, out_name
            )],
            ..Default::default()
        };
        rep.record_budget_delta(budget, probes_before, exp_before, inh_before);
        Ok(Some(rep))
    }
}

#[derive(Clone, Debug, Default)]
struct EchoOutcomeProfile {
    echo_val: Value,
    saw_promise_violation: bool,
    direct_commit_ok: bool,
    prep_commit_ok: BTreeSet<(u32, usize)>,
    sample_fail_witness: Option<Value>,
}

impl LocalConstructorUnit for ParsimonyConstructor {
    fn name(&self) -> &str {
        "ParsimonyConstructor"
    }

    fn attempt_local_growth(
        &self,
        view: &JunctionView,
        cap: &mut ConstructCap<'_>,
        budget: &mut SynthesisBudget,
    ) -> Result<SynthesisReport, LoError> {
        let mut report = SynthesisReport {
            constructor_name: self.name().to_string(),
            ..Default::default()
        };

        // 1. Trouble-Driven Guard: 0 probes and 0 mutations when untroubled!
        if self.require_frustration && view.frustration_count == 0 {
            report.developmental_stage = Some("quiet".into());
            report.notes.push(
                "frustration_count == 0; trouble-driven constructor remained completely silent"
                    .into(),
            );
            return Ok(report);
        }

        let probes_before = budget.probes_used;
        let exp_before = budget.exploratory_trials;
        let inh_before = budget.inherited_sensor_actuations;
        let (commit_act, ec) = self.find_target_commit_act(view)?;
        let out_name = self
            .published_act_name
            .clone()
            .unwrap_or_else(|| ec.public_intent.clone());

        let one_arg_safe: Vec<PublicActPortSummary> = view
            .available_act_ports
            .iter()
            .filter(|a| {
                view.member_units.contains(&a.unit_id)
                    && a.is_probe_safe
                    && a.effect_contract.is_none()
                    && a.accepted_args_hint.len() <= 1
            })
            .cloned()
            .collect();

        let modulators: Vec<PublicActPortSummary> = view
            .available_act_ports
            .iter()
            .filter(|a| {
                view.member_units.contains(&a.unit_id)
                    && a.is_probe_safe
                    && a.effect_contract.is_none()
                    && a.accepted_args_hint.len() >= 2
            })
            .cloned()
            .collect();

        // Distinguish stimulus-emitting probe ports from non-stimulus environment slot-steppers
        // via a quick 1-probe shadow check when multiple 1-arg safe ports exist.
        let mut probe_candidates = Vec::new();
        let mut stepper_candidates = Vec::new();
        if one_arg_safe.len() <= 1 {
            probe_candidates = one_arg_safe.clone();
        } else {
            for cand in &one_arg_safe {
                let arg = cand
                    .accepted_args_hint
                    .first()
                    .cloned()
                    .unwrap_or_else(|| Value::Text("PING".into()));
                let snap = cap.begin_shadow_trial();
                let obs = match budget.issue_probe_counted(cap, cand.id, arg) {
                    Ok(o) => o,
                    Err(e) => {
                        cap.rollback_shadow_trial(snap);
                        return Err(e);
                    }
                };
                cap.rollback_shadow_trial(snap);
                let touched_stim = obs
                    .arrived_cells
                    .iter()
                    .any(|(c, _)| view.stimulus_cells.contains(c));
                if touched_stim {
                    probe_candidates.push(cand.clone());
                } else {
                    stepper_candidates.push(cand.clone());
                }
            }
            if probe_candidates.is_empty() {
                probe_candidates = one_arg_safe.clone();
            }
        }

        // 2. Parsimony Level 0: Zero-Sensor Open-Loop Calibrated Sequence
        if let Some(l0_rep) = self.try_level0_open_loop(
            view,
            cap,
            budget,
            &commit_act,
            &ec,
            &modulators,
            &stepper_candidates,
            &out_name,
            probes_before,
            exp_before,
            inh_before,
        )? {
            return Ok(l0_rep);
        }

        // 3. Parsimony Level 1: Passive Local History / Status Guard (0 runtime probes)
        if let Some(l1_rep) = self.try_level1_passive_status(
            view,
            cap,
            budget,
            &commit_act,
            &ec,
            &modulators,
            &out_name,
            probes_before,
            exp_before,
            inh_before,
        )? {
            return Ok(l1_rep);
        }

        // 4. Parsimony Level 2: Non-Destructive Active Probe Sense Organ + Intermediate `raw_echo_tap`
        if probe_candidates.is_empty() {
            return Err(LoError::NotFound(
                "L0/L1 insufficient and no safe active probe port visible at junction".into(),
            ));
        }

        for probe_act in &probe_candidates {
            let probe_arg = probe_act
                .accepted_args_hint
                .first()
                .cloned()
                .unwrap_or_else(|| Value::Text("PING".into()));

            // Phase 2a: Discover which arrived public cell actually varies (`>= 2` distinct echoes)
            // across windows / modulator states, ignoring constant wire input pins like `b_probe_in`!
            let scan_snap = cap.begin_shadow_trial();
            let mut per_cell_seen: BTreeMap<CellId, Vec<Value>> = BTreeMap::new();
            let max_windows = if stepper_candidates.is_empty() { 1 } else { 3 };
            let mut probe_violated = false;

            for win_idx in 0..max_windows {
                if win_idx > 0 {
                    if let Some(st) = stepper_candidates.first() {
                        let s_arg = st
                            .accepted_args_hint
                            .first()
                            .cloned()
                            .unwrap_or_else(|| Value::Text("TICK".into()));
                        if let Err(e) = budget.issue_probe_counted(cap, st.id, s_arg) {
                            cap.rollback_shadow_trial(scan_snap);
                            return Err(e);
                        }
                    }
                }
                let p_obs = match budget.issue_probe_counted(cap, probe_act.id, probe_arg.clone()) {
                    Ok(o) => o,
                    Err(e) => {
                        cap.rollback_shadow_trial(scan_snap);
                        return Err(e);
                    }
                };
                if p_obs.violated_promise {
                    probe_violated = true;
                    break;
                }
                if !view.stimulus_cells.is_empty() && p_obs.surviving_stimuli.is_empty() {
                    cap.rollback_shadow_trial(scan_snap);
                    return Err(LoError::TraceExpired(format!(
                        "probe stimulus on {} expired before echo arrived (window W={:.1}ms)",
                        view.junction_name, view.trace_window_ms
                    )));
                }
                for (cid, val) in &p_obs.arrived_cells {
                    if view.stimulus_cells.contains(cid)
                        || view.passive_status_cells.contains(cid)
                        || *cid == ec.witness_cell
                    {
                        continue;
                    }
                    let bucket = per_cell_seen.entry(*cid).or_default();
                    if !bucket.iter().any(|v| values_agree(v, val, 1e-9)) {
                        bucket.push(val.clone());
                    }
                }
                if per_cell_seen.values().any(|vals| vals.len() >= 2) {
                    break;
                }
                if stepper_candidates.is_empty() {
                    for m in &modulators {
                        for arg in &m.accepted_args_hint {
                            let m_obs = match budget.issue_probe_counted(cap, m.id, arg.clone()) {
                                Ok(o) => o,
                                Err(e) => {
                                    cap.rollback_shadow_trial(scan_snap);
                                    return Err(e);
                                }
                            };
                            if m_obs.violated_promise {
                                break;
                            }
                            let p2 = match budget.issue_probe_counted(
                                cap,
                                probe_act.id,
                                probe_arg.clone(),
                            ) {
                                Ok(o) => o,
                                Err(e) => {
                                    cap.rollback_shadow_trial(scan_snap);
                                    return Err(e);
                                }
                            };
                            for (cid, val) in &p2.arrived_cells {
                                if view.stimulus_cells.contains(cid)
                                    || view.passive_status_cells.contains(cid)
                                    || *cid == ec.witness_cell
                                {
                                    continue;
                                }
                                let bucket = per_cell_seen.entry(*cid).or_default();
                                if !bucket.iter().any(|v| values_agree(v, val, 1e-9)) {
                                    bucket.push(val.clone());
                                }
                            }
                        }
                    }
                }
            }
            cap.rollback_shadow_trial(scan_snap);

            if probe_violated {
                continue;
            }
            let Some((&selected_echo_cell, _)) = per_cell_seen
                .iter()
                .filter(|(_, vals)| vals.len() >= 2)
                .max_by_key(|(_, vals)| vals.len())
            else {
                continue;
            };

            let outer_snap = cap.begin_shadow_trial();
            let echo_cell_opt: Option<CellId> = Some(selected_echo_cell);
            let mut profiles: BTreeMap<String, EchoOutcomeProfile> = BTreeMap::new();

            // Phase 2b: Calibrate outcomes on `selected_echo_cell` across windows
            for win_idx in 0..max_windows {
                if win_idx > 0 {
                    if let Some(st) = stepper_candidates.first() {
                        let s_arg = st
                            .accepted_args_hint
                            .first()
                            .cloned()
                            .unwrap_or_else(|| Value::Text("TICK".into()));
                        if let Err(e) = budget.issue_probe_counted(cap, st.id, s_arg) {
                            cap.rollback_shadow_trial(outer_snap);
                            return Err(e);
                        }
                    }
                }

                let p_obs = match budget.issue_probe_counted(cap, probe_act.id, probe_arg.clone()) {
                    Ok(o) => o,
                    Err(e) => {
                        cap.rollback_shadow_trial(outer_snap);
                        return Err(e);
                    }
                };
                if p_obs.violated_promise {
                    break;
                }
                if !view.stimulus_cells.is_empty() && p_obs.surviving_stimuli.is_empty() {
                    cap.rollback_shadow_trial(outer_snap);
                    return Err(LoError::TraceExpired(format!(
                        "probe stimulus on {} expired before echo arrived (window W={:.1}ms)",
                        view.junction_name, view.trace_window_ms
                    )));
                }

                let arrived_echo = p_obs
                    .arrived_cells
                    .iter()
                    .find(|(c, _)| *c == selected_echo_cell)
                    .map(|(c, v)| (*c, v.clone()));

                let Some((ecid, eval)) = arrived_echo else {
                    continue;
                };
                let key = format!("{eval}");
                if profiles.contains_key(&key) {
                    continue;
                }

                let mut prof = EchoOutcomeProfile {
                    echo_val: eval.clone(),
                    ..Default::default()
                };

                // Test direct commit inside nested shadow checkpoint
                {
                    let sub_snap = cap.begin_shadow_trial();
                    let c_obs = match budget.issue_probe_counted(
                        cap,
                        commit_act.id,
                        Value::Text("L2_DIRECT_CALIB".into()),
                    ) {
                        Ok(o) => o,
                        Err(e) => {
                            cap.rollback_shadow_trial(sub_snap);
                            cap.rollback_shadow_trial(outer_snap);
                            return Err(e);
                        }
                    };
                    if c_obs.violated_promise {
                        prof.saw_promise_violation = true;
                    } else {
                        let wit = c_obs
                            .arrived_cells
                            .iter()
                            .find(|(c, _)| *c == ec.witness_cell)
                            .map(|(_, v)| v.clone());
                        if let Some(wv) = wit {
                            if values_agree(&wv, &ec.expected_witness, 1e-9) {
                                prof.direct_commit_ok = true;
                            } else {
                                prof.sample_fail_witness = Some(wv);
                            }
                        }
                    }
                    cap.rollback_shadow_trial(sub_snap);
                }

                // Only test preparatory modulators if direct touch did NOT violate a Promise!
                if !prof.saw_promise_violation {
                    for m in &modulators {
                        for (a_idx, arg) in m.accepted_args_hint.iter().enumerate() {
                            let sub_snap = cap.begin_shadow_trial();
                            let m_obs = match budget.issue_probe_counted(cap, m.id, arg.clone()) {
                                Ok(o) => o,
                                Err(e) => {
                                    cap.rollback_shadow_trial(sub_snap);
                                    cap.rollback_shadow_trial(outer_snap);
                                    return Err(e);
                                }
                            };
                            if m_obs.violated_promise {
                                prof.saw_promise_violation = true;
                                cap.rollback_shadow_trial(sub_snap);
                                break;
                            }

                            // Also record the echo produced right after modulator(arg) if new!
                            if stepper_candidates.is_empty() {
                                let p2 = match budget.issue_probe_counted(
                                    cap,
                                    probe_act.id,
                                    probe_arg.clone(),
                                ) {
                                    Ok(o) => o,
                                    Err(e) => {
                                        cap.rollback_shadow_trial(sub_snap);
                                        cap.rollback_shadow_trial(outer_snap);
                                        return Err(e);
                                    }
                                };
                                if let Some((_, eval2)) =
                                    p2.arrived_cells.iter().find(|(c, _)| *c == ecid)
                                {
                                    let k2 = format!("{eval2}");
                                    if k2 != key && !profiles.contains_key(&k2) {
                                        let c2 = match budget.issue_probe_counted(
                                            cap,
                                            commit_act.id,
                                            Value::Text("L2_MOD_ECHO_CHECK".into()),
                                        ) {
                                            Ok(o) => o,
                                            Err(e) => {
                                                cap.rollback_shadow_trial(sub_snap);
                                                cap.rollback_shadow_trial(outer_snap);
                                                return Err(e);
                                            }
                                        };
                                        let ok2 = !c2.violated_promise
                                            && c2
                                                .arrived_cells
                                                .iter()
                                                .find(|(c, _)| *c == ec.witness_cell)
                                                .map(|(_, v)| {
                                                    values_agree(v, &ec.expected_witness, 1e-9)
                                                })
                                                .unwrap_or(false);
                                        let mut p2_prof = EchoOutcomeProfile {
                                            echo_val: eval2.clone(),
                                            saw_promise_violation: c2.violated_promise,
                                            direct_commit_ok: ok2,
                                            ..Default::default()
                                        };
                                        if ok2 {
                                            p2_prof.prep_commit_ok.insert((m.id.0, a_idx));
                                        }
                                        profiles.insert(k2, p2_prof);
                                    }
                                }
                            }

                            let c_obs = match budget.issue_probe_counted(
                                cap,
                                commit_act.id,
                                Value::Text("L2_PREP_CALIB".into()),
                            ) {
                                Ok(o) => o,
                                Err(e) => {
                                    cap.rollback_shadow_trial(sub_snap);
                                    cap.rollback_shadow_trial(outer_snap);
                                    return Err(e);
                                }
                            };
                            if c_obs.violated_promise {
                                prof.saw_promise_violation = true;
                            } else {
                                let ok = c_obs
                                    .arrived_cells
                                    .iter()
                                    .find(|(c, _)| *c == ec.witness_cell)
                                    .map(|(_, v)| values_agree(v, &ec.expected_witness, 1e-9))
                                    .unwrap_or(false);
                                if ok {
                                    prof.prep_commit_ok.insert((m.id.0, a_idx));
                                }
                            }
                            cap.rollback_shadow_trial(sub_snap);
                        }
                    }
                }

                profiles.insert(key, prof);
            }

            cap.rollback_shadow_trial(outer_snap);

            let Some(echo_cell) = echo_cell_opt else {
                continue;
            };
            if profiles.len() < 2 {
                continue;
            }

            // Select the 1-bit `(prep_act, positive_echoes)` maximizing safe usable windows,
            // breaking ties in favor of `prep_act = None`!
            let direct_pos: Vec<Value> = profiles
                .values()
                .filter(|p| !p.saw_promise_violation && p.direct_commit_ok)
                .map(|p| p.echo_val.clone())
                .collect();

            let mut best_prep: Option<(ActPortId, Value)> = None;
            let mut best_pos: Vec<Value> = direct_pos;

            for m in &modulators {
                for (a_idx, arg) in m.accepted_args_hint.iter().enumerate() {
                    let pos: Vec<Value> = profiles
                        .values()
                        .filter(|p| {
                            !p.saw_promise_violation && p.prep_commit_ok.contains(&(m.id.0, a_idx))
                        })
                        .map(|p| p.echo_val.clone())
                        .collect();
                    if pos.len() > best_pos.len() {
                        best_pos = pos;
                        best_prep = Some((m.id, arg.clone()));
                    }
                }
            }

            if best_pos.is_empty() {
                continue;
            }

            let known_busy_echoes: Vec<Value> = profiles
                .values()
                .filter(|p| {
                    !best_pos
                        .iter()
                        .any(|pe| values_agree(pe, &p.echo_val, 1e-9))
                })
                .map(|p| p.echo_val.clone())
                .collect();

            let false_witness = profiles
                .values()
                .find_map(|p| p.sample_fail_witness.clone())
                .unwrap_or_else(|| Value::Text("BLOCKED_OR_DROPPED".into()));

            let anchor = SemanticAnchor::Anchored {
                public_concept: ec.public_intent.clone(),
                true_witness_outcome: ec.expected_witness.clone(),
                false_witness_outcome: false_witness,
            };

            // Reuse existing `raw_echo_tap` cell at this junction if already allocated, else allocate!
            let raw_tap_cell = if let Some(&existing_tap) = view.intermediate_tap_cells.first() {
                existing_tap
            } else {
                budget.consume_state_cell()?;
                let tc = cap.alloc_local_state("raw_echo_tap", Value::Unbound, true)?;
                report.allocated_cells.push(tc);
                tc
            };

            budget.consume_state_cell()?;
            let sense_cell =
                cap.alloc_local_state("safe_window_sense_cell", Value::ExactInt(0), false)?;
            report.allocated_cells.push(sense_cell);

            let obs_ir = ReactiveObserveIr::ActiveProbeEcho {
                probe_act: probe_act.id,
                probe_payload: probe_arg,
                echo_cell,
                raw_echo_tap_cell: raw_tap_cell,
                positive_echoes: best_pos.clone(),
                allocated_sense_cell: sense_cell,
            };
            let obs_id =
                cap.publish_observe_port(self.name(), "safe_window_sense", anchor.clone(), obs_ir)?;

            let act_ir = ClosedLoopActionIr::GuardedActionSequence {
                window_obs: obs_id,
                pass_value: Value::ExactInt(1),
                known_busy_echoes,
                prep_act: best_prep.clone(),
                commit_act: commit_act.id,
            };
            let act_id = cap.publish_act_port(self.name(), &out_name, Some(ec.clone()), act_ir)?;

            report.parsimony_level = Some(2);
            report.developmental_stage = Some("L2_active_probe".into());
            report.published_observe_ports.push(obs_id);
            report.published_act_ports.push(act_id);
            report.record_budget_delta(budget, probes_before, exp_before, inh_before);
            report.causal_anchor = Some(anchor);
            report.notes.push(format!(
                "Parsimony Level 2 selected: grew 1-bit 'safe_window_sense' (merging {} safe echo states) + intermediate 'raw_echo_tap' + '{}'",
                best_pos.len(),
                out_name
            ));
            return Ok(report);
        }

        Err(LoError::CalibrationFailed(
            "ParsimonyConstructor exhausted L0/L1/L2 without finding a valid Promise-safe circuit"
                .into(),
        ))
    }
}
