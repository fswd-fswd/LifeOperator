//! Executable `.lo` declarative `space` blueprint parser & compiler.
//!
//! Lowers human-readable `space` blueprints directly into `lo-kernel::Space` cells, capability
//! `Charter`s, `OpGraph` promises (with automatic `i128` exact-integer commitment preservation
//! even above `2^53`), downstream `Operator` couplings, autonomous port discovery, and assertions.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use lo_core::{CallerId, CellId, Charter, LoError, PortId, Relation, Rights, Value};
use lo_evolve::{discover_emergent_ports_from_space, GenesisDiagnosis};
use lo_ir::{CoordRef, IrOp, NodeId, OpGraph, RelationOp};
use lo_kernel::{Maturity, OperatorBody, Space, SteerOutcome};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct BlueprintRunReport {
    pub space_name: String,
    pub cells_registered: usize,
    pub promises_committed: usize,
    pub operators_mounted: usize,
    pub emergent_ports_born: Vec<String>,
    pub steer_actions_applied: usize,
    pub assertions_passed: usize,
    pub final_cells: BTreeMap<String, Value>,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Tok {
    Ident(String),
    IntLit(i128),
    FloatLit(f64),
    StrLit(String),
    Colon,
    Semi,
    Comma,
    Eq,
    EqEq,
    NotEq,
    Lt,
    Gt,
    Dot,
    Arrow,
    Plus,
    Minus,
    Star,
    LParen,
    RParen,
    LBrace,
    RBrace,
    LBracket,
    RBracket,
}

pub(crate) fn tokenize(src: &str) -> Result<Vec<Tok>, String> {
    // First strip inline block comments `/* ... */`
    let mut block_stripped = String::with_capacity(src.len());
    let mut rest = src;
    while let Some(start) = rest.find("/*") {
        block_stripped.push_str(&rest[..start]);
        block_stripped.push(' ');
        let after_open = &rest[start + 2..];
        let Some(end) = after_open.find("*/") else {
            return Err("unterminated `/* ... */` block comment".into());
        };
        rest = &after_open[end + 2..];
    }
    block_stripped.push_str(rest);

    let mut cleaned = String::with_capacity(block_stripped.len());
    for line in block_stripped.lines() {
        let no_comment = match (line.find("//"), line.find('#')) {
            (Some(a), Some(b)) => &line[..a.min(b)],
            (Some(a), None) => &line[..a],
            (None, Some(b)) => &line[..b],
            (None, None) => line,
        };
        cleaned.push_str(no_comment);
        cleaned.push('\n');
    }

    let chars: Vec<char> = cleaned.chars().collect();
    let mut i = 0;
    let mut out = Vec::new();

    while i < chars.len() {
        let ch = chars[i];
        if ch.is_whitespace() {
            i += 1;
            continue;
        }
        if ch == '"' {
            i += 1;
            let start = i;
            while i < chars.len() && chars[i] != '"' {
                i += 1;
            }
            if i >= chars.len() {
                return Err("unterminated string literal".into());
            }
            let s: String = chars[start..i].iter().collect();
            i += 1;
            out.push(Tok::StrLit(s));
            continue;
        }
        if ch == '=' && i + 1 < chars.len() && chars[i + 1] == '=' {
            out.push(Tok::EqEq);
            i += 2;
            continue;
        }
        if ch == '!' && i + 1 < chars.len() && chars[i + 1] == '=' {
            out.push(Tok::NotEq);
            i += 2;
            continue;
        }
        if ch == '-' && i + 1 < chars.len() && chars[i + 1] == '>' {
            out.push(Tok::Arrow);
            i += 2;
            continue;
        }
        match ch {
            '<' => {
                out.push(Tok::Lt);
                i += 1;
                continue;
            }
            '>' => {
                out.push(Tok::Gt);
                i += 1;
                continue;
            }
            '.' => {
                out.push(Tok::Dot);
                i += 1;
                continue;
            }
            ':' => {
                out.push(Tok::Colon);
                i += 1;
                continue;
            }
            ';' => {
                out.push(Tok::Semi);
                i += 1;
                continue;
            }
            ',' => {
                out.push(Tok::Comma);
                i += 1;
                continue;
            }
            '=' => {
                out.push(Tok::Eq);
                i += 1;
                continue;
            }
            '+' => {
                out.push(Tok::Plus);
                i += 1;
                continue;
            }
            '-' => {
                out.push(Tok::Minus);
                i += 1;
                continue;
            }
            '*' => {
                out.push(Tok::Star);
                i += 1;
                continue;
            }
            '(' => {
                out.push(Tok::LParen);
                i += 1;
                continue;
            }
            ')' => {
                out.push(Tok::RParen);
                i += 1;
                continue;
            }
            '{' => {
                out.push(Tok::LBrace);
                i += 1;
                continue;
            }
            '}' => {
                out.push(Tok::RBrace);
                i += 1;
                continue;
            }
            '[' => {
                out.push(Tok::LBracket);
                i += 1;
                continue;
            }
            ']' => {
                out.push(Tok::RBracket);
                i += 1;
                continue;
            }
            _ => {}
        }

        if ch.is_ascii_digit() {
            let start = i;
            let mut is_float = false;
            while i < chars.len()
                && (chars[i].is_ascii_digit()
                    || chars[i] == '.'
                    || chars[i] == 'e'
                    || chars[i] == 'E'
                    || ((chars[i] == '+' || chars[i] == '-')
                        && (chars[i - 1] == 'e' || chars[i - 1] == 'E'))
                    || chars[i] == '_')
            {
                if chars[i] == '.' || chars[i] == 'e' || chars[i] == 'E' {
                    is_float = true;
                }
                i += 1;
            }
            let raw: String = chars[start..i].iter().filter(|&&c| c != '_').collect();
            if is_float {
                let f: f64 = raw
                    .parse()
                    .map_err(|e| format!("invalid float `{raw}`: {e}"))?;
                out.push(Tok::FloatLit(f));
            } else {
                let n: i128 = raw
                    .parse()
                    .map_err(|e| format!("invalid integer `{raw}`: {e}"))?;
                out.push(Tok::IntLit(n));
            }
            continue;
        }

        if ch.is_ascii_alphabetic() || ch == '_' {
            let start = i;
            while i < chars.len() && (chars[i].is_ascii_alphanumeric() || chars[i] == '_') {
                i += 1;
            }
            let s: String = chars[start..i].iter().collect();
            out.push(Tok::Ident(s));
            continue;
        }

        return Err(format!("unexpected character `{ch}` in .lo source"));
    }

    Ok(out)
}

pub(crate) struct Parser {
    pub(crate) toks: Vec<Tok>,
    pub(crate) pos: usize,
    pub(crate) relay_fields: Vec<String>,
}

impl Parser {
    pub(crate) fn new(toks: Vec<Tok>) -> Self {
        Self {
            toks,
            pos: 0,
            relay_fields: Vec::new(),
        }
    }

    pub(crate) fn peek(&self) -> Option<&Tok> {
        self.toks.get(self.pos)
    }

    pub(crate) fn next(&mut self) -> Result<Tok, String> {
        let t = self
            .toks
            .get(self.pos)
            .cloned()
            .ok_or_else(|| "unexpected end of .lo file".to_string())?;
        self.pos += 1;
        Ok(t)
    }

    pub(crate) fn eat_semi_or_comma(&mut self) {
        while matches!(self.peek(), Some(Tok::Semi | Tok::Comma)) {
            self.pos += 1;
        }
    }

    pub(crate) fn eat_semi_if_present(&mut self) {
        while matches!(self.peek(), Some(Tok::Semi)) {
            self.pos += 1;
        }
    }

    pub(crate) fn expect(&mut self, expected: &Tok) -> Result<(), String> {
        let got = self.next()?;
        if &got == expected {
            Ok(())
        } else {
            Err(format!("expected {expected:?}, got {got:?}"))
        }
    }

    pub(crate) fn expect_ident(&mut self) -> Result<String, String> {
        match self.next()? {
            Tok::Ident(s) => Ok(s),
            other => Err(format!("expected identifier, got {other:?}")),
        }
    }

    pub(crate) fn expect_str(&mut self) -> Result<String, String> {
        match self.next()? {
            Tok::StrLit(s) => Ok(s),
            other => Err(format!("expected string literal, got {other:?}")),
        }
    }

    pub(crate) fn parse_bool(&mut self) -> Result<bool, String> {
        match self.expect_ident()?.as_str() {
            "true" => Ok(true),
            "false" => Ok(false),
            other => Err(format!("expected boolean `true` or `false`, got `{other}`")),
        }
    }

    pub(crate) fn parse_value_lit(&mut self) -> Result<Value, String> {
        match self.peek().cloned() {
            Some(Tok::Ident(s)) if s == "links" => self.parse_links(),
            Some(Tok::StrLit(s)) => {
                self.pos += 1;
                Ok(Value::Text(s))
            }
            Some(Tok::Ident(b)) if b == "true" || b == "false" => {
                self.pos += 1;
                Ok(Value::Bool(b == "true"))
            }
            Some(Tok::Plus | Tok::Minus | Tok::IntLit(_) | Tok::FloatLit(_)) => {
                let (f, i_opt) = self.parse_signed_number()?;
                if let Some(iv) = i_opt {
                    let iv64 =
                        i64::try_from(iv).map_err(|_| format!("integer {iv} overflows i64"))?;
                    Ok(Value::ExactInt(iv64))
                } else {
                    Ok(Value::Float(f))
                }
            }
            other => Err(format!("expected value literal, got {other:?}")),
        }
    }

    fn parse_links(&mut self) -> Result<Value, String> {
        self.next()?;
        self.expect(&Tok::LParen)?;
        let mut pairs = BTreeSet::new();
        let field = |p: &mut Self| -> Result<i64, String> {
            let (_, value) = p.parse_signed_number()?;
            value
                .and_then(|n| i64::try_from(n).ok())
                .ok_or_else(|| "links requires pairs of exact i64 integers".into())
        };
        if !matches!(self.peek(), Some(Tok::RParen)) {
            loop {
                let from = field(self)?;
                self.expect(&Tok::Comma)?;
                pairs.insert((from, field(self)?));
                if pairs.len() > Relation::LIMIT {
                    return Err("too many pairs in links".into());
                }
                if !matches!(self.peek(), Some(Tok::Comma)) {
                    break;
                }
                self.next()?;
            }
        }
        self.expect(&Tok::RParen)?;
        Ok(Value::Relation(
            Relation::try_from(pairs).map_err(|e| e.to_string())?,
        ))
    }

    pub(crate) fn parse_value_list(&mut self) -> Result<Vec<Value>, String> {
        self.expect(&Tok::LBracket)?;
        let mut vals = Vec::new();
        while !matches!(self.peek(), Some(Tok::RBracket)) {
            vals.push(self.parse_value_lit()?);
            if matches!(self.peek(), Some(Tok::Comma)) {
                self.pos += 1;
            }
        }
        self.expect(&Tok::RBracket)?;
        Ok(vals)
    }

    pub(crate) fn parse_ident_list(&mut self) -> Result<Vec<String>, String> {
        self.expect(&Tok::LBracket)?;
        let mut out = Vec::new();
        while !matches!(self.peek(), Some(Tok::RBracket)) {
            out.push(self.expect_ident()?);
            if matches!(self.peek(), Some(Tok::Comma)) {
                self.pos += 1;
            }
        }
        self.expect(&Tok::RBracket)?;
        Ok(out)
    }

    pub(crate) fn parse_signed_number(&mut self) -> Result<(f64, Option<i128>), String> {
        let mut sign = 1.0_f64;
        let mut isign = 1_i128;
        if matches!(self.peek(), Some(Tok::Minus)) {
            self.pos += 1;
            sign = -1.0;
            isign = -1;
        } else if matches!(self.peek(), Some(Tok::Plus)) {
            self.pos += 1;
        }
        match self.next()? {
            Tok::IntLit(n) => {
                let signed = n * isign;
                Ok((signed as f64, Some(signed)))
            }
            Tok::FloatLit(f) => Ok((f * sign, None)),
            other => Err(format!("expected numeric literal, got {other:?}")),
        }
    }

    pub(crate) fn parse_coord_ref(
        &mut self,
        cells: &BTreeMap<String, CellId>,
    ) -> Result<CoordRef, String> {
        let name = self.expect_ident()?;
        let &cid = cells
            .get(&name)
            .ok_or_else(|| format!("unknown cell `{name}`"))?;
        let mut lag = 0usize;
        if matches!(self.peek(), Some(Tok::LBracket)) {
            self.pos += 1;
            if matches!(self.peek(), Some(Tok::Minus)) {
                self.pos += 1;
            }
            match self.next()? {
                Tok::IntLit(n) if n >= 0 => lag = n as usize,
                other => return Err(format!("invalid lag index {other:?}")),
            }
            self.expect(&Tok::RBracket)?;
        }
        Ok(CoordRef::lagged(cid, lag))
    }

    pub(crate) fn parse_cond_or_expr(
        &mut self,
        g: &mut OpGraph,
        cells: &BTreeMap<String, CellId>,
    ) -> Result<NodeId, String> {
        let lhs = self.parse_expr(g, cells)?;
        match self.peek().cloned() {
            Some(Tok::EqEq) => {
                self.pos += 1;
                let rhs = self.parse_expr(g, cells)?;
                Ok(g.push(IrOp::Eq {
                    a: lhs,
                    b: rhs,
                    tol: 1e-9,
                }))
            }
            Some(Tok::NotEq) => {
                self.pos += 1;
                let rhs = self.parse_expr(g, cells)?;
                let eq = g.push(IrOp::Eq {
                    a: lhs,
                    b: rhs,
                    tol: 1e-9,
                });
                let one = g.push(IrOp::Const(Value::ExactInt(1)));
                Ok(g.push(IrOp::Sub(one, eq)))
            }
            Some(Tok::Lt) => {
                self.pos += 1;
                let rhs = self.parse_expr(g, cells)?;
                Ok(g.push(IrOp::Lt(lhs, rhs)))
            }
            Some(Tok::Gt) => {
                self.pos += 1;
                let rhs = self.parse_expr(g, cells)?;
                Ok(g.push(IrOp::Lt(rhs, lhs)))
            }
            _ => Ok(lhs),
        }
    }

    pub(crate) fn parse_expr(
        &mut self,
        g: &mut OpGraph,
        cells: &BTreeMap<String, CellId>,
    ) -> Result<NodeId, String> {
        let mut lhs = self.parse_term(g, cells)?;
        loop {
            match self.peek() {
                Some(Tok::Plus) => {
                    self.pos += 1;
                    let rhs = self.parse_term(g, cells)?;
                    lhs = g.push(IrOp::Add(lhs, rhs));
                }
                Some(Tok::Minus) => {
                    self.pos += 1;
                    let rhs = self.parse_term(g, cells)?;
                    lhs = g.push(IrOp::Sub(lhs, rhs));
                }
                _ => break,
            }
        }
        Ok(lhs)
    }

    fn parse_term(
        &mut self,
        g: &mut OpGraph,
        cells: &BTreeMap<String, CellId>,
    ) -> Result<NodeId, String> {
        let mut lhs = self.parse_factor(g, cells)?;
        while matches!(self.peek(), Some(Tok::Star)) {
            self.pos += 1;
            let rhs = self.parse_factor(g, cells)?;
            lhs = g.push(IrOp::Mul(lhs, rhs));
        }
        Ok(lhs)
    }

    fn parse_factor(
        &mut self,
        g: &mut OpGraph,
        cells: &BTreeMap<String, CellId>,
    ) -> Result<NodeId, String> {
        match self.peek().cloned() {
            Some(Tok::Minus) => {
                self.pos += 1;
                let inner = self.parse_factor(g, cells)?;
                let neg1 = g.push(IrOp::Const(Value::ExactInt(-1)));
                Ok(g.push(IrOp::Mul(neg1, inner)))
            }
            Some(Tok::Plus) => {
                self.pos += 1;
                self.parse_factor(g, cells)
            }
            Some(Tok::LParen) => {
                self.pos += 1;
                let e = self.parse_cond_or_expr(g, cells)?;
                self.expect(&Tok::RParen)?;
                Ok(e)
            }
            Some(Tok::StrLit(s)) => {
                self.pos += 1;
                Ok(g.push(IrOp::Const(Value::Text(s))))
            }
            Some(Tok::IntLit(n)) => {
                self.pos += 1;
                let i =
                    i64::try_from(n).map_err(|_| format!("integer literal {n} overflows i64"))?;
                Ok(g.push(IrOp::Const(Value::ExactInt(i))))
            }
            Some(Tok::FloatLit(f)) => {
                self.pos += 1;
                Ok(g.push(IrOp::Const(Value::Float(f))))
            }
            Some(Tok::Ident(id)) if self.relay_fields.contains(&id) => {
                self.pos += 1;
                let record = g.push(IrOp::Arg);
                Ok(g.push(IrOp::RecordGet {
                    record,
                    pointer: format!("/{id}"),
                }))
            }
            Some(Tok::Ident(id)) if id == "arg" => {
                self.pos += 1;
                Ok(g.push(IrOp::Arg))
            }
            Some(Tok::Ident(id)) if id == "true" || id == "false" => {
                self.pos += 1;
                Ok(g.push(IrOp::Const(Value::Bool(id == "true"))))
            }
            // In "post port(arg)" the parentheses belong to the statement.
            // Existing cell and capture names must still resolve as addresses.
            Some(Tok::Ident(id))
                if !cells.contains_key(&id)
                    && matches!(self.toks.get(self.pos + 1), Some(Tok::LParen)) =>
            {
                if id == "links" {
                    return Ok(g.push(IrOp::Const(self.parse_links()?)));
                }
                let op = RelationOp::from_name(&id)
                    .ok_or_else(|| format!("unknown function or cell `{id}`"))?;
                self.next()?;
                self.expect(&Tok::LParen)?;
                let mut args = Vec::new();
                for i in 0..op.arity() {
                    if i > 0 {
                        self.expect(&Tok::Comma)?;
                    }
                    args.push(self.parse_cond_or_expr(g, cells)?);
                }
                self.expect(&Tok::RParen)?;
                Ok(g.push(IrOp::Relation { op, args }))
            }
            Some(Tok::Ident(_)) => {
                let c = self.parse_coord_ref(cells)?;
                Ok(g.push(IrOp::Input(c)))
            }
            other => Err(format!("unexpected token in expression: {other:?}")),
        }
    }
}

pub fn execute_blueprint_str(src: &str) -> Result<BlueprintRunReport, String> {
    let toks = tokenize(src)?;
    let mut p = Parser::new(toks);

    let kw = p.expect_ident()?;
    if kw != "space" {
        return Err(format!(
            "blueprint must start with `space <name> {{ ... }}`, got `{kw}`"
        ));
    }
    let space_name = p.expect_ident()?;
    p.expect(&Tok::LBrace)?;

    let root = CallerId(1);
    let mut callers: BTreeMap<String, CallerId> = BTreeMap::new();
    callers.insert("root".into(), root);
    let mut next_caller = 2u32;

    let mut space = Space::new(&space_name, Charter::root(root));
    let fiber = space.open_fiber(root, Charter::root(root));

    let mut cells: BTreeMap<String, CellId> = BTreeMap::new();
    let mut ports_by_name: BTreeMap<String, PortId> = BTreeMap::new();
    let mut promises_committed = 0usize;
    let mut operators_mounted = 0usize;
    let mut steer_actions_applied = 0usize;
    let mut assertions_passed = 0usize;

    while !matches!(p.peek(), Some(Tok::RBrace) | None) {
        p.eat_semi_if_present();
        if matches!(p.peek(), Some(Tok::RBrace) | None) {
            break;
        }
        let stmt = p.expect_ident()?;
        match stmt.as_str() {
            "sealed" | "cell" => {
                let is_sealed = if stmt == "sealed" {
                    let ckw = p.expect_ident()?;
                    if ckw != "cell" {
                        return Err(format!("expected `cell` after `sealed`, got `{ckw}`"));
                    }
                    true
                } else {
                    false
                };
                let cname = p.expect_ident()?;
                p.expect(&Tok::Colon)?;
                let ty = p.expect_ident()?;
                p.expect(&Tok::Eq)?;
                let cid = space
                    .register_cell(&cname, is_sealed, 8)
                    .map_err(|e| format!("{e:?}"))?;
                cells.insert(cname, cid);

                match ty.as_str() {
                    "Float" | "Real" => {
                        let (f, _) = p.parse_signed_number()?;
                        space
                            .inject(root, fiber, cid, Value::Float(f), 0.0)
                            .map_err(|e| format!("{e:?}"))?;
                    }
                    "Int" | "ExactInt" => {
                        if matches!(p.peek(), Some(Tok::LBracket)) {
                            p.next()?;
                            let mut idx = 0usize;
                            while !matches!(p.peek(), Some(Tok::RBracket)) {
                                let (_, i_opt) = p.parse_signed_number()?;
                                let iv = i_opt.ok_or("expected integer literal in Int array")?;
                                let iv64 = i64::try_from(iv)
                                    .map_err(|_| format!("Int literal {iv} overflows i64"))?;
                                space
                                    .inject(
                                        root,
                                        fiber,
                                        cid,
                                        Value::ExactInt(iv64),
                                        (idx * 10) as f64,
                                    )
                                    .map_err(|e| format!("{e:?}"))?;
                                idx += 1;
                                if matches!(p.peek(), Some(Tok::Comma)) {
                                    p.next()?;
                                }
                            }
                            p.expect(&Tok::RBracket)?;
                        } else {
                            let (_, i_opt) = p.parse_signed_number()?;
                            let iv = i_opt.ok_or("expected integer literal for Int cell")?;
                            let iv64 = i64::try_from(iv)
                                .map_err(|_| format!("Int literal {iv} overflows i64"))?;
                            space
                                .inject(root, fiber, cid, Value::ExactInt(iv64), 0.0)
                                .map_err(|e| format!("{e:?}"))?;
                        }
                    }
                    "Text" | "Symbol" => match p.next()? {
                        Tok::StrLit(s) => {
                            space
                                .inject(root, fiber, cid, Value::Text(s), 0.0)
                                .map_err(|e| format!("{e:?}"))?;
                        }
                        other => return Err(format!("expected string literal, got {other:?}")),
                    },
                    other => return Err(format!("unsupported cell type `{other}`")),
                }
            }
            "promise" => {
                let pname = p.expect_ident()?;
                let mut tol = 1e-9_f64;
                if matches!(p.peek(), Some(Tok::LParen)) {
                    p.next()?;
                    let attr = p.expect_ident()?;
                    if attr != "tolerance" {
                        return Err(format!("expected `tolerance`, got `{attr}`"));
                    }
                    p.expect(&Tok::Eq)?;
                    let (tval, _) = p.parse_signed_number()?;
                    tol = tval;
                    p.expect(&Tok::RParen)?;
                }
                p.expect(&Tok::LBrace)?;
                let mut g = OpGraph::new(&pname);
                let mut outs = Vec::new();
                let mut f_targets = Vec::new();
                let mut i_targets = Vec::new();
                let mut all_int_targets = true;

                while !matches!(p.peek(), Some(Tok::RBrace)) {
                    p.eat_semi_if_present();
                    if matches!(p.peek(), Some(Tok::RBrace)) {
                        break;
                    }
                    let node = p.parse_expr(&mut g, &cells)?;
                    p.expect(&Tok::EqEq)?;
                    let (ft, it) = p.parse_signed_number()?;
                    outs.push(node);
                    f_targets.push(ft);
                    if let Some(iv) = it {
                        i_targets.push(iv);
                    } else {
                        all_int_targets = false;
                    }
                    p.eat_semi_if_present();
                }
                p.expect(&Tok::RBrace)?;
                g.set_outputs(outs);
                if all_int_targets && !i_targets.is_empty() {
                    space
                        .commit_exact_int_promise(root, &pname, g, i_targets, tol)
                        .map_err(|e| format!("{e:?}"))?;
                } else {
                    space
                        .commit_promise(root, &pname, g, f_targets, tol)
                        .map_err(|e| format!("{e:?}"))?;
                }
                promises_committed += 1;
            }
            "operator" => {
                let oname = p.expect_ident()?;
                p.expect(&Tok::Arrow)?;
                let out_name = p.expect_ident()?;
                let &out_cid = cells
                    .get(&out_name)
                    .ok_or_else(|| format!("unknown operator target cell `{out_name}`"))?;
                p.expect(&Tok::LBrace)?;
                let mut g = OpGraph::new(&oname);
                let expr_node = p.parse_expr(&mut g, &cells)?;
                p.eat_semi_if_present();
                p.expect(&Tok::RBrace)?;
                g.set_outputs(vec![expr_node]);
                let op_id = space
                    .register_operator(
                        root,
                        &oname,
                        Maturity::Rigid,
                        OperatorBody::Graph(g),
                        vec![out_cid],
                        vec![],
                    )
                    .map_err(|e| format!("{e:?}"))?;
                space
                    .fire_operator(fiber, op_id, (operators_mounted + 1) as f64)
                    .map_err(|e| format!("{e:?}"))?;
                operators_mounted += 1;
            }
            "discover_ports" => {
                let prefix = p.expect_ident()?;
                let mut thresh = 1e-6_f64;
                if matches!(p.peek(), Some(Tok::LParen)) {
                    p.next()?;
                    let attr = p.expect_ident()?;
                    if attr != "threshold" {
                        return Err(format!("expected `threshold`, got `{attr}`"));
                    }
                    p.expect(&Tok::Eq)?;
                    let (tv, _) = p.parse_signed_number()?;
                    thresh = tv;
                    p.expect(&Tok::RParen)?;
                }
                let diag = discover_emergent_ports_from_space(&mut space, fiber, &prefix, thresh)
                    .map_err(|e| format!("{e:?}"))?;
                if let GenesisDiagnosis::PortsBorn(pids) = diag {
                    for pid in pids {
                        let name = space.emergent_ports[&pid].name.clone();
                        ports_by_name.insert(name, pid);
                    }
                }
            }
            "grant" => {
                let cname = p.expect_ident()?;
                let cid = *callers.entry(cname).or_insert_with(|| {
                    let id = CallerId(next_caller);
                    next_caller += 1;
                    id
                });
                p.expect(&Tok::Colon)?;
                p.expect(&Tok::LBracket)?;
                let mut mask = Rights::NONE;
                while !matches!(p.peek(), Some(Tok::RBracket)) {
                    let rname = p.expect_ident()?;
                    mask |= match rname.as_str() {
                        "OBSERVE" => Rights::OBSERVE,
                        "INJECT" => Rights::INJECT,
                        "WISH" => Rights::WISH,
                        "COMMIT_PROMISE" => Rights::COMMIT_PROMISE,
                        "DERIVE_FORK" => Rights::DERIVE_FORK,
                        "CRYSTALLIZE" => Rights::CRYSTALLIZE,
                        "CONSTRUCT" => Rights::CONSTRUCT,
                        other => return Err(format!("unknown right `{other}`")),
                    };
                    if matches!(p.peek(), Some(Tok::Comma)) {
                        p.next()?;
                    }
                }
                p.expect(&Tok::RBracket)?;
                space
                    .grant_caller_charter(root, cid, mask, &[])
                    .map_err(|e| format!("{e:?}"))?;
            }
            "steer" => {
                let port_name = p.expect_ident()?;
                let &pid = ports_by_name
                    .get(&port_name)
                    .ok_or_else(|| format!("unknown emergent port `{port_name}`"))?;
                let by_kw = p.expect_ident()?;
                if by_kw != "by" {
                    return Err(format!("expected `by`, got `{by_kw}`"));
                }
                let caller_name = p.expect_ident()?;
                let caller_id = *callers.entry(caller_name.clone()).or_insert_with(|| {
                    let id = CallerId(next_caller);
                    next_caller += 1;
                    id
                });
                let (delta, expect_denied) = if matches!(p.peek(), Some(Tok::Ident(s)) if s == "expect_denied")
                {
                    p.next()?;
                    (1.0, true)
                } else {
                    let delta_kw = p.expect_ident()?;
                    if delta_kw != "delta" {
                        return Err(format!("expected `delta`, got `{delta_kw}`"));
                    }
                    p.expect(&Tok::Eq)?;
                    let (d, _) = p.parse_signed_number()?;
                    let ed = if matches!(p.peek(), Some(Tok::Ident(s)) if s == "expect_denied") {
                        p.next()?;
                        true
                    } else {
                        false
                    };
                    (d, ed)
                };

                let res = space.steer_emergent_port(caller_id, fiber, pid, delta);
                if expect_denied {
                    if !matches!(
                        res,
                        Err(LoError::PermissionDenied { .. } | LoError::SealedCellAccess { .. })
                    ) {
                        return Err(format!(
                            "expected `steer {port_name} by {caller_name}` to be denied, got {res:?}"
                        ));
                    }
                    assertions_passed += 1;
                } else {
                    match res.map_err(|e| format!("{e:?}"))? {
                        SteerOutcome::Applied { .. } => {
                            steer_actions_applied += 1;
                        }
                        SteerOutcome::ConflictWithPromise {
                            violated_promise,
                            residual,
                            ..
                        } => {
                            return Err(format!(
                                "steer {port_name} conflicted with {violated_promise:?} (residual={residual})"
                            ));
                        }
                    }
                }
            }
            "assert_eq" => {
                p.expect(&Tok::LParen)?;
                let mut g = OpGraph::new("assertion");
                let node = p.parse_expr(&mut g, &cells)?;
                g.set_outputs(vec![node]);
                p.expect(&Tok::Comma)?;
                let (target, _) = p.parse_signed_number()?;
                let mut tol = 1e-8_f64;
                if matches!(p.peek(), Some(Tok::Comma)) {
                    p.next()?;
                    let tkw = p.expect_ident()?;
                    if tkw != "tol" {
                        return Err(format!("expected `tol`, got `{tkw}`"));
                    }
                    p.expect(&Tok::Eq)?;
                    let (tv, _) = p.parse_signed_number()?;
                    tol = tv;
                }
                p.expect(&Tok::RParen)?;
                let (vals, _) = space
                    .evaluate_graph_jacobian(fiber, &g, &[], &[])
                    .map_err(|e| format!("{e:?}"))?;
                let actual = vals[0];
                if (actual - target).abs() > tol {
                    return Err(format!(
                        "assert_eq failed: actual {actual} != expected {target} (tol={tol})"
                    ));
                }
                assertions_passed += 1;
            }
            "assert_exact_int" => {
                p.expect(&Tok::LParen)?;
                let cref = p.parse_coord_ref(&cells)?;
                p.expect(&Tok::Comma)?;
                let (_, i_opt) = p.parse_signed_number()?;
                let expected = i64::try_from(i_opt.ok_or("expected integer in assert_exact_int")?)
                    .map_err(|_| "i64 overflow in assert_exact_int")?;
                p.expect(&Tok::RParen)?;
                let actual_val = space
                    .read_cell_lag(root, fiber, cref.cell, cref.lag)
                    .map_err(|e| format!("{e:?}"))?;
                if actual_val != Value::ExactInt(expected) {
                    return Err(format!(
                        "assert_exact_int failed: actual {actual_val:?} != ExactInt({expected})"
                    ));
                }
                assertions_passed += 1;
            }
            other => return Err(format!("unknown blueprint statement `{other}`")),
        }
    }
    p.expect(&Tok::RBrace)?;

    let op_ids: Vec<_> = space.operators.keys().copied().collect();
    for (idx, oid) in op_ids.into_iter().enumerate() {
        let _ = space.fire_operator(fiber, oid, 1000.0 + idx as f64);
    }

    let mut final_cells = BTreeMap::new();
    for (name, cid) in &cells {
        let spec = &space.cells[cid];
        if !spec.sealed {
            if let Ok(v) = space.read_cell(root, fiber, *cid) {
                final_cells.insert(name.clone(), v);
            }
        }
    }

    let mut born_names: Vec<String> = space
        .emergent_ports
        .values()
        .map(|ep| ep.name.clone())
        .collect();
    born_names.sort();

    Ok(BlueprintRunReport {
        space_name,
        cells_registered: cells.len(),
        promises_committed,
        operators_mounted,
        emergent_ports_born: born_names,
        steer_actions_applied,
        assertions_passed,
        final_cells,
    })
}

pub fn execute_blueprint_file(path: &Path) -> Result<BlueprintRunReport, String> {
    let content = std::fs::read_to_string(path)
        .map_err(|e| format!("failed to read `{}`: {e}", path.display()))?;
    execute_blueprint_str(&content)
}
