# LifeOperator

**Exploring a Developmental Computing Substrate, Programming Model, and Operating System (`v0.3.2-alpha.1`)**

> **Observations, memory, and guarded actions grown when two `.lo` programs interact online are first-class readable software units — ready to be audited, frozen back into plain source code, or built upon by later, independently written programs.**

**Author & Contact**: Gehua Weng (PhD Researcher, Prof. Chao Tang's Lab, Center for Quantitative Biology, Westlake University) · **`wenggehua@westlake.edu.cn`**

[Illustrated Project Page (`viz/`)](viz/index.html) · [15-Min Hands-On Guide](docs/quickstart_first_lo_program.md) · [Vision](VISION.md) · [Roadmap & Open Problems](ROADMAP.md) · [Architecture](ARCHITECTURE.md) · [Explicit Non-Claims](docs/non_claims.md) · [Collaborate](CONTRIBUTING.md) · [Governance](GOVERNANCE.md)

---

## 1. Why We Are Building This: Nature's Substrate vs. Modern EECS

Think about how nature constructs living organisms. Nature did not invent separate substrates for fast reflexes, active sense organs, working memory, and tool use. Instead, it built **one underlying developmental medium** — and nematodes, fruit flies, mice, and humans can be viewed as different "programs" running on that same medium. Without hard-coding every wire in DNA (a human genome carries ~25 MB of coding sequence yet reliably grows $10^{15}$ neural connections), living organisms construct new capabilities throughout life while keeping vital core functions stable.

Why can living systems do that, whereas our largest human software systems and neural models either freeze after deployment or tangle under their own complexity?

Look beneath the surface: **from nature's perspective, conventional software (C++ / Linux) and modern deep learning (PyTorch / foundation models) share the same root EECS assumption — a passive vessel shaped by an outside builder.** Yet each substrate grants very different capabilities:

| Underlying Dimension | Modern EECS Substrate (Software & Deep Learning) | Nature's Developmental Substrate | What LifeOperator Aims to Synthesize |
| :--- | :--- | :--- | :--- |
| **1. Building vs. Running** | **Separated.** An outside human compiler or outside Python `backward()` loop builds the system, then ships a frozen binary or frozen weights (`eval()`).<br>*Grants: speed, exact repeatability, clear specs.* | **Unified inside one lifetime.** No external trainer pauses the universe; forward action, local feedback, homeostatic protection, and growth occur online.<br>*Grants: lifelong adaptation in unforeseen worlds.* | **Quiet precision by default; safe online growth on failure.** Programs run deterministically (`0` probes when untroubled) and rehearse new circuits inside isolated copies only when real friction occurs. |
| **2. How Parts Connect** | **Pre-agreed point-to-point wiring.** Exact function signatures, memory addresses, or tensor shapes; an unanticipated mismatch halts execution until a human writes glue code.<br>*Grants: strict isolation.* | **Multiscale local competency.** Coarse blueprints set boundaries; when unfamiliar tissues meet, local probing and feedback self-organize a working interface on the spot.<br>*Grants: compact blueprints & self-wiring.* | **Boundary organogenesis without private peeking.** Modules keep private state sealed; authorized boundaries actively probe and align without reading neighbor internals. |
| **3. How Experience Accumulates** | **Discarded or entangled.** Narrow `yes / no` software interfaces throw away intermediate signals; updating shared dense neural weights risks silently breaking older tasks, and LLM loops re-think from scratch on the 10,000th call. | **Structural inheritance & cortical detachment.** Intermediate tissue stays alive so tomorrow's adaptations cost far less (*facilitated variation*), while slow cortical learning crystallizes fast subcortical habits and steps aside. | **Readable intermediate organs + teacher detachment.** Grown parts keep intermediate signals tappable, export to plain `.lo` code, and allow external AI teachers to detach to `0` token cost. |

Our long-term ambition is a general-purpose programmable computer and native operating environment built on that synthesis. **Today (`v0.3.2-alpha.1`), we have not finished that core machine — this repository is our first working 9-crate Rust virtual machine and `.lo` language lab bench, built so every idea can be tested and falsified in runnable code.**

---

## 2. The Core Idea: A Dual-Core Developmental Architecture

At the heart of LifeOperator are two tightly coupled principles (**Dual Construction**):

### Core I — Reciprocal Co-Generation of *Sensing* and *Acting* (`Sensing ↔ Acting`)
Most computing frameworks treat *observation* (reading inputs) and *action* (sending commands) as separate static pipes. In unfamiliar worlds, passive status labels are often completely blind. LifeOperator couples them into a closed developmental loop:
1. **Action becomes a new sense organ**: Emitting a small, safety-bounded test action inside a rehearsal sandbox and catching its returning echo within a finite time window creates a **new observable distinction** that passive reading could never see (much like weakly electric fish sensing murky water through electric pulses).
2. **New sense unlocks a new reliable action — which becomes tomorrow's probe**: Once hidden states become distinguishable, the boundary wires a multi-step guarded action; when later programs invoke that action under new goals, the resulting encounters drive the next layer of sensory and memory differentiation.

### Core II — Complete Isomorphism of *Written Code* and *Grown Organs* (`Written Unit == Grown Unit`)
A human programmer can write an exact, deterministic `.lo` module (a clock, a parser, a safety rule) and mount it. Two running `.lo` modules can also meet at a boundary and grow a new sensory, memory, or coordination circuit online. **Crucially, both paths produce the exact same first-class citizen (`Unit`)**:
- What grows at runtime is **never** an opaque weight blob — it is an addressable, capability-isolated `.lo` `Unit` that decompiles straight back into human-readable `.lo` source code.
- Because written modules and grown organs share one representation, **growth composes across scales**: an independently written Program C arriving tomorrow can call what A and B grew today, build a higher-order organ on top of it (`A + B → Organ₁ → C → Organ₂`), `follow` its ongoing adaptation, or `freeze` a verified version into Git.

---

## 3. Whole-System Map: Five Modules (Running Foothold vs. Open Horizon)

![LifeOperator Five-Module Architecture and Open Research Map](docs/assets/architecture_and_modules.svg)

Every module in the workspace separates what already runs in `v0.3.2` today from the large open scientific territory ahead:

| Module | Role in the Whole Machine | Running in `v0.3.2` Today | Open Core Territory Ahead |
| :--- | :--- | :--- | :--- |
| **1. Living Medium & Local Time**<br>([`lo-core`](crates/lo-core), [`lo-ir`](crates/lo-ir)) | Holds isolated module state, decaying short-term signal traces, finite propagation delays, and transparent `.lo` code graphs. | In-memory VM, finite trace windows (expired signals truly vanish), delayed signal bus, `.lo` decompiler, exact integer math. | Direct bare-metal execution and spatial cellular hardware / FPGA substrates. |
| **2. Dual-Core Boundary Growth**<br>([`lo-constructors`](crates/lo-constructors)) | Grows sensors, memory, and actions where modules meet and fail, reusing preserved intermediate tissue. | Trouble-triggered active probing, intermediate echo reuse (`~50%` trial reduction), and 1-bit sensor-transition memory under hard trial caps. | **Open Challenge #1** (multi-wire rhythm/clock discovery), multi-bit predictive state models, multi-hop relays, and open-ended circuit morphogenesis. |
| **3. Slow Teachers → Fast Habits**<br>([`lo-evolve`](crates/lo-evolve), [`python/`](python)) | Lets slow reasoners (planners or foundation models) design circuits in rehearsal space, distill fast `.lo` rules, and step away. | Counterfactual guard distillation in rehearsal copies and teacher detachment (`0` calls after detachment). | Live foundation models sleeping at `0` cost during routine life, waking *only* on novel `Hesitate` boundaries, and detaching again. |
| **4. Homeostasis & Operating Safety**<br>([`lo-kernel`](crates/lo-kernel)) | Shields existing functions from damage while governing shared changing organs via `follow`, `pin`, `freeze`, and snapshots. | Zero-damage transactional rollback (`0` owner corruptions), sealed private state, consistent snapshots, deterministic replay. | Lineage splitting (*speciation*) when shared callers pull an organ in incompatible directions, plus long-term pruning of obsolete tissue. |
| **5. Blueprints, Populations & Worlds**<br>([`lo-lang`](crates/lo-lang), [`lo-cuda`](crates/lo-cuda), [`lo-cli`](crates/lo-cli)) | Compiles `.lo` blueprints, runs parallel populations on GPUs, and connects external instruments and peer networks. | `.lo` language & CLI, zero-dependency Python/C bridge, optional NVIDIA CUDA batch evaluator. | Continuous noisy sensorimotor streams, physical instruments with irreversible actions, and cross-network symbiosis between machines. |

---

## 4. See Today's Prototype in 60 Seconds (And Where It Hits the Open Wall)

Before attaching billion-parameter models or robotics, we built [`packages/facilitated_two_day/`](packages/facilitated_two_day/) to test our elementary developmental law cleanly without hiding behind statistical noise:

```bash
# 1. Run the multi-day developmental session (Day 1 growth -> Day 2 reuse -> Day 3 independent caller)
cargo run --release -p lo-cli -- run packages/facilitated_two_day

# 2. Export the runtime-grown organ back into plain, Git-reviewable .lo source code
cargo run --release -p lo-cli -- freeze packages/facilitated_two_day J_SHARED --out target/frozen_j_shared.lo
```

![First experimental test in Module 2 and Module 4](docs/assets/prototype_and_open_questions.svg)

1. **Day 1 — Action becomes a 1-bit check while preserving richer intermediate tissue**: A shared resource cycles through *Busy*, *Cold*, and *Ready*, while its passive status label perpetually reads `"ONLINE"`. After a Day-1 caller fails on a cold slot, the runtime rehearses safe probes (`0` owner corruptions), gives Day 1 its simple *"free or busy?"* answer, **and keeps the raw three-way echo alive in `J_SHARED__raw_echo_tap`**.
2. **Day 2 — Facilitated variation cuts exploration roughly in half (`12–16` vs. `22–30` tries)**: A new program needs *Ready* windows only — a distinction Day 1's binary answer discarded. Branching off Day 1's kept echo finishes in **`12–16` simulated tries** across all 64 seeds (`0–63`), whereas running the exact same builder from scratch requires **`22–30` tries**.
3. **Day 3 — A stranger's program & 1-line surgical removal ([`07_independent_follower.lo`](packages/facilitated_two_day/07_independent_follower.lo))**: Mounted into a **zero-constructor static session** alongside `target/frozen_j_shared.lo` ([15-Min Walkthrough](docs/quickstart_first_lo_program.md)), an independently written 15-line caller invokes `"opportunistic_direct_commit"` by name:
   - **With `frozen_j_shared.lo` mounted**: Cold windows are intercepted before touching the resource (`b_day2_witness == "NONE"`), and orders commit cleanly on *Ready*.
   - **Remove `frozen_j_shared.lo`**: The identical program strikes the unprimed resource directly (`b_day2_witness == "COLD_MISS"`), failing `assert_cell_eq(b_day2_witness, "NONE")` immediately.

```text
// Plain .lo source exported by `lifeop freeze` (0 private neighbor cells read):
unit J_SHARED_grown_unit {
  cell J_SHARED__raw_echo_tap           : Text = "ECHO_PRIMED"
  cell J_SHARED__safe_window_sense_cell : Int  = 1
  observe safe_window_sense active_probe(probe = micro_ping, echo = b_echo_bus,
    tap = J_SHARED__raw_echo_tap, positive = ["ECHO_COLD", "ECHO_PRIMED"], out = J_SHARED__safe_window_sense_cell)
  observe exapt_opportunistic_direct_commit_sense tap_exapt(upstream = safe_window_sense,
    tap = J_SHARED__raw_echo_tap, positive = ["ECHO_PRIMED"], out = J_SHARED__exapt_opportunistic_direct_commit_cell)
  observe edge_thermal_grade_commit_sense edge_toggle(upstream = safe_window_sense,
    from = 1, to = 0, toggle = J_SHARED__edge_thermal_grade_commit_toggle_cell, out = ...)
}
```

**Honest boundary of today's prototype**: Humans pre-supplied the allowed actions, boundary wires, safety rule, construction trigger, and three small circuit templates. Inside the very same resource ([`02_shared_organ.lo`](packages/facilitated_two_day/02_shared_organ.lo)), two tasks each require **1 bit of memory**: one flips when Day 1's sensor changes (solved automatically), while the other flips on **every public time-slot pulse** while Day 1's sensor stays flat. Even though 1 bit wired to the public slot pulse solves it at 100%, our current builder gives up — exposing **Open Challenge #1**: *how does a non-omniscient organism discover from lived experience which temporal rhythm should clock its memory?*

---

## 5. Open Problems & Entry Points by Discipline (Zero Rust Required)

- **Quantitative, Developmental & Evolutionary Biology** (*Modules 2 & 4*): In real gene-regulatory, cellular, and embryonic networks, what structural properties of intermediate pathways maximize future adaptability (*facilitated variation*) without destabilizing core homeostasis? What rules govern tissue pruning (*apoptosis*) and lineage splitting when adaptations conflict? Thought experiments, critiques, and minimal biological benchmark designs require **zero Rust code**.
- **Neuroscience & Cognitive Science** (*Modules 2 & 3*): How do nervous systems turn active probing into perception, select *which* neural or environmental rhythms clock working memory (our 1-bit time-slot puzzle), and transfer skills from cortical supervision to fast autonomous subcortical circuits (*Kawai & Ölveczky 2015*)?
- **Physics, Dynamical Systems & Control** (*Modules 1 & 5*): Under finite signal speed, decaying trace windows, continuous noise, and thermodynamic actuation budgets, where are the observability bounds and energy break-even points of local boundary growth versus centralized control?
- **Computer Architecture, Operating Systems & Languages** (*Modules 1, 4 & 5*): What machine semantics and kernel governance contracts replace static process binaries when untrusted programs share, version, branch, snapshot, and recover developing execution organs across restarts?
- **Machine Learning & Foundation Models** (*Modules 2 & 3*): How can foundation models or RL planners connect via [`python/`](python/) solely during unfamiliar `Hesitate` encounters — synthesizing verifiable `.lo` circuits in rehearsal sandboxes and detaching back to zero token cost?

---

## 6. Contemporary & Classical Lineage

LifeOperator builds respectfully on both recent breakthroughs and classic systems/biological foundations (annotated further in [`docs/related_work.md`](docs/related_work.md)):

### Recent & Contemporary Works (2019–2026)
- **Multiscale Competency & Polycomputing** (Michael Levin, 2022–2024, [drmichaellevin.org](https://drmichaellevin.org/)): Demonstrated in living tissues, xenobots, and bioelectric networks how cells solve local morphological problems across scales without genome edits and support multiple computations over shared biological media.
- **HVM2 & Bend** (HigherOrderCO, 2024, [GitHub: HigherOrderCO/HVM2](https://github.com/HigherOrderCO/HVM2)): Built a stackless interaction-combinator runtime that executes high-level functional programs via pure local graph-rewrite rules across CPUs and GPUs.
- **Syndicate Dataspace OS** (Tony Garnock-Jones, 2020–2025, [syndicate-lang.org](https://syndicate-lang.org/)): Replaced brittle point-to-point RPC stacks with shared conversational dataspaces of assertions, capabilities, and facet lifecycles.
- **Egglog** (Zhang et al., PLDI 2023, [GitHub: egraphs-good/egglog](https://github.com/egraphs-good/egglog)): Unified Datalog relational queries with equality-saturation e-graphs for transparent program synthesis and algebraic equivalence tracking.
- **Theseus OS, ETH Coyote & Ouros** ([Theseus](https://www.usenix.org/conference/osdi20/presentation/boos), OSDI 2020; [Coyote](https://github.com/fpgasystems/Coyote), 2020–2025; [Ouros](https://bathtub-01.github.io/technical/ouros-demo/), 2026): Realized compiler-checked live evolution of OS cells in Rust (`Theseus`), virtualized partial reconfiguration shells on FPGAs (`Coyote`), and interactive combinator graph reduction directly on FPGA silicon (`Ouros`).
- **Computational Life (`BFF`) & Lenia** (Agüera y Arcas et al., 2024, [arXiv:2406.19108](https://arxiv.org/abs/2406.19108); Bert Chan, 2019–2024): Showed spontaneous symbiogenesis of self-replicating programs in minimal instruction soups (`BFF`) and continuous lifelike solitons (`Lenia`).
- **Continual `OaK` & Dendritic Credit Assignment** (Sutton, 2022–2025; Larkum, Senn, Richards & Bengio, 2018–2024): Formulated continual feature-and-option construction in reinforcement learning (`OaK`) and local two-compartment pyramidal burst learning without global backpropagation pauses.

### Classical Systems & Biological Foundations
- **Facilitated Variation, Structural Inheritance & Cortical Detachment** ([Beisson & Sonneborn](https://pmc.ncbi.nlm.nih.gov/articles/PMC219507/), PNAS 1965; [Gerhart & Kirschner](https://pmc.ncbi.nlm.nih.gov/articles/PMC1876433/), PNAS 2007; Kawai et al., *Neuron* 2015): Established non-genetic cortical inheritance in *Paramecium*, how conserved core processes facilitate heritable variation, and motor-cortex disengagement after subcortical skill consolidation.
- **MIT Lisp Machine, Project Oberon, Smalltalk-80 & Self** ([LISP Machine](https://dspace.mit.edu/entities/publication/c6d82ef4-939b-43d6-afb4-ba562a28417a), 1977; [Project Oberon](https://people.inf.ethz.ch/wirth/ProjectOberon/), 2013; [Smalltalk-80](https://archive.esug.org/HistoricalDocuments/Smalltalk80/DesignPrinciples/DesignPrinciples.html), 1981; [Self](https://bibliography.selflanguage.org/self-power.html), 1987): Pioneered end-to-end inspectable machines and live object/prototype workspaces modifiable from within.
- **EROS, M³, Chandy–Lamport, Speculator, TxOS & Adapton** ([EROS](https://sites.cs.ucsb.edu/~chris/teaching/cs290/doc/eros-sosp99.pdf), 1999; [M³](https://github.com/Barkhausen-Institut/M3), 2016; [Chandy & Lamport](https://lamport.azurewebsites.net/pubs/chandy.pdf), 1985; SOSP 2005/2009; [Adapton](https://matthewhammer.org/adapton/), 2014): Established capability checkpointing, consistent distributed snapshots, kernel speculative rollback, and demand-driven incremental computation.
- **BLOB, Cell Matrix, POEtic & Stringmol** ([BLOB](https://blob.lisn.upsaclay.fr/publication/2004-model-blob-machine.pdf), 2004; [Cell Matrix](https://songlinesystems.com/cm-hardware.html); [POEtic](https://web.cecs.pdx.edu/~mperkows/CAPSTONES/Poetic/AAthoma04poetic.pdf), 2004; [Stringmol](https://eprints.whiterose.ac.uk/id/eprint/117175/1/01_06_2017_Semantic_c.pdf), 2017): Explored cellular self-configuring electronics and universal constructor emergence in artificial chemistries.

---

## 7. Scientific Boundaries, Governance & Build Guide

### Explicit Scope & Non-Claims Declaration ([`docs/non_claims.md`](docs/non_claims.md))
- **Not artificial consciousness & no background mutations in the dark**: Mounted `.lo` units execute deterministically (`0` probes and `0` mutations when `frustration == 0`). Growth runs only during explicit `develop(...)` passes under a host-locked pre-execution trial ceiling (`0` budget $\implies$ `0` physical actuations), and every grown structure decompiles to plain `.lo` code.
- **Internal rollback vs. irreversible physical hardware**: Following *TxOS / Speculator*, `lo-kernel` atomically rolls back internal state on `Promise` violations (`0` co-resident clobbers), whereas external `Irreversible` hardware devices cannot "un-send" physical physics and therefore enforce strict **pre-output `Hesitate` safety gating**.
- **Where simpler baselines match or win**: When an engineer has full private knowledge of unchanging modules, a hand-written adapter pays zero probing overhead (`5` vs. `19` ops/commit); when a resource is unshared, `DevelopmentalConstructor` automatically drops to `0`-sensor open-loop calibration (`4–6` tries).

### Open Participation, Governance & Licensing ([`CONTRIBUTING.md`](CONTRIBUTING.md) · [`GOVERNANCE.md`](GOVERNANCE.md))
- **Participate with or without a Core PR**: Publish standalone `.lo` packages or `lifeop freeze` organs in **your own repo**, write custom constructors against `LocalConstructorUnit` in **your own Cargo crate**, connect external teachers via [`python/`](python/) (citing [`CITATION.cff`](CITATION.cff)), or share biological/systems critiques via **GitHub Discussions**, [Idea Issues](.github/ISSUE_TEMPLATE/04_interdisciplinary_idea.md), [Falsification Counterexamples](.github/ISSUE_TEMPLATE/03_falsification_counterexample.md), or email (**`wenggehua@westlake.edu.cn`**).
- **Managed Three-Ring Core & Provenance**: Upstream changes follow our Three-Ring stability model ([`GOVERNANCE.md`](GOVERNANCE.md)), [`CODE_OF_CONDUCT.md`](CODE_OF_CONDUCT.md), [`SECURITY.md`](SECURITY.md), **DCO 1.1 (`Signed-off-by`)**, and **`MIT OR Apache-2.0` (`inbound = outbound`)** dual licensing ([`LICENSE-MIT`](LICENSE-MIT) / [`LICENSE-APACHE`](LICENSE-APACHE)).

```bash
# Requires Rust stable (1.78+). Core crates depend solely on serde & serde_json.
cargo test --workspace
cargo run --release -p lo-cli -- bench --seed 20261209 --trace-dir viz/traces
cargo run --release -p lo-cli -- serve 8765

# Optional C-ABI & zero-dependency Python Tutor SDK (0.3.2a1)
cargo build --release -p lo-ffi && pip install ./python
python3 python/examples/custom_python_tutor.py
```
