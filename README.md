# LifeOperator

**An Experimental Living Virtual Machine & Governed Target Runtime (`v0.3.2-alpha.1`)**

> **Observations and guarded actions grown when two `.lo` programs interact online can be persisted, audited, frozen back into plain `.lo` source, and invoked directly by later, independently written programs.**

[![License: MIT OR Apache-2.0](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-teal.svg)](LICENSE-MIT)
[![Status: Research Preview v0.3.2-alpha.1](https://img.shields.io/badge/status-research%20preview%20v0.3.2-blue.svg)](docs/non_claims.md)
[![Stack: Rust + Exact i128 + Optional CUDA + Python FFI](https://img.shields.io/badge/stack-Rust%20%7C%20CUDA%20%7C%20Python%20FFI-orange.svg)](ARCHITECTURE.md)

**Author & Contact**: Gehua Weng (Westlake University, Tang Lab) · **`wenggehua@westlake.edu.cn`**

[15-Min `.lo` Quickstart](docs/quickstart_first_lo_program.md) · [Architecture & Math](ARCHITECTURE.md) · [Vision](VISION.md) · [Explicit Non-Claims](docs/non_claims.md) · [Contribute & Out-of-Tree Guide](CONTRIBUTING.md) · [Governance](GOVERNANCE.md) · [Roadmap](ROADMAP.md)

---

## 1. See It in 60 Seconds: What Grew Yesterday Shields a Stranger's Program Today

```bash
# 1. Run the Two-Day 4-Regime, Guest Follower & Live Drift Governance session
cargo run --release -p lo-cli -- run packages/facilitated_two_day

# 2. Freeze the runtime-grown organ at J_SHARED into plain, Git-reviewable .lo source
cargo run --release -p lo-cli -- freeze packages/facilitated_two_day J_SHARED --out target/frozen_j_shared.lo
```

1. **Day 1 (1-Bit Safety + Rich Intermediate Echo)**: `Day1Worker` only needs a binary answer (*"is this shared bus window safe right now?"*). At `J_SHARED`, `develop(intent = "safe_shared_commit")` grows an active-probe organ (`safe_window_sense`) that returns `0/1` to callers **while preserving the richer raw echo in an intermediate tap cell (`J_SHARED__raw_echo_tap`)**.
2. **Day 2 (Facilitated Variation — `12–16` vs. `22–30` Physical Actuations Across Seeds `0–63`)**: A new router needs to separate two states (`PRIMED` vs. `COLD`) that Day 1 merged together. Tapping yesterday's `raw_echo_tap` (`L1b`) finishes in **`12–16` total physical actuations** across all 64 seeds `0–63`, whereas running the **exact same constructor from Cold-Start requires `22–30` physical actuations** (`QuotaExceeded` under the `16`-actuation ceiling).
3. **Day 3 (A Stranger's Program — [`07_independent_follower.lo`](packages/facilitated_two_day/07_independent_follower.lo))**: An independent `.lo` unit knowing **only** the public intent `"opportunistic_direct_commit"` mounts into a **zero-constructor static session** alongside `target/frozen_j_shared.lo` ([Step 4 of the Quickstart](docs/quickstart_first_lo_program.md)):
   - **With `frozen_j_shared.lo` mounted**: On a `COLD` slot, the grown organ pre-checks `"ECHO_COLD"` and **brakes before touching the device** (`b_day2_witness == "NONE"`, `reader_orders_completed == 0`), then commits cleanly on `PRIMED` (`reader_orders_completed == 1`, `b_clobber_count == 0`).
   - **Remove `frozen_j_shared.lo`**: `IndependentFollower` blindly hits the cold device, leaving `b_day2_witness == "COLD_MISS"` and failing `assert_cell_eq(b_day2_witness, "NONE")` immediately.

```text
// Decompiled by `lifeop freeze packages/facilitated_two_day J_SHARED` (0 private cells read):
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

## 2. Three Kernel-Enforced Rules ("Rigid Bone + Living Joints")

1. **Deterministic `.lo` Iron Bone by Default; Trouble-Driven Growth Only at Authorized Junctions**:
   - `.lo` `Unit`s compile to a domain-agnostic target-machine IR (`RuleStmt::{SetCell, EmitDelayed, If, HesitateIf, InvokeBound, Repeat}`, `SignalTrigger`, exact `i128` + dual-number `OpGraph` — **`0` application-specific opcodes**). When `frustration_count == 0`, constructors execute **`0` physical actuations and allocate `0` cells**.
   - Constructors receive only `&JunctionView` and `&mut ConstructCap<'_>` with compile-time opaque linear **`ShadowTrialToken`** checkpoints (`0` private-cell reads) and a **host-locked pre-execution physical actuation ceiling** (`open_construct_cap_with_actuation_limit`: `0` remaining budget emits `0` physical actuations, and external Rust constructors can only tighten — never raise or clear — the ceiling).
2. **Transactional OS `Promise` Commit Gate (*TxOS* / *Speculator* Model) + `replay` · `pin` · `follow` · `freeze`**:
   - **Atomic `0`-Clobber `Promise` Trap**: If any live invocation trips a co-resident owner's pinned `Promise` — even under an adversarial **in-vocabulary echo swap** (`"ECHO_BUSY" <-> "ECHO_COLD"`) — `lo-kernel` **aborts and rolls back `FiberState` before commit (`0` state corruption on co-resident owners)** and increments `meter.live_promise_faults`.
   - **Predictable Control**: **`pin`** locks an exact revision and raises `ActReceipt::AssumptionInvalidated` on drift (`0` silent wrong commits); **`follow`** safely brakes/faults (`0` clobbers) and records `frustration_count` so an explicit `develop(...)` pass can calibrate `rev + 1` in `ShadowSpace`; **`SpaceSnapshot`** (`save_snapshot_json` / `load_snapshot_json`) restores mid-flight delayed messages ($Q_{uv}(K)$) and exact `GovernanceGate` ticket sequences (`[1..k] -> k+1`) into a fresh in-process `Space`.
3. **One Bit of Memory, Two Different Clocks (Regime C vs. Open Constructor Challenge #1)**:
   - Both **Regime C** (`b_thermal_grade`) and **Regime D** (`b_entropy_bit`) require just **1 bit of local memory**, yet wire that bit to different events: Regime C flips when `safe_window_sense` transitions (`1 -> 0`), which built-in `DevelopmentalConstructor` (`L1c EdgeToggle`) discovers at `100%` precision; Regime D flips on every `b_slot_in` bus tick (`100%` solvable by a public `b_slot_in`-clocked flip-flop, while sensor-edge `develop(...)` honestly returns `CalibrationFailed`). Discovering *which* public wire at a multi-wire junction should clock local memory is [**Open Constructor Challenge #1**](CONTRIBUTING.md).

---

## 3. Falsification Rulers & Matched Baselines (`lifeop bench --seed <S>`)

| Experiment / Falsification Control | Measured Result (`Seeds 0–63 Verified`) | Honest Baseline / Boundary Control |
| :--- | :---: | :--- |
| **Parsimony & Host-Locked Actuation Gate** | `frustration == 0` $\implies$ **`0` acts, `0` cells** · `0`-budget probe $\implies$ **`0` physical acts** · Unshared $\implies$ **`L0` (`4–6` acts, `0` cells)** | Host-installed `hard_actuation_ceiling` cannot be widened or cleared by custom Rust constructors |
| **Transactional `Promise` Gate (`Owner_B`)** | LifeOperator `L2`: **`0` clobbers**, **`0` steady faults**, **`100.0%`** free-window yield | Unprotected open-loop: **`> 0` clobbers** · Gated blind open-loop: **`0` clobbers, `> 0` `PromiseFault`s** |
| **Mid-Flight Cold JSON `SpaceSnapshot`** | Delayed msg in flight ($Q_{uv}(K) \ge 1$) $\to$ fresh `Space::load_snapshot_json` **literal JSON + ticket `[1..k]->k+1` exact** | Verifies in-process cold JSON serialization/deserialization parity |
| **Day-2 Regimes A & B (Seeds `0–63`, Budget `16`)** | **Regime A**: `0` trials, **`100%`** · **Regime B** (`L1b` Spatial Tap): **`12–16` total acts (`exp + inh <= 16`)**, **`100%` precision** | Same constructor from Cold-Start requires **`22–30` acts** (**`QuotaExceeded` at `<= 16`**) · 1-Bit Cache: **`50.0%` false miss** |
| **Day-2 Regimes C & D (Clock-Wiring Boundary)** | **Regime C** (`L1c` sensor-edge `EdgeToggle`): **`100%` cool precision (`0` hot misses)** | Spatial Tap on C: **`CalibrationFailed`** · **Regime D**: sensor-edge `develop` refuses (**`CalibrationFailed`**) vs. public `b_slot_in`-clocked 1-bit flip-flop **`100%`** (*Challenge #1*) |
| **Live In-Vocab & Out-of-Vocab Drift (`pin` / `follow`)** | **In-Vocab `"ECHO_BUSY"<->"ECHO_COLD"`**: `pin` **`AssumptionInvalidated` (`0` clobbers)** · `follow` + `develop` $\to$ **`rev=2` `100%`** | Out-of-vocab polarity flip + **`ReplayTape`** + **`lifeop freeze` static `.lo` re-mount (`NONE` vs `COLD_MISS`)** |
| **Core 6 Iron Rulers & Classic Suites (`01`–`03`)** | Late-mount `C -> D` **`100%`**, Delay $d=35\text{ms} > W=20\text{ms}$ **`TraceExpired`**, Surgical Lesion **`100% -> 0% -> 100%`** | `TutorSession::detach` (`0` LLM calls), 4-actuator nullspace (`< 1e-12`), `> 2^53` `i128` lattice |

---

## 4. Build, Test, Visual Inspector & Python SDK

Requires Rust stable (`1.78+`). Core crates depend **only on `serde` and `serde_json`** (optional `--features cuda` compiles `sm_80` NVIDIA CUDA batch kernels).

```bash
# 1. Full workspace unit tests (opaque ShadowTrialToken, host-locked 0-budget gate, freeze round-trip)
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
| **Ring 0** | [`crates/lo-core`](crates/lo-core), [`crates/lo-ir`](crates/lo-ir), [`crates/lo-kernel`](crates/lo-kernel) | Domain-agnostic target-machine IR, transactional `Promise` commit gate, opaque `ShadowTrialToken`, host-locked `hard_actuation_ceiling`, `SpaceSnapshot`, `ReplayTape`, `.lo` decompiler |
| **Ring 1** | [`crates/lo-constructors`](crates/lo-constructors), [`crates/lo-evolve`](crates/lo-evolve), [`crates/lo-lang`](crates/lo-lang), [`crates/lo-cuda`](crates/lo-cuda), [`crates/lo-ffi`](crates/lo-ffi), [`python/`](python) | Unified `DevelopmentalConstructor` (`Silence -> L0 -> L1a -> L1b -> L1c -> L2`), kernel-gated `SynthesisBudget`, SVD/`i128` nullspace genesis, `.lo` compiler, CUDA `sm_80`, Python SDK (`0.3.2a1`) |
| **Ring 2** | [`packages/`](packages), [`organisms/`](organisms), [`crates/lo-cli`](crates/lo-cli), [`viz/`](viz), [`docs/`](docs) | Modular `.lo` unit ecosystems (`facilitated_two_day`, `flagship_emergence`), `lifeop` CLI (`run`, `inspect`, `freeze`, `demo`, `bench`, `serve`), visual inspector, and tutorials |

---

## 6. Build & Participate Across Disciplines (With or Without a Core Pull Request)

You do **not** need to open a Rust Pull Request against `main` to build on or contribute to LifeOperator:

- **Out-of-Tree `.lo` Packages, Rust Constructors & Python Tutors (Zero Core PR Needed)**:
  - Publish standalone `.lo` `Unit` ecosystems or `lifeop freeze`-exported organs in **your own repository** and mount them via `lifeop run`.
  - Depend on `lo-kernel` + `lo-constructors` in **your own Cargo crate** to implement and benchmark custom `LocalConstructorUnit` algorithms (such as solving **Open Constructor Challenge #1**), or embed `liblo_ffi` / [`python/lifeoperator`](python/lifeoperator) in your own ML/robotics stack and cite [`CITATION.cff`](CITATION.cff).
- **Zero-Git Cross-Disciplinary Dialogue (Biology, Neuroscience, Control, OS/PL)**:
  - Share critiques, biological counterexamples, or testable predictions via **GitHub Discussions**, [**Interdisciplinary Idea Issues**](.github/ISSUE_TEMPLATE/04_interdisciplinary_idea.md), [**Falsification Counterexamples**](.github/ISSUE_TEMPLATE/03_falsification_counterexample.md), or direct academic email (**`wenggehua@westlake.edu.cn`**) — **no Rust required**.
- **Managed Core Contributions**:
  - Upstream PRs follow our Three-Ring stability model ([`GOVERNANCE.md`](GOVERNANCE.md)), [`CODE_OF_CONDUCT.md`](CODE_OF_CONDUCT.md), [`SECURITY.md`](SECURITY.md), and **DCO 1.1 (`Signed-off-by`) + `MIT OR Apache-2.0` inbound=outbound** declarations — see [**`CONTRIBUTING.md`**](CONTRIBUTING.md).

- **Lead Author & Maintainer**: Gehua Weng (PhD Researcher, Prof. Chao Tang's Lab, Westlake University) · **`wenggehua@westlake.edu.cn`**
- **License**: Dual-licensed under [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE), at your option.
