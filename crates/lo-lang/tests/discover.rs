use lo_lang::{execute_session_with_space, SessionRunReport, SpaceSession};
use std::path::Path;

const RECORDER: &str = r#"adopt "../composable_actions/record.lo" find [applied:Int, last_pulse:Int in [-1,1]] init begin where without(then(inverse(positive),positive),states) != links()"#;
const LOST: &str = r#"adopt "changes.lo" find [current:Relation] init seed where missing != links() and missing == gained"#;

fn run(s: &mut SpaceSession, code: &str) -> Result<SessionRunReport, String> {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../packages/late_observers");
    let text = format!("session {} {{ {code} }}", s.space.name);
    s.execute_session_str(&text, Some(&dir))
}

fn cut() -> SpaceSession {
    let file =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../packages/learned_probes/workbench.lo");
    let mut s = execute_session_with_space(&file).unwrap().0;
    run(
        &mut s,
        "invoke_act submit by author arg = 157 advance_ms 140 advance_ms 250",
    )
    .unwrap();
    s
}

#[test]
fn names_are_local_to_the_observer_and_live_signals_keep_the_selected_binding() {
    let mut s = cut();
    for (old, new) in [("applied", "cedar"), ("last_pulse", "ash")] {
        s.space.cells.get_mut(&s.cells[old]).unwrap().name = new.to_owned();
    }
    s.space.units.get_mut(&s.units["Neighbor"]).unwrap().name = "Forest".into();
    s.space.event_log.clear();
    s.rebuild_indices_from_space();
    assert!(!s.cells.contains_key("applied"));
    let rep = run(&mut s, RECORDER).unwrap();
    let d = &rep.discoveries[0];
    assert_eq!(d.provider, "Forest");
    assert_eq!(d.inputs["applied"], "cedar");
    assert_eq!(d.inputs["last_pulse"], "ash");
    assert!(d.trials > 1);
    assert!(!s.cells.contains_key("applied"));
    assert!(!s.cells.contains_key("last_pulse"));
    // Only the installed observer survives, including its private state.
    let json = s.space.save_snapshot_json().unwrap();
    let mut t = SpaceSession::new("fresh");
    t.space = lo_kernel::Space::load_snapshot_json(&json).unwrap();
    t.rebuild_indices_from_space();
    run(
        &mut t,
        r#"
        assert_cell_eq(samples,11)
        assert_cell_eq(debits,1)
        assert_cell_eq(completed,0)
        advance_ms 10000
        assert_cell_eq(samples,15)
        assert_cell_eq(debits,1)
        assert_cell_eq(result,21158)
        mount "../composable_actions/partial.lo" using [states,positive,negative]
        invoke_act extract by analyst arg = 0
        assert_cell_eq(program,links(57,157,64,57))
    "#,
    )
    .unwrap();
}

#[test]
fn insufficient_or_overbroad_requests_do_not_activate_a_reader() {
    let mut s = cut();
    let before = s.space.save_snapshot_json().unwrap();
    for (req, error) in [
        (RECORDER.replace(" in [-1,1]", ""), "ambiguous"),
        (RECORDER.replace("[-1,1]", "[-999]"), "no matching"),
        (
            RECORDER.replace("!= links()", "!= previous"),
            "unknown cell",
        ),
    ] {
        assert!(run(&mut s, &req).unwrap_err().contains(error));
        assert_eq!(before, s.space.save_snapshot_json().unwrap());
        assert!(!s.units.contains_key("Record"));
    }
    let secret = s.cells["last_pulse"];
    s.space
        .fibers
        .get_mut(&s.fiber)
        .unwrap()
        .charter
        .facet
        .sealed_cells
        .insert(secret);
    assert!(run(&mut s, RECORDER).unwrap_err().contains("no matching"));
    assert!(!s.units.contains_key("Record"));
}

#[test]
fn the_same_question_is_ambiguous_until_an_actual_replacement() {
    let file =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../packages/late_observers/recover.lo");
    let (mut s, rep) = execute_session_with_space(&file).unwrap();
    assert_eq!(rep.discoveries[0].provider, "Reader");
    run(&mut s, "rollback two_possible").unwrap();
    let before = s.space.save_snapshot_json().unwrap();
    let error = run(&mut s, LOST).unwrap_err();
    assert!(error.contains("ambiguous") && error.contains("Reader") && error.contains("Follower"));
    assert_eq!(s.space.save_snapshot_json().unwrap(), before);
    assert!(!s.cells.contains_key("missing"));
    run(&mut s, "invoke_act supply by third arg = 845").unwrap();
    let rep = run(&mut s, LOST).unwrap();
    assert_eq!(rep.discoveries[0].inputs["current"], "current");
    run(&mut s, "assert_cell_eq(missing,links(-1,71,-2,81))").unwrap();
}
