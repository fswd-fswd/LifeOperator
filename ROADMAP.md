# ROADMAP & OPEN PROBLEMS BY MODULE

LifeOperator is a long-horizon architectural research program. Today's codebase (`v0.3.2-alpha.1`) provides an initial 9-crate virtual machine and `.lo` language testbed across five system modules, separating working mechanisms from the open core questions still ahead.

---

## Module 1 · Causal Substrate, Finite-Delay Signals & IR (`lo-core`, `lo-ir`)

- [x] **Running today**: Isolated program `Unit`s with private state, bounded time-window traces (`TemporalTrace`), finite-delay message scheduling, human-readable `.lo` decompiler (`pretty.rs`), and bit-exact `i128` arithmetic (`> 2^53`).
- [ ] **Open ahead**: `no_std + alloc` kernel split for bare-metal RISC-V / x86_64 unikernels; mapping local handshake and configuration semantics onto spatial cellular hardware / FPGA fabrics.

## Module 2 · Boundary Development & Organ Formation (`lo-constructors`)

- [x] **Running today**: Trouble-triggered active probing (`ActiveProbeEcho`), intermediate echo reuse (`TapExaptation`, cutting Day-2 calibration from `22–30` down to `12–16` simulated tries across seeds `0–63`), and 1-bit sensor-edge memory toggles (`EdgeToggle`) under host-locked pre-execution trial ceilings.
- [ ] **Open ahead**:
  - **Open Challenge #1 (Temporal Rhythm & Clock Selection)**: Non-omniscient discovery of which public wire at a multi-wire boundary clocks hidden state (solving the time-slot rhythm task in `02_shared_organ.lo` within tight probe budgets and `0%` false shortcuts on noise).
  - Multi-bit ($k \ge 2$) predictive state models, multi-hop relays when transport delay exceeds a single trace window ($d > W$), and generative circuit grammars beyond hand-supplied templates.

## Module 3 · Multi-Timescale Learning & Teacher Detachment (`lo-evolve`, `python/`)

- [x] **Running today**: Counterfactual `ShadowSpace` guard distillation, commitment-nullspace port discovery, and ownership-consuming `TutorSession::detach` (`0` post-detach teacher calls).
- [ ] **Open ahead**: Live foundation-model / RL teacher adapters (`python/lifeoperator`) that sleep at `0` token cost during routine execution, wake only on novel `Hesitate` / `SideExit` traps, verify new `.lo` circuits in rehearsal space, and detach again; capability-sandboxed WASM guest constructors.

## Module 4 · Homeostasis, Isolation & Operating Governance (`lo-kernel`)

- [x] **Running today**: Compile-time opaque `ShadowTrialToken`, transactional `Promise` rollback (`0` co-resident owner corruptions even under adversarial echo swaps), `replay / pin / follow` binding policies, `lifeop freeze` static `.lo` export, and consistent-cut JSON snapshots (`SpaceSnapshot`) preserving in-flight delayed messages.
- [ ] **Open ahead**: Multi-tenant versioning and clean lineage branching (`Copy-on-Conflict`) when co-resident programs push a shared component in incompatible directions; metabolic maintenance and pruning of obsolete grown structures over months of continuous operation.

## Module 5 · Programs, GPU Populations & Physical Embodiment (`lo-lang`, `lo-cuda`, `lo-ffi`, `lo-cli`)

- [x] **Running today**: `.lo` package/session compiler, userland `.lo` constructors, CLI (`run / inspect / freeze / bench / serve`), C-ABI shared library, zero-dependency Python SDK, and optional `sm_80` CUDA batch kernels.
- [ ] **Open ahead**: Continuous noisy sensorimotor streams, physical `BoundaryDevice` drivers (instruments, robotics, storage/network) with shadow simulation twins and strict pre-output safety gating, and cross-machine QUIC boundary federation between independent running spaces.
