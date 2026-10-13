import Aincrad.Semantics.Arith

/-!
Checked integer helpers of `a2_base::fixed`: exact results in the declared domain, the
exact failure class outside it.

Numbers are mathematical `Int`; a width appears only as a `Fits*` predicate where the
production function converts or checks. The step results of `mul_div`, `mul_div_wide`
and `try_mul_div_wide` are the arithmetic slice's (`Aincrad.Semantics.Arith`); this
module adds the unsigned-divisor and ceiling helpers, the battle duration rule built on
the ceiling, and the domain-qualified contracts (inputs are `i64`, never unbounded).
-/

set_option linter.unusedVariables false

namespace Aincrad.Foundation

open Aincrad.Semantics

def i32Min : Int := -(2 ^ 31)
def i32Max : Int := 2 ^ 31 - 1
def u32Max : Int := 2 ^ 32 - 1
def u64Max : Int := 2 ^ 64 - 1
def i128Min : Int := -(2 ^ 127)
def i128Max : Int := 2 ^ 127 - 1

def FitsI32 (n : Int) : Prop := i32Min ≤ n ∧ n ≤ i32Max
def FitsU32 (n : Int) : Prop := 0 ≤ n ∧ n ≤ u32Max
def FitsU64 (n : Int) : Prop := 0 ≤ n ∧ n ≤ u64Max
def FitsI128 (n : Int) : Prop := i128Min ≤ n ∧ n ≤ i128Max

instance (n : Int) : Decidable (FitsI32 n) := by unfold FitsI32; infer_instance
instance (n : Int) : Decidable (FitsU32 n) := by unfold FitsU32; infer_instance
instance (n : Int) : Decidable (FitsU64 n) := by unfold FitsU64; infer_instance
instance (n : Int) : Decidable (FitsI128 n) := by unfold FitsI128; infer_instance

/-- A checked narrowing (`try_from`, `checked_*`): the value when it fits, otherwise
the conversion is reported and nothing is truncated. -/
def narrowI32 (n : Int) : Option Int := if FitsI32 n then some n else none
def narrowU32 (n : Int) : Option Int := if FitsU32 n then some n else none

theorem narrowI32_eq_some_iff (n v : Int) : narrowI32 n = some v ↔ v = n ∧ FitsI32 n := by
  unfold narrowI32; split <;> simp_all [eq_comm]

theorem narrowU32_eq_some_iff (n v : Int) : narrowU32 n = some v ↔ v = n ∧ FitsU32 n := by
  unfold narrowU32; split <;> simp_all [eq_comm]

/-! ### Products and quotients (FND-01, FND-02) -/

/-- Every product of two `i64` values fits `i128`, including `i64::MIN * i64::MIN`, so
the wide helpers' intermediate product can never overflow. -/
theorem i64_product_fits_i128 (a b : Int) (ha : FitsI64 a) (hb : FitsI64 b) :
    FitsI128 (a * b) := by
  unfold FitsI64 i64Min i64Max at ha hb
  unfold FitsI128 i128Min i128Max
  have hn : (a * b).natAbs ≤ 2 ^ 63 * 2 ^ 63 := by
    rw [Int.natAbs_mul]
    exact Nat.mul_le_mul (by omega) (by omega)
  omega

/-- A positive divisor never grows the magnitude of the dividend: the floor quotient
of an `i64` product by a positive divisor is itself an `i64`. This is why `mul_div`
has no quotient-overflow class. -/
theorem floorDiv_fits_of_fits (p c : Int) (hc : 0 < c) (hp : FitsI64 p) :
    FitsI64 (floorDiv p c) := by
  have ⟨s1, s2⟩ := floorDiv_spec p c hc
  unfold FitsI64 i64Min i64Max at *
  generalize floorDiv p c = q at *
  have hq : 0 ≤ q → q ≤ q * c := fun h => by
    have := Int.mul_le_mul_of_nonneg_left (show 1 ≤ c by omega) h
    omega
  have hq' : q + 1 ≤ 0 → (q + 1) * c ≤ q + 1 := fun h => by
    have := Int.mul_le_mul_of_nonneg_left (show 1 ≤ c by omega) (show 0 ≤ -(q + 1) by omega)
    simp only [Int.neg_mul, Int.mul_one] at this
    omega
  constructor
  · by_cases h : q + 1 ≤ 0
    · have := hq' h; omega
    · omega
  · by_cases h : 0 ≤ q
    · have := hq h; omega
    · omega

