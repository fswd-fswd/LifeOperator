# ARCHITECTURE — Four Strata, Overlay OS Semantics & Self-Hosting Roadmap (`v0.3.2-alpha.1`)

This document specifies how **LifeOperator** separates immutable **machine physics** from **chemistry**, **biology**, and **optional acceleration jets** across its workspace crates — documenting both what runs deterministically today in `v0.3.2-alpha.1` and the exact boundary where hardcoded organ scaffolding is transitioning into self-hosted `.lo` userland.

---

## 1. Four Architectural Strata & Multi-Host Overlay OS Carriers

An operating system is fundamentally a **semantic contract** defining what a running unit is, how memory and local time work, how capabilities attenuate, and how unfamiliar components interact — not necessarily a bare-metal boot loader on day one. Following Erlang/BEAM and Smalltalk images, LifeOperator compiles a single small Rust core across multiple host carriers while keeping heavy numerics and external teachers outside core physics:

```mermaid
flowchart TD
    subgraph Strata["Core Machine Separation (Enum Zero-Growth Target)"]
        P["Stratum 0 · Machine Physics (lo-core, core of lo-ir & lo-kernel)<br/>Sealed cells · Finite-delay decaying traces · Monotone capabilities & budgets<br/>RuleStmt · Transactional Promise rollback · Pre-output Hesitate · ReplayTape"]
        C["Stratum 1 · Chemistry (High-Designability Motifs)<br/>Latches · Active probe-echo loops · Edge toggles · Eligibility traces<br/>Today: lo-ir enum scaffolding → Next (F1): standard .lo combinator library"]
        B["Stratum 2 · Biology (Constructors, Learning & Ecology)<br/>DevelopmentalConstructor · Nullspace port genesis · Calibration companions<br/>Today: lo-constructors & lo-evolve → Next (F1): self-hosted .lo units"]
        J["Stratum 3 · Optional Speed Jets & External Bridges (lo-cuda, lo-ffi, python/)<br/>Urbit-style native/GPU accelerators & detachable foundation-model teacher ports<br/>Accelerate or bridge without altering Stratum-0 semantics"]
    end

    subgraph Carriers["Multi-Host Carrier Ladder"]
        H1["Browser Playground (WASM, target F2) · Zero-install live experiments"]
        H2["Research CLI & Python Lab (lo-lang, lo-cli, python/) · Running today"]
        H3["Userspace Overlay OS & Shareable Living Images (SpaceSnapshot) · Running foothold"]
        H4["Deferred Horizon · Bare-metal unikernels & asynchronous neuromorphic silicon"]
    end

    P --> C --> B
    J -. "Semantics-preserving acceleration / teacher I/O" .-> C
    J -. "Detachable slow teachers (0 post-detach calls)" .-> B
    B --> H1
    B --> H2
    B --> H3
    H3 -. "Post-core stabilization" .-> H4
```

### Candid Self-Audit: Speed Tricks vs. Content Tricks & The Enum Zero-Growth Rule
- **Speed Tricks (Permitted Everywhere)**: Native Rust evaluation, SVD/CUDA batch kernels (`lo-cuda`), and compiling frozen mature `.lo` organs into native **Jets** only make verified structures run faster without restricting what can evolve.
- **Content Tricks (Must Leave the Physics Kernel)**: In `v0.3.2-alpha.1`, [`RuleStmt`](crates/lo-ir/src/reactive.rs) (`SetCell`, `EmitDelayed`, `If`, `HesitateIf`, `InvokeBound`, `Repeat`) already forms an almost complete local rule calculus, **but** specific sensory and action motifs (`TemporalLatch`, `EventOrder`, `ActiveProbeEcho`, `TapExaptation`, `EdgeToggle` in `ReactiveObserveIr`; `OpenLoopCalibratedSequence`, `GuardedActionSequence`, `PreconditionFeedbackChain` in `ClosedLoopActionIr`) still sit inside `lo-ir` enums alongside a Rust-hosted `DevelopmentalConstructor`.
- **The Self-Hosting Closure Target (`Roadmap F1`)**: Adding three reflection/lifecycle primitives to Stratum 0 — `grow` (instantiate structure inside a membrane), `trial` with `discard | replace | bud` commit modes, and `quote` (structure as value) — turns *"Written Unit == Grown Unit"* from an engineering invariant into a structural theorem, moves all organ motifs and constructors into `.lo` userland, and enforces the **Enum Zero-Growth Criterion** (ten new capabilities = zero new physics IR variants). We explicitly separate **three distinct scientific steps** along that path: *(1) expressible in `.lo`* $\neq$ *(2) discoverable within finite probe budgets* $\neq$ *(3) callable by a stranger and still alive under partner drift*.

