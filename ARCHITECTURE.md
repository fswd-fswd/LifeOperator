# ARCHITECTURE — Formal Kernel Specification (`v0.1.0-alpha`)

This document specifies the mathematical and systems contracts implemented across the seven crates of the **LifeOperator** workspace.

```mermaid
flowchart TD
    subgraph Host["Host Hardware & OS Drivers (Linux / Windows / NVIDIA CUDA)"]
        CPU["64-Bit CPU & Exact Devices"]
        GPU["Optional CUDA A100 Kernels (lo-cuda)"]
    end

    subgraph Core["lo-core: Substrate Primitives"]
        Val["Mergeable Value Lattice & RFC-6901 Pointers"]
        Prov["ProvenanceCone & Multi-Timescale TemporalTrace"]
        Chart["Capability Charter & Sealed Cell Protection"]
    end

    subgraph IR["lo-ir: Unified Transparent IR"]
        Graph["OpGraph (Dual-Number Forward Jacobians)"]
        SVD["Gram-Jacobi Rectangular SVD & Pseudoinverse"]
        Tree["CrystallizedTree (Causal Guards + SideExit)"]
    end

    subgraph Kernel["lo-kernel: Living Runtime"]
        Sp["Space & Isolated Concurrent Fibers (handoff)"]
        Gov["Scale- & Clone-Invariant GovernanceGate"]
        Fork["Copy-on-Conflict Speciation & ShadowSpace"]
    end

    subgraph Evolve["lo-evolve: Developmental Engine"]
        Null["Commitment-Nullspace Genesis (J_P v = 0, J_Y v != 0)"]
        Crys["Counterfactual Guard Extractor & Tutor Detachment"]
        QProp["Q-Prop Control-Variate Plasticity"]
    end

    Host --> Core
    Core --> IR
    IR --> Kernel
    Kernel --> Evolve
```

---

## 1. State Lattice, Provenance & Capability Charters (`crates/lo-core`)

### 1.1 Mergeable `Value` Lattice without Silent Averaging
Every cell in a `Space` stores values in a deterministic join-semilattice:
$$\mathcal{V} = \{ \bot \} \cup \mathbb{Z}_{64} \cup \mathbb{R} \cup \Sigma^* \cup \text{Vec}(\mathcal{V}) \cup \text{Map}(\Sigma^*, \mathcal{V}) \cup \text{Conflict}(v_a, v_b)$$
- Joining $\bot$ with $v$ yields $v$; joining identical values is idempotent ($v \sqcup v = v$).
- Crucially, joining two **incompatible** concrete values ($v_a \neq v_b$) produces an explicit **`Value::Conflict`** node rather than silently averaging or last-writer-wins overwriting — surfacing structural disagreement directly to `GovernanceGate`.
- Sub-fields are addressed via **RFC-6901 JSON Pointers** (`/office`, `/urgent`, `/payload/0`), enabling fine-grained causal guard inspection.

### 1.2 Multi-Timescale `TemporalTrace` & `Fiber` Isolation
Each cell maintains per-`Fiber` circular history buffers plus exponential traces $\bar{x}_k(t) = (1 - \alpha_k)\bar{x}_k(t-1) + \alpha_k x(t)$ across geometrically spaced decay rates. Concurrent `Fiber`s share committed `Promise`s and `Operator` definitions in `Space`, while keeping uncommitted working trajectories strictly isolated (`0.0%` cross-fiber leakage) unless explicitly transferred via `Space::handoff_fiber`.

### 1.3 Capability `Charter`s & `Sealed` Cells
Inspired by `Syndicate` capability facets, every caller holds a `Charter` specifying `observe_cells`, `steer_cells`, and `may_commit_promise`.
- **Monotonic Attenuation**: `Charter::attenuate` can only intersect permissions, never widen them.
- **Architectural Sealing**: Cells registered with `sealed = true` (e.g., cryptographic keys) are unreadable even by a Tutor session holding broad observation rights (`LoError::CharterDenied`).

---

## 2. Unified Transparent IR & Dual-Number Jacobians (`crates/lo-ir`)

Unlike black-box closures or opaque neural binaries, every `Promise` and differentiable `Operator` in LifeOperator is represented as an explicit `OpGraph` (`Input`, `Const`, `Affine`, `Mul`, `Tanh`, `Relu`, `Gate`).

Given an assignment vector $x \in \mathbb{R}^n$ over `CoordRef` coordinates (current or lagged cell reads), `OpGraph::eval_jacobian` computes both output $f(x) \in \mathbb{R}^m$ and exact Jacobian $J_f(x) = \frac{\partial f}{\partial x} \in \mathbb{R}^{m \times n}$ via forward-mode dual propagation (`0` finite-difference truncation error).

---

