mod adopt;
pub mod blueprint;
pub mod package;
pub use adopt::Discovery;

use std::path::Path;

pub use blueprint::{execute_blueprint_file, execute_blueprint_str, BlueprintRunReport};
use lo_kernel::Space;
pub use package::{
    execute_session_file, execute_session_with_space, SessionRunReport, SpaceSession,
    UnitMountReport,
};
use serde::{Deserialize, Serialize};

use crate::blueprint::tokenize;

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(tag = "kind")]
pub enum LoExecutionOutcome {
    Blueprint(BlueprintRunReport),
    UnitPackage(UnitMountReport),
    Session(SessionRunReport),
}

/// Auto-detects and executes any `.lo` file or package directory:
/// - directory -> executes `<dir>/session.lo`
/// - `session <name> { ... }` -> multi-package dynamic encounter & late-mount session
/// - `unit <name> { ... }` -> mounts & validates a standalone modular `Unit` package
/// - `space <name> { ... }` -> executes a declarative `Space` commitment blueprint
pub fn execute_lo_path(path: &Path) -> Result<LoExecutionOutcome, String> {
    if path.is_dir() {
        return execute_session_file(path).map(LoExecutionOutcome::Session);
    }
    let src = std::fs::read_to_string(path)
        .map_err(|e| format!("failed to read `{}`: {e}", path.display()))?;
    let toks = tokenize(&src)?;
    let first = toks.first().ok_or("empty .lo file")?;
    match first {
        blueprint::Tok::Ident(kw) if kw == "session" => {
            execute_session_file(path).map(LoExecutionOutcome::Session)
        }
        blueprint::Tok::Ident(kw) if kw == "unit" => {
            let mut sess = SpaceSession::new("unit_verify");
            sess.mount_unit_str(&src, Some(path.display().to_string()))
                .map(LoExecutionOutcome::UnitPackage)
        }
        blueprint::Tok::Ident(kw) if kw == "space" => {
            execute_blueprint_str(&src).map(LoExecutionOutcome::Blueprint)
        }
        other => Err(format!(
            "expected `.lo` file to begin with `unit`, `session`, or `space`, got {other:?}"
        )),
    }
}

fn load_space_for_inspection(path: &Path) -> Result<Space, String> {
    if path.is_dir() {
        let (sess, _) = execute_session_with_space(path)?;
        return Ok(sess.space);
    }
    if path.extension().and_then(|e| e.to_str()) == Some("json") {
        let raw = std::fs::read_to_string(path)
            .map_err(|e| format!("failed to read snapshot `{}`: {e}", path.display()))?;
        return Space::load_snapshot_json(&raw).map_err(|e| format!("{e:?}"));
    }
    let src = std::fs::read_to_string(path)
        .map_err(|e| format!("failed to read `{}`: {e}", path.display()))?;
    let toks = tokenize(&src)?;
    match toks.first() {
        Some(blueprint::Tok::Ident(kw)) if kw == "session" => {
            let (sess, _) = execute_session_with_space(path)?;
            Ok(sess.space)
        }
        Some(blueprint::Tok::Ident(kw)) if kw == "unit" => {
            let mut sess = SpaceSession::new("inspect_unit");
            sess.mount_unit_str(&src, Some(path.display().to_string()))?;
            Ok(sess.space)
        }
        other => Err(format!(
            "`inspect / freeze` expects a `.json` snapshot, `.lo` session/package dir, or `.lo` unit; got {other:?}"
        )),
    }
}

/// Decompiles every mounted and runtime-grown `Unit` in a `.json` snapshot or `.lo` session/package
/// into clean, human-readable `.lo` source code (`lifeop inspect`).
pub fn inspect_lo_target(path: &Path) -> Result<String, String> {
    let space = load_space_for_inspection(path)?;
    Ok(space.inspect_all_units_lo())
}

