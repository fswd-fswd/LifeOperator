//! Guest-created message handlers. Only an address crosses the unit boundary.
//! A queued post names the instance even if its publication cell is later overwritten.
use std::collections::BTreeMap;

use lo_core::{CallerId, CellId, FiberId, LoError, UnitId, Value};
use lo_ir::RuleStmt;
use serde::{Deserialize, Serialize};

use crate::{ScheduledMessage, Space};

#[derive(Clone, Debug, Serialize, Deserialize)]
struct Receiver {
    unit: UnitId,
    site: CellId,
    once: bool,
    bindings: BTreeMap<String, Value>,
    body: Vec<RuleStmt>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct RelayBook {
    next: u64,
    receivers: BTreeMap<u64, Receiver>,
    pub delivered: u64,
    pub stale: u64,
}

impl RelayBook {
    pub fn is_pristine(&self) -> bool {
        self.next == 0
    }

    pub fn live(&self) -> usize {
        self.receivers.len()
    }

    pub fn formed(&self) -> u64 {
        self.next
    }

    /// For a paired simulation, preserve the address, captures and delivery
    /// policy but remove this receiver's behavior in the copy only.
    pub fn with_silent_receiver(&self, id: u64) -> Option<Self> {
        self.receivers.get(&id)?;
        let mut copy = self.clone();
        copy.receivers.get_mut(&id)?.body.clear();
        Some(copy)
    }

    pub(crate) fn has_receivers_for(&self, unit: UnitId) -> bool {
        self.receivers
            .values()
            .any(|receiver| receiver.unit == unit)
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RelayDelivery {
    pub id: u64,
    pub reply: Option<Value>,
}

type Invocation = (UnitId, CallerId, Value, Vec<RuleStmt>);

fn address(fiber: FiberId, port: &Value) -> Result<u64, LoError> {
    match port {
        Value::Relay { fiber: origin, id } if *origin == fiber => Ok(*id),
        Value::Relay { .. } => Err(LoError::TypeError("cross-fiber relay".into())),
        _ => Err(LoError::TypeError("expected a live relay address".into())),
    }
}

impl Space {
    pub(crate) fn form_relay(
        &mut self,
        fiber: FiberId,
        unit: UnitId,
        site: CellId,
        once: bool,
        bindings: BTreeMap<String, Value>,
        body: &[RuleStmt],
    ) -> Result<(), LoError> {
        if !self.units[&unit].owned_cells.contains(&site) {
            return Err(LoError::TypeError(
                "form requires a cell of the defining unit".into(),
            ));
        }
        let f = self
            .fibers
            .get_mut(&fiber)
            .ok_or_else(|| LoError::NotFound(format!("{fiber}")))?;
        let limit = f.charter.quota.max_junction_state_allocs;
        if f.relays.live() >= limit {
            return Err(LoError::QuotaExceeded {
                resource: "live relays".into(),
                limit: limit as u64,
            });
        }
        let id = f
            .relays
            .next
            .checked_add(1)
            .ok_or_else(|| LoError::QuotaExceeded {
                resource: "relay addresses".into(),
                limit: u64::MAX,
            })?;
        let now = f.clock_ms;
        self.write_cell_internal(fiber, site, Value::Relay { fiber, id }, now)?;
        let book = &mut self.fibers.get_mut(&fiber).unwrap().relays;
        book.next = id;
        book.receivers.insert(
            id,
            Receiver {
                unit,
                site,
                once,
                bindings,
                body: body.to_vec(),
            },
        );
        Ok(())
    }

    pub(crate) fn post_relay(
        &mut self,
        fiber: FiberId,
        from_unit: UnitId,
        port: Value,
        payload: Value,
        reply: Option<Value>,
        delay_ms: f64,
    ) -> Result<(), LoError> {
        let id = address(fiber, &port)?;
        let f = self
            .fibers
            .get_mut(&fiber)
            .ok_or_else(|| LoError::NotFound(format!("{fiber}")))?;
        let deliver_at_ms = f.clock_ms + delay_ms;
        if !deliver_at_ms.is_finite() || deliver_at_ms <= f.clock_ms {
            return Err(LoError::TypeError("post must advance time".into()));
        }
        let resolve = |id| {
            f.relays
                .receivers
                .get(&id)
                .ok_or_else(|| LoError::NotFound(format!("relay {id}")))
        };
        if let Some(ref back) = reply {
            resolve(address(fiber, back)?)?;
        }
        let site = resolve(id)?.site;
        let limit = f.charter.quota.max_cells;
        if f.pending_messages.len() >= limit {
            return Err(LoError::QuotaExceeded {
                resource: "pending messages at post".into(),
                limit: limit as u64,
            });
        }
        let seq = self.next_msg_seq;
        self.next_msg_seq += 1;
        f.pending_messages.push(ScheduledMessage {
            seq,
            from_unit,
            emitted_at_ms: f.clock_ms,
            deliver_at_ms,
            payload,
            target_cell: site,
            stimulus_cell: None,
            notify_junction: None,
            relay: Some(RelayDelivery { id, reply }),
            field_wake: false,
        });
        Ok(())
    }

    pub(crate) fn retire_relay(
        &mut self,
        fiber: FiberId,
        unit: UnitId,
        port: &Value,
    ) -> Result<(), LoError> {
        let id = address(fiber, port)?;
        let f = self
            .fibers
            .get_mut(&fiber)
            .ok_or_else(|| LoError::NotFound(format!("{fiber}")))?;
        let r = f
            .relays
            .receivers
            .get(&id)
            .ok_or_else(|| LoError::NotFound(format!("relay {id}")))?;
        if r.unit != unit {
            return Err(LoError::TypeError(
                "only the defining unit can retire a relay".into(),
            ));
        }
        f.relays.receivers.remove(&id);
        Ok(())
    }

    /// A once receiver consumes its delivery right before invoking any guest code.
    pub(crate) fn receive_relay(
        &mut self,
        fiber: FiberId,
        address: RelayDelivery,
        payload: Value,
    ) -> Result<Option<Invocation>, LoError> {
        let book = &mut self
            .fibers
            .get_mut(&fiber)
            .ok_or_else(|| LoError::NotFound(format!("{fiber}")))?
            .relays;
        let Some(instance) = book.receivers.get(&address.id) else {
            book.stale += 1;
            return Ok(None);
        };
        let Some(unit) = self.units.get(&instance.unit).filter(|u| u.active) else {
            book.stale += 1;
            return Ok(None);
        };
        let mut receiver = if instance.once {
            book.receivers.remove(&address.id).unwrap()
        } else {
            instance.clone()
        };
        receiver.bindings.insert("arg".into(), payload);
        receiver
            .bindings
            .insert("reply".into(), address.reply.unwrap_or(Value::Unbound));
        book.delivered += 1;
        Ok(Some((
            unit.id,
            unit.owner,
            Value::Record(receiver.bindings),
            receiver.body,
        )))
    }
}
