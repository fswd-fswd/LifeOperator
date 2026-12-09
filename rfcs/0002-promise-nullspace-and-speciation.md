# RFC 0002: Promise-Nullspace Port Genesis & Copy-on-Conflict Speciation

- **Status**: Implemented (`v0.1.0-alpha`), Sparse Krylov Extension Open (`M2`)
- **Crates**: `lo-ir`, `lo-kernel`, `lo-evolve`

## Context & Problem

Static software interfaces (`trait` / `ABI` / REST schema) force authors to anticipate every future control knob at design time. Conversely, allowing new callers to mutate internal state directly risks breaking invariants relied upon by existing callers.

## Decision

1. **Promises as Explicit Invariant Manifolds**: Callers register commitments $P(x) = c$ with explicit tolerance $\epsilon_P$ (`Space::commit_promise`).
2. **Unsupervised Port Birth in $\ker(J_P)$**: `discover_commitment_preserving_ports` computes $\mathbf{P}_{\text{null}} = I - J_P^\dagger J_P$ and extracts right singular vectors of $J_Y \mathbf{P}_{\text{null}}$ with singular value $\sigma_i > \tau_{\text{gain}}$.
   - Uncorrelated noise ($\sigma_i \le \tau_{\text{gain}}$) undergoes apoptosis (`GenesisDiagnosis::ApoptosisNoise`).
   - Exact integer coordinates (`Value::ExactInt`) undergo bounded rational lattice extraction (`try_rationalize_integer_direction`) so discrete invariants remain bit-exact without `f64` rounding drift.
3. **Copy-on-Conflict Speciation (`Space::fork_on_conflict`)**: When a newly proposed `Promise` cannot be satisfied on the current manifold without exceeding $\epsilon_P$ of existing promises, the kernel refuses in-place corruption (`ConflictWithPromise`) and offers zero-corruption speciation into a child `Space` carrying a relaxed promise set.

## Open Extensions (`M2`)
- Block-Lanczos / randomized SVD in `lo-cuda` for sparse high-dimensional `Space`s ($n > 10^4$).
