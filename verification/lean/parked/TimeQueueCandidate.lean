import Aincrad.World.State

/-!
Parked fine-time input-queue candidate. Its sorted-insertion proof did not compile within
three focused Lake attempts; it remains outside the accepted `Aincrad` package globs.
-/

namespace Aincrad.Time

/-- Fine simulation time retains both the minute and millisecond fraction. The bounds
match the public `SimInstant` representation; comparison is lexicographic and never
converts through a narrower or rounded unit. -/
structure FineTime where
  minute : Nat
  subminuteMillis : Nat
  deriving DecidableEq, Repr

def FineTime.Valid (t : FineTime) : Prop :=
  t.minute ≤ 4294967295 ∧ t.subminuteMillis < 60000

/-- Absolute milliseconds are exact for canonical fractions and use unbounded model
arithmetic, so the represented `u32` minute value cannot overflow during comparison. -/
def FineTime.key (t : FineTime) : Nat := t.minute * 60000 + t.subminuteMillis

def FineTime.before (a b : FineTime) : Prop := a.key < b.key

def FineTime.atOrBefore (a b : FineTime) : Prop := a.key ≤ b.key

instance (a b : FineTime) : Decidable (a.before b) := by
  unfold FineTime.before
  infer_instance

theorem FineTime.before_irrefl (a : FineTime) : ¬ a.before a := by
  unfold FineTime.before
  omega

theorem FineTime.before_trans {a b c : FineTime}
    (hab : a.before b) (hbc : b.before c) : a.before c := by
  unfold FineTime.before at *
  omega

theorem FineTime.key_injective_of_valid (a b : FineTime) (ha : a.Valid) (hb : b.Valid)
    (h : a.key = b.key) : a.minute = b.minute ∧ a.subminuteMillis = b.subminuteMillis := by
  rcases ha with ⟨_, haMillis⟩
  rcases hb with ⟨_, hbMillis⟩
  unfold FineTime.key at h
  omega

/-- A normalized ingress item. `order` is assigned at the authoritative ingress; time is
the primary queue key and order resolves inputs with the same fine timestamp. -/
structure TimedInput where
  instant : FineTime
  order : Nat
  after : Nat
  deriving DecidableEq, Repr

def TimedInput.before (a b : TimedInput) : Prop :=
  a.instant.before b.instant ∨ (a.instant.key = b.instant.key ∧ a.order < b.order)

instance (a b : TimedInput) : Decidable (a.before b) := by
  unfold TimedInput.before
  infer_instance

def TimedInputsSorted (xs : List TimedInput) : Prop := xs.Pairwise TimedInput.before

def insertTimedInput (e : TimedInput) : List TimedInput → List TimedInput
  | [] => [e]
  | x :: xs => if e.before x then e :: x :: xs else x :: insertTimedInput e xs

theorem timedInput_before_irrefl (a : TimedInput) : ¬ a.before a := by
  unfold TimedInput.before FineTime.before
  omega

theorem timedInput_before_trans {a b c : TimedInput}
    (hab : a.before b) (hbc : b.before c) : a.before c := by
  unfold TimedInput.before FineTime.before at *
  omega

theorem mem_insertTimedInput (e x : TimedInput) : ∀ q : List TimedInput,
    x ∈ insertTimedInput e q ↔ x = e ∨ x ∈ q := by
  intro q
  induction q with
  | nil => simp [insertTimedInput]
  | cons y ys ih =>
    unfold insertTimedInput
    by_cases h : e.before y
    · simp [h]
    · simp only [h, ite_false, List.mem_cons, ih]
      grind

/-- Insertion preserves the key order when the globally assigned order is not reused. -/
theorem sorted_insertTimedInput (e : TimedInput) : ∀ q : List TimedInput,
    TimedInputsSorted q → (∀ x ∈ q, x.instant.key ≠ e.instant.key ∨ x.order ≠ e.order) →
    TimedInputsSorted (insertTimedInput e q) := by
  intro q
  induction q with
  | nil => intro _ _; simp [insertTimedInput, TimedInputsSorted]
  | cons y ys ih =>
    intro hs hk
    have hs' := List.pairwise_cons.mp hs
    have hky := hk y (List.mem_cons_self ..)
    by_cases h : e.before y
    · have hinsert : insertTimedInput e (y :: ys) = e :: y :: ys := by
        simp [insertTimedInput, h]
      rw [hinsert]
      unfold TimedInputsSorted
      rw [List.pairwise_cons]
      refine ⟨?_, hs⟩
      intro z hz
      rcases List.mem_cons.mp hz with rfl | hz
      · exact h
      · exact timedInput_before_trans h (hs'.1 z hz)
    · have hinsert : insertTimedInput e (y :: ys) = y :: insertTimedInput e ys := by
        simp [insertTimedInput, h]
      rw [hinsert]
      unfold TimedInputsSorted
      rw [List.pairwise_cons]
      refine ⟨?_, ih hs'.2 (fun x hx => hk x (List.mem_cons_of_mem _ hx))⟩
      intro z hz
      rcases (mem_insertTimedInput e z ys).mp hz with hze | hz
      · rw [hze]
        have hy : y.before e := by
          unfold TimedInput.before FineTime.before at h hky ⊢
          omega
        exact hy
      · exact hs'.1 z hz

def timeOnlyBefore (a b : TimedInput) : Prop := a.instant.before b.instant

theorem timeOnly_loses_same_instant_priority :
    ∃ a b : TimedInput, a.instant = b.instant ∧ a.order < b.order ∧ ¬ timeOnlyBefore a b := by
  refine ⟨{ instant := ⟨7, 12⟩, order := 1, after := 0 },
    { instant := ⟨7, 12⟩, order := 2, after := 0 }, rfl, by decide, ?_⟩
  unfold timeOnlyBefore FineTime.before FineTime.key
  decide

end Aincrad.Time
