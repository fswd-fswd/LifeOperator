//! Give a new local transducer a past without running its suppliers a second time.
//! Old inputs enter a fresh Space. Only the new unit's cell values cross back.
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use lo_core::{CellId, Value};
use lo_ir::{ClosedLoopActionIr, IrOp, OpGraph, RuleStmt};
use lo_kernel::ActReceipt;

use crate::blueprint::{Parser, Tok};
use crate::{SpaceSession, UnitMountReport};

mod discovery;
mod measure;
mod receiver;
pub use discovery::Discovery;

type Ports = BTreeMap<String, CellId>;
type State = BTreeMap<String, Value>;

// Do not turn a past relay address, field handle or nested authority into a present one.
fn portable(v: &Value) -> bool {
    matches!(
        v,
        Value::ExactInt(_) | Value::Bool(_) | Value::Text(_) | Value::Relation(_)
    ) || matches!(v, Value::Float(n) if n.is_finite())
}

// The installed state must be sufficient for the very next event. No lagged
// reads, internal trigger cycles, delayed effects or accesses to old receivers.
fn local_rules(stmts: &[RuleStmt], owned: &[CellId]) -> Result<(), String> {
    fn current(g: &OpGraph) -> bool {
        !g.nodes
            .iter()
            .any(|n| matches!(n, IrOp::Input(c) if c.lag != 0))
    }
    for stmt in stmts {
        match stmt {
            RuleStmt::SetCell { target, expr } if owned.contains(target) && current(expr) => {}
            RuleStmt::If {
                cond,
                then_branch,
                else_branch,
            } if current(cond) => {
                local_rules(then_branch, owned)?;
                local_rules(else_branch, owned)?;
            }
            _ => return Err("adopt allows only current reads, local set and if".into()),
        }
    }
    Ok(())
}

struct Trial {
    state: State,
    report: UnitMountReport,
}

impl SpaceSession {
    pub(crate) fn parse_adoption(
        &mut self,
        p: &mut Parser,
        base: Option<&Path>,
        discoveries: &mut Vec<Discovery>,
    ) -> Result<UnitMountReport, String> {
        let file = base.unwrap_or(Path::new(".")).join(p.expect_str()?);
        let src = std::fs::read_to_string(&file).map_err(|e| format!("{}: {e}", file.display()))?;
        match p.expect_ident()?.as_str() {
            "find" => {
                let (ports, trial, proof) = self.discover_observer(&src, p)?;
                let installed = self.install_observer(&src, &file, ports, trial)?;
                discoveries.push(proof);
                return Ok(installed);
            }
            "using" => {}
            _ => return Err("expected using [inputs] or find [roles]".into()),
        }
        let names = p.parse_ident_list()?;
        let init = if matches!(p.peek(), Some(Tok::Ident(s)) if s == "init") {
            p.next()?;
            Some(p.expect_ident()?)
        } else {
            None
        };
        let mut ports = Ports::new();
        for name in names {
            let id = *self
                .cells
                .get(&name)
                .ok_or_else(|| format!("unknown public input {name}"))?;
            if ports.insert(name, id).is_some() {
                return Err("duplicate input".into());
            }
        }
        let trial = self.try_observer(&src, &ports, init.as_deref())?;
        self.install_observer(&src, &file, ports, trial)
    }

    fn install_observer(
        &mut self,
        src: &str,
        file: &Path,
        ports: Ports,
        trial: Trial,
    ) -> Result<UnitMountReport, String> {
        let r = trial.report;
        self.check_new_names(&r)?;
        self.mount_scoped(
            src,
            Some(file.display().to_string()),
            ports,
            Some(&trial.state),
        )
    }

    fn check_new_names(&self, r: &UnitMountReport) -> Result<(), String> {
        if self.units.contains_key(&r.unit_name)
            || r.public_cells.iter().any(|n| self.cells.contains_key(n))
            || r.act_ports.iter().any(|n| self.act_ports.contains_key(n))
            || r.observe_ports
                .iter()
                .any(|n| self.observe_ports.contains_key(n))
        {
            return Err("new unit would hide an existing public name".into());
        }
        Ok(())
    }

