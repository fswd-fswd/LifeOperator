use lo_core::{ActPortId, CallerId, CellId, JunctionId, ObservePortId, UnitId, Value};
use serde::{Deserialize, Serialize};

/// A finite-delay signal in flight across cells at a contact junction or unit boundary.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ScheduledMessage {
    pub seq: u64,
    pub emitted_at_ms: f64,
    pub deliver_at_ms: f64,
    pub from_unit: UnitId,
    pub target_cell: CellId,
    pub payload: Value,
    /// Optional causal origin cell (e.g. probe bus cell) whose retained sample at `deliver_at_ms`
    /// is checked for physical trace survival (`deliver_at_ms - emitted_at_ms <= W`).
    pub stimulus_cell: Option<CellId>,
    /// Optional junction to notify upon physical delivery so local encounter history is recorded
    /// strictly from un-evicted trace samples.
    pub notify_junction: Option<JunctionId>,
}

/// Local causal observation recorded at a `Junction` at the exact instant `arrival_ms` when an
/// echo or external consequence lands.
///
/// **No Omniscience Rule**: `retained_probe_at_arrival` and `retained_passive_status_at_arrival`
/// are read directly from the `Junction`'s local `TemporalTrace`s *after* `prune_expired_at(arrival_ms)`
/// has evicted samples older than `trace_window_ms`. If `transport_delay_ms > trace_window_ms`,
/// `retained_probe_at_arrival` is physically `None`!
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct JunctionEncounter {
    pub arrival_ms: f64,
    pub arrived_cell: CellId,
    pub arrived_value: Value,
    pub passive_status_snapshot: Vec<(CellId, Value)>,
    pub retained_stimulus: Option<(CellId, Value, f64)>,
    pub preceding_act: Option<(ActPortId, Value)>,
}

/// Downward feedback entry recording how an upper-layer consumer `Unit` (e.g., `Unit C`) exercised
/// a junction-grown `ActPort` and whether operating conditions (e.g., `Owner_A` rate shift) caused
/// hesitation or degraded yield.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct DownwardFeedbackSample {
    pub timestamp_ms: f64,
    pub caller: CallerId,
    pub act_port: ActPortId,
    pub verified: bool,
    pub note: String,
}

/// Physical signal coupling at a contact surface: writing to `trigger_cell` (e.g., `Unit A`'s
/// `probe_bus`) physically excites `responder_act` on the adjacent `Unit` across the junction.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ContactCoupling {
    pub trigger_cell: CellId,
    pub trigger_match: Option<Value>,
    pub responder_act: ActPortId,
}

/// A local contact surface (`Junction`) where two or more `Unit`s interact under finite trace
/// retention window `trace_window_ms` (`W`) and finite signal transport delay `transport_delay_ms` (`d`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Junction {
    pub id: JunctionId,
    pub name: String,
    pub constructor_caller: CallerId,
    pub member_units: Vec<UnitId>,
    /// Only public boundary cells at the contact surface (never private internal cells of `A` or `B`).
    pub visible_cells: Vec<CellId>,
    pub passive_status_cells: Vec<CellId>,
    pub stimulus_cells: Vec<CellId>,
    pub outcome_cells: Vec<CellId>,
    pub couplings: Vec<ContactCoupling>,
    pub observable_ports: Vec<ObservePortId>,
    pub callable_acts: Vec<ActPortId>,
    /// Local memory window `W` (ms). Samples older than `now_ms - W` are physically evicted.
    pub trace_window_ms: f64,
    /// Physical round-trip / echo transport delay `d` (ms) across this contact surface.
    pub transport_delay_ms: f64,
    /// Local memory cells explicitly allocated inside this junction via `ConstructCap::alloc_local_state`.
    pub allocated_state_cells: Vec<CellId>,
    /// Grown `Unit` synthesized at this junction (if any).
    pub grown_unit: Option<UnitId>,
    pub encounter_log: Vec<JunctionEncounter>,
    pub downward_feedback_log: Vec<DownwardFeedbackSample>,
}
