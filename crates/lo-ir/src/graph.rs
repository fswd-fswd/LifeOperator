use std::collections::BTreeMap;

use lo_core::{CellId, LoError, OpId, ProvenanceCone, Value};
use serde::{Deserialize, Serialize};

use crate::linalg::DenseMat;

#[derive(Copy, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct NodeId(pub usize);

/// Addresses a persistent coordinate in a `Space`: a specific `CellId`, a temporal lag
/// (`0` = present sample, `1` = previous sample, ...), and optional vector component index.
#[derive(Copy, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct CoordRef {
    pub cell: CellId,
    pub lag: usize,
    pub component: usize,
}

impl CoordRef {
    pub fn current(cell: CellId) -> Self {
        Self {
            cell,
            lag: 0,
            component: 0,
        }
    }

    pub fn lagged(cell: CellId, lag: usize) -> Self {
        Self {
            cell,
            lag,
            component: 0,
        }
    }

    pub fn vec_elem(cell: CellId, component: usize) -> Self {
        Self {
            cell,
            lag: 0,
            component,
        }
    }
}

/// Environment interface queried by `OpGraph` during forward and tangent evaluation.
pub trait IrEnv {
    fn read_coord(&self, coord: CoordRef) -> (Value, ProvenanceCone);

    /// Optional action argument `$arg` bound during `RuleStmt` evaluation.
    fn read_arg(&self) -> Value {
        Value::Unbound
    }
}

/// Inspectable, serializable dual-mode IR node unifying exact discrete transformations
/// (`ExactInt`, `Record`, token extraction) and differentiable algebraic/plastic circuits.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum IrOp {
    Input(CoordRef),
    Arg,
    Const(Value),
    Relation {
        op: crate::RelationOp,
        args: Vec<NodeId>,
    },
    Add(NodeId, NodeId),
    Sub(NodeId, NodeId),
    Mul(NodeId, NodeId),
    Scale(NodeId, f64),
    Affine {
        terms: Vec<(NodeId, f64)>,
        bias: f64,
    },
    Tanh(NodeId),
    Sin(NodeId),
    Abs(NodeId),
    Eq {
        a: NodeId,
        b: NodeId,
        tol: f64,
    },
    Lt(NodeId, NodeId),
    Select {
        cond: NodeId,
        if_true: NodeId,
        if_false: NodeId,
    },
    RecordGet {
        record: NodeId,
        pointer: String,
    },
    ExtractIntTokens {
        text: NodeId,
    },
    TupleIndex {
        tuple: NodeId,
        index: usize,
    },
    FormatCommand {
        verb: String,
        arg_names: Vec<String>,
        args: Vec<NodeId>,
    },
    PlasticLinear {
        inputs: Vec<NodeId>,
        weights: Vec<f64>,
        bias: f64,
    },
}

/// Transparent operator graph (never an opaque host closure).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct OpGraph {
    pub name: String,
    pub nodes: Vec<IrOp>,
    pub outputs: Vec<NodeId>,
}

#[derive(Clone, Debug)]
struct Dual {
    val: f64,
    grad: Vec<f64>,
}

impl Dual {
    fn constant(val: f64, dim: usize) -> Self {
        Self {
            val,
            grad: vec![0.0; dim],
        }
    }

    fn variable(val: f64, dim: usize, idx: usize) -> Self {
        let mut grad = vec![0.0; dim];
        grad[idx] = 1.0;
        Self { val, grad }
    }
}

