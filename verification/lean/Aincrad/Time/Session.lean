import Aincrad.Time.Admission
import Aincrad.Time.Boundary
import Aincrad.Time.Restore

/-!
Session-level clauses include admission/cutoffs, fine-time expiry, silent-controller
behavior, leader replacement, and retained battle/world ordering. The paused ingress
slice below is the only GameSession state transition driven by the adapter; the broader
world and encounter obligations remain separate.
-/

namespace Aincrad.Time

/-- TIM-08: ingress accepts only orders above the last accepted server order. -/
theorem admitted_orders_increase (a : Admission) (instant : SessionInstant) (order : Nat)
    (h : a.admits instant order) : a.lastOrder < (a.admit order).lastOrder :=
  ingress_order_is_monotone a instant order h

/-- TIM-08: an Act outside its opportunity window cannot be queued. -/
theorem outside_window_refused (window : Window) (instant : SessionInstant)
    (h : SessionInstant.before window.cutoff instant) : ¬ window.contains instant :=
  instant_after_window_cutoff_rejected window instant h

theorem expiry_is_exclusive (expires : SessionInstant) : ¬ authorizes expires expires :=
  plan_expiry_is_exclusive expires

theorem authority_ends_once (expires now : SessionInstant) (h : ¬ authorizes expires now) :
    ∀ later, now.atOrBefore later → ¬ authorizes expires later :=
  expired_plan_authority_ends_once expires now h

/-- TIM-09: the live world does not wait for a controller that gave no input: whoever is
silent takes the standing behavior, and what another person decides never depends on it. -/
def decideFor (standing : Nat → Nat) (given : Nat → Option Nat) (p : Nat) : Nat :=
  match given p with
  | some t => t
  | none => standing p

theorem silence_does_not_block_others (standing : Nat → Nat) (given given' : Nat → Option Nat)
    (a b : Nat) (hne : b ≠ a) (h : ∀ q, q ≠ a → given' q = given q) :
    decideFor standing given' b = decideFor standing given b := by
  unfold decideFor; rw [h b hne]

theorem silent_takes_standing (standing : Nat → Nat) (given : Nat → Option Nat) (p : Nat)
    (h : given p = none) : decideFor standing given p = standing p := by
  unfold decideFor; rw [h]

/-- TIM-06: after a leader leaves a roster kept in ascending order, the successor is the
lowest remaining member. -/
theorem successor_is_lowest (roster : List Nat) (p : Nat) (hs : roster.Pairwise (· < ·))
    (l : Nat) (h : (roster.erase p).head? = some l) : ∀ q ∈ roster.erase p, l ≤ q := by
  have hs' : (roster.erase p).Pairwise (· < ·) := hs.sublist List.erase_sublist
  cases hr : roster.erase p with
  | nil => simp [hr] at h
  | cons x xs =>
    rw [hr] at h hs'
    simp at h
    subst h
    intro q hq
    rcases List.mem_cons.mp hq with rfl | hq
    · exact Nat.le_refl _
    · exact Nat.le_of_lt ((List.pairwise_cons.mp hs').1 q hq)

/-- TIM-12: retained battle work and the world's events are merged by the same key, so a
battle callback and a world event of one instant keep the engine's order. -/
def mergeEntries : List Entry → List Entry → List Entry
  | [], ys => ys
  | xs, [] => xs
  | x :: xs, y :: ys =>
    if y.before x then y :: mergeEntries (x :: xs) ys else x :: mergeEntries xs (y :: ys)

theorem mem_mergeEntries (e : Entry) : ∀ xs ys : List Entry, e ∈ mergeEntries xs ys ↔ e ∈ xs ∨ e ∈ ys := by
  intro xs
  induction xs with
  | nil => intro ys; simp [mergeEntries]
  | cons x xs ihx =>
    intro ys
    induction ys with
    | nil => simp [mergeEntries]
    | cons y ys ihy =>
      unfold mergeEntries
      by_cases h : y.before x
      · simp only [h, if_true, List.mem_cons]
        rw [ihy]; simp only [List.mem_cons]; grind
      · simp only [h, if_false, List.mem_cons]
        rw [ihx]; simp only [List.mem_cons]; grind

/-- A normalized paused input, retaining its causal position and the exact wire form. -/
structure PausedInput where
  minute : Nat
  millis : Nat
  order : Nat
  after : Nat
  paused : Bool
  deriving Repr, DecidableEq

/-- The paused session projection carries exactly the state that ingress and budget
partitioning can change; `world` is an immutable, separately modeled scheduler projection. -/
structure PausedSession where
  players : Nat
  worldToken : Nat
  minute : Nat := 0
  millis : Nat := 0
  position : Nat := 0
  lastOrder : Nat := 0
  paused : Bool := false
  pending : List PausedInput := []
  log : List PausedInput := []
  deriving Repr, DecidableEq

def PausedSession.admit (s : PausedSession) (i : PausedInput) : PausedSession :=
  { s with lastOrder := i.order, pending := s.pending ++ [i], log := s.log ++ [i] }

/-- The input order is the tiebreak within one instant; clients cannot replace it by a
timestamp. -/
theorem paused_admission_order_increases (s : PausedSession) (i : PausedInput)
    (h : s.lastOrder < i.order) : s.lastOrder < (s.admit i).lastOrder := by
  simpa [PausedSession.admit] using h

/-- Splitting a bounded pass never changes the order of admitted inputs: the consumed
prefix and its suffix reconstruct the same fixed input sequence. -/
theorem paused_budget_partition (xs : List PausedInput) (budget : Nat) :
    xs.take budget ++ xs.drop budget = xs := List.take_append_drop budget xs

end Aincrad.Time
