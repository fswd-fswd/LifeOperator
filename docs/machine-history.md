# Follow the machine as it changes

[Home](../README.md) · [Pull requests](https://github.com/fswd-fswd/LifeOperator/pulls?q=is%3Apr+sort%3Acreated-desc) · [How to contribute](../CONTRIBUTING.md)

**How much of yesterday's work can another programmer use today?**
Follow one change at a time. The milestones below identify the source
tree, the guest that exercises it and a way to challenge the result.
Run commands from the repository root. A proposal describes a candidate
design. Runnable entries link to code that has landed.

### Carry work across versions

Run `python tools/replay_handoff.py` in a full clone with Cargo. A pinned
[earlier interpreter](https://github.com/fswd-fswd/LifeOperator/tree/91a99e5a6f14955f939591981af657a9b378bfc4)
saves a call with a reply still pending. The current interpreter opens that
image. Only then does a [new guest](../packages/late_observers/join.lo)
choose inputs. A [second guest](../packages/late_observers/handoff.lo) uses
the resulting operation with the shared field. Try the
[interactive handoff](../packages/late_observers/README.md#open-an-older-machine)
to change the later program. The replay table below still describes the
four pinned interpreters from the original series.

Continue with [finding a live computation](../packages/live_clients/README.md).
The new client tests public receivers in isolated copies and invokes the
selected one on the running machine. A separate comparison disconnects
the learned route after binding to measure the work it saves on one trip.

### Read the record before building

[Review sequence](https://github.com/fswd-fswd/LifeOperator/pull/5) · [Replay results](machine-history.json) · [Reproduce them](#reproduce-the-history)

Four interpreters, five reviews including the design. Step 2 changes
only a guest, its tests and documentation. The last two interpreter
boundaries were reconstructed from local work for review. These commits
give reproducible code boundaries, not dates of discovery.

| Interpreter | Guests completed | Syntax refusals | First question to try |
| --- | ---: | ---: | --- |
| [Starting point](#starting-point) | 4 | 8 | What remains when the reference leaves? |
| [Receivers](#1-give-a-reply-somewhere-to-return) | 7 | 5 | Can a [later guest](#2-resume-a-paid-call-after-a-broken-prediction) run unchanged here? |
| [Values](#3-take-an-operation-away-from-its-producer) | 9 | 3 | What travels without the producer? |
| [Fields](#4-withdraw-support-while-other-callers-keep-working) | 12 | 0 | Which readers notice an edit? |

The same twelve guests were chosen from the fields revision. Each has
one first successful run. The twenty subsequent runs agreed with those
baselines on final public cells. Linux and Windows agreed on the 48
records and the exported client. This is a compatibility record for
these programs. The counts do not measure computational power.

## Starting point

[Calibration and handoff at 98940b3](https://github.com/fswd-fswd/LifeOperator/tree/98940b3f5350f60f58460359ba9547ec9cac3af7)
includes a [temporary reference](../packages/copresence_three_act/session.lo)
and a [second day's use](../packages/facilitated_two_day/session.lo).
The tagged preview predates the calibration package. Use the Git revision
to identify a build. The version printed by the CLI can span several changes.

```sh
cargo run --release --locked -p lo-cli -- run packages/copresence_three_act
cargo run --release --locked -p lo-cli -- run packages/facilitated_two_day
```

The session supplies the encounters. The constructor supplies a search
policy. Try changing the partner or taking away the reference before
assuming a learned action is portable.

## 1. Give a reply somewhere to return

[Source at 1803f03](https://github.com/fswd-fswd/LifeOperator/tree/1803f03c37e2eeb00bbce544986812475128d8e9) · [Design](../rfcs/0006-runtime-relays.md) · [Run it interactively](../packages/runtime_relays/README.md) · [Tests](../crates/lo-lang/tests/runtime_relays.rs)

A client sends two requests. While they are in flight the unit reuses the
same cell. Does the second reply belong to the second request or to the
last address written? [The builder](../packages/runtime_relays/02_builder.lo)
captures the relevant state in a new receiver. Queued posts retain the
identity of that instance.

```sh
cargo run --release --locked -p lo-cli -- run packages/runtime_relays
cargo run --release --locked -p lo-cli -- run packages/runtime_relays/encounters.lo
cargo test --locked -p lo-lang --test runtime_relays
```

Check the first and second answers separately when the second request
finishes first. Using the current phase instead of the captured one can
corrupt a completed call. Another guest builds new routes under one menu
address. The guest author still supplies the trials, and a cached route
can become wrong if a partner changes its response.

## 2. Resume a paid call after a broken prediction

[Guest at 91a99e5](https://github.com/fswd-fswd/LifeOperator/tree/91a99e5a6f14955f939591981af657a9b378bfc4/packages/learned_probes) · [Implementation delta](https://github.com/fswd-fswd/LifeOperator/compare/1803f03c37e2eeb00bbce544986812475128d8e9...91a99e5a6f14955f939591981af657a9b378bfc4) · [Walkthrough](../packages/learned_probes/README.md) · [Tests](../crates/lo-cli/tests/learned_probes.rs)

A [client](../packages/learned_probes/client.lo) has already spent a ticket.
A neighbor changes its reply. The guest builds a probe from observations,
abandons the contradicted plan and keeps the original continuation. Check
both effects and debits. A parked call counts as unresolved.

```sh
cargo run --release --locked -p lo-cli -- run packages/learned_probes
cargo test --release --locked -p lo-cli --test learned_probes -- --nocapture
```

The implementation changes guest code, a test and documentation only.
To challenge that boundary, build the preceding interpreter outside this
checkout, then give it the later program by absolute path.

```sh
git worktree add --detach ../lo-receiver 1803f03c37e2eeb00bbce544986812475128d8e9
cargo run --release --locked --manifest-path ../lo-receiver/Cargo.toml -p lo-cli -- run "$PWD/packages/learned_probes"
```

The author sets the search order, memory bound, equality test and goal.
Try the paired cases that agree until a late observation, then remove
multi-step probing or refinement. No part of this experiment establishes
recovery from arbitrary hidden state or from irreversible external effects.

## 3. Take an operation away from its producer

[Source at 12b8c17](https://github.com/fswd-fswd/LifeOperator/tree/12b8c1700a0caa4a2bb89072bb7281ed51fa6684) · [Design](../rfcs/0007-relation-values.md) · [Walkthrough](../packages/composable_actions/README.md) · [Tests](../crates/lo-lang/tests/composable_actions.rs)

What can another author run when the sender has stopped? A recorder builds
finite tables from signed actions. An independent [client](../packages/composable_actions/client.lo)
can compose two results, reject ambiguous reads and keep the value across
a remount. Reversing delivery order can change the program.

```sh
cargo run --release --locked -p lo-cli -- run packages/composable_actions
cargo run --release --locked -p lo-cli -- run packages/composable_actions/navigator.lo
cargo test --locked -p lo-lang --test composable_actions -- --nocapture
```

The [ordinary guest](../packages/composable_actions/rebase.lo) follows
pairs of walks under equal inputs. Its test independently enumerates
entire transformations. Keep the refused answers as well as the successes.
An observed table cannot repeat a physical effect or track an evolving
producer on its own.

## 4. Withdraw support while other callers keep working

[Source at 805fa06](https://github.com/fswd-fswd/LifeOperator/tree/805fa066da7aba5e5fd3af4dd20979f0d55c8971) · [Design](../rfcs/0008-active-relations.md) · [Interactive guide](../packages/active_relations/README.md) · [Tests](../crates/lo-lang/tests/active_relations.rs)

A copy, a reader bound to one label and a reader looking for a given
effect face the same edit. Which ones should change? In a shared field a
derived triple can itself authorize composition. Each edit reaches a
fixed point inside one fiber. Readers get delayed notifications.

```sh
cargo run --release --locked -p lo-cli -- run packages/active_relations
cargo run --release --locked -p lo-cli -- run packages/active_relations/cycles.lo
cargo run --release --locked -p lo-cli -- run packages/active_relations/navigator.lo
cargo test --locked -p lo-lang --test active_relations identical_public_results
```

Try a [late read under two numbering conventions](../packages/active_relations/README.md#local-names).
The original call can finish with identical public cells and the next
caller can still observe different answers. The comparison with the
earlier guest checks synchronized walks. It does not establish that a
caller can discover a convention without evidence.

## 5. Join a computation after it started

[Run and compare both arrivals](../packages/late_observers/README.md) · [Implementation](../crates/lo-lang/src/adopt.rs) · [Tests](../crates/lo-lang/tests/late_observers.rs)

The same observer can start from the public evidence still present in a
running fiber and then receive new signals. Try installing the recorder
while a response is pending. Check what another author can build from
its results and whether the caller pays twice. The original four-version
replay below stays pinned, so this new work has its own checks.

## 6. Find inputs by trying a new program

[Reader guide](../packages/late_observers/README.md#when-the-earlier-author-chose-different-names) · [Second workload](../packages/late_observers/recover.lo) · [Tests](../crates/lo-lang/tests/discover.rs)

A new author can describe input roles and a condition on the observer's
own results. An isolated search tries eligible bindings inside each
active provider. Follow a reader that lost an operation entirely.
Two candidates fit until an actual change separates them.

## Reproduce the history

Use a full Git clone with the linked revisions, Python 3.9 or later, Git
and Cargo. The [replay tool](../tools/replay_history.py) extracts the
pinned source trees and compiles four interpreters in separate temporary
directories. Allow space for four debug builds. Dependencies come from
the corresponding lockfiles. The working tree stays in place.

```sh
cargo build --locked -p lo-cli
python3 tools/replay_history.py --candidate target/debug/lifeop --output history.json
```

On Windows use `python` and `target/debug/lifeop.exe`. With a custom
Cargo target directory, pass the actual path of the executable. Omit
`--candidate` to compare just the pinned revisions. Choose a new output
filename for each report.

To compare a fresh report with the [checked-in results](machine-history.json),
omit `--candidate` and run the following from the repository root.

```sh
python3 tools/replay_history.py --output pinned.json
git diff --no-index --ignore-space-at-eol docs/machine-history.json pinned.json
```

All interpreters see the same guests from the fields revision. The tool
checks earlier syntax refusals separately from successful runs. It
compares the final public cell values with those of the first compatible
interpreter. An old parser rejecting new syntax says nothing about what
an equivalent program could express. The final check takes a Client
exported by the fields interpreter and runs it on the values interpreter
without the original producer. This transfers a finite operation. It
cannot move the dependencies that keep a live view current.

## Design questions

- [0006](../rfcs/0006-runtime-relays.md) asks which instance should receive a late reply.
- [0007](../rfcs/0007-relation-values.md) asks which observations survive the departure of their writer.
- [0008](../rfcs/0008-active-relations.md) asks how a live result loses or retains support when several writers change it.

## Bring a counterexample

An old program that behaves differently on two revisions is especially
useful. Include the revision, program, command, expected effect and the
first event where the outcomes differ. Keep the original workload when
you reduce it to a small test. A final answer alone can hide a repeated
effect, a lost request or a change in what the next caller can do.
