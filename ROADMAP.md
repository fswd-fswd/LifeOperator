# ROADMAP

LifeOperator follows a strict milestone discipline: **no capability lands on `main` without a deterministic falsification ruler, fair external baselines, an honest negative-boundary control, and surgical lesion/rollback verification**.

## `M0` — Core Commitment-Nullspace & Crystallization Kernel (`v0.1.0-alpha` · Completed)
- [x] Mergeable `Value` lattice, RFC-6901 pointers, `ProvenanceCone`, `TemporalTrace`, capability `Charter`s, and `Sealed` protection (`lo-core`).
- [x] Self-contained Gram-Jacobi SVD, dual-number `OpGraph` Jacobians, bit-exact `i128` evaluation (`> 2^53`), and `CrystallizedTree` (`lo-ir`).
- [x] `Space`, isolated `Fiber`s (`0.0%` leakage), consequence-quotiented `GovernanceGate`, commitment-nullspace port genesis, counterfactual `ShadowSpace` guard extraction, ownership `TutorSession::detach`, optional `sm_80` `lo-cuda`, C-ABI `lo-ffi`, and Python SDK.

## `M1` — Unified First-Class `Unit` Runtime & Active-Probe Sense Organs (`v0.2.0-alpha` · Completed)
- [x] Unified `Unit` (`MountedPackage` == `GrownAtJunction`), private cell encapsulation, finite-delay scheduler ($d$ vs. $W$ physical trace eviction), dynamic `ResponsivenessPromise`, in-place surgical lesion, and non-omniscient `JunctionView` / `ConstructCap`.
- [x] `ActiveObserverConstructor`, `ActionChainConstructor`, 4-package encounter recursion (`A + B → J_AB → C → D`), and interactive HTML5/SVG visual inspector (`viz/index.html`).

## `M2` — General Target Machine, Parsimony Ladder, Facilitated Variation & `replay / pin / follow` Governance (`v0.3.0-alpha` · Current Release)
- [x] Eliminated all demo-specific action primitives from `lo-ir` / `lo-kernel`; compiled all `.lo` `Unit`s to general target-machine `RuleStmt` (`set`, `emit`, `if`, `hesitate_if`, `invoke pin|follow`, `repeat`) and event-driven `SignalTrigger`s (`on_signal`).
- [x] Implemented Chandy-Lamport consistent-cut `SpaceSnapshot` (preserving in-flight delayed messages $Q_{uv}(K)$ across cold JSON reboot), hermetic `ReplayTape`, `< 0.1 ms` `restore_checkpoint` rollback, `BindingPolicy::{Pin, Follow}` (`ActReceipt::AssumptionInvalidated` on live partner drift), and `.lo` source decompilation (`lifeop inspect` & `lifeop freeze` static re-mount round-trip).
- [x] Implemented trouble-driven `ParsimonyConstructor` (`0`-probe silence when untroubled, `L0` 5-op open-loop when unshared, `L1` passive history, `L2` non-destructive active probe + `raw_echo_tap` when protecting co-resident `Promise`s) and Day-2 `TapExaptationConstructor` verified across 3 honest regimes (`packages/facilitated_two_day/`).

## `M3` — Live Streaming LLM Tutors, Multi-Hop Relay Organs ($d > W$) & Distributed QUIC Junctions (`v0.4.0`)
- [ ] Async streaming `Tutor` adapters in `python/lifeoperator` (`Gemini / OpenAI / Claude / vLLM`) and group-testing counterfactual guard extraction for higher-order ($k \ge 3$) interactions.
- [ ] Spatial multi-hop relay `Unit` synthesis across intermediate junctions when end-to-end transport delay exceeds a single junction's trace retention window ($d > W$).
- [ ] Capability-authenticated cross-node `Junction` formation over QUIC and iterative Krylov / CUDA SVD solvers for $n > 10^4$ coordinates.

## `M4` — `no_std` Embedded & Unikernel Substrate (`v1.0.0`)
- [ ] `no_std + alloc` feature split for `lo-core`, `lo-ir`, and `lo-kernel` targeting real-time robotics and RISC-V / x86_64 unikernels.
