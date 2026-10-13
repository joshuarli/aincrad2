import Aincrad.World.ReviewRegressions
import Aincrad.World.Interfaces
import Aincrad.Battle.FightTheorems

/-!
The finite world/battle bridge carries world ownership and battle actor identities.
The world model has no player body state and the battle model's gear definitions do not
name runtime item identities, so this relation does not claim body or equipment parity.
-/

namespace Aincrad.Composition

abbrev World := Aincrad.World.World
abbrev Fight := Aincrad.Battle.FS
abbrev Hold := Aincrad.World.BattleHold

def fighterIds (fight : Fight) : List Nat := fight.fs.map Aincrad.Battle.Fighter.id

/-- The retained fight contains an actor for each world participant named by the hold. -/
def ArenaRoster (fight : Fight) (hold : Hold) : Prop :=
  ∀ f, f ∈ hold.fighters → f.1 ∈ fighterIds fight

/-- Item identities in a hold must be in the world inventory's dense range. -/
def HeldItemsBounded (world : World) (hold : Hold) : Prop :=
  ∀ f, f ∈ hold.fighters → ∀ item, item ∈ f.2 → item < world.nItems

/-- The part of the bridge supported by the current models: a valid world, live world
participants with bounded items, and a matching set of battle actor identities. -/
def WorldBattleBoundary (world : World) (fight : Fight) (hold : Hold) : Prop :=
  Aincrad.World.Valid world
    ∧ Aincrad.World.ImportRelation world hold
    ∧ HeldItemsBounded world hold
    ∧ ArenaRoster fight hold

/-- A held item is still located exactly once in the world model. The battle hold is a
reference to the live player's item; it does not become a second world owner. -/
theorem held_item_has_one_world_location (world : World) (fight : Fight) (hold : Hold)
    (hboundary : WorldBattleBoundary world fight hold) (f : Nat × List Nat)
    (hf : f ∈ hold.fighters) (item : Nat) (hi : item ∈ f.2) :
    Aincrad.World.ItemAt world item (.player f.1) := by
  obtain ⟨hvalid, himport, hbounded, _⟩ := hboundary
  obtain ⟨_, _, howner⟩ := himport f hf
  have hitem : Aincrad.World.ItemsOk world := hvalid.2.1
  have hitemAt := hitem.2 item (hbounded f hf item hi)
  rw [howner item hi] at hitemAt
  exact hitemAt

