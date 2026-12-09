# Research Roadmap & Open Questions

LifeOperator (`v0.3.2-alpha.1`) is an early experimental testbed built to test concrete hypotheses about online capability construction and reuse. Today's codebase is a starting point rather than a fixed kernel; internal representations may change substantially as we test what breaks.

## Implemented in the current prototype (`v0.1 – v0.3.2-alpha.1`)

- Core `.lo` virtual machine and isolated units (`lo-core`, `lo-ir`, `lo-kernel`, `lo-lang`): private internal state, public observation and action ports, finite message delays, deterministic replay, and JSON snapshots.
- Rehearsal-based safety gating (`ShadowSpace`) and explicit owner safety constraints (`Promise`), preventing co-resident state corruption even under adversarial label swaps.
- Multi-day shared-device experiment (`packages/facilitated_two_day`): Day 1 constructs a safe-window check while retaining `raw_echo_tap`; Day 2 branches off it in `12–16` simulated tries across seeds `0–63` (versus `22–30` from scratch); `lifeop freeze` exports plain `.lo` code usable by an independent third program with constructors disabled (`NONE` vs `COLD_MISS`).
- Initial counterfactual guard distillation and teacher detachment (`lo-evolve`), C-ABI bindings (`lo-ffi`), Python SDK (`python/`), and optional CUDA batch evaluation (`lo-cuda`).

## Immediate open machine questions

- **Multi-wire event and clock selection**: In `02_shared_organ.lo`, two 1-bit memory tasks exist side by side. The built-in constructor solves the one triggered by a sensor change, but refuses the one triggered by public time-slot ticks (`b_slot_in`). Open Challenge #1 asks how a non-omniscient constructor with no hardcoded signal names can discover which public event clocks hidden state under tight probe budgets without fitting shortcuts on noise.
- **Operating rules for shared living components**: Define clean versioning, isolation, and branching semantics when multiple independent programs rely on a grown unit that faces conflicting pressure to adapt further.
- **Multi-hop relays**: Synthesize intermediate memory and forwarding across delays longer than a single trace retention window.

## Longer-horizon research directions

- **Slow foundation models coupled to fast local code**: Wire live LLM/planner teachers via `python/` so they invoke at zero cost during routine execution, wake only on novel `Hesitate` / `SideExit` branches, test candidate structures in simulation, and detach back to compiled `.lo` code.
- **Sandboxed external constructors**: Support capability-sandboxed guest constructors (such as WebAssembly modules) alongside `.lo` packages.
- **Continuous signals, physical hardware, and networked programs**: Test whether rehearsal-and-guard rules hold under continuous noise, irreversible physical hardware boundaries (`BoundaryDevice`), and independent programs interacting over networks.
- **Maintenance and pruning**: Develop clear criteria for retiring stale or redundant grown components over long runs without breaking pinned dependents.
