# WLD-07 independent first review

X12 review at `02d2eda1`, from contract and Lean statement/definition inspection only.

Contract: location, episode participation, and encounter ownership are mutually consistent; party/raid overlap occurs only where represented.

Verdict: **partial; encounter and shared-transition coverage unsupported**. `EpisodesOk` requires living participants, an allocated episode ID, and equal places for players sharing that ID. `beginEpisode_ok`/`beginEpisode_valid` preserve these conditions. `episode_requires_life` and `shared_episode_shares_place` project the relevant conjuncts of `Valid`.

There is no encounter owner, party/raid participation, travel transition, episode roster, or location referential-integrity predicate. `beginEpisode` allocates a fresh ID for one player only. It cannot construct a genuinely shared episode, even though the state predicate permits one. The register's purse-gift witness does not witness a shared-episode premise.

Review checked a nontrivial satisfiable shared premise:

```lean
def shared : World :=
  { witnessSpec.build with
    nextEpisode := 1
    episode := fun p => if p < 2 then some (0, p + 1) else none }
example : ValidB shared := by decide
```

Two different living players share ID 0 and a place, but have different end times. Theorems accept this because they constrain only the ID and place; no claim of shared timing follows. Separately, WLD-01's `nLocations := 0, start := 99` initialization counterexample shows even a valid world may place living players outside the location domain.

Cheapest weakened model drops the life guard from episode start; the existing `weakBegin_breaks_episodes` then fails `EpisodesOkB`. For shared-place consistency, assign player 1 another place in the shared witness; validity should fail. Encounter duplication cannot be expressed in this state.

Verification: elaborated episode statements and kernel-checked successful single-player start plus the distinct-player shared premise. No shared episode constructor, encounter, travel, or implementation behavior was checked. Full WLD-07 remains open.
