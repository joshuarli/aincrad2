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

private def beliefWitness : BeliefWorld :=
  { truth := fun _ => 1, held := fun _ _ => some ⟨2, 700, 0, .observed⟩,
    share := fun _ => 500, itemAuthor := fun _ => none }

/-- Returning no claims loses a held belief and also invents absence for an empty store. -/
def emptyBeliefs : BeliefProjector := fun _ _ _ => none

theorem empty_beliefs_fails_faithfulness : ¬ BeliefFaithful emptyBeliefs := by
  intro h
  have hf := h beliefWitness 0 0
  simp [BeliefFaithful, emptyBeliefs, beliefWitness] at hf

/-- A belief projector that replaces the held value with the truth. -/
def truthReplacing : BeliefProjector := fun w a k =>
  (w.held a k).map fun c =>
    ⟨w.truth k, c.confidence, recalled c.confidence (w.share a), projectSource w.itemAuthor c.source⟩

theorem truth_replacing_fails_faithfulness : ¬ BeliefFaithful truthReplacing := by
  intro h
  have hf := h beliefWitness 0 0
  simp [BeliefFaithful, truthReplacing, beliefWitness, projectSource, recalled] at hf

/-- A belief projector that does not scale confidence by the retrieval share. -/
def unscaled : BeliefProjector := fun w a k =>
  (w.held a k).map fun c =>
    ⟨c.value, c.confidence, c.confidence, projectSource w.itemAuthor c.source⟩

theorem unscaled_fails_faithfulness : ¬ BeliefFaithful unscaled := by
  intro h
  have hf := h beliefWitness 0 0
  simp [BeliefFaithful, unscaled, beliefWitness, projectSource, recalled] at hf

/-- A book provenance projected without consulting its item author loses the guide attribution. -/
def sourceErasing : BeliefProjector := fun w a k =>
  (projectBelief w a k).map fun v => { v with source := .observed }

theorem source_erasing_fails_faithfulness : ¬ BeliefFaithful sourceErasing := by
  intro h
  let bookWorld : BeliefWorld :=
    { truth := fun _ => 1, held := fun _ _ => some ⟨2, 700, 0, .book 4⟩,
      share := fun _ => 1000, itemAuthor := fun item => if item = 4 then some 9 else none }
  have hf := h bookWorld 0 0
  simp [BeliefFaithful, sourceErasing, bookWorld, projectBelief, projectSource, recalled] at hf

/-- A faulty told-event path that silently replaces the teller's incident with the true doer. -/
def applyClaimLeaky (w : ClaimWorld) : ClaimEvent → ClaimWorld
  | .told teller hearer i =>
      { w with held := fun h =>
          if h = hearer then { i with doer := w.actDoer i.key, basis := .told teller } :: w.held h
          else w.held h }
  | e => applyClaim w e

theorem truth_reading_told_fails_same_event_independence :
    ¬ ∀ (w1 w2 : ClaimWorld) (teller hearer : Observer) (i : Incident),
      ClaimStoresEqual w1 w2 →
      ClaimStoresEqual (applyClaimLeaky w1 (.told teller hearer i))
        (applyClaimLeaky w2 (.told teller hearer i)) := by
  intro h
  let w1 : ClaimWorld :=
    { actDoer := (fun _ => 1), held := (fun _ => []), presumed := (fun _ _ _ => none),
      knows := (fun _ _ => none), answers := (fun _ _ => (0, 0)) }
  let w2 : ClaimWorld := { w1 with actDoer := (fun _ => 2) }
  let i : Incident := ⟨3, 0, .saw, 7⟩
  have heq : ClaimStoresEqual w1 w2 := by simp [ClaimStoresEqual, w1, w2]
  have hafter := h w1 w2 4 5 i heq
  have heldAtHearer := congrFun hafter.1 5
  simp [ClaimStoresEqual, applyClaimLeaky, w1, w2, i] at heldAtHearer

end Aincrad.Information.Weakened
