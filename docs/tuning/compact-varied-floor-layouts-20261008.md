# Compact, varied floor layouts — 2026-10-08

The owner asks for nearby boss rooms and varied floor graphs. This changes only authored route endpoints and selected travel minutes on all ten shipped floors. Locations, encounters, bosses, rewards, readiness and party asks, dungeon tiers, discovery rules and inter-floor stairs retain their identities and values. No edge or location is added or removed.

The source counterfactual is commit `949b388a`, with the previously accepted half-depth dungeons, half-duration travel and named-cast buffs. The isolated worktree is `.work/lead-buffs-worktree`; frozen source SHA-256 values, copies of all ten prior graphs, the prewritten audit, metrics and check logs are in its `.work/graph-redesign/`. No canonical run is replaced.

## Travel measurements

Minutes are shortest weighted paths on the authored, undirected graph after the field gate opens and necessary routes are discovered. Hops describe that weighted path. These are travel costs, excluding exploration, fights and rests; hidden field-boss routes still require discovery. Generated paid gates between floor hubs are excluded because these measurements stay on one floor.

| Floor / arrival town | Town → floor boss, minutes / hops | Town → field boss, minutes / hops | Closest safe place → floor boss, minutes |
|---|---:|---:|---:|
| 1 / Town of Beginnings | 160 / 7 → 42 / 5 | — | 45 → 18 |
| 2 / Urbus | 139 / 9 → 44 / 6 | 46 / 4 → 20 / 2 | 131 → 36 |
| 3 / Zumfut | 139 / 9 → 44 / 6 | 66 / 5 → 16 / 2 | 131 → 36 |
| 4 / Rovia | 45 / 9 → 30 / 6 | 20 / 4 → 5 / 1 | 40 → 30 |
| 5 / Karluin | 45 / 9 → 25 / 5 | 20 / 4 → 15 / 3 | 40 → 25 |
| 6 / Stachion | 45 / 9 → 30 / 6 | 20 / 4 → 15 / 3 | 40 → 25 |
| 7 / Rixio | 45 / 9 → 30 / 6 | 20 / 4 → 10 / 2 | 40 → 30 |
| 8 / Frieven | 45 / 9 → 30 / 6 | 20 / 4 → 15 / 3 | 40 → 30 |
| 9 / Karn | 45 / 9 → 25 / 5 | 20 / 4 → 15 / 3 | 40 → 25 |
| 10 / Sazanka | 45 / 9 → 30 / 6 | 20 / 4 → 15 / 3 | 40 → 25 |

Every safe settlement has a strictly shorter boss approach. Floor 1 saves two mandatory walks; every other floor saves three or four. Floors 4–10 keep their existing five-minute edge durations: their gain comes entirely from adjacency changes. Floors 1–3 also compress the dungeon spine to six-to-eight-minute walks; this is selective room proximity rather than another blanket travel multiplier.

## Unweighted topology

The old Floors 2–10 share the same unweighted graph: a four-node circuit, a four-step approach tail and a side branch. Their entire degree sequence is identical. The new layouts have ten distinct unlabelled graph signatures, measured on every same-floor edge, including hidden edges and the dungeon spine. Labels, weights, hidden flags and location kinds are omitted from the signature.

The audit peels leaves to find the single circuit, canonically encodes each attached rooted tree by sorting its child encodings, then chooses the smallest rotation/reflection of the decorated circuit. Two connected graphs with one circuit have the same signature exactly when their adjacency topologies are isomorphic. Floors 2 and 5 share circuit size and degree counts but have different attached tree structures; their signatures differ.

