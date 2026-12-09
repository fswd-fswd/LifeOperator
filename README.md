# LifeOperator

**An Experimental Runtime for Promise-Preserving, Self-Evolving Programs (`v0.1.0-alpha` Research Preview)**

[![License: MIT OR Apache-2.0](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-teal.svg)](LICENSE-MIT)
[![Status: Research Preview v0.1.0-alpha](https://img.shields.io/badge/status-research%20preview-blue.svg)](docs/non_claims.md)
[![Stack: Rust + Exact i128 + Optional CUDA + Python FFI](https://img.shields.io/badge/stack-Rust%20%7C%20CUDA%20%7C%20Python%20FFI-orange.svg)](ARCHITECTURE.md)

**Author & Contact**: Gehua Weng (Westlake University, Tang Lab) · **`wenggehua@westlake.edu.cn`**

[English](README.md) · [简体中文](README.zh-CN.md) · [Vision](VISION.md) · [Architecture & Math](ARCHITECTURE.md) · [Related Work](docs/related_work.md) · [Explicit Non-Claims](docs/non_claims.md) · [Roadmap](ROADMAP.md)

---

## Core Question

In conventional software, interfaces freeze every degree of freedom at compile time: if **Author A** builds a module and commits to an invariant, and **Author B** couples downstream logic onto that state, **Author C** cannot acquire a new control knob over the live system without human refactoring or risking silent invariant breakage. Meanwhile, keeping an LLM agent permanently in the loop burns `~10^5` operations on recurring routine inputs without ever consolidating experience into fast, verifiable code.

**LifeOperator** (`v0.1.0-alpha`) is an experimental Rust runtime exploring two falsifiable runtime mechanisms:

1. **Runtime-Born Capability Inheritance (`Promise` Nullspace $\to$ First-Class `EmergentPort`)**: Authors declare invariants (`Promise`s) and ordinary downstream `Operator` graphs over a persistent `Space`. The runtime projects live downstream Jacobians onto the commitment nullspace ($J_P v = 0, J_Y v \neq 0$ — with bit-exact `i128` lattice steps for 64-bit integers even above IEEE-754 $2^{53}$), registering a capability-governed **`PortId`** that an independent third party can discover and steer without breaking upstream commitments.
2. **Ownership-Enforced Tutor Detachment (`TutorSession` $\to$ `ShadowSpace` $\to$ `detach`)**: Slow exploratory teachers (`Tutor`s) probe counterfactuals inside an isolated `ShadowSpace` replica to reject spurious correlations, compile guarded `CrystallizedTree` fast paths with `SideExit -> Hesitate` safety brakes, and are **consumed by value (`session.detach`)** so steady-state execution runs with `0` Tutor invocations.

---

## See It in 60 Seconds: Three Independent Authors, One Emergent Port

Run the standalone three-author capability inheritance example directly:

```bash
cargo run -p lo-evolve --example three_author_inheritance
```

```rust
// 1. Author A creates a Space at (x=2.0, y=3.0) and commits `x + y == 5.0` (no control port named!)
space.commit_promise(author_a, "x_plus_y_eq_5", sum_promise, vec![5.0], 1e-9)?;

// 2. Author B mounts an ordinary downstream operator `out = ambient_gain * (x - y)` (ambient_gain = 1.0)
space.register_operator(author_b, "b_diff_operator", Maturity::Rigid, OperatorBody::Graph(b_op), vec![cell_out], vec![])?;

// 3. Runtime scans Space topology autonomously (no hand-passed coordinate list or bespoke consequence graph)
let GenesisDiagnosis::PortsBorn(ports) =
    discover_emergent_ports_from_space(&mut space, fiber, "emergent_handle", 1e-6)? else { unreachable!() };

// 4. Author C receives an attenuated `OBSERVE | WISH` Charter (uninvited callers are denied!)
space.grant_caller_charter(author_a, author_c, Rights::OBSERVE | Rights::WISH, &[])?;
space.steer_emergent_port(author_c, fiber, ports[0], -std::f64::consts::SQRT_2)?;
// Result: (x, y) moves (2.0, 3.0) -> (1.0, 4.0); Author A residual = 0.00e0; Intruder D -> Err(PermissionDenied)
```

### Write & Run Your Own `.lo` Blueprint (No Rust Recompile Needed)

External users can author and execute new `.lo` blueprints directly via `lifeop run`:

```bash
cargo run --release --bin lifeop -- run organisms/02_promise_growth/blueprint.lo
cargo run --release --bin lifeop -- run organisms/03_species_ladder/blueprint.lo
```

Example (`> 2^53` exact 64-bit integer progression where naive `f64` loses odd low bits):
```text
space exact_64bit_handoff_space {
  cell cue_stream : Int = [18000000000000101, 18000000000000104, 18000000000000107]
  cell extrapolated_next : Int = 0

  promise exact_progression(tolerance = 1e-9) {
    cue_stream[-2] - 2 * cue_stream[-1] + cue_stream == 0
    cue_stream == 18000000000000107
  }
  operator exact_extrapolator -> extrapolated_next { 2 * cue_stream - cue_stream[-1] }

  discover_ports stride_handle(threshold = 1e-6)
  grant handoff_worker : [OBSERVE, WISH]
  steer stride_handle_0 by handoff_worker delta = -2
  assert_exact_int(cue_stream[-2], 18000000000000097)
  assert_exact_int(cue_stream,     18000000000000107)
}
```

---

## Build, Falsification Suite & Visual Inspector

Core crates depend **only on `serde` and `serde_json`** (optional `--features cuda` compiles `sm_80` NVIDIA CUDA batch projection & scout kernels).

```bash
# 1. Run all unit & adversarial counterexample tests (CPU, or add `--features cuda` on Ampere/A100+)
cargo test --workspace

# 2. Run the 3 flagship demonstrations and export trace JSONs
cargo run --release --bin lifeop -- demo all --trace-dir viz/traces

# 3. Run the deterministic falsification benchmark suite (e.g. seeds 20261209, 42, 0..63)
cargo run --release --bin lifeop -- bench --seed 20261209 --out benchmarks/reports/falsification_v0.1.0_seed_20261209.json

# 4. Launch the zero-build interactive browser inspector at http://127.0.0.1:8765
cargo run --release --bin lifeop -- serve 8765

# 5. Build C-ABI shared library & verify zero-dependency Python SDK / wheel packaging
cargo build --release -p lo-ffi
pip install ./python
python3 python/examples/custom_python_tutor.py
```

---

## Empirical Falsification Results (Measured vs. Setup vs. Model Estimate)

We strictly separate **measured runtime behavior**, **benchmark setup**, and **cost-model estimates** (see [`docs/non_claims.md`](docs/non_claims.md)):

### 1. [`organisms/01_living_tools`](organisms/01_living_tools/README.md) — Counterfactual Guard Extraction & Tutor Detachment
- **Benchmark Setup**: Deterministic `SchemaCounterfactualTutor` proposing 12 candidate IR date-parsing graphs over onboarding records carrying a 100% spurious `/appearance/ink_color` correlation, plus a `Sealed` private key.
- **Measured Behavior**:
  - Counterfactual `ShadowSpace` probing rejects `/appearance/ink_color`, reaching **100.0%** accuracy on 32 swapped-ink third-party requests with **0 measured corrupt live writes**, whereas the matched non-counterfactual baseline drops to **62.5%** and commits **13 corrupt live writes** to the ledger.
  - `TutorSession::detach` consumes the Tutor handle by value and untethers the operator (`0` post-detach Tutor calls; omitting `detach` keeps the operator tethered and fails the benchmark).
  - `Sealed` key leakage = **`false`**; unseen `"Tokyo"` triggers `SideExit -> Hesitate` (**0** corrupt writes), and mounting a scoped recovery `TutorSession` links the new branch in `ShadowSpace` (**100.0%** post-link accuracy).
- **Cost-Model Estimate**: Crystallized fast tree executes **11.0 IR ops/request**; against a modeled `5,000`-op deliberative teacher call (including both onboarding and `"Tokyo"` recovery sessions), break-even occurs at **`n* = 2.3` requests**.

### 2. [`organisms/02_promise_growth`](organisms/02_promise_growth/README.md) — Autonomous Port Birth, Symbiosis & Speciation
- **Measured Behavior**:
  - Autonomous `Space` coupling scan (`discover_emergent_ports_from_space`) on a 4-actuator optical platform (`Roll == 0, Pitch == 0`) births **2 orthogonal ports**. Two attenuated callers steer simultaneously with **`0.00e0` (`< 1e-12`) Roll/Pitch residual**.
  - Exact `i128` lattice rationalization discovers `[2, 1, 0]`, steering `[100, 104, 108] → [88, 98, 108]` (and preserving odd integers $> 2^{53}$ under both `0`-step and multi-step moves).
  - Incompatible promises are caught pre-write (`ConflictWithPromise`) and cleanly speciate via `fork_on_conflict` (`2.000 m` preserved in parent, `2.800 m` realized in child fork); uncorrelated zero-gain probes trigger `IrreducibleNoiseApoptosis`.

### 3. [`organisms/03_species_ladder`](organisms/03_species_ladder/README.md) — Multi-Blueprint Capability Separation
Three configurations evaluated on identical `lo-kernel` `Space` & `Fiber` rules across seeds:

| Blueprint | Tier 1 (Immediate) | Tier 2 (Delayed Cue) | Hazard Braking | Tier 3 (`> 2^53` 64-Bit Handoff) | Cross-Fiber Leakage |
| :--- | :---: | :---: | :---: | :---: | :---: |
| `ReflexOnly` | **100.0%** | 33.3% *(3-way chance)* | 0.0% | 0.0% | **0.0%** |
| `MemoryAndPrediction` | **100.0%** | **100.0%** | **100.0%** | 50.0% *(fails odd strides `> 2^53` in `f64`)* | **0.0%** |
| `CognitiveToolUser` | **100.0%** | **100.0%** | **100.0%** | **100.0%** *(`ExactRegisterDevice` + `handoff`)* | **0.0%** |

---

## Scope & Maturity Matrix (`v0.1.0-alpha`)

| Component | Path | `v0.1.0-alpha` Status | Notes & Boundaries |
| :--- | :--- | :--- | :--- |
| Value Lattice, Provenance & Capability `Charter`s | [`crates/lo-core`](crates/lo-core) | **Implemented** | Single-process capability checks (`Sealed` + `Rights` attenuation) |
| Dual-Number `OpGraph` IR, Exact `i128` Eval & Jacobi SVD | [`crates/lo-ir`](crates/lo-ir) | **Implemented** | Dense solver ($n \le 256$); sparse Krylov solvers planned (`M2`) |
| `Space`, Isolated `Fiber`s, `GovernanceGate` & Speciation | [`crates/lo-kernel`](crates/lo-kernel) | **Implemented** | Enforces per-caller `Charter`s on cell reads/writes & port steering |
| Autonomous Port Genesis, Ownership `TutorSession`, Q-Prop | [`crates/lo-evolve`](crates/lo-evolve) | **Implemented** | Live ambient context Jacobians + ownership-enforced `detach` |
| Optional CUDA Batch Kernels (`sm_80`) | [`crates/lo-cuda`](crates/lo-cuda) | **Implemented** | Used for batch projections ($n \ge 16$) & CPU/GPU `< 1e-5` parity |
| Executable `.lo` Blueprint CLI & Visual Inspector | [`crates/lo-cli`](crates/lo-cli), [`viz/`](viz) | **Implemented** | `lifeop run <file.lo>`, `demo`, `bench`, `serve` |
| C-ABI Shared Library & Python `ctypes` Package | [`crates/lo-ffi`](crates/lo-ffi), [`python/`](python) | **Implemented** | Standard `pip install ./python` wheel + in-process FFI |
| Streaming External LLM API Tutors & Distributed Spaces | [`rfcs/0003`](rfcs/0003-tutor-shadow-crystallize-detach.md) | **Planned (`M2–M3`)** | Not yet bundled in `v0.1.0-alpha` |

---

## Contributing & Contact

We actively welcome **falsification counterexamples** (inputs or transformations that break an invariant), new `.lo` / Rust organisms, and architectural RFC reviews — see [`CONTRIBUTING.md`](CONTRIBUTING.md).

- **Maintainer**: Gehua Weng (PhD Researcher, Prof. Chao Tang's Lab, Westlake University)
- **Email**: **`wenggehua@westlake.edu.cn`**
- **License**: Dual-licensed under [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE), at your option.
