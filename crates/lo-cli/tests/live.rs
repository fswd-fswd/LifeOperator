use std::io::Write;
use std::path::Path;
use std::process::{Command, Stdio};

#[test]
fn live_keeps_one_machine_and_can_roll_back_an_encounter() {
    let path =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../packages/runtime_relays/workbench.lo");
    let mut child = Command::new(env!("CARGO_BIN_EXE_lifeop"))
        .arg("live")
        .arg(path)
        .args(["learned", "visits", "received"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let script = ":call request 157
assert_cell_eq(received, 0)
assert_cell_eq(visits, 4)
:call encounter 13
:call orient -1
:call request 157
assert_cell_eq(applied, 157)
assert_cell_eq(received, 157)
assert_cell_eq(visits, 7)
:call pair 1
assert_cell_eq(arrival, 12)
assert_cell_eq(first, 1)
assert_cell_eq(second, -1)
rollback start
:call pair 1
assert_cell_eq(arrival, 21)
assert_cell_eq(first, 1)
assert_cell_eq(second, -1)
:call request 157
assert_cell_eq(received, 0)
assert_cell_eq(visits, 4)
:quit
";
    child
        .stdin
        .take()
        .unwrap()
        .write_all(script.as_bytes())
        .unwrap();
    let output = child.wait_with_output().unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let log = String::from_utf8(output.stdout).unwrap();
    assert!(log.contains("learned=6  received=157  visits=7"));
    assert!(log.trim_end().ends_with("learned=4  received=0  visits=4"));
}
