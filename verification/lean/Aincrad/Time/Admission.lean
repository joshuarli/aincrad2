/-!
Session ingress, opportunity cutoffs and standing-plan expiry have different boundaries.
Ingress accepts a valid timestamp at or after committed session time and requires a
strictly increasing server order. An opportunity accepts both endpoints. A standing plan
expires exclusively at its cutoff instant.
-/

namespace Aincrad.Time

/-- Exact simulation time at the public session boundary. -/
structure SessionInstant where
  minute : Nat
  subminuteMillis : Nat
  deriving DecidableEq, Repr

def SessionInstant.Valid (instant : SessionInstant) : Prop :=
  instant.minute ≤ 4294967295 ∧ instant.subminuteMillis < 60000

def SessionInstant.before (a b : SessionInstant) : Prop :=
  a.minute < b.minute ∨
    (a.minute = b.minute ∧ a.subminuteMillis < b.subminuteMillis)

def SessionInstant.atOrBefore (a b : SessionInstant) : Prop :=
  a.minute < b.minute ∨
    (a.minute = b.minute ∧ a.subminuteMillis ≤ b.subminuteMillis)

instance instSessionInstantValid (instant : SessionInstant) : Decidable instant.Valid := by
  unfold SessionInstant.Valid
  infer_instance

instance instSessionInstantBefore (a b : SessionInstant) : Decidable (a.before b) := by
  unfold SessionInstant.before
  infer_instance

instance instSessionInstantAtOrBefore (a b : SessionInstant) : Decidable (a.atOrBefore b) := by
  unfold SessionInstant.atOrBefore
  infer_instance

theorem SessionInstant.before_irrefl (instant : SessionInstant) :
    ¬ instant.before instant := by
  unfold SessionInstant.before
  omega

/-- State checked by `GameSession::submit_normalized` before an input enters the queue. -/
structure Admission where
  now : SessionInstant
  lastOrder : Nat
  deriving DecidableEq, Repr

def Admission.admits (admission : Admission) (instant : SessionInstant) (order : Nat) : Prop :=
  admission.now.Valid ∧ instant.Valid ∧ admission.lastOrder ≤ 4294967295
    ∧ order ≤ 4294967295 ∧ admission.now.atOrBefore instant ∧ admission.lastOrder < order

instance instAdmissionAdmits (admission : Admission) (instant : SessionInstant) (order : Nat) :
    Decidable (admission.admits instant order) := by
  unfold Admission.admits
  infer_instance

def Admission.admit (admission : Admission) (order : Nat) : Admission :=
  { admission with lastOrder := order }

/-- The opportunity's opened and cutoff instants; both endpoints are inclusive. -/
structure Window where
  opened : SessionInstant
  cutoff : SessionInstant
  deriving DecidableEq, Repr

def Window.contains (window : Window) (instant : SessionInstant) : Prop :=
  window.opened.Valid ∧ window.cutoff.Valid ∧ instant.Valid ∧
    window.opened.atOrBefore instant ∧ instant.atOrBefore window.cutoff

instance instWindowContains (window : Window) (instant : SessionInstant) : Decidable (window.contains instant) := by
  unfold Window.contains
  infer_instance

/-- A weakened cutoff predicate that mistakenly treats the opportunity end as exclusive. -/
def Window.exclusiveCutoffContains (window : Window) (instant : SessionInstant) : Prop :=
  window.opened.Valid ∧ window.cutoff.Valid ∧ instant.Valid ∧
    window.opened.atOrBefore instant ∧ SessionInstant.before instant window.cutoff

instance instWindowExclusiveContains (window : Window) (instant : SessionInstant) :
    Decidable (window.exclusiveCutoffContains instant) := by
  unfold Window.exclusiveCutoffContains
  infer_instance

/-- Plan authority is valid only strictly before its expiry instant. -/
def authorizes (expires now : SessionInstant) : Prop := SessionInstant.before now expires

instance instPlanAuthorizes (expires now : SessionInstant) : Decidable (authorizes expires now) := by
  unfold authorizes
  infer_instance

theorem ingress_order_is_monotone (admission : Admission) (instant : SessionInstant)
    (order : Nat) (h : admission.admits instant order) :
    admission.lastOrder < (admission.admit order).lastOrder := by
  rcases h with ⟨_, _, _, _, _, hOrder⟩
  exact hOrder

theorem ingress_before_committed_time_rejected (admission : Admission) (instant : SessionInstant)
    (order : Nat) (h : SessionInstant.before instant admission.now) :
    ¬ admission.admits instant order := by
  intro admitted
  rcases admitted with ⟨_, _, _, _, future, _⟩
  simp [SessionInstant.before, SessionInstant.atOrBefore] at h future
  omega

theorem nonincreasing_ingress_order_rejected (admission : Admission) (instant : SessionInstant)
    (order : Nat) (h : order ≤ admission.lastOrder) :
    ¬ admission.admits instant order := by
  intro admitted
  rcases admitted with ⟨_, _, _, _, _, hOrder⟩
  exact (Nat.not_lt_of_ge h) hOrder

theorem window_cutoff_is_inclusive (window : Window) (hOpened : window.opened.Valid)
    (hCutoff : window.cutoff.Valid)
    (hOrder : window.opened.atOrBefore window.cutoff) :
    window.contains window.cutoff := by
  exact ⟨hOpened, hCutoff, hCutoff, hOrder, by
    unfold SessionInstant.atOrBefore
    omega⟩

theorem instant_after_window_cutoff_rejected (window : Window) (instant : SessionInstant)
    (h : SessionInstant.before window.cutoff instant) :
    ¬ window.contains instant := by
  intro admitted
  rcases admitted with ⟨_, _, _, _, inside⟩
  simp [SessionInstant.before, SessionInstant.atOrBefore] at h inside
  omega

theorem invalid_subminute_fraction_rejected (minute : Nat) :
    ¬ SessionInstant.Valid ⟨minute, 60000⟩ := by
  simp [SessionInstant.Valid]

theorem plan_expiry_is_exclusive (expires : SessionInstant) : ¬ authorizes expires expires := by
  cases expires with
  | mk minute millis => simp [authorizes, SessionInstant.before]

theorem expired_plan_authority_ends_once (expires now : SessionInstant)
    (h : ¬ authorizes expires now) :
    ∀ later, now.atOrBefore later → ¬ authorizes expires later := by
  intro later hNow hLater
  cases expires with
  | mk expiresMinute expiresMillis =>
    cases now with
    | mk nowMinute nowMillis =>
      cases later with
      | mk laterMinute laterMillis =>
        simp only [authorizes, SessionInstant.before, SessionInstant.atOrBefore] at h hNow hLater ⊢
        omega

def exactCutoffWindow : Window :=
  { opened := ⟨8, 0⟩, cutoff := ⟨8, 59999⟩ }

theorem fine_cutoff_positive_witness :
    exactCutoffWindow.contains ⟨8, 59999⟩ := by
  decide

theorem exclusive_cutoff_weak_control_fails :
    ¬ exactCutoffWindow.exclusiveCutoffContains ⟨8, 59999⟩ := by
  decide

def ingressWitness : Admission := { now := ⟨8, 0⟩, lastOrder := 12 }

theorem same_instant_next_order_positive_witness :
    ingressWitness.admits ⟨8, 0⟩ 13 := by
  decide

theorem duplicate_order_weak_control_fails :
    ¬ ingressWitness.admits ⟨8, 0⟩ 12 := by
  decide

theorem one_millisecond_before_expiry_authorized :
    authorizes ⟨9, 0⟩ ⟨8, 59999⟩ := by
  decide

end Aincrad.Time
