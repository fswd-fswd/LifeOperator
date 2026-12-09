# ARCHITECTURE — Living Target Machine, Transactional `Promise` Governance & Developmental Hierarchy (`v0.3.1-alpha.1`)

This document specifies the target-machine instruction set, transactional `Promise` commit protection, Chandy-Lamport snapshot semantics, two-column physical actuation accounting, and unified developmental constructors implemented across the nine crates of **LifeOperator `v0.3.1-alpha.1`**.

```mermaid
flowchart TD
    subgraph Host["Host Hardware & Drivers (Linux / Windows / macOS / NVIDIA CUDA)"]
        CPU["64-Bit CPU & Exact Symbolic Devices"]
        GPU["Optional CUDA sm_80 Batch Kernels (lo-cuda)"]
    end

    subgraph Core["lo-core: Substrate Primitives & Metering"]
        Val["Mergeable Value Lattice & Typed IDs (UnitId, JunctionId)"]
        Prov["ProvenanceCone & Finite-Window TemporalTrace (prune_expired_at)"]
        Chart["Capability Charter (Rights::CONSTRUCT) & Two-Column MeterLedger"]
    end

    subgraph IR["lo-ir: General Target-Machine IR & .lo Decompiler"]
        Rule["RuleStmt (SetCell, EmitDelayed, If, HesitateIf, InvokeBound, Repeat) & SignalTrigger"]
        Graph["OpGraph (Dual-Number Jacobians + Exact i128 Eval + IrOp::Arg)"]
        React["ReactiveObserveIr (ActiveProbeEcho, TapExaptation, EdgeToggle) & BindingPolicy (Pin / Follow)"]
        Pretty["Human-Readable .lo Decompiler (pretty.rs -> lifeop inspect / freeze)"]
    end

    subgraph Kernel["lo-kernel: Transactional Governed Resident Unit Runtime"]
        Unit["Authority Boundaries (private_cells) & Transactional Promise Commit Gate (0-Clobber Rollback)"]
        Snap["Chandy-Lamport SpaceSnapshot (In-Flight Q_uv(K) + Exact GovernanceGate Tickets) & ReplayTape"]
        Cap["Non-Omniscient JunctionView & Shadow-Checkpointed ConstructCap"]
    end

    subgraph Growth["lo-constructors & lo-evolve: Unified Developmental Engines"]
        Dev["DevelopmentalConstructor (Silence -> L0 -> L1a Reuse -> L1b Spatial Tap -> L1c EdgeToggle -> L2)"]
        Null["Commitment-Nullspace Genesis (J_P v = 0, J_Y v != 0) & TutorSession::detach"]
    end

    subgraph Surface["lo-lang, lo-ffi, lo-cli: General .lo Compiler & Tooling"]
        Lang["General .lo Unit / Session / Userland Constructors / Static Freeze Round-Trip Compiler"]
        FFI["C-ABI Shared Library & Zero-Dependency Python SDK (0.3.1a1)"]
    end

    Host --> Core --> IR --> Kernel --> Growth --> Surface
```

---

## 1. Domain-Agnostic Target Machine & Transactional `Promise` Safety (`lo-ir`, `lo-kernel`)

1. **Zero Application-Specific Opcodes**: `lo-ir` and `lo-kernel` contain **zero** demo-specific primitives. Every `.lo` `Unit` compiles to general `RuleStmt` programs (`SetCell`, `EmitDelayed`, `If`, `HesitateIf`, `InvokeBound`, `Repeat`), event-driven `SignalTrigger`s (`on_signal`), and `OpGraph` expressions (`IrOp::Arg`, exact `i128` arithmetic, dual-number Jacobians).
2. **Authority Boundaries vs. Functional Organ Boundaries**:
   - Each `Unit` enforces strict authority isolation over `private_cells: BTreeSet<CellId>` (physically invisible to `JunctionView` and external callers; writable only by the `Unit`'s owner via `owner_write_unit_cell` or the `Unit`'s own handlers).
   - Circuits grown at an authorized `Junction` form first-class `Unit`s (`UnitOrigin::GrownAtJunction`) bridging member `Unit`s purely through public ports and pin-to-pin `ContactCoupling` wires.
3. **Transactional OS `Promise` Commit Gate (*TxOS* / *Speculator* Model)**:
   - On every live `ActPort` transaction (`shadow_trial_depth == 0`), `lo-kernel` snapshots `FiberState` prior to execution and evaluates `check_pinned_promises_ok(fiber)` prior to commit.
   - If a live invocation trips any co-resident owner's pinned `Promise` — even when an adversarial **in-vocabulary echo swap** (`"ECHO_BUSY" <-> "ECHO_COLD"`) fools an older `rev = 1` sensor — `lo-kernel` **atomically rolls back `FiberState` traces and queued messages before commit (`0` clobbers on `Owner B`)**, increments `meter.live_promise_faults += 1`, and returns `ActReceipt::AssumptionInvalidated` (under `Pin`) or `ActReceipt::PromiseFault` (under `Follow` / direct calls).
   - External `SideEffectClass::Irreversible` `BoundaryDevice`s are pre-output gated by `GovernanceGate` and `check_pinned_promises_ok`.

