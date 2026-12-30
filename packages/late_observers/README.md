# Joining work already in progress

A reader written after the first eleven contacts needs evidence on both sides
of its arrival. Try the [unchanged recorder](../composable_actions/record.lo)
and the [later composition](../composable_actions/partial.lo).

```sh
cargo run --locked -p lo-cli -- run packages/late_observers
cargo test --locked -p lo-lang --test late_observers
```

[The session](session.lo) starts from the same work as the
[probe workbench](../learned_probes/workbench.lo). To choose the moment of
arrival interactively, start here.

```sh
cargo run --locked -p lo-cli -- live packages/learned_probes/workbench.lo
```

```text
:call submit 157
advance_ms 140
advance_ms 250
checkpoint cut
adopt "../composable_actions/record.lo" using [applied, last_pulse] init begin
advance_ms 10000
mount "../composable_actions/partial.lo" using [states, positive, negative]
invoke_act extract by analyst arg = 0
```

Look at `samples`, `debits`, `alternatives` and `program`. Now enter
`rollback cut`, replace the adopt line with the two statements below and
repeat the final three lines.

```text
mount "../composable_actions/record.lo" using [applied, last_pulse]
invoke_act begin by historian arg = 0
```

Both runs complete the original call. With a forward-only listener the
second author can still build 57 to 157. The other pair needs a negative
move from 64 to 57 after the cut and a positive move from 57 to 57 before it.
The earlier conflicting outcomes at 43 also disappear from the late sample.

## What crosses the cut

`adopt "reader.lo" using [input, ...] init action` installs a new observer.
The optional initializer runs with argument zero on the initial input values.
Each later retained direct write is delivered as a signal in fiber epoch
order, including equal writes and writes in the same tick. Only the observer
runs in a fresh isolated space. Its resulting local values, including private
state, initialize an ordinary live unit with the same rules. No old supplier
or queued action runs during this step. This costs computation and storage
in the host. The live fiber's meter does not account for the separate trial.

The reader can use cells, private cells, local actions and `on_signal`
on imports. Its rules can branch and assign its own cells. Lagged reads,
scheduled effects, calls, internal triggers and handles are excluded. It
cannot obtain an old relay by reading an address from a trace. Ordinary
live signal semantics apply afterwards. Direct host injections and owner
edits can leave samples without firing a live listener. This construction
models the retained writes as input, with no general equivalence claim for
silent writes, arbitrary scheduling, or signals with side effects.

Inputs must be observable public direct writes with an initialization
phase before updates. A full ring could already have lost samples.
Adoption refuses full or windowed rings, invalid ordering, sealed inputs
and nonportable values. No event log is needed. Using a trusted snapshot
and eligible inputs is assumed. This is neither an authorization sandbox
nor a permanent archive.

The [tests](../../crates/lo-lang/tests/late_observers.rs) include a
second application. [Changes](changes.lo) arrives after an operation
has disappeared in the [shared field](../active_relations/session.lo).
It recovers the gained and lost pairs of a reader's public view and keeps
following edits. Its evidence consists of delivered views. Intermediate
edits that coalesced before delivery remain unobserved.

## When the earlier author chose different names

At the same cut in the probe workbench, replace the adopt statement with
this one. It is one line of a session, also accepted in `lifeop live`.

```text
adopt "../composable_actions/record.lo" find [applied:Int, last_pulse:Int in [-1,1]] init begin where without(then(inverse(positive),positive),states) != links()
```

Here `applied` and `last_pulse` name roles in the recorder. The search never
compares them to names on the provider. The later author wants a signed
input and evidence that some positive move gave different answers at
the same reading. The predicate uses the recorder's public results. Two
destinations that share a predecessor form a pair in the composition
of the inverse with the original relation. Removing the identity leaves
the disagreements. The author supplies this question. The search does
not have an instruction for probes, moves or disagreements.

Remove `in [-1,1]` and try again after rolling back. Several bindings
fit the weaker question. No speculative observer enters the machine.
The [tests](../../crates/lo-lang/tests/discover.rs) also rename the old
unit and its public cells, delete the audit log, and save and restore
the newly bound computation.

### Find a missing operation after its authors have moved on

```sh
cargo run --locked -p lo-cli -- live packages/late_observers/recover.lo
```

In [this session](recover.lo) nobody kept an independent copy before a
withdrawal. One reader follows a particular label. Another can change
labels. Ask for a view that lost everything it gained. The following
lines let you try the same request before and after a replacement.
Enter the lines interactively, since the first adoption should refuse.

```text
rollback two_possible
adopt "changes.lo" find [current:Relation] init seed where missing != links() and missing == gained
invoke_act supply by third arg = 845
adopt "changes.lo" find [current:Relation] init seed where missing != links() and missing == gained
```

Both views first qualify. When the replacement appears the adaptive
reader gets the result back, leaving one qualifying view. The session
uses the lost pairs to program the older independent Client. A later
edit changes the live view while the detached client still computes
the previous answer. Never interpret an old pair as a valid live
permission or evidence that an external action can be repeated.

### Search contract

- Supply one to eight distinct role names with types `Int`, `Bool`,
  `Text`, `Float` or `Relation`. All retained samples must have that
  type. Optional `in [...]` requires at least one update and checks every
  update after initialization. This filter concerns past observations.
  It cannot constrain future signals.
- Look within each active unit's visible, public, unsealed data cells
  in this fiber. Full and windowed traces are unavailable. Roles use
  distinct cells of one provider. The loader filters per role, then
  extends the smallest candidate set first, with a total limit of
  4,096 attempted extensions. This is a bounded combinatorial search.
  An exhausted budget, malformed trial or tie aborts publication.
- Run the new observer in isolation for each surviving binding. The
  `where` clause can combine conditions with `and`, reading only the
  observer's current public output. Exactly one eligible binding must
  pass. A unique fit says nothing about hidden alternatives, discarded
  evidence, or whether the question captured the author's intent.
- The selected unit is a normal, fixed live binding. Inspect the
  `discoveries` field of a run report or the join line in the terminal
  for its wiring. There is no continuing search or automatic rewiring.
