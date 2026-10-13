# FND-07 re-review: allocation shapes and generations

Fresh X12 re-review, 2026-10-13. The verdict below was formed from the current contract, elaborated theorem types and semantic definitions before reading the previous review. Production implementation, adapters, corpus and run manifests were not consulted. `F` denotes `Aincrad.Foundation`; `S` denotes `Aincrad.Semantics`.

## Verdict and says-contract

`says-the-contract` for the two allocation shapes, conditional on the recorded lifetime and overflow assumptions. Shape A is `F.allocCounter`: successful output is `(n,n+1)`, with `id<maxValue`. Shape B is `F.allocPreBump`: successful output is `(n+1,n+1)`, with `id≤maxValue`; `allocPreBump_issues_maximum` admits the maximum and `allocPreBump_strictly_increasing` orders consecutive successes. Both failure-iff statements use precisely `maxValue<n+1`.

`F.allocRun_issues_consecutive` specifies Shape A runs as `idsFrom k n`, with Nodup and final counter `n+k`. `allocByLength` has a different boundary and can issue the maximum. `scheduler_sequence_last_values` now instantiates Shape B at u64Max. Checked named and unchecked generic overflow are different integrity failures, not ordinary refusals.

## Satisfiable preconditions and concrete witnesses

With maximum 2 and counter 1, Shape A issues 1 and leaves 2; Shape B issues 2 and leaves 2. Both fail on the following bump. A two-allocation Shape A run starting at 0 with maximum 3 returns `([0,1],2)`. For Shape B, maximum 2 admits consecutive identities 1 and 2. A body length 64 with part index 63 satisfies the validated-body predicate and the u8 cast equals 63. The last u32 read/bump and u64 bump/use cases are registered witnesses and were elaborated.

## Cheapest weakened-model counterexamples

Using Shape A's “maximum never issued” claim for every counter is refuted by `allocPreBump checkedNamed 2 1=applied (2,2)`. A wrapping or total allocator is refuted at its maximum. Cast injectivity without the part bound fails at 0 versus 256. Shrinking an item list from length 1 back to 0 allows the length allocator to reissue 0; the allocator's arithmetic theorem cannot prohibit that lifetime change.

## Exact limits and remaining gaps

The functions accept mathematical Int counters and arbitrary maxima; they do not themselves enforce unsigned lower bounds or establish valid initial state. Actual unsigned inputs and monotonic lifetime state are the domain assumptions. The generic proofs cover nonempty successful runs, not resetting a counter, stale durable restore, or an allocation across two independent lifetimes.

There is no live identity set or handler in this closure. `eventLive := (=)` and the arithmetic bump lemma cannot establish that any real handler discards stale events. The contract now expressly delegates that obligation to TIM-04. Length-shaped freshness requires every item/player mutation to retain slots; overflowGeneric requires checked arithmetic in every relevant profile. Neither environmental/lifetime fact is proved by these allocator theorems. Conformance remains unsupported.

## Comparison with the previous review

The reversed maximum claim is corrected by distinct Shape A/B models, a negative witness against confusing them, and the scheduler's u64 boundary witness. The obsolete stale-event handler claim is removed from this foundation promise. The previous tombstone, live-set and handler limitations remain visible; they have not been repaired merely by adding allocator arithmetic.
