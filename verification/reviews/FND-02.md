# FND-02 review (floor rounding, mul_pm, lerp)

## Contract
"Positive-divisor helpers floor toward negative infinity, including for a negative dividend; the narrow and the
wide product are different contracts; mul_pm and lerp over their Permille argument never fail and stay between
0 and x, respectively between a and b, so their i32 narrowing cannot fail."

## Statement
- `Aincrad.Semantics.floorDiv_eq_ediv : ∀ n d, 0 < d → floorDiv n d = n / d` (Euclidean, = Rust `div_euclid`).
- `Aincrad.Semantics.floorDiv_ne_tdiv_neg_one_thousandth : floorDiv (-1) 1000 ≠ Int.tdiv (-1) 1000`.
- `Aincrad.Foundation.floorDiv_fraction_between : ∀ x n d, 0<d → 0≤n → n≤d →
  (0≤x → 0 ≤ floorDiv (x*n) d ∧ floorDiv (x*n) d ≤ x) ∧ (x≤0 → x ≤ floorDiv (x*n) d ∧ floorDiv (x*n) d ≤ 0)`.
- `Aincrad.Foundation.mulPm_total : ∀ x p, FitsI32 x → 0≤p∧p≤1000 → ∃ q, mulDiv x p 1000 = .applied q ∧
  FitsI32 q ∧ (0≤x → 0≤q∧q≤x) ∧ (x≤0 → x≤q∧q≤0)`.
- `Aincrad.Foundation.lerp_total : ∀ a b t, FitsI32 a → FitsI32 b → 0≤t∧t≤1000 → ∃ d, mulDiv (b-a) t 1000 =
  .applied d ∧ FitsI32 (a+d) ∧ (a≤b → a≤a+d∧a+d≤b) ∧ (b≤a → b≤a+d∧a+d≤a)`.
- `mulPm_floor_witness`, `mulDiv_eq_mulDivWide`, `narrow_wide_differ` (as FND-01).

## Verdict
`says-the-contract` at the model level. The Rust bodies of `mul_pm` and `lerp` are not themselves modeled
(see Findings 1): the theorems are about `mulDiv` applied to the arguments those bodies pass, and the
`i32::try_from` wrapper is represented by the `FitsI32` conclusion.

Faithfulness: `mul_pm(x,p) = i32::try_from(mul_div(i64(x), i64(p.get()), 1000))`, `lerp = a +
mul_div(b-a, t, 1000)` narrowed -- both match the `mulDiv` instances above. The `Permille` hypothesis
`0 ≤ p ≤ 1000` is exactly the type invariant (FND-04's `permilleNew_range`), and `b - a` is formed in i64 in
Rust, i.e. cannot overflow for i32 inputs (the proof bounds the product by `2^32 * 1000`). Negative dividends,
`x = 0`, `p = 0/1000`, `a > b` are all inside the quantifiers. Rounding direction for negative `b - a` is
covered by the second conjunct (floor can only move toward `b - a`, never past it).

## Preconditions
Satisfiable: `mulPm_total (-7) 333` and `lerp_total i32Min i32Max 1000` instantiate by `decide`. Witnesses
`mulPm_floor_witness` (`mulDiv (-1) 500 1000 = applied (-1)`), `floorDiv_neg_one_thousandth`.

## Weakened model
`Weakened.not_truncation` and `Semantics.tdiv_neg_one_thousandth` (`Int.tdiv (-1) 1000 = 0`): a truncating
`mul_pm` returns 0 for `-1 * 500 / 1000` where floor gives -1. Real (mutation `floor-to-truncation`),
not a strawman. `not_narrow_total` backs "narrow vs wide differ".

## Implementation mapping
Statement symbols: `mul_div`, `mul_pm`, `lerp`. `mul_div` is driven (FND-01 corpus, exhaustive i8/i16 recipes).
**`mul_pm` and `lerp` are not driven by any adapter op**: `grep -rn "mul_pm\|lerp" verification/adapter
verification/corpus verification/lean/Aincrad/Oracle` returns nothing. The `pm` op calls `a2_battle::num::pm`
(a different function over `i32` permille, not `Permille`), `share` likewise. Not covered by the theorem or the
evidence: the actual bodies of `mul_pm`/`lerp` (the `i64::from` widenings and the final `try_from`).

## Findings
1. (medium, evidence) The register's conformance status is `pass` and the gap line says the `i32`
   conversions of `mul_pm`/`lerp` "are covered by the conformance driver". No driver op reaches either
   function. Either add `mul-pm` and `lerp` ops (inputs: every `i32` edge x every `Permille` edge, plus the
   `Permille` bound) or downgrade FND-02 `conformance` to `inconclusive` for those two symbols. Owner: found
   lane / adapter owner.
2. (low, consistency) `gaps[1]` says the `floor-to-truncation` detector run "belongs to the drivers tranche"
   while `status.mutation-detection` is `pass`. I did not run the mutation check; the register line should be
   reconciled with whichever is true.