    fn try_observer(&self, src: &str, ports: &Ports, init: Option<&str>) -> Result<Trial, String> {
        if ports.is_empty() {
            return Err("no input for adoption".into());
        }
        let fiber = &self.space.fibers[&self.fiber];
        let private = self.space.all_private_cells();
        let mut local = SpaceSession::new("observer");
        let mut events = BTreeMap::new();
        let mut initial_epochs = BTreeSet::new();
        for (name, &id) in ports {
            let spec = &self.space.cells[&id];
            if spec.sealed || private.contains(&id) || !fiber.charter.facet.can_observe_cell(id) {
                return Err("input is not public".into());
            }
            let tr = fiber.traces.get(&id).ok_or("missing input trace")?;
            // Old snapshots have no dropped-count bit. Even an exactly full
            // ring could have lost its first sample. Do not guess.
            if tr.is_empty() || tr.len() >= tr.max_history || tr.retention_window_ms.is_some() {
                return Err(format!("cannot establish the start of {name}"));
            }
            let input = local
                .space
                .register_cell(name, false, 16)
                .map_err(|e| e.to_string())?;
            local.cells.insert(name.clone(), input);
            let mut previous = 0;
            for (lag, sample) in tr.samples.iter().enumerate().rev() {
                let cone = &sample.provenance;
                let epoch = cone.epoch;
                if epoch <= previous
                    || epoch > fiber.epoch
                    || !cone.active_operators.is_empty()
                    || cone.origin_cells.len() != 1
                    || !cone.origin_cells.contains(&id)
                {
                    return Err("input has no ordered direct writes".into());
                }
                let value = self
                    .space
                    .read_cell_lag(self.root_caller, self.fiber, id, lag)
                    .map_err(|e| e.to_string())?;
                if !portable(&value) {
                    return Err(format!("nonportable input {name}"));
                }
                if previous == 0 {
                    if !initial_epochs.insert(epoch) {
                        return Err("duplicate input epoch".into());
                    }
                    local
                        .space
                        .inject(local.root_caller, local.fiber, input, value, 0.0)
                        .map_err(|e| e.to_string())?;
                } else if events.insert(epoch, (input, value)).is_some() {
                    return Err("duplicate write epoch".into());
                }
                previous = epoch;
            }
        }
        if let Some((&first, _)) = events.first_key_value() {
            if initial_epochs.iter().any(|&t| t >= first) {
                return Err("inputs lack a common initialization".into());
            }
        }

        let inputs: Vec<_> = local.cells.values().copied().collect();
        let report = local.mount_source(src, None, Some(&State::new()))?;
        let unit = &local.space.units[&report.unit_id];
        if unit.signal_triggers.is_empty() {
            return Err("expected an on_signal observer".into());
        }
        for trigger in &unit.signal_triggers {
            if !inputs.contains(&trigger.watch_cell) {
                return Err("only imports can trigger an observer".into());
            }
            local_rules(&trigger.program, &unit.owned_cells)?;
        }
        for id in &unit.act_ports {
            let act = &local.space.act_ports[id];
            if act.delivery_delay_ms != 0.0 || act.effect_contract.is_some() {
                return Err("observer actions cannot delay or carry effect contracts".into());
            }
            let ClosedLoopActionIr::RuleProgram { stmts } = &act.body else {
                return Err("observer actions must be local rules".into());
            };
            local_rules(stmts, &unit.owned_cells)?;
        }
        let owned = unit.owned_cells.clone();
        if let Some(act) = init {
            let id = *local
                .act_ports
                .get(act)
                .ok_or_else(|| format!("missing initializer {act}"))?;
            let receipt = local
                .space
                .invoke_act_port(local.root_caller, local.fiber, id, Value::ExactInt(0))
                .map_err(|e| e.to_string())?;
            if !matches!(receipt, ActReceipt::Accepted { .. }) {
                return Err("initializer refused".into());
            }
        }
        // Synchronous delivery in an isolated fiber. Epoch orders same-tick
        // writes. No source program, live queue, clock or old action is copied.
        let now = local.space.fibers[&local.fiber].clock_ms;
        for (input, value) in events.into_values() {
            local
                .space
                .schedule_delayed_signal(local.fiber, report.unit_id, input, value, 0.0, None, None)
                .map_err(|e| e.to_string())?;
            local
                .space
                .advance_until(local.fiber, now)
                .map_err(|e| e.to_string())?;
        }
        let mut state = State::new();
        for id in owned {
            let value = local
                .space
                .read_cell(local.root_caller, local.fiber, id)
                .map_err(|e| e.to_string())?;
            if !portable(&value) {
                return Err("nonportable observer state".into());
            }
            state.insert(local.space.cells[&id].name.clone(), value);
        }
        Ok(Trial { state, report })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_unselected_branch_cannot_send_or_change_its_supplier() {
        let mut s = SpaceSession::new("test");
        s.mount_unit_str("unit Source { cell x : Int = 0 }", None)
            .unwrap();
        let before = s.space.save_snapshot_json().unwrap();
        for rule in [
            "set x = 1",
            "emit output = 1 after 2ms",
            "set output = x[1]",
            "open_field output",
        ] {
            let code=format!("unit Trial {{ cell output : Int = 0 on_signal x {{ if arg == 99 {{ {rule} }} }} }}");
            let result = s.try_observer(&code, &s.cells, None);
            assert!(
                matches!(result,Err(e) if e.contains("only current reads")),
                "{rule}"
            );
        }
        assert_eq!(before, s.space.save_snapshot_json().unwrap());
    }

    #[test]
    fn commit_order_survives_equal_timestamps_and_repeated_values() {
        let mut s = SpaceSession::new("test");
        s.mount_unit_str(
            "unit Source { cell tick : Int = 0 cell z : Int = 0 act send {
            set z = 7 set tick = 1 set z = 8 set tick = 1 set z = 9
        } }",
            None,
        )
        .unwrap();
        s.execute_session_str("session test { invoke_act send by root arg = 0 }", None)
            .unwrap();
        let code =
            "unit New { cell output : Int = 0 on_signal tick { set output = output * 10 + z } }";
        let got = s.try_observer(code, &s.cells, None).unwrap();
        assert_eq!(got.state["output"], Value::ExactInt(78));
        let fiber = s.space.fibers.get_mut(&s.fiber).unwrap();
        let tr = fiber.traces.get_mut(&s.cells["tick"]).unwrap();
        tr.retention_window_ms = Some(100.);
        assert!(s.try_observer(code, &s.cells, None).is_err());
    }
}
