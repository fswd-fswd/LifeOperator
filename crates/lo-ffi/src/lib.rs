use std::ffi::{CStr, CString};
use std::os::raw::c_char;

use lo_core::{CallerId, Charter, Value};
use lo_cuda::AccelBackend;
use lo_evolve::{discover_commitment_preserving_ports, GenesisDiagnosis};
use lo_ir::{CoordRef, IrOp, OpGraph};
use lo_kernel::{Space, SteerOutcome};
use lo_lang::{execute_lo_path, inspect_lo_target};
use serde::{Deserialize, Serialize};

#[derive(Serialize)]
struct VersionInfo<'a> {
    name: &'a str,
    version: &'a str,
    accelerator: &'a str,
}

#[derive(Deserialize)]
struct NullspaceProbeRequest {
    /// 3-element historical sequence `[x0, x1, x2]` satisfying `x0 + x2 == 2*x1`
    sequence: [i64; 3],
    /// Requested step delta applied along the machine-discovered commitment-nullspace port
    steer_delta: f64,
}

#[derive(Serialize)]
struct NullspaceProbeResponse {
    ok: bool,
    discovered_port_name: String,
    unit_direction: Vec<f64>,
    integer_lattice_step: Option<Vec<i64>>,
    steered_sequence: [i64; 3],
    equal_step_preserved: bool,
    endpoint_preserved: bool,
    max_promise_residual: f64,
}

fn to_c_string(s: String) -> *mut c_char {
    CString::new(s)
        .unwrap_or_else(|_| CString::new("{\"ok\":false}").unwrap())
        .into_raw()
}

/// Returns JSON runtime metadata (`name`, `version`, `accelerator`).
/// Caller must free the returned pointer via `lo_free_string`.
#[no_mangle]
pub extern "C" fn lo_runtime_info_json() -> *mut c_char {
    let backend = AccelBackend::detect();
    let info = VersionInfo {
        name: "LifeOperator",
        version: env!("CARGO_PKG_VERSION"),
        accelerator: backend.label(),
    };
    to_c_string(serde_json::to_string(&info).unwrap_or_default())
}