/-- `mul_div` over its declared domain: `i64` inputs. The product is checked first,
then the floor quotient is returned and always fits. -/
theorem mulDiv_contract (a b c : Int) (ha : FitsI64 a) (hb : FitsI64 b) (hc : FitsI64 c) :
    (c ≤ 0 → mulDiv a b c = .integrityFailure .divisorNotPositive) ∧
    (0 < c → ¬ FitsI64 (a * b) → mulDiv a b c = .integrityFailure .productOverflow) ∧
    (0 < c → FitsI64 (a * b) →
      mulDiv a b c = .applied (floorDiv (a * b) c) ∧ FitsI64 (floorDiv (a * b) c) ∧
      floorDiv (a * b) c * c ≤ a * b ∧ a * b < (floorDiv (a * b) c + 1) * c) := by
  refine ⟨mulDiv_divisor a b c, mulDiv_product_overflow a b c, fun h hp => ?_⟩
  exact ⟨mulDiv_applied_floor a b c h hp, floorDiv_fits_of_fits _ _ h hp, (floorDiv_spec _ _ h).1,
    (floorDiv_spec _ _ h).2⟩

/-- `mul_div_wide` over `i64` inputs never fails on its product; its only value
dependent failure is a quotient outside `i64`. -/
theorem mulDivWide_contract (a b c : Int) (ha : FitsI64 a) (hb : FitsI64 b) (hc : FitsI64 c) :
    (c ≤ 0 → mulDivWide a b c = .integrityFailure .divisorNotPositive) ∧
    (0 < c → FitsI64 (floorDiv (a * b) c) → mulDivWide a b c = .applied (floorDiv (a * b) c)) ∧
    (0 < c → ¬ FitsI64 (floorDiv (a * b) c) →
      mulDivWide a b c = .integrityFailure .quotientOverflow) ∧
    FitsI128 (a * b) := by
  refine ⟨fun h => ?_, mulDivWide_applied_floor a b c, mulDivWide_quotient_overflow a b c,
    i64_product_fits_i128 a b ha hb⟩
  unfold mulDivWide; simp [h]

/-- `try_mul_div_wide` differs from `mul_div_wide` in exactly one place: a quotient
outside `i64` is returned as an error instead of a panic. A divisor that is not
positive is still a panic. -/
theorem tryMulDivWide_contract (a b c : Int) (ha : FitsI64 a) (hb : FitsI64 b) (hc : FitsI64 c) :
    (c ≤ 0 → tryMulDivWide a b c = .integrityFailure .divisorNotPositive) ∧
    (0 < c → FitsI64 (floorDiv (a * b) c) → tryMulDivWide a b c = .applied (floorDiv (a * b) c)) ∧
    (0 < c → ¬ FitsI64 (floorDiv (a * b) c) → tryMulDivWide a b c = .refused .quotientOverflow) := by
  refine ⟨fun h => ?_, fun h hq => ?_, tryMulDivWide_quotient_overflow a b c⟩
  · unfold tryMulDivWide; simp [h]
  · unfold tryMulDivWide; simp [hq, Int.not_le.mpr h]

/-- Where both are defined on a fitting product, the narrow and wide helpers agree. -/
theorem mulDiv_eq_mulDivWide (a b c : Int) (hc : 0 < c) (hp : FitsI64 (a * b)) :
    mulDiv a b c = mulDivWide a b c := by
  rw [mulDiv_applied_floor a b c hc hp,
    mulDivWide_applied_floor a b c hc (floorDiv_fits_of_fits _ _ hc hp)]

/-- Narrow and wide products are different contracts: here the narrow helper reports
a product overflow where the wide helper returns the exact quotient. -/
theorem narrow_wide_differ : mulDiv i64Max 2 2 = .integrityFailure .productOverflow ∧
    mulDivWide i64Max 2 2 = .applied i64Max := by decide

