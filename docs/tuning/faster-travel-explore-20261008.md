# Faster travel and dungeon exploration, 2026-10-08

The owner requests half the travel and dungeon exploration time so the world
flows faster. This follows the earlier reduction in authored labyrinth tiers.
The current candidate also includes harder bosses and the shared raid preparation
fix; the paired world runs judge that combined candidate.

## Authored pacing

Every positive authored edge duration in all ten `floors/*/world.kdl` files is
halved, rounding upward to a positive whole simulation minute. Nothing besides
those edge minutes changes in those files. Public floor gates remain instant,
with their existing fares and opening conditions.

| Floor | Edges | Previous sum of edge minutes | Candidate sum |
| --- | ---: | ---: | ---: |
| 1 | 10 | 620 | 310 |
| 2 | 13 | 375 | 189 |
| 3 | 13 | 375 | 189 |
| 4–10, each | 13 | 130 | 65 |

The sums describe authored edges, not a route or a player's daily travel. Floors
2 and 3 contain odd durations, so their sums are slightly above exactly half.
The source audit compares all 127 edges against the frozen baseline and confirms
that every other byte in the ten world files is unchanged.

Field exploration retains `explore-minutes 120`. Labyrinth exploration uses the
new required `dungeon-explore-minutes 60`. The shared explore verb accepts
60–120 minutes of work, and the worker's Searching speed still changes elapsed
time after validating those bounds. Encounter exposure, fatigue and Searching
practice continue to follow the time actually spent. Foraging's field search
cadence remains based on `explore-minutes`.

The resolver, agent action estimates and commitment horizon use one typed
location-kind duration helper. Planners may estimate an unavailable action before
checking its legality, so kinds other than labyrinth retain the general estimate;
the resolver still permits exploration only in unsafe fields and labyrinths.
The codex now describes both field and dungeon Searching durations.

## Contracts

The new required `TuningDef.dungeon_explore_minutes` changes the serialized content
schema. `PACK_FORMAT` advances from 46 to 47; previous compiled content packs are
rejected and must be rebuilt. Source tuning declarations must provide the new
duration, and Cardinal rejects zero or durations outside the explore verb bounds.
The controller wire protocol remains 26 and the save format remains 46.

The paired baseline is compiled with the same new executable. Its source tree
receives only `dungeon-explore-minutes 120` as a schema adaptation, preserving its
previous field and dungeon exploration behavior. Its explore verb bounds remain
120–120. The original frozen source manifest is retained beside the adaptation
record under `.work/faster-harder-paired-20261008/`.

## Verification and judgment

Focused checks cover field versus dungeon episode duration through the shared
resolver, successful completed exploration, Searching speed in both location
kinds, agent action and commitment horizons, required authored durations and
content round trips. The combined candidate is judged with paired three-seed runs
at 200 players, three floors and 90 days. This screening does not qualify five or
ten floors, and it does not replace the later full gate.

The four focused checks pass under the existing `iteration-test` profile:

- Cardinal's required-duration, positive-duration, verb-bound and content round
  trip test: 1/1.
- The shared resolver's field/dungeon duration and completed exploration test:
  1/1.
- The existing Searching pace test, extended to dungeon durations: 1/1. Ordinary,
  quicker and slower field searches take 120, 118 and 123 minutes; their dungeon
  equivalents take 60, 59 and 62 minutes.
- The agent's exploration commitment horizon test: 1/1. A search before a meeting
  90 minutes away overlaps it in a field and leaves time before it in a dungeon.

The action-duration estimate is also covered by the focused raid preparation
checks.
