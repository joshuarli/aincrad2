# Card pack 03: the life of the ten floors, a second answer

A second answer to the request card pack 02 answered: the first request for the life
of the ten floors (the request has since been retired).
Pack 02 came as four parts of thirteen. This one came whole, all ten floors of it,
on 2026-10-06 as `aincrad-life-content-pack.zip`.

Its floors 2 to 10 are imported into the tree, corrected. Its shared parts and its
floor 1 are kept here as received and are not imported: the tree already has those
from pack 02, and these are a different version of them.

## What is here

| Path | What |
|---|---|
| `parts/` | the thirteen parts as received, 1,695 cards |
| `corrected/` | `floor-02` to `floor-10` as they are imported, 1,243 cards |
| `content-part.schema.json` | the JSON Schema of one part, as it came with the pack |
| `existing-world.json` | the world the pack was written against, as it came with the pack: weapon types, body plans, statuses, skills, and each floor's zones, creatures, boss, materials, items, gear and vendors |

The archive also held the thirteen parts a second and a third time, as one JSON array
and as one text file (`aincrad-life-content-pack.json`, `aincrad-life-content-pack.txt`).
They hold the same cards as `parts/`, card for card, and are not kept.

| Part | Cards |
|---|---|
| `shared-rules` | 170: 13 scales, 31 conditions, 3 habits, 91 traits, 16 backgrounds, 16 pastimes |
| `shared-larder` | 111: 20 ingredients, 14 dishes, 14 drinks, 22 furnishings, 30 recipes, 6 books, 5 feast days |
| `shared-cast` | 24 cast members |
| `floor-01` | 138 |
| `floor-02` to `floor-10` | 139 each, 140 on floor 5: 1 floor-life, 6 materials, 9 keys, 12 ingredients (13 on floor 5), 13 fish, 3 waters, 14 dishes, 7 drinks, 2 towns, 8 gear (6 rare, 2 epic), 2 tools, 3 furnishings, 28 recipes, 9 books, 7 chests, 10 dwellings, 2 vistas, 3 errands |

## What is imported and what is not

**Imported: `corrected/floor-02` to `corrected/floor-10`.** The tree's floors 2 to 10
held only what card pack 01 brought (zones, creatures, a boss, shop gear). These
cards are how those floors are lived on, and nothing else has them.

**Not imported: `shared-rules`, `shared-larder`, `shared-cast` and `floor-01`.** The
tree has all four from pack 02, and the game, its tests and the cast's files kept by
hand are built on pack 02's. These are another writer's version of the same things,
not more of them: `shared-rules` has 103 of pack 02's 166 ids and 67 of its own, the
larder 33 of 108, and the cast's 24 ids are all people pack 02 has, with other
sheets. `floor-01` has 138 cards where pack 02's has 160, and a dozen of them are
about the same thing. Importing them would replace the first floor and the rules of
every world that is built today.

So the life of the tree is one pack in two directories: `content/cards/pack-02`
(the rules, the larder, the cast and floor 1) and `content/cards/pack-03/corrected`
(floors 2 to 10). They are checked and imported together:

```
a2-cards check-cards content/cards/pack-02 content/cards/pack-03/corrected --world content --battle content
a2-cards import-cards content/cards/pack-02 content/cards/pack-03/corrected --into content
```

An import writes the whole of a life pack and removes what it no longer has, so
importing either directory by itself takes the other's files out of the tree.

The floors are written to `content/floors/<n>/` in the six files a life pack writes
for a floor (`waters.kdl`, `larder.kdl`, `workshop.kdl`, `library.kdl`,
`dwellings.kdl`, `town.kdl`), by the rules under "What the import writes" in pack
02's README. **They are not built.** `content/pack.kdl` lists floor 1 only, and the
packs built from the tree are the same, byte for byte, with these files in it as
without. The checker and the importer read a floor the pack describes whether or
not the tree builds it, and a test compiles the tree with every floor listed, as all
three packs and against the bridge, so that floors nobody builds do not rot.

## How it was checked

The check above reports no problem: 14 parts, 1,712 cards, 24 allowances. Twenty of
the allowances are pack 02's. As received, this pack's thirteen parts have 419
problems under the same check, 48 of them in the cast's sheets and 26 in the other
parts that are not imported.

