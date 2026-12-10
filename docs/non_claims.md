# Scientific Boundaries & Explicit Non-Claims (`v0.3.2-alpha.1`)

Rigorous cross-disciplinary science and trustworthy systems engineering require stating **what a prototype does not claim** — and **where simpler baselines match, win, or expose mathematical boundaries** — just as clearly as what runs today.

---

## 1. Where Simpler Baselines Match or Win, and Kernel Actuation Accounting

1. **Hand-Written Omniscient Adapter (`0` exploratory actuations, `5.0` steady-state ops/commit)**:
   - *Where it wins*: When an engineer has full access to both modules' private internals and encodings never drift, a hardcoded adapter pays zero active-probing overhead (`5.0` vs. `19.0` ops/commit).
   - *Where it fails*: Breaks immediately (`0.0%`) when a partner swaps `0/1` polarity (`02_unit_b_inverted.lo`).
2. **Open-Loop Public-Receipt Self-Calibrating Adapter (`~5` ops) vs. Transactional `Promise` Gate**:
   - *Where open-loop matches LifeOperator*: When a target module is **unshared** (overwriting its state violates no co-resident `Promise`), no sense organ is needed. `DevelopmentalConstructor` automatically drops to **Level 0 (`OpenLoopCalibratedSequence`, `0` cells, `4–6` physical actuations)**.
   - *Where blind open-loop fails on shared organs*: Without a pinned `Promise`, blind open-loop clobbers `Owner B`'s reserved work (`> 0` corruptions). With `lo-kernel`'s **Transactional `Promise` Commit Gate**, `Owner B` rolls back cleanly before commit (`0` clobbers), **but blind open-loop faults repeatedly on every busy window (`live_promise_faults > 0`)**, whereas `L2` active sensing achieves **`0` clobbers AND `0` steady-state faults (`100%` free-window yield)**.
