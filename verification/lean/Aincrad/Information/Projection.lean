import Aincrad.Information.Policy

/-!
The formal projector and what is proved of it against the independently stated
`LowEquivalent`: equivalent worlds give equal observations (INF-02), a change the policy
authorizes is not hidden by it (the positive control), and the expectation a driver takes
from the policy agrees with the equivalence.
-/

namespace Aincrad.Information

/-- What one observer is shown of one datum: nothing, its band, or its value. -/
def shownAt (p : Precision) (l : Layout) (a : Observer) (w : World) (k : Key) : Option Int :=
  match visibility (l.cls k) (w.rel a k) (w.disclosed k) with
  | .hidden => none
  | .banded => some (p.band (w.value k))
  | .exact => some (w.value k)

/-- The observation: a total table over keys. A key outside the layout is never shown. -/
def observe (p : Precision) (l : Layout) (a : Observer) (w : World) : Key → Option Int :=
  fun k => if k ∈ l.keys then shownAt p l a w k else none

/-- The rows an observer receives, in ascending key order of the layout: presence, order
and count are those of the table. -/
def rows (p : Precision) (l : Layout) (a : Observer) (w : World) : List (Key × Int) :=
  l.keys.filterMap fun k => (observe p l a w k).map fun v => (k, v)

/-- INF-02: authorized-state equivalence implies an equal observation. -/
theorem observe_noninterference (p : Precision) (l : Layout) (a : Observer) (w1 w2 : World)
    (h : LowEquivalent p l a w1 w2) : observe p l a w1 = observe p l a w2 := by
  funext k
  unfold observe
  by_cases hk : k ∈ l.keys
  · simp only [hk, ite_true]
    obtain ⟨hr, hd, hg⟩ := h k hk
    unfold shownAt
    unfold Agrees at hg
    rw [← hr, ← hd]
    revert hg
    cases visibility (l.cls k) (w1.rel a k) (w1.disclosed k) <;> intro hg <;> simp [hg]
  · simp [hk]

/-- The rows are equal whenever the observation is. -/
theorem rows_noninterference (p : Precision) (l : Layout) (a : Observer) (w1 w2 : World)
    (h : LowEquivalent p l a w1 w2) : rows p l a w1 = rows p l a w2 := by
  unfold rows
  rw [observe_noninterference p l a w1 w2 h]

/-- Positive control, structural: a datum authorized at its exact value, changed in one
world and nothing else, falls outside the equivalence. -/
theorem exact_change_breaks_equivalence (p : Precision) (l : Layout) (a : Observer)
    (w1 w2 : World) (k : Key) (hk : k ∈ l.keys)
    (hv : visibility (l.cls k) (w1.rel a k) (w1.disclosed k) = .exact)
    (hne : w1.value k ≠ w2.value k) : ¬ LowEquivalent p l a w1 w2 := by
  intro h
  obtain ⟨_, _, hg⟩ := h k hk
  unfold Agrees at hg
  rw [hv] at hg
  exact hne hg

/-- Positive control, behavioural: the same change moves the observation. A projector that
hid an authorized fact would not satisfy this. -/
theorem exact_change_moves_observation (p : Precision) (l : Layout) (a : Observer)
    (w1 w2 : World) (k : Key) (hk : k ∈ l.keys)
    (hr : w1.rel a k = w2.rel a k) (hd : w1.disclosed k = w2.disclosed k)
    (hv : visibility (l.cls k) (w1.rel a k) (w1.disclosed k) = .exact)
    (hne : w1.value k ≠ w2.value k) : observe p l a w1 ≠ observe p l a w2 := by
  intro h
  have := congrFun h k
  unfold observe shownAt at this
  simp only [hk, ite_true] at this
  rw [← hr, ← hd, hv] at this
  simp at this
  exact hne this

/-- A projector is sensitive when every change the policy authorizes at the exact value
moves what it returns. -/
def Sensitive (proj : Precision → Layout → Observer → World → Key → Option Int) : Prop :=
  ∀ p l a w1 w2 k, k ∈ l.keys → w1.rel a k = w2.rel a k → w1.disclosed k = w2.disclosed k →
    visibility (l.cls k) (w1.rel a k) (w1.disclosed k) = .exact →
    w1.value k ≠ w2.value k → proj p l a w1 ≠ proj p l a w2

theorem observe_sensitive : Sensitive observe :=
  fun p l a w1 w2 k hk hr hd hv hne => exact_change_moves_observation p l a w1 w2 k hk hr hd hv hne

/-! ### Satisfiable witness -/

/-- Three data: the observer's own, one they perceive within a band of 25, and one that is a
privileged diagnostic. -/
def witnessLayout : Layout :=
  { keys := [0, 1, 2]
    cls := fun k => if k = 0 then .ownState else if k = 1 then .authorizedPerception
      else .privilegedDiagnostic }

def witnessPrecision : Precision := { width := 25 }

/-- The observer is the holder of datum 0 and perceives datum 1. -/
def witnessRel : Observer → Key → Relation :=
  fun _ k => if k = 0 then .holder else if k = 1 then .perceiver else .stranger

