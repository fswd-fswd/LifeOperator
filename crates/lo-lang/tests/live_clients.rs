use std::path::{Path, PathBuf};

use lo_lang::{execute_session_with_space, SessionRunReport, SpaceSession};

fn dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../packages/live_clients")
}

fn run(s: &mut SpaceSession, body: &str) -> Result<SessionRunReport, String> {
    s.execute_live_input(body, Some(&dir()))
}

fn keep_only_present(s: &mut SpaceSession) {
    s.space.event_log.clear();
    s.checkpoints.clear();
    for f in s.space.fibers.values_mut() {
        for tr in f.traces.values_mut() {
            tr.samples.truncate(1);
            tr.envelopes = [0.0; 3];
        }
    }
}

fn calibrated() -> SpaceSession {
    let mut s = SpaceSession::new("old");
    let source = include_str!("../../../packages/live_clients/session.lo");
    let old = source
        .split_once('{')
        .unwrap()
        .1
        .split_once("mount \"polarity.lo\"")
        .unwrap()
        .0;
    run(&mut s, old).unwrap();
    let cell = s.cells["reader"];
    s.space.cells.get_mut(&cell).unwrap().name = "elm".into();
    s.space.units.get_mut(&s.units["Builder"]).unwrap().name = "Orchard".into();
    s.rebuild_indices_from_space();
    keep_only_present(&mut s);
    s
}

const MEASURE: &str = r#"mount "polarity.lo" find [sense:Relay] try measure(0) advance_ms 100 where response == 1 and count == 1"#;

#[test]
fn a_new_client_can_find_an_existing_computation_without_a_write_history() {
    let mut s = calibrated();
    let f = &s.space.fibers[&s.fiber];
    let before = (f.clock_ms, f.relays.formed(), f.relays.delivered);
    let phase = s.space.units[&s.units["Orchard"]]
        .owned_cells
        .iter()
        .find(|c| s.space.cells[c].name == "phase")
        .copied()
        .unwrap();
    let old_phase = f.traces[&phase].clone();
    let r = run(&mut s, MEASURE).unwrap();
    assert_eq!(r.discoveries[0].provider, "Orchard");
    assert_eq!(r.discoveries[0].inputs["sense"], "elm");
    assert_eq!(r.discoveries[0].trials, 4);
    let f = &s.space.fibers[&s.fiber];
    assert_eq!((f.clock_ms, f.relays.formed(), f.relays.delivered), before);
    assert_eq!(f.traces[&phase], old_phase);
    assert!(f.pending_messages.is_empty());
    run(&mut s, "assert_cell_eq(count, 0) invoke_act orient by neighbor arg = -1 invoke_act measure by technician arg = 5 advance_ms 100 assert_cell_eq(response,-1) assert_cell_eq(count,1)").unwrap();
}

#[test]
fn echo_silence_ties_and_invalid_trials_cannot_install_a_client() {
    let mut s = calibrated();
    let before = s.space.save_snapshot_json().unwrap();
    for (code, reason) in [
        (
            MEASURE.replace("response == 1 and count == 1", "count == 1"),
            "ambiguous receivers",
        ),
        // With zero input only the sign reader would respond with one.
        // A condition that is also true without it gives no evidence.
        (
            MEASURE.replace("response == 1 and count == 1", "count == 0"),
            "no matching",
        ),
        (
            MEASURE.replace("response == 1 and count == 1", "1 == 1"),
            "no matching",
        ),
        (MEASURE.replace("try measure", "try orient"), "own action"),
        (MEASURE.replace("100 where", "60001 where"), "duration"),
        (
            MEASURE.replace("response == 1", "remembers == 1"),
            "unknown cell",
        ),
    ] {
        let e = run(&mut s, &code).unwrap_err();
        assert!(e.contains(reason), "{e}");
        assert_eq!(s.space.save_snapshot_json().unwrap(), before);
    }
    s.space.cells.get_mut(&s.cells["elm"]).unwrap().sealed = true;
    assert!(run(&mut s, MEASURE).unwrap_err().contains("no matching"));
    assert!(!s.units.contains_key("Meter"));
}

#[test]
fn an_independent_client_reaches_two_preimages_through_an_old_learned_route() {
    let (mut s, _) =
        execute_session_with_space(&dir().join("../learned_probes/workbench.lo")).unwrap();
    run(
        &mut s,
        "invoke_act submit by author arg = 157 advance_ms 140 advance_ms 250",
    )
    .unwrap();
    assert!(run(&mut s, MEASURE)
        .unwrap_err()
        .contains("empty message queue"));
    s.load_extension(&dir().join("../late_observers/join.lo"))
        .unwrap();
    run(&mut s, "advance_ms 10000").unwrap();
    s.load_extension(&dir().join("../late_observers/handoff.lo"))
        .unwrap();
    run(&mut s, "invoke_act offer by publisher arg = 512 invoke_act inspect by late arg = 64 invoke_act choose by late arg = 57").unwrap();
    s.space.cells.get_mut(&s.cells["menu"]).unwrap().name = "larch".into();
    s.rebuild_indices_from_space();
    keep_only_present(&mut s);
    let before = s.space.save_snapshot_json().unwrap();
    let weak = r#"mount "position.lo" using [current, samples] find [route:Relay] try position(57) advance_ms 10000 where arrived == 1"#;
    assert!(run(&mut s, weak)
        .unwrap_err()
        .contains("ambiguous receivers"));
    assert_eq!(before, s.space.save_snapshot_json().unwrap());
    let r = s.load_extension(&dir().join("connect.lo")).unwrap();
    assert_eq!(r.discoveries[0].inputs["route"], "larch");
    let before_control = s.space.save_snapshot_json().unwrap();
    s.load_extension(&dir().join("disconnect_facts.lo"))
        .unwrap();
    assert_eq!(s.space.save_snapshot_json().unwrap(), before_control);
    run(
        &mut s,
        r#"
        assert_cell_eq(accepted_moves, 0)
        assert_cell_eq(visits, 15)
        invoke_act position by arranger arg = 157
        advance_ms 10000
        assert_cell_eq(applied, 57)
        assert_cell_eq(traveled, 5)
        assert_cell_eq(experiments, 9)
        assert_cell_eq(visits, 20)
        invoke_act retract by publisher arg = 0
        invoke_act position by arranger arg = 57
        advance_ms 10000
        assert_cell_eq(visits, 20)
        invoke_act offer by publisher arg = 512
        invoke_act position by arranger arg = 57
        advance_ms 10000
        assert_cell_eq(applied, 64)
        assert_cell_eq(accepted_moves, 2)
        assert_cell_eq(visits, 26)
        assert_cell_eq(experiments, 9)
        assert_cell_eq(debits, 1)
    "#,
    )
    .unwrap();
}
