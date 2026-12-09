# Changelog

All notable changes to **LifeOperator** will be documented in this file.

## [0.1.0-alpha] - 2026-12-09

### Added
- **`lo-core`**: Mergeable `Value` join-semilattice (`ExactInt`, `Real`, `Symbol`, `Seq`, `Record`, non-averaging `Conflict`) with RFC-6901 JSON pointer addressing, `ProvenanceCone` tracking, multi-timescale `TemporalTrace`, capability-attenuated `Charter`s, `Sealed` secret protection, and break-even `MeterLedger`.
- **`lo-ir`**: Self-contained rectangular Gram-Jacobi SVD (`DenseMat`), pseudoinverse & nullspace projection, dual-number forward-mode `OpGraph` IR (`eval_jacobian`), and guarded `CrystallizedTree` with `SideExit` and live `link_side_branch`.
- **`lo-kernel`**: Persistent `Space`, isolated concurrent `Fiber`s with explicit `handoff_fiber`, `BoundaryDevice` (`ExactRegisterDevice`), scale- and clone-invariant `GovernanceGate` (`Consent` vs `Hesitate`), `Promise` commitments, nonlinear Gauss–Newton / exact integer lattice port steering, `fork_shadow`, and `fork_on_conflict` speciation.
- **`lo-evolve`**: Unsupervised commitment-nullspace port discovery (`discover_commitment_preserving_ports`) with apoptosis on uncorrelated noise, counterfactual `ShadowSpace` minimal-guard extraction (`crystallize_in_shadow`), physical `detach_tutor`, unbiased `qprop_policy_gradient`, and multi-stage metaplastic weights.
- **`lo-cuda`**: Optional `--features cuda` NVIDIA Ampere/A100 (`sm_80`) batch scout and nullspace projection kernels with zero-dependency CPU fallback and `< 1e-5` parity test.
- **`lo-ffi` & `python/`**: Stable C-ABI shared library (`liblo_ffi`) and zero-dependency Python `ctypes` SDK (`LifeOperatorFFI`, `PythonRuleTutor`).
- **`lo-cli`, `organisms/`, `viz/`**: `lifeop` CLI (`demo`, `bench`, `serve`), three flagship falsification organisms (`01_living_tools`, `02_promise_growth`, `03_species_ladder`), and single-file interactive HTML5/SVG visual inspector (`viz/index.html`).
