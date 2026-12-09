# RFC 0003: Counterfactual Shadow Crystallization & Tutor Detachment

- **Status**: Implemented (`v0.1.0-alpha`), Streaming LLM Adapters Open (`M2`)
- **Crates**: `lo-kernel`, `lo-evolve`, `python/lifeoperator`

## Context & Problem

Foundation-model agents (`ReAct`, tool-calling loops) exhibit two structural defects in production systems:
1. **Permanent Inference Tax**: They re-invoke a billion-parameter model on recurring routine inputs instead of compiling validated skills into microsecond tissue.
2. **Spurious Correlation & Unsafe Side Effects**: Naive distillation or prompt caching memorizes incidental context attributes (`ink_color`, timestamps, prompt formatting) and guesses dangerously on out-of-distribution inputs.

## Decision

1. **`ShadowSpace` Isolation**: Tutors never mutate live `Space` cells during guard discovery; `Space::fork_shadow` strips external `BoundaryDevice` side effects and seals `Sealed` cells via `Charter` attenuation.
2. **Counterfactual Minimal-Guard Probing**: `select_minimal_guard_pointers` actively perturbs candidate RFC-6901 JSON pointers across counterfactual values inside `ShadowSpace`, retaining only pointers whose intervention causally alters the `Tutor`'s output.
3. **Physical Detachment (`detach_tutor`)**: Once `CrystallizedTree` passes shadow verification, `TutorSession::detach_tutor` drops `Box<dyn Tutor>` and transitions to `DetachedCrystallizedOp` (`0` Tutor calls).
4. **Safe Deoptimization (`SideExit -> Hesitate`)**: Any live input missing a causal guard takes a `SideExit` into `GovernanceVerdict::Hesitate` (`0` corrupt writes) until a brief Tutor session calls `link_side_branch`.

## Open Extensions (`M1–M2`)
- Pairwise and combinatorial group-testing counterfactual probes for multi-key XOR dependencies.
- Async Python/Rust adapters for OpenAI, Gemini, Anthropic Claude, and local vLLM endpoints.