impl OpGraph {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            nodes: Vec::new(),
            outputs: Vec::new(),
        }
    }

    pub fn push(&mut self, op: IrOp) -> NodeId {
        let id = NodeId(self.nodes.len());
        self.nodes.push(op);
        id
    }

    pub fn set_outputs(&mut self, outputs: Vec<NodeId>) {
        self.outputs = outputs;
    }

    pub fn const_val(val: Value) -> Self {
        let mut g = Self::new("const");
        let n = g.push(IrOp::Const(val));
        g.set_outputs(vec![n]);
        g
    }

    pub fn read_cell(cell: CellId) -> Self {
        let mut g = Self::new("read_cell");
        let n = g.push(IrOp::Input(CoordRef::current(cell)));
        g.set_outputs(vec![n]);
        g
    }

    pub fn arg_val() -> Self {
        let mut g = Self::new("arg");
        let n = g.push(IrOp::Arg);
        g.set_outputs(vec![n]);
        g
    }

    pub fn cell_eq_val(cell: CellId, val: Value) -> Self {
        let mut g = Self::new("cell_eq");
        let a = g.push(IrOp::Input(CoordRef::current(cell)));
        let b = g.push(IrOp::Const(val));
        let eq = g.push(IrOp::Eq { a, b, tol: 1e-9 });
        g.set_outputs(vec![eq]);
        g
    }

    /// Collects all distinct `CoordRef` inputs referenced anywhere in this graph.
    pub fn referenced_coords(&self) -> Vec<CoordRef> {
        let mut set = std::collections::BTreeSet::new();
        for op in &self.nodes {
            if let IrOp::Input(c) = op {
                set.insert(*c);
            }
        }
        set.into_iter().collect()
    }

    /// Evaluates the graph preserving exact 64-bit integer and structured record types,
    /// returning `(outputs, causal_provenance_cone, executed_op_count)`.
    pub fn eval(
        &self,
        env: &dyn IrEnv,
        tag_op: Option<OpId>,
    ) -> Result<(Vec<Value>, ProvenanceCone, u64), LoError> {
        let mut vals: Vec<Value> = Vec::with_capacity(self.nodes.len());
        let mut provs: Vec<ProvenanceCone> = Vec::with_capacity(self.nodes.len());
        let mut ops_executed = 0u64;

        for op in &self.nodes {
            ops_executed += 1;
            let (v, p) = match op {
                IrOp::Input(coord) => env.read_coord(*coord),
                IrOp::Arg => (env.read_arg(), ProvenanceCone::default()),
                IrOp::Const(c) => (c.clone(), ProvenanceCone::default()),
                IrOp::Relation { op, args } => {
                    let mut p = ProvenanceCone::default();
                    let mut inputs = Vec::with_capacity(args.len());
                    for id in args {
                        let input = vals
                            .get(id.0)
                            .ok_or_else(|| LoError::TypeError("invalid relation operand".into()))?;
                        inputs.push(input);
                        p.merge(&provs[id.0]);
                    }
                    let (result, visits) = op.eval(&inputs)?;
                    ops_executed += visits;
                    (result, p)
                }
                IrOp::Add(a, b) => {
                    let mut p = provs[a.0].clone();
                    p.merge(&provs[b.0]);
                    let v = match (&vals[a.0], &vals[b.0]) {
                        (Value::ExactInt(x), Value::ExactInt(y)) => {
                            let sum = (*x as i128) + (*y as i128);
                            if let Ok(exact) = i64::try_from(sum) {
                                Value::ExactInt(exact)
                            } else {
                                Value::Float(sum as f64)
                            }
                        }
                        (va, vb) => {
                            let x = va.to_numeric_scalar().unwrap_or(0.0);
                            let y = vb.to_numeric_scalar().unwrap_or(0.0);
                            Value::Float(x + y)
                        }
                    };
                    (v, p)
                }
                IrOp::Sub(a, b) => {
                    let mut p = provs[a.0].clone();
                    p.merge(&provs[b.0]);
                    let v = match (&vals[a.0], &vals[b.0]) {
                        (Value::ExactInt(x), Value::ExactInt(y)) => {
                            let diff = (*x as i128) - (*y as i128);
                            if let Ok(exact) = i64::try_from(diff) {
                                Value::ExactInt(exact)
                            } else {
                                Value::Float(diff as f64)
                            }
                        }
                        (va, vb) => {
                            let x = va.to_numeric_scalar().unwrap_or(0.0);
                            let y = vb.to_numeric_scalar().unwrap_or(0.0);
                            Value::Float(x - y)
                        }
                    };
                    (v, p)
                }
                IrOp::Mul(a, b) => {
                    let mut p = provs[a.0].clone();
                    p.merge(&provs[b.0]);
                    let v = match (&vals[a.0], &vals[b.0]) {
                        (Value::ExactInt(x), Value::ExactInt(y)) => {
                            let prod = (*x as i128) * (*y as i128);
                            if let Ok(exact) = i64::try_from(prod) {
                                Value::ExactInt(exact)
                            } else {
                                Value::Float(prod as f64)
                            }
                        }
                        (va, vb) => {
                            let x = va.to_numeric_scalar().unwrap_or(0.0);
                            let y = vb.to_numeric_scalar().unwrap_or(0.0);
                            Value::Float(x * y)
                        }
                    };
                    (v, p)
                }
                IrOp::Scale(a, k) => {
                    let p = provs[a.0].clone();
                    let v = match (&vals[a.0], (*k).fract() == 0.0) {
                        (Value::ExactInt(x), true) => {
                            let prod = (*x as i128) * (*k as i128);
                            if let Ok(exact) = i64::try_from(prod) {
                                Value::ExactInt(exact)
                            } else {
                                Value::Float((*x as f64) * *k)
                            }
                        }
                        (va, _) => Value::Float(va.to_numeric_scalar().unwrap_or(0.0) * *k),
                    };
                    (v, p)
                }
                IrOp::Affine { terms, bias } => {
                    let mut p = ProvenanceCone::default();
                    let mut all_int = bias.fract() == 0.0;
                    let mut int_acc: i128 = *bias as i128;
                    let mut flt_acc: f64 = *bias;
                    for (nid, w) in terms {
                        p.merge(&provs[nid.0]);
                        let val_n = &vals[nid.0];
                        flt_acc += val_n.to_numeric_scalar().unwrap_or(0.0) * *w;
                        if all_int && w.fract() == 0.0 {
                            if let Value::ExactInt(xi) = val_n {
                                int_acc += (*xi as i128) * (*w as i128);
                            } else {
                                all_int = false;
                            }
                        } else {
                            all_int = false;
                        }
                    }
                    let v = if all_int {
                        i64::try_from(int_acc)
                            .map(Value::ExactInt)
                            .unwrap_or(Value::Float(flt_acc))
                    } else {
                        Value::Float(flt_acc)
                    };
                    (v, p)
                }
                IrOp::Tanh(a) => (
                    Value::Float(vals[a.0].to_numeric_scalar().unwrap_or(0.0).tanh()),
                    provs[a.0].clone(),
                ),
                IrOp::Sin(a) => (
                    Value::Float(vals[a.0].to_numeric_scalar().unwrap_or(0.0).sin()),
                    provs[a.0].clone(),
                ),
                IrOp::Abs(a) => {
                    let v = match &vals[a.0] {
                        Value::ExactInt(x) => Value::ExactInt(x.saturating_abs()),
                        other => Value::Float(other.to_numeric_scalar().unwrap_or(0.0).abs()),
                    };
                    (v, provs[a.0].clone())
                }
                IrOp::Eq { a, b, tol } => {
                    let mut p = provs[a.0].clone();
                    p.merge(&provs[b.0]);
                    let eq = lo_core::values_agree(&vals[a.0], &vals[b.0], *tol);
                    (Value::Bool(eq), p)
                }
                IrOp::Lt(a, b) => {
                    let mut p = provs[a.0].clone();
                    p.merge(&provs[b.0]);
                    let res = match (&vals[a.0], &vals[b.0]) {
                        (Value::ExactInt(x), Value::ExactInt(y)) => x < y,
                        (va, vb) => {
                            va.to_numeric_scalar().unwrap_or(0.0)
                                < vb.to_numeric_scalar().unwrap_or(0.0)
                        }
                    };
                    (Value::Bool(res), p)
                }
                IrOp::Select {
                    cond,
                    if_true,
                    if_false,
                } => {
                    let c = vals[cond.0]
                        .as_bool()
                        .unwrap_or_else(|| vals[cond.0].to_numeric_scalar().unwrap_or(0.0) > 0.5);
                    let branch = if c { *if_true } else { *if_false };
                    let mut p = provs[cond.0].clone();
                    p.merge(&provs[branch.0]);
                    (vals[branch.0].clone(), p)
                }
                IrOp::RecordGet { record, pointer } => {
                    let v = vals[record.0]
                        .get_pointer(pointer)
                        .cloned()
                        .unwrap_or(Value::Unbound);
                    (v, provs[record.0].clone())
                }
                IrOp::ExtractIntTokens { text } => {
                    let mut nums = Vec::new();
                    if let Some(s) = vals[text.0].as_str() {
                        let mut cur = String::new();
                        for ch in s.chars() {
                            if ch.is_ascii_digit() {
                                cur.push(ch);
                            } else if !cur.is_empty() {
                                if let Ok(v) = cur.parse::<i64>() {
                                    nums.push(v as f64);
                                }
                                cur.clear();
                            }
                        }
                        if !cur.is_empty() {
                            if let Ok(v) = cur.parse::<i64>() {
                                nums.push(v as f64);
                            }
                        }
                    }
                    (Value::Vector(nums), provs[text.0].clone())
                }
                IrOp::TupleIndex { tuple, index } => {
                    let v = match &vals[tuple.0] {
                        Value::Vector(xs) => xs
                            .get(*index)
                            .copied()
                            .map(|f| {
                                if f.fract() == 0.0 && f.abs() < (i64::MAX as f64) {
                                    Value::ExactInt(f as i64)
                                } else {
                                    Value::Float(f)
                                }
                            })
                            .unwrap_or(Value::Unbound),
                        _ => Value::Unbound,
                    };
                    (v, provs[tuple.0].clone())
                }
                IrOp::FormatCommand {
                    verb,
                    arg_names,
                    args,
                } => {
                    let mut p = ProvenanceCone::default();
                    let mut rec = BTreeMap::new();
                    rec.insert("verb".to_string(), Value::Text(verb.clone()));
                    for (k, nid) in arg_names.iter().zip(args.iter()) {
                        p.merge(&provs[nid.0]);
                        rec.insert(k.clone(), vals[nid.0].clone());
                    }
                    (Value::Record(rec), p)
                }
                IrOp::PlasticLinear {
                    inputs,
                    weights,
                    bias,
                } => {
                    let mut p = ProvenanceCone::default();
                    let mut acc = *bias;
                    for (nid, w) in inputs.iter().zip(weights.iter()) {
                        p.merge(&provs[nid.0]);
                        acc += vals[nid.0].to_numeric_scalar().unwrap_or(0.0) * *w;
                    }
                    (Value::Float(acc), p)
                }
            };

            vals.push(v);
            provs.push(p);
        }

        let mut out_vals = Vec::with_capacity(self.outputs.len());
        let mut total_prov = ProvenanceCone::default();
        for out_id in &self.outputs {
            if out_id.0 >= vals.len() {
                return Err(LoError::NotFound(format!(
                    "output node {:?} out of bounds in graph {}",
                    out_id, self.name
                )));
            }
            out_vals.push(vals[out_id.0].clone());
            total_prov.merge(&provs[out_id.0]);
        }
        if let Some(op_id) = tag_op {
            total_prov = total_prov.with_operator(op_id);
        }

        Ok((out_vals, total_prov, ops_executed))
    }

    /// Forward-mode Automatic Differentiation evaluating exact output values `F(x)` AND exact
    /// Jacobian `J_F(x) in R^{outputs x coords}` with zero finite-difference approximation error.
    pub fn eval_jacobian(
        &self,
        coords: &[CoordRef],
        x: &[f64],
        env: &dyn IrEnv,
    ) -> (Vec<f64>, DenseMat) {
        assert_eq!(coords.len(), x.len(), "coords/x length mismatch");
        let dim = coords.len();
        let coord_index: BTreeMap<CoordRef, usize> = coords
            .iter()
            .copied()
            .enumerate()
            .map(|(i, c)| (c, i))
            .collect();

        let mut duals: Vec<Dual> = Vec::with_capacity(self.nodes.len());
        for op in &self.nodes {
            let d = match op {
                IrOp::Input(c) => {
                    if let Some(&idx) = coord_index.get(c) {
                        Dual::variable(x[idx], dim, idx)
                    } else {
                        let (v, _) = env.read_coord(*c);
                        let s = match &v {
                            Value::Vector(xs) => xs.get(c.component).copied().unwrap_or(0.0),
                            other => other.to_numeric_scalar().unwrap_or(0.0),
                        };
                        Dual::constant(s, dim)
                    }
                }
                IrOp::Arg => Dual::constant(env.read_arg().to_numeric_scalar().unwrap_or(0.0), dim),
                IrOp::Const(v) => Dual::constant(v.to_numeric_scalar().unwrap_or(0.0), dim),
                IrOp::Add(a, b) => {
                    let da = &duals[a.0];
                    let db = &duals[b.0];
                    let grad = da
                        .grad
                        .iter()
                        .zip(db.grad.iter())
                        .map(|(ga, gb)| ga + gb)
                        .collect();
                    Dual {
                        val: da.val + db.val,
                        grad,
                    }
                }
                IrOp::Sub(a, b) => {
                    let da = &duals[a.0];
                    let db = &duals[b.0];
                    let grad = da
                        .grad
                        .iter()
                        .zip(db.grad.iter())
                        .map(|(ga, gb)| ga - gb)
                        .collect();
                    Dual {
                        val: da.val - db.val,
                        grad,
                    }
                }
                IrOp::Mul(a, b) => {
                    let da = &duals[a.0];
                    let db = &duals[b.0];
                    let grad = da
                        .grad
                        .iter()
                        .zip(db.grad.iter())
                        .map(|(ga, gb)| ga * db.val + da.val * gb)
                        .collect();
                    Dual {
                        val: da.val * db.val,
                        grad,
                    }
                }
                IrOp::Scale(a, k) => {
                    let da = &duals[a.0];
                    Dual {
                        val: da.val * *k,
                        grad: da.grad.iter().map(|g| g * *k).collect(),
                    }
                }
                IrOp::Affine { terms, bias } => {
                    let mut val = *bias;
                    let mut grad = vec![0.0; dim];
                    for (nid, w) in terms {
                        let dn = &duals[nid.0];
                        val += dn.val * *w;
                        for (g, dg) in grad.iter_mut().zip(dn.grad.iter()) {
                            *g += dg * *w;
                        }
                    }
                    Dual { val, grad }
                }
                IrOp::Tanh(a) => {
                    let da = &duals[a.0];
                    let th = da.val.tanh();
                    let sech2 = 1.0 - th * th;
                    Dual {
                        val: th,
                        grad: da.grad.iter().map(|g| g * sech2).collect(),
                    }
                }
                IrOp::Sin(a) => {
                    let da = &duals[a.0];
                    let cs = da.val.cos();
                    Dual {
                        val: da.val.sin(),
                        grad: da.grad.iter().map(|g| g * cs).collect(),
                    }
                }
                IrOp::Abs(a) => {
                    let da = &duals[a.0];
                    let sgn = if da.val >= 0.0 { 1.0 } else { -1.0 };
                    Dual {
                        val: da.val.abs(),
                        grad: da.grad.iter().map(|g| g * sgn).collect(),
                    }
                }
                IrOp::PlasticLinear {
                    inputs,
                    weights,
                    bias,
                } => {
                    let mut val = *bias;
                    let mut grad = vec![0.0; dim];
                    for (nid, w) in inputs.iter().zip(weights.iter()) {
                        let dn = &duals[nid.0];
                        val += dn.val * *w;
                        for (g, dg) in grad.iter_mut().zip(dn.grad.iter()) {
                            *g += dg * *w;
                        }
                    }
                    Dual { val, grad }
                }
                IrOp::Select {
                    cond,
                    if_true,
                    if_false,
                } => {
                    if duals[cond.0].val > 0.5 {
                        duals[if_true.0].clone()
                    } else {
                        duals[if_false.0].clone()
                    }
                }
                _ => Dual::constant(0.0, dim),
            };
            duals.push(d);
        }

        let m = self.outputs.len();
        let mut out_vals = Vec::with_capacity(m);
        let mut jac = DenseMat::zeros(m, dim);
        for (r, out_id) in self.outputs.iter().enumerate() {
            let d = &duals[out_id.0];
            out_vals.push(d.val);
            for (c, &g_val) in d.grad.iter().enumerate().take(dim) {
                jac.set(r, c, g_val);
            }
        }
        (out_vals, jac)
    }

    /// Evaluates pure integer polynomial / affine graphs in exact `i128` arithmetic without
    /// IEEE-754 `f64` precision loss (critical for exact integer promises above `2^53`).
    /// Returns `None` if any visited node requires fractional floating-point or transcendental ops.
    pub fn eval_exact_i128(
        &self,
        coords: &[CoordRef],
        x_int: &[i128],
        env: &dyn IrEnv,
    ) -> Option<Vec<i128>> {
        if coords.len() != x_int.len() {
            return None;
        }
        let coord_index: BTreeMap<CoordRef, usize> = coords
            .iter()
            .copied()
            .enumerate()
            .map(|(i, c)| (c, i))
            .collect();

        let float_to_exact_i128 = |f: f64| -> Option<i128> {
            if f.is_finite() && f.fract() == 0.0 && f.abs() <= 9_007_199_254_740_992.0 {
                Some(f as i128)
            } else {
                None
            }
        };

        let mut vals: Vec<Option<i128>> = Vec::with_capacity(self.nodes.len());
        for op in &self.nodes {
            let v = match op {
                IrOp::Input(c) => {
                    if let Some(&idx) = coord_index.get(c) {
                        Some(x_int[idx])
                    } else {
                        let (ev, _) = env.read_coord(*c);
                        match ev {
                            Value::ExactInt(i) => Some(i as i128),
                            Value::Bool(b) => Some(i128::from(b)),
                            Value::Float(f) => float_to_exact_i128(f),
                            _ => None,
                        }
                    }
                }
                IrOp::Arg => match env.read_arg() {
                    Value::ExactInt(i) => Some(i as i128),
                    Value::Bool(b) => Some(i128::from(b)),
                    Value::Float(f) => float_to_exact_i128(f),
                    _ => None,
                },
                IrOp::Const(cv) => match cv {
                    Value::ExactInt(i) => Some(*i as i128),
                    Value::Bool(b) => Some(i128::from(*b)),
                    Value::Float(f) => float_to_exact_i128(*f),
                    _ => None,
                },
                IrOp::Add(a, b) => vals[a.0]?.checked_add(vals[b.0]?),
                IrOp::Sub(a, b) => vals[a.0]?.checked_sub(vals[b.0]?),
                IrOp::Mul(a, b) => vals[a.0]?.checked_mul(vals[b.0]?),
                IrOp::Scale(a, k) => vals[a.0]?.checked_mul(float_to_exact_i128(*k)?),
                IrOp::Affine { terms, bias } => {
                    let mut acc = float_to_exact_i128(*bias)?;
                    for (nid, w) in terms {
                        let term = vals[nid.0]?.checked_mul(float_to_exact_i128(*w)?)?;
                        acc = acc.checked_add(term)?;
                    }
                    Some(acc)
                }
                _ => None,
            };
            vals.push(v);
        }

        let mut out = Vec::with_capacity(self.outputs.len());
        for out_id in &self.outputs {
            out.push((*vals.get(out_id.0)?)?);
        }
        Some(out)
    }
}
