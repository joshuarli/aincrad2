import Aincrad.Foundation.Curve
import Aincrad.Foundation.Instant
import Aincrad.Foundation.Identity
import Aincrad.Foundation.Collections
import Aincrad.Foundation.Rng

/-!
Deliberately weakened variants of the foundation contracts, each shown false by a
concrete counterexample. They are not registered theorems: they exist so that a reader
(and a reviewer) can see that every contract statement excludes a plausible, wrong
reading, and what the cheapest instance of that wrong reading is.
-/

set_option linter.unusedVariables false

namespace Aincrad.Foundation.Weakened

open Aincrad.Semantics Aincrad.Foundation

/-! ### Arithmetic -/

/-- "The narrow helper truncates toward zero." -/
theorem not_truncation :
    ¬ ∀ a b c : Int, 0 < c → FitsI64 (a * b) → mulDiv a b c = .applied (Int.tdiv (a * b) c) := by
  intro h
  have := h (-1) 1 1000 (by decide) (by decide)
  revert this; decide

/-- "The narrow helper is total on `i64` inputs with a positive divisor." -/
theorem not_narrow_total :
    ¬ ∀ a b c : Int, FitsI64 a → FitsI64 b → 0 < c → ∃ q, mulDiv a b c = .applied q := by
  intro h
  obtain ⟨q, hq⟩ := h i64Max 2 1 (by decide) (by decide) (by decide)
  have e : mulDiv i64Max 2 1 = .integrityFailure .productOverflow := by decide
  rw [e] at hq; cases hq

/-- "The wide helper is total on `i64` inputs with a positive divisor." -/
theorem not_wide_total :
    ¬ ∀ a b c : Int, FitsI64 a → FitsI64 b → 0 < c → ∃ q, mulDivWide a b c = .applied q := by
  intro h
  obtain ⟨q, hq⟩ := h i64Min (-1) 1 (by decide) (by decide) (by decide)
  have e : mulDivWide i64Min (-1) 1 = .integrityFailure .quotientOverflow := by decide
  rw [e] at hq; cases hq

/-- "`try_mul_div_wide` returns an error for every bad input." -/
theorem not_try_total_error :
    ¬ ∀ a b c : Int, ∀ r, tryMulDivWide a b c ≠ .integrityFailure r := by
  intro h
  exact h 0 0 0 .divisorNotPositive (by decide)

/-- "`a + b - 1` is a safe way to round up over `u64`." -/
theorem not_sum_form_safe : ¬ ∀ a b : Int, FitsU64 a → FitsU64 b → 0 < b → FitsU64 (a + b - 1) := by
  intro h
  have := h u64Max 2 (by decide) (by decide) (by decide)
  revert this; decide

/-- "The ceiling helper accepts a negative dividend." -/
theorem not_ceil_accepts_negative : ¬ ∀ a b : Int, 0 < b → ∃ q, ceilDiv a b = .applied q := by
  intro h
  obtain ⟨q, hq⟩ := h (-1) 1 (by decide)
  have e : ceilDiv (-1) 1 = .integrityFailure .domainViolated := by decide
  rw [e] at hq; cases hq

/-! ### Bounded values and curves -/

/-- "The decoder clamps like the constructor." -/
theorem not_decoder_clamps :
    ¬ ∀ v : Int, permilleDecode v = .applied (permilleNew v) := by
  intro h
  have := h 1001
  revert this; decide

/-- "Score addition is exact." -/
theorem not_score_exact :
    ¬ ∀ a b : Int, FitsI32 a → FitsI32 b → scoreAdd a b = a + b := by
  intro h
  have := h i32Max 1 (by decide) (by decide)
  revert this; decide

/-- "Score addition is associative." -/
theorem not_score_associative :
    ¬ ∀ a b c : Int, scoreAdd (scoreAdd a b) c = scoreAdd a (scoreAdd b c) := by
  intro h
  have := h i32Max 1 (-1)
  revert this; decide

/-- "Any strictly ascending list of two to eight points is safe to evaluate": the
interior product check is what excludes this pair, which would panic inside `mul_div`
one step from its right end. -/
theorem not_ascending_is_enough :
    curveValid [(i32Min, i32Min), (i32Max, i32Max)] = false ∧
    curveEval [(i32Min, i32Min), (i32Max, i32Max)] (i32Max - 1) = none := by decide

/-! ### Time -/

/-- "Advancing the clock never fails." -/
theorem not_plus_minutes_total :
    ¬ ∀ t m : Int, FitsU32 t → FitsU32 m → ∃ v, plusMinutes t m = .applied v := by
  intro h
  obtain ⟨v, hv⟩ := h u32Max 1 (by decide) (by decide)
  have e : plusMinutes u32Max 1 = .integrityFailure .simulationTimeOverflow := by decide
  rw [e] at hv; cases hv

/-- "Every stored instant is a canonical one": the struct literal contradicts it. -/
theorem not_every_stored_instant_canonical : ¬ ∀ i : RawInstant, RawFits i → Canonical i := by
  intro h
  have := h ⟨0, 60000⟩ (by decide)
  revert this; decide