| Floor | Locations / same-floor edges | Circuit size | Degrees above two | Outdoor layout |
|---|---:|---:|---|---|
| 1 | 10 / 10 | 5 | 3, 3 | A five-stop settlement circuit through West Field, Horunka, Tolbana and East Hills. Horunka Forest and its hidden hollow form the optional wooded branch. The short eastern approach reaches Tolbana in two walks. |
| 2 | 12 / 12 | 3 | 4, 3 | A triangular mesa circuit rooted at Urbus, with four town exits. The Redstone Gully fork holds the optional North Table pasture and hidden Bullbous Den; the compact labyrinth approach leaves from Taran. |
| 3 | 12 / 12 | 6 | 3, 3 | A six-stop forest ring with no mandatory outward chain. Dessel has the short Queen Spider Cave spur, while Elf Frontier retains the hidden Moonroot Grove branch. |
| 4 | 12 / 12 | 8 | 3 | An eight-stop lake circuit uses every outdoor place, with no outdoor dead ends. The short shore reaches Sunken Chapel and Crab-Pot Grotto; the longer shore crosses the lake, marsh and orchard. |
| 5 | 12 / 12 | 3 | 4, 3 | A triangle around Shiyaya, Broken Forum and Dry Wash has two distinct arms: Karluin splits into Ash Hills and the dungeon entrance, while Grave Field leads to the field boss. The long-tail branch is attached to a fork, unlike Floor 2. |
| 6 | 12 / 12 | 5 | 3, 3, 3 | A pentagonal canyon circuit has three separate side spurs: Cliff Road, Gale Cleft and the Mason Vault entrance. The village provides the short dungeon approach while the quarry side reaches the field boss. |
| 7 | 12 / 12 | 3 | 7 | Salt Marsh is the river crossing with seven outdoor neighbors. A short levee loop meets the crossing, and both towns, the shore, estuary, cove and cave have individual exits from it. |
| 8 | 12 / 12 | 3 | 5, 4 | Bridge Grove is a five-way canopy junction with town, village and two gathering-ground spokes. Its remaining branch enters a separate Hollow Trunk–Resin Glade–High Nest triangle, so the loop is beyond the hub. |
| 9 | 12 / 12 | 4 | 4, 3 | A four-stop ridge circuit has opposite junctions: Karn leads straight to Old Watch Fort, while Basalt Steps forks toward the Queen’s Way boss and Hound Fields/Wyvern Crags. The village remains on the circuit. |
| 10 | 12 / 12 | 7 | 3 | A seven-stop outer circuit crosses bamboo, terraces, serpent road, forge and gate pass. Ronin Shrine is the short entrance spur from Kuroe, allowing the long castle-road loop to be optional. |

## Gates and discovery

The compiled pack at this source version bars the **labyrinth entrance** on Floors 2–10. Each first labyrinth level names its field guard; Cardinal applies `Opens::Fallen(guard)` to the entrance edge. This is not the older layout in which Nephila barred the first internal stair. The compiler test explicitly checks the entrance and `bars(guard)` on all nine floors.

A separate focused diagnostic instantiates a two-player World from the actual compiled pack and checks `World::truth(route)` on every same-floor edge. Before each guard falls, its boss ground is reachable but no labyrinth or floor-boss location is reachable, including through hidden edges. After setting that guard fallen, the entrance route returns its authored minutes and every floor location becomes reachable. This exercises the resolver’s actual gate predicate rather than inferring it only from the source.

| Floor | Field guard | Compiled entrance edge | Entrance endpoints | Before / after reachable locations |
|---|---|---|---|---:|
| 2 | Bullbous Bow | `floor-2-labyrinth-door` | Hornet Cave ↔ Lapis Labyrinth | 8 / 12 |
| 3 | Nephila Regina | `floor-3-labyrinth-door` | Mist Labyrinth ↔ Queen Spider Cave | 8 / 12 |
| 4 | Great Shellback | `floor-4-labyrinth-door` | Crab-Pot Grotto ↔ Floodgate Labyrinth | 8 / 12 |
| 5 | The Buried Centurion | `floor-5-labyrinth-door` | Colossus Labyrinth ↔ Lower Catacombs | 8 / 12 |
| 6 | Great Stoneback | `floor-6-labyrinth-door` | Mason Vault ↔ Pentagonal Labyrinth | 8 / 12 |
| 7 | Sunscale Crocodile | `floor-7-labyrinth-door` | Tide Cave ↔ Wyrm Labyrinth | 8 / 12 |
| 8 | Silk Matron | `floor-8-labyrinth-door` | Black Crown Tree ↔ Hollow Trunk | 8 / 12 |
| 9 | Blackfang Wyvern | `floor-9-labyrinth-door` | Black Keep ↔ Old Watch Fort | 8 / 12 |
| 10 | White-Coil General | `floor-10-labyrinth-door` | Ronin Shrine ↔ Thousand Snake Castle | 8 / 12 |

