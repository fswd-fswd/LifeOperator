# Building a callable route during execution

A program arriving late gets one address, `menu`. Ask it for effect `157`. At first the call returns the miss value `0` without touching a neighbor. Introduce another neighbor and ask again, using the **same address**. Watch the neighbor's public `applied` value and its `visits` counter as well as the caller's receipt. The counters distinguish a new actuation from returning a cached answer.

## Keep one machine running

Run this command from the repository root.

```sh
cargo run --release --locked -p lo-cli -- live packages/runtime_relays/workbench.lo learned received applied visits
```

Enter the following lines individually. The workbench has already captured a checkpoint called `start`.

```text
:call request 157
:call encounter 13
:call orient -1
:call request 157
:call request 21
rollback start
:call request 157
:quit
```

The initial neighbors have private tags 4 and 7. The first request misses. The new neighbor offers an address. The program tries both signed inputs and adds two branches. The partner then changes orientation. The second request reaches the new neighbor, and the next request exercises an old branch. Rolling back removes the new neighbor and its routes. The final request misses again.

`lifeop live` accepts ordinary session statements, one line at a time. Use `:cells` for all public cells, `:acts` for actions, and `:call name n` for `invoke_act name by root arg = n` with an integer argument. Relative paths use the session directory. A pipe stops on the first error. Interactive mode reports errors and stays open. An erroneous line can have partial effects. Use `checkpoint here` and `rollback here` for a deliberate cut, or `save_snapshot "state.snap.json"` and `cold_restore "state.snap.json"` for a saved space.

## What the guest constructs

1. [Partner](01_partner.lo) publishes two endpoints. A pulse of sign `d` produces either the hidden orientation `k` or the product `k*d`. A drive `x` returns `k*x`.
2. [Builder](02_builder.lo) sends two different pulses and waits for both replies. Equal replies allow direct forwarding. Different replies lead it to retain the sign at dispatch separately for each request. Multiplying the returning echo by that captured sign gives the hidden orientation while the local phase continues to change. The two hypotheses and the correction formula are authored here.
3. [Controller](03_controller.lo) imports only `reader` and `drive_port`. It uses the measured orientation to drive a requested sign. [Client](04_client.lo) imports only `command`. Its two outstanding requests reuse a variable for replies and can finish in either order.
4. [Catalog](05_catalog.lo) uses that command as a probe. Each [neighbor](06_neighbors.lo) hands over an anonymous address. Each observed effect adds a new handler capturing the effect, the command, the setting, the neighbor and the previous head. Insertion reads the head at reply time, so overlapping trials preserve earlier insertions. On a hit the handler runs the command and the neighbor again. A miss follows the previous address. [User](07_user.lo) holds one `menu` address throughout, including later insertions. The stable menu reads the current head on each call.

The guest supplies the trial policy, equality test and linked lookup strategy. Execution supplies the addresses, observed keys, number and order of entries. The language runtime has no sign, discovery or lookup instruction. The host supplies contacts and test requests. No training oracle chooses a successful schedule.

## Language and lifetime

```text
form pending once (at_send = phase, client = reply) {
  post client(arg * at_send) after 1ms
}
post wire(phase) reply pending after 1ms
```

- `form cell (name = expression, ...) { ... }` allocates a receiver in the current fiber and publishes its address in a cell owned by the defining unit. Captures are taken by value before publication. Ordinary cell reads in the body use current state. Capturing the previous cell value allows a newly formed branch to call its predecessor. Nested receivers explicitly capture any parent values they need.
- `post destination(payload) reply return_address after 1ms` pins the destination and optional return address at send time. Delivery uses the normal time and sequence queue. Delays must be positive. A receiver sees `arg` and `reply`, with an absent reply represented by `Unbound`. Republishing a cell does not redirect in-flight posts.
- `once` consumes the receiver before executing its first accepted message. `retire address` removes a receiver owned by the executing unit. Already queued deliveries to a missing or inactive receiver count as stale. A fresh post to a missing address is an error. Replacing a published address leaves the old instance alive until consumption or explicit retirement. Use a space snapshot for live addresses. A standalone unit source file cannot preserve them.
- `mount "07_user.lo" using [menu]` exposes just the named public cells as imports and starts with empty named act and observation tables. This checks source dependencies. It provides no isolation from a privileged host. Ordinary mounts retain the existing namespace behavior.

## Reproduce and challenge the claims

```sh
cargo run --release --locked -p lo-cli -- run packages/runtime_relays
cargo run --release --locked -p lo-cli -- run packages/runtime_relays/encounters.lo
cargo test -p lo-lang --test runtime_relays
cargo test -p lo-cli --test live
cargo run --release --locked -p lo-cli --example relay_audit -- packages/runtime_relays
```

The [audit](../../crates/lo-cli/examples/relay_audit.rs) prints JSON. It enumerates two response delays independently from 2, 3 and 8 ms, both calibration and operating orientations, both initial goals and all subsets of five phase changes. Each case starts from its calibrated checkpoint. The three controls change one expression in the coupled guest. They use the current phase, the raw echo or the training sign. Every comparison retains the same reply wiring and checks that both requests completed. The first counterexample for each control is included.

The [integration tests](../../crates/lo-lang/tests/runtime_relays.rs) also substitute another private response law, change the number of contacts, restart from a snapshot with two echoes in flight, and check ownership, quotas, scoped loading, failed reads, retirement and repeated use. The [console test](../../crates/lo-cli/tests/live.rs) drives the real binary.

### Limits

- Calibration assumes a stable sign across its two samples. The sign must also stay constant from each measurement through its corresponding drive. Delivery is reliable in this simulation. A finite timing grid cannot certify all asynchronous executions.
- Each new encounter in this package retains one endpoint and two branches. Lookup is linear, duplicate keys favor the newest completed observation, and `0` is reserved for a miss. There is no automatic removal, lifetime inference or adaptation to a neighbor whose own response law changes after sampling.
- The initial implementation uses the fiber's `max_junction_state_allocs` limit for live receivers and checks queue length against `max_cells` on post. Existing action draining is bounded to 64 waves. Watch `pending` in a live session. The runtime has no automatic retry, deadlock detection or guarantee of progress for arbitrary programs. An unconsumed one-shot can occupy a slot indefinitely.
- These are simulator-level endpoints with immutable captures and shared unit cells. The demo measures a change in callable routes for a particular user. It establishes no general increase in computational power, autonomous invention of the trial policy, or hardware speedup.
