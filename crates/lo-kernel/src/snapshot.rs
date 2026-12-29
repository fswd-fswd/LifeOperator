//! Consistent-Cut Persistence (`SpaceSnapshot`), Hermetic `ReplayTape`, Atomic Rollback,
//! and Transparent `.lo` Decompilation (`export_unit_as_lo`).
//!
//! Aligns directly with `LifeOperator.tex` Eq. (3) ($Q_{uv}(K)$): a snapshot captures not only
//! cell memory and grown `Unit` revisions, but also un-evicted `TemporalTrace`s and all delayed
//! messages still in flight (`pending_messages`), guaranteeing lossless cold-start continuation.

use std::collections::{BTreeMap, BTreeSet};

use lo_core::{
    ActPortId, BudId, CallerId, CellId, Charter, FiberId, JunctionId, LoError, MeterLedger,
    ObservePortId, OpId, PortId, PromiseId, UnitId, Value,
};
use lo_ir::{
    format_value_lo, render_act_port_lo, render_observe_ir_comment, render_signal_trigger,
    BindingPolicy, SymbolTable,
};
use serde::{Deserialize, Serialize};

use crate::bud::BudPocket;
use crate::governance::GovernanceGate;
use crate::scheduler::Junction;
use crate::space::{
    CellSpec, EmergentPort, FiberState, OperatorEntry, PromiseEntry, Space, TraceEvent,
};
use crate::unit::{ActPort, ActReceipt, ObservePort, ResponsivenessPromise, Unit, UnitOrigin};

/// Serializable Chandy-Lamport consistent cut of an entire `Space` (including in-flight delayed
/// messages $Q_{uv}(K)$ inside `fibers[*].pending_messages`).
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SpaceSnapshot {
    pub name: String,
    pub charter: Charter,
    pub caller_charters: BTreeMap<CallerId, Charter>,
    pub cells: BTreeMap<CellId, CellSpec>,
    pub operators: BTreeMap<OpId, OperatorEntry>,
    pub promises: BTreeMap<PromiseId, PromiseEntry>,
    pub emergent_ports: BTreeMap<PortId, EmergentPort>,
    pub units: BTreeMap<UnitId, Unit>,
    pub observe_ports: BTreeMap<ObservePortId, ObservePort>,
    pub act_ports: BTreeMap<ActPortId, ActPort>,
    pub responsiveness_promises: BTreeMap<PromiseId, ResponsivenessPromise>,
    pub junctions: BTreeMap<JunctionId, Junction>,
    #[serde(default)]
    pub bud_pockets: BTreeMap<BudId, BudPocket>,
    pub fibers: BTreeMap<FiberId, FiberState>,
    pub governance: GovernanceGate,
    pub meter: MeterLedger,
    pub event_log: Vec<TraceEvent>,
    pub tethered_tutor_ops: BTreeSet<OpId>,
    #[serde(default)]
    pub shadow_trial_depth: usize,
    pub next_cell_id: u32,
    pub next_op_id: u32,
    pub next_promise_id: u32,
    pub next_port_id: u32,
    pub next_unit_id: u32,
    pub next_obs_port_id: u32,
    pub next_act_port_id: u32,
    pub next_junction_id: u32,
    #[serde(default)]
    pub next_bud_id: u32,
    pub next_msg_seq: u64,
    pub next_fiber_id: u64,
}

/// One recorded invocation in a hermetic `ReplayTape` (deterministic replay of yesterday's run).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum RecordedStep {
    AdvanceUntil {
        fiber: FiberId,
        target_ms: f64,
    },
    InvokeBound {
        caller: CallerId,
        fiber: FiberId,
        binding: BindingPolicy,
        arg: Value,
        expected_receipt: ActReceipt,
    },
    InvokeAct {
        caller: CallerId,
        fiber: FiberId,
        act_port: ActPortId,
        arg: Value,
        expected_receipt: ActReceipt,
    },
}

/// Complete hermetic replay bundle: initial `SpaceSnapshot` + recorded boundary steps & receipts.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ReplayTape {
    pub label: String,
    pub initial_snapshot: SpaceSnapshot,
    pub steps: Vec<RecordedStep>,
}

