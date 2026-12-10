//! Transitional Co-Presence Pockets (`BudPocket`) for Coupled Live Replacement and Re-Calibration.
//!
//! Inspired by transitional junctional niches in barrier epithelia (Galenza et al., *Nature Cell
//! Biology* 2023), a `BudPocket` allows coupled candidate cell states or sibling `Unit`s to mature
//! together in a non-interfering sub-pocket while the live `Space` continues upholding every
//! existing `Promise`.
//!
//! This resolves the coupled asynchronous replacement barrier (such as $y = a \cdot b \cdot u = u$
//! transitioning from $(a, b) = (1, 1)$ to $(2, 0.5)$): neither unit can update alone in place
//! without breaking the live `Promise`, whereas staging both inside a `BudPocket` and invoking
//! [`Space::verify_and_promote_bud`] switches live routing atomically only after the coupled pocket
//! passes all pinned `Promise` and responsiveness gates.

use std::collections::BTreeMap;

use lo_core::{BudId, CallerId, CellId, FiberId, LoError, PromiseId, Rights, UnitId, Value};
use serde::{Deserialize, Serialize};

use crate::space::{Maturity, OperatorBody, Space, TraceEvent};

#[derive(Copy, Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum BudStatus {
    /// Staged inside the transitional pocket; invisible to live traffic.
    Maturing,
    /// Verified against all pinned `Promise`s and atomically promoted to live routing.
    Promoted,
    /// Explicitly discarded without mutating live commitments.
    Discarded,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct BudPocket {
    pub id: BudId,
    pub name: String,
    pub owner: CallerId,
    pub fiber: FiberId,
    pub parent_units: Vec<UnitId>,
    pub staged_cell_writes: BTreeMap<CellId, Value>,
    pub candidate_units: Vec<UnitId>,
    pub retire_units_on_promote: Vec<UnitId>,
    pub status: BudStatus,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum BudPromoteOutcome {
    /// All pinned `Promise`s and responsiveness contracts passed; pocket state & units are now live.
    Promoted {
        bud_id: BudId,
        applied_cells: usize,
        activated_units: Vec<UnitId>,
        retired_units: Vec<UnitId>,
    },
    /// Coupled candidate state is not yet invariant-safe; live `Space` rolled back cleanly with
    /// zero `live_promise_faults`, and the `BudPocket` remains `Maturing` until its partner arrives.
    RejectedKeepMaturing {
        bud_id: BudId,
        violated_promise: PromiseId,
        residual: String,
    },
}

impl Space {
    /// Opens an isolated transitional co-presence pocket (`BudPocket`) scoped to `fiber`.
    pub fn open_bud_pocket(
        &mut self,
        caller: CallerId,
        fiber: FiberId,
        name: impl Into<String>,
        parent_units: Vec<UnitId>,
    ) -> Result<BudId, LoError> {
        let charter = self
            .caller_charters
            .get(&caller)
            .ok_or(LoError::PermissionDenied {
                caller,
                required: Rights::CONSTRUCT,
                held: Rights::NONE,
            })?;
        if !charter.rights.contains(Rights::CONSTRUCT) && !charter.rights.contains(Rights::INJECT) {
            return Err(LoError::PermissionDenied {
                caller,
                required: Rights::CONSTRUCT,
                held: charter.rights,
            });
        }
        if !self.fibers.contains_key(&fiber) {
            return Err(LoError::NotFound(format!("{fiber}")));
        }
        for &uid in &parent_units {
            if !self.units.contains_key(&uid) {
                return Err(LoError::NotFound(format!("{uid}")));
            }
        }

        let id = BudId(self.next_bud_id);
        self.next_bud_id += 1;
        let name_str = name.into();
        self.bud_pockets.insert(
            id,
            BudPocket {
                id,
                name: name_str.clone(),
                owner: caller,
                fiber,
                parent_units: parent_units.clone(),
                staged_cell_writes: BTreeMap::new(),
                candidate_units: Vec::new(),
                retire_units_on_promote: Vec::new(),
                status: BudStatus::Maturing,
            },
        );
        self.meter.adaptation_ops += 2;
        self.event_log.push(TraceEvent::BudPocketOpened {
            bud: id,
            name: name_str,
            parent_units,
        });
        Ok(id)
    }

    /// Stages a candidate cell value inside an active `Maturing` `BudPocket` without disturbing
    /// live callers or tripping live `Promise` gates prematurely.
    pub fn stage_bud_cell(
        &mut self,
        caller: CallerId,
        bud_id: BudId,
        cell: CellId,
        value: Value,
    ) -> Result<(), LoError> {
        let spec = self
            .cells
            .get(&cell)
            .ok_or_else(|| LoError::NotFound(format!("{cell}")))?;
        if spec.sealed && caller != self.charter.owner {
            return Err(LoError::SealedCellAccess { caller, cell });
        }
        // Check unit ownership if `cell` is private to a mounted unit
        for u in self.units.values() {
            if u.private_cells.contains(&cell) && caller != u.owner && caller != self.charter.owner
            {
                return Err(LoError::SealedCellAccess { caller, cell });
            }
        }

        let pocket = self
            .bud_pockets
            .get_mut(&bud_id)
            .ok_or_else(|| LoError::NotFound(format!("{bud_id}")))?;
        if pocket.status != BudStatus::Maturing {
            return Err(LoError::CalibrationFailed(format!(
                "{bud_id} is no longer maturing (status={:?})",
                pocket.status
            )));
        }
        pocket.staged_cell_writes.insert(cell, value);
        self.meter.adaptation_ops += 1;
        Ok(())
    }

    /// Attaches a candidate sibling `Unit` to `bud_id` (immediately keeping it `active = false` on
    /// live intent routing until promotion) and optionally schedules `retire_old` for atomic
    /// retirement when `bud_id` promotes.
    pub fn register_bud_candidate_unit(
        &mut self,
        caller: CallerId,
        bud_id: BudId,
        candidate_unit: UnitId,
        retire_old: Option<UnitId>,
    ) -> Result<(), LoError> {
        if !self.units.contains_key(&candidate_unit) {
            return Err(LoError::NotFound(format!("{candidate_unit}")));
        }
        if let Some(old_uid) = retire_old {
            if !self.units.contains_key(&old_uid) {
                return Err(LoError::NotFound(format!("{old_uid}")));
            }
        }
        {
            let pocket = self
                .bud_pockets
                .get(&bud_id)
                .ok_or_else(|| LoError::NotFound(format!("{bud_id}")))?;
            if caller != pocket.owner && caller != self.charter.owner {
                return Err(LoError::PermissionDenied {
                    caller,
                    required: Rights::CONSTRUCT,
                    held: Rights::NONE,
                });
            }
            if pocket.status != BudStatus::Maturing {
                return Err(LoError::CalibrationFailed(format!(
                    "{bud_id} is not in Maturing state"
                )));
            }
        }

        if let Some(u_mut) = self.units.get_mut(&candidate_unit) {
            u_mut.active = false;
        }
        let pocket = self.bud_pockets.get_mut(&bud_id).unwrap();
        if !pocket.candidate_units.contains(&candidate_unit) {
            pocket.candidate_units.push(candidate_unit);
        }
        if let Some(old_uid) = retire_old {
            if !pocket.retire_units_on_promote.contains(&old_uid) {
                pocket.retire_units_on_promote.push(old_uid);
            }
        }
        self.meter.adaptation_ops += 2;
        Ok(())
    }

    /// Atomically tests the co-present `BudPocket` against all pinned `Promise`s and responsiveness
    /// contracts:
    /// - If every invariant holds, promotes all staged writes and unit handoffs in one atomic cut.
    /// - If any invariant fails (e.g., only one half of a coupled $(a, b)$ transition has arrived),
    ///   restores the live `Space` with **zero `live_promise_faults`** and leaves the pocket
    ///   `Maturing` until the coupled partner update is staged.
    pub fn verify_and_promote_bud(
        &mut self,
        caller: CallerId,
        bud_id: BudId,
    ) -> Result<BudPromoteOutcome, LoError> {
        let pocket = self
            .bud_pockets
            .get(&bud_id)
            .ok_or_else(|| LoError::NotFound(format!("{bud_id}")))?
            .clone();
        if caller != pocket.owner && caller != self.charter.owner {
            return Err(LoError::PermissionDenied {
                caller,
                required: Rights::CONSTRUCT,
                held: Rights::NONE,
            });
        }
        if pocket.status != BudStatus::Maturing {
            return Err(LoError::CalibrationFailed(format!(
                "{bud_id} cannot be promoted from status {:?}",
                pocket.status
            )));
        }

        let pre_snap = self.checkpoint();
        let fiber = pocket.fiber;
        let now = self
            .fibers
            .get(&fiber)
            .ok_or_else(|| LoError::NotFound(format!("{fiber}")))?
            .clock_ms;

        // 1. Apply all co-present staged cell updates inside the trial cut
        for (&cid, val) in &pocket.staged_cell_writes {
            self.write_cell_internal(fiber, cid, val.clone(), now)?;
        }

        // 2. Re-evaluate any Rigid Graph operators whose inputs depend on staged cells so derived
        //    outputs (such as `y = a * b * u`) reflect the coupled pocket state before Promise check
        if !pocket.staged_cell_writes.is_empty() {
            let staged_cells: Vec<CellId> = pocket.staged_cell_writes.keys().copied().collect();
            let dependent_ops: Vec<lo_core::OpId> = self
                .operators
                .values()
                .filter(|o| {
                    if o.maturity != Maturity::Rigid {
                        return false;
                    }
                    let OperatorBody::Graph(g) = &o.body else {
                        return false;
                    };
                    g.referenced_coords()
                        .iter()
                        .any(|c| staged_cells.contains(&c.cell))
                })
                .map(|o| o.id)
                .collect();

            // Advance a micro-epsilon or overwrite derived outputs cleanly via sequential write
            for op_id in dependent_ops {
                let (g_clone, out_cells) = {
                    let entry = &self.operators[&op_id];
                    let OperatorBody::Graph(g) = &entry.body else {
                        continue;
                    };
                    (g.clone(), entry.output_cells.clone())
                };
                let outs = {
                    let f = &self.fibers[&fiber];
                    let view = crate::space::FiberIrView {
                        fiber: f,
                        cells: &self.cells,
                    };
                    let (outs, _, ops) = g_clone.eval(&view, Some(op_id))?;
                    self.meter.adaptation_ops += ops;
                    outs
                };
                for (oc, out_val) in out_cells.into_iter().zip(outs) {
                    self.write_cell_internal(fiber, oc, out_val, now)?;
                }
            }
        }

        // 3. Switch candidate units active and retire superseded/scaffold units
        for &cuid in &pocket.candidate_units {
            self.set_unit_active(cuid, true)?;
        }
        for &ruid in &pocket.retire_units_on_promote {
            self.set_unit_active(ruid, false)?;
        }

        // 4. Verify all pinned `Promise`s and responsiveness contracts on the candidate cut
        let check_res = self
            .check_pinned_promises_ok(fiber)
            .and_then(|()| self.verify_responsiveness_promises(fiber));

        match check_res {
            Ok(()) => {
                if let Some(p_mut) = self.bud_pockets.get_mut(&bud_id) {
                    p_mut.status = BudStatus::Promoted;
                }
                self.meter.adaptation_ops += 6;
                self.event_log.push(TraceEvent::BudPocketPromoted {
                    bud: bud_id,
                    applied_cells: pocket.staged_cell_writes.len(),
                    activated_units: pocket.candidate_units.clone(),
                    retired_units: pocket.retire_units_on_promote.clone(),
                });
                Ok(BudPromoteOutcome::Promoted {
                    bud_id,
                    applied_cells: pocket.staged_cell_writes.len(),
                    activated_units: pocket.candidate_units,
                    retired_units: pocket.retire_units_on_promote,
                })
            }
            Err(LoError::PromiseViolation { promise, residual }) => {
                let adapt_ops = self.meter.adaptation_ops + 4;
                let shadow_probes = self.meter.shadow_probes + 1;
                self.restore_checkpoint(pre_snap);
                self.meter.adaptation_ops = adapt_ops;
                self.meter.shadow_probes = shadow_probes;
                self.event_log.push(TraceEvent::BudPocketRejected {
                    bud: bud_id,
                    violated_promise: promise,
                    residual: residual.clone(),
                });
                Ok(BudPromoteOutcome::RejectedKeepMaturing {
                    bud_id,
                    violated_promise: promise,
                    residual,
                })
            }
            Err(other_err) => {
                let adapt_ops = self.meter.adaptation_ops + 4;
                self.restore_checkpoint(pre_snap);
                self.meter.adaptation_ops = adapt_ops;
                Err(other_err)
            }
        }
    }

    /// Discards an unpromoted `BudPocket` without affecting live state or commitments.
    pub fn discard_bud_pocket(&mut self, caller: CallerId, bud_id: BudId) -> Result<(), LoError> {
        let candidate_units = {
            let pocket = self
                .bud_pockets
                .get_mut(&bud_id)
                .ok_or_else(|| LoError::NotFound(format!("{bud_id}")))?;
            if caller != pocket.owner && caller != self.charter.owner {
                return Err(LoError::PermissionDenied {
                    caller,
                    required: Rights::CONSTRUCT,
                    held: Rights::NONE,
                });
            }
            pocket.status = BudStatus::Discarded;
            pocket.staged_cell_writes.clear();
            pocket.candidate_units.clone()
        };
        for cuid in candidate_units {
            let _ = self.set_unit_active(cuid, false);
        }
        self.event_log
            .push(TraceEvent::BudPocketDiscarded { bud: bud_id });
        Ok(())
    }
}
