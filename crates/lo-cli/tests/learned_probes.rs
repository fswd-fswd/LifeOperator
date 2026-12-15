//! Black-box neighbors are the only generated guest code. Observation and
//! assertions below never choose an action, restore a better trial or write a cell.
use lo_core::Value;
use lo_kernel::Space;
use lo_lang::SpaceSession;
use serde_json::{json, Value as Json};
use std::{collections::BTreeSet, fmt::Write, path::Path};

const PARTNER: &str = include_str!("../../../packages/runtime_relays/01_partner.lo");
const BUILDER: &str = include_str!("../../../packages/runtime_relays/02_builder.lo");
const CONTROLLER: &str = include_str!("../../../packages/runtime_relays/03_controller.lo");
const USER: &str = include_str!("../../../packages/runtime_relays/07_user.lo");
const PEER: &str = include_str!("../../../packages/learned_probes/neighbor.lo");
const NAV: &str = include_str!("../../../packages/learned_probes/navigator.lo");
const CLIENT: &str = include_str!("../../../packages/learned_probes/client.lo");

fn mount(s: &mut SpaceSession, src: &str, imports: &[&str]) {
    let names = imports.iter().map(|n| n.to_string()).collect::<Vec<_>>();
    s.mount_unit_using(src, None, &names).unwrap();
}

fn call(s: &mut SpaceSession, act: &str, n: i64) {
    s.space
        .invoke_act_port(s.root_caller, s.fiber, s.act_ports[act], Value::ExactInt(n))
        .unwrap();
}

fn advance(s: &mut SpaceSession, dt: f64) {
    let now = s.space.fibers[&s.fiber].clock_ms;
    s.space.advance_until(s.fiber, now + dt).unwrap();
}

fn read(s: &SpaceSession, name: &str) -> Value {
    s.space
        .read_cell(s.root_caller, s.fiber, s.cells[name])
        .unwrap()
}

fn n(s: &SpaceSession, name: &str) -> i64 {
    read(s, name).as_exact_int().unwrap()
}

fn prepare(peer: &str, nav: &str, polarity: i64) -> SpaceSession {
    let mut s = SpaceSession::new("independent");
    mount(&mut s, PARTNER, &[]);
    mount(&mut s, BUILDER, &["probe_port"]);
    call(&mut s, "present", 1);
    call(&mut s, "calibrate", 0);
    mount(&mut s, CONTROLLER, &["reader", "drive_port"]);
    call(&mut s, "compose", 0);
    mount(&mut s, nav, &["command"]);
    call(&mut s, "open", 0);
    mount(&mut s, peer, &["contact"]);
    call(&mut s, "arrive", 0);
    mount(&mut s, USER, &["menu"]);
    call(&mut s, "attach", 0);
    call(&mut s, "request", 157);
    advance(&mut s, 10000.0);
    assert_eq!((n(&s, "received"), n(&s, "applied")), (157, 157));
    mount(&mut s, CLIENT, &["menu"]);
    call(&mut s, "connect", 0);
    call(&mut s, "orient", polarity);
    s
}

#[test]
fn stock_package_and_overlapping_callers() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../packages/learned_probes");
    assert_eq!(
        lo_lang::execute_session_file(&dir)
            .unwrap()
            .assertions_passed,
        21
    );
    let mut s = prepare(PEER, NAV, -1);
    let entry = read(&s, "menu");
    for _ in 0..3 {
        call(&mut s, "submit", 157);
    }
    assert_eq!((n(&s, "waiting"), n(&s, "completed")), (2, 0));
    advance(&mut s, 10000.0);
    assert_eq!(read(&s, "menu"), entry);
    assert_eq!(
        (
            n(&s, "starts"),
            n(&s, "debits"),
            n(&s, "completed"),
            n(&s, "total")
        ),
        (3, 3, 3, 63477)
    );
    assert_eq!((n(&s, "waiting"), n(&s, "busy")), (0, 0));
    let live = s.space.fibers[&s.fiber].relays.live();
    let questions = n(&s, "experiments");
    for ticket in 4..=16 {
        call(&mut s, "submit", 157);
        advance(&mut s, 10000.0);
        assert_eq!(n(&s, "result"), 21157 + ticket);
        assert_eq!(n(&s, "experiments"), questions);
        assert_eq!(s.space.fibers[&s.fiber].relays.live(), live);
    }
    assert_eq!(s.space.fibers[&s.fiber].relays.stale, 0);
}

