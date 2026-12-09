# LifeOperator

**A General-Purpose Living Target Machine & Governed Runtime: Rigid `.lo` Modules by Default, Trouble-Driven Circuit Growth at Authorized Junctions (`v0.3.2-alpha.1`)**

[![License: MIT OR Apache-2.0](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-teal.svg)](LICENSE-MIT)
[![Status: Research Preview v0.3.2-alpha.1](https://img.shields.io/badge/status-research%20preview%20v0.3.2-blue.svg)](docs/non_claims.md)
[![Stack: Rust + Exact i128 + Optional CUDA + Python FFI](https://img.shields.io/badge/stack-Rust%20%7C%20CUDA%20%7C%20Python%20FFI-orange.svg)](ARCHITECTURE.md)

**Author & Contact**: Gehua Weng (Westlake University, Tang Lab) · **`wenggehua@westlake.edu.cn`**

[15-Min `.lo` Quickstart](docs/quickstart_first_lo_program.md) · [Architecture & Math](ARCHITECTURE.md) · [Vision](VISION.md) · [Explicit Non-Claims](docs/non_claims.md) · [Contribute Across Disciplines](CONTRIBUTING.md) · [Governance](GOVERNANCE.md) · [Roadmap](ROADMAP.md)

---

## 1. The Problem & What LifeOperator Actually Runs ("Rigid Bone + Living Joints")

Nobody wants a workstation or production service whose code silently mutates behind the programmer's back. Yet freezing every module boundary at compile time forces humans to hand-author brittle glue whenever encapsulated components meet or drift — while pure LLM agent loops burn `~10^5` tokens per routine call without ever consolidating fast, auditable structure.

**LifeOperator (`v0.3.2-alpha.1`)** is a user-space **living target machine and governed runtime** (at the layer of BEAM/Erlang, JVM/Graal, or WASM Component runtimes) built around three kernel-enforced rules:

1. **Deterministic `.lo` Iron Bone by Default; Growth Only at Troubled Junctions**:
   - Human-written `.lo` `Unit`s compile to a **domain-agnostic target-machine IR** (`RuleStmt::{SetCell, EmitDelayed, If, HesitateIf, InvokeBound, Repeat}`, `SignalTrigger`, exact `i128` + dual-number `OpGraph` — **`0` application-specific opcodes in `lo-ir` or `lo-kernel`**). When `frustration_count == 0`, constructors execute **`0` physical actuations and allocate `0` cells**.
   - When real boundary trouble occurs, `develop(intent = "...")` (`DevelopmentalConstructor`) explores strictly through a non-omniscient `&JunctionView` and `&mut ConstructCap<'_>` using compile-time opaque linear **`ShadowTrialToken`** checkpoints (`0` private-cell reads) under a **kernel-enforced pre-execution physical actuation ceiling** (`0` remaining budget emits `0` physical actuations).
2. **Transactional OS `Promise` Commit Gate (*TxOS* / *Speculator* Model) + `replay` · `pin` · `follow` · `freeze`**:
   - **Atomic `0`-Clobber `Promise` Trap**: If any live invocation trips a co-resident owner's pinned `Promise` — even under an adversarial **in-vocabulary echo swap** (`"ECHO_BUSY" <-> "ECHO_COLD"`) — `lo-kernel` **aborts and rolls back `FiberState` before commit (`0` state corruption on co-resident owners)**, increments `meter.live_promise_faults`, and pre-gates `SideEffectClass::Irreversible` devices.
   - **Predictable Developer Control**: **`pin`** locks an exact revision and raises `ActReceipt::AssumptionInvalidated` on drift (`0` silent wrong commits); **`follow`** safely brakes/faults (`0` clobbers) and records `frustration_count` so an explicit `develop(...)` pass can calibrate `rev + 1` in `ShadowSpace`; **`SpaceSnapshot`** (`save_snapshot_json` / `load_snapshot_json`) restores mid-flight delayed messages ($Q_{uv}(K)$) and exact `GovernanceGate` ticket sequences (`[1..k] -> k+1`) into a fresh cold `Space`; **`lifeop freeze`** decompiles any grown organ into static, Git-reviewable `.lo` source.
3. **Facilitated Variation Across Days ($\text{Action} \to \text{Sense Organ} \to \text{Internal State Model}$)**:
   - Solving Day 1's 1-bit shared-bus safety contract grows an active-probe organ (`safe_window_sense`) + intermediate `raw_echo_tap`. On Day 2, the **same** `develop(intent = "...")` call automatically selects **Regime A** (`0`-trial direct reuse), **Regime B** (`L1b` spatial tap in **`12–16`** total physical actuations vs. **`22–25`** required from Cold-Start!), **Regime C** (`L1c` 1-bit `EdgeToggle` flip-flop behind yesterday's sensor when instantaneous echoes carry `0` bits), or **Regime D** (honest `CalibrationFailed` refusal when a period-2 target flips mid-cycle with `0` sensor edges).

---

## 2. Try It in 60 Seconds: Human `.lo` Code vs. What Grew at `J_SHARED`

```bash
# 1. Execute the Two-Day 4-Regime, Guest Follower & Live Drift Governance session
cargo run --release -p lo-cli -- run packages/facilitated_two_day

# 2. Decompile the grown organ to readable .lo (or freeze it into a standalone static .lo unit!)
cargo run --release -p lo-cli -- inspect packages/facilitated_two_day
cargo run --release -p lo-cli -- freeze packages/facilitated_two_day J_SHARED --out target/frozen_j_shared.lo
```

- **What a Late-Arriving Guest Developer Writes ([`07_independent_follower.lo`](packages/facilitated_two_day/07_independent_follower.lo))** — knowing **only** `"opportunistic_direct_commit"` (`0` knowledge of `PulseSource` or `SharedOrgan`), safely completing `0 -> 0 -> 1` orders across `BUSY -> COLD -> PRIMED`:
  ```text
  unit IndependentFollower (owner = guest_reader) {
    cell reader_orders_completed : Int = 0
    cell reader_last_status : Text = "IDLE"
    act try_order (args = ["GUEST_ORDER"], effect_intent = "guest_reader_order_done",
                   witness = reader_last_status, expected = "ORDER_COMPLETED") {
      set reader_last_status = "SKIPPED"
      invoke follow("opportunistic_direct_commit", arg)
      set reader_orders_completed = reader_orders_completed + 1
      set reader_last_status = "ORDER_COMPLETED"
    }
  }
  ```
- **What `develop(...)` Grew & `lifeop freeze` Decompiled at `J_SHARED`** (`0` private cells read; re-mountable with constructors disabled):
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

> New to `.lo`? Follow [**Your First 15 Minutes on LifeOperator**](docs/quickstart_first_lo_program.md) to write a guest unit, author a pure-`.lo` userland constructor, and re-mount a frozen organ.

---

## 3. Falsification Rulers & Matched Baselines (`lifeop bench --seed <S>`)

| Experiment / Falsification Control | Measured Result (`Multi-Seed Verified`) | Honest Baseline / Boundary Control |
| :--- | :---: | :--- |
| **Parsimony & Pre-Execution Actuation Gate** | `frustration == 0` $\implies$ **`0` acts, `0` cells** · `0`-budget probe $\implies$ **`0` physical acts** · Unshared $\implies$ **`L0` (`4–6` acts, `0` cells)** | Kernel blocks base `ActPort` execution *before* firing once ceiling is reached |
| **Transactional `Promise` Gate (`Owner_B`)** | LifeOperator `L2`: **`0` clobbers**, **`0` steady faults**, **`100.0%`** free-window yield | Unprotected open-loop: **`> 0` clobbers** · Gated blind open-loop: **`0` clobbers, `> 0` `PromiseFault`s** |
| **Mid-Flight Cold JSON `SpaceSnapshot`** | Delayed msg in flight ($Q_{uv}(K) \ge 1$) $\to$ fresh `Space::load_snapshot_json` **literal JSON + ticket `[1..k]->k+1` exact** | Verifies in-process cold JSON serialization/deserialization parity |
| **Day-2 Regimes A & B (Unified `<= 16` Actuations)** | **Regime A**: `0` trials, **`100%`** · **Regime B** (`L1b` Spatial Tap): **`12–16` total acts (`exp + inh <= 16`)**, **`100%` precision** | Cold-Start requires **`22–25` acts** (**`QuotaExceeded` at `<= 16`**) · 1-Bit Cache: **`50.0%` false cold-miss** |
| **Day-2 Regimes C & D (Hierarchy & Grammar Boundary)** | **Regime C** (`L1c EdgeToggle`): **`100%` cool precision (`0` hot misses)** | Spatial Tap on C: **`CalibrationFailed`** · **Regime D**: sensor-edge `develop` refuses (**`CalibrationFailed`**) while public `b_slot_in`-clocked 1-bit flip-flop hits **`100%`** (*Open Challenge #1*) |
| **Live In-Vocab & Out-of-Vocab Drift (`pin` / `follow`)** | **In-Vocab `"ECHO_BUSY"<->"ECHO_COLD"`**: `pin` **`AssumptionInvalidated` (`0` clobbers)** · `follow` + `develop` $\to$ **`rev=2` `100%`** | Out-of-vocab polarity flip + **`ReplayTape`** + **`lifeop freeze` static `.lo` re-mount (`100%`)** |
| **Core 6 Iron Rulers & Classic Suites (`01`–`03`)** | Late-mount `C -> D` **`100%`**, Delay $d=35\text{ms} > W=20\text{ms}$ **`TraceExpired`**, Surgical Lesion **`100% -> 0% -> 100%`** | `TutorSession::detach` (`0` LLM calls), 4-actuator nullspace (`< 1e-12`), `> 2^53` `i128` lattice |

---

## 4. Build, Test, Visual Inspector & Python SDK

Core Rust crates depend **only on `serde` and `serde_json`** (optional `--features cuda` compiles `sm_80` NVIDIA CUDA batch projection & scout kernels).

```bash
# 1. Full workspace unit tests (opaque ShadowTrialToken, 0-budget hard gate, freeze round-trip)
cargo test --workspace

# 2. Run multi-seed quantitative falsification benchmark & export visual traces
cargo run --release -p lo-cli -- bench --seed 20261209 \
  --out benchmarks/reports/falsification_v0.3.2_seed_20261209.json \
  --trace-dir viz/traces

# 3. Launch zero-build HTML5/SVG Visual Inspector at http://127.0.0.1:8765
cargo run --release -p lo-cli -- serve 8765

# 4. Build C-ABI shared library & run zero-dependency Python Tutor SDK (`0.3.2a1`)
cargo build --release -p lo-ffi
pip install ./python
python3 python/examples/custom_python_tutor.py
```

---

## 5. Workspace Architecture (`v0.3.2-alpha.1` — Three Governance Rings)

| Ring | Crate / Directory | Role & Enforced Boundaries |
| :---: | :--- | :--- |
| **Ring 0** | [`crates/lo-core`](crates/lo-core), [`crates/lo-ir`](crates/lo-ir), [`crates/lo-kernel`](crates/lo-kernel) | Domain-agnostic target-machine IR, transactional `Promise` commit gate, opaque `ShadowTrialToken`, pre-execution `active_actuation_ceiling`, `SpaceSnapshot`, `ReplayTape`, `.lo` decompiler |
| **Ring 1** | [`crates/lo-constructors`](crates/lo-constructors), [`crates/lo-evolve`](crates/lo-evolve), [`crates/lo-lang`](crates/lo-lang), [`crates/lo-cuda`](crates/lo-cuda), [`crates/lo-ffi`](crates/lo-ffi), [`python/`](python) | Unified `DevelopmentalConstructor` (`Silence -> L0 -> L1a -> L1b -> L1c -> L2`), kernel-gated `SynthesisBudget`, SVD/`i128` nullspace genesis, `.lo` compiler, CUDA `sm_80`, Python SDK (`0.3.2a1`) |
| **Ring 2** | [`packages/`](packages), [`organisms/`](organisms), [`crates/lo-cli`](crates/lo-cli), [`viz/`](viz), [`docs/`](docs) | Modular `.lo` unit ecosystems (`facilitated_two_day`, `flagship_emergence`), `lifeop` CLI (`run`, `inspect`, `freeze`, `demo`, `bench`, `serve`), visual inspector, and tutorials |

---

## 6. Open Invitation to Contributors Across All Disciplines

LifeOperator is built in the open to welcome **both sharp academic falsification and hands-on open-source engineering** across disciplines:

- **Systems, OS, Security & PL Engineers**: Try to break `ShadowTrialToken`, `active_actuation_ceiling`, transactional `Promise` rollback, or `pin / follow / freeze` invariants.
- **Evolutionary/Developmental Biologists, Neuroscientists & Control Theorists**: Propose falsifiable hypotheses, biological critiques, or `.lo` organisms via [**Interdisciplinary Idea Issues**](.github/ISSUE_TEMPLATE/04_interdisciplinary_idea.md) — **no Rust required**.
- **Constructor & ML Builders**: Tackle **Open Constructor Challenge #1** (non-omniscient multi-wire clock-source discovery on Regime D within `<= 36` physical actuations) or connect new external Tutors via [`python/`](python/).

To keep the repository welcoming *and* coherent, contributions are managed under our Three-Ring stability model ([`GOVERNANCE.md`](GOVERNANCE.md)), [`CODE_OF_CONDUCT.md`](CODE_OF_CONDUCT.md), [`SECURITY.md`](SECURITY.md), and clean **DCO 1.1 (`Signed-off-by`) + `MIT OR Apache-2.0` inbound=outbound** legal declarations — see [**`CONTRIBUTING.md`**](CONTRIBUTING.md) for full details.

- **Lead Author & Maintainer**: Gehua Weng (PhD Researcher, Prof. Chao Tang's Lab, Westlake University)
- **Email**: **`wenggehua@westlake.edu.cn`**
- **License**: Dual-licensed under [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE), at your option.
