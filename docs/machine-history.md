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
