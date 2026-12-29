use std::collections::BTreeMap;
use std::fmt;

use serde::{Deserialize, Serialize};

macro_rules! define_id {
    ($name:ident, $inner:ty, $prefix:literal) => {
        #[derive(
            Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, Default,
        )]
        pub struct $name(pub $inner);

        impl fmt::Debug for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                write!(f, "{}({})", $prefix, self.0)
            }
        }

        impl fmt::Display for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                write!(f, "{}:{}", $prefix, self.0)
            }
        }
    };
}

define_id!(CellId, u32, "cell");
define_id!(OpId, u32, "op");
define_id!(PromiseId, u32, "promise");
define_id!(CallerId, u32, "caller");
define_id!(FiberId, u64, "fiber");
define_id!(PortId, u32, "port");
define_id!(TutorId, u32, "tutor");
define_id!(UnitId, u32, "unit");
define_id!(ObservePortId, u32, "obs_port");
define_id!(ActPortId, u32, "act_port");
define_id!(JunctionId, u32, "junction");
define_id!(BudId, u32, "bud");

/// A single competing claim when multiple pathways assert incompatible values into a cell.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ConflictClaim {
    pub value: Box<Value>,
    pub source_op: Option<OpId>,
    pub stiffness: f64,
}

/// The mergeable value lattice stored inside persistent `Space` cells.
///
/// Exact 64-bit integers and structured records are preserved bit-for-bit without silent
/// floating-point coercion; contradictions surface explicitly as `Value::Conflict` rather
/// than averaging incompatible discrete values.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
pub enum Value {
    #[default]
    Unbound,
    Bool(bool),
    ExactInt(i64),
    Float(f64),
    Vector(Vec<f64>),
    Text(String),
    /// A bounded, possibly partial and many-valued relation on exact integers.
    Relation(crate::Relation),
    /// Shared, fiber-local store. Integer labels are meaningful only inside it.
    Field {
        fiber: FiberId,
        site: CellId,
    },
    /// An opaque address in a single fiber. Guest literals cannot mint addresses.
    Relay {
        fiber: FiberId,
        id: u64,
    },
    Record(BTreeMap<String, Value>),
    Conflict {
        claims: Vec<ConflictClaim>,
    },
}

impl fmt::Display for Value {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Value::Unbound => write!(f, "Unbound"),
            Value::Bool(b) => write!(f, "{b}"),
            Value::ExactInt(n) => write!(f, "{n}"),
            Value::Float(x) => write!(f, "{x}"),
            Value::Vector(xs) => write!(f, "{xs:?}"),
            Value::Text(s) => write!(f, "\"{s}\""),
            Value::Relation(r) => write!(f, "{r}"),
            Value::Field { fiber, site } => write!(f, "field({fiber}/{site})"),
            Value::Relay { fiber, id } => write!(f, "relay({fiber}/{id})"),
            Value::Record(m) => write!(f, "{m:?}"),
            Value::Conflict { claims } => write!(f, "Conflict({} claims)", claims.len()),
        }
    }
}

impl Value {
    pub fn is_unbound(&self) -> bool {
        matches!(self, Value::Unbound)
    }

    pub fn is_conflict(&self) -> bool {
        matches!(self, Value::Conflict { .. })
    }

    pub fn as_exact_int(&self) -> Option<i64> {
        match self {
            Value::ExactInt(v) => Some(*v),
            _ => None,
        }
    }

    pub fn as_bool(&self) -> Option<bool> {
        match self {
            Value::Bool(b) => Some(*b),
            _ => None,
        }
    }

    pub fn as_str(&self) -> Option<&str> {
        match self {
            Value::Text(s) => Some(s.as_str()),
            _ => None,
        }
    }

    pub fn as_record(&self) -> Option<&BTreeMap<String, Value>> {
        match self {
            Value::Record(m) => Some(m),
            _ => None,
        }
    }

    /// Explicit numerical projection for differentiable / continuous operators.
    /// Does not mutate the underlying exact representation.
    pub fn to_numeric_scalar(&self) -> Option<f64> {
        match self {
            Value::ExactInt(v) => Some(*v as f64),
            Value::Float(v) => Some(*v),
            Value::Bool(b) => Some(if *b { 1.0 } else { 0.0 }),
            _ => None,
        }
    }

    pub fn to_numeric_vec(&self) -> Option<Vec<f64>> {
        match self {
            Value::Vector(v) => Some(v.clone()),
            other => other.to_numeric_scalar().map(|s| vec![s]),
        }
    }

