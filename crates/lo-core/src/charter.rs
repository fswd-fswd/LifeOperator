use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

use crate::value::{CallerId, CellId, Value};

/// Fine-grained capability bitmask governing operations on a `Space` or `Fiber`.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Rights(pub u32);

impl Rights {
    pub const NONE: Self = Self(0);
    pub const OBSERVE: Self = Self(1 << 0);
    pub const INJECT: Self = Self(1 << 1);
    pub const WISH: Self = Self(1 << 2);
    pub const COMMIT_PROMISE: Self = Self(1 << 3);
    pub const SPAWN_SHADOW: Self = Self(1 << 4);
    pub const CRYSTALLIZE: Self = Self(1 << 5);
    pub const HANDOFF: Self = Self(1 << 6);
    pub const DERIVE_FORK: Self = Self(1 << 7);
    pub const GRANT_CONSENT: Self = Self(1 << 8);
    pub const CONSTRUCT: Self = Self(1 << 9);
    pub const ALL: Self = Self(0x3FF);

    pub fn contains(self, req: Self) -> bool {
        (self.0 & req.0) == req.0
    }

    pub fn union(self, other: Self) -> Self {
        Self(self.0 | other.0)
    }

    pub fn intersect(self, other: Self) -> Self {
        Self(self.0 & other.0)
    }
}

impl std::ops::BitOr for Rights {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self::Output {
        self.union(rhs)
    }
}

impl std::ops::BitAnd for Rights {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self::Output {
        self.intersect(rhs)
    }
}

impl std::ops::BitOrAssign for Rights {
    fn bitor_assign(&mut self, rhs: Self) {
        self.0 |= rhs.0;
    }
}

/// Side-effect classification for boundary devices and external effectors.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum SideEffectClass {
    /// Pure read/compute with zero external state mutation.
    Pure,
    /// Stateful external tool that supports isolated shadow cloning (`fork_shadow`) for safe counterfactual probing.
    Shadowable,
    /// Real-world irreversible effector: automatically locks into `Hesitate` when tension exceeds threshold or guards miss.
    Irreversible,
}

/// `syndicate-rs`-inspired capability facet attenuating which cells and structured subtrees
/// a caller or exploratory tutor is allowed to inspect.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Facet {
    /// `None` means all non-sealed cells are visible; `Some(set)` restricts visibility to `set`.
    pub allowed_cells: Option<BTreeSet<CellId>>,
    /// Explicitly sealed secret cells (never visible to third-party callers or exploratory tutors).
    pub sealed_cells: BTreeSet<CellId>,
    /// Optional RFC-6901 record prefix whitelist (e.g. `["/issued_by", "/imprint"]`).
    pub allowed_record_prefixes: Option<Vec<String>>,
}

impl Facet {
    pub fn unrestricted() -> Self {
        Self::default()
    }

    pub fn can_observe_cell(&self, cell: CellId) -> bool {
        if self.sealed_cells.contains(&cell) {
            return false;
        }
        match &self.allowed_cells {
            Some(allowed) => allowed.contains(&cell),
            None => true,
        }
    }

    /// Attenuates a `Value` according to `allowed_record_prefixes`, stripping unauthorized fields.
    pub fn attenuate_value(&self, val: &Value) -> Value {
        let Some(prefixes) = &self.allowed_record_prefixes else {
            return val.clone();
        };
        if prefixes.is_empty() {
            return Value::Record(BTreeMap::new());
        }
        Self::filter_record(val, "", prefixes)
    }

    fn filter_record(val: &Value, current_path: &str, prefixes: &[String]) -> Value {
        match val {
            Value::Record(map) => {
                let mut out = BTreeMap::new();
                for (k, v) in map {
                    let escaped = k.replace('~', "~0").replace('/', "~1");
                    let child_path = format!("{current_path}/{escaped}");
                    let allowed_or_ancestor = prefixes.iter().any(|p| {
                        p == "*"
                            || child_path == *p
                            || child_path.starts_with(&format!("{p}/"))
                            || p.starts_with(&format!("{child_path}/"))
                    });
                    if allowed_or_ancestor {
                        out.insert(k.clone(), Self::filter_record(v, &child_path, prefixes));
                    }
                }
                Value::Record(out)
            }
            other => other.clone(),
        }
    }
}

#[derive(Copy, Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Quota {
    pub max_cells: usize,
    pub max_operators: usize,
    pub max_shadow_probes: u64,
    pub max_tutor_calls: u64,
    pub max_junction_state_allocs: usize,
}

impl Default for Quota {
    fn default() -> Self {
        Self {
            max_cells: 4096,
            max_operators: 512,
            max_shadow_probes: 2048,
            max_tutor_calls: 128,
            max_junction_state_allocs: 64,
        }
    }
}

/// Complete capability & governance charter attached to a `Space` or attenuated handle.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Charter {
    pub owner: CallerId,
    pub rights: Rights,
    pub facet: Facet,
    pub quota: Quota,
    pub hesitation_tension_threshold: f64,
}

impl Charter {
    pub fn root(owner: CallerId) -> Self {
        Self {
            owner,
            rights: Rights::ALL,
            facet: Facet::unrestricted(),
            quota: Quota::default(),
            hesitation_tension_threshold: 0.25,
        }
    }

    pub fn attenuate(&self, new_owner: CallerId, mask: Rights, extra_sealed: &[CellId]) -> Self {
        let mut facet = self.facet.clone();
        for c in extra_sealed {
            facet.sealed_cells.insert(*c);
        }
        Self {
            owner: new_owner,
            rights: self.rights.intersect(mask),
            facet,
            quota: self.quota,
            hesitation_tension_threshold: self.hesitation_tension_threshold,
        }
    }
}
