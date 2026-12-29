//! Finite relations are immutable guest data. They carry no authority to repeat
//! effects, read a source cell, or call the unit that produced an observation.
use std::collections::BTreeSet;
use std::fmt;

use serde::{Deserialize, Serialize};

use crate::LoError;

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "BTreeSet<(i64, i64)>")]
pub struct Relation(BTreeSet<(i64, i64)>);

impl Relation {
    /// Per value, including temporary results and deserialized snapshots.
    pub const LIMIT: usize = 1024;

    pub fn pair(from: i64, to: i64) -> Self {
        Self(BTreeSet::from([(from, to)]))
    }

    pub fn pairs(&self) -> impl Iterator<Item = (i64, i64)> + '_ {
        self.0.iter().copied()
    }

    fn limit_error() -> LoError {
        LoError::QuotaExceeded {
            resource: "pairs in a relation".into(),
            limit: Self::LIMIT as u64,
        }
    }

    pub fn len(&self) -> usize {
        self.0.len()
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    pub fn union(&self, other: &Self) -> Result<Self, LoError> {
        Self::try_from(self.0.union(&other.0).copied().collect::<BTreeSet<_>>())
    }

    pub fn without(&self, other: &Self) -> Self {
        Self(self.0.difference(&other.0).copied().collect())
    }

    pub fn inverse(&self) -> Self {
        Self(self.0.iter().map(|&(a, b)| (b, a)).collect())
    }

    pub fn outputs(&self, input: i64) -> impl Iterator<Item = i64> + '_ {
        self.0
            .range((input, i64::MIN)..=(input, i64::MAX))
            .map(|&(_, output)| output)
    }

    /// Count probes and visited matches, including different paths to one pair.
    pub fn then(&self, next: &Self) -> Result<(Self, u64), LoError> {
        let mut pairs = BTreeSet::new();
        let mut visits = self.len() as u64;
        for &(from, via) in &self.0 {
            for to in next.outputs(via) {
                visits += 1;
                pairs.insert((from, to));
                if pairs.len() > Self::LIMIT {
                    return Err(Self::limit_error());
                }
            }
        }
        Ok((Self(pairs), visits))
    }
}

impl TryFrom<BTreeSet<(i64, i64)>> for Relation {
    type Error = LoError;

    fn try_from(pairs: BTreeSet<(i64, i64)>) -> Result<Self, Self::Error> {
        if pairs.len() > Self::LIMIT {
            return Err(Self::limit_error());
        }
        Ok(Self(pairs))
    }
}

impl fmt::Display for Relation {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "links(")?;
        for (i, (from, to)) in self.0.iter().enumerate() {
            if i > 0 {
                write!(f, ", ")?;
            }
            write!(f, "{from}, {to}")?;
        }
        write!(f, ")")
    }
}
