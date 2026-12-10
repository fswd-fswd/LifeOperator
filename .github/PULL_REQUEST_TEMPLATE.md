## Summary & Motivation
<!-- What problem, invariant, constructor challenge, or organism does this PR address? Link any related Issue or RFC. -->

## Target Machine Stratum (check all that apply)
- [ ] **Stratum 1–2 (`packages/`, `organisms/`, `docs/`)** — Modular `.lo` units, developmental sessions, tutorials, or documentation
- [ ] **Stratum 2–3 (`lo-constructors`, `lo-evolve`, `lo-lang`, `lo-ffi`, `lo-cuda`, `python/`)** — Pluggable constructor, language tooling, or optional Speed Jet / Python bridge (zero `&Space` backdoors)
- [ ] **Stratum 0 (`lo-core`, `lo-ir`, `lo-kernel`)** — Core target-machine physics or capability boundary (must respect the Enum Zero-Growth Criterion; requires linked RFC in `rfcs/`)

## Falsification & Verification Checklist
- [ ] Includes a deterministic unit test or `.lo` assertion **plus** a matched negative/ablation control (fails when the mechanism is removed or when given unobservable noise)
- [ ] Enforces invariants in types or `lo-kernel` gates rather than prose conventions
- [ ] Zero non-English characters inside repository source/docs and zero unapproved heavy crate dependencies in Stratum 0
- [ ] Passed locally:
  - `cargo fmt --all -- --check`
  - `cargo clippy --workspace --all-targets -- -D warnings`
  - `cargo test --workspace`
  - `cargo run --release -p lo-cli -- run packages/copresence_three_act`
  - `cargo run --release -p lo-cli -- run packages/facilitated_two_day`
  - `cargo run --release -p lo-cli -- bench --seed 20261209`

## Legal & Provenance Declaration (`DCO 1.1` + `MIT OR Apache-2.0`)
- [ ] Every commit carries a `Signed-off-by: Real Name <email>` DCO 1.1 line (`git commit -s`), and I confirm this contribution is submitted under the repository's dual **`MIT OR Apache-2.0`** license ([`CONTRIBUTING.md`](../CONTRIBUTING.md)).
