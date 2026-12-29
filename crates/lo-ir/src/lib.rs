pub mod graph;
pub mod guard;
pub mod linalg;
pub mod pretty;
pub mod reactive;
mod relation;

pub use graph::{CoordRef, IrEnv, IrOp, NodeId, OpGraph};
pub use guard::{CrystallizedTree, Guard, GuardedEvalResult, SideExitReport};
pub use linalg::{DenseMat, SvdDecomposition};
pub use pretty::{
    format_value_lo, render_act_port_lo, render_graph_expr, render_observe_ir_comment,
    render_rule_stmts, render_signal_trigger, SymbolTable,
};
pub use reactive::{
    BindingPolicy, ClosedLoopActionIr, EffectContract, FieldAxis, ReactiveObserveIr, RuleStmt,
    SemanticAnchor, SignalTrigger,
};
pub use relation::RelationOp;

#[cfg(test)]
mod tests {
    use super::*;
    use lo_core::{CellId, ProvenanceCone, Value};
    use std::collections::BTreeMap;

    struct MapEnv(BTreeMap<CoordRef, Value>);

    impl IrEnv for MapEnv {
        fn read_coord(&self, coord: CoordRef) -> (Value, ProvenanceCone) {
            let v = self.0.get(&coord).cloned().unwrap_or(Value::Unbound);
            (v, ProvenanceCone::from_cell(coord.cell, 1))
        }
    }

    #[test]
    fn equal_step_promise_nullspace_discovers_stride_generator() {
        // Author A writes ONLY `P1 = x0 + x2 - 2*x1 = 0` and pins endpoint `P2 = x2`.
        // Author A NEVER defines subtraction `x2 - x1` or a `stride` variable!
        let c = CellId(0);
        let x0 = CoordRef::lagged(c, 2);
        let x1 = CoordRef::lagged(c, 1);
        let x2 = CoordRef::lagged(c, 0);

        let mut g = OpGraph::new("equal_step_promise");
        let n0 = g.push(IrOp::Input(x0));
        let n1 = g.push(IrOp::Input(x1));
        let n2 = g.push(IrOp::Input(x2));
        let p1 = g.push(IrOp::Affine {
            terms: vec![(n0, 1.0), (n1, -2.0), (n2, 1.0)],
            bias: 0.0,
        });
        g.set_outputs(vec![p1, n2]);

        let coords = vec![x0, x1, x2];
        let env = MapEnv(BTreeMap::new());
        let (p_val, jp) = g.eval_jacobian(&coords, &[100.0, 104.0, 108.0], &env);
        assert!((p_val[0] - 0.0).abs() < 1e-12);
        assert!((p_val[1] - 108.0).abs() < 1e-12);

        let svd = jp.svd(1e-9);
        assert_eq!(
            svd.nullspace_basis.len(),
            1,
            "2 independent promises on 3 persistent coordinates must leave a 1D nullspace"
        );
        let v = &svd.nullspace_basis[0];
        // Canonical direction must be proportional to (2, 1, 0): ratio v[0]/v[1] == 2, v[2] == 0.
        assert!(v[2].abs() < 1e-12);
        assert!((v[0] / v[1] - 2.0).abs() < 1e-11);
    }

    #[test]
    fn nonlinear_circle_promise_pseudoinverse_retraction() {
        // Nonlinear invariant P(x, y) = x^2 + y^2 - 25 = 0 at (3, 4).
        let cx = CoordRef::current(CellId(1));
        let cy = CoordRef::current(CellId(2));
        let mut g = OpGraph::new("circle_promise");
        let nx = g.push(IrOp::Input(cx));
        let ny = g.push(IrOp::Input(cy));
        let x2 = g.push(IrOp::Mul(nx, nx));
        let y2 = g.push(IrOp::Mul(ny, ny));
        let r2 = g.push(IrOp::Add(x2, y2));
        let neg25 = g.push(IrOp::Const(Value::Float(-25.0)));
        let res = g.push(IrOp::Add(r2, neg25));
        g.set_outputs(vec![res]);

        let coords = vec![cx, cy];
        let env = MapEnv(BTreeMap::new());
        let mut state = vec![3.0, 4.0];
        let (_, jp0) = g.eval_jacobian(&coords, &state, &env);
        let svd0 = jp0.svd(1e-9);
        assert_eq!(svd0.nullspace_basis.len(), 1);

        // Move a finite step along the tangent nullspace, then retract via Gauss-Newton
        let tangent = &svd0.nullspace_basis[0];
        state[0] += 0.8 * tangent[0];
        state[1] += 0.8 * tangent[1];
        for _ in 0..6 {
            let (pval, jp) = g.eval_jacobian(&coords, &state, &env);
            if pval[0].abs() < 1e-13 {
                break;
            }
            let pinv = jp.pseudoinverse(1e-9);
            let corr = pinv.matvec(&pval);
            state[0] -= corr[0];
            state[1] -= corr[1];
        }
        let (final_p, _) = g.eval_jacobian(&coords, &state, &env);
        assert!(
            final_p[0].abs() < 1e-12,
            "Gauss-Newton retraction preserved nonlinear promise to machine precision"
        );
    }
}