---

## 2. Machine Verbs Exposed to Programmers & Experimenters

LifeOperator acts simultaneously as an overlay runtime and an experimental laboratory instrument over living code:

| Machine Verb | Operational Meaning | `v0.3.2` Status |
| :--- | :--- | :--- |
| `mount` | Load a hand-written or previously frozen `.lo` unit with sealed private cells | `🟢 Running` |
| `form_junction` | Bring units into bounded boundary contact under a non-omniscient `JunctionView` | `🟢 Running` |
| `promise` | Commit an invariant (`Promise`) protected by atomic pre-commit rollback | `🟢 Running` |
| `develop` | Trigger budgeted boundary organ synthesis when `frustration_count > 0` | `🟢 Running` (template-backed) |
| `trial` (`ShadowSpace`) | Rehearse candidate actions/circuits inside an isolated snapshot under a hard ceiling | `🟢 Running` |
| `hesitate` (`HesitateIf`) | Halt pre-output before mutating state or firing an irreversible physical device | `🟢 Running` |
| `pin` / `follow` | Lock an audited revision (`pin`) or track ongoing intent adaptation (`follow`) | `🟢 Running` |
| `freeze` | Decompile a runtime-grown `Unit` back into standalone, Git-reviewable `.lo` code | `🟢 Running` |
| `lesion` | Surgically remove or disable a grown unit/port to test causal necessity | `🟢 Running` |
| `snapshot` / `replay` | Capture consistent-cut `SpaceSnapshot` (with in-flight messages) & deterministic `ReplayTape` | `🟢 Running` |
| `bud` | Stage coupled cell/unit replacements inside an isolated co-presence pocket until atomic `Promise`-safe promotion | `🟢 Running` (`BudPocket`) |
| `transplant` | Remount a frozen `.lo` organ into a new host alongside an executable calibration companion | `🟢 Running` (bipolar `A1`) / `🟡` |
| `prune` | Dissolve idle cells and obsolete organs under ongoing metabolic maintenance rent | `🌱 Seed` (`Roadmap Branch #8`) |

---

## 3. Why Active Sensing & Live Replacement Force an Overlay OS Kernel (`lo-kernel`)

1. **Compile-Time Non-Omniscient Capability Boundary (`ConstructCap` + `ShadowTrialToken`)**:
   - Each `Unit` isolates `private_cells: BTreeSet<CellId>` (excluded from `JunctionView` and unreadable by neighbors; verified in [`three_author_inheritance.rs`](crates/lo-evolve/examples/three_author_inheritance.rs)).
   - `ConstructCap::begin_shadow_trial(&mut self) -> ShadowTrialToken` wraps `SpaceSnapshot` inside a `pub(crate)` private field (without `Clone`, `Serialize`, or field-leaking `Debug`), guaranteeing at compile time that external constructors cannot peek into neighbor internals via trial checkpoints.
2. **Host-Locked Pre-Execution Physical Actuation Ceiling**:
   - `Space::open_construct_cap_with_actuation_limit` installs an immutable `hard_actuation_ceiling`, while `with_tightened_actuation_limit` allows only monotonic intersection (`min`).
   - Checked at the entry of `Space::invoke_act_port_revision` *before* executing any `MountedPackage` base `ActPort`: `0` remaining budget guarantees **`0` extra physical actuations emitted**, even against an untrusted custom constructor.
   - **Concurrent Active-`observe()` Echo-Window Arbitration (`eval_concurrent_observe_ports`)**: Because calling `observe()` on an active-probe organ emits a bounded physical pulse into shared matter, `lo-kernel` arbitrates simultaneous `observe()` waves (across both direct callers and downstream `TapExaptation` / `EdgeToggle` readers) so each upstream active probe fires **at most once per wave** (`0` probe collisions), invalidating automatically on any intervening partner or world state mutation.
