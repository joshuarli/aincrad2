# FND-02 re-review: floor arithmetic and interpolation

Fresh X12 re-review, 2026-10-13. The verdict below was formed from the current contract, elaborated theorem types and semantic definitions before reading the previous review. Production implementation, adapters, corpus and run manifests were not consulted. `F` denotes `Aincrad.Foundation`; `S` denotes `Aincrad.Semantics`.

## Verdict and says-contract

`says-the-contract` at the model level. `S.floorDiv_eq_ediv` has precisely the positive-divisor hypothesis; `S.floorDiv_spec` fixes the quotient by `q*d ≤ n < (q+1)*d`. Negative dividends are included. `F.mulDiv_eq_mulDivWide` requires a fitting narrow product; `F.narrow_wide_differ` exhibits failure before a fitting quotient. Neither helper is claimed total over arbitrary full-width products.

`F.mulPm_total` requires `FitsI32 x` and `0 ≤ p ≤ 1000`, and concludes an applied quotient, `FitsI32 q`, and the appropriate interval for either sign of x. `F.lerp_total` requires both endpoints to fit i32 and the same Permille bound; its conclusion is about `mulDiv (b-a) t 1000` and the final `a+d`, including descending intervals. The inspected definitions check the narrow product before floor division and the wide quotient after mathematical multiplication.

## Satisfiable preconditions and concrete witnesses

`x=-1,p=500` yields `q=-1`; `x=250,p=500` yields 125. `a=i32Min,b=i32Max,t=1000` satisfies the endpoint and Permille predicates and ends at b; swapping endpoints permits the descending branch. Zero and 1000 Permille are admitted. A kernel-checked scratch witness confirms `mulDiv i64Max 2 2` fails with productOverflow while `mulDivWide i64Max 2 2` returns i64Max.

## Cheapest weakened-model counterexample

Replacing floor by truncation fails already at `(-1)*1/2`: floor gives -1 and truncation gives 0. Making narrow multiplication total fails at `i64Max*2/2`, even though its quotient fits. These distinguish plausible wrong algorithms, rather than merely asserting an impossible result.

## Exact limits and remaining gaps

The mul_pm and lerp theorems describe their mathematical compositions through mulDiv and an i32 fit conclusion; they do not independently specify executable wrapper bodies. The Permille premise is a type-domain condition, not a proof that every caller obeys it. Runtime conformance and the reported mutation run were not examined in this independent review.

## Comparison with the previous review

The prior model-level pass stands. The contract now says dedicated adapter operations reach mul_pm and lerp and records the rounding mutation as completed, resolving the earlier contradictory descriptions in the register. This review confirms the revised statement and description only; it does not certify those execution claims.
