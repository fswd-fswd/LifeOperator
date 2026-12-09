pub mod crystallize;
pub mod nullspace;
pub mod plasticity;

pub use crystallize::{
    crystallize_in_shadow, detach_tutor, link_side_branch_to_crystallized,
    select_minimal_guard_pointers, ShadowEpisode, Tutor, TutorSession,
};
pub use nullspace::{
    discover_commitment_preserving_ports, discover_emergent_ports_from_space,
    try_rationalize_integer_direction, GenesisDiagnosis,
};
pub use plasticity::{qprop_policy_gradient, MultiStageWeight};

#[cfg(test)]
mod tests {
    use super::*;
    use lo_core::{CallerId, Charter, LoError, Rights, Value};
    use lo_ir::{CoordRef, IrOp, OpGraph};
    use lo_kernel::{Maturity, OperatorBody, Space, SteerOutcome};

    #[test]
    fn qprop_deterministic_gradient_never_freezes() {
        let g = qprop_policy_gradient(&[0.8, 0.2], 0.8, 0, 1.0, &[1.0, 0.0], 2.0);
        assert!((g[0] - 0.16).abs() < 1e-12);
        assert!((g[1] + 0.16).abs() < 1e-12);
    }

    #[test]
    fn multistage_consolidation_mass_conservation() {
        let mut w = MultiStageWeight::default();
        w.step(1.0, 100.0);
        let initial_mass = w.total_mass();
        assert!((initial_mass - 1.0).abs() < 1e-12);
        for _ in 0..20_000 {
            w.step(0.0, 100.0);
        }
        assert!((w.total_mass() - 1.0).abs() < 1e-9);
    }

    #[test]
    fn end_to_end_nullspace_stride_birth_and_64bit_exact_steering() {
        let author_a = CallerId(1);
        let author_c = CallerId(3);
        let mut space = Space::new("stride_emergence", Charter::root(author_a));
        let stream = space.register_cell("seq_x", false, 8).unwrap();
        let fiber = space.open_fiber(author_a, Charter::root(author_a));
        space
            .grant_caller_charter(author_a, author_c, Rights::OBSERVE | Rights::WISH, &[])
            .unwrap();

        space
            .inject(author_a, fiber, stream, Value::ExactInt(100), 0.0)
            .unwrap();
        space
            .inject(author_a, fiber, stream, Value::ExactInt(104), 10.0)
            .unwrap();
        space
            .inject(author_a, fiber, stream, Value::ExactInt(108), 20.0)
            .unwrap();

        let x0 = CoordRef::lagged(stream, 2);
        let x1 = CoordRef::lagged(stream, 1);
        let x2 = CoordRef::lagged(stream, 0);
        let coords = vec![x0, x1, x2];

        let mut p_graph = OpGraph::new("equal_step_and_endpoint");
        let n0 = p_graph.push(IrOp::Input(x0));
        let n1 = p_graph.push(IrOp::Input(x1));
        let n2 = p_graph.push(IrOp::Input(x2));
        let eq_step = p_graph.push(IrOp::Affine {
            terms: vec![(n0, 1.0), (n1, -2.0), (n2, 1.0)],
            bias: 0.0,
        });
        p_graph.set_outputs(vec![eq_step, n2]);
        space
            .commit_exact_int_promise(author_a, "equal_step_at_108", p_graph, vec![0, 108], 1e-9)
            .unwrap();

        let mut y_graph = OpGraph::new("downstream_response");
        let yn1 = y_graph.push(IrOp::Input(x1));
        let yn2 = y_graph.push(IrOp::Input(x2));
        let y_out = y_graph.push(IrOp::Affine {
            terms: vec![(yn2, 2.0), (yn1, -1.0)],
            bias: 0.0,
        });
        y_graph.set_outputs(vec![y_out]);

        let diag = discover_commitment_preserving_ports(
            &mut space,
            fiber,
            &coords,
            &y_graph,
            "emergent_stride",
            1e-6,
            1.0,
        )
        .unwrap();

        let GenesisDiagnosis::PortsBorn(ports) = diag else {
            panic!("expected emergent stride port to be born");
        };
        assert_eq!(ports.len(), 1);
        let stride_port = ports[0];

        let step_vec = space.emergent_ports[&stride_port]
            .integer_lattice_step
            .clone()
            .expect("must rationalize exact integer generator");
        assert_eq!(step_vec, vec![2, 1, 0]);

        let outcome = space
            .steer_emergent_port(author_c, fiber, stride_port, -6.0)
            .unwrap();
        assert!(matches!(outcome, SteerOutcome::Applied { .. }));

        assert_eq!(
            space.read_cell_lag(author_c, fiber, stream, 2).unwrap(),
            Value::ExactInt(88)
        );
        assert_eq!(
            space.read_cell_lag(author_c, fiber, stream, 1).unwrap(),
            Value::ExactInt(98)
        );
        assert_eq!(
            space.read_cell_lag(author_c, fiber, stream, 0).unwrap(),
            Value::ExactInt(108)
        );
    }

