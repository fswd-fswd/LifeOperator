use lo_core::{LoError, OpId, ProvenanceCone, Value};
use serde::{Deserialize, Serialize};

use crate::graph::{CoordRef, IrEnv, OpGraph};

/// Explicit precondition guard inspired by Tracing JITs (LuaJIT / RPython).
///
/// Crystallized fast operators never guess outside their verified domain: any guard miss
/// takes a clean `SideExit` so the kernel can either enter a linked side-branch or trap
/// irreversible effectors into `Hesitate -> Consent`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum Guard {
    RecordFieldEquals {
        coord: CoordRef,
        pointer: String,
        expected: Value,
    },
    RecordHasPointers {
        coord: CoordRef,
        pointers: Vec<String>,
    },
    ScalarInRange {
        coord: CoordRef,
        min: f64,
        max: f64,
    },
}

impl Guard {
    pub fn check(&self, env: &dyn IrEnv) -> Result<(), Value> {
        match self {
            Guard::RecordFieldEquals {
                coord,
                pointer,
                expected,
            } => {
                let (val, _) = env.read_coord(*coord);
                let actual = val.get_pointer(pointer).cloned().unwrap_or(Value::Unbound);
                if lo_core::values_agree(&actual, expected, 1e-9) {
                    Ok(())
                } else {
                    Err(actual)
                }
            }
            Guard::RecordHasPointers { coord, pointers } => {
                let (val, _) = env.read_coord(*coord);
                for p in pointers {
                    if val.get_pointer(p).is_none() {
                        return Err(val);
                    }
                }
                Ok(())
            }
            Guard::ScalarInRange { coord, min, max } => {
                let (val, _) = env.read_coord(*coord);
                if let Some(x) = val.to_numeric_scalar() {
                    if x >= *min && x <= *max {
                        return Ok(());
                    }
                }
                Err(val)
            }
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SideExitReport {
    pub fragment_name: String,
    pub failed_guard_index: usize,
    pub observed_value: Value,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum GuardedEvalResult {
    Hit {
        outputs: Vec<Value>,
        provenance: ProvenanceCone,
        ops_executed: u64,
        matched_fragment: String,
    },
    SideExit(SideExitReport),
}

/// A self-contained crystallized operator tree supporting LuaJIT-style side-trace linking:
/// when a new context triggers a `SideExit` and is later resolved in `ShadowSpace`, the new
/// fragment attaches to `side_branches` without disturbing or recompiling existing fragments.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct CrystallizedTree {
    pub root_name: String,
    pub guards: Vec<Guard>,
    pub body: OpGraph,
    pub side_branches: Vec<CrystallizedTree>,
}

impl CrystallizedTree {
    pub fn new(root_name: impl Into<String>, guards: Vec<Guard>, body: OpGraph) -> Self {
        Self {
            root_name: root_name.into(),
            guards,
            body,
            side_branches: Vec::new(),
        }
    }

    pub fn link_side_branch(&mut self, branch: CrystallizedTree) {
        self.side_branches.push(branch);
    }

    pub fn fragment_count(&self) -> usize {
        1 + self
            .side_branches
            .iter()
            .map(|b| b.fragment_count())
            .sum::<usize>()
    }

    pub fn eval_guarded(
        &self,
        env: &dyn IrEnv,
        tag_op: Option<OpId>,
    ) -> Result<GuardedEvalResult, LoError> {
        let mut guard_ops = 0u64;
        let mut first_fail: Option<(usize, Value)> = None;

        for (idx, g) in self.guards.iter().enumerate() {
            guard_ops += 1;
            if let Err(actual) = g.check(env) {
                first_fail = Some((idx, actual));
                break;
            }
        }

        if first_fail.is_none() {
            let (outputs, provenance, body_ops) = self.body.eval(env, tag_op)?;
            return Ok(GuardedEvalResult::Hit {
                outputs,
                provenance,
                ops_executed: guard_ops + body_ops,
                matched_fragment: self.root_name.clone(),
            });
        }

        for branch in &self.side_branches {
            match branch.eval_guarded(env, tag_op)? {
                GuardedEvalResult::Hit {
                    outputs,
                    provenance,
                    ops_executed,
                    matched_fragment,
                } => {
                    return Ok(GuardedEvalResult::Hit {
                        outputs,
                        provenance,
                        ops_executed: guard_ops + ops_executed,
                        matched_fragment,
                    });
                }
                GuardedEvalResult::SideExit(_) => continue,
            }
        }

        let (failed_guard_index, observed_value) = first_fail.unwrap();
        Ok(GuardedEvalResult::SideExit(SideExitReport {
            fragment_name: self.root_name.clone(),
            failed_guard_index,
            observed_value,
        }))
    }
}