#[test]
fn cold_restart_during_the_new_experiment_preserves_the_original_partial_result() {
    let mut s = prepare(PEER, NAV, 1);
    call(&mut s, "submit", 157);
    let address = read(&s, "tail");
    assert!(matches!(address, Value::Relay { .. }));
    // Stop just after the first move of the newly composed three-move experiment.
    for _ in 0..2000 {
        if n(&s, "last_word") == 112 && n(&s, "visits") == 11 {
            break;
        }
        advance(&mut s, 1.0);
    }
    assert_eq!(
        (n(&s, "last_word"), n(&s, "visits"), n(&s, "discarded")),
        (112, 11, 2)
    );
    assert_eq!((n(&s, "debits"), n(&s, "completed")), (1, 0));
    assert_eq!(read(&s, "tail"), address);
    assert!(!s.space.fibers[&s.fiber].pending_messages.is_empty());
    let cut = s.space.save_snapshot_json().unwrap();
    advance(&mut s, 10000.0);
    let complete = s.space.save_snapshot_json().unwrap();
    s.space = Space::load_snapshot_json(&cut).unwrap();
    s.rebuild_indices_from_space();
    advance(&mut s, 10000.0);
    assert_eq!(read(&s, "tail"), address);
    assert_eq!(
        (
            n(&s, "starts"),
            n(&s, "debits"),
            n(&s, "completed"),
            n(&s, "result")
        ),
        (1, 1, 1, 21158)
    );
    assert_eq!(s.space.save_snapshot_json().unwrap(), complete);
}

// Build a family of private transducers. The labels are opaque, signs vary
// independently, and the two endpoints of each pair differ on just one edge.
fn private_peer(bits: usize, size: usize, branch: i64, wear: i64) -> String {
    let from = PEER.find("      } else if state == 86 {").unwrap();
    let to = PEER.find("      } else if state == 95 {").unwrap();
    let label = |i: usize| -((bits as i64 + 91) * 101 + 37 * i as i64);
    let mut text = PEER[..from]
        .replace("wear < 2", &format!("wear < {wear}"))
        .replace("set state = 86", &format!("set state = {}", label(0)));
    for i in 0..size {
        let sign = if bits & (1 << i) == 0 { 1 } else { -1 };
        writeln!(
            text,
            "      }} else if state == {} {{ if arg == {sign} {{ set state = {} }}",
            label(i),
            label(i + 1)
        )
        .unwrap();
    }
    writeln!(text,"      }} else if state == {} {{ if arg == 1 {{ set state = 43 }} else {{ set state = {branch} }}",label(size)).unwrap();
    text.push_str(&PEER[to..]);
    text.replace("after 2ms", &format!("after {}ms", 1 + bits % 7))
}