---

## 2. Anti-Corruption Governance: `replay`, `pin`, `follow`, Exact Snapshots & `.lo` Freeze (`lo-kernel`, `lo-ir`)

1. **Three Explicit Binding Policies**:
   - **`replay`** (`ReplayTape` + `Space::verify_replay_tape`): Captures an initial consistent-cut `SpaceSnapshot` and boundary invocations, verifying deterministic reproduction step by step (including exact `GovernanceGate` ticket IDs).
   - **`pin`** (`BindingPolicy::Pin { target_port, pinned_revision, verify_witness: true }`): Dispatches strictly to the immutable `ClosedLoopActionIr` recorded at `pinned_revision`, returning `ActReceipt::AssumptionInvalidated` on partner drift (`0` code mutation, `0` silent wrong commits, `0` co-resident clobbers).
   - **`follow`** (`BindingPolicy::Follow { required_intent }`): Resolves the latest active revision for `required_intent`, trapping/braking safely on drift and recording `frustration_count` so a junction constructor can calibrate `revision + 1` in `ShadowSpace`.
2. **Exact Consistent-Cut Snapshots (`SpaceSnapshot`)**: `save_snapshot_json` and `load_snapshot_json` serialize all `Unit`s, `pinned_revisions`, `GovernanceGate` state (including `next_ticket`), un-evicted `TemporalTrace`s, and **in-flight delayed messages (`pending_messages`, $Q_{uv}(K)$)** for literal post-restore state and ticket continuity.
3. **Transparent `.lo` Decompilation (`export_unit_as_lo` / `lifeop freeze`)**: Any grown `Unit` (including `active_probe`, `tap_exapt`, and `edge_toggle` observers) exports directly to standalone, re-mountable `.lo` source text that executes identically in a fresh `Space` with constructors disabled.

---

## 3. Unified `DevelopmentalConstructor`, Userland `.lo` Constructors & Two-Column Metering (`lo-constructors`, `lo-lang`)

All constructors operate strictly via `(&JunctionView, &mut ConstructCap, &mut SynthesisBudget)` (**zero `&Space` / `&mut Space` access**):
1. **Transparent Two-Column Physical Actuation Accounting**: Whenever any `UnitOrigin::MountedPackage` base `ActPort` executes (including active `micro_ping` pulses inside inherited `ObservePort` evaluations!), `Space` charges `meter.physical_actuations += 1`. `SynthesisBudget::eval_observer_counted` enforces a single unified actuation ceiling (`exploratory_trials + inherited_sensor_actuations = total_physical_actuations`).
2. **Unified Developmental Climb (`DevelopmentalConstructor` / `develop(intent = "...")`)**:
   - **Silence**: `0` actuations and `0` cells when `frustration_count == 0`.
   - **Compositional Hierarchy over Inherited Sense Organs (`L1a -> L1b -> L1c`)**:
     - **L1a (`Direct Reuse`)**: `0` new cells when the upstream 1-bit sensor already suffices (**Regime A**).
     - **L1b (`TapExaptation`)**: `1` cell tapping `raw_echo_tap` within `<= 16` total physical actuations (**Regime B**).
     - **L1c (`EdgeToggle`)**: `3` local cells attaching a homing-calibrated 1-bit edge-triggered T-flip-flop behind the upstream sensor across 3 verified cycles (**Regime C**: $\text{Action} \to \text{Sense Organ} \to \text{Internal State Model}$).
     - **Honest Refusal (**Regime D**)**: Returns `Err(LoError::CalibrationFailed)` when neither spatial tap values nor 1-bit edge histories separate an uncorrelated coprime target.
   - **De Novo / Drift-Healing Ladder (`L0 -> L1 Passive -> L2 ActiveProbeEcho`)**: Selects `L0` open-loop (`<= 5` actuations, `0` cells) when unshared, `L1` passive status when informative, or `L2` active-probe synthesis when shared/drifted.
3. **Userland `.lo` Constructor Primitives**: Researchers can author custom non-omniscient constructors directly in `.lo` using `alloc_cell`, `publish_observe`, and `publish_act` without recompiling Rust.

---

## 4. Commitment-Nullspace Genesis (`> 2^53` `i128`) & `TutorSession::detach` (`lo-evolve`, `lo-cuda`)

Preserves all `M0–M1` guarantees: Gram-Jacobi SVD commitment-nullspace discovery ($\ker(J_P) \cap \text{supp}(J_Y)$), bit-exact `i128` integer lattice rationalization above $2^{53}$, counterfactual `ShadowSpace` minimal-guard extraction, ownership-consuming `TutorSession::detach` (`0` post-detach LLM calls), and optional `--features cuda` `sm_80` GPU batch kernels.
