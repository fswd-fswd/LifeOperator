# Contributing to LifeOperator

Thank you for your interest in scrutinized, foundational systems & AI research! LifeOperator is built to welcome **rigorous academic critique** and **pragmatic systems engineering** equally.

---

## Our Three Engineering & Scientific Rules

1. **Every Claim Needs an Ablation & Falsification Test**:
   - Never add a mechanism whose test still passes when replaced by a trivial constant, random noise, or naive baseline. Look at [`crates/lo-cli/src/organisms.rs`](crates/lo-cli/src/organisms.rs) — every organism includes a matched baseline (`naive_no_counterfactual_acc`, `coin_flip_noise_apoptosis_verified`, `1_ReflexOnly` vs `3_CognitiveToolUser`).
2. **Keep the Core Substrate Lean & Auditable**:
   - `lo-core`, `lo-ir`, `lo-kernel`, and `lo-evolve` intentionally avoid heavyweight dependency trees so any researcher or systems engineer can read and audit the entire kernel in an afternoon. Do not introduce heavy crates into core without an approved RFC.
3. **Zero Silent Corruption**:
   - Disagreement in `Value::join` must surface as `Value::Conflict`; out-of-distribution guard misses must take a `SideExit` into `GovernanceVerdict::Hesitate`; incompatible promises must return `ConflictWithPromise` or trigger `fork_on_conflict`.

---

## Ways to Contribute

### 1. Break Our Invariants (Highest Scientific Value!)
Found a coordinate scaling, duplicate voter trick, or confounding distribution that fools `GovernanceGate`, `discover_commitment_preserving_ports`, or `select_minimal_guard_pointers`? Open a **Falsification Counterexample** issue with a minimal reproduction!

### 2. Contribute a New `Organism` (`organisms/04_...`)
Great organisms isolate a fundamental tension between software reliability and online adaptation (e.g., schema evolution under active queries, robotic actuator fault recovery, SQL query planner crystallization from an LLM tutor).

### 3. Propose an Architectural RFC (`rfcs/NNNN-...`)
Changes to `OpGraph` opcodes, `Charter` capability rules, `CrystallizedTree` guard semantics, or the C-ABI (`lo-ffi`) go through a concise markdown RFC under [`rfcs/`](rfcs/).

---

## Pre-Submission Checklist

Before opening a Pull Request, verify locally:

```bash
# 1. Formatting & strict zero-warning lint check
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings

# 2. Full unit & falsification test suite
cargo test --workspace
cargo run --release --bin lifeop -- bench --seed 20261209

# 3. Python C-ABI SDK test
cargo build --release -p lo-ffi
python3 python/examples/custom_python_tutor.py
```

If touching [`crates/lo-cuda`](crates/lo-cuda), also run `cargo test --workspace --features cuda` on an Ampere+ (`sm_80`) GPU.

## License Agreement

Unless you explicitly state otherwise, any contribution intentionally submitted for inclusion in LifeOperator shall be dual-licensed under `MIT OR Apache-2.0`, without any additional terms or conditions.
