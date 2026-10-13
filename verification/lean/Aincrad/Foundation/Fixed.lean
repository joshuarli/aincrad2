import Aincrad.Foundation.Integer

/-!
The bounded value types and the piecewise-linear curve of `a2_base::fixed`.

`Permille` and `Signed` are clamped by their constructors and rejected out of range by
their decoders: two different contracts, stated separately. `Score` saturates on
addition and has no semantic range at all. A `Curve` is valid only when its interior
interpolation products are checked.
-/

set_option linter.unusedVariables false

namespace Aincrad.Foundation

open Aincrad.Semantics

def i16Min : Int := -(2 ^ 15)
def i16Max : Int := 2 ^ 15 - 1
def u16Max : Int := 2 ^ 16 - 1

def FitsU16 (n : Int) : Prop := 0 ≤ n ∧ n ≤ u16Max
def FitsI16 (n : Int) : Prop := i16Min ≤ n ∧ n ≤ i16Max

instance (n : Int) : Decidable (FitsU16 n) := by unfold FitsU16; infer_instance
instance (n : Int) : Decidable (FitsI16 n) := by unfold FitsI16; infer_instance

/-- A decoder's ordinary rejection of a value that is outside the type's range. -/
inductive DecodeRefusal where
  | outOfRange
  deriving Repr, DecidableEq

abbrev DecodeOutcome := Outcome Int DecodeRefusal Empty

/-! ### `Permille` and `Signed` (FND-04) -/

/-- `Permille::new`: clamps an `i32` into `0..=1000`. -/
def permilleNew (v : Int) : Int := if v < 0 then 0 else if v > 1000 then 1000 else v

/-- `Permille`'s deserializer: reads a `u16` and rejects above 1000, never clamps. The
`u16` read refuses a negative integer before the range test, so a negative is refused
here too. -/
def permilleDecode (v : Int) : DecodeOutcome :=
  if v < 0 ∨ v > 1000 then .refused .outOfRange else .applied v

/-- `Signed::new`: clamps an `i32` into `-1000..=1000`. -/
def signedNew (v : Int) : Int := if v < -1000 then -1000 else if v > 1000 then 1000 else v

/-- `Signed`'s deserializer over an `i16`. -/
def signedDecode (v : Int) : DecodeOutcome :=
  if v < -1000 ∨ v > 1000 then .refused .outOfRange else .applied v

theorem permilleNew_range (v : Int) : 0 ≤ permilleNew v ∧ permilleNew v ≤ 1000 := by
  unfold permilleNew; split <;> (try split) <;> omega

theorem permilleNew_of_range (v : Int) (h : 0 ≤ v ∧ v ≤ 1000) : permilleNew v = v := by
  unfold permilleNew; split <;> (try split) <;> omega

theorem permilleNew_clamps (v : Int) :
    (v < 0 → permilleNew v = 0) ∧ (1000 < v → permilleNew v = 1000) := by
  unfold permilleNew; constructor <;> intro h <;> split <;> (try split) <;> omega

theorem signedNew_range (v : Int) : -1000 ≤ signedNew v ∧ signedNew v ≤ 1000 := by
  unfold signedNew; split <;> (try split) <;> omega

theorem signedNew_of_range (v : Int) (h : -1000 ≤ v ∧ v ≤ 1000) : signedNew v = v := by
  unfold signedNew; split <;> (try split) <;> omega

theorem signedNew_clamps (v : Int) :
    (v < -1000 → signedNew v = -1000) ∧ (1000 < v → signedNew v = 1000) := by
  unfold signedNew; constructor <;> intro h <;> split <;> (try split) <;> omega

/-- The decoder accepts exactly the in-range values, unchanged. -/
theorem permilleDecode_iff (v w : Int) :
    permilleDecode v = .applied w ↔ w = v ∧ 0 ≤ v ∧ v ≤ 1000 := by
  unfold permilleDecode; split <;> simp_all [eq_comm] <;> omega

theorem permilleDecode_refuses (v : Int) (h : v < 0 ∨ 1000 < v) :
    permilleDecode v = .refused .outOfRange := by
  unfold permilleDecode; simp [h]

theorem signedDecode_iff (v w : Int) :
    signedDecode v = .applied w ↔ w = v ∧ -1000 ≤ v ∧ v ≤ 1000 := by
  unfold signedDecode
  split <;> simp_all [eq_comm] <;> omega

theorem signedDecode_refuses (v : Int) (h : v < -1000 ∨ 1000 < v) :
    signedDecode v = .refused .outOfRange := by
  unfold signedDecode; simp [h]

