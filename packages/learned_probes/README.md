# Building a probe from a broken prediction

A neighbor changes its response after use. It never announces the change. An outstanding call has already consumed a ticket and computed a subtotal. Can the caller get its result without buying another ticket?

The implementation runs on the unmodified interpreter from `1803f03`. [Navigator](navigator.lo) is an ordinary guest with a single import, `command`. Its observations are the initial reading, a contact address and the real effects of its own signed pulses. It cannot read the neighbor's source, transition law, counter, mask or current hidden state. The returned values are observations, with no correctness labels.

## Watch the same call through a change

Run from the repository root.

```sh
cargo run --release --locked -p lo-cli -- run packages/learned_probes
cargo run --release --locked -p lo-cli -- live packages/learned_probes/workbench.lo at last_wrong instead discarded last_word tail debits completed result experiments visits
```

Enter the following commands in the live process.

```text
:call submit 157
advance_ms 140
advance_ms 250
save_snapshot "inflight.snap.json"
advance_ms 10000
:call submit 157
advance_ms 10000
:quit
```

The time steps expose intermediate states on this particular simulation. A single long advance produces the same outcome. An action automatically drains at most 64 waves, so a long computation may still be running when the prompt returns.

- The [workbench](workbench.lo) reuses the previous package's [reader](../runtime_relays/02_builder.lo), [controller](../runtime_relays/03_controller.lo) and [first user](../runtime_relays/07_user.lo). The first user asks for 157. Exploration records what the neighbor actually does. A [later client](client.lo) imports only `menu`, holds its address, and asks for 21 followed by the selected goal. It debits the ticket after the first effect and captures `21 * 1000 + ticket` in a one-use continuation.
- The [neighbor](neighbor.lo) responds differently on the second positive input at 43. An old prediction of 57 yields 86. Two remaining instructions are consumed without issuing their effects. The continuation in `tail` stays live.
- During the search the machine learns 86 to 64 and 64 to 43. It now has a way to ask what the negative input would do at 64. At 43 it constructs a three-instruction probe, positive, positive, negative. Its last response is 57. Earlier experience supplies the remaining route from 57 through 95 to 157. The user receives 21158 on the first ticket. The next call returns 21159 without adding exploratory programs.
- `last_word` is a diagnostic with 1 for positive and 2 for negative. The guest never executes this display number. It executes a chain of receivers, each with its own expectation and remaining address. Inspect `experiments` to tell whether another question was built.

Open the workbench again, enter `cold_restore "inflight.snap.json"` and then `advance_ms 10000` to resume the first call. The snapshot stores the scheduled events and receivers. The old ticket is consumed only once in each history. Rollback of a simulation cannot undo an external physical effect.

## When the reading stays the same

```sh
cargo run --release --locked -p lo-cli -- live packages/learned_probes/masked.lo at memory_bits packed visits experiments completed result parked
```

Enter `:call submit 157` and `advance_ms 30000`. Repeat both lines. [This neighbor](masked_neighbor.lo) keeps returning 86 until a private condition on its recent inputs holds. No input count or progress hint is returned. Changing the private integer `mask` changes the condition. The same Navigator runs in both workbenches.

### What the guest actually builds

1. A learned association records a departure context, a pulse, an observed destination and an observation epoch. Each confirmed change increments the epoch. The guest retires the superseded receiver while keeping the other destinations available. Older transitions can be checked again.
2. The guest searches its own observations depth first, trying a positive input before a negative one. When there is no known route to the goal, it searches for a reachable unanswered question. Unwinding this search uses `form ... once` to compile known steps followed by the measurement. Every issued step checks a fresh real response. A mismatch cancels the unissued suffix and restarts the search from the actual reading.
3. If both inputs look unchanged and there is no reachable unanswered question, or a predicted exit leaves the reading unchanged, the learner can refine the observation key. It adds one bit of recent signed input history for runs with identical readings. An empty history differs from every nonempty history, including a run of negative inputs. A change of reading resets the local suffix. On refinement the guest drops old self transitions and rebuilds them from further interactions.
4. At depth four there are 31 possible suffix keys including shorter histories. For the focus reading, unchanged effects only need a membership bit per key and sign because the next history key is computable. Two integer fields store these observations, leaving receiver slots for searches and actual exits. The normal limit of 64 live receivers is unchanged.
5. Requests for the shared endpoint are serialized. Additional callers keep their own return addresses in batched stacks. The order inside a waiting batch is last-in first-out. A parked call keeps its continuation and can block waiting callers. There is no claim of fairness.

The programmer supplies the two pulse primitives, observation equality, explicit user goals, the search order, the rule for adding history, the memory bound and the continuation protocol. The learner creates the measured transitions, the concrete experiment, its length, the route after the observation, and the history depth actually used. This is a bounded program synthesis experiment. The discovery algorithm is authored.

## Reproduction and limits

The [integration tests](../../crates/lo-cli/tests/learned_probes.rs) vary the private neighbor, observe actual actuator inputs and effects, and verify continuation identity. The test harness does not choose the guest's pulses. To write a JSON report, set `LO_PROBE_REPORT` to an absolute path in an existing directory before running the test.

```sh
cargo test --release --locked -p lo-cli --test learned_probes -- --nocapture
```

The paired family includes every internal sign string of length zero through five on a particular cycle topology. There are 63 pairs. Each pair has an identical history until the last response of the generated probe, then requires opposite next inputs. The audit checks that the probe was issued before its results arrived and that its instructions really ran. Other checks cover a second change during the probe, overlapping calls, repeated use, and byte-identical completion after restoring an in-flight snapshot.

The masked family covers all 16 four-pulse conditions over nine consecutive requests and all 32 five-pulse conditions over three. The report keeps the number of real visits separate from the number of new experiments. The controls remove multi-step probing, comparison with the prediction, or history refinement. An additional pair has matching observed traces. One has no exit and the other has an exit after six negative inputs. The guest has insufficient evidence to distinguish them. A parked request is unresolved.

The neighbor is a single serialized, reliably replying transducer. Readings are nonzero exact integers small enough for `32 * reading + context`. It can change during an interaction, but an unmeasured external change while idle is invisible. Exploration has real effects. The guest assumes they are permissible. It has no general solution for lost replies, irreversible wrong effects, silent changes with indistinguishable observations, or arbitrary hidden state. Graph size and the four-bit history limit bound this implementation. Larger problems can also exhaust the receiver quota.
