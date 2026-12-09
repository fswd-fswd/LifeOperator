# ROADMAP

LifeOperator follows a strict milestone discipline: **no capability lands on `main` without a deterministic falsification ruler, fair external baselines, an honest negative-boundary control, and surgical lesion/rollback verification**.

## `M0` — Core Commitment-Nullspace & Crystallization Kernel (`v0.1.0-alpha` · Completed)
- [x] Mergeable `Value` lattice, RFC-6901 pointers, `ProvenanceCone`, `TemporalTrace`, capability `Charter`s, and `Sealed` protection (`lo-core`).
- [x] Self-contained Gram-Jacobi SVD, dual-number `OpGraph` Jacobians, bit-exact `i128` evaluation (`> 2^53`), and `CrystallizedTree` (`lo-ir`).
- [x] `Space`, isolated `Fiber`s (`0.0%` leakage), consequence-quotiented `GovernanceGate`, commitment-nullspace port genesis, counterfactual `ShadowSpace` guard extraction, ownership `TutorSession::detach`, optional `sm_80` `lo-cuda`, C-ABI `lo-ffi`, and Python SDK.

## `M1` — Unified First-Class `Unit` Runtime & Active-Probe Sense Organs (`v0.2.0-alpha` · Completed)
- [x] Unified `Unit` (`MountedPackage` == `GrownAtJunction`), private cell encapsulation, finite-delay scheduler ($d$ vs. $W$ physical trace eviction), dynamic `ResponsivenessPromise`, in-place surgical lesion, and non-omniscient `JunctionView` / `ConstructCap`.
- [x] `ActiveObserverConstructor`, `ActionChainConstructor`, 4-package encounter recursion (`A + B -> J_AB -> C -> D`), and interactive HTML5/SVG visual inspector (`viz/index.html`).

## `M2` — General Target Machine, Transactional `Promise` Governance, Hierarchical Development & Pre-Execution Capability Hardening (`v0.3.2-alpha.1` · Current Release)
- [x] Eliminated all demo-specific action primitives from `lo-ir` / `lo-kernel`; compiled all `.lo` `Unit`s to domain-agnostic target-machine `RuleStmt` (`set`, `emit`, `if`, `hesitate_if`, `invoke pin|follow`, `repeat`) and event-driven `SignalTrigger`s (`on_signal`).
- [x] Enforced compile-time opaque linear `ShadowTrialToken` checkpoints and a kernel-level pre-execution physical actuation ceiling (`Space::active_actuation_ceiling`: `0` remaining budget emits `0` physical actuations, halting even rogue direct-`ConstructCap` constructors).
- [x] Implemented transactional OS-style `Promise` commit gate (`0` clobbers on `Owner B` even under adversarial in-vocabulary `"ECHO_BUSY" <-> "ECHO_COLD"` swaps), consistent-cut `SpaceSnapshot` (preserving in-flight delayed messages $Q_{uv}(K)$ + exact `GovernanceGate` ticket sequence continuity), hermetic `ReplayTape`, `BindingPolicy::{Pin, Follow}`, and static `.lo` decompilation (`lifeop inspect` & `lifeop freeze`).
- [x] Implemented unified `DevelopmentalConstructor` (`develop(intent = "...")` climbing `Silence -> L0 -> L1a -> L1b -> L1c EdgeToggle -> L2`), userland `.lo` constructors (`alloc_cell / publish_observe / publish_act`), `07_independent_follower.lo`, and 4-regime Two-Day verification (including Regime D's dual proof establishing **Open Constructor Challenge #1**).

## `M3` — Multi-Wire Clock Discovery, Event-Interrupt Observers, Multi-Hop Relays ($d > W$) & Distributed QUIC Junctions (`v0.4.0`)
- [ ] **Open Constructor Challenge #1**: Non-omniscient multi-wire clock-source discovery (`<= 36` physical actuations) and event-interrupt-clocked $k$-bit ($k \ge 2$) observer synthesis without polling Nyquist gaps.
- [ ] Async streaming `Tutor` adapters in `python/lifeoperator` (`Gemini / OpenAI / Claude / vLLM`), guest WASM constructor sandboxes, and OS-level multi-process crash/restart snapshot harnesses.
- [ ] Spatial multi-hop relay `Unit` synthesis across intermediate junctions when end-to-end transport delay exceeds a single junction's trace retention window ($d > W$).
- [ ] Capability-authenticated cross-node `Junction` formation over QUIC and iterative Krylov / CUDA SVD solvers for $n > 10^4$ coordinates.

## `M4` — `no_std` Embedded & Unikernel Substrate (`v1.0.0`)
- [ ] `no_std + alloc` feature split for `lo-core`, `lo-ir`, and `lo-kernel` targeting real-time robotics and RISC-V / x86_64 unikernels.