/// Decompiles a specific mounted or runtime-grown `Unit` (by unit name or junction name) into a
/// standalone, re-mountable `.lo` package file (`lifeop freeze`).
pub fn freeze_lo_unit(path: &Path, unit_or_junction: &str) -> Result<String, String> {
    let space = load_space_for_inspection(path)?;
    let fid = space.fibers.keys().next().copied();

    let target_uid = space
        .units
        .values()
        .find(|u| u.name == unit_or_junction)
        .map(|u| u.id)
        .or_else(|| {
            space
                .junctions
                .values()
                .find(|j| j.name == unit_or_junction)
                .and_then(|j| j.grown_unit)
        })
        .ok_or_else(|| {
            let names: Vec<String> = space.units.values().map(|u| u.name.clone()).collect();
            format!("unit or junction `{unit_or_junction}` not found; available units: {names:?}")
        })?;

    space
        .export_unit_as_lo(target_uid, fid)
        .map_err(|e| format!("{e:?}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn custom_blueprint_ambient_gain_and_above_2_pow_53_preserved() {
        let src = r#"
        space exact_large_stride {
          cell seq : Int = [9007199254740993, 9007199254740993, 9007199254740993]
          cell next_val : Int = 0

          promise arithmetic_progression(tolerance = 1e-9) {
            seq[-2] - 2 * seq[-1] + seq == 0
            seq == 9007199254740993
          }

          operator extrapolate -> next_val {
            2 * seq - seq[-1]
          }

          discover_ports stride(threshold = 1e-6)
          steer stride_0 by root delta = 0
          assert_exact_int(seq[-2], 9007199254740993)
          steer stride_0 by root delta = 3
          assert_exact_int(seq[-2], 9007199254740999)
          assert_exact_int(seq[-1], 9007199254740996)
          assert_exact_int(seq, 9007199254740993)
        }
        "#;
        let rep = execute_blueprint_str(src).unwrap();
        assert_eq!(rep.emergent_ports_born, vec!["stride_0"]);
        assert_eq!(rep.assertions_passed, 4);
    }

    #[test]
    fn freeze_runtime_grown_organ_to_lo_and_remount_statically_without_constructors() {
        let unit_a_src = r#"
        unit PulseA (owner = alice) {
          cell a_probe : Text = ""
          cell a_slot : Text = ""
          act micro_ping (probe_safe = true, args = ["PING"]) {
            set a_probe = "MICRO_PULSE"
          }
          act await_next_slot (probe_safe = true, args = ["TICK"]) {
            emit a_slot = "BUS_TICK" after 2.0ms
          }
        }
        "#;

        let unit_b_src = r#"
        unit SharedB (owner = bob) {
          private cell b_phase : Int = 1
          private cell b_reserved : Int = 0
          private cell b_mode : Int = 0
          cell b_status : Text = "ONLINE"
          cell b_probe_in : Text = ""
          cell b_slot_in : Text = ""
          cell b_echo : Text = ""
          cell b_clobbers : Int = 0
          cell b_out : Text = ""

          promise no_clobber {
            b_clobbers == 0
          }

          on_signal b_slot_in {
            if b_phase == 0 {
              set b_phase = 1
              set b_reserved = 0
              set b_mode = 0
            } else if b_phase == 1 {
              set b_phase = 2
              set b_reserved = 0
              set b_mode = 1
            } else {
              set b_phase = 0
              set b_reserved = 1
              set b_mode = 0
            }
          }

          on_signal b_probe_in {
            if b_reserved == 1 {
              set b_echo = "ECHO_BUSY"
            } else if b_mode == 1 {
              set b_echo = "ECHO_PRIMED"
            } else {
              set b_echo = "ECHO_COLD"
            }
          }

          act stage_mode (probe_safe = true, args = [0, 1]) {
            if b_reserved == 1 {
              set b_clobbers = b_clobbers + 1
            } else {
              set b_mode = arg
            }
          }

          act commit_work (effect_intent = "safe_shared_commit", witness = b_out, expected = "COMMITTED") {
            if b_reserved == 1 {
              set b_clobbers = b_clobbers + 1
            } else if b_mode == 1 {
              set b_out = "COMMITTED"
              set b_mode = 0
            } else {
              set b_out = "DROPPED"
            }
          }
        }
        "#;

        // 1. Live session grows L2 organ at J_AB after trouble
        let mut live = SpaceSession::new("live_grow");
        live.mount_unit_str(unit_a_src, None).unwrap();
        live.mount_unit_str(unit_b_src, None).unwrap();
        let session_src = r#"
        session grow_and_freeze {
          form_junction J_AB (
            members = [PulseA, SharedB],
            visible = [a_probe, a_slot, b_status, b_probe_in, b_slot_in, b_echo, b_out],
            passive_status = [b_status],
            stimulus = [a_probe],
            outcomes = [b_out],
            wire = (a_probe == "MICRO_PULSE" -> b_probe_in),
            wire = (a_slot == "BUS_TICK" -> b_slot_in),
            callable_acts = [micro_ping, await_next_slot, stage_mode, commit_work],
            trace_window_ms = 25.0,
            transport_delay_ms = 4.0
          )
          invoke_follow "safe_shared_commit" by carol arg = "J0" expect_verified = false
          constructor GrowSafe for J_AB (require_trouble = true, max_probes = 32, max_state_cells = 4) {
            parsimony_ladder(intent = "safe_shared_commit")
          }
          invoke_follow "safe_shared_commit" by carol arg = "J1" expect_verified = true
        }
        "#;
        live.execute_session_str(session_src, None).unwrap();

        let jid = live.junctions["J_AB"];
        let grown_uid = live.space.junctions[&jid].grown_unit.unwrap();
        let frozen_lo_src = live
            .space
            .export_unit_as_lo(grown_uid, Some(live.fiber))
            .unwrap();
        assert!(frozen_lo_src.contains("unit J_AB_grown_unit"));
        assert!(frozen_lo_src.contains("active_probe("));
        assert!(frozen_lo_src.contains("guarded_sequence("));

        // 2. Brand-new static Space mounts PulseA + SharedB + `frozen_lo_src` with ZERO constructors!
        let mut static_sess = SpaceSession::new("static_remount");
        static_sess.mount_unit_str(unit_a_src, None).unwrap();
        static_sess.mount_unit_str(unit_b_src, None).unwrap();
        static_sess.mount_unit_str(&frozen_lo_src, None).unwrap();

        let static_run = r#"
        session static_verify {
          form_junction J_STATIC (
            members = [PulseA, SharedB],
            visible = [a_probe, a_slot, b_status, b_probe_in, b_slot_in, b_echo, b_out],
            passive_status = [b_status],
            stimulus = [a_probe],
            outcomes = [b_out],
            wire = (a_probe == "MICRO_PULSE" -> b_probe_in),
            wire = (a_slot == "BUS_TICK" -> b_slot_in),
            callable_acts = [micro_ping, await_next_slot, stage_mode, commit_work],
            trace_window_ms = 25.0,
            transport_delay_ms = 4.0
          )
          invoke_follow "safe_shared_commit" by carol arg = "STATIC_JOB_1" expect_verified = true
          invoke_follow "safe_shared_commit" by carol arg = "STATIC_JOB_2" expect_verified = true
          assert_cell_eq(b_clobbers, 0)
        }
        "#;
        let rep = static_sess.execute_session_str(static_run, None).unwrap();
        assert_eq!(rep.assertions_passed, 3);
    }

    #[test]
    fn userland_lo_constructor_and_edge_toggle_freeze_roundtrip() {
        let unit_src = r#"
        unit TogglePartner (owner = bob) {
          private cell phase : Int = 1
          private cell cool_flag : Int = 0
          cell tick_in : Text = ""
          cell busy_flag : Int = 0
          cell out_wit : Text = ""

          on_signal tick_in {
            if phase == 1 {
              set phase = 0
              set busy_flag = 1
              set cool_flag = 1 - cool_flag
            } else {
              set phase = 1
              set busy_flag = 0
            }
          }

          observe window_free = busy_flag == 0

          act step_tick (probe_safe = true, args = ["TICK"]) {
            set tick_in = "TICK"
          }

          act cool_commit (effect_intent = "cool_only_commit", witness = out_wit, expected = "COOL_OK") {
            if busy_flag == 1 {
              set out_wit = "BUSY_ERR"
            } else if cool_flag == 0 {
              set out_wit = "COOL_OK"
            } else {
              set out_wit = "HOT_ERR"
            }
          }
        }
        "#;

        // Author a custom EdgeToggle constructor purely in `.lo` userland (`alloc_cell` + `publish_observe` + `publish_act`)!
        let mut sess = SpaceSession::new("userland_ctor_test");
        sess.mount_unit_str(unit_src, None).unwrap();
        let jid = sess
            .space
            .register_junction(
                "J_USER",
                sess.root_caller,
                vec![sess.units["TogglePartner"]],
                vec![
                    sess.cells["tick_in"],
                    sess.cells["busy_flag"],
                    sess.cells["out_wit"],
                ],
                vec![sess.cells["busy_flag"]],
                vec![],
                vec![sess.cells["out_wit"]],
                vec![],
                vec![sess.observe_ports["window_free"]],
                vec![sess.act_ports["step_tick"], sess.act_ports["cool_commit"]],
                25.0,
                1.0,
            )
            .unwrap();
        sess.junctions.insert("J_USER".into(), jid);

        let session_src = r#"
        session custom_userland_toggle {
          constructor CustomEdgeToggle for J_USER (require_trouble = false, max_probes = 8, max_state_cells = 4) {
            alloc_cell prev_free : Bool = true
            alloc_cell tog_bit : Int = 0
            alloc_cell cool_sense_out : Int = 0
            publish_observe user_cool_sense edge_toggle(
              upstream = window_free,
              pass = true,
              from = true,
              to = false,
              phase = 0,
              prev = prev_free,
              toggle = tog_bit,
              out = cool_sense_out
            )
            publish_act user_cool_commit (effect_intent = "cool_only_commit", witness = out_wit, expected = "COOL_OK") {
              guarded_sequence(obs = user_cool_sense, pass = 1, busy = [], commit = cool_commit)
            }
          }

          // Cycle 1: free + cool -> verified!
          invoke_follow "cool_only_commit" by alice arg = "C1" expect_verified = true
          // Tick into busy (true -> false falling edge toggles tog_bit 0 -> 1) -> hesitates!
          invoke_act step_tick by root arg = "TICK"
          invoke_follow "cool_only_commit" by alice arg = "B1" expect_verified = false
          // Tick into free + hot (tog_bit == 1) -> hesitates without HOT_ERR!
          invoke_act step_tick by root arg = "TICK"
          invoke_follow "cool_only_commit" by alice arg = "H1" expect_verified = false
          assert_cell_eq(out_wit, "COOL_OK")
          // Tick into busy (true -> false falling edge toggles tog_bit 1 -> 0) -> hesitates!
          invoke_act step_tick by root arg = "TICK"
          invoke_follow "cool_only_commit" by alice arg = "B2" expect_verified = false
          // Tick into free + cool (tog_bit == 0) -> verified again!
          invoke_act step_tick by root arg = "TICK"
          invoke_follow "cool_only_commit" by alice arg = "C2" expect_verified = true
        }
        "#;
        let rep = sess.execute_session_str(session_src, None).unwrap();
        assert_eq!(rep.assertions_passed, 6);

        // Verify `export_unit_as_lo` (`lifeop freeze`) decompiles `edge_toggle(...)` and re-mounts cleanly!
        let grown_uid = sess.space.junctions[&jid].grown_unit.unwrap();
        let frozen_src = sess
            .space
            .export_unit_as_lo(grown_uid, Some(sess.fiber))
            .unwrap();
        assert!(frozen_src.contains("edge_toggle("));

        let mut static_sess = SpaceSession::new("static_edge_remount");
        static_sess.mount_unit_str(unit_src, None).unwrap();
        static_sess.mount_unit_str(&frozen_src, None).unwrap();
        let static_check = r#"
        session verify_frozen_edge {
          invoke_follow "cool_only_commit" by alice arg = "STATIC_C1" expect_verified = true
        }
        "#;
        let srep = static_sess.execute_session_str(static_check, None).unwrap();
        assert_eq!(srep.assertions_passed, 1);
    }

    #[test]
    fn copresence_three_act_package_freezes_to_scaffold_free_lo_with_executable_companion() {
        let pkg_dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../packages/copresence_three_act");
        let rep = execute_session_file(&pkg_dir).unwrap();
        assert!(rep.assertions_passed >= 10);

        // Freeze `J_CAL` to standalone `.lo` source text (`lifeop freeze`)
        let frozen_lo = freeze_lo_unit(&pkg_dir, "J_CAL").unwrap();
        assert!(frozen_lo.contains("observe calibrated_x_obs ="));
        assert!(frozen_lo.contains("act invalidate_calibration"));
        assert!(frozen_lo.contains("act recalibrate_polarity"));
        assert!(frozen_lo.contains("act act_aligned"));
        assert!(
            !frozen_lo.contains("ref_x"),
            "frozen .lo organ and calibration companion must have zero dependency on scaffold cell ref_x"
        );

        // Mount into a fresh host Space with ONLY `02_uncalibrated_sensor.lo` + `03_aligned_effector.lo`
        // (NO `01_reference_scaffold.lo` and ZERO constructors!), flip polarity, and recalibrate via companion!
        let mut host = SpaceSession::new("scaffold_free_transplant_host");
        host.mount_unit_file(&pkg_dir.join("02_uncalibrated_sensor.lo"))
            .unwrap();
        host.mount_unit_file(&pkg_dir.join("03_aligned_effector.lo"))
            .unwrap();
        host.mount_unit_str(&frozen_lo, None).unwrap();

        // Note: `frozen_lo` was exported at the end of `session.lo` after `sigma_hat` re-calibrated to `+1`,
        // while fresh `02_uncalibrated_sensor.lo` boots with `true_sigma = -1` (an inverted transplant host!).
        // Verify the frozen `.lo` companion brakes safely via `invalidate_calibration` and re-grounds via `recalibrate_polarity`!
        let transplant_session = r#"
        session verify_transplant_companion {
          invoke_act set_world_x by root arg = 1
          invoke_act sense_world_event by root arg = 1

          invoke_act invalidate_calibration by carol arg = 0
          invoke_follow "commit_aligned" by carol arg = 0 expect_verified = false
          assert_cell_eq(wrong_sign_faults, 0)

          invoke_act recalibrate_polarity by carol arg = 1
          invoke_follow "commit_aligned" by carol arg = 0 expect_verified = true

          invoke_act set_world_x by root arg = -1
          invoke_act sense_world_event by root arg = -1
          invoke_follow "commit_aligned" by carol arg = 0 expect_verified = true
          assert_cell_eq(wrong_sign_faults, 0)
        }
        "#;
        let trep = host.execute_session_str(transplant_session, None).unwrap();
        assert_eq!(trep.assertions_passed, 5);
    }
}