def witnessWorld (own seen secret : Int) : World :=
  { value := fun k => if k = 0 then own else if k = 1 then seen else secret
    rel := witnessRel
    disclosed := fun _ => false }

/-- Two worlds that differ in a perceived datum within its band and in a privileged
diagnostic are equivalent, and their observations are equal. -/
theorem witness_equivalent_but_distinct :
    witnessWorld 7 40 100 ≠ witnessWorld 7 49 5 ∧
    LowEquivalent witnessPrecision witnessLayout 0 (witnessWorld 7 40 100) (witnessWorld 7 49 5) ∧
    observe witnessPrecision witnessLayout 0 (witnessWorld 7 40 100)
      = observe witnessPrecision witnessLayout 0 (witnessWorld 7 49 5) := by
  have hl : LowEquivalent witnessPrecision witnessLayout 0 (witnessWorld 7 40 100)
      (witnessWorld 7 49 5) := by
    intro k hk
    simp only [witnessLayout, List.mem_cons, List.not_mem_nil, or_false] at hk
    rcases hk with rfl | rfl | rfl <;>
      simp [witnessWorld, witnessRel, Agrees, visibility, witnessLayout, Precision.band,
        witnessPrecision]
  refine ⟨?_, hl, observe_noninterference _ _ _ _ _ hl⟩
  intro h
  have := congrArg (fun w => w.value 2) h
  simp [witnessWorld] at this

/-- The control: changing the authorized, exact datum 0 breaks the equivalence and moves the
observation. -/
theorem witness_control :
    ¬ LowEquivalent witnessPrecision witnessLayout 0 (witnessWorld 7 40 100) (witnessWorld 8 40 100) ∧
    observe witnessPrecision witnessLayout 0 (witnessWorld 7 40 100)
      ≠ observe witnessPrecision witnessLayout 0 (witnessWorld 8 40 100) := by
  refine ⟨?_, ?_⟩
  · apply exact_change_breaks_equivalence _ _ _ _ _ 0 (by simp [witnessLayout])
    · simp [witnessWorld, witnessRel, witnessLayout, visibility]
    · simp [witnessWorld]
  · apply exact_change_moves_observation _ _ _ _ _ 0 (by simp [witnessLayout])
    · simp [witnessWorld]
    · simp [witnessWorld]
    · simp [witnessWorld, witnessRel, witnessLayout, visibility]
    · simp [witnessWorld]

/-! ### The expectation a driver takes from the policy -/

/-- One datum changed between two worlds, in the stated way. -/
def ChangedBy (p : Precision) (ch : Change) (v1 v2 : Int) : Prop :=
  match ch with
  | .withinBand => v1 ≠ v2 ∧ p.band v1 = p.band v2
  | .beyondBand => p.band v1 ≠ p.band v2

/-- A one-datum layout of class `c` (key 0). -/
def oneLayout (c : InfoClass) : Layout := { keys := [0], cls := fun _ => c }

def oneWorld (r : Relation) (d : Bool) (v : Int) : World :=
  { value := fun _ => v, rel := fun _ _ => r, disclosed := fun _ => d }

/-- The expectation is sound: when the policy says the views must agree, the two worlds are
`LowEquivalent` and so their observations are equal. -/
theorem mustAgree_sound (p : Precision) (c : InfoClass) (r : Relation) (d : Bool) (ch : Change)
    (v1 v2 : Int) (hc : ChangedBy p ch v1 v2) (h : mustAgree c r d ch = true) :
    LowEquivalent p (oneLayout c) 0 (oneWorld r d v1) (oneWorld r d v2) ∧
    observe p (oneLayout c) 0 (oneWorld r d v1) = observe p (oneLayout c) 0 (oneWorld r d v2) := by
  have hl : LowEquivalent p (oneLayout c) 0 (oneWorld r d v1) (oneWorld r d v2) := by
    intro k _
    refine ⟨rfl, rfl, ?_⟩
    unfold mustAgree at h
    unfold Agrees oneWorld oneLayout
    simp only
    cases hv : visibility c r d <;> rw [hv] at h <;> simp at h ⊢
    cases ch <;> simp_all [ChangedBy]
  exact ⟨hl, observe_noninterference _ _ _ _ _ hl⟩

/-- The expectation is complete: when the policy says the views may differ, the change is
one the policy authorizes, and the observations do differ. -/
theorem mustAgree_complete (p : Precision) (c : InfoClass) (r : Relation) (d : Bool) (ch : Change)
    (v1 v2 : Int) (hc : ChangedBy p ch v1 v2) (hv : v1 ≠ v2) (h : mustAgree c r d ch = false) :
    observe p (oneLayout c) 0 (oneWorld r d v1) ≠ observe p (oneLayout c) 0 (oneWorld r d v2) := by
  intro hobs
  have := congrFun hobs 0
  unfold observe shownAt oneWorld oneLayout at this
  simp only [List.mem_singleton, ite_true] at this
  unfold mustAgree at h
  cases hvis : visibility c r d <;> rw [hvis] at h this <;> simp at h this
  · cases ch <;> simp_all [ChangedBy]
  · exact hv this

end Aincrad.Information