## 3. Commitment-Nullspace Port Genesis (`crates/lo-evolve/src/nullspace.rs`)

Suppose a `Space` currently holds $k$ active `Promise` commitments stacked into $P(x) = c \in \mathbb{R}^m$ with combined Jacobian $J_P(x) \in \mathbb{R}^{m \times n}$, and downstream observable map $Y(x) \in \mathbb{R}^q$ with Jacobian $J_Y(x) \in \mathbb{R}^{q \times n}$.

1. **Nullspace Projector**: Using our self-contained Gram-Jacobi SVD, we compute the Moore–Penrose pseudoinverse $J_P^\dagger$ and orthogonal nullspace projector:
   $$\mathbf{P}_{\text{null}} = I_n - J_P^\dagger J_P$$
2. **Effective Downstream Controllability**: We decompose the projected observable Jacobian:
   $$G_{\text{eff}} = J_Y \mathbf{P}_{\text{null}} = U \Sigma V^\top$$
3. **Birth vs. Apoptosis Criterion**:
   - Every right singular vector $v_i$ of $G_{\text{eff}}$ with $\sigma_i > \tau_{\text{gain}}$ and $\|J_P v_i\|_2 \le \tau_{\text{null}}$ satisfies:
     $$J_P v_i = 0 \quad \text{and} \quad \|J_Y v_i\|_2 = \sigma_i > 0$$
     and is born as an orthogonal **`EmergentPort`**.
   - If $\max_i \sigma_i \le \tau_{\text{gain}}$ (e.g., uncorrelated coin-flip noise), genesis returns **`GenesisDiagnosis::ApoptosisNoise`** and creates zero ports.
4. **Integer Lattice Rationalization & Nonlinear Retraction**:
   - For `ExactInt` cells, `try_rationalize_integer_direction` searches bounded rational denominators to extract an exact primitive integer vector $z \in \mathbb{Z}^n$ (`gcd = 1`) preserving integer arithmetic invariants without floating-point rounding.
   - For nonlinear `Promise` manifolds, steering applies tangent update $x' = x + \delta v$ followed by Gauss–Newton retraction $x \leftarrow x - J_P(x)^\dagger (P(x) - c)$.

---

## 4. Scale- & Clone-Invariant Governance (`crates/lo-kernel/src/governance.rs`)

Naive ensemble voting fails two elementary invariance tests: duplicating an identical voter biases the outcome (**synonym/clone vulnerability**), and changing physical units (`m` $\to$ `mm`) inflates raw variance by $10^6$ (**scale vulnerability**).

LifeOperator's `GovernanceGate` first deduplicates proposals into equivalence clusters under relative L2 tolerance $\epsilon_{\text{cluster}}$, computing cluster centroids $\{\mu_1, \dots, \mu_K\}$, and evaluates the dimensionless **consequence-quotiented conflict ratio**:
$$\rho = \frac{\max_{a, b \in \{1..K\}} \|\mu_a - \mu_b\|_2}{\max_{a \in \{1..K\}} \|\mu_a\|_2 + \epsilon_0}$$
- Adding 100 identical clone proposals leaves $\{\mu_1, \dots, \mu_K\}$ unchanged ($\Delta \rho = 0$).
- Scaling every coordinate by $\alpha > 0$ cancels in numerator and denominator ($\Delta \rho \approx 0$).
- When $\rho > \theta_{\text{hesitate}}$ (or a `CrystallizedTree` takes an unguarded `SideExit`), the kernel emits **`GovernanceVerdict::Hesitate`**, preventing irreversible live writes.

---

## 5. Counterfactual Shadow Crystallization & Break-Even Economics (`crates/lo-evolve/src/crystallize.rs`)

1. **Counterfactual Guard Selection**: Inside a `ShadowSpace` clone (`fork_shadow`), each candidate RFC-6901 pointer $p \in \mathcal{C}$ is perturbed across alternative counterfactual values while holding other pointers fixed. Pointers whose perturbation never alters the `Tutor`'s decision are discarded as spurious confounders.
2. **Guarded Tree Synthesis & Detachment**: Minimal causal guards compile into a `CrystallizedTree`. Calling `detach_tutor` drops the `Box<dyn Tutor>` handle from memory, guaranteeing zero future Tutor calls on guarded fast paths.
3. **Amortization Break-Even**: Given Tutor cost $C_{\text{tutor}}$, total one-time `ShadowSpace` compilation cost $C_{\text{compile}}$, and fast-path guard cost $C_{\text{fast}} \ll C_{\text{tutor}}$, crystallization pays off after:
   $$n^* = \frac{C_{\text{compile}}}{C_{\text{tutor}} - C_{\text{fast}}}$$
   requests (`MeterLedger::break_even_requests`).
