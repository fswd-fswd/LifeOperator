# ROADMAP

LifeOperator follows a strict milestone discipline: **no capability moves from RFC to `main` without a deterministic falsification ruler, a surgical ablation/lesion control, and an honest baseline cost comparison**.

## `M0` — Core Commitment-Nullspace & Crystallization Kernel (`v0.1.0-alpha` · Completed)
- [x] Mergeable `Value` lattice with RFC-6901 JSON pointers, `ProvenanceCone`, multi-timescale `TemporalTrace`, capability `Charter` attenuation, and `Sealed` secret protection (`lo-core`).
- [x] Self-contained rectangular Gram-Jacobi SVD, dual-number `OpGraph` forward Jacobians, bit-exact `i128` promise evaluation (`> 2^53`), and LuaJIT-style `CrystallizedTree` with `SideExit` (`lo-ir`).
- [x] `Space`, isolated per-experience `Fiber`s (`0.0%` cross-fiber leakage), scale/clone-invariant `GovernanceGate`, and `Copy-on-Conflict` speciation (`lo-kernel`).
- [x] Unsupervised commitment-nullspace port genesis ($J_P v = 0, J_Y v \neq 0$), counterfactual `ShadowSpace` guard extraction, ownership-consuming `TutorSession::detach`, and Q-Prop plasticity (`lo-evolve`).
- [x] Optional NVIDIA Ampere/A100 (`sm_80`) CUDA batch kernels (`lo-cuda`), stable C-ABI (`lo-ffi`), and zero-dependency Python `ctypes` wheel (`python/`).

## `M1` — Resident `Unit` Runtime, Zero-Omniscience Junction Growth & Modular `.lo` Packages (`v0.2.0-alpha` · Current Release)
- [x] Unified first-class runtime `Unit` (`MountedPackage` == `GrownAtJunction`) with private cell encapsulation, directed cross-scale `DependencyLink`s, and in-place surgical lesion (`lo-kernel`).
- [x] Finite-delay message scheduler (`transport_delay_ms` $d$) coupled with physical `TemporalTrace` retention-window eviction (`trace_window_ms` $W$, `prune_expired_at` before arrival) and dynamic `ResponsivenessPromise` verification (`lo-core`, `lo-kernel`).
- [x] Strictly non-omniscient `JunctionView` + capability-encapsulated `ConstructCap` (zero `&mut Space` constructor backdoor) (`lo-kernel`).
- [x] `ActiveObserverConstructor` ("action as a new sense organ" via `ReactiveObserveIr::ActiveProbeEcho`, including `DistinguishableUnanchored` discovery) and `ActionChainConstructor` (`PreconditionFeedbackChain` with automatic inverted-`0/1` partner calibration) (`lo-constructors`).
- [x] Modular `.lo` `unit`, `session`, and `space` compiler (`lo-lang`), 5-file [`packages/flagship_emergence/`](packages/flagship_emergence/README.md) (`A + B → J_AB → C → D`), 6-Ruler + Honest Omniscient-Adapter Cost Benchmark, and interactive Surgical Lesion inspector (`viz/index.html`).

## `M2` — Persistent Space WAL, Sandboxed Guest Constructors & Live LLM Tutors (`v0.3.0`)
- [ ] Content-addressed append-only `Space` journal (`mmap` / WAL) supporting crash recovery and time-travel replay of grown `Unit`s and `Junction` circuits.
- [ ] Capability-sandboxed guest WASM/IR `LocalConstructorUnit` execution so untrusted userland packages can ship custom domain constructors under `ConstructCap` quotas.
- [ ] Async streaming `Tutor` adapters in `python/lifeoperator` (`Gemini / OpenAI / Claude / vLLM`) and pairwise/group-testing counterfactual guard discovery for higher-order ($k \ge 3$) symbolic interactions.

## `M3` — Distributed Multi-Space Junctions & Sparse High-Dimensional Solvers (`v0.4.0`)
- [ ] Capability-authenticated cross-node `Junction` formation over QUIC, where real network RTT acts directly as physical transport delay $d$ against local retention windows $W$.
- [ ] Iterative Krylov / randomized SVD backend in `lo-cuda` scaling commitment-nullspace discovery beyond $10^4$ active coordinates.

## `M4` — `no_std` Embedded & Unikernel Substrate (`v1.0.0`)
- [ ] `no_std + alloc` feature split for `lo-core`, `lo-ir`, and `lo-kernel` targeting real-time robotics and RISC-V / x86_64 unikernels.