impl Space {
    /// Captures an in-memory consistent-cut checkpoint (`< 0.1 ms`) for atomic `restore_checkpoint`
    /// rollback or JSON serialization.
    pub fn checkpoint(&self) -> SpaceSnapshot {
        SpaceSnapshot {
            name: self.name.clone(),
            charter: self.charter.clone(),
            caller_charters: self.caller_charters.clone(),
            cells: self.cells.clone(),
            operators: self.operators.clone(),
            promises: self.promises.clone(),
            emergent_ports: self.emergent_ports.clone(),
            units: self.units.clone(),
            observe_ports: self.observe_ports.clone(),
            act_ports: self.act_ports.clone(),
            responsiveness_promises: self.responsiveness_promises.clone(),
            junctions: self.junctions.clone(),
            bud_pockets: self.bud_pockets.clone(),
            fibers: self.fibers.clone(),
            governance: self.governance.clone(),
            meter: self.meter,
            event_log: self.event_log.clone(),
            tethered_tutor_ops: self.tethered_tutor_ops.clone(),
            shadow_trial_depth: self.shadow_trial_depth,
            next_cell_id: self.next_cell_id,
            next_op_id: self.next_op_id,
            next_promise_id: self.next_promise_id,
            next_port_id: self.next_port_id,
            next_unit_id: self.next_unit_id,
            next_obs_port_id: self.next_obs_port_id,
            next_act_port_id: self.next_act_port_id,
            next_junction_id: self.next_junction_id,
            next_bud_id: self.next_bud_id,
            next_msg_seq: self.next_msg_seq,
            next_fiber_id: self.next_fiber_id,
        }
    }

    /// Atomically rolls back this `Space` to `snap` (preserving any registered `BoundaryDevice`s).
    pub fn restore_checkpoint(&mut self, snap: SpaceSnapshot) {
        self.name = snap.name;
        self.charter = snap.charter;
        self.caller_charters = snap.caller_charters;
        self.cells = snap.cells;
        self.operators = snap.operators;
        self.promises = snap.promises;
        self.emergent_ports = snap.emergent_ports;
        self.units = snap.units;
        self.observe_ports = snap.observe_ports;
        self.act_ports = snap.act_ports;
        self.responsiveness_promises = snap.responsiveness_promises;
        self.junctions = snap.junctions;
        self.bud_pockets = snap.bud_pockets;
        self.fibers = snap.fibers;
        self.governance = snap.governance;
        self.meter = snap.meter;
        self.event_log = snap.event_log;
        self.tethered_tutor_ops = snap.tethered_tutor_ops;
        self.shadow_trial_depth = snap.shadow_trial_depth;
        self.live_tx_depth = 0;
        self.next_cell_id = snap.next_cell_id;
        self.next_op_id = snap.next_op_id;
        self.next_promise_id = snap.next_promise_id;
        self.next_port_id = snap.next_port_id;
        self.next_unit_id = snap.next_unit_id;
        self.next_obs_port_id = snap.next_obs_port_id;
        self.next_act_port_id = snap.next_act_port_id;
        self.next_junction_id = snap.next_junction_id;
        self.next_bud_id = snap.next_bud_id;
        self.next_msg_seq = snap.next_msg_seq;
        self.next_fiber_id = snap.next_fiber_id;
    }

    /// Reconstructs a cold `Space` directly from a `SpaceSnapshot`.
    pub fn from_snapshot(snap: SpaceSnapshot) -> Self {
        let mut s = Space::new(snap.name.clone(), snap.charter.clone());
        s.restore_checkpoint(snap);
        s
    }

    /// Clones a `Space` cleanly via an in-memory consistent-cut `SpaceSnapshot`.
    pub fn clone_via_snapshot(&self) -> Self {
        Self::from_snapshot(self.checkpoint())
    }

    pub fn save_snapshot_json(&self) -> Result<String, LoError> {
        serde_json::to_string_pretty(&self.checkpoint())
            .map_err(|e| LoError::DeviceError(format!("snapshot serialize error: {e}")))
    }