3. **Host-Locked Pre-Execution Ceiling Across Four Day-2 Regimes (`0` Budget $\implies$ `0` Physical Actuations)**:
   - `ConstructCap` enforces a monotone `hard_actuation_ceiling` checked *before* executing any base `ActPort`:
     - **Regime A (`0`-Order Reuse)**: `0` new trials when Day 1's 1-bit sensor already suffices.
     - **Regime B (`L1b` Spatial `TapExaptation`)**: Tapping Day 1's `raw_echo_tap` succeeds in **`12–16` actuations (`<= 16`)** across seeds `0–63` vs. **`22–30`** from cold start (`QuotaExceeded` under cap `16`) and a `50.0%` cold-miss rate for a 1-bit boolean cache.
     - **Regime C (`L1c` Temporal `EdgeToggle`)**: Attaches a 1-bit falling-edge toggle behind Day 1's sensor when instantaneous `raw_echo_tap` carries `0` bits ($I(\text{tap}_t; Y_t) = 0$), reaching `100%` cool-slot precision.
     - **Regime D (Honest Grammar-Boundary Refusal — [Open Challenge #1](challenges/01_clock_and_probe_discovery.md))**: In [`02_shared_organ.lo`](../packages/facilitated_two_day/02_shared_organ.lo), `b_entropy_bit` flips on every `b_slot_in` pulse while `safe_window_sense` stays flat (`1 -> 1`). Our built-in constructor **honestly returns `Err(LoError::CalibrationFailed)` (`0%` false shortcut)** even though `b_slot_in` is publicly visible (`100%` solvable once clocked on `b_slot_in`).

---

## 2. Four Critical Methodological & Theoretical Caveats (Anti-Overclaiming Ledger)

1. **Day-2 Echo Reuse Is an Existence Mechanism, Not Yet a Learned Retention Policy**:
   - In `v0.3.2`, preserving `raw_echo_tap` on Day 1 and including `TapExaptation` among three hand-authored constructor templates were **human design choices**. Therefore, the `12–16` vs. `22–30` saving verifies the *mechanism* of structural tap reuse, **not** autonomous *facilitated variation* in the wild. Turning that analogy into a general scientific result requires solving [`Roadmap B2`](../ROADMAP.md): deciding *which* intermediates to keep under finite memory cost across randomly generated world distributions, benchmarked against full-log caching and random retention.
2. **First-Order Jacobian Nullspace (`RankDeficientNeedsTopology`) Is a Local Heuristic, Not a Universal Growth Theorem**:
   - [`nullspace.rs`](../crates/lo-evolve/src/nullspace.rs) checks $\ker(J_P) \cap \text{supp}(J_Y)$ using local first-order derivatives. Two dual counterexamples bracket its exact limits:
     - *False positive (geometry looks blocked at first order, yet existing topology suffices)*: Under commitment $P(u,v) = u$ and target $Y(u,v) = u + v^2$ at $(0,0)$, $J_Y P_{\text{null}} = 0$, yet any finite step $\Delta v \neq 0$ preserves $P$ exactly while shifting $Y$.
     - *False negative (a smooth invariant curve exists, yet single-unit asynchronous steps cannot leave the start)*: Two asynchronous serial multipliers $y = a \cdot b \cdot u$ under promise $y = u$ ($ab = 1$) admit a smooth manifold $(e^t, e^{-t})$ from $(1,1)$ to $(2, \tfrac{1}{2})$, yet changing either $a$ or $b$ alone breaks $ab = 1$ immediately (`0%` single-unit pass rate) unless staged inside a transitional [`BudPocket`](../crates/lo-kernel/src/bud.rs) co-presence handoff (`100%` atomic promotion, `0` live faults) or a caller-granted tolerance window.
3. **Expressibility in `.lo` $\neq$ Finite-Budget Discoverability, and Heavy Tails $\neq$ Criticality**:
   - Moving organ enums into `.lo` userland (`Roadmap F1`) establishes *language expressibility*, **not** that an unguided search or evolutionary soup will discover useful organs within affordable budgets (as artificial-chemistry history repeatedly warns).
   - Likewise, observing heavy-tailed reorganization sizes does **not** by itself establish self-organized criticality (SOC): optimized engineered/biological systems naturally produce power laws via **Highly Optimized Tolerance (HOT)** (*Carlson & Doyle 1999*), preferential reuse (*rich-get-richer*), slow hidden environmental drift (*Schwab et al. 2014*), or thresholded noise. Any criticality claim in `Roadmap A3` must survive stationary-replay controls and causal phase-clamping experiments.
4. **Portability Requires Context & Re-Calibration, Not Bare Static Source Alone**:
   - Exporting a grown `Unit` via `lifeop freeze` guarantees deterministic re-execution when partner conventions match, **not** universal plug-and-play portability into hosts whose hidden operating point or polarity has flipped. In `v0.3.2`, [`packages/copresence_three_act`](../packages/copresence_three_act) verifies executable calibration companions for bipolar polarity flips ($z = \sigma x$, empirically crossing bare frozen answers at $p^* = c/L$); generalizing self-recalibrating companions to high-dimensional / nonlinear host drift without pre-declared wire roles remains open (`Branch #12`).

---

## 3. Physical Hardware Boundaries & What Is Not Yet in `v0.3.2`

- **Internal Rollback vs. Irreversible External Physics**: Following *TxOS* and *Speculator*, `lo-kernel` atomically rolls back internal `FiberState` traces and queued messages (`0` co-resident clobbers), whereas external `SideEffectClass::Irreversible` devices cannot "un-send" physical actions and therefore rely on strict **pre-output `Hesitate` commit gating**.
- **Operator-Scheduled Growth (`0` Mutations in the Dark)**: Mounted `.lo` units run deterministically (`0` probes and `0` code mutations when `frustration_count == 0`). Re-calibration runs only on explicit `develop(...)` passes, and `EdgeToggle` obeys standard observer-sampling Nyquist bounds.
- **Open Research Lines Not Yet Implemented in `v0.3.2`**: Population reproduction/mutation/selection task ecologies (`Roadmap Line C`), event-driven continuous-time liquid plasticity (`Line B3`), `0% → 100%` multi-organ Ship-of-Theseus turnover (`Line A2`), HOT-controlled criticality & directional anisotropy (`Line A3`), multi-wire rhythm & second-order probe discovery (`Line B1`), learned memory-bounded retention (`Line B2`), `< 1,000`-LOC kernel enum migration of legacy Day-1/2 motifs (`F1`), and WASM browser compilation (`F2`) are open research targets in [`ROADMAP.md`](../ROADMAP.md) — **not** overstated as completed in today's `v0.3.2-alpha.1` crate suite.