    #[test]
    fn exact_int_above_2_pow_53_preserves_zero_and_nonzero_steps() {
        // Regression test for Astra Counterexample #1: N = 2^53 + 1 must NOT round to 2^53!
        let n_large: i64 = (1_i64 << 53) + 1;
        assert_eq!((n_large as f64) as i64, n_large - 1); // Confirm IEEE-754 f64 loses +1!

        let caller = CallerId(1);
        let mut space = Space::new("above_f64_mantissa", Charter::root(caller));
        let stream = space.register_cell("x", false, 8).unwrap();
        let fiber = space.open_fiber(caller, Charter::root(caller));

        for idx in 0..3 {
            space
                .inject(caller, fiber, stream, Value::ExactInt(n_large), idx as f64)
                .unwrap();
        }

        let x0 = CoordRef::lagged(stream, 2);
        let x1 = CoordRef::lagged(stream, 1);
        let x2 = CoordRef::lagged(stream, 0);
        let coords = vec![x0, x1, x2];

        let mut p_graph = OpGraph::new("eq_step_large");
        let a0 = p_graph.push(IrOp::Input(x0));
        let a1 = p_graph.push(IrOp::Input(x1));
        let a2 = p_graph.push(IrOp::Input(x2));
        let eq = p_graph.push(IrOp::Affine {
            terms: vec![(a0, 1.0), (a1, -2.0), (a2, 1.0)],
            bias: 0.0,
        });
        p_graph.set_outputs(vec![eq, a2]);
        space
            .commit_exact_int_promise(caller, "pin_large", p_graph, vec![0, n_large as i128], 1e-9)
            .unwrap();

        let mut y_graph = OpGraph::new("extrap");
        let y1 = y_graph.push(IrOp::Input(x1));
        let y2 = y_graph.push(IrOp::Input(x2));
        let yo = y_graph.push(IrOp::Affine {
            terms: vec![(y2, 2.0), (y1, -1.0)],
            bias: 0.0,
        });
        y_graph.set_outputs(vec![yo]);

        let GenesisDiagnosis::PortsBorn(ports) = discover_commitment_preserving_ports(
            &mut space,
            fiber,
            &coords,
            &y_graph,
            "large_stride",
            1e-6,
            1.0,
        )
        .unwrap() else {
            panic!("expected port birth");
        };

        // 0-step steering MUST leave [2^53 + 1, 2^53 + 1, 2^53 + 1] untouched bit-for-bit!
        let out_zero = space
            .steer_emergent_port(caller, fiber, ports[0], 0.0)
            .unwrap();
        assert!(matches!(
            out_zero,
            SteerOutcome::Applied {
                max_promise_residual,
                ..
            } if max_promise_residual == 0.0
        ));
        for lag in 0..3 {
            assert_eq!(
                space.read_cell_lag(caller, fiber, stream, lag).unwrap(),
                Value::ExactInt(n_large)
            );
        }

        // +3 step steering along [2, 1, 0] MUST produce [N + 6, N + 3, N] bit-exactly!
        space
            .steer_emergent_port(caller, fiber, ports[0], 3.0)
            .unwrap();
        assert_eq!(
            space.read_cell_lag(caller, fiber, stream, 2).unwrap(),
            Value::ExactInt(n_large + 6)
        );
        assert_eq!(
            space.read_cell_lag(caller, fiber, stream, 1).unwrap(),
            Value::ExactInt(n_large + 3)
        );
        assert_eq!(
            space.read_cell_lag(caller, fiber, stream, 0).unwrap(),
            Value::ExactInt(n_large)
        );
    }

