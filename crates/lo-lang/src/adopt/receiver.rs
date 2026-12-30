//! Try a newly written client against published receivers. Both worlds
//! start at the same cut. No speculative values or effects are committed.
use super::discovery::{accepted, predicate, Discovery};
use super::measure::Measurement;
use super::{portable, Parser, Ports, SpaceSession, State, Tok, Trial, UnitMountReport};
use lo_core::{CellId, Value};
use lo_kernel::ActReceipt;
use std::path::Path;

struct Request {
    role: String,
    action: String,
    arg: Value,
    duration: f64,
    measure: Option<String>,
}

impl Request {
    fn parse(p: &mut Parser) -> Result<Self, String> {
        p.expect(&Tok::LBracket)?;
        let role = p.expect_ident()?;
        p.expect(&Tok::Colon)?;
        p.expect(&Tok::Ident("Relay".into()))?;
        p.expect(&Tok::RBracket)?;
        p.expect(&Tok::Ident("try".into()))?;
        let action = p.expect_ident()?;
        p.expect(&Tok::LParen)?;
        let arg = p.parse_value_lit()?;
        p.expect(&Tok::RParen)?;
        p.expect(&Tok::Ident("advance_ms".into()))?;
        let (duration, _) = p.parse_signed_number()?;
        if !duration.is_finite() || duration <= 0.0 || duration > 60_000.0 {
            return Err("expected a trial duration in (0, 60000] ms".into());
        }
        let measure = if matches!(p.peek(), Some(Tok::Ident(s)) if s == "measure") {
            p.next()?;
            Some(p.expect_ident()?)
        } else {
            None
        };
        p.expect(&Tok::Ident("where".into()))?;
        Ok(Self {
            role,
            action,
            arg,
            duration,
            measure,
        })
    }

    fn run(&self, s: &mut SpaceSession, report: UnitMountReport) -> Result<Trial, String> {
        if !report.act_ports.contains(&self.action) {
            return Err("try must invoke the new client's own action".into());
        }
        let receipt = s
            .space
            .invoke_act_port(
                s.root_caller,
                s.fiber,
                s.act_ports[&self.action],
                self.arg.clone(),
            )
            .map_err(|e| e.to_string())?;
        if !matches!(receipt, ActReceipt::Accepted { .. }) {
            return Err("client trial refused".into());
        }
        let start = s.space.fibers[&s.fiber].clock_ms;
        s.space
            .advance_until(s.fiber, start + self.duration)
            .map_err(|e| e.to_string())?;
        let mut state = State::new();
        for name in &report.public_cells {
            let value = s
                .space
                .read_cell(s.root_caller, s.fiber, s.cells[name])
                .map_err(|e| e.to_string())?;
            if !portable(&value) {
                return Err("client trial requires portable public outputs".into());
            }
            state.insert(name.clone(), value);
        }
        Ok(Trial { report, state })
    }
}

impl SpaceSession {
    pub(super) fn visible_input(&self, id: CellId) -> bool {
        let spec = &self.space.cells[&id];
        !spec.sealed
            && self.space.fibers[&self.fiber]
                .charter
                .facet
                .can_observe_cell(id)
            && self.cells.get(&spec.name) == Some(&id)
    }

    pub(crate) fn find_receiver(
        &mut self,
        path: &Path,
        imports: Vec<String>,
        p: &mut Parser,
    ) -> Result<(UnitMountReport, Discovery, Option<String>), String> {
        let req = Request::parse(p)?;
        let src = std::fs::read_to_string(path)
            .map_err(|e| format!("failed to read `{}`: {e}", path.display()))?;
        let mut ports = Ports::new();
        for name in imports {
            let id = *self.cells.get(&name).ok_or("unknown client input")?;
            if !self.visible_input(id) || name == req.role || ports.insert(name, id).is_some() {
                return Err("expected distinct visible client inputs".into());
            }
        }
        let fiber = &self.space.fibers[&self.fiber];
        if !fiber.pending_messages.is_empty() {
            return Err("receiver trials require an empty message queue".into());
        }
        let mut meter = req
            .measure
            .as_ref()
            .map(|n| Measurement::new(n, self))
            .transpose()?;
        let mut test = None;
        let mut winner: Option<(CellId, Discovery)> = None;
        let mut trials = 0;
        let mut unavailable = 0;
        for unit in self.space.units.values().filter(|u| u.active) {
            for &cell in &unit.owned_cells {
                if unit.private_cells.contains(&cell)
                    || !self.visible_input(cell)
                    || ports.values().any(|&other| other == cell)
                {
                    continue;
                }
                let value = self
                    .space
                    .read_cell(self.root_caller, self.fiber, cell)
                    .map_err(|e| e.to_string())?;
                let Value::Relay { fiber: origin, id } = value else {
                    continue;
                };
                if origin != self.fiber {
                    unavailable += 1;
                    continue;
                }
                let Some(silent) = fiber.relays.with_silent_receiver(id) else {
                    unavailable += 1;
                    continue;
                };
                trials += 1;
                if trials > 64 {
                    return Err("receiver trial budget exhausted, uniqueness unknown".into());
                }
                let mut binding = ports.clone();
                binding.insert(req.role.clone(), cell);
                let mut active = self.copy_for_trial();
                let report =
                    active.mount_scoped(&src, Some(path.display().to_string()), binding, None)?;
                self.check_new_names(&report)?;
                if let Some(m) = &meter {
                    m.install(&mut active)?;
                }
                let mut control = active.copy_for_trial();
                control.space.fibers.get_mut(&self.fiber).unwrap().relays = silent;
                let observed = req.run(&mut active, report.clone())?;
                let muted = req.run(&mut control, report)?;
                if let Some(m) = &mut meter {
                    m.compare(&active, &control)?;
                }
                if test.is_none() {
                    test = Some(predicate(p, &observed)?);
                }
                let cond = test.as_ref().unwrap();
                if !accepted(cond, &observed)? || accepted(cond, &muted)? {
                    continue;
                }
                let d = Discovery {
                    observer: observed.report.unit_name,
                    provider: unit.name.clone(),
                    inputs: [(req.role.clone(), self.space.cells[&cell].name.clone())].into(),
                    trials: 0,
                    unavailable: 0,
                    counters: Default::default(),
                };
                if let Some((_, first)) = &winner {
                    return Err(format!(
                        "ambiguous receivers: {:?} and {:?}, nothing installed",
                        first.inputs, d.inputs
                    ));
                }
                winner = Some((cell, d));
            }
        }
        let (id, mut d) =
            winner.ok_or_else(|| format!("no matching receiver after {trials} paired trials"))?;
        d.trials = trials;
        d.unavailable = unavailable;
        ports.insert(req.role, id);
        if let Some(mut m) = meter {
            m.reduce()?;
            let mut committed = self.copy_for_trial();
            let report =
                committed.mount_scoped(&src, Some(path.display().to_string()), ports, None)?;
            m.install(&mut committed)?;
            d.counters = m
                .inputs
                .iter()
                .enumerate()
                .map(|(i, id)| (m.counter(i), self.space.cells[id].name.clone()))
                .collect();
            self.commit_trial(committed);
            return Ok((report, d, Some(m.name)));
        }
        let installed = self.mount_scoped(&src, Some(path.display().to_string()), ports, None)?;
        Ok((installed, d, None))
    }
}