The source audit additionally proves every dungeon level remains unavoidable on the boss approach. All two/three ordered tiers, stair difficulties, traps and hidden-room definitions remain intact. Hidden Hollow, Bullbous Den and Moonroot Grove retain hidden incoming edges and remain unreachable over public edges alone. The other field-boss grounds preserve their existing public status. Inter-floor boss stairs are byte-for-byte unchanged. All world, battle and text ID locks remain unchanged.

## Maps

All lines are undirected routes. Labels show minutes; `hidden` routes retain their discovery requirement, and `guard fallen` entrances remain closed until that guard falls. The previous and new Floor 1 and Floor 3 maps show the full adjacency change; the remaining maps show the new full floor graph. Inter-floor stairs are omitted.

### Floor 1, before

```mermaid
graph LR
    n0["Town of Beginnings"]
    n1["West Field"]
    n2["Horunka"]
    n3["Horunka Forest"]
    n4["Hidden Hollow"]
    n5["East Hills"]
    n6["Tolbana"]
    n7["Town Watch Beat (tier)"]
    n8["Burrow Depths (tier)"]
    n9["Illfang's Chamber (boss)"]
    n0 ---|"10m"| n1
    n1 ---|"30m"| n2
    n2 ---|"10m"| n3
    n3 ---|"20m hidden"| n4
    n2 ---|"45m"| n5
    n0 ---|"120m"| n5
    n5 ---|"30m"| n6
    n6 ---|"15m"| n7
    n7 ---|"15m"| n8
    n8 ---|"15m"| n9
```

### Floor 1, after

```mermaid
graph LR
    n0["Town of Beginnings"]
    n1["West Field"]
    n2["Horunka"]
    n3["Horunka Forest"]
    n4["Hidden Hollow"]
    n5["East Hills"]
    n6["Tolbana"]
    n7["Town Watch Beat (tier)"]
    n8["Burrow Depths (tier)"]
    n9["Illfang's Chamber (boss)"]
    n0 ---|"10m"| n1
    n1 ---|"12m"| n2
    n2 ---|"10m"| n3
    n3 ---|"20m hidden"| n4
    n2 ---|"12m"| n6
    n0 ---|"12m"| n5
    n5 ---|"12m"| n6
    n6 ---|"6m"| n7
    n7 ---|"6m"| n8
    n8 ---|"6m"| n9
```

### Floor 2, after

```mermaid
graph LR
    n0["Urbus"]
    n1["Taran"]
    n2["South Pasture"]
    n3["Windcut Shelf"]
    n4["Redstone Gully"]
    n5["North Table"]
    n6["Hornet Cave"]
    n7["Bullbous Den"]
    n8["Lapis Labyrinth (tier)"]
    n9["Horned Gallery (tier)"]
    n10["Throne Approach (tier)"]
    n11["Taurus Throne (boss)"]
    n0 ---|"10m"| n2
    n0 ---|"8m"| n1
    n0 ---|"13m"| n3
    n3 ---|"15m"| n2
    n0 ---|"10m"| n4
    n4 ---|"15m"| n5
    n4 ---|"10m hidden"| n7
    n1 ---|"8m"| n6
    n6 ---|"8m / guard fallen"| n8
    n8 ---|"6m"| n9
    n9 ---|"6m"| n10
    n11 ---|"8m"| n10
```

### Floor 3, before

