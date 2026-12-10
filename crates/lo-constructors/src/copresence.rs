//! Branch `A1` — Co-Presence Calibration ($z = \sigma x$) & Executable Calibration Companion.
//!
//! ### Mathematical Non-Identifiability Theorem
//! Let latent world state $x_t \in \{-1, +1\}$ be i.i.d. Rademacher ($\Pr(x_t = \pm 1) = 1/2$)
//! and hidden partner/channel polarity $\sigma \in \{-1, +1\}$ be private. An uncalibrated local
//! wire observes only $z_t = \sigma x_t$. Because the marginal distribution of $z_{1:T}$ is
//! $\mathrm{Unif}\{-1, +1\}^T$ under both $\sigma = +1$ and $\sigma = -1$, the mutual information
//! is identically zero for every horizon $T \ge 1$:
//! $$I(\sigma; z_{1:T}) = 0 \text{ bits}.$$
//! No passive learner observing $z_{1:T}$ alone can exceed $50\%$ sign-alignment accuracy.
//!
//! ### Developmental Resolution & Enum Zero-Growth Implementation
//! Brief temporal co-presence ($k \ge 1$ shared events within retention window $W$) with an
//! anchored reference signal $x_t$ collapses the $\mathbb{Z}_2$ gauge symmetry via local parity
//! $s_t = z_t \cdot x_t = \sigma x_t^2 = \sigma$.
//!
//! Following the **Enum Zero-Growth Criterion**, [`CoPresenceConstructor`] synthesizes both:
//! 1. **The Fast Calibrated Organ** (`ObservePort` + guarded `ActPort` computing $\hat{\sigma} z_t$), and
//! 2. **Its Executable Calibration Companion** (`invalidate_calibration` + `recalibrate_polarity`),
//!
//! compiling 100% into existing general [`ReactiveObserveIr::GraphEval`] and
//! [`ClosedLoopActionIr::RuleProgram`] instructions (**zero** new IR enum variants), so the grown
//! organ freezes cleanly to human-readable `.lo` source (`export_unit_as_lo`) and continues
//! running—and re-calibrating on host drift—after the developmental scaffold is removed.

use lo_core::{ActPortId, CellId, LoError, Value};
use lo_ir::{
    BindingPolicy, ClosedLoopActionIr, CoordRef, EffectContract, IrOp, OpGraph, ReactiveObserveIr,
    RuleStmt, SemanticAnchor,
};
use lo_kernel::{ConstructCap, JunctionView};

use crate::contract::{LocalConstructorUnit, SynthesisBudget, SynthesisReport};

#[derive(Clone, Debug)]
pub struct CoPresenceConstructor {
    pub raw_cell_name: String,
    pub reference_cell_name: String,
    pub sample_probe_act_name: Option<String>,
    pub downstream_intent: String,
    pub public_intent: String,
    pub witness_cell_name: String,
    pub published_act_name: String,
    pub min_shared_events: usize,
    pub max_coincidence_skew_ms: f64,
    pub require_frustration: bool,
}

impl CoPresenceConstructor {
    pub fn new(
        raw_cell_name: impl Into<String>,
        reference_cell_name: impl Into<String>,
        downstream_intent: impl Into<String>,
        public_intent: impl Into<String>,
        witness_cell_name: impl Into<String>,
    ) -> Self {
        Self {
            raw_cell_name: raw_cell_name.into(),
            reference_cell_name: reference_cell_name.into(),
            sample_probe_act_name: None,
            downstream_intent: downstream_intent.into(),
            public_intent: public_intent.into(),
            witness_cell_name: witness_cell_name.into(),
            published_act_name: "act_aligned".into(),
            min_shared_events: 1,
            max_coincidence_skew_ms: 10.0,
            require_frustration: false,
        }
    }

    pub fn with_sample_probe_act(mut self, act_name: impl Into<String>) -> Self {
        self.sample_probe_act_name = Some(act_name.into());
        self
    }

