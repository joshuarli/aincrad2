# Card pack 05: the frontier of floors 4 to 10

The answer to a content request for floors 4 to 10 (retired; it is in git history), received on 2026-10-06
from `/home/josh/Downloads/pack`: 716 cards in 21 JSON parts. `parts/` keeps
every file byte for byte as received; `corrected/` is the version imported.

Each floor has 56 bestiary cards (13 monsters, two bosses, 40 moves and one
field-boss trophy), 15 country cards (six zones, seven weapons and two armor
pieces), and 31 places cards (six levels, six zone grounds, creature kinds,
four remedies, two field tools and twelve dwellings). Floor 10 has nine new
shop weapons, so its country part has 17 cards and its total is 104. The other
floors have 102 each. Floors 4 to 6 total 306; floors 7 to 10 total 410.

The creatures and bosses are rewritten under their existing identities, each
field boss bars its floor's six-level labyrinth, and each floor gains 42 beds,
21 in each town, including a six-bed lease with a kitchen and forge or cellar.
Their world, battle and narration declarations stay together in the content
files written by the frontier importer. The import also writes plain gear and
remedy/tool recipes using the existing books and recipe conventions.

All seven floors are imported and `content/pack.kdl` now builds them. They have not
been judged by a world batch. Their numbers are authored starting points, not a claim
that those floors are calibrated.

## Corrections

The accepted version preserves the authored levels, encounters, phases, remedies,
techniques and doctrines except for the five redundant natural weapons below.
It fixes existing identities and the concrete contract failures the checker and
compiler reported. No checker allowances were added for this pack.

- Existing names retain their original punctuation, including Iron-Shell Crab,
  Crab-Pot Grotto, Boatman's Tonic, Smuggler's Cove and Queen's Way. White-Coil
  General's boss title and creature name agree. Runtime references normalize
  names, so spelling these names differently would break existing life content.
- Every first labyrinth level retains its original labyrinth id and name;
  the received parts had appended `-level-1` and `Level 1`. Its authored
  description, encounters, ground and stair difficulty are retained.
- Seven trophies had reused ids belonging to existing weapons or crafted life
  gear. Only the new trophies and their boss reward references are renamed:

  | Received id | Accepted id |
  |---|---|
  | `shellback-quay-mace` | `shellback-altar-maul` |
  | `ossuary-hammer` | `centurion-crest-hammer` |
  | `golem-splitter` | `stoneback-crown-axe` |
  | `sunscale-jaw-mace` | `sunscale-cove-maul` |
  | `matron-bound-halberd` | `matron-spinneret-halberd` |
  | `blackfang-keel-pick` | `blackfang-wing-pick` |
  | `white-coil-guard-spear` | `white-coil-crest-spear` |

- The new remedies also reused existing draught identities. Existing shop
  draughts remain quick draughts; the new remedies keep their received effects,
  prices and making, under new names and ids:

  | Received id | Accepted id |
  |---|---|
  | `canal-draught` | `floodgate-slow-draught` |
  | `dust-draught` | `catacomb-slow-draught` |
  | `quarry-draught` | `pentagon-slow-draught` |
  | `coast-draught` | `tide-cave-slow-draught` |
  | `canopy-draught` | `crown-tree-slow-draught` |
  | `blackland-draught` | `karn-nerve-draught` |
  | `eastern-draught` | `banner-hall-slow-draught` |

  Blackland Draught's original authored id is `highland-draught-nine`; its
  name still conflicted with the new remedy. Both forms are now checked.
- Tomb Beetle, Cliff Vulture, Quarry Golem, Branch Ape and Ridge Vulture lose
  their secondary claw weapon. Each keeps its primary mandible, beak or slam,
  its two authored moves and its `mob` doctrine. The extra claw inherited an
  aimable heavy move behind the primary family's unaimable heavy move. The
  doctrine chooses by ability id within the natural-weapon tier, so the aimed
  heavy could never be selected; reordering the weapons would not fix it.
  The compiler refuses that shadowed technique. Shared weapon families and
  doctrine rules are unchanged.
- 274 prose fields are corrected where the checker found 527 near-copy pairs: move
  descriptions, tells, behavior notes, gear flavors and a few remedy and
  dwelling descriptions. These say what is particular to their card and
  retain its terrain, fighting behavior and remedy limitations.

Pack 03's imported life changes with the rewrite, as it did for floors 2 and 3.
Its seven field-boss keys now originate from `boss-part`, with `chance` 1000
and a `broken` harvest part; six previously required an intact part. Their
part names and crafting consumers remain unchanged, and their descriptions
now describe the broken part. Four chests per floor, 28 in all, move to the
higher levels their cards name. The first-level chest remains at the original
labyrinth location. `pack-03/parts` remains untouched.

## Checking and importing

The arsenal and both frontier rewrites are one pack in three directories.
Omitting a rewrite restores its floors to the original arsenal draft and
leaves the life content naming things that no longer exist.

```
a2-cards check-cards content/cards/pack-01 content/cards/pack-04/corrected content/cards/pack-05/corrected --world content --battle content
a2-cards import-cards content/cards/pack-01 content/cards/pack-04/corrected content/cards/pack-05/corrected --into content
a2-cards check-cards content/cards/pack-02 content/cards/pack-03/corrected --world content --battle content
a2-cards import-cards content/cards/pack-02 content/cards/pack-03/corrected --into content
```

The first landing applied the mutually referring arsenal and life changes
together. Both ordinary imports are then checked against the completed tree;
an import reads frozen inputs, tries its result on a scratch copy and changes
the tree only if it builds as currently listed and with all ten floors listed.
The shipped locks describe only the built floors; scratch all-floor builds
have their own locks and check the world, battle, narration and bridge.

Validation of the accepted tree:

- Combined frontier check: 29 parts, 954 cards, no problems, one existing
  allowance for floor 3's early mist-moth encounter. Pack 05 alone: 21 parts,
  716 cards, no problems and no allowances.
- Life check: 14 parts, 1,716 cards, no problems, 33 existing allowances.
- All 33 card tests pass, including both importers' file-for-file idempotence
  checks and all-ten-floor builds of world, battle, narration and the bridge.
  All 86 Cardinal library tests and its four CLI tests pass.
- The built floor list, floors 1 to 3, shared arsenal/rules and all three
  shipped locks are unchanged. No upper-floor calibration or activation is
  claimed by these compilation checks.

The shipped dungeon geometry was taken over by hand on 2026-10-08: Floor 1 has
two tiers and Floors 2–10 have three. These cards remain the received authoring
archive. The source world, labyrinth and discovery files use the existing manual
ownership convention, so ordinary reimport keeps their shortened topology and
retargeted references. The unused first-floor eight-level expansion requires an
explicit deepen operation and is not the current playable first floor.
`check-cards` names where these cards differ from the files kept by hand (the
first floor's tiers, the chests of the shortened climbs) as superseded, not as
problems.

Gardening later gave nine of these homes a garden to dig: Rovia Lockside Room,
Rovia Old Lock House and Usco Cutters Common House (floor 4), Gosukai Seep
Cellar Lease (floor 6), Sluve Upper Cask House and Frieven Iron Landing House
(floor 8), Veld Bilberry Room and Karn Sheltered Wall House (floor 9) and
Sazanka Terrace Window Room (floor 10). Their corrected cards carry the
`garden` feature and the describe the lodgings files hold, so an ordinary
reimport keeps the gardens their plots are dug in. The raw parts are untouched.
