use std::collections::BTreeMap;

use lo_core::{values_agree, LoError, Value};
use lo_ir::{ClosedLoopActionIr, EffectContract, ReactiveObserveIr, SemanticAnchor};
use lo_kernel::{ConstructCap, JunctionView, PublicActPortSummary, PublicObservePortSummary};

use crate::contract::{LocalConstructorUnit, SynthesisBudget, SynthesisReport};

/// Day-2+ Facilitated-Variation / Exaptation Constructor (`TapExaptationConstructor`).
///
/// Strictly non-omniscient (`&JunctionView` + `&mut ConstructCap`, zero `Space` access):
/// Reuses an already-grown Day-1 active-probe organ (`upstream_obs`) together with its accessible
/// intermediate raw-echo tap cell (`raw_echo_tap`) to synthesize a finer downstream distinction
/// under a tight exploratory probe budget where cold-start discovery or a 1-bit Day-1 boolean cache
/// fails — while honestly returning `Err(LoError::CalibrationFailed)` when the Day-2 property is
/// orthogonal to `raw_echo_tap` (Regime C).
#[derive(Clone, Debug)]
pub struct TapExaptationConstructor {
    pub require_frustration: bool,
    pub target_intent: String,
    pub published_act_name: Option<String>,
}

impl TapExaptationConstructor {
    pub fn new(target_intent: impl Into<String>) -> Self {
        Self {
            require_frustration: false,
            target_intent: target_intent.into(),
            published_act_name: None,
        }
    }

    pub fn with_require_frustration(mut self, req: bool) -> Self {
        self.require_frustration = req;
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
        let chosen = view
            .available_act_ports
            .iter()
            .filter(|a| view.member_units.contains(&a.unit_id))
            .find(|a| {
                a.effect_contract
                    .as_ref()
                    .map(|e| e.public_intent == self.target_intent)
                    .unwrap_or(false)
            })
            .cloned()
            .ok_or_else(|| {
                LoError::NotFound(format!(
                    "no base Unit ActPort with EffectContract '{}' at junction",
                    self.target_intent
                ))
            })?;
        let ec = chosen.effect_contract.clone().unwrap();
        if !view.cell_names.contains_key(&ec.witness_cell) {
            return Err(LoError::CalibrationFailed(format!(
                "witness cell {:?} for '{}' is not visible at junction",
                ec.witness_cell, ec.public_intent
            )));
        }
        Ok((chosen, ec))
    }

    fn find_upstream_tap_observer(
        &self,
        view: &JunctionView,
    ) -> Result<(PublicObservePortSummary, lo_core::CellId), LoError> {
        view.available_observe_ports
            .iter()
            .rev()
            .find_map(|o| o.raw_tap_cell.map(|tc| (o.clone(), tc)))
            .ok_or_else(|| {
                LoError::NotFound(
                    "no existing ObservePort exposing an intermediate raw_echo_tap cell at junction"
                        .into(),
                )
            })
    }
}

#[derive(Clone, Debug, Default)]
struct TapSampleStats {
    tap_val: Value,
    hits: usize,
    misses: usize,
    sample_miss_witness: Option<Value>,
}

impl LocalConstructorUnit for TapExaptationConstructor {
    fn name(&self) -> &str {
        "TapExaptationConstructor"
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
            report
                .notes
                .push("frustration_count == 0; TapExaptationConstructor remained quiet".into());
            return Ok(report);
        }

        let probes_before = budget.probes_used;
        let exp_before = budget.exploratory_trials;
        let inh_before = budget.inherited_sensor_actuations;
        let (commit_act, ec) = self.find_target_commit_act(view)?;
        let (upstream_obs, tap_cell) = self.find_upstream_tap_observer(view)?;
        let out_name = self
            .published_act_name
            .clone()
            .unwrap_or_else(|| ec.public_intent.clone());

        // Identify optional non-stimulus slot stepper among 1-arg safe ports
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
        let mut stats: BTreeMap<String, TapSampleStats> = BTreeMap::new();
        let mut confirmed_consistent_positive = false;

