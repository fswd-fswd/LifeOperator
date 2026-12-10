# LifeOperator

**An Overlay Operating System for Self-Constructing Computation (`v0.3.2-alpha.1`)**

> **Turing machines answer how a known program is executed.**  
> **LifeOperator asks how a running system that cannot shut down turns encounters with the unknown into readable, bounded `.lo` units — altering the programmable environment for whatever arrives next while preserving what already works.**

**Author & Contact**: Gehua Weng (PhD Researcher, Center for Interdisciplinary Studies (CIS), Westlake University) · **`wenggehua@westlake.edu.cn`**

[Illustrated Interactive Page](https://fswd-fswd.github.io/LifeOperator/viz/index.html) · [Vision & Exits](VISION.md) · [Roadmap](ROADMAP.md) · [Open Challenge #1](docs/challenges/01_clock_and_probe_discovery.md) · [15-Min Guide](docs/quickstart_first_lo_program.md) · [Architecture](ARCHITECTURE.md) · [Non-Claims](docs/non_claims.md) · [Discussions](https://github.com/fswd-fswd/LifeOperator/discussions)

---

## 1. Why This Exists — and What Runs in 60 Seconds

Imagine a city whose subways, water mains, and hospitals cannot stop for a single minute, yet must continually rewire intersections, swap aging parts, and learn new routes. Living matter works this way every day: an embryo builds organs through local contact while staying alive; a larva replaces motor circuits mid-swim without losing learned behavior; **existing cellular machinery acts as the decoder** alongside DNA blueprints and local feedback. LifeOperator explores this regime both as a **userspace Overlay Operating System** (in the lineage of Erlang/BEAM and Smalltalk images paired with Git) and as a **replayable, surgically dissectible artificial model organism**.

```bash
cargo run --release -p lo-cli -- run packages/copresence_three_act
cargo run --release -p lo-cli -- freeze packages/copresence_three_act J_CAL
cargo run --release -p lo-cli -- run packages/facilitated_two_day
cargo run --release -p lo-cli -- bench --seed 20261209 --trace-dir viz/traces
```

![First Empirical Benchmarks Across 64 Seeds](docs/assets/a1_copresence_and_bud_results.svg)

1. **Co-Presence Calibration & Three Legacies ([`packages/copresence_three_act`](packages/copresence_three_act), Panels A–B)**: An uncalibrated wire $z_t = \sigma x_t$ carries `0` bits about hidden polarity $\sigma \in \{-1, +1\}$ alone (`53.1% ± 6.3%` at $T = 200$). One co-present event ($k = 1$) with a temporary scaffold pins down $\hat{\sigma}$, exports a scaffold-free `.lo` organ (`100%` accuracy after the scaffold is lesioned), and bundles an **executable calibration companion** (`0` new IR enum variants). Under host polarity flips (probability $p$, mismatch loss $L = 10$, probe cost $c = 2$), inheriting the re-asking companion beats both bare **Frozen Answers** and **Pre-Flip Raw Trace Replay** whenever $p > c/L = 0.20$.
2. **Overlay OS `BudPocket` Handoffs & Active-`observe()` Waves (Panel C)**: Under live invariant $y = a \cdot b \cdot u = u$, stepping $(1,1) \to (2, 0.5)$ one unit at a time is `100%` blocked by the `Promise` gate (`0` live corruptions), whereas staging both inside a transitional [`BudPocket`](crates/lo-kernel/src/bud.rs) promotes atomically (`100%`, `0` faults). Simultaneously, `12` concurrent readers on an active-probe organ share `1` physical pulse (`11` coalesced).
3. **Echo Reuse, 1-Line Lesion & [Open Challenge #1](docs/challenges/01_clock_and_probe_discovery.md)**: In [`packages/facilitated_two_day`](packages/facilitated_two_day), reusing Day 1's preserved 3-way echo separates *Ready* from *Cold* in `12–16` tries vs. `22–30` from scratch (`0` clobbers); deleting `mount "frozen_j_shared.lo"` in [`07_independent_follower.lo`](packages/facilitated_two_day/07_independent_follower.lo) immediately strikes the cold resource (`"COLD_MISS"`). Inside that same file, a 1-bit task clocked by a public slot pulse while Day 1's sensor stays flat is **honestly refused (`CalibrationFailed`)** — defining **[Open Challenge #1](docs/challenges/01_clock_and_probe_discovery.md)**.

```text
// Plain .lo exported by `lifeop freeze packages/copresence_three_act J_CAL` (0 new IR enum variants):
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

## 2. How One Capability Lives Across Two Handoffs

| Dimension | Modern EECS (Code & Deep Learning) | Nature's Developmental Medium | What LifeOperator Explores |
| :--- | :--- | :--- | :--- |
| **Building vs. Running** | Compilation or offline `backward()` sits outside deployed execution. | Action, protection, and growth run concurrently inside one lifetime. | Deterministic when untroubled (`0` probes/mutations); isolated rehearsal on friction. |
| **Learning & Cost** | Frozen weights spend uniform compute; dense updates risk forgetting. | Routine life is cheap; local mismatches accumulate to trigger targeted growth. | Local decaying traces + nullspace steering; LLM teachers detach to `0` routine tokens. |
| **Interfaces & Heredity** | Pre-agreed types; `yes/no` returns drop intermediate signals; glue rots. | Contact-grown interfaces, retained pathways, and blueprints decoded by cells. | Readable `.lo` organs leaving frozen answers, re-asking companions, or live partners. |

![How One Capability Lives Across Learning, Programming, and Evolution](docs/assets/capability_life_history.svg)

- **Stage I · Encounter & Fluid Learning**: Co-presence or rehearsal pulses turn action into perception (*Core I: Sensing ↔ Acting*). Local mismatches ignore white noise (`IrreducibleNoiseApoptosis`), steer inside commitment nullspaces ([`three_author_inheritance.rs`](crates/lo-evolve/examples/three_author_inheritance.rs)), or wake detachable teachers. *Open conjecture (`Roadmap B1`): can a newly grown action serve as tomorrow's exploratory probe?*
- **Stage II · Service & Overlay OS (*Handoff 1*)**: Written modules and grown circuits share one `Unit` object (*Core II: Written == Grown*). Active `observe()` waves and coupled live swaps ($y = a b u = u$) require OS kernel arbitration and `BudPocket` coexistence. *Open hypothesis (`Roadmap A3`): we hypothesize sustained downstream `Promise` reliance carves an ordered, HOT-like core with a sensitive frontier.*
- **Stage III · Heredity & Partner Ecology (*Handoff 2*)**: Programs leave **frozen answers**, **executable calibration questions** ($pL > c$), or **living partners**. *Open hypothesis (`Roadmap Line C`): pairing dual-channel heredity (`.lo` seeds + Living Images) with task-as-food budgets and `Junction` encapsulation can upgrade cooperating pairs into evolutionary units.*

---

## 3. Four Machine Strata & Experimental Machine Verbs

[`ARCHITECTURE.md`](ARCHITECTURE.md) separates **Machine Physics** from **Chemistry**, **Biology**, and **Optional Speed Jets** under the **Enum Zero-Growth Criterion**:

![Four Machine Strata and Multi-Host Overlay OS Carriers](docs/assets/architecture_and_modules.svg)

| Machine Verbs | Operational Role | `v0.3.2` Status |
| :--- | :--- | :--- |
| `mount` · `form_junction` | Load `.lo` units with sealed private cells into bounded boundary contact | `🟢 Running` |
| `promise` · `hesitate` | Atomic pre-commit rollback (`0` clobbers) & pre-output hardware brakes | `🟢 Running` |
| `trial` · `develop` | Rehearse probes and organs inside isolated snapshots under hard ceilings | `🟢 Running` |
| `bud` · `transplant` | Transitional `BudPocket` coupled handoffs & `.lo` calibration companions | `🟢 Running` (`A1`) |
| `pin` · `follow` · `freeze` | Lock revisions, track intent updates, or decompile grown organs to `.lo` | `🟢 Running` |
| `lesion` · `snapshot` · `replay` | Ablate organs, save consistent-cut **Living Images**, and replay bit-for-bit | `🟢 Running` |
| `prune` · `grow/quote` | Metabolic tissue pruning (`#8`) & `< 1,000`-LOC self-hosting closure (`F1`) | `🌱 / 🟡 Open` |

---

## 4. Eight Long-Horizon Exits & Entry Points by Discipline

| # | Long-Horizon Exit ([`VISION.md`](VISION.md) · [`ROADMAP.md`](ROADMAP.md)) | First Falsifiable Signal | Status |
| :- | :--- | :--- | :--- |
| **1** | **Quantitative & Developmental Biology Model** | Necessity ablations on co-presence calibration & `BudPocket` handoffs | `🟢 / 🟡` (`A1–A2`) |
| **2** | **Fluid Intelligence Without Backpropagation** | Streaming drift compute, recovery & retention curves (`0` routine tokens) | `🟡 / 🌱` (`B1–B3`) |
| **3** | **Physics of Learning & Acquirability** | Probe/dissipation bounds & HOT-controlled phase-clamping Pareto fronts | `🌱 Seed` (`A3, B2`) |
| **4** | **Bounded Adaptation & Physical/Lab Machines** | `0` violations across `0% → 100%` Theseus turnover & drifted instruments | `🟢 / 🟡` (`A2`) |
| **5** | **Open-Ended Evolution & Symbiotic Layering** | Non-plateauing evolutionary activity & `Junction` unit transitions | `🌱 Seed` (`C1–C2`) |
| **6** | **Mechanized Experimental Science** | Autonomous multi-rhythm circuit discovery (`0%` noise shortcuts) | `🟡 Active` (`B1`) |
| **7** | **Self-Maintaining, Non-Decaying Software** | Upstream polarity/protocol drift healed via `.lo` calibration companions | `🟢 / 🟡` (`A1`) |
| **8** | **Locally Owned Intelligence & Living Images** | Browser WASM playground & portable **Living Images** across hosts | `🟡 Active` (`F2`) |

- **Biologists**: Test where epithelial renewal pockets, cortical inheritance, or partner co-evolution diverge from `A1/C1` ([Discussions](https://github.com/fswd-fswd/LifeOperator/discussions) / [Idea Issue](.github/ISSUE_TEMPLATE/04_interdisciplinary_idea.md)).
- **Physicists**: Attack commitment-capacity bounds, directional anisotropy, and HOT-vs-criticality controls (`Roadmap A3`).
- **Neuroscientists & ML Researchers**: Tackle **[Open Challenge #1](docs/challenges/01_clock_and_probe_discovery.md)**, three-factor liquid units (`B3`), or Python teacher bridges ([`python/`](python/)).
- **ALife, PL & OS Researchers**: Co-design task-as-food ecologies (`Line C`), `< 1,000`-LOC `.lo` self-hosting (`F1`), or WebAssembly compilation (`F2`).

---

## 5. Selected Lineage, Honest Boundaries & Open Collaboration

Full historical and contemporary (2019–2026) annotations live in **[`docs/related_work.md`](docs/related_work.md)**:
- **Developmental Biology**: *Beisson & Sonneborn (1965)*; *Knudsen & Brainard (1991)*; *Gerhart & Kirschner (2007)*; *Galenza et al. (2023)*; *Levin (2022–2024)*.
- **Active Identification & Continual AI**: *Moore (1956)*; *Angluin ($L^*$)*; *Drescher (1991)*; *Kawai & Ölveczky (2015)*; *Sutton (`OaK`, 2022–2025)*.
- **Physics of Constraints & Learning**: *Ashby (1952)*; *Carlson & Doyle (HOT, 1999)*; *Still et al. (2012)*; *Stern et al. (PRL 2025)*.
- **ALife & Evolutionary Transitions**: *Hinton & Nowlan (1987)*; *Fontana & Buss (1994)*; *Ludwig et al. (2000)*; *Hammerschmidt et al. (2014)*; *BFF (2024)*.
- **Live OS & Transactional Systems**: *Smalltalk-80*; *Chandy & Lamport (1985)*; *EROS*; *TxOS*; *Theseus OS (2020)*; *Syndicate*; *HVM2*.

**Explicit Non-Claims ([`docs/non_claims.md`](docs/non_claims.md))**: Mounted `.lo` units never mutate in the dark (`0` probes/mutations when untroubled); irreversible hardware relies on pre-output `Hesitate` gating; 1st-order Jacobian checks are local heuristics ($Y = u + v^2$, $y = a b u$ caveats documented); Day-2 echo retention is designer-seeded pending `Roadmap B2`; and `A3` criticality, `B3` liquid plasticity, `Line C` evolution, and `F2` WASM remain open targets.

**Open Research Culture ([`CONTRIBUTING.md`](CONTRIBUTING.md))**: Dual-licensed under **`MIT OR Apache-2.0`** (`Signed-off-by` DCO 1.1). Standalone `.lo` organisms, counterexamples, and critiques via [Discussions](https://github.com/fswd-fswd/LifeOperator/discussions), [Issues](https://github.com/fswd-fswd/LifeOperator/issues), or **`wenggehua@westlake.edu.cn`** are credited directly alongside code.

```bash
cargo test --workspace && cargo run -p lo-evolve --example three_author_inheritance
cargo build --release -p lo-ffi && pip install ./python && python3 python/examples/custom_python_tutor.py
```
