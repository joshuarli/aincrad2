import Aincrad.Semantics.Arith

/-!
The anatomy of a combatant under `reference-v1`: a parent forest of parts, the
condition ladder, and the capability dependency that rides on the attachment.

Everything here states what `a2_battle` does (the pack types in `crates/battle/src/pack.rs`
and `stats.rs::effective`), over mathematical `Int`/`Nat`. The reference profile is
stated for parameter values whose permille products fit `i32`; the engine's
`i32::try_from` on a larger product would be an integrity failure, which this model
does not describe.
-/

namespace Aincrad.Battle

open Aincrad.Semantics

/-- `floor(v * p / 1000)`: `a2_battle::num::pm`. -/
def pm (v p : Int) : Int := floorDiv (v * p) 1000

/-- `floor(v * 1000 / whole)`, or 0 when there is no whole: `a2_battle::num::share`. -/
def share (v whole : Int) : Int := if whole ≤ 0 then 0 else floorDiv (v * 1000) whole

/-- The condition ladder of one part. -/
inductive Cond where
  | sound | wounded | crippled | gone
  deriving DecidableEq, Repr, Inhabited

def Cond.rank : Cond → Nat
  | .sound => 0 | .wounded => 1 | .crippled => 2 | .gone => 3

def Cond.ofRank? : Nat → Option Cond
  | 0 => some .sound | 1 => some .wounded | 2 => some .crippled | 3 => some .gone
  | _ => none

def Cond.lt (a b : Cond) : Bool := a.rank < b.rank
def Cond.le (a b : Cond) : Bool := a.rank ≤ b.rank

/-- The worse of two conditions. -/
def Cond.worse (a b : Cond) : Cond := if a.rank ≥ b.rank then a else b

theorem Cond.ofRank?_rank (c : Cond) : Cond.ofRank? c.rank = some c := by cases c <;> rfl

/-- One authored part (`PartDef`). `-1` on the wire is `none` here. -/
structure PartDef where
  capacities : List (Nat × Int)
  integrity : Int
  parent : Option Nat
  severable : Bool
  slots : List Nat
  survival : Option Nat
  tags : List Nat
  tissues : List Nat
  vitalShare : Int
  weight : Int
  deriving DecidableEq, Repr

/-- A body plan (`BodyPlanDef`): the parts, indexed by position. -/
structure BodyDef where
  parts : List PartDef
  woundedAt : Int
  crippledAt : Int
  stumpBleed : Int
  stumpTreat : Option Nat
  deriving DecidableEq, Repr

namespace BodyDef

def size (b : BodyDef) : Nat := b.parts.length

def part? (b : BodyDef) (i : Nat) : Option PartDef := b.parts[i]?

def parent (b : BodyDef) (i : Nat) : Option Nat := (b.part? i).bind (·.parent)

/-- The walk up from `i`, nearest ancestor first, taking at most `size` steps. On a
parent forest the walk ends by itself and is shorter than `size`; a cycle keeps it
running until the fuel is spent. -/
def walkUp (b : BodyDef) : Nat → Option Nat → List Nat
  | 0, _ => []
  | _, none => []
  | fuel + 1, some p => p :: walkUp b fuel (b.parent p)

def ancestors (b : BodyDef) (i : Nat) : List Nat := walkUp b b.size (b.parent i)

/-- A cycle is reachable upward from `i`. -/
def cyclicFrom (b : BodyDef) (i : Nat) : Bool := decide (b.size ≤ (b.ancestors i).length)

/-- The parent relation is a forest: no part is its own ancestor. -/
def acyclic (b : BodyDef) : Bool := !((List.range b.size).any b.cyclicFrom)

/-- Every named parent is a part of the body. -/
def parentsInRange (b : BodyDef) : Bool :=
  b.parts.all fun d => d.parent.all fun p => decide (p < b.size)

/-- `part` and everything hanging from it, in the engine's discovery order: repeated
passes over the parts in ascending index, each adding a part whose parent is already in
the set (`set_condition`). The order is observable through the events a loss emits. -/
def belowPass (b : BodyDef) (below : List Nat) : List Nat :=
  (List.range b.size).foldl
    (fun acc c => if !acc.contains c && ((b.parent c).any acc.contains) then acc ++ [c] else acc)
    below

/-- `k` passes from `{i}`. -/
def belowIter (b : BodyDef) (k i : Nat) : List Nat :=
  (List.range k).foldl (fun acc _ => b.belowPass acc) [i]

def below (b : BodyDef) (i : Nat) : List Nat := b.belowIter b.size i

/-- `i` is `p`, or hangs from it through at most `k` steps up. -/
def hangsK (b : BodyDef) (p : Nat) : Nat → Nat → Bool
  | 0, i => decide (i = p)
  | k + 1, i => decide (i = p) || (b.parent i).any (b.hangsK p k)

/-- `i` is `p` or hangs below it. -/
def hangsFrom (b : BodyDef) (p i : Nat) : Bool := b.hangsK p b.size i

/-- The capability dependency of reference-v1: a part works no better than what it
hangs from. The relation is kept apart from attachment because a later profile may
give a part dependencies that are not its ancestors; in reference-v1 they coincide
(`capDeps_eq_ancestors`). -/
def capDeps (b : BodyDef) (i : Nat) : List Nat := b.ancestors i

theorem capDeps_eq_ancestors (b : BodyDef) (i : Nat) : b.capDeps i = b.ancestors i := rfl

/-- Faults of an authored body, in the order the pack validator reports them: part
count, then each part's parent and integrity in index order, then cycles. -/
inductive Fault where
  | partCount | danglingParent | nonpositiveIntegrity | cyclicAttachment
  deriving DecidableEq, Repr

def Fault.id : Fault → String
  | .partCount => "part-count"
  | .danglingParent => "dangling-parent"
  | .nonpositiveIntegrity => "nonpositive-integrity"
  | .cyclicAttachment => "cyclic-attachment"

def firstFault (b : BodyDef) : Option Fault :=
  if b.size = 0 then some .partCount
  else
    let perPart := b.parts.findSome? fun d =>
      if d.parent.any (fun p => b.size ≤ p) then some Fault.danglingParent
      else if d.integrity ≤ 0 then some Fault.nonpositiveIntegrity
      else none
    match perPart with
    | some f => some f
    | none => if b.acyclic then none else some .cyclicAttachment

def wellFormed (b : BodyDef) : Bool := (b.firstFault).isNone

end BodyDef

/-- The condition of every part, by index, with `sound` for an index off the body. -/
abbrev Conds := List Cond

def Conds.at (c : Conds) (i : Nat) : Cond := c.getD i .sound

/-- The condition a part works at (`stats::effective`): its own, or worse because of an
ancestor that is gone, or crippled while carrying the limb tag. A sound hand on a broken
arm grips nothing; a hand is not disabled by a hurt torso. -/
def effective (b : BodyDef) (limb : Option Nat) (c : Conds) (i : Nat) : Cond :=
  (b.ancestors i).foldl
    (fun worst p =>
      let above := c.at p
      let isLimb := limb.any fun l => ((b.part? p).map (·.tags)).any (·.contains l)
      if above = .gone || (above = .crippled && isLimb) then worst.worse above else worst)
    (c.at i)

end Aincrad.Battle
