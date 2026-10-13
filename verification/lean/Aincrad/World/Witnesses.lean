import Aincrad.World.Contracts

/-!
Satisfiable positive witnesses: concrete small worlds in which the registered
statements' preconditions hold and the effects commit. A statement about a model
in which nothing can happen would be worthless; these say it is not.
-/

namespace Aincrad.World

/-- Two kinds: weapon (0) and armor for slot 1 (1). -/
def witnessRules : Rules :=
  { capacity := 3, maxCarried := 4, maxActs := 8, maxStore := 4, slots := 2
    isWeapon := fun k => k == 0
    armorSlot := fun k => if k == 1 then some 1 else none
    waitMin := 1, waitMax := 60, episodeCap := 60 }

/-- Three people, each with a weapon; the first two form a band with a purse. -/
def witnessSpec : Spec :=
  { rules := witnessRules, nLocations := 2, nDwellings := 0, start := 0
    players := [⟨true, 10, some 0⟩, ⟨true, 0, some 1⟩, ⟨true, 20, some 2⟩]
    items := [⟨0, 0⟩, ⟨0, 1⟩, ⟨0, 2⟩]
    bands := [⟨0, [0, 1], 5⟩] }

/-- The witness world is accepted by initialization: the invariants are jointly satisfiable
by a world with several people, items, a band and money. -/
theorem witness_init_accepted : witnessSpec.init.isSome = true := by decide

/-- A person in two bands is rejected, not repaired. -/
theorem witness_two_bands_rejected :
    ({ witnessSpec with bands := [⟨0, [0, 1], 5⟩, ⟨2, [1, 2], 0⟩] } : Spec).init = none := by
  decide

/-- Giving to the purse commits: wallet down, purse up, same total. -/
theorem witness_give_purse :
    (witnessSpec.build.actGivePurse 0 3).toOption.map
      (fun o => (o.world.wallet 0, o.world.purse 0, o.events)) = some (7, 8, ["purse-given"]) := by
  decide

/-- A turn is not atomic: the first act commits, the second fails, and the first's
effect stays. -/
theorem witness_turn_not_atomic :
    (let out := witnessSpec.build.applyTurn
      { actor := 0, acts := [.givePurse 3, .givePurse 100], wait := 5 }
     (out.world.wallet 0, out.world.purse 0, out.failures.map (·.1), out.action))
      = (7, 8, [1], none) := by
  decide

/-- A dead person cannot start an action: the model refuses. -/
theorem witness_dead_cannot_start :
    (witnessSpec.build.die 0).bind (fun w => w.beginEpisode 0 5) = none := by
  decide

end Aincrad.World
