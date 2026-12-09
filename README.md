# LifeOperator

**From Static Programs to Developing Software Organisms: An Experimental Virtual Machine & Governed Runtime (`v0.3.2-alpha.1` · Seed Stage)**

[![Interactive Project Page](https://img.shields.io/badge/Project%20Homepage-Interactive%20Illustrated%20Essay-0f766e.svg)](https://fswd-fswd.github.io/LifeOperator/viz/index.html)
[![License: MIT OR Apache-2.0](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-475569.svg)](LICENSE-MIT)
[![Status: Seed Stage Research Preview](https://img.shields.io/badge/stage-Seed%20Preview%20v0.3.2-1e293b.svg)](ROADMAP.md)

**Author & Contact**: Gehua Weng (PhD Researcher, Prof. Chao Tang's Lab, Westlake University) · **`wenggehua@westlake.edu.cn`**

[**Illustrated Project Homepage**](https://fswd-fswd.github.io/LifeOperator/viz/index.html) · [Vision](VISION.md) · [Roadmap & Open Frontiers](ROADMAP.md) · [15-Min Hands-On Guide](docs/quickstart_first_lo_program.md) · [Architecture](ARCHITECTURE.md) · [Scientific Boundaries](docs/non_claims.md) · [Collaborate](CONTRIBUTING.md)

---

## 1. Where This Project Comes From: The Question Behind LifeOperator

Look at the gap between how humans build computing systems today and how nature constructs living organisms:

- **Conventional Software Is Pre-Wired Clockwork (*Invariance Without Development*)**:
  Traditional programs are fast, exact, and auditable — yet every interface between modules must be anticipated and hard-coded by a human *before* the program runs. Inside a running process, every function `return` erases lived experience. When two independent modules encounter an unfamiliar situation or drift slightly, they cannot develop a new way to sense or coordinate with each other; they stall until a human opens their internals and rewrites adapter code.
- **Pure Neural & Agent Loops Swing to the Opposite Extreme (*Plasticity Without Structural Consolidation*)**:
  Foundation models and neural networks offer remarkable perceptual generality — yet either their weights sit frozen after training, or an AI agent re-reasons from scratch on the 10,000th identical interaction, spending massive compute without consolidating fast, dependable local circuits. Worse, letting an unconstrained learning model rewrite live state directly risks silent, irreversible self-corruption.

**How does nature construct living organisms?**

Nature did not invent separate universes for fast reflexes, active sense organs, working memory, and symbolic tool use. Across species, organisms are different "programs" grown atop **one developmental substrate** (*Kirschner & Gerhart's Facilitated Variation*):
1. **Conserved Core Processes**: Essential cellular and physiological modules remain stable and protected by strict homeostatic invariants — new adaptations are not allowed to wreck existing functions.
2. **Plasticity at Contact Boundaries**: Development concentrates where independent modules meet and experience real friction. When passive cues are uninformative, an organism emits a small, bounded exploratory action and reads the returning echo within a physical time window — **turning action into a new sense organ** (much like weakly electric fish sensing murky water).
3. **Facilitated Variation Across Time (*Exaptation*)**: Solving a simple survival problem today leaves behind intermediate signals and regulatory tissue. Tomorrow, a more complex capability can branch off those intermediate signals at a fraction of the cost of evolving from zero.
4. **Slow Teachers Crystallize Into Fast Circuits and Detach**: During biological motor learning (*Kawai & Olveczky, Neuron 2015*), higher cortical circuits guide early exploration, distill fast subcortical pathways, and then step out of daily execution.

---

## 2. What LifeOperator Is — Today's Seed and the Architecture It Unlocks

**LifeOperator** is a long-horizon open-source research project building a **computational substrate where software can develop new sensory, memory, and coordination organs online — while remaining as accountable, isolated, and inspectable as systems software**.

```mermaid
flowchart LR
    A["Module A (.lo)\nConserved Core Process"] <-->|"Authorized Boundary\n(Wakes Only on Trouble)"| J["Developmental Boundary\nGrows Sense & Control Organ\nin Safe Shadow Sandbox"]
    J <-->|"Zero Private-State Peeking\nProtects Owner Promises"| B["Module B (.lo)\nIndependent Co-Resident Owner"]
    C["Later Program C (.lo)\nWritten Independently Tomorrow"] -->|"Invokes Public Intent\nin One Line"| J
    J -.->|"lifeop freeze"| F["Plain, Readable .lo Source\nReady for Git Audit"]
```

In the **`v0.3.2-alpha.1` seed substrate** running today:
- **Conserved Core Modules (`.lo` Units) Stay Deterministic by Default**: Modules declare private internal state and explicit homeostatic invariants (**`Promise`s**). When everything runs smoothly, LifeOperator does **nothing in the dark** — zero background probing, zero hidden mutations.
- **Trouble-Driven Organ Genesis in `ShadowSpace`**: When independent modules fail to coordinate across an authorized contact boundary (`Junction`), a non-omniscient constructor explores inside reversible **`ShadowSpace` sandboxes** — discovering safe probes, calibrating preconditions, and growing a small connecting organ without reading private internals or clobbering co-resident owners.
- **Every Grown Organ Remains Accountable Software**: A program written tomorrow can call the newly grown capability by name in one line; co-resident owners retain transactional **`0`-corruption rollback** even under sudden signal swaps; and at any moment **`lifeop freeze`** exports the grown organ back into plain, human-readable `.lo` code for Git review, version locking (`pin`), or deterministic replay (`replay`).

> For an illustrated, zero-command walkthrough of the philosophy, the three-day growth story, and the open frontiers ahead, visit the [**Interactive Project Homepage**](https://fswd-fswd.github.io/LifeOperator/viz/index.html).

---

## 3. What Runs Today: A Three-Day Proof of Facilitated Variation

Before scaling to large embodied organisms, a foundational substrate must prove its core law cleanly and falsifiably. Our flagship multi-day experiment ([`packages/facilitated_two_day/`](packages/facilitated_two_day/)) tests whether **lived developmental history genuinely lowers the cost of future adaptation**:

1. **Day 1 — Solving a Binary Safety Problem Leaves Richer Material Behind**:
   A worker needs to use a shared module whose passive status perpetually reads `"ONLINE"`, while another owner periodically reserves slots. LifeOperator tests bounded pulses in `ShadowSpace`, grows a 1-bit *"is this window safe?"* sensor, **and preserves the richer three-way raw echo in an accessible intermediate tap**.
2. **Day 2 — Facilitated Variation (`12–16` vs. `22–30` Trials) & Emergent 1-Bit Memory**:
   - *Spatial Exaptation*: A new program arrives needing to separate *"free and primed"* from *"free but cold"* — two states Day 1 merged together. Branching off Day 1's intermediate echo tap succeeds in **`12–16` total physical actuations** across 64 random seeds (`0–63`), whereas running the **exact same constructor from scratch requires `22–30` physical actuations** (failing under a tight `16`-trial ceiling).
   - *Temporal Memory*: When another task depends on a hidden thermal cycle where single echoes carry **zero bits of information**, the constructor wires a **1-bit edge-triggered memory flip-flop** behind yesterday's sensor (`100%` precision).
3. **Day 3 — A Stranger's Program & 1-Line Causal Ablation**:
   We export the grown organ into plain `.lo` code and mount it in a **fresh session with all constructors disabled**. A newly written 15-line program ([`07_independent_follower.lo`](packages/facilitated_two_day/07_independent_follower.lo)) calls `"opportunistic_direct_commit"` by name: with the frozen organ present, cold windows are intercepted cleanly before touching the device; remove the frozen organ, and the program immediately hits a cold miss.

---

## 4. Where We Are Going: Five Open Frontiers Beyond Today's Seed

`v0.3.2-alpha.1` is **not** the end product — it is the **minimal developmental cell** proving that conserved invariants and runtime structural growth can coexist. Every interface in the workspace is architected with explicit expansion sockets for five much larger frontiers ahead (see [`ROADMAP.md`](ROADMAP.md) and [`VISION.md`](VISION.md)):

| Frontier | What Exists Today (`v0.3` Seed Socket) | The Open Research & Systems Horizon Ahead |
| :--- | :--- | :--- |
| **I. Richer Developmental Grammars & World Models** | `LocalConstructorUnit` trait (`&JunctionView` + `&mut ConstructCap`), 1-bit active probes, spatial taps & edge toggles | **Open Challenge #1** (multi-wire rhythm/clock discovery on Regime D), multi-bit predictive state representations (PSRs), multi-hop spatial relays when signal delay exceeds local memory ($d > W$), and deep organ hierarchies grown over weeks |
| **II. Slow Cortical Models Coupled to Fast Somatic Circuits** | `Tutor` trait, counterfactual `ShadowSpace` guard distillation, ownership-consuming `TutorSession::detach` (`0` post-detach calls), Python C-ABI | Streaming foundation models (LLMs / VLMs / world models) that sleep at `0` cost during routine life, wake *only* on novel `Hesitate` / `SideExit` encounters, design new circuits in `ShadowSpace`, and detach back into sub-microsecond compiled code |
| **III. Embodied Hardware, Robotics & Bare-Metal Substrates** | `BoundaryDevice` trait (`Pure`, `Shadowable`, `Irreversible`) with pre-output `Promise` gating; `sm_80` CUDA batch kernels; zero-bloat core (`serde` only) | Coupling to physical sensors, robotic actuators, lab instruments, and `no_std` RISC-V / x86_64 unikernels — adapting online to sensor drift, tool wear, and newly attached peripherals under hard physical safety envelopes |
| **IV. Multi-Organism Ecology & Cross-Network Symbiosis** | Capability-attenuated `Charter`s, finite-delay message scheduler (`d`), consistent-cut `SpaceSnapshot` with in-flight signals | Distributed `Space`s over QUIC where two independently running programs owned by different people or labs meet over a network and grow shared coordination protocols live — without ever merging source repositories |
| **V. Somatic Maintenance, Apoptosis & Long-Horizon Evolution** | Metabolic `MeterLedger`, surgical unit lesioning (`set_unit_active`), `Copy-on-Conflict` branching | Long-running digital organisms that prune obsolete or metabolically costly organs (**apoptosis**), branch incompatible commitments cleanly (**speciation**), and sustain continuous open-ended adaptation over months and years |

---

## 5. Join the Exploration — Every Discipline Welcome, No Pull Request Required

Because these five frontiers span **quantitative & developmental biology, neuroscience, control theory, operating systems, programming languages, and machine learning**, collaboration is intentionally open well beyond traditional Rust Pull Requests:

- **Cross-Disciplinary Scientists & Theorists (*Zero Code Required*)**: Point out where natural morphogenesis, homeostasis, efference copy, or facilitated variation differs from our model! Share critiques or thought experiments via **GitHub Discussions**, [**Interdisciplinary Idea Issues**](.github/ISSUE_TEMPLATE/04_interdisciplinary_idea.md), or direct email (**`wenggehua@westlake.edu.cn`**). Insights that shape experiments or invariants receive full credit in [`CHANGELOG.md`](CHANGELOG.md) and academic publications.
- **Independent Labs & Out-of-Tree Builders (*Zero Core PR Needed*)**: Publish your own `.lo` organisms or frozen organs in **your own repository**; build new developmental constructors against `LocalConstructorUnit` in **your own Cargo crate** (for instance, tackling **Open Constructor Challenge #1**); or connect external teachers via our zero-dependency [`python/`](python/) SDK and cite [`CITATION.cff`](CITATION.cff).
- **Core Systems & Falsification Contributors**: Reproducible [**Falsification Counterexamples**](.github/ISSUE_TEMPLATE/03_falsification_counterexample.md) carry our highest priority, and upstream changes follow our Three-Ring stability model ([`GOVERNANCE.md`](GOVERNANCE.md) & [`CONTRIBUTING.md`](CONTRIBUTING.md)) so the core substrate stays clean as the ecosystem grows.

---

## 6. Verified Seed Baselines & Engineer Quickstart

Full boundary conditions and non-claims are documented in [`docs/non_claims.md`](docs/non_claims.md). Step-by-step tutorial: [**Your First 15 Minutes on LifeOperator**](docs/quickstart_first_lo_program.md).

| Seed Invariant / Control | Verified Result (`64 Seeds 0–63`) | Matched Baseline / Honest Boundary |
| :--- | :---: | :--- |
| **Quiet Baseline & Host-Locked Quota** | `0` probes & `0` cells when untroubled; `0`-budget call emits `0` physical actuations | Custom Rust constructors cannot widen or clear the host's `hard_actuation_ceiling` |
| **Transactional `Promise` Homeostasis** | **`0` co-resident clobbers** & `100%` free-window yield (even under `"ECHO_BUSY"<->"ECHO_COLD"` swaps) | Unprotected open-loop clobbers reserved owner batches; external hardware uses pre-output gating |
| **Facilitated Variation (Day 1 -> Day 2)** | **`12–16` total physical actuations** (`100%` precision) via Day-1 intermediate echo tap | Same constructor from Cold-Start requires **`22–30` actuations** (fails at `<= 16`) |
| **Clock-Wiring Frontier (Regimes C & D)** | **Regime C** sensor-edge flip-flop: `100%` precision; **Regime D**: honest `CalibrationFailed` refusal | Public slot-clocked 1-bit control hits `100%` on Regime D (**Open Challenge #1**) |
| **Teacher Detachment & Exact Math** | `TutorSession::detach` $\implies$ **`0` post-detach teacher calls**; exact `> 2^53` `i128` nullspaces | Out-of-distribution inputs trigger safe `Hesitate` braking rather than unguarded guesses |

```bash
# Requires Rust stable (1.78+). Core crates depend only on serde & serde_json.
cargo test --workspace
cargo run --release -p lo-cli -- run packages/facilitated_two_day
cargo run --release -p lo-cli -- freeze packages/facilitated_two_day J_SHARED --out target/frozen_j_shared.lo
cargo run --release -p lo-cli -- bench --seed 20261209 --trace-dir viz/traces
cargo run --release -p lo-cli -- serve 8765
```

---

- **Maintainer**: Gehua Weng (PhD Researcher, Prof. Chao Tang's Lab, Westlake University) · **`wenggehua@westlake.edu.cn`**
- **Governance & Legal**: Dual-licensed under [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE) · [Governance](GOVERNANCE.md) · [Code of Conduct](CODE_OF_CONDUCT.md) · [Security](SECURITY.md)
