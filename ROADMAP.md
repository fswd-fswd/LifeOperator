# ROADMAP

LifeOperator follows a strict milestone discipline: **no capability moves from RFC to main without a deterministic falsification organism and a negative/ablation control**.

## `M0` — Core Living Runtime & Falsification Kernel (`v0.1.0-alpha` · Current Release)
- [x] Mergeable `Value` lattice with RFC-6901 JSON pointers, `ProvenanceCone`, multi-timescale `TemporalTrace`, capability `Charter` attenuation, and `Sealed` secret protection (`lo-core`).
- [x] Self-contained rectangular Gram-Jacobi SVD, dual-number `OpGraph` forward Jacobians, and LuaJIT-style `CrystallizedTree` with `SideExit` & incremental branch linking (`lo-ir`).
- [x] `Space`, isolated per-experience `Fiber`s (`0.0%` cross-fiber leakage) with `handoff_fiber`, `BoundaryDevice` (`ExactRegisterDevice`), scale/clone-invariant `GovernanceGate`, and `Copy-on-Conflict` speciation (`lo-kernel`).
- [x] Unsupervised commitment-nullspace port genesis ($J_P v = 0, J_Y v \neq 0$), exact 64-bit integer lattice rationalization, `ShadowSpace` counterfactual crystallizer, physical `detach_tutor`, and unbiased Q-Prop control-variate plasticity (`lo-evolve`).
- [x] Optional NVIDIA Ampere/A100 (`sm_80`) CUDA acceleration (`lo-cuda`), stable C-ABI (`lo-ffi`), zero-dependency Python `ctypes` SDK (`python/`), zero-build browser inspector (`viz/index.html`), and 3 flagship falsification organisms.

## `M1` — Declarative `.lo` Compiler & Persistent Space Snapshots (`v0.2.0`)
- [ ] Parser and bytecode/graph lowerer compiling declarative `blueprint.lo` files directly into `Space` + `OpGraph` + `Charter` topologies.
- [ ] Content-addressed append-only `Space` journal (`mmap` / WAL) supporting zero-copy time-travel replay and crash recovery of crystallized trees and promises.
- [ ] Pairwise & group-testing counterfactual guard discovery for higher-order symbolic interactions.

## `M2` — Live LLM Tutor Adapters & Real-World Boundary Devices (`v0.3.0`)
- [ ] Async streaming `Tutor` adapters in `python/lifeoperator` for OpenAI, Gemini, Anthropic Claude, and local vLLM/llama.cpp servers with live token-to-ops break-even metering.
- [ ] Sandboxed `BoundaryDevice` adapters for SQLite/DuckDB, POSIX subprocesses, and headless browser DOM actions with mandatory `ShadowSpace` dry-run staging.
- [ ] Iterative Krylov / randomized SVD backend in `lo-cuda` scaling commitment-nullspace discovery beyond $10^4$ active coordinates.

## `M3` — Distributed Dataspace Federation (`v0.4.0`)
- [ ] Capability-authenticated cross-node `Space` peering over QUIC, enabling remote callers to negotiate `Promise`s and subscribe to emergent ports across network boundaries.

## `M4` — `no_std` Embedded & Unikernel Substrate (`v1.0.0`)
- [ ] `no_std + alloc` feature split for `lo-core`, `lo-ir`, and `lo-kernel` targeting real-time robotics and RISC-V / x86_64 unikernels.
