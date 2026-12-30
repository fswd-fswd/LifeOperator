"""Open an in-flight guest from #7 on today's interpreter. Requires Git and Cargo to rebuild."""

import argparse
import hashlib
from pathlib import Path
import subprocess
import tempfile

from replay_history import ROOT, build, unpack

ORIGINAL = "91a99e5a6f14955f939591981af657a9b378bfc4"
PACKAGE = ROOT / "packages" / "late_observers"


def make_image(folder):
    unpack(folder, ORIGINAL)
    old = build(folder)
    workbench = folder / "packages" / "learned_probes" / "workbench.lo"
    commands = (PACKAGE / "cut.txt").read_text(encoding="utf-8")
    subprocess.run(
        [str(old), "live", str(workbench)], cwd=folder, check=True,
        input=commands, text=True, stdout=subprocess.DEVNULL, timeout=120,
    )
    return workbench.with_name("probe.snap.json")


def run(binary, image, interactive, live_client):
    args = [str(binary), "live", str(image), "visits", "debits", "completed"]
    if interactive:
        print("Use :load packages/late_observers/join.lo before advancing time.", flush=True)
        subprocess.run(args, cwd=ROOT, check=True)
        return

    steps = (PACKAGE / "steps.txt").read_text(encoding="utf-8")
    checks = 24
    if live_client:
        more = (ROOT / "packages/live_clients/steps.txt").read_text(encoding="utf-8")
        steps = steps.rstrip().removesuffix(":quit") + more
        checks += 20
    before = hashlib.sha256(image.read_bytes()).hexdigest()
    print(f"Input SHA-256 {before}", flush=True)
    # All queries, composition and checks are in guest files. The driver
    # moves an opaque image between processes and never interprets it.
    result = subprocess.run(
        args, cwd=ROOT, input=steps, text=True, encoding="utf-8",
        stdout=subprocess.PIPE, check=True, timeout=120,
    )
    print(result.stdout, end="")
    if hashlib.sha256(image.read_bytes()).hexdigest() != before:
        raise RuntimeError("The source image changed")
    if not result.stdout.rstrip().endswith(f"\n{checks} checks passed in this session"):
        raise RuntimeError(f"The guest did not reach all {checks} checks")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--candidate", type=Path, help="use an existing lifeop binary")
    parser.add_argument("--snapshot", type=Path, help="use a trusted cut from this workbench")
    modes = parser.add_mutually_exclusive_group()
    modes.add_argument("--interactive", action="store_true", help="open at the cut without checks")
    modes.add_argument("--live-client", action="store_true", help="also discover and use a live service")
    args = parser.parse_args()
    binary = args.candidate.resolve(strict=True) if args.candidate else build(ROOT)
    with tempfile.TemporaryDirectory() as tmp:
        if args.snapshot:
            image = args.snapshot.resolve(strict=True)
        else:
            print(f"Creating the pending call with {ORIGINAL}", flush=True)
            image = make_image(Path(tmp) / "original")
        run(binary, image, args.interactive, args.live_client)


if __name__ == "__main__":
    main()
