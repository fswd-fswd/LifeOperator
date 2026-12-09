# LifeOperator

**A General-Purpose Runtime & Target Machine with Transactional `Promise` Governance, Hierarchical Junction Development, and `.lo` Freeze/Replay (`v0.3.1-alpha.1`)**

[![License: MIT OR Apache-2.0](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-teal.svg)](LICENSE-MIT)
[![Status: Research Preview v0.3.1-alpha.1](https://img.shields.io/badge/status-research%20preview%20v0.3.1-blue.svg)](docs/non_claims.md)
[![Stack: Rust + Exact i128 + Optional CUDA + Python FFI](https://img.shields.io/badge/stack-Rust%20%7C%20CUDA%20%7C%20Python%20FFI-orange.svg)](ARCHITECTURE.md)

**Author & Contact**: Gehua Weng (Westlake University, Tang Lab) · **`wenggehua@westlake.edu.cn`**

[Vision](VISION.md) · [Architecture & Math](ARCHITECTURE.md) · [Related Work](docs/related_work.md) · [Explicit Non-Claims](docs/non_claims.md) · [Roadmap](ROADMAP.md)

---

## 1. What Kind of Machine Is LifeOperator? ("Rigid Bone + Living Joints")

Nobody wants a production machine or personal workstation that silently mutates its own code behind the developer's back. At the same time, conventional software freezes every module boundary at compile time — forcing humans to hand-write brittle glue whenever encapsulated neighbors meet or evolve, or burning `~10^5` LLM agent tokens per routine call without ever consolidating physical structure.

**LifeOperator (`v0.3.1-alpha.1`)** is a user-space **living target machine and OS runtime** (positioned at the layer of BEAM/Erlang, JVM/Graal, or WASM Component runtimes) governed by three strict engineering contracts:

1. **Deterministic Iron Bone by Default, Unified Trouble-Driven Growth Only at Authorized Junctions**:
   - All `.lo` `Unit`s compile to a **domain-agnostic target-machine IR** (`RuleStmt::{SetCell, EmitDelayed, If, HesitateIf, InvokeBound, Repeat}`, `SignalTrigger`, dual-number/`i128` `OpGraph` — **zero application-specific opcodes exist in `lo-ir` or `lo-kernel`**).
   - A single unified constructor (`develop(intent = "...")` via `DevelopmentalConstructor`, alongside userland `.lo` constructors `alloc_cell / publish_observe / publish_act`) climbs **`Silence -> L0 Open-Loop -> L1a Direct Reuse -> L1b Spatial TapExaptation -> L1c Temporal EdgeToggle -> L2 ActiveProbeEcho`** strictly inside reversible **`ShadowSpace` checkpoints** (`ConstructCap::begin_shadow_trial`), charging **every** direct trial and inherited sensor probe transparently against a single physical actuation budget.
2. **Transactional OS `Promise` Commit Gate (`TxOS` / `Speculator` Model) + `replay` · `pin` · `follow`**:
   - **Transactional `Promise` Trap**: If any live action trips a co-resident owner's pinned `Promise` — even under adversarial **in-vocabulary semantic swaps** (`"ECHO_BUSY" <-> "ECHO_COLD"`) — `lo-kernel` **atomically aborts and rolls back `FiberState` before commit (`0` state corruption on co-resident owners!)**, charges `meter.live_promise_faults += 1`, and gates `SideEffectClass::Irreversible` devices pre-output.
   - **`replay` · `pin` · `follow` + Exact `SpaceSnapshot`s**: `SpaceSnapshot` persists un-evicted `TemporalTrace`s, in-flight delayed messages ($Q_{uv}(K)$), and `GovernanceGate` ticket sequences (`[1, 2, 3] -> 4`). **`pin`** raises `ActReceipt::AssumptionInvalidated` (`0` silent wrong commits); **`follow`** safely traps/brakes and re-calibrates `rev + 1` in `ShadowSpace`; **`lifeop inspect` & `lifeop freeze`** decompile *any* grown organ into static, Git-reviewable `.lo` source.
3. **Hierarchical Developmental Composition Across Four Honest Day-2 Regimes**:
   - **Action $\xrightarrow{\text{Day 1}}$ Sense Organ $\xrightarrow{\text{Day 2}}$ Internal State Model**: On Day 1, solving a 1-bit safety problem leaves a living active-probe organ (`safe_window_sense`) + intermediate `raw_echo_tap`. On Day 2, identical `develop(intent = "...")` calls automatically select **Regime A** (`0`-order reuse), **Regime B** (`L1b` spatial tap within `<= 16` total physical actuations vs. `24–30` cold-start), **Regime C** (`L1c` 1-bit `EdgeToggle` flip-flop behind yesterday's sensor when instantaneous echoes carry `0` bits!), or **Regime D** (honest `CalibrationFailed` on a private sequence coprime to the 3-slot bus).

---

## 2. See What the Programmer Wrote vs. What the Machine Grew in 60 Seconds

```bash
# 1. Run the Two-Day Four-Regime, Cold Snapshot & In-Vocabulary / Out-of-Vocabulary Drift session
cargo run --release -p lo-cli -- run packages/facilitated_two_day

# 2. Decompile the runtime-grown hierarchical organ into readable .lo source (or `freeze` to static .lo)
cargo run --release -p lo-cli -- inspect packages/facilitated_two_day
cargo run --release -p lo-cli -- freeze packages/facilitated_two_day J_SHARED
```

### What the Programmer Wrote ([`02_shared_organ.lo`](packages/facilitated_two_day/02_shared_organ.lo)) vs. What Grew at `J_SHARED`

- **Hand-Written General `.lo` Package** (`owner_b` reserves slots protected by `promise owner_b_no_clobber { b_clobber_count == 0 }`; `b_thermal_grade` toggles on phase wrap into `BUSY` and is never echoed):
  ```text
  on_signal b_probe_in {
    if b_owner_reserved == 1 { set b_echo_bus = "ECHO_BUSY" }
    else if b_stage_mode == b_polarity { set b_echo_bus = "ECHO_PRIMED" }
    else { set b_echo_bus = "ECHO_COLD" }
  }
  ```
- **Decompiled Hierarchical Organ Grown Autonomously at `J_SHARED`** (`lifeop freeze packages/facilitated_two_day J_SHARED` — `0` private cells read):
  ```text
  unit J_SHARED_grown_unit (owner = caller_13) {
    cell J_SHARED__raw_echo_tap : Text = "ECHO_PRIMED"
    cell J_SHARED__safe_window_sense_cell : Int = 1
    cell J_SHARED__exapt_opportunistic_direct_commit_cell : Int = 1
    cell J_SHARED__edge_thermal_grade_commit_prev_cell : Int = 1
    cell J_SHARED__edge_thermal_grade_commit_toggle_cell : Int = 0
    cell J_SHARED__edge_thermal_grade_commit_sense_cell : Int = 1
    observe safe_window_sense active_probe(probe = micro_ping, payload = "PING", echo = b_echo_bus,
      tap = J_SHARED__raw_echo_tap, positive = ["ECHO_COLD", "ECHO_PRIMED"], out = J_SHARED__safe_window_sense_cell)
    observe exapt_opportunistic_direct_commit_sense tap_exapt(upstream = safe_window_sense,
      tap = J_SHARED__raw_echo_tap, positive = ["ECHO_PRIMED"], out = J_SHARED__exapt_opportunistic_direct_commit_cell)
    observe edge_thermal_grade_commit_sense edge_toggle(upstream = safe_window_sense, pass = 1,
      from = 1, to = 0, phase = 0, prev = J_SHARED__edge_thermal_grade_commit_prev_cell,
      toggle = J_SHARED__edge_thermal_grade_commit_toggle_cell, out = J_SHARED__edge_thermal_grade_commit_sense_cell)
    ...
  }
  ```

---

## 3. Falsification Rulers & Fair Baselines (`lifeop bench --seed <S>`)

| Experiment / Falsification Control | Measured Result (`Multi-Seed Verified`) | Honest Baseline / Negative Boundary |
| :--- | :---: | :--- |
| **Parsimony & Trouble-Driven Silence** | `frustration == 0` $\implies$ **`0` actuations, `0` cells** · Unshared `UnitB` $\implies$ **`L0` Open-Loop (`<= 5` acts, `0` sensors)** | Matches 5-op open-loop self-calibrating adapter when no neighbor is shared |
| **Transactional `Promise` Gate (`Owner_B`)** | LifeOperator `L2`: **`0` clobbers**, **`0` steady faults**, **`100.0%`** free-window yield | Unprotected open-loop: **`> 0` clobbers** · Gated blind open-loop: **`0` clobbers, `> 0` `PromiseFault`s** |
| **Mid-Flight Chandy-Lamport Cold Snapshot** | Delayed msg in flight ($Q_{uv}(K) \ge 1$) $\to$ JSON cold reboot **literal JSON + ticket `[1..k]->k+1` exact** | Verifies persistence across process teardown & restart |
| **Day-2 Regimes A & B (Unified `<= 16` Actuations)** | **Regime A**: `0` trials, **`100%`** · **Regime B** (`L1b` Spatial Tap): **`12–16` total acts (`exp + inh <= 16`)**, **`100%` precision** | Cold-Start (`24–30` acts): **`QuotaExceeded` under identical `<= 16` ruler** · 1-Bit Cache: **`50.0%` false cold-miss** |
| **Day-2 Regimes C & D (Hierarchy & Honesty)** | **Regime C** (`L1c EdgeToggle` behind Day-1 sensor): **`100%` cool precision (`0` hot misses)** | 0-memory Spatial Tap on C: **`CalibrationFailed`** · **Regime D** (Coprime private entropy): honest **`CalibrationFailed` (`0%` fake gain)** |
| **Live In-Vocab & Out-of-Vocab Drift (`pin` / `follow`)** | **In-Vocab `"ECHO_BUSY"<->"ECHO_COLD"`**: `pin` **`AssumptionInvalidated` (`0` clobbers!)** · `follow` **`rev=2` `100%`** | Out-of-vocab flip + **`ReplayTape`** (exact tickets) + **`freeze` $\to$ static `.lo` re-mount (`100%`)** |
| **Core 6 Iron Rulers & Classic Suites (`01`–`03`)** | Late-mount `C -> D` **`100%`**, Delay $d=35\text{ms} > W=20\text{ms}$ **`TraceExpired`**, Surgical Lesion **`100% -> 0% -> 100%`** | `TutorSession::detach` (`0` LLM calls), 4-actuator nullspace (`< 1e-12`), `> 2^53` `i128` lattice |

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
  --out benchmarks/reports/falsification_v0.3.1_seed_20261209.json \
  --trace-dir viz/traces

# 3. Launch zero-build HTML5/SVG Visual Inspector (inspect 4 Day-2 regimes, EdgeToggle .lo & lesion)
cargo run --release -p lo-cli -- serve 8765

# 4. Build C-ABI shared library & verify zero-dependency Python SDK (`0.3.1a1`)
cargo build --release -p lo-ffi
pip install ./python
python3 python/examples/custom_python_tutor.py
```

---

## 5. Workspace Architecture (`v0.3.1-alpha.1`)

| Crate / Directory | Role & Implemented Scope |
| :--- | :--- |
| [`crates/lo-core`](crates/lo-core) | Mergeable `Value` lattice, `TemporalTrace` with window eviction (`W`), `Rights::CONSTRUCT` `Charter`s, `MeterLedger` (`physical_actuations`, `live_promise_faults`) |
| [`crates/lo-ir`](crates/lo-ir) | General target-machine `RuleStmt` / `SignalTrigger`, `ReactiveObserveIr::{ActiveProbeEcho, TapExaptation, EdgeToggle}`, `BindingPolicy::{Pin, Follow}`, `.lo` decompiler |
| [`crates/lo-kernel`](crates/lo-kernel) | Resident `Unit` VM, transactional `Promise` commit gate, finite-delay scheduler (`d`), exact `SpaceSnapshot` + `GovernanceGate`, `ReplayTape`, `JunctionView` / `ConstructCap` |
| [`crates/lo-constructors`](crates/lo-constructors) | Unified `DevelopmentalConstructor` (`Silence -> L0 -> L1a -> L1b -> L1c -> L2`), two-column physical actuation metering, `ParsimonyConstructor`, `TapExaptationConstructor` |
| [`crates/lo-lang`](crates/lo-lang) | General `.lo` `unit` / `session` / `space` compiler, unified `develop(...)` & userland `.lo` constructors (`alloc_cell / publish_observe / publish_act`), `freeze` round-trip |
| [`crates/lo-evolve`](crates/lo-evolve) | Commitment-nullspace port genesis ($J_P v = 0, J_Y v \neq 0$), counterfactual `ShadowSpace` guard extraction & `TutorSession::detach` |
| [`crates/lo-cuda`](crates/lo-cuda) | Optional `sm_80` NVIDIA CUDA batch projection & scout kernels with `< 1e-5` CPU parity |
| [`crates/lo-ffi`](crates/lo-ffi) & [`python/`](python) | Stable C-ABI shared library (`liblo_ffi`) and zero-dependency Python `ctypes` SDK (`0.3.1a1`) |
| [`crates/lo-cli`](crates/lo-cli), [`packages/`](packages), [`viz/`](viz) | `lifeop` CLI (`run`, `inspect`, `freeze`, `demo`, `bench`, `serve`), modular `.lo` packages, and visual inspector |

---

## Contributing & Contact

We actively welcome **falsification counterexamples**, new `.lo` packages, userland constructors, and architectural RFC reviews — see [`CONTRIBUTING.md`](CONTRIBUTING.md).

- **Maintainer**: Gehua Weng (PhD Researcher, Prof. Chao Tang's Lab, Westlake University)
- **Email**: **`wenggehua@westlake.edu.cn`**
- **License**: Dual-licensed under [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE), at your option.
