# LifeOperator

**Towards a Developmental Computing Substrate, Programming Model, and Operating System**

Gehua Weng (PhD Researcher, Prof. Chao Tang's Lab, Center for Quantitative Biology, Westlake University) · `wenggehua@westlake.edu.cn`

[Illustrated Monograph (`viz/`)](viz/index.html) · [15-Minute Walkthrough](docs/quickstart_first_lo_program.md) · [Vision](VISION.md) · [Roadmap & Open Problems](ROADMAP.md) · [Architecture](ARCHITECTURE.md) · [Non-Claims](docs/non_claims.md) · [Collaborate](CONTRIBUTING.md)

---

## 1. What We Ultimately Want to Build

LifeOperator is a long-horizon research project asking a foundational question across biology and computer science: **how does nature construct adaptable living organisms atop one underlying substrate, and what would a general-purpose computer and operating system look like if built on those construction laws?**

If you view different biological species as "programs" running in the physical world, nature did not invent separate universes for fast reflexes, active sense organs, working memory, and high-level learning. Across both evolution and an individual lifetime, living systems build capabilities incrementally: existing working tissue helps interpret new inputs and helps construct the next layer of working tissue, without destroying vital functions that already depend on it.

Our long-term target is a programmable computer and native operating environment with that property: a system where independent running programs can form new sensory, memory, and coordination structures when existing interfaces fall short, and hand those working structures (together with explicit rights to either keep adapting or freeze them) to later programs across versions and restarts.

Today (`v0.3.2-alpha.1`), the core machine rules are still actively being discovered. This repository provides our first working 9-crate Rust virtual machine and `.lo` language testbed, built so every architectural hypothesis can be tested and falsified in real code rather than argued in the abstract.

---

## 2. Deconstructing the Problem: Why Neither Neural Networks Nor Conventional Software Solves This

When computer scientists or biologists hear *"software that grows new capabilities while running,"* two natural objections arise immediately. Stripping away those two familiar answers clarifies what is actually missing.

### Why not just train a neural network or run an LLM agent loop?

1. **Shared weights entangle capabilities instead of forming addressable parts**: In a dense neural network, behaviors are superposed across millions of shared parameters. When two existing tasks already depend on a network and a third task updates weights online, nothing guarantees the earlier behaviors remain intact. Even modular adapters leave behind opaque weight matrices whose internal intermediate steps cannot be selectively tapped, version-pinned, or audited line by line by an independent program written tomorrow.
2. **Agent loops keep thinking from scratch instead of consolidating fast local circuits**: Wrapping an LLM around tools puts a billion-parameter reasoner inside the routine execution loop forever. In biological motor learning (Kawai & Ölveczky, *Neuron* 2015), motor cortex is essential *while acquiring* a new timed skill, yet once crystallized into subcortical circuits, complete cortical removal leaves routine execution intact. A foundation model should act as a temporary developmental teacher that designs a small circuit in simulation and then steps out of daily execution.
3. **Passive inputs vs. active probing under safety bounds**: Standard statistical models assume informative features already sit inside an input vector. In real systems and physical worlds, passive status lines are often uninformative; revealing hidden state requires emitting a small action and reading its delayed echo without corrupting live neighbors during exploration.

### Why not just conventional Linux processes, libraries, microservices, or JIT compilers?

1. **Narrow return types throw away intermediate sensing machinery**: Suppose Module A builds a check that answers *"is it safe right now?"* (`true / false`). Internally, producing that 1-bit answer required eliciting a richer multi-state response. Once sealed behind a boolean function or RPC boundary, that richer intermediate signal disappears. When Program B arrives tomorrow needing a distinction that `true / false` merged together, it cannot branch off the existing sensing apparatus; either a human opens private source code to rewrite Module A, or Program B probes the world again from zero.
2. **`execve` and static ABIs exile construction outside execution**: Conventional operating systems separate *running* a fixed binary from *rewriting* it outside the machine. Even tracing JIT compilers only optimize speed for a fixed input-output specification; they routinely fold away intermediate structure that a future authorized adaptation could have built upon.
3. **No OS contract for shared components that continue to develop**: Operating systems isolate separate processes and databases store passive data, but neither provides system-level rules for an active, resource-occupying intermediate structure shared by three independent programs — where one caller wants to `follow` ongoing improvements, another wants to `pin` or `freeze` a verified version as plain code, and the resource owner requires zero state corruption throughout.

---

## 3. The Core Synthesis and Five System Modules

Resolving both sets of limitations points to one coherent architecture: **keep core program units deterministic and protected by explicit safety invariants; restrict structural growth to contact boundaries when real failures occur; rehearse candidate probes and circuits inside isolated simulation copies before committing; preserve intermediate signals so later tasks build on yesterday's structure; and export everything that grows back into plain, human-readable `.lo` code.**

![System Architecture & Open Research Map](docs/assets/architecture_and_modules.svg)

We organize the machine into five distinct modules, separating what already runs in our `v0.3.2` prototype from the large open research territory ahead:

| Module | Role in the Machine | Running in `v0.3.2` Today | Open Core Territory Ahead |
| :--- | :--- | :--- | :--- |
| **1. Causal Substrate & IR**<br>(`lo-core`, `lo-ir`) | Represents isolated program units, finite-window signal histories, delayed causal messages, and readable `.lo` structure. | In-memory VM, bounded time-trace windows, delayed message bus, `.lo` decompiler, exact `i128` math. | Native bare-metal boot (`no_std`) and spatial cellular hardware fabrics. |
| **2. Developmental Growth**<br>(`lo-constructors`) | Builds new sensors, memory, and control paths where modules meet and fail, reusing earlier intermediate signals. | Trouble-triggered active probing, intermediate echo taps, and 1-bit sensor-edge toggles under hard trial caps. | General multi-wire rhythm/clock discovery, multi-bit state models, multi-hop relays, and open-ended circuit grammars. |
| **3. Multi-Timescale Learning**<br>(`lo-evolve`, `python/`) | Couples slow external teachers (planners or foundation models) to fast local `.lo` circuits via rehearsal and detachment. | Counterfactual guard distillation in simulation and ownership-consuming teacher detachment (`0` post-detach calls). | Live foundation models that sleep at `0` cost during routine runs, wake only on novel `Hesitate` boundaries, and detach again. |
| **4. Homeostasis & OS**<br>(`lo-kernel`) | Protects co-resident owners, isolates private state, and governs shared components via `follow`, `pin`, `freeze`, and snapshots. | Transactional safety rollback (`0` owner corruptions), opaque rehearsal tokens, consistent snapshots, deterministic replay. | Versioning and branching (`Copy-on-Conflict`) under multi-tenant pressure, plus metabolic pruning of obsolete parts over months. |
| **5. Programs & World**<br>(`lo-lang`, `lo-cuda`, `lo-ffi`, `lo-cli`) | Compiles `.lo` programs, accelerates population sweeps on GPUs, and couples the kernel to external devices and networks. | `.lo` compiler/CLI, zero-dependency Python/C bridge, optional `sm_80` CUDA batch evaluator. | Noisy continuous sensors, physical instruments with irreversible outputs, and cross-network symbiosis between separate machines. |

---

## 4. Why We Built This First Experiment — and Where It Hits the Frontier

Before building a large operating environment or attaching foundation models, a scientific architecture has to test its elementary claim cleanly: **if Task 1 solves a simple binary problem today and keeps its intermediate sensing structure alive, does that actually lower the exploration cost for an unforeseen Task 2 tomorrow, can an independent Program 3 rely on the exported result as plain code, and where does a simple local builder fail?**

![First experimental test in Module 2 and Module 4](docs/assets/prototype_and_open_questions.svg)

That is why [`packages/facilitated_two_day/`](packages/facilitated_two_day/) was built as our first laboratory bench:

1. **Day 1 (Action into a 1-bit check + preserved intermediate echo)**: A shared resource cycles through *Busy* (owner active), *Cold* (free, unprimed), and *Ready* (free, primed), while its passive label always reads `"ONLINE"`. After a Day-1 worker hits a cold failure, the runtime rehearses candidate actions in isolation (`0` owner corruptions), discovers a small pulse that returns a three-way echo, gives Day 1 its simple *"free or busy?"* check, and preserves the raw three-way echo in an accessible intermediate cell.
2. **Day 2 (Cutting exploration cost roughly in half)**: A second program arrives needing *Ready* slots only — a distinction Day 1's binary output discarded. Branching off Day 1's kept intermediate echo finishes in **`12–16` simulated tries** across 64 random seeds (`0–63`), whereas running the exact same builder from scratch requires **`22–30` tries**.
3. **Day 3 (Plain code reuse and 1-line surgical ablation)**: Exporting the grown structure via `lifeop freeze` writes ordinary `.lo` source code. Mounted in a fresh session with **all builders disabled**, an independently written 15-line caller ([`07_independent_follower.lo`](packages/facilitated_two_day/07_independent_follower.lo)) invokes the capability by name: with the exported file present, cold windows are intercepted cleanly (`NONE`); comment out that mount line, and the call strikes the cold device (`COLD_MISS`). Step-by-step instructions: [`docs/quickstart_first_lo_program.md`](docs/quickstart_first_lo_program.md).

**What humans still pre-supplied — and where the builder immediately gets stuck**:
In this first bench, humans supplied the allowed actions, boundary wires, safety rule, construction trigger, and three small circuit templates. Inside the very same file ([`02_shared_organ.lo`](packages/facilitated_two_day/02_shared_organ.lo)), two tasks each require **1 bit of memory**: one flips when Day 1's sensor transitions (solved automatically), while the other flips on every public time-slot pulse while Day 1's sensor stays flat. Even though the time-slot wire is public and 1 bit wired to it solves the task at 100%, our current builder cannot discover on its own which public rhythm should clock its memory.

---

## 5. Entry Points by Discipline (No Rust Pull Request Required)

Because the open modules above cut across natural science and computer engineering, each field has a distinct set of problems and a direct foothold in the project:

- **Quantitative, Developmental & Evolutionary Biology** (*Foothold: Modules 2 & 4*): In living regulatory and developmental networks, which structural features of intermediate pathways maximize future adaptability (*facilitated variation*) without destabilizing core homeostasis? How do biological tissues decide when an unused or costly structure should be pruned? Conceptual critiques, counterexamples, and minimal biological test scenarios require zero Rust code.
- **Neuroscience & Sensorimotor Systems** (*Foothold: Modules 2 & 3*): How do nervous systems turn active motor probing into perception, choose which temporal rhythms clock working memory (our open 1-bit time-slot puzzle), and transfer newly learned skills from cortical supervision to fast autonomous subcortical circuits?
- **Physics, Dynamical Systems & Control Theory** (*Foothold: Modules 1 & 5*): Given finite signal speed, bounded local memory windows, continuous sensor noise, and explicit actuation budgets, where are the physical observability limits and thermodynamic break-even points of local boundary construction versus centralized control?
- **Computer Architecture, Operating Systems & Programming Languages** (*Foothold: Modules 1, 4 & 5*): What machine semantics and OS kernel rules replace static `execve` boundaries when multiple untrusted programs share, version, snapshot, and evolve live execution structures across restarts?
- **Machine Learning & Foundation Models** (*Foothold: Modules 2 & 3*): How can large models or RL planners operate through [`python/`](python/) solely during novel `Hesitate` encounters — synthesizing verifiable `.lo` circuits in rehearsal sandboxes and detaching back to zero token cost?

You can participate via **GitHub Discussions**, an [Interdisciplinary Idea / Critique Issue](.github/ISSUE_TEMPLATE/04_interdisciplinary_idea.md), direct email to **`wenggehua@westlake.edu.cn`**, or out-of-tree `.lo` packages and Rust/Python experiments in your own repository (see [`CONTRIBUTING.md`](CONTRIBUTING.md)).

---

## 6. Historical Lineage and Prior Systems

LifeOperator stands on earlier explorations across computer architecture, operating systems, incremental programming, bio-inspired substrates, and developmental biology (expanded in [`docs/related_work.md`](docs/related_work.md)):

- **MIT Lisp Machine & ETH Project Oberon** ([LISP Machine Memo 444](https://dspace.mit.edu/entities/publication/c6d82ef4-939b-43d6-afb4-ba562a28417a), 1977; [CADR Memo 528](https://dspace.mit.edu/entities/publication/90b5d708-79c5-470c-b42e-596f7ae32485), 1979; [Project Oberon](https://people.inf.ethz.ch/wirth/ProjectOberon/), 2013): Designed unified machines spanning language representation, storage, compiler, operating system, and hardware description small enough to inspect across every layer.
- **Smalltalk-80 & Self** ([Smalltalk Design Principles](https://archive.esug.org/HistoricalDocuments/Smalltalk80/DesignPrinciples/DesignPrinciples.html), 1981; [Self](https://bibliography.selflanguage.org/self-power.html), 1987): Built live object and prototype environments in which running behavior and development tools coexist inside one inspectable, modifiable workspace.
- **EROS, Theseus & M³** ([EROS](https://sites.cs.ucsb.edu/~chris/teaching/cs290/doc/eros-sosp99.pdf), SOSP 1999; [Theseus](https://www.usenix.org/conference/osdi20/presentation/boos), OSDI 2020; [M³](https://github.com/Barkhausen-Institut/M3), ASPLOS 2016): Demonstrated capability-protected persistent single-level storage, compiler-checked live evolution of OS components in Rust, and hardware-enforced microkernel communication across heterogeneous cores.
- **Speculator, TxOS & Chandy–Lamport Snapshots** ([Chandy & Lamport](https://lamport.azurewebsites.net/pubs/chandy.pdf), 1985; Nightingale et al., SOSP 2005; Porter et al., SOSP 2009): Formulated consistent global snapshots across message channels and kernel-level speculative transactions that roll back internal state cleanly before releasing external outputs.
- **Monsoon, HVM2 & Adapton** ([Monsoon](https://people.eecs.berkeley.edu/~kubitron/cs252/handouts/papers/p398-papadopoulos.pdf), ISCA 1990; [HVM2](https://github.com/HigherOrderCO/HVM2); [Adapton](https://matthewhammer.org/adapton/), PLDI 2014): Implemented token-triggered dataflow execution, parallel interaction-net reduction, and demand-driven incremental computation graphs.
- **BLOB, Cell Matrix, POEtic, Coyote & Stringmol** ([BLOB](https://blob.lisn.upsaclay.fr/publication/2004-model-blob-machine.pdf), 2004; [Cell Matrix](https://songlinesystems.com/cm-hardware.html); [POEtic](https://web.cecs.pdx.edu/~mperkows/CAPSTONES/Poetic/AAthoma04poetic.pdf), 2004; [Coyote](https://github.com/fpgasystems/Coyote); [Stringmol](https://eprints.whiterose.ac.uk/id/eprint/117175/1/01_06_2017_Semantic_c.pdf), 2017): Explored self-reconfiguring cellular hardware tissues, dynamic FPGA shells, and artificial chemistries in which constructor architectures emerge within the system.
- **Biological & Neuroscience Foundations** ([Beisson & Sonneborn](https://pmc.ncbi.nlm.nih.gov/articles/PMC219507/), PNAS 1965; [Gerhart & Kirschner](https://pmc.ncbi.nlm.nih.gov/articles/PMC1876433/), PNAS 2007; Kawai et al., *Neuron* 2015): Established cortical structural inheritance across cell division in *Paramecium*, the theory of facilitated variation over conserved core processes, and cortical disengagement once subcortical motor circuits consolidate.

---

## 7. Quick Local Verification

Requires Rust stable (`1.78+`). Core crates depend only on `serde` and `serde_json`.

```bash
cargo test --workspace
cargo run --release -p lo-cli -- run packages/facilitated_two_day
cargo run --release -p lo-cli -- freeze packages/facilitated_two_day J_SHARED --out target/frozen_j_shared.lo
cargo run --release -p lo-cli -- serve 8765   # serves the illustrated monograph at http://127.0.0.1:8765
```

Dual-licensed under [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE) · [Governance](GOVERNANCE.md) · [Code of Conduct](CODE_OF_CONDUCT.md) · [Security](SECURITY.md)
