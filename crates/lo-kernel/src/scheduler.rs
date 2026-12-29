use lo_core::{ActPortId, CallerId, CellId, JunctionId, ObservePortId, UnitId, Value};
use serde::{Deserialize, Serialize};

/// A finite-delay signal in flight across cells at a contact junction or unit boundary ($Q_{uv}$).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ScheduledMessage {
    pub seq: u64,
    pub emitted_at_ms: f64,
    pub deliver_at_ms: f64,
    pub from_unit: UnitId,
    pub target_cell: CellId,
    pub payload: Value,
    pub stimulus_cell: Option<CellId>,
    pub notify_junction: Option<JunctionId>,
    /// When present the cell identifies the creation site only. Dispatch uses the pinned id.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub relay: Option<crate::relay::RelayDelivery>,
    /// A coalesced read of the current binding, never a stale result payload.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub field_wake: bool,
}

/// Local causal observation recorded at a `Junction` at the exact instant `arrival_ms` when an
/// echo or external consequence lands (strictly after `TemporalTrace::prune_expired_at`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct JunctionEncounter {
    pub arrival_ms: f64,
    pub arrived_cell: CellId,
    pub arrived_value: Value,
    pub passive_status_snapshot: Vec<(CellId, Value)>,
    pub retained_stimulus: Option<(CellId, Value, f64)>,
    pub preceding_act: Option<(ActPortId, Value)>,
}

/// Downward feedback entry recording how an upper-layer caller exercised a junction-grown `ActPort`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct DownwardFeedbackSample {
    pub timestamp_ms: f64,
    pub caller: CallerId,
    pub act_port: ActPortId,
    pub verified: bool,
    pub note: String,
}

/// Physical pin-to-pin or pin-to-port signal coupling across a contact surface.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ContactCoupling {
    pub trigger_cell: CellId,
    pub trigger_match: Option<Value>,
    /// Forwards the signal onto a neighbor's public input pin (`CellId`) after `transport_delay_ms`,
    /// exciting that neighbor's general `on_signal` rules.
    pub forward_to_cell: Option<CellId>,
    /// Optional legacy direct responder `ActPortId`.
    pub responder_act: Option<ActPortId>,
}

/// A local contact surface (`Junction`) where two or more `Unit`s interact under finite trace
/// retention window `trace_window_ms` (`W`) and finite signal transport delay `transport_delay_ms` (`d`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Junction {
    pub id: JunctionId,
    pub name: String,
    pub constructor_caller: CallerId,
    pub member_units: Vec<UnitId>,
    pub visible_cells: Vec<CellId>,
    pub passive_status_cells: Vec<CellId>,
    pub stimulus_cells: Vec<CellId>,
    pub outcome_cells: Vec<CellId>,
    pub couplings: Vec<ContactCoupling>,
    pub observable_ports: Vec<ObservePortId>,
    pub callable_acts: Vec<ActPortId>,
    pub trace_window_ms: f64,
    pub transport_delay_ms: f64,
    pub allocated_state_cells: Vec<CellId>,
    /// Accessible intermediate signal tap cells (e.g. `raw_echo_tap`) left behind by grown probe
    /// organs, enabling Day-2+ exaptation without re-searching safe probes from scratch.
    pub intermediate_tap_cells: Vec<CellId>,
    pub grown_unit: Option<UnitId>,
    /// Accumulated boundary failures / contract misses driving trouble-triggered construction.
    /// When `frustration_count == 0`, trouble-driven constructors perform zero exploration.
    pub frustration_count: u64,
    pub encounter_log: Vec<JunctionEncounter>,
    pub downward_feedback_log: Vec<DownwardFeedbackSample>,
}
