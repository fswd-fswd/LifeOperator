use lo_core::{LoError, Relation, Value};
use lo_kernel::Space;
use lo_lang::SpaceSession;
use std::path::Path;

fn read(s: &SpaceSession, name: &str) -> Value {
    s.space
        .read_cell(s.root_caller, s.fiber, s.cells[name])
        .unwrap()
}

fn call(s: &mut SpaceSession, name: &str, n: i64) -> Result<(), LoError> {
    s.space
        .invoke_act_port(
            s.root_caller,
            s.fiber,
            s.act_ports[name],
            Value::ExactInt(n),
        )
        .map(|_| ())
}

fn mount(s: &mut SpaceSession, code: &str) {
    s.mount_unit_str(code, None).unwrap();
}

fn triple(s: &SpaceSession, x: i64, p: i64, y: i64) -> String {
    s.space.fibers[&s.fiber]
        .fields
        .explain(s.cells["net"], x, p, y)
        .unwrap()
}

#[test]
fn generated_instructions_are_retractable_with_independent_authors() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../packages/active_relations");
    let (mut s, _) = lo_lang::execute_session_with_space(&dir).unwrap();
    let why = triple(&s, -1, 30, 71);
    assert!(
        why.contains("(10,20,30) <- (10,40,9) + (9,41,30) + (40,41,20)"),
        "{why}"
    );
    assert!(why.contains(" or "));
    let checkpoint = s.space.save_snapshot_json().unwrap();
    s.space = Space::load_snapshot_json(&checkpoint).unwrap();
    assert_eq!(why, triple(&s, -1, 30, 71));
    assert!(s
        .space
        .export_unit_as_lo(s.units["Reader"], Some(s.fiber))
        .is_err());
    call(&mut s, "withdraw", 0).unwrap();
    assert!(!triple(&s, -1, 30, 71).contains(" or "));
    assert_eq!(read(&s, "updates"), Value::ExactInt(1));
    call(&mut s, "drop_backup", 0).unwrap();
    assert_eq!(triple(&s, -1, 30, 71), "absent");
    assert_eq!(read(&s, "updates"), Value::ExactInt(2));
    assert_ne!(read(&s, "current"), read(&s, "saved"));
    assert_eq!(s.space.fibers[&s.fiber].relays.formed(), 0);
    lo_lang::execute_session_file(&dir.join("cycles.lo")).unwrap();
    let (n, _) = lo_lang::execute_session_with_space(&dir.join("navigator.lo")).unwrap();
    let Value::Relation(offers) = read(&n, "offers") else {
        panic!()
    };
    assert_eq!(offers.len(), 19);
    assert_eq!(read(&n, "paired"), read(&n, "evidence"));
}

#[test]
fn identical_public_results_can_hide_different_local_names() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../packages/active_relations");
    let session = include_str!("../../../packages/active_relations/navigator.lo");
    let adapter = include_str!("../../../packages/active_relations/adapter.lo");
    let (before, after) = session
        .split_once(r#"mount "adapter.lo" using [net, positive, negative]"#)
        .unwrap();
    let original = lo_lang::execute_session_file(&dir.join("navigator.lo")).unwrap();
    let swapped = adapter
        .replace(", 101,", ", TEMP,")
        .replace(", 102,", ", 101,")
        .replace(", TEMP,", ", 102,");
    assert_ne!(adapter, swapped);
    let mut observations = 0;
    for (source, expected_101) in [(adapter, 57), (swapped.as_str(), 43)] {
        let mut s = SpaceSession::new("live_session");
        s.execute_session_str(&format!("{before}}}"), Some(&dir))
            .unwrap();
        s.mount_unit_using(
            source,
            None,
            &["net".into(), "positive".into(), "negative".into()],
        )
        .unwrap();
        let report = s
            .execute_session_str(&format!("session running_job {{{after}"), Some(&dir))
            .unwrap();
        assert_eq!(report.assertions_passed, original.assertions_passed);
        assert_eq!(report.public_cell_snapshot, original.public_cell_snapshot);

        // This late client assumes the private numbering used in paired.lo.
        s.mount_unit_using(
            r#"unit ByNumber {
                cell answer_by_number : Int = 0
                act take { set answer_by_number = lookup(offers, arg) }
            }"#,
            None,
            &["offers".into()],
        )
        .unwrap();
        let checkpoint = s.space.save_snapshot_json().unwrap();
        call(&mut s, "inspect", 64).unwrap();
        call(&mut s, "take", 101).unwrap();
        assert_eq!(read(&s, "answer_by_number"), Value::ExactInt(expected_101));

        // Supply a known pair to the original Reader. Here the observed
        // tables are disjoint. The caller supplies the example, not the sign.
        for sign in ["positive", "negative"] {
            let Value::Relation(table) = read(&s, sign) else {
                panic!("missing observed relation")
            };
            for (x, y) in table.pairs() {
                s.space = Space::load_snapshot_json(&checkpoint).unwrap();
                call(&mut s, "inspect", x).unwrap();
                call(&mut s, "choose", y).unwrap();
                assert_eq!(read(&s, "choices_here"), Value::ExactInt(1));
                assert_eq!(read(&s, "current"), Value::Relation(table.clone()));
                assert_eq!(read(&s, "visits"), Value::ExactInt(15));
                observations += 1;
            }
        }
    }
    assert_eq!(observations, 20);
}

