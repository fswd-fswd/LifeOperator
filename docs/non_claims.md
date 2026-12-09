# Scientific Boundaries & Explicit Non-Claims (`v0.3.0-alpha`)

Top-tier systems research and trustworthy open-source engineering require stating **what a system does not claim** — and **where simpler baselines match or win** — just as clearly as what it proves.

## 1. Honest Tradeoffs Against Three Simpler Baselines

1. **Hand-Written Omniscient Adapter (`0` probes, `5.0` steady-state ops/commit)**:
   - *Where it wins*: When an engineer has full access to both modules' private internals and encodings never drift, a hardcoded adapter pays zero active-probing overhead (`5.0` vs. `19.0` ops/commit).
   - *Where it fails*: Breaks immediately (`0.0%`) when a partner swaps `0/1` polarity (`02_unit_b_inverted.lo`).
2. **Open-Loop Public-Receipt Self-Calibrating Adapter (`~5` ops)**:
   - *Where it matches LifeOperator*: When a target module is **unshared** (overwriting its state cell violates no co-resident `Promise`), an open-loop online-calibrating sequence needs no sense organ. LifeOperator's **`ParsimonyConstructor` explicitly recognizes this and drops down to Level 0 (`OpenLoopCalibratedSequence`, `0` cells, `<= 5` probes)** rather than growing superfluous sensors.
   - *Where blind open-loop fails*: On a **co-resident shared organ** (`02_shared_organ.lo`, where `Owner B` holds active reservations protected by `Promise: b_clobber_count == 0`), blind open-loop calibration overwrites `Owner B`'s in-flight work (`PromiseViolation`), whereas LifeOperator escalates to **Level 2** non-destructive active sensing (`0` clobbers).
3. **Day-2 Exaptation vs. 1-Bit Boolean / Flat Day-1 Log Cache & Orthogonal Properties**:
   - *Where `TapExaptation` wins (Regime B)*: When Day 1 merged sub-states (`COLD` + `PRIMED` $\to$ `1`) into a 1-bit boolean API, a 1-bit/flat-log cache incurs a **`50.0%` false cold-miss rate** on Day 2 while cold-start search exhausts a tight probe budget (`<= 10` probes). Tapping Day 1's physical intermediate `raw_echo_tap` succeeds in `<= 10` probes at `100%` precision.
   - *Where `TapExaptation` provides **`0%` gain** (Regime C — Honest Negative Boundary)*: When Day 2 asks about an orthogonal private property (`b_thermal_grade`) that Day 1's probe echo never carried, `TapExaptationConstructor` detects conflicting outcomes on identical `raw_echo_tap` tokens during held-out verification and **honestly returns `Err(LoError::CalibrationFailed)` (`0%` shortcut gain)**.

## 2. Not an Uncontrolled Self-Modifying Workstation & Not Ring-0 Drivers
- **Strict Anti-Self-Corruption Governance**: By default, mounted `.lo` `Unit`s are deterministic and immutable (`0` background mutation when `frustration_count == 0`). Callers choose explicitly between **`replay`** (`ReplayTape`), **`pin`** (zero code mutation + loud `AssumptionInvalidated` alert on partner drift), **`follow`** (`ShadowSpace` re-calibration), and **`lifeop freeze`** (exporting static `.lo` source into Git).
- **User-Space Target Machine Layer**: Runs cleanly atop Linux, Windows, macOS, and NVIDIA CUDA drivers (`sm_80`); we do not re-implement Ring-0 PCIe/NVMe/TCP hardware drivers (`no_std` unikernel target is scoped to `Roadmap M4`).

## 3. Not Artificial Consciousness or Wetware Simulation
- Terms such as **`Active Sense Organ`**, **`Facilitated Variation / Tap Exaptation`**, **`Surgical Lesion`**, **`Apoptosis`**, and **`Speciation`** denote **deterministic, auditable runtime data structures and checks** — zero claims are made regarding machine sentience or biological wetware fidelity.

## 4. Known Scaling Limits (`v0.3.0-alpha` Open Research Problems)
1. **Combinatorial Multi-Step Protocol Handshakes**: `ParsimonyConstructor` searches bounded `SynthesisBudget` horizons; deep cryptographic/stateful protocol handshakes require hierarchical curiosity search (`M3`).
2. **Multi-Hop Relay Synthesis When $d > W$**: Direct single-junction growth fails by physical design (`LoError::TraceExpired`) when transport delay $d$ exceeds retention window $W$; spatial multi-junction relay allocation is open (`M3`).
3. **Dense SVD ($\mathcal{O}(n^3)$)**: Microsecond-fast for $n \le 256$; iterative Krylov/CUDA solvers for $n > 10^4$ are scoped to `M3`.