/-- The wide helper's most negative accepted quotient, and a quotient one past it. -/
theorem mulDivWide_min_quotient : mulDivWide i64Min i64Max i64Max = .applied i64Min := by decide

theorem mulDivWide_min_neg_one_overflows :
    mulDivWide i64Min (-1) 1 = .integrityFailure .quotientOverflow := by decide

theorem tryMulDivWide_min_neg_one_refused :
    tryMulDivWide i64Min (-1) 1 = .refused .quotientOverflow := by decide

theorem tryMulDivWide_zero_divisor_panics :
    tryMulDivWide 0 0 0 = .integrityFailure .divisorNotPositive := by decide

/-- Overflow comes before any later reduction: a product that does not fit the narrow
helper is refused although dividing it would fit. -/
theorem mulDiv_overflow_before_division :
    floorDiv (i64Max * 4) 4 = i64Max ∧ mulDiv i64Max 4 4 = .integrityFailure .productOverflow := by
  decide

/-- `mul_div_wide_u64`: `c` is any `u64` (the whole domain, above `i64::MAX` too). The
model body is that of `mul_div_wide`; the domain predicate is what differs. -/
def mulDivWideU64 (a b c : Int) : ArithOutcome :=
  if c ≤ 0 then .integrityFailure .divisorNotPositive
  else
    let q := floorDiv (a * b) c
    if FitsI64 q then .applied q else .integrityFailure .quotientOverflow

theorem mulDivWideU64_contract (a b c : Int) (ha : FitsI64 a) (hb : FitsI64 b) (hc : FitsU64 c) :
    (c = 0 → mulDivWideU64 a b c = .integrityFailure .divisorNotPositive) ∧
    (0 < c → FitsI64 (floorDiv (a * b) c) → mulDivWideU64 a b c = .applied (floorDiv (a * b) c)) ∧
    (0 < c → ¬ FitsI64 (floorDiv (a * b) c) →
      mulDivWideU64 a b c = .integrityFailure .quotientOverflow) := by
  unfold FitsU64 at hc
  refine ⟨fun h => ?_, fun h hq => ?_, fun h hq => ?_⟩
  · unfold mulDivWideU64; simp [h]
  · unfold mulDivWideU64; simp [hq, Int.not_le.mpr h]
  · unfold mulDivWideU64; simp [hq, Int.not_le.mpr h]

/-- Above `i64::MAX` the unsigned divisor is accepted where `mul_div_wide` has no
argument to pass: a divisor of `2^63` is a valid `u64`. -/
theorem mulDivWideU64_divisor_above_i64 :
    mulDivWideU64 i64Max 2 (2 ^ 63) = .applied 1 ∧ ¬ FitsI64 (2 ^ 63) := by decide

/-- The full `i64 * i64` product over the largest `u64` divisor. -/
theorem mulDivWideU64_extreme :
    mulDivWideU64 i64Min i64Min u64Max = .applied 4611686018427387904 := by decide

/-! ### Ceiling division (FND-03) -/

/-- Failure classes of the ceiling helpers. Each is one `assert!` of the production
function. -/
inductive CeilFailure where
  /-- `ceil_div` needs a non-negative dividend and a positive divisor in one assertion. -/
  | domainViolated
  /-- `ceil_div_u64` needs a positive divisor. -/
  | divisorNotPositive
  deriving Repr, DecidableEq

abbrev CeilOutcome := Outcome Int Empty CeilFailure

/-- `a.div_euclid(b) + (a.rem_euclid(b) != 0)`: the quotient plus a carry, which never
forms the sum `a + b - 1`. -/
def ceilQuot (a b : Int) : Int := floorDiv a b + if a % b ≠ 0 then 1 else 0

/-- `ceil_div`: `a.div_euclid(b) + (a.rem_euclid(b) != 0)`, which never forms `a + b - 1`. -/
def ceilDiv (a b : Int) : CeilOutcome :=
  if a < 0 ∨ b ≤ 0 then .integrityFailure .domainViolated
  else .applied (ceilQuot a b)

/-- `ceil_div_u64`: `a / b + (a % b != 0)` over `u64`. -/
def ceilDivU64 (a b : Int) : CeilOutcome :=
  if b ≤ 0 then .integrityFailure .divisorNotPositive
  else .applied (ceilQuot a b)