#[test]
fn five_async_premises_in_every_arrival_order() {
    let mut s = SpaceSession::new("arrivals");
    mount(
        &mut s,
        r#"unit Jobs {
        cell net : Field = 0
        cell arrive : Int = 0
        cell result : Relation = links()
        cell runs : Int = 0
        act start {open_field net watch result = net(30)}
        on_signal arrive {
            if arg == 1 {support net(1,10,link(-1,7))}
            if arg == 2 {support net(2,20,link(7,71))}
            if arg == 3 {support net(3,40,link(10,9))}
            if arg == 4 {support net(4,41,link(9,30))}
            if arg == 5 {support net(5,41,link(40,20))}
        }
        on_signal result {set runs = runs + 1}
    }"#,
    );
    call(&mut s, "start", 0).unwrap();
    let checkpoint = s.space.checkpoint();
    // Factoradic ranks give every permutation once. Signal ordering comes
    // solely from deadlines. The guest is identical on every schedule.
    for rank in 0..120 {
        s.space.restore_checkpoint(checkpoint.clone());
        let mut n = rank;
        let mut times = vec![1., 2., 3., 4., 5.];
        for id in 1..=5 {
            let width = times.len();
            let delay = times.remove(n % width);
            n /= width;
            s.space
                .schedule_delayed_signal(
                    s.fiber,
                    s.units["Jobs"],
                    s.cells["arrive"],
                    Value::ExactInt(id),
                    delay,
                    None,
                    None,
                )
                .unwrap();
        }
        let start = s.space.fibers[&s.fiber].clock_ms;
        s.space.advance_until(s.fiber, start + 4.5).unwrap();
        assert_eq!(triple(&s, -1, 30, 71), "absent");
        s.space.advance_until(s.fiber, start + 6.).unwrap();
        assert_eq!(read(&s, "runs"), Value::ExactInt(1), "rank {rank}");
        assert_eq!(read(&s, "result"), Value::Relation(Relation::pair(-1, 71)));
        assert_eq!(s.space.fibers[&s.fiber].relays.formed(), 0);
    }
}

