# LifeOperator

An open research project asking: **what would a computer look like if running programs could build new ways to observe, remember, and act — and leave behind working structure that later programs can build on?**

> **Current status (`v0.3.2-alpha.1` · Early Research Prototype)**: We have **not** solved or finalized the core architecture of such a computer. This repository holds our first small experimental virtual machine (written in Rust for `.lo` programs), built so we can test concrete ideas in runnable code and see clearly where they break.

**Author & Contact**: Gehua Weng (PhD Researcher, Prof. Chao Tang's Lab, Westlake University) · **`wenggehua@westlake.edu.cn`**

[Illustrated Essay (`viz/`)](viz/index.html) · [15-Minute Hands-On Guide](docs/quickstart_first_lo_program.md) · [Vision](VISION.md) · [Open Questions & Roadmap](ROADMAP.md) · [Technical Boundaries](docs/non_claims.md) · [How to Collaborate](CONTRIBUTING.md)

---

## 1. The Question Behind This Project

In a developing organism, new abilities rarely grow from a blank slate. Structures formed to solve a simple problem today often keep richer intermediate signals than today's task strictly needed. Tomorrow, when a harder problem appears, new capability can branch off that existing machinery — while older parts that already depend on it continue to work.

Most computing systems today sit on one side or the other of a divide:

- **Hand-wired software** gives us speed, isolation, and readable code — yet module boundaries are fixed ahead of time by a programmer. If an earlier component returns only a compressed `yes / no` answer, any later program that needs a finer distinction cannot build on how that answer was produced; a human has to open the internals and rewrite the code.
- **Large neural models and agent loops** handle unfamiliar situations flexibly — yet calling a large model on every routine step does not, by itself, turn repeated experience into small, fast, dependable components that other independent programs can safely rely on.

Our long-term aim is to explore a computing substrate in the middle: a programmable machine where small capabilities can grow during execution without breaking existing guarantees, and remain plain, inspectable code afterward. **We are still at the very beginning of working out those machine rules.**

---

## 2. What Our First Small Prototype Actually Does

![Today's working prototype versus the unsolved open core boundary](docs/assets/prototype_and_open_questions.svg)

To study this concretely instead of staying in abstract philosophy, [`packages/facilitated_two_day/`](packages/facilitated_two_day/) tests one small scenario with a shared device and three independent tasks:

1. **Task 1 leaves behind more than its final answer**:
   A shared device cycles through three states (*Busy*, *Cold*, and *Ready*), while its passive status label always reads `"ONLINE"`. Sending a small test pulse returns a three-way echo. Task 1 only needs a binary answer (*"is the device free right now?"*). By trying candidate actions inside a **simulated rehearsal copy** (so the real owner's active work is never corrupted), the prototype builds that `yes / no` check — **and keeps the raw three-way echo alive alongside it**.
2. **Task 2 builds on the kept echo in roughly half the steps**:
   Later, Task 2 arrives needing to tell *Ready* apart from *Cold* — a distinction Task 1's `yes / no` output threw away. Because the raw echo from Task 1 is still there, Task 2 finishes in **`12–16` simulated tries** across 64 random seeds (`0–63`). Running the exact same builder from scratch takes **`22–30` tries**.
3. **Program 3 reuses the exported result as ordinary code**:
   Exporting the grown piece produces a plain, human-readable `.lo` file. In a fresh run with **all builders turned off**, an independently written 15-line program ([`07_independent_follower.lo`](packages/facilitated_two_day/07_independent_follower.lo)) calls the capability by name: with the exported piece mounted, a *Cold* slot is safely intercepted (`NONE`); remove that one line, and the call hits the unprimed device (`COLD_MISS`). You can run both side by side in the [15-Minute Hands-On Guide](docs/quickstart_first_lo_program.md).

### What humans still pre-supplied (an honest accounting)

This prototype does **not** discover capabilities out of thin air. In today's code, the human authors explicitly supplied:
- the list of actions a builder is allowed to try, and which signals are wired to the shared boundary;
- the safety rule that must never be broken, and the signal that marks a failed attempt;
- *when* a building pass is triggered; and
- the **three small circuit shapes** the built-in builder knows how to test (send a pulse and check its echo; branch off an existing echo; flip a 1-bit switch when a sensor changes).

---

## 3. What Remains Wide Open

Even before scaling outward, the small prototype above already exposes deep questions we have not solved — followed by larger architectural territory that will take years of exploration:

1. **How does a machine discover *which* events in time deserve memory?** *(Immediate open puzzle right inside today's example)*
   Two tasks in [`02_shared_organ.lo`](packages/facilitated_two_day/02_shared_organ.lo) each need just **one bit of memory**. In one task, the hidden state flips whenever yesterday's sensor wraps from *Free* to *Busy* — our builder finds that 1-bit circuit automatically. In the other task, the hidden state flips on **every time-slot tick**, while yesterday's sensor stays flat. Even though the time-slot wire is public and 1 bit wired to it solves the task completely, our current builder gets stuck and gives up. *How can a running machine discover from experience which events should clock its memory — and invent circuit forms beyond a hand-written list?*
2. **How should an operating system govern a component that keeps changing while others rely on it?**
   Once three independent programs depend on a grown component, and a fourth program faces new friction that pushes it to adapt further, how should the runtime store, isolate, version, or branch that living component without silent breakage?
3. **How can slow reasoning teach fast local circuits — and then step out of the way?**
   Large foundation models and planners are good at open-ended troubleshooting, while small local code is fast, cheap, and predictable. How should an external model run safe trials inside a rehearsal copy, distill a small deterministic circuit, and step completely out of routine execution until a genuinely unfamiliar case appears?
4. **How do these ideas survive in noisy, continuous, and physical worlds?**
   Today's testbed uses small discrete states in one process. Moving toward continuous signals, real physical sensors and instruments, delayed networks of independent programs, and irreversible real-world actions will test whether these abstractions hold up or need to be fundamentally rethought.
5. **How does a long-lived system stay clean instead of growing into an unreadable tangle?**
   Living organisms continuously maintain and prune old tissue. If software grows new pieces over weeks or months, what rules retire obsolete structure while keeping the whole system understandable to humans?

---

## 4. Join the Conversation — Any Discipline, No Pull Request Required

Because we are still searching for the right foundational principles, **perspectives from biology, physics, neuroscience, control theory, machine learning, programming languages, and operating systems are equally valuable** — and you do not need to write Rust or open a Pull Request to contribute:

- **Question the ideas or analogies (*zero code needed*)**: Point out where real biological development, neural learning, or systems engineering contradicts our assumptions. Open a **GitHub Discussion**, file an [Idea / Critique Issue](.github/ISSUE_TEMPLATE/04_interdisciplinary_idea.md), or write directly to **`wenggehua@westlake.edu.cn`**.
- **Experiment independently (*zero core PR needed*)**: Write your own small `.lo` scenarios, test a better builder on the 1-bit time-slot puzzle above in your own repository, or connect an external Python model via [`python/`](python/) (details in [`CONTRIBUTING.md`](CONTRIBUTING.md)).
- **Break a claim**: Reproducible counterexamples against any test or boundary condition in [`docs/non_claims.md`](docs/non_claims.md) take top priority.

---

## 5. Run the Prototype Locally

Requires a standard Rust toolchain (`1.78+`). Core crates depend only on `serde` and `serde_json`.

```bash
cargo test --workspace
cargo run --release -p lo-cli -- run packages/facilitated_two_day
cargo run --release -p lo-cli -- freeze packages/facilitated_two_day J_SHARED --out target/frozen_j_shared.lo
cargo run --release -p lo-cli -- serve 8765   # opens the local illustrated essay at http://127.0.0.1:8765
```

- **Step-by-step walkthrough (including the `NONE` vs. `COLD_MISS` comparison)**: [`docs/quickstart_first_lo_program.md`](docs/quickstart_first_lo_program.md)
- **Deeper engineering notes**: [`ARCHITECTURE.md`](ARCHITECTURE.md) · [`docs/non_claims.md`](docs/non_claims.md) · [`ROADMAP.md`](ROADMAP.md)
- **License**: Dual-licensed under [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE) · [Governance](GOVERNANCE.md) · [Code of Conduct](CODE_OF_CONDUCT.md)
