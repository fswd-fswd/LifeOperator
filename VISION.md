# Vision

LifeOperator studies how ideas from biological development can inform the design of programmable computers and runtime systems.

## 1. The problem

Living organisms reuse existing structures when new needs arise. Solving an early problem often leaves behind intermediate pathways and signals that were richer than that first task required, giving later functions a lower-cost starting point while older functions keep working.

In computing, programs rarely work that way. Traditional software gives speed, isolation, and readable source code, but its interfaces are fixed before execution. If an earlier component summarizes an interaction into a binary return value, later code that needs a finer distinction has to wait for a human to open the module and rewrite it. Statistical models and LLM agent loops adapt flexibly to novel inputs, yet invoking a large model on routine interactions does not automatically consolidate small, deterministic components that other programs can rely on.

The aim of this project is to understand what virtual machine abstractions and operating rules would bridge that gap: programs that execute deterministically by default, build small intermediate capabilities inside isolated simulation when existing interfaces fall short, and export what grew back into plain source code.

## 2. Four working principles under test

These principles are working hypotheses being tested in code, not a finished theory:

1. **Quiet by default, rehearsal before commit**: Programs run as deterministic bytecode until an error or unsatisfied goal appears. Candidate changes are tested inside an isolated copy (`ShadowSpace`) against explicit owner constraints before touching live state.
2. **Retain intermediate observations**: Keeping rich intermediate echoes alongside compressed binary answers lowers the cost of future adaptation without breaking earlier callers.
3. **Detach slow teachers after local crystallization**: External planners or models should explore unfamiliar branches in simulation, distill small local guards, and step out of routine execution once local code works.
4. **Readable, removable artifacts**: Anything grown during execution should decompile back into plain `.lo` code so engineers can read it, pin a version, or remove it cleanly.

## 3. Open territory

Today's `v0.3.2-alpha.1` codebase is an early laboratory prototype. In the current examples, humans still specify the allowed actions, exposed signals, owner safety rules, trigger timing, and a narrow family of candidate circuit shapes.

Fundamental rules are still missing: how a machine discovers on its own which events in time should update memory, how an operating system versions or branches a component shared by multiple programs while it continues to adapt, how slow models hand off reliably to fast local code in open environments, and how a long-running system prunes unused parts over time.
