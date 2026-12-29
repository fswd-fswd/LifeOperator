# 0008. Maintain a shared relation as its sources change

**Experimental proposal** · [Series and evidence](../docs/machine-history.md)

## Problem

Several writers can supply evidence for the same operation. A reader may
need a stable copy, a live view or an explanation of what would vanish if
a writer withdrew. A detached relation alone cannot answer the last two
questions.

## Mechanism and invariants

Each field is local to one fiber. A unit replaces the facts contributed by
one of its own slots, or withdraws them. Interpret the visible facts as
the least set containing the current contributions and closed under

```text
(x,p,y)   (y,q,z)   (p,q,r)
---------------------------
          (x,r,z)
```

A result can occupy any premise, including the third. No negation,
inference of missing premises or implicit choice between answers.
Withdrawing one owner cannot erase another's support. A cycle with no
remaining finite derivation from sources cannot sustain itself.

Settle a single edit synchronously before publishing. Bound contributed
pairs and effective triples separately. Reject an over-budget edit
without partial publication. A delayed view reads its latest binding at
wake time and can skip intermediate values. Save the sources and pending
work in snapshots. A restored index may give a different valid witness.

Names share an integer space inside a field. The same integer can mean
different things in different fields. The rule supplies no convention for
translating between them. It does not guarantee progress in programs that
feed notifications back into the field.

## Falsification

Compare continuous replacements against fresh closure after every edit.
Remove duplicate sources and the last support of a cycle. Permute arrivals
and restore with a wake pending. Compare synchronized pairs with the
ordinary guest proposed in [0007](0007-relation-values.md). Keeping that
guest usable also lets us ask whether this mechanism warrants a place in
the kernel. There is no demonstrated advantage over an actor library.

## Footprint

No new dependencies or C signatures. The proposal adds a field handle,
generic guest statements, indexed storage and wake state in the existing
scheduler. It does not assign a handler or mailbox per triple.
