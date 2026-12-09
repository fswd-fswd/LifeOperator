# ARCHITECTURE — Formal Runtime & Constructor Specification (`v0.2.0-alpha`)

This document specifies the systems invariants and mathematical contracts implemented across the nine crates of the **LifeOperator `v0.2.0-alpha`** workspace.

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

    subgraph IR["lo-ir: Unified Transparent IR"]
        Graph["OpGraph (Dual-Number Jacobians + Exact i128 Eval)"]
        React["ReactiveObserveIr (ActiveProbeEcho) & ClosedLoopActionIr"]
        Tree["CrystallizedTree (Causal Guards + SideExit)"]
    end

    subgraph Kernel["lo-kernel: Resident Unit Runtime"]
        Unit["Unified First-Class Unit (Mounted .lo == Junction-Grown)"]
        Sched["Finite-Delay Message Scheduler (d) & ResponsivenessPromise"]
        Cap["Non-Omniscient JunctionView & ConstructCap (No &mut Space)"]
    end

    subgraph Growth["lo-constructors & lo-evolve: Developmental Engines"]
        Obs["ActiveObserverConstructor & ActionChainConstructor"]
        Null["Commitment-Nullspace Genesis (J_P v = 0, J_Y v != 0)"]
        Crys["ShadowSpace Guard Extractor & Ownership TutorSession::detach"]
    end

    subgraph Surface["lo-lang, lo-ffi, lo-cli: Modular Packages & Tooling"]
        Lang["Modular .lo Unit / Session / Space Compiler"]
        FFI["C-ABI Shared Library & Zero-Dependency Python SDK"]
    end

    Host --> Core --> IR --> Kernel --> Growth --> Surface
```

---

## 1. Unified First-Class `Unit` & Finite-Window Causality (`lo-core`, `lo-kernel`)

### 1.1 Everything Grown Is a `Unit`
A longstanding failure mode of "self-adaptive" runtimes is segregating human-written modules from runtime-synthesized glue. In `lo-kernel`:
- An independently mounted `.lo` file (`UnitOrigin::MountedPackage`) and a circuit grown at a contact surface (`UnitOrigin::GrownAtJunction`) are both stored in `Space.units: BTreeMap<UnitId, Unit>`.
- Every `Unit` encapsulates `private_cells: BTreeSet<CellId>` (physically excluded from all junction views and external reads), exports typed `ObservePort`s and `ActPort`s (with externally verifiable `EffectContract`s), records directed `DependencyLink`s for cross-scale composition (`J_AB -> ConsumerC -> DownstreamD`), and supports in-place surgical ablation (`Space::set_unit_active(unit_id, false)`).

### 1.2 Physical Trace Eviction Before Delayed Arrival ($d$ vs. $W$)
Each contact `Junction` operates under a local trace retention window $W$ (`trace_window_ms`) and physical signal transport delay $d$ (`transport_delay_ms`). When `Space::advance_until(fiber, target_ms)` processes an arriving message at timestamp $t_{\text{arrive}} = t_{\text{emit}} + d$:
1. **Eviction Runs First**: `TemporalTrace::prune_expired_at(t_arrive)` physically removes every trace sample with $t_{\text{arrive}} - t_{\text{sample}} > W$.
2. **Causal Consequence**: If $d > W$, the originating probe stimulus emitted at $t_{\text{emit}}$ is already physically gone from `FiberState` when the echo lands at $t_{\text{arrive}}$. Local constructors receive `surviving_stimuli = []` and fail with `LoError::TraceExpired` unless an intermediate relay state was allocated within range.

### 1.3 Zero-Omniscience `JunctionView` & `ConstructCap`
External constructors in `crates/lo-constructors` implement:
```rust
pub trait LocalConstructorUnit {
    fn attempt_local_growth(
        &self,
        view: &JunctionView,
        cap: &mut ConstructCap<'_>,
        budget: &mut SynthesisBudget,
    ) -> Result<SynthesisReport, LoError>;
}
```
- `JunctionView` contains **no reference to `Space`**, **no private/sealed cells**, **no expired trace samples**, and **no `BaseUnitAction` implementation AST** (preventing a constructor from peeking at a neighbor's `0/1` readiness convention).
- `ConstructCap<'_>` keeps its `Space` handle module-private inside `lo-kernel`, exposing only kernel-checked `alloc_local_state`, `issue_probe`, `eval_observe_port`, `publish_observe_port`, and `publish_act_port`.

