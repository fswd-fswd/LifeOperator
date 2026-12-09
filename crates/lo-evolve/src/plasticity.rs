use serde::{Deserialize, Serialize};

/// Unbiased Q-Prop control-variate local policy-gradient estimator + 4-stage diffusive
/// synaptic consolidation cascade (`C = [1, 8, 64, 512]`, `sum C_k = 585`).
///
/// Fixes the classic action-dependent baseline bug: on deterministic tasks (`r == Q(v, a*)`),
/// the residual stochastic term `(r - Q(v, a*))` vanishes identically while the analytic
/// expectation term `\pi_a (Q_a - \sum_{a'} \pi_{a'} Q_{a'})` outputs the exact true gradient.
pub fn qprop_policy_gradient(
    target_probs: &[f64],
    behavior_prob_chosen: f64,
    chosen_action: usize,
    reward: f64,
    q_estimates: &[f64],
    is_clip_max: f64,
) -> Vec<f64> {
    assert_eq!(target_probs.len(), q_estimates.len());
    let n = target_probs.len();
    let expected_v: f64 = target_probs
        .iter()
        .zip(q_estimates.iter())
        .map(|(p, q)| p * q)
        .sum();

    let is_ratio = (target_probs[chosen_action] / behavior_prob_chosen.max(1e-8)).min(is_clip_max);
    let td_residual = reward - q_estimates[chosen_action];

    let mut grad = vec![0.0; n];
    for a in 0..n {
        let ind = if a == chosen_action { 1.0 } else { 0.0 };
        let variance_reduced_mc = is_ratio * td_residual * (ind - target_probs[a]);
        let analytic_cv = target_probs[a] * (q_estimates[a] - expected_v);
        grad[a] = variance_reduced_mc + analytic_cv;
    }
    grad
}

/// 4-beaker capacity-normalized Benna-Fusi synaptic cascade protecting consolidated skills
/// against transient shock interference while allowing rapid `u[0]` adaptation.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct MultiStageWeight {
    pub stages: [f64; 4],
}

impl Default for MultiStageWeight {
    fn default() -> Self {
        Self { stages: [0.0; 4] }
    }
}

impl MultiStageWeight {
    pub const CAPACITIES: [f64; 4] = [1.0, 8.0, 64.0, 512.0];
    pub const CONDUCTANCES: [f64; 3] = [0.20, 0.20 / 8.0, 0.20 / 64.0];

    pub fn value(&self) -> f64 {
        self.stages[0]
    }

    pub fn total_mass(&self) -> f64 {
        self.stages
            .iter()
            .zip(Self::CAPACITIES.iter())
            .map(|(u, c)| u * c)
            .sum()
    }

    pub fn step(&mut self, impulse: f64, clip_limit: f64) {
        let old = self.stages;
        let f01 = Self::CONDUCTANCES[0] * (old[0] - old[1]);
        let f12 = Self::CONDUCTANCES[1] * (old[1] - old[2]);
        let f23 = Self::CONDUCTANCES[2] * (old[2] - old[3]);

        self.stages[0] =
            (old[0] + (impulse - f01) / Self::CAPACITIES[0]).clamp(-clip_limit, clip_limit);
        self.stages[1] =
            (old[1] + (f01 - f12) / Self::CAPACITIES[1]).clamp(-clip_limit, clip_limit);
        self.stages[2] =
            (old[2] + (f12 - f23) / Self::CAPACITIES[2]).clamp(-clip_limit, clip_limit);
        self.stages[3] = (old[3] + f23 / Self::CAPACITIES[3]).clamp(-clip_limit, clip_limit);
    }
}