// Sample only public readings. The clock advances to the next queued event
// regardless of what it contains. A hard observer bound catches nontermination.
fn observe(
    s: &mut SpaceSession,
    ticket: i64,
    expected: &[i64],
    branch: i64,
) -> (Vec<[i64; 2]>, usize, Json) {
    call(s, "submit", 157);
    let addr = read(s, "tail");
    let mut trace = Vec::new();
    let mut issued = Vec::new();
    let mut visits = n(s, "visits");
    let mut count = n(s, "experiments");
    for _ in 0..20_000 {
        let f = &s.space.fibers[&s.fiber];
        let Some(time) = f
            .pending_messages
            .iter()
            .map(|m| m.deliver_at_ms)
            .min_by(f64::total_cmp)
        else {
            break;
        };
        s.space.advance_until(s.fiber, time).unwrap();
        if n(s, "experiments") != count {
            count += 1;
            issued.push((trace.len(), n(s, "last_word"), n(s, "last_length") as usize));
        }
        if n(s, "visits") != visits {
            visits += 1;
            assert_eq!(n(s, "visits"), visits);
            trace.push([n(s, "last_pulse"), n(s, "applied")]);
        }
    }
    let f = &s.space.fibers[&s.fiber];
    assert!(f.pending_messages.is_empty());
    assert_eq!(f.relays.stale, 0);
    assert_eq!(read(s, "tail"), addr);
    assert_eq!(
        (n(s, "starts"), n(s, "debits"), n(s, "completed")),
        (ticket, ticket, ticket)
    );
    assert_eq!(
        (n(s, "result"), n(s, "applied"), n(s, "parked")),
        (21157 + ticket, 157, 0)
    );
    assert_eq!((n(s, "contradictions"), n(s, "discarded")), (1, 2));
    let word = expected
        .iter()
        .fold(0, |w, &d| 10 * w + if d == 1 { 1 } else { 2 });
    let &(start, _, len) = issued
        .iter()
        .find(|(_, w, _)| *w == word)
        .unwrap_or_else(|| panic!("missing {word}: {issued:?} for {trace:?}"));
    assert_eq!(len, expected.len());
    let end = start + len - 1;
    assert!(trace[start..=end]
        .iter()
        .map(|a| a[0])
        .eq(expected.iter().copied()));
    assert_eq!(trace[end][1], branch);
    assert_eq!(trace[end + 1][0], if branch == 57 { -1 } else { 1 });
    let data = json!({
        "ticket":ticket, "return_address":addr, "debits":n(s,"debits"), "completed":n(s,"completed"),
        "issued_at_move_word_length":issued, "pulse_effect":trace, "experiment_starts_at":start,
        "discarded":n(s,"discarded"),"next_pulse":trace[end+1][0], "result":n(s,"result")
    });
    (trace, end, data)
}

fn outcome(peer: &str, nav: &str) -> Json {
    let mut s = prepare(peer, nav, 1);
    call(&mut s, "submit", 157);
    advance(&mut s, 20000.0);
    json!({"contradictions":n(&s,"contradictions"),"debits":n(&s,"debits"),
        "completed":n(&s,"completed"),"parked":n(&s,"parked"),"longest":n(&s,"longest"),
        "pending_messages":s.space.fibers[&s.fiber].pending_messages.len(),
        "tail":read(&s,"tail"), "actual":n(&s,"applied"),"result":n(&s,"result")})
}

const MASKED: &str = include_str!("../../../packages/learned_probes/masked_neighbor.lo");

#[test]
fn a_second_change_interrupts_the_experiment_itself() {
    let peer = PEER.replace(
        "else { set state = 86 }",
        "else { set state = 86 set wear = 0 }",
    );
    let mut s = prepare(&peer, NAV, 1);
    let mut live = None;
    for ticket in 1..=4 {
        call(&mut s, "submit", 157);
        let original = read(&s, "tail");
        advance(&mut s, 10000.0);
        assert_eq!(read(&s, "tail"), original);
        assert_eq!(n(&s, "debits"), ticket);
        assert_eq!(n(&s, "completed"), ticket);
        assert_eq!(n(&s, "result"), 21157 + ticket);
        assert_eq!(n(&s, "contradictions"), 2 * ticket);
        assert_eq!(n(&s, "discarded"), 4 * ticket);
        assert_eq!(n(&s, "last_wrong"), 86);
        assert_eq!(n(&s, "instead"), 57);
        let r = &s.space.fibers[&s.fiber].relays;
        assert_eq!(r.stale, 0);
        assert_eq!(*live.get_or_insert(r.live()), r.live());
    }
}

