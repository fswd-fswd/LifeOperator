# ARCHITECTURE — Living Target Machine, Transactional `Promise` Governance & Developmental Hierarchy (`v0.3.2-alpha.1`)

This document specifies the target-machine instruction set, compile-time capability tokens, pre-execution physical actuation ceiling, transactional `Promise` commit protection, Chandy-Lamport snapshot semantics, and unified developmental constructors implemented across the nine crates of **LifeOperator `v0.3.2-alpha.1`**.

```mermaid
flowchart TD
    subgraph Host["Host Hardware & Drivers (Linux / Windows / macOS / NVIDIA CUDA)"]
        CPU["64-Bit CPU & Exact Symbolic Devices"]
        GPU["Optional CUDA sm_80 Batch Kernels (lo-cuda)"]
    end

    subgraph Core["Ring 0a — lo-core: Substrate Primitives & Metering"]
        Val["Mergeable Value Lattice & Typed IDs (UnitId, JunctionId)"]
        Prov["ProvenanceCone & Finite-Window TemporalTrace (prune_expired_at)"]
        Chart["Capability Charter (Rights::CONSTRUCT) & Two-Column MeterLedger"]
    end

    subgraph IR["Ring 0b — lo-ir: General Target-Machine IR & .lo Decompiler"]
        Rule["RuleStmt (SetCell, EmitDelayed, If, HesitateIf, InvokeBound, Repeat) & SignalTrigger"]
        Graph["OpGraph (Dual-Number Jacobians + Exact i128 Eval + IrOp::Arg)"]
        React["ReactiveObserveIr (ActiveProbeEcho, TapExaptation, EdgeToggle) & BindingPolicy (Pin / Follow)"]
        Pretty["Human-Readable .lo Decompiler (pretty.rs -> lifeop inspect / freeze)"]
    end

    subgraph Kernel["Ring 0c — lo-kernel: Transactional Governed Resident Unit Runtime"]
        Unit["Authority Boundaries (private_cells), Pre-Execution Actuation Ceiling & Transactional Promise Gate"]
        Snap["Chandy-Lamport SpaceSnapshot (In-Flight Q_uv(K) + Exact GovernanceGate Tickets) & ReplayTape"]
        Cap["Non-Omniscient JunctionView, ConstructCap & Opaque Linear ShadowTrialToken"]
    end

    subgraph Growth["Ring 1 — lo-constructors & lo-evolve: Unified Developmental Engines"]
        Dev["DevelopmentalConstructor (Silence -> L0 -> L1a Reuse -> L1b Spatial Tap -> L1c EdgeToggle -> L2)"]
        Null["Commitment-Nullspace Genesis (J_P v = 0, J_Y v != 0) & TutorSession::detach"]
    end

    subgraph Surface["Ring 1/2 — lo-lang, lo-ffi, lo-cli: General .lo Compiler & Tooling"]
        Lang["General .lo Unit / Session / Userland Constructors / Static Freeze Round-Trip Compiler"]
        FFI["C-ABI Shared Library & Zero-Dependency Python SDK (0.3.2a1)"]
    end

    Host --> Core --> IR --> Kernel --> Growth --> Surface
```

---

## 1. Domain-Agnostic Target Machine, Capability Opacity & Transactional `Promise` Safety (`lo-ir`, `lo-kernel`)

1. **Zero Application-Specific Opcodes**: `lo-ir` and `lo-kernel` contain **zero** demo-specific primitives. Every `.lo` `Unit` compiles to general `RuleStmt` programs (`SetCell`, `EmitDelayed`, `If`, `HesitateIf`, `InvokeBound`, `Repeat`), event-driven `SignalTrigger`s (`on_signal`), and `OpGraph` expressions (`IrOp::Arg`, exact `i128` arithmetic, dual-number Jacobians).
2. **Compile-Time Non-Omniscient Capability Boundary (`ConstructCap` + `ShadowTrialToken`)**:
   - Each `Unit` enforces strict authority isolation over `private_cells: BTreeSet<CellId>` (excluded from `JunctionView` and unreadable by external `Unit`s).
   - `ConstructCap::begin_shadow_trial(&mut self) -> ShadowTrialToken` wraps `SpaceSnapshot` inside a `pub(crate)` private field (without `Clone`, `Serialize`, or field-leaking `Debug`), making it a **compile-time guarantee** that external Rust constructors cannot read private neighbor cells via shadow-trial checkpoints.
3. **Host-Locked Pre-Execution Physical Actuation Ceiling (`Space::open_construct_cap_with_actuation_limit`)**:
   - The host opens `ConstructCap` with an immutable `hard_actuation_ceiling`, while `ConstructCap::with_tightened_actuation_limit` permits only monotonic intersection (`min`) — exposing zero public method to raise or clear the ceiling.
   - At the entry of `Space::invoke_act_port_revision`, **before** incrementing `meter.physical_actuations` or executing any statement of a `UnitOrigin::MountedPackage` base `ActPort`, `lo-kernel` checks `active_actuation_ceiling`, returning `Err(LoError::QuotaExceeded)` with **`0` extra physical actuations emitted** even against an untrusted custom Rust constructor.