---

## 2. Active Sensing ("Action as a New Sense Organ") & Closed-Loop Calibration (`lo-ir`, `lo-constructors`)

1. **`ReactiveObserveIr::ActiveProbeEcho`**: When passive status cells have zero mutual information with downstream outcomes (e.g., `b_public_status == "IDLE"` in both armed and unarmed states), `ActiveObserverConstructor` tests `is_probe_safe` actions within `SynthesisBudget`, discovers that firing `UnitA::micro_ping` elicits distinct surviving echoes across hidden states, allocates 1 persistent state cell at the junction, and publishes a verified `ObservePort`.
2. **Semantic Grounding vs. Honest Unanchored Discovery**:
   - When an external `EffectContract` witness (`b_external_outcome == "COMMITTED"`) is visible at the junction, the observer grounds its polarity (`SemanticAnchor::Anchored`), and `ActionChainConstructor` calibrates `ClosedLoopActionIr::PreconditionFeedbackChain` automatically — even when a swapped partner (`02_unit_b_inverted.lo`) inverts `0/1` and renames echo tokens.
   - When no external witness is visible, `ActiveObserverConstructor` still discovers the dynamical separation as **`SemanticAnchor::DistinguishableUnanchored`**, while `ActionChainConstructor` refuses to fabricate external semantics (`Err(LoError::CalibrationFailed)`).
3. **Dynamic `ResponsivenessPromise` & Downward Causation**:
   - Static invariants $P(x) = c$ could be trivially satisfied by freezing a module. `ResponsivenessPromise` verifies on a shadow fiber clone that original owners (`owner_a`) can actively sweep setpoints (`set_target_rate`) and observe faithful tracking on `readout_cell` before any grown port is published.
   - Upper-layer invocations by `ConsumerC` write `DownwardFeedbackSample`s back into `J_AB` (including safe probe hesitations when `Owner_A` pushes `a_actual_rate` above `max_safe_rate`).

---

## 3. Commitment-Nullspace Port Genesis & Exact `i128` Lattices (`lo-ir`, `lo-evolve`)

Given stacked `Promise` commitments $P(x) = c \in \mathbb{R}^m$ with dual-number Jacobian $J_P(x) \in \mathbb{R}^{m \times n}$ and downstream observable Jacobian $J_Y(x) \in \mathbb{R}^{q \times n}$ evaluated in the live `FiberIrView` (preserving ambient context multipliers):
1. Self-contained Gram-Jacobi SVD computes $\mathbf{P}_{\text{null}} = I_n - J_P^\dagger J_P$ and decomposes $G_{\text{eff}} = J_Y \mathbf{P}_{\text{null}} = U \Sigma V^\top$.
2. Right singular vectors with $\sigma_i > \tau_{\text{gain}}$ and $\|J_P v_i\|_2 \le \tau_{\text{null}}$ become orthogonal `EmergentPort`s (`Apoptosis` prunes zero-gain noise).
3. For 64-bit `ExactInt` cells (including values $> 2^{53}$ where IEEE-754 `f64` rounds low bits), `OpGraph::eval_exact_i128` and primitive integer lattice steps steer coordinates bit-exactly with zero `f64` conversion.

---

## 4. Scale/Clone-Invariant Governance & Ownership Tutor Detachment (`lo-kernel`, `lo-evolve`)

- **Consequence-Quotiented Governance**: Proposals are clustered by consequence before computing dimensionless clash energy, ensuring 100 duplicate synonym drives produce zero false paralysis while genuine incompatible ties trap into `ActionDecision::Hesitate`.
- **Counterfactual `ShadowSpace` & `TutorSession::detach`**: Single-channel counterfactual perturbations inside `fork_shadow` (with `Sealed` cells stripped) discard spurious confounders (`/ink_color`), compile guarded `CrystallizedTree` fast paths, and consume `TutorSession<T>` **by value** (`session.detach(&mut space)`), guaranteeing `0` post-detach Tutor invocations.