    #[test]
    fn ambient_context_parameter_preserves_jacobian_and_three_author_inheritance() {
        // Regression test for Astra Counterexample #2 (`g * (x - y)` with ambient `g = 1.0`)
        // combined with autonomous Space scan and capability Charter enforcement!
        let author_a = CallerId(1);
        let author_b = CallerId(2);
        let author_c = CallerId(3);
        let read_only_d = CallerId(4);
        let stranger_e = CallerId(99);

        let mut space = Space::new("ambient_and_inheritance", Charter::root(author_a));
        let x = space.register_cell("x", false, 4).unwrap();
        let y = space.register_cell("y", false, 4).unwrap();
        let g = space.register_cell("calibration", false, 4).unwrap();
        let out = space.register_cell("b_out", false, 4).unwrap();
        let f = space.open_fiber(author_a, Charter::root(author_a));

        for (id, v) in [(x, 2.0), (y, 3.0), (g, 1.0)] {
            space.inject(author_a, f, id, Value::Float(v), 0.0).unwrap();
        }

        let mut promise = OpGraph::new("sum");
        let px = promise.push(IrOp::Input(CoordRef::current(x)));
        let py = promise.push(IrOp::Input(CoordRef::current(y)));
        let psum = promise.push(IrOp::Add(px, py));
        promise.set_outputs(vec![psum]);
        space
            .commit_promise(author_a, "total", promise, vec![5.0], 1e-9)
            .unwrap();

        // Author B mounts `g * (x - y)` where `g` is NOT in steered coords
        let mut obs = OpGraph::new("gated_difference");
        let ox = obs.push(IrOp::Input(CoordRef::current(x)));
        let oy = obs.push(IrOp::Input(CoordRef::current(y)));
        let og = obs.push(IrOp::Input(CoordRef::current(g)));
        let diff = obs.push(IrOp::Sub(ox, oy));
        let gated = obs.push(IrOp::Mul(og, diff));
        obs.set_outputs(vec![gated]);

        space
            .register_operator(
                author_b,
                "b_sensor",
                Maturity::Rigid,
                OperatorBody::Graph(obs),
                vec![out],
                vec![],
            )
            .unwrap();

        // Autonomous Space scan discovers the exact port without human-passed `coords` or `obs`!
        let diag = discover_emergent_ports_from_space(&mut space, f, "auto", 1e-6).unwrap();
        let GenesisDiagnosis::PortsBorn(ports) = diag else {
            panic!("ambient context g=1.0 must NOT trigger RankDeficientNeedsTopology: {diag:?}");
        };
        assert_eq!(ports.len(), 1);
        let pid = ports[0];

        // Stranger E (no charter) and Read-Only D (`OBSERVE` only) MUST be denied steering!
        space
            .grant_caller_charter(author_a, read_only_d, Rights::OBSERVE, &[])
            .unwrap();
        assert!(matches!(
            space.steer_emergent_port(stranger_e, f, pid, 1.0),
            Err(LoError::PermissionDenied { .. })
        ));
        assert!(matches!(
            space.steer_emergent_port(read_only_d, f, pid, 1.0),
            Err(LoError::PermissionDenied { .. })
        ));

        // Author C (`OBSERVE | WISH`) steers `(2, 3) -> (1, 4)` while `x + y == 5` holds!
        space
            .grant_caller_charter(author_a, author_c, Rights::OBSERVE | Rights::WISH, &[])
            .unwrap();
        let res = space
            .steer_emergent_port(author_c, f, pid, -std::f64::consts::SQRT_2)
            .unwrap();
        assert!(matches!(
            res,
            SteerOutcome::Applied {
                max_promise_residual,
                ..
            } if max_promise_residual < 1e-12
        ));
        assert!(
            (space
                .read_cell(author_c, f, x)
                .unwrap()
                .to_numeric_scalar()
                .unwrap()
                - 1.0)
                .abs()
                < 1e-12
        );
        assert!(
            (space
                .read_cell(author_c, f, y)
                .unwrap()
                .to_numeric_scalar()
                .unwrap()
                - 4.0)
                .abs()
                < 1e-12
        );
    }
}
