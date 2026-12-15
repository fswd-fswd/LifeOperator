use lo_core::{Charter, Value};
use lo_kernel::Space;
use lo_lang::SpaceSession;
use std::path::Path;

const PARTNER: &str = include_str!("../../../packages/runtime_relays/01_partner.lo");
const BUILDER: &str = include_str!("../../../packages/runtime_relays/02_builder.lo");
const CONTROLLER: &str = include_str!("../../../packages/runtime_relays/03_controller.lo");
const CLIENT: &str = include_str!("../../../packages/runtime_relays/04_client.lo");

fn mount(s: &mut SpaceSession, source: &str) {
    s.mount_unit_str(source, None).unwrap();
}

fn act(s: &mut SpaceSession, name: &str, arg: i64) -> Result<(), String> {
    s.space
        .invoke_act_port(
            s.root_caller,
            s.fiber,
            s.act_ports[name],
            Value::ExactInt(arg),
        )
        .map(|_| ())
        .map_err(|err| format!("{err:?}"))
}

fn read(s: &SpaceSession, name: &str) -> Value {
    s.space
        .read_cell(s.root_caller, s.fiber, s.cells[name])
        .unwrap()
}

fn send(s: &mut SpaceSession, cell: &str, delay: f64) {
    s.space
        .schedule_delayed_signal(
            s.fiber,
            s.units["Client"],
            s.cells[cell],
            Value::ExactInt(1),
            delay,
            None,
            None,
        )
        .unwrap();
}

fn setup(coupled: i64, builder: &str) -> SpaceSession {
    let mut s = SpaceSession::new("staged");
    mount(&mut s, PARTNER);
    mount(&mut s, builder);
    act(&mut s, "present", coupled).unwrap();
    act(&mut s, "calibrate", 0).unwrap();
    assert_eq!(read(&s, "remembers"), Value::ExactInt(coupled));
    s.mount_unit_using(CONTROLLER, None, &["reader".into(), "drive_port".into()])
        .unwrap();
    act(&mut s, "compose", 0).unwrap();
    s.mount_unit_using(CLIENT, None, &["command".into()])
        .unwrap();
    act(&mut s, "orient", -1).unwrap();
    s
}

#[test]
fn package_runs_and_late_client_needs_only_command() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../packages/runtime_relays");
    lo_lang::execute_session_file(&dir).unwrap();
    for coupled in [0, 1] {
        let mut s = setup(coupled, BUILDER);
        let start = s.space.fibers[&s.fiber].relays.formed();
        for i in 0..32 {
            let goal = if i % 2 == 0 { 1 } else { -1 };
            act(&mut s, "pair", goal).unwrap();
            assert_eq!(read(&s, "first"), Value::ExactInt(goal));
            assert_eq!(read(&s, "second"), Value::ExactInt(-goal));
            assert_eq!(read(&s, "arrival"), Value::ExactInt(21));
            let f = &s.space.fibers[&s.fiber];
            assert_eq!(f.relays.live(), 4);
            assert_eq!(f.relays.stale, 0);
            assert!(f.pending_messages.is_empty());
        }
        assert_eq!(
            s.space.fibers[&s.fiber].relays.formed() - start,
            32 * (4 + 2 * coupled as u64)
        );
    }
}

#[test]
fn snapshot_with_two_echoes_in_flight_preserves_bindings_and_order() {
    let mut s = setup(1, BUILDER);
    let t = s.space.fibers[&s.fiber].clock_ms;
    send(&mut s, "batch", 1.0);
    send(&mut s, "drift", 5.5);
    s.space.advance_until(s.fiber, t + 5.0).unwrap();
    let f = &s.space.fibers[&s.fiber];
    assert_eq!(f.relays.live(), 10);
    assert_eq!(
        f.pending_messages
            .iter()
            .filter(|m| m.relay.is_some())
            .count(),
        2
    );
    assert_eq!(read(&s, "arrival"), Value::ExactInt(0));
    let checkpoint = s.space.save_snapshot_json().unwrap();
    s.space.advance_until(s.fiber, t + 30.0).unwrap();
    assert_eq!(read(&s, "first"), Value::ExactInt(1));
    assert_eq!(read(&s, "second"), Value::ExactInt(-1));
    assert_eq!(read(&s, "arrival"), Value::ExactInt(21));
    let finished = s.space.save_snapshot_json().unwrap();
    s.space = Space::load_snapshot_json(&checkpoint).unwrap();
    s.space.advance_until(s.fiber, t + 30.0).unwrap();
    assert_eq!(s.space.save_snapshot_json().unwrap(), finished);
}

