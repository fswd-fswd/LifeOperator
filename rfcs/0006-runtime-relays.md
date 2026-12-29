# 0006. Address a receiver created during execution

**Experimental proposal** · [Series and evidence](../docs/machine-history.md)

## Problem

A call has sent a request. Its author can publish a new address before the
old reply arrives. Reading the current address or the current calibration
on return can silently associate the reply with the wrong call.

## Mechanism and invariants

A unit may form a receiver at an owned cell. It binds explicit captures by
value, retains an executable guest body and publishes an opaque address.
The address identifies one instance in a fiber. Republishing does not
retarget queued posts. Posts have a positive finite delay and may carry
a reply address. Delivery runs under the defining unit's authority.

Only the defining unit can retire an instance. Delivery to a missing or
inactive receiver is stale. A one-shot receiver loses its delivery right
before the body runs. This does not guarantee successful completion or
exactly-once external effects. Bound live instances and pending messages.
Preserve in-flight deliveries and captures across a full space snapshot.
Freezing a unit as standalone source cannot preserve a live receiver.

Ordinary actors can implement the pattern. This proposal puts instance
identity, time and the one-shot delivery rule in the simulator. Programs
still select recipients, trial policies and what to remember.

## Falsification

Reverse two replies, change the partner's phase and compare the captured
phase with a read of the latest phase. Retire an address with a queued
post, then form another at the same cell. Fail if the replacement receives
the old post. Resume from a snapshot between deliveries and compare both
the effects and the order. Check quotas, inactive units and early delivery.

## Footprint

No new crate dependency or C function signature. New guest syntax, Rust
value and statement variants, and serialized state require a matching
reader. Cross-version snapshot compatibility is outside this proposal.
