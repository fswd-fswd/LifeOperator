# Scientific Boundaries & Explicit Non-Claims (`v0.1.0-alpha`)

Top-tier research and trustworthy open-source engineering require stating **what a system does not claim** just as clearly as what it proves.

## 1. Not a Bare-Metal Ring-0 Hardware Driver Replacement
- **What `v0.1.0-alpha` IS**: A user-space **living runtime & operating kernel** (analogous in layer to BEAM/Erlang, JVM/Graal, Smalltalk, or WASM runtimes) running cleanly atop Linux, Windows, macOS, and NVIDIA CUDA drivers.
- **What `v0.1.0-alpha` is NOT**: We do not re-implement PCIe bus enumeration, NVMe filesystems, TCP/IP NIC drivers, or Ring-0 x86 page tables. Hardware drivers already work well; LifeOperator replaces the **dead `call/return` execution model and frozen interface assumptions** above the hardware abstraction boundary (with a long-term `no_std` unikernel target documented in [`rfcs/0005`](../rfcs/0005-hardware-cuda-and-bare-metal-boundary.md)).

## 2. Not Artificial Consciousness or Wetware Simulation
- Words such as **`Organism`**, **`Apoptosis`**, **`Speciation` (`Copy-on-Conflict`)**, and **`Crystallization`** in this repository refer strictly to **mathematically defined, deterministic runtime operations**:
  - *Organism*: A self-contained `Space` + `Operator` + `Promise` + `BoundaryDevice` configuration evaluated under falsification tests.
  - *Apoptosis*: Pruning candidate coordinates whose commitment-projected observable gain satisfies $\|J_Y \mathbf{P}_{\text{null}}\| \le \tau_{\text{gain}}$.
  - *Speciation*: Cloning an isolated child `Space` (`fork_on_conflict`) when a new caller's `Promise` has nonzero residual orthogonal to the parent's invariant manifold.
- We make **zero claims** about machine sentience, qualia, or biological wetware fidelity.

## 3. Known Scaling Limits in `v0.1.0-alpha` (Open Research Problems)
1. **Dense SVD Complexity on Ultra-High-Dimensional Promise Graphs**:
   - `lo-ir` uses a self-contained dense Gram-Jacobi SVD ($\mathcal{O}(n^3)$ in active coordinate dimension $n$) with optional A100 CUDA batch projection (`lo-cuda`). This is microsecond-fast for structured control & runtime interfaces ($n \le 256$), but scaling to $n > 10^5$ sparse state cells will require randomized/Lanczos subspace iteration (`Roadmap M2`, [`rfcs/0002`](../rfcs/0002-promise-nullspace-and-speciation.md)).
2. **Counterfactual Guard Arity vs. Combinatorial Branching**:
   - `select_minimal_guard_pointers` probes single-channel counterfactual interventions in $\mathcal{O}(|\mathcal{C}| \cdot |\mathcal{E}|)$ shadow queries. Pure higher-order XOR-like interactions across $k \ge 4$ simultaneous symbolic pointers without single-pointer marginals require pairwise/group-testing extensions (`Roadmap M2`, [`rfcs/0003`](../rfcs/0003-tutor-shadow-crystallize-detach.md)).
3. **Local Nonlinear Manifold Curvature**:
   - Commitment-nullspace projection + Gauss–Newton retraction preserves smooth nonlinear `Promise` invariants locally around the operating point, whereas large topological jumps across disconnected manifold components trigger `ConflictWithPromise` / `Hesitate` by design rather than global homotopy solving.