#[test]
fn coalesced_reads_rebind_in_flight_and_survive_cold_restart() {
    let mut s = SpaceSession::new("wake");
    mount(
        &mut s,
        r#"unit Bus {
      cell net : Field = 0
      cell view : Relation = links()
      cell events : Int = 0
      cell kick : Int = 0
      act init { open_field net }
      on_signal kick {
        watch view = net(10)
        support net(1,10,link(4,5))
        support net(2,11,link(6,7))
        watch view = net(11)
        support net(2,11,link(6,8))
      }
      on_signal view { set events = events + 1 }
      act remove { support net(2,11,links()) }
      act pin { unwatch view }
    }"#,
    );
    call(&mut s, "init", 0).unwrap();
    s.space
        .schedule_delayed_signal(
            s.fiber,
            s.units["Bus"],
            s.cells["kick"],
            Value::ExactInt(1),
            1.0,
            None,
            None,
        )
        .unwrap();
    s.space.advance_until(s.fiber, 1.5).unwrap();
    assert_eq!(s.space.fibers[&s.fiber].pending_messages.len(), 1);
    assert_eq!(read(&s, "events"), Value::ExactInt(0));
    let snapshot = s.space.save_snapshot_json().unwrap();
    s.space.advance_until(s.fiber, 2.0).unwrap();
    assert_eq!(read(&s, "view"), Value::Relation(Relation::pair(6, 8)));
    assert_eq!(read(&s, "events"), Value::ExactInt(1));
    let after = s.space.save_snapshot_json().unwrap();
    s.space = Space::load_snapshot_json(&snapshot).unwrap();
    s.space.advance_until(s.fiber, 2.0).unwrap();
    assert_eq!(s.space.save_snapshot_json().unwrap(), after);
    call(&mut s, "pin", 0).unwrap();
    call(&mut s, "remove", 0).unwrap();
    assert_eq!(read(&s, "view"), Value::Relation(Relation::pair(6, 8)));
    assert_eq!(triple(&s, 6, 11, 8), "absent");
}

#[test]
fn a_field_travels_as_a_handle_but_slots_stay_with_the_writer() {
    let mut s = SpaceSession::new("handoff");
    mount(
        &mut s,
        r#"unit Holder {
        cell net : Field = 0
        cell box : Relay = 0
        cell out : Relation = links()
        act start {
            open_field net
            watch out = net(8)
            support net(-1,8,link(0,1))
        }
        act send { post box(net) after 2ms }
    }"#,
    );
    s.mount_unit_using(
        r#"unit Other {
        cell inbox : Relay = 0
        act arm {
            form inbox once () {
                support arg(-1,8,link(0,2))
            }
            set box = inbox
        }
    }"#,
        None,
        &["box".into()],
    )
    .unwrap();
    call(&mut s, "start", 0).unwrap();
    call(&mut s, "arm", 0).unwrap();
    call(&mut s, "send", 0).unwrap();
    let Value::Relation(outputs) = read(&s, "out") else {
        panic!()
    };
    assert_eq!(outputs.outputs(0).collect::<Vec<_>>(), vec![1, 2]);
}

#[test]
fn a_rejected_edit_cannot_partially_publish_a_rule() {
    let mut s = SpaceSession::new("limits");
    mount(
        &mut s,
        r#"unit Owner {
        cell net : Field = 0
        cell a : Relation = links()
        cell b : Relation = links()
        act start {
            open_field net
            watch a = net(99)
            watch b = net from(4)
            support net(1,10,link(4,5))
            support net(2,11,link(5,6))
        }
        act add { support net(3,11,link(10,99)) }
    }"#,
    );
    mount(
        &mut s,
        r#"unit Guest {
        act bad { watch a = net(1) }
        act wrong { support net(0,1,3) }
        act fake { support arg(0,1,link(7,8)) }
    }"#,
    );
    call(&mut s, "start", 0).unwrap();
    for name in ["bad", "wrong", "fake"] {
        assert!(matches!(call(&mut s, name, 0), Err(LoError::TypeError(_))));
    }
    s.space
        .fibers
        .get_mut(&s.fiber)
        .unwrap()
        .charter
        .quota
        .max_cells = 1;
    assert!(matches!(
        call(&mut s, "add", 0),
        Err(LoError::QuotaExceeded { .. })
    ));
    assert_eq!(triple(&s, 10, 11, 99), "absent");
    assert_eq!(triple(&s, 4, 99, 6), "absent");
    assert!(s.space.fibers[&s.fiber].pending_messages.is_empty());
    s.space
        .fibers
        .get_mut(&s.fiber)
        .unwrap()
        .charter
        .quota
        .max_cells = 4;
    call(&mut s, "add", 0).unwrap();
    assert_eq!(read(&s, "a"), Value::Relation(Relation::pair(4, 6)));
}
