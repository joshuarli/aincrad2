import Aincrad.World.State

/-!
The world scheduler's queue (TIM-01, TIM-03, TIM-05). Entries are ordered by
`(time, sequence)`; the sequence number is allocated once per scheduled entry, so no two
entries share a key and the minimum is unique. The oracle keeps the queue as a list that
is sorted by key.
-/

namespace Aincrad.Time

/-- What an entry does when its turn comes. Only a wake is modeled; every other kind is
an opaque tag that the model refuses to process (a profile limit, not a claim). -/
inductive EventKind where
  | wake (player generation : Nat)
  | dayStart
  | conditionEnd (player condition ends : Nat)
  | other (name : String)
  deriving DecidableEq, Repr

structure Entry where
  due : Nat
  seq : Nat
  kind : EventKind
  deriving DecidableEq, Repr

/-- The queue's order: earlier time first, then earlier sequence. -/
def Entry.before (a b : Entry) : Prop := a.due < b.due ∨ (a.due = b.due ∧ a.seq < b.seq)

instance (a b : Entry) : Decidable (a.before b) := by unfold Entry.before; infer_instance

/-- Insert in key order. Keys are unique, so an equal key does not occur. -/
def insertEntry (e : Entry) : List Entry → List Entry
  | [] => [e]
  | x :: xs => if e.before x then e :: x :: xs else x :: insertEntry e xs

/-- A queue is strictly ascending by key. -/
def Sorted (q : List Entry) : Prop := q.Pairwise Entry.before

theorem before_irrefl (a : Entry) : ¬ a.before a := by
  unfold Entry.before; omega

theorem before_trans {a b c : Entry} (h1 : a.before b) (h2 : b.before c) : a.before c := by
  unfold Entry.before at *; omega

theorem mem_insertEntry (e x : Entry) : ∀ q : List Entry, x ∈ insertEntry e q ↔ x = e ∨ x ∈ q := by
  intro q
  induction q with
  | nil => simp [insertEntry]
  | cons y ys ih =>
    unfold insertEntry
    by_cases h : e.before y
    · simp [h]
    · simp only [h, ite_false, List.mem_cons, ih]
      grind

/-- Insertion keeps the queue sorted when the new key is not already present. -/
theorem sorted_insertEntry (e : Entry) : ∀ q : List Entry, Sorted q → (∀ x ∈ q, x.due ≠ e.due ∨ x.seq ≠ e.seq) →
    Sorted (insertEntry e q) := by
  intro q
  induction q with
  | nil => intro _ _; simp [insertEntry, Sorted]
  | cons y ys ih =>
    intro hs hk
    have hs' := List.pairwise_cons.mp hs
    have hky := hk y (List.mem_cons_self ..)
    by_cases h : e.before y
    · have : insertEntry e (y :: ys) = e :: y :: ys := by simp [insertEntry, h]
      rw [this]
      unfold Sorted
      rw [List.pairwise_cons]
      refine ⟨?_, hs⟩
      intro z hz
      rcases List.mem_cons.mp hz with rfl | hz
      · exact h
      · exact before_trans h (hs'.1 z hz)
    · have : insertEntry e (y :: ys) = y :: insertEntry e ys := by simp [insertEntry, h]
      rw [this]
      unfold Sorted
      rw [List.pairwise_cons]
      refine ⟨?_, ih hs'.2 (fun x hx => hk x (List.mem_cons_of_mem _ hx))⟩
      intro z hz
      rcases (mem_insertEntry e z ys).mp hz with hze | hz
      · rw [hze]
        unfold Entry.before at *
        have : ¬ (e.due < y.due ∨ e.due = y.due ∧ e.seq < y.seq) := h
        grind
      · exact hs'.1 z hz

/-- The next entry to process is the one with the least key; the rest follow it. -/
def pop : List Entry → Option (Entry × List Entry)
  | [] => none
  | e :: es => some (e, es)

/-- TIM-01: the popped entry precedes every entry that remains. -/
theorem pop_is_minimum (q : List Entry) (hs : Sorted q) (e : Entry) (rest : List Entry)
    (h : pop q = some (e, rest)) : ∀ x ∈ rest, e.before x := by
  cases q with
  | nil => simp [pop] at h
  | cons y ys =>
    simp [pop] at h
    obtain ⟨rfl, rfl⟩ := h
    exact (List.pairwise_cons.mp hs).1

/-- TIM-05: a popped entry is gone: it is not processed twice, and the remainder is still
sorted. -/
theorem pop_removes (q : List Entry) (hs : Sorted q) (e : Entry) (rest : List Entry)
    (h : pop q = some (e, rest)) : e ∉ rest ∧ Sorted rest := by
  cases q with
  | nil => simp [pop] at h
  | cons y ys =>
    simp [pop] at h
    obtain ⟨rfl, rfl⟩ := h
    have := List.pairwise_cons.mp hs
    exact ⟨fun hm => before_irrefl _ (this.1 _ hm), this.2⟩

end Aincrad.Time