/-- A decoded value is a fixed point of the constructor: a wire value that was accepted
is never changed by the clamp, so the two contracts agree wherever the decoder
answers. -/
theorem permilleDecode_then_new (v w : Int) (h : permilleDecode v = .applied w) :
    permilleNew w = w := by
  have := (permilleDecode_iff v w).1 h
  exact permilleNew_of_range w ⟨by omega, by omega⟩

theorem signedDecode_then_new (v w : Int) (h : signedDecode v = .applied w) :
    signedNew w = w := by
  have := (signedDecode_iff v w).1 h
  exact signedNew_of_range w ⟨by omega, by omega⟩

/-- The constructor and the decoder differ exactly outside the range: the same input
is clamped by one and rejected by the other. -/
theorem permille_clamp_versus_reject :
    permilleNew 1001 = 1000 ∧ permilleDecode 1001 = .refused .outOfRange ∧
    permilleNew (-1) = 0 ∧ permilleDecode (-1) = .refused .outOfRange ∧ permilleNew 1000 = 1000 ∧ permilleDecode 1000 = .applied 1000 := by
  decide

theorem signed_clamp_versus_reject :
    signedNew 1001 = 1000 ∧ signedDecode 1001 = .refused .outOfRange ∧
    signedNew (-1001) = -1000 ∧ signedDecode (-1001) = .refused .outOfRange ∧
    signedNew (-1000) = -1000 ∧ signedDecode (-1000) = .applied (-1000) := by
  decide

/-! ### `Score` -/

/-- `Score + Score`: `i32` saturating addition. -/
def scoreAdd (a b : Int) : Int :=
  if a + b > i32Max then i32Max else if a + b < i32Min then i32Min else a + b

/-- `Score`'s derived deserializer is that of `i32`: its only check is the width. -/
def scoreDecode (v : Int) : DecodeOutcome :=
  if FitsI32 v then .applied v else .refused .outOfRange

theorem scoreAdd_fits (a b : Int) : FitsI32 (scoreAdd a b) := by
  unfold scoreAdd FitsI32 i32Min i32Max; split <;> (try split) <;> omega

theorem scoreAdd_exact (a b : Int) (h : FitsI32 (a + b)) : scoreAdd a b = a + b := by
  unfold scoreAdd i32Min i32Max; unfold FitsI32 i32Min i32Max at h
  split <;> (try split) <;> omega

theorem scoreAdd_saturates (a b : Int) :
    (i32Max < a + b → scoreAdd a b = i32Max) ∧ (a + b < i32Min → scoreAdd a b = i32Min) := by
  unfold scoreAdd; unfold i32Min i32Max
  constructor <;> intro h <;> split <;> (try split) <;> omega

theorem scoreAdd_comm (a b : Int) : scoreAdd a b = scoreAdd b a := by
  unfold scoreAdd; rw [Int.add_comm]

theorem scoreAdd_mono (a b c : Int) (h : b ≤ c) : scoreAdd a b ≤ scoreAdd a c := by
  unfold scoreAdd; unfold i32Min i32Max; split <;> (try split) <;> (try split) <;> (try split) <;> omega

/-- `Score` has no semantic range: every `i32` is accepted, and nothing narrower. -/
theorem scoreDecode_accepts_every_i32 (v : Int) (h : FitsI32 v) : scoreDecode v = .applied v := by
  unfold scoreDecode; simp [h]

theorem scoreDecode_refuses_wide (v : Int) (h : ¬ FitsI32 v) :
    scoreDecode v = .refused .outOfRange := by
  unfold scoreDecode; simp [h]

theorem scoreAdd_overflow_witness : scoreAdd i32Max 1 = i32Max ∧ scoreAdd i32Min (-1) = i32Min := by
  decide

/-! ### `mul_pm` and `lerp` -/

