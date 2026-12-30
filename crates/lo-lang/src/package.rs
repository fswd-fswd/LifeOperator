//! Modular `.lo` `unit` package compiler and live multi-package encounter `session` executor.
//!
//! Compiles general domain-agnostic `.lo` `Unit` state machines (`cell`, `private cell`, `promise`,
//! `promise_responsiveness`, `operator`, `on_signal`, `observe`, and `act` with `set / emit / if /
//! hesitate_if / invoke follow / invoke pin / repeat`, as well as frozen `.lo` organs exported by
//! `lifeop freeze`) directly into `lo-ir` & `lo-kernel::Space`.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use lo_constructors::{
    grow_copresence_calibrated_organ, grow_developmental_circuit, grow_junction_circuits,
    grow_parsimony_circuit, grow_tap_exaptation_circuit, CoPresenceConstructor,
    DevelopmentalConstructor, ParsimonyConstructor, SynthesisBudget, SynthesisReport,
    TapExaptationConstructor,
};
use lo_core::{
    values_agree, ActPortId, BudId, CallerId, CellId, Charter, FiberId, JunctionId, LoError,
    ObservePortId, Rights, UnitId, Value,
};
use lo_ir::{
    BindingPolicy, ClosedLoopActionIr, EffectContract, OpGraph, ReactiveObserveIr, RuleStmt,
    SemanticAnchor, SignalTrigger,
};
use lo_kernel::{
    ActReceipt, BudPromoteOutcome, ContactCoupling, Maturity, OperatorBody, Space, SpaceSnapshot,
    UnitOrigin,
};
use serde::{Deserialize, Serialize};

