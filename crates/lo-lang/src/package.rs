//! Modular `.lo` `unit` package loader and live multi-package encounter `session` executor.
//!
//! Enables independently authored `.lo` packages (`01_unit_a.lo`, `02_unit_b.lo`,
//! `03_consumer_c.lo`, `04_downstream_d.lo`) to be dynamically mounted into a shared `Space`,
//! form contact `Junction`s under finite trace window `W` and finite transport delay `d`, grow
//! first-class `Unit`s via non-omniscient local constructors, and pass surgical lesion audits.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use lo_constructors::{grow_junction_circuits, SynthesisBudget, SynthesisReport};
use lo_core::{
    values_agree, ActPortId, CallerId, CellId, Charter, FiberId, JunctionId, ObservePortId, Rights,
    UnitId, Value,
};
use lo_ir::{BaseUnitAction, ClosedLoopActionIr, EffectContract, OpGraph};
use lo_kernel::{ContactCoupling, Maturity, OperatorBody, Space, UnitOrigin};
use serde::{Deserialize, Serialize};

use crate::blueprint::{tokenize, Parser, Tok};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct UnitMountReport {
    pub unit_id: UnitId,
    pub unit_name: String,
    pub owner_name: String,
    pub public_cells: Vec<String>,
    pub private_cells: Vec<String>,
    pub act_ports: Vec<String>,
    pub responsiveness_promises: usize,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SessionRunReport {
    pub session_name: String,
    pub units_mounted: Vec<String>,
    pub junctions_formed: Vec<String>,
    pub junction_growth_reports: Vec<(String, SynthesisReport, SynthesisReport)>,
    pub actions_invoked: usize,
    pub assertions_passed: usize,
    pub public_cell_snapshot: BTreeMap<String, Value>,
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
        }
    }

    pub fn ensure_caller(&mut self, name: &str, rights: Rights) -> Result<CallerId, String> {
        if let Some(&cid) = self.callers.get(name) {
            return Ok(cid);
        }
        let cid = CallerId(self.next_caller_id);
        self.next_caller_id += 1;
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

    pub fn mount_unit_str(
        &mut self,
        src: &str,
        source_path: Option<String>,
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

        // Pre-mount unit record, then populate owned/private cells, operators, acts, and promises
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

        let mut local_cells: BTreeMap<String, CellId> = BTreeMap::new();
        let mut public_cell_names = Vec::new();
        let mut private_cell_names = Vec::new();
        let mut act_port_names = Vec::new();
        let mut resp_count = 0usize;

        while !matches!(p.peek(), Some(Tok::RBrace) | None) {
            p.eat_semi_if_present();
            if matches!(p.peek(), Some(Tok::RBrace) | None) {
                break;
            }
            let stmt = p.expect_ident()?;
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
                    let init_val = p.parse_value_lit()?;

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
                "operator" => {
                    let oname = p.expect_ident()?;
                    p.expect(&Tok::Arrow)?;
                    let out_name = p.expect_ident()?;
                    let &out_cid = local_cells.get(&out_name).ok_or_else(|| {
                        format!("unknown cell `{out_name}` in unit `{unit_name}`")
                    })?;
                    p.expect(&Tok::LBrace)?;
                    let mut g = OpGraph::new(&oname);
                    let expr = p.parse_expr(&mut g, &local_cells)?;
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
                "act" => {
                    let aname = p.expect_ident()?;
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
                                        .or_else(|| self.cells.get(&wname))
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
                    let body_kind = p.expect_ident()?;
                    p.expect(&Tok::LParen)?;
                    let mut kv: BTreeMap<String, TokOrVal> = BTreeMap::new();
                    while !matches!(p.peek(), Some(Tok::RParen)) {
                        let k = p.expect_ident()?;
                        p.expect(&Tok::Eq)?;
                        let v = match p.peek().cloned() {
                            Some(Tok::Ident(id_s)) => {
                                p.next()?;
                                TokOrVal::Ident(id_s)
                            }
                            _ => TokOrVal::Val(p.parse_value_lit()?),
                        };
                        kv.insert(k, v);
                        p.eat_semi_or_comma();
                    }
                    p.expect(&Tok::RParen)?;
                    p.eat_semi_if_present();
                    p.expect(&Tok::RBrace)?;

                    let resolve_local_cell = |key: &str| -> Result<CellId, String> {
                        let cname = kv.get(key).and_then(|x| x.as_ident()).ok_or_else(|| {
                            format!("missing cell identifier `{key}` in `{body_kind}`")
                        })?;
                        local_cells
                            .get(cname)
                            .or_else(|| self.cells.get(cname))
                            .copied()
                            .ok_or_else(|| format!("unknown cell `{cname}` in `{body_kind}`"))
                    };
                    let resolve_val = |key: &str| -> Result<Value, String> {
                        kv.get(key)
                            .and_then(|x| x.as_val())
                            .cloned()
                            .ok_or_else(|| format!("missing literal `{key}` in `{body_kind}`"))
                    };

                    let action_ir = match body_kind.as_str() {
                        "write_cell" => ClosedLoopActionIr::BaseAction(BaseUnitAction::WriteCell {
                            target_cell: resolve_local_cell("target")?,
                        }),
                        "bounded_micro_ping" => {
                            let max_r = resolve_val("max_safe_rate")?
                                .to_numeric_scalar()
                                .ok_or("max_safe_rate must be numeric")?;
                            ClosedLoopActionIr::BaseAction(BaseUnitAction::BoundedMicroPing {
                                rate_cell: resolve_local_cell("rate")?,
                                max_safe_rate: max_r,
                                probe_out_cell: resolve_local_cell("probe_out")?,
                                ping_token: resolve_val("token")?,
                            })
                        }
                        "arm_hidden_state" => {
                            ClosedLoopActionIr::BaseAction(BaseUnitAction::ArmHiddenState {
                                hidden_state_cell: resolve_local_cell("hidden")?,
                                armed_value: resolve_val("armed_val")?,
                                receipt_cell: resolve_local_cell("receipt")?,
                                ack_value: resolve_val("ack")?,
                            })
                        }
                        "echo_hidden_readiness" => {
                            ClosedLoopActionIr::BaseAction(BaseUnitAction::EchoHiddenReadiness {
                                hidden_state_cell: resolve_local_cell("hidden")?,
                                armed_value: resolve_val("armed_val")?,
                                echo_cell: resolve_local_cell("echo")?,
                                echo_if_armed: resolve_val("when_armed")?,
                                echo_if_unarmed: resolve_val("when_unarmed")?,
                            })
                        }
                        "gated_commit" => {
                            ClosedLoopActionIr::BaseAction(BaseUnitAction::GatedCommit {
                                hidden_state_cell: resolve_local_cell("hidden")?,
                                armed_value: resolve_val("armed_val")?,
                                unarmed_value: resolve_val("unarmed_val")?,
                                external_outcome_cell: resolve_local_cell("outcome")?,
                                success_outcome: resolve_val("on_armed")?,
                                dropped_outcome: resolve_val("on_unarmed")?,
                            })
                        }
                        "composite_batch" => {
                            let intent_val = resolve_val("bind_intent")?;
                            let Value::Text(intent_str) = intent_val else {
                                return Err("`bind_intent` must be a string literal".into());
                            };
                            let inner_act = self
                                .space
                                .resolve_act_port_by_intent(&intent_str)
                                .map_err(|e| format!("{e:?}"))?;
                            let blen = resolve_val("batch_len")?
                                .as_exact_int()
                                .ok_or("`batch_len` must be integer")?
                                as usize;
                            ClosedLoopActionIr::CompositeBatch {
                                inner_act,
                                batch_len: blen,
                                summary_cell: resolve_local_cell("summary")?,
                            }
                        }
                        other => return Err(format!("unknown action primitive `{other}`")),
                    };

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

        Ok(UnitMountReport {
            unit_id: uid,
            unit_name,
            owner_name,
            public_cells: public_cell_names,
            private_cells: private_cell_names,
            act_ports: act_port_names,
            responsiveness_promises: resp_count,
        })
    }

    pub fn execute_session_str(
        &mut self,
        src: &str,
        base_dir: Option<&Path>,
    ) -> Result<SessionRunReport, String> {
        let toks = tokenize(src)?;
        let mut p = Parser::new(toks);

        let kw = p.expect_ident()?;
        if kw != "session" {
            return Err(format!("expected `session <name> {{ ... }}`, got `{kw}`"));
        }
        let session_name = p.expect_ident()?;
        self.space.name = session_name.clone();
        p.expect(&Tok::LBrace)?;

        let mut units_mounted = Vec::new();
        let mut junctions_formed = Vec::new();
        let mut junction_growth_reports = Vec::new();
        let mut actions_invoked = 0usize;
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
                    let rep = self.mount_unit_file(&full_path)?;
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
                                        format!("unknown or private cell `{c}` in junction visible list")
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
                            "coupling" => {
                                p.expect(&Tok::LParen)?;
                                let trig_c_name = p.expect_ident()?;
                                let trig_cid = *self.cells.get(&trig_c_name).ok_or_else(|| {
                                    format!("unknown coupling trigger cell `{trig_c_name}`")
                                })?;
                                p.expect(&Tok::EqEq)?;
                                let trig_val = p.parse_value_lit()?;
                                p.expect(&Tok::Arrow)?;
                                let resp_act_name = p.expect_ident()?;
                                let resp_aid =
                                    *self.act_ports.get(&resp_act_name).ok_or_else(|| {
                                        format!("unknown coupling responder act `{resp_act_name}`")
                                    })?;
                                p.expect(&Tok::RParen)?;
                                couplings.push(ContactCoupling {
                                    trigger_cell: trig_cid,
                                    trigger_match: Some(trig_val),
                                    responder_act: resp_aid,
                                });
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

                    for &oid in &obs_rep.published_observe_ports {
                        let oname = self.space.observe_ports[&oid].name.clone();
                        self.observe_ports.insert(oname, oid);
                    }
                    for &aid in &act_rep.published_act_ports {
                        let aname = self.space.act_ports[&aid].name.clone();
                        self.act_ports.insert(aname, aid);
                    }
                    for &cid in &obs_rep.allocated_cells {
                        let cname = self.space.cells[&cid].name.clone();
                        self.cells.insert(cname, cid);
                    }
                    junction_growth_reports.push((jname, obs_rep, act_rep));
                }
                "invoke_intent" => {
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
                    if matches!(p.peek(), Some(Tok::Ident(s)) if s == "expect_verified") {
                        p.next()?;
                        p.expect(&Tok::Eq)?;
                        expect_verified = Some(p.parse_bool()?);
                    }

                    let rec = self
                        .space
                        .invoke_by_effect_intent(caller_id, self.fiber, &intent, arg_val)
                        .map_err(|e| format!("{e:?}"))?;
                    actions_invoked += 1;

                    if let Some(exp) = expect_verified {
                        if rec.is_verified() != exp {
                            return Err(format!(
                                "invoke_intent `{intent}` expected verified={exp}, got {rec:?}"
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
            junction_growth_reports,
            actions_invoked,
            assertions_passed,
            public_cell_snapshot,
        })
    }
}

enum TokOrVal {
    Ident(String),
    Val(Value),
}

impl TokOrVal {
    fn as_ident(&self) -> Option<&str> {
        match self {
            TokOrVal::Ident(s) => Some(s.as_str()),
            _ => None,
        }
    }

    fn as_val(&self) -> Option<&Value> {
        match self {
            TokOrVal::Val(v) => Some(v),
            _ => None,
        }
    }
}

pub fn execute_session_file(path: &Path) -> Result<SessionRunReport, String> {
    let target = if path.is_dir() {
        path.join("session.lo")
    } else {
        path.to_path_buf()
    };
    let src = std::fs::read_to_string(&target)
        .map_err(|e| format!("failed to read `{}`: {e}", target.display()))?;
    let mut sess = SpaceSession::new("live_session");
    sess.execute_session_str(&src, target.parent())
}
