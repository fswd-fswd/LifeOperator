# Changelog

All notable changes to **LifeOperator** are documented in this file.

## [0.2.0-alpha.1] - 2026-12-09

### Added
- **Unified First-Class `Unit` & Finite-Delay Causality (`lo-core`, `lo-ir`, `lo-kernel`)**:
  - Added typed runtime IDs (`UnitId`, `ObservePortId`, `ActPortId`, `JunctionId`), `Rights::CONSTRUCT`, `Quota::max_junction_state_allocs`, and physical retention-window trace eviction (`TemporalTrace::with_retention_window` & `prune_expired_at`).
  - Added transparent reactive/closed-loop IR (`SemanticAnchor`, `ReactiveObserveIr::ActiveProbeEcho`, `EffectContract`, `ClosedLoopActionIr::PreconditionFeedbackChain`, `CompositeBatch`).
  - Unified mounted `.lo` packages and junction-grown circuits into `lo_kernel::Unit`, with finite-delay `ScheduledMessage` delivery ($d$ vs. $W$), dynamic `ResponsivenessPromise` shadow checks, downward feedback logging, in-place `set_unit_active` surgical lesion, and compile-time non-omniscient `JunctionView` + `ConstructCap`.
- **Zero-Omniscience Local Circuit Constructors (`crates/lo-constructors`)**:
  - `ActiveObserverConstructor` (turning safe exploratory actions + surviving echoes into new sense organs, with honest `DistinguishableUnanchored` fallback when external witnesses are absent) and `ActionChainConstructor` (closed-loop precondition synthesis & automatic inverted-`0/1` partner recalibration).
- **Modular `.lo` Language & Flagship Emergence Packages (`crates/lo-lang`, `packages/`)**:
  - Added `lo-lang` supporting standalone `unit` packages, dynamic multi-package `session` scripts, and classic `space` blueprints, exposed across `lifeop run/session` and C-ABI `lo_execute_lo_path_json` (`python/` `0.2.0a1`).
  - Added 5-file [`packages/flagship_emergence/`](packages/flagship_emergence/README.md) (`01_unit_a.lo`, `02_unit_b.lo`, `02_unit_b_inverted.lo`, `03_consumer_c.lo`, `04_downstream_d.lo`, `session.lo`), 6-Ruler falsification suite + Honest Hand-Written Omniscient Adapter Cost Table (`lo-cli`), and interactive Surgical Lesion & $d > W$ visual inspector (`viz/index.html`).

## [0.1.0-alpha.1] - 2026-12-09

### Added
- **`lo-core`**: Mergeable `Value` join-semilattice (`ExactInt`, `Float`, `Text`, `Vector`, `Record`, non-averaging `Conflict`) with RFC-6901 JSON pointer addressing, `ProvenanceCone` tracking, multi-timescale `TemporalTrace`, capability-attenuated `Charter`s, `Sealed` secret protection, and break-even `MeterLedger`.
- **`lo-ir`**: Self-contained rectangular Gram-Jacobi SVD (`DenseMat`), pseudoinverse & nullspace projection, dual-number forward-mode `OpGraph` IR (`eval_jacobian`) + bit-exact `i128` evaluation (`eval_exact_i128`), and guarded `CrystallizedTree` with `SideExit`.
- **`lo-kernel` & `lo-evolve`**: Persistent `Space`, isolated concurrent `Fiber`s, `GovernanceGate`, unsupervised commitment-nullspace port discovery (`discover_emergent_ports_from_space`), counterfactual `ShadowSpace` minimal-guard extraction, ownership-consuming `TutorSession::detach`, and Q-Prop plasticity.
- **`lo-cuda`, `lo-ffi`, `python/`, `organisms/`**: Optional `--features cuda` NVIDIA `sm_80` batch kernels, stable C-ABI shared library, zero-dependency Python `ctypes` SDK, and 3 regression organism suites.
