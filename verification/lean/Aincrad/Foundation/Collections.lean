import Aincrad.Foundation.Integer

/-!
Bounded and ordered sequences: `a2_base::FixedVec<T, N>` (a packed, order-keeping
sequence with a hard capacity) and the scheduler's ordered queue key.

The contract is the same for every operation: order is kept, every refusal or failure
is explicit, and an element is never dropped or overwritten silently.
-/

set_option linter.unusedVariables false

namespace Aincrad.Foundation

open Aincrad.Semantics

/-! ### `FixedVec<T, N>` -/

/-- `try_push` on a full vector and `try_from(Vec)` on one that is too long hand the
rejected value back whole. -/
inductive CapacityRefusal (α : Type) where
  | pushRejected (value : α)
  | tooLong (items : List α)
  deriving Repr, DecidableEq

inductive VecFailure where
  | capacityExceeded
  | indexOutOfBounds
  deriving Repr, DecidableEq

abbrev VecOutcome (α : Type) := Outcome (List α) (CapacityRefusal α) VecFailure

/-- `try_push`. -/
def tryPush {α : Type} (cap : Nat) (l : List α) (v : α) : VecOutcome α :=
  if l.length < cap then .applied (l ++ [v]) else .refused (.pushRejected v)

/-- `push` (and so `extend`, `from_iter`, `From<[T; M]>`): a full vector is an
integrity failure, never a truncation. -/
def push {α : Type} (cap : Nat) (l : List α) (v : α) : VecOutcome α :=
  match tryPush cap l v with
  | .applied l' => .applied l'
  | _ => .integrityFailure .capacityExceeded

/-- `insert`: index first, then capacity. -/
def insertAt {α : Type} (cap : Nat) (l : List α) (index : Nat) (v : α) : VecOutcome α :=
  if index > l.length then .integrityFailure .indexOutOfBounds
  else if l.length ≥ cap then .integrityFailure .capacityExceeded
  else .applied (l.take index ++ v :: l.drop index)

/-- `remove`: the element and the sequence closed over the gap. -/
def removeAt {α : Type} (l : List α) (index : Nat) : Option (α × List α) :=
  if h : index < l.length then some (l[index], l.take index ++ l.drop (index + 1)) else none

/-- `retain`. -/
def retain {α : Type} (keep : α → Bool) (l : List α) : List α := l.filter keep

/-- `try_from(Vec)`: accepted whole at `len <= N`, otherwise refused and returned. -/
def tryFromVec {α : Type} (cap : Nat) (items : List α) : VecOutcome α :=
  if items.length ≤ cap then .applied items else .refused (.tooLong items)

/-- `from_iter`, `Extend` and `From<[T; M]>`: all elements or an integrity failure. -/
def fromItems {α : Type} (cap : Nat) (items : List α) : VecOutcome α :=
  if items.length ≤ cap then .applied items else .integrityFailure .capacityExceeded

/-- The serde decoder: a sequence of at most `N` elements, in order. -/
def decodeSeq {α : Type} (cap : Nat) (items : List α) : Option (List α) :=
  if items.length ≤ cap then some items else none

theorem tryPush_below_capacity {α : Type} (cap : Nat) (l : List α) (v : α) (h : l.length < cap) :
    tryPush cap l v = .applied (l ++ [v]) := by
  unfold tryPush; simp [h]

theorem tryPush_at_capacity {α : Type} (cap : Nat) (l : List α) (v : α) (h : ¬ l.length < cap) :
    tryPush cap l v = .refused (.pushRejected v) := by
  unfold tryPush; simp [h]

