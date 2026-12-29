//! Incremental least fixed point. Every derived triple keeps ONE grounded
//! witness. Removing a witness invalidates its dependent cone before any
//! alternative is tried, so a recursive proof cannot support itself.
use std::collections::{BTreeMap, BTreeSet, VecDeque};

use lo_core::{LoError, Relation};

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(super) struct Fact(pub i64, pub i64, pub i64);

pub(super) type Proof = [Fact; 3];
type Rows = BTreeMap<i64, BTreeSet<(i64, i64)>>;

#[derive(Clone, Debug, Default)]
pub(super) struct Index {
    // (x,p,y) is simultaneously a left premise, right premise and instruction.
    from: Rows,
    label: Rows,
    to: Rows,
    roots: BTreeMap<Fact, usize>,
    proof: BTreeMap<Fact, Proof>,
    users: BTreeMap<Fact, BTreeSet<Fact>>,
}

fn erase<K: Copy + Ord, V: Ord>(map: &mut BTreeMap<K, BTreeSet<V>>, key: K, val: V) {
    if let Some(set) = map.get_mut(&key) {
        set.remove(&val);
        if set.is_empty() {
            map.remove(&key);
        }
    }
}

fn toggle(changed: &mut BTreeSet<Fact>, fact: Fact) {
    if !changed.remove(&fact) {
        changed.insert(fact);
    }
}

impl Index {
    pub(super) fn row(&self, axis: lo_ir::FieldAxis, key: i64) -> Relation {
        let table = match axis {
            lo_ir::FieldAxis::Label => &self.label,
            lo_ir::FieldAxis::From => &self.from,
            lo_ir::FieldAxis::Into => &self.to,
        };
        let pairs = table.get(&key).cloned().unwrap_or_default();
        Relation::try_from(pairs).expect("bounded by the field size")
    }

    pub(super) fn proof(&self, fact: Fact) -> Option<&Proof> {
        self.proof.get(&fact)
    }

    pub(super) fn contains(&self, Fact(x, p, y): Fact) -> bool {
        self.label.get(&p).is_some_and(|row| row.contains(&(x, y)))
    }

    fn forget_proof(&mut self, fact: Fact) {
        if let Some(proof) = self.proof.remove(&fact) {
            for input in proof {
                erase(&mut self.users, input, fact);
            }
        }
    }

    fn install(
        &mut self,
        fact: Fact,
        proof: Option<Proof>,
        changed: &mut BTreeSet<Fact>,
        queue: &mut VecDeque<Fact>,
    ) -> Result<(), LoError> {
        if self.contains(fact) {
            return Ok(());
        }
        if self.roots.len() + self.proof.len() + usize::from(proof.is_some()) > Relation::LIMIT {
            return Err(super::limit("live triples per field", Relation::LIMIT));
        }
        let Fact(x, p, y) = fact;
        self.from.entry(x).or_default().insert((p, y));
        self.label.entry(p).or_default().insert((x, y));
        self.to.entry(y).or_default().insert((p, x));
        if let Some(why) = proof {
            self.proof.insert(fact, why);
            for input in why {
                self.users.entry(input).or_default().insert(fact);
            }
        }
        toggle(changed, fact);
        queue.push_back(fact);
        Ok(())
    }

    fn outgoing(&self, x: i64, p: i64) -> impl Iterator<Item = i64> + '_ {
        self.from
            .get(&x)
            .into_iter()
            .flat_map(move |r| r.range((p, i64::MIN)..=(p, i64::MAX)))
            .map(|&(_, y)| y)
    }

    // The same rule in all three arrival orders:
    // (x,p,y), (y,q,z), (p,q,r) |- (x,r,z).
    fn consequences(&self, fact: Fact, work: &mut u64) -> Result<BTreeMap<Fact, Proof>, LoError> {
        let mut found = BTreeMap::new();
        let mut add = |x, p, y, q, z, r| -> Result<(), LoError> {
            *work += 1;
            let out = Fact(x, r, z);
            if !self.contains(out) {
                found
                    .entry(out)
                    .or_insert([Fact(x, p, y), Fact(y, q, z), Fact(p, q, r)]);
                if self.roots.len() + self.proof.len() + found.len() > Relation::LIMIT {
                    return Err(super::limit("live triples per field", Relation::LIMIT));
                }
            }
            Ok(())
        };
        let Fact(x, p, y) = fact;
        for &(q, r) in self.from.get(&p).into_iter().flatten() {
            for z in self.outgoing(y, q) {
                add(x, p, y, q, z, r)?;
            }
        }
        let Fact(y, q, z) = fact;
        for &(p, x) in self.to.get(&y).into_iter().flatten() {
            for r in self.outgoing(p, q) {
                add(x, p, y, q, z, r)?;
            }
        }
        let Fact(p, q, r) = fact;
        for &(x, y) in self.label.get(&p).into_iter().flatten() {
            for z in self.outgoing(y, q) {
                add(x, p, y, q, z, r)?;
            }
        }
        Ok(found)
    }

    // Find an alternative starting only from facts still known to be grounded.
    fn alternative(&self, Fact(x, r, z): Fact, work: &mut u64) -> Option<Proof> {
        for &(q, p) in self.to.get(&r).into_iter().flatten() {
            for y in self.outgoing(x, p) {
                *work += 1;
                if self.contains(Fact(y, q, z)) {
                    return Some([Fact(x, p, y), Fact(y, q, z), Fact(p, q, r)]);
                }
            }
        }
        None
    }

    pub(super) fn revise(
        &mut self,
        removed: &BTreeSet<Fact>,
        added: &BTreeSet<Fact>,
        work: &mut u64,
    ) -> Result<BTreeSet<Fact>, LoError> {
        let mut pending = VecDeque::new();
        let mut changed = BTreeSet::new();
        for fact in removed {
            let count = self.roots.get_mut(fact).expect("slot has a root");
            *count -= 1;
            if *count == 0 {
                self.roots.remove(fact);
                pending.push_back(*fact);
            }
        }
        while let Some(fact @ Fact(x, p, y)) = pending.pop_front() {
            if !self.contains(fact) {
                continue;
            }
            *work += 1;
            self.forget_proof(fact);
            if let Some(dependents) = self.users.remove(&fact) {
                pending.extend(dependents);
            }
            erase(&mut self.from, x, (p, y));
            erase(&mut self.label, p, (x, y));
            erase(&mut self.to, y, (p, x));
            toggle(&mut changed, fact);
        }

        let invalidated = changed.clone();
        for &fact in added {
            *self.roots.entry(fact).or_default() += 1;
            self.forget_proof(fact);
            self.install(fact, None, &mut changed, &mut pending)?;
        }
        for fact in invalidated {
            if !self.contains(fact) {
                if let Some(proof) = self.alternative(fact, work) {
                    self.install(fact, Some(proof), &mut changed, &mut pending)?;
                }
            }
        }
        while let Some(fact) = pending.pop_front() {
            *work += 1;
            for (out, proof) in self.consequences(fact, work)? {
                self.install(out, Some(proof), &mut changed, &mut pending)?;
            }
        }
        Ok(changed)
    }
}