/// Executes an in-process commitment-preserving port discovery & exact steering session
/// from JSON over the C ABI (callable from Python `ctypes` in microseconds).
///
/// # Safety
/// `req_json_ptr` must be a valid NUL-terminated UTF-8 C string pointer.
#[no_mangle]
pub unsafe extern "C" fn lo_nullspace_session_json(req_json_ptr: *const c_char) -> *mut c_char {
    if req_json_ptr.is_null() {
        return to_c_string("{\"ok\":false,\"error\":\"null pointer\"}".into());
    }
    let Ok(raw) = CStr::from_ptr(req_json_ptr).to_str() else {
        return to_c_string("{\"ok\":false,\"error\":\"invalid utf8\"}".into());
    };
    let req: NullspaceProbeRequest = match serde_json::from_str(raw) {
        Ok(r) => r,
        Err(e) => return to_c_string(format!("{{\"ok\":false,\"error\":\"{e}\"}}")),
    };

    let caller = CallerId(1);
    let mut space = Space::new("ffi_space", Charter::root(caller));
    let stream = space.register_cell("x", false, 8).unwrap();
    let fiber = space.open_fiber(caller, Charter::root(caller));

    for (idx, val) in req.sequence.iter().enumerate() {
        space
            .inject(
                caller,
                fiber,
                stream,
                Value::ExactInt(*val),
                (idx * 10) as f64,
            )
            .unwrap();
    }

    let x0 = CoordRef::lagged(stream, 2);
    let x1 = CoordRef::lagged(stream, 1);
    let x2 = CoordRef::lagged(stream, 0);
    let coords = vec![x0, x1, x2];

    let mut p_graph = OpGraph::new("equal_step_promise");
    let n0 = p_graph.push(IrOp::Input(x0));
    let n1 = p_graph.push(IrOp::Input(x1));
    let n2 = p_graph.push(IrOp::Input(x2));
    let eq = p_graph.push(IrOp::Affine {
        terms: vec![(n0, 1.0), (n1, -2.0), (n2, 1.0)],
        bias: 0.0,
    });
    p_graph.set_outputs(vec![eq, n2]);
    let endpoint_exact = req.sequence[2] as i128;
    space
        .commit_exact_int_promise(
            caller,
            "promise_eq_step",
            p_graph,
            vec![0, endpoint_exact],
            1e-9,
        )
        .unwrap();

    let mut y_graph = OpGraph::new("next_extrapolation");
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
        "stride_freedom",
        1e-6,
        1.0,
    )
    .unwrap();

    let GenesisDiagnosis::PortsBorn(ports) = diag else {
        return to_c_string("{\"ok\":false,\"error\":\"no port born\"}".into());
    };
    let pid = ports[0];
    let port_meta = space.emergent_ports[&pid].clone();

    let max_res = match space
        .steer_emergent_port(caller, fiber, pid, req.steer_delta)
        .unwrap()
    {
        SteerOutcome::Applied {
            max_promise_residual,
            ..
        } => max_promise_residual,
        SteerOutcome::ConflictWithPromise { residual, .. } => residual,
    };

    let s0 = space
        .read_cell_lag(caller, fiber, stream, 2)
        .unwrap()
        .as_exact_int()
        .unwrap_or(0);
    let s1 = space
        .read_cell_lag(caller, fiber, stream, 1)
        .unwrap()
        .as_exact_int()
        .unwrap_or(0);
    let s2 = space
        .read_cell_lag(caller, fiber, stream, 0)
        .unwrap()
        .as_exact_int()
        .unwrap_or(0);

    let resp = NullspaceProbeResponse {
        ok: true,
        discovered_port_name: port_meta.name,
        unit_direction: port_meta.unit_direction,
        integer_lattice_step: port_meta.integer_lattice_step,
        steered_sequence: [s0, s1, s2],
        equal_step_preserved: (s0 as i128 + s2 as i128) == 2 * (s1 as i128),
        endpoint_preserved: s2 == req.sequence[2],
        max_promise_residual: max_res,
    };
    to_c_string(serde_json::to_string(&resp).unwrap_or_default())
}

#[derive(Deserialize)]
struct PlatformProbeRequest {
    /// Initial 4-corner vertical actuator positions `[z_fl, z_fr, z_rl, z_rr]`
    actuators: [f64; 4],
    /// Steering deltas `[delta_port_0, delta_port_1]` along the 2 discovered commitment-nullspace ports
    steer_deltas: [f64; 2],
}

#[derive(Serialize)]
struct PlatformProbeResponse {
    ok: bool,
    ports_born: usize,
    port_names: Vec<String>,
    port_directions: Vec<Vec<f64>>,
    steered_actuators: [f64; 4],
    roll_residual: f64,
    pitch_residual: f64,
    mean_elevation: f64,
}

