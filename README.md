# LifeOperator

**A General-Purpose Runtime & Target Machine with Governed Junction Growth, Facilitated Variation, and `.lo` Freeze/Replay (`v0.3.0-alpha.1`)**

[![License: MIT OR Apache-2.0](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-teal.svg)](LICENSE-MIT)
[![Status: Research Preview v0.3.0-alpha.1](https://img.shields.io/badge/status-research%20preview%20v0.3-blue.svg)](docs/non_claims.md)
[![Stack: Rust + Exact i128 + Optional CUDA + Python FFI](https://img.shields.io/badge/stack-Rust%20%7C%20CUDA%20%7C%20Python%20FFI-orange.svg)](ARCHITECTURE.md)

**Author & Contact**: Gehua Weng (Westlake University, Tang Lab) · **`wenggehua@westlake.edu.cn`**

[English](README.md) · [简体中文](README.zh-CN.md) · [Vision](VISION.md) · [Architecture & Math](ARCHITECTURE.md) · [Related Work](docs/related_work.md) · [Explicit Non-Claims](docs/non_claims.md) · [Roadmap](ROADMAP.md)

---

## 1. What Kind of Machine Is LifeOperator? ("Rigid Bone + Living Joints")

Nobody wants a production machine or personal workstation that silently mutates its own code behind the developer's back. At the same time, conventional software freezes every module boundary at compile time — forcing humans to hand-write brittle glue whenever encapsulated neighbors meet or evolve, or burning `~10^5` LLM agent tokens per routine call without ever consolidating physical structure.

**LifeOperator (`v0.3.0-alpha.1`)** is a user-space **living target machine and OS runtime** (positioned at the layer of BEAM/Erlang, JVM/Graal, or WASM Component runtimes) governed by three strict engineering contracts:

1. **Deterministic Iron Bone by Default, Trouble-Driven Growth Only at Authorized Junctions**:
   - All `.lo` `Unit`s compile to a **domain-agnostic target-machine IR** (`RuleStmt::{SetCell, EmitDelayed, If, HesitateIf, InvokeBound, Repeat}`, `SignalTrigger`, dual-number/`i128` `OpGraph` — **zero application-specific opcodes exist in `lo-ir` or `lo-kernel`**).
   - If `frustration_count == 0`, constructors execute **`0` probes and grow `0` structures**. When real trouble occurs at an authorized contact `Junction`, exploratory trials run strictly inside reversible **`ShadowSpace` checkpoints** (`ConstructCap::begin_shadow_trial`) along a **Parsimony Ladder (`L0 → L1 → L2`)** — choosing a `0`-sensor, `5`-op open-loop sequence (`L0`) whenever safe, and growing an active probe sense organ (`L2`) *only* when blind actuation would violate a co-resident owner's `Promise`.
2. **Three Explicit Dependency Intents (`replay` · `pin` · `follow`) + Chandy-Lamport Cold Snapshots**:
   - **`replay`** (`ReplayTape`): Reproduces yesterday's exact execution from a consistent-cut snapshot (including delayed messages $Q_{uv}(K)$ still in flight).
   - **`pin`** (`BindingPolicy::Pin`): Locks an audited organ revision (`0` self-modification) while verifying its boundary `EffectContract` — if an external partner flips its `0/1` or echo polarity live, `pin` **never silently emits wrong data**; it immediately raises `ActReceipt::AssumptionInvalidated`.
   - **`follow`** (`BindingPolicy::Follow`): Authorizes the runtime to keep a real-world effect true — braking safely (`Hesitate`, `0` clobbers) on partner drift, re-calibrating `rev + 1` in `ShadowSpace`, and resuming `100%` execution.
   - **`lifeop inspect` & `lifeop freeze`**: Decompiles *any* runtime-grown organ into clean, human-readable `.lo` source code that can be reviewed in Git and mounted statically with constructors disabled.
3. **Facilitated Variation Across Days (Exapting Intermediate Structure, Not Just Caching 1-Bit Answers)**:
   - When Day 1 solves a coarse 1-bit safety problem on a 3-state shared organ (`BUSY` / `COLD` / `PRIMED`), LifeOperator retains not just a 1-bit boolean API, but the **living non-destructive probe circuit + its accessible intermediate raw-echo tap (`raw_echo_tap`)**. On Day 2, an unknown program needing to split `PRIMED` from `COLD` under a tight probe budget (`<= 10` probes) taps `raw_echo_tap` (`TapExaptation`) to succeed where both cold-start and a 1-bit/flat-log cache fail — while honestly reporting **`0%` shortcut gain** on orthogonal unobservable properties.

---

## 2. See What the Programmer Wrote vs. What the Machine Grew in 60 Seconds

```bash
# 1. Run the Two-Day Facilitated-Variation, Cold Snapshot & Live `pin / follow` Polarity Flip session
cargo run --release -p lo-cli -- run packages/facilitated_two_day

# 2. Decompile the runtime-grown organ into readable .lo source code (or `freeze` it into a static package)
cargo run --release -p lo-cli -- inspect packages/facilitated_two_day
cargo run --release -p lo-cli -- freeze packages/facilitated_two_day J_SHARED
```

### What the Programmer Wrote ([`02_shared_organ.lo`](packages/facilitated_two_day/02_shared_organ.lo)) vs. What Grew at `J_SHARED`

- **Hand-Written General `.lo` Package** (`owner_b` reserves slots protected by `promise owner_b_no_clobber { b_clobber_count == 0 }`; passive status is always `"ONLINE"`):
  ```text
  on_signal b_probe_in {
    if b_owner_reserved == 1 { set b_echo_bus = "ECHO_BUSY" }
    else if b_stage_mode == b_polarity { set b_echo_bus = "ECHO_PRIMED" }
    else { set b_echo_bus = "ECHO_COLD" }
  }
  ```
- **Decompiled Organ Grown Autonomously at `J_SHARED`** (`lifeop freeze packages/facilitated_two_day J_SHARED` — `0` private cells read):
  ```text
  unit J_SHARED_grown_unit (owner = caller_13) {
    cell J_SHARED__raw_echo_tap : Text = "ECHO_PRIMED"
    cell J_SHARED__safe_window_sense_cell : Int = 1
    cell J_SHARED__exapt_opportunistic_direct_commit_cell : Int = 1
    observe safe_window_sense active_probe(probe = micro_ping, payload = "PING", echo = b_echo_bus,
      tap = J_SHARED__raw_echo_tap, positive = ["ECHO_COLD", "ECHO_PRIMED"], out = J_SHARED__safe_window_sense_cell)
    observe exapt_opportunistic_direct_commit_sense tap_exapt(upstream = safe_window_sense,
      tap = J_SHARED__raw_echo_tap, positive = ["ECHO_PRIMED"], out = J_SHARED__exapt_opportunistic_direct_commit_cell)
    act safe_shared_commit (/* rev=1 */ effect_intent = "safe_shared_commit", witness = b_day1_witness, expected = "COMMITTED") {
      guarded_sequence(obs = safe_window_sense, pass = 1, busy = ["ECHO_BUSY"], prep = stage_mode, prep_arg = 1, commit = commit_work)
    }
    act opportunistic_direct_commit (/* rev=1 */ effect_intent = "opportunistic_direct_commit", witness = b_day2_witness, expected = "DIRECT_HIT") {
      guarded_sequence(obs = exapt_opportunistic_direct_commit_sense, pass = 1, busy = [], commit = direct_fast_commit)
    }
  }
  ```

---

## 3. Falsification Rulers & Fair Baselines (`lifeop bench --seed <S>`)

We evaluate every mechanism against fair external baselines (hand-written omniscient adapters, open-loop public-receipt self-calibrators, and 1-bit/flat Day-1 history caches) and report negative boundaries honestly:

| Experiment / Falsification Control | Measured Result (`Multi-Seed Verified`) | Honest Baseline / Negative Boundary |
| :--- | :---: | :--- |
| **Parsimony & Trouble-Driven Silence** | `frustration == 0` $\implies$ **`0` probes, `0` cells** · Unshared `UnitB` $\implies$ **`L0` Open-Loop (`<= 5` probes, `0` sensors)** | Matches 5-op open-loop self-calibrating adapter when no neighbor is shared |
| **Day-1 Shared Non-Clobbering (`Owner_B` `Promise`)** | LifeOperator `L2`: **`0` clobbers**, **`100.0%`** free-window yield | Blind open-loop public-receipt calibrator clobbers `Owner_B` (**`> 0` violations**) |
| **Mid-Flight Chandy-Lamport Cold Snapshot** | Delayed message in flight ($Q_{uv}(K) \ge 1$) $\to$ JSON cold reboot **`100%` bit-exact** | Verifies persistence across process teardown & restart |
| **Day-2 Tight Budget (`<= 10` probes) Across 3 Regimes** | **Regime A** (Reuse): `0` probes, **`100%`** · **Regime B** (`TapExaptation`): `<= 10` probes, **`100%` precision** (`Day1Worker` stays **`100%`**) | Cold-Start: **`QuotaExceeded`** · 1-Bit Cache: **`50.0%` false cold-miss rate** · **Regime C** (Orthogonal `thermal_grade`): honest **`CalibrationFailed` (`0%` fake gain)** |
| **Same-`Space` Live Polarity Flip (`pin` vs. `follow`)** | **`pin`**: **`AssumptionInvalidated` (`0` silent wrong commits)** · **`follow`**: safe brake $\to$ `rev=2` **`100.0%`** | Plus **`ReplayTape`** verification & **`freeze` $\to$ static `.lo` re-mount (`100%`)** |
| **Core 6 Iron Rulers & Classic Suites (`01`–`03`)** | Late-mount `C → D` **`100%`**, Delay $d=35\text{ms} > W=20\text{ms}$ **`TraceExpired`**, Surgical Lesion **`100% → 0% → 100%`** | `TutorSession::detach` (`0` LLM calls), 4-actuator nullspace (`< 1e-12`), `> 2^53` `i128` lattice |

---

## 4. Build, Run & Interactive Visual Inspector

Core crates depend **only on `serde` and `serde_json`** (optional `--features cuda` compiles `sm_80` NVIDIA CUDA batch projection & scout kernels).

```bash
# 1. Format, strict Clippy, and full workspace tests (add `--features cuda` on Ampere/A100+)
cargo test --workspace

# 2. Run modular `.lo` sessions, inspect decompiled organs, and run multi-seed benchmarks
cargo run --release -p lo-cli -- run packages/facilitated_two_day
cargo run --release -p lo-cli -- run packages/flagship_emergence
cargo run --release -p lo-cli -- bench --seed 20261209 \
  --out benchmarks/reports/falsification_v0.3.0_seed_20261209.json \
  --trace-dir viz/traces

# 3. Launch zero-build HTML5/SVG Visual Inspector (inspect decompiled .lo code, 3 Day-2 regimes & lesion)
cargo run --release -p lo-cli -- serve 8765

# 4. Build C-ABI shared library & verify zero-dependency Python SDK (`0.3.0a1`)
cargo build --release -p lo-ffi
pip install ./python
python3 python/examples/custom_python_tutor.py
```

---

## 5. Workspace Architecture (`v0.3.0-alpha.1`)

| Crate / Directory | Role & Implemented Scope |
| :--- | :--- |
| [`crates/lo-core`](crates/lo-core) | Mergeable `Value` lattice, RFC-6901 pointers, `TemporalTrace` with window eviction (`W`), `Rights::CONSTRUCT` `Charter`s |
| [`crates/lo-ir`](crates/lo-ir) | General target-machine `RuleStmt` / `SignalTrigger`, `BindingPolicy::{Pin, Follow}`, `OpGraph` (`i128` + dual numbers), `.lo` decompiler (`pretty.rs`) |
| [`crates/lo-kernel`](crates/lo-kernel) | Resident `Unit` VM, finite-delay scheduler (`d`), Chandy-Lamport `SpaceSnapshot`, `ReplayTape`, non-omniscient `JunctionView` / `ConstructCap` |
| [`crates/lo-constructors`](crates/lo-constructors) | Trouble-driven `ParsimonyConstructor` (`L0 / L1 / L2`), `TapExaptationConstructor`, `ActiveObserverConstructor`, `ActionChainConstructor` |
| [`crates/lo-lang`](crates/lo-lang) | General `.lo` `unit` / `session` / `space` compiler, guest `constructor` blocks, `inspect` & static `freeze` round-trip loader |
| [`crates/lo-evolve`](crates/lo-evolve) | Commitment-nullspace port genesis ($J_P v = 0, J_Y v \neq 0$), counterfactual `ShadowSpace` guard extraction & `TutorSession::detach` |
| [`crates/lo-cuda`](crates/lo-cuda) | Optional `sm_80` NVIDIA CUDA batch projection & scout kernels with `< 1e-5` CPU parity |
| [`crates/lo-ffi`](crates/lo-ffi) & [`python/`](python) | Stable C-ABI shared library (`liblo_ffi`) and zero-dependency Python `ctypes` SDK (`0.3.0a1`) |
| [`crates/lo-cli`](crates/lo-cli), [`packages/`](packages), [`viz/`](viz) | `lifeop` CLI (`run`, `inspect`, `freeze`, `demo`, `bench`, `serve`), modular `.lo` packages, and visual inspector |

---

## Contributing & Contact

We actively welcome **falsification counterexamples**, new `.lo` packages, and architectural RFC reviews — see [`CONTRIBUTING.md`](CONTRIBUTING.md).

- **Maintainer**: Gehua Weng (PhD Researcher, Prof. Chao Tang's Lab, Westlake University)
- **Email**: **`wenggehua@westlake.edu.cn`**
- **License**: Dual-licensed under [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE), at your option.
