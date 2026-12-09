# Scientific Boundaries & Explicit Non-Claims (`v0.3.1-alpha`)

Top-tier systems research and trustworthy open-source engineering require stating **what a system does not claim** — and **where simpler baselines match, win, or expose hard boundaries** — just as clearly as what it proves.

## 1. Honest Tradeoffs & Unified Two-Column Actuation Accounting

1. **Hand-Written Omniscient Adapter (`0` exploratory actuations, `5.0` steady-state ops/commit)**:
   - *Where it wins*: When an engineer has full access to both modules' private internals and encodings never drift, a hardcoded adapter pays zero active-probing overhead (`5.0` vs. `19.0` ops/commit).
   - *Where it fails*: Breaks immediately (`0.0%`) when a partner swaps `0/1` polarity (`02_unit_b_inverted.lo`).
2. **Open-Loop Public-Receipt Self-Calibrating Adapter (`~5` ops) vs. Kernel Transactional `Promise` Gate**:
   - *Where open-loop matches LifeOperator*: When a target module is **unshared** (overwriting its state cell violates no co-resident `Promise`), an open-loop sequence needs no sense organ. Unified `DevelopmentalConstructor` automatically drops down to **Level 0 (`OpenLoopCalibratedSequence`, `0` cells, `<= 5` physical actuations)**.
   - *Where blind open-loop fails on shared organs*: Without a pinned `Promise`, blind open-loop clobbers `Owner B`'s reserved batches (`> 0` corruptions). With `lo-kernel`'s **Transactional `Promise` Commit Gate** active, `Owner B`'s state is rolled back before commit (`0` clobbers), **but blind open-loop faults repeatedly on every busy window (`live_promise_faults > 0`)**, whereas LifeOperator `L2` active sensing achieves **`0` clobbers AND `0` steady-state faults (`100%` free-window yield)**.
3. **Unified Physical Actuation Accounting Across Four Day-2 Epistemic Regimes**:
   - **Zero Uncounted Probes**: `SynthesisBudget` charges **both** direct exploratory trials (`cap.issue_probe`) **and** physical actuations fired indirectly inside inherited `ObservePort`s (`eval_observer_counted`), reporting `exploratory_trials + inherited_sensor_actuations = total_physical_actuations`.
   - **Regime A (`0`-Order Direct Reuse)**: `0` new exploratory trials when yesterday's 1-bit safe-window organ already suffices.
   - **Regime B (`L1b` Spatial `TapExaptation`)**: Tapping Day 1's intermediate `raw_echo_tap` succeeds in **`12–16` total physical actuations (`<= 16`)** at `100%` precision, whereas Cold-Start `L2` (`24–30` physical actuations) fails under the **exact same `16`-actuation ruler** and a 1-bit boolean cache suffers a **`50.0%` false cold-miss rate**.
   - **Regime C (`L1c` Temporal `EdgeToggle`)**: When instantaneous `raw_echo_tap` carries `0` bits ($I(\text{tap}_t; Y_t) = 0$) about `b_thermal_grade`, 0-memory spatial tap fails (`CalibrationFailed`), whereas `DevelopmentalConstructor` climbs to `L1c` — attaching a 1-bit falling-edge toggle behind yesterday's `safe_window_sense` ($I(\text{sense}_{0..t}; Y_t) = 1$) to achieve **`100%` cool-slot precision (`0` hot rejections)**.
   - **Regime D (True Causal Unobservability — Honest `0%` Shortcut)**: When `entropy_commit` is driven by a period-2 private sequence coprime to the 3-slot bus ($I(\text{public}_{0..t}; Y_t) = 0$), both `L1b` spatial tap and `L1c` 1-bit edge toggle fail held-out cycle verification and **honestly return `Err(LoError::CalibrationFailed)` (`0%` fake gain)**.

## 2. Transactional `Promise` Rollback vs. Irreversible External Hardware (*TxOS* / *Speculator* Boundary)
- **Internal `Space` State vs. External Physical World**: Following *TxOS* (Porter et al., SOSP 2009) and *Speculator* (Nightingale et al., SOSP 2005), `lo-kernel`'s transactional `Promise` gate can atomically roll back internal `FiberState` traces and queued messages (`0` state corruption on co-resident `Unit`s, even under adversarial in-vocabulary `"ECHO_BUSY" <-> "ECHO_COLD"` drift!).
- **Irreversible Hardware Output Cannot Be Un-Sent**: Once an external `BoundaryDevice` marked `SideEffectClass::Irreversible` emits a physical signal outside `Space`, no software kernel can roll back external physics. Instead, `Space::act_on_device` enforces **pre-output commit gating** (trapping into `ActionDecision::Hesitate` if any guard side-exits, conflict energy exceeds threshold, explicit context consent is missing, or any pinned `Promise` is violated).

## 3. Observer-Clocked `EdgeToggle` Nyquist & Grammar Boundaries
- **Observer-Clocked Sampling Condition**: `ReactiveObserveIr::EdgeToggle` updates its 1-bit flip-flop when `eval_observe_port` samples `upstream_obs`. Like any synchronous flip-flop, it tracks transitions faithfully when evaluated at least once per upstream phase pulse (slot-synchronous polling), but will miss an unsampled `1 -> 0 -> 1` excursion if the external partner completes an entire busy wrap while no caller evaluates the port. Event-interrupt-clocked background observers are scoped to `Roadmap M3`.
- **Bounded Hypothesis Grammar**: `v0.3.1-alpha` autonomously synthesizes `L0` open-loop sequences, `L1a` passive/direct guards, `L1b` spatial tap classifiers, `L1c` 1-bit edge-triggered toggles, and `L2` 1-step active-probe organs (plus userland-authored `.lo` constructors via `alloc_cell / publish_observe / publish_act`). Arbitrary $k$-bit hidden Mealy machines ($k \ge 2$) and multi-hop relays when $d > W$ remain open research problems (`M3`).

## 4. Not Artificial Consciousness, Not Uncontrolled Self-Modification & Not Ring-0 Drivers
- Mounted `.lo` `Unit`s remain deterministic by default (`0` background mutation when `frustration_count == 0`), governed by `replay`, `pin`, `follow`, and `lifeop freeze`. Biological terms (`Sense Organ`, `Exaptation`, `Surgical Lesion`, `Speciation`) refer strictly to deterministic, inspectable runtime data structures.
