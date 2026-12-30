//! Construct an ordinary live observer from contrasts between paired trials.
//! Neither the winner nor the client predicate enters the projection.
use super::{Ports, SpaceSession};
use lo_core::CellId;
use std::collections::BTreeSet;

pub(super) struct Measurement {
    pub name: String,
    pub inputs: Vec<CellId>,
    rows: Vec<Vec<i128>>,
}

impl Measurement {
    // Fix the scope before mounting the client. A probe cannot select the
    // client's own answer, private cells or relay addresses.
    pub fn new(name: &str, s: &SpaceSession) -> Result<Self, String> {
        let mut inputs = BTreeSet::new();
        for unit in s.space.units.values().filter(|u| u.active) {
            for &id in &unit.owned_cells {
                if unit.private_cells.contains(&id) || !s.visible_input(id) {
                    continue;
                }
                let value = s
                    .space
                    .read_cell(s.root_caller, s.fiber, id)
                    .map_err(|e| e.to_string())?;
                if super::portable(&value) {
                    inputs.insert(id);
                }
            }
        }
        if inputs.len() > 128 {
            return Err("measure supports at most 128 public data cells".into());
        }
        Ok(Self {
            name: name.to_string(),
            inputs: inputs.into_iter().collect(),
            rows: Vec::new(),
        })
    }

    pub fn counter(&self, i: usize) -> String {
        format!("{}_{}", self.name, i + 1)
    }

    // The same ordinary on_signal rules measure each trial and future use.
    // Bind by ID. Only compiler-generated aliases enter the source.
    pub fn install(&self, s: &mut SpaceSession) -> Result<(), String> {
        let mut src = format!("unit {} {{\n", self.name);
        let mut ports = Ports::new();
        if s.units.contains_key(&self.name) {
            return Err("measurement would hide an existing unit".into());
        }
        for (i, &id) in self.inputs.iter().enumerate() {
            let out = self.counter(i);
            if s.cells.contains_key(&out) {
                return Err(format!("measurement would hide {out}"));
            }
            let pin = format!("{}_input_{i}", self.name);
            src.push_str(&format!(
                "cell {out} : Int = 0\non_signal {pin} {{ set {out} = {out} + 1 }}\n"
            ));
            ports.insert(pin, id);
        }
        src.push('}');
        s.mount_scoped(&src, None, ports, None)?;
        Ok(())
    }

    pub fn compare(&mut self, live: &SpaceSession, silent: &SpaceSession) -> Result<(), String> {
        let mut row = Vec::new();
        for i in 0..self.inputs.len() {
            let name = self.counter(i);
            let count = |s: &SpaceSession| {
                s.space
                    .read_cell(s.root_caller, s.fiber, s.cells[&name])
                    .map_err(|e| e.to_string())?
                    .as_exact_int()
                    .ok_or_else(|| "expected an integer counter".to_string())
            };
            row.push(i128::from(count(live)?) - i128::from(count(silent)?));
        }
        self.rows.push(row);
        Ok(())
    }

    // Remove a column only if no two different observed rows merge.
    // Equal class counts suffice because deletion can only coarsen a partition.
    // Reverse deletion favors earlier cell IDs. The result is irredundant,
    // with no claim of minimum size or sufficiency for unseen interventions.
    pub fn reduce(&mut self) -> Result<(), String> {
        let classes = self.rows.iter().collect::<BTreeSet<_>>().len();
        if classes < 2 {
            return Err("no contrasting public activity across receiver trials".into());
        }
        for j in (0..self.inputs.len()).rev() {
            let reduced: BTreeSet<_> = self
                .rows
                .iter()
                .map(|row| (&row[..j], &row[j + 1..]))
                .collect();
            if reduced.len() == classes {
                self.inputs.remove(j);
                for row in &mut self.rows {
                    row.remove(j);
                }
            }
        }
        self.rows.clear();
        Ok(())
    }
}
