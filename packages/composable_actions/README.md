# Composing observed actions

Can a second program use the result of an earlier computation from a different starting point? This package constructs a finite table in ordinary `.lo`, sends it as a value, and checks what survives when its producer stops.

## Run and take the result away

Run these commands from the repository root.

```sh
cargo run --release --locked -p lo-cli -- live packages/composable_actions output count required possible samples
```

Try the following lines.

```text
:call apply 2
:call need 5
:quit
```

In the [session](session.lo), the client receives two computed operations after the original worker and recorder have stopped. The client composes the operations in arrival order. A third author imports only the resulting `program` and runs it backwards. The commands above map 2 to 5, then find that 2 is the unique input for 5. Check `count` or `possible` before using a scalar answer. Zero is a valid output.

To write a different program, enter these lines before quitting. This restores the point before the first transfer, with the worker and recorder still inactive. Reversing delivery order changes the result for input 0 from 7 to 5. The later author has yet to mount at this checkpoint.

```text
rollback compose
:call build 4
:call send 0
:call build 1
:call send 0
:call apply 0
```

To run just the client, export its current data and code.

```sh
cargo run --release --locked -p lo-cli -- freeze packages/composable_actions Client --out target/client.lo
```

Save the following in `target/standalone.lo` beside that file, then run
`cargo run --release --locked -p lo-cli -- live target/standalone.lo output count`.

```text
session standalone {
  mount "client.lo" using []
  invoke_act apply by root arg = 2
  assert_cell_eq(output, 5)
}
```

## Where the table comes from

The [worker](frame.lo) rotates or reflects a frame. The [recorder](record.lo) watches the two public cells `last_pulse` and `applied`. The producer writes the sign first and then the resulting reading once per event. This protocol assumes serialized signed events. The session deliberately exercises all transitions in a continuous walk.

For a chosen start a, the [builder](rebase.lo) initializes a relation L with the pair (origin, a). Each pair (p, b) means a common sequence of signs can take the two starts to p and b. For each sign with observed relation E, the guest adds

```text
then(then(inverse(E), L), E)
```

It repeats until no new pair appears. This computes all synchronized paths on the observed graph. If two paths reach the same p and different b, knowing p alone cannot select the answer. Inspect `evidence` for the alternatives. The guest requires both signs to have a unique successor at every observed state, plus a unique translated result for every such state. Only then does it publish `action`. The [sender](send.lo) transfers that value by delayed signal. The [client](client.lo) has no imports.

The guest chooses the observations, the meaning of composition, and when to refuse. The interpreter has no special rule for histories, navigation, or rotations. Coverage refers to a captured graph. Hidden state, later changes and unobserved events can invalidate its predictions. A table computes readings and cannot reproduce external effects. Large graphs can exceed the per-value limit even when the input tables fit.

## A changing neighbor

```sh
cargo run --release --locked -p lo-cli -- live packages/composable_actions/navigator.lo visits alternatives program conflict possible required
```

The [second session](navigator.lo) runs the existing Navigator and neighbor unchanged. A positive pulse at 43 has produced both 57 and 86. The builder refuses a complete action. After the neighbor and Navigator stop, a [late author](partial.lo) removes ambiguous inputs from each sign and composes one negative pulse with one positive pulse. A [separate client](inverse.lo) can ask `:call need 157` for a known starting point, or `:call need 86` to see a missing answer. The table describes recorded cases only.

## Relation expressions

| Expression | Result |
| --- | --- |
| `links()`, `links(1, 2, 1, 3)` | Empty relation or literal pairs of signed 64-bit integers |
| `link(x, y)` | One pair computed from two exact integers |
| `union(a, b)`, `without(a, b)` | Set union and difference of pairs |
| `then(a, b)` | All paths through a first, then b |
| `inverse(a)` | Reverse every pair, retaining all alternatives |
| `choices(a, x)` | Number of distinct observed outputs for x |
| `lookup(a, x)` | Unique output, with an error on a missing or ambiguous answer |

The [value implementation](../../crates/lo-core/src/relation.rs) bounds each relation, including intermediate results, at 1,024 distinct pairs. Evaluation counts visited pairs in addition to expression nodes. This is a work counter, not a byte or time estimate.

`cargo test --locked -p lo-lang --test composable_actions -- --nocapture` checks portability, in-flight snapshot recovery, exact keys, refusal and quotas. The [independent test](../../crates/lo-lang/tests/composable_actions.rs) enumerates all transformations of each reachable three-state system with two total inputs and compares the entire result with the guest's relation for every starting point.