        for step_idx in 0..8 {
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

            // Use Day-1's already-verified safe observer while transparently charging its
            // underlying physical probe actuation to the unified SynthesisBudget!
            let upstream_val = match budget.eval_observer_counted(cap, upstream_obs.id) {
                Ok(v) => v,
                Err(e) => {
                    cap.rollback_shadow_trial(outer_snap);
                    return Err(e);
                }
            };

            // Skip windows Day 1 already knows are unsafe/busy (`upstream_val == 0`)!
            if !values_agree(&upstream_val, &Value::ExactInt(1), 1e-9) {
                continue;
            }

            let cur_view = cap.refresh_view()?;
            let tap_val = cur_view
                .visible_traces
                .get(&tap_cell)
                .and_then(|s| s.first())
                .map(|s| s.value.clone())
                .unwrap_or(Value::Unbound);
            let key = format!("{tap_val}");

            // If this `tap_val` already missed once, don't waste budget re-testing a known miss
            if let Some(existing) = stats.get(&key) {
                if existing.misses > 0 && existing.hits == 0 {
                    continue;
                }
            }

            // Shadow-test `commit_act` on this free window
            let sub_snap = cap.begin_shadow_trial();
            let c_obs = match budget.issue_probe_counted(
                cap,
                commit_act.id,
                Value::Text("TAP_EXAPT_TRIAL".into()),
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
                cap.rollback_shadow_trial(outer_snap);
                return Err(LoError::CalibrationFailed(
                    "candidate Day-2 action violated co-resident Promise inside safe window".into(),
                ));
            }

            let wit = c_obs
                .arrived_cells
                .iter()
                .find(|(c, _)| *c == ec.witness_cell)
                .map(|(_, v)| v.clone())
                .unwrap_or(Value::Unbound);
            let hit = values_agree(&wit, &ec.expected_witness, 1e-9);

            let entry = stats.entry(key).or_insert_with(|| TapSampleStats {
                tap_val: tap_val.clone(),
                ..Default::default()
            });
            if hit {
                entry.hits += 1;
            } else {
                entry.misses += 1;
                entry.sample_miss_witness = Some(wit);
            }

            // Honest Regime-C Orthogonality Check:
            // If identical `raw_echo_tap` value ever produces both hit and miss, `raw_echo_tap`
            // does NOT carry information about this target witness!
            if entry.hits > 0 && entry.misses > 0 {
                cap.rollback_shadow_trial(outer_snap);
                return Err(LoError::CalibrationFailed(format!(
                    "orthogonal target '{}': identical raw_echo_tap value {} produced conflicting outcomes (0 shortcut gain)",
                    ec.public_intent, tap_val
                )));
            }

            let has_pos_confirmed = stats.values().any(|s| s.hits >= 2 && s.misses == 0);
            let has_neg = stats.values().any(|s| s.misses >= 1 && s.hits == 0);
            if has_pos_confirmed && has_neg {
                confirmed_consistent_positive = true;
                break;
            }
        }

        cap.rollback_shadow_trial(outer_snap);

        let pos_echoes: Vec<Value> = stats
            .values()
            .filter(|s| s.hits > 0 && s.misses == 0)
            .map(|s| s.tap_val.clone())
            .collect();
        let has_neg = stats.values().any(|s| s.misses > 0 && s.hits == 0);

        if pos_echoes.is_empty()
            || (!confirmed_consistent_positive && stepper_opt.is_some())
            || !has_neg
        {
            return Err(LoError::CalibrationFailed(format!(
                "raw_echo_tap did not deterministically separate '{}' within probe budget",
                ec.public_intent
            )));
        }

        let false_wit = stats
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
        report.allocated_cells.push(exapt_cell);

        let obs_name = format!("exapt_{}_sense", ec.public_intent);
        let obs_ir = ReactiveObserveIr::TapExaptation {
            upstream_obs: upstream_obs.id,
            raw_echo_tap_cell: tap_cell,
            positive_echoes: pos_echoes.clone(),
            allocated_sense_cell: exapt_cell,
        };
        let obs_id = cap.publish_observe_port(self.name(), &obs_name, anchor.clone(), obs_ir)?;

        let act_ir = ClosedLoopActionIr::GuardedActionSequence {
            window_obs: obs_id,
            pass_value: Value::ExactInt(1),
            known_busy_echoes: Vec::new(),
            prep_act: None,
            commit_act: commit_act.id,
        };
        let act_id = cap.publish_act_port(self.name(), &out_name, Some(ec.clone()), act_ir)?;

        report.parsimony_level = Some(1);
        report.developmental_stage = Some("L1b_spatial_tap".into());
        report.published_observe_ports.push(obs_id);
        report.published_act_ports.push(act_id);
        report.record_budget_delta(budget, probes_before, exp_before, inh_before);
        report.causal_anchor = Some(anchor);
        report.notes.push(format!(
            "Exapted '{}' from '{}' intermediate tap {:?} in {} physical actuations ({} exploratory + {} inherited, positive={:?})",
            out_name,
            upstream_obs.name,
            tap_cell,
            report.total_physical_actuations,
            report.exploratory_trials,
            report.inherited_sensor_actuations,
            pos_echoes
        ));
        Ok(report)
    }
}