// The closed peer and the peer with an unseen exit share the same public
// history until the guest stops. Do not send the missing pulses from the test.
fn suspended_trace(peer: &str) -> Vec<[i64; 2]> {
    let mut s = prepare(peer, NAV, 1);
    call(&mut s, "submit", 157);
    let mut samples = Vec::new();
    let mut visits = n(&s, "visits");
    for _ in 0..50000 {
        let f = &s.space.fibers[&s.fiber];
        let Some(t) = f
            .pending_messages
            .iter()
            .map(|m| m.deliver_at_ms)
            .min_by(f64::total_cmp)
        else {
            break;
        };
        s.space.advance_until(s.fiber, t).unwrap();
        if n(&s, "visits") != visits {
            visits += 1;
            assert_eq!(visits, n(&s, "visits"));
            samples.push([n(&s, "last_pulse"), n(&s, "applied")]);
        }
    }
    assert!(s.space.fibers[&s.fiber].pending_messages.is_empty());
    assert_eq!(
        (
            n(&s, "memory_bits"),
            n(&s, "debits"),
            n(&s, "parked"),
            n(&s, "completed")
        ),
        (4, 1, 1, 0)
    );
    samples
}

fn masked_peer(len: usize, mask: usize) -> String {
    let cap = 1 << len;
    MASKED
        .replace("mask : Int = 5", &format!("mask : Int = {mask}"))
        .replace("shift > 15", &format!("shift > {}", cap - 1))
        .replace("shift - 16", &format!("shift - {cap}"))
        .replace("held > 3", &format!("held > {}", len - 1))
}

// Repeatedly ask for the same effect without reloading, changing the receiver
// or showing it the private mask. All patterns for each length are included.
fn masked_series(len: usize, mask: usize, trials: i64, nav: &str) -> Json {
    let peer = masked_peer(len, mask);
    let mut s = prepare(&peer, nav, 1);
    let entry = read(&s, "menu");
    let mut series = Vec::new();
    let mut previous = n(&s, "experiments");
    let mut used = n(&s, "visits");
    let mut delivered = 0;
    for ticket in 1..=trials {
        call(&mut s, "submit", 157);
        advance(&mut s, 30000.0);
        let f = &s.space.fibers[&s.fiber];
        assert_eq!(f.relays.stale, 0);
        assert_eq!(read(&s, "menu"), entry);
        assert_eq!(n(&s, "debits"), ticket);
        let done = n(&s, "completed");
        let delta = n(&s, "experiments") - previous;
        let consistent = done == ticket;
        if consistent {
            assert_eq!((n(&s, "result"), n(&s, "applied")), (21157 + ticket, 157));
            assert_eq!(n(&s, "busy"), 0);
            assert!(f.pending_messages.is_empty());
            delivered += 1;
        } else {
            assert_eq!(done, ticket - 1);
            assert_eq!(n(&s, "busy"), 1);
        }
        series.push(json!({"ticket":ticket,"completed":consistent,
            "additional_experiments":delta,"visits":n(&s,"visits")-used,
            "memory_bits":n(&s,"memory_bits"),"contradictions":n(&s,"contradictions"),
            "parked":n(&s,"parked"),"pending":f.pending_messages.len()}));
        previous = n(&s, "experiments");
        used = n(&s, "visits");
        if !consistent {
            break;
        }
    }
    json!({"mask":format!("{mask:0len$b}"), "delivered":delivered, "trials":series})
}

fn masked_audit() -> Json {
    let restricted = NAV.replace("if width < 16", "if width < 1");
    let mut full = Vec::new();
    let mut disabled = Vec::new();
    for mask in 0..16 {
        let record = masked_series(4, mask, 9, NAV);
        assert_eq!(record["delivered"], 9);
        for trial in &record["trials"].as_array().unwrap()[3..] {
            assert_eq!(trial["additional_experiments"], 0);
        }
        let ablated = masked_series(4, mask, 1, &restricted);
        assert_eq!(ablated["delivered"], 0);
        assert_eq!(ablated["trials"][0]["parked"], 1);
        full.push(record);
        disabled.push(ablated);
    }
    // Extend the private input window by one and include all patterns.
    let longer: Vec<_> = (0..32).map(|mask| masked_series(5, mask, 3, NAV)).collect();
    let first = longer.iter().filter(|r| r["delivered"] != 0).count();
    let all = longer.iter().filter(|r| r["delivered"] == 3).count();
    assert_eq!((first, all), (32, 32));
    println!("Four pulses: 16 x 9, no further experiments on calls 4-9. Five pulses: {first}/32 first, {all}/32 three consecutive");
    json!({"four_inputs":full,"no_history":disabled,"five_inputs":longer,
        "five_first":first,"five_all_three":all,"max_ms_after_submit":30000})
}