#[test]
fn substituting_the_current_phase_corrupts_a_completed_pair() {
    let mut s = setup(1, &BUILDER.replace("arg * at_send", "arg * phase"));
    act(&mut s, "pair", 1).unwrap();
    assert_eq!(read(&s, "arrival"), Value::ExactInt(21));
    assert_eq!(read(&s, "first"), Value::ExactInt(1));
    assert_eq!(read(&s, "second"), Value::ExactInt(1));
}

#[test]
fn queued_posts_pin_the_instance_and_cannot_revive_after_retirement() {
    let mut s = SpaceSession::new("lifetime");
    mount(
        &mut s,
        r#"unit Bus {
        cell port : Relay = 0
        cell output : Int = 0
        act test (args = [1]) {
            form port once (tag = arg) { set output = output * 10 + tag }
            post port(0) after 3ms
            post port(0) after 3ms
            form port () { set output = 99 }
            post port(0) after 1ms
            retire port
            form port once () { set output = output * 10 + 2 }
            post port(0) after 2ms
        }
        act replay (args = [0]) { post port(0) after 1ms }
    }"#,
    );
    act(&mut s, "test", 1).unwrap();
    assert_eq!(read(&s, "output"), Value::ExactInt(21));
    let book = &s.space.fibers[&s.fiber].relays;
    assert_eq!(
        (book.formed(), book.live(), book.delivered, book.stale),
        (3, 0, 2, 2)
    );
    assert!(act(&mut s, "replay", 0).unwrap_err().contains("NotFound"));
}

#[test]
fn authority_and_quota_are_checked_at_runtime() {
    let mut s = SpaceSession::new("boundaries");
    mount(
        &mut s,
        "unit A { cell slot : Relay = 0 act init (args = [0]) { form slot () {} } }",
    );
    mount(
        &mut s,
        "unit B {
        act destroy (args = [0]) { retire slot }
        act overwrite (args = [0]) { form slot () {} }
        act call (args = [0]) { post slot(0) after 1ms }
    }",
    );
    assert!(act(&mut s, "call", 0)
        .unwrap_err()
        .contains("expected a live relay"));
    act(&mut s, "init", 0).unwrap();
    let addr = read(&s, "slot");
    assert!(act(&mut s, "destroy", 0)
        .unwrap_err()
        .contains("defining unit"));
    assert!(act(&mut s, "overwrite", 0)
        .unwrap_err()
        .contains("defining unit"));
    s.space
        .fibers
        .get_mut(&s.fiber)
        .unwrap()
        .charter
        .quota
        .max_junction_state_allocs = 1;
    assert!(act(&mut s, "init", 0).unwrap_err().contains("live relays"));
    assert_eq!(read(&s, "slot"), addr);
    act(&mut s, "call", 0).unwrap();
    s.fiber = s
        .space
        .open_fiber(s.root_caller, Charter::root(s.root_caller));
    s.space
        .inject(s.root_caller, s.fiber, s.cells["slot"], addr, 0.0)
        .unwrap();
    assert!(act(&mut s, "call", 0).unwrap_err().contains("cross-fiber"));
}

#[test]
fn compilation_rejects_invalid_delays_and_implicit_outer_frames() {
    for body in [
        "post port(1) after 0ms",
        "post port(1) after -1ms",
        "form port (arg = 1) {}",
        "form port (reply = 1) {}",
        "form port (port = 1) {}",
        "form port (x = 1, x = 2) {}",
        "form port (x = 1) { form port () { post port(x) after 1ms } }",
    ] {
        let src = format!("unit A {{ cell port : Relay = 0 act go (args = [0]) {{ {body} }} }}");
        assert!(
            SpaceSession::new("reject")
                .mount_unit_str(&src, None)
                .is_err(),
            "{body}"
        );
    }
}

