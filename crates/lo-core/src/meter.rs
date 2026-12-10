use serde::{Deserialize, Serialize};

/// Explicit resource & energy accounting ledger implementing the full-system cost decomposition:
/// `E_total = F_construct + n * e_steady + J_adapt + P_hold * tau`
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct MeterLedger {
    /// One-time structural construction / crystallization operations (`F_s`).
    pub construction_ops: u64,
    /// Cumulative steady-state fast-path operator graph evaluations (`n * e_s`).
    pub steady_eval_ops: u64,
    /// Online adaptation, nullspace projection, and guard-checking operations (`J_s`).
    pub adaptation_ops: u64,
    /// Number of counterfactual shadow trials executed inside `ShadowSpace`.
    pub shadow_probes: u64,
    /// Total base physical `ActPort` actuations executed across mounted `Unit`s (including
    /// active probes triggered inside inherited `ObservePort` evaluations).
    pub physical_actuations: u64,
    /// Concurrent active-`observe()` requests coalesced onto an in-window probe echo without
    /// firing redundant physical probe actuations.
    #[serde(default)]
    pub coalesced_active_observes: u64,
    /// Live action transactions aborted and rolled back by the kernel `Promise` gate.
    pub live_promise_faults: u64,
    /// Invocations of heavy Tier-2 `Tutor` / deliberative explorers.
    pub tutor_calls: u64,
    /// Total completed steady-state requests (`n`).
    pub completed_requests: u64,
    /// Communication volume settled as `bytes * local_hops`.
    pub bytes_hops: u64,
}

impl MeterLedger {
    pub fn avg_steady_ops_per_request(&self) -> f64 {
        if self.completed_requests == 0 {
            0.0
        } else {
            self.steady_eval_ops as f64 / self.completed_requests as f64
        }
    }

    /// Total cost units weighting heavy tutor calls (`tutor_weight`, e.g. 5000 op-equivalents)
    /// and shadow probes (`probe_weight`, e.g. 25 op-equivalents) alongside native graph ops.
    pub fn weighted_total_cost(&self, tutor_weight: u64, probe_weight: u64) -> u64 {
        self.construction_ops
            + self.steady_eval_ops
            + self.adaptation_ops
            + self.tutor_calls * tutor_weight
            + self.shadow_probes * probe_weight
    }

    /// Computes exact break-even request count `n* = (F_s + J_s) / (e_baseline - e_steady)`
    /// above which crystallizing a native `Operator` strictly beats non-crystallizing dispatch.
    pub fn break_even_requests(
        &self,
        baseline_ops_per_request: f64,
        tutor_weight: u64,
        probe_weight: u64,
    ) -> Option<f64> {
        let e_s = self.avg_steady_ops_per_request();
        let savings = baseline_ops_per_request - e_s;
        if savings <= 1e-9 {
            return None;
        }
        let upfront = (self.construction_ops
            + self.adaptation_ops
            + self.tutor_calls * tutor_weight
            + self.shadow_probes * probe_weight) as f64;
        Some(upfront / savings)
    }
}
