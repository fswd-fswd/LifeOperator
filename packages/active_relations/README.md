# Active relations

A field holds triples of signed integers. The triple (x,p,y) says that applying p to x can yield y. The same triple can also authorize a composition somewhere else. Every field uses one positive rule.

```text
(x,p,y)   (y,q,z)   (p,q,r)
---------------------------
         (x,r,z)
```

When application is a single associative operation, this is one direction of associativity. If x applied to p gives y, and p applied to q gives r, then applying r to x follows the path through y. In this machine the facts may be partial or conflicting. The rule only adds supported paths. It cannot infer a missing intermediate, guarantee functionality, or discover a purpose for the computation.

The [kernel](../../crates/lo-kernel/src/field/index.rs) indexes every fact in all three positions, including facts it has just derived. There is no per-edge handler, mailbox or guest traversal loop. Which compositions run depends on the contents at that moment. An actor system could implement these semantics with an additional protocol. The distinction concerns what the machine maintains for ordinary programs.

## Three readers of the same work

From the repository root run

```sh
cargo run --locked --release -p lo-cli -- live packages/active_relations current live program candidates following updates
```

The [session](session.lo) checks the edits and rolls back to the moment when two contributors support the same link. Try these commands.

```text
:why net -1 30 71
:call withdraw 0
:why net -1 30 71
:call drop_backup 0
:why net -1 30 71
:call supply 912
:call apply -2
:call backup 30
:call choose 71
rollback shared
:quit
```

- [Work](work.lo) supplies operations 10 and 20. [Convention](convention.lo) and [Supply](supply.lo) jointly derive (10,20,30). This result itself enables the two earlier stages to run together. [Backup](backup.lo) owns a second independent source.
- [Reader](reader.lo) finds a label at its input by asking for a specific output. It stays bound to that label. [Follower](follower.lo) retains the requested output and selects a new label if exactly one currently matches. Zero or multiple matches leave its `live` table empty. Check `candidates` before interpreting `following`, which retains the last selection.
- A [sender](copy.lo) passes a detached value to the [unchanged client](../composable_actions/client.lo). Its `program` can still answer after both contributors depart. Export it with `cargo run --locked --release -p lo-cli -- freeze packages/active_relations Client --out target/client.lo`. A live source or subscriber requires a space snapshot.

## Use the identical rule in other ways

- [Cycles](cycles.lo) uses (1,2,1) to repeatedly extend paths by a hop. A reachable cycle loses its derived paths when the last seed disappears. Try `:call erase 0` and `:call seed 80`.
- [Paired walks](paired.lo) holds only two input tables and an alignment (job,origin,start). The rule applied to (job,p,b), (b,e,c) and (p,e,q) produces (job,q,c). Induction on word length gives exactly the pairs reachable by equal input words when the job name, action alphabet and state names are disjoint. The earlier [rebase program](../composable_actions/rebase.lo) wrote this iteration explicitly. Its coverage tests and publication policy remain separate.
- [Navigator](navigator.lo) supplies real observations from the existing simulated peer through [two slots](adapter.lo). It registers two alignment questions. Only after the old client completes does it load the earlier rebase algorithm as an independent check. The first query admits multiple answers. Try `:why net -7 157 57`, `:call suspend_positive 0`, then `:call restore_positive 0`. The relation is evidence about observed walks. It does not predict the hidden state of a changing peer.

## Guest interface

| Statement | Effect |
| --- | --- |
| `open_field net` | Bind a handle to the field at an owned cell, reopening the same field on subsequent calls |
| `support net(slot, p, pairs)` | Replace this unit's contribution at this slot with triples (x,p,y) for each pair (x,y) |
| `support net(slot, p, links())` | Withdraw this unit's slot, regardless of its former label |
| `watch result = net(p)` | Follow (x,y) pairs under label p |
| `watch result = net from(x)` | Follow outgoing (p,y) pairs |
| `watch result = net into(y)` | Follow incoming (p,x) pairs |
| `unwatch result` | Detach and keep the last delivered value |

The [runtime](../../crates/lo-kernel/src/field/mod.rs) stores one grounded derivation per derived fact. On the last withdrawal, it invalidates that witness's dependents, tries other grounded derivations and propagates additions. Only net changes reach subscribers. Duplicate support cannot be erased by withdrawing another unit's slot. `:why` shows one proof with all direct owners at its leaves. An equally valid proof may be chosen after cold load.

A slot edit settles synchronously inside one fiber. Watches use its normal delayed queue, coalescing changes into a read of the latest binding at the next wake, one simulated millisecond after the first pending change. Intermediate values may be skipped. A delivered result is an ordinary relation. Unwatching prevents queued reads from updating it. Writers must withdraw explicitly. Deactivation does not withdraw a slot. Reissue a watch on activation to refresh a view that missed a delivery.

Fields isolate integer namespaces. Sharing a handle allows reads and contributions. The unit identity scopes writes to slots and watch destinations, with no adversarial sandbox claim. Inside a field, colliding names may cause unintended computation. The implementation bounds source pairs and live triples separately at 1,024 each. Fiber quotas bound fields, subscriptions and pending notifications. An overflowing edit is rejected before publication. This is atomicity of one edit only. The outer simulator may still checkpoint an entire fiber. No general termination claim applies to guest feedback between asynchronous notifications.

## Local names

The [paired guest](paired.lo) uses label 101 for positive pulses in its
private field. The [adapter](adapter.lo) uses that same number for
negative pulses in another field. Both choices are valid.

The [numbering test](../../crates/lo-lang/tests/active_relations.rs)
exchanges the adapter's two labels and runs the original Navigator session.
Its assertions and final public cell values agree. Reading label 101 at
input 64 gives a single answer in either case, but the answers differ.
The public field handle does not contain the facts behind it.

For a matched comparison the caller supplies one observed input and
output to the existing Reader. In this recording the two tables have
no common pair, so the sample identifies the corresponding table under
either numbering. The test supplies the sample from the recorded data.
It cannot tell a stranger which example to ask for.

## Verify

```sh
cargo test --locked -p lo-kernel --lib field::tests
cargo test --locked -p lo-lang --test active_relations
cargo test --locked -p lo-lang --test composable_actions -- --nocapture
```

[Kernel checks](../../crates/lo-kernel/src/field/tests.rs) compare continuous edits with a from-scratch least closure. [Integration checks](../../crates/lo-lang/tests/active_relations.rs) cover late binding, recovery, ownership, retraction and delivery failure. [Three-state checks](../../crates/lo-lang/tests/composable_actions.rs) independently enumerate transformations and compare every paired result with both implementations.
