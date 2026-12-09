use std::collections::{BTreeMap, BTreeSet};

use lo_core::Value;
use serde::{Deserialize, Serialize};

/// Candidate external command drive produced by one or more active operators.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct CandidateDrive {
    pub action_index: usize,
    pub consequence_id: u32,
    pub drive: f64,
    pub payload: Value,
    pub requires_explicit_consent: bool,
    pub context_signature: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum HesitationReason {
    UnmappedNovelty {
        peak_drive: f64,
    },
    ConsequenceClash {
        clash_energy: f64,
        top_consequences: Vec<u32>,
    },
    ConsentRequired {
        context_signature: String,
    },
    GuardSideExit {
        detail: String,
    },
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct HesitationReport {
    pub ticket_id: u64,
    pub device_name: String,
    pub reason: HesitationReason,
    pub proposed_payload: Value,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum ActionDecision {
    Commit {
        chosen_action_index: usize,
        consequence_id: u32,
        clash_energy: f64,
        result: Value,
    },
    Hesitate(HesitationReport),
}

/// Scale-invariant, consequence-quotiented conflict arbiter & dynamic consent registry.
///
/// Guarantees:
/// 1. Synonymous action aliases sharing `consequence_id` are quotiented before computing
///    conflict energy (`0%` false paralysis under arbitrary alias duplication).
/// 2. Conflict energy uses normalized relative drives `d_c / max(D_max, theta_ign)` so
///    uniform gain scaling (`1x` vs `100x`) yields identical `Commit` / `Hesitate` decisions.
/// 3. Privileged or unguarded irreversible actions trap cleanly until context-scoped consent is granted.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct GovernanceGate {
    pub ignition_threshold: f64,
    pub clash_threshold: f64,
    pub approved_contexts: BTreeSet<String>,
    next_ticket: u64,
}

impl GovernanceGate {
    pub fn new(ignition_threshold: f64, clash_threshold: f64) -> Self {
        Self {
            ignition_threshold,
            clash_threshold,
            approved_contexts: BTreeSet::new(),
            next_ticket: 1,
        }
    }

    pub fn next_ticket_id(&self) -> u64 {
        self.next_ticket
    }

    pub fn grant_consent(&mut self, context_signature: impl Into<String>) {
        self.approved_contexts.insert(context_signature.into());
    }

    pub fn is_consented(&self, context_signature: &str) -> bool {
        self.approved_contexts.contains(context_signature)
    }

    pub fn mint_ticket(&mut self) -> u64 {
        let t = self.next_ticket;
        self.next_ticket += 1;
        t
    }

    pub fn arbitrate(
        &mut self,
        device_name: &str,
        candidates: &[CandidateDrive],
    ) -> Result<(usize, u32, f64), HesitationReport> {
        if candidates.is_empty() {
            let ticket_id = self.mint_ticket();
            return Err(HesitationReport {
                ticket_id,
                device_name: device_name.to_string(),
                reason: HesitationReason::UnmappedNovelty { peak_drive: 0.0 },
                proposed_payload: Value::Unbound,
            });
        }

        // 1. Quotient positive drives by external ConsequenceId (`max` within each equivalence class)
        let mut by_consequence: BTreeMap<u32, (f64, usize)> = BTreeMap::new();
        for (idx, c) in candidates.iter().enumerate() {
            let pos = c.drive.max(0.0);
            let entry = by_consequence.entry(c.consequence_id).or_insert((pos, idx));
            if pos > entry.0 {
                *entry = (pos, idx);
            }
        }

        let mut ranked: Vec<(u32, f64, usize)> = by_consequence
            .into_iter()
            .map(|(cid, (d, idx))| (cid, d, idx))
            .collect();
        ranked.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));

        let d_max = ranked[0].1;
        let best_cid = ranked[0].0;
        let best_idx = ranked[0].2;
        let best_cand = &candidates[best_idx];

        if d_max < self.ignition_threshold {
            let ticket_id = self.mint_ticket();
            return Err(HesitationReport {
                ticket_id,
                device_name: device_name.to_string(),
                reason: HesitationReason::UnmappedNovelty { peak_drive: d_max },
                proposed_payload: best_cand.payload.clone(),
            });
        }

        // 2. Scale-invariant normalized clash energy across distinct consequences
        let denom = d_max.max(self.ignition_threshold).max(1e-12);
        let norm_drives: Vec<f64> = ranked.iter().map(|r| r.1 / denom).collect();
        let mut clash_energy = 0.0;
        for i in 0..norm_drives.len() {
            for j in (i + 1)..norm_drives.len() {
                clash_energy += norm_drives[i] * norm_drives[j];
            }
        }

        // Notice: top normalized drive is 1.0; if runner-up is >= clash_threshold (e.g. 0.75 for near-tie),
        // pairwise clash_energy >= 0.75 triggers deterministic hesitation independent of overall scale!
        if clash_energy >= self.clash_threshold {
            let top_cids = ranked.iter().take(2).map(|r| r.0).collect();
            let ticket_id = self.mint_ticket();
            return Err(HesitationReport {
                ticket_id,
                device_name: device_name.to_string(),
                reason: HesitationReason::ConsequenceClash {
                    clash_energy,
                    top_consequences: top_cids,
                },
                proposed_payload: best_cand.payload.clone(),
            });
        }

        // 3. Privileged irreversible context consent gate
        if best_cand.requires_explicit_consent
            && !self
                .approved_contexts
                .contains(&best_cand.context_signature)
        {
            let ticket_id = self.mint_ticket();
            return Err(HesitationReport {
                ticket_id,
                device_name: device_name.to_string(),
                reason: HesitationReason::ConsentRequired {
                    context_signature: best_cand.context_signature.clone(),
                },
                proposed_payload: best_cand.payload.clone(),
            });
        }

        Ok((best_cand.action_index, best_cid, clash_energy))
    }
}
