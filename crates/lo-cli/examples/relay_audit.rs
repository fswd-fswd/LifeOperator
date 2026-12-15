//! Replay the same explicit timing grid with one expression changed in the guest.
//! Run with cargo run -p lo-cli --release --example relay_audit -- packages/runtime_relays
use lo_core::Value;
use lo_kernel::Space;
use lo_lang::SpaceSession;
use serde::Serialize;
use std::{fs, path::PathBuf};

const DRIFT_TIMES: [f64; 5] = [2.5, 3.5, 4.5, 6.5, 9.5];
const DELAYS: [u32; 3] = [2, 3, 8];

#[derive(Default, Serialize)]
struct Counts {
    pairs: usize,
    both_correct: usize,
    second_first: usize,
    first_failure: Option<Failure>,
}

#[derive(Serialize)]
struct Failure {
    delays: [u32; 2],
    train: i64,
    live: i64,
    drift_mask: u32,
    requested: [i64; 2],
    received: [i64; 2],
    arrival: i64,
}

fn call(s: &mut SpaceSession, name: &str, n: i64) {
    s.space
        .invoke_act_port(
            s.root_caller,
            s.fiber,
            s.act_ports[name],
            Value::ExactInt(n),
        )
        .unwrap();
}

fn read(s: &SpaceSession, cell: &str) -> i64 {
    s.space
        .read_cell(s.root_caller, s.fiber, s.cells[cell])
        .unwrap()
        .as_exact_int()
        .unwrap()
}

fn signal(s: &mut SpaceSession, name: &str, n: i64, dt: f64) {
    s.space
        .schedule_delayed_signal(
            s.fiber,
            s.units["Client"],
            s.cells[name],
            Value::ExactInt(n),
            dt,
            None,
            None,
        )
        .unwrap();
}

struct Package {
    partner: String,
    builder: String,
    controller: String,
    client: String,
}

impl Package {
    fn run(&self, coupled: i64, expression: &str) -> Counts {
        let mut counts = Counts::default();
        assert_eq!(self.builder.matches("arg * at_send").count(), 1);
        let code = self.builder.replace("arg * at_send", expression);
        for positive in DELAYS {
            for negative in DELAYS {
                let peer = self
                    .partner
                    .replace("after 8ms", "after POSms")
                    .replace("after 2ms", &format!("after {negative}ms"))
                    .replace("after POSms", &format!("after {positive}ms"));
                for train in [-1, 1] {
                    let mut s = SpaceSession::new("timing_grid");
                    s.mount_unit_str(&peer, None).unwrap();
                    s.mount_unit_using(&code, None, &["probe_port".into()])
                        .unwrap();
                    call(&mut s, "present", coupled);
                    call(&mut s, "orient", train);
                    call(&mut s, "calibrate", 0);
                    assert_eq!(read(&s, "remembers"), coupled);
                    s.mount_unit_using(
                        &self.controller,
                        None,
                        &["reader".into(), "drive_port".into()],
                    )
                    .unwrap();
                    call(&mut s, "compose", 0);
                    s.mount_unit_using(&self.client, None, &["command".into()])
                        .unwrap();
                    for live in [-1, 1] {
                        call(&mut s, "orient", live);
                        let baseline = s.space.checkpoint();
                        for goal in [-1, 1] {
                            for mask in 0..(1 << DRIFT_TIMES.len()) {
                                s.space = Space::from_snapshot(baseline.clone());
                                signal(&mut s, "batch", goal, 1.0);
                                for (i, &t) in DRIFT_TIMES.iter().enumerate() {
                                    if mask & (1 << i) != 0 {
                                        signal(&mut s, "drift", 1, t);
                                    }
                                }
                                let t0 = s.space.fibers[&s.fiber].clock_ms;
                                s.space.advance_until(s.fiber, t0 + 30.0).unwrap();
                                let f = &s.space.fibers[&s.fiber];
                                assert!(f.pending_messages.is_empty());
                                assert_eq!((f.relays.live(), f.relays.stale), (4, 0));
                                let arrival = read(&s, "arrival");
                                assert!(matches!(arrival, 12 | 21));
                                let received = [read(&s, "first"), read(&s, "second")];
                                let requested = [goal, -goal];
                                counts.pairs += 1;
                                counts.second_first += usize::from(arrival == 21);
                                if received == requested {
                                    counts.both_correct += 1;
                                } else if counts.first_failure.is_none() {
                                    counts.first_failure = Some(Failure {
                                        delays: [positive, negative],
                                        train,
                                        live,
                                        drift_mask: mask,
                                        requested,
                                        received,
                                        arrival,
                                    });
                                }
                            }
                        }
                        s.space = Space::from_snapshot(baseline);
                    }
                }
            }
        }
        counts
    }
}

fn main() {
    let dir = std::env::args_os()
        .nth(1)
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("packages/runtime_relays"));
    let load = |file| fs::read_to_string(dir.join(file)).unwrap();
    let package = Package {
        partner: load("01_partner.lo"),
        builder: load("02_builder.lo"),
        controller: load("03_controller.lo"),
        client: load("04_client.lo"),
    };
    let direct = package.run(0, "arg * at_send");
    let captured = package.run(1, "arg * at_send");
    let current = package.run(1, "arg * phase");
    let uncorrected = package.run(1, "arg");
    let memorized = package.run(1, "plus");
    let report = serde_json::json!({
        "delays_ms": DELAYS, "drift_times_ms": DRIFT_TIMES,
        "independent": direct, "coupled": captured,
        "current_phase": current, "raw_echo": uncorrected, "training_sign": memorized,
    });
    println!("{}", serde_json::to_string_pretty(&report).unwrap());
    for ok in [&direct, &captured] {
        assert_eq!(ok.pairs, ok.both_correct);
        assert!(ok.second_first > 0 && ok.second_first < ok.pairs);
    }
    for control in [&current, &uncorrected, &memorized] {
        assert_eq!(control.pairs, captured.pairs);
        assert_eq!(control.second_first, captured.second_first);
        assert!(control.both_correct < captured.both_correct);
    }
}
