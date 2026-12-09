# Scientific Boundaries & Explicit Non-Claims (`v0.2.0-alpha`)

Top-tier research and trustworthy open-source engineering require stating **what a system does not claim** — and **where simpler baselines win** — just as clearly as what it proves.

## 1. Honest Tradeoff Against Hand-Written Omniscient Adapters
- **Where Hand-Written Adapters Win**: When a human engineer has full access to both modules' private source code and internal encodings never change, a hand-written omniscient adapter requires **`0` exploratory formation probes** and executes in **`5.0` steady-state ops/commit** (versus **`14` local formation probes** and **`19.0` steady-state ops/commit** for `J_AB`'s active-probing closed-loop `Unit`, which pays pre/post `micro_ping` verification overhead).
- **Where Self-Constructing Junctions Win**: The hand-written omniscient adapter couples to `UnitB`'s private `1 == armed` representation and drops immediately to **`0.0%`** when `02_unit_b_inverted.lo` (`0 == armed`) is mounted without human code edits, whereas `J_AB`'s non-omniscient constructor reads **`0` private cells** and auto-calibrates to **`100.0%`** via the public external witness.

## 2. Not a Bare-Metal Ring-0 Hardware Driver Replacement
- **What `v0.2.0-alpha` IS**: A user-space **self-constructing runtime & operating kernel** (analogous in layer to BEAM/Erlang, JVM/Graal, WASM Component runtimes, or `Syndicate` dataspaces) running cleanly atop Linux, Windows, macOS, and NVIDIA CUDA drivers.
- **What `v0.2.0-alpha` is NOT**: We do not re-implement PCIe bus enumeration, NVMe filesystems, TCP/IP NIC drivers, or Ring-0 x86 page tables (`no_std` unikernel target is scoped to `Roadmap M4`, [`rfcs/0005`](../rfcs/0005-hardware-cuda-and-bare-metal-boundary.md)).

## 3. Not Artificial Consciousness or Wetware Simulation
- Words such as **`Active Sense Organ`**, **`Surgical Lesion`**, **`Apoptosis`**, **`Speciation` (`Copy-on-Conflict`)**, and **`Crystallization`** refer strictly to **deterministic, auditable runtime operations**:
  - *Active Sense Organ*: A `ReactiveObserveIr::ActiveProbeEcho` port issuing a capability-permitted probe action and reading an arriving echo within retention window $W$.
  - *Surgical Lesion*: Calling `Space::set_unit_active(grown_unit_id, false)` while holding all other `Unit`s, inputs, and budgets fixed to test causal necessity.
  - *Apoptosis / Speciation*: Pruning zero-gain singular directions ($\|J_Y \mathbf{P}_{\text{null}}\| \le \tau_{\text{gain}}$) and cloning an isolated child `Space` (`fork_on_conflict`) on incompatible `Promise`s.
- We make **zero claims** about machine sentience, qualia, or biological wetware fidelity.

## 4. Known Scaling Limits in `v0.2.0-alpha` (Open Research Problems)
1. **Bounded Exploratory Probe Combinatorics at Large Junctions**:
   - `ActiveObserverConstructor` and `ActionChainConstructor` search `is_probe_safe` actions and discrete argument hints within a finite `SynthesisBudget`. Contact surfaces with dozens of multi-step latent state machines or continuous high-dimensional protocol handshakes will require hierarchical curiosity / active-inference search (`Roadmap M2–M3`).
2. **Physical Trace Window $d > W$ Requires Explicit Relay Organs**:
   - When transport delay exceeds local trace retention ($d > W$), direct junction growth fails by design (`LoError::TraceExpired`). Multi-hop relay synthesis across intermediate spatial junctions is an open `M2–M3` research direction.
3. **Dense SVD Complexity & Higher-Order Guard Arity**:
   - `lo-ir` uses dense Gram-Jacobi SVD ($\mathcal{O}(n^3)$, microsecond-fast for $n \le 256$; iterative Krylov solvers planned for $n > 10^4$ in `M3`), and `select_minimal_guard_pointers` probes single-channel counterfactuals (pairwise/group-testing extensions planned in `M2`).
