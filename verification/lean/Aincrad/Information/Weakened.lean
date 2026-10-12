import Aincrad.Information.Projection
import Aincrad.Information.Disclosure

/-!
Deliberately weakened models. This module is outside the registry and is not imported by
`Aincrad`: it exists to show the controls bite. A noninterference theorem alone is
satisfied by a projector that returns nothing; the positive control is what that projector
cannot pass.
-/

namespace Aincrad.Information.Weakened

open Aincrad.Information

/-- A projector that returns an empty object. -/
def emptyObserve (_ : Precision) (_ : Layout) (_ : Observer) (_ : World) : Key → Option Int :=
  fun _ => none

def Noninterfering (proj : Precision → Layout → Observer → World → Key → Option Int) : Prop :=
  ∀ p l a w1 w2, LowEquivalent p l a w1 w2 → proj p l a w1 = proj p l a w2

/-- The empty projector satisfies noninterference trivially. -/
theorem empty_is_noninterfering : Noninterfering emptyObserve :=
  fun _ _ _ _ _ _ => rfl

/-- And it fails the positive control: it does not move when an authorized fact does. -/
theorem empty_fails_positive_control : ¬ Sensitive emptyObserve := by
  intro h
  apply h witnessPrecision witnessLayout 0 (witnessWorld 7 40 100) (witnessWorld 8 40 100) 0
  · simp [witnessLayout]
  · simp [witnessWorld]
  · simp [witnessWorld]
  · simp [witnessWorld, witnessRel, witnessLayout, visibility]
  · simp [witnessWorld]
  · rfl

/-- A projector that shows every datum's exact value regardless of the policy. -/
def leakyObserve (_ : Precision) (l : Layout) (_ : Observer) (w : World) : Key → Option Int :=
  fun k => if k ∈ l.keys then some (w.value k) else none

/-- It is sensitive, and it is not noninterfering: a hidden diagnostic moves it. -/
theorem leaky_fails_noninterference : ¬ Noninterfering leakyObserve := by
  intro h
  have hl : LowEquivalent witnessPrecision witnessLayout 0 (witnessWorld 7 40 100)
      (witnessWorld 7 49 5) := witness_equivalent_but_distinct.2.1
  have := congrFun (h _ _ _ _ _ hl) 2
  simp [leakyObserve, witnessLayout, witnessWorld] at this

/-- A belief projector that replaces the held value with the truth. -/
def truthReplacing (w : BeliefWorld) (a : Observer) (k : Key) : Option Claim :=
  (w.held a k).map fun c => { c with value := w.truth k }

/-- It does not preserve belief: a false belief comes back true. -/
theorem truth_replacing_fails_preservation :
    ¬ ∀ (w : BeliefWorld) (a : Observer) (k : Key), truthReplacing w a k = projectBelief w a k := by
  intro h
  have := h { truth := fun _ => 1, held := fun _ _ => some ⟨2, 700, 0⟩ } 0 0
  simp [truthReplacing, projectBelief] at this

end Aincrad.Information.Weakened
