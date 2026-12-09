use std::collections::{BTreeSet, VecDeque};

use serde::{Deserialize, Serialize};

use crate::value::{CellId, OpId, Value};

/// Stallman–Sussman Truth-Maintenance provenance cone tracking which upstream cells and
/// operators causally contributed to a derived value.
///
/// Online local credit assignment and guard extraction traverse ONLY this cone rather than
/// performing global backpropagation across unrelated parts of a `Space`.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProvenanceCone {
    pub origin_cells: BTreeSet<CellId>,
    pub active_operators: BTreeSet<OpId>,
    pub epoch: u64,
}

impl ProvenanceCone {
    pub fn from_cell(cell: CellId, epoch: u64) -> Self {
        let mut origin_cells = BTreeSet::new();
        origin_cells.insert(cell);
        Self {
            origin_cells,
            active_operators: BTreeSet::new(),
            epoch,
        }
    }

    pub fn with_operator(&self, op: OpId) -> Self {
        let mut next = self.clone();
        next.active_operators.insert(op);
        next
    }

    pub fn merge(&mut self, other: &ProvenanceCone) {
        self.origin_cells.extend(other.origin_cells.iter().copied());
        self.active_operators
            .extend(other.active_operators.iter().copied());
        self.epoch = self.epoch.max(other.epoch);
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TraceSample {
    pub timestamp_ms: f64,
    pub value: Value,
    pub provenance: ProvenanceCone,
}

/// Persistent per-cell temporal memory inside a `Fiber`, combining an exact bounded sample
/// ring (`lag(0)`, `lag(1)`, ...) with multi-timescale exponential fading envelopes
/// (`taus_ms = [12.0, 48.0, 200.0]`) so temporal signals survive across steps without a call stack.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TemporalTrace {
    pub max_history: usize,
    pub samples: VecDeque<TraceSample>,
    pub taus_ms: [f64; 3],
    pub envelopes: [f64; 3],
    pub last_timestamp_ms: Option<f64>,
}

impl Default for TemporalTrace {
    fn default() -> Self {
        Self::new(16)
    }
}

impl TemporalTrace {
    pub fn new(max_history: usize) -> Self {
        Self {
            max_history: max_history.max(1),
            samples: VecDeque::with_capacity(max_history.max(1)),
            taus_ms: [12.0, 48.0, 200.0],
            envelopes: [0.0; 3],
            last_timestamp_ms: None,
        }
    }

    pub fn push(&mut self, timestamp_ms: f64, value: Value, provenance: ProvenanceCone) {
        if let Some(prev_t) = self.last_timestamp_ms {
            let dt = (timestamp_ms - prev_t).max(0.0);
            for (env, tau) in self.envelopes.iter_mut().zip(self.taus_ms.iter()) {
                *env *= (-dt / *tau).exp();
            }
        }
        if let Some(scalar) = value.to_numeric_scalar() {
            for env in &mut self.envelopes {
                *env += scalar;
            }
        }
        self.last_timestamp_ms = Some(timestamp_ms);

        if self.samples.len() >= self.max_history {
            self.samples.pop_back();
        }
        self.samples.push_front(TraceSample {
            timestamp_ms,
            value,
            provenance,
        });
    }

    /// `steps_back = 0` returns the current sample; `1` returns the immediately preceding sample.
    pub fn lag(&self, steps_back: usize) -> Option<&TraceSample> {
        self.samples.get(steps_back)
    }

    pub fn current(&self) -> Option<&TraceSample> {
        self.samples.front()
    }

    pub fn decayed_envelopes_at(&self, now_ms: f64) -> [f64; 3] {
        let Some(prev_t) = self.last_timestamp_ms else {
            return [0.0; 3];
        };
        let dt = (now_ms - prev_t).max(0.0);
        let mut out = [0.0; 3];
        for i in 0..3 {
            out[i] = self.envelopes[i] * (-dt / self.taus_ms[i]).exp();
        }
        out
    }
}
