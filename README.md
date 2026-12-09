# LifeOperator

**An Experimental Self-Constructing Runtime for Promise-Preserving, Evolving Programs (`v0.2.0-alpha` Research Preview)**

[![License: MIT OR Apache-2.0](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-teal.svg)](LICENSE-MIT)
[![Status: Research Preview v0.2.0-alpha](https://img.shields.io/badge/status-research%20preview%20v0.2-blue.svg)](docs/non_claims.md)
[![Stack: Rust + Exact i128 + Optional CUDA + Python FFI](https://img.shields.io/badge/stack-Rust%20%7C%20CUDA%20%7C%20Python%20FFI-orange.svg)](ARCHITECTURE.md)

**Author & Contact**: Gehua Weng (Westlake University, Tang Lab) · **`wenggehua@westlake.edu.cn`**

[English](README.md) · [简体中文](README.zh-CN.md) · [Vision](VISION.md) · [Architecture & Math](ARCHITECTURE.md) · [Related Work](docs/related_work.md) · [Explicit Non-Claims](docs/non_claims.md) · [Roadmap](ROADMAP.md)

---

## Core Thesis

In conventional software, interfaces freeze at compile time: when **Unit A** and **Unit B** meet in production without pre-agreed adapter glue — and **Unit B** hides critical state behind an encapsulated representation whose passive status always reads `"IDLE"` — a later **Unit C** cannot reliably coordinate them unless a human engineer inspects **Unit B**'s private internals and hand-writes a brittle adapter. Meanwhile, keeping an LLM agent permanently in the loop burns `~10^5` operations on routine calls without ever consolidating experience into fast, verifiable circuits.

**LifeOperator (`v0.2.0-alpha`)** is an experimental Rust runtime built around one unifying runtime entity — the **`Unit`** — where human-mounted `.lo` packages and circuits autonomously grown at contact junctions (`Junction`s) are the **exact same first-class runtime object**:

1. **Zero-Omniscience Junction Growth & Active-Probe Sense Organs (`lo-kernel` + `lo-constructors`)**: Constructors never receive `&mut Space` or inspect a neighbor's private cells/code. Operating strictly through a locality-enforced **`JunctionView` + `ConstructCap`** over non-expired `TemporalTrace` windows ($d \le W$), a junction can turn an authorized micro-action (`UnitA::micro_ping`) + delayed echo into a **new sense organ** (`ReactiveObserveIr::ActiveProbeEcho`), allocate local memory, ground it against external consequences (`EffectContract`), and publish a closed-loop **`Unit`** while preserving upstream dynamic **`ResponsivenessPromise`s**.
2. **Cross-Scale Recursive Inheritance & Semantic Calibration (`lo-lang`)**: Late-mounted packages (`03_consumer_c.lo` $\to$ `04_downstream_d.lo`) bind by public `EffectContract` in one declarative block, export higher-order `Unit`s for downstream callers, and survive partner swaps where private `0/1` encodings are inverted (`02_unit_b_inverted.lo`) with **zero consumer code edits**.
3. **Algebraic Commitment-Nullspace (`> 2^53` `i128`) & Ownership-Enforced Tutor Detachment (`lo-evolve`)**: Preserves differentiable/exact-integer invariants ($J_P v = 0, J_Y v \neq 0$) and distills counterfactual `ShadowSpace` exploration into guarded `CrystallizedTree` fast paths before consuming the `TutorSession` by value (`0` steady-state Tutor calls).

---

## See It in 60 Seconds: Four Independent `.lo` Packages, One Grown Circuit, One Surgical Lesion

Run the flagship multi-package encounter session directly (no Rust recompile required to edit `.lo` files):

```bash
cargo run --release -p lo-cli -- run packages/flagship_emergence
```

### Exact Growth Locus at `J_AB` vs. Single-Line Invocation in Late-Mounted `03_consumer_c.lo`

1. **[`01_unit_a.lo`](packages/flagship_emergence/01_unit_a.lo)** (`UnitA`): Adjustable rate source with dynamic `ResponsivenessPromise` (`owner_a` can vary `a_target_rate` at any time) and bounded `micro_ping` (`max_safe_rate = 85.0`).
2. **[`02_unit_b.lo`](packages/flagship_emergence/02_unit_b.lo)** (`UnitB`): Encapsulates `private cell b_hidden_armed : Int = 0`; passive `b_public_status` is **`"IDLE"` in both armed and unarmed states**. Blind calls fail (`0.0%` on unarmed trials).
3. **What Grows Inside Contact Junction `J_AB`** (strictly via `JunctionView` + `ConstructCap`, `0` private cells read):
   ```text
   alloc_cell J_AB::ready_sense_cell : Int = 0
   observe    ready_sense     = ActiveProbeEcho(UnitA::micro_ping -> b_echo_bus == "ECHO_RESONANCE_HIGH")
   act        reliable_commit = PreconditionFeedbackChain(if !ready_sense => arm_gate(1) then commit_job)
   ```
4. **Exact Declarative Block in Late-Mounted [`03_consumer_c.lo`](packages/flagship_emergence/03_consumer_c.lo)** (mounted *after* `J_AB` grows, then composed by 2nd-order [`04_downstream_d.lo`](packages/flagship_emergence/04_downstream_d.lo)):
   ```text
   unit ConsumerC (owner = owner_c) {
     cell c_batch_verified_count : Int = 0
     act batch_commit_3 (args = ["BATCH_3"], effect_intent = "verified_batch_3_commit",
                         witness = c_batch_verified_count, expected = 3) {
       composite_batch(bind_intent = "verified_gated_commit", batch_len = 3, summary = c_batch_verified_count)
     }
   }
   ```
5. **Surgical Lesion Proof**: Excising *only* `J_AB`'s grown `Unit` (`lesion_junction_unit J_AB (active = false)`) while keeping `UnitA`, `UnitB`, `ConsumerC`, inputs, and budget identical immediately drops `ConsumerC` from **`100.0%` $\to$ `0.0%`**; restoring `J_AB` immediately restores **`100.0%`**.

---

## Six Iron Rulers & Honest Omniscient-Adapter Baseline (`lifeop bench`)

We evaluate `v0.2.0-alpha` against **6 falsification rulers** and an **honest hand-written omniscient adapter baseline** (we never hide steady-state active-sensing costs):

| Falsification Ruler / Control | Measured Result (`seed = 20261209`) | What Would Falsify It |
| :--- | :---: | :--- |
| **1. Late-Mount Cross-Scale Recursion (`A+B → J_AB → C → D`)** | Pre-growth `0.0%` $\to$ `C` **`100.0%`** $\to$ 2nd-order `D` **`100.0%`** | If `C` needed private knowledge or `D` could not compose `C`'s export |
| **2. Physical Finite-Delay Eviction ($d > W$)** | $d=6\text{ms} \le W=25\text{ms}$: **Grows** · $d=35\text{ms} > W=20\text{ms}$: **`TraceExpired`** | If constructors cheated past `TemporalTrace::prune_expired_at` |
| **3. Active Sensing ("Action as Sense Organ")** | Passive `"IDLE"` gain `0.0` $\to$ Active `ready_sense` **`100.0%`** (`1` cell) | If passive reads leaked hidden state without firing `micro_ping` |
| **4. Dynamic `Owner_A` Authority & Downward Pressure** | Post-growth setpoint sweep **`100.0%`** · Overload `95Hz > 85Hz` **Safe Hesitate (`0` corrupt)** | If `J_AB` froze `UnitA` or dropped jobs during `Owner_A` overload |
| **5. Inverted `0/1` Partner Swap ([`02_unit_b_inverted.lo`](packages/flagship_emergence/02_unit_b_inverted.lo))** | Unmodified `ConsumerC` **`100.0%`** · Unanchored witness withheld $\to$ **`CalibrationFailed`** | If `0/1` polarity were hardcoded or semantics guessed without witness |
| **6. Surgical Lesion (`J_AB` Cut vs. Restored)** | Healthy **`100.0%`** $\to$ Cut `J_AB` **`0.0%`** $\to$ Restored **`100.0%`** | If `ConsumerC` succeeded on its own without `J_AB`'s grown `Unit` |

### Honest Cost Comparison: Hand-Written Omniscient Adapter vs. Junction-Grown `Unit`

| Mechanism | Formation Probes | Steady-State Cost / Commit | Private Neighbor Assumptions | Yield After Inverted `0/1` Swap (`0` Edits to `C`) |
| :--- | :---: | :---: | :---: | :---: |
| **Hand-Written Omniscient Adapter** *(hardcodes `arm_gate(1)`, skips ping)* | `0` *(human upfront)* | **`5.0` ops** *(faster steady-state)* | `1` *(coupled to private `1 == armed`)* | **`0.0%`** *(breaks until human rewrite)* |
| **LifeOperator Junction-Grown `Unit` (`J_AB`)** | `14` bounded local probes | **`19.0` ops** *(active pre/post echo verify)* | **`0` private cells read** | **`100.0%`** *(auto-calibrated via external witness)* |

*(All three `v0.1` organism suites — [`01_living_tools`](organisms/01_living_tools/README.md) counterfactual `ShadowSpace` guard extraction & `TutorSession::detach`, [`02_promise_growth`](organisms/02_promise_growth/README.md) 4-actuator optical nullspace & `>2^53` `i128` lattice steering, and [`03_species_ladder`](organisms/03_species_ladder/README.md) — continue to pass 100% alongside the 6 v0.2 rulers.)*

---

## Build, Run & Visual Inspector

Core crates depend **only on `serde` and `serde_json`** (optional `--features cuda` compiles `sm_80` NVIDIA CUDA batch projection & scout kernels).

```bash
# 1. Run all workspace unit, locality, trace-expiry & counterexample tests (add `--features cuda` on Ampere/A100+)
cargo test --workspace

# 2. Execute modular `.lo` packages, partner-swap calibration, and >2^53 exact blueprints
cargo run --release -p lo-cli -- run packages/flagship_emergence
cargo run --release -p lo-cli -- run packages/flagship_emergence/session_inverted_partner.lo
cargo run --release -p lo-cli -- run packages/classic_regressions/exact_above_2pow53_stride.lo

# 3. Run full 6-ruler + 3-organism falsification benchmark and export visual traces
cargo run --release -p lo-cli -- bench --seed 20261209 \
  --out benchmarks/reports/falsification_v0.2.0_seed_20261209.json \
  --trace-dir viz/traces

# 4. Launch zero-build interactive HTML5/SVG inspector (with live Surgical Lesion & d > W sliders)
cargo run --release -p lo-cli -- serve 8765

# 5. Build C-ABI shared library & verify zero-dependency Python SDK / wheel packaging
cargo build --release -p lo-ffi
pip install ./python
python3 python/examples/custom_python_tutor.py
```

---

## Workspace Architecture (`v0.2.0-alpha`)

| Crate / Directory | Role & Implemented Scope |
| :--- | :--- |
| [`crates/lo-core`](crates/lo-core) | Mergeable `Value` lattice, RFC-6901 pointers, `TemporalTrace` with physical window eviction (`W`), `Rights::CONSTRUCT` `Charter`s |
| [`crates/lo-ir`](crates/lo-ir) | Dual-number `OpGraph`, exact `i128` evaluator, Jacobi SVD, `CrystallizedTree`, `ReactiveObserveIr` & `ClosedLoopActionIr` |
| [`crates/lo-kernel`](crates/lo-kernel) | First-class resident `Unit`, finite-delay message scheduler (`d`), `ResponsivenessPromise`, surgical lesion, non-omniscient `JunctionView` / `ConstructCap` |
| [`crates/lo-constructors`](crates/lo-constructors) | Zero-omniscience `ActiveObserverConstructor` ("action as sensor"), `ActionChainConstructor`, semantic calibration & nullspace/shadow bridges |
| [`crates/lo-lang`](crates/lo-lang) | Modular `.lo` `unit` package loader, live encounter `session` runner, and declarative `space` blueprint compiler |
| [`crates/lo-evolve`](crates/lo-evolve) | Autonomous `Promise` nullspace port genesis ($J_P v = 0, J_Y v \neq 0$), counterfactual `ShadowSpace` guard extraction & ownership `TutorSession::detach` |
| [`crates/lo-cuda`](crates/lo-cuda) | Optional `sm_80` NVIDIA CUDA batch projection & scout kernels with `< 1e-5` CPU parity |
| [`crates/lo-ffi`](crates/lo-ffi) & [`python/`](python) | Stable C-ABI shared library (`liblo_ffi`) and zero-dependency `pip`-installable Python `ctypes` SDK (`0.2.0a1`) |
| [`crates/lo-cli`](crates/lo-cli), [`packages/`](packages), [`viz/`](viz) | `lifeop` CLI (`run`, `session`, `demo`, `bench`, `serve`), modular `.lo` packages, and interactive visual inspector |

---

## Contributing & Contact

We actively welcome **falsification counterexamples** (inputs, delay schedules, or partner encodings that break a ruler), new `.lo` `Unit` packages, and architectural RFC reviews — see [`CONTRIBUTING.md`](CONTRIBUTING.md).

- **Maintainer**: Gehua Weng (PhD Researcher, Prof. Chao Tang's Lab, Westlake University)
- **Email**: **`wenggehua@westlake.edu.cn`**
- **License**: Dual-licensed under [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE), at your option.