```mermaid
graph LR
    n0["Zumfut"]
    n1["Dessel"]
    n2["South Mistwood"]
    n3["Rootway"]
    n4["Elf Frontier"]
    n5["Spider Glade"]
    n6["Queen Spider Cave"]
    n7["Moonroot Grove"]
    n8["Mist Labyrinth (tier)"]
    n9["Root Hall (tier)"]
    n10["Sanctum Stair (tier)"]
    n11["Treant Sanctum (boss)"]
    n2 ---|"10m"| n0
    n1 ---|"8m"| n0
    n1 ---|"13m"| n3
    n3 ---|"15m"| n2
    n4 ---|"15m"| n3
    n4 ---|"15m"| n5
    n4 ---|"10m hidden"| n7
    n6 ---|"15m"| n5
    n8 ---|"20m / guard fallen"| n6
    n8 ---|"15m"| n9
    n9 ---|"15m"| n10
    n10 ---|"23m"| n11
```

### Floor 3, after

```mermaid
graph LR
    n0["Zumfut"]
    n1["Dessel"]
    n2["South Mistwood"]
    n3["Rootway"]
    n4["Elf Frontier"]
    n5["Spider Glade"]
    n6["Queen Spider Cave"]
    n7["Moonroot Grove"]
    n8["Mist Labyrinth (tier)"]
    n9["Root Hall (tier)"]
    n10["Sanctum Stair (tier)"]
    n11["Treant Sanctum (boss)"]
    n0 ---|"10m"| n2
    n0 ---|"8m"| n1
    n1 ---|"13m"| n3
    n3 ---|"15m"| n4
    n4 ---|"15m"| n5
    n5 ---|"15m"| n2
    n4 ---|"10m hidden"| n7
    n1 ---|"8m"| n6
    n8 ---|"8m / guard fallen"| n6
    n8 ---|"6m"| n9
    n9 ---|"6m"| n10
    n10 ---|"8m"| n11
```

### Floor 4, after

```mermaid
graph LR
    n0["Rovia"]
    n1["Usco"]
    n2["Canal Reach"]
    n3["Caldera Lake"]
    n4["Reed Marsh"]
    n5["Drowned Orchard"]
    n6["Crab-Pot Grotto"]
    n7["Sunken Chapel"]
    n8["Floodgate Labyrinth (tier)"]
    n9["Floodgate Labyrinth Level 2 (tier)"]
    n10["Floodgate Labyrinth Level 3 (tier)"]
    n11["Hippocampus Basin (boss)"]
    n0 ---|"5m"| n7
    n0 ---|"5m"| n1
    n1 ---|"5m"| n2
    n2 ---|"5m"| n3
    n3 ---|"5m"| n4
    n4 ---|"5m"| n5
    n5 ---|"5m"| n6
    n6 ---|"5m"| n7
    n6 ---|"5m / guard fallen"| n8
    n8 ---|"5m"| n9
    n9 ---|"5m"| n10
    n10 ---|"5m"| n11
```

### Floor 5, after

```mermaid
graph LR
    n0["Karluin"]
    n1["Shiyaya"]
    n2["Ash Hills"]
    n3["Broken Forum"]
    n4["Dry Wash"]
    n5["Grave Field"]
    n6["Lower Catacombs"]
    n7["Sealed Ossuary"]
    n8["Colossus Labyrinth (tier)"]
    n9["Colossus Labyrinth Level 2 (tier)"]
    n10["Colossus Labyrinth Level 3 (tier)"]
    n11["Vacant Court (boss)"]
    n0 ---|"5m"| n2
    n0 ---|"5m"| n1
    n1 ---|"5m"| n3
    n3 ---|"5m"| n4
    n4 ---|"5m"| n1
    n1 ---|"5m"| n5
    n5 ---|"5m"| n7
    n0 ---|"5m"| n6
    n8 ---|"5m / guard fallen"| n6
    n8 ---|"5m"| n9
    n9 ---|"5m"| n10
    n10 ---|"5m"| n11
```

### Floor 6, after

```mermaid
graph LR
    n0["Stachion"]
    n1["Gosukai"]
    n2["Sun Quarry"]
    n3["Split Ravine"]
    n4["Red Canyon"]
    n5["Cliff Road"]
    n6["Mason Vault"]
    n7["Gale Cleft"]
    n8["Pentagonal Labyrinth (tier)"]
    n9["Pentagonal Labyrinth Level 2 (tier)"]
    n10["Pentagonal Labyrinth Level 3 (tier)"]
    n11["Cube Court (boss)"]
    n0 ---|"5m"| n2
    n1 ---|"5m"| n0
    n1 ---|"5m"| n4
    n2 ---|"5m"| n3
    n3 ---|"5m"| n4
    n4 ---|"5m"| n5
    n3 ---|"5m"| n7
    n1 ---|"5m"| n6
    n6 ---|"5m / guard fallen"| n8
    n8 ---|"5m"| n9
    n9 ---|"5m"| n10
    n11 ---|"5m"| n10
```