/-- "The derived lexicographic order is the order of time on stored instants." -/
theorem not_order_agrees_on_stored :
    ¬ ∀ a b : RawInstant, RawFits a → RawFits b → (lexLt a b ↔ fine a < fine b) := by
  intro h
  have := h ⟨5, 60000⟩ ⟨6, 0⟩ (by decide) (by decide)
  revert this; decide

/-- "The point on the millisecond axis identifies a stored instant." -/
theorem not_fine_injective :
    ¬ ∀ a b : RawInstant, RawFits a → RawFits b → fine a = fine b → a = b := by
  intro h
  have := h ⟨5, 60000⟩ ⟨6, 0⟩ (by decide) (by decide) (by decide)
  revert this; decide

/-- "The whole minutes of a tick advance always fit `u32`." -/
theorem not_tick_minutes_fit :
    ¬ ∀ tick millis : Int, FitsU32 tick → FitsU16 millis → FitsU32 (tick * millis / 60000) := by
  intro h
  have := h u32Max 65535 (by decide) (by decide)
  revert this; decide

/-! ### Identity and collections -/

/-- "A counter allocation never fails." -/
theorem not_counter_total :
    ¬ ∀ n : Int, ∃ r, allocCounter .checkedNamed u32Max n = .applied r := by
  intro h
  obtain ⟨r, hr⟩ := h u32Max
  have e : allocCounter .checkedNamed u32Max u32Max = .integrityFailure .exhaustedNamed := by decide
  rw [e] at hr; cases hr

/-- "The truncating `as u8` cast is injective on part indices." -/
theorem not_cast_injective : ¬ ∀ i j : Int, castU8 i = castU8 j → i = j := by
  intro h
  have := h 256 0 (by decide)
  revert this; decide

/-- "The maximum identity is never issued, whatever the shape": false for a bump that is
used after it is made (`World::schedule`, `wake_gen`). -/
theorem not_maximum_never_issued_under_pre_bump :
    ¬ ∀ n id next : Int, allocPreBump .checkedNamed u64Max n = .applied (id, next) → id < u64Max := by
  intro h
  have := h (u64Max - 1) u64Max u64Max (by decide)
  revert this; decide

/-- "A bounded push always succeeds." -/
theorem not_push_total : ¬ ∀ (cap : Nat) (l : List Nat) (v : Nat), ∃ l', tryPush cap l v = .applied l' := by
  intro h
  obtain ⟨l', hl⟩ := h 1 [0] 1
  have e : tryPush 1 [0] 1 = .refused (.pushRejected 1) := by decide
  rw [e] at hl; cases hl

/-- "`retain` keeps the length." -/
theorem not_retain_keeps_length :
    ¬ ∀ (keep : Nat → Bool) (l : List Nat), (retain keep l).length = l.length := by
  intro h
  have := h (fun _ => false) [1]
  revert this; decide

/-! ### Random streams -/

/-- "The decoder only tests the upper bound" (the old model): a negative is refused by
the `u16` read. -/
theorem not_decoder_accepts_negative :
    ¬ ∀ v : Int, permilleDecode v = (if v > 1000 then .refused .outOfRange else .applied v) := by
  intro h
  have := h (-1)
  revert this; decide

/-- "A prefix is enough for an append-only table": an appended entry may reuse a
discriminant, two purposes on one stream. -/
theorem not_prefix_is_enough :
    ¬ ∀ extra : List (String × Nat),
        List.IsPrefix worldTags (worldTags ++ extra) → AppendOnly worldTags (worldTags ++ extra) := by
  intro h
  have := h [("duplicate", 3)] (List.prefix_append _ _)
  revert this; decide

/-- One shared generator for every request (the wrong reading of "keyed streams"): an
extra request elsewhere shifts every later reply. -/
def sharedReplies (seed : UInt64) (rs : List (UInt64 × UInt64 × UInt64)) : List UInt32 :=
  (stream seed 0 0 0).take rs.length

theorem not_shared_generator :
    ¬ ∀ (seed : UInt64) (r0 r1 : UInt64 × UInt64 × UInt64),
        sharedReplies seed [r1] = (sharedReplies seed [r0, r1]).drop 1 := by
  intro h
  have := h 0 (1, 0, 0) (2, 0, 0)
  revert this; decide

/-- "Distinct seed and tag pairs give distinct keys." -/
theorem not_key_unique_across_coordinates :
    ¬ ∀ s1 t1 s2 t2 a b : UInt64, streamKey s1 t1 a b = streamKey s2 t2 a b → s1 = s2 ∧ t1 = t2 := by
  intro h
  have := h 0 1 (splitmix64 1 ^^^ splitmix64 2) 2 7 9
  revert this; decide

/-- "A bounded draw is always a single raw draw." -/
theorem not_range_single_draw :
    ¬ ∀ seed : UInt64, (rangeFuel 1 (stream seed 1 0 0) 0 3000000000).pair ≠ none := by
  intro h
  exact h 2 (by decide)

/-- "The raw `hit` tag is one of the world tags." -/
theorem not_raw_tag_is_a_world_tag : ¬ rawHitTag ∈ worldTags.map (·.2) := by decide

end Aincrad.Foundation.Weakened