    pub fn with_published_act_name(mut self, name: impl Into<String>) -> Self {
        self.published_act_name = name.into();
        self
    }

    pub fn with_min_shared_events(mut self, k: usize) -> Self {
        self.min_shared_events = k.max(1);
        self
    }

    pub fn with_max_coincidence_skew_ms(mut self, skew_ms: f64) -> Self {
        self.max_coincidence_skew_ms = skew_ms.max(0.0);
        self
    }

    pub fn with_require_frustration(mut self, req: bool) -> Self {
        self.require_frustration = req;
        self
    }

    fn find_visible_cell_by_name(view: &JunctionView, target: &str) -> Option<CellId> {
        view.cell_names
            .iter()
            .find(|(_, name)| name.as_str() == target || name.ends_with(&format!("::{target}")))
            .map(|(&cid, _)| cid)
    }

    fn find_callable_act_by_name(view: &JunctionView, target: &str) -> Option<ActPortId> {
        view.available_act_ports
            .iter()
            .find(|ap| ap.name == target)
            .map(|ap| ap.id)
    }

    fn extract_bipolar_sign(v: &Value) -> Option<i64> {
        match v {
            Value::ExactInt(n) if *n == 1 || *n == -1 => Some(*n),
            Value::Float(x) if (*x - 1.0).abs() < 1e-6 => Some(1),
            Value::Float(x) if (*x + 1.0).abs() < 1e-6 => Some(-1),
            _ => None,
        }
    }

    /// Collects temporally co-present `(z_t, x_t)` bipolar sample pairs within `view.visible_traces`
    /// whose timestamps fall within `max_coincidence_skew_ms` (and inside `view.trace_window_ms`).
    fn collect_copresent_parity_votes(
        &self,
        view: &JunctionView,
        raw_cid: CellId,
        ref_cid: CellId,
    ) -> Vec<i64> {
        let Some(z_samples) = view.visible_traces.get(&raw_cid) else {
            return Vec::new();
        };
        let Some(x_samples) = view.visible_traces.get(&ref_cid) else {
            return Vec::new();
        };

        let mut votes = Vec::new();
        for zs in z_samples {
            let Some(z_sign) = Self::extract_bipolar_sign(&zs.value) else {
                continue;
            };
            // Match closest co-present reference sample within physical coincidence skew
            let best_x = x_samples
                .iter()
                .filter_map(|xs| {
                    let x_sign = Self::extract_bipolar_sign(&xs.value)?;
                    let skew = (zs.timestamp_ms - xs.timestamp_ms).abs();
                    if skew <= self.max_coincidence_skew_ms + 1e-9 {
                        Some((skew, x_sign))
                    } else {
                        None
                    }
                })
                .min_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal));

            if let Some((_, x_sign)) = best_x {
                votes.push(z_sign * x_sign);
            }
        }
        votes
    }
}

impl LocalConstructorUnit for CoPresenceConstructor {
    fn name(&self) -> &str {
        "CoPresenceConstructor"
    }

