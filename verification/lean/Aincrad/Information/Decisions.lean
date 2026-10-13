import Aincrad.Information.Projection

/-!
The interface of a decision, stated as a record.

A decision may depend on the observation the policy allows, on the static knowledge the rules
permit, on the controller's own memory and on explicit randomness, and on nothing else. This
file models those inputs as one record and states that a decision defined as a function of the
record only is unmoved by a change of world that authorized-state equivalence permits.

This is the interface the production decision code is held to, not a proof about that code.
Whether `decide_view` reads only these inputs (it takes the whole `Content`, and borrows the
chronicle, items and stores through the view) is `conformance` and `checker-run` evidence: the
content-access audit and the paired content mutations. The theorems here therefore carry no
`model-proof` claim for contract INF-03.
-/

namespace Aincrad.Information

/-- Everything a decision may read. -/
structure DecisionInputs (Permitted Memory Random : Type) where
  view : Nat → Option Cell
  permitted : Permitted
  memory : Memory
  randomness : Random

/-- The inputs a controller has in a world: the observation of the table, and the permitted
knowledge, memory and randomness it brings. -/
def inputsOf {Permitted Memory Random : Type} (fs : List Field) (b : BandWidth) (a : Observer)
    (w : World) (s : Permitted) (m : Memory) (r : Random) : DecisionInputs Permitted Memory Random :=
  { view := observe fs b a w, permitted := s, memory := m, randomness := r }

/-- A decision defined as a function of the inputs record gives the same result in two
authorized-equivalent worlds when the permitted knowledge, memory and randomness are the same. -/
theorem decision_of_inputs_unmoved {Permitted Memory Random Result : Type}
    (decide : DecisionInputs Permitted Memory Random → Result)
    (fs : List Field) (b : BandWidth) (a : Observer) (w1 w2 : World)
    (h : LowEquivalent fs b a w1 w2) (s : Permitted) (m : Memory) (r : Random) :
    decide (inputsOf fs b a w1 s m r) = decide (inputsOf fs b a w2 s m r) := by
  simp only [inputsOf, observe_noninterference fs b a w1 w2 h]

/-- The interface is not constant: a decision that reads an authorized exact datum differs
between two worlds that differ in it. -/
theorem decision_can_depend_on_authorized_datum :
    ∃ (decide : DecisionInputs Unit Unit Unit → Option Int),
      decide (inputsOf witnessFields witnessBand 0 (witnessWorld 7 40 100 true 3) () () ())
        ≠ decide (inputsOf witnessFields witnessBand 0 (witnessWorld 8 40 100 true 3) () () ()) := by
  refine ⟨fun x => (x.view 0).bind (·.value), ?_⟩
  simp [inputsOf, observe, witnessFields, witnessField, authorizes, witnessWorld, witnessRel, cell]

end Aincrad.Information