Getting the nine floors to none took three things: correcting cards, changing six
of the checker's rules that were wrong above the first floor, and four allowances.

## What was corrected

1,243 of the 1,252 cards of floors 2 to 10 are imported; 910 of them are exactly as
received. Every correction is mechanical unless it says otherwise: the card's own
number moved to the nearest bound, or a reference made to say what the tree says.

| Correction | Count | What was done |
|---|---|---|
| Fuel a recipe asks | 125 recipes | Brought down to the most that what it makes allows, each stock keeping its share. These are the recipes for weapons, rods, staves, hafts and fittings of floors 4 to 10: the pack counted fuel in the middle of a floor's common worth and the checker counts it in the least. |
| Recipes in a book of another craft | 65 recipes | Each floor's shop book of plain recipes is a book of smithing and also taught the floor's plain tailoring (29) and carpentry (36). Each recipe moved to a book of its own craft on its floor: a shop's if the floor has one, else an errand's, else a chest's. No floor has such a shop book, so the tailoring went to the nine tailoring chest books, the carpentry of floors 3 to 10 (32) to their carpentry chest books, and floor 2's carpentry (4) to its errand book. |
| Staples the tree's larder lacks | 55 portions in 49 dishes and drinks | This pack's own larder has honey, onions, lemons and dried healing herbs; pack 02's, which the tree has, does not. Each is asked for as any of its food group: honey (20) as any sweet, onions (8) and dried healing herbs (18) as any greens, lemons (9) as any fruit. Pack 02's draughts ask for "any greens" the same way. |
| Chests outside a labyrinth or a hidden place | 26 chests | Moved to their floor's labyrinth. The request allowed chests in caves and dungeons, and the tree holds those zones as fields. |
| Book facts that were near-copies | 19 facts in 8 books | Reworded. They said one thing each in one pattern ("X takes Y between hours A and B"); each still says what it said, in words of its own water. |
| Ids spelled as the request spelled them | 12 values | Respelled as the tree spells them: four materials (`wasp-wing` is `windwasp-wing`, `serpent-scale` is `marsh-serpent-scale`, `scorpion-stinger` is `ash-scorpion-stinger`, `vulture-quill` is `cliff-vulture-quill`), two zones in five places (`smugglers-cove` is `smuggler-s-cove`, `queens-way` is `queen-s-way`) and what three recipes make (`boatman-s-leggings`, `canopy-king-s-axe`, `queen-s-road-cloak`). |
| The floor lord's key | 9 keys | Each was the lord's part `severed`, and its description said breaking the part spoiled it. The tree yields the thing when the part is broken, cut off or not, so the harvest is `broken` and the description says so. These nine descriptions are rewritten, not moved. |
| The field boss's key | 9 keys | Each named the field boss as a boss and was certain. A field boss is a creature of the tree, so the key is a `drop` from it, with its harvest condition as received and its chance at 200, the top of a creature's scale. |
| The boss's book | 9 books | Each came by `boss-part`. It is found in the boss's room, as its own description says: `find`, with the room's zone. |
| The feast dish's price | 9 dishes | Each floor's dish for twelve was priced as a table (1,120 col on floor 2, 74,217 on floor 10). Brought down to the most a tavern charges for a dish on its floor. |
| A price the world cannot hold | 2 fish | Floor 10's named fish sold for 72,155 and 79,027 col. The world holds a thing's price in sixteen bits, so both are 65,535. |
| A title another floor has | 2 books | Floor 3's cookbook was *A Forester's Table* and floor 4's *Lake and Pan*, which are books of pack 02's floor 1. They are *A Mistwood Forester's Table* (`a-mistwood-forester-s-table`) and *Caldera Lake and Pan* (`caldera-lake-and-pan`). |

### Cards dropped

Nine chests, one a floor. Each held a second copy of the floor's smithing chest book,
which says it comes from another chest and has two copies. The world gives every copy
of a book from the one chest the book names, so a second chest would have doubled
them, and with the book taken out of it the chest's description would be false.