    fn attempt_local_growth(
        &self,
        view: &JunctionView,
        cap: &mut ConstructCap<'_>,
        budget: &mut SynthesisBudget,
    ) -> Result<SynthesisReport, LoError> {
        let mut report = SynthesisReport {
            constructor_name: self.name().to_string(),
            parsimony_level: Some(1),
            developmental_stage: Some("A1_copresence_calibration".into()),
            ..Default::default()
        };

        if self.require_frustration && view.frustration_count == 0 {
            report.developmental_stage = Some("quiet".into());
            report
                .notes
                .push("frustration_count == 0; trouble-driven constructor remained silent".into());
            return Ok(report);
        }

        let probes_before = budget.probes_used;
        let exp_before = budget.exploratory_trials;
        let inh_before = budget.inherited_sensor_actuations;

        let raw_cid =
            Self::find_visible_cell_by_name(view, &self.raw_cell_name).ok_or_else(|| {
                LoError::CalibrationFailed(format!(
                    "raw uncalibrated cell `{}` is not visible at junction `{}`",
                    self.raw_cell_name, view.junction_name
                ))
            })?;
        let ref_cid =
            Self::find_visible_cell_by_name(view, &self.reference_cell_name).ok_or_else(|| {
                LoError::CalibrationFailed(format!(
                    "co-present reference cell `{}` is absent or lesioned at junction `{}`",
                    self.reference_cell_name, view.junction_name
                ))
            })?;
        let witness_cid = Self::find_visible_cell_by_name(view, &self.witness_cell_name)
            .ok_or_else(|| {
                LoError::CalibrationFailed(format!(
                    "witness cell `{}` is not visible at junction `{}`",
                    self.witness_cell_name, view.junction_name
                ))
            })?;

        let mut cur_view = view.clone();
        let mut votes = self.collect_copresent_parity_votes(&cur_view, raw_cid, ref_cid);

        // If fewer than `min_shared_events` co-present samples are currently retained in window W
        // and a probe-safe sampling trigger is available, issue bounded probes inside a shadow or
        // live encounter window to gather co-present observations.
        if votes.len() < self.min_shared_events {
            if let Some(probe_name) = &self.sample_probe_act_name {
                if let Some(probe_aid) = Self::find_callable_act_by_name(&cur_view, probe_name) {
                    let needed = self.min_shared_events.saturating_sub(votes.len());
                    for step in 0..needed {
                        let sign_arg = if step % 2 == 0 { 1 } else { -1 };
                        let _ = budget.issue_probe_counted(
                            cap,
                            probe_aid,
                            Value::ExactInt(sign_arg),
                        )?;
                        cur_view = cap.refresh_view()?;
                        let latest =
                            self.collect_copresent_parity_votes(&cur_view, raw_cid, ref_cid);
                        if let Some(&last_v) = latest.last() {
                            votes.push(last_v);
                        }
                    }
                }
            }
        }

        if votes.len() < self.min_shared_events {
            return Err(LoError::CalibrationFailed(format!(
                "co-presence non-identifiable: observed {} shared (z, x) events within window W={:.1}ms (need >= {})",
                votes.len(),
                cur_view.trace_window_ms,
                self.min_shared_events
            )));
        }

        let vote_sum: i64 = votes.iter().sum();
        if vote_sum == 0 {
            return Err(LoError::CalibrationFailed(
                "ambiguous 50/50 parity tie across co-present samples; refusing to guess sign"
                    .into(),
            ));
        }
        let calibrated_sigma: i64 = if vote_sum > 0 { 1 } else { -1 };

        // Allocate local state cells `sigma_hat` and `calibrated_x`
        budget.consume_state_cell()?;
        let sigma_cell =
            cap.alloc_local_state("sigma_hat", Value::ExactInt(calibrated_sigma), true)?;
        budget.consume_state_cell()?;
        let cal_x_cell = cap.alloc_local_state("calibrated_x", Value::ExactInt(0), true)?;
        report.allocated_cells.extend([sigma_cell, cal_x_cell]);

        // Helper graph: `sigma_hat * raw_z`
        let g_sigma_mul_z = {
            let mut g = OpGraph::new("calibrated_x_expr");
            let s = g.push(IrOp::Input(CoordRef::current(sigma_cell)));
            let z = g.push(IrOp::Input(CoordRef::current(raw_cid)));
            let prod = g.push(IrOp::Mul(s, z));
            g.set_outputs(vec![prod]);
            g
        };

        // 1. Publish calibrated ObservePort using pure `ReactiveObserveIr::GraphEval` (0 new IR variants!)
        let anchor = SemanticAnchor::Anchored {
            public_concept: self.public_intent.clone(),
            true_witness_outcome: Value::ExactInt(1),
            false_witness_outcome: Value::ExactInt(-1),
        };
        let obs_id = cap.publish_observe_port(
            self.name(),
            "calibrated_x_obs",
            anchor.clone(),
            ReactiveObserveIr::GraphEval {
                graph: g_sigma_mul_z.clone(),
            },
        )?;
        report.published_observe_ports.push(obs_id);
        report.causal_anchor = Some(anchor);

        // 2. Publish Executable Calibration Companion ActPorts using pure `ClosedLoopActionIr::RuleProgram`:
        //    (a) `invalidate_calibration`: sets `sigma_hat = 0` so `act_aligned` brakes safely (`HesitateIf`)
        let inv_ir = ClosedLoopActionIr::RuleProgram {
            stmts: vec![RuleStmt::SetCell {
                target: sigma_cell,
                expr: OpGraph::const_val(Value::ExactInt(0)),
            }],
        };
        let inv_aid = cap.publish_act_port(self.name(), "invalidate_calibration", None, inv_ir)?;

        //    (b) `recalibrate_polarity`: re-asks the parity question `sigma_hat = raw_z * arg`
        //        with zero dependency on the original developmental scaffold unit!
        let g_arg_zero = {
            let mut g = OpGraph::new("arg_eq_zero");
            let a = g.push(IrOp::Arg);
            let z0 = g.push(IrOp::Const(Value::ExactInt(0)));
            let eq = g.push(IrOp::Eq {
                a,
                b: z0,
                tol: 1e-9,
            });
            g.set_outputs(vec![eq]);
            g
        };
        let g_z_mul_arg = {
            let mut g = OpGraph::new("raw_z_mul_arg");
            let z = g.push(IrOp::Input(CoordRef::current(raw_cid)));
            let a = g.push(IrOp::Arg);
            let prod = g.push(IrOp::Mul(z, a));
            g.set_outputs(vec![prod]);
            g
        };
        let recal_ir = ClosedLoopActionIr::RuleProgram {
            stmts: vec![
                RuleStmt::HesitateIf {
                    cond: g_arg_zero,
                    reason: "nonzero_reference_witness_required".into(),
                },
                RuleStmt::SetCell {
                    target: sigma_cell,
                    expr: g_z_mul_arg,
                },
            ],
        };
        let recal_aid =
            cap.publish_act_port(self.name(), "recalibrate_polarity", None, recal_ir)?;

        // 3. Publish Guarded Calibrated Action `act_aligned` using pure `ClosedLoopActionIr::RuleProgram`!
        let g_uncalibrated = OpGraph::cell_eq_val(sigma_cell, Value::ExactInt(0));
        let act_ir = ClosedLoopActionIr::RuleProgram {
            stmts: vec![
                RuleStmt::HesitateIf {
                    cond: g_uncalibrated,
                    reason: "polarity_uncalibrated_companion_required".into(),
                },
                RuleStmt::SetCell {
                    target: cal_x_cell,
                    expr: g_sigma_mul_z.clone(),
                },
                RuleStmt::InvokeBound {
                    binding: BindingPolicy::Follow {
                        required_intent: self.downstream_intent.clone(),
                    },
                    arg_expr: g_sigma_mul_z,
                },
            ],
        };
        let contract = EffectContract {
            public_intent: self.public_intent.clone(),
            witness_cell: witness_cid,
            witness_pointer: None,
            expected_witness: Value::ExactInt(1),
        };
        let aligned_aid = cap.publish_act_port(
            self.name(),
            &self.published_act_name,
            Some(contract),
            act_ir,
        )?;

        report
            .published_act_ports
            .extend([aligned_aid, inv_aid, recal_aid]);
        report.notes.push(format!(
            "calibrated sigma_hat={calibrated_sigma} from {} co-present shared event(s) with executable companion",
            votes.len()
        ));
        report.record_budget_delta(budget, probes_before, exp_before, inh_before);
        Ok(report)
    }
}