    pub fn load_snapshot_json(raw: &str) -> Result<Self, LoError> {
        let snap: SpaceSnapshot = serde_json::from_str(raw)
            .map_err(|e| LoError::DeviceError(format!("snapshot deserialize error: {e}")))?;
        Ok(Self::from_snapshot(snap))
    }

    /// Executes a `ReplayTape` from its initial snapshot and verifies that every step produces
    /// the exact same outcome variant and evidence (deterministic replay of yesterday's run).
    pub fn verify_replay_tape(tape: &ReplayTape) -> Result<Space, LoError> {
        let mut space = Space::from_snapshot(tape.initial_snapshot.clone());
        for (idx, step) in tape.steps.iter().enumerate() {
            match step {
                RecordedStep::AdvanceUntil { fiber, target_ms } => {
                    space.advance_until(*fiber, *target_ms)?;
                }
                RecordedStep::InvokeBound {
                    caller,
                    fiber,
                    binding,
                    arg,
                    expected_receipt,
                } => {
                    let got = space.invoke_with_binding(*caller, *fiber, binding, arg.clone())?;
                    if !receipts_semantically_match(&got, expected_receipt) {
                        return Err(LoError::CalibrationFailed(format!(
                            "replay step {idx} diverged: expected {expected_receipt:?}, got {got:?}"
                        )));
                    }
                }
                RecordedStep::InvokeAct {
                    caller,
                    fiber,
                    act_port,
                    arg,
                    expected_receipt,
                } => {
                    let got = space.invoke_act_port(*caller, *fiber, *act_port, arg.clone())?;
                    if !receipts_semantically_match(&got, expected_receipt) {
                        return Err(LoError::CalibrationFailed(format!(
                            "replay step {idx} diverged: expected {expected_receipt:?}, got {got:?}"
                        )));
                    }
                }
            }
        }
        Ok(space)
    }

    pub fn build_symbol_table(&self) -> SymbolTable {
        SymbolTable {
            cells: self
                .cells
                .iter()
                .map(|(k, v)| (*k, sanitize_ident(&v.name)))
                .collect(),
            obs_ports: self
                .observe_ports
                .iter()
                .map(|(k, v)| (*k, sanitize_ident(&v.name)))
                .collect(),
            act_ports: self
                .act_ports
                .iter()
                .map(|(k, v)| (*k, sanitize_ident(&v.name)))
                .collect(),
        }
    }

