# Finding a computation that still runs

An earlier program learned how to act. A client written later can try
its own code against public receivers, then make a fresh call through
the selected binding. Two independent questions motivate this change.

- Which receiver can report an orientation after the partner changes?
  Run `cargo run --locked -p lo-cli -- run packages/live_clients`.
- Which receiver can take a device to an input of an operation that a
  different author has just constructed? In a full clone with Python
  3.9+, Cargo and Git, run `python tools/replay_handoff.py --live-client`.

## Write a client

The [meter](polarity.lo) knows one local name, `sense`. Its [session](session.lo)
places the following request after an older program has calibrated a reader.

```text
mount "polarity.lo" find [sense:Relay] try measure(0) advance_ms 100 where response == 1 and count == 1
```

The loader tries the new client's own action in two copies for each
eligible public input. In one copy the candidate receiver handles messages
as usual. In the other, only that receiver's body is empty. Its address,
delivery policy and captured values remain in place. The predicate must
hold with the receiver and fail without its behavior. A condition that
holds in both copies gives no evidence for that binding.

If exactly one binding qualifies, the loader installs the new client in
its **initial** state and discards the trial copies. The first real
measurement happens after the partner changes orientation. Try changing
the condition to `count == 1` to see why any reply is insufficient.

## Run on the suspended machine

Start with the [interactive handoff](../late_observers/README.md#open-an-older-machine)
and follow the commands through the second `:call choose 57`. The reader
now holds an operation with two observed pairs, 57 to 157 and 64 to 57.
The [new client](position.lo) asks for an **input** that would give the
requested output. It asks a live service to take the device to that input.
It checks the reply and counts how many contacts the new recorder saw.

```text
:load packages/live_clients/connect.lo
:watch current destination arrived traveled visits experiments debits
:call position 157
advance_ms 10000
:call retract 0
:call position 57
advance_ms 10000
:call offer 512
:call position 57
advance_ms 10000
```

The [binding request](connect.lo) knows the reader's `current` operation
and recorder's `samples` count. The older service name is absent.
The trial uses 57. The first real request uses 157. A service that echoes
the destination can satisfy `arrived == 1`. Adding `traveled > 0` requires
evidence from the recorder. Withdrawal prevents the next trip. Restoring
support enables it. The [terminal checks](steps.txt) verify both actual
positions, the number of contacts and that the original charge stays at one.

### What did the older computation contribute?

For a paired comparison, insert
`:load packages/live_clients/disconnect_facts.lo` immediately after
`:load packages/live_clients/connect.lo`. This [operator-only control](disconnect_facts.lo)
uses the private name of the learned chain **after** the client is bound.
It breaks that link on the test path and restores the checkpoint before
the first real request. The client has no such access in its source.

The [test](../../crates/lo-lang/tests/live_clients.rs) checks the same
destination, 57, from the same cut. With the chain accessible, the device
makes five contacts and the experiment counter stays at nine. With its
head disconnected it makes eight contacts and the counter reaches fifteen.
These are counts for one deterministic execution. They exclude the cost
of discovering the binding. Both executions reach the destination.

## Let a later client measure a different effect

Open `cargo run --locked -p lo-cli -- live packages/learned_probes/workbench.lo visits`.
Enter each line as one statement. The optional `measure Gauge` clause asks
the first search to install a new observer alongside the client.

```text
mount "../live_clients/polarity.lo" find [sense:Relay] try measure(21) advance_ms 10000 measure Gauge where response == 1 and count == 1
:watch Gauge_1 visits contradictions
:call submit 157
advance_ms 10000
mount "../live_clients/courier.lo" using [Gauge_1] find [route:Relay] try move(57) advance_ms 10000 where reached == 1 and span > 0
:watch Gauge_1 applied span visits
:call move 64
advance_ms 10000
```

The first client selects a sign reader. A different candidate moves the
device during its trial. That effect makes `at` useful to observe. The
new counter starts at zero. The original job changes the navigation
policy and raises the counter to ten. The [courier](courier.lo) now
requires both a matching reply and fresh activity during its request.
Its real trip ends at 64 with four more signals. Freezing just the
counter at ten makes the later search fail.

For each candidate, count ordinary `on_signal` deliveries on visible
public data cells in both copies and subtract the silent counts.
Include rejected candidates. Drop a column only if every pair of
distinct rows remains distinct, checking in reverse cell ID order.
Install fresh counters on the surviving inputs in cell ID order.
The diagnostic `counters` map describes the wiring. Trial rows are
discarded. The counters are ordinary units' cells in the snapshot.

The projection is irredundant on this batch. A formerly redundant
signal may matter tomorrow. Counts ignore payloads and ordering, and
can include unrelated traffic. Every later search still tests its own
criterion. Measurement costs temporary counters in the trial copies,
accepts at most 128 visible data inputs and uses the normal cell quota.
With no observed contrast the requested installation fails atomically.
Omit `measure Gauge` to keep the original binding behavior.

## Scope and failure behavior

- Discovery considers one new `Relay` role at a time. Optional `using`
  names must already be known. Eligible candidates are visible public
  cells of active units carrying a currently allocated address in this
  fiber. Two aliases can cause ambiguity. Revoked addresses and private
  cells cannot be selected. A binding follows the selected cell.
- Start with an empty pending queue. While work remains in flight, a
  [late observer](../late_observers/README.md) can join without draining
  it. This active search runs only after the queue empties.
- The budget is 64 candidate pairs with a requested advance of at most
  60,000 simulated milliseconds each. The ordinary action can itself
  advance time. The budget does not bound wall time, memory or internal
  work. Each pair requires machine copies and execution outside the
  original meter. Use trusted programs in a self-contained simulation.
- No match, ambiguity, errors in either execution or an exhausted budget
  abort installation. Only current public data outputs of the new client
  can be tested. The client supplies the experiment and criterion. This
  does not infer the goal, prove equivalence, guarantee safe future calls
  or automatically replace an endpoint that later changes.
- The tests rename old publications, clear the event log and checkpoints,
  zero fading envelopes and retain only the newest sample of each cell
  before finding a receiver. The machine keeps the learned state and
  live receivers. In the longer example the new recorder has already
  constructed its finite operation from earlier writes. The orientation
  example needs no recorder at any point.

Run `cargo test --locked -p lo-lang --test live_clients` and
`cargo test --locked -p lo-cli --test live_handoff` to check both paths.
