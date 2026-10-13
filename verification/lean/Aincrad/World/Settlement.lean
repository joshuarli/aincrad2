import Init

/-!
The retained encounter completion boundary, conditional on a supplied terminal
payload. The payload is not a model of damage, loot policy or boss attribution.
The frame's own settled flag gates its effects; no auxiliary identity ledger is
introduced. World body publication before completion and private callbacks are
outside this slice.
-/

namespace Aincrad.World.Settlement

structure Identity where
  episode : Nat
  index : Nat
  deriving DecidableEq, Repr

structure Frame where
  identity : Identity
  generation : Nat
  terminal : Bool
  settled : Bool
  held : Bool
  nextIndex : Nat
  fightingMillis : Nat
  sources : Nat
  loot : List Nat
  receipts : List Identity
  deriving DecidableEq, Repr

structure Payload where
  elapsedMillis : Nat
  minted : Nat
  loot : List Nat
  deriving DecidableEq, Repr

/-- Completion is eligible only for the retained terminal frame. Generation is
checked at controller ingress; it is not part of the world's encounter identity. -/
def complete (f : Frame) (id : Identity) (p : Payload) : Frame :=
  if f.identity = id ∧ f.terminal = true ∧ f.settled = false then
    ⟨f.identity, f.generation, f.terminal, true, false, f.nextIndex + 1,
      f.fightingMillis + p.elapsedMillis, f.sources + p.minted,
      f.loot ++ p.loot, f.receipts ++ [id]⟩
  else f

theorem settled_identity (f : Frame) (id : Identity) (p : Payload)
    (h : f.settled = true) : complete f id p = f := by
  simp [complete, h]

theorem complete_twice (f : Frame) (id : Identity) (p q : Payload) :
    complete (complete f id p) id q = complete f id p := by
  unfold complete
  split
  · simp
  · rfl

theorem unrelated_identity (f : Frame) (id : Identity) (p : Payload)
    (h : f.identity ≠ id) : complete f id p = f := by
  simp [complete, h]

theorem nonterminal_identity (f : Frame) (id : Identity) (p : Payload)
    (h : f.terminal = false) : complete f id p = f := by
  simp [complete, h]

theorem completion_effect (f : Frame) (p : Payload)
    (h : f.terminal = true ∧ f.settled = false) :
    (complete f f.identity p).settled = true ∧
    (complete f f.identity p).held = false ∧
    (complete f f.identity p).nextIndex = f.nextIndex + 1 ∧
    (complete f f.identity p).fightingMillis = f.fightingMillis + p.elapsedMillis ∧
    (complete f f.identity p).sources = f.sources + p.minted ∧
    (complete f f.identity p).loot = f.loot ++ p.loot ∧
    (complete f f.identity p).receipts = f.receipts ++ [f.identity] := by
  simp [complete, h.1, h.2]

def witness : Frame := ⟨⟨7, 2⟩, 1, true, false, true, 2, 0, 0, [], []⟩
def reward : Payload := ⟨2048, 20, [9]⟩

theorem witness_applies :
    complete witness ⟨7, 2⟩ reward =
      ⟨⟨7, 2⟩, 1, true, true, false, 3, 2048, 20, [9], [⟨7, 2⟩]⟩ := by decide

theorem changed_index_refused : complete witness ⟨7, 3⟩ reward = witness := by decide

/-- Dropping the retained settled guard repeats clock, minting and loot effects. -/
def weakComplete (f : Frame) (p : Payload) : Frame :=
  ⟨f.identity, f.generation, f.terminal, true, false, f.nextIndex + 1,
    f.fightingMillis + p.elapsedMillis, f.sources + p.minted,
    f.loot ++ p.loot, f.receipts ++ [f.identity]⟩

theorem missing_guard_duplicates_effect :
    weakComplete (weakComplete witness reward) reward ≠ weakComplete witness reward := by decide

theorem reset_settled_duplicates_effect :
    complete { complete witness witness.identity reward with settled := false }
      witness.identity reward ≠ complete witness witness.identity reward := by decide

end Aincrad.World.Settlement
