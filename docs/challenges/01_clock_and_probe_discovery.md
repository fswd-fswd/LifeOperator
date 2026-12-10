# Open Challenge #1 — Multi-Rhythm Clock Selection & Second-Order Probe Discovery

> **Why this challenge exists**: Communities form around concrete, falsifiable problems rather than architectural manifestos. You do **not** need to read all nine Rust crates to attack this problem: anyone working in automata learning, neuroscience, information theory, program synthesis, or artificial life can test an idea directly against the non-omniscient constructor boundary (`&JunctionView` + `&mut ConstructCap` + `&mut SynthesisBudget`) or in `.lo` userland.

---

## 1. The Concrete Puzzle Inside `02_shared_organ.lo`

In [`packages/facilitated_two_day/02_shared_organ.lo`](../../packages/facilitated_two_day/02_shared_organ.lo), a shared resource (`SharedOrgan`, owned by `owner_b`) cycles across three internal slots (*Busy → Cold → Ready*) while its passive status cell always reads `"ONLINE"`.

- **Day 1 (`safe_window_sense`)**: After an unguarded call fails on a *Cold* slot, the runtime discovers inside an isolated rehearsal copy that emitting `micro_ping` yields a three-way echo (`"ECHO_BUSY" | "ECHO_COLD" | "ECHO_PRIMED"`). Day 1 needs only a binary *"free or busy?"* answer (`1` on *Cold* and *Ready*, `0` on *Busy*), while keeping the raw echo in `J_SHARED__raw_echo_tap`.
- **Two 1-bit temporal tasks on Day 2+**:
  1. **Task A (`b_thermal_grade`, period 6 — SOLVED today)**: Alternates cool (`0`) and hot (`1`) once per full 3-slot resource cycle. Instantaneous `raw_echo_tap` carries `0` bits ($I(\text{tap}_t; Y_t) = 0$), so spatial tap reuse fails; our built-in `DevelopmentalConstructor` climbs to `L1c`, attaching a 1-bit edge toggle behind `safe_window_sense`'s `1 → 0` falling edge to reach **`100%` precision (`0` hot rejections)**.
  2. **Task B (`b_entropy_bit`, period 2 — REFUSED today, the Challenge Target)**: Flips on **every public time-slot pulse (`b_slot_in`)**, coprime to the 3-slot resource cycle. Because flips occur mid-window while `safe_window_sense` stays flat (`1 → 1`), any circuit clocked solely on Day 1's sensor edges fails. Yet `b_slot_in` is already publicly visible at `J_SHARED`: [`flagship.rs`](../../crates/lo-cli/src/flagship.rs) verifies that wiring a 1-bit toggle to `b_slot_in` achieves **`100%` yield**. Our built-in constructor currently refuses (`Err(LoError::CalibrationFailed)`) rather than guessing across arbitrary boundary wires.

---

## 2. Hard Rules & Non-Omniscient Constraints

A valid solution must implement [`LocalConstructorUnit`](../../crates/lo-constructors/src/lib.rs) (or a userland `.lo` `constructor` block) obeying four strict constraints:

1. **Zero private peeking**: The constructor receives only `(&JunctionView, &mut ConstructCap, &mut SynthesisBudget)` — zero access to `&Space` or `SharedOrgan`'s `private_cells`. Compile-time opaque `ShadowTrialToken` blocks snapshot inspection.
2. **Hard pre-execution actuation ceiling**: Every exploratory pulse and every evaluation of an inherited active sensor counts toward `ConstructCap::physical_actuations_used()`. Exceeding the host's trial budget aborts pre-execution (`QuotaExceeded`).
3. **`0` live owner corruptions**: Any committed `.lo` circuit must preserve `owner_b_no_clobber` (`0` overwrites on reserved *Busy* slots) across live operation.
4. **`0%` false shortcuts on uncorrelated noise**: When tested against an irreducible random-bit control (`Regime Noise`, where the target flips IID at $p = 0.5$ uncorrelated with every boundary wire and probe echo), the constructor **must refuse (`CalibrationFailed` or `IrreducibleNoiseApoptosis`)** rather than overfitting a spurious multi-wire history circuit.

---

## 3. Two Tiers of the Challenge

### Tier 1 · Multi-Wire Rhythm & Alphabet Selection (Immediate Target)
Given $M$ visible public cells at `JunctionView` (e.g., `b_slot_in`, inherited sense ports, tap cells, and distraction wires carrying uncorrelated clocks or noise), discover automatically **which boundary signal(s) should clock and feed a minimal finite-state observer** without combinatorial probe blowup as $M$ grows from `3` to `32`.
- *Promising theoretical angle*: Estimate conditional mutual information / transfer entropy $I(Y_t;\, W_{t-k..t} \mid \text{existing sensors})$ over short rehearsal traces to select a minimal input alphabet before running active automata learning ($L^*$ / TTT / Rivest–Schapire homing sequences) — turning `L1a`, `L1b`, and `L1c` into special cases of one general learner rather than hand-written templates.

### Tier 2 · True Second-Order Action-as-Probe Discovery (The Central Conjecture)
Design and solve a clean multi-day benchmark (extending `packages/facilitated_two_day/`) where:
1. Day 1 grows an active observation and exports a new guarded multi-step **action** $A_1$;
2. Day 3 presents a hidden distinction that **cannot** be separated by any passive wire or by Day 1's raw `micro_ping` echo history alone — **yet becomes observable when the constructor autonomously selects $A_1$ itself (or a bounded composition of $A_1$) as a rehearsal probe**.

Demonstrating Tier 2 without human-listed probe hints turns *"today's grown action becomes tomorrow's sense organ"* from an architectural conjecture into a reproducible theorem-in-code.

---

## 4. How to Run the Baseline & Submit

```bash
# 1. Run the current 64-seed benchmark suite (verifies Regimes A, B, C and Regime D honest refusal)
cargo run --release -p lo-cli -- bench --seed 20261209 --trace-dir viz/traces

# 2. Run the standalone two-day package directly
cargo run --release -p lo-cli -- run packages/facilitated_two_day
```

**Evaluation metrics for comparisons**:
1. **Total physical actuations (`probes_used`)** across seeds `0–63` as distraction wire count $M \in \{3, 8, 16, 32\}$ scales;
2. **Steady-state commit yield (`%`)** and **`Promise` violation count** (must be `0`);
3. **False-discovery rate (`%`)** on IID random-target controls (target: `0.0%`);
4. **Decompiled `.lo` size** (allocated memory cells and IR nodes exported by `lifeop freeze`).

You can share a solution or critique **without** touching core kernel crates: publish a standalone crate implementing `LocalConstructorUnit`, a `.lo` userland constructor script, or an analytical note via [GitHub Discussions](https://github.com/fswd-fswd/LifeOperator/discussions), an [Interdisciplinary Idea / Challenge Issue](../../.github/ISSUE_TEMPLATE/04_interdisciplinary_idea.md), or email (**`wenggehua@westlake.edu.cn`**).
