use lo_core::{values_agree, LoError, Value};
use lo_ir::{ClosedLoopActionIr, SemanticAnchor};
use lo_kernel::{ConstructCap, JunctionView, PublicActPortSummary};

use crate::contract::{LocalConstructorUnit, SynthesisBudget, SynthesisReport};

/// Synthesizes a closed-loop `PreconditionFeedbackChain` `ActPort` at a `Junction` by combining
/// a newly born `ObservePort` (`ready_sense`) with preparatory actuation and external
/// `EffectContract` verification.
///
/// Strictly refuses to guess semantics when `ready_sense` is `DistinguishableUnanchored` and no
/// external witness cell is visible (`Err(LoError::CalibrationFailed)`).
#[derive(Clone, Debug, Default)]
pub struct ActionChainConstructor;

impl ActionChainConstructor {
    pub fn new() -> Self {
        Self
    }
}

impl LocalConstructorUnit for ActionChainConstructor {
    fn name(&self) -> &str {
        "ActionChainConstructor"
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

        let commit_act: PublicActPortSummary = view
            .available_act_ports
            .iter()
            .filter(|a| view.member_units.contains(&a.unit_id))
            .find(|a| a.effect_contract.is_some())
            .cloned()
            .ok_or_else(|| {
                LoError::NotFound("no target ActPort with public EffectContract at junction".into())
            })?;
        let ec = commit_act.effect_contract.clone().unwrap();

        if !view.cell_names.contains_key(&ec.witness_cell) {
            return Err(LoError::CalibrationFailed(format!(
                "cannot ground EffectContract '{}' without visible witness cell {:?}",
                ec.public_intent, ec.witness_cell
            )));
        }

        // Find the latest anchored ObservePort matching `ec.public_intent`
        let obs_port = view
            .available_observe_ports
            .iter()
            .rev()
            .find(|o| match &o.anchor {
                SemanticAnchor::Anchored { public_concept, .. } => {
                    public_concept == &ec.public_intent
                }
                SemanticAnchor::DistinguishableUnanchored { .. } => false,
            })
            .cloned()
            .ok_or_else(|| {
                LoError::CalibrationFailed(format!(
                    "no externally anchored ObservePort available to ground '{}'",
                    ec.public_intent
                ))
            })?;

        let prep_candidates: Vec<PublicActPortSummary> = view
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

        let probes_before = budget.probes_used;
        let exp_before = budget.exploratory_trials;
        let inh_before = budget.inherited_sensor_actuations;

        for prep in &prep_candidates {
            for cand_arg in &prep.accepted_args_hint {
                let snap = cap.begin_shadow_trial();
                let p_obs = match budget.issue_probe_counted(cap, prep.id, cand_arg.clone()) {
                    Ok(o) => o,
                    Err(e) => {
                        cap.rollback_shadow_trial(snap);
                        return Err(e);
                    }
                };
                if p_obs.violated_promise {
                    cap.rollback_shadow_trial(snap);
                    continue;
                }
                let sensed = match budget.eval_observer_counted(cap, obs_port.id) {
                    Ok(v) => v,
                    Err(e) => {
                        cap.rollback_shadow_trial(snap);
                        return Err(e);
                    }
                };
                cap.rollback_shadow_trial(snap);

                if values_agree(&sensed, &Value::ExactInt(1), 1e-9) {
                    let ir = ClosedLoopActionIr::PreconditionFeedbackChain {
                        busy_avoid_obs: None,
                        readiness_obs: obs_port.id,
                        ready_value: Value::ExactInt(1),
                        prep_act: Some((prep.id, cand_arg.clone())),
                        commit_act: commit_act.id,
                        timeout_ms: (view.trace_window_ms * 4.0).max(50.0),
                    };

                    let act_id =
                        cap.publish_act_port(self.name(), "reliable_commit", Some(ec.clone()), ir)?;

                    // Held-out end-to-end closed-loop verification inside ShadowSpace!
                    let verify_snap = cap.begin_shadow_trial();
                    if let Some(other_arg) = prep
                        .accepted_args_hint
                        .iter()
                        .find(|a| !values_agree(a, cand_arg, 1e-9))
                    {
                        if let Err(e) = budget.issue_probe_counted(cap, prep.id, other_arg.clone())
                        {
                            cap.rollback_shadow_trial(verify_snap);
                            return Err(e);
                        }
                    }
                    let verify_obs = match budget.issue_probe_counted(
                        cap,
                        act_id,
                        Value::Text("VERIFY_CLOSED_LOOP".into()),
                    ) {
                        Ok(o) => o,
                        Err(e) => {
                            cap.rollback_shadow_trial(verify_snap);
                            return Err(e);
                        }
                    };
                    cap.rollback_shadow_trial(verify_snap);

                    let witness_hit = !verify_obs.violated_promise
                        && verify_obs
                            .arrived_cells
                            .iter()
                            .find(|(c, _)| *c == ec.witness_cell)
                            .map(|(_, v)| values_agree(v, &ec.expected_witness, 1e-9))
                            .unwrap_or(false);

                    if !witness_hit {
                        return Err(LoError::CalibrationFailed(
                            "closed-loop action chain failed held-out witness verification".into(),
                        ));
                    }

                    report.parsimony_level = Some(2);
                    report.developmental_stage = Some("L2_action_chain".into());
                    report.published_act_ports.push(act_id);
                    report.record_budget_delta(budget, probes_before, exp_before, inh_before);
                    report.causal_anchor = Some(obs_port.anchor.clone());
                    report.notes.push(format!(
                        "grew PreconditionFeedbackChain 'reliable_commit' (prep={}({}), commit={})",
                        prep.name, cand_arg, commit_act.name
                    ));
                    return Ok(report);
                }
            }
        }

        Err(LoError::CalibrationFailed(
            "no candidate preparatory action drove readiness observer to ready state".into(),
        ))
    }
}
