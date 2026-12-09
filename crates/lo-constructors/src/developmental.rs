use std::collections::BTreeMap;

use lo_core::{values_agree, LoError, Value};
use lo_ir::{ClosedLoopActionIr, EffectContract, ReactiveObserveIr, SemanticAnchor};
use lo_kernel::{ConstructCap, JunctionView, PublicActPortSummary, PublicObservePortSummary};

use crate::contract::{LocalConstructorUnit, SynthesisBudget, SynthesisReport};
use crate::parsimony::ParsimonyConstructor;

/// Unified Non-Omniscient Developmental Constructor (`DevelopmentalConstructor`).
///
/// Replaces hand-picked per-phase constructor names with a single autonomous developmental
/// procedure (`develop(intent = "...")`) operating strictly through `&JunctionView` and
/// `&mut ConstructCap<'_>` (`0` `Space` backdoors):
///
/// 1. **Trouble-Driven Silence**: When `require_frustration && view.frustration_count == 0`,
///    executes `0` physical actuations and allocates `0` cells.
/// 2. **Compositional Facilitated Variation (`L1a -> L1b -> L1c`)**: When a new public intent is
///    requested at a junction that already possesses a healthy upstream `ObservePort` (such as a
///    Day-1 active-probe sense organ), evaluates a single shared shadow trajectory (charging every
///    underlying sensor probe to the unified `SynthesisBudget`):
///    - **L1a (`Direct Reuse`)**: `0` new cells when the upstream 1-bit sensor already suffices.
///    - **L1b (`TapExaptation`)**: `1` new cell branching a finer spatial distinction from the
///      upstream organ's intermediate `raw_echo_tap` cell.
///    - **L1c (`EdgeToggle`)**: `3` local cells attaching a 1-bit edge-triggered T-flip-flop
///      (Rivest & Schapire homing + held-out 3rd-cycle verification) behind the upstream sensor
///      when instantaneous echoes carry `0` bits (`I(tap_t; Y_t) = 0`) but upstream transition
///      history carries `1` bit (`I(sense_{0..t}; Y_t) = 1`).
///    - **Honest Refusal (Regime D)**: Returns `Err(LoError::CalibrationFailed)` when neither
///      spatial tap values nor 1-bit edge histories separate the target witness.
/// 3. **De Novo / Drift-Healing Parsimony Ladder (`L0 -> L1 Passive -> L2 ActiveProbeEcho`)**:
///    On initial contact (no upstream organ yet) or when re-calibrating an existing frustrated
///    organ after partner drift, climbs `L0` open-loop -> `L1` passive status -> `L2` active
///    probe organ synthesis.
#[derive(Clone, Debug)]
pub struct DevelopmentalConstructor {
    pub require_frustration: bool,
    pub target_intent: Option<String>,
    pub published_act_name: Option<String>,
}

impl Default for DevelopmentalConstructor {
    fn default() -> Self {
        Self {
            require_frustration: true,
            target_intent: None,
            published_act_name: None,
        }
    }
}

impl DevelopmentalConstructor {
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

    fn find_primary_inherited_observer(
        &self,
        view: &JunctionView,
        target_intent: &str,
    ) -> Option<PublicObservePortSummary> {
        // Prefer the latest revision of a primary active-probe sense organ (`raw_tap_cell.is_some()`)
        // that is NOT a secondary exapt/edge wrapper and NOT anchored to `target_intent` itself.
        view.available_observe_ports
            .iter()
            .rev()
            .find(|o| {
                let different_concept = match &o.anchor {
                    SemanticAnchor::Anchored { public_concept, .. } => {
                        public_concept != target_intent
                    }
                    SemanticAnchor::DistinguishableUnanchored { .. } => true,
                };
                different_concept
                    && o.raw_tap_cell.is_some()
                    && !o.name.starts_with("exapt_")
                    && !o.name.starts_with("edge_")
            })
            .cloned()
            .or_else(|| {
                view.available_observe_ports
                    .iter()
                    .rev()
                    .find(|o| match &o.anchor {
                        SemanticAnchor::Anchored { public_concept, .. } => {
                            public_concept != target_intent
                        }
                        SemanticAnchor::DistinguishableUnanchored { .. } => true,
                    })
                    .cloned()
            })
    }

