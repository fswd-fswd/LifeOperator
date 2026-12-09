# ARCHITECTURE — Living Target Machine, Parsimony Ladder & Governance Specification (`v0.3.0-alpha.1`)

This document specifies the target-machine instruction set, anti-corruption governance protocols, Chandy-Lamport snapshot semantics, and non-omniscient constructors implemented across the nine crates of **LifeOperator `v0.3.0-alpha.1`**.

```mermaid
flowchart TD
    subgraph Host["Host Hardware & Drivers (Linux / Windows / macOS / NVIDIA CUDA)"]
        CPU["64-Bit CPU & Exact Symbolic Devices"]
        GPU["Optional CUDA sm_80 Batch Kernels (lo-cuda)"]
    end

    subgraph Core["lo-core: Substrate Primitives"]
        Val["Mergeable Value Lattice & Typed IDs (UnitId, JunctionId)"]
        Prov["ProvenanceCone & Finite-Window TemporalTrace (prune_expired_at)"]
        Chart["Capability Charter (Rights::CONSTRUCT) & Sealed Protection"]
    end

    subgraph IR["lo-ir: General Target-Machine IR & .lo Decompiler"]
        Rule["RuleStmt (SetCell, EmitDelayed, If, HesitateIf, InvokeBound, Repeat) & SignalTrigger"]
        Graph["OpGraph (Dual-Number Jacobians + Exact i128 Eval + IrOp::Arg)"]
        React["ReactiveObserveIr (ActiveProbeEcho + raw_echo_tap, TapExaptation) & BindingPolicy (Pin / Follow)"]
        Pretty["Human-Readable .lo Decompiler (pretty.rs -> lifeop inspect / freeze)"]
    end

    subgraph Kernel["lo-kernel: Governed Resident Unit Runtime"]
        Unit["Authority Boundaries (private_cells) vs. Grown Junction Organs (pinned_revisions)"]
        Snap["Chandy-Lamport SpaceSnapshot (In-Flight Q_uv(K)) & Hermetic ReplayTape"]
        Cap["Non-Omniscient JunctionView & Shadow-Checkpointed ConstructCap"]
    end

    subgraph Growth["lo-constructors & lo-evolve: Trouble-Driven Developmental Engines"]
        Pars["ParsimonyConstructor (0-Probe Silence -> L0 Open-Loop -> L1 Passive -> L2 Active + Tap)"]
        Exapt["TapExaptationConstructor (Day-2+ Facilitated Variation & Orthogonal Honesty Check)"]
        Null["Commitment-Nullspace Genesis (J_P v = 0, J_Y v != 0) & TutorSession::detach"]
    end

    subgraph Surface["lo-lang, lo-ffi, lo-cli: General .lo Compiler & Tooling"]
        Lang["General .lo Unit / Session / Guest Constructor / Static Freeze Round-Trip Compiler"]
        FFI["C-ABI Shared Library & Zero-Dependency Python SDK (0.3.0a1)"]
    end

    Host --> Core --> IR --> Kernel --> Growth --> Surface
```

---

## 1. Domain-Agnostic Target Machine & Authority vs. Organ Boundaries (`lo-ir`, `lo-kernel`)

1. **Zero Application-Specific Opcodes**: `lo-ir` and `lo-kernel` contain **zero** demo-specific primitives. Every `.lo` `Unit` compiles to general `RuleStmt` programs (`SetCell`, `EmitDelayed`, `If`, `HesitateIf`, `InvokeBound`, `Repeat`), event-driven `SignalTrigger`s (`on_signal`), and `OpGraph` expressions (`IrOp::Arg`, exact `i128` arithmetic, dual-number Jacobians).
2. **Authority Boundaries vs. Functional Organ Boundaries**:
   - Each `Unit` enforces strict authority isolation over `private_cells: BTreeSet<CellId>` (physically invisible to `JunctionView` and external callers; writable only by the `Unit`'s owner via `owner_write_unit_cell` or the `Unit`'s own handlers).
   - Circuits grown at an authorized `Junction` form first-class `Unit`s (`UnitOrigin::GrownAtJunction`) that bridge member `Unit`s purely through public ports and pin-to-pin `ContactCoupling` wires — never collapsing authority into an unguarded global pool.
