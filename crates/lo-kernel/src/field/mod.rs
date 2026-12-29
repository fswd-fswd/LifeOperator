//! A field is a shared, retractable set of triples, local to one fiber.
//! The durable state is the independently replaceable source slots. Derived
//! indices can be rebuilt on cold load. A committed edit queues changed views
//! once, after rederivation, never the intermediate invalidations.
mod index;
#[cfg(test)]
mod tests;

use std::collections::{BTreeMap, BTreeSet};

use lo_core::{CellId, FiberId, LoError, Relation, UnitId, Value};
use lo_ir::FieldAxis;
use serde::{Deserialize, Serialize};

use crate::{FiberState, ScheduledMessage, Space};
use index::{Fact, Index};

fn limit(resource: &str, limit: usize) -> LoError {
    LoError::QuotaExceeded {
        resource: resource.into(),
        limit: limit as u64,
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct Claim {
    label: i64,
    pairs: Relation,
}

impl Claim {
    fn facts(&self) -> BTreeSet<Fact> {
        self.pairs
            .pairs()
            .map(|(x, y)| Fact(x, self.label, y))
            .collect()
    }
}

type Sources = BTreeMap<UnitId, BTreeMap<i64, Claim>>;

#[derive(Deserialize)]
struct Image {
    sources: Sources,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(try_from = "Image")]
struct Field {
    sources: Sources,
    #[serde(skip)]
    size: usize,
    #[serde(skip)]
    index: Index,
}

impl TryFrom<Image> for Field {
    type Error = LoError;
    fn try_from(image: Image) -> Result<Self, LoError> {
        let mut size = 0;
        for source in image.sources.values().flat_map(|m| m.values()) {
            if source.pairs.is_empty() {
                return Err(LoError::TypeError("empty field source in snapshot".into()));
            }
            size += source.pairs.len();
            if size > Relation::LIMIT {
                return Err(limit("source pairs per field", Relation::LIMIT));
            }
        }
        let index = Field::rebuild(&image.sources)?;
        Ok(Field {
            sources: image.sources,
            size,
            index,
        })
    }
}

impl Field {
    fn rebuild(sources: &Sources) -> Result<Index, LoError> {
        let mut index = Index::default();
        let mut work = 0;
        for claim in sources.values().flat_map(|m| m.values()) {
            index.revise(&BTreeSet::new(), &claim.facts(), &mut work)?;
        }
        Ok(index)
    }

    // Preflight delivery capacity before committing the source change. Only
    // failures and cold loads rebuild the indices from the old source slots.
    fn replace<T>(
        &mut self,
        owner: UnitId,
        slot: i64,
        claim: Claim,
        prepare: impl FnOnce(&BTreeSet<Fact>) -> Result<T, LoError>,
    ) -> Result<(T, u64), LoError> {
        let old = self.sources.get(&owner).and_then(|m| m.get(&slot));
        let size = self.size - old.map_or(0, |c| c.pairs.len()) + claim.pairs.len();
        if size > Relation::LIMIT {
            return Err(limit("source pairs per field", Relation::LIMIT));
        }
        let before = old.map(Claim::facts).unwrap_or_default();
        let after = claim.facts();
        let mut work = (before.len() + after.len()) as u64;
        let removed = before.difference(&after).copied().collect();
        let added = after.difference(&before).copied().collect();
        let result = self
            .index
            .revise(&removed, &added, &mut work)
            .and_then(|changed| prepare(&changed));
        let prepared = match result {
            Ok(t) => t,
            Err(err) => {
                self.index = Self::rebuild(&self.sources)?;
                return Err(err);
            }
        };
        self.size = size;
        if claim.pairs.is_empty() {
            if let Some(slots) = self.sources.get_mut(&owner) {
                slots.remove(&slot);
                if slots.is_empty() {
                    self.sources.remove(&owner);
                }
            }
        } else {
            self.sources.entry(owner).or_default().insert(slot, claim);
        }
        Ok((prepared, work))
    }
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
struct View {
    owner: UnitId,
    site: CellId,
    axis: FieldAxis,
    key: i64,
}

type Selector = (CellId, FieldAxis, i64);

impl View {
    fn selector(self) -> Selector {
        (self.site, self.axis, self.key)
    }
}

#[derive(Deserialize)]
struct Bindings {
    fields: BTreeMap<CellId, Field>,
    views: BTreeMap<CellId, View>,
    pending: BTreeSet<CellId>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(from = "Bindings")]
pub struct FieldBook {
    fields: BTreeMap<CellId, Field>,
    views: BTreeMap<CellId, View>,
    pending: BTreeSet<CellId>,
    #[serde(skip)]
    listeners: BTreeMap<Selector, BTreeSet<CellId>>,
}

impl From<Bindings> for FieldBook {
    fn from(b: Bindings) -> Self {
        let mut book = Self {
            fields: b.fields,
            pending: b.pending,
            ..Self::default()
        };
        for (dest, view) in b.views {
            book.subscribe(dest, view);
        }
        book
    }
}

impl FieldBook {
    pub fn is_empty(&self) -> bool {
        self.fields.is_empty() && self.views.is_empty() && self.pending.is_empty()
    }

    fn unsubscribe(&mut self, target: CellId) {
        if let Some(old) = self.views.remove(&target) {
            if let Some(destinations) = self.listeners.get_mut(&old.selector()) {
                destinations.remove(&target);
                if destinations.is_empty() {
                    self.listeners.remove(&old.selector());
                }
            }
        }
    }

    fn subscribe(&mut self, target: CellId, view: View) {
        self.unsubscribe(target);
        self.listeners
            .entry(view.selector())
            .or_default()
            .insert(target);
        self.views.insert(target, view);
    }

    pub(crate) fn involves(&self, owner: UnitId) -> bool {
        self.views.values().any(|v| v.owner == owner)
            || self.fields.values().any(|f| f.sources.contains_key(&owner))
    }

    /// One grounded proof, including all independent owners at its root leaves.
    pub fn explain(&self, site: CellId, x: i64, p: i64, y: i64) -> Result<String, LoError> {
        let field = self
            .fields
            .get(&site)
            .ok_or_else(|| LoError::NotFound(format!("field {site}")))?;
        let head = Fact(x, p, y);
        if !field.index.contains(head) {
            return Ok("absent".into());
        }
        let mut out = Vec::new();
        let mut pending = vec![head];
        let mut seen = BTreeSet::new();
        while let Some(f @ Fact(a, b, c)) = pending.pop() {
            if !seen.insert(f) {
                continue;
            }
            if let Some(proof) = field.index.proof(f) {
                out.push(format!(
                    "({a},{b},{c}) <- {}",
                    proof
                        .iter()
                        .map(|Fact(x, p, y)| format!("({x},{p},{y})"))
                        .collect::<Vec<_>>()
                        .join(" + ")
                ));
                pending.extend(proof.iter().rev().copied());
            } else {
                let mut roots = Vec::new();
                for (unit, slots) in &field.sources {
                    for (slot, claim) in slots {
                        if claim.label == b && claim.pairs.outputs(a).any(|z| z == c) {
                            roots.push(format!("{unit}/slot {slot}"));
                        }
                    }
                }
                out.push(format!("({a},{b},{c}) <- {}", roots.join(" or ")));
            }
        }
        Ok(out.join("\n"))
    }
}

fn site_of(f: &FiberState, address: &Value) -> Result<CellId, LoError> {
    match address {
        Value::Field { fiber, site } if *fiber == f.id && f.fields.fields.contains_key(site) => {
            Ok(*site)
        }
        _ => Err(LoError::TypeError("expected a field in this fiber".into())),
    }
}

fn preflight(now: f64, len: usize, cap: usize, n: usize, seq: u64) -> Result<(), LoError> {
    if n > 0 && (len.saturating_add(n) > cap || seq.checked_add(n as u64).is_none()) {
        return Err(limit("pending messages at field update", cap));
    }
    if n > 0 && (!now.is_finite() || now + 1.0 <= now) {
        return Err(LoError::TypeError("field wake must advance time".into()));
    }
    Ok(())
}

fn enqueue(f: &mut FiberState, seq: &mut u64, owner: UnitId, target: CellId) {
    f.fields.pending.insert(target);
    f.pending_messages.push(ScheduledMessage {
        seq: *seq,
        emitted_at_ms: f.clock_ms,
        deliver_at_ms: f.clock_ms + 1.0,
        from_unit: owner,
        target_cell: target,
        payload: Value::Unbound,
        stimulus_cell: None,
        notify_junction: None,
        relay: None,
        field_wake: true,
    });
    *seq += 1;
}

impl Space {
    fn require_owned(&self, unit: UnitId, target: CellId) -> Result<(), LoError> {
        if !self
            .units
            .get(&unit)
            .is_some_and(|u| u.owned_cells.contains(&target))
        {
            return Err(LoError::TypeError(
                "field destination must be owned by this unit".into(),
            ));
        }
        Ok(())
    }

    pub(crate) fn open_field(
        &mut self,
        fiber: FiberId,
        unit: UnitId,
        site: CellId,
    ) -> Result<(), LoError> {
        self.require_owned(unit, site)?;
        let f = &self.fibers[&fiber];
        let cap = f.charter.quota.max_junction_state_allocs;
        if !f.fields.fields.contains_key(&site) && f.fields.fields.len() >= cap {
            return Err(limit("fields", cap));
        }
        self.write_cell_internal(fiber, site, Value::Field { fiber, site }, f.clock_ms)?;
        self.fibers
            .get_mut(&fiber)
            .unwrap()
            .fields
            .fields
            .entry(site)
            .or_default();
        Ok(())
    }

    pub(crate) fn support_field(
        &mut self,
        fiber: FiberId,
        unit: UnitId,
        address: Value,
        slot: i64,
        label: i64,
        pairs: Relation,
    ) -> Result<(), LoError> {
        let f = self.fibers.get_mut(&fiber).unwrap();
        let site = site_of(f, &address)?;
        let cap = f.charter.quota.max_cells;
        let views = &f.fields.views;
        let listeners = &f.fields.listeners;
        let pending = &f.fields.pending;
        let queue = &f.pending_messages;
        let field = f.fields.fields.get_mut(&site).unwrap();
        let (wakes, work) = field.replace(unit, slot, Claim { label, pairs }, |changed| {
            let keys: BTreeSet<_> = changed
                .iter()
                .flat_map(|&Fact(x, p, y)| {
                    [
                        (FieldAxis::Label, p),
                        (FieldAxis::From, x),
                        (FieldAxis::Into, y),
                    ]
                })
                .collect();
            let wakes: BTreeMap<_, _> = keys
                .into_iter()
                .filter_map(|(axis, key)| listeners.get(&(site, axis, key)))
                .flatten()
                .filter(|dest| !pending.contains(dest))
                .map(|&dest| (dest, views[&dest].owner))
                .collect();
            preflight(f.clock_ms, queue.len(), cap, wakes.len(), self.next_msg_seq)?;
            Ok(wakes)
        })?;
        self.meter.steady_eval_ops += work;
        for (target, owner) in wakes {
            enqueue(f, &mut self.next_msg_seq, owner, target);
        }
        Ok(())
    }

    pub(crate) fn bind_view(
        &mut self,
        fiber: FiberId,
        unit: UnitId,
        target: CellId,
        binding: Option<(Value, FieldAxis, i64)>,
    ) -> Result<(), LoError> {
        self.require_owned(unit, target)?;
        let f = self.fibers.get_mut(&fiber).unwrap();
        if let Some((address, axis, key)) = binding {
            let site = site_of(f, &address)?;
            let cap = f.charter.quota.max_operators;
            if !f.fields.views.contains_key(&target) && f.fields.views.len() >= cap {
                return Err(limit("field views", cap));
            }
            if !f.fields.pending.contains(&target) {
                preflight(
                    f.clock_ms,
                    f.pending_messages.len(),
                    f.charter.quota.max_cells,
                    1,
                    self.next_msg_seq,
                )?;
                enqueue(f, &mut self.next_msg_seq, unit, target);
            }
            f.fields.subscribe(
                target,
                View {
                    owner: unit,
                    site,
                    axis,
                    key,
                },
            );
        } else {
            f.fields.unsubscribe(target);
        }
        Ok(())
    }

    pub(crate) fn sample_view(&mut self, fiber: FiberId, target: CellId) -> Option<Value> {
        let f = self.fibers.get_mut(&fiber)?;
        f.fields.pending.remove(&target);
        let view = f.fields.views.get(&target)?;
        if !self.units.get(&view.owner)?.active {
            return None;
        }
        let pairs = f
            .fields
            .fields
            .get(&view.site)?
            .index
            .row(view.axis, view.key);
        let next = Value::Relation(pairs);
        let current = f.traces.get(&target).and_then(|t| t.current());
        if current.is_some_and(|sample| sample.value == next) {
            None
        } else {
            Some(next)
        }
    }
}
