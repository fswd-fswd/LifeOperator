use lo_core::Value;
use lo_lang::{execute_session_with_space, SpaceSession};
use std::path::Path;

fn run(s: &mut SpaceSession, code: &str) -> Result<(), String> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../packages");
    let src = format!("session {} {{ {code} }}", s.space.name);
    s.execute_session_str(&src, Some(&root)).map(|_| ())
}

fn read(s: &SpaceSession, name: &str) -> Value {
    s.space
        .read_cell(s.root_caller, s.fiber, s.cells[name])
        .unwrap()
}

fn package(name: &str) -> SpaceSession {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../packages")
        .join(name);
    execute_session_with_space(&dir).unwrap().0
}

#[test]
fn adopt_the_original_guest_without_resending_any_request() {
    let mut s = package("late_observers");
    let early = package("composable_actions/navigator.lo");
    for key in [
        "origin",
        "states",
        "positive",
        "negative",
        "samples",
        "program",
        "alternatives",
        "visits",
        "result",
        "debits",
    ] {
        assert_eq!(read(&s, key), read(&early, key), "{key}");
    }
    run(&mut s, "rollback before_adoption").unwrap();
    // The ordinary listener misses the prefix, including a self-transition
    // needed by the second program. The original job still finishes.
    run(
        &mut s,
        r#"
        mount "composable_actions/record.lo" using [applied,last_pulse]
        invoke_act begin by historian arg = 0
        advance_ms 10000
        assert_cell_eq(samples, 4)
        assert_cell_eq(debits, 1)
        assert_cell_eq(result, 21158)
        mount "composable_actions/partial.lo" using [states,positive,negative]
        invoke_act extract by analyst arg = 0
        assert_cell_eq(program, links(57,157))
        assert_cell_eq(alternatives, links())
    "#,
    )
    .unwrap();
}

#[test]
fn cold_start_uses_public_inputs_only_and_does_not_turn_the_clock() {
    let mut s = package("learned_probes/workbench.lo");
    run(
        &mut s,
        "invoke_act submit by author arg = 157 advance_ms 140 advance_ms 250",
    )
    .unwrap();
    let json = s.space.save_snapshot_json().unwrap();
    let mut t = SpaceSession::new("late");
    t.space = lo_kernel::Space::load_snapshot_json(&json).unwrap();
    t.rebuild_indices_from_space();
    t.space.event_log.clear();
    let grants = t.space.caller_charters.clone();
    let old = t.space.fibers[&t.fiber].clone();
    run(
        &mut t,
        r#"adopt "composable_actions/record.lo" using [applied,last_pulse] init begin"#,
    )
    .unwrap();
    assert_eq!(read(&t, "samples"), Value::ExactInt(11));
    let f = &t.space.fibers[&t.fiber];
    assert_eq!(f.clock_ms, old.clock_ms);
    assert_eq!(f.pending_messages, old.pending_messages);
    assert_eq!(format!("{:?}", f.relays), format!("{:?}", old.relays));
    for (id, tr) in old.traces {
        assert_eq!(f.traces[&id], tr);
    }
    for (id, grant) in &grants {
        assert_eq!(&t.space.caller_charters[id], grant);
    }
    assert!(!grants.contains_key(&t.callers["historian"]));
    run(&mut t,"advance_ms 10000 assert_cell_eq(result,21158) assert_cell_eq(samples,15) assert_cell_eq(debits,1)").unwrap();
}

#[test]
fn relation_valued_notifications_then_a_live_withdrawal() {
    let mut s = package("active_relations");
    run(
        &mut s,
        r#"
        invoke_act withdraw by third arg = 0
        invoke_act drop_backup by fourth arg = 0
        adopt "late_observers/changes.lo" using [current] init seed
        assert_cell_eq(revisions, 2)
        assert_cell_eq(lost, links(-1,71,-2,81))
        assert_cell_eq(gained, links(-1,71,-2,81))
        invoke_act backup by fourth arg = 30
        assert_cell_eq(revisions, 3)
        invoke_act edit by first arg = 75
        assert_cell_eq(revisions, 4)
        assert_cell_eq(gained, links(-1,71,-2,81,-1,75))
        invoke_act drop_backup by fourth arg = 0
        assert_cell_eq(revisions, 5)
        assert_cell_eq(lost, links(-1,71,-2,81,-1,75))
        assert_cell_eq(saved, links(-1,71,-2,81))
    "#,
    )
    .unwrap();
}

#[test]
fn a_full_ring_or_a_private_input_cannot_be_mistaken_for_complete_evidence() {
    let mut s = package("learned_probes/workbench.lo");
    run(
        &mut s,
        "invoke_act submit by author arg = 157 advance_ms 10000",
    )
    .unwrap();
    let old = s.space.save_snapshot_json().unwrap();
    for code in [
        r#"adopt "composable_actions/record.lo" using [applied,last_pulse] init begin"#,
        r#"adopt "composable_actions/record.lo" using [state,last_pulse] init begin"#,
        r#"adopt "composable_actions/record.lo" using [menu,last_pulse] init begin"#,
    ] {
        assert!(run(&mut s, code).is_err());
        assert_eq!(s.space.save_snapshot_json().unwrap(), old);
        assert!(!s.units.contains_key("Record"));
    }
}
