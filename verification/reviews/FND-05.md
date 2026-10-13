# FND-05 review (Curve)

## Contract
"A Curve is accepted only with 2 to 8 points, strictly ascending x, and every interior product rise*(span-1)
fitting i64; an accepted curve evaluates without any mul_div failure or i32 narrowing failure, clamps at both
endpoints, and stays between the extreme ordinates."

## Statement
(`F` = `Aincrad.Foundation`; points are `List (Int × Int)`)
- `F.curveNew_eq_some_iff : curveNew pts = some out ↔ out = pts ∧ curveValid pts = true`.
- `F.curveNew_length : (curveNew pts).isSome = true → 2 ≤ pts.length ∧ pts.length ≤ 8`.
- `F.segsOk_ascending : segsOk ((x0,y0)::(x1,y1)::rest) = true → x0 < x1 ∧ FitsI64 ((y1-y0)*(x1-x0-1)) ∧
  segsOk ((x1,y1)::rest) = true`.
- `F.segment_product_fits : 0 ≤ dx → dx ≤ span-1 → FitsI64 (rise*(span-1)) → FitsI64 (rise*dx)`.
- `F.segment_eval`, `F.evalSeg_total` (interpolation loop total, in `[lo,hi]` for any bounds containing all
  ordinates), `F.curveEval_clamps : (x ≤ p.1 → curveEval (p::rest) x = some p.2) ∧ ((lastPoint p rest).1 ≤ x →
  p.1 < x → curveEval (p::rest) x = some (lastPoint p rest).2)`.
- `F.curveEval_total : ∀ pts x lo hi, curveValid pts = true → (∀ p ∈ pts, FitsI32 p.2) → (∀ p ∈ pts,
  lo ≤ p.2 ∧ p.2 ≤ hi) → ∃ v, curveEval pts x = some v ∧ lo ≤ v ∧ v ≤ hi`.
- Instances: `curve_accepts_two_points`, `…_eight_points`, `…_extreme_endpoints`, `curve_example_values`,
  `curve_refuses_{one_point,nine_points,duplicate_abscissa,descending_abscissa,overflowing_interior_product}`.

## Verdict
`says-the-contract`.

`curveValid` = `2 ≤ len ∧ len ≤ 8 ∧ segsOk`, with `segsOk` testing `0 < x1-x0` and `FitsI64 ((y1-y0)*(x1-x0-1))`
per consecutive pair: the same predicate as `Curve::valid_points` (`fixed.rs:185`, `span>0 &&
rise.checked_mul(span-1).is_some()`). `evalSeg`/`curveEval` follow `Curve::eval` in order (first clamp
`x ≤ first`, then `x ≥ last`, then first segment with `x < x1`, `mulDiv` and an `i32` narrowing). The key
inequality `dx ≤ span-1` holds because the segment is selected by `x < x1` (checked, `segment_eval` takes
`x < x1`); the proof is by the stated lemma and I found no case where `dx` could equal `span`. "Between the
extreme ordinates" is carried by the free `lo`/`hi`: instantiate `lo = min`, `hi = max`; no theorem names the
extremes, acceptable. Abscissae are not required to be `i32` (stronger, not weaker). Domain `x : Int` rather than
`i32` is likewise more general. Cases tried: 2 and 8 points, duplicate and descending `x`, `x = x1` exactly (falls
to the next segment with `dx = 0`), endpoints at `i32::MIN`/`i32::MAX`, a rise of exactly `2^32-1` over a span of
`2^32-1` (refused: `(2^32-1)(2^32-2) > 2^63`).

## Preconditions
Satisfiable: `curveEval_total [(-300,1000),(0,800),(200,100),(400,0)] 100 0 1000 (by decide) (by decide)
(by decide)` elaborates; the 2-point and 8-point acceptance instances are registered.

## Weakened model
`Weakened.not_ascending_is_enough`: `curveValid [(i32Min,i32Min),(i32Max,i32Max)] = false ∧ curveEval … (i32Max-1)
= none`. A constructor that checks only ascending abscissae would accept this and `eval` would panic one step
from the right end: a real bug (the check is the stated reason the constructor exists), not a strawman.

## Implementation mapping
Driven by `curve-eval` (`Curve::new` then `eval`, constructor refusal included; 168 corpus lines including 1, 2,
4, 8 and 9 points; `E-curve-small` 833,976 cases for n = 2, 3 over small coordinates). Not covered by theorem or
evidence: `Curve`'s `Deserialize` (the statement symbol list includes it; the adapter has no decode op and the
model has no decode function, the register only assumes it applies the same predicate), the `Serialize`/`Eq`
behaviour of the 8-slot array (below), and the FND-05 `mutation-detection` is `not-run`.

## Findings
1. (observation, already in `gaps`) `Curve` deserialization validates `points[..len]` only and keeps unused
   slots as decoded, while `PartialEq`/`Serialize` are derived over all 8 slots. Two curves with equal
   `points()` can compare unequal and serialize differently. The Lean list model cannot see this. If a curve
   ever reaches a hash or fingerprint through serialization, equal curves may hash differently. Suggested
   (engine, not Lean): zero the slots at and above `len` on decode, or reject non-zero ones. Owner: owner O1
   decides per X7.
2. (low, evidence) `mutation-detection` is `not-run` although `Weakened.not_ascending_is_enough` names the
   natural mutation (drop the product check); register an `interior-product-unchecked` mutation.
