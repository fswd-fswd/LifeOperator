# Organism 02 — Promise-Preserving Growth, Multi-Caller Symbiosis & Speciation

## Falsifiable Thesis

Conventional software contracts (`interface` / `API`) freeze every degree of freedom upfront: anything not anticipated in the type signature is inaccessible, while modifying internals risks silently breaking upstream callers.

**Organism 02** demonstrates **Anisotropic Maturity via Commitment-Nullspace Projection**:
1. **Unsupervised Vocabulary Birth (`J_P v = 0, J_Y v != 0`)**:
   - An optical table has 4 vertical actuators $(z_1, z_2, z_3, z_4)$ under two strict `Promise` commitments: `Roll == 0` and `Pitch == 0`.
   - Without any human hand-coding `"heave"` or `"diagonal_warp"`, `discover_commitment_preserving_ports` computes $\mathbf{P}_{\text{null}} = I - J_P^\dagger J_P$ via Gram-Jacobi SVD and exposes **2 exact orthogonal control ports** before any external wish arrives.
2. **Zero-Interference Multi-Caller Symbiosis**:
   - Caller A steers Port 0 (table elevation) while Caller B simultaneously steers Port 1 (diagonal warp) under attenuated `Charter`s — achieving `< 1e-12` Roll/Pitch disturbance on the optical invariant.
3. **Exact 64-Bit Integer Lattice Discovery**:
   - On a discrete arithmetic progression `[100, 104, 108]` promised to maintain equal step `x0 - 2*x1 + x2 == 0` and fixed endpoint `x2 == 108`, the engine rationalizes the nullspace vector into the exact integer lattice step `[2, 1, 0]`, steering `[100, 104, 108] -> [88, 98, 108]` in pure `i64` arithmetic without floating-point drift.
4. **Copy-on-Conflict Speciation (`fork_on_conflict`)**:
   - Once Caller A commits `Elevation == 3.000m`, Caller C's incompatible wish (`Elevation == 3.800m`) is caught *before* corrupting live state and cleanly forks a child `Space` (`3.000m` preserved in parent, `3.800m` realized in child species).
5. **Apoptosis on Uncorrelated Noise**:
   - Pure coin-flip / uncoupled coordinates yield $\|J_Y \mathbf{P}_{\text{null}}\| = 0$ and trigger `GenesisDiagnosis::ApoptosisNoise` (`0` bogus ports created).

## Run & Verify

```bash
cargo run --release --bin lifeop -- demo promise-growth
```

Executable Rust source: [`crates/lo-cli/src/organisms.rs`](../../crates/lo-cli/src/organisms.rs) (`run_organism_02_promise_growth`).