/-- Floor of `x * n / d` for `0 ≤ n ≤ d` stays between `0` and `x`: a fraction of a
value is never outside the value's own interval. -/
theorem floorDiv_fraction_between (x n d : Int) (hd : 0 < d) (hn0 : 0 ≤ n) (hnd : n ≤ d) :
    (0 ≤ x → 0 ≤ floorDiv (x * n) d ∧ floorDiv (x * n) d ≤ x) ∧
    (x ≤ 0 → x ≤ floorDiv (x * n) d ∧ floorDiv (x * n) d ≤ 0) := by
  have ⟨s1, s2⟩ := floorDiv_spec (x * n) d hd
  generalize floorDiv (x * n) d = q at *
  constructor
  · intro hx
    have h1 : 0 ≤ x * n := Int.mul_nonneg hx hn0
    have h2 : x * n ≤ x * d := Int.mul_le_mul_of_nonneg_left hnd hx
    constructor
    · by_cases h : 0 ≤ q
      · exact h
      · have := Int.mul_le_mul_of_nonneg_right (show q + 1 ≤ 0 by omega) (show 0 ≤ d by omega)
        omega
    · by_cases h : q ≤ x
      · exact h
      · have := Int.mul_le_mul_of_nonneg_right (show x + 1 ≤ q by omega) (show 0 ≤ d by omega)
        have : (x + 1) * d = x * d + d := by rw [Int.add_mul]; simp
        omega
  · intro hx
    have h1 : x * n ≤ 0 := by
      have := Int.mul_nonneg (show 0 ≤ -x by omega) hn0
      rw [Int.neg_mul] at this; omega
    have h2 : x * d ≤ x * n := by
      have := Int.mul_le_mul_of_nonneg_left hnd (show 0 ≤ -x by omega)
      simp only [Int.neg_mul] at this; omega
    constructor
    · by_cases h : x ≤ q
      · exact h
      · have := Int.mul_le_mul_of_nonneg_right (show q + 1 ≤ x by omega) (show 0 ≤ d by omega)
        have : (q + 1) * d ≤ x * d := by assumption
        omega
    · by_cases h : q ≤ 0
      · exact h
      · have := Int.mul_le_mul_of_nonneg_right (show 1 ≤ q by omega) (show 0 ≤ d by omega)
        omega

/-- `mul_pm(x, p)` for an `i32` `x` and a `Permille` `p`: the narrow helper's product
cannot overflow and the quotient is between `0` and `x`, so the narrowing to `i32`
(`"fits by construction"`) cannot fail. -/
theorem mulPm_total (x p : Int) (hx : FitsI32 x) (hp : 0 ≤ p ∧ p ≤ 1000) :
    ∃ q, mulDiv x p 1000 = .applied q ∧ FitsI32 q ∧
      (0 ≤ x → 0 ≤ q ∧ q ≤ x) ∧ (x ≤ 0 → x ≤ q ∧ q ≤ 0) := by
  have hprod : FitsI64 (x * p) := by
    unfold FitsI32 i32Min i32Max at hx
    unfold FitsI64 i64Min i64Max
    have : (x * p).natAbs ≤ 2 ^ 31 * 1000 := by
      rw [Int.natAbs_mul]; exact Nat.mul_le_mul (by omega) (by omega)
    omega
  obtain ⟨b1, b2⟩ := floorDiv_fraction_between x p 1000 (by omega) hp.1 hp.2
  refine ⟨floorDiv (x * p) 1000, mulDiv_applied_floor x p 1000 (by omega) hprod, ?_, b1, b2⟩
  unfold FitsI32 i32Min i32Max at *
  by_cases h : 0 ≤ x
  · have := b1 h; omega
  · have := b2 (by omega); omega

/-- `lerp(a, b, t)` for `i32` endpoints and a `Permille`: the offset lies between `0`
and `b - a`, so `a + offset` lies between `a` and `b` and fits `i32`. -/
theorem lerp_total (a b t : Int) (ha : FitsI32 a) (hb : FitsI32 b) (ht : 0 ≤ t ∧ t ≤ 1000) :
    ∃ d, mulDiv (b - a) t 1000 = .applied d ∧ FitsI32 (a + d) ∧
      ((a ≤ b → a ≤ a + d ∧ a + d ≤ b) ∧ (b ≤ a → b ≤ a + d ∧ a + d ≤ a)) := by
  have hprod : FitsI64 ((b - a) * t) := by
    unfold FitsI32 i32Min i32Max at *
    unfold FitsI64 i64Min i64Max
    have : ((b - a) * t).natAbs ≤ 2 ^ 32 * 1000 := by
      rw [Int.natAbs_mul]; exact Nat.mul_le_mul (by omega) (by omega)
    omega
  obtain ⟨b1, b2⟩ := floorDiv_fraction_between (b - a) t 1000 (by omega) ht.1 ht.2
  refine ⟨floorDiv ((b - a) * t) 1000, mulDiv_applied_floor (b - a) t 1000 (by omega) hprod,
    ?_, ?_, ?_⟩
  · unfold FitsI32 i32Min i32Max at *
    by_cases h : a ≤ b
    · have := b1 (by omega); omega
    · have := b2 (by omega); omega
  · intro h; have := b1 (by omega); omega
  · intro h; by_cases h2 : a = b
    · subst h2; have := b1 (by omega); omega
    · have := b2 (by omega); omega

theorem mulPm_floor_witness : mulDiv (-1) 500 1000 = .applied (-1) ∧
    mulDiv 250 500 1000 = .applied 125 := by decide

end Aincrad.Foundation