/// Discovers the 2D commitment-nullspace of a 4-actuator optical table (`Roll = 0`, `Pitch = 0`)
/// and applies simultaneous multi-caller steering over C-ABI JSON.
///
/// # Safety
/// `req_json_ptr` must be a valid NUL-terminated UTF-8 C string pointer.
#[no_mangle]
pub unsafe extern "C" fn lo_platform_nullspace_json(req_json_ptr: *const c_char) -> *mut c_char {
    if req_json_ptr.is_null() {
        return to_c_string("{\"ok\":false,\"error\":\"null pointer\"}".into());
    }
    let Ok(raw) = CStr::from_ptr(req_json_ptr).to_str() else {
        return to_c_string("{\"ok\":false,\"error\":\"invalid utf8\"}".into());
    };
    let req: PlatformProbeRequest = match serde_json::from_str(raw) {
        Ok(r) => r,
        Err(e) => return to_c_string(format!("{{\"ok\":false,\"error\":\"{e}\"}}")),
    };

    let root = CallerId(1);
    let mut space = Space::new("ffi_platform", Charter::root(root));
    let z1 = space.register_cell("z_fl", false, 4).unwrap();
    let z2 = space.register_cell("z_fr", false, 4).unwrap();
    let z3 = space.register_cell("z_rl", false, 4).unwrap();
    let z4 = space.register_cell("z_rr", false, 4).unwrap();
    let cells = [z1, z2, z3, z4];
    let fiber = space.open_fiber(root, Charter::root(root));

    for (c, &val) in cells.iter().zip(req.actuators.iter()) {
        space
            .inject(root, fiber, *c, Value::Float(val), 0.0)
            .unwrap();
    }

    let coords: Vec<CoordRef> = cells.iter().map(|&c| CoordRef::current(c)).collect();

    // Promise: Roll = (z1 + z3) - (z2 + z4) == initial_roll, Pitch = (z1 + z2) - (z3 + z4) == initial_pitch
    let init_roll = (req.actuators[0] + req.actuators[2]) - (req.actuators[1] + req.actuators[3]);
    let init_pitch = (req.actuators[0] + req.actuators[1]) - (req.actuators[2] + req.actuators[3]);

    let mut p_graph = OpGraph::new("optical_level_promise");
    let n1 = p_graph.push(IrOp::Input(coords[0]));
    let n2 = p_graph.push(IrOp::Input(coords[1]));
    let n3 = p_graph.push(IrOp::Input(coords[2]));
    let n4 = p_graph.push(IrOp::Input(coords[3]));
    let roll = p_graph.push(IrOp::Affine {
        terms: vec![(n1, 1.0), (n3, 1.0), (n2, -1.0), (n4, -1.0)],
        bias: 0.0,
    });
    let pitch = p_graph.push(IrOp::Affine {
        terms: vec![(n1, 1.0), (n2, 1.0), (n3, -1.0), (n4, -1.0)],
        bias: 0.0,
    });
    p_graph.set_outputs(vec![roll, pitch]);
    space
        .commit_promise(
            root,
            "level_table",
            p_graph,
            vec![init_roll, init_pitch],
            1e-8,
        )
        .unwrap();

    // Downstream observable Y: [mean_elevation, diagonal_twist]
    let mut y_graph = OpGraph::new("table_observables");
    let y1 = y_graph.push(IrOp::Input(coords[0]));
    let y2 = y_graph.push(IrOp::Input(coords[1]));
    let y3 = y_graph.push(IrOp::Input(coords[2]));
    let y4 = y_graph.push(IrOp::Input(coords[3]));
    let elev = y_graph.push(IrOp::Affine {
        terms: vec![(y1, 0.25), (y2, 0.25), (y3, 0.25), (y4, 0.25)],
        bias: 0.0,
    });
    let twist = y_graph.push(IrOp::Affine {
        terms: vec![(y1, 0.5), (y4, 0.5), (y2, -0.5), (y3, -0.5)],
        bias: 0.0,
    });
    y_graph.set_outputs(vec![elev, twist]);

    let diag = discover_commitment_preserving_ports(
        &mut space,
        fiber,
        &coords,
        &y_graph,
        "table_freedom",
        1e-6,
        0.5,
    )
    .unwrap();

    let GenesisDiagnosis::PortsBorn(ports) = diag else {
        return to_c_string("{\"ok\":false,\"error\":\"no ports born\"}".into());
    };

    for (idx, &pid) in ports.iter().take(2).enumerate() {
        let _ = space.steer_emergent_port(root, fiber, pid, req.steer_deltas[idx]);
    }

    let mut steered = [0.0; 4];
    for (i, &c) in cells.iter().enumerate() {
        steered[i] = space
            .read_cell(root, fiber, c)
            .unwrap()
            .to_numeric_scalar()
            .unwrap_or(0.0);
    }
    let final_roll = ((steered[0] + steered[2]) - (steered[1] + steered[3])) - init_roll;
    let final_pitch = ((steered[0] + steered[1]) - (steered[2] + steered[3])) - init_pitch;
    let mean_elev = 0.25 * (steered[0] + steered[1] + steered[2] + steered[3]);

    let mut port_names = Vec::new();
    let mut port_directions = Vec::new();
    for pid in &ports {
        let m = &space.emergent_ports[pid];
        port_names.push(m.name.clone());
        port_directions.push(m.unit_direction.clone());
    }

    let resp = PlatformProbeResponse {
        ok: true,
        ports_born: ports.len(),
        port_names,
        port_directions,
        steered_actuators: steered,
        roll_residual: final_roll.abs(),
        pitch_residual: final_pitch.abs(),
        mean_elevation: mean_elev,
    };
    to_c_string(serde_json::to_string(&resp).unwrap_or_default())
}

