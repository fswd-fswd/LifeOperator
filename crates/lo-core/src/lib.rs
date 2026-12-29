pub mod charter;
pub mod meter;
pub mod provenance;
mod relation;
pub mod value;

use std::fmt;

use serde::{Deserialize, Serialize};

pub use charter::{Charter, Facet, Quota, Rights, SideEffectClass};
pub use meter::MeterLedger;
pub use provenance::{ProvenanceCone, TemporalTrace, TraceSample};
pub use relation::Relation;
pub use value::{
    discrepancy_magnitude, values_agree, ActPortId, BudId, CallerId, CellId, ConflictClaim,
    FiberId, JunctionId, ObservePortId, OpId, PortId, PromiseId, TutorId, UnitId, Value,
};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum LoError {
    PermissionDenied {
        caller: CallerId,
        required: Rights,
        held: Rights,
    },
    SealedCellAccess {
        caller: CallerId,
        cell: CellId,
    },
    QuotaExceeded {
        resource: String,
        limit: u64,
    },
    NotFound(String),
    TypeError(String),
    SingularConstraint(String),
    PromiseViolation {
        promise: PromiseId,
        residual: String,
    },
    DeviceError(String),
    CalibrationFailed(String),
    TraceExpired(String),
}

impl fmt::Display for LoError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            LoError::PermissionDenied {
                caller,
                required,
                held,
            } => write!(
                f,
                "permission denied for {caller}: required {:?}, held {:?}",
                required, held
            ),
            LoError::SealedCellAccess { caller, cell } => {
                write!(f, "caller {caller} attempted to access sealed {cell}")
            }
            LoError::QuotaExceeded { resource, limit } => {
                write!(f, "quota exceeded for {resource} (limit={limit})")
            }
            LoError::NotFound(msg) => write!(f, "not found: {msg}"),
            LoError::TypeError(msg) => write!(f, "type error: {msg}"),
            LoError::SingularConstraint(msg) => write!(f, "singular constraint: {msg}"),
            LoError::PromiseViolation { promise, residual } => {
                write!(f, "promise {promise} violated (residual={residual})")
            }
            LoError::DeviceError(msg) => write!(f, "boundary device error: {msg}"),
            LoError::CalibrationFailed(msg) => write!(f, "semantic calibration failed: {msg}"),
            LoError::TraceExpired(msg) => write!(f, "causal trace expired before arrival: {msg}"),
        }
    }
}

impl std::error::Error for LoError {}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;

    #[test]
    fn record_pointer_and_facet_attenuation() {
        let mut issued = BTreeMap::new();
        issued.insert("office".to_string(), Value::Text("Boston".to_string()));
        issued.insert("secret_key".to_string(), Value::Text("XYZ-999".to_string()));

        let mut root = BTreeMap::new();
        root.insert("issued_by".to_string(), Value::Record(issued));
        root.insert("imprint".to_string(), Value::Text("03/04/2027".to_string()));
        let rec = Value::Record(root);

        assert_eq!(
            rec.get_pointer("/issued_by/office"),
            Some(&Value::Text("Boston".to_string()))
        );

        let mut facet = Facet::unrestricted();
        facet.allowed_record_prefixes = Some(vec![
            "/issued_by/office".to_string(),
            "/imprint".to_string(),
        ]);
        let filtered = facet.attenuate_value(&rec);
        assert_eq!(
            filtered.get_pointer("/issued_by/office"),
            Some(&Value::Text("Boston".to_string()))
        );
        assert_eq!(filtered.get_pointer("/issued_by/secret_key"), None);
    }

    #[test]
    fn non_averaging_conflict_vs_rigid_override() {
        let (merged_conflict, tension) = Value::merge_claim(
            (&Value::ExactInt(112), Some(OpId(1)), 1.0),
            (Value::ExactInt(116), Some(OpId(2)), 1.0),
            1e-9,
        );
        assert!(merged_conflict.is_conflict());
        assert!((tension - 4.0).abs() < 1e-9);

        let (bone_preserved, bone_tension) = Value::merge_claim(
            (
                &Value::ExactInt(9_000_000_000_112),
                Some(OpId(1)),
                f64::INFINITY,
            ),
            (Value::ExactInt(9_000_000_000_116), Some(OpId(2)), 0.5),
            1e-9,
        );
        assert_eq!(bone_preserved, Value::ExactInt(9_000_000_000_112));
        assert!(bone_tension > 0.0);
    }

    #[test]
    fn temporal_trace_lag_and_decay() {
        let mut tr = TemporalTrace::new(4);
        tr.push(
            0.0,
            Value::ExactInt(100),
            ProvenanceCone::from_cell(CellId(0), 1),
        );
        tr.push(
            12.0,
            Value::ExactInt(104),
            ProvenanceCone::from_cell(CellId(0), 2),
        );
        tr.push(
            24.0,
            Value::ExactInt(108),
            ProvenanceCone::from_cell(CellId(0), 3),
        );

        assert_eq!(tr.lag(0).unwrap().value, Value::ExactInt(108));
        assert_eq!(tr.lag(1).unwrap().value, Value::ExactInt(104));
        assert_eq!(tr.lag(2).unwrap().value, Value::ExactInt(100));

        let env_now = tr.decayed_envelopes_at(24.0);
        let env_later = tr.decayed_envelopes_at(72.0);
        assert!(env_later[0] < env_now[0]);
        assert!(env_later[2] > env_later[0]);
    }

    #[test]
    fn temporal_trace_physical_retention_window_eviction() {
        let mut tr = TemporalTrace::with_retention_window(8, 20.0);
        tr.push(
            0.0,
            Value::Text("EARLY_STIMULUS".into()),
            ProvenanceCone::from_cell(CellId(0), 1),
        );
        tr.push(
            15.0,
            Value::Text("MID_STIMULUS".into()),
            ProvenanceCone::from_cell(CellId(0), 2),
        );
        assert_eq!(tr.len(), 2);

        // At t = 25.0 ms, the t = 0.0 ms sample is 25.0 > 20.0 ms old and is physically evicted.
        tr.prune_expired_at(25.0);
        assert_eq!(tr.len(), 1);
        assert_eq!(
            tr.current().unwrap().value,
            Value::Text("MID_STIMULUS".into())
        );
    }
}
