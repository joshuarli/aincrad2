# FND-06 re-review: minutes, instants and tick horizons

Fresh X12 re-review, 2026-10-13. The verdict below was formed from the current contract, elaborated theorem types and semantic definitions before reading the previous review. Production implementation, adapters, corpus and run manifests were not consulted. `F` denotes `Aincrad.Foundation`; `S` denotes `Aincrad.Semantics`.

## Verdict and says-contract

`says-the-contract` for minute arithmetic, canonical construction, fine addition, tick conversion and the newly stated guard order. **The broader raw-instant horizon obligation remains partial:** the contract does not fix signed rounding for every admitted literal, and the general horizon theorem requires canonical instants. This is a rounding underspecification and coverage gap, not a counterexample to that canonical theorem.

`F.checkedAddMillis_contract` assumes `RawFits i` and `FitsU32 ms`, then gives exact canonical success below `60000*(u32Max+1)` and fineClockOverflow at or above it. `F.canonical_order_agrees` restricts the order/time equivalence to canonical instants; `F.literal_bypass` supplies a stored counterexample. `F.tickInstant_failure_class` now fixes timelineOverflow for an out-of-width minute carry or minute sum and fineClockOverflow for overflow detected only by the final addition.

`F.horizonTick_zero_length` and `horizonTick_precedes` specify the first two guards. `F.horizonTick_canonical` requires both instants canonical, positive millis and no preceding lexicographic horizon; its successful quotient is explicitly floorDiv and its narrowing failure is tickHorizonOverflow. `horizonTick_literal_instants` specifies four particular noncanonical/guard cases. The definition, more broadly, applies floorDiv to all raw pairs after the order guard.

## Satisfiable preconditions and concrete witnesses

`⟨0,59999⟩+1ms=⟨1,0⟩` is canonical success. `⟨u32Max,59999⟩+1ms` refuses. A literal `⟨5,60000⟩+0ms` renormalizes to `⟨6,0⟩`. For canonical horizon inputs, anchor `⟨0,0⟩`, horizon `⟨0,100⟩`, millis 100 satisfy every hypothesis and produce one tick. The two tick failure classes have concrete witnesses: anchor `⟨u32Max,59999⟩`, tick 1, millis 1 gives fineClockOverflow; anchor `⟨u32Max,0⟩`, tick 1, millis 60000 gives timelineOverflow.

## Cheapest weakened-model counterexamples

A saturating or total minute clock fails at `u32Max+1`. “Every stored instant is canonical” fails at `⟨0,60000⟩`. Replacing the derived order guard by time-axis comparison fails for anchor `⟨1,0⟩`, horizon `⟨0,60000⟩`, whose times are equal but whose stored order precedes. Merging the tick failure classes loses the two explicit witnesses above.

## Remaining finding: raw horizon rounding

Medium, specification/coverage. The following conjunction was kernel-checked independently:

```text
RawFits anchor = RawFits ⟨0,60001⟩
RawFits horizon = RawFits ⟨1,0⟩
not lexLt horizon anchor
fine horizon - fine anchor = -1
horizonTick anchor horizon 100 = refused tickHorizonOverflow
Int.tdiv (-1) 100 = 0
```

Thus a lexically later horizon can be one millisecond earlier on the fine axis. The current floor model rejects; truncating whole-tick division would produce 0 and pass narrowing. Both interpretations agree on the canonical theorem and all four registered literal examples, including the -5535ms example, whose quotient is negative either way. The contract's “whole ticks” wording does not select one. State the signed rule explicitly and pin this boundary, or explicitly mark arbitrary raw-literal horizon semantics unqualified. No production diagnosis is made here; implementation access was excluded by X12.

The public literal bypass remains a modeled reachable type state, not a prevented invariant. Fine-clock and tick claims are limited to their displayed width predicates; primitive malformed-wire behavior and the additional conversion sites remain outside the model. Private tick/horizon conformance remains reported inconclusive.

## Comparison with the previous review

The previous missing guard classes, literal precedence mismatch, and unspecified tick failure class are corrected. The canonical and four-instance horizon additions do not settle the new sub-tick negative-difference case above. The source restriction prevents confirmation of old line-number or execution-evidence findings, so neither is claimed resolved by this review.
