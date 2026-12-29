# 0007. Transfer a finite operation by value

**Experimental proposal** · [Series and evidence](../docs/machine-history.md)

## Problem

A later caller may want to compose earlier observations after the writer
has stopped. Picking a single answer too early destroys evidence of a
conflict. Holding a live address requires the writer to remain available.

## Mechanism and invariants

A relation is a finite set of ordered pairs of signed 64-bit integers.
Composition follows the left operand first. Union, difference, inverse
and composition retain every distinct supported pair. Counting choices
distinguishes an absent answer from a unique zero. Scalar lookup fails
unless exactly one answer is present.

Copy a value on delayed delivery. Printing and reading a literal must
preserve exact keys. Reject intermediate or final values exceeding 1,024
distinct pairs. A guest chooses how to obtain the pairs, when to publish
and what they mean. The value carries no right to repeat external effects.

A hand-written guest could store a fixed collection of pairs in cells.
The case for a shared value representation is bounded composition, copying
and remounting across separately authored programs. Runtime and memory
advantages remain open.

## Falsification

Compare a guest's synchronized walks with an independent enumeration of
whole state transformations. Introduce paths that agree at one origin
and disagree at another. Check missing and multivalued results, integers
above the exact range of binary64, overflow of an intermediate product
and a snapshot between sending and receiving. Stop the producer and
remount the exported client alone.

## Footprint

No new dependencies or C signatures. The value and expression IR add
variants. Older readers can reject the new syntax and serialized values.