    /// Decompiles any mounted or runtime-grown `Unit` into clean, human-readable `.lo` source text
    /// so developers can inspect what grew, review diffs, and check frozen organs into Git.
    pub fn export_unit_as_lo(
        &self,
        unit_id: UnitId,
        sample_fiber: Option<FiberId>,
    ) -> Result<String, LoError> {
        let u = self
            .units
            .get(&unit_id)
            .ok_or_else(|| LoError::NotFound(format!("{unit_id}")))?;
        let syms = self.build_symbol_table();
        let fid_opt = sample_fiber.or_else(|| self.fibers.keys().next().copied());

        if let Some(f) = fid_opt.and_then(|id| self.fibers.get(&id)) {
            if f.fields.involves(unit_id)
                || u.owned_cells.iter().any(|id| {
                    matches!(
                        f.traces.get(id).and_then(|t| t.current()).map(|v| &v.value),
                        Some(Value::Field { .. })
                    )
                })
            {
                return Err(LoError::TypeError(format!(
                    "unit {} contains live field state, use save_snapshot",
                    u.name
                )));
            }
            let holds_address = u.owned_cells.iter().any(|id| {
                matches!(
                    f.traces.get(id).and_then(|t| t.current()).map(|v| &v.value),
                    Some(Value::Relay { .. })
                )
            });
            if holds_address || f.relays.has_receivers_for(unit_id) {
                return Err(LoError::TypeError(format!(
                    "unit {} contains runtime relay state, use save_snapshot to preserve the fiber",
                    u.name
                )));
            }
        }

        let mut lines = Vec::new();
        match &u.origin {
            UnitOrigin::MountedPackage { source_path } => {
                lines.push(format!(
                    "// Mounted Unit `{}` (source: {:?}, active={})",
                    u.name, source_path, u.active
                ));
            }
            UnitOrigin::GrownAtJunction {
                junction,
                parent_units,
                constructor_name,
            } => {
                lines.push(format!(
                    "// Runtime-Grown Organ Unit `{}` at {} via `{}` (parents={:?}, active={})",
                    u.name, junction, constructor_name, parent_units, u.active
                ));
            }
        }
        lines.push(format!(
            "unit {} (owner = caller_{}) {{",
            sanitize_ident(&u.name),
            u.owner.0
        ));

        for &cid in &u.owned_cells {
            let is_priv = u.private_cells.contains(&cid);
            let cur_val = fid_opt
                .and_then(|fid| self.fibers.get(&fid))
                .and_then(|f| f.traces.get(&cid))
                .and_then(|tr| tr.current())
                .map(|s| s.value.clone())
                .unwrap_or(Value::ExactInt(0));
            let ty = match &cur_val {
                Value::Float(_) => "Float",
                Value::Text(_) => "Text",
                Value::Relation(_) => "Relation",
                _ => "Int",
            };
            let prefix = if is_priv { "  private cell" } else { "  cell" };
            lines.push(format!(
                "{prefix} {} : {ty} = {}",
                syms.cell(cid),
                format_value_lo(&cur_val)
            ));
        }

        for trig in &u.signal_triggers {
            lines.push(render_signal_trigger(trig, &syms, 2));
        }

        for &oid in &u.observe_ports {
            if let Some(op) = self.observe_ports.get(&oid) {
                lines.push(render_observe_ir_comment(&op.name, &op.body, &syms));
            }
        }

        for &aid in &u.act_ports {
            if let Some(ap) = self.act_ports.get(&aid) {
                lines.push(render_act_port_lo(
                    &ap.name,
                    ap.revision,
                    ap.effect_contract.as_ref(),
                    &ap.body,
                    &syms,
                ));
            }
        }

        lines.push("}".into());
        Ok(lines.join("\n"))
    }

    /// Exports a full human-readable `.lo` inspection dump of every `Unit` in this `Space`.
    pub fn inspect_all_units_lo(&self) -> String {
        let fid = self.fibers.keys().next().copied();
        let mut chunks = Vec::new();
        for uid in self.units.keys() {
            if let Ok(src) = self.export_unit_as_lo(*uid, fid) {
                chunks.push(src);
            }
        }
        chunks.join("\n\n")
    }
}

fn sanitize_ident(raw: &str) -> String {
    raw.chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '_' {
                c
            } else {
                '_'
            }
        })
        .collect()
}

fn receipts_semantically_match(a: &ActReceipt, b: &ActReceipt) -> bool {
    match (a, b) {
        (ActReceipt::Accepted { ticket: t1, .. }, ActReceipt::Accepted { ticket: t2, .. }) => {
            t1 == t2
        }
        (
            ActReceipt::VerifiedEffect {
                ticket: t1,
                revision_used: r1,
                witness_cell: w1,
                evidence: e1,
                ..
            },
            ActReceipt::VerifiedEffect {
                ticket: t2,
                revision_used: r2,
                witness_cell: w2,
                evidence: e2,
                ..
            },
        ) => t1 == t2 && r1 == r2 && w1 == w2 && lo_core::values_agree(e1, e2, 1e-9),
        (ActReceipt::Hesitated { ticket: t1, .. }, ActReceipt::Hesitated { ticket: t2, .. }) => {
            t1 == t2
        }
        (
            ActReceipt::AssumptionInvalidated {
                pinned_port: p1,
                pinned_revision: r1,
                ..
            },
            ActReceipt::AssumptionInvalidated {
                pinned_port: p2,
                pinned_revision: r2,
                ..
            },
        ) => p1 == p2 && r1 == r2,
        (
            ActReceipt::PromiseFault {
                ticket: t1,
                violated_promise: p1,
                ..
            },
            ActReceipt::PromiseFault {
                ticket: t2,
                violated_promise: p2,
                ..
            },
        ) => t1 == t2 && p1 == p2,
        (ActReceipt::Failed { .. }, ActReceipt::Failed { .. }) => true,
        _ => false,
    }
}