### Floor 7, after

```mermaid
graph LR
    n0["Rixio"]
    n1["Volupta"]
    n2["River Levee"]
    n3["Salt Marsh"]
    n4["Palm Shore"]
    n5["Red-Dune Estuary"]
    n6["Tide Cave"]
    n7["Smuggler's Cove"]
    n8["Wyrm Labyrinth (tier)"]
    n9["Wyrm Labyrinth Level 2 (tier)"]
    n10["Wyrm Labyrinth Level 3 (tier)"]
    n11["Wyrm Crucible (boss)"]
    n0 ---|"5m"| n2
    n0 ---|"5m"| n3
    n3 ---|"5m"| n1
    n2 ---|"5m"| n3
    n3 ---|"5m"| n4
    n3 ---|"5m"| n5
    n3 ---|"5m"| n7
    n3 ---|"5m"| n6
    n6 ---|"5m / guard fallen"| n8
    n8 ---|"5m"| n9
    n9 ---|"5m"| n10
    n11 ---|"5m"| n10
```

### Floor 8, after

```mermaid
graph LR
    n0["Frieven"]
    n1["Sluve"]
    n2["Canopy Road"]
    n3["Bridge Grove"]
    n4["Flooded Roots"]
    n5["Resin Glade"]
    n6["Hollow Trunk"]
    n7["High Nest"]
    n8["Black Crown Tree (tier)"]
    n9["Black Crown Tree Level 2 (tier)"]
    n10["Black Crown Tree Level 3 (tier)"]
    n11["Crown Heart (boss)"]
    n0 ---|"5m"| n3
    n3 ---|"5m"| n1
    n3 ---|"5m"| n2
    n3 ---|"5m"| n4
    n3 ---|"5m"| n6
    n6 ---|"5m"| n7
    n5 ---|"5m"| n7
    n6 ---|"5m"| n5
    n8 ---|"5m / guard fallen"| n6
    n8 ---|"5m"| n9
    n9 ---|"5m"| n10
    n10 ---|"5m"| n11
```

### Floor 9, after

```mermaid
graph LR
    n0["Karn"]
    n1["Veld"]
    n2["Black Moor"]
    n3["Basalt Steps"]
    n4["Hound Fields"]
    n5["Wyvern Crags"]
    n6["Old Watch Fort"]
    n7["Queen's Way"]
    n8["Black Keep (tier)"]
    n9["Black Keep Level 2 (tier)"]
    n10["Black Keep Level 3 (tier)"]
    n11["Iron Audience (boss)"]
    n0 ---|"5m"| n2
    n0 ---|"5m"| n1
    n1 ---|"5m"| n3
    n3 ---|"5m"| n2
    n3 ---|"5m"| n4
    n3 ---|"5m"| n7
    n4 ---|"5m"| n5
    n0 ---|"5m"| n6
    n8 ---|"5m / guard fallen"| n6
    n8 ---|"5m"| n9
    n9 ---|"5m"| n10
    n10 ---|"5m"| n11
```

### Floor 10, after

```mermaid
graph LR
    n0["Sazanka"]
    n1["Kuroe"]
    n2["Bamboo Hills"]
    n3["Stone Terraces"]
    n4["Serpent Road"]
    n5["Red Gate Pass"]
    n6["Ronin Shrine"]
    n7["Hidden Forge"]
    n8["Thousand Snake Castle (tier)"]
    n9["Thousand Snake Castle Level 2 (tier)"]
    n10["Thousand Snake Castle Level 3 (tier)"]
    n11["Serpent Banner Hall (boss)"]
    n0 ---|"5m"| n2
    n1 ---|"5m"| n0
    n1 ---|"5m"| n5
    n2 ---|"5m"| n3
    n3 ---|"5m"| n4
    n4 ---|"5m"| n7
    n7 ---|"5m"| n5
    n1 ---|"5m"| n6
    n6 ---|"5m / guard fallen"| n8
    n8 ---|"5m"| n9
    n9 ---|"5m"| n10
    n11 ---|"5m"| n10
```

