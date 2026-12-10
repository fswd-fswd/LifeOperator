# LifeOperator

**A runtime for programs that grow and rewire themselves while running (`v0.3.2-alpha.1`)**

> **Standard programs assume we finish building before we start running.**  
> **LifeOperator asks how a running system can meet unfamiliar components, build small readable modules to work with them, and stay safe for whatever calls them next.**

**Author**: Gehua Weng (PhD Researcher, Center for Interdisciplinary Studies (CIS), Westlake University) · **`wenggehua@westlake.edu.cn`**

[Interactive Page](https://fswd-fswd.github.io/LifeOperator/viz/index.html) · [Vision](VISION.md) · [Roadmap](ROADMAP.md) · [Open Challenge #1](docs/challenges/01_clock_and_probe_discovery.md) · [15-Min Guide](docs/quickstart_first_lo_program.md) · [Architecture](ARCHITECTURE.md) · [Non-Claims](docs/non_claims.md) · [Discussions](https://github.com/fswd-fswd/LifeOperator/discussions)

---

## 1. The Core Idea: Building While Running

Software and deep learning usually separate **building** from **running** in opposite ways. Conventional code is compiled offline: it is readable and exact, but brittle when an undocumented state or changed partner shows up. Neural networks learn from data, but once deployed their weights are usually frozen at uniform compute cost—and updating them live risks overwriting older skills inside an opaque matrix.

Living systems do not have this split. Embryos grow new tissues while staying alive; nervous systems replace motor circuits without losing learned habits; cells read DNA blueprints using machinery that is already running. LifeOperator is an early testbed exploring this regime, both as a **userspace runtime** (inspired by Erlang/BEAM and Smalltalk images) and as a **replayable model system** where every run can be rewound, forked, or ablated to see what breaks.

| | Conventional Code & Deep Learning | Living Systems | LifeOperator |
| :--- | :--- | :--- | :--- |
| **Building vs. running** | Compile or train offline, then run a fixed artifact. | Growth, protection, and action happen in one lifetime. | Runs deterministically when things work (`0` probes); rehearses in a sandbox when something fails. |
| **Learning & cost** | Frozen models pay full compute on every routine call; live updates risk forgetting. | Familiar habits are cheap; local mismatches accumulate until triggering targeted remodeling. | Keeps local traces and steers around existing guarantees; slow LLM teachers step in only on friction and then detach. |
| **Interfaces & heredity** | Fixed signatures; `yes/no` outputs hide internal cues; glue code rots. | Tissues connect on contact, keep intermediate signals, and pass down structure alongside DNA. | Unfamiliar units grow readable `.lo` modules on contact, leaving fixed rules, re-checking helpers, or live partners. |

![How One Capability Lives Across Learning, Programming, and Evolution](docs/assets/capability_life_history.svg)

We track one capability across three stages:

1. **Encounter and local learning.** Suppose a new sensor wire only sees $z_t = \sigma x_t$, where the sign $\sigma \in \{-1, +1\}$ is hidden and $x_t$ is equally likely to be $+1$ or $-1$. Watching $z_t$ alone never reveals the sign. Brief co-presence with an anchored partner—or sending a small test pulse and watching the echo—turns action into a new observation. Routine calls stay silent; small mismatches ignore random noise and wake a slow teacher only when needed. *(Open question in `Roadmap B1`: can an action grown today serve as tomorrow's test probe?)*
2. **Third-party use and why an OS is needed.** Hand-written modules and runtime-grown circuits share the same `.lo` format, so a third program can call what two units grew yesterday. Once downstream callers rely on an interface, two OS problems appear right away: calling `observe()` on an active probe can disturb a shared device if concurrent callers collide, and swapping coupled parts mid-run (like $y = a \cdot b \cdot u = u$) cannot be done one unit at a time without a temporary `bud` pocket holding both together. *(Open hypothesis in `Roadmap A3`: sustained downstream reliance may naturally lock the used core while keeping unused edges sensitive.)*
3. **What gets passed on.** An older program can leave three things behind for newcomers: a **frozen answer** (fast, zero runtime checks, but breaks if a partner flips), an **executable way to re-ask the question** (costs a probe when transplanted, but wins whenever partner flips cost more than probing, $pL > c$), or a **living partner** that changes the starting environment itself. *(Open hypothesis in `Roadmap Line C`: pairing dual-channel inheritance with resource budgets could let cooperating units evolve as higher-level wholes.)*

---

## 2. What Runs Today (60-Second Proof & 64-Seed Results)

You can run both main experiments locally in about a minute:

```bash
cargo run --release -p lo-cli -- run packages/copresence_three_act
cargo run --release -p lo-cli -- freeze packages/copresence_three_act J_CAL
cargo run --release -p lo-cli -- run packages/facilitated_two_day
cargo run --release -p lo-cli -- bench --seed 20261209 --trace-dir viz/traces
```

![First Empirical Benchmarks Across 64 Seeds](docs/assets/a1_copresence_and_bud_results.svg)

- **Co-presence calibration and host flips ([`packages/copresence_three_act`](packages/copresence_three_act), Panels A–B).** Watching $z_t = \sigma x_t$ alone stays at chance even after 200 steps (`53.1% ± 6.3%`). A single shared event (`k = 1`) alongside a temporary reference unit fixes the sign. After we disable and remove that reference unit, the exported `.lo` module keeps running at `100%` accuracy and carries a small helper (`recalibrate_polarity`) without adding any new opcode types to the runtime. When a new host flips polarity with probability $p$ (wrong-sign loss $L = 10$, re-probe cost $c = 2$), keeping the re-asking helper beats both bare frozen answers and replaying old logs above $p^* = c/L = 0.20$.
- **Live coupled swaps and concurrent observations (Panel C).** Under the live rule $y = a \cdot b \cdot u = u$, trying to move $(a, b)$ from $(1, 1)$ to $(2, 0.5)$ one unit at a time fails `100%` of the time at the safety gate (`0` live corruptions). Staging both inside a temporary [`BudPocket`](crates/lo-kernel/src/bud.rs) switches them together cleanly (`100%`, `0` faults). At the same time, `12` concurrent readers on an active probe share `1` physical pulse (`11` merged).
- **Keeping intermediate echoes & [Open Challenge #1](docs/challenges/01_clock_and_probe_discovery.md).** In [`packages/facilitated_two_day`](packages/facilitated_two_day), keeping Day 1's raw 3-way echo lets Day 2 learn a stricter filter in `12–16` tries instead of `22–30` from scratch (`0` owner overwrites). Deleting the single `mount` line in [`07_independent_follower.lo`](packages/facilitated_two_day/07_independent_follower.lo) immediately drops accuracy to `"COLD_MISS"`. Inside that same file, a 1-bit task driven by a public clock pulse while Day 1's sensor stays flat is **refused (`CalibrationFailed`)**—which is where **[Open Challenge #1](docs/challenges/01_clock_and_probe_discovery.md)** begins.

```text
// Plain .lo exported by `lifeop freeze packages/copresence_three_act J_CAL`:
unit J_CAL_grown_unit (owner = caller_13) {
  cell J_CAL__sigma_hat : Int = 1
  cell J_CAL__calibrated_x : Int = -1
  observe calibrated_x_obs = (J_CAL__sigma_hat * raw_z)
  act invalidate_calibration (/* rev=1 */) { set J_CAL__sigma_hat = 0 }
  act recalibrate_polarity (/* rev=1 */) {
    hesitate_if arg == 0 "nonzero_reference_witness_required"
    set J_CAL__sigma_hat = (raw_z * arg)
  }
  act act_aligned (/* rev=1 */ effect_intent = "commit_aligned", witness = aligned_witness, expected = 1) {
    hesitate_if J_CAL__sigma_hat == 0 "polarity_uncalibrated_companion_required"
    set J_CAL__calibrated_x = (J_CAL__sigma_hat * raw_z)
    invoke follow("apply_signed_drive", (J_CAL__sigma_hat * raw_z))
  }
}
```

---

## 3. How the Runtime Is Organized

To keep the core small and auditable, [`ARCHITECTURE.md`](ARCHITECTURE.md) separates a fixed **runtime kernel** (cells, traces, safety rollback, budgets) from **`.lo` modules**, **learning builders**, and **optional native/GPU accelerators**—so new capabilities can be written in `.lo` without expanding the kernel's instruction set:

![Four Machine Strata and Multi-Host Overlay OS Carriers](docs/assets/architecture_and_modules.svg)

| Command / Verb | What it does | Status (`v0.3.2`) |
| :--- | :--- | :--- |
| `mount` · `form_junction` | Load `.lo` units with private state and connect their public pins | Running |
| `promise` · `hesitate` | Roll back unsafe updates before commit (`0` overwrites) and pause before risky hardware output | Running |
| `trial` · `develop` | Test probes and candidate circuits in an isolated copy under a strict probe cap | Running |
| `bud` · `transplant` | Stage coupled live updates together (`BudPocket`) and re-check polarity in a new host | Running (`A1`) |
| `pin` · `follow` · `freeze` | Lock an audited version, follow updates, or export grown units back to plain `.lo` text | Running |
| `lesion` · `snapshot` · `replay` | Disable a grown unit to test necessity, save full snapshots (with in-flight signals), and replay bit-for-bit | Running |
| `prune` · `grow/quote` | Drop unused state (`#8`) and move remaining builders into `.lo` so the core stays `< 1,000` lines (`F1`) | Open |

---

## 4. Long-Term Directions & How to Get Involved

| # | Goal ([`VISION.md`](VISION.md) · [`ROADMAP.md`](ROADMAP.md)) | Concrete test we are working toward | Status |
| :- | :--- | :--- | :--- |
| **1** | **Model system for developmental biology** | Ablation tests showing when co-presence calibration and `bud` pockets are required | Running (`A1`) / Active (`A2`) |
| **2** | **Online learning without backprop** | Recovering from streaming drift with local traces and `0` routine LLM teacher tokens | Active / Seed (`B1–B3`) |
| **3** | **Cost & tradeoffs of acquiring programs** | Measuring probe cost vs. forgetting and testing whether stable cores emerge (`A3`) | Seed (`A3, B2`) |
| **4** | **Safe live software & lab machines** | `0` safety violations while replacing `100%` of running parts or drifting instruments | Foothold + `A2` |
| **5** | **Co-evolution & higher-level units** | Seeing cooperating pairs reproduce and compete under resource budgets | Seed (`C1–C2`) |
| **6** | **Automated readable experiments** | Discovering multi-rhythm circuits from black-box tests (`0%` noise shortcuts) | Active (`B1`) |
| **7** | **Software that repairs upstream drift** | Adapters that detect changed partner conventions and recalibrate safely | Running (`A1`) |
| **8** | **Local, ownable `.lo` intelligence** | Zero-install browser playground and shareable snapshots across machines | Active (`F2`) |

**Ways to contribute (no Rust required):**
- **Biology**: Tell us where real epithelial pockets, cortical inheritance, or partner co-evolution break our `A1/C1` assumptions ([Discussions](https://github.com/fswd-fswd/LifeOperator/discussions) / [Idea Issue](.github/ISSUE_TEMPLATE/04_interdisciplinary_idea.md)).
- **Physics & Complex Systems**: Propose clean controls for testing core-vs-frontier sensitivity without mistaking engineered tradeoffs for criticality (`Roadmap A3`).
- **Neuroscience & ML**: Try **[Open Challenge #1](docs/challenges/01_clock_and_probe_discovery.md)**, test local eligibility rules (`B3`), or plug in LLM teachers via [`python/`](python/).
- **Artificial Life, PL & OS**: Help design task-budget ecologies (`Line C`), move remaining Day-1/2 templates out into `.lo` (`F1`), or build the WebAssembly playground (`F2`).

---

## 5. Background, Explicit Limits & Build

Full annotations of related work (2019–2026 and classical foundations) are in **[`docs/related_work.md`](docs/related_work.md)**:
- **Biology**: *Beisson & Sonneborn (1965)*; *Knudsen & Brainard (1991)*; *Gerhart & Kirschner (2007)*; *Galenza et al. (2023)*; *Levin (2022–2024)*.
- **Active Learning & Continual AI**: *Moore (1956)*; *Angluin ($L^*$)*; *Drescher (1991)*; *Kawai & Ölveczky (2015)*; *Sutton (`OaK`)*.
- **Physics & Learning**: *Ashby (1952)*; *Carlson & Doyle (HOT, 1999)*; *Still et al. (2012)*; *Stern et al. (PRL 2025)*.
- **Artificial Life**: *Hinton & Nowlan (1987)*; *Fontana & Buss (1994)*; *Ludwig et al. (2000)*; *Hammerschmidt et al. (2014)*; *BFF (2024)*.
- **Live Systems**: *Smalltalk-80*; *Chandy & Lamport (1985)*; *EROS*; *TxOS*; *Theseus OS (2020)*; *Syndicate*; *HVM2*.

**What we do not claim ([`docs/non_claims.md`](docs/non_claims.md))**: Mounted `.lo` units never mutate on their own when nothing is failing (`0` probes when untroubled); irreversible external devices rely on pre-output pauses (`Hesitate`) rather than rollback; local derivative checks (`lo-evolve`) are first-order heuristics with explicit nonlinear ($Y = u + v^2$) and asynchronous ($y = a b u$) edge cases; Day-2 echo retention was designed by hand pending `Roadmap B2`; and `A3`, `B3`, `Line C`, and `F2` are still open research.

**License & Collaboration ([`CONTRIBUTING.md`](CONTRIBUTING.md))**: Dual-licensed under **`MIT OR Apache-2.0`** (`Signed-off-by` DCO 1.1). Standalone `.lo` packages, counterexamples, and critiques via [Discussions](https://github.com/fswd-fswd/LifeOperator/discussions), [Issues](https://github.com/fswd-fswd/LifeOperator/issues), or **`wenggehua@westlake.edu.cn`** are credited directly alongside code.

```bash
cargo test --workspace && cargo run -p lo-evolve --example three_author_inheritance
cargo build --release -p lo-ffi && pip install ./python && python3 python/examples/custom_python_tutor.py
```