use crate::blueprint::{tokenize, Parser, Tok};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct UnitMountReport {
    pub unit_id: UnitId,
    pub unit_name: String,
    pub owner_name: String,
    pub public_cells: Vec<String>,
    pub private_cells: Vec<String>,
    pub observe_ports: Vec<String>,
    pub act_ports: Vec<String>,
    pub signal_triggers: usize,
    pub promises: usize,
    pub responsiveness_promises: usize,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SessionRunReport {
    pub session_name: String,
    pub units_mounted: Vec<String>,
    pub junctions_formed: Vec<String>,
    pub constructor_reports: Vec<(String, SynthesisReport)>,
    pub actions_invoked: usize,
    pub snapshots_taken: usize,
    pub assertions_passed: usize,
    pub public_cell_snapshot: BTreeMap<String, Value>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub discoveries: Vec<crate::Discovery>,
}

pub struct SpaceSession {
    pub space: Space,
    pub fiber: FiberId,
    pub root_caller: CallerId,
    next_caller_id: u32,
    pub callers: BTreeMap<String, CallerId>,
    pub cells: BTreeMap<String, CellId>,
    pub units: BTreeMap<String, UnitId>,
    pub act_ports: BTreeMap<String, ActPortId>,
    pub observe_ports: BTreeMap<String, ObservePortId>,
    pub junctions: BTreeMap<String, JunctionId>,
    pub buds: BTreeMap<String, BudId>,
    pub checkpoints: BTreeMap<String, SpaceSnapshot>,
}

impl SpaceSession {
    pub fn new(name: &str) -> Self {
        let root = CallerId(1);
        let mut space = Space::new(name, Charter::root(root));
        let fiber = space.open_fiber(root, Charter::root(root));
        let mut callers = BTreeMap::new();
        callers.insert("root".into(), root);
        Self {
            space,
            fiber,
            root_caller: root,
            next_caller_id: 10,
            callers,
            cells: BTreeMap::new(),
            units: BTreeMap::new(),
            act_ports: BTreeMap::new(),
            observe_ports: BTreeMap::new(),
            junctions: BTreeMap::new(),
            buds: BTreeMap::new(),
            checkpoints: BTreeMap::new(),
        }
    }

    /// Open a trusted single-fiber image made by a .lo session. Snapshots
    /// contain the machine, not the terminal's caller aliases or checkpoints.
    pub fn open_image(path: &Path) -> Result<Self, String> {
        let raw = std::fs::read_to_string(path)
            .map_err(|e| format!("failed to read snapshot `{}`: {e}", path.display()))?;
        let mut session = Self::new("live_session");
        session.space = Space::load_snapshot_json(&raw).map_err(|e| format!("{e:?}"))?;
        if session.space.fibers.len() != 1
            || session.space.charter.owner != session.root_caller
            || !session
                .space
                .caller_charters
                .contains_key(&session.root_caller)
        {
            return Err("expected a single-fiber .lo session image with a root caller".into());
        }
        session.rebuild_indices_from_space();
        Ok(session)
    }

    /// Commit a guest session to this machine only if the entire file
    /// succeeds. Filesystem effects such as save_snapshot are external.
    pub fn load_extension(&mut self, path: &Path) -> Result<SessionRunReport, String> {
        let src = std::fs::read_to_string(path)
            .map_err(|e| format!("failed to read `{}`: {e}", path.display()))?;
        let mut trial = self.copy_for_trial();
        let report = trial.run_session(&src, path.parent(), false)?;
        self.commit_trial(trial);
        Ok(report)
    }

    /// Publish staged units and session aliases together. The live host's
    /// boundary devices and execution guards do not belong to the snapshot.
    pub(crate) fn commit_trial(&mut self, mut trial: Self) {
        self.space.restore_checkpoint(trial.space.checkpoint());
        std::mem::swap(&mut self.space, &mut trial.space);
        *self = trial;
    }

    pub(crate) fn copy_for_trial(&self) -> Self {
        Self {
            space: self.space.clone_via_snapshot(),
            fiber: self.fiber,
            root_caller: self.root_caller,
            next_caller_id: self.next_caller_id,
            callers: self.callers.clone(),
            cells: self.cells.clone(),
            units: self.units.clone(),
            act_ports: self.act_ports.clone(),
            observe_ports: self.observe_ports.clone(),
            junctions: self.junctions.clone(),
            buds: self.buds.clone(),
            checkpoints: self.checkpoints.clone(),
        }
    }

    pub fn rebuild_indices_from_space(&mut self) {
        let privates = self.space.all_private_cells();
        self.cells.clear();
        for (&cid, spec) in &self.space.cells {
            if !privates.contains(&cid) {
                self.cells.insert(spec.name.clone(), cid);
            }
        }
        self.units.clear();
        for (&uid, u) in &self.space.units {
            self.units.insert(u.name.clone(), uid);
        }
        self.act_ports.clear();
        for (&aid, ap) in &self.space.act_ports {
            self.act_ports.insert(ap.name.clone(), aid);
        }
        self.observe_ports.clear();
        for (&oid, op) in &self.space.observe_ports {
            self.observe_ports.insert(op.name.clone(), oid);
        }
        self.junctions.clear();
        for (&jid, j) in &self.space.junctions {
            self.junctions.insert(j.name.clone(), jid);
        }
        if !self.space.fibers.contains_key(&self.fiber) {
            if let Some(&fid) = self.space.fibers.keys().next() {
                self.fiber = fid;
            }
        }
    }

    pub fn ensure_caller(&mut self, name: &str, rights: Rights) -> Result<CallerId, String> {
        if let Some(&cid) = self.callers.get(name) {
            return Ok(cid);
        }
        // Old Space snapshots retain caller IDs but not the session's name table.
        // A new author must not replace an existing grant after cold_restore.
        while self
            .space
            .caller_charters
            .contains_key(&CallerId(self.next_caller_id))
        {
            self.next_caller_id = self
                .next_caller_id
                .checked_add(1)
                .ok_or("caller IDs exhausted")?;
        }
        let cid = CallerId(self.next_caller_id);
        self.next_caller_id = self
            .next_caller_id
            .checked_add(1)
            .ok_or("caller IDs exhausted")?;
        self.space
            .grant_caller_charter(self.root_caller, cid, rights, &[])
            .map_err(|e| format!("{e:?}"))?;
        self.callers.insert(name.to_string(), cid);
        Ok(cid)
    }

    pub fn mount_unit_file(&mut self, path: &Path) -> Result<UnitMountReport, String> {
        let src = std::fs::read_to_string(path)
            .map_err(|e| format!("failed to read `{}`: {e}", path.display()))?;
        self.mount_unit_str(&src, Some(path.display().to_string()))
    }

    /// Restrict the imported names for this compilation. The new unit can still
    /// export public names. This is lexical scoping, not an authority sandbox.
    pub fn mount_unit_using(
        &mut self,
        src: &str,
        source_path: Option<String>,
        imports: &[String],
    ) -> Result<UnitMountReport, String> {
        let mut visible = BTreeMap::new();
        for name in imports {
            let id = self
                .cells
                .get(name)
                .ok_or_else(|| format!("unknown or private import `{name}`"))?;
            visible.insert(name.clone(), *id);
        }
        self.mount_scoped(src, source_path, visible, None)
    }

    pub(crate) fn mount_scoped(
        &mut self,
        src: &str,
        source_path: Option<String>,
        visible: BTreeMap<String, CellId>,
        initial: Option<&BTreeMap<String, Value>>,
    ) -> Result<UnitMountReport, String> {
        // Mounting registers cells and ports as it parses. A failed import in a
        // late unit must not leave a partial unit in a running session.
        let prior = self.space.checkpoint();
        let old_units = self.units.clone();
        let old_callers = self.callers.clone();
        let next_id = self.next_caller_id;
        let mut cells = std::mem::replace(&mut self.cells, visible);
        let mut acts = std::mem::take(&mut self.act_ports);
        let mut observations = std::mem::take(&mut self.observe_ports);
        let result = self.mount_source(src, source_path, initial);
        if let Ok(report) = &result {
            // Imported aliases belong to this compilation only.
            self.cells
                .retain(|name, _| report.public_cells.contains(name));
            cells.append(&mut self.cells);
            acts.append(&mut self.act_ports);
            observations.append(&mut self.observe_ports);
        } else {
            self.space.restore_checkpoint(prior);
            self.units = old_units;
            self.callers = old_callers;
            self.next_caller_id = next_id;
        }
        self.cells = cells;
        self.act_ports = acts;
        self.observe_ports = observations;
        result
    }

    fn parse_rule_stmts(
        &self,
        p: &mut Parser,
        visible_cells: &BTreeMap<String, CellId>,
    ) -> Result<Vec<RuleStmt>, String> {
        Self::parse_rule_stmts_with_acts(p, visible_cells, &self.act_ports)
    }

    fn relay_expr(p: &mut Parser, cells: &BTreeMap<String, CellId>) -> Result<OpGraph, String> {
        let mut g = OpGraph::new("relay");
        let out = p.parse_cond_or_expr(&mut g, cells)?;
        g.set_outputs(vec![out]);
        Ok(g)
    }

    fn parse_rule_stmts_with_acts(
        p: &mut Parser,
        visible_cells: &BTreeMap<String, CellId>,
        act_ports: &BTreeMap<String, ActPortId>,
    ) -> Result<Vec<RuleStmt>, String> {
        let mut stmts = Vec::new();
        while !matches!(p.peek(), Some(Tok::RBrace) | None) {
            p.eat_semi_if_present();
            if matches!(p.peek(), Some(Tok::RBrace) | None) {
                break;
            }
            let kw = p.expect_ident()?;
            match kw.as_str() {
                "open_field" | "watch" | "unwatch" => {
                    let name = p.expect_ident()?;
                    let target = *visible_cells
                        .get(&name)
                        .ok_or_else(|| format!("unknown field destination `{name}`"))?;
                    let stmt = match kw.as_str() {
                        "open_field" => RuleStmt::OpenField { target },
                        "unwatch" => RuleStmt::Unwatch { target },
                        _ => {
                            p.expect(&Tok::Eq)?;
                            let field = Self::relay_expr(p, visible_cells)?;
                            let axis = match p.peek() {
                                Some(Tok::Ident(s)) if s == "from" => {
                                    p.next()?;
                                    lo_ir::FieldAxis::From
                                }
                                Some(Tok::Ident(s)) if s == "into" => {
                                    p.next()?;
                                    lo_ir::FieldAxis::Into
                                }
                                _ => lo_ir::FieldAxis::Label,
                            };
                            p.expect(&Tok::LParen)?;
                            let key = Self::relay_expr(p, visible_cells)?;
                            p.expect(&Tok::RParen)?;
                            RuleStmt::Watch {
                                target,
                                field,
                                axis,
                                key,
                            }
                        }
                    };
                    stmts.push(stmt);
                }
                "support" => {
                    let field = Self::relay_expr(p, visible_cells)?;
                    p.expect(&Tok::LParen)?;
                    let slot = Self::relay_expr(p, visible_cells)?;
                    p.expect(&Tok::Comma)?;
                    let label = Self::relay_expr(p, visible_cells)?;
                    p.expect(&Tok::Comma)?;
                    let pairs = Self::relay_expr(p, visible_cells)?;
                    p.expect(&Tok::RParen)?;
                    stmts.push(RuleStmt::Support {
                        field,
                        slot,
                        label,
                        pairs,
                    });
                }
                "form" => {
                    let dest = p.expect_ident()?;
                    let target = *visible_cells
                        .get(&dest)
                        .ok_or_else(|| format!("unknown relay destination `{dest}`"))?;
                    let once = matches!(p.peek(), Some(Tok::Ident(s)) if s == "once");
                    if once {
                        p.next()?;
                    }
                    p.expect(&Tok::LParen)?;
                    let mut fields = vec!["arg".to_string(), "reply".to_string()];
                    let mut captures = Vec::new();
                    while !matches!(p.peek(), Some(Tok::RParen)) {
                        let key = p.expect_ident()?;
                        if fields.contains(&key)
                            || visible_cells.contains_key(&key)
                            || matches!(key.as_str(), "true" | "false")
                        {
                            return Err(format!("duplicate or reserved relay capture `{key}`"));
                        }
                        p.expect(&Tok::Eq)?;
                        captures.push((key.clone(), Self::relay_expr(p, visible_cells)?));
                        fields.push(key);
                        if !matches!(p.peek(), Some(Tok::RParen)) {
                            p.expect(&Tok::Comma)?;
                        }
                    }
                    p.expect(&Tok::RParen)?;
                    p.expect(&Tok::LBrace)?;
                    // Nested receivers inherit only values explicitly captured here.
                    let parent = std::mem::replace(&mut p.relay_fields, fields);
                    let body = Self::parse_rule_stmts_with_acts(p, visible_cells, act_ports);
                    p.relay_fields = parent;
                    let body = body?;
                    p.expect(&Tok::RBrace)?;
                    stmts.push(RuleStmt::Form {
                        target,
                        once,
                        captures,
                        body,
                    });
                }
                "post" => {
                    let port = Self::relay_expr(p, visible_cells)?;
                    p.expect(&Tok::LParen)?;
                    let payload = Self::relay_expr(p, visible_cells)?;
                    p.expect(&Tok::RParen)?;
                    let reply = if matches!(p.peek(), Some(Tok::Ident(s)) if s == "reply") {
                        p.next()?;
                        Some(Self::relay_expr(p, visible_cells)?)
                    } else {
                        None
                    };
                    if p.expect_ident()? != "after" {
                        return Err("post requires a positive delay after the payload".into());
                    }
                    let (delay_ms, _) = p.parse_signed_number()?;
                    if !delay_ms.is_finite() || delay_ms <= 0.0 {
                        return Err("post delay must be finite and positive".into());
                    }
                    if matches!(p.peek(), Some(Tok::Ident(s)) if s == "ms") {
                        p.next()?;
                    }
                    stmts.push(RuleStmt::Post {
                        port,
                        payload,
                        reply,
                        delay_ms,
                    });
                }
                "retire" => {
                    stmts.push(RuleStmt::Retire {
                        port: Self::relay_expr(p, visible_cells)?,
                    });
                }
                "set" => {
                    let target_name = p.expect_ident()?;
                    let &target = visible_cells
                        .get(&target_name)
                        .ok_or_else(|| format!("unknown cell `{target_name}` in `set`"))?;
                    p.expect(&Tok::Eq)?;
                    let mut g = OpGraph::new(format!("set_{target_name}"));
                    let out = p.parse_cond_or_expr(&mut g, visible_cells)?;
                    g.set_outputs(vec![out]);
                    p.eat_semi_if_present();
                    stmts.push(RuleStmt::SetCell { target, expr: g });
                }
                "emit" => {
                    let target_name = p.expect_ident()?;
                    let &target = visible_cells
                        .get(&target_name)
                        .ok_or_else(|| format!("unknown cell `{target_name}` in `emit`"))?;
                    p.expect(&Tok::Eq)?;
                    let mut g = OpGraph::new(format!("emit_{target_name}"));
                    let out = p.parse_cond_or_expr(&mut g, visible_cells)?;
                    g.set_outputs(vec![out]);
                    let mut delay_ms = 0.0_f64;
                    if matches!(p.peek(), Some(Tok::Ident(s)) if s == "after") {
                        p.next()?;
                        let (d, _) = p.parse_signed_number()?;
                        delay_ms = d.max(0.0);
                        if matches!(p.peek(), Some(Tok::Ident(u)) if u == "ms") {
                            p.next()?;
                        }
                    }
                    p.eat_semi_if_present();
                    stmts.push(RuleStmt::EmitDelayed {
                        target,
                        expr: g,
                        delay_ms,
                    });
                }
                "if" => {
                    let mut g = OpGraph::new("if_cond");
                    let out = p.parse_cond_or_expr(&mut g, visible_cells)?;
                    g.set_outputs(vec![out]);
                    p.expect(&Tok::LBrace)?;
                    let then_branch =
                        Self::parse_rule_stmts_with_acts(p, visible_cells, act_ports)?;
                    p.expect(&Tok::RBrace)?;
                    let else_branch = if matches!(p.peek(), Some(Tok::Ident(s)) if s == "else") {
                        p.next()?;
                        if matches!(p.peek(), Some(Tok::Ident(s)) if s == "if") {
                            // Support `else if ... { ... }` chaining cleanly!
                            let nested =
                                Self::parse_single_if_stmt_with_acts(p, visible_cells, act_ports)?;
                            vec![nested]
                        } else {
                            p.expect(&Tok::LBrace)?;
                            let eb = Self::parse_rule_stmts_with_acts(p, visible_cells, act_ports)?;
                            p.expect(&Tok::RBrace)?;
                            eb
                        }
                    } else {
                        Vec::new()
                    };
                    stmts.push(RuleStmt::If {
                        cond: g,
                        then_branch,
                        else_branch,
                    });
                }
                "hesitate_if" => {
                    let mut g = OpGraph::new("hesitate_cond");
                    let out = p.parse_cond_or_expr(&mut g, visible_cells)?;
                    g.set_outputs(vec![out]);
                    let reason = if matches!(p.peek(), Some(Tok::StrLit(_))) {
                        p.expect_str()?
                    } else {
                        "rule_hesitate_guard".into()
                    };
                    p.eat_semi_if_present();
                    stmts.push(RuleStmt::HesitateIf { cond: g, reason });
                }
                "invoke" => {
                    let mode = p.expect_ident()?;
                    match mode.as_str() {
                        "follow" => {
                            p.expect(&Tok::LParen)?;
                            let intent = p.expect_str()?;
                            p.expect(&Tok::Comma)?;
                            let mut g = OpGraph::new("follow_arg");
                            let out = p.parse_cond_or_expr(&mut g, visible_cells)?;
                            g.set_outputs(vec![out]);
                            p.expect(&Tok::RParen)?;
                            p.eat_semi_if_present();
                            stmts.push(RuleStmt::InvokeBound {
                                binding: BindingPolicy::Follow {
                                    required_intent: intent,
                                },
                                arg_expr: g,
                            });
                        }
                        "pin" => {
                            p.expect(&Tok::LParen)?;
                            let act_name = p.expect_ident()?;
                            let &target_port = act_ports.get(&act_name).ok_or_else(|| {
                                format!("unknown pinned act port `{act_name}` in `invoke pin`")
                            })?;
                            p.expect(&Tok::Comma)?;
                            let rkw = p.expect_ident()?;
                            if rkw != "rev" {
                                return Err(format!("expected `rev = <n>`, got `{rkw}`"));
                            }
                            p.expect(&Tok::Eq)?;
                            let (_, i_opt) = p.parse_signed_number()?;
                            let pinned_revision =
                                i_opt.ok_or("expected integer revision in `invoke pin`")? as u64;
                            p.expect(&Tok::Comma)?;
                            let mut g = OpGraph::new("pin_arg");
                            let out = p.parse_cond_or_expr(&mut g, visible_cells)?;
                            g.set_outputs(vec![out]);
                            p.expect(&Tok::RParen)?;
                            p.eat_semi_if_present();
                            stmts.push(RuleStmt::InvokeBound {
                                binding: BindingPolicy::Pin {
                                    target_port,
                                    pinned_revision,
                                    verify_witness: true,
                                },
                                arg_expr: g,
                            });
                        }
                        other => {
                            return Err(format!(
                                "expected `invoke follow(...)` or `invoke pin(...)`, got `invoke {other}`"
                            ))
                        }
                    }
                }
                "repeat" => {
                    let (_, i_opt) = p.parse_signed_number()?;
                    let count = i_opt.ok_or("expected integer count in `repeat <n>`")? as usize;
                    p.expect(&Tok::LBrace)?;
                    let body = Self::parse_rule_stmts_with_acts(p, visible_cells, act_ports)?;
                    p.expect(&Tok::RBrace)?;
                    stmts.push(RuleStmt::Repeat { count, body });
                }
                other => return Err(format!("unknown rule statement `{other}`")),
            }
        }
        Ok(stmts)
    }

    fn parse_single_if_stmt_with_acts(
        p: &mut Parser,
        visible_cells: &BTreeMap<String, CellId>,
        act_ports: &BTreeMap<String, ActPortId>,
    ) -> Result<RuleStmt, String> {
        let kw = p.expect_ident()?;
        if kw != "if" {
            return Err(format!("expected `if`, got `{kw}`"));
        }
        let mut g = OpGraph::new("elif_cond");
        let out = p.parse_cond_or_expr(&mut g, visible_cells)?;
        g.set_outputs(vec![out]);
        p.expect(&Tok::LBrace)?;
        let then_branch = Self::parse_rule_stmts_with_acts(p, visible_cells, act_ports)?;
        p.expect(&Tok::RBrace)?;
        let else_branch = if matches!(p.peek(), Some(Tok::Ident(s)) if s == "else") {
            p.next()?;
            if matches!(p.peek(), Some(Tok::Ident(s)) if s == "if") {
                vec![Self::parse_single_if_stmt_with_acts(
                    p,
                    visible_cells,
                    act_ports,
                )?]
            } else {
                p.expect(&Tok::LBrace)?;
                let eb = Self::parse_rule_stmts_with_acts(p, visible_cells, act_ports)?;
                p.expect(&Tok::RBrace)?;
                eb
            }
        } else {
            Vec::new()
        };
        Ok(RuleStmt::If {
            cond: g,
            then_branch,
            else_branch,
        })
    }

    fn parse_kv_args(p: &mut Parser) -> Result<BTreeMap<String, KvArg>, String> {
        p.expect(&Tok::LParen)?;
        let mut kv = BTreeMap::new();
        while !matches!(p.peek(), Some(Tok::RParen)) {
            let k = p.expect_ident()?;
            p.expect(&Tok::Eq)?;
            let v = match p.peek().cloned() {
                Some(Tok::LBracket) => KvArg::List(p.parse_value_list()?),
                Some(Tok::Ident(s)) if s != "true" && s != "false" => {
                    p.next()?;
                    KvArg::Ident(s)
                }
                _ => KvArg::Val(p.parse_value_lit()?),
            };
            kv.insert(k, v);
            p.eat_semi_or_comma();
        }
        p.expect(&Tok::RParen)?;
        Ok(kv)
    }

    pub fn mount_unit_str(
        &mut self,
        src: &str,
        source_path: Option<String>,
    ) -> Result<UnitMountReport, String> {
        self.mount_source(src, source_path, None)
    }

    pub(crate) fn mount_source(
        &mut self,
        src: &str,
        source_path: Option<String>,
        initial: Option<&BTreeMap<String, Value>>,
    ) -> Result<UnitMountReport, String> {
        let toks = tokenize(src)?;
        let mut p = Parser::new(toks);

        let kw = p.expect_ident()?;
        if kw != "unit" {
            return Err(format!("expected `unit <Name> ...`, got `{kw}`"));
        }
        let unit_name = p.expect_ident()?;
        let mut owner_name = format!("owner_{unit_name}");
        if matches!(p.peek(), Some(Tok::LParen)) {
            p.next()?;
            while !matches!(p.peek(), Some(Tok::RParen)) {
                let k = p.expect_ident()?;
                p.expect(&Tok::Eq)?;
                if k == "owner" {
                    owner_name = p.expect_ident()?;
                } else {
                    return Err(format!("unknown unit header attribute `{k}`"));
                }
                p.eat_semi_or_comma();
            }
            p.expect(&Tok::RParen)?;
        }
        let owner_id = self.ensure_caller(
            &owner_name,
            Rights::OBSERVE | Rights::INJECT | Rights::WISH | Rights::COMMIT_PROMISE,
        )?;

        p.expect(&Tok::LBrace)?;

        let uid = self
            .space
            .mount_unit(
                owner_id,
                &unit_name,
                UnitOrigin::MountedPackage { source_path },
                Vec::new(),
                BTreeSet::new(),
            )
            .map_err(|e| format!("{e:?}"))?;
        self.units.insert(unit_name.clone(), uid);

        let mut local_cells: BTreeMap<String, CellId> = self.cells.clone();
        let mut public_cell_names = Vec::new();
        let mut private_cell_names = Vec::new();
        let mut observe_port_names = Vec::new();
        let mut act_port_names = Vec::new();
        let mut trig_count = 0usize;
        let mut promise_count = 0usize;
        let mut resp_count = 0usize;

        while !matches!(p.peek(), Some(Tok::RBrace) | None) {
            p.eat_semi_if_present();
            if matches!(p.peek(), Some(Tok::RBrace) | None) {
                break;
            }
            let stmt = p.expect_ident()?;
            if initial.is_some()
                && !matches!(stmt.as_str(), "cell" | "private" | "act" | "on_signal")
            {
                return Err(format!("adopt requires a local observer, found {stmt}"));
            }
            match stmt.as_str() {
                "private" | "sealed" | "cell" => {
                    let is_private = stmt == "private";
                    let is_sealed = stmt == "sealed";
                    if is_private || is_sealed {
                        let ckw = p.expect_ident()?;
                        if ckw != "cell" {
                            return Err(format!("expected `cell` after `{stmt}`, got `{ckw}`"));
                        }
                    }
                    let cname = p.expect_ident()?;
                    p.expect(&Tok::Colon)?;
                    let _ty = p.expect_ident()?;
                    p.expect(&Tok::Eq)?;
                    let mut init_val = p.parse_value_lit()?;
                    if let Some(state) = initial {
                        if local_cells.contains_key(&cname) {
                            return Err(format!("duplicate observer cell or import {cname}"));
                        }
                        if let Some(v) = state.get(&cname) {
                            init_val = v.clone();
                        }
                    }

                    let cid = self
                        .space
                        .register_cell(&cname, is_sealed, 16)
                        .map_err(|e| format!("{e:?}"))?;
                    self.space
                        .inject(self.root_caller, self.fiber, cid, init_val, 0.0)
                        .map_err(|e| format!("{e:?}"))?;

                    local_cells.insert(cname.clone(), cid);
                    if let Some(u_mut) = self.space.units.get_mut(&uid) {
                        u_mut.owned_cells.push(cid);
                        if is_private {
                            u_mut.private_cells.insert(cid);
                        }
                    }
                    if is_private {
                        private_cell_names.push(cname);
                    } else {
                        self.cells.insert(cname.clone(), cid);
                        public_cell_names.push(cname);
                    }
                }
                "promise" => {
                    let pname = p.expect_ident()?;
                    let mut tol = 1e-8_f64;
                    if matches!(p.peek(), Some(Tok::LParen)) {
                        p.next()?;
                        while !matches!(p.peek(), Some(Tok::RParen)) {
                            let k = p.expect_ident()?;
                            p.expect(&Tok::Eq)?;
                            if k == "tolerance" {
                                let (v, _) = p.parse_signed_number()?;
                                tol = v;
                            } else {
                                return Err(format!("unknown `promise` attribute `{k}`"));
                            }
                            p.eat_semi_or_comma();
                        }
                        p.expect(&Tok::RParen)?;
                    }
                    p.expect(&Tok::LBrace)?;
                    let mut g = OpGraph::new(&pname);
                    let mut outs = Vec::new();
                    let mut targets = Vec::new();
                    while !matches!(p.peek(), Some(Tok::RBrace)) {
                        let lhs = p.parse_expr(&mut g, &local_cells)?;
                        p.expect(&Tok::EqEq)?;
                        let (rhs_f, _) = p.parse_signed_number()?;
                        outs.push(lhs);
                        targets.push(rhs_f);
                        p.eat_semi_or_comma();
                    }
                    p.expect(&Tok::RBrace)?;
                    g.set_outputs(outs);
                    self.space
                        .commit_promise(owner_id, &pname, g, targets, tol)
                        .map_err(|e| format!("{e:?}"))?;
                    promise_count += 1;
                }
                "operator" => {
                    let oname = p.expect_ident()?;
                    p.expect(&Tok::Arrow)?;
                    let out_name = p.expect_ident()?;
                    let &out_cid = local_cells.get(&out_name).ok_or_else(|| {
                        format!("unknown cell `{out_name}` in unit `{unit_name}`")
                    })?;
                    p.expect(&Tok::LBrace)?;
                    let mut g = OpGraph::new(&oname);
                    let expr = p.parse_cond_or_expr(&mut g, &local_cells)?;
                    p.eat_semi_if_present();
                    p.expect(&Tok::RBrace)?;
                    g.set_outputs(vec![expr]);
                    let op_id = self
                        .space
                        .register_operator(
                            owner_id,
                            &oname,
                            Maturity::Rigid,
                            OperatorBody::Graph(g),
                            vec![out_cid],
                            vec![],
                        )
                        .map_err(|e| format!("{e:?}"))?;
                    self.space
                        .fire_operator(self.fiber, op_id, 0.0)
                        .map_err(|e| format!("{e:?}"))?;
                }
                "on_signal" => {
                    let watch_name = p.expect_ident()?;
                    let &watch_cell = local_cells.get(&watch_name).ok_or_else(|| {
                        format!("unknown signal cell `{watch_name}` in unit `{unit_name}`")
                    })?;
                    p.expect(&Tok::LBrace)?;
                    let program = self.parse_rule_stmts(&mut p, &local_cells)?;
                    p.expect(&Tok::RBrace)?;
                    self.space
                        .register_unit_signal_trigger(
                            uid,
                            SignalTrigger {
                                name: format!("on_{watch_name}"),
                                watch_cell,
                                ignore_values: vec![Value::Unbound],
                                program,
                            },
                        )
                        .map_err(|e| format!("{e:?}"))?;
                    trig_count += 1;
                }
                "observe" => {
                    let oname = p.expect_ident()?;
                    let obs_ir = if matches!(p.peek(), Some(Tok::Eq)) {
                        p.next()?;
                        let mut g = OpGraph::new(&oname);
                        let out = p.parse_cond_or_expr(&mut g, &local_cells)?;
                        g.set_outputs(vec![out]);
                        p.eat_semi_if_present();
                        ReactiveObserveIr::GraphEval { graph: g }
                    } else {
                        let kind = p.expect_ident()?;
                        let kv = Self::parse_kv_args(&mut p)?;
                        p.eat_semi_if_present();
                        build_observe_ir_from_kind(
                            &kind,
                            &kv,
                            &local_cells,
                            &self.observe_ports,
                            &self.act_ports,
                        )?
                    };
                    let oid = self
                        .space
                        .register_unit_observe_port(
                            uid,
                            &oname,
                            SemanticAnchor::DistinguishableUnanchored {
                                separation_gain: 1.0,
                            },
                            obs_ir,
                        )
                        .map_err(|e| format!("{e:?}"))?;
                    self.observe_ports.insert(oname.clone(), oid);
                    observe_port_names.push(oname);
                }
                "act" => {
                    let aname = p.expect_ident()?;
                    if initial.is_some() && self.act_ports.contains_key(&aname) {
                        return Err(format!("duplicate observer action {aname}"));
                    }
                    let mut probe_safe = false;
                    let mut delay_ms = 0.0_f64;
                    let mut args_hint = Vec::new();
                    let mut effect_intent: Option<String> = None;
                    let mut witness_cell: Option<CellId> = None;
                    let mut expected_val: Option<Value> = None;

                    if matches!(p.peek(), Some(Tok::LParen)) {
                        p.next()?;
                        while !matches!(p.peek(), Some(Tok::RParen)) {
                            let attr = p.expect_ident()?;
                            p.expect(&Tok::Eq)?;
                            match attr.as_str() {
                                "probe_safe" => probe_safe = p.parse_bool()?,
                                "delay_ms" => {
                                    let (d, _) = p.parse_signed_number()?;
                                    delay_ms = d;
                                }
                                "args" => args_hint = p.parse_value_list()?,
                                "effect_intent" => effect_intent = Some(p.expect_str()?),
                                "witness" => {
                                    let wname = p.expect_ident()?;
                                    let cid = local_cells
                                        .get(&wname)
                                        .copied()
                                        .ok_or_else(|| format!("unknown witness cell `{wname}`"))?;
                                    witness_cell = Some(cid);
                                }
                                "expected" => expected_val = Some(p.parse_value_lit()?),
                                other => return Err(format!("unknown `act` attribute `{other}`")),
                            }
                            p.eat_semi_or_comma();
                        }
                        p.expect(&Tok::RParen)?;
                    }

                    let effect_contract = match (effect_intent, witness_cell, expected_val) {
                        (Some(public_intent), Some(wcell), Some(exp)) => Some(EffectContract {
                            public_intent,
                            witness_cell: wcell,
                            witness_pointer: None,
                            expected_witness: exp,
                        }),
                        (None, None, None) => None,
                        _ => {
                            return Err(format!(
                                "`act {aname}` must specify all of `effect_intent`, `witness`, and `expected` together"
                            ))
                        }
                    };

                    p.expect(&Tok::LBrace)?;
                    let action_ir = match p.peek().cloned() {
                        Some(Tok::Ident(kw))
                            if kw == "open_loop_sequence"
                                || kw == "guarded_sequence"
                                || kw == "precondition_chain" =>
                        {
                            p.next()?;
                            let kv = Self::parse_kv_args(&mut p)?;
                            p.eat_semi_if_present();
                            self.build_frozen_action_ir(&kw, &kv)?
                        }
                        _ => {
                            let stmts = self.parse_rule_stmts(&mut p, &local_cells)?;
                            ClosedLoopActionIr::RuleProgram { stmts }
                        }
                    };
                    p.expect(&Tok::RBrace)?;

                    let aid = self
                        .space
                        .register_unit_act_port(
                            uid,
                            &aname,
                            probe_safe,
                            args_hint,
                            effect_contract,
                            action_ir,
                            delay_ms,
                        )
                        .map_err(|e| format!("{e:?}"))?;
                    self.act_ports.insert(aname.clone(), aid);
                    act_port_names.push(aname);
                }
                "promise_responsiveness" => {
                    let pname = p.expect_ident()?;
                    p.expect(&Tok::LParen)?;
                    let mut setpoint_act_name = None;
                    let mut readout_name = None;
                    let mut targets = Vec::new();
                    let mut settling_ms = 2.0_f64;
                    let mut tol = 1e-6_f64;

                    while !matches!(p.peek(), Some(Tok::RParen)) {
                        let k = p.expect_ident()?;
                        p.expect(&Tok::Eq)?;
                        match k.as_str() {
                            "setpoint_act" => setpoint_act_name = Some(p.expect_ident()?),
                            "readout" => readout_name = Some(p.expect_ident()?),
                            "targets" => targets = p.parse_value_list()?,
                            "settling_ms" => {
                                let (v, _) = p.parse_signed_number()?;
                                settling_ms = v;
                            }
                            "tolerance" => {
                                let (v, _) = p.parse_signed_number()?;
                                tol = v;
                            }
                            other => {
                                return Err(format!(
                                    "unknown `promise_responsiveness` attribute `{other}`"
                                ))
                            }
                        }
                        p.eat_semi_or_comma();
                    }
                    p.expect(&Tok::RParen)?;

                    let s_act = *self
                        .act_ports
                        .get(
                            &setpoint_act_name
                                .ok_or("missing `setpoint_act` in promise_responsiveness")?,
                        )
                        .ok_or("unknown setpoint_act in promise_responsiveness")?;
                    let r_cell = *local_cells
                        .get(&readout_name.ok_or("missing `readout` in promise_responsiveness")?)
                        .ok_or("unknown readout cell in promise_responsiveness")?;

                    self.space
                        .commit_responsiveness_promise(
                            uid,
                            owner_id,
                            &pname,
                            s_act,
                            r_cell,
                            targets,
                            settling_ms,
                            tol,
                        )
                        .map_err(|e| format!("{e:?}"))?;
                    resp_count += 1;
                }
                other => return Err(format!("unknown `unit` statement `{other}`")),
            }
        }
        p.expect(&Tok::RBrace)?;

        if initial.is_some() && p.peek().is_some() {
            return Err("expected exactly one observer unit".into());
        }
        Ok(UnitMountReport {
            unit_id: uid,
            unit_name,
            owner_name,
            public_cells: public_cell_names,
            private_cells: private_cell_names,
            observe_ports: observe_port_names,
            act_ports: act_port_names,
            signal_triggers: trig_count,
            promises: promise_count,
            responsiveness_promises: resp_count,
        })
    }

    fn build_frozen_action_ir(
        &self,
        kw: &str,
        kv: &BTreeMap<String, KvArg>,
    ) -> Result<ClosedLoopActionIr, String> {
        build_action_ir_from_maps(kw, kv, &self.observe_ports, &self.act_ports)
    }

    fn execute_userland_constructor_block(
        &mut self,
        cname: &str,
        jid: JunctionId,
        require_trouble: bool,
        p: &mut Parser,
        budget: &mut SynthesisBudget,
    ) -> Result<SynthesisReport, LoError> {
        let j_caller = self.space.junctions[&jid].constructor_caller;
        let mut obs_map = self.observe_ports.clone();
        let mut act_map = self.act_ports.clone();
        let mut cell_map = self.cells.clone();

        let rem = budget.max_probes.saturating_sub(budget.probes_used);
        let mut cap = self
            .space
            .open_construct_cap_with_actuation_limit(j_caller, self.fiber, jid, rem)?;
        let view = cap.refresh_view()?;
        let mut report = SynthesisReport {
            constructor_name: cname.to_string(),
            parsimony_level: Some(1),
            developmental_stage: Some("userland_lo_constructor".into()),
            ..Default::default()
        };

        if require_trouble && view.frustration_count == 0 {
            // Drain statements inside `{ ... }` without mutating Space when untroubled!
            let mut depth = 0usize;
            while let Some(tok) = p.peek() {
                match tok {
                    Tok::LBrace => {
                        depth += 1;
                        let _ = p.next();
                    }
                    Tok::RBrace => {
                        if depth == 0 {
                            break;
                        }
                        depth -= 1;
                        let _ = p.next();
                    }
                    _ => {
                        let _ = p.next();
                    }
                }
            }
            report.developmental_stage = Some("quiet".into());
            return Ok(report);
        }

        let probes_before = budget.probes_used;
        let exp_before = budget.exploratory_trials;
        let inh_before = budget.inherited_sensor_actuations;

        while !matches!(p.peek(), Some(Tok::RBrace) | None) {
            p.eat_semi_if_present();
            if matches!(p.peek(), Some(Tok::RBrace) | None) {
                break;
            }
            let kw = p.expect_ident().map_err(LoError::DeviceError)?;
            match kw.as_str() {
                "alloc_cell" => {
                    let alias = p.expect_ident().map_err(LoError::DeviceError)?;
                    p.expect(&Tok::Colon).map_err(LoError::DeviceError)?;
                    let _ty = p.expect_ident().map_err(LoError::DeviceError)?;
                    p.expect(&Tok::Eq).map_err(LoError::DeviceError)?;
                    let init_val = p.parse_value_lit().map_err(LoError::DeviceError)?;
                    let mut expose_tap = false;
                    if matches!(p.peek(), Some(Tok::LParen)) {
                        let kv = Self::parse_kv_args(p).map_err(LoError::DeviceError)?;
                        if let Some(Value::Bool(b)) = kv.get("tap").and_then(|x| x.as_val()) {
                            expose_tap = *b;
                        }
                    }
                    p.eat_semi_if_present();
                    budget.consume_state_cell()?;
                    let cid = cap.alloc_local_state(&alias, init_val, expose_tap)?;
                    cell_map.insert(alias, cid);
                    report.allocated_cells.push(cid);
                }
                "publish_observe" => {
                    let oname = p.expect_ident().map_err(LoError::DeviceError)?;
                    let obs_ir = if matches!(p.peek(), Some(Tok::Eq)) {
                        p.next().map_err(LoError::DeviceError)?;
                        let mut g = OpGraph::new(&oname);
                        let out = p
                            .parse_cond_or_expr(&mut g, &cell_map)
                            .map_err(LoError::DeviceError)?;
                        g.set_outputs(vec![out]);
                        p.eat_semi_if_present();
                        ReactiveObserveIr::GraphEval { graph: g }
                    } else {
                        let kind = p.expect_ident().map_err(LoError::DeviceError)?;
                        let kv = Self::parse_kv_args(p).map_err(LoError::DeviceError)?;
                        p.eat_semi_if_present();
                        build_observe_ir_from_kind(&kind, &kv, &cell_map, &obs_map, &act_map)
                            .map_err(LoError::DeviceError)?
                    };
                    let anchor = SemanticAnchor::DistinguishableUnanchored {
                        separation_gain: 1.0,
                    };
                    let oid = cap.publish_observe_port(cname, &oname, anchor, obs_ir)?;
                    obs_map.insert(oname, oid);
                    report.published_observe_ports.push(oid);
                }
                "publish_act" => {
                    let aname = p.expect_ident().map_err(LoError::DeviceError)?;
                    let mut contract = None;
                    if matches!(p.peek(), Some(Tok::LParen)) {
                        let kv = Self::parse_kv_args(p).map_err(LoError::DeviceError)?;
                        let intent = kv
                            .get("effect_intent")
                            .or_else(|| kv.get("intent"))
                            .and_then(|x| x.as_val())
                            .and_then(|v| match v {
                                Value::Text(s) => Some(s.clone()),
                                _ => None,
                            })
                            .ok_or_else(|| {
                                LoError::DeviceError(
                                    "publish_act header requires `effect_intent = \"...\"`".into(),
                                )
                            })?;
                        let wcell = resolve_cell_kv(&kv, "witness", &cell_map)
                            .map_err(LoError::DeviceError)?;
                        let expected = kv
                            .get("expected")
                            .and_then(|x| x.as_val())
                            .cloned()
                            .ok_or_else(|| {
                                LoError::DeviceError(
                                    "publish_act header requires `expected = <val>`".into(),
                                )
                            })?;
                        contract = Some(EffectContract {
                            public_intent: intent,
                            witness_cell: wcell,
                            witness_pointer: None,
                            expected_witness: expected,
                        });
                    }
                    p.expect(&Tok::LBrace).map_err(LoError::DeviceError)?;
                    let act_ir = match p.peek().cloned() {
                        Some(Tok::Ident(form_kw))
                            if form_kw == "open_loop_sequence"
                                || form_kw == "guarded_sequence"
                                || form_kw == "precondition_chain" =>
                        {
                            p.next().map_err(LoError::DeviceError)?;
                            let kv = Self::parse_kv_args(p).map_err(LoError::DeviceError)?;
                            p.eat_semi_if_present();
                            build_action_ir_from_maps(&form_kw, &kv, &obs_map, &act_map)
                                .map_err(LoError::DeviceError)?
                        }
                        _ => {
                            let stmts = Self::parse_rule_stmts_with_acts(p, &cell_map, &act_map)
                                .map_err(LoError::DeviceError)?;
                            ClosedLoopActionIr::RuleProgram { stmts }
                        }
                    };
                    p.expect(&Tok::RBrace).map_err(LoError::DeviceError)?;

                    let aid = cap.publish_act_port(cname, &aname, contract, act_ir)?;
                    act_map.insert(aname, aid);
                    report.published_act_ports.push(aid);
                }
                other => {
                    return Err(LoError::DeviceError(format!(
                        "unknown userland constructor statement `{other}`"
                    )))
                }
            }
        }

        report.record_budget_delta(budget, probes_before, exp_before, inh_before);
        Ok(report)
    }

    fn record_constructor_outputs(&mut self, rep: &SynthesisReport) {
        for &oid in &rep.published_observe_ports {
            let oname = self.space.observe_ports[&oid].name.clone();
            self.observe_ports.insert(oname, oid);
        }
        for &aid in &rep.published_act_ports {
            let aname = self.space.act_ports[&aid].name.clone();
            self.act_ports.insert(aname, aid);
        }
        for &cid in &rep.allocated_cells {
            let cname = self.space.cells[&cid].name.clone();
            self.cells.insert(cname, cid);
        }
    }

    pub fn execute_session_str(
        &mut self,
        src: &str,
        base_dir: Option<&Path>,
    ) -> Result<SessionRunReport, String> {
        self.run_session(src, base_dir, true)
    }

    /// Evaluate terminal input without using the image name as source code.
    pub fn execute_live_input(
        &mut self,
        body: &str,
        base_dir: Option<&Path>,
    ) -> Result<SessionRunReport, String> {
        self.run_session(
            &format!("session live_input {{ {body}\n}}"),
            base_dir,
            false,
        )
    }

    fn run_session(
        &mut self,
        src: &str,
        base_dir: Option<&Path>,
        rename: bool,
    ) -> Result<SessionRunReport, String> {
        let toks = tokenize(src)?;
        let mut p = Parser::new(toks);

        let kw = p.expect_ident()?;
        if kw != "session" {
            return Err(format!("expected `session <name> {{ ... }}`, got `{kw}`"));
        }
        let session_name = p.expect_ident()?;
        if rename {
            self.space.name = session_name.clone();
        }
        p.expect(&Tok::LBrace)?;

        let mut units_mounted = Vec::new();
        let mut discoveries = Vec::new();
        let mut junctions_formed = Vec::new();
        let mut constructor_reports = Vec::new();
        let mut actions_invoked = 0usize;
        let mut snapshots_taken = 0usize;
        let mut assertions_passed = 0usize;

        while !matches!(p.peek(), Some(Tok::RBrace) | None) {
            p.eat_semi_if_present();
            if matches!(p.peek(), Some(Tok::RBrace) | None) {
                break;
            }
            let stmt = p.expect_ident()?;
            match stmt.as_str() {
                "mount" => {
                    let rel_str = p.expect_str()?;
                    let full_path = match base_dir {
                        Some(d) => d.join(&rel_str),
                        None => Path::new(&rel_str).to_path_buf(),
                    };
                    let imports = if matches!(p.peek(), Some(Tok::Ident(s)) if s == "using") {
                        p.next()?;
                        Some(p.parse_ident_list()?)
                    } else {
                        None
                    };
                    let rep = if matches!(p.peek(), Some(Tok::Ident(s)) if s == "find") {
                        p.next()?;
                        let (rep, discovery, instrument) =
                            self.find_receiver(&full_path, imports.unwrap_or_default(), &mut p)?;
                        discoveries.push(discovery);
                        units_mounted.push(rep.unit_name);
                        units_mounted.extend(instrument);
                        continue;
                    } else if let Some(imports) = imports {
                        let src = std::fs::read_to_string(&full_path).map_err(|e| {
                            format!("failed to read `{}`: {e}", full_path.display())
                        })?;
                        self.mount_unit_using(
                            &src,
                            Some(full_path.display().to_string()),
                            &imports,
                        )?
                    } else {
                        self.mount_unit_file(&full_path)?
                    };
                    units_mounted.push(rep.unit_name);
                }
                "adopt" => {
                    let rep = self.parse_adoption(&mut p, base_dir, &mut discoveries)?;
                    units_mounted.push(rep.unit_name);
                }
                "form_junction" => {
                    let jname = p.expect_ident()?;
                    p.expect(&Tok::LParen)?;
                    let mut members = Vec::new();
                    let mut visible = Vec::new();
                    let mut passive = Vec::new();
                    let mut stimulus = Vec::new();
                    let mut outcomes = Vec::new();
                    let mut couplings = Vec::new();
                    let mut callable = Vec::new();
                    let mut trace_w = 25.0_f64;
                    let mut delay_d = 6.0_f64;

                    while !matches!(p.peek(), Some(Tok::RParen)) {
                        let k = p.expect_ident()?;
                        p.expect(&Tok::Eq)?;
                        match k.as_str() {
                            "members" => {
                                for m in p.parse_ident_list()? {
                                    let uid = *self
                                        .units
                                        .get(&m)
                                        .ok_or_else(|| format!("unknown member unit `{m}`"))?;
                                    members.push(uid);
                                }
                            }
                            "visible" => {
                                for c in p.parse_ident_list()? {
                                    let cid = *self.cells.get(&c).ok_or_else(|| {
                                        format!(
                                            "unknown or private cell `{c}` in junction visible list"
                                        )
                                    })?;
                                    visible.push(cid);
                                }
                            }
                            "passive_status" => {
                                for c in p.parse_ident_list()? {
                                    let cid = *self
                                        .cells
                                        .get(&c)
                                        .ok_or_else(|| format!("unknown passive cell `{c}`"))?;
                                    passive.push(cid);
                                }
                            }
                            "stimulus" => {
                                for c in p.parse_ident_list()? {
                                    let cid = *self
                                        .cells
                                        .get(&c)
                                        .ok_or_else(|| format!("unknown stimulus cell `{c}`"))?;
                                    stimulus.push(cid);
                                }
                            }
                            "outcomes" => {
                                for c in p.parse_ident_list()? {
                                    let cid = *self
                                        .cells
                                        .get(&c)
                                        .ok_or_else(|| format!("unknown outcome cell `{c}`"))?;
                                    outcomes.push(cid);
                                }
                            }
                            "wire" => {
                                // Pin-to-pin signal coupling: `(a_probe == "MICRO_PULSE" -> b_probe_in)` or `(a_probe -> b_probe_in)`
                                p.expect(&Tok::LParen)?;
                                let trig_c_name = p.expect_ident()?;
                                let trig_cid = *self.cells.get(&trig_c_name).ok_or_else(|| {
                                    format!("unknown wire source cell `{trig_c_name}`")
                                })?;
                                let trig_match = if matches!(p.peek(), Some(Tok::EqEq)) {
                                    p.next()?;
                                    Some(p.parse_value_lit()?)
                                } else {
                                    None
                                };
                                p.expect(&Tok::Arrow)?;
                                let dst_c_name = p.expect_ident()?;
                                let dst_cid = *self.cells.get(&dst_c_name).ok_or_else(|| {
                                    format!("unknown wire destination cell `{dst_c_name}`")
                                })?;
                                p.expect(&Tok::RParen)?;
                                couplings.push(ContactCoupling {
                                    trigger_cell: trig_cid,
                                    trigger_match: trig_match,
                                    responder_act: None,
                                    forward_to_cell: Some(dst_cid),
                                });
                            }
                            "coupling" => {
                                p.expect(&Tok::LParen)?;
                                let trig_c_name = p.expect_ident()?;
                                let trig_cid = *self.cells.get(&trig_c_name).ok_or_else(|| {
                                    format!("unknown coupling trigger cell `{trig_c_name}`")
                                })?;
                                p.expect(&Tok::EqEq)?;
                                let trig_val = p.parse_value_lit()?;
                                p.expect(&Tok::Arrow)?;
                                let target_name = p.expect_ident()?;
                                p.expect(&Tok::RParen)?;
                                if let Some(&resp_aid) = self.act_ports.get(&target_name) {
                                    couplings.push(ContactCoupling {
                                        trigger_cell: trig_cid,
                                        trigger_match: Some(trig_val),
                                        responder_act: Some(resp_aid),
                                        forward_to_cell: None,
                                    });
                                } else if let Some(&dst_cid) = self.cells.get(&target_name) {
                                    couplings.push(ContactCoupling {
                                        trigger_cell: trig_cid,
                                        trigger_match: Some(trig_val),
                                        responder_act: None,
                                        forward_to_cell: Some(dst_cid),
                                    });
                                } else {
                                    return Err(format!(
                                        "unknown coupling target `{target_name}` (neither public cell nor act port)"
                                    ));
                                }
                            }
                            "callable_acts" => {
                                for a in p.parse_ident_list()? {
                                    let aid = *self
                                        .act_ports
                                        .get(&a)
                                        .ok_or_else(|| format!("unknown callable act `{a}`"))?;
                                    callable.push(aid);
                                }
                            }
                            "trace_window_ms" => {
                                let (v, _) = p.parse_signed_number()?;
                                trace_w = v;
                            }
                            "transport_delay_ms" => {
                                let (v, _) = p.parse_signed_number()?;
                                delay_d = v;
                            }
                            other => {
                                return Err(format!("unknown `form_junction` attribute `{other}`"))
                            }
                        }
                        p.eat_semi_or_comma();
                    }
                    p.expect(&Tok::RParen)?;

                    let j_caller = self.ensure_caller(
                        &format!("ctor_{jname}"),
                        Rights::OBSERVE | Rights::CONSTRUCT | Rights::INJECT,
                    )?;
                    let jid = self
                        .space
                        .register_junction(
                            &jname,
                            j_caller,
                            members,
                            visible,
                            passive,
                            stimulus,
                            outcomes,
                            couplings,
                            Vec::new(),
                            callable,
                            trace_w,
                            delay_d,
                        )
                        .map_err(|e| format!("{e:?}"))?;
                    self.junctions.insert(jname.clone(), jid);
                    junctions_formed.push(jname);
                }
                "constructor" => {
                    // Guest programmable constructor block:
                    // `constructor <Name> for <JName> (require_trouble = true, max_probes = 32, max_state_cells = 4) { parsimony_ladder(intent = "...") }`
                    let cname = p.expect_ident()?;
                    let for_kw = p.expect_ident()?;
                    if for_kw != "for" {
                        return Err(format!(
                            "expected `for <Junction>` after `constructor {cname}`, got `{for_kw}`"
                        ));
                    }
                    let jname = p.expect_ident()?;
                    let jid = *self
                        .junctions
                        .get(&jname)
                        .ok_or_else(|| format!("unknown junction `{jname}`"))?;

                    let mut require_trouble = true;
                    let mut max_probes = 32usize;
                    let mut max_cells = 4usize;
                    let mut expect_fail = false;
                    if matches!(p.peek(), Some(Tok::LParen)) {
                        p.next()?;
                        while !matches!(p.peek(), Some(Tok::RParen)) {
                            let k = p.expect_ident()?;
                            p.expect(&Tok::Eq)?;
                            match k.as_str() {
                                "require_trouble" => require_trouble = p.parse_bool()?,
                                "expect_fail" => expect_fail = p.parse_bool()?,
                                "max_probes" => {
                                    let (_, i_opt) = p.parse_signed_number()?;
                                    max_probes = i_opt.ok_or("expected int max_probes")? as usize;
                                }
                                "max_state_cells" => {
                                    let (_, i_opt) = p.parse_signed_number()?;
                                    max_cells =
                                        i_opt.ok_or("expected int max_state_cells")? as usize;
                                }
                                other => {
                                    return Err(format!("unknown constructor attribute `{other}`"))
                                }
                            }
                            p.eat_semi_or_comma();
                        }
                        p.expect(&Tok::RParen)?;
                    }

                    p.expect(&Tok::LBrace)?;
                    let j_caller = self.space.junctions[&jid].constructor_caller;
                    let mut budget = SynthesisBudget::new(max_probes, max_cells);

                    let is_userland_script = matches!(
                        p.peek(),
                        Some(Tok::Ident(s))
                            if s == "alloc_cell" || s == "publish_observe" || s == "publish_act"
                    );

                    let res = if is_userland_script {
                        let r = self.execute_userland_constructor_block(
                            &cname,
                            jid,
                            require_trouble,
                            &mut p,
                            &mut budget,
                        );
                        p.expect(&Tok::RBrace)?;
                        r
                    } else {
                        let strategy = p.expect_ident()?;
                        let kv = if matches!(p.peek(), Some(Tok::LParen)) {
                            Self::parse_kv_args(&mut p)?
                        } else {
                            BTreeMap::new()
                        };
                        p.eat_semi_if_present();
                        p.expect(&Tok::RBrace)?;

                        let intent_opt =
                            kv.get("intent")
                                .and_then(|x| x.as_val())
                                .and_then(|v| match v {
                                    Value::Text(s) => Some(s.clone()),
                                    _ => None,
                                });
                        let pub_name_opt =
                            kv.get("publish_as")
                                .and_then(|x| x.as_val())
                                .and_then(|v| match v {
                                    Value::Text(s) => Some(s.clone()),
                                    _ => None,
                                });

                        match strategy.as_str() {
                            "develop" => {
                                let mut ctor = DevelopmentalConstructor::new(require_trouble);
                                if let Some(it) = intent_opt {
                                    ctor = ctor.with_target_intent(it);
                                }
                                if let Some(pn) = pub_name_opt {
                                    ctor = ctor.with_published_name(pn);
                                }
                                grow_developmental_circuit(
                                    &mut self.space,
                                    j_caller,
                                    self.fiber,
                                    jid,
                                    &ctor,
                                    &mut budget,
                                )
                            }
                            "parsimony_ladder" => {
                                let mut ctor = ParsimonyConstructor::new(require_trouble);
                                if let Some(it) = intent_opt {
                                    ctor = ctor.with_target_intent(it);
                                }
                                if let Some(pn) = pub_name_opt {
                                    ctor = ctor.with_published_name(pn);
                                }
                                grow_parsimony_circuit(
                                    &mut self.space,
                                    j_caller,
                                    self.fiber,
                                    jid,
                                    &ctor,
                                    &mut budget,
                                )
                            }
                            "exapt_from_tap" => {
                                let it = intent_opt.ok_or(
                                    "`exapt_from_tap` requires `intent = \"<public_intent>\"`",
                                )?;
                                let mut ctor = TapExaptationConstructor::new(it)
                                    .with_require_frustration(require_trouble);
                                if let Some(pn) = pub_name_opt {
                                    ctor = ctor.with_published_name(pn);
                                }
                                grow_tap_exaptation_circuit(
                                    &mut self.space,
                                    j_caller,
                                    self.fiber,
                                    jid,
                                    &ctor,
                                    &mut budget,
                                )
                            }
                            "active_action_chain" => {
                                let (r1, r2) = grow_junction_circuits(
                                    &mut self.space,
                                    j_caller,
                                    self.fiber,
                                    jid,
                                    &mut budget,
                                )
                                .map_err(|e| format!("{e:?}"))?;
                                self.record_constructor_outputs(&r1);
                                Ok(r2)
                            }
                            "copresence_calibrate" => {
                                let raw_name = kv
                                    .get("raw_cell")
                                    .and_then(|x| x.as_ident())
                                    .ok_or("`copresence_calibrate` requires `raw_cell = <cell>`")?;
                                let ref_name =
                                    kv.get("reference_cell").and_then(|x| x.as_ident()).ok_or(
                                        "`copresence_calibrate` requires `reference_cell = <cell>`",
                                    )?;
                                let downstream_intent = kv
                                    .get("downstream_intent")
                                    .and_then(|x| x.as_val())
                                    .and_then(|v| v.as_str())
                                    .ok_or("`copresence_calibrate` requires `downstream_intent = \"...\"`")?;
                                let public_intent = intent_opt.ok_or(
                                    "`copresence_calibrate` requires `intent = \"<public_intent>\"`",
                                )?;
                                let witness_name = kv
                                    .get("witness")
                                    .and_then(|x| x.as_ident())
                                    .ok_or("`copresence_calibrate` requires `witness = <cell>`")?;

                                let mut ctor = CoPresenceConstructor::new(
                                    raw_name,
                                    ref_name,
                                    downstream_intent,
                                    public_intent,
                                    witness_name,
                                )
                                .with_require_frustration(require_trouble);
                                if let Some(pn) = pub_name_opt {
                                    ctor = ctor.with_published_act_name(pn);
                                }
                                if let Some(probe_name) =
                                    kv.get("sample_probe").and_then(|x| x.as_ident())
                                {
                                    ctor = ctor.with_sample_probe_act(probe_name);
                                }
                                if let Some(min_k) = kv
                                    .get("min_shared_events")
                                    .and_then(|x| x.as_val())
                                    .and_then(|v| v.as_exact_int())
                                {
                                    ctor = ctor.with_min_shared_events(min_k.max(1) as usize);
                                }
                                grow_copresence_calibrated_organ(
                                    &mut self.space,
                                    j_caller,
                                    self.fiber,
                                    jid,
                                    &ctor,
                                    &mut budget,
                                )
                            }
                            other => {
                                return Err(format!("unknown guest constructor strategy `{other}`"))
                            }
                        }
                    };

                    match (res, expect_fail) {
                        (Ok(rep), false) => {
                            self.record_constructor_outputs(&rep);
                            constructor_reports.push((cname, rep));
                        }
                        (Err(_), true) => {
                            assertions_passed += 1;
                        }
                        (Ok(rep), true) => {
                            return Err(format!(
                                "constructor `{cname}` expected honest failure, but succeeded with {rep:?}"
                            ));
                        }
                        (Err(e), false) => {
                            return Err(format!("constructor `{cname}` failed: {e:?}"));
                        }
                    }
                }
                "grow_junction" => {
                    let jname = p.expect_ident()?;
                    let jid = *self
                        .junctions
                        .get(&jname)
                        .ok_or_else(|| format!("unknown junction `{jname}`"))?;
                    let mut max_probes = 32usize;
                    let mut max_cells = 4usize;
                    if matches!(p.peek(), Some(Tok::LParen)) {
                        p.next()?;
                        while !matches!(p.peek(), Some(Tok::RParen)) {
                            let k = p.expect_ident()?;
                            p.expect(&Tok::Eq)?;
                            let (_, i_opt) = p.parse_signed_number()?;
                            let val = i_opt.ok_or("expected integer budget")? as usize;
                            match k.as_str() {
                                "max_probes" => max_probes = val,
                                "max_state_cells" => max_cells = val,
                                other => {
                                    return Err(format!("unknown `grow_junction` attr `{other}`"))
                                }
                            }
                            p.eat_semi_or_comma();
                        }
                        p.expect(&Tok::RParen)?;
                    }
                    let j_caller = self.space.junctions[&jid].constructor_caller;
                    let mut budget = SynthesisBudget::new(max_probes, max_cells);
                    let (obs_rep, act_rep) = grow_junction_circuits(
                        &mut self.space,
                        j_caller,
                        self.fiber,
                        jid,
                        &mut budget,
                    )
                    .map_err(|e| format!("{e:?}"))?;

                    self.record_constructor_outputs(&obs_rep);
                    self.record_constructor_outputs(&act_rep);
                    constructor_reports.push((format!("{jname}_obs"), obs_rep));
                    constructor_reports.push((format!("{jname}_act"), act_rep));
                }
                "invoke_intent" | "invoke_follow" => {
                    let intent = p.expect_str()?;
                    let by_kw = p.expect_ident()?;
                    if by_kw != "by" {
                        return Err(format!("expected `by`, got `{by_kw}`"));
                    }
                    let caller_name = p.expect_ident()?;
                    let caller_id = self.ensure_caller(
                        &caller_name,
                        Rights::OBSERVE | Rights::INJECT | Rights::WISH,
                    )?;
                    let arg_kw = p.expect_ident()?;
                    if arg_kw != "arg" {
                        return Err(format!("expected `arg`, got `{arg_kw}`"));
                    }
                    p.expect(&Tok::Eq)?;
                    let arg_val = p.parse_value_lit()?;

                    let mut expect_verified: Option<bool> = None;
                    let mut expect_fault: Option<bool> = None;
                    loop {
                        if matches!(p.peek(), Some(Tok::Ident(s)) if s == "expect_verified") {
                            p.next()?;
                            p.expect(&Tok::Eq)?;
                            expect_verified = Some(p.parse_bool()?);
                        } else if matches!(p.peek(), Some(Tok::Ident(s)) if s == "expect_fault") {
                            p.next()?;
                            p.expect(&Tok::Eq)?;
                            expect_fault = Some(p.parse_bool()?);
                        } else {
                            break;
                        }
                    }

                    let rec = self
                        .space
                        .invoke_with_binding(
                            caller_id,
                            self.fiber,
                            &BindingPolicy::Follow {
                                required_intent: intent.clone(),
                            },
                            arg_val,
                        )
                        .map_err(|e| format!("{e:?}"))?;
                    actions_invoked += 1;

                    if let Some(exp) = expect_verified {
                        if rec.is_verified() != exp {
                            return Err(format!(
                                "`{stmt}` `{intent}` expected verified={exp}, got {rec:?}"
                            ));
                        }
                        assertions_passed += 1;
                    }
                    if let Some(exp_f) = expect_fault {
                        if rec.is_promise_fault() != exp_f {
                            return Err(format!(
                                "`{stmt}` `{intent}` expected promise_fault={exp_f}, got {rec:?}"
                            ));
                        }
                        assertions_passed += 1;
                    }
                }
                "invoke_pin" => {
                    let act_name = p.expect_ident()?;
                    let aid = *self
                        .act_ports
                        .get(&act_name)
                        .ok_or_else(|| format!("unknown pinned act port `{act_name}`"))?;
                    let rkw = p.expect_ident()?;
                    if rkw != "rev" {
                        return Err(format!("expected `rev = <n>`, got `{rkw}`"));
                    }
                    p.expect(&Tok::Eq)?;
                    let (_, i_opt) = p.parse_signed_number()?;
                    let rev = i_opt.ok_or("expected integer revision")? as u64;

                    let by_kw = p.expect_ident()?;
                    if by_kw != "by" {
                        return Err(format!("expected `by`, got `{by_kw}`"));
                    }
                    let caller_name = p.expect_ident()?;
                    let caller_id = self.ensure_caller(
                        &caller_name,
                        Rights::OBSERVE | Rights::INJECT | Rights::WISH,
                    )?;
                    let arg_kw = p.expect_ident()?;
                    if arg_kw != "arg" {
                        return Err(format!("expected `arg`, got `{arg_kw}`"));
                    }
                    p.expect(&Tok::Eq)?;
                    let arg_val = p.parse_value_lit()?;

                    let mut expect_verified: Option<bool> = None;
                    let mut expect_invalidated: Option<bool> = None;
                    loop {
                        if matches!(p.peek(), Some(Tok::Ident(s)) if s == "expect_verified") {
                            p.next()?;
                            p.expect(&Tok::Eq)?;
                            expect_verified = Some(p.parse_bool()?);
                        } else if matches!(p.peek(), Some(Tok::Ident(s)) if s == "expect_invalidated")
                        {
                            p.next()?;
                            p.expect(&Tok::Eq)?;
                            expect_invalidated = Some(p.parse_bool()?);
                        } else {
                            break;
                        }
                    }

                    let rec = self
                        .space
                        .invoke_with_binding(
                            caller_id,
                            self.fiber,
                            &BindingPolicy::Pin {
                                target_port: aid,
                                pinned_revision: rev,
                                verify_witness: true,
                            },
                            arg_val,
                        )
                        .map_err(|e| format!("{e:?}"))?;
                    actions_invoked += 1;

                    if let Some(exp_v) = expect_verified {
                        if rec.is_verified() != exp_v {
                            return Err(format!(
                                "invoke_pin `{act_name}@rev{rev}` expected verified={exp_v}, got {rec:?}"
                            ));
                        }
                        assertions_passed += 1;
                    }
                    if let Some(exp_inv) = expect_invalidated {
                        let is_inv = matches!(rec, ActReceipt::AssumptionInvalidated { .. });
                        if is_inv != exp_inv {
                            return Err(format!(
                                "invoke_pin `{act_name}@rev{rev}` expected invalidated={exp_inv}, got {rec:?}"
                            ));
                        }
                        assertions_passed += 1;
                    }
                }
                "invoke_act" => {
                    let act_name = p.expect_ident()?;
                    let aid = *self
                        .act_ports
                        .get(&act_name)
                        .ok_or_else(|| format!("unknown act port `{act_name}`"))?;
                    let by_kw = p.expect_ident()?;
                    if by_kw != "by" {
                        return Err(format!("expected `by`, got `{by_kw}`"));
                    }
                    let caller_name = p.expect_ident()?;
                    let caller_id = self.ensure_caller(
                        &caller_name,
                        Rights::OBSERVE | Rights::INJECT | Rights::WISH,
                    )?;
                    let arg_kw = p.expect_ident()?;
                    if arg_kw != "arg" {
                        return Err(format!("expected `arg`, got `{arg_kw}`"));
                    }
                    p.expect(&Tok::Eq)?;
                    let arg_val = p.parse_value_lit()?;
                    let _ = self
                        .space
                        .invoke_act_port(caller_id, self.fiber, aid, arg_val)
                        .map_err(|e| format!("{e:?}"))?;
                    actions_invoked += 1;
                }
                "owner_set" => {
                    let unit_name = p.expect_ident()?;
                    p.expect(&Tok::Dot)?;
                    let cell_name = p.expect_ident()?;
                    p.expect(&Tok::Eq)?;
                    let new_val = p.parse_value_lit()?;
                    let by_kw = p.expect_ident()?;
                    if by_kw != "by" {
                        return Err(format!("expected `by <owner>`, got `{by_kw}`"));
                    }
                    let owner_name = p.expect_ident()?;
                    let owner_id = *self
                        .callers
                        .get(&owner_name)
                        .ok_or_else(|| format!("unknown owner caller `{owner_name}`"))?;
                    let uid = *self
                        .units
                        .get(&unit_name)
                        .ok_or_else(|| format!("unknown unit `{unit_name}`"))?;
                    let cid = self.space.units[&uid]
                        .owned_cells
                        .iter()
                        .copied()
                        .find(|c| self.space.cells[c].name == cell_name)
                        .ok_or_else(|| {
                            format!("cell `{cell_name}` is not owned by unit `{unit_name}`")
                        })?;
                    self.space
                        .owner_write_unit_cell(owner_id, self.fiber, uid, cid, new_val)
                        .map_err(|e| format!("{e:?}"))?;
                }
                "checkpoint" => {
                    let snap_name = p.expect_ident()?;
                    let snap = self.space.checkpoint();
                    self.checkpoints.insert(snap_name, snap);
                    snapshots_taken += 1;
                }
                "rollback" => {
                    let snap_name = p.expect_ident()?;
                    let snap = self
                        .checkpoints
                        .get(&snap_name)
                        .cloned()
                        .ok_or_else(|| format!("unknown checkpoint `{snap_name}`"))?;
                    self.space.restore_checkpoint(snap);
                    self.rebuild_indices_from_space();
                }
                "save_snapshot" => {
                    let rel_str = p.expect_str()?;
                    let full_path = match base_dir {
                        Some(d) => d.join(&rel_str),
                        None => Path::new(&rel_str).to_path_buf(),
                    };
                    if let Some(parent) = full_path.parent() {
                        std::fs::create_dir_all(parent).map_err(|e| format!("{e}"))?;
                    }
                    let json = self
                        .space
                        .save_snapshot_json()
                        .map_err(|e| format!("{e:?}"))?;
                    std::fs::write(&full_path, json).map_err(|e| format!("{e}"))?;
                    snapshots_taken += 1;
                }
                "cold_restore" => {
                    let rel_str = p.expect_str()?;
                    let full_path = match base_dir {
                        Some(d) => d.join(&rel_str),
                        None => Path::new(&rel_str).to_path_buf(),
                    };
                    let raw = std::fs::read_to_string(&full_path).map_err(|e| {
                        format!("failed to read snapshot `{}`: {e}", full_path.display())
                    })?;
                    let restored = Space::load_snapshot_json(&raw).map_err(|e| format!("{e:?}"))?;
                    self.space = restored;
                    self.rebuild_indices_from_space();
                }
                "advance_ms" => {
                    let (dt, _) = p.parse_signed_number()?;
                    let cur_t = self.space.fibers[&self.fiber].clock_ms;
                    self.space
                        .advance_until(self.fiber, cur_t + dt.max(0.0))
                        .map_err(|e| format!("{e:?}"))?;
                }
                "lesion_junction_unit" => {
                    let jname = p.expect_ident()?;
                    let jid = *self
                        .junctions
                        .get(&jname)
                        .ok_or_else(|| format!("unknown junction `{jname}`"))?;
                    p.expect(&Tok::LParen)?;
                    let akw = p.expect_ident()?;
                    if akw != "active" {
                        return Err(format!("expected `active`, got `{akw}`"));
                    }
                    p.expect(&Tok::Eq)?;
                    let active = p.parse_bool()?;
                    p.expect(&Tok::RParen)?;

                    let grown_uid = self.space.junctions[&jid]
                        .grown_unit
                        .ok_or_else(|| format!("junction `{jname}` has no grown unit to lesion"))?;
                    self.space
                        .set_unit_active(grown_uid, active)
                        .map_err(|e| format!("{e:?}"))?;
                }
                "lesion_unit" => {
                    let uname = p.expect_ident()?;
                    let uid = *self
                        .units
                        .get(&uname)
                        .ok_or_else(|| format!("unknown unit `{uname}`"))?;
                    p.expect(&Tok::LParen)?;
                    let akw = p.expect_ident()?;
                    if akw != "active" {
                        return Err(format!("expected `active`, got `{akw}`"));
                    }
                    p.expect(&Tok::Eq)?;
                    let active = p.parse_bool()?;
                    p.expect(&Tok::RParen)?;
                    self.space
                        .set_unit_active(uid, active)
                        .map_err(|e| format!("{e:?}"))?;
                }
                "open_bud" => {
                    let bname = p.expect_ident()?;
                    p.expect(&Tok::LParen)?;
                    let mut parents = Vec::new();
                    while !matches!(p.peek(), Some(Tok::RParen)) {
                        let k = p.expect_ident()?;
                        p.expect(&Tok::Eq)?;
                        if k == "parents" {
                            for m in p.parse_ident_list()? {
                                let uid = *self
                                    .units
                                    .get(&m)
                                    .ok_or_else(|| format!("unknown parent unit `{m}`"))?;
                                parents.push(uid);
                            }
                        } else {
                            return Err(format!("unknown `open_bud` attribute `{k}`"));
                        }
                        p.eat_semi_or_comma();
                    }
                    p.expect(&Tok::RParen)?;
                    let bid = self
                        .space
                        .open_bud_pocket(self.root_caller, self.fiber, &bname, parents)
                        .map_err(|e| format!("{e:?}"))?;
                    self.buds.insert(bname, bid);
                }
                "stage_bud" => {
                    let bname = p.expect_ident()?;
                    let bid = *self
                        .buds
                        .get(&bname)
                        .ok_or_else(|| format!("unknown bud pocket `{bname}`"))?;
                    p.expect(&Tok::LParen)?;
                    let cname = p.expect_ident()?;
                    let cid = *self
                        .cells
                        .get(&cname)
                        .ok_or_else(|| format!("unknown public cell `{cname}` in `stage_bud`"))?;
                    p.expect(&Tok::Eq)?;
                    let val = p.parse_value_lit()?;
                    p.expect(&Tok::RParen)?;
                    self.space
                        .stage_bud_cell(self.root_caller, bid, cid, val)
                        .map_err(|e| format!("{e:?}"))?;
                }
                "promote_bud" => {
                    let bname = p.expect_ident()?;
                    let bid = *self
                        .buds
                        .get(&bname)
                        .ok_or_else(|| format!("unknown bud pocket `{bname}`"))?;
                    let mut expect_promoted: Option<bool> = None;
                    if matches!(p.peek(), Some(Tok::Ident(s)) if s == "expect_promoted") {
                        p.next()?;
                        p.expect(&Tok::Eq)?;
                        expect_promoted = Some(p.parse_bool()?);
                    }
                    let outcome = self
                        .space
                        .verify_and_promote_bud(self.root_caller, bid)
                        .map_err(|e| format!("{e:?}"))?;
                    let did_promote = matches!(outcome, BudPromoteOutcome::Promoted { .. });
                    if let Some(exp) = expect_promoted {
                        if did_promote != exp {
                            return Err(format!(
                                "promote_bud `{bname}` expected promoted={exp}, got {outcome:?}"
                            ));
                        }
                        assertions_passed += 1;
                    }
                }
                "assert_cell_eq" => {
                    p.expect(&Tok::LParen)?;
                    let cname = p.expect_ident()?;
                    let cid = *self
                        .cells
                        .get(&cname)
                        .ok_or_else(|| format!("unknown public cell `{cname}`"))?;
                    p.expect(&Tok::Comma)?;
                    let expected = p.parse_value_lit()?;
                    p.expect(&Tok::RParen)?;

                    let actual = self
                        .space
                        .read_cell(self.root_caller, self.fiber, cid)
                        .map_err(|e| format!("{e:?}"))?;
                    if !values_agree(&actual, &expected, 1e-7) {
                        return Err(format!(
                            "assert_cell_eq(`{cname}`) failed: actual {actual} != expected {expected}"
                        ));
                    }
                    assertions_passed += 1;
                }
                other => return Err(format!("unknown `session` statement `{other}`")),
            }
        }
        p.expect(&Tok::RBrace)?;

        let mut public_cell_snapshot = BTreeMap::new();
        for (name, cid) in &self.cells {
            if let Ok(val) = self.space.read_cell(self.root_caller, self.fiber, *cid) {
                public_cell_snapshot.insert(name.clone(), val);
            }
        }

        Ok(SessionRunReport {
            session_name,
            units_mounted,
            junctions_formed,
            constructor_reports,
            actions_invoked,
            snapshots_taken,
            assertions_passed,
            public_cell_snapshot,
            discoveries,
        })
    }
}

enum KvArg {
    Ident(String),
    Val(Value),
    List(Vec<Value>),
}

impl KvArg {
    fn as_ident(&self) -> Option<&str> {
        match self {
            KvArg::Ident(s) => Some(s.as_str()),
            _ => None,
        }
    }

    fn as_val(&self) -> Option<&Value> {
        match self {
            KvArg::Val(v) => Some(v),
            _ => None,
        }
    }

    fn as_list(&self) -> Option<&Vec<Value>> {
        match self {
            KvArg::List(xs) => Some(xs),
            _ => None,
        }
    }
}

fn resolve_cell_kv(
    kv: &BTreeMap<String, KvArg>,
    key: &str,
    cells: &BTreeMap<String, CellId>,
) -> Result<CellId, String> {
    let name = kv
        .get(key)
        .and_then(|x| x.as_ident())
        .ok_or_else(|| format!("missing cell identifier `{key}`"))?;
    cells
        .get(name)
        .copied()
        .ok_or_else(|| format!("unknown cell `{name}` for `{key}`"))
}

fn build_observe_ir_from_kind(
    kind: &str,
    kv: &BTreeMap<String, KvArg>,
    cells: &BTreeMap<String, CellId>,
    obs_ports: &BTreeMap<String, ObservePortId>,
    act_ports: &BTreeMap<String, ActPortId>,
) -> Result<ReactiveObserveIr, String> {
    match kind {
        "active_probe" => {
            let probe_name = kv
                .get("probe")
                .and_then(|x| x.as_ident())
                .ok_or("missing `probe` in active_probe")?;
            let &probe_act = act_ports
                .get(probe_name)
                .ok_or_else(|| format!("unknown probe act `{probe_name}`"))?;
            let probe_payload = kv
                .get("payload")
                .and_then(|x| x.as_val())
                .cloned()
                .unwrap_or_else(|| Value::Text("PING".into()));
            let echo_cell = resolve_cell_kv(kv, "echo", cells)?;
            let raw_echo_tap_cell = resolve_cell_kv(kv, "tap", cells)?;
            let allocated_sense_cell = resolve_cell_kv(kv, "out", cells)?;
            let positive_echoes = kv
                .get("positive")
                .and_then(|x| x.as_list())
                .cloned()
                .ok_or("missing `positive = [...]` in active_probe")?;
            Ok(ReactiveObserveIr::ActiveProbeEcho {
                probe_act,
                probe_payload,
                echo_cell,
                raw_echo_tap_cell,
                positive_echoes,
                allocated_sense_cell,
            })
        }
        "tap_exapt" => {
            let up_name = kv
                .get("upstream")
                .and_then(|x| x.as_ident())
                .ok_or("missing `upstream` in tap_exapt")?;
            let &upstream_obs = obs_ports
                .get(up_name)
                .ok_or_else(|| format!("unknown upstream obs `{up_name}`"))?;
            let raw_echo_tap_cell = resolve_cell_kv(kv, "tap", cells)?;
            let allocated_sense_cell = resolve_cell_kv(kv, "out", cells)?;
            let positive_echoes = kv
                .get("positive")
                .and_then(|x| x.as_list())
                .cloned()
                .ok_or("missing `positive = [...]` in tap_exapt")?;
            Ok(ReactiveObserveIr::TapExaptation {
                upstream_obs,
                raw_echo_tap_cell,
                positive_echoes,
                allocated_sense_cell,
            })
        }
        "edge_toggle" => {
            let up_name = kv
                .get("upstream")
                .and_then(|x| x.as_ident())
                .ok_or("missing `upstream` in edge_toggle")?;
            let &upstream_obs = obs_ports
                .get(up_name)
                .ok_or_else(|| format!("unknown upstream obs `{up_name}`"))?;
            let pass_upstream = kv
                .get("pass")
                .and_then(|x| x.as_val())
                .cloned()
                .unwrap_or(Value::ExactInt(1));
            let edge_from = kv
                .get("from")
                .and_then(|x| x.as_val())
                .cloned()
                .ok_or("missing `from` in edge_toggle")?;
            let edge_to = kv
                .get("to")
                .and_then(|x| x.as_val())
                .cloned()
                .ok_or("missing `to` in edge_toggle")?;
            let active_phase = kv
                .get("phase")
                .and_then(|x| x.as_val())
                .and_then(|v| v.as_exact_int())
                .unwrap_or(0);
            let allocated_prev_cell = resolve_cell_kv(kv, "prev", cells)?;
            let allocated_toggle_cell = resolve_cell_kv(kv, "toggle", cells)?;
            let allocated_sense_cell = resolve_cell_kv(kv, "out", cells)?;
            Ok(ReactiveObserveIr::EdgeToggle {
                upstream_obs,
                pass_upstream,
                edge_from,
                edge_to,
                active_phase,
                allocated_prev_cell,
                allocated_toggle_cell,
                allocated_sense_cell,
            })
        }
        "temporal_latch" => Ok(ReactiveObserveIr::TemporalLatch {
            trigger_cell: resolve_cell_kv(kv, "trigger", cells)?,
            set_when_equals: kv
                .get("set")
                .and_then(|x| x.as_val())
                .cloned()
                .ok_or("missing `set` in temporal_latch")?,
            clear_cell: resolve_cell_kv(kv, "clear", cells)?,
            clear_when_equals: kv
                .get("reset")
                .and_then(|x| x.as_val())
                .cloned()
                .ok_or("missing `reset` in temporal_latch")?,
            allocated_latch_cell: resolve_cell_kv(kv, "out", cells)?,
        }),
        "event_order" => Ok(ReactiveObserveIr::EventOrder {
            cell_a: resolve_cell_kv(kv, "first_cell", cells)?,
            val_a: kv
                .get("first_val")
                .and_then(|x| x.as_val())
                .cloned()
                .ok_or("missing `first_val`")?,
            cell_b: resolve_cell_kv(kv, "second_cell", cells)?,
            val_b: kv
                .get("second_val")
                .and_then(|x| x.as_val())
                .cloned()
                .ok_or("missing `second_val`")?,
            allocated_order_cell: resolve_cell_kv(kv, "out", cells)?,
        }),
        other => Err(format!("unknown `observe` form `{other}`")),
    }
}

fn build_action_ir_from_maps(
    kw: &str,
    kv: &BTreeMap<String, KvArg>,
    obs_ports: &BTreeMap<String, ObservePortId>,
    act_ports: &BTreeMap<String, ActPortId>,
) -> Result<ClosedLoopActionIr, String> {
    let resolve_act = |key: &str| -> Result<ActPortId, String> {
        let name = kv
            .get(key)
            .and_then(|x| x.as_ident())
            .ok_or_else(|| format!("missing `{key}` in `{kw}`"))?;
        act_ports
            .get(name)
            .copied()
            .ok_or_else(|| format!("unknown act port `{name}` in `{kw}`"))
    };
    let resolve_prep = || -> Result<Option<(ActPortId, Value)>, String> {
        if let Some(pname) = kv.get("prep").and_then(|x| x.as_ident()) {
            let &paid = act_ports
                .get(pname)
                .ok_or_else(|| format!("unknown prep act `{pname}`"))?;
            let parg = kv
                .get("prep_arg")
                .and_then(|x| x.as_val())
                .cloned()
                .ok_or("missing `prep_arg`")?;
            Ok(Some((paid, parg)))
        } else {
            Ok(None)
        }
    };

    match kw {
        "open_loop_sequence" => Ok(ClosedLoopActionIr::OpenLoopCalibratedSequence {
            prep_act: resolve_prep()?,
            commit_act: resolve_act("commit")?,
        }),
        "guarded_sequence" => {
            let obs_name = kv
                .get("obs")
                .and_then(|x| x.as_ident())
                .ok_or("missing `obs` in guarded_sequence")?;
            let &window_obs = obs_ports
                .get(obs_name)
                .ok_or_else(|| format!("unknown observe port `{obs_name}`"))?;
            let pass_value = kv
                .get("pass")
                .and_then(|x| x.as_val())
                .cloned()
                .ok_or("missing `pass` in guarded_sequence")?;
            let known_busy_echoes = kv
                .get("busy")
                .and_then(|x| x.as_list())
                .cloned()
                .unwrap_or_default();
            Ok(ClosedLoopActionIr::GuardedActionSequence {
                window_obs,
                pass_value,
                known_busy_echoes,
                prep_act: resolve_prep()?,
                commit_act: resolve_act("commit")?,
            })
        }
        "precondition_chain" => {
            let obs_name = kv
                .get("obs")
                .and_then(|x| x.as_ident())
                .ok_or("missing `obs` in precondition_chain")?;
            let &readiness_obs = obs_ports
                .get(obs_name)
                .ok_or_else(|| format!("unknown observe port `{obs_name}`"))?;
            let ready_value = kv
                .get("ready")
                .and_then(|x| x.as_val())
                .cloned()
                .ok_or("missing `ready` in precondition_chain")?;
            let busy_avoid_obs = if let Some(bname) = kv.get("busy_obs").and_then(|x| x.as_ident())
            {
                let &bid = obs_ports
                    .get(bname)
                    .ok_or_else(|| format!("unknown busy_obs `{bname}`"))?;
                let bval = kv
                    .get("busy_val")
                    .and_then(|x| x.as_val())
                    .cloned()
                    .unwrap_or(Value::ExactInt(1));
                Some((bid, bval))
            } else {
                None
            };
            Ok(ClosedLoopActionIr::PreconditionFeedbackChain {
                busy_avoid_obs,
                readiness_obs,
                ready_value,
                prep_act: resolve_prep()?,
                commit_act: resolve_act("commit")?,
                timeout_ms: 100.0,
            })
        }
        other => Err(format!("unknown frozen action form `{other}`")),
    }
}

pub fn execute_session_with_space(path: &Path) -> Result<(SpaceSession, SessionRunReport), String> {
    let target = if path.is_dir() {
        path.join("session.lo")
    } else {
        path.to_path_buf()
    };
    let src = std::fs::read_to_string(&target)
        .map_err(|e| format!("failed to read `{}`: {e}", target.display()))?;
    let mut sess = SpaceSession::new("live_session");
    let rep = sess.execute_session_str(&src, target.parent())?;
    Ok((sess, rep))
}

pub fn execute_session_file(path: &Path) -> Result<SessionRunReport, String> {
    execute_session_with_space(path).map(|(_, rep)| rep)
}
