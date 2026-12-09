pub mod crystallize;
pub mod nullspace;
pub mod plasticity;

pub use crystallize::{
    crystallize_in_shadow, detach_tutor, link_side_branch_to_crystallized,
    select_minimal_guard_pointers, ShadowEpisode, Tutor,
};
pub use nullspace::{
    discover_commitment_preserving_ports, try_rationalize_integer_direction, GenesisDiagnosis,
};
pub use plasticity::{qprop_policy_gradient, MultiStageWeight};

#[cfg(test)]
mod tests {
    use super::*;
    use lo_core::{CallerId, Charter, Value};
    use lo_ir::{CoordRef, IrOp, OpGraph};
    use lo_kernel::{Space, SteerOutcome};

    #[test]
    fn qprop_deterministic_gradient_never_freezes() {
        // Exact analytical counterexample: pi = (0.8, 0.2), deterministic reward = Q = (1.0, 0.0).
        // Naive action-dependent REINFORCE baseline `(r - Q(v, a*))` gives 0.0; Q-Prop must output +0.16!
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

        // Feed large 64-bit numbers (beyond f64 53-bit mantissa if naively rounded? Keep exact check!)
        // Start with `(100, 104, 108)`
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

        // Author A ONLY commits `x0 + x2 - 2*x1 == 0` and pins current endpoint `x2 == 108`.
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
            .commit_promise(
                author_a,
                "equal_step_at_108",
                p_graph,
                vec![0.0, 108.0],
                1e-9,
            )
            .unwrap();

        // Downstream interaction `Y` depends on historical dynamics (e.g. next expected value `2*x2 - x1`)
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

        // Verify integer lattice rationalization succeeded (`[2, 1, 0]`)!
        let step_vec = space.emergent_ports[&stride_port]
            .integer_lattice_step
            .clone()
            .expect("must rationalize exact integer generator");
        assert_eq!(step_vec, vec![2, 1, 0]);

        // Author C steers `stride_port` by `-6` (increasing `x2 - x1` from `4` to `10` -> `(88, 98, 108)`)!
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
}
