# Classic Regressions (`v0.1` Algebraic Nullspace, `>2^53` Exact Lattice & Capability Audits)

These `.lo` blueprints preserve 100% regression coverage for the algebraic commitment-nullspace (`ker(J_P)`), `>2^53` bit-exact `i128` integer lattice steering, live ambient-context Jacobians, and `Charter` capability enforcement introduced in `v0.1`:

- **[`exact_above_2pow53_stride.lo`](./exact_above_2pow53_stride.lo)** — Bit-exact integer progression discovery and steering at $N = 2^{53} + 1 = 9007199254740993$.
- **[`ambient_three_author_inheritance.lo`](./ambient_three_author_inheritance.lo)** — Ambient context parameter `g * (x - y)` with `Charter` capability rejection of unauthorized/read-only callers.
- See also [`../../organisms/`](../../organisms/) for the three full multi-stage regression suites (`01_living_tools`, `02_promise_growth`, `03_species_ladder`).
