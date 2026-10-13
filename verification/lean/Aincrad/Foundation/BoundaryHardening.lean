import Aincrad.Foundation.Instant

/-!
The Rust `u32`/`u16` fields and `SimInstant::new` define these boundaries. This
module recasts them as bounded Lean inputs, with distinct stored and canonical
instant types; the hardening corpus compares the limits against production so a
drift in either language is detected.
-/

namespace Aincrad.Foundation

def minuteInputLimit : Nat := 2 ^ 32
def fractionFieldLimit : Nat := 2 ^ 16
def canonicalFractionLimit : Nat := 60000

def boundedInput (limit value : Nat) : Option (Fin limit) :=
  if h : value < limit then some ⟨value, h⟩ else none

structure StoredInstant where
  minute : Fin minuteInputLimit
  fraction : Fin fractionFieldLimit

structure CanonicalInstant where
  minute : Fin minuteInputLimit
  fraction : Fin canonicalFractionLimit

/-- The wire-width admission before a `u32` minute and `u16` fraction exist. -/
def admitStoredInstant (minute fraction : Nat) : Option StoredInstant := do
  let minute ← boundedInput minuteInputLimit minute
  let fraction ← boundedInput fractionFieldLimit fraction
  pure ⟨minute, fraction⟩

/-- Constructor validation applies the stricter millisecond-fraction limit. -/
def constructCanonicalInstant (stored : StoredInstant) : Option CanonicalInstant :=
  if h : stored.fraction.val < canonicalFractionLimit then
    some ⟨stored.minute, ⟨stored.fraction.val, h⟩⟩
  else none

def admitCanonicalInstant (minute fraction : Nat) : Option CanonicalInstant := do
  let stored ← admitStoredInstant minute fraction
  constructCanonicalInstant stored

def StoredInstant.toRaw (stored : StoredInstant) : RawInstant :=
  ⟨Int.ofNat stored.minute.val, Int.ofNat stored.fraction.val⟩

def normalizeStoredInstant (stored : StoredInstant) : InstantOutcome :=
  checkedAddMillis stored.toRaw 0

theorem stored_fields_admit_full_width_maxima :
    ∃ stored,
      admitStoredInstant (2 ^ 32 - 1) (2 ^ 16 - 1) = some stored ∧
      stored.minute.val = 2 ^ 32 - 1 ∧ stored.fraction.val = 2 ^ 16 - 1 := by
  refine ⟨⟨⟨2 ^ 32 - 1, by decide⟩, ⟨2 ^ 16 - 1, by decide⟩⟩, ?_, rfl, rfl⟩
  simp [admitStoredInstant, boundedInput, minuteInputLimit, fractionFieldLimit]

theorem stored_fields_reject_one_past_each_width :
    admitStoredInstant (2 ^ 32) 0 = none ∧
    admitStoredInstant 0 (2 ^ 16) = none := by
  decide

theorem canonical_constructor_keeps_the_full_minute_width :
    ∃ instant,
      admitCanonicalInstant (2 ^ 32 - 1) 59999 = some instant ∧
      instant.minute.val = 2 ^ 32 - 1 ∧ instant.fraction.val = 59999 := by
  refine ⟨⟨⟨2 ^ 32 - 1, by decide⟩, ⟨59999, by decide⟩⟩, ?_, rfl, rfl⟩
  simp [admitCanonicalInstant, admitStoredInstant, constructCanonicalInstant,
    boundedInput, minuteInputLimit, fractionFieldLimit, canonicalFractionLimit]
  <;> ext <;> rfl

theorem constructor_rejects_stored_fractions_at_and_above_sixty_thousand :
    admitCanonicalInstant 0 60000 = none ∧
    admitCanonicalInstant 0 (2 ^ 16 - 1) = none ∧
    admitCanonicalInstant 0 59999 ≠ none := by
  decide

theorem literal_fraction_sixty_thousand_normalizes_to_next_minute :
    normalizeStoredInstant ⟨⟨0, by decide⟩, ⟨60000, by decide⟩⟩ =
      .applied ⟨1, 0⟩ := by
  decide

theorem literal_fraction_sixty_thousand_and_one_normalizes_exactly :
    normalizeStoredInstant ⟨⟨0, by decide⟩, ⟨60001, by decide⟩⟩ =
      .applied ⟨1, 1⟩ := by
  decide

/-- A reachable raw-field horizon pair has lexicographic order but a negative
millisecond difference. The current floor model rejects its negative tick count;
truncation toward zero would admit zero. -/
theorem raw_horizon_rounding_boundary :
    RawFits ⟨0, 60001⟩ ∧ RawFits ⟨1, 0⟩ ∧
    ¬ lexLt ⟨1, 0⟩ ⟨0, 60001⟩ ∧
    fine ⟨1, 0⟩ - fine ⟨0, 60001⟩ = -1 ∧
    horizonTick ⟨0, 60001⟩ ⟨1, 0⟩ 100 = .refused .tickHorizonOverflow ∧
    Aincrad.Semantics.floorDiv (-1) 100 = -1 ∧ Int.tdiv (-1) 100 = 0 := by
  decide

theorem canonical_horizon_positive_control :
    horizonTick ⟨0, 59900⟩ ⟨1, 0⟩ 100 = .applied 1 := by
  decide

end Aincrad.Foundation
