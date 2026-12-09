# OPEN QUESTIONS & RESEARCH ROADMAP

LifeOperator is at an **early exploratory stage**. The code on `main` today (`v0.3.2-alpha.1`) is our first small experimental virtual machine — built so that ideas about growing and reusing capabilities across running programs can be tested, measured, and falsified in real code.

We explicitly treat today's codebase as a **starting laboratory bench, not a finished core**. Several fundamental machine rules remain open research problems, and current internal abstractions may be reshaped or replaced as we learn more.

---

## What Exists Today (`v0.1 – v0.3.2-alpha.1` · First Working Prototype)

- [x] **Small `.lo` virtual machine & isolated state spaces** (`lo-core`, `lo-ir`, `lo-kernel`, `lo-lang`): Independent program units with private internal variables, public observation/action ports, finite signal delays, and deterministic replay / JSON snapshots.
- [x] **Rehearsal-based safety before commit**: Candidate actions and grown rules are tested inside isolated rehearsal copies (`ShadowSpace`) and checked against explicit owner safety rules (`Promise`s) before touching live state.
- [x] **Three-task shared-device prototype (`packages/facilitated_two_day`)**:
  - Task 1 builds a safe-slot check from a test pulse while keeping the raw three-way echo;
  - Task 2 reuses that kept echo in **`12–16` simulated tries** across seeds `0–63` (compared with **`22–30` tries** starting the same builder from scratch);
  - Exporting via `lifeop freeze` produces plain `.lo` code that an independently written third program (`07_independent_follower.lo`) calls with all builders disabled (`NONE` with the exported piece vs. `COLD_MISS` when removed).
- [x] **Early rehearsal-and-detach path & Python bridge** (`lo-evolve`, `lo-ffi`, `python/`, optional `lo-cuda` batch evaluator): Initial mechanism for distilling simple guard trees in rehearsal space and detaching the external teacher afterward.

---

## Core Machine Questions Still Unsolved (Immediate Research Focus)

### 1. Discovering Which Events Should Update Memory *(Open Puzzle #1)*
- [ ] In `02_shared_organ.lo`, two tasks each require **1 bit of memory**: one flips when an existing sensor changes (which today's builder solves), while the other flips on every public time-slot pulse (where today's builder gets stuck and refuses).
- [ ] **Goal**: Design general, non-cheating builders (zero hardcoded variable names, bounded trial budgets, zero false shortcuts on random noise) that discover *which* public events in time carry state information — and move beyond a fixed menu of three hand-written circuit templates.

### 2. Operating Rules for Shared Components That Continue to Change
- [ ] When multiple independent programs rely on a grown component and a new program needs further adaptation, what are the cleanest rules for storage, isolation, version pinning, and branching without silent regressions or exponential copies?
- [ ] Multi-step signal relays when transport delay between modules is longer than a single local history window.

---

## Longer-Horizon Frontiers Beyond Today's Small Prototype

### 3. Slow External Reasoning Coupled to Fast Local Code
- [ ] Connect real foundation models or planners (via `python/`) that stay completely asleep (`0` calls) during normal execution, wake only when local code hits an unfamiliar boundary, test candidate structures safely in rehearsal copies, and step away again once fast `.lo` code is verified.
- [ ] Portable sandboxed builders (e.g. WebAssembly guests) so external researchers can test new construction algorithms safely.

### 4. Continuous Signals, Physical Devices & Networked Programs
- [ ] Test whether rehearsal-and-guard rules survive continuous noisy inputs, real hardware sensors/instruments (where irreversible external outputs require strict pre-output checks rather than simulated rollback), and two independent programs meeting across a network.

### 5. Long-Term Maintenance & Pruning
- [ ] Rules for retiring stale, unused, or overly costly grown pieces over long runs so a developing system remains small, fast, and readable rather than accumulating dead complexity.
