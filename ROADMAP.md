# ROADMAP — Research Tree, Branch Maturity & Falsification Contracts

LifeOperator is organized around **problems and falsifiable milestones**, not a flat feature checklist by crate. Everything in the project grows from one root question across three interlocking research lines, fourteen technical branches, and explicit maturity labels.

> **Maturity Legend (Applied Honesty Rule — No Figure, No Trunk Claim)**
> - `🟢 Running in v0.3.2` — Implemented and verified by deterministic `cargo test` / CLI commands today (with human-supplied scaffolding explicitly noted).
> - `🟡 Active Challenge` — Concrete problem, budget constraints, and baseline defined; open right now for experimental attack and external submissions.
> - `🌱 Seed Branch` — Precise scientific question and falsification protocol formulated; **zero experimental claims made yet**.
> - `⏸️ Deferred Host Horizon` — Premature systems/hardware plumbing intentionally parked until core machine rules stabilize.

---

## 1. One Root and Three Interlocking Research Lines

**Root Premise (`Running IS Building`)**: Programs reshape their own sensing, memory, and coordination structure during live operation without corrupting active commitments — changing the programmable environment for programs and generations that arrive next.

```mermaid
flowchart TD
    R["Root Question<br/>How can a running system acquire the unknown as readable units<br/>while preserving existing commitments across self-reconstruction?"]
    R --> A["Line A · Bounded Reconstruction & Critical/Directional Learning<br/>Mechanism & Biological Design Principles<br/>Co-presence · Transitional bud pockets · Accumulate → Threshold → Reorganize"]
    R --> B["Line B · Fluid Intelligence Without Backpropagation<br/>Individual Lifetime Scale<br/>Selective surprise · Local eligibility traces & liquid units · Teacher detachment"]
    R --> C["Line C · Dual-Channel Heredity & Open-Ended Task Ecology<br/>Lineage & Population Scale<br/>Answers vs. inherited questions · Task-as-food & partner niches · Junction symbiogenesis"]
    R --> F["Foundation · Minimal Machine Physics & Overlay OS Kernel<br/>Enum Zero-Growth · Self-hosted .lo constructors · WASM / Overlay OS Living Images"]
    F --> A
    A -. "Lifetime adaptation efficiency" .-> B
    A -. "Punctuated lineage transitions" .-> C
```

---

## 2. Detailed Milestones Across the Three Core Lines

### Line A · Bounded Self-Reconstruction, Transitional Handoffs & Learning Dynamics
*Connects developmental biology, statistical physics of constraints, and live operating-system safety.*

- **A1 · The Three-Act Co-Presence & Recalibration Milestone** (`🟢 Running in v0.3.2` · [`packages/copresence_three_act`](packages/copresence_three_act) · [64-Seed Figure](docs/assets/a1_copresence_and_bud_results.svg))
  - *Question*: Can two running units resolve an ambiguity insoluble from either unit's isolated log alone (e.g., unknown polarity $z = \sigma x$ with $I(\sigma; z_{1:T}) = 0$ bits), hand the resulting organ to an independent third programmer after the scaffold is lesioned, and self-recalibrate safely when conventions later flip or the organ is transplanted into an inverted host?
  - *Verified in `v0.3.2` (`0` new IR enum variants)*: [`CoPresenceConstructor`](crates/lo-constructors/src/copresence.rs) compiles both the calibrated organ and its **executable calibration companion** (`invalidate_calibration` + `recalibrate_polarity`) purely into existing `GraphEval` + `RuleProgram` IR, paired with Stratum-0 [`BudPocket`](crates/lo-kernel/src/bud.rs) atomic co-presence handoffs ($y = a b u = u$) and concurrent active-`observe()` wave arbitration (`12` simultaneous readers $\to$ `1` physical probe). *Next extension*: discovering multi-dimensional / non-bipolar alignments without pre-declared wire roles.
- **A2 · Living Ship of Theseus (`0% → 100%` Replacement) & Transient Scaffolding** (`🟡 Active Challenge`)
  - *Question*: What minimum transitional structures allow `100%` of a working assembly's units to be lesioned, regrown, or swapped mid-operation without dropping service invariants?
  - *Target Figure*: **The Theseus Curve** (functional retention and cumulative `Promise` violations across `0% → 100%` sequential component replacement, testing with vs. without `bud` transitional pockets and quiescent windows).