/-- The ceiling quotient is the least `q` with `a ≤ q * b`. -/
theorem ceilQuot_spec (a b : Int) (ha : 0 ≤ a) (hb : 0 < b) :
    a ≤ ceilQuot a b * b ∧ (ceilQuot a b - 1) * b < a := by
  have hm : floorDiv a b * b + a % b = a := by
    rw [floorDiv_eq_ediv a b hb, Int.mul_comm]; exact Int.mul_ediv_add_emod a b
  have h0 : 0 ≤ a % b := Int.emod_nonneg a (by omega)
  have h1 : a % b < b := Int.emod_lt_of_pos a hb
  unfold ceilQuot
  by_cases h : a % b = 0
  · simp only [h, ne_eq, not_true_eq_false, ite_false, Int.add_zero]
    constructor
    · omega
    · rw [Int.sub_mul]; omega
  · have h' : a % b ≠ 0 := h
    simp only [h', ne_eq, not_false_eq_true, ite_true]
    constructor
    · rw [Int.add_mul]; omega
    · rw [Int.add_sub_cancel]; omega

/-- The ceiling quotient lies between zero and the dividend. -/
theorem ceilQuot_between (a b : Int) (ha : 0 ≤ a) (hb : 0 < b) :
    0 ≤ ceilQuot a b ∧ ceilQuot a b ≤ a := by
  obtain ⟨h1, h2⟩ := ceilQuot_spec a b ha hb
  generalize ceilQuot a b = q at *
  constructor
  · by_cases hq : 0 ≤ q
    · exact hq
    · have := Int.mul_le_mul_of_nonneg_right (show q ≤ -1 by omega) (show 0 ≤ b by omega)
      omega
  · by_cases hq : 0 ≤ q - 1
    · have := Int.mul_le_mul_of_nonneg_left (show 1 ≤ b by omega) hq
      omega
    · omega

theorem ceilDiv_spec (a b : Int) (ha : 0 ≤ a) (hb : 0 < b) :
    ∃ q, ceilDiv a b = .applied q ∧ a ≤ q * b ∧ (q - 1) * b < a :=
  ⟨ceilQuot a b, by unfold ceilDiv; simp [Int.not_lt.mpr ha, Int.not_le.mpr hb],
    ceilQuot_spec a b ha hb⟩

/-- Positive work never rounds to zero time. -/
theorem ceilDiv_positive (a b : Int) (ha : 0 < a) (hb : 0 < b) :
    ∃ q, ceilDiv a b = .applied q ∧ 1 ≤ q := by
  obtain ⟨q, h, h1, h2⟩ := ceilDiv_spec a b (by omega) hb
  refine ⟨q, h, ?_⟩
  by_cases hq : 1 ≤ q
  · exact hq
  · have := Int.mul_le_mul_of_nonneg_right (show q ≤ 0 by omega) (show 0 ≤ b by omega)
    omega

theorem ceilDiv_zero_work (b : Int) (hb : 0 < b) : ceilDiv 0 b = .applied 0 := by
  unfold ceilDiv ceilQuot
  simp [Int.not_le.mpr hb, floorDiv]

/-- The quotient never exceeds the dividend, so adding the carry cannot overflow `i64`
or `u64`: the helper has no overflow class, which `a + b - 1` would have. -/
theorem ceilDiv_fits_i64 (a b : Int) (ha : FitsI64 a) (hnn : 0 ≤ a) (hb : 0 < b) :
    ceilDiv a b = .applied (ceilQuot a b) ∧ FitsI64 (ceilQuot a b) := by
  obtain ⟨h1, h2⟩ := ceilQuot_between a b hnn hb
  refine ⟨by unfold ceilDiv; simp [Int.not_lt.mpr hnn, Int.not_le.mpr hb], ?_⟩
  unfold FitsI64 i64Min i64Max at *
  omega

theorem ceilDivU64_fits_u64 (a b : Int) (ha : FitsU64 a) (hb : 0 < b) :
    ceilDivU64 a b = .applied (ceilQuot a b) ∧ FitsU64 (ceilQuot a b) := by
  obtain ⟨h1, h2⟩ := ceilQuot_between a b ha.1 hb
  refine ⟨by unfold ceilDivU64; simp [Int.not_le.mpr hb], ?_⟩
  have := ha.2
  unfold FitsU64 u64Max at *
  omega

theorem ceilDiv_domain (a b : Int) (h : a < 0 ∨ b ≤ 0) :
    ceilDiv a b = .integrityFailure .domainViolated := by
  unfold ceilDiv; simp [h]

theorem ceilDivU64_zero_divisor (a : Int) : ceilDivU64 a 0 = .integrityFailure .divisorNotPositive := by
  unfold ceilDivU64; simp

/-- The wrapped sum `a + b - 1` is what the helper avoids: at the maximum unsigned
dividend it leaves `u64`, while the quotient does not. -/
theorem ceilDivU64_without_sum : ceilDivU64 u64Max 2 = .applied (2 ^ 63) ∧ ¬ FitsU64 (u64Max + 2 - 1) := by
  decide

theorem ceilDivU64_max_by_one : ceilDivU64 u64Max 1 = .applied u64Max := by decide
theorem ceilDiv_max_by_one : ceilDiv i64Max 1 = .applied i64Max := by decide
theorem ceilDiv_exact : ceilDiv 14 7 = .applied 2 ∧ ceilDiv 15 7 = .applied 3 ∧ ceilDiv 1 7 = .applied 1 := by
  decide

/-! ### The battle duration rule built on the ceiling -/

inductive ScaledFailure where
  | rateNotPositive
  | durationOverflow
  deriving Repr, DecidableEq

/-- `a2_battle::num::scaled`: `ceil(ticks * 1000 / rate)` narrowed to `u32`. -/
def scaled (ticks rate : Int) : Outcome Int Empty ScaledFailure :=
  if rate ≤ 0 then .integrityFailure .rateNotPositive
  else
    let q := ceilQuot (ticks * 1000) rate
    if FitsU32 q then .applied q else .integrityFailure .durationOverflow

/-- A positive amount of work at any positive rate takes a positive duration, and the
duration is the least one whose work at that rate covers the request. -/
theorem scaled_contract (ticks rate : Int) (ht : FitsU32 ticks) (hr : 0 < rate) :
    (FitsU32 (ceilQuot (ticks * 1000) rate) →
      scaled ticks rate = .applied (ceilQuot (ticks * 1000) rate) ∧
      ticks * 1000 ≤ ceilQuot (ticks * 1000) rate * rate ∧
      (ceilQuot (ticks * 1000) rate - 1) * rate < ticks * 1000 ∧
      (0 < ticks → 1 ≤ ceilQuot (ticks * 1000) rate)) ∧
    (¬ FitsU32 (ceilQuot (ticks * 1000) rate) →
      scaled ticks rate = .integrityFailure .durationOverflow) := by
  have hn : 0 ≤ ticks * 1000 := by unfold FitsU32 at ht; omega
  obtain ⟨h1, h2⟩ := ceilQuot_spec (ticks * 1000) rate hn hr
  refine ⟨fun hf => ⟨?_, h1, h2, fun hp => ?_⟩, fun hf => ?_⟩
  · unfold scaled; simp [Int.not_le.mpr hr, hf]
  · by_cases hq1 : 1 ≤ ceilQuot (ticks * 1000) rate
    · exact hq1
    · have := Int.mul_le_mul_of_nonneg_right (show ceilQuot (ticks * 1000) rate ≤ 0 by omega)
        (show 0 ≤ rate by omega)
      omega
  · unfold scaled; simp [Int.not_le.mpr hr, hf]

/-- `scaled` at the edge of `u32`: `u32::MAX` ticks at rate 1000 is exact, at rate 1
it overflows the duration type and is an integrity failure, not a truncation. -/
theorem scaled_u32_edges :
    scaled u32Max 1000 = .applied u32Max ∧
    scaled u32Max 1 = .integrityFailure .durationOverflow ∧
    scaled 0 1000 = .applied 0 ∧ scaled 1 2000 = .applied 1 ∧
    scaled 7 1300 = .applied 6 ∧ scaled 1 0 = .integrityFailure .rateNotPositive := by decide

end Aincrad.Foundation