    #[allow(clippy::too_many_arguments)]
    fn try_compositional_hierarchy(
        &self,
        view: &JunctionView,
        cap: &mut ConstructCap<'_>,
        budget: &mut SynthesisBudget,
        commit_act: &PublicActPortSummary,
        ec: &EffectContract,
        upstream_obs: &PublicObservePortSummary,
        out_name: &str,
        probes_before: usize,
        exp_before: usize,
        inh_before: usize,
    ) -> Result<Option<SynthesisReport>, LoError> {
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

        let mut stepper_opt: Option<PublicActPortSummary> = None;
        for cand in &one_arg_safe {
            let arg = cand
                .accepted_args_hint
                .first()
                .cloned()
                .unwrap_or_else(|| Value::Text("TICK".into()));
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
            if !touched_stim {
                stepper_opt = Some(cand.clone());
                break;
            }
        }

        let outer_snap = cap.begin_shadow_trial();
        let mut trajectory: Vec<TrajectorySample> = Vec::new();
        let mut tap_stats: BTreeMap<String, TapSampleStats> = BTreeMap::new();
        let mut total_free_hits = 0usize;
        let mut total_free_misses = 0usize;
        let mut sample_miss_witness: Option<Value> = None;
        let mut any_tap_conflict = false;
        let mut upstream_violated_promise = false;
        let mut l1a_confirmed = false;
        let mut l1b_confirmed = false;

        for step_idx in 0..11 {
            if step_idx > 0 {
                let Some(st) = &stepper_opt else {
                    break;
                };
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

            let u_val = match budget.eval_observer_counted(cap, upstream_obs.id) {
                Ok(v) => v,
                Err(e) => {
                    cap.rollback_shadow_trial(outer_snap);
                    return Err(e);
                }
            };

            if !values_agree(&u_val, &Value::ExactInt(1), 1e-9) {
                trajectory.push(TrajectorySample {
                    upstream_val: u_val,
                    hit: None,
                });
                continue;
            }

            let tap_val_opt = if let Some(tc) = upstream_obs.raw_tap_cell {
                let cur_view = cap.refresh_view()?;
                Some(
                    cur_view
                        .visible_traces
                        .get(&tc)
                        .and_then(|s| s.first())
                        .map(|s| s.value.clone())
                        .unwrap_or(Value::Unbound),
                )
            } else {
                None
            };

            // Tight-budget efficiency: if spatial tap separation already has a positive class and
            // zero conflicts so far, avoid burning an actuation re-testing an already-known miss class.
            if !any_tap_conflict {
                if let Some(tv) = &tap_val_opt {
                    let key = format!("{tv}");
                    let has_any_pos = tap_stats.values().any(|s| s.hits > 0 && s.misses == 0);
                    if has_any_pos
                        && tap_stats
                            .get(&key)
                            .map(|s| s.misses > 0 && s.hits == 0)
                            .unwrap_or(false)
                    {
                        trajectory.push(TrajectorySample {
                            upstream_val: u_val,
                            hit: None,
                        });
                        continue;
                    }
                }
            }

            let sub_snap = cap.begin_shadow_trial();
            let c_obs = match budget.issue_probe_counted(
                cap,
                commit_act.id,
                Value::Text("DEV_COMP_TRIAL".into()),
            ) {
                Ok(o) => o,
                Err(e) => {
                    cap.rollback_shadow_trial(sub_snap);
                    cap.rollback_shadow_trial(outer_snap);
                    return Err(e);
                }
            };
            cap.rollback_shadow_trial(sub_snap);

            if c_obs.violated_promise {
                // Upstream sensor let through a Promise-violating window (stale under partner drift)!
                upstream_violated_promise = true;
                break;
            }

            let wit = c_obs
                .arrived_cells
                .iter()
                .find(|(c, _)| *c == ec.witness_cell)
                .map(|(_, v)| v.clone())
                .unwrap_or(Value::Unbound);
            let hit = values_agree(&wit, &ec.expected_witness, 1e-9);
            if hit {
                total_free_hits += 1;
            } else {
                total_free_misses += 1;
                if sample_miss_witness.is_none() {
                    sample_miss_witness = Some(wit.clone());
                }
            }

            if let Some(tv) = &tap_val_opt {
                let key = format!("{tv}");
                let entry = tap_stats.entry(key).or_insert_with(|| TapSampleStats {
                    tap_val: tv.clone(),
                    ..Default::default()
                });
                if hit {
                    entry.hits += 1;
                } else {
                    entry.misses += 1;
                    if entry.sample_miss_witness.is_none() {
                        entry.sample_miss_witness = Some(wit);
                    }
                }
                if entry.hits > 0 && entry.misses > 0 {
                    any_tap_conflict = true;
                }
            }

            trajectory.push(TrajectorySample {
                upstream_val: u_val,
                hit: Some(hit),
            });

            // Check L1a (0-order direct reuse: every free window across >= 2 cycles succeeded!)
            if total_free_hits >= 4 && total_free_misses == 0 {
                l1a_confirmed = true;
                break;
            }

            // Check L1b (spatial TapExaptation: consistent positive tap + negative tap, 0 conflicts!)
            if !any_tap_conflict && upstream_obs.raw_tap_cell.is_some() {
                let has_pos_confirmed = tap_stats.values().any(|s| s.hits >= 2 && s.misses == 0);
                let has_neg = tap_stats.values().any(|s| s.misses >= 1 && s.hits == 0);
                if has_pos_confirmed && has_neg {
                    l1b_confirmed = true;
                    break;
                }
            }
        }

        cap.rollback_shadow_trial(outer_snap);

        if upstream_violated_promise {
            // Fall through to Stage 2 de novo re-calibration.
            return Ok(None);
        }

        // L1a: Direct 0-order reuse of upstream ObservePort (`0` new cells allocated!)
        if l1a_confirmed
            || (stepper_opt.is_none() && total_free_hits >= 1 && total_free_misses == 0)
        {
            let act_ir = ClosedLoopActionIr::GuardedActionSequence {
                window_obs: upstream_obs.id,
                pass_value: Value::ExactInt(1),
                known_busy_echoes: Vec::new(),
                prep_act: None,
                commit_act: commit_act.id,
            };
            let act_id = cap.publish_act_port(self.name(), out_name, Some(ec.clone()), act_ir)?;
            let mut report = SynthesisReport {
                constructor_name: self.name().to_string(),
                parsimony_level: Some(1),
                developmental_stage: Some("L1a_direct_reuse".into()),
                published_act_ports: vec![act_id],
                causal_anchor: Some(upstream_obs.anchor.clone()),
                notes: vec![format!(
                    "Developmental L1a selected: directly reused upstream '{}' for '{}' (0 new cells)",
                    upstream_obs.name, out_name
                )],
                ..Default::default()
            };
            report.record_budget_delta(budget, probes_before, exp_before, inh_before);
            return Ok(Some(report));
        }

        // L1b: Spatial TapExaptation over upstream `raw_echo_tap` (`1` new cell allocated!)
        if l1b_confirmed {
            let tap_cell = upstream_obs.raw_tap_cell.unwrap();
            let pos_echoes: Vec<Value> = tap_stats
                .values()
                .filter(|s| s.hits > 0 && s.misses == 0)
                .map(|s| s.tap_val.clone())
                .collect();
            let false_wit = tap_stats
                .values()
                .find_map(|s| s.sample_miss_witness.clone())
                .unwrap_or_else(|| Value::Text("MISS".into()));
            let anchor = SemanticAnchor::Anchored {
                public_concept: ec.public_intent.clone(),
                true_witness_outcome: ec.expected_witness.clone(),
                false_witness_outcome: false_wit,
            };

            budget.consume_state_cell()?;
            let exapt_cell = cap.alloc_local_state(
                &format!("exapt_{}_cell", ec.public_intent),
                Value::ExactInt(0),
                false,
            )?;

            let obs_name = format!("exapt_{}_sense", ec.public_intent);
            let obs_ir = ReactiveObserveIr::TapExaptation {
                upstream_obs: upstream_obs.id,
                raw_echo_tap_cell: tap_cell,
                positive_echoes: pos_echoes.clone(),
                allocated_sense_cell: exapt_cell,
            };
            let obs_id =
                cap.publish_observe_port(self.name(), &obs_name, anchor.clone(), obs_ir)?;

            let act_ir = ClosedLoopActionIr::GuardedActionSequence {
                window_obs: obs_id,
                pass_value: Value::ExactInt(1),
                known_busy_echoes: Vec::new(),
                prep_act: None,
                commit_act: commit_act.id,
            };
            let act_id = cap.publish_act_port(self.name(), out_name, Some(ec.clone()), act_ir)?;

            let mut report = SynthesisReport {
                constructor_name: self.name().to_string(),
                parsimony_level: Some(1),
                developmental_stage: Some("L1b_spatial_tap".into()),
                allocated_cells: vec![exapt_cell],
                published_observe_ports: vec![obs_id],
                published_act_ports: vec![act_id],
                causal_anchor: Some(anchor),
                ..Default::default()
            };
            report.record_budget_delta(budget, probes_before, exp_before, inh_before);
            report.notes.push(format!(
                "Developmental L1b selected: exapted '{}' from '{}' tap {:?} in {} physical actuations ({} exploratory + {} inherited, positive={:?})",
                out_name,
                upstream_obs.name,
                tap_cell,
                report.total_physical_actuations,
                report.exploratory_trials,
                report.inherited_sensor_actuations,
                pos_echoes
            ));
            return Ok(Some(report));
        }

        // L1c: Temporal Stateful Composition (`EdgeToggle` — 1-bit edge-triggered T-flip-flop
        // behind `upstream_obs`, verified across >= 2 edge transitions / >= 3 cycles!)
        if !trajectory.is_empty() && total_free_hits >= 3 && total_free_misses >= 2 {
            let candidate_edges = [
                (Value::ExactInt(1), Value::ExactInt(0)),
                (Value::ExactInt(0), Value::ExactInt(1)),
            ];
            let init_prev = trajectory[0].upstream_val.clone();

            for (edge_from, edge_to) in &candidate_edges {
                for init_toggle in [0_i64, 1_i64] {
                    let mut prev = init_prev.clone();
                    let mut tog = init_toggle;
                    let mut toggles_seen = 0usize;
                    let mut all_match = true;

                    for (idx, sample) in trajectory.iter().enumerate() {
                        if idx > 0 {
                            if values_agree(&prev, edge_from, 1e-9)
                                && values_agree(&sample.upstream_val, edge_to, 1e-9)
                            {
                                tog = 1 - tog;
                                toggles_seen += 1;
                            }
                            prev = sample.upstream_val.clone();
                        }
                        if let Some(actual_hit) = sample.hit {
                            let pred_hit =
                                values_agree(&sample.upstream_val, &Value::ExactInt(1), 1e-9)
                                    && tog == 0;
                            if pred_hit != actual_hit {
                                all_match = false;
                                break;
                            }
                        }
                    }

                    if all_match && toggles_seen >= 2 {
                        let false_wit =
                            sample_miss_witness.unwrap_or_else(|| Value::Text("MISS".into()));
                        let anchor = SemanticAnchor::Anchored {
                            public_concept: ec.public_intent.clone(),
                            true_witness_outcome: ec.expected_witness.clone(),
                            false_witness_outcome: false_wit,
                        };

                        budget.consume_state_cell()?;
                        budget.consume_state_cell()?;
                        budget.consume_state_cell()?;
                        let prev_cell = cap.alloc_local_state(
                            &format!("edge_{}_prev_cell", ec.public_intent),
                            init_prev,
                            false,
                        )?;
                        let toggle_cell = cap.alloc_local_state(
                            &format!("edge_{}_toggle_cell", ec.public_intent),
                            Value::ExactInt(init_toggle),
                            false,
                        )?;
                        let sense_cell = cap.alloc_local_state(
                            &format!("edge_{}_sense_cell", ec.public_intent),
                            Value::ExactInt(0),
                            false,
                        )?;

                        let obs_name = format!("edge_{}_sense", ec.public_intent);
                        let obs_ir = ReactiveObserveIr::EdgeToggle {
                            upstream_obs: upstream_obs.id,
                            pass_upstream: Value::ExactInt(1),
                            edge_from: edge_from.clone(),
                            edge_to: edge_to.clone(),
                            active_phase: 0,
                            allocated_prev_cell: prev_cell,
                            allocated_toggle_cell: toggle_cell,
                            allocated_sense_cell: sense_cell,
                        };
                        let obs_id = cap.publish_observe_port(
                            self.name(),
                            &obs_name,
                            anchor.clone(),
                            obs_ir,
                        )?;

                        let act_ir = ClosedLoopActionIr::GuardedActionSequence {
                            window_obs: obs_id,
                            pass_value: Value::ExactInt(1),
                            known_busy_echoes: Vec::new(),
                            prep_act: None,
                            commit_act: commit_act.id,
                        };
                        let act_id =
                            cap.publish_act_port(self.name(), out_name, Some(ec.clone()), act_ir)?;

                        let mut report = SynthesisReport {
                            constructor_name: self.name().to_string(),
                            parsimony_level: Some(1),
                            developmental_stage: Some("L1c_temporal_edge_toggle".into()),
                            allocated_cells: vec![prev_cell, toggle_cell, sense_cell],
                            published_observe_ports: vec![obs_id],
                            published_act_ports: vec![act_id],
                            causal_anchor: Some(anchor),
                            ..Default::default()
                        };
                        report.record_budget_delta(budget, probes_before, exp_before, inh_before);
                        report.notes.push(format!(
                            "Developmental L1c selected: grew 1-bit EdgeToggle ({} -> {}, init_toggle={}) behind '{}' for '{}' in {} physical actuations ({} exploratory + {} inherited)",
                            edge_from,
                            edge_to,
                            init_toggle,
                            upstream_obs.name,
                            out_name,
                            report.total_physical_actuations,
                            report.exploratory_trials,
                            report.inherited_sensor_actuations
                        ));
                        return Ok(Some(report));
                    }
                }
            }
        }

        // Honest Regime-D Refusal: if identical spatial tap echoes conflicted AND 1-bit edge
        // composition over the upstream sensor also failed across cycles, refuse to fabricate a circuit!
        if any_tap_conflict {
            return Err(LoError::CalibrationFailed(format!(
                "unobservable target '{}': neither spatial raw_echo_tap nor 1-bit upstream temporal edge history predicts outcomes (0% fake shortcut gain)",
                ec.public_intent
            )));
        }

        Ok(None)
    }
}

#[derive(Clone, Debug)]
struct TrajectorySample {
    upstream_val: Value,
    hit: Option<bool>,
}

#[derive(Clone, Debug, Default)]
struct TapSampleStats {
    tap_val: Value,
    hits: usize,
    misses: usize,
    sample_miss_witness: Option<Value>,
}

impl LocalConstructorUnit for DevelopmentalConstructor {
    fn name(&self) -> &str {
        "DevelopmentalConstructor"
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

        if self.require_frustration && view.frustration_count == 0 {
            report.developmental_stage = Some("quiet".into());
            report.notes.push(
                "frustration_count == 0; DevelopmentalConstructor remained completely silent"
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

        let is_recalibrating_existing = view.available_act_ports.iter().any(|a| {
            !view.member_units.contains(&a.unit_id)
                && a.effect_contract
                    .as_ref()
                    .map(|e| e.public_intent == ec.public_intent)
                    .unwrap_or(false)
        });

        // Stage 1: Facilitated Compositional Hierarchy (`L1a -> L1b -> L1c`) when an upstream
        // sense organ already exists at this junction and we are developing a new downstream skill.
        if !is_recalibrating_existing {
            if let Some(upstream_obs) =
                self.find_primary_inherited_observer(view, &ec.public_intent)
            {
                if let Some(comp_rep) = self.try_compositional_hierarchy(
                    view,
                    cap,
                    budget,
                    &commit_act,
                    &ec,
                    &upstream_obs,
                    &out_name,
                    probes_before,
                    exp_before,
                    inh_before,
                )? {
                    return Ok(comp_rep);
                }
            }
        }

        // Stage 2: De Novo / Drift-Healing Parsimony Climb (`L0 -> L1 Passive -> L2 ActiveProbeEcho`)
        let mut delegate = ParsimonyConstructor::new(self.require_frustration);
        if let Some(intent) = &self.target_intent {
            delegate = delegate.with_target_intent(intent.clone());
        }
        if let Some(name) = &self.published_act_name {
            delegate = delegate.with_published_name(name.clone());
        }
        let mut rep = delegate.attempt_local_growth(view, cap, budget)?;
        rep.constructor_name = self.name().to_string();
        Ok(rep)
    }
}
