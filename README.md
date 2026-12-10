# LifeOperator

**An Artificial Dissectible Model Organism and Userspace Overlay Operating System for Self-Constructing Computation (`v0.3.2-alpha.1`)**

> **Turing machines answer how a known program is executed.**  
> **LifeOperator asks how a running system that cannot shut down turns encounters with the unknown into readable, bounded `.lo` units — altering the programmable environment for whatever arrives next while preserving what already works.**

**Author & Contact**: Gehua Weng (PhD Researcher, Prof. Chao Tang's Lab, Center for Quantitative Biology, Westlake University) · **`wenggehua@westlake.edu.cn`**

[Illustrated Project Page](https://fswd-fswd.github.io/LifeOperator/viz/index.html) · [Vision & Eight Exits](VISION.md) · [Roadmap & Branch Maturity](ROADMAP.md) · [Open Challenge #1](docs/challenges/01_clock_and_probe_discovery.md) · [15-Min Hands-On Guide](docs/quickstart_first_lo_program.md) · [Architecture](ARCHITECTURE.md) · [Explicit Non-Claims](docs/non_claims.md) · [Collaborate](CONTRIBUTING.md)

---

## 1. Why We Are Building This: A City That Cannot Shut Down

Imagine a city whose subways, water mains, and hospitals cannot stop for a minute, yet must continually rewire intersections, replace aging parts, and learn new routes. Living matter works this way every day: an embryo builds organs through local cell contact while staying alive; a developing larva replaces motor circuits mid-swim without losing learned behavior; a brain forms new memories while relying on old ones. Neither DNA nor any single cell executes on a blank chip — **existing cellular machinery acts as the decoder**, reading blueprints alongside local interactions to build the next layer while protecting vital functions.

Modern computing splits **building** from **running**:

| Dimension | Modern EECS (Software & Deep Learning) | Nature's Developmental Medium | What LifeOperator Explores |
| :--- | :--- | :--- | :--- |
| **1. Building vs. Running** | Compilation or offline `backward()` training sits outside deployed execution (`eval()`).<br>*Grants: speed & exact specs, at the cost of halting to change.* | Action, local feedback, protection, and structural growth run concurrently inside one lifetime (*the living Ship of Theseus*). | Deterministic execution when contracts hold (`0` probes, `0` mutations), paired with isolated rehearsal when friction occurs. |
| **2. Learning & Cost** | Foundation models ship as **crystallized intelligence** (uniform token cost on routine calls); continuous dense-weight updates risk washing out older tasks. | **Fluid, punctuated learning**: familiar routines cost almost nothing; local mismatches accumulate until crossing a threshold to trigger targeted restructuring, then slow teachers step aside. | Local mismatches stay local alongside decaying traces; slow planners/LLMs wake only on novel `Hesitate` boundaries and detach to `0` token cost. |
| **3. Interfaces, Heredity & Ecology** | Modules require pre-agreed signatures; narrow `yes / no` returns discard intermediate signals; software slowly rots under glue code and upstream drift. | Tissues form interfaces on contact, retain intermediate pathways (*facilitated variation*), and pass down blueprints, calibrated structures, and living partners across generations. | Unfamiliar units grow readable `.lo` organs on contact, leaving frozen answers, executable re-calibration companions, or living partners for newcomers. |

LifeOperator therefore serves **two complementary roles**:
1. **For biology, physics, and learning science — an artificial, fully dissectible model organism** (like sandpiles for non-equilibrium physics or lattice models for protein designability), where every trajectory can be replayed bit-for-bit, forked, or surgically lesioned to test *why* self-reconstructing systems require specific design rules.
2. **For computer science — a userspace Overlay Operating System and Living Image** (in the lineage of Erlang/BEAM and Smalltalk images, paired with Git), running atop existing OSes today while targeting zero-install WASM browser playgrounds and future asynchronous neuromorphic hardware.

---

## 2. How One Capability Lives Across Learning, Programming & Evolution

Learning, development, OS governance, heredity, and open-ended evolution are not separate projects here — they are **three consecutive stages in the life history of one capability across two handoffs**:

![How One Capability Lives Across Learning, Programming, and Evolution](docs/assets/capability_life_history.svg)

### Stage I · Encounter, Co-Presence & Backprop-Free Fluid Learning
- **Co-presence and active sensing (`Core I: Sensing ↔ Acting`)**: When passive labels are blind or a new unit's local signal $z = \sigma x$ has unknown polarity $\sigma \in \{+1, -1\}$, running alone forever cannot recover $\sigma$. Brief co-presence with an established partner on the same event — or firing a bounded rehearsal pulse and reading its echo within a finite window — turns action into a new observation (like barn-owl vision calibrating auditory maps, *Knudsen & Brainard 1991*, or weakly electric fish probing murky water). *Today's prototype verifies observation reuse and exported action calls; whether a newly grown action can itself become tomorrow's exploratory probe remains our central open conjecture.*
- **Accumulate → Threshold → Reorganize**: Instead of global backpropagation, routine life runs silently. Local mismatches (`frustration`) stay local with decaying signal traces (matching three-factor eligibility traces and event-driven continuous-time / liquid units), ignore unlearnable white noise, absorb small shifts inside existing commitment nullspaces, and trigger structural growth or detachable slow teachers only when unresolved surprise crosses a threshold.

### Stage II · Third-Party Programming, Use-Driven Core & Why This Forces an OS (*Handoff 1*)
- **Shared representation (`Core II: Written Unit == Grown Unit`)**: Hand-written `.lo` modules and runtime-grown boundary circuits produce the exact same first-class runtime object (`Unit`), decompilable back into readable `.lo` source. A third programmer arriving tomorrow can call what A and B grew today without re-running their learning history.
- **Ecology begins at first third-party dependence**: Once downstream programs bind `Promise` contracts to an organ, their reliance gradually locks it into a **conserved, HOT-like ordered core** while uncommitted boundary directions stay sensitive to novelty (*ordered core, plastic/critical frontier*).
- **Why an OS kernel is required**: Calling `observe()` on an active organ can emit physical probe pulses into shared matter (requiring kernel arbitration so concurrent callers do not pollute one another's echoes), and replacing coupled asynchronous parts mid-run (like serial multipliers under $y = a b u = u$) often cannot step one unit at a time in place without a **temporary `bud` co-presence pocket** (mirroring transient barrier pockets in renewing *Drosophila* gut epithelia, *Galenza et al. 2023*).

### Stage III · Three Forms of Legacy, Dual-Channel Heredity & Partner Ecology (*Handoff 2*)
Across sessions and generations, an older program can alter the computational world for newcomers in **three distinct ways**:
1. **Leave a frozen answer** (a fast static `.lo` circuit — optimal when partners stay stable);
2. **Leave an inherited way of re-asking the question** (an active organ bundled with an **executable calibration companion** that re-probes when mounted into a drifted host — strictly favored when partner turnover loss exceeds re-probing cost, $pL > c$);
3. **Stay alive as a co-present partner**, creating a richer starting niche where one unit's new distinction gives neighbors a reason to maintain signals that used to be worthless.

Combined with **dual-channel heredity** (mutable `.lo` seed blueprints + inherited intermediate structures / Living Images where existing machinery decodes new growth), **task-as-food metabolic budgets** (curbing trivial replicators and pruning idle tissue), and **`Junction` symbiotic fusion** (upgrading `A + Organ + B` from a *programming unit* toward a reproducing *evolutionary unit*), this frames our long-horizon attack on open-ended evolution.

---

## 3. Four Machine Strata & Experimental Machine Verbs

To ensure hardcoded Designer templates never cap what the machine can grow, LifeOperator separates **Machine Physics** from **Chemistry**, **Biology**, and **Optional Speed Jets** (governed by the **Enum Zero-Growth Target** in [`ARCHITECTURE.md`](ARCHITECTURE.md)):

![Four Machine Strata and Multi-Host Overlay OS Carriers](docs/assets/architecture_and_modules.svg)

| Machine Verb | What It Lets a Programmer or Experimenter Do | Status in `v0.3.2` |
| :--- | :--- | :--- |
| `mount` / `form_junction` | Load `.lo` units with sealed private state and bring them into bounded boundary contact | `🟢 Running` |
| `promise` / `hesitate` | Enforce atomic pre-commit rollback on internal invariants (`0` clobbers) & pre-output brakes on hardware | `🟢 Running` |
| `trial` / `develop` | Rehearse candidate probes and circuits inside an isolated copy under a hard actuation ceiling | `🟢 Running` (template ladder) |
| `pin` / `follow` / `freeze` | Lock an audited revision, track ongoing intent updates, or decompile grown organs to plain `.lo` code | `🟢 Running` |
| `lesion` / `snapshot` / `replay` | Surgically ablate organs, save consistent-cut **Living Images** (with in-flight delayed signals), and replay bit-for-bit | `🟢 Running` |
| `bud` / `transplant` / `prune` | Co-present transitional pockets for live replacement/speciation, self-calibrating host transplants, and metabolic pruning | `🟡 Active` / `🌱 Seed` |

---

## 4. See Today's Foothold in 60 Seconds (And Attack Open Challenge #1)

Today's `v0.3.2-alpha.1` workspace does **not** pretend the full evolutionary machine is finished; it tests the elementary handoff chain cleanly without hiding behind statistical noise:

```bash
# 1. Run the 3-day shared-resource developmental session (Day 1 growth -> Day 2 echo reuse -> Day 3 caller)
cargo run --release -p lo-cli -- run packages/facilitated_two_day

# 2. Decompile the runtime-grown organ back into plain, Git-reviewable .lo source code
cargo run --release -p lo-cli -- freeze packages/facilitated_two_day J_SHARED --out target/frozen_j_shared.lo

# 3. Run the three-author commitment-nullspace capability inheritance example
cargo run -p lo-evolve --example three_author_inheritance
```

![First experimental test and immediate unsolved rhythm puzzle](docs/assets/prototype_and_open_questions.svg)

1. **Day 1 (Active probe + preserved echo)**: A shared resource cycles through *Busy*, *Cold*, and *Ready* while its passive status label always reads `"ONLINE"`. After failing on a cold slot, isolated rehearsal discovers a 3-way echo (`0` owner corruptions), returns a 1-bit *"free?"* check to Day 1, and preserves the raw 3-way echo in `J_SHARED__raw_echo_tap`.
2. **Day 2 (Echo reuse, `12–16` vs. `22–30` tries)**: A new task needs *Ready* slots only. Branching off Day 1's kept echo finishes in `12–16` simulated tries across all 64 seeds (`0–63`) versus `22–30` tries from scratch (*mechanism verified; learning which intermediates to retain across random worlds under memory limits is open in `Roadmap B2`*).
3. **Day 3 (Third-party `.lo` caller & 1-line lesion, [`07_independent_follower.lo`](packages/facilitated_two_day/07_independent_follower.lo))**: With all constructors disabled, an independent 15-line caller mounts `frozen_j_shared.lo` and calls `"opportunistic_direct_commit"` (`0` cold misses); removing that single `mount` line immediately strikes the cold resource (`"COLD_MISS"`). Likewise, [`three_author_inheritance.rs`](crates/lo-evolve/examples/three_author_inheritance.rs) shows Author C steering an emergent `ker(J_P)` handle born between Authors A and B at `0.0` invariant drift while blocking unauthorized callers.

```text
// Plain .lo source exported by `lifeop freeze` (0 private neighbor cells accessed):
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

**Where humans still helped — and [Open Challenge #1](docs/challenges/01_clock_and_probe_discovery.md)**: In this prototype, humans listed the candidate actions, boundary wires, safety promise, and three circuit templates. Inside [`02_shared_organ.lo`](packages/facilitated_two_day/02_shared_organ.lo), two tasks each require 1 bit of memory: flipping on a sensor edge is solved automatically, whereas flipping on every public time-slot pulse while Day 1's sensor stays flat is **honestly refused (`CalibrationFailed`)** even though the slot pulse wire is public. Solving multi-wire rhythm discovery (`0%` false shortcuts on noise) and second-order action-as-probe discovery — without reading all nine crates — is detailed in our standalone **[Open Challenge #1 Guide](docs/challenges/01_clock_and_probe_discovery.md)**.

---

## 5. Research Tree, Eight Long-Horizon Exits & Entry Points by Discipline

[`VISION.md`](VISION.md) and [`ROADMAP.md`](ROADMAP.md) organize the long-term program into three parallel lines (**Line A**: Bounded Reconstruction, `bud` Handoffs & Punctuated/Critical Learning; **Line B**: Backprop-Free Fluid Intelligence; **Line C**: Dual-Channel Heredity & Open-Ended Task Ecology) leading toward **eight cross-disciplinary exits**:

| # | Long-Horizon Exit ([`VISION.md §4`](VISION.md)) | Core Payoff & First Falsifiable Signal | Horizon Status |
| :- | :--- | :--- | :--- |
| **1** | **Quantitative & Developmental Biology Model System** | Replayable causal ablations on co-presence calibration, transient `bud` pockets & core/frontier split | `🟡 Active` (`A1–A3`) |
| **2** | **Fluid Intelligence Without Backpropagation** | Local error-triggered growth + liquid eligibility traces + detachable LLM teachers (`0` routine tokens) | `🟡 / 🌱` (`B1–B3`) |
| **3** | **Physics of Learning & Acquirability Complexity** | Probe/mismatch thermodynamic bounds & causal phase-clamping of *accumulate → threshold → reorganize* | `🌱 Seed` (`A3, B2`) |
| **4** | **Intrinsically Bounded Adaptation & Physical/Lab Machines** | `0` promise violations across `0% → 100%` Theseus part replacement & drifted instrument twins | `🟢 / 🟡` (`A2`) |
| **5** | **Open-Ended Evolution & Symbiotic Layering** | Task-as-food + partner niches + `Junction` encapsulation upgrading pairs into evolutionary units | `🌱 Seed` (`C1–C2`) |
| **6** | **Mechanized Experimental Science** | Bounded probes as experiments; frozen `.lo` organs + calibration code as reviewable scientific theories | `🟡 Active` (`B1`) |
| **7** | **Self-Maintaining, Non-Decaying Software** | Unfamiliar modules grow & recalibrate audited `.lo` adapters across upstream drift without glue-code rot | `🟢 / 🟡` (`A1`) |
| **8** | **Locally Owned Intelligence & Living-Image Commons** | Capabilities grow locally as readable `.lo` units and forkable **Living Images** you own and exchange | `🟢 / 🟡` (`F2`) |

### Where You Can Step In Today (Zero Rust Required)
- **Developmental, Quantitative & Evolutionary Biologists**: Critique where real morphogenesis, regeneration blastemas, cortical inheritance, or partner co-evolution diverge from our abstractions, or propose minimal biological necessity tests ([Idea Issue](.github/ISSUE_TEMPLATE/04_interdisciplinary_idea.md) / Discussions).
- **Physicists & Complex-Systems Researchers**: Test commitment-capacity / jamming bounds, directional perturbation anisotropy, mismatch dissipation, and rigorous HOT-vs-criticality controls (`Roadmap A3`).
- **Neuroscientists & ML / Continual-Learning Researchers**: Attack **[Open Challenge #1](docs/challenges/01_clock_and_probe_discovery.md)** ($L^*$ + information-theoretic clock selection), local three-factor liquid units (`B3`), or Python foundation-model teacher distillation ([`python/`](python/)).
- **Artificial Life & Open-Endedness Researchers**: Help design the minimal metabolic task ecology, dual-channel heredity trade-offs ($pL > c$), and life-cycle transitions (`Roadmap Line C`).
- **PL, Operating Systems & Rust Engineers**: Help shrink Stratum 0 into a `< 1,000`-line self-hosted physics kernel (`Enum Zero-Growth`, `Roadmap F1`) or compile the playground to WebAssembly (`F2`).

---

## 6. Contemporary (2019–2026) & Classical Lineage

LifeOperator stands respectfully on recent and classic work across disciplines (full annotations in [`docs/related_work.md`](docs/related_work.md)):
- **Contemporary Explorations (2019–2026)**: **Michael Levin** (*Multiscale Competency & Polycomputing*); **Galenza et al.** (*Nature Cell Biol 2023*, transient epithelial renewal pockets), **Stern et al.** (*PRL 2025*, directional physical learning) & **Zhang & Tang** (*PNAS 2025*, punctuated criticality in learning); **HigherOrderCO** ([HVM2 & Bend](https://github.com/HigherOrderCO/HVM2)); **Tony Garnock-Jones** ([Syndicate Dataspace OS](https://syndicate-lang.org/)); **Egglog** (PLDI 2023); **Theseus OS**, **ETH Coyote** & **Ouros** (live-evolving Rust OS & reconfigurable FPGA substrates); **Agüera y Arcas et al.** ([Computational Life / BFF](https://arxiv.org/abs/2406.19108)), **Lenia** & **FunSearch**; **Richard S. Sutton** (`OaK`), **GPM** nullspace continual learning, **Liquid Time-Constant Networks** & dendritic local credit assignment.
- **Classical Foundations**: **Moore (1956)**, **Drescher (1987/1991)**, **Angluin ($L^*$)**, **Rivest & Schapire (1993)** & **Knudsen & Brainard (*Science* 1991)** (active state identification & co-present cross-modal calibration); **Ashby (1952)**, **Bak–Tang–Wiesenfeld (1987)**, **Li–Helling–Tang–Wingreen (*Science* 1996)**, **Carlson & Doyle (1999)**, **Gerhart & Kirschner (2007)** & **Ma–Tang (*Cell* 2009)** (ultrastability, SOC vs. HOT, designability, facilitated variation & minimal adaptive topologies); **Beisson & Sonneborn (1965)**, **Hinton & Nowlan (1987)**, **Fontana & Buss (*AlChemy*, 1994)**, **Ludwig et al. (*Nature* 2000)**, **Zaman et al. (2014)** & **Hammerschmidt et al. (*Nature* 2014)** (structural inheritance, Baldwin effect, co-evolved portability & major transitions); **Still et al. (2012)**, **Lan & Tu (2012)**, **Kolchinsky & Wolpert (2017)** & **Kawai & Ölveczky (*Neuron* 2015)**; **MIT Lisp Machine**, **Smalltalk-80**, **Project Oberon**, **EROS**, **Speculator**, **TxOS**, **Reitblatt et al. (2012)**, **Adapton** & **Urbit/Nock**.

---

## 7. Honest Boundaries, Open Lab Collaboration & Build Guide

- **Explicit Non-Claims ([`docs/non_claims.md`](docs/non_claims.md))**: Mounted `.lo` units never mutate in the dark (`0` probes and `0` mutations when `frustration == 0`); internal `Promise` rollback is paired with mandatory pre-output `Hesitate` gating on irreversible external hardware; first-order Jacobian nullspace checks (`RankDeficientNeedsTopology`) are documented as local heuristics with explicit nonlinear ($Y = u + v^2$) and asynchronous ($y = a b u$) boundary cases; Day-2 raw-echo retention is disclosed as a human-seeded mechanism pending `Roadmap B2`; and population evolution (`Line C`), liquid plasticity (`B3`), and `bud` handoff pockets (`A1`) are clearly marked open rather than overstated as done.
- **Open Research Culture & Dual Licensing ([`CONTRIBUTING.md`](CONTRIBUTING.md))**: LifeOperator is an early, openly developed research codebase initiated at Westlake University under **`MIT OR Apache-2.0`** dual licensing (with lightweight `Signed-off-by` DCO 1.1 provenance). Whether you publish out-of-tree `.lo` organisms or custom constructors in your own repo, post counterexamples or biological critiques in **GitHub Discussions / Issues**, or drop a short note to **`wenggehua@westlake.edu.cn`**, substantive ideas and falsifications are credited directly alongside code.

```bash
# Core Rust workspace (requires Rust 1.78+; core kernel crates depend only on serde & serde_json)
cargo test --workspace
cargo run --release -p lo-cli -- bench --seed 20261209 --trace-dir viz/traces

# Optional Stratum-3 Python Tutor Bridge (0.3.2a1)
cargo build --release -p lo-ffi && pip install ./python && python3 python/examples/custom_python_tutor.py
```
