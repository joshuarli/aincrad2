# Half-length authored dungeons — 2026-10-08

The owner selects an actual content geometry change before further individual agent tuning. This halves the 58 shipped dungeon locations to 29: Floor 1 four→two, Floors 2–10 six→three. The unbuilt first-floor eight-level card is not the baseline.

| Floor | Retained route (new names) | Removed tiers (old names) folded into (new names) |
|---|---|---|
| 1 | Town Watch Beat → Burrow Depths | Kobold Warrens → Town Watch Beat; Sunken Spider Den → Burrow Depths |
| 2 | Lapis Labyrinth → Horned Gallery → Throne Approach | Blue Ramp Approach → Lapis Labyrinth; Wind Shaft Stairs → Horned Gallery; Ring Court → Throne Approach |
| 3 | Mist Labyrinth → Root Hall → Sanctum Stair | Fogbound Ascent → Mist Labyrinth; Frontier Chapel → Root Hall; Webbed Belfry → Sanctum Stair |
| 4 | Floodgate Labyrinth → Floodgate Labyrinth Level 2 → Floodgate Labyrinth Level 3 | Floodgate Labyrinth Level 2 → Floodgate Labyrinth; Floodgate Labyrinth Level 4 → Floodgate Labyrinth Level 2; Floodgate Labyrinth Level 5 → Floodgate Labyrinth Level 3 |
| 5 | Colossus Labyrinth → Colossus Labyrinth Level 2 → Colossus Labyrinth Level 3 | Colossus Labyrinth Level 2 → Colossus Labyrinth; Colossus Labyrinth Level 4 → Colossus Labyrinth Level 2; Colossus Labyrinth Level 5 → Colossus Labyrinth Level 3 |
| 6 | Pentagonal Labyrinth → Pentagonal Labyrinth Level 2 → Pentagonal Labyrinth Level 3 | Pentagonal Labyrinth Level 2 → Pentagonal Labyrinth; Pentagonal Labyrinth Level 4 → Pentagonal Labyrinth Level 2; Pentagonal Labyrinth Level 5 → Pentagonal Labyrinth Level 3 |
| 7 | Wyrm Labyrinth → Wyrm Labyrinth Level 2 → Wyrm Labyrinth Level 3 | Wyrm Labyrinth Level 2 → Wyrm Labyrinth; Wyrm Labyrinth Level 4 → Wyrm Labyrinth Level 2; Wyrm Labyrinth Level 5 → Wyrm Labyrinth Level 3 |
| 8 | Black Crown Tree → Black Crown Tree Level 2 → Black Crown Tree Level 3 | Black Crown Tree Level 2 → Black Crown Tree; Black Crown Tree Level 4 → Black Crown Tree Level 2; Black Crown Tree Level 5 → Black Crown Tree Level 3 |
| 9 | Black Keep → Black Keep Level 2 → Black Keep Level 3 | Black Keep Level 2 → Black Keep; Black Keep Level 4 → Black Keep Level 2; Black Keep Level 5 → Black Keep Level 3 |
| 10 | Thousand Snake Castle → Thousand Snake Castle Level 2 → Thousand Snake Castle Level 3 | Thousand Snake Castle Level 2 → Thousand Snake Castle; Thousand Snake Castle Level 4 → Thousand Snake Castle Level 2; Thousand Snake Castle Level 5 → Thousand Snake Castle Level 3 |

Upper-floor stair names are renumbered 1–3; Floors 4–10 display their retained original levels 3 and 6 as levels 2 and 3. Removed locations, encounter tables, grounds and stairs are deleted. Retained stairs keep their minutes, visibility, encounter rates and discovery difficulty. Field bosses still bar the entrance; every final approach still leads to its original boss room.

Encounter tables combine each retained tier with its removed neighbor. Each original group keeps its count and relative weight; identical monster/count groups sum their original weights. Thus the encounter mixture changes, but no monster, XP, drop, price, boss profile or preparation threshold changes. Retained locations keep their original training bands, per-hour encounters, pool sizes and replenishment rates. Traps, rooms and chests remain authored discoveries retargeted to the merged tier. Grounds take the union of original terrain tags; duplicate chance kinds use the larger original odds. Consolidation therefore concentrates discoveries and terrain exposure per retained tier, as well as reducing path length.

Every boss, field boss, bestiary entry, items file, shelf and quest file is byte-identical to the frozen full-content baseline. All battle and narration counterparts remain unchanged. Floor 2 retained difficulties are 300/375/485, Floor 3 330/405/510, Floors 4–10 remain 0/0/0; first-floor routes remain the existing public route graph. No protocol or pack version change is needed for changed authored geometry; regenerated dense world IDs and content fingerprints invalidate incompatible saved runs.

Edited imported source files lose the import marker and use the existing manual ownership convention. Received card archives remain unchanged; normal reimport keeps these files. No idempotence assertion is relaxed. The existing explicit first-floor deepen operation remains an intentional opt-in expansion, not the active shipped topology.

Verification: the new shipped-depth/guarded-route invariant failed on the original first-floor four-tier route before edits and passed after. The same test compiles all ten world floors, battle, narration, codex and story and checks the bridge. Four-tier labyrinth parser tests use explicit legacy graph data independent of current source depth. The dungeon data test updates merged placements and corrects an existing wrong expectation that the one-vanguard hidden room had two occupants. The first-floor source-order test now expects ten locations. Native paired three-seed timing and actual cooperative boss participation remain the parent run’s next measurement, followed by eight paired screening seeds and twenty fresh qualification seeds.

Focused checks passed under offline `iteration-test`, using the existing root
integration target: `labyrinth::tests` (3), `life::dungeon::tests` (2), and
`the_shipped_pack_knows_what_each_of_its_floors_holds` (1). `git diff --check`
is clean. Dense world locks are regenerated; battle/text locks were compiled
and remain byte-identical. No workspace CI, release build or world batch was run
by the content implementation.

The first paired native candidate reached an existing floor-cap defect and failed:
run overrides remove upper floor definitions while preserving dense authored IDs
and their generated gates. After the last retained boss fell, a gate into the
excluded next floor passed its ordinary boss-fall condition, although the capped
pack could no longer quote a hub fare. Observation then correctly rejected the
invalid instant route. The retained regression reproduces that exact panic before
the fix. The route resolver now keeps edges with an endpoint outside a nonempty
runtime floor index closed, covering physical routes as well as instant gates.
Floorless fixtures retain their existing routing; valid gates keep their existing
opening conditions and fares. This is a floor-cap correction, not a difficulty
change. Both native comparison sides must use the corrected executable; failed
partial candidate artifacts remain separate evidence.

The floor-cap regression now passes for caps 1, 2 and 3. All eleven focused
`floors::tests` pass, including normal hub fares, atomic party payment, scheduler
ordering, route closure and the existing end rule. The floorless travel obligation
regression also passes. Four of five map tests pass; the remaining unchanged map
fixture fails the fame-calendar-history invariant after directly advancing time,
not the route behavior. That separate fixture issue was not changed here.
