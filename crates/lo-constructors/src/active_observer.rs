use lo_core::{values_agree, CellId, LoError, Value};
use lo_ir::{ReactiveObserveIr, SemanticAnchor};
use lo_kernel::{ConstructCap, JunctionView, PublicActPortSummary};

use crate::contract::{LocalConstructorUnit, SynthesisBudget, SynthesisReport};

/// Synthesizes a stateful or active-probing `ObservePort` at a `Junction` when passive surface
/// readings fail to distinguish hidden neighbor states that lead to divergent consequences.
///
/// Embodies the "Action as a New Sense Organ" principle: when passive status is constant (e.g.
/// `"IDLE"` in both armed and unarmed states), this constructor tests safe micro-probe actions
/// within its local budget, verifies that the probe stimulus survives physical trace eviction
/// (`d <= W`), grounds the echo against external witness consequences when available (or marks it
/// `DistinguishableUnanchored` when no external witness exists), allocates 1 local memory cell,
/// and publishes a verified `ReactiveObserveIr::ActiveProbeEcho` port.
#[derive(Clone, Debug, Default)]
pub struct ActiveObserverConstructor;

impl ActiveObserverConstructor {
    pub fn new() -> Self {
        Self
    }

    fn passive_status_separates_outcomes(view: &JunctionView) -> bool {
        if view.encounters.len() < 2 || view.outcome_cells.is_empty() {
            return false;
        }
        let outcome_set: Vec<JunctionEncounterRef<'_>> = view
            .encounters
            .iter()
            .filter(|e| view.outcome_cells.contains(&e.arrived_cell))
            .map(JunctionEncounterRef)
            .collect();
        if outcome_set.len() < 2 {
            return false;
        }
        let first_out = &outcome_set[0].0.arrived_value;
        let first_passive = &outcome_set[0].0.passive_status_snapshot;
        let mut saw_diff_outcome = false;
        for enc in &outcome_set[1..] {
            if !values_agree(&enc.0.arrived_value, first_out, 1e-9) {
                saw_diff_outcome = true;
                // If identical passive snapshot preceded a different outcome, passive status fails!
                let same_passive = enc.0.passive_status_snapshot.len() == first_passive.len()
                    && enc
                        .0
                        .passive_status_snapshot
                        .iter()
                        .zip(first_passive.iter())
                        .all(|((c1, v1), (c2, v2))| c1 == c2 && values_agree(v1, v2, 1e-9));
                if same_passive {
                    return false;
                }
            }
        }
        saw_diff_outcome
    }
}

struct JunctionEncounterRef<'a>(&'a lo_kernel::JunctionEncounter);

