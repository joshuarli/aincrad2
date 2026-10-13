# FND-08 re-review: bounded sequences and ordered queue writers

Fresh X12 re-review, 2026-10-13. The verdict below was formed from the current contract, elaborated theorem types and semantic definitions before reading the previous review. Production implementation, adapters, corpus and run manifests were not consulted. `F` denotes `Aincrad.Foundation`; `S` denotes `Aincrad.Semantics`.

## Verdict and says-contract

`says-the-contract` for the declared order/capacity behavior and conditional fresh insertion. Full “every overflow API” qualification remains outside this model.

`F.tryPush_applied` fixes the entire output as `l++[v]`; a full tryPush returns the rejected value and push fails with capacityExceeded. `tryFromVec_boundary`, both no-truncation theorems and `decodeSeq_iff` require accepted output to be exactly the whole input. `insertAt_contract` fixes the prefix, inserted element, suffix and bound. The new `removeAt_order` fixes the removed element, eraseIdx result, retained prefix/suffix, Sublist and reconstruction; a swap-remove can no longer satisfy its statement.

`QSorted` means strictly ordered keys. `qInsert_sorted` preserves it, and `qInsert_fresh_length` requires the key absent. `SeqBelow l seq` means every queued sequence is at most the current counter. `schedule_writer` proves growth, order and SeqBelow for insertion at seq+1. `reinsert_writer` starts from a sorted head plus remainder and reconstructs the head key after its removal. Restore is an explicit external obligation.

## Satisfiable preconditions and concrete witnesses

Capacity 0 accepts [] and refuses [1]; capacity 48 accepts List.range 48 and refuses the 49-element list whole. At capacity 4, inserting 9 into [1,2,3] at index 1 yields [1,9,2,3]; removing index 1 yields `some (2,[1,3])`. A queue `[((0,1),4)]` with counter 1 is sorted and SeqBelow; inserting key (0,2) and value 5 yields exactly both original and new entries. The remainder after removing this queue's head is empty, giving a satisfiable reinsert premise. A budget with both limits 1 and counts 0 accepts (1,1); reaching either limit refuses.

## Cheapest weakened-model counterexamples

A silent truncating conversion on capacity 1 and input [0,1] wrongly succeeds with [0]; tryFromVec instead returns the whole rejected [0,1]. Swap-removing index 0 from [1,2,3] yields [3,2], unlike [2,3] required by removeAt_order. Reusing key (0,1) in a one-entry queue replaces its value and keeps length 1; fresh-key growth depends on actual freshness. These counterexamples are direct from the definitions; not all have separately registered weakened lemmas.

## Exact limits and remaining gaps

Medium, retained theorem weakness: `retain_sublist` proves order and no growth, not that every and only predicate-selected element survives. An always-empty retain satisfies that theorem. The actual `retain := List.filter` definition rules it out in the reviewed closure, but the statement alone does not. The existing negative “retain keeps length” is a weaker control than retaining [1] under an always-true predicate.

schedule_writer uses unbounded Int seq+1; it describes insertion after successful bump and must be composed with FND-07 to reject exhaustion. SeqBelow's initial establishment, all restore writers, actual pop/removal and slot/drop invariants are not proved here. Out-of-bounds remove returns Option.none in this abstraction; it does not specify a production panic diagnostic. Drain, truncate, indexing, string-byte and depth budgets remain explicitly unmodeled, and queue/budget conformance remains inconclusive.

## Comparison with the previous review

The remove-order defect is fixed. The hidden queue invariant is now explicit and the normal insert and head reinsert writers are specified; restore remains external. The always-empty retain weakness, conditional replacement semantics and missing broad API coverage remain reported rather than being erased by the fixes.