| Floor | Chest | Its book |
|---|---|---|
| 2 | `lower-horn-store` | `horn-at-the-socket` |
| 3 | `lower-mist-iron-chest` | `iron-around-living-wood` |
| 4 | `lower-sluice-book-chest` | `iron-above-water` |
| 5 | `colossus-spare-pattern-chest` | `bronze-at-the-grip` |
| 6 | `pentagon-spare-socket-store` | `spar-and-socket` |
| 7 | `wyrmward-spare-guard-chest` | `the-guard-against-the-salt` |
| 8 | `black-crown-spare-iron-case` | `iron-in-a-narrow-crown` |
| 9 | `black-keep-spare-rivet-box` | `fang-keel-and-long-rivet` |
| 10 | `snake-castle-spare-guard-chest` | `beneath-the-sword-guard` |

## What changed in the checker

Six rules were wrong above the first floor, or wrong on it and allowed there by
name. They are changed for every floor, and two of pack 02's allowances went with
them.

- **A poor fish may ask no proficiency on any floor.** The scale is "poor 0, thirty
  more a floor", which made a poor fish of floor 2 ask exactly 30. It asks anything
  from nothing to its floor's thirty.
- **One let room a floor is nearly free.** The request asks every floor for one, and
  no rent on the scale is nearly free. A let room under the scale is that room, and a
  floor has exactly one. Floor 1's Church Dormitory was allowed by name before.
- **A floor may hold furnishing cards.** The request asks a floor for furniture in its
  own materials, and a recipe can only make a furnishing that has a card. Floor 1's
  three were allowed by name before.
- **Bulk that needs a card is what a creature drops.** The tree holds each floor's
  salves, tonics and errand token as uncommon materials for want of a better word.
  Nothing drops them and they are nobody's fuel.
- **A key in a chest that stands in the hidden place is found there**, as one lying
  there is.
- **An errand may reward an ingredient of its floor that says it comes from that
  errand.** The rule asked whether a grocer sells the reward, which is a question
  about staples; a floor's own ingredient is on no grocer's counter.

One rule is new: **a price is at most 65,535 col**, the most the world holds a
thing's price to be.

Four allowances are new, each for one problem by its exact words:

- `floor-05` and `floor-07` have meat from three kinds of creature built on two body
  plans (jackal, scorpion and beetle; crocodile, crab and turtle), where the checker
  counts families by body plan.
- `floor-08`'s hidden water is in an open zone. The floor's hidden place is a nest in
  the canopy and holds no water; the backwater is inside the Hollow Trunk.
- `floor-10` has two attempts at the food of home, a cutlet bowl and buckwheat
  noodles.

## What the importer needed

- **A pack in more than one directory.** `check-cards` and `import-cards` take
  several directories and read them as one pack.
- **Floors the tree does not build.** A life pack is read against the tree with
  every floor it describes built, on a scratch copy whose manifest lists them. An
  import is tried twice before the tree is touched: as the tree builds, and with
  every floor the tree holds.
- **A trophy is a key.** The tree held each floor's two trophies (the field boss's
  and the lord's) as rare and epic materials, and a key's item has to be a key. The
  arsenal import now writes a trophy as a key, which changed two lines of each
  `content/floors/<n>/items.kdl`.
- **A made weapon is measured on its own floor.** In a fight it starts from the
  dearest weapon of its type its floor's shops sell, or the nearest floor below that
  sells one, and has two points of power more for each point of the card's above
  that weapon's own. It was measured against the dearest in the tree, which is right
  while the tree builds one floor.

## What card pack 04 changed

Card pack 04 rewrote the creatures, bosses and zones of floors 2 and 3 and made
each labyrinth six levels (`content/cards/pack-04/README.md`). Nine values of
`corrected/floor-02.json` and `corrected/floor-03.json` changed with it, so that
these cards still name what the tree has:

- The field boss of each floor is a boss again, so its key (`bullbous-horn`,
  `regina-silk-heart`) comes by `boss-part` and is certain, as received, where the
  correction under "The field boss's key" had made it a drop at 200. Bullbous's is
  had when the horns are `broken`, as a floor lord's is. The queen's still asks for
  her spinnerets `intact`, which no broken part yields: it is the 25th allowance.
