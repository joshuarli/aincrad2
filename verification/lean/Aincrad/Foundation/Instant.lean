import Aincrad.Foundation.Fixed

/-!
`SimTime` (whole minutes, `u32`) and `SimInstant` (minute plus a sub-minute fraction in
milliseconds) of `a2_base::time`, and the conversions the simulation builds on them.

The fraction field is a `u16` in production, so a struct literal can hold a value the
constructor and the deserializer refuse (`>= 60_000`). `RawInstant` is the field pair as
stored; `Canonical` is the set the constructor accepts. Both are modeled so the bypass is
a stated, provable difference rather than a silent assumption.
-/

set_option linter.unusedVariables false

namespace Aincrad.Foundation

open Aincrad.Semantics

def minutesPerDay : Int := 1440
def t0MinuteOfDay : Int := 1080

/-! ### `SimTime` -/

inductive TimeFailure where
  | simulationTimeOverflow
  deriving Repr, DecidableEq

/-- `SimTime::plus_minutes`: exact `u32` addition, an integrity failure at overflow. -/
def plusMinutes (t m : Int) : Outcome Int Empty TimeFailure :=
  if FitsU32 (t + m) then .applied (t + m) else .integrityFailure .simulationTimeOverflow

/-- `SimTime::day`, computed in `u64` and cast to `u32`. -/
def simDay (t : Int) : Int := (t + t0MinuteOfDay) / minutesPerDay

/-- `SimTime::minute_of_day`. -/
def simMinuteOfDay (t : Int) : Int := (t + t0MinuteOfDay) % minutesPerDay

theorem plusMinutes_exact (t m : Int) (ht : FitsU32 t) (hm : FitsU32 m)
    (h : t + m ≤ u32Max) : plusMinutes t m = .applied (t + m) := by
  unfold plusMinutes
  have : FitsU32 (t + m) := by unfold FitsU32 at *; omega
  simp [this]

theorem plusMinutes_overflow (t m : Int) (h : u32Max < t + m) :
    plusMinutes t m = .integrityFailure .simulationTimeOverflow := by
  unfold plusMinutes
  have : ¬ FitsU32 (t + m) := by unfold FitsU32; omega
  simp [this]

/-- There is no saturation: an accepted advance is never earlier than `t + m`. -/
theorem plusMinutes_never_clamps (t m v : Int) (ht : FitsU32 t) (hm : FitsU32 m)
    (h : plusMinutes t m = .applied v) : v = t + m := by
  unfold plusMinutes at h
  split at h
  · cases h; rfl
  · cases h

theorem plusMinutes_zero (t : Int) (ht : FitsU32 t) : plusMinutes t 0 = .applied t := by
  unfold plusMinutes
  have : FitsU32 (t + 0) := by simpa using ht
  simpa using this

theorem plusMinutes_end_of_time :
    plusMinutes u32Max 0 = .applied u32Max ∧ plusMinutes (u32Max - 1) 1 = .applied u32Max ∧
    plusMinutes u32Max 1 = .integrityFailure .simulationTimeOverflow ∧
    plusMinutes 1 u32Max = .integrityFailure .simulationTimeOverflow := by decide

/-- The day and the minute of day reconstruct the clock, and both projections fit
`u32` over the whole clock. -/
theorem day_minute_reconstruct (t : Int) (ht : FitsU32 t) :
    simDay t * minutesPerDay + simMinuteOfDay t = t + t0MinuteOfDay ∧
    0 ≤ simMinuteOfDay t ∧ simMinuteOfDay t < minutesPerDay ∧ FitsU32 (simDay t) := by
  unfold simDay simMinuteOfDay minutesPerDay t0MinuteOfDay FitsU32 u32Max at *
  omega

theorem day_at_end_of_time : simDay u32Max = 2982616 ∧ simMinuteOfDay u32Max = 1335 := by decide

theorem day_boundaries : simDay 0 = 0 ∧ simMinuteOfDay 0 = 1080 ∧
    simDay 360 = 1 ∧ simMinuteOfDay 360 = 0 ∧ simDay 359 = 0 ∧ simMinuteOfDay 359 = 1439 := by
  decide

/-! ### `SimInstant` -/

structure RawInstant where
  minute : Int
  sub : Int
  deriving Repr, DecidableEq

/-- The pair is stored in `u32` and `u16`. -/
def RawFits (i : RawInstant) : Prop := FitsU32 i.minute ∧ FitsU16 i.sub

