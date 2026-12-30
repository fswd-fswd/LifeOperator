use lo_lang::{execute_session_with_space, SpaceSession};
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

struct Folder(PathBuf);

impl Folder {
    fn new(name: &str) -> Self {
        let path = std::env::temp_dir().join(format!("lo {name} {}", std::process::id()));
        fs::create_dir(&path).unwrap();
        Self(path)
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn live(path: &Path, input: &str) -> String {
    let mut child = Command::new(env!("CARGO_BIN_EXE_lifeop"))
        .current_dir(root())
        .arg("live")
        .arg(path)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(input.as_bytes())
        .unwrap();
    let result = child.wait_with_output().unwrap();
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    String::from_utf8(result.stdout).unwrap()
}

#[test]
fn a_different_process_can_add_new_programs_to_an_in_flight_image() {
    let dir = Folder::new("live split");
    let image = dir.0.join("pending work.json");
    let file = image.to_str().unwrap().replace('\\', "/");
    live(
        Path::new("packages/learned_probes/workbench.lo"),
        &include_str!("../../../packages/late_observers/cut.txt").replace("probe.snap.json", &file),
    );
    let original = fs::read(&image).unwrap();
    let report = live(
        &image,
        include_str!("../../../packages/late_observers/steps.txt"),
    );
    assert!(report.contains("Record joined Neighbor"));
    assert!(report.contains("current=links(57, 157, 64, 57)"));
    assert!(report.ends_with("24 checks passed in this session\n"));
    let first = include_str!("../../../packages/late_observers/steps.txt");
    let next = include_str!("../../../packages/live_clients/steps.txt");
    let both = format!("{}{next}", first.trim_end().strip_suffix(":quit").unwrap());
    let report = live(&image, &both);
    assert!(report.contains("Position joined Navigator"));
    assert!(report.ends_with("44 checks passed in this session\n"));
    assert_eq!(original, fs::read(image).unwrap());
}

#[test]
fn a_failed_file_keeps_the_pending_call_aliases_and_checkpoint_table() {
    let dir = Folder::new("load failure");
    let mut s = execute_session_with_space(&root().join("packages/learned_probes/workbench.lo"))
        .unwrap()
        .0;
    s.execute_live_input(
        "invoke_act submit by author arg = 157 advance_ms 140 advance_ms 250",
        None,
    )
    .unwrap();
    let image = s.space.save_snapshot_json().unwrap();
    let names = s.callers.clone();
    let file = dir.0.join("test failure.lo");
    fs::write(&file, "session attempt { advance_ms 10000 checkpoint other invoke_act submit by newcomer arg = 157 assert_cell_eq(debits, 999) }").unwrap();
    let err = s.load_extension(&file).unwrap_err();
    assert!(err.contains("debits"), "{err}");
    assert_eq!(s.space.save_snapshot_json().unwrap(), image);
    assert_eq!(s.callers, names);
    assert!(s.checkpoints.contains_key("start"));
    assert!(!s.checkpoints.contains_key("other"));
    s.load_extension(&root().join("packages/late_observers/join.lo"))
        .unwrap();
    assert_eq!(s.space.name, "probe_workbench");
    s.execute_live_input(
        "assert_cell_eq(samples, 11) advance_ms 10000 assert_cell_eq(result, 21158)",
        None,
    )
    .unwrap();
}

#[test]
fn the_live_loader_does_not_guess_a_fiber() {
    let dir = Folder::new("empty");
    let image = dir.0.join("empty.json");
    let mut s = SpaceSession::new("empty");
    s.space.fibers.clear();
    fs::write(&image, s.space.save_snapshot_json().unwrap()).unwrap();
    assert!(matches!(SpaceSession::open_image(&image), Err(e) if e.contains("single-fiber")));
}
