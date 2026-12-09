# LifeOperator

LifeOperator explores how a programmable computer might allow running programs to construct new ways of sensing, remembering, and acting, while leaving behind ordinary code that later programs can build on.

The core machine rules are still an open research problem. This repository contains an experimental Rust virtual machine (`v0.3.2-alpha.1`) and a set of `.lo` programs built to test where runtime construction works and where our current rules fail.

Gehua Weng (Prof. Chao Tang's Lab, Westlake University), `wenggehua@westlake.edu.cn`

[Project page](viz/index.html) | [15-minute walkthrough](docs/quickstart_first_lo_program.md) | [Vision](VISION.md) | [Roadmap](ROADMAP.md) | [Non-claims](docs/non_claims.md) | [Contributing](CONTRIBUTING.md)

## Motivation

In a developing organism, new capabilities seldom start from nothing. Machinery formed to handle an early task often preserves intermediate signals that were richer than the first task strictly required. Later, when a new requirement appears, subsequent functions can branch off those intermediate signals without breaking older parts that already depend on them.

Most computing systems sit on one side of a divide. Hand-wired software offers speed, clear isolation, and readable source code, but its interfaces are fixed ahead of time. When a component returns only a binary yes/no result, a later program that needs a finer distinction cannot reach into how that answer was built without a programmer modifying the internals. Large neural models and agent loops handle unfamiliar inputs flexibly, yet calling a large model on routine steps does not consolidate small, predictable local circuits that independent programs can share safely.

We want to see whether a computer can sit between those poles: running deterministic code by default, constructing small intermediate parts only when real trouble occurs, and exporting what grew back into plain source code.

## What the current prototype does

![Schematic of the shared-device prototype and the unsolved 1-bit clock edge](docs/assets/prototype_and_open_questions.svg)

The multi-day example in [`packages/facilitated_two_day/`](packages/facilitated_two_day/) tests this idea on a small shared device (`SharedOrgan`). The device cycles internally through three states (*Busy*, *Cold*, and *Ready*) while its public status cell always reads `"ONLINE"`. Sending a small pulse (`micro_ping`) returns a three-way echo.

On Day 1, a worker tries to use the device and encounters a cold failure. Testing candidate actions inside an isolated simulation copy so the owner's reserved slots are never overwritten, the runtime constructs a binary check ("is the device free?"). Alongside that binary answer, it keeps the richer three-way echo accessible in `raw_echo_tap`.

On Day 2, a second program needs to distinguish *Ready* from *Cold*, which Day 1's yes/no answer merged together. Because `raw_echo_tap` is still available, the builder branches off it and finishes calibration in `12–16` simulated tries across seeds `0–63`. Starting the exact same builder from scratch takes `22–30` tries.

On Day 3, the grown unit is exported via `lifeop freeze` into plain `.lo` code and mounted in a fresh session with all constructors disabled. An independently written 15-line caller ([`07_independent_follower.lo`](packages/facilitated_two_day/07_independent_follower.lo)) invokes the exported capability by name. With the exported file mounted, calls on a cold slot are intercepted cleanly (`NONE`); removing that mount line causes the call to reach the device (`COLD_MISS`). Both paths are shown step by step in [the walkthrough](docs/quickstart_first_lo_program.md).

In today's prototype, the authors explicitly supplied the list of allowed actions, the wires exposed on the boundary, the safety constraint that cannot be violated, the signal that triggers construction, and three small circuit templates (active probe, tap branch, and sensor-edge 1-bit flip-flop). Discovering new actions or circuit forms outside that supplied vocabulary is not solved.

## Open problems

1. **Discovering which events update memory**: Two tasks in [`02_shared_organ.lo`](packages/facilitated_two_day/02_shared_organ.lo) each require 1 bit of memory. When the hidden state flips on a sensor change, the built-in builder discovers the circuit. When the hidden state flips on every public time-slot pulse (`b_slot_in`) while the sensor stays flat, the builder refuses even though a 1-bit circuit wired to `b_slot_in` solves the task completely. A general way for a running system to discover which timing events should clock its memory without blind search remains open.
2. **Managing shared components that continue to adapt**: Once several programs rely on a grown component, and a later program pushes it to change again, the runtime needs clean rules for storage, isolation, version pinning, and branching without silent regressions.
3. **Connecting slow external models to fast local circuits**: Large models or planners are suited to unfamiliar failures, whereas small local programs are fast and predictable. The repository includes an early rehearsal-and-detach interface, but distilling open-world reasoning reliably into minimal local code needs much more work.
4. **Moving from discrete toy states to continuous reality**: Real sensors, physical hardware with irreversible actions, and independent programs communicating across networks introduce noise, drift, and transport delays beyond single-process simulation.
5. **Long-term pruning**: Software that keeps adding small parts over long periods needs rules for retiring unused or costly structures so the system remains compact and understandable.

## Prior work

LifeOperator draws on earlier work across live programming environments, capability operating systems, incremental computation, bio-inspired substrates, and developmental biology (see also [`docs/related_work.md`](docs/related_work.md)):

- **Smalltalk-80 and Self** ([Smalltalk Design Principles](https://archive.esug.org/HistoricalDocuments/Smalltalk80/DesignPrinciples/DesignPrinciples.html), 1981; [Self](https://bibliography.selflanguage.org/self-power.html), 1987): Built live image-based programming systems in which running objects, tools, and compilers coexist inside one inspectable, modifiable environment.
- **Project Oberon** ([Wirth & Gutknecht](https://people.inf.ethz.ch/wirth/ProjectOberon/), 2013): Implemented a complete operating system, compiler, and processor design compact enough to read end to end from high-level modules down to Verilog.
- **EROS and Theseus** ([EROS](https://sites.cs.ucsb.edu/~chris/teaching/cs290/doc/eros-sosp99.pdf), SOSP 1999; [Theseus](https://www.usenix.org/conference/osdi20/presentation/boos), OSDI 2020): EROS provided capability-enforced isolation over persistent single-level checkpoints; Theseus structured an operating system out of Rust cells with compiler-checked boundaries to support safe live replacement of kernel components.
- **Speculator and TxOS** (Nightingale et al., SOSP 2005; Porter et al., SOSP 2009): Introduced speculative execution and transactional system calls inside an OS kernel, isolating speculative state and delaying external outputs until invariants succeed.
- **Adapton** ([Hammer et al.](https://matthewhammer.org/adapton/), PLDI 2014): Formulated composable, demand-driven incremental computation graphs that selectively re-evaluate only affected subcomputations as inputs change.
- **POEtic, Cell Matrix, and Stringmol** ([POEtic](https://web.cecs.pdx.edu/~mperkows/CAPSTONES/Poetic/AAthoma04poetic.pdf), 2004; [Cell Matrix](https://songlinesystems.com/cm-hardware.html); [Stringmol](https://eprints.whiterose.ac.uk/id/eprint/117175/1/01_06_2017_Semantic_c.pdf), 2017): Investigated reconfigurable cellular electronics and artificial chemistries capable of self-reconfiguration and constructor emergence inside spatial fabrics.
- **Developmental and cellular precedents** ([Beisson & Sonneborn](https://pmc.ncbi.nlm.nih.gov/articles/PMC219507/), PNAS 1965; [Gerhart & Kirschner](https://pmc.ncbi.nlm.nih.gov/articles/PMC1876433/), PNAS 2007; Kawai et al., *Neuron* 2015): Demonstrated cytoplasmic structural inheritance in *Paramecium*, explained how conserved core processes facilitate heritable variation, and showed how motor cortex guides early skill acquisition while crystallized subcortical pathways sustain execution after cortical removal.

## Collaboration

Because these questions cut across developmental biology, neuroscience, control theory, machine learning, programming languages, and operating systems, we welcome feedback from people who do not use Rust or GitHub Pull Requests:

- Critiques of the framing, biological assumptions, or potential counterexamples can be shared via GitHub Discussions, an [Idea / Critique issue](.github/ISSUE_TEMPLATE/04_interdisciplinary_idea.md), or email (`wenggehua@westlake.edu.cn`).
- You can run your own `.lo` experiments, try solving the 1-bit time-slot memory puzzle in a standalone crate against `LocalConstructorUnit`, or connect external models through [`python/`](python/) without changing core code (see [`CONTRIBUTING.md`](CONTRIBUTING.md)).
- Reproducible counterexamples against any claim in [`docs/non_claims.md`](docs/non_claims.md) are always welcome.

## Running locally

Requires Rust `1.78+`. Core crates depend only on `serde` and `serde_json`.

```bash
cargo test --workspace
cargo run --release -p lo-cli -- run packages/facilitated_two_day
cargo run --release -p lo-cli -- freeze packages/facilitated_two_day J_SHARED --out target/frozen_j_shared.lo
cargo run --release -p lo-cli -- serve 8765
```

Dual-licensed under [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE). Architecture details: [`ARCHITECTURE.md`](ARCHITECTURE.md). Governance: [`GOVERNANCE.md`](GOVERNANCE.md).
