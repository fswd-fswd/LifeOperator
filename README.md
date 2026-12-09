# LifeOperator

**A Living Runtime & Operating Kernel for Self-Evolving Programs**

[![License: MIT OR Apache-2.0](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-teal.svg)](LICENSE-MIT)
[![Status: v0.1.0-alpha](https://img.shields.io/badge/release-v0.1.0--alpha-blue.svg)](CHANGELOG.md)
[![Language: Rust + CUDA + Python](https://img.shields.io/badge/stack-Rust%20%7C%20CUDA%20%7C%20Python%20FFI-orange.svg)](ARCHITECTURE.md)

[English](README.md) · [简体中文](README.zh-CN.md) · [Grand Vision](VISION.md) · [Architecture & Math](ARCHITECTURE.md) · [Related Work](docs/related_work.md) · [Non-Claims](docs/non_claims.md) · [Roadmap](ROADMAP.md)

---

## Why LifeOperator Exists

Modern computing is split across two incompatible worlds:

1. **Conventional Systems (`POSIX / Call-Stack Software`)** execute exact logic in nanoseconds, yet every function `return` destroys its internal life, and every `interface` freezes what can ever be observed or controlled. An unanticipated requirement demands human surgery.
2. **Modern AI (`Frozen Neural Weights + LLM Agent Loops`)** adapts to open-ended tasks, yet treats adaptation either as offline batch retraining or as an eternal slow interpreter loop — burning `~10^5` operations on the 10,000th identical task without ever internalizing experience into fast, verifiable operational tissue.

**LifeOperator** sits at the runtime layer analogous to **BEAM (Erlang)**, **Smalltalk**, or **WASM** — running cleanly above host hardware drivers (`Linux / Windows / NVIDIA CUDA`) while replacing dead `call/return` stacks and frozen black-box weights inside its boundary with **four first-class kernel primitives**:

| Kernel Primitive | What It Replaces | Core Guarantee |
| :--- | :--- | :--- |
| **`Space` & `Fiber`** | Ephemeral call stacks & mutable globals | Persistent, provenance-tracked state cells (`Value` lattice) with isolated per-experience `Fiber`s (`0.0%` cross-fiber leakage) and explicit mid-episode `handoff`. |
| **`Operator` (`lo-ir`)** | Opaque compiled binaries vs. black-box tensors | Unified transparent graph IR covering **`Rigid`** exact code, **`Plastic`** local learners, and **`Crystallized`** guarded fast trees — all supporting forward-mode dual-number Jacobians. |
| **`Promise` & `Governance`** | Brittle static interfaces & naive voting | Invariant commitments preserved via **Commitment-Nullspace Projection** ($J_P v = 0, J_Y v \neq 0$), scale-invariant **`Hesitate / Consent`** braking, and **`Copy-on-Conflict`** speciation. |
| **`Tutor → Crystallize → Detach`** | Permanent LLM-in-the-loop inference tax | Safe counterfactual probing inside `ShadowSpace` extracts minimal causal guards, compiles LuaJIT-style `CrystallizedTree`s with `SideExit` branch linking, and **physically detaches** the slow Tutor (`0` post-detach Tutor calls). |

---

## How LifeOperator Compares

| Dimension | Linux / POSIX Process | PyTorch / LLM Agent | **LifeOperator (`v0.1.0-alpha`)** |
| :--- | :--- | :--- | :--- |
| **State Lifetime** | Stack destroyed on `return` | Ephemeral KV-cache / external JSON | Persistent provenance-tracked **`Space`** + isolated **`Fiber`**s |
| **Interface Contract** | Frozen upfront `struct / ABI` | Unconstrained prompt text | **`Promise`** invariants + emergent nullspace ports ($J_P v = 0, J_Y v \neq 0$) |
| **Onboarding vs. Maturity** | Always rigid (`~3` ops) | Always slow (`~10^5` ops/req) | **Tutor** explores in `ShadowSpace` → **Crystallizes** → **Detaches** (`11.0` ops/req, `n* = 1.3` reqs) |
| **Out-of-Distribution Shift** | Crash / silent corruption | Hallucinated side effects | Guard `SideExit` → **`GovernanceVerdict::Hesitate`** (`0` corrupt writes) |
| **Incompatible Caller Needs** | Breaking API v2 migration | Prompt overwrite conflict | **`Copy-on-Conflict`** speciation (`fork_on_conflict`) |
| **Exact Symbolic Precision** | Native 64-bit ALU | Fails above `f64` precision ($>2^{53}$) | First-class **`BoundaryDevice`** (`exact_alu64`) coupled into cognitive loop |

---

## 30-Second Quickstart

LifeOperator builds with stable Rust (`cargo`) and **zero heavyweight third-party framework dependencies** (only `serde` and `serde_json`; optional `--features cuda` compiles native `sm_80` NVIDIA CUDA kernels).

```bash
# 1. Run all workspace unit & falsification tests
cargo test --workspace

# 2. Run the 3 flagship living organisms in terminal
cargo run --release --bin lifeop -- demo all --trace-dir viz/traces

# 3. Execute the full deterministic falsification suite
cargo run --release --bin lifeop -- bench --seed 20261209 --out benchmarks/reports/falsification_v0.1.0_seed_20261209.json

# 4. Launch the zero-build interactive visual inspector at http://127.0.0.1:8765
cargo run --release --bin lifeop -- serve 8765
```

Have an NVIDIA A100/Ampere+ GPU? Enable native CUDA nullspace & scout kernels:
```bash
cargo test --workspace --features cuda
```

Want to call the Rust kernel in-process from Python (`ctypes`, zero `pip` dependencies)?
```bash
cargo build --release -p lo-ffi
python3 python/examples/custom_python_tutor.py
```

---

## Three Flagship Organisms (Verified Falsification Suite)

Rather than toy neural-network curve fitting, LifeOperator validates its runtime physics through **three falsifiable organisms** with built-in ablation controls:

### 1. [`organisms/01_living_tools`](organisms/01_living_tools/README.md) — Counterfactual Crystallization & Tutor Detachment
- **Setup**: Onboarding exemplars contain a **100% spurious confounding feature** (`/appearance/ink_color` correlates 1:1 with date format in historical records), alongside a `Sealed` vault secret (`signing_private_key`).
- **Verified Result**:
  - `ShadowSpace` counterfactual probing rejects `/appearance/ink_color`, achieving **100.0%** third-party accuracy after physical `detach_tutor` (**0** Tutor calls, **11.0 ops/request**, break-even **`n* = 1.3` requests**), whereas the matched non-counterfactual baseline drops to **62.5%**.
  - `Sealed` secret leakage = **`false`**; unseen `"Tokyo"` requests trigger safe **`Hesitate`** braking (**0** corrupt live writes) and recover to **100.0%** after incremental `link_side_branch`.

### 2. [`organisms/02_promise_growth`](organisms/02_promise_growth/README.md) — Anisotropic Maturity, Symbiosis & Speciation
- **Setup**: A 4-actuator optical platform commits to `Roll == 0` and `Pitch == 0`; a discrete arithmetic progression `[100, 104, 108]` commits to equal stride and fixed endpoint `x2 == 108`.
- **Verified Result**:
  - Unsupervised Gram-Jacobi SVD births **2 orthogonal emergent ports** (`Elevation` and `Diagonal Warp`). Caller A and Caller B steer simultaneously with **`0.00` (`< 1e-12`) Roll/Pitch disturbance**.
  - Integer lattice rationalization automatically discovers `[2, 1, 0]`, steering `[100, 104, 108] → [88, 98, 108]` bit-exactly.
  - Incompatible Caller C promises trigger **`Copy-on-Conflict`** speciation (`3.000 m` preserved in parent, `3.800 m` realized in child fork), while uncorrelated coin-flip noise triggers **apoptosis** (`0` bogus ports born).

### 3. [`organisms/03_species_ladder`](organisms/03_species_ladder/README.md) — The Species Emergence Ladder
Three declarative organism blueprints instantiated on the **exact same `lo-kernel` physics**:

| Blueprint | Tier 1 (Immediate) | Tier 2 (Delayed Cue) | Hazard Braking | Tier 3 (`> 2^53` 64-Bit Handoff) | Cross-Fiber Leakage |
| :--- | :---: | :---: | :---: | :---: | :---: |
| `ReflexOnly` | **100.0%** | 33.3% *(chance)* | 0.0% | 0.0% | **0.0%** |
| `MemoryAndPrediction` | **100.0%** | **100.0%** | **100.0%** | 50.0% *(fails odd strides `> 2^53` in `f64`)* | **0.0%** |
| `CognitiveToolUser` | **100.0%** | **100.0%** | **100.0%** | **100.0%** *(`ExactRegisterDevice` + `handoff`)* | **0.0%** |

---

## Maturity & Verification Matrix (`v0.1.0-alpha`)

We practice strict scientific honesty ([`docs/non_claims.md`](docs/non_claims.md)):

| Subsystem | Crate / Path | Status | Verification |
| :--- | :--- | :--- | :--- |
| Mergeable `Value` Lattice, Provenance & Capability `Charter`s | [`crates/lo-core`](crates/lo-core) | **Implemented & Tested** | Unit tests + `Sealed` leak audit |
| Transparent Dual-Number `OpGraph` IR & Guarded `CrystallizedTree` | [`crates/lo-ir`](crates/lo-ir) | **Implemented & Tested** | Analytical vs finite-diff Jacobian + SideExit tests |
| `Space`, Isolated `Fiber`s, Scale-Invariant `GovernanceGate` | [`crates/lo-kernel`](crates/lo-kernel) | **Implemented & Tested** | Clone/1000x-scale invariance + 0% fiber leakage |
| Commitment-Nullspace SVD, `ShadowSpace` Crystallizer, Q-Prop | [`crates/lo-evolve`](crates/lo-evolve) | **Implemented & Tested** | Exact integer lattice + nonlinear retraction + Q-Prop unbiasedness |
| Optional Ampere/A100 CUDA Batch Kernels (`sm_80`) | [`crates/lo-cuda`](crates/lo-cuda) | **Implemented & Tested** | CPU vs A100 GPU `< 1e-5` parity test |
| C-ABI Shared Library & Zero-Dependency Python `ctypes` SDK | [`crates/lo-ffi`](crates/lo-ffi), [`python/`](python) | **Implemented & Tested** | In-process Python FFI verification script |
| Distributed Multi-Node `Space` Federation & Live LLM API Tutors | [`rfcs/0003`](rfcs/0003-tutor-shadow-crystallize-detach.md) | **RFC / Planned (`M2`)** | Local deterministic & Python callback Tutors in `v0.1.0` |
| Bare-Metal Unikernel (`no_std` Ring-0 Hardware Port) | [`rfcs/0005`](rfcs/0005-hardware-cuda-and-bare-metal-boundary.md) | **Long-Term Horizon (`M4`)** | User-space runtime above OS/CUDA drivers today |

---

## Repository Layout

```text
LifeOperator/
├── crates/
│   ├── lo-core/      # Mergeable Value lattice, RFC-6901 pointers, Provenance, Capability Charters, Metering
│   ├── lo-ir/        # Self-contained Jacobi SVD, transparent OpGraph IR, Guarded CrystallizedTree + SideExit
│   ├── lo-kernel/    # Space, isolated Fibers, BoundaryDevice (exact_alu64), GovernanceGate, Copy-on-Conflict
│   ├── lo-evolve/    # Commitment-nullspace discovery, ShadowSpace crystallizer, Tutor detachment, Q-Prop
│   ├── lo-cuda/      # Optional NVIDIA CUDA (sm_80) batch projection & scout kernels + CPU fallback
│   ├── lo-ffi/       # Stable C-ABI (`cdylib` / `rlib`) for Python, C++, and external host runtimes
│   └── lo-cli/       # `lifeop` binary (`demo`, `bench`, `serve`)
├── python/           # Zero-dependency Python SDK (`ctypes`) + custom Python Tutor example
├── organisms/        # Declarative blueprints & causal writeups for the 3 flagship organisms
├── benchmarks/       # Reproducible falsification reports & invariant documentation
├── viz/              # Single-file zero-build HTML5/SVG interactive visual inspector
├── docs/             # Deep academic synthesis (`related_work.md`) and explicit boundaries (`non_claims.md`)
└── rfcs/             # Architectural Request for Comments (0001–0005) for open community evolution
```

---

## Contributing & Community

We welcome scrutiny and contributions from both **academic researchers** (control theory, programming languages, neuroscience-inspired developmental systems, formal verification) and **systems engineers** (Rust, JIT compilers, CUDA kernels, LLM agent tooling).

- Read [`CONTRIBUTING.md`](CONTRIBUTING.md) for good first issues, new Organism submission guidelines, and the RFC process.
- Try breaking our invariants! Submit a counterexample via the **Falsification Counterexample** issue template.

## License

Dual-licensed under either [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE), at your option (standard Rust ecosystem convention).