#[derive(Deserialize)]
struct ExecuteLoPathRequest {
    path: String,
}

/// Executes any `.lo` package directory, live `session`, modular `unit`, or `space` blueprint
/// over C-ABI JSON, returning structured execution diagnostics and cell snapshots.
///
/// # Safety
/// `req_json_ptr` must be a valid NUL-terminated UTF-8 C string pointer.
#[no_mangle]
pub unsafe extern "C" fn lo_execute_lo_path_json(req_json_ptr: *const c_char) -> *mut c_char {
    if req_json_ptr.is_null() {
        return to_c_string("{\"ok\":false,\"error\":\"null pointer\"}".into());
    }
    let Ok(raw) = CStr::from_ptr(req_json_ptr).to_str() else {
        return to_c_string("{\"ok\":false,\"error\":\"invalid utf8\"}".into());
    };
    let req: ExecuteLoPathRequest = match serde_json::from_str(raw) {
        Ok(r) => r,
        Err(e) => return to_c_string(format!("{{\"ok\":false,\"error\":\"{e}\"}}")),
    };
    match execute_lo_path(std::path::Path::new(&req.path)) {
        Ok(outcome) => {
            let val = serde_json::json!({
                "ok": true,
                "outcome": outcome,
            });
            to_c_string(serde_json::to_string(&val).unwrap_or_default())
        }
        Err(err) => {
            let val = serde_json::json!({
                "ok": false,
                "error": err,
            });
            to_c_string(serde_json::to_string(&val).unwrap_or_default())
        }
    }
}

/// Decompiles all mounted and runtime-grown `Unit`s in a `.json` snapshot or `.lo` session/package
/// into readable `.lo` source text over C-ABI JSON.
///
/// # Safety
/// `req_json_ptr` must be a valid NUL-terminated UTF-8 C string pointer.
#[no_mangle]
pub unsafe extern "C" fn lo_inspect_lo_path_json(req_json_ptr: *const c_char) -> *mut c_char {
    if req_json_ptr.is_null() {
        return to_c_string("{\"ok\":false,\"error\":\"null pointer\"}".into());
    }
    let Ok(raw) = CStr::from_ptr(req_json_ptr).to_str() else {
        return to_c_string("{\"ok\":false,\"error\":\"invalid utf8\"}".into());
    };
    let req: ExecuteLoPathRequest = match serde_json::from_str(raw) {
        Ok(r) => r,
        Err(e) => return to_c_string(format!("{{\"ok\":false,\"error\":\"{e}\"}}")),
    };
    match inspect_lo_target(std::path::Path::new(&req.path)) {
        Ok(lo_source) => {
            let val = serde_json::json!({
                "ok": true,
                "lo_source": lo_source,
            });
            to_c_string(serde_json::to_string(&val).unwrap_or_default())
        }
        Err(err) => {
            let val = serde_json::json!({
                "ok": false,
                "error": err,
            });
            to_c_string(serde_json::to_string(&val).unwrap_or_default())
        }
    }
}

/// Frees a C string allocated by `lo-ffi`.
///
/// # Safety
/// `ptr` must have been returned by an `lo_*_json` function and not previously freed.
#[no_mangle]
pub unsafe extern "C" fn lo_free_string(ptr: *mut c_char) {
    if !ptr.is_null() {
        let _ = CString::from_raw(ptr);
    }
}