- **A3 · Directional Anisotropy, Commitment Capacity & Punctuated/Critical Reorganizations** (`🌱 Seed Branch`)
  - *Hypothesis (Open Conjecture)*: We hypothesize that balancing commitment preservation against new capability acquisition polarizes a network into **rigid committed directions (HOT-like ordered core)** and **sensitive adaptive directions (plastic/critical frontier)** via *accumulate → threshold → reorganize* dynamics.
  - *Falsification & Rigor Protocol*: Measure directional perturbation response (committed vs. uncommitted directions) and reorganization cascade distributions under real constraint subspaces. Any criticality claim must survive Clauset–Shalizi–Newman model comparison, finite-size scaling, stationary replay (ruling out latent variables), **HOT controls**, and **causal phase-clamping** (proving marginal states outperform artificially frozen or hyper-plastic regimes on acquisition-vs-retention Pareto fronts).

### Line B · Fluid Intelligence Without Global Backpropagation
*Connects neuroscience motor consolidation, local credit assignment, and continual AI.*

- **B1 · Open Challenge #1 — Multi-Rhythm Clock & Autonomous Probe Discovery** (`🟡 Active Challenge` · [Standalone Spec](docs/challenges/01_clock_and_probe_discovery.md))
  - *Question*: How does a non-omniscient constructor discover *which* public boundary rhythm should clock internal memory (solving the period-2 time-slot task in [`02_shared_organ.lo`](packages/facilitated_two_day/02_shared_organ.lo) without human-picked templates) — and can an action grown today serve as tomorrow's exploratory probe to uncover distinctions invisible in yesterday's raw echoes?
  - *Candidate Path & Baseline*: Conditional mutual-information / transfer-entropy alphabet selection paired with active automata learning ($L^*$ / homing sequences) written as a pluggable constructor, benchmarked under strict pre-execution probe ceilings and `0%` false shortcuts on uncorrelated white noise.
- **B2 · Information-Bottleneck Retention Policy for Facilitated Variation** (`🟡 Active Challenge`)
  - *Question*: Under a strict memory cell budget across randomly sampled environment families (rather than hand-authored *Busy/Cold/Ready*), how does a system decide *which* intermediate taps to keep vs. prune so future tasks cost fewer trials?
  - *Baselines*: Compare learned retention against full-log caching, random tap retention, and cold-start rebuilding (eliminating designer-presupplied echo retention bias).
- **B3 · Event-Driven Liquid Units, Local Three-Factor Plasticity & Teacher Detachment** (`🌱 Seed Branch`)
  - *Question*: Can event-driven continuous-time units using decaying signal traces as local eligibility traces — waking an external foundation-model teacher *only* on `Hesitate` boundaries and detaching to `0` tokens afterward — match or beat online backpropagation on streaming concept-drift control tasks?
  - *Target Figure*: Three curves over continuous streaming drift vs. ReAct agents and online-backprop CfC/LSTM baselines: **(1) compute/token cost over time** (spiking only on learnable shifts), **(2) post-drift recovery speed**, and **(3) retention on earlier regimes**.

### Line C · Dual-Channel Heredity, Partner Niches & Open-Ended Evolution
*Connects evolutionary developmental biology, major evolutionary transitions, and artificial life.*

- **C1 · Inheriting Answers vs. Inheriting Questions Across Changing Worlds** (`🟢 Single-Transplant Crossover Verified` / `🌱 Multi-Gen Population Open`)
  - *Question*: Along a lineage facing partner turnover rate $p$, mismatch loss $L$, and re-probing cost $c$, when does selection favor inheriting frozen answers vs. inheriting executable questioning/calibration procedures vs. relying on living co-present partners?
  - *Foothold & Next Target*: Single-transplant 64-seed empirical crossover at $p^* = c/L = 0.20$ against both Frozen Answers and Raw Pre-Flip Trace Replay is verified in [`copresence_bench.rs`](crates/lo-cli/src/copresence_bench.rs) ([Figure B](docs/assets/a1_copresence_and_bud_results.svg)); endogenous multi-generation evolutionary competition over $(p, c/L)$ with living co-present partner lineages is open next.
