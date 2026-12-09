---
name: "Falsification Counterexample"
about: "Report an input distribution, scaling transformation, or edge case that breaks a kernel invariant"
title: "[Falsification] "
labels: ["falsification", "scientific-audit"]
---

## 1. Target Invariant Broken
Which claimed invariant (e.g., commitment-nullspace preservation, scale/clone governance invariance, `ShadowSpace` guard extraction, `Sealed` non-leakage, or `0%` cross-fiber leakage) failed?

## 2. Minimal Reproducible Seed / Input
Provide a deterministic seed, Rust unit test, or Python `LifeOperatorFFI` snippet reproducing the violation.

## 3. Observed vs. Claimed Behavior
Include numerical residuals or trace JSON output.
