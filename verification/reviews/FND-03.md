# FND-03 review (ceiling division, battle duration rule)

## Contract
"Non-negative ceiling division is exact (the least q with a <= q*b), never forms a + b - 1 and so cannot
overflow, a positive amount of work has a positive duration, and the battle duration rule
ceil(ticks*1000/rate) narrows to u32 with a named failure at overflow."

## Statement
(`F` = `Aincrad.Foundation`)
- `F.ceilQuot_spec : ∀ a b, 0 ≤ a → 0 < b → a ≤ ceilQuot a b * b ∧ (ceilQuot a b - 1) * b < a`
  (the two inequalities say `ceilQuot` is the least `q` with `a ≤ q*b`).
- `F.ceilQuot_between : … → 0 ≤ ceilQuot a b ∧ ceilQuot a b ≤ a`.
- `F.ceilDiv_spec`, `F.ceilDiv_positive : 0<a → 0<b → ∃ q, ceilDiv a b = .applied q ∧ 1 ≤ q`,
  `F.ceilDiv_zero_work`, `F.ceilDiv_domain : a<0 ∨ b≤0 → ceilDiv a b = .integrityFailure .domainViolated`,
  `F.ceilDiv_fits_i64 : FitsI64 a → 0≤a → 0<b → ceilDiv a b = .applied (ceilQuot a b) ∧ FitsI64 (ceilQuot a b)`,
  `F.ceilDivU64_fits_u64`, `F.ceilDivU64_zero_divisor`, `F.ceilDivU64_without_sum`.
- `F.scaled_contract : ∀ ticks rate, FitsU32 ticks → 0<rate → (FitsU32 q → scaled ticks rate = .applied q ∧
  ticks*1000 ≤ q*rate ∧ (q-1)*rate < ticks*1000 ∧ (0<ticks → 1≤q)) ∧ (¬FitsU32 q →
  scaled ticks rate = .integrityFailure .durationOverflow)` with `q = ceilQuot (ticks*1000) rate`.
- `F.scaled_u32_edges`: `scaled u32Max 1000 = applied u32Max`, `scaled u32Max 1 = durationOverflow`,
  `scaled 7 1300 = applied 6`, `scaled 1 0 = rateNotPositive`.

## Verdict
`says-the-contract`.

Rust (`fixed.rs:134-143`, `battle/src/num.rs:11`): `ceil_div = a.div_euclid(b) + (a.rem_euclid(b) != 0)` under
`assert!(a >= 0 && b > 0)`; `ceil_div_u64 = a/b + (a%b != 0)` under `b > 0`; `scaled` asserts `rate > 0`, calls
`ceil_div(i64(ticks)*1000, i64(rate))`, `u32::try_from(..).expect`. The model has the same bodies:
`ceilQuot a b = floorDiv a b + if a % b ≠ 0 then 1 else 0` (Int `%` is Euclidean, equal to `rem_euclid` for
`b>0`), the assertion as one failure class `domainViolated`, and the narrowing as `FitsU32`. "Cannot overflow"
is proved as `ceilQuot ≤ a`, which is the right argument (the carry is added to a quotient that is at most `a`,
and is 1 only when the division is inexact). "Least q": derivable from the pair of inequalities (any `q' < q`
has `q'*b ≤ (q-1)*b < a`). Edge cases checked: zero work (`ceilDiv_zero_work`, `scaled 0 1000 = 0`), `u64::MAX/1`
and `u64::MAX/2` (`a+b-1` would leave u64; stated as `ceilDivU64_without_sum`), `i64::MAX/1`, `b = 0` (u64),
`a < 0` (signed). The hypothesis `FitsU32 ticks` is the Rust type; `rate` is only `0 < rate` (more general than
`u32`, fine).

## Preconditions
`scaled_contract 12 1400`, `ceilDiv_fits_i64 i64Max 1` instantiate by `decide`. Witnesses `ceilDiv_exact`,
`ceilDivU64_without_sum`, `ceilDivU64_max_by_one`, `scaled_u32_edges`.

## Weakened model
`Weakened.not_sum_form_safe` (`FitsU64 (u64Max + 2 - 1)` fails) and `not_ceil_accepts_negative`
(`ceilDiv (-1) 1` fails). Both are about plausible bugs: the `a + b - 1` round-up is the textbook form and the
registered mutation `ceil-div-sum-overflow` is exactly it; accepting a negative dividend would give a
non-positive duration for positive-looking work. The first is a statement about the formula, not a rival
model of `ceilDiv`, which is acceptable here because the contract's claim is "never forms the sum".

## Implementation mapping
Driven directly: `ceil-div`, `ceil-div-u64`, `scaled` (48 + 42 + 49 vectors including `i64::MAX` and
`u64::MAX` edges, `E-u8-ceil-div` 65,536 cases, `E-scaled-grid` 136,565 cases). Not covered by the theorem:
the other production users of `ceil_div` (`encounters.rs`, `agent/.../craft.rs`, `making.rs`) and whether each
guarantees `b > 0`; the statement is about the helper. `i64::MIN` is outside the domain (assertion).

## Findings
none. Tried: negative dividend/zero divisor classes (`ceilDiv_domain` covers `a<0` and `b≤0` in one class,
matching the single assertion), carry overflow at `MAX/1` and `MAX/2`, `scaled` at `u32::MAX` ticks with rate
1, rate 0, `ticks = 0`, positive duration for `ticks = 1` at the largest rate (`rate = u32::MAX` gives 1, in
the corpus).
