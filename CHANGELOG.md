# Changelog

All notable changes to **LifeOperator** are documented in this file.

## [0.3.2-alpha.1] - 2026-12-09

### Hardened & Added (Pre-Launch Release, Capability Opacity & Interdisciplinary Governance)
- **Compile-Time Opaque `ShadowTrialToken` (`crates/lo-kernel`)**:
  - Replaced `ConstructCap::begin_shadow_trial(&mut self) -> SpaceSnapshot` with a linear, `#[must_use]` opaque token `ShadowTrialToken` (`SpaceSnapshot` kept `pub(crate)`, non-`Clone`, non-`Serialize`, non-leaking `Debug`), making it a compile-time guarantee that external Rust constructors cannot read `private_cells` or `SpaceSnapshot.fibers` internals via shadow checkpoints.
- **Kernel-Enforced Pre-Execution Hard Physical Actuation Ceiling (`crates/lo-kernel`, `crates/lo-constructors`, `crates/lo-lang`)**:
  - Added `Space::open_construct_cap_with_actuation_limit` (`hard_actuation_ceiling`) and monotonic `ConstructCap::with_tightened_actuation_limit`, checked at the entry of `invoke_act_port_revision` **before** incrementing `meter.physical_actuations` or executing any `UnitOrigin::MountedPackage` base `ActPort` statement (preventing even untrusted custom Rust constructors from widening or clearing the host's quota).
  - Added `SynthesisBudget::issue_probe_counted`, hardened `SynthesisBudget::eval_observer_counted`, and added `run_local_constructor` so a `0`-remaining budget call aborts with `Err(LoError::QuotaExceeded)` while emitting **`0` physical actuations** (`probes_used == 0`, `delta(physical_actuations) == 0`), halting even rogue custom constructors that call `ConstructCap` directly.
- **Regime B Cold-Start Cost Quantification, Regime D Dual Clock-Wiring Proof & `07_independent_follower.lo` (`crates/lo-cli`, `packages/facilitated_two_day/`)**:
  - Recorded measured unconstrained Cold-Start physical actuation cost (`regime_b_cold_start_actuations_required = 22–30` across seeds `0–63` vs. `12–16 <= 16` for Day-2 `L1b` spatial tap exaptation).
  - Framed Regime D with full information-theoretic precision: verified both that `DevelopmentalConstructor`'s sensor-edge grammar (`L1a/L1b/L1c` clocked on `safe_window_sense` transitions) honestly refuses (`Err(LoError::CalibrationFailed)`), *and* that a 1-bit public `b_slot_in`-clocked observer achieves `100.0%` yield (`regime_d_slot_clocked_public_observer_yield = 1.0`), establishing **Open Constructor Challenge #1**.
  - Added [`packages/facilitated_two_day/07_independent_follower.lo`](packages/facilitated_two_day/07_independent_follower.lo) and [`docs/quickstart_first_lo_program.md`](docs/quickstart_first_lo_program.md) ("Your First 15 Minutes on LifeOperator").
- **Interdisciplinary Open-Source Governance & Complete Legal Hygiene**:
  - Added [`GOVERNANCE.md`](GOVERNANCE.md) (Three-Ring stability model), [`CODE_OF_CONDUCT.md`](CODE_OF_CONDUCT.md), [`SECURITY.md`](SECURITY.md), [`.github/ISSUE_TEMPLATE/04_interdisciplinary_idea.md`](.github/ISSUE_TEMPLATE/04_interdisciplinary_idea.md), [`.github/ISSUE_TEMPLATE/config.yml`](.github/ISSUE_TEMPLATE/config.yml), [`.github/PULL_REQUEST_TEMPLATE.md`](.github/PULL_REQUEST_TEMPLATE.md), expanded [`CONTRIBUTING.md`](CONTRIBUTING.md) (`DCO 1.1 Signed-off-by` + `MIT OR Apache-2.0` inbound=outbound declaration), and replaced the `LICENSE-APACHE` stub with the complete official Apache License 2.0 text.

## [0.3.1-alpha.1] - 2026-12-09

### Added & Hardened
- **Transactional Kernel `Promise` Commit Gate & Exact `GovernanceGate` Snapshots (`lo-core`, `lo-kernel`)**:
  - Live `ActPort` transactions that trip any co-resident owner's pinned `Promise` (including under adversarial **in-vocabulary semantic swaps** such as `"ECHO_BUSY" <-> "ECHO_COLD"`) now atomically abort and roll back `FiberState` traces and pending messages **before commit** (`0` damage to `Owner B`), increment `MeterLedger::live_promise_faults`, and return `ActReceipt::AssumptionInvalidated` (under `Pin`) or `ActReceipt::PromiseFault` (under `Follow` / direct calls).
  - Serialized `GovernanceGate` (including `next_ticket`) inside `SpaceSnapshot` and enforced exact ticket matching in `ReplayTape`, guaranteeing literal JSON and receipt continuity (`[1, 2, 3] -> 4`) across cold snapshot restores.
  - Added pre-output `Promise` validity gating on `SideEffectClass::Irreversible` `BoundaryDevice`s (*TxOS* / *Speculator* output-commit boundary).
- **Hierarchical Stateful Composition (`ReactiveObserveIr::EdgeToggle`) & Four Day-2 Epistemic Regimes (`lo-ir`, `lo-kernel`, `lo-constructors`, `packages/facilitated_two_day/`)**:
  - Added domain-agnostic 1-bit edge-triggered T-flip-flop observer IR (`ReactiveObserveIr::EdgeToggle`) with `.lo` decompilation (`pretty.rs`) and `lifeop freeze` static parser round-trip (`lo-lang`).
  - Expanded Day 2 into **Four Honest Epistemic Regimes**: **Regime A** (`0`-order direct reuse), **Regime B** (`L1b` spatial `TapExaptation`), **Regime C** (`L1c` temporal `EdgeToggle` behind Day 1's `safe_window_sense`, achieving `100%` cool-slot precision where 0-memory spatial tap fails), and **Regime D** (private sequence coprime to the 3-slot bus -> honest `Err(LoError::CalibrationFailed)`, `0%` fake shortcut).
- **Unified `DevelopmentalConstructor` (`develop(intent = "...")`), Userland `.lo` Constructors & Two-Column Physical Actuation Accounting (`lo-constructors`, `lo-lang`)**:
  - Charged **every** base `MountedPackage` `ActPort` execution (including `micro_ping` pulses inside inherited `ObservePort` evaluations!) to `MeterLedger::physical_actuations` and `SynthesisBudget` (`exploratory_trials + inherited_sensor_actuations = total_physical_actuations <= 16` for Day-2 `L1b`, beating Cold-Start's `24–30` actuations on an identical unified ruler).
  - Replaced separate per-phase strategy hints in `session.lo` with a single unified `develop(intent = "...")` (`DevelopmentalConstructor`), and exposed userland `.lo` constructor primitives (`alloc_cell`, `publish_observe`, `publish_act`) for authoring custom constructors without recompiling Rust.

## [0.3.0-alpha.1] - 2026-12-09

### Changed (Breaking Clean-Sheet Target-Machine Generalization)
- **Zero Demo-Specific Opcodes (`lo-ir`, `lo-kernel`, `lo-lang`)**: Removed `BaseUnitAction` completely. All `.lo` `Unit` packages now compile to domain-agnostic target-machine IR (`RuleStmt::{SetCell, EmitDelayed, If, HesitateIf, InvokeBound, Repeat}`, `SignalTrigger`, `OpGraph` with `IrOp::Arg`).

### Added
- **Anti-Corruption Governance (`replay / pin / follow`), Cold Snapshots & `.lo` Decompiler (`lo-ir`, `lo-kernel`, `lo-cli`)**:
  - `BindingPolicy::Pin` (immutable audited revision + boundary witness verification raising `ActReceipt::AssumptionInvalidated` on external partner drift) and `BindingPolicy::Follow` (safe `Hesitate` braking + `ShadowSpace` re-calibration to `revision + 1`).
  - Chandy-Lamport consistent-cut `SpaceSnapshot` (`save_snapshot_json` / `load_snapshot_json`, preserving in-flight delayed messages $Q_{uv}(K)$), `< 0.1 ms` `checkpoint()` / `restore_checkpoint()`, and hermetic `ReplayTape` (`verify_replay_tape`).
  - Readable `.lo` source decompiler (`export_unit_as_lo`, `lifeop inspect`, `lifeop freeze`, C-ABI `lo_inspect_lo_path_json`) verified via static re-mount round-trip with constructors disabled.
- **Trouble-Driven Parsimony Ladder & Two-Day Facilitated Variation (`lo-constructors`, `packages/facilitated_two_day/`)**:
  - `ParsimonyConstructor`: `0`-probe silence when `frustration_count == 0`; automatic `L0` (`OpenLoopCalibratedSequence`, `0` sensors, `<= 5` probes) when unshared; `L1` passive guard; and `L2` non-destructive `ActiveProbeEcho` + intermediate `raw_echo_tap` when blind open-loop actuation violates a co-resident owner's `Promise`.
  - `TapExaptationConstructor` & `packages/facilitated_two_day/`: multi-seed Two-Day suite across 3 honest Day-2 regimes (Regime A `0`-probe reuse, Regime B tight-budget `TapExaptation` beating cold-start and 1-bit/flat-log caches, Regime C honest `CalibrationFailed` on orthogonal `b_thermal_grade`) plus same-`Space` live partner polarity flip.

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