#[test]
fn a_new_private_response_law_grows_new_routes_without_recompiling_the_user() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../packages/runtime_relays");
    let (_, report) = lo_lang::execute_session_with_space(&dir.join("encounters.lo")).unwrap();
    assert_eq!(report.assertions_passed, 15);
    let catalog = include_str!("../../../packages/runtime_relays/05_catalog.lo");
    let neighbor = include_str!("../../../packages/runtime_relays/06_neighbors.lo")
        .replace("tag * tag + tag * arg + 1", "10000 - 7 * tag + arg");
    let user = include_str!("../../../packages/runtime_relays/07_user.lo");
    for count in [1, 5, 12] {
        let mut s = setup(1, BUILDER);
        s.mount_unit_using(catalog, None, &["command".into()])
            .unwrap();
        act(&mut s, "open_catalog", 0).unwrap();
        s.mount_unit_using(&neighbor, None, &["contact".into()])
            .unwrap();
        s.mount_unit_using(user, None, &["menu".into()]).unwrap();
        act(&mut s, "attach", 0).unwrap();
        let handle = read(&s, "menu");
        let n0 = s.space.fibers[&s.fiber].relays.live();
        for i in 1..=count {
            act(&mut s, "request", 10000 - 7 * i + 1).unwrap();
            assert_eq!(read(&s, "received"), Value::ExactInt(0));
            assert_eq!(read(&s, "visits"), Value::ExactInt(2 * (i - 1)));
            act(&mut s, "encounter", i).unwrap();
            assert_eq!(read(&s, "learned"), Value::ExactInt(2 * i));
            assert_eq!(s.space.fibers[&s.fiber].relays.live(), n0 + 3 * i as usize);
        }
        assert_eq!(read(&s, "menu"), handle);
        let json = s.space.save_snapshot_json().unwrap();
        s.space = Space::load_snapshot_json(&json).unwrap();
        for i in 1..=count {
            for sign in [-1, 1] {
                act(&mut s, "orient", sign).unwrap();
                let wanted = 10000 - 7 * i + sign;
                act(&mut s, "request", wanted).unwrap();
                assert_eq!(read(&s, "received"), Value::ExactInt(wanted));
                assert_eq!(read(&s, "applied"), Value::ExactInt(wanted));
            }
        }
        assert_eq!(read(&s, "visits"), Value::ExactInt(4 * count));
        let f = &s.space.fibers[&s.fiber];
        assert_eq!(f.relays.live(), n0 + 3 * count as usize);
        assert!(f.pending_messages.is_empty());
    }
}

#[test]
fn limited_imports_do_not_leak_and_restore_the_session_namespace() {
    let mut s = setup(1, BUILDER);
    let before = s.space.save_snapshot_json().unwrap();
    let bad = "unit Bad { cell damage : Int = 0 act steal { post probe_port(1) after 1ms } }";
    assert!(s
        .mount_unit_using(bad, None, &["command".into()])
        .unwrap_err()
        .contains("probe_port"));
    assert!(s
        .mount_unit_using("unit Bad2 {}", None, &["polarity".into()])
        .is_err());
    assert!(s.cells.contains_key("probe_port"));
    assert!(!s.cells.contains_key("damage"));
    assert!(!s.units.contains_key("Bad"));
    assert_eq!(before, s.space.save_snapshot_json().unwrap());
    act(&mut s, "pair", 1).unwrap();
    assert_eq!(read(&s, "first"), Value::ExactInt(1));
}

#[test]
fn replacing_the_reader_and_controller_at_rest_does_not_accumulate_old_instances() {
    let mut s = setup(1, BUILDER);
    for _ in 0..4 {
        let old = read(&s, "reader");
        act(&mut s, "calibrate", 0).unwrap();
        assert_ne!(old, read(&s, "reader"));
        act(&mut s, "compose", 0).unwrap();
        act(&mut s, "pair", -1).unwrap();
        assert_eq!(read(&s, "first"), Value::ExactInt(-1));
        assert_eq!(s.space.fibers[&s.fiber].relays.live(), 4);
    }
}

#[test]
fn pending_limit_and_inactive_units_are_respected() {
    let mut s = SpaceSession::new("limits");
    mount(
        &mut s,
        "unit Source {
        cell route : Relay = 0
        cell result : Int = 0
        act install { form route () { set result = arg } }
        act burst { post route(1) after 2ms post route(2) after 3ms }
    }",
    );
    act(&mut s, "install", 0).unwrap();
    s.space
        .fibers
        .get_mut(&s.fiber)
        .unwrap()
        .charter
        .quota
        .max_cells = 1;
    assert!(act(&mut s, "burst", 1)
        .unwrap_err()
        .contains("pending messages"));
    s.space.set_unit_active(s.units["Source"], false).unwrap();
    s.space.drain_pending_messages(s.fiber).unwrap();
    assert_eq!(s.space.fibers[&s.fiber].relays.stale, 1);
    assert_eq!(read(&s, "result"), Value::ExactInt(0));
}

#[test]
fn freezing_a_live_relay_requires_a_full_snapshot() {
    let s = setup(1, BUILDER);
    let err = s
        .space
        .export_unit_as_lo(s.units["Controller"], Some(s.fiber))
        .unwrap_err();
    assert!(format!("{err:?}").contains("save_snapshot"));
}

#[test]
fn relay_must_not_be_delivered_before_its_deadline() {
    let mut s = SpaceSession::new("edge");
    mount(
        &mut s,
        "unit Client {
        cell batch : Int = 0
        cell answer : Int = 0
        cell port : Relay = 0
        on_signal batch {
            form port once () { set answer = arg }
            post port(7) after 1ms
        }
    }",
    );
    send(&mut s, "batch", 1.0);
    s.space.advance_until(s.fiber, 2.0 - 1e-10).unwrap();
    assert_eq!(read(&s, "answer"), Value::ExactInt(0));
    s.space.advance_until(s.fiber, 2.0).unwrap();
    assert_eq!(read(&s, "answer"), Value::ExactInt(7));
}