/-- What `SimInstant::new` and the deserializer accept. -/
def Canonical (i : RawInstant) : Prop := RawFits i ∧ i.sub < 60000

instance (i : RawInstant) : Decidable (RawFits i) := by unfold RawFits; infer_instance
instance (i : RawInstant) : Decidable (Canonical i) := by unfold Canonical; infer_instance

/-- The point on the millisecond axis. -/
def fine (i : RawInstant) : Int := i.minute * 60000 + i.sub

inductive InstantRefusal where
  | subminuteOutOfRange
  | fineClockOverflow
  | timelineOverflow
  /-- `horizon_tick`: the tick length is zero. -/
  | tickNotPositive
  /-- `horizon_tick`: the horizon sorts before the anchor under the derived order. -/
  | horizonPrecedesAnchor
  /-- `horizon_tick`: the whole ticks do not fit `u32`. -/
  | tickHorizonOverflow
  deriving Repr, DecidableEq

abbrev InstantOutcome := Outcome RawInstant InstantRefusal Empty

/-- `SimInstant::new` (and the deserializer, which calls it after reading the fields). -/
def instantNew (minute sub : Int) : InstantOutcome :=
  if sub ≥ 60000 then .refused .subminuteOutOfRange else .applied ⟨minute, sub⟩

/-- `SimInstant::checked_add_millis`, over any stored pair (a literal included). -/
def checkedAddMillis (i : RawInstant) (ms : Int) : InstantOutcome :=
  let total := i.sub + ms
  let minutes := total / 60000
  if ¬ FitsU32 minutes then .refused .fineClockOverflow
  else
    let minute := i.minute + minutes
    if ¬ FitsU32 minute then .refused .fineClockOverflow
    else instantNew minute (total % 60000)

theorem fine_mk (m s : Int) : fine ⟨m, s⟩ = m * 60000 + s := rfl

def fromSimTime (t : Int) : RawInstant := ⟨t, 0⟩

def lexLt (a b : RawInstant) : Prop :=
  a.minute < b.minute ∨ (a.minute = b.minute ∧ a.sub < b.sub)

instance (a b : RawInstant) : Decidable (lexLt a b) := by unfold lexLt; infer_instance

theorem instantNew_canonical (minute sub : Int) (hm : FitsU32 minute) (hs : FitsU16 sub)
    (h : sub < 60000) : instantNew minute sub = .applied ⟨minute, sub⟩ := by
  unfold instantNew; simp [Int.not_le.mpr h]

theorem instantNew_refuses (minute sub : Int) (h : 60000 ≤ sub) :
    instantNew minute sub = .refused .subminuteOutOfRange := by
  unfold instantNew; simp [h]

/-- A refused value is exactly the one a literal can still hold: `60_000 ..= 65_535`
fit `u16` and are refused by the constructor and the deserializer. -/
theorem instantNew_refuses_59999_60000 :
    instantNew 0 59999 = .applied ⟨0, 59999⟩ ∧ instantNew 0 60000 = .refused .subminuteOutOfRange ∧
    FitsU16 60000 ∧ ¬ Canonical ⟨0, 60000⟩ ∧ RawFits ⟨0, 60000⟩ := by decide

/-- The constructor is the canonical set: whatever it accepts is canonical. -/
theorem instantNew_applied_canonical (minute sub : Int) (hm : FitsU32 minute) (hs : FitsU16 sub)
    (i : RawInstant) (h : instantNew minute sub = .applied i) : Canonical i := by
  unfold instantNew at h
  split at h
  · cases h
  · cases h; unfold Canonical RawFits; simp_all <;> omega

theorem fromSimTime_canonical (t : Int) (ht : FitsU32 t) : Canonical (fromSimTime t) := by
  unfold fromSimTime Canonical RawFits FitsU16 u16Max
  show (FitsU32 t ∧ 0 ≤ (0 : Int) ∧ (0 : Int) ≤ u16Max) ∧ (0 : Int) < 60000
  exact ⟨⟨ht, by decide, by decide⟩, by decide⟩

/-- For canonical instants the derived lexicographic order is the order of time. -/
theorem canonical_order_agrees (a b : RawInstant) (ha : Canonical a) (hb : Canonical b) :
    lexLt a b ↔ fine a < fine b := by
  unfold lexLt fine Canonical RawFits FitsU16 at *
  omega

