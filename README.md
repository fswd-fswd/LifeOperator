# LifeOperator

**A runtime for programs that grow and rewire while running**

> **What would a computer look like if running a program could change the network that executes it?**
>
> We want to write an exact algorithm, let part of it learn from local events, and call an operation that another program acquired yesterday. All three should be possible on the same machine.

LifeOperator is an experiment in life-inspired computer architecture. Today it runs as a **Rust userspace runtime** for small `.lo` programs. Two programs can meet, construct a readable module under a budget, and leave it for a third programmer to use. Our longer-term goal is a general-purpose machine with asynchronous events, changing connections, and an operating system for programs that keep learning together.

**Gehua Weng** · PhD Researcher, Center for Interdisciplinary Studies (CIS), Westlake University · [wenggehua@westlake.edu.cn](mailto:wenggehua@westlake.edu.cn)

[Interactive page](https://fswd-fswd.github.io/LifeOperator/viz/index.html) · [15-minute guide](docs/quickstart_first_lo_program.md) · [Open Challenge #1](docs/challenges/01_clock_and_probe_discovery.md) · [Vision](VISION.md) · [Roadmap](ROADMAP.md) · [Architecture](ARCHITECTURE.md) · [Limits](docs/non_claims.md) · [Discussions](https://github.com/fswd-fswd/LifeOperator/discussions)

[Building while running](#1-building-while-running) · [Run the experiments](#2-what-runs-today) · [Explore the machine](#3-the-machine-and-its-operating-system) · [Join the research](#4-eight-research-directions) · [Background and build](#5-background-limits-and-build)

**[Follow the machine across revisions](docs/machine-history.md)** · Find the source, design questions, reproducible commands and known limits for each step.

[Open yesterday's unfinished computation](packages/late_observers/README.md#open-an-older-machine).
Try `python tools/replay_handoff.py --interactive` in a full clone with Cargo.
Add your own guest while a call is pending, then keep using the same machine.
Or [find a live service by its effects](packages/live_clients/README.md)
with `python tools/replay_handoff.py --live-client`. The later program
can use a learned route without knowing its name.

## 1. Building while running

A cell uses machinery it already has to make new machinery. A developing nervous system uses connections while activity changes which connections persist. These examples suggest a programming question. **Can the result of a computation become part of the machinery available for the next computation?**

### A third programmer arrives

A shared device reports `ONLINE` whether it is reserved, free but cold, or ready for immediate use. Its owner needs a guarantee that nobody will overwrite a reservation.

- **Day 1.** A worker needs to know whether the device is free. A short pulse returns one of three echoes. A constructor turns the reply into a yes/no test and keeps the original echo.
- **Day 2.** A faster program can skip preparation only when the device is ready. Yesterday's yes/no answer loses exactly that distinction. The retained echo lets a second constructor publish a more selective action.
- **Later.** [Another programmer](packages/facilitated_two_day/07_independent_follower.lo) arrives with no knowledge of the pulse, the echo vocabulary, or the device's private state. This is the line they write to use the new action.

```text
invoke follow("opportunistic_direct_commit", arg)
```

In this simulation the [session](packages/facilitated_two_day/session.lo) schedules the encounters and construction attempts. The [constructor](crates/lo-constructors/src/developmental.rs) tries candidate rules, checks them against the device, and publishes the action. The late caller can now use an operation missing from the original device interface.

### What living systems suggest

| Question | A familiar software design | A clue from life | What we can test in LifeOperator |
| --- | --- | --- | --- |
| When does construction happen? | Build an application, then deploy it. | Developing tissues function while they grow. | Can a new operation appear while earlier callers still get the results they rely on? |
| Where does learning cost arise? | Run a training job or ask a model for each decision. | Local activity can leave traces that affect later responses. | Can a local mismatch trigger a short trial, then let a tutor leave routine execution? |
| What crosses an interface? | Publish a function and its return value. | A signal used for one purpose can acquire another. | What should we keep when a future use of an intermediate signal is unknown? |
| What does a successor inherit? | Ship code, data, or an image of a running system. | Development also depends on the partners already present. | When should we pass on an answer, a way to ask again, or a working partner? |

![One capability across local learning, service to other programs, and inheritance](docs/assets/capability_life_history.svg)

**Encounter and learning.** A sensor observes `z = σx`. Its unknown sign `σ` is fixed, and each `x` is independently and equally likely to be +1 or −1. Either sign gives the same distribution of observations. A partner that briefly exposes the same event as `x` resolves the ambiguity in one noiseless observation, since `zx = σ`. Can an action learned today supply tomorrow's reference?

**Service and shared use.** Reading a sensor can itself send a pulse. Twelve callers asking the same question could interfere with each other. A runtime can coordinate those reads. A harder question arises once many callers depend on one piece of code. Does that dependence make some parts hard to change while others remain easy to adapt?

**Inheritance and ecology.** A new host can inherit a fixed calibration, an executable procedure for recalibrating, or access to a partner that supplies a reference. We can compare the first two today. Following the third over generations would let us ask when a group of mutually dependent programs can persist and reproduce together.

## 2. What runs today

To try building a connection inside a running `.lo` program, open the [interactive relay workbench](packages/runtime_relays). A caller keeps one address while newly encountered neighbors change which requests it can fulfill. Roll back the encounter and try the same request again.

Then let [a neighbor change without notice](packages/learned_probes). Watch the guest discard a failed prediction, build a new sequence of probes from its own observations and finish the pending request. A second session hides progress behind repeated identical readings.

[Compose observed actions](packages/composable_actions) in a later program. Stop the producer, combine two learned tables, and freeze the client for use in a fresh session. Try the same recorder on the changing neighbor to see where histories disagree.

[Run a shared field of active relations](packages/active_relations). A derived triple can make two older operations compose. Inspect its support, remove one contributor, and compare a fixed label, an adaptive reader and a detached program.

Use the [main branch](https://github.com/fswd-fswd/LifeOperator/tree/main) with Rust and Cargo. The [v0.3.2-alpha.1 release](https://github.com/fswd-fswd/LifeOperator/releases/tag/v0.3.2-alpha.1) predates the [three-act package](packages/copresence_three_act). Run these commands from the repository root. The first command builds the interpreter.

```bash
cargo run --release --locked -p lo-cli -- run packages/copresence_three_act
cargo run --release --locked -p lo-cli -- freeze packages/copresence_three_act J_CAL
cargo run --release --locked -p lo-cli -- run packages/facilitated_two_day
cargo run --release --locked -p lo-cli -- bench --seed 20261209 --trace-dir target/lo-traces
```

Look for `assertions_passed=15` in the three-act session and `assertions_passed=38` in the two-day session. The last command writes fresh results under `target/lo-traces/`. Compare them with the [calibration and handoff data](viz/traces/04_a1_copresence_and_bud.json) and the [two-day data](viz/traces/00_flagship_emergence.json).

![Calibration after removing the reference, transfer costs after a polarity flip, coupled updates and shared reads](docs/assets/a1_copresence_and_bud_results.svg)

### A. Can a temporary reference leave a lasting skill?

In the [three-act experiment](packages/copresence_three_act/session.lo), the reference and the sensor briefly see the same event. We then disable the reference and wait past the trace window. A third caller asks the calibrated unit to act in both directions.

| Test | Result in the 64-seed calibration benchmark |
| --- | --- |
| Estimate the sign from the sensor alone after 200 observations | 53.1% accuracy, standard error 6.3 percentage points |
| Share one noiseless event, then remove the reference | 100% accuracy |
| Export the module and mount it in a fresh session without the reference | 100% accuracy |
| Corrupt 15% of reference events, using 1, 3, 5 or 9 shared events | 81.3%, 95.3%, 93.8% and 100% in this sample |

Three observations happened to outperform five in this run. The noise model uses a fresh sample at each setting, so the order can change on another run.

### B. Should you inherit the answer or the question?

Suppose a replacement sensor reverses the sign with probability `p`. A wrong sign costs `L = 10`. A fresh reference costs `c = 2` and resolves the sign perfectly in this model. Keeping the old answer costs `pL` in expectation. Replaying the old trace adds 1.2 cost units and carries the same stale sign. Recalibrating costs `c`. The predicted break-even point for a fixed answer and a new reference is **p = c/L = 0.20**.

Here is the module printed by `freeze`. Notice that a programmer can invalidate an old answer, supply a new witness, and inspect the rule the next caller will execute.

```text
unit J_CAL_grown_unit (owner = caller_13) {
  cell J_CAL__sigma_hat : Int = 1
  cell J_CAL__calibrated_x : Int = -1
  observe calibrated_x_obs = (J_CAL__sigma_hat * raw_z)
  act invalidate_calibration (/* rev=1 */) {
    set J_CAL__sigma_hat = 0
  }
  act recalibrate_polarity (/* rev=1 */) {
    hesitate_if arg == 0 "nonzero_reference_witness_required"
    set J_CAL__sigma_hat = (raw_z * arg)
  }
  act act_aligned (/* rev=1 */ effect_intent = "commit_aligned", witness = aligned_witness, expected = 1) {
    hesitate_if J_CAL__sigma_hat == 0 "polarity_uncalibrated_companion_required"
    set J_CAL__calibrated_x = (J_CAL__sigma_hat * raw_z)
    invoke follow("apply_signed_drive", (J_CAL__sigma_hat * raw_z))
  }
}
```

The session supplies the witness and decides when to recalibrate. The module uses the existing expression and rule instructions. Discovering a useful reference in an unfamiliar host remains open.

### C. What happens when two parts must change together?

Imagine a running application that requires `y = a × b × u = u` for every input. Moving from `(a, b) = (1, 1)` to `(2, 0.5)` preserves the product. Each individual change breaks it for a nonzero input.

Across 64 trials the promise check blocked every one-at-a-time update with zero live corruptions. A [BudPocket](crates/lo-kernel/src/bud.rs) held the partial change aside and promoted both changes together in every trial, with zero observed live faults. In a separate simulated read test, eight direct readers and four readers of a derived signal shared one probe. The runtime merged eleven requests. The [benchmark code](crates/lo-cli/src/copresence_bench.rs) models the readers and counts pulses inside the runtime.

### D. What did the third programmer actually inherit?

In [the two-day experiment](packages/facilitated_two_day), a limit of 16 exploratory actions makes the retained echo matter. Over outer seeds 0–63, reuse took **12–16 actions** and starting from scratch took **22–30**. Day 1's worker kept its full yield with zero owner overwrites. At the published seed, the 14 actions include nine exploratory trials and five uses of the inherited sensor. These are simulated action counts.

```bash
cargo run --release --locked -p lo-cli -- freeze packages/facilitated_two_day J_SHARED --out target/frozen_j_shared.lo
```

Look for `positive = ["ECHO_PRIMED"]` in the exported file. Run the [static session in Step 4](docs/quickstart_first_lo_program.md#L117-L151) twice, keeping the independent caller in place.

| Change in the static session | Result on the cold device |
| --- | --- |
| Keep `mount "frozen_j_shared.lo"` | The guard waits. The witness stays `NONE` and all six assertions pass. |
| Omit only that line | The same caller tries too early. The witness becomes `COLD_MISS` and the assertion fails. |

Freezing or inspecting a package directory executes its session again. Use a saved snapshot to inspect a particular earlier state.

**How to read the seed counts.** The figure uses 64 internal trials for each calibration point at base seed `20261209`. The echo ranges come from a separate sweep of 64 base seeds. Across that sweep, 46 complete benchmark runs passed every check. In the other 18, at least one sensor-only accuracy fell outside the [suite's strict 0.50 ± 0.12 interval](crates/lo-cli/src/bench.rs#L125-L136). Reproduce one case with `cargo run --release --locked -p lo-cli -- bench --seed 10 --out target/seed10.json`. The command writes the report and exits with a failed check. At 25 observations the sensor-only estimate is 35.94%.

### Open Challenge #1 · Find the right clock

Day 1's sensor says “free” in two consecutive slots. One task changes only once per three-slot cycle, so the current constructor can use a falling edge of that sensor as a clock. A second task flips on **every** slot, including the step from free to free. The edge detector misses that step.

A [hand-wired control](crates/lo-cli/src/flagship.rs) counts the public `b_slot_in` pulses and reaches 100% yield in the published run. The [current constructor attempt](packages/facilitated_two_day/session.lo#L90-L98) returns `CalibrationFailed`. Can your program discover the right clock within 36 actions, protect the owner, and decline to invent a pattern for independent random bits?

[Read the challenge, controls and evaluation rules](docs/challenges/01_clock_and_probe_discovery.md) · [Inspect the simulated device](packages/facilitated_two_day/02_shared_organ.lo)

## 3. The machine and its operating system

### How the runtime is organized

A `Unit` owns state and exposes operations. A `Junction` specifies which signals and actions neighboring units can share. A constructor can use this limited view to try a rule in a copy of the simulated world. If the rule passes the checks, the runtime can publish it for other programs to call.

![Four layers of the runtime and possible hosts, from the CLI and browser to future hardware](docs/assets/architecture_and_modules.svg)

The [architecture](ARCHITECTURE.md) separates the kernel, reusable `.lo` modules, constructors, and optional accelerators. A useful test for that boundary is whether a programmer can add a new kind of observer without adding a special instruction to the kernel. Calibration uses existing rules. The echo and edge detectors still have dedicated representations in [the interpreter](crates/lo-ir/src/reactive.rs).

| Operation | What it does | Where it works today |
| --- | --- | --- |
| `mount`, `form_junction` | Load units, expose selected ports and wire signals. | Session |
| `on_signal`, `emit … after` | Respond to an arriving event and schedule a later one. | Unit rules |
| `promise`, `hesitate_if` | Check a commitment at commit time or pause before an action. | Simulated updates and local rules |
| `constructor`, `develop`, isolated trials | Try candidates under a limit on actions and state. | Session, with some builders in Rust |
| `open_bud`, `stage_bud`, `promote_bud` | Prepare related changes and check them together. | Three-act session |
| `pin`, `follow`, `freeze` | Select an implementation revision, resolve an operation by intent, or export code. | Runtime bindings and CLI |
| `lesion_unit`, snapshots, replay | Disable a unit and compare outcomes, or restore state with messages in flight. | Session and kernel tests |
| `prune`, general `grow` and `quote` | Reclaim unused structures and let programs construct and inspect other programs. | Research proposals |

### When does a new connection take effect?

Suppose a message leaves A for B at 0 ms. Its journey takes 10 ms. At 5 ms a local rule removes the connection. At 7 ms another rule creates a connection between the same two endpoints.

**At 10 ms, should B receive the message?** If a reply comes back, which connection should learn from it? A choice about delivery changes both the answer a program computes today and the structure it carries into tomorrow.

| Design question | Present implementation | Research goal |
| --- | --- | --- |
| Asynchronous time | The [CPU interpreter](crates/lo-kernel/src/resident.rs#L752-L769) orders arrivals within a fiber by time, then sequence number. | Let independent regions progress without a shared step. Define which event orders a programmer may rely on. |
| Changing topology | A session can connect units. An [event handler](crates/lo-lang/src/package.rs#L155-L311) can branch and send signals over existing paths. | Allow a local event to create or retire an authorized connection while other work proceeds. |
| Structural memory | A builder can save a selected intermediate signal. | Let local activity and delayed feedback decide which structures survive under a memory limit, without a global backward pass. |
| Programmability | Hand-written and generated modules can call public operations. | Let a newly formed operation participate in the next construction, while preserving the exact behavior promised to existing callers. |

**A proposed test.** Give two programs permission to interact and a fixed memory budget. Let local rules encounter a timing pattern, form a useful new connection, and use its output to build a second operation. A third program must be able to call it. Leave the time and choice of rewiring out of the session script. Compare with fixed connections, ordinary state and conditional branches under the same inputs and budgets. Count storage, messages, delay and the code the third author must supply.

### Who can teach a shared program?

Suppose I let your application use a skill mine learned. **Have I also given it permission to teach the version my application will call tomorrow?**

Pinning a revision fixes the implementation. Its state can still change. A snapshot can preserve a whole earlier world, including pending messages. What if we want to keep sharing the input service while letting two applications acquire different histories?

This is one reason to build an experimental operating system on this machine. A useful first milestone would let a programmer load an application, leave it running, return later, and decide which learned state a new application can use or change. Today's CLI, bindings and snapshots let us investigate parts of that question. A persistent, programmable guest OS remains a goal.

## 4. Eight research directions

The [vision](VISION.md) and [roadmap](ROADMAP.md) describe three connected lines of research. **A** asks how a running system can change while keeping commitments. **B** asks what it can learn locally. **C** asks what a successor can inherit. The machine and language work in **F1–F2** supports all three.

| Research direction | A test worth running | Current evidence or next step |
| --- | --- | --- |
| 1. Developmental biology | Remove a temporary partner at different stages. When does the acquired function survive? | A1 runs in simulation. A2 extends replacement across a system. |
| 2. Online learning without backpropagation | After a tutor leaves, change the goal and measure recovery from local traces. | Tutor detachment runs in a bounded example. B1–B3 remain open. |
| 3. Costs of acquiring programs | Measure probe cost, forgetting and sensitivity as more callers depend on one operation. | A3 and B2 propose controls for dependence and retention. |
| 4. Live software and lab instruments | Replace every component under load while measuring faults and blocked actions. | A1 tests coupled changes. Full turnover and physical deployment remain open. |
| 5. Co-evolution and higher-level units | Let partners compete and reproduce under a resource budget. Test whether pairs persist across generations. | C1 covers one transfer. C2 proposes a population experiment. |
| 6. Automated, readable experiments | Find the clock, export the rule and reject noise controls. | B1 is open for submissions. |
| 7. Repair after interface drift | Detect a partner's changed sign, pause and recalibrate. | A1 runs with a supplied witness. Discovering the witness is open. |
| 8. Local ownership of learned programs | Move a running image between machines and inspect what the next owner inherits. | Snapshots run locally. F2 proposes a browser playground and portable images. |

### Ways to contribute

- **Programming languages and operating systems.** Propose a delivery rule for the 10 ms example. Supply a pair of programs that distinguish it from another rule. Or help move an existing Rust constructor into `.lo`.
- **Biology and development.** Use a case of transient epithelial scaffolding or cortical inheritance to identify an assumption the calibration experiment misses.
- **Physics and complex systems.** Design a control that separates sensitivity caused by shared use from optimized trade-offs, slow drift or thresholded noise.
- **Neuroscience and machine learning.** Test a local eligibility rule with delayed feedback. Try [the clock challenge](docs/challenges/01_clock_and_probe_discovery.md) or connect a detachable tutor via [Python](python/).
- **Artificial life.** Specify a resource budget under which a live partner and an inherited calibration rule have different survival consequences.

A small program, a counterexample or an experimental critique is welcome. Start a [discussion](https://github.com/fswd-fswd/LifeOperator/discussions), [open an issue](https://github.com/fswd-fswd/LifeOperator/issues), use the [interdisciplinary idea template](.github/ISSUE_TEMPLATE/04_interdisciplinary_idea.md), or [email the author](mailto:wenggehua@westlake.edu.cn).

## 5. Background, limits and build

### Where the questions come from

The [annotated reading guide](docs/related_work.md) connects the experiments to several traditions.

- **Development and inheritance** — Beisson and Sonneborn, Knudsen and Brainard, Gerhart and Kirschner, Galenza and colleagues, and Michael Levin.
- **Active learning and continual computation** — Moore, Angluin's `L*`, Drescher, Kawai and Ölveczky, and Sutton's OaK.
- **Physics of adaptation** — Ashby, Carlson and Doyle on highly optimized tolerance, Still and colleagues on prediction, and Stern and colleagues on physical learning.
- **Artificial life** — Hinton and Nowlan, Fontana and Buss, Ludwig and colleagues, Hammerschmidt and colleagues, and BFF.
- **Live systems** — Smalltalk images, Erlang/BEAM, Chandy and Lamport snapshots, EROS, TxOS, Theseus, Syndicate and HVM2.

### What the evidence covers

Construction in these experiments is scheduled. Humans chose the sensor and action vocabulary, the candidate families and the Day 1 retention policy. A successful rule demonstrates that a particular construction works under those conditions. Learning which signals to keep and discovering new probes under a finite budget are open questions.

An untroubled worker uses zero exploratory probes in the [two-day test](viz/traces/00_flagship_emergence.json). The [separate rule-tutor experiment](viz/traces/01_living_tools.json) records one call during construction, zero routine calls after detachment and one recovery call after a shift. This tests the handoff protocol. Whether a slower teacher such as an LLM can usefully intervene only on difficult cases is a separate question.

The simulator can roll back internal state. An irreversible external action needs a check before output. First-order derivative tests also have limits. At `v = 0` they miss the effect of changing `v` in `Y = u + v²`. In the coupled gain example a smooth path exists even though the first single-component update fails. The [explicit limits and simpler baselines](docs/non_claims.md) cover these cases, including where a fixed adapter is cheaper.

### Build and extend

```bash
cargo test --workspace
cargo run -p lo-evolve --example three_author_inheritance
```

For the optional [Python tutor example](python/examples/custom_python_tutor.py), use a Python environment with pip and build the native library first.

```bash
cargo build --release -p lo-ffi
python3 -m pip install ./python
python3 python/examples/custom_python_tutor.py
```

[Contributing](CONTRIBUTING.md) · [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE) · DCO 1.1 sign-off for code contributions
