# Falsification & Micro-Benchmark Suite (`lifeop bench`)

Every architectural claim in **LifeOperator** is paired with an automated, deterministic falsification check and ablation control executed by `lifeop bench`.

## Running the Full Suite

```bash
# Default CPU build
cargo run --release --bin lifeop -- bench --seed 20261209 --out benchmarks/reports/falsification_v0.1.0_seed_20261209.json

# With NVIDIA A100 CUDA acceleration (`sm_80`)
cargo run --release --features cuda --bin lifeop -- bench --seed 20261209 --out benchmarks/reports/falsification_v0.1.0_seed_20261209.json
```

## Verified Invariants (`all_invariants_passed == true`)

1. **Counterfactual Advantage & Measured Corrupt-Write Protection**: `ShadowSpace` guard extraction achieves `100.0%` post-detachment accuracy with `0` measured corrupt live writes, whereas the matched non-counterfactual baseline drops to `62.5%` and commits `13` corrupt live writes.
2. **Ownership-Enforced Zero Post-Detachment Tutor Dependency**: `TutorSession::detach` consumes the Tutor handle by value (`tutor_calls_after_detachment == 0`, steady-state cost `11.0` ops/request; model-estimated `n* = 2.3` requests break-even).
3. **Capability-Sealed Non-Leakage**: `sealed_secret_leaked == false`.
4. **Zero Corrupt Writes on OOD Shift**: Unseen `"Tokyo"` triggers `GovernanceVerdict::Hesitate` (`corrupt_live_writes == 0`) and recovers to `100.0%` after incremental side-branch linking.
5. **Scale- & Synonym-Invariant Governance**: Duplicate voting clones (`3x` identical proposals) and `1000x` physical unit rescaling (`m -> mm`) produce **zero** distortion in `conflict_ratio` (`< 1e-12` drift).
6. **Unbiased Q-Prop Control Variate**: Sample mean error vs true quadratic gradient `< 0.05` even under a deliberately biased quadratic critic.
7. **Promise-Preserving Nullspace & Speciation**: Multi-caller optical platform steering holds Roll/Pitch residual `< 1e-10`; incompatible promises trigger `Copy-on-Conflict` without parent corruption; pure noise triggers apoptosis (`0` ports born).
8. **Species Ladder Monotonicity & Zero Cross-Fiber Leakage**: Strict capability separation (`ReflexOnly < MemoryAndPrediction < CognitiveToolUser` up to `100.0%` on `> 2^53` 64-bit handoff) with `0.0%` cross-fiber state leakage.