/-- The bypass: a struct literal with `subminute_millis = 60_000` is a stored value whose
point on the time axis equals that of the next minute, yet it is a different value and
it sorts before it; the derived order disagrees with time. -/
theorem literal_bypass :
    RawFits ⟨5, 60000⟩ ∧ ¬ Canonical ⟨5, 60000⟩ ∧
    fine ⟨5, 60000⟩ = fine ⟨6, 0⟩ ∧ (⟨5, 60000⟩ : RawInstant) ≠ ⟨6, 0⟩ ∧
    lexLt ⟨5, 60000⟩ ⟨6, 0⟩ ∧ lexLt ⟨5, 59999⟩ ⟨5, 60000⟩ := by decide

/-- `checked_add_millis` is exact on the millisecond axis, produces a canonical instant,
and refuses precisely when the sum leaves the `u32`-minute clock. Over any stored pair
(a literal included) it renormalizes. -/
theorem checkedAddMillis_contract (i : RawInstant) (ms : Int) (hi : RawFits i)
    (hms : FitsU32 ms) :
    (fine i + ms < 60000 * (u32Max + 1) →
      ∃ r, checkedAddMillis i ms = .applied r ∧ Canonical r ∧ fine r = fine i + ms) ∧
    (60000 * (u32Max + 1) ≤ fine i + ms →
      checkedAddMillis i ms = .refused .fineClockOverflow) := by
  obtain ⟨⟨hm0, hm1⟩, ⟨hs0, hs1⟩⟩ := hi
  obtain ⟨hn0, hn1⟩ := hms
  unfold u32Max at hm1 hn1
  unfold u16Max at hs1
  have k1 : FitsU32 ((i.sub + ms) / 60000) := by
    unfold FitsU32 u32Max; omega
  have k3 : (i.sub + ms) % 60000 < 60000 := by
    omega
  constructor
  · intro h
    unfold fine u32Max at h
    have k2 : FitsU32 (i.minute + (i.sub + ms) / 60000) := by
      unfold FitsU32 u32Max; omega
    refine ⟨⟨i.minute + (i.sub + ms) / 60000, (i.sub + ms) % 60000⟩, ?_, ?_, ?_⟩
    · simp [checkedAddMillis, instantNew, k1, k2, Int.not_le.mpr k3]
    · unfold Canonical RawFits FitsU16 u16Max
      refine ⟨⟨k2, ?_, ?_⟩, k3⟩ <;> (dsimp only; omega)
    · show (i.minute + (i.sub + ms) / 60000) * 60000 + (i.sub + ms) % 60000 = i.minute * 60000 + i.sub + ms
      omega
  · intro h
    unfold fine u32Max at h
    have k2 : ¬ FitsU32 (i.minute + (i.sub + ms) / 60000) := by
      unfold FitsU32 u32Max; omega
    simp [checkedAddMillis, k1, k2]

theorem checkedAddMillis_minutes_fit (sub ms : Int) (hs : FitsU16 sub) (hms : FitsU32 ms) :
    FitsU32 ((sub + ms) / 60000) := by
  unfold FitsU16 FitsU32 u16Max u32Max at *; omega

theorem checkedAddMillis_witnesses :
    checkedAddMillis ⟨0, 59999⟩ 1 = .applied ⟨1, 0⟩ ∧
    checkedAddMillis ⟨u32Max, 59999⟩ 1 = .refused .fineClockOverflow ∧
    checkedAddMillis ⟨u32Max, 0⟩ 59999 = .applied ⟨u32Max, 59999⟩ ∧
    checkedAddMillis ⟨5, 60000⟩ 0 = .applied ⟨6, 0⟩ := by decide

/-! ### Tick conversions of the encounter timeline -/

/-- `encounters::tick_instant`: the anchor advanced by `tick * millis` milliseconds. -/
def tickInstant (anchor : RawInstant) (tick millis : Int) : InstantOutcome :=
  let elapsed := tick * millis
  let minutes := elapsed / 60000
  if ¬ FitsU32 minutes then .refused .timelineOverflow
  else
    let minute := anchor.minute + minutes
    if ¬ FitsU32 minute then .refused .timelineOverflow
    else checkedAddMillis ⟨minute, anchor.sub⟩ (elapsed % 60000)