- **C2 · Metabolic Task Ecology, Partner-Created Niches & Symbiotic Layering** (`🌱 Seed Branch`)
  - *Question*: When idle copying costs net budget, external tasks supply base metabolic energy, and one unit's new distinction creates remunerative niches for neighbors, can `Junction` encapsulation drive sustained complexity growth and genuine multi-level transitions (`Unit A + Organ + Unit B` upgrading from a *programming unit* to a reproducing *evolutionary unit*)?
  - *Falsification & Baselines*: Track Bedau evolutionary activity statistics, spontaneous encapsulation depth, and the ratio of emergent structural complexity to designer-injected seed information against fixed-rule minimal cellular evolution baselines and abiotic ablations (no external task pressure or no developmental plasticity).

### Foundation · Machine Physics Purification & Multi-Host Overlay OS
*Keeps the kernel tiny, auditable, and capable of self-hosting.*

- **F1 · Self-Hosted `.lo` Constructor & The Enum Zero-Growth Refactor** (`🟡 Active Challenge`)
  - *Goal*: Rewrite `DevelopmentalConstructor` in userland `.lo` to expose the exact missing reflection/trial primitives (`grow`, `trial` with `discard | replace | bud`, `quote`), move organ variants (`TemporalLatch`, `ActiveProbeEcho`, `TapExaptation`, `EdgeToggle`) out of [`ReactiveObserveIr`](crates/lo-ir/src/reactive.rs) into a standard `.lo` chemistry library, and lock a `< 1,000`-line reference physics kernel whose IR enum grows by **zero** variants as new organs are invented.
- **F2 · Zero-Install WASM Browser Playground & Shareable Living Images** (`🟡 Active Challenge`)
  - *Goal*: Compile the `serde`-only core crates (`lo-core`, `lo-ir`, `lo-kernel`, `lo-lang`) to WebAssembly so visitors can watch and trigger **grow → lesion → regrow / drift recalibration** live in the browser and export/fork running `SpaceSnapshot` **Living Images**.

---

## 3. Fourteen-Branch Maturity Ledger

