"""Replay pinned guests against four historical interpreters. Requires Python 3.9+, Git and Cargo."""

import argparse
import hashlib
import io
import json
import os
from pathlib import Path
import subprocess
import tempfile
import zipfile

ROOT = Path(__file__).resolve().parents[1]
REVISIONS = {
    "base": "98940b3f5350f60f58460359ba9547ec9cac3af7",
    "receivers": "1803f03c37e2eeb00bbce544986812475128d8e9",
    "values": "12b8c1700a0caa4a2bb89072bb7281ed51fa6684",
    "fields": "805fa066da7aba5e5fd3af4dd20979f0d55c8971",
}
# First compatible interpreter, program and original number of guest checks.
GUESTS = [
    ("base", "facilitated_two_day", 38),
    ("base", "copresence_three_act", 15),
    ("base", "flagship_emergence", 10),
    ("base", "flagship_emergence/session_inverted_partner.lo", 4),
    ("receivers", "runtime_relays", 7),
    ("receivers", "runtime_relays/encounters.lo", 15),
    ("receivers", "learned_probes", 21),
    ("values", "composable_actions", 18),
    ("values", "composable_actions/navigator.lo", 15),
    ("fields", "active_relations", 27),
    ("fields", "active_relations/cycles.lo", 7),
    ("fields", "active_relations/navigator.lo", 13),
]


def unpack(folder, revision):
    archive = subprocess.check_output(
        ["git", "archive", "--format=zip", revision], cwd=ROOT
    )
    with zipfile.ZipFile(io.BytesIO(archive)) as source:
        source.extractall(folder)


def build(folder):
    target = folder / "target"
    subprocess.run(
        ["cargo", "build", "--locked", "-p", "lo-cli", "--target-dir", str(target)],
        cwd=folder,
        check=True,
    )
    return target / "debug" / ("lifeop.exe" if os.name == "nt" else "lifeop")


def run(binary, folder, name, assertions, missing=None):
    result = subprocess.run(
        [str(binary), "run", name], cwd=folder, text=True, encoding="utf-8",
        capture_output=True, timeout=120,
    )
    if missing is not None:
        if result.returncode != 1 or missing not in result.stderr:
            raise RuntimeError(f"{name} expected {missing!r}, got {result.stderr!r}")
        return {"rejected": missing}
    if result.returncode:
        raise RuntimeError(f"{name} failed on {binary}\n{result.stderr}")
    # The CLI prints a human-readable banner before the JSON report.
    report = json.loads(result.stdout[result.stdout.index("\n{"):])
    if report.get("kind") != "Session" or report["assertions_passed"] != assertions:
        raise RuntimeError(f"Unexpected check count in {name}")
    return report


def unsupported(stage, first, name):
    if first == "fields":
        return "unknown rule statement `open_field`"
    if first == "receivers" or (stage == "base" and name.endswith("/navigator.lo")):
        return "unknown rule statement `form`"
    return 'expected value literal, got Some(Ident("links"))'


def compare(folder, candidate):
    sources = {stage: folder / stage for stage in REVISIONS}
    for stage, revision in REVISIONS.items():
        unpack(sources[stage], revision)
    packages = sources["fields"] / "packages"
    binaries = {stage: build(path) for stage, path in sources.items()}
    if candidate:
        binaries["candidate"] = candidate
    reference, rows = {}, []
    for stage, binary in binaries.items():
        for first, name, checks in GUESTS:
            earlier = first != stage and name not in reference
            error = unsupported(stage, first, name) if earlier else None
            result = run(binary, packages, name, checks, error)
            row = {"interpreter": stage, "guest": name, "first": first}
            if earlier:
                row.update(result)
            else:
                cells = result["public_cell_snapshot"]
                if first == stage:
                    reference[name] = cells
                if cells != reference[name]:
                    before = reference[name]
                    changed = sorted(k for k in cells.keys() | before.keys()
                                     if k not in cells or k not in before or cells[k] != before[k])
                    raise RuntimeError(f"{stage} changed {name} cells {changed}")
                payload = json.dumps(cells, sort_keys=True, separators=(",", ":")).encode()
                row.update(checks=checks, public_sha256=hashlib.sha256(payload).hexdigest())
            rows.append(row)
        print(stage, sum("checks" in r for r in rows if r["interpreter"] == stage),
              "runnable guests", flush=True)

    # Only the generated Client and the consumer's session enter this directory.
    exchange = folder / "exchange"
    exchange.mkdir()
    subprocess.run([str(binaries["fields"]), "freeze", "active_relations", "Client",
                    "--out", str(exchange / "Client.lo")], cwd=packages, check=True)
    (exchange / "run.lo").write_text(
        'session isolated { mount "Client.lo" using []\n'
        'invoke_act apply by root arg = -1\n'
        'assert_cell_eq(output, 71)\nassert_cell_eq(count, 1)\n}\n', encoding="utf-8")
    handoff = run(binaries["values"], exchange, "run.lo", 2)
    if handoff["units_mounted"] != ["Client"]:
        raise RuntimeError("Unexpected dependency in the exported program")
    print("The older interpreter executed the exported Client alone.")
    return {"revisions": REVISIONS, "runs": rows, "handoff": handoff}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--candidate", type=Path, help="Additionally check a local lifeop executable")
    parser.add_argument("--output", type=Path, help="Write a JSON report to a new file")
    args = parser.parse_args()
    candidate = args.candidate.resolve(strict=True) if args.candidate else None
    with tempfile.TemporaryDirectory(prefix="lifeop-history-") as workspace:
        data = compare(Path(workspace), candidate)
    if candidate:
        data["candidate_sha256"] = hashlib.sha256(candidate.read_bytes()).hexdigest()
    if args.output:
        with args.output.open("x", encoding="utf-8") as dest:
            json.dump(data, dest, indent=2)
            dest.write("\n")


if __name__ == "__main__":
    main()