/-- An accepted push keeps every earlier element in place and the capacity bound. -/
theorem tryPush_applied {α : Type} (cap : Nat) (l l' : List α) (v : α)
    (h : tryPush cap l v = .applied l') :
    l' = l ++ [v] ∧ l'.length ≤ cap ∧ l.length < cap := by
  unfold tryPush at h
  split at h
  · rename_i hl
    cases h
    simp
    omega
  · cases h

theorem push_at_capacity {α : Type} (cap : Nat) (l : List α) (v : α) (h : ¬ l.length < cap) :
    push cap l v = .integrityFailure .capacityExceeded := by
  unfold push; rw [tryPush_at_capacity cap l v h]

/-- Exact capacity is accepted whole and capacity plus one is refused with the entire
sequence returned: nothing is dropped. -/
theorem tryFromVec_boundary {α : Type} (cap : Nat) (items : List α) :
    (items.length ≤ cap → tryFromVec cap items = .applied items) ∧
    (cap < items.length → ∃ r, tryFromVec cap items = .refused r ∧
      ∃ back, r = .tooLong back ∧ back = items) := by
  unfold tryFromVec
  constructor
  · intro h; simp [h]
  · intro h
    have : ¬ items.length ≤ cap := by omega
    exact ⟨_, by simp [this], items, rfl, rfl⟩

/-- No operation silently truncates: an accepted conversion is the whole input. -/
theorem fromItems_no_truncation {α : Type} (cap : Nat) (items out : List α)
    (h : fromItems cap items = .applied out) : out = items ∧ out.length ≤ cap := by
  unfold fromItems at h
  split at h
  · rename_i hl; cases h; exact ⟨rfl, hl⟩
  · cases h

theorem tryFromVec_no_truncation {α : Type} (cap : Nat) (items out : List α)
    (h : tryFromVec cap items = .applied out) : out = items ∧ out.length ≤ cap := by
  unfold tryFromVec at h
  split at h
  · rename_i hl; cases h; exact ⟨rfl, hl⟩
  · cases h

theorem decodeSeq_iff {α : Type} (cap : Nat) (items out : List α) :
    decodeSeq cap items = some out ↔ out = items ∧ items.length ≤ cap := by
  unfold decodeSeq
  split
  · rename_i h; constructor
    · intro h1; cases h1; exact ⟨rfl, h⟩
    · rintro ⟨rfl, _⟩; rfl
  · rename_i h; constructor
    · intro h1; cases h1
    · rintro ⟨_, h2⟩; exact absurd h2 h

/-- `insert` keeps relative order and places the value at the index. -/
theorem insertAt_contract {α : Type} (cap : Nat) (l : List α) (index : Nat) (v : α)
    (hi : index ≤ l.length) (hc : l.length < cap) :
    ∃ l', insertAt cap l index v = .applied l' ∧ l'.length = l.length + 1 ∧ l'.length ≤ cap ∧
      l'.take index = l.take index ∧ l'.drop (index + 1) = l.drop index ∧ l'[index]? = some v := by
  refine ⟨l.take index ++ v :: l.drop index, ?_, ?_, ?_, ?_, ?_, ?_⟩
  · unfold insertAt; simp [Nat.not_lt.mpr hi, Nat.not_le.mpr hc]
  · simp; omega
  · simp; omega
  · simp [hi]
  · have hl : (l.take index).length = index := by simp; omega
    rw [List.drop_append, hl, List.drop_eq_nil_of_le (by omega)]
    simp
  · simp [hi]

theorem insertAt_failures {α : Type} (cap : Nat) (l : List α) (index : Nat) (v : α) :
    (l.length < index → insertAt cap l index v = .integrityFailure .indexOutOfBounds) ∧
    (index ≤ l.length → cap ≤ l.length → insertAt cap l index v = .integrityFailure .capacityExceeded) := by
  unfold insertAt
  constructor
  · intro h; simp [h]
  · intro h1 h2; simp [Nat.not_lt.mpr h1, h2]

/-- `retain` keeps the surviving elements in their original relative order and never
more than were present. -/
theorem retain_sublist {α : Type} (keep : α → Bool) (l : List α) :
    List.Sublist (retain keep l) l ∧ (retain keep l).length ≤ l.length := by
  unfold retain
  exact ⟨List.filter_sublist, List.length_filter_le _ _⟩

/-- Retention keeps an accepted head before the retained tail, and drops a rejected
head. This recursive equation states the exact output order and preserves duplicates. -/
theorem retain_cons {α : Type} (keep : α → Bool) (x : α) (l : List α) :
    retain keep (x :: l) = if keep x then x :: retain keep l else retain keep l := by
  cases hx : keep x <;> simp [retain, hx]

/-- An element occurs in the retained list exactly when it occurred in the input and
the predicate accepts it. -/
theorem retain_mem_iff {α : Type} (keep : α → Bool) (l : List α) (x : α) :
    x ∈ retain keep l ↔ x ∈ l ∧ keep x = true := by
  simp [retain, and_comm]

/-- If every input element is selected, retention returns the complete original list. -/
theorem retain_all_kept {α : Type} (keep : α → Bool) (l : List α)
    (h : ∀ x ∈ l, keep x = true) : retain keep l = l := by
  induction l with
  | nil => rfl
  | cons x xs ih =>
      have hx : keep x = true := h x (List.mem_cons_self ..)
      have hxs : ∀ y ∈ xs, keep y = true := by
        intro y hy
        exact h y (List.mem_cons_of_mem _ hy)
      calc
        retain keep (x :: xs) = if keep x then x :: retain keep xs else retain keep xs :=
          retain_cons keep x xs
        _ = x :: xs := by simp [hx, ih hxs]

/-- If no input element is selected, retention returns the empty list. -/
theorem retain_all_rejected {α : Type} (keep : α → Bool) (l : List α)
    (h : ∀ x ∈ l, keep x = false) : retain keep l = [] := by
  induction l with
  | nil => rfl
  | cons x xs ih =>
      have hx : keep x = false := h x (List.mem_cons_self ..)
      have hxs : ∀ y ∈ xs, keep y = false := by
        intro y hy
        exact h y (List.mem_cons_of_mem _ hy)
      calc
        retain keep (x :: xs) = if keep x then x :: retain keep xs else retain keep xs :=
          retain_cons keep x xs
        _ = [] := by simp [hx, ih hxs]

/-- A nonempty control retains repeated accepted elements in their original order. -/
theorem retain_duplicate_order_witness :
    retain (fun x : Nat => x == 1 || x == 2) [1, 3, 2, 1, 3, 2] = [1, 2, 1, 2] := by
  decide

/-- An always-empty replacement passes sublist and length checks but fails selection. -/
example (keep : α → Bool) (l : List α) :
    List.Sublist ((fun (_keep : α → Bool) (_l : List α) => ([] : List α)) keep l) l ∧
      (((fun (_keep : α → Bool) (_l : List α) => ([] : List α)) keep l).length ≤ l.length) := by
  simp

example :
    ¬ (∀ (keep : Nat → Bool) (l : List Nat) (x : Nat),
        x ∈ (fun (_keep : Nat → Bool) (_l : List Nat) => ([] : List Nat)) keep l ↔
          x ∈ l ∧ keep x = true) := by
  intro h
  have hSelected := h (fun _ => true) [1, 2, 1] 1
  simp at hSelected

theorem removeAt_closes_gap {α : Type} (l : List α) (index : Nat) (h : index < l.length) :
    ∃ x rest, removeAt l index = some (x, rest) ∧ rest.length + 1 = l.length := by
  refine ⟨l[index], l.take index ++ l.drop (index + 1), ?_, ?_⟩
  · unfold removeAt; simp [h]
  · simp; omega

/-- Removal keeps order: the element is the one at the index, the rest is the sequence
without it (a sublist, nothing swapped), and inserting it back at the same index restores
the original. -/
theorem removeAt_order {α : Type} (l : List α) (index : Nat) (x : α) (rest : List α)
    (h : removeAt l index = some (x, rest)) :
    index < l.length ∧ l[index]? = some x ∧ rest = l.eraseIdx index ∧ List.Sublist rest l ∧
      rest.take index = l.take index ∧ rest.drop index = l.drop (index + 1) ∧
      l = rest.take index ++ x :: rest.drop index := by
  unfold removeAt at h
  split at h
  · rename_i hi
    cases h
    have hl : (l.take index).length = index := by simp; omega
    have e1 : (l.take index ++ l.drop (index + 1)).take index = l.take index :=
      List.take_left' hl
    have e2 : (l.take index ++ l.drop (index + 1)).drop index = l.drop (index + 1) := by
      rw [List.drop_append_of_le_length (by omega), List.drop_of_length_le (by omega)]
      simp
    have hr : (l.take index ++ l.drop (index + 1)) = l.eraseIdx index := by
      rw [List.eraseIdx_eq_take_drop_succ]
    refine ⟨hi, List.getElem?_eq_getElem hi, hr, ?_, e1, e2, ?_⟩
    · rw [hr]; exact List.eraseIdx_sublist l index
    · rw [e1, e2, List.getElem_cons_drop, List.take_append_drop]
  · cases h

/-- Swap-remove would not satisfy `removeAt_order`: `[1,2,3,4]` without index 0 is
`[2,3,4]`. -/
theorem removeAt_witness : removeAt [1, 2, 3, 4] 0 = some (1, [2, 3, 4]) := by decide

/-- The packed production types and their boundary: every capacity listed accepts `N`
elements and refuses `N + 1` without losing any. -/
theorem boundary_capacity_witnesses :
    tryFromVec 48 (List.range 48) = .applied (List.range 48) ∧
    (∃ r, tryFromVec 48 (List.range 49) = .refused r) ∧
    tryFromVec 0 ([] : List Nat) = .applied [] ∧
    (∃ r, tryFromVec 0 [1] = .refused r) := by
  refine ⟨by unfold tryFromVec; simp, ⟨.tooLong (List.range 49), by unfold tryFromVec; simp⟩,
    by unfold tryFromVec; simp, ⟨.tooLong [1], by unfold tryFromVec; simp⟩⟩

/-! ### The ordered queue -/

def KeyLt (a b : Int × Int) : Prop := a.1 < b.1 ∨ (a.1 = b.1 ∧ a.2 < b.2)

instance (a b : Int × Int) : Decidable (KeyLt a b) := by unfold KeyLt; infer_instance

/-- `BTreeMap::insert` on a list kept in ascending key order. -/
def qInsert {α : Type} (k : Int × Int) (v : α) : List ((Int × Int) × α) → List ((Int × Int) × α)
  | [] => [(k, v)]
  | (k', v') :: rest =>
    if KeyLt k k' then (k, v) :: (k', v') :: rest
    else if k = k' then (k, v) :: rest
    else (k', v') :: qInsert k v rest

def QSorted {α : Type} (l : List ((Int × Int) × α)) : Prop :=
  List.Pairwise (fun a b => KeyLt a.1 b.1) l

theorem KeyLt_trans {a b c : Int × Int} (h1 : KeyLt a b) (h2 : KeyLt b c) : KeyLt a c := by
  unfold KeyLt at *; omega

theorem qInsert_mem_keys {α : Type} (k : Int × Int) (v : α) (l : List ((Int × Int) × α))
    (e : (Int × Int) × α) (h : e ∈ qInsert k v l) : e = (k, v) ∨ e ∈ l := by
  induction l with
  | nil => simp [qInsert] at h; exact Or.inl h
  | cons x xs ih =>
    obtain ⟨k', v'⟩ := x
    unfold qInsert at h
    split at h
    · simp at h; rcases h with h | h | h
      · exact Or.inl h
      · exact Or.inr (by simp [h])
      · exact Or.inr (by simp [h])
    · split at h
      · simp at h; rcases h with h | h
        · exact Or.inl h
        · exact Or.inr (by simp [h])
      · simp at h; rcases h with h | h
        · exact Or.inr (by simp [h])
        · rcases ih h with h | h
          · exact Or.inl h
          · exact Or.inr (by simp [h])

/-- Insertion keeps the queue strictly ordered by key. -/
theorem qInsert_sorted {α : Type} (k : Int × Int) (v : α) (l : List ((Int × Int) × α))
    (h : QSorted l) : QSorted (qInsert k v l) := by
  induction l with
  | nil => simp [qInsert, QSorted]
  | cons x xs ih =>
    obtain ⟨k', v'⟩ := x
    unfold QSorted at *
    rw [List.pairwise_cons] at h
    unfold qInsert
    split
    · rename_i hlt
      rw [List.pairwise_cons, List.pairwise_cons]
      refine ⟨?_, h⟩
      intro e he
      simp at he
      rcases he with rfl | he
      · exact hlt
      · exact KeyLt_trans hlt (h.1 e he)
    · split
      · rename_i hne heq
        subst heq
        rw [List.pairwise_cons]
        exact ⟨h.1, h.2⟩
      · rename_i hnlt hne
        rw [List.pairwise_cons]
        refine ⟨?_, ih h.2⟩
        intro e he
        rcases qInsert_mem_keys k v xs e he with rfl | he
        · have hne' : ¬ (k.1 = k'.1 ∧ k.2 = k'.2) := fun h => hne (Prod.ext h.1 h.2)
          unfold KeyLt at *
          dsimp only at *
          omega
        · exact h.1 e he

/-- A fresh key grows the queue by exactly one event; no event is overwritten or lost. -/
theorem qInsert_fresh_length {α : Type} (k : Int × Int) (v : α) (l : List ((Int × Int) × α))
    (h : ∀ e ∈ l, e.1 ≠ k) : (qInsert k v l).length = l.length + 1 := by
  induction l with
  | nil => simp [qInsert]
  | cons x xs ih =>
    obtain ⟨k', v'⟩ := x
    have hk : k' ≠ k := h (k', v') (by simp)
    unfold qInsert
    split
    · simp
    · split
      · rename_i _ heq; exact absurd heq.symm hk
      · simp; exact ih (fun e he => h e (by simp [he]))

/-- The scheduler's sequence number is strictly larger than every queued one, so its
key is never already present: an insertion at an existing time cannot overwrite. -/
theorem scheduler_key_fresh {α : Type} (time seq : Int) (l : List ((Int × Int) × α))
    (h : ∀ e ∈ l, e.1.2 < seq) : ∀ e ∈ l, e.1 ≠ (time, seq) := by
  intro e he heq
  have := h e he
  rw [heq] at this
  simp at this

/-! ### Queue writers and the freshness invariant -/

/-- Every queued sequence number is at most the world's counter. This is the world
invariant that makes `scheduler_key_fresh` applicable; here it is an assumption on the
queue, preserved by the two modeled writers below and not by restore of a snapshot, which
is checked outside this model. -/
def SeqBelow {α : Type} (l : List ((Int × Int) × α)) (seq : Int) : Prop :=
  ∀ e ∈ l, e.1.2 ≤ seq

/-- Writer 1, `World::schedule`: bump the counter, insert under the bumped value. The
key is fresh, the queue grows by one, order and the invariant hold. -/
theorem schedule_writer {α : Type} (time seq : Int) (v : α) (l : List ((Int × Int) × α))
    (hb : SeqBelow l seq) (hs : QSorted l) :
    (qInsert (time, seq + 1) v l).length = l.length + 1 ∧
      QSorted (qInsert (time, seq + 1) v l) ∧ SeqBelow (qInsert (time, seq + 1) v l) (seq + 1) := by
  refine ⟨qInsert_fresh_length _ _ _ ?_, qInsert_sorted _ _ _ hs, ?_⟩
  · intro e he heq
    have := hb e he
    rw [heq] at this
    exact absurd this (by dsimp only; omega)
  · intro e he
    rcases qInsert_mem_keys _ _ _ e he with rfl | he
    · simp
    · have := hb e he; omega

/-- Writer 2, the pop-and-reinsert at `world.rs:421`: the earliest event is removed and
put back under the same key. The key was just removed, so nothing is overwritten and the
queue is the same sequence of keys. -/
theorem reinsert_writer {α : Type} (k : Int × Int) (v v' : α) (rest : List ((Int × Int) × α))
    (hs : QSorted ((k, v) :: rest)) :
    qInsert k v' rest = (k, v') :: rest := by
  unfold QSorted at hs
  rw [List.pairwise_cons] at hs
  cases rest with
  | nil => rfl
  | cons e es =>
    obtain ⟨k', w⟩ := e
    have hlt : KeyLt k k' := hs.1 (k', w) (by simp)
    unfold qInsert
    simp [hlt]

/-! ### The decode budget -/

/-- `DecodeBudget::item`: an item is admitted only below both limits. -/
def budgetItem (maxContainer maxTotal container total : Nat) : Option (Nat × Nat) :=
  if container ≥ maxContainer then none
  else if total ≥ maxTotal then none
  else some (container + 1, total + 1)

theorem budgetItem_exact (maxContainer maxTotal container total : Nat)
    (h1 : container < maxContainer) (h2 : total < maxTotal) :
    budgetItem maxContainer maxTotal container total = some (container + 1, total + 1) := by
  unfold budgetItem; simp [Nat.not_le.mpr h1, Nat.not_le.mpr h2]

theorem budgetItem_refuses_at_limit (maxContainer maxTotal container total : Nat)
    (h : maxContainer ≤ container ∨ maxTotal ≤ total) :
    budgetItem maxContainer maxTotal container total = none := by
  unfold budgetItem
  rcases h with h | h
  · simp [h]
  · by_cases h' : container ≥ maxContainer <;> simp [h', h]

end Aincrad.Foundation