impl LocalConstructorUnit for ActiveObserverConstructor {
    fn name(&self) -> &str {
        "ActiveObserverConstructor"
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

        if Self::passive_status_separates_outcomes(view) {
            report
                .notes
                .push("passive status already separates outcomes; no active probe needed".into());
            return Ok(report);
        }

        // Partition public callable actions purely by public interface hints (zero private knowledge!)
        let probe_candidates: Vec<PublicActPortSummary> = view
            .available_act_ports
            .iter()
            .filter(|a| {
                a.is_probe_safe && a.effect_contract.is_none() && a.accepted_args_hint.len() <= 1
            })
            .cloned()
            .collect();

        let modulator_candidates: Vec<PublicActPortSummary> = view
            .available_act_ports
            .iter()
            .filter(|a| {
                a.is_probe_safe && a.effect_contract.is_none() && a.accepted_args_hint.len() >= 2
            })
            .cloned()
            .collect();

        let effector_with_witness: Option<PublicActPortSummary> = view
            .available_act_ports
            .iter()
            .find(|a| {
                a.effect_contract
                    .as_ref()
                    .map(|ec| view.cell_names.contains_key(&ec.witness_cell))
                    .unwrap_or(false)
            })
            .cloned();

        if probe_candidates.is_empty() || modulator_candidates.is_empty() {
            return Err(LoError::NotFound(
                "no safe exploratory probe + state modulator pair visible at junction".into(),
            ));
        }

        let probes_before = budget.probes_used;

        for probe_act in &probe_candidates {
            let probe_arg = probe_act
                .accepted_args_hint
                .first()
                .cloned()
                .unwrap_or_else(|| Value::Text("PING".into()));

            for mod_act in &modulator_candidates {
                let arg_a = &mod_act.accepted_args_hint[0];
                let arg_b = &mod_act.accepted_args_hint[1];

                // Trial A: apply mod_act(arg_a), then fire probe_act(probe_arg)
                budget.consume_probe()?;
                let _ = cap.issue_probe(mod_act.id, arg_a.clone())?;
                budget.consume_probe()?;
                let obs_a = cap.issue_probe(probe_act.id, probe_arg.clone())?;

                if !view.stimulus_cells.is_empty() && obs_a.surviving_stimuli.is_empty() {
                    return Err(LoError::TraceExpired(format!(
                        "probe stimulus on {} expired before echo arrived (window W={:.1}ms)",
                        view.junction_name, view.trace_window_ms
                    )));
                }

                // Trial B: apply mod_act(arg_b), then fire probe_act(probe_arg)
                budget.consume_probe()?;
                let _ = cap.issue_probe(mod_act.id, arg_b.clone())?;
                budget.consume_probe()?;
                let obs_b = cap.issue_probe(probe_act.id, probe_arg.clone())?;

                if !view.stimulus_cells.is_empty() && obs_b.surviving_stimuli.is_empty() {
                    return Err(LoError::TraceExpired(format!(
                        "probe stimulus on {} expired before echo arrived (window W={:.1}ms)",
                        view.junction_name, view.trace_window_ms
                    )));
                }

                // Search locally arrived public cells (excluding stimulus & passive status cells)
                // for an echo cell whose value deterministically separates `arg_a` from `arg_b`!
                let mut separating_echo: Option<(CellId, Value, Value)> = None;
                for (cid, val_a) in &obs_a.arrived_cells {
                    if view.stimulus_cells.contains(cid) || view.passive_status_cells.contains(cid)
                    {
                        continue;
                    }
                    if let Some((_, val_b)) = obs_b.arrived_cells.iter().find(|(c2, _)| c2 == cid) {
                        if !values_agree(val_a, val_b, 1e-9) {
                            separating_echo = Some((*cid, val_a.clone(), val_b.clone()));
                            break;
                        }
                    }
                }

                let Some((echo_cell, echo_a, echo_b)) = separating_echo else {
                    continue;
                };

                // Determine semantic grounding:
                // If an external witness EffectContract is visible at the junction, test which
                // echo (`echo_a` vs `echo_b`) actually precedes `expected_witness`!
                // Otherwise, remain honestly `DistinguishableUnanchored`.
                let (positive_echo, anchor) = if let Some(eff) = &effector_with_witness {
                    let ec = eff.effect_contract.as_ref().unwrap();

                    // Test arg_a -> effector
                    budget.consume_probe()?;
                    let _ = cap.issue_probe(mod_act.id, arg_a.clone())?;
                    budget.consume_probe()?;
                    let eff_a = cap.issue_probe(eff.id, Value::Text("WITNESS_CALIB_A".into()))?;
                    let wit_a = eff_a
                        .arrived_cells
                        .iter()
                        .find(|(c, _)| *c == ec.witness_cell)
                        .map(|(_, v)| v.clone())
                        .unwrap_or(Value::Unbound);

                    // Test arg_b -> effector
                    budget.consume_probe()?;
                    let _ = cap.issue_probe(mod_act.id, arg_b.clone())?;
                    budget.consume_probe()?;
                    let eff_b = cap.issue_probe(eff.id, Value::Text("WITNESS_CALIB_B".into()))?;
                    let wit_b = eff_b
                        .arrived_cells
                        .iter()
                        .find(|(c, _)| *c == ec.witness_cell)
                        .map(|(_, v)| v.clone())
                        .unwrap_or(Value::Unbound);

                    if values_agree(&wit_a, &ec.expected_witness, 1e-9)
                        && !values_agree(&wit_b, &ec.expected_witness, 1e-9)
                    {
                        (
                            echo_a.clone(),
                            SemanticAnchor::Anchored {
                                public_concept: ec.public_intent.clone(),
                                true_witness_outcome: wit_a,
                                false_witness_outcome: wit_b,
                            },
                        )
                    } else if values_agree(&wit_b, &ec.expected_witness, 1e-9)
                        && !values_agree(&wit_a, &ec.expected_witness, 1e-9)
                    {
                        (
                            echo_b.clone(),
                            SemanticAnchor::Anchored {
                                public_concept: ec.public_intent.clone(),
                                true_witness_outcome: wit_b,
                                false_witness_outcome: wit_a,
                            },
                        )
                    } else {
                        (
                            echo_a.clone(),
                            SemanticAnchor::DistinguishableUnanchored {
                                separation_gain: 1.0,
                            },
                        )
                    }
                } else {
                    (
                        echo_a.clone(),
                        SemanticAnchor::DistinguishableUnanchored {
                            separation_gain: 1.0,
                        },
                    )
                };

                // Allocate 1 persistent local state cell at the junction and publish `ready_sense`
                budget.consume_state_cell()?;
                let sense_cell = cap.alloc_local_state("ready_sense_cell", Value::ExactInt(0))?;
                let ir = ReactiveObserveIr::ActiveProbeEcho {
                    probe_act: probe_act.id,
                    probe_payload: probe_arg,
                    echo_cell,
                    positive_echo: positive_echo.clone(),
                    allocated_sense_cell: sense_cell,
                };
                let obs_id =
                    cap.publish_observe_port(self.name(), "ready_sense", anchor.clone(), ir)?;

                // Independent post-synthesis validation on two fresh trials
                budget.consume_probe()?;
                let _ = cap.issue_probe(mod_act.id, arg_a.clone())?;
                let read_a = cap.eval_observe_port(obs_id)?;

                budget.consume_probe()?;
                let _ = cap.issue_probe(mod_act.id, arg_b.clone())?;
                let read_b = cap.eval_observe_port(obs_id)?;

                if values_agree(&read_a, &read_b, 1e-9) {
                    return Err(LoError::CalibrationFailed(
                        "synthesized active observer failed held-out separation check".into(),
                    ));
                }

                report.allocated_cells.push(sense_cell);
                report.published_observe_ports.push(obs_id);
                report.probes_issued = budget.probes_used - probes_before;
                report.causal_anchor = Some(anchor);
                report.notes.push(format!(
                    "grew ActiveProbeEcho sense organ 'ready_sense' via {} -> echo cell {:?} (positive_echo={})",
                    probe_act.name, echo_cell, positive_echo
                ));
                return Ok(report);
            }
        }

        Err(LoError::CalibrationFailed(
            "no active probe separated hidden neighbor states within budget".into(),
        ))
    }
}
