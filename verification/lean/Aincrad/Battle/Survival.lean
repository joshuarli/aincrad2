import Aincrad.Battle.Anatomy

/-!
Survival: when a body stops being a living body because of what it has lost
(`contracts.rs::survival_lost`).

The rule is the engine's, including the early return: a part that belongs to a survival
group is judged by its group alone and never reaches the vital-tag test (the grouped
vital early return, `observed`); and the test reads each part's own condition, not the
condition it works at.
-/

namespace Aincrad.Battle

/-- Whether one part, taken alone, ends the body: it has a survival group and every
member of that group is gone, or it has none, carries the vital tag and is gone. -/
def partLost (b : BodyDef) (vital : Option Nat) (c : Conds) (i : Nat) : Bool :=
  match b.part? i with
  | none => false
  | some d =>
    match d.survival with
    | some g =>
      !((List.range b.size).any fun j =>
          ((b.part? j).any fun e => e.survival = some g) && c.at j != .gone)
    | none => vital.any (fun v => d.tags.contains v) && c.at i = .gone

/-- A body is lost when some part is lost. -/
def survivalLost (b : BodyDef) (vital : Option Nat) (c : Conds) : Bool :=
  (List.range b.size).any (partLost b vital c)

/-- The members of a survival group. -/
def groupMembers (b : BodyDef) (g : Nat) : List Nat :=
  (List.range b.size).filter fun j => (b.part? j).any fun e => e.survival = some g

end Aincrad.Battle