/-- A finite world trace made only of transfers leaves the complete item and participant
boundary unchanged. The battle side may advance independently provided its actor IDs stay
fixed; its changing anatomy and timeline are outside the world ownership projection. -/
theorem transfer_trace_preserves_world_battle_boundary
    (world world' : World) (fight fight' : Fight) (hold : Hold) (effects : List Aincrad.World.Effect)
    (hboundary : WorldBattleBoundary world fight hold)
    (htransfers : ∀ e, e ∈ effects → ∃ a b n, e = .transfer a b n)
    (hworld : world.run effects = some world')
    (hfightIds : fighterIds fight' = fighterIds fight) :
    WorldBattleBoundary world' fight' hold := by
  obtain ⟨hvalid, himport, hbounded, hroster⟩ := hboundary
  have hvalid' : Aincrad.World.Valid world' := Aincrad.World.run_valid effects world world' hvalid hworld
  have hframe : Aincrad.World.TransferFrame world world' :=
    Aincrad.World.transfer_trace_frame effects world world' htransfers hworld
  have himport' : Aincrad.World.ImportRelation world' hold := by
    intro f hf
    obtain ⟨hp, halive, howner⟩ := himport f hf
    refine ⟨by rw [hframe.nPlayers]; exact hp, ?_, ?_⟩
    · rw [hframe.alive]; exact halive
    · intro item hi
      rw [congrFun hframe.owner item, howner item hi]
  have hbounded' : HeldItemsBounded world' hold := by
    intro f hf item hi
    rw [hframe.nItems]
    exact hbounded f hf item hi
  have hroster' : ArenaRoster fight' hold := by
    intro f hf
    rw [hfightIds]
    exact hroster f hf
  exact ⟨hvalid', himport', hbounded', hroster'⟩

/-! ### Positive and negative finite witnesses -/

def heldWitness : Hold :=
  { fighters := [(0, [0]), (1, [1])] }

def witnessFighter (id : Nat) : Aincrad.Battle.Fighter :=
  { id, side := 0, life := .active, nextInjury := 0, parts := [], wounds := [], gear := [],
    vitality := 1, blood := none, hands := 0, capacities := [], anatomy := none }

def witnessFight : Fight :=
  { fs := [witnessFighter 0, witnessFighter 1], xs := [], now := 0, seq := 0, queue := [],
    pending := none, work := [], tide := 0, over := false, horizon := -1, deaths := [],
    friendly := 0, phases := [], evs := [] }

theorem witness_world_battle_boundary :
    WorldBattleBoundary Aincrad.World.witnessSpec.build witnessFight heldWitness := by
  have hvalidB : Aincrad.World.ValidB Aincrad.World.witnessSpec.build := by
    by_contra hinvalid
    have hnone : Aincrad.World.witnessSpec.init.isSome = false := by
      simp [Aincrad.World.Spec.init, hinvalid]
    rw [Aincrad.World.witness_init_accepted] at hnone
    contradiction
  have hvalid : Aincrad.World.Valid Aincrad.World.witnessSpec.build :=
    (Aincrad.World.valid_iff _).2 hvalidB
  refine ⟨hvalid, ?_, ?_, ?_⟩
  · intro f hf
    simp only [heldWitness, List.mem_cons, List.mem_singleton, List.not_mem_nil, or_false] at hf
    rcases hf with hf | hf
    · cases hf
      simp [Aincrad.World.ImportRelation, Aincrad.World.witnessSpec, Aincrad.World.Spec.build]
    · cases hf
      simp [Aincrad.World.ImportRelation, Aincrad.World.witnessSpec, Aincrad.World.Spec.build]
  · intro f hf item hi
    simp only [heldWitness, List.mem_cons, List.mem_singleton, List.not_mem_nil, or_false] at hf
    rcases hf with hf | hf
    · cases hf
      simp only [List.mem_cons, List.mem_singleton, List.not_mem_nil, or_false] at hi
      rcases hi with hi | hi <;> subst item <;> decide
    · cases hf
      simp only [List.mem_cons, List.mem_singleton, List.not_mem_nil, or_false] at hi
      rcases hi with hi | hi <;> subst item <;> decide
  · intro f hf
    simp only [heldWitness, List.mem_cons, List.mem_singleton, List.not_mem_nil, or_false] at hf
    rcases hf with hf | hf
    · cases hf
      simp [fighterIds, witnessFight, witnessFighter]
    · cases hf
      simp [fighterIds, witnessFight, witnessFighter]

def missingItemHold : Hold := { fighters := [(0, [99])] }

theorem import_relation_alone_accepts_missing_item :
    Aincrad.World.ImportRelation Aincrad.World.witnessSpec.build missingItemHold := by
  intro f hf
  simp only [missingItemHold, List.mem_singleton] at hf
  cases hf
  simp [Aincrad.World.witnessSpec, Aincrad.World.Spec.build]

theorem composed_boundary_rejects_missing_item :
    ¬ WorldBattleBoundary Aincrad.World.witnessSpec.build witnessFight missingItemHold := by
  intro h
  obtain ⟨_, _, hbounded, _⟩ := h
  have hitem : 99 ∈ ([99] : List Nat) := by simp
  have hbound := hbounded (0, [99]) (by simp [missingItemHold]) 99 hitem
  norm_num [Aincrad.World.witnessSpec, Aincrad.World.Spec.build] at hbound

end Aincrad.Composition
