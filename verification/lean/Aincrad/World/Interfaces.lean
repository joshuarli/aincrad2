import Aincrad.World.Weakened

/-!
Interface drafts for the world/battle boundary (WLD-10) and settlement identity
(WLD-11). Only the relations are written; no theorem is proved about them, and nothing
here is registered. They state what a later composition proof must establish, so a
reviewer can read the demand before the proof exists.
-/

namespace Aincrad.World

/-- What a battle holds of the world's people while a fight is running: for each
combatant who is a world player, the items they brought in. The battle never names an
item that is not the player's. -/
structure BattleHold where
  fighters : List (Nat × List Nat)

/-- WLD-10, import: every combatant is a living world player and brings only items they
own and have equipped or carried. -/
def ImportRelation (w : World) (b : BattleHold) : Prop :=
  ∀ f ∈ b.fighters, f.1 < w.nPlayers ∧ w.alive f.1 = true
    ∧ ∀ i ∈ f.2, w.owner i = .player f.1

/-- WLD-10, the live body has one owner: while a fight holds a player, no band store or
second person lists any item that player brought. -/
def NoDuplicateOwnerWhileHeld (w : World) (b : BattleHold) : Prop :=
  ∀ f ∈ b.fighters, ∀ i ∈ f.2, ∀ q, q < w.nPlayers → q ≠ f.1 → i ∉ w.carried q

/-- WLD-10, settlement: the world after a fight differs from the world before only in
the components a settlement may change (the people who fought, the items they brought,
and money by recorded sources and sinks); every other item keeps its owner. -/
def SettlementPreserves (w w' : World) (b : BattleHold) : Prop :=
  w'.nPlayers = w.nPlayers ∧ w'.nItems = w.nItems
    ∧ ∀ i, i < w.nItems → (∀ f ∈ b.fighters, i ∉ f.2) → w'.owner i = w.owner i

/-- WLD-11: a settlement keyed by its causal identity applies at most once; applying it a
second time is the identity. `settle` is the settlement as a function of the world and
its identity. -/
def SettlementIdempotent (settle : World → Nat → World) : Prop :=
  ∀ (w : World) (id : Nat), settle (settle w id) id = settle w id

/-- WLD-11: reapplying a settlement is not replaying an ordinary act: the act may be
applied again with a new effect while the settlement may not. The distinction is that
the settlement's identity is recorded in the world. -/
def IdentityRecorded (done : World → Nat → Prop) (settle : World → Nat → World) : Prop :=
  ∀ (w : World) (id : Nat), done (settle w id) id

end Aincrad.World
