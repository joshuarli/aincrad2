import Aincrad.Information.Projection
import Aincrad.Information.Disclosure

/-!
Deliberately weakened models. This module is outside the registry and is not imported by
`Aincrad`: it exists to show the controls bite. A noninterference theorem alone is satisfied by
a projector that returns nothing; the positive controls are what such a projector, and one that
ignores a disclosure, cannot pass; the equivalence is what a projector that shows a hidden or
banded datum exactly cannot satisfy.
-/

namespace Aincrad.Information.Weakened

open Aincrad.Information

abbrev Projector := List Field → BandWidth → Observer → World → Nat → Option Cell

def Noninterfering (proj : Projector) : Prop :=
  ∀ fs b a w1 w2, LowEquivalent fs b a w1 w2 → proj fs b a w1 = proj fs b a w2

/-- A projector that returns an empty object. -/
def emptyObserve : Projector := fun _ _ _ _ _ => none

theorem empty_is_noninterfering : Noninterfering emptyObserve := fun _ _ _ _ _ _ => rfl

/-- And it fails the positive control: it does not move when an authorized fact does. -/
theorem empty_fails_positive_control : ¬ Sensitive emptyObserve := by
  intro h
  apply h witnessFields witnessBand 0 (witnessWorld 7 40 100 true 3) (witnessWorld 8 40 100 true 3)
    0 (witnessField .ownState .exact)
  all_goals first | rfl | simp [witnessField, authorizes, witnessWorld, witnessRel]

/-- A projector that shows every datum exactly, whatever the policy. -/
def leakyObserve : Projector := fun fs _ _ w i =>
  match fs[i]? with
  | none => none
  | some _ => some ⟨some (w.present i), some (w.count i), some (w.value i)⟩

theorem leaky_fails_noninterference : ¬ Noninterfering leakyObserve := by
  intro h
  have hl := witness_equivalent_but_distinct.2.1
  have := congrFun (h _ _ _ _ _ hl) 2
  simp [leakyObserve, witnessFields, witnessField, witnessWorld] at this

/-- A projector that shows a banded datum at its exact value. -/
def bandLeak : Projector := fun fs b a w i =>
  match fs[i]? with
  | none => none
  | some f =>
    if authorizes f.cls (w.rel a i) (w.disclosed i) = true then some (cell .exact b w i) else none

theorem band_leak_fails_noninterference : ¬ Noninterfering bandLeak := by
  intro h
  have hl := witness_equivalent_but_distinct.2.1
  have := congrFun (h _ _ _ _ _ hl) 1
  simp [bandLeak, witnessFields, witnessField, authorizes, witnessWorld, witnessRel, cell] at this

/-- A projector that ignores disclosure: a consequence is never shown. -/
def noDisclose : Projector := fun fs b a w i =>
  match fs[i]? with
  | none => none
  | some f =>
    if authorizes f.cls (w.rel a i) false = true then some (cell f.precision b w i) else none

private def trapFields : List Field := [witnessField .consequenceDisclosure .exact]

private def trapWorld (damage : Int) : World :=
  { value := fun _ => damage, present := fun _ => true, count := fun _ => 1,
    rel := fun _ _ => .holder, disclosed := fun _ => true }

/-- A disclosed trap's damage on the actor must move the actor's observation; a projector that
ignores disclosure fails that control. -/
theorem no_disclose_fails_positive_control : ¬ Sensitive noDisclose := by
  intro h
  apply h trapFields witnessBand 0 (trapWorld 3) (trapWorld 5) 0 (witnessField .consequenceDisclosure .exact)
  all_goals first
    | (funext i; cases i <;> simp [trapFields, witnessField, authorizes, trapWorld, noDisclose])
    | simp [trapFields, witnessField, authorizes, trapWorld]

/-- A belief projector that replaces the held value with the truth. -/
def truthReplacing (w : BeliefWorld) (a : Observer) (k : Nat) : Option BeliefView :=
  (w.held a k).map fun c => ⟨w.truth k, c.confidence, recalled c.confidence (w.share a)⟩

theorem truth_replacing_fails_preservation :
    ¬ ∀ (w : BeliefWorld) (a : Observer) (k : Nat),
      (truthReplacing w a k).map (·.value) = (w.held a k).map (·.value) := by
  intro h
  have := h { truth := fun _ => 1, held := fun _ _ => some ⟨2, 700, 0⟩, share := fun _ => 500 } 0 0
  simp [truthReplacing] at this

/-- A belief projector that does not scale confidence by the retrieval share. -/
def unscaled (w : BeliefWorld) (a : Observer) (k : Nat) : Option BeliefView :=
  (w.held a k).map fun c => ⟨c.value, c.confidence, c.confidence⟩

theorem unscaled_fails_the_share :
    ¬ ∀ (w : BeliefWorld) (a : Observer) (k : Nat),
      unscaled w a k = projectBelief w a k := by
  intro h
  have := h { truth := fun _ => 1, held := fun _ _ => some ⟨2, 700, 0⟩, share := fun _ => 500 } 0 0
  simp [unscaled, projectBelief, recalled] at this

end Aincrad.Information.Weakened
