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

const LEARN: &str = r#"mount "polarity.lo" find [sense:Relay] try measure(21) advance_ms 10000 measure Gauge where response == 1 and count == 1"#;
const MOVE: &str = r#"mount "courier.lo" using [Gauge_1] find [route:Relay] try move(57) advance_ms 10000 where reached == 1 and span > 0"#;

#[test]
fn a_rejected_candidate_teaches_a_measurement_that_survives_relearning() {
    let (mut s, _) =
        execute_session_with_space(&dir().join("../learned_probes/workbench.lo")).unwrap();
    let r = run(&mut s, LEARN).unwrap();
    let d = &r.discoveries[0];
    assert_eq!(d.inputs["sense"], "reader");
    assert_eq!(d.counters.len(), 1);
    assert_eq!(d.counters["Gauge_1"], "at");
    assert_eq!(r.units_mounted, ["Meter", "Gauge"]);
    // No trial moves were applied. The original device now changes at 43.
    run(
        &mut s,
        r#"
        assert_cell_eq(Gauge_1, 0)
        assert_cell_eq(visits, 5)
        invoke_act submit by author arg = 157
        advance_ms 10000
        assert_cell_eq(contradictions, 1)
        assert_cell_eq(result, 21158)
        assert_cell_eq(Gauge_1, 10)
    "#,
    )
    .unwrap();

    // Reopen without the search report, names of either receiver, or past samples.
    for (old, new) in [("at", "pine"), ("menu", "ash"), ("reader", "oak")] {
        s.space.cells.get_mut(&s.cells[old]).unwrap().name = new.into();
    }
    keep_only_present(&mut s);
    let mut t = SpaceSession::new("next");
    t.space = lo_kernel::Space::load_snapshot_json(&s.space.save_snapshot_json().unwrap()).unwrap();
    t.rebuild_indices_from_space();
    let image = t.space.checkpoint();
    // Freeze only the measuring wires. The same initial value and the same
    // navigation service remain available, but replies alone are ambiguous.
    t.space
        .units
        .get_mut(&t.units["Gauge"])
        .unwrap()
        .signal_triggers
        .clear();
    run(&mut t, "assert_cell_eq(Gauge_1, 10)").unwrap();
    assert!(run(&mut t, MOVE).unwrap_err().contains("no matching"));
    assert!(run(&mut t, &MOVE.replace(" and span > 0", ""))
        .unwrap_err()
        .contains("ambiguous"));
    t.space.restore_checkpoint(image);
    let d = run(&mut t, MOVE).unwrap().discoveries.remove(0);
    assert_eq!(d.inputs["route"], "ash");
    run(
        &mut t,
        r#"
        assert_cell_eq(Gauge_1, 10)
        invoke_act move by worker arg = 64
        advance_ms 10000
        assert_cell_eq(applied, 64)
        assert_cell_eq(span, 4)
        assert_cell_eq(Gauge_1, 14)
        assert_cell_eq(debits, 1)
    "#,
    )
    .unwrap();
}

#[test]
fn two_independent_signals_survive_replacement_of_every_receiver() {
    let mut s = SpaceSession::new("exchange");
    s.space
        .register_device(Box::new(lo_kernel::ExactRegisterDevice::new("aux")));
    s.mount_unit_str(
        r#"
        unit Exchange {
          private cell hidden : Int = 0
          sealed cell secret : Int = 0
          cell x : Int = 0
          cell y : Int = 0
          cell duplicate : Int = 0
          cell a : Relay = 0
          cell b : Relay = 0
          cell c : Relay = 0
          act open {
            form a () { set x = 1 set duplicate = 1 post reply(1) after 1ms }
            form b () { set y = 1 set hidden = 1 set secret = 1 post reply(2) after 1ms }
            form c () { set x = 1 set y = 1 set duplicate = 1 post reply(2) after 1ms }
          }
          act replace {
            retire a retire b retire c
            form a () { post reply(arg) after 1ms }
            form b () { set x = 1 set x = 0 post reply(arg) after 1ms }
            form c () { set y = 1 set y = 0 post reply(arg) after 1ms }
          }
          act quiet_losers {
            retire b retire c
            form b () { post reply(2) after 1ms }
            form c () { post reply(2) after 1ms }
          }
          act blur {
            retire a
            form a () { set x = 1 set x = 0 set duplicate = 1 post reply(arg) after 1ms }
          }
        }
    "#,
        None,
    )
    .unwrap();
    run(&mut s, "invoke_act open by root arg = 0").unwrap();
    let mut other = SpaceSession::new("other");
    other.space = s.space.clone_via_snapshot();
    other.rebuild_indices_from_space();
    run(&mut other, "invoke_act quiet_losers by root arg = 0").unwrap();
    let alternate = run(&mut other, LEARN).unwrap().discoveries.remove(0);
    let d = run(&mut s, LEARN).unwrap().discoveries.remove(0);
    assert_eq!(d.inputs["sense"], "a");
    // Same question, same replies, same winner. Only the effects of the
    // rejected receivers changed. The learned wiring must change too.
    assert_eq!(alternate.inputs, d.inputs);
    assert_eq!(alternate.counters, [("Gauge_1".into(), "x".into())].into());
    assert_eq!(
        d.counters,
        [
            ("Gauge_1".into(), "x".into()),
            ("Gauge_2".into(), "y".into())
        ]
        .into()
    );
    assert!(s.space.devices.contains_key("aux"));
    run(&mut s, "invoke_act replace by root arg = 0").unwrap();
    // A former duplicate now carries an independent distinction. The old
    // instrument cannot see this. The later search must refuse a tie.
    let image = s.space.checkpoint();
    run(&mut s, "invoke_act blur by root arg = 0").unwrap();
    assert!(run(&mut s, MOVE).unwrap_err().contains("ambiguous"));
    assert!(!s.units.contains_key("Courier"));
    s.space.restore_checkpoint(image);
    let d = run(&mut s, MOVE).unwrap().discoveries.remove(0);
    assert_eq!(d.inputs["route"], "b");
    run(
        &mut s,
        r#"
        invoke_act move by root arg = 88
        assert_cell_eq(x, 0)
        assert_cell_eq(y, 0)
        assert_cell_eq(Gauge_1, 2)
        assert_cell_eq(Gauge_2, 0)
        assert_cell_eq(span, 2)
    "#,
    )
    .unwrap();
}

#[test]
fn a_unique_answer_without_any_public_contrast_installs_nothing() {
    let mut s = calibrated();
    let prior = s.space.save_snapshot_json().unwrap();
    let query = MEASURE.replace(" where", " measure Gauge where");
    assert!(run(&mut s, &query).unwrap_err().contains("no contrasting"));
    assert_eq!(s.space.save_snapshot_json().unwrap(), prior);
    assert!(!s.units.contains_key("Meter"));
    assert!(!s.units.contains_key("Gauge"));
    run(&mut s, MEASURE).unwrap();
}
