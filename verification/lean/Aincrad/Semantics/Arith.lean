import Aincrad.Semantics.Outcome

/-!
Floor division by a positive divisor and checked 64-bit multiplication, and the
step results of the `a2_base::fixed` helpers stated over them.

Numbers are mathematical `Int`; the 64-bit limits appear only where the production
helper converts or checks.
-/

namespace Aincrad.Semantics

def i64Min : Int := -(2 ^ 63)
def i64Max : Int := 2 ^ 63 - 1

def FitsI64 (n : Int) : Prop := i64Min ≤ n ∧ n ≤ i64Max

instance (n : Int) : Decidable (FitsI64 n) := by unfold FitsI64; infer_instance

/-- Floor of `n / d`, characterised for a positive divisor by
`q * d ≤ n < (q + 1) * d` (see `floorDiv_spec`). -/
def floorDiv (n d : Int) : Int := Int.fdiv n d

/-- A multiplication whose mathematical product must fit in 64 bits; `none` is
overflow. -/
def checkedMul64 (a b : Int) : Option Int :=
  if FitsI64 (a * b) then some (a * b) else none

theorem floorDiv_spec (n d : Int) (h : 0 < d) :
    floorDiv n d * d ≤ n ∧ n < (floorDiv n d + 1) * d := by
  have hr := Int.fmod_add_fdiv_mul n d
  have h0 : 0 ≤ n.fmod d := Int.fmod_nonneg_of_pos n h
  have h1 : n.fmod d < d := Int.fmod_lt_of_pos n h
  unfold floorDiv
  rw [Int.add_mul, Int.one_mul]
  generalize n.fdiv d * d = m at *
  omega

/-- The floor is the only integer `q` with `q * d ≤ n < (q + 1) * d`. -/
theorem floorDiv_unique (n d q : Int) (h : 0 < d)
    (h1 : q * d ≤ n) (h2 : n < (q + 1) * d) : q = floorDiv n d := by
  have ⟨s1, s2⟩ := floorDiv_spec n d h
  have a : q < floorDiv n d + 1 := Int.lt_of_mul_lt_mul_right (Int.lt_of_le_of_lt h1 s2) (Int.le_of_lt h)
  have b : floorDiv n d < q + 1 := Int.lt_of_mul_lt_mul_right (Int.lt_of_le_of_lt s1 h2) (Int.le_of_lt h)
  omega

/-- For a positive divisor, Euclidean division (Rust `div_euclid`) is floor division. -/
theorem floorDiv_eq_ediv (n d : Int) (h : 0 < d) : floorDiv n d = n / d :=
  Int.fdiv_eq_ediv_of_nonneg n (Int.le_of_lt h)

theorem floorDiv_neg_one_thousandth : floorDiv (-1) 1000 = -1 := by decide

/-- Truncation toward zero is a different function: this is what a floor-to-truncation
mutation changes. -/
theorem tdiv_neg_one_thousandth : Int.tdiv (-1) 1000 = 0 := by decide

theorem floorDiv_ne_tdiv_neg_one_thousandth : floorDiv (-1) 1000 ≠ Int.tdiv (-1) 1000 := by
  decide

theorem checkedMul64_eq_none_iff (a b : Int) : checkedMul64 a b = none ↔ ¬ FitsI64 (a * b) := by
  unfold checkedMul64
  split <;> simp_all

theorem checkedMul64_eq_some_iff (a b p : Int) :
    checkedMul64 a b = some p ↔ p = a * b ∧ FitsI64 (a * b) := by
  unfold checkedMul64
  split <;> simp_all [eq_comm]

/-- Positive witness: a product at the limit is accepted. -/
theorem checkedMul64_max : checkedMul64 i64Max 1 = some i64Max := by decide

/-- Overflow: twice the largest value is reported, not wrapped. -/
theorem checkedMul64_overflow : checkedMul64 i64Max 2 = none := by decide