4. **Transactional OS `Promise` Commit Gate (*TxOS* / *Speculator* Model)**:
   - On every outermost live `ActPort` transaction (`shadow_trial_depth == 0`), `lo-kernel` snapshots `FiberState` prior to execution and checks `check_pinned_promises_ok(fiber)` prior to commit.
   - If a live invocation trips any co-resident owner's pinned `Promise` — even when an adversarial **in-vocabulary echo swap** (`"ECHO_BUSY" <-> "ECHO_COLD"`) fools an older `rev = 1` sensor — `lo-kernel` **atomically rolls back `FiberState` traces and queued messages before commit (`0` clobbers on `Owner B`)**, increments `meter.live_promise_faults += 1`, and returns `ActReceipt::AssumptionInvalidated` (under `Pin`) or `ActReceipt::PromiseFault` (under `Follow` / direct calls).

---

## 2. Anti-Corruption Governance: `replay`, `pin`, `follow`, Exact Snapshots & `.lo` Freeze (`lo-kernel`, `lo-ir`)

1. **Three Explicit Binding Policies**:
   - **`replay`** (`ReplayTape` + `Space::verify_replay_tape`): Captures an initial consistent-cut `SpaceSnapshot` and boundary invocations, verifying deterministic reproduction step by step (including exact `GovernanceGate` ticket IDs).
   - **`pin`** (`BindingPolicy::Pin { target_port, pinned_revision, verify_witness: true }`): Dispatches strictly to the immutable `ClosedLoopActionIr` recorded at `pinned_revision`, returning `ActReceipt::AssumptionInvalidated` on partner drift (`0` code mutation, `0` silent wrong commits, `0` co-resident clobbers).
   - **`follow`** (`BindingPolicy::Follow { required_intent }`): Resolves the latest active revision for `required_intent`, safely braking/faulting on drift and incrementing `frustration_count` so an explicit `develop(...)` pass can calibrate `revision + 1` in `ShadowSpace`.
2. **Exact Consistent-Cut Snapshots (`SpaceSnapshot`)**: `save_snapshot_json` and `load_snapshot_json` serialize all `Unit`s, `pinned_revisions`, `GovernanceGate` state (`next_ticket`), un-evicted `TemporalTrace`s, and **in-flight delayed messages (`pending_messages`, $Q_{uv}(K)$)** for bit-exact cold JSON deserialization and ticket continuity into a fresh `Space`.
3. **Transparent `.lo` Decompilation (`export_unit_as_lo` / `lifeop freeze`)**: Any grown `Unit` (including `active_probe`, `tap_exapt`, and `edge_toggle` observers) exports directly to standalone, re-mountable `.lo` source text that executes identically in a fresh `Space` with constructors disabled.

---

## 3. Unified `DevelopmentalConstructor`, Userland `.lo` Constructors & Exact Actuation Metering (`lo-constructors`, `lo-lang`)

All constructors operate strictly via `(&JunctionView, &mut ConstructCap, &mut SynthesisBudget)` (**zero `&Space` / `&mut Space` access**):
1. **Exact Two-Column Physical Actuation Identity**: Both `SynthesisBudget::issue_probe_counted` and `SynthesisBudget::eval_observer_counted` measure exact deltas of `ConstructCap::physical_actuations_used()` under kernel-enforced pre-execution ceilings, guaranteeing `probes_used == exploratory_trials + inherited_sensor_actuations == delta(meter.physical_actuations)` across every constructor stage (`L0`, `L1a`, `L1b`, `L1c`, `L2`).
2. **Unified Developmental Climb (`DevelopmentalConstructor` / `develop(intent = "...")`)**:
   - **Silence**: `0` actuations and `0` cells when `frustration_count == 0`.
   - **Compositional Hierarchy over Inherited Sense Organs (`L1a -> L1b -> L1c`)**:
     - **L1a (`Direct Reuse`)**: `0` new cells when the upstream 1-bit sensor already suffices (**Regime A**).
     - **L1b (`TapExaptation`)**: `1` cell tapping `raw_echo_tap` within `12–16 <= 16` total physical actuations vs. `22–30` required from Cold-Start across seeds `0–63` (**Regime B**).
     - **L1c (`EdgeToggle`)**: `3` local cells attaching a homing-calibrated 1-bit edge-triggered T-flip-flop behind the upstream sensor across 3 verified cycles (**Regime C**: $\text{Action} \to \text{Sense Organ} \to \text{Internal State Model}$).
     - **Honest Grammar-Boundary Refusal (**Regime D**)**: Returns `Err(LoError::CalibrationFailed)` when neither spatial tap values nor sensor-edge 1-bit histories predict a period-2 slot-clocked sequence (while [`flagship.rs`](crates/lo-cli/src/flagship.rs) verifies `100%` public `b_slot_in`-clocked observability, grounding **Open Constructor Challenge #1**).
   - **De Novo / Drift-Healing Ladder (`L0 -> L1 Passive -> L2 ActiveProbeEcho`)**: Selects `L0` open-loop (`4–6` actuations, `0` cells) when unshared, `L1` passive status when informative, or `L2` active-probe synthesis when shared/drifted.
3. **Userland `.lo` Constructor Primitives**: Researchers can author custom non-omniscient constructors directly in `.lo` using `alloc_cell`, `publish_observe`, and `publish_act` without recompiling Rust.

---

## 4. Commitment-Nullspace Genesis (`> 2^53` `i128`) & `TutorSession::detach` (`lo-evolve`, `lo-cuda`)

Preserves all `M0–M1` guarantees: Gram-Jacobi SVD commitment-nullspace discovery ($\ker(J_P) \cap \text{supp}(J_Y)$), bit-exact `i128` integer lattice rationalization above $2^{53}$, counterfactual `ShadowSpace` minimal-guard extraction, ownership-consuming `TutorSession::detach` (`0` post-detach LLM calls), and optional `--features cuda` `sm_80` GPU batch kernels.