    /// RFC-6901 JSON-Pointer lookup over structured `Record` values (e.g. `"/issued_by/office"`).
    pub fn get_pointer(&self, pointer: &str) -> Option<&Value> {
        if pointer.is_empty() || pointer == "/" {
            return Some(self);
        }
        let path = pointer.strip_prefix('/').unwrap_or(pointer);
        let mut cur = self;
        for raw_seg in path.split('/') {
            let seg = raw_seg.replace("~1", "/").replace("~0", "~");
            match cur {
                Value::Record(map) => {
                    cur = map.get(&seg)?;
                }
                _ => return None,
            }
        }
        Some(cur)
    }

    /// Collect all scalar leaf paths in RFC-6901 format for authorized `observe *` discovery.
    pub fn flatten_scalar_paths(&self) -> Vec<(String, Value)> {
        let mut out = Vec::new();
        self.collect_paths("", &mut out);
        out
    }

    fn collect_paths(&self, prefix: &str, out: &mut Vec<(String, Value)>) {
        match self {
            Value::Record(map) => {
                for (k, v) in map {
                    let escaped = k.replace('~', "~0").replace('/', "~1");
                    let next = format!("{prefix}/{escaped}");
                    v.collect_paths(&next, out);
                }
            }
            Value::Unbound | Value::Conflict { .. } => {}
            scalar => {
                let p = if prefix.is_empty() {
                    "/".to_string()
                } else {
                    prefix.to_string()
                };
                out.push((p, scalar.clone()));
            }
        }
    }

    /// Propagator-style lattice merge of two claims on the same cell.
    /// Identical or `Unbound` claims join cleanly; distinct claims surface an explicit `Conflict`
    /// unless one carries infinite rigidity (`f64::INFINITY`) and the other is strictly softer.
    pub fn merge_claim(
        existing: (&Value, Option<OpId>, f64),
        incoming: (Value, Option<OpId>, f64),
        float_tol: f64,
    ) -> (Value, f64) {
        let (ex_val, ex_op, ex_k) = existing;
        let (in_val, in_op, in_k) = incoming;

        if ex_val.is_unbound() {
            return (in_val, 0.0);
        }
        if in_val.is_unbound() {
            return (ex_val.clone(), 0.0);
        }
        if values_agree(ex_val, &in_val, float_tol) {
            return (in_val, 0.0);
        }

        // Rigid invariant overrides soft exploratory hypothesis while recording non-zero tension.
        if ex_k.is_infinite() && !in_k.is_infinite() {
            let tension = discrepancy_magnitude(ex_val, &in_val);
            return (ex_val.clone(), tension);
        }
        if in_k.is_infinite() && !ex_k.is_infinite() {
            let tension = discrepancy_magnitude(ex_val, &in_val);
            return (in_val, tension);
        }

        // Genuine contradiction: never average discrete values.
        let tension = discrepancy_magnitude(ex_val, &in_val);
        let mut claims = match ex_val {
            Value::Conflict { claims } => claims.clone(),
            other => vec![ConflictClaim {
                value: Box::new(other.clone()),
                source_op: ex_op,
                stiffness: ex_k,
            }],
        };
        claims.push(ConflictClaim {
            value: Box::new(in_val),
            source_op: in_op,
            stiffness: in_k,
        });
        (Value::Conflict { claims }, tension)
    }
}

pub fn values_agree(a: &Value, b: &Value, float_tol: f64) -> bool {
    match (a, b) {
        (Value::Float(x), Value::Float(y)) => (x - y).abs() <= float_tol,
        (Value::Vector(xs), Value::Vector(ys)) => {
            xs.len() == ys.len()
                && xs
                    .iter()
                    .zip(ys.iter())
                    .all(|(x, y)| (x - y).abs() <= float_tol)
        }
        _ => a == b,
    }
}

pub fn discrepancy_magnitude(a: &Value, b: &Value) -> f64 {
    match (a.to_numeric_vec(), b.to_numeric_vec()) {
        (Some(xs), Some(ys)) if xs.len() == ys.len() => {
            let sq: f64 = xs.iter().zip(ys.iter()).map(|(x, y)| (x - y).powi(2)).sum();
            sq.sqrt().max(1e-6)
        }
        _ => {
            if a == b {
                0.0
            } else {
                1.0
            }
        }
    }
}
