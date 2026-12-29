use std::collections::BTreeSet;
use std::path::Path;

use lo_core::{LoError, Relation, Value};
use lo_kernel::Space;
use lo_lang::SpaceSession;

const REBASE: &str = include_str!("../../../packages/composable_actions/rebase.lo");

fn read(s: &SpaceSession, name: &str) -> Value {
    s.space
        .read_cell(s.root_caller, s.fiber, s.cells[name])
        .unwrap()
}

fn act(s: &mut SpaceSession, name: &str, x: i64) -> Result<(), LoError> {
    s.space
        .invoke_act_port(
            s.root_caller,
            s.fiber,
            s.act_ports[name],
            Value::ExactInt(x),
        )
        .map(|_| ())
}

#[test]
fn two_sessions_and_a_standalone_remount() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../packages/composable_actions");
    lo_lang::execute_session_file(&dir.join("navigator.lo")).unwrap();
    let frozen = lo_lang::freeze_lo_unit(&dir, "Client").unwrap();
    assert!(frozen.contains("cell program : Relation = links("));
    let mut s = SpaceSession::new("fresh");
    s.mount_unit_using(&frozen, None, &[]).unwrap();
    assert_eq!(s.units.len(), 1);
    for input in 0..8 {
        act(&mut s, "apply", input).unwrap();
        assert_eq!(read(&s, "count"), Value::ExactInt(1));
        assert_eq!(read(&s, "output"), Value::ExactInt(7 - input));
    }
    act(&mut s, "apply", -1).unwrap();
    assert_eq!(read(&s, "count"), Value::ExactInt(0));
}

#[test]
fn relations_survive_in_flight_as_values_not_cell_aliases() {
    let mut s = SpaceSession::new("handoff");
    s.mount_unit_str(
        r#"unit Bus {
        cell kick : Int = 0
        cell r : Relation = links(-2, 9007199254740993)
        cell out : Int = 0
        cell port : Relay = 0
        on_signal kick {
            form port once (old = r) {
                set out = lookup(then(old, arg), -2)
            }
            post port(inverse(r)) after 3ms
            set r = links()
        }
    }"#,
        None,
    )
    .unwrap();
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
    s.space.advance_until(s.fiber, 2.0).unwrap();
    assert_eq!(read(&s, "r"), Value::Relation(Relation::default()));
    let snapshot = s.space.save_snapshot_json().unwrap();
    s.space.advance_until(s.fiber, 5.0).unwrap();
    assert_eq!(read(&s, "out"), Value::ExactInt(-2));
    let end = s.space.save_snapshot_json().unwrap();
    s.space = Space::load_snapshot_json(&snapshot).unwrap();
    s.space.advance_until(s.fiber, 5.0).unwrap();
    assert_eq!(end, s.space.save_snapshot_json().unwrap());
}

#[test]
fn exact_keys_and_refusal_to_pick_one_answer() {
    let mut s = SpaceSession::new("exact");
    s.mount_unit_str(
        r#"unit Table {
        cell r : Relation = links(4, 0, 4, 0, 5, 1, 5, 2, 9007199254740992, 123,
                                    9007199254740993, -9223372036854775808)
        cell out : Int = 42
        act get { set out = lookup(r, arg) }
        act bad { set out = choices(r, 1.5) }
    }"#,
        None,
    )
    .unwrap();
    assert!(matches!(act(&mut s, "get", 6), Err(LoError::NotFound(_))));
    assert!(matches!(act(&mut s, "get", 5), Err(LoError::TypeError(_))));
    assert!(matches!(act(&mut s, "bad", 0), Err(LoError::TypeError(_))));
    assert_eq!(read(&s, "out"), Value::ExactInt(42));
    act(&mut s, "get", 4).unwrap();
    assert_eq!(read(&s, "out"), Value::ExactInt(0));
    act(&mut s, "get", 9007199254740993).unwrap();
    assert_eq!(read(&s, "out"), Value::ExactInt(i64::MIN));
}

#[test]
fn bounded_results_even_if_inputs_are_small() {
    let a = Relation::try_from((0..33).map(|x| (x, 0)).collect::<BTreeSet<_>>()).unwrap();
    assert!(matches!(
        a.then(&a.inverse()),
        Err(LoError::QuotaExceeded { .. })
    ));
    let full = Relation::try_from(
        (0..Relation::LIMIT as i64)
            .map(|x| (x, x))
            .collect::<BTreeSet<_>>(),
    )
    .unwrap();
    assert_eq!(full.union(&full).unwrap(), full);
    assert!(matches!(
        full.union(&Relation::pair(-1, 0)),
        Err(LoError::QuotaExceeded { .. })
    ));
}

// Independent oracle: enumerate whole transformations, never the guest's pairs.
// A collision at the origin can disappear or become observable at another start.
#[test]
fn every_reachable_three_state_machine_with_two_total_inputs() {
    let labels = [19, -7, 0];
    let mut checked = 0;
    let mut refused = 0;
    for code in 0..729_usize {
        let mut n = code;
        let mut generators = [[0_usize; 3]; 2];
        for entry in generators.iter_mut().flatten() {
            *entry = n % 3;
            n /= 3;
        }
        let mut words = vec![[0, 1, 2]];
        let mut i = 0;
        while i < words.len() {
            for g in generators {
                let next = words[i].map(|state| g[state]);
                if !words.contains(&next) {
                    words.push(next);
                }
            }
            i += 1;
        }
        if !(0..3).all(|t| words.iter().any(|w| w[0] == t)) {
            continue;
        }
        let table = |g: [usize; 3]| {
            Relation::try_from(
                labels
                    .into_iter()
                    .zip(g.map(|x| labels[x]))
                    .collect::<BTreeSet<_>>(),
            )
            .unwrap()
        };
        let mut s = SpaceSession::new("all");
        s.mount_unit_str(
            &format!(
                "unit Observations {{
            cell states : Relation = {}
            cell origin : Int = 19
            cell positive : Relation = {}
            cell negative : Relation = {}
        }}",
                table([0, 1, 2]),
                table(generators[0]),
                table(generators[1])
            ),
            None,
        )
        .unwrap();
        s.mount_unit_str(REBASE, None).unwrap();
        s.mount_unit_using(
            include_str!("../../../packages/active_relations/paired.lo"),
            None,
            &["positive".into(), "negative".into(), "origin".into()],
        )
        .unwrap();
        act(&mut s, "prepare", 0).unwrap();
        for start in 0..3 {
            let expected = Relation::try_from(
                words
                    .iter()
                    .map(|w| (labels[w[0]], labels[w[start]]))
                    .collect::<BTreeSet<_>>(),
            )
            .unwrap();
            let conflict = expected.len() != 3;
            act(&mut s, "align", labels[start]).unwrap();
            assert_eq!(
                read(&s, "actual"),
                Value::Relation(expected.clone()),
                "field {code} at {start}"
            );
            act(&mut s, "build", labels[start]).unwrap();
            assert_eq!(
                read(&s, "evidence"),
                Value::Relation(expected.clone()),
                "{code} at {start}"
            );
            assert_eq!(read(&s, "ready"), Value::ExactInt(i64::from(!conflict)));
            assert_eq!(read(&s, "conflict"), Value::ExactInt(i64::from(conflict)));
            assert_eq!(
                read(&s, "action"),
                Value::Relation(if conflict {
                    Relation::default()
                } else {
                    expected
                })
            );
            checked += 1;
            refused += usize::from(conflict);
        }
    }
    assert_eq!((checked, refused), (1296, 724));
    eprintln!("checked {checked} starts, {refused} refused for incompatible histories");
}