/-- `i64::MIN * -1` overflows although both factors fit. -/
theorem checkedMul64_min_neg_one : checkedMul64 i64Min (-1) = none := by decide

/-- Failure classes of the fixed-point helpers. Each is a violated precondition of the
production function, so each is an integrity failure. -/
inductive ArithFailure where
  | divisorNotPositive
  | productOverflow
  | quotientOverflow
  deriving Repr, DecidableEq

/-- The only value-dependent refusal: a fallible helper that reports quotient
overflow as an ordinary error. -/
inductive ArithRefusal where
  | quotientOverflow
  deriving Repr, DecidableEq

abbrev ArithOutcome := Outcome Int ArithRefusal ArithFailure

/-- `mul_div`: positive divisor first, then the i64 product, then floor division. -/
def mulDiv (a b c : Int) : ArithOutcome :=
  if c ≤ 0 then .integrityFailure .divisorNotPositive
  else match checkedMul64 a b with
    | none => .integrityFailure .productOverflow
    | some p => .applied (floorDiv p c)

/-- `mul_div_wide`: a full-width product, an i64 quotient. -/
def mulDivWide (a b c : Int) : ArithOutcome :=
  if c ≤ 0 then .integrityFailure .divisorNotPositive
  else
    let q := floorDiv (a * b) c
    if FitsI64 q then .applied q else .integrityFailure .quotientOverflow

/-- `try_mul_div_wide`: as `mulDivWide`, with quotient overflow returned as an error. -/
def tryMulDivWide (a b c : Int) : ArithOutcome :=
  if c ≤ 0 then .integrityFailure .divisorNotPositive
  else
    let q := floorDiv (a * b) c
    if FitsI64 q then .applied q else .refused .quotientOverflow

theorem mulDiv_applied_floor (a b c : Int) (hc : 0 < c) (hp : FitsI64 (a * b)) :
    mulDiv a b c = .applied (floorDiv (a * b) c) := by
  unfold mulDiv checkedMul64
  simp [hp, Int.not_le.mpr hc]

theorem mulDiv_divisor (a b c : Int) (hc : c ≤ 0) :
    mulDiv a b c = .integrityFailure .divisorNotPositive := by
  unfold mulDiv; simp [hc]

theorem mulDiv_product_overflow (a b c : Int) (hc : 0 < c) (hp : ¬ FitsI64 (a * b)) :
    mulDiv a b c = .integrityFailure .productOverflow := by
  unfold mulDiv checkedMul64
  simp [hp, Int.not_le.mpr hc]

theorem mulDiv_neg_one_thousandth : mulDiv (-1) 1 1000 = .applied (-1) := by decide

theorem mulDiv_max_times_two : mulDiv i64Max 2 1 = .integrityFailure .productOverflow := by decide

theorem mulDivWide_applied_floor (a b c : Int) (hc : 0 < c) (hq : FitsI64 (floorDiv (a * b) c)) :
    mulDivWide a b c = .applied (floorDiv (a * b) c) := by
  unfold mulDivWide
  simp [hq, Int.not_le.mpr hc]

theorem mulDivWide_quotient_overflow (a b c : Int) (hc : 0 < c)
    (hq : ¬ FitsI64 (floorDiv (a * b) c)) :
    mulDivWide a b c = .integrityFailure .quotientOverflow := by
  unfold mulDivWide
  simp [hq, Int.not_le.mpr hc]

theorem tryMulDivWide_quotient_overflow (a b c : Int) (hc : 0 < c)
    (hq : ¬ FitsI64 (floorDiv (a * b) c)) :
    tryMulDivWide a b c = .refused .quotientOverflow := by
  unfold tryMulDivWide
  simp [hq, Int.not_le.mpr hc]

/-- The wide product that does not fit in 64 bits is still accepted when the quotient does. -/
theorem mulDivWide_wide_product : mulDivWide i64Max i64Max i64Max = .applied i64Max := by decide

end Aincrad.Semantics
