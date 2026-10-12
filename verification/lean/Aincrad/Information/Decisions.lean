import Aincrad.Information.Projection

/-!
INF-03: a decision is a function of what the policy lets an observer see, of the static
knowledge the rules permit, of the controller's own memory and of explicit randomness.

The statement quantifies over every decision function of that shape, so it is the
obligation the implementation must meet, not a property of one decision procedure. That the
production decision code has no other input (content it may not read, caches, helpers,
globals) is checked by the content-access tests in the information driver.
-/

namespace Aincrad.Information

/-- The static knowledge a controller may be given: the part of the content a person could
know (public rules and the authored asks they have been told). Content the policy does not
authorize, such as a boss's phase thresholds, is `hidden` and is not an input. -/
structure Content (Permitted Hidden : Type) where
  permitted : Permitted
  hidden : Hidden

/-- A decision function reads the observation, the permitted content, the controller's
memory and its randomness, and nothing else. -/
abbrev Decide (Permitted Memory Random Result : Type) :=
  (Key → Option Int) → Permitted → Memory → Random → Result

/-- The decision form of INF-02 and INF-03: authorized-state equivalence, the same permitted
static knowledge, controller memory and decision randomness give the same decision. -/
theorem decision_noninterference {Permitted Memory Random Result : Type}
    (decide : Decide Permitted Memory Random Result)
    (p : Precision) (l : Layout) (a : Observer) (w1 w2 : World)
    (h : LowEquivalent p l a w1 w2) (s : Permitted) (m : Memory) (r : Random) :
    decide (observe p l a w1) s m r = decide (observe p l a w2) s m r := by
  rw [observe_noninterference p l a w1 w2 h]

/-- Changing only the hidden part of the content moves no decision. -/
theorem decision_ignores_hidden_content {Permitted Hidden Memory Random Result : Type}
    (decide : Decide Permitted Memory Random Result)
    (v : Key → Option Int) (c1 c2 : Content Permitted Hidden)
    (hp : c1.permitted = c2.permitted) (m : Memory) (r : Random) :
    decide v c1.permitted m r = decide v c2.permitted m r := by
  rw [hp]

/-- The two together: equivalent worlds under contents that agree on what is permitted. -/
theorem decision_noninterference_content {Permitted Hidden Memory Random Result : Type}
    (decide : Decide Permitted Memory Random Result)
    (p : Precision) (l : Layout) (a : Observer) (w1 w2 : World)
    (h : LowEquivalent p l a w1 w2) (c1 c2 : Content Permitted Hidden)
    (hp : c1.permitted = c2.permitted) (m : Memory) (r : Random) :
    decide (observe p l a w1) c1.permitted m r = decide (observe p l a w2) c2.permitted m r := by
  rw [observe_noninterference p l a w1 w2 h, hp]

/-- The statement is not vacuous: a decision that reads the observer's own datum (authorized
at its exact value) takes different values in two worlds that differ there. -/
theorem decision_depends_on_authorized_datum :
    ∃ (decide : Decide Unit Unit Unit Int),
      decide (observe witnessPrecision witnessLayout 0 (witnessWorld 7 40 100)) () () ()
        ≠ decide (observe witnessPrecision witnessLayout 0 (witnessWorld 8 40 100)) () () () := by
  refine ⟨fun v _ _ _ => (v 0).getD 0, ?_⟩
  simp [observe, shownAt, witnessLayout, witnessWorld, witnessRel, visibility]

end Aincrad.Information
