//! Standalone Three-Author Capability Inheritance Example
//!
//! Run with:
//!   cargo run -p lo-evolve --example three_author_inheritance
//!
//! Demonstrates LifeOperator's core runtime thesis:
//! 1. Author A creates a Space with state `(x, y) = (2.0, 3.0)` and commits invariant `x + y == 5.0`
//!    (plus a Sealed private calibration key), without pre-defining any control port.
//! 2. Author B independently mounts a downstream computation `out = gain * (x - y)` onto the Space
//!    (where `gain = 1.0` is an ordinary ambient context cell).
//! 3. The runtime scans the Space (`discover_emergent_ports_from_space`) without human-supplied
//!    coordinate lists or bespoke consequence graphs, birthing an emergent port in `ker(J_P)`.
//! 4. Author C receives an attenuated `OBSERVE | WISH` Charter (cannot commit promises or read
//!    Author A's sealed key), discovers the runtime-born port, and steers `(2.0, 3.0) -> (1.0, 4.0)`
//!    while Author A's `x + y == 5.0` invariant holds at `0.0` residual — whereas an uninvited
//!    Caller D is rejected by capability governance.

use lo_core::{CallerId, Charter, LoError, Rights, Value};
use lo_evolve::{discover_emergent_ports_from_space, GenesisDiagnosis};
use lo_ir::{CoordRef, IrOp, OpGraph};
use lo_kernel::{Maturity, OperatorBody, Space, SteerOutcome};

fn main() {
    let author_a = CallerId(1);
    let author_b = CallerId(2);
    let author_c = CallerId(3);
    let intruder_d = CallerId(99);

    // --- Stage 1: Author A defines substrate & commits invariant `x + y == 5.0` ---
    let mut space = Space::new("shared_reactor_space", Charter::root(author_a));
    let cell_x = space.register_cell("x", false, 4).unwrap();
    let cell_y = space.register_cell("y", false, 4).unwrap();
    let cell_gain = space.register_cell("ambient_gain", false, 4).unwrap();
    let cell_out = space.register_cell("b_readout", false, 4).unwrap();
    let cell_secret = space.register_cell("a_private_token", true, 2).unwrap();

    let fiber = space.open_fiber(author_a, Charter::root(author_a));
    space
        .inject(author_a, fiber, cell_x, Value::Float(2.0), 0.0)
        .unwrap();
    space
        .inject(author_a, fiber, cell_y, Value::Float(3.0), 0.0)
        .unwrap();
    space
        .inject(author_a, fiber, cell_gain, Value::Float(1.0), 0.0)
        .unwrap();
    space
        .inject(
            author_a,
            fiber,
            cell_secret,
            Value::Text("A_SEALED_KEY".into()),
            0.0,
        )
        .unwrap();

    let mut sum_promise = OpGraph::new("conserve_total_mass");
    let px = sum_promise.push(IrOp::Input(CoordRef::current(cell_x)));
    let py = sum_promise.push(IrOp::Input(CoordRef::current(cell_y)));
    let psum = sum_promise.push(IrOp::Add(px, py));
    sum_promise.set_outputs(vec![psum]);
    space
        .commit_promise(author_a, "x_plus_y_eq_5", sum_promise, vec![5.0], 1e-9)
        .unwrap();

    // --- Stage 2: Author B mounts an ordinary downstream operator `gain * (x - y)` ---
    space
        .grant_caller_charter(author_a, author_b, Rights::OBSERVE | Rights::INJECT, &[])
        .unwrap();
    let mut b_op = OpGraph::new("calibrated_differential_sensor");
    let bx = b_op.push(IrOp::Input(CoordRef::current(cell_x)));
    let by = b_op.push(IrOp::Input(CoordRef::current(cell_y)));
    let bg = b_op.push(IrOp::Input(CoordRef::current(cell_gain)));
    let diff = b_op.push(IrOp::Sub(bx, by));
    let prod = b_op.push(IrOp::Mul(bg, diff));
    b_op.set_outputs(vec![prod]);
    let b_op_id = space
        .register_operator(
            author_b,
            "b_diff_operator",
            Maturity::Rigid,
            OperatorBody::Graph(b_op),
            vec![cell_out],
            vec![],
        )
        .unwrap();
    space.fire_operator(fiber, b_op_id, 1.0).unwrap();

    // --- Stage 3: Runtime autonomously discovers emergent port from Space topology ---
    let diag =
        discover_emergent_ports_from_space(&mut space, fiber, "emergent_handle", 1e-6).unwrap();
    let GenesisDiagnosis::PortsBorn(ports) = diag else {
        panic!("Expected runtime to birth 1 emergent port, got {diag:?}");
    };
    assert_eq!(ports.len(), 1);
    let port_id = ports[0];
    let dir = space.emergent_ports[&port_id].unit_direction.clone();
    println!(
        "[1] Runtime birthed port '{}' (id={port_id:?}) with direction [{:.4}, {:.4}]",
        space.emergent_ports[&port_id].name, dir[0], dir[1]
    );

    // --- Stage 4: Author C inherits attenuated steering charter; Intruder D is blocked ---
    space
        .grant_caller_charter(author_a, author_c, Rights::OBSERVE | Rights::WISH, &[])
        .unwrap();

    // Intruder D has no Charter -> rejected
    let denied = space.steer_emergent_port(intruder_d, fiber, port_id, 1.0);
    assert!(matches!(denied, Err(LoError::PermissionDenied { .. })));
    // Author C cannot read Author A's sealed token -> rejected
    assert!(matches!(
        space.read_cell(author_c, fiber, cell_secret),
        Err(LoError::SealedCellAccess { .. })
    ));

    // Move along `[+1/sqrt(2), -1/sqrt(2)]` by `-sqrt(2)` -> shifts `(2, 3)` to `(1, 4)`!
    let step = -std::f64::consts::SQRT_2;
    let outcome = space
        .steer_emergent_port(author_c, fiber, port_id, step)
        .unwrap();
    let SteerOutcome::Applied {
        max_promise_residual,
        ..
    } = outcome
    else {
        panic!("Expected Applied outcome");
    };
    space.fire_operator(fiber, b_op_id, 2.0).unwrap();

    let new_x = space
        .read_cell(author_c, fiber, cell_x)
        .unwrap()
        .to_numeric_scalar()
        .unwrap();
    let new_y = space
        .read_cell(author_c, fiber, cell_y)
        .unwrap()
        .to_numeric_scalar()
        .unwrap();
    let new_b = space
        .read_cell(author_c, fiber, cell_out)
        .unwrap()
        .to_numeric_scalar()
        .unwrap();

    println!(
        "[2] Author C steered state: (x={new_x:.4}, y={new_y:.4}) | Author A promise residual={max_promise_residual:.2e} | Author B readout={new_b:.4}"
    );
    assert!((new_x - 1.0).abs() < 1e-12);
    assert!((new_y - 4.0).abs() < 1e-12);
    assert!(max_promise_residual < 1e-12);
    assert!((new_b - (-3.0)).abs() < 1e-12);
    println!("[OK] Three-author capability inheritance verified with zero invariant drift.");
}
