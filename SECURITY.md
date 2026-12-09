# Security & Capability-Boundary Policy

LifeOperator treats **capability isolation**, **non-omniscience**, and **transactional `Promise` safety** as first-class kernel invariants rather than documentation conventions.

## What Counts as a Security / Capability Vulnerability

We treat any reproducible bypass of the following boundaries in `main` (`v0.3.2-alpha.1+`) as a security-grade defect:

1. **Sealed or Private Cell Exfiltration**: Reading or inferring another `Unit`'s `private cell` or a `Sealed` cell in `Space` from an unprivileged `CallerId`, shadow fork (`fork_shadow`), `JunctionView`, `ConstructCap`, or `ShadowTrialToken`.
2. **Pre-Execution Physical Actuation Quota Escape**: Executing base `MountedPackage` `ActPort` physical actuations beyond an active `ConstructCap` / `SynthesisBudget` ceiling (including emitting `>= 1` physical actuation under a `0`-remaining actuation budget).
3. **Transactional `Promise` Commit Gate Bypass**: Mutating a co-resident owner's live `FiberState` in violation of a pinned `PromiseEntry` without atomic rollback and `ActReceipt::PromiseFault` / `ActReceipt::AssumptionInvalidated`.
4. **Memory Unsafety across FFI / CUDA Boundaries**: Undefined behavior, use-after-free, buffer overread/overwrite, or out-of-bounds device memory access in `crates/lo-ffi` or `crates/lo-cuda`.

## Reporting a Vulnerability

- **For sensitive memory-safety or credential/exfiltration vulnerabilities**: Please email **`wenggehua@westlake.edu.cn`** directly with `[SECURITY] LifeOperator` in the subject line and a minimal reproduction (`Cargo.toml` / `.rs` / `.lo` / `.py`). Please allow us a reasonable window to ship a verified fix and regression test before public exploit disclosure.
- **For non-sensitive scientific / architectural counterexamples** (e.g., an adversarial partner state machine that fools a `LocalConstructorUnit`): Feel free to open a public [**Falsification Counterexample**](.github/ISSUE_TEMPLATE/03_falsification_counterexample.md) issue — public adversarial scrutiny is explicitly encouraged!

## Response Timeline & Recognition

- **Acknowledgment**: Within **72 hours** of receipt.
- **Triage & Fix Verification**: Confirmed capability/memory defects receive a dedicated kernel/type-system fix plus a permanent regression test in `cargo test --workspace`.
- **Credit**: Reporters are credited by name/handle in [`CHANGELOG.md`](CHANGELOG.md) and release advisories (unless anonymity is requested).