- Four chests of the two labyrinths stand on the levels pack 04's cards name
  (`lapis-die-coffer`, `throneward-supply-box`, `mistwall-sewing-case`,
  `frontier-mending-cache`); the rest stay on the first level, which has the id the
  labyrinth's one zone had.

On floors 2 and 3 the first two points under "What to know before building these
floors" are answered by that pack: each has 42 more beds, and the field boss's trophy
has one way into the world. Both still stand for floors 4 to 10.

## What to know before building these floors

- **Plain tailoring and carpentry are in books few will read.** The 65 recipes that
  left the shop books went to chest books of one copy that ask proficiency 440 and
  up, but for floor 2's carpentry, which is in an errand's book. They make the
  floor's shop armor of cloth and hide, its plain rod, its three furnishings and its
  better haft. The shop books' descriptions still speak of the leather and joinery
  that left them. A floor needs a shop book of tailoring and one of carpentry, which is two
  cards a floor nobody has written, and the request's count of two or three shop
  books a floor would then have to become five.
- **Every floor has 24 beds** (25 on floor 10) in 10 dwellings. That was sized for a
  world of a hundred people, and a world is now two hundred.
- **The field boss's trophy is dropped twice over.** The key card gives it from the
  field boss at 200 with a harvest condition; the tree's bestiary still lists it as a
  plain drop every time. While both stand the bestiary's line is what happens: the
  trophy every time the harvest condition is met. A key has one way into the world,
  so the bestiary line goes when the floor is built.
- **Moved chests are described where they were.** The 26 chests now in a labyrinth
  were written for a cave, a vault, a fort or a shrine, and their descriptions and
  ids say so.
- **Prices were written against this pack's own larder.** The staples the upper
  floors' grocers sell are pack 02's, at pack 02's prices, which do not rise with the
  floor.
- **About half of these cards name something of the tree by id** (613 of 1,243), and
  the tree's floors 2 to 10 are pack 01's as it wrote them. If a floor is written
  again, these go with whatever they name:
  - zones: every water, chest, dwelling, vista, town and errand giver, each foraged
    ingredient, and the boss's room where the boss's book is found;
  - creatures: each ingredient and key that is a drop, each harvest condition's part
    of that creature's body plan, and the boss whose broken part is a key;
  - vendors: every shop book, the bought bait and floor 5's salted goat are on the
    counter of the first town's general store (`urbus-general` and its like);
  - items: the six material cards a floor, the two trophies that are keys, the
    thirteen recipes a floor that make weapons and armor the tree already has (its
    shop gear, its quest weapon and the boss's prize), and the materials an errand
    asks for.

  An arsenal import that replaces a floor is refused while that floor's life names
  something the new floor lacks, because the tree would no longer build with every
  floor listed.

## The upper-floor frontier rewrite

Pack 05 now rewrites floors 4 to 10. These corrected life parts keep the same
materials, dishes, recipes, gear and consumers, with seven field-boss keys
changed from creature drops to certain broken boss parts and four chests per
floor moved to their higher labyrinth levels. The first-level chest stays at
the original labyrinth location. Six field-boss keys previously required intact
parts; their harvest state and descriptions now match the broken-part contract.
The raw parts are untouched. [Pack 05's README](../pack-05/README.md) records
the accepted content corrections and the complete arsenal import.

The current life check reports 14 parts, 1,716 cards, no problems and 33 existing
allowances. No allowances were added for the upper-floor rewrite. Floors 1 to 3
are built; floors 4 to 10 remain unbuilt until their stage is calibrated.

Since then all ten floors are built, each upper floor's hidden place was opened by
hand, and every floor's library was taken over by hand when the climbs were halved.
The check now reports no problems, 46 allowances (thirteen of them for the opened
hidden places: their hidden waters and the keys in their chests) and 112 book and
chest cards superseded by the libraries kept by hand.

Stalking and gardening became skills after the pack was written; their aptitudes
are not carded, and the check allows each by name, so it reports 48 allowances.
Gardening gave floor 10's Bean Cellar House a walled bean garden: its corrected card
carries the `garden` feature and the describe the dwellings file holds, so an ordinary
reimport keeps the garden its plot is dug in.
