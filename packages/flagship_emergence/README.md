# Flagship Emergence Package: Multi-Author Encounter, Active-Probe Birth & Surgical Lesion

This package directory contains the canonical multi-author encounter and surgical lesion demonstration of **LifeOperator `v0.3`'s** general `.lo` target-machine runtime (`set / if / hesitate_if / invoke follow / repeat`, with zero demo-specific kernel opcodes).

## Why This Package Exists

Four independent `.lo` packages — authored without knowledge of one another's private internals — are mounted sequentially into a live `Space`:

1. **[`01_unit_a.lo`](./01_unit_a.lo)** (`UnitA`, authored by `owner_a`): An adjustable pulse/rate source holding a dynamic **`ResponsivenessPromise`** (`owner_a` can vary `a_target_rate` at any time and observe faithful tracking on `a_actual_rate`) plus a bounded `micro_ping` port (`max_safe_rate = 85.0`).
2. **[`02_unit_b.lo`](./02_unit_b.lo)** (`UnitB`, authored by `owner_b`): A gated effector encapsulating `private cell b_hidden_armed : Int = 0` (`0` = unarmed, `1` = armed). Crucially, its passive `b_public_status` reads **`"IDLE"` in both states**. Blind commits fail whenever `b_hidden_armed == 0`.
3. **Autonomous Growth at Contact Junction `J_AB`** (see [`session.lo`](./session.lo)):
   - Operating strictly through a non-omniscient `JunctionView` + `ConstructCap` (no `&mut Space`, zero access to `b_hidden_armed`, finite trace retention window $W = 25\text{ ms}$, finite transport delay $d = 6\text{ ms}$), `ActiveObserverConstructor` discovers that passive status has `0.0` separation gain, fires `UnitA::micro_ping`, observes the surviving causal echo on `b_echo_bus`, allocates **1 local memory cell** (`J_AB::ready_sense_cell`), and publishes a new active sense organ (`ready_sense`: **an action turned into a sensor**).
   - `ActionChainConstructor` grounds `ready_sense` against `UnitB`'s public external consequence (`b_external_outcome == "COMMITTED"`) and publishes a closed-loop `PreconditionFeedbackChain` (`reliable_commit`) as a first-class grown **`Unit`**.
4. **[`03_consumer_c.lo`](./03_consumer_c.lo)** (`ConsumerC`, **mounted after `J_AB` has grown**): Binds strictly by public external `EffectContract` (`bind_intent = "verified_gated_commit"`) in **one declarative block** — zero `micro_ping` or `arm_gate` logic — and exports a higher-order batch capability (`"verified_batch_3_commit"`).
5. **[`04_downstream_d.lo`](./04_downstream_d.lo)** (`DownstreamD`, **mounted after `ConsumerC`**): Binds directly to `ConsumerC`'s exported batch capability, proving **2nd-order cross-scale recursive inheritance** (`J_AB -> C -> D`).
6. **[`02_unit_b_inverted.lo`](./02_unit_b_inverted.lo)** & **[`session_inverted_partner.lo`](./session_inverted_partner.lo)**: Replaces `UnitB` with a partner whose private `0/1` readiness bit is **inverted** (`0` = armed, `1` = unarmed) and whose echo tokens are renamed. Without changing a single character of `01_unit_a.lo`, `03_consumer_c.lo`, or `04_downstream_d.lo`, `J_AB` calibrates `prep_arg = 0` against the external witness and achieves `100%` verified execution (where a hardcoded omniscient adapter drops to `0%`).

## Run Live

```bash
# Execute the full encounter + late-mounting + setpoint shift + surgical lesion session:
cargo run --release -p lo-cli -- run packages/flagship_emergence

# Execute the inverted-0/1 partner swap calibration session:
cargo run --release -p lo-cli -- run packages/flagship_emergence/session_inverted_partner.lo
```