| # | Research Branch | Core Question | Status | Current Foothold or Immediate Target |
| :- | :--- | :--- | :--- | :--- |
| **0** | **Machine Physics Kernel** | What minimal local conservation laws and primitives support unbounded organ growth? | `🟡 Active` | `RuleStmt` + sealed cells run today; `grow / bud / quote` closure & Enum Zero-Growth next (`F1`). |
| **1** | **Homeostatic Safety** | How do you modify structure mid-run without harming active callers? | `🟢 Running` | Transactional `Promise` rollback (`0` owner corruptions), `ShadowTrialToken`, pre-output `Hesitate`. |
| **2** | **Contact Interfaces** | How do independently written programs form working interfaces on contact? | `🟢 / 🟡` | `JunctionView` + bounded probing runs; removing human-picked wire/template hints is open (`A1`, `B1`). |
| **3** | **Active Sensing** | How do bounded actions turn into new sense organs (and tomorrow's probes)? | `🟢 / 🟡` | `ActiveProbeEcho` & concurrent `observe()` wave arbitration run; 2nd-order action-as-probe open (`B1`). |
| **4** | **Facilitated Accumulation** | Which preserved intermediates make future adaptations cheaper under finite memory? | `🟢 / 🟡` | Day-2 raw-echo tap cuts tries `22–30 → 12–16`; general retention policy over random worlds open (`B2`). |
| **5** | **Sharing & Divergence** | What happens when multiple callers pull one living organ in conflicting directions? | `🟢 / 🌱` | `pin`, `follow`, `BudPocket` & `CopyOnConflict` run; use-driven canalization & lineage speciation open (`A3`, `C1`). |
| **6** | **Transparency & Comprehension** | Can grown organs remain not merely decompilable to `.lo`, but modular and understandable at scale? | `🟢 / 🌱` | Exact `.lo` decompilation (`lifeop freeze`) runs; parsimony/modularity pressure at large scale open. |
| **7** | **Origin of Structure** | Where do genuinely non-templated circuits come from within finite budgets? | `🟡 Active` | Moving from 3 hand-coded templates to $L^*$ automata learning, local plasticity, and LLM mutation (`B1`, `C2`). |
| **8** | **Metabolism & Pruning** | When are obsolete cells and organs dissolved so long-lived spaces never bloat? | `🌱 Seed` | Two-column actuation metering runs; ongoing maintenance rent and automated `prune` apoptosis open. |
| **9** | **Local Time & Rhythms** | Under finite delays and decaying traces, which rhythm clocks working memory? | `🟡 Active` | Finite trace eviction & 1-bit sensor-edge toggle run; multi-wire rhythm selection is **Challenge #1**. |
| **10** | **Hierarchical Transitions** | How do coupled units upgrade into higher-order programming and evolutionary units? | `🌱 Seed` | Sequential organ stacking runs; autonomous life-cycle encapsulation & Jet coarse-graining open (`C2`). |
| **11** | **Experimental Instruments** | How do we observe, lesion, and replay a system that changes while running? | `🟢 Running` | Consistent-cut `SpaceSnapshot` (with in-flight delayed messages), `ReplayTape`, `lesion`; cascade stats next. |
| **12** | **Portability & Calibration** | When can a frozen organ survive transplantation into a different host state? | `🟢 / 🟡` | `.lo` bipolar calibration companion & $pL > c$ crossover run (`A1`); multi-dimensional host drift open. |
| **13** | **Critical & Directional Dynamics** | How do committed rigidity and frontier sensitivity organize inside one network? | `🌱 Seed` | 1st-order `ker(J_P)` diagnosis runs ([`three_author_inheritance.rs`](crates/lo-evolve/examples/three_author_inheritance.rs)); anisotropy & cascade tests open (`A3`). |

---

## 4. Eight Long-Horizon Exits & Upstream Dependencies

| Long-Horizon Exit | Required Branches | First Milestone Proof |
| :--- | :--- | :--- |
| **1. Quantitative & Developmental Biology Model System** | `#1, #2, #4, #11, #12` | Necessary-condition ablations for transient `bud` pockets and co-presence calibration (`A1`, `A2`). |
| **2. Fluid Intelligence Without Backpropagation** | `#3, #4, #7, #9` | Streaming concept-drift compute, recovery, and zero-forgetting curves vs. online backprop (`B3`). |
| **3. Physics of Learning & Acquirability Complexity** | `#4, #8, #9, #13` | Probe/dissipation bounds and causal phase-clamping Pareto curves (`A3`, `B2`). |
| **4. Intrinsically Bounded Adaptation & Lab/Physical Machines** | `#1, #3, #6, #12` | `0` safety violations across `100%` Theseus replacement and drifted instrument twins (`A2`). |
| **5. Open-Ended Evolution & Symbiotic Layering** | `#0, #5, #7, #8, #10` | Non-plateauing Bedau activity and spontaneous 2nd-level unit reproduction (`C2`). |
| **6. Mechanized Experimental Science** | `#3, #6, #7, #9, #11` | Autonomous readable multi-rhythm circuit discovery with `0%` noise shortcuts (`B1`). |
| **7. Self-Maintaining, Non-Decaying Software** | `#1, #2, #5, #6, #12` | Three-party live protocol drift healed via `follow` + calibration companion (`A1`). |
| **8. Locally Owned Intelligence & Living-Image Commons** | `#0, #5, #6, #11, #12` | Browser/Overlay OS living images forked and exchanged across independent hosts (`F2`). |

---

## 5. Deferred Host & Hardware Horizon (`⏸️ Parked Until Core Stabilization`)

To keep engineering plumbing from masquerading as core scientific progress, the following items are **explicitly deferred** until `F1`, `A1–A2`, and `B1–B2` are established:
- **`no_std + alloc` bare-metal unikernels** (RISC-V / x86_64 direct boot without a host OS);
- **Physical FPGA partial-reconfiguration shells & neuromorphic silicon backends** (Intel Loihi 2 / SpiNNaker 2 / spatial cellular fabrics);
- **Cross-machine QUIC network federation** across distributed physical hosts;
- **Large-scale `lo-cuda` kernel tuning & C-ABI FFI expansion** (retained strictly as optional **Stratum-3 Speed Jets**, never required for core machine semantics).
