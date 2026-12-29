# Follow the machine as it changes

[Home](../README.md) · [Pull requests](https://github.com/fswd-fswd/LifeOperator/pulls?q=is%3Apr+sort%3Acreated-desc) · [How to contribute](../CONTRIBUTING.md)

**How much of yesterday's work can another programmer use today?**
Follow one change at a time. The milestones below identify the source
tree, the guest that exercises it and a way to challenge the result.
Run commands from the repository root. A proposal describes a candidate
design. Runnable entries link to code that has landed.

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
