# VISION — Towards a Developmental Computing Substrate and Operating System

LifeOperator starts from a question across biology and computer architecture: **how does nature construct adaptable living organisms atop one underlying substrate, and what would a programmable computer and operating system look like if built on those construction laws?**

## 1. Deconstructing the Gap

Across evolution and individual development, living systems do not operate like pre-wired clockwork, nor do they route every routine reflex through a giant undifferentiated weight matrix. Existing working tissue helps interpret new inputs and participates in constructing the next layer of working tissue, while keeping older vital functions intact.

Stripping away today's two standard answers in computing exposes what is missing:

1. **Why dense neural weights and eternal agent loops are not enough**:
   - Updating shared dense weights online entangles capabilities across tasks, risking silent regressions on older dependents and leaving behind opaque matrices whose intermediate steps cannot be selectively tapped, pinned, or audited as plain code by another program.
   - Wrapping foundation models inside eternal tool loops keeps a billion-parameter reasoner inside routine execution instead of crystallizing fast local circuits and stepping aside (as motor cortex disengages once subcortical pathways consolidate a timed skill; Kawai & Ölveczky, *Neuron* 2015).
   - Passive feature vectors cannot substitute for active, safety-bounded probing when passive status lines are blind.
2. **Why conventional POSIX processes, static interfaces, and JITs are not enough**:
   - Narrow return types (`bool` or fixed schemas) discard the richer intermediate signals elicited while computing an answer, forcing future programs that need finer distinctions to probe from scratch or wait for human refactoring.
   - `execve` and static ABIs exile structural construction outside execution, while conventional operating systems lack native contracts for active intermediate components shared by multiple programs that choose differently between `follow` (ongoing adaptation) and `pin / freeze` (immutable verified code).

## 2. Four Core Design Laws Under Test

1. **Conserved Units, Boundary Growth**: Core program units remain deterministic and quiet during normal operation (`0` background probes when nothing fails), protected by explicit owner invariants (*Promises*). Structural growth concentrates at contact boundaries when actual failures occur.
2. **Rehearsal Before Reality, Action Into Perception**: Candidate probes and circuits are tested inside isolated simulation copies (*Shadow Spaces*) under hard trial budgets before touching live state, turning bounded micro-actions and finite-delay echoes into persistent sensors and state models.
3. **Preserving Intermediate Tissue**: Grown structures preserve richer intermediate observations alongside task-specific summaries so future tasks can branch off existing machinery at lower exploration cost without breaking earlier callers.
4. **Slow Teachers Detach into Readable Code**: External planners or foundation models operate only during novel encounters in rehearsal space, distilling plain, inspectable `.lo` code and detaching completely from routine execution.

## 3. Five System Modules and Open Horizon

Today's `v0.3.2-alpha.1` workspace implements our first working foothold across five modules (`1. Causal Substrate & IR`, `2. Developmental Growth`, `3. Multi-Timescale Learning`, `4. Homeostasis & OS Governance`, and `5. Programs & Embodied World`), while leaving the deepest machine rules — open-ended event and circuit discovery, multi-tenant speciation and pruning, live cortical-to-somatic consolidation, continuous physical substrates, and native boot — wide open for cross-disciplinary exploration.