## Verification and remaining judgment

The diagnostic audit was written before editing. Its candidate requirements fail on the frozen source because no boss approach shrinks; all requirements pass after editing. They require at least a 30% weighted reduction and two fewer hops from every arrival town, shorter approaches from every safe settlement, shorter field-boss paths, connected public/hidden graphs, mandatory tiers, no field-gate bypass, ten unique adjacency signatures and exact preservation of all unrelated content.

Commands below run from the isolated worktree, with `PATH=/home/josh/.cargo/bin:$PATH`, `RUSTC_WRAPPER=''` and `CARGO_TARGET_DIR=/home/josh/d/aincrad2/.work/cast-buffs-target` for Cargo.

```sh
python3 .work/graph-redesign/audit.py --candidate
cargo test --locked --profile iteration-test -j 2 -p a2-cardinal --lib shipped_dungeons_have_half_depth_and_keep_their_guarded_boss_routes
cargo test --locked --profile iteration-test -j 2 -p a2-sim --lib dungeon::tests
cargo test --locked --profile iteration-test -j 2 -p a2-sim --lib floors::tests
cargo test --locked --profile iteration-test -j 2 -p a2-sim --lib map::tests
```

Passed: authored route audit; shipped compiler/dungeon test (world, battle, narration, codex, story and bridge); 11 dungeon resolver tests; 11 floor/gate tests; all five map tests.

The map test `a_walked_way_is_never_lost_however_many_facts_arrive_and_a_told_one_can_be` initially failed with `fame calendar history is incomplete`. Its synthetic fixture advances the clock by a day without extending fame history; it does not use these authored graphs. The same test was rerun with the frozen pre-edit graphs and failed identically (`sim-map-baseline-failure.log`). The test helper now invokes the existing `sync_fame_fixture()` after clearing stale scheduled events and before invariant validation. That utility is compiled only for tests and extends canonical calendar-day samples through the fixture's current day. All map assertions remain intact; the five focused tests pass (`sim-map-fixture-fix.log`). No production map logic or fame serialization changes.

The compiled World diagnostic source is `.work/graph-redesign/compiled_routes.rs`. It is temporarily copied into `crates/cardinal/tests/compact_graph_diagnostic.rs` to run `cargo test --locked --profile iteration-test -j 2 -p a2-cardinal --test compact_graph_diagnostic -- --nocapture`, then the temporary test is removed. All nine compiled gates pass.

The explicit world, battle and narration builds and bridge check pass. Their commands and fingerprints follow. The source digest check confirms that all content outside these ten `world.kdl` files is unchanged. This is a pacing/content candidate; there is no claim of a qualified clear rate. The root task freezes the combined candidate before the paired three-seed, 200-player, three-floor, 90-day evaluation. No campaign is run from this graph-only worktree.


```sh
# Use the built a2-cardinal tool in the isolated iteration-test target.
a2-cardinal build content -o .work/graph-redesign/world.pack
a2-cardinal build-battle content -o .work/graph-redesign/battle.pack
a2-cardinal build-battle-text content --battle-pack .work/graph-redesign/battle.pack -o .work/graph-redesign/text.pack
a2-cardinal check-bridge content content
```

| Pack | Content fingerprint |
|---|---|
| World | `e7d47c45e2ddcebb5796bf498ba44f1cd9cbbd8ff5b5536482d9bf72d87c5e91` |
| Battle | `0c8ea73eb4cd25106ed141b1c35ebd2a4bf6e5933ff4c16c71cbd799fcae72b8` |
| Narration | `514cbada53cbc7bada454b77b3989c132876b99de5898f2993ba4d9788e1e39d` |

The existing Ruin Kobold Trooper level-band warning remains. Full workspace tests,
release builds and `make ci` were not run for this content change.