#[test]
fn paired_unannounced_changes_and_ablations() {
    let mut pairs = Vec::new();
    let mut programs = BTreeSet::new();
    for size in 0..=5 {
        for bits in 0..(1 << size) {
            let mut expected = vec![1];
            for i in 0..size {
                expected.push(if bits & (1 << i) == 0 { 1 } else { -1 });
            }
            expected.push(-1);
            let wear = 2 + ((size + bits) % 3) as i64;
            let run = |branch| {
                let peer = private_peer(bits, size, branch, wear);
                let mut s = prepare(&peer, NAV, if bits % 2 == 0 { 1 } else { -1 });
                for ticket in 1..(wear - 1) {
                    call(&mut s, "submit", 157);
                    advance(&mut s, 10000.0);
                    assert_eq!(n(&s, "completed"), ticket);
                    assert_eq!(n(&s, "contradictions"), 0);
                }
                observe(&mut s, wear - 1, &expected, branch)
            };
            let (a, i, left) = run(57);
            let (b, j, right) = run(95);
            assert_eq!(i, j);
            assert_eq!(a[..i], b[..j]);
            assert_eq!(a[i][0], b[j][0]);
            assert_ne!(a[i][1], b[j][1]);
            assert_ne!(a[i + 1][0], b[j + 1][0]);
            programs.insert(expected.clone());
            pairs.push(json!({"word":expected,"branch_index":i,"left":left,"right":right}));
        }
    }
    assert_eq!(programs.len(), 63);
    let restricted = NAV.replacen(
        "post walk(arg) reply pending after 1ms",
        "post pending(0) after 1ms",
        1,
    );
    let no_compare = NAV.replace("if forecast != at {", "if false {");
    let trap = PEER.replace("if arg == 1 { set state = 64 }", "set state = 86");
    let normal = outcome(PEER, NAV);
    let local = outcome(PEER, &restricted);
    let blind = outcome(PEER, &no_compare);
    let stranded = outcome(&trap, NAV);
    assert_eq!(normal["completed"], 1);
    assert_eq!(normal["result"], 21158);
    assert_eq!(local["parked"], 1);
    assert_eq!(blind["contradictions"], 0);
    for c in [&local, &blind, &stranded] {
        assert_eq!(c["debits"], 1);
        assert_eq!(c["completed"], 0);
    }
    assert_eq!(stranded["parked"], 1);
    let closed = suspended_trace(&trap);
    let hidden = suspended_trace(&masked_peer(6, 0));
    assert_eq!(closed, hidden);
    assert!(!hidden.windows(6).any(|w| w.iter().all(|x| x[0] == -1)));
    let masked = masked_audit();
    let report = json!({"closed_trace":closed,"unseen_six_negative_trace":hidden,"masked":masked,"pairs":pairs.len(),"runs":pairs.len()*2,"distinct_experiments":programs.len(),
        "control_horizon_ms_after_submit":20000,"normal":normal,"one_step_only":local,
        "ignore_contradictions":blind,"no_exit":stranded,"cases":pairs});
    if let Some(out) = std::env::var_os("LO_PROBE_REPORT") {
        std::fs::write(out, serde_json::to_string_pretty(&report).unwrap()).unwrap();
    }
    println!(
        "{} indistinguishable prefixes, {} guest programs, {} completed requests",
        pairs.len(),
        programs.len(),
        pairs.len() * 2
    );
}
