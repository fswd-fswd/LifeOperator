//! Bind local names by testing the observer itself. Names, ids and values
//! from the provider never enter the predicate's namespace.
use super::{Ports, SpaceSession, Trial};
use crate::blueprint::{Parser, Tok};
use lo_core::{CellId, ProvenanceCone, Rights, TemporalTrace, Value};
use lo_ir::{CoordRef, IrEnv, IrOp, OpGraph};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

const MAX_ROLES: usize = 8;
const MAX_EXTENSIONS: usize = 4096;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Discovery {
    pub observer: String,
    pub provider: String,
    pub inputs: BTreeMap<String, String>,
    pub trials: usize,
    pub unavailable: usize,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub counters: BTreeMap<String, String>,
}

struct Role {
    name: String,
    kind: String,
    domain: Option<Vec<Value>>,
}

fn kind(v: &Value) -> Option<&'static str> {
    match v {
        Value::ExactInt(_) => Some("Int"),
        Value::Bool(_) => Some("Bool"),
        Value::Relation(_) => Some("Relation"),
        Value::Text(_) => Some("Text"),
        Value::Float(n) if n.is_finite() => Some("Float"),
        _ => None,
    }
}

impl Role {
    fn parse(p: &mut Parser) -> Result<Vec<Self>, String> {
        p.expect(&Tok::LBracket)?;
        let mut roles = Vec::new();
        let mut seen = BTreeSet::new();
        while !matches!(p.peek(), Some(Tok::RBracket)) {
            let name = p.expect_ident()?;
            if !seen.insert(name.clone()) {
                return Err("duplicate role".into());
            }
            p.expect(&Tok::Colon)?;
            let ty = p.expect_ident()?;
            if !matches!(ty.as_str(), "Int" | "Relation" | "Float" | "Bool" | "Text") {
                return Err(format!("unknown input type {ty}"));
            }
            let domain = if matches!(p.peek(),Some(Tok::Ident(s)) if s=="in") {
                p.next()?;
                let values = p.parse_value_list()?;
                if values.is_empty() || values.iter().any(|v| kind(v) != Some(ty.as_str())) {
                    return Err(format!("expected a nonempty list of {ty}"));
                }
                Some(values)
            } else {
                None
            };
            roles.push(Self {
                name,
                kind: ty,
                domain,
            });
            if matches!(p.peek(), Some(Tok::Comma)) {
                p.next()?;
            }
        }
        p.expect(&Tok::RBracket)?;
        if roles.is_empty() || roles.len() > MAX_ROLES {
            return Err(format!("find needs 1..={MAX_ROLES} roles"));
        }
        Ok(roles)
    }

    fn accepts(&self, tr: &TemporalTrace) -> bool {
        if tr
            .samples
            .iter()
            .any(|s| kind(&s.value) != Some(self.kind.as_str()))
        {
            return false;
        }
        // The declaration's initial value is a baseline, not an emitted signal.
        match &self.domain {
            None => true,
            Some(domain) => {
                tr.len() > 1
                    && tr
                        .samples
                        .iter()
                        .take(tr.len() - 1)
                        .all(|x| domain.contains(&x.value))
            }
        }
    }
}

struct Outputs<'a>(Vec<&'a Value>);

impl IrEnv for Outputs<'_> {
    fn read_coord(&self, c: CoordRef) -> (Value, ProvenanceCone) {
        (self.0[c.cell.0 as usize].clone(), ProvenanceCone::default())
    }
}

// Resolve only the new author's public results, without publishing any
// speculative unit. This uses the ordinary .lo expression compiler and IR.
pub(super) fn predicate(p: &mut Parser, t: &Trial) -> Result<OpGraph, String> {
    let outputs = t
        .report
        .public_cells
        .iter()
        .enumerate()
        .map(|(i, n)| (n.clone(), CellId(i as u32)))
        .collect();
    let mut g = OpGraph::new("accept");
    let mut tests = vec![p.parse_cond_or_expr(&mut g, &outputs)?];
    while matches!(p.peek(),Some(Tok::Ident(s)) if s=="and") {
        p.next()?;
        tests.push(p.parse_cond_or_expr(&mut g, &outputs)?);
    }
    if g.nodes
        .iter()
        .any(|n| matches!(n, IrOp::Arg) || matches!(n,IrOp::Input(c) if c.lag!=0))
    {
        return Err("where may read only current public observer results".into());
    }
    g.set_outputs(tests);
    Ok(g)
}

pub(super) fn accepted(g: &OpGraph, t: &Trial) -> Result<bool, String> {
    let view = Outputs(t.report.public_cells.iter().map(|n| &t.state[n]).collect());
    let (tests, _, _) = g.eval(&view, None).map_err(|e| e.to_string())?;
    let mut ok = true;
    for test in tests {
        ok &= match test {
            Value::Bool(b) => b,
            Value::ExactInt(n) => n != 0,
            Value::Float(n) if n.is_finite() => n.abs() > 1e-12,
            _ => return Err("expected a truth value in where".into()),
        };
    }
    Ok(ok)
}

