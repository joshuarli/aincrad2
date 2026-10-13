# FND-01 review (checked integer helpers)

## Contract
"Checked integer helpers over their declared i64 or u64 domain return the exact floor quotient or fail with the
exact class, and the order of checks is part of the contract: divisor first, then the narrow product (mul_div
only), then the quotient. mul_div never has a quotient failure, mul_div_wide never a product failure,
try_mul_div_wide turns only a quotient outside i64 into an error and still panics on a divisor that is not
positive, and mul_div_wide_u64 accepts every non-zero u64 divisor. An i64 product always fits i128."

## Statement
Elaborated with `lake env lean` (`import Aincrad`, `#check @name`). Core theorems, `S` = `Aincrad.Semantics`,
`F` = `Aincrad.Foundation`:

- `F.mulDiv_contract : ∀ a b c, FitsI64 a → FitsI64 b → FitsI64 c →
  (c ≤ 0 → S.mulDiv a b c = .integrityFailure .divisorNotPositive) ∧
  (0 < c → ¬FitsI64 (a*b) → S.mulDiv a b c = .integrityFailure .productOverflow) ∧
  (0 < c → FitsI64 (a*b) → S.mulDiv a b c = .applied (floorDiv (a*b) c) ∧ FitsI64 (floorDiv (a*b) c) ∧
   floorDiv (a*b) c * c ≤ a*b ∧ a*b < (floorDiv (a*b) c + 1) * c)`
- `F.mulDivWide_contract` (same domain): divisor failure; `applied` when the quotient fits; `quotientOverflow`
  when it does not; and `FitsI128 (a*b)`.
- `F.tryMulDivWide_contract`: same, with the third conjunct `.refused .quotientOverflow`.
- `F.mulDivWideU64_contract : ∀ a b c, FitsI64 a → FitsI64 b → FitsU64 c → (c = 0 → … divisorNotPositive) ∧
  (0 < c → FitsI64 q → applied q) ∧ (0 < c → ¬FitsI64 q → integrityFailure quotientOverflow)`.
- `F.i64_product_fits_i128`, `F.floorDiv_fits_of_fits`, `S.floorDiv_spec`, `S.floorDiv_unique`,
  `S.checkedMul64_eq_none_iff/_some_iff`, `S.mulDiv_divisor` (no hypothesis on `a*b`, which is what pins the
  check order), plus the instances `narrow_wide_differ`, `mulDiv_overflow_before_division`,
  `mulDivWide_min_neg_one_overflows`, `tryMulDivWide_zero_divisor_panics`, `mulDivWideU64_extreme`.

## Verdict
`says-the-contract`.

Definitions against the Rust (`crates/base/src/fixed.rs:100-130`):
`mulDiv` = assert `c>0`, then `checked_mul`, then `div_euclid` -- same order. `floorDiv := Int.fdiv`; for a positive
divisor Rust `div_euclid` equals floor (`floorDiv_eq_ediv`). `mulDivWide`/`tryMulDivWide` assert, form the i128
product (no overflow, proved), `i64::try_from` of the quotient -- the model has exactly one quotient class.
`mulDivWideU64` is the same body with `c ≥ 1` over the whole u64 range. Hypotheses are exactly the Rust
parameter types (`FitsI64` / `FitsU64`); nothing is stronger than the declared domain. Cases tried and found
covered: negative dividends (floor, via `floorDiv_spec`), zero divisor with an overflowing product
(`mulDiv_divisor` has no `a*b` hypothesis, so divisor-first is pinned), `i64::MIN * -1` (product overflow for
narrow, quotient overflow for wide), `MIN*MIN` (fits i128), divisor `2^63` and `u64::MAX`, quotient exactly at
`i64::MIN`. Overflow-before-clamp does not arise (no clamp in these helpers).

## Preconditions
All hypotheses are domain membership tests and are satisfied: `mulDiv_contract 7 3 2`, `mulDivWide_contract
i64Min i64Min 1`, `tryMulDivWide_contract i64Min (-1) 1`, `mulDivWideU64_contract i64Min i64Min u64Max` all
instantiate by `decide` in scratch. Registered witnesses: `narrow_wide_differ`, `mulDivWide_min_quotient`,
`mulDivWideU64_divisor_above_i64`, `mulDivWideU64_extreme`. In `mulDiv_contract` the `FitsI64 c` hypothesis is
unused (harmless; it is the Rust type).

## Weakened model
`Weakened.not_truncation` (a truncating quotient: `mulDiv (-1) 1 1000 = applied 0` is refuted; real, it is the
exact edit of the registered `floor-to-truncation` mutation, `/` for `div_euclid`), `not_narrow_total`
(`mulDiv i64Max 2 1`; real: using the narrow helper for a wide sum), `not_wide_total` (`MIN * -1 / 1`; real),
`not_try_total_error` (`c = 0` still panics). These are claims of totality, not alternative models; each
corresponds to a plausible slip. No weakened variant isolates a swapped check order, but
`mulDiv_divisor` plus corpus vectors `fnd-00004..6` (`MIN*MIN/0`) pin it.

## Implementation mapping
Symbols `mul_div`, `mul_div_wide`, `try_mul_div_wide`, `mul_div_wide_u64` are driven directly by the adapter
(`ops/foundation.rs`: `mul-div*`, `mul-div-wide-u64`; 133 vectors per signed op, 64 for the u64 op) and the
exhaustive i8/i16 recipes. Not covered: the i8/i16 recipes are sub-domains fed to the i64 helpers, so large
products come only from the hand boundary vectors; panic message text is classified by the adapter, not by the
model.

## Findings
1. (wording, low) "mul_div_wide_u64 accepts every non-zero u64 divisor" omits that a quotient outside i64
   still panics (`expect("mul_div_wide_u64 quotient overflows i64")`, e.g. `(i64::MIN, -1, 1)`). The theorem
   is right (third conjunct); the register sentence should read "never fails on the divisor for any non-zero
   u64; a quotient outside i64 is an integrity failure". Owner: register author.