3. **Physical Finite-Window Eviction ($d$ vs. $W$)**: Inside `Space::advance_until`, `TemporalTrace::prune_expired_at(t_arrive)` executes *before* message delivery; if transport delay $d > W$, causal stimulus traces expire physically (`LoError::TraceExpired`).

---

## 2. Anti-Corruption Governance: `replay`, `pin`, `follow`, Cold Snapshots & `.lo` Freeze (`lo-kernel`, `lo-ir`)

1. **Three Explicit Binding Policies**:
   - **`replay`** (`ReplayTape` + `Space::verify_replay_tape`): Captures an initial consistent-cut `SpaceSnapshot` and boundary invocations, verifying deterministic reproduction step by step.
   - **`pin`** (`BindingPolicy::Pin { target_port, pinned_revision, verify_witness: true }`): Dispatches strictly to the immutable `ClosedLoopActionIr` and immutable `ObservePortId` recorded at `pinned_revision`. If external partner drift invalidates the `EffectContract` or echo alphabet, `pin` never mutates code and never silently outputs wrong answers — returning `ActReceipt::AssumptionInvalidated`.
   - **`follow`** (`BindingPolicy::Follow { required_intent }`): Resolves the latest active revision for `required_intent`, safely braking (`ActReceipt::Hesitated`) on drift and recording `frustration_count` so a junction constructor can calibrate `revision + 1` in `ShadowSpace`.
2. **Chandy-Lamport Consistent-Cut Snapshots (`SpaceSnapshot`)**: `save_snapshot_json` and `load_snapshot_json` serialize all `Unit`s, `pinned_revisions`, un-evicted `TemporalTrace`s, and **in-flight delayed messages (`pending_messages`, $Q_{uv}(K)$)** for lossless cold-start continuation and `< 0.1 ms` `restore_checkpoint` rollback.
3. **Transparent `.lo` Decompilation (`export_unit_as_lo` / `lifeop freeze`)**: Any grown `Unit` exports directly to standalone, re-mountable `.lo` source text that executes identically in a fresh `Space` with constructors disabled.

---

## 3. Trouble-Driven Parsimony Ladder & Day-2 `TapExaptation` (`lo-constructors`)

All constructors operate strictly via `(&JunctionView, &mut ConstructCap, &mut SynthesisBudget)` (**zero `&Space` / `&mut Space` access**):
1. **Trouble-Driven Silence**: When `require_frustration && view.frustration_count == 0`, constructors execute **`0` probes and allocate `0` cells**.
2. **Parsimony Ladder (`ParsimonyConstructor`)**:
   - **Level 0 (`OpenLoopCalibratedSequence`)**: Tests open-loop `(prep_act -> commit_act)` candidates inside reversible `ShadowSpace` checkpoints (`begin_shadow_trial` / `rollback_shadow_trial`). Selected automatically (`0` cells, `0` sensors, `<= 5` probes) whenever open-loop actuation achieves `EffectContract` without violating any co-resident `Promise`.
   - **Level 1 (`GraphEval` / `TemporalLatch`)**: Selected (`0` runtime probes) when passive visible history already separates outcomes.
   - **Level 2 (`ActiveProbeEcho` + `raw_echo_tap`)**: Selected *only* when L0 violates a co-resident `Promise` (or fails outcomes) and L1 is blind. Allocates both a 1-bit `ObservePort` and an accessible intermediate `raw_echo_tap` cell.
3. **Cross-Day Facilitated Variation (`TapExaptationConstructor`)**: Reuses Day 1's verified non-destructive `upstream_obs` and taps `raw_echo_tap` (`ReactiveObserveIr::TapExaptation`) to calibrate finer Day-2 sub-state distinctions within tight probe budgets (`<= 10` probes), while checking held-out second-cycle consistency so orthogonal unobservable properties honestly return `Err(LoError::CalibrationFailed)`.

---

## 4. Commitment-Nullspace Genesis (`> 2^53` `i128`) & `TutorSession::detach` (`lo-evolve`, `lo-cuda`)

Preserves all `M0–M1` guarantees: Gram-Jacobi SVD commitment-nullspace discovery ($\ker(J_P) \cap \text{supp}(J_Y)$), bit-exact `i128` integer lattice rationalization above $2^{53}$, counterfactual `ShadowSpace` minimal-guard extraction, ownership-consuming `TutorSession::detach` (`0` post-detach LLM calls), and optional `--features cuda` `sm_80` GPU batch kernels.