type Candidates<'a> = Vec<(&'a str, Vec<CellId>)>;

// Most selective role first. Never form a global product or silently
// select the first match when the search budget runs out.
fn bindings(mut roles: Candidates<'_>, left: &mut usize) -> Result<Vec<Ports>, String> {
    if roles.iter().any(|(_, ids)| ids.is_empty()) {
        return Ok(vec![]);
    }
    roles.sort_by_key(|(_, ids)| ids.len());
    let mut partial = vec![Ports::new()];
    for (role, ids) in roles {
        let mut next = Vec::new();
        for prev in partial {
            for &id in &ids {
                *left = left
                    .checked_sub(1)
                    .ok_or("binding budget exhausted, uniqueness unknown")?;
                if prev.values().any(|&used| used == id) {
                    continue;
                }
                let mut b = prev.clone();
                b.insert(role.into(), id);
                next.push(b);
            }
        }
        partial = next;
    }
    Ok(partial)
}

impl SpaceSession {
    pub(super) fn discover_observer(
        &self,
        src: &str,
        p: &mut Parser,
    ) -> Result<(Ports, Trial, Discovery), String> {
        let roles = Role::parse(p)?;
        let init = if matches!(p.peek(),Some(Tok::Ident(s)) if s=="init") {
            p.next()?;
            Some(p.expect_ident()?)
        } else {
            None
        };
        if p.expect_ident()? != "where" {
            return Err("find requires a where predicate".into());
        }
        let f = &self.space.fibers[&self.fiber];
        if !f.charter.rights.contains(Rights::OBSERVE) {
            return Err("observation denied".into());
        }
        let mut left = MAX_EXTENSIONS;
        let mut test = None;
        let mut count = 0;
        let mut unavailable = 0;
        let mut winner: Option<(Ports, Trial, Discovery)> = None;
        for unit in self.space.units.values().filter(|u| u.active) {
            let mut candidates: Candidates = roles
                .iter()
                .map(|r| (r.name.as_str(), Vec::new()))
                .collect();
            for &id in &unit.owned_cells {
                let spec = &self.space.cells[&id];
                if unit.private_cells.contains(&id)
                    || spec.sealed
                    || !f.charter.facet.can_observe_cell(id)
                    || self.cells.get(&spec.name) != Some(&id)
                {
                    continue;
                }
                let Some(tr) = f.traces.get(&id) else {
                    unavailable += 1;
                    continue;
                };
                if tr.is_empty() || tr.samples.iter().any(|s| !super::portable(&s.value)) {
                    continue;
                }
                if tr.len() >= tr.max_history || tr.retention_window_ms.is_some() {
                    unavailable += 1;
                    continue;
                }
                for (i, r) in roles.iter().enumerate() {
                    if r.accepts(tr) {
                        candidates[i].1.push(id);
                    }
                }
            }
            for ports in bindings(candidates, &mut left)? {
                count += 1;
                let t = self.try_observer(src, &ports, init.as_deref())?;
                if test.is_none() {
                    test = Some(predicate(p, &t)?);
                }
                if !accepted(test.as_ref().unwrap(), &t)? {
                    continue;
                }
                let d = Discovery {
                    provider: unit.name.clone(),
                    observer: t.report.unit_name.clone(),
                    inputs: ports
                        .iter()
                        .map(|(n, id)| (n.clone(), self.space.cells[id].name.clone()))
                        .collect(),
                    trials: 0,
                    unavailable: 0,
                    counters: BTreeMap::new(),
                };
                if let Some((_, _, first)) = &winner {
                    return Err(format!(
                        "ambiguous observer inputs: {} {:?} and {} {:?}; nothing installed",
                        first.provider, first.inputs, d.provider, d.inputs
                    ));
                }
                winner = Some((ports, t, d));
            }
        }
        let (ports, t, mut d) = winner.ok_or_else(|| {
            format!("no matching complete input group ({count} trials, {unavailable} unavailable public inputs)")
        })?;
        d.trials = count;
        d.unavailable = unavailable;
        Ok((ports, t, d))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cannot_claim_uniqueness_on_an_incomplete_search() {
        let inputs = vec![("x", vec![CellId(1), CellId(2)])];
        let mut budget = 1;
        assert!(bindings(inputs, &mut budget)
            .unwrap_err()
            .contains("uniqueness unknown"));
        let shared = vec![("x", vec![CellId(1)]), ("y", vec![CellId(1)])];
        let mut budget = 10;
        assert!(bindings(shared, &mut budget).unwrap().is_empty());
    }
}