theorem tickInstant_contract (anchor : RawInstant) (tick millis : Int) (ha : Canonical anchor)
    (ht : FitsU32 tick) (hm : FitsU16 millis) :
    (fine anchor + tick * millis < 60000 * (u32Max + 1) →
      ∃ r, tickInstant anchor tick millis = .applied r ∧ Canonical r ∧
        fine r = fine anchor + tick * millis) ∧
    (60000 * (u32Max + 1) ≤ fine anchor + tick * millis →
      ∃ why, tickInstant anchor tick millis = .refused why) := by
  obtain ⟨⟨⟨hm0, hm1⟩, ⟨hs0, hs1⟩⟩, hsub⟩ := ha
  have hE0 : 0 ≤ tick * millis := Int.mul_nonneg ht.1 hm.1
  have hEq : tickInstant anchor tick millis = (
      if ¬ FitsU32 (tick * millis / 60000) then .refused .timelineOverflow
      else if ¬ FitsU32 (anchor.minute + tick * millis / 60000) then
        .refused .timelineOverflow
      else checkedAddMillis ⟨anchor.minute + tick * millis / 60000, anchor.sub⟩
        (tick * millis % 60000)) := rfl
  generalize hE : tick * millis = E at *
  unfold u32Max at hm1 ⊢
  unfold u16Max at hs1
  have hfa : fine anchor = anchor.minute * 60000 + anchor.sub := rfl
  rw [hfa]
  have hu : FitsU16 anchor.sub := by unfold FitsU16 u16Max; omega
  have hlit : ∀ m : Int, FitsU32 m → RawFits ⟨m, anchor.sub⟩ := fun m hm => ⟨hm, hu⟩
  constructor
  · intro h
    have k1 : FitsU32 (E / 60000) := by unfold FitsU32 u32Max; omega
    have k2 : FitsU32 (anchor.minute + E / 60000) := by unfold FitsU32 u32Max; omega
    obtain ⟨r, hr, hc, hf⟩ := (checkedAddMillis_contract
      ⟨anchor.minute + E / 60000, anchor.sub⟩ (E % 60000) (hlit _ k2)
      (by unfold FitsU32 u32Max; omega)).1
      (by rw [fine_mk]; unfold u32Max; omega)
    refine ⟨r, ?_, hc, ?_⟩
    · rw [hEq]; simp only [k1, k2, not_true_eq_false, ite_false]; exact hr
    · rw [hf, fine_mk]; omega
  · intro h
    by_cases k1 : FitsU32 (E / 60000)
    · by_cases k2 : FitsU32 (anchor.minute + E / 60000)
      · refine ⟨.fineClockOverflow, ?_⟩
        rw [hEq]; simp only [k1, k2, not_true_eq_false, ite_false]
        exact (checkedAddMillis_contract
          ⟨anchor.minute + E / 60000, anchor.sub⟩ (E % 60000) (hlit _ k2)
          (by unfold FitsU32 u32Max; omega)).2
          (by rw [fine_mk]; unfold u32Max; omega)
      · exact ⟨.timelineOverflow, by rw [hEq]; simp [k1, k2]⟩
    · exact ⟨.timelineOverflow, by rw [hEq]; simp [k1]⟩

/-- The minutes of a tick advance do not always fit `u32`, so the first guard of
`tick_instant` is reachable from valid inputs: `u32::MAX` ticks of `u16::MAX`
milliseconds is about 4.69e9 minutes. -/
theorem tickInstant_minutes_can_exceed_u32 :
    tickInstant ⟨0, 0⟩ u32Max 65535 = .refused .timelineOverflow := by decide

/-- `encounters::horizon_tick`, with its three guards in order: a zero tick length, a
horizon that sorts before the anchor under the derived (lexicographic) order, then the
whole ticks of the millisecond difference narrowed to `u32` (a negative difference, which
a literal instant can produce, fails the narrowing). -/
def horizonTick (anchor horizon : RawInstant) (millis : Int) : Outcome Int InstantRefusal Empty :=
  if millis = 0 then .refused .tickNotPositive
  else if lexLt horizon anchor then .refused .horizonPrecedesAnchor
  else
    let q := floorDiv ((horizon.minute - anchor.minute) * 60000 + horizon.sub - anchor.sub) millis
    if FitsU32 q then .applied q else .refused .tickHorizonOverflow

