# Parked world/battle composition candidate

`Composition.WorldBattle.lean` remains outside the Lake module glob because its finite
witness proofs did not build within three attempts. The transfer-trace theorem and the
held-item derivation were elaborated before the failing witness declarations, but no
composition result is claimed from this candidate until the entire file builds and the
counterexample obligations are accepted.

Build attempts:

1. Failed because `Aincrad.World.BattleHold` and `ImportRelation` were not imported. This
   was a source import omission, not an invocation/environment failure.
2. After importing `Aincrad.World.Interfaces`, failed because the witness declarations
   asked Lean to decide `World.Valid` and `ImportRelation`, neither of which had a
   synthesized `Decidable` instance.
3. Replaced those whole-proposition decisions with explicit proof attempts. The build
   still failed: tactic elaboration and goals remained at the positive witness around
   lines 94–96; the import-relation proof and missing-item contradiction remained open
   around lines 136–145 (`ImportRelation` was unused by simplification and `norm_num`
   was unavailable for the final contradiction).

The recorded diagnostics were:

```text
attempt 1: the declarations for BattleHold and ImportRelation were unavailable until Aincrad.World.Interfaces was imported
attempt 2: unsynthesized Decidable instances for WorldBattleBoundary and ImportRelation at the witness declarations
attempt 3:
  WorldBattle.lean:96:5: unknown tactic
  WorldBattle.lean:95:73: unsolved goal: World.ValidB World.witnessSpec.build
  WorldBattle.lean:94:84: unsolved goal: WorldBattleBoundary World.witnessSpec.build witnessFight heldWitness
  WorldBattle.lean:136:8: simp argument Aincrad.World.ImportRelation is unused
  WorldBattle.lean:145:3: unknown tactic
  WorldBattle.lean:140:90: unsolved goal: False, with hbound : 99 < World.witnessSpec.build.nItems
```

The candidate models a live world hold with in-range item IDs and matching battle actor
IDs, then uses the world transfer-frame theorem to preserve it under transfer-only world
traces. It does not model body anatomy, battle equipment-to-world item identity, injury,
resource, settlement, encounter callbacks, or restore. The missing-item interface
counterexample is intended to show that `ImportRelation` alone lacks an inventory bound.