3. **Transactional `Promise` Commit Gate (*TxOS* / *Speculator* Model) & Transitional `BudPocket` Handoffs**:
   - On every outermost live `ActPort` transaction (`shadow_trial_depth == 0`), `lo-kernel` checkpoints `FiberState` and verifies `check_pinned_promises_ok(fiber)` prior to commit. Even under an adversarial echo swap (`"ECHO_BUSY" <-> "ECHO_COLD"`), violations roll back atomically before commit (**`0` clobbers on co-resident owners**).
   - For coupled asynchronous replacements where no single-unit in-place step preserves invariants (such as $y = a \cdot b \cdot u = u$ moving from $(1,1)$ to $(2, \tfrac{1}{2})$), [`BudPocket`](crates/lo-kernel/src/bud.rs) (`open_bud_pocket`, `stage_bud_cell`, `verify_and_promote_bud`) stages co-present candidate updates in isolation, holds premature half-updates in `Maturing` with `0` live faults, and promotes atomically once the coupled invariant holds.
4. **Consistent-Cut Living Images (`SpaceSnapshot`) & `.lo` Decompilation (`pretty.rs`)**:
   - `save_snapshot_json` / `load_snapshot_json` serialize all `Unit`s, `pinned_revisions`, `GovernanceGate` tickets, un-evicted `TemporalTrace`s, and **in-flight delayed messages (`pending_messages`, $Q_{uv}(K)$)** for bit-exact cold restoration and forkable **Living Images**.
   - `export_unit_as_lo` (`lifeop freeze`) decompiles any grown `Unit` into plain `.lo` source text that mounts and runs identically with all constructors disabled.

---

## 4. Boundary Constructors, Commitment-Nullspace Diagnosis & Teacher Detachment (`lo-constructors`, `lo-evolve`, `lo-cuda`)

1. **Exact Two-Column Actuation Identity (`lo-constructors`)**:
   - `SynthesisBudget` tracks exact deltas of `ConstructCap::physical_actuations_used()`, guaranteeing `probes_used == exploratory_trials + inherited_sensor_actuations == delta(meter.physical_actuations)` across every stage: **Silence** (`0` probes when `frustration_count == 0`), **L0** (`4–6` tries when unshared), **L1a** (direct 1-bit reuse), **L1b** (`TapExaptation`, `12–16` vs. `22–30` cold-start tries across seeds `0–63`), **L1c** (homing-calibrated 1-bit `EdgeToggle`), **L2** (`ActiveProbeEcho`), and **Honest Refusal** (`Err(LoError::CalibrationFailed)` on slot-clocked Regime D, defining [Open Challenge #1](docs/challenges/01_clock_and_probe_discovery.md)).
   - Researchers can author non-omniscient userland constructors in `.lo` via `alloc_cell`, `publish_observe`, and `publish_act` (including general `RuleProgram` bodies), and [`CoPresenceConstructor`](crates/lo-constructors/src/copresence.rs) (`A1`) already obeys the **Enum Zero-Growth Criterion** strictly, synthesizing both calibrated organs and executable calibration companions purely from `GraphEval` + `RuleProgram` (`0` new IR enum variants).
2. **Local Commitment-Nullspace Diagnosis & Detachable Teachers (`lo-evolve`, `lo-cuda`)**:
   - `lo-evolve` computes local commitment-nullspace directions ($\ker(J_P) \cap \text{supp}(J_Y)$ via Gram-Jacobi SVD, with bit-exact `i128` lattice rationalization above IEEE-754 $2^{53}$), returning `PortsBorn`, `RankDeficientNeedsTopology` (a local first-order heuristic — see [`docs/non_claims.md`](docs/non_claims.md) for nonlinear and asynchronous reachability caveats), or `IrreducibleNoiseApoptosis` (refusing growth on uncorrelated noise).
   - `TutorSession::detach` consumes the external teacher handle in Rust's ownership system after counterfactual `ShadowSpace` guard distillation, guaranteeing **`0` post-detach teacher calls** during routine operation. Optional `--features cuda` (`lo-cuda`) and C-ABI/Python bindings (`lo-ffi`, `python/`) serve strictly as Stratum-3 Jets and external tutor bridges.