theorem horizonTick_difference (a h : RawInstant) :
    (h.minute - a.minute) * 60000 + h.sub - a.sub = fine h - fine a := by
  unfold fine; rw [Int.sub_mul]; omega

theorem horizonTick_zero_length (a h : RawInstant) :
    horizonTick a h 0 = .refused .tickNotPositive := by
  unfold horizonTick; simp

theorem horizonTick_precedes (a h : RawInstant) (millis : Int) (hm : millis ≠ 0)
    (hp : lexLt h a) : horizonTick a h millis = .refused .horizonPrecedesAnchor := by
  unfold horizonTick; simp [hm, hp]

/-- For canonical instants and a positive length that does not precede, the answer is the
floor of the millisecond difference over the length, or the named overflow. -/
theorem horizonTick_canonical (a h : RawInstant) (millis : Int) (ha : Canonical a)
    (hh : Canonical h) (hm : 0 < millis) (hp : ¬ lexLt h a) :
    (FitsU32 (floorDiv (fine h - fine a) millis) →
      horizonTick a h millis = .applied (floorDiv (fine h - fine a) millis)) ∧
    (¬ FitsU32 (floorDiv (fine h - fine a) millis) →
      horizonTick a h millis = .refused .tickHorizonOverflow) := by
  have e := horizonTick_difference a h
  unfold horizonTick
  have hne : millis ≠ 0 := by omega
  rw [e]
  constructor
  · intro hf; simp [hne, hp, hf]
  · intro hf; simp [hne, hp, hf]

/-- The literal instants this contract warns about: the horizon `⟨5, 60000⟩` equals the
anchor `⟨6, 0⟩` on the time axis, yet it sorts before it, so `horizon_tick` refuses; and
an anchor `⟨5, 65535⟩` with horizon `⟨6, 0⟩` has a negative difference and fails the
narrowing. Both agree with the Rust results. -/
theorem horizonTick_literal_instants :
    horizonTick ⟨6, 0⟩ ⟨5, 60000⟩ 100 = .refused .horizonPrecedesAnchor ∧
    horizonTick ⟨5, 65535⟩ ⟨6, 0⟩ 100 = .refused .tickHorizonOverflow ∧
    horizonTick ⟨5, 0⟩ ⟨5, 60000⟩ 100 = .applied 600 ∧
    horizonTick ⟨5, 0⟩ ⟨5, 1⟩ 0 = .refused .tickNotPositive := by decide

/-- The class of a `tick_instant` failure: a whole-minute carry or minute sum outside
`u32` is `timelineOverflow`, a sum that only the final fine addition rejects is
`fineClockOverflow`. -/
theorem tickInstant_failure_class (anchor : RawInstant) (tick millis : Int)
    (ha : Canonical anchor) (ht : FitsU32 tick) (hm : FitsU16 millis) :
    (¬ FitsU32 (tick * millis / 60000) ∨ ¬ FitsU32 (anchor.minute + tick * millis / 60000) →
      tickInstant anchor tick millis = .refused .timelineOverflow) ∧
    (FitsU32 (tick * millis / 60000) → FitsU32 (anchor.minute + tick * millis / 60000) →
      60000 * (u32Max + 1) ≤ fine anchor + tick * millis →
      tickInstant anchor tick millis = .refused .fineClockOverflow) := by
  obtain ⟨⟨⟨hm0, hm1⟩, ⟨hs0, hs1⟩⟩, hsub⟩ := ha
  have hE0 : 0 ≤ tick * millis := Int.mul_nonneg ht.1 hm.1
  unfold tickInstant
  dsimp only
  obtain ⟨E, hE⟩ : ∃ E, tick * millis = E := ⟨_, rfl⟩
  rw [hE] at hE0 ⊢
  constructor
  · intro h
    rcases h with h | h
    · simp [h]
    · by_cases h1 : FitsU32 (E / 60000)
      · simp [h1, h]
      · simp [h1]
  · intro h1 h2 h3
    have hlit : RawFits ⟨anchor.minute + E / 60000, anchor.sub⟩ :=
      ⟨h2, hs0, hs1⟩
    have hms : FitsU32 (E % 60000) := by unfold FitsU32 u32Max; omega
    have := (checkedAddMillis_contract _ _ hlit hms).2
      (by rw [fine_mk]; unfold fine at h3; unfold u32Max at h3 ⊢; omega)
    simp [h1, h2, this]

end Aincrad.Foundation
