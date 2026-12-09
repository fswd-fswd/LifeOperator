# VISION — Why We Are Exploring Growing Software Substrates

LifeOperator starts from an observation about how living organisms build capabilities over time, and asks what that observation might mean for how we design computers and software.

## 1. The Gap Between Pre-Wired Code and Pure Neural Calls

When a living organism solves a simple problem during development or learning, it rarely discards the intermediate structure that produced the solution. Later, when a new or subtler requirement appears, new machinery can branch off what already exists — while older functions that depend on that structure remain intact.

In computing today, our two dominant approaches handle change in very different ways:

- **Hand-wired software** gives us speed, safety, and readable logic, because module interfaces are fixed before the program runs. The price is rigidity: if an earlier module compresses a rich interaction into a simple `yes / no` output, a later program that needs a finer distinction cannot build on how that output was computed. Someone has to stop, read private internals, and rewrite the interface by hand.
- **Foundation models and neural networks** handle open-ended situations gracefully, yet invoking a large model on every routine operation is costly and opaque — and modifying live weights online risks breaking behaviors that other parts already rely on.

What is largely missing between them is a **computing substrate where running programs can construct small, verifiable, reusable intermediate structures when they run into real friction — and leave behind plain code that other programs can rely on**.

## 2. Four Working Ideas We Are Testing

We do not simulate wet biochemistry for its own sake, and we do **not** claim to have found the final architecture of a "living computer." Instead, we are testing four concrete ideas in working code to see how far they carry and where they fail:

1. **Stay quiet when things work; rehearse safely when they fail**:
   Programs should behave like ordinary deterministic code during routine operation. Only when an interaction fails should a builder wake up — and candidate actions must be tried inside an isolated rehearsal copy so active owners are never corrupted.
2. **Keep intermediate observations, not just final answers**:
   When a component sends a small test action and receives a rich reply, keeping that intermediate reply accessible (rather than throwing everything away except a binary `yes / no` flag) lets future tasks build finer distinctions in far fewer steps.
3. **Let slow reasoning step away once a fast local circuit forms**:
   When an unfamiliar problem requires an external planner or foundation model, that slow teacher should design and test guards inside a rehearsal copy, distill a small deterministic circuit, and step completely out of routine execution.
4. **Keep grown structure readable and removable**:
   Anything grown at runtime should export cleanly back into human-readable `.lo` source code, so engineers and scientists can inspect it in Git, lock a version when needed, or remove it in one line to verify what it actually does.

## 3. Why the Core Is Still Wide Open

Our current repository (`v0.3.2-alpha.1`) is an **early laboratory prototype**, not a completed engine. In today's working example, humans still supply the allowed actions, the wires, the failure signals, and the small set of circuit patterns the builder can try.

The deepest questions are still ahead of us:
- **Discovering what to notice and remember**: How can a running machine discover on its own which events in time should update its memory, and assemble circuit structures we did not pre-list?
- **Governing living shared components**: How should an operating system store, version, or branch a component when several programs rely on its current behavior while a new caller pushes it to adapt further?
- **Coupling slow models to fast code in open worlds**: How can foundation models and symbolic tools collaborate over long periods without turning the system into either a slow LLM loop or a brittle web of patches?
- **Surviving continuous, noisy reality and long lifetimes**: How do these ideas change when we move from clean discrete tests to physical instruments, delayed networks of independent programs, and long-running systems that must prune obsolete structure over time?

Many of the abstractions in today's prototype are provisional. We expect them to be questioned, simplified, or replaced as better rules become clear.
