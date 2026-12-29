use lo_core::{LoError, Relation, Value};
use serde::{Deserialize, Serialize};

/// General finite relation operations. No event labels or merge policy live here.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum RelationOp {
    Link,
    Union,
    Without,
    Then,
    Inverse,
    Choices,
    Lookup,
}

impl RelationOp {
    pub fn name(self) -> &'static str {
        match self {
            Self::Link => "link",
            Self::Union => "union",
            Self::Without => "without",
            Self::Then => "then",
            Self::Inverse => "inverse",
            Self::Choices => "choices",
            Self::Lookup => "lookup",
        }
    }

    pub fn from_name(name: &str) -> Option<Self> {
        [
            Self::Link,
            Self::Union,
            Self::Without,
            Self::Then,
            Self::Inverse,
            Self::Choices,
            Self::Lookup,
        ]
        .into_iter()
        .find(|op| op.name() == name)
    }

    pub fn arity(self) -> usize {
        if self == Self::Inverse {
            1
        } else {
            2
        }
    }

    pub(crate) fn eval(self, args: &[&Value]) -> Result<(Value, u64), LoError> {
        if args.len() != self.arity() {
            return Err(LoError::TypeError(format!(
                "wrong arity for {}",
                self.name()
            )));
        }
        let int = |i: usize| {
            args[i].as_exact_int().ok_or_else(|| {
                LoError::TypeError(format!("{} expects an exact integer", self.name()))
            })
        };
        let relation = |i: usize| match args[i] {
            Value::Relation(r) => Ok(r),
            _ => Err(LoError::TypeError(format!(
                "{} expects a relation",
                self.name()
            ))),
        };
        match self {
            Self::Link => Ok((Value::Relation(Relation::pair(int(0)?, int(1)?)), 0)),
            Self::Union | Self::Without => {
                let (left, right) = (relation(0)?, relation(1)?);
                let visits = (left.len() + right.len()) as u64;
                let result = if self == Self::Union {
                    left.union(right)?
                } else {
                    left.without(right)
                };
                Ok((Value::Relation(result), visits))
            }
            Self::Then => {
                let (out, visits) = relation(0)?.then(relation(1)?)?;
                Ok((Value::Relation(out), visits))
            }
            Self::Inverse => {
                let r = relation(0)?;
                Ok((Value::Relation(r.inverse()), r.len() as u64))
            }
            Self::Choices => {
                let n = relation(0)?.outputs(int(1)?).count();
                Ok((Value::ExactInt(n as i64), n as u64))
            }
            Self::Lookup => {
                let key = int(1)?;
                let mut outputs = relation(0)?.outputs(key);
                match (outputs.next(), outputs.next()) {
                    (None, _) => Err(LoError::NotFound(format!("no output for {key}"))),
                    (Some(out), None) => Ok((Value::ExactInt(out), 1)),
                    _ => Err(LoError::TypeError(format!("ambiguous output for {key}"))),
                }
            }
        }
    }
}
