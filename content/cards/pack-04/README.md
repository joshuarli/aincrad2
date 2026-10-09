# Card pack 04: what floors 1 to 3 still lacked

The answer to the request for what floors 1 to 3 still lacked
(retired once answered), which arrived on 2026-10-06 as
one JSON document, `floors-1-3.json`: 238 cards in eight parts. It rewrites the
creatures and bosses of floors 2 and 3 under their ids, gives each of the three
floors a field boss, turns each labyrinth into a chain of levels, re-peoples the
open country of floors 2 and 3 and says what its ground is, fills the gaps on those
floors' shop counters and shelves, and adds twelve dwellings to each floor.

Floors 2 and 3 are imported whole and are **not built**. Floor 1 gained its twelve
dwellings and nothing else; the rest of what the pack brings floor 1 is kept here
and is written only when asked.

## What is here

| Path | What |
|---|---|
| `floors-1-3.json` | the document as it arrived |
| `parts/` | the same eight parts, one file each, as received |
| `corrected/` | the eight parts as they are imported: five values changed |

| Part | Cards |
|---|---|
| `floor-01-bestiary` | 13: 1 boss (Rusk the Chain Captain, the field boss), 2 monsters, 9 moves, 1 weapon (his trophy) |
| `floor-01-places` | 21: 8 levels, 1 creature-kinds, 12 dwellings |
| `floor-02-bestiary`, `floor-03-bestiary` | 56 each: 13 monsters (11 rewritten, 2 new), 2 bosses (the field boss and the floor's), 40 moves, 1 weapon (the field boss's trophy) |
| `floor-02-country`, `floor-03-country` | 15 each: 6 zones, 7 weapons, 2 pieces of armor |
| `floor-02-places`, `floor-03-places` | 31 each: 6 levels, 6 zone-grounds, 1 creature-kinds, 4 remedies, 2 field tools, 12 dwellings |

## A third kind of pack

An arsenal pack says how floors are fought and a life pack how they are lived on.
This is a **frontier pack**: it rewrites floors of an arsenal pack and adds what they
lack to be climbed. Half its kinds of card are the arsenal's own (`move`, `monster`,
`boss`, `weapon`, `armor`, `zone`), one is the life pack's (`dwelling`), and five are
new (`level`, `zone-ground`, `creature-kinds`, `remedy`, `field-tool`), so its parts
are told by their names (`floor-02-bestiary`, `-country`, `-places`) and not by
their cards.

It is read beside the arsenal pack whose floors it rewrites. The two are one pack
in two directories, as packs 02 and 03 are:

```
a2-cards check-cards  content/cards/pack-01 content/cards/pack-04/corrected --world content --battle content
a2-cards import-cards content/cards/pack-01 content/cards/pack-04/corrected --into content
```

`check-cards` reads the arsenal parts as what the frontier pack is written against
and checks only the frontier parts. `import-cards` writes the whole arsenal of the
tree, so importing pack 01 by itself takes these floors back to what they were.

Pack 05 now rewrites floors 4 to 10 as well. The current arsenal import includes
all three directories (`pack-01`, `pack-04/corrected`, `pack-05/corrected`);
[pack 05's README](../pack-05/README.md) gives the complete commands. Omitting
either frontier rewrite would replace its floors with their original draft.

## How it was checked

The check holds every card to the request: exactly its shape's fields, with one that
may be `null` still written; every id lower-case words joined by hyphens, one thing
in the document, and either a rewrite the request asked for or nobody else's; every
number within the bounds of the request's §4 and every word on its closed list;
every id a card names in the tree, in pack 01, in pack 03's imported floors or in
the pack itself; each part holding exactly the cards asked of it; every creature
met somewhere and its `zones` saying where; every boss a fight in phases with one
phase of reinforcements, a part worth breaking and a false story whose moves begin
as true ones do; levels numbered from 1 with bands and stairs that never fall and
exactly one barred; each floor's beds adding up; and no text within 0.72 of
another. It also checks the pack against what is already imported: a key of pack
03 still finds its creature and the part of its rewritten body, a chest stands on
the level whose card lists it, and every bulk material of a rewritten floor is
still left by something.

**As received: 9 problems and one allowed. Corrected: none, and one allowed.**

| As received | Count | What was done |
|---|---|---|
| A level lists a chest pack 03 dropped | 2 levels | `lower-horn-store` (floor 2, Blue Ramp Approach) and `lower-mist-iron-chest` (floor 3, Frontier Chapel) are named by the request and are not in the tree: pack 03 dropped both when it was imported, each being a second copy of a chest book. Taken off the two levels, which now list no chest. **Corrected here.** |
| An elite's hit points | 1 monster | `dark-elf-sentinel` had 1080 at level 18. An elite has half again a creature's 48 a level: 1296. **Corrected here.** |
| A chest stands in the one zone the labyrinth was | 4 chests | `lapis-die-coffer`, `throneward-supply-box`, `mistwall-sewing-case` and `frontier-mending-cache` are listed on levels above the first, and pack 03 put every chest of a labyrinth in its one zone. Mended in pack 03: each chest's zone is the level. |
| A key is a drop from a creature that is a boss now | 2 keys | `bullbous-horn` and `regina-silk-heart` were drops from the field boss as a creature. Mended in pack 03: each is a boss's part. |
| A new creature met below the fourth level | 1 level | `fogbound-ascent`, the second level of floor 3, meets `mist-moth`. **Allowed**, by its exact words: the level meets two kinds of creature and a level meets at least two, so the moth cannot be taken out without choosing what replaces it. |

Two more values were corrected when floors 2 and 3 were first built beside floor 1.
The check does not look for this; the compiler's tests of the built packs do: no two
creatures of the built floors are one body plan fighting by one doctrine, since that
is one creature twice with other numbers. A card's `boldness`, `retreat_below` and
`focus` are not carried over, so its doctrine is all of how it fights.

| As received | Count | What was done |
|---|---|---|
| A creature of a body and doctrine the first floor has | 2 monsters | `windwasp` (floor 2) was an `insect` fighting as `mob`, which is the first floor's Thornback Wasp; `hollow-warden` (floor 3) was a `plant` fighting as `mob`, which is the first floor's Little Nepent. Both were made `bold`; the warden is `mob` again since the rule became "not on the same floor or the next, and never with the same techniques", which a floor-3 plant with its own moves keeps. What follows is true of the wasp alone. Their notes say the one "comes on until dead" and the other "feels nothing and holds whoever it catches until one of them is still", and `bold` presses whatever it costs, never covers up and never leaves. It also throws the creature's own skill once it is hurt (the dust dart, the root drag), which `mob` never did. Two things are lost with `mob`, the only doctrine that throws a heavy blow and aims at a limb: the warden's hollow crush is no longer thrown, and the wasp no longer goes for the legs first as its notes have it. **Corrected here.** |

Four of the checker's rules are looser than the request's words, on purpose. A
creature's hit points are 48 a level give or take a tenth, as the request's own
example is. A zone's ways out are compared with the ways the tree has, not with
pack 01's cards, which name a way from one end. A field boss's room is whichever
zone of the floor's country its card says, since pack 01 kept no record of it. And
"the harder to find the higher" is asked of floors 2 and 3 only, as the request
asks it.

## What is imported where

For floors 2 and 3, into `content/floors/<n>/`:

| File | Holds |
|---|---|
| `bestiary/<creature>.kdl` | the eleven creatures rewritten and the two new ones: body, natural weapons, techniques with their tells and words, drops |
| `field-boss.kdl` | the field boss as a boss: world side, battle side and words together, as `boss.kdl` is. Its creature's file is gone |
| `boss.kdl` | the floor's boss rewritten, with phase names of its own |
| `world.kdl` | the six zones re-peopled; the labyrinth as six level places in a line, joined by stairs with names (`floor-2-labyrinth-door`, `floor-2-level-1-stair` and on); the new gear and the shelf on the shops' counters |
| `labyrinth.kdl` | the `labyrinth` as its chain of levels, and the `ground` of each zone and level |
| `items.kdl` | the seven plain weapons and two plain pieces of armor, and the field boss's trophy |
| `shelf.kdl` | the four remedies and two field tools, each with its counterpart in a fight |
| `making.kdl` | a recipe for each remedy, field tool and plain piece of gear, and the `pages` that put it in a book of the floor |
| `lodgings.kdl` | the twelve further dwellings |

What kind of thing a creature is has no table. It is tags on its species in the
battle pack (`tags="taurus humanoid guardian"`), which is where a fear looks.

### What the import decides that no card says

- **A stair takes 30 minutes**, as each stair of the first floor does, and is hidden.
  The door into a labyrinth is not hidden: it is barred. A level's pool is 24 and
  refills at 6 an hour, as a tier of the first floor's.
- **A wandering group is of four at most.** The request allowed six and the world
  meets no more than four of a creature. Four tables are met smaller than written:
  mesa goats on Windcut Shelf and in the Bullbous Den and trembling oxen on South
  Pasture as 2 to 4 where the cards say 2 to 5, storm hornets in the Hornet Cave as
  3 to 4 where the card says 3 to 6.
- **A plain thing is made as the floor's plain thing of its sort is made.** A new
  shop weapon takes the craft, station, difficulty, minutes and fuel of the floor's
  common shop weapon, with a haft where its type has one, and is taught by the same
  book; plain armor of leather, hide or cloth follows the floor's common shop armor.
  This is pack 03's rule: a recipe is in the floor's book of its craft, a shop's if
  the floor has one, else an errand's, else a chest's.
- **A remedy's recipe is its card's `making`**, in the floor's book of its craft by
  the same rule. So the mixed ones are in the floor's shop book of mixing, and the
  bandage, the net and the plain bracers and leggings are in the tailoring book,
  which on both floors is a chest's book of one copy that asks proficiency 440.
- **What a remedy does in a fight is its kind's.** How long a tonic lasts, how long
  an antidote keeps poison off and how long a slow draught takes are the battle
  pack's for the kind, and the card's ticks are not carried over (5 things a
  floor). What a kind leaves outside a fight is taken from the plain remedy of that
  kind already on the shelf: a bandage leaves a wound dressed.
- **A weapon held in the hand can parry where its type can.** A shop's weapon, and
  the hammer or spear a creature carries, is tagged `able-to-parry` when the plain
  weapon of its type is. A way of fighting waits on a blow only with something in
  hand to turn it, and knows that by the tag: without it the floor's own swords were
  fought with as if they could not parry. This is written for every floor of pack 01.
- **A price buys back at a quarter**, as everything on the apothecary's shelf does.
- As pack 01's import does: a status a technique applies at a chance becomes that
  share of its time, every time (52 techniques); what a creature resists and is
  weak to is not carried over (18 creatures); and a boss's patterns are named but
  its techniques do not carry their tags.

## Floor 1

Floor 1's places, creatures and boss are kept by hand, and every test and every
world runs on them. Its twelve dwellings are in `content/floors/1/lodgings.kdl` and
are built: forty more beds on the floor.

Its field boss, his five techniques and his trophy, the two new creatures with
theirs, the eight levels and the kinds of the three are **not in the tree**. They
could not be landed without changing how the floor plays. A boss is found by the
place it stands in, and the simulation takes the first boss room it knows of for
the one a raid goes to: a second boss, standing on the labyrinth's first level,
would be that room. Four more levels are four more places to hunt in. So they are
kept in `corrected/`, and the import writes them only when asked:

```
a2-cards import-cards content/cards/pack-01 content/cards/pack-04/corrected --into content --deepen 1
```

That writes `field-boss.kdl`, `trophy.kdl`, `labyrinth.kdl` (the four new levels as
places with their groups and stairs, the chain of all eight, and their ground) and
two bestiary files, beside the files kept by hand. It also takes one declaration
out of a file kept by hand, the only time an import does: the way `route-11` from
Burrow Depths to Illfang's Chamber, which cannot stand beside the four levels that
now lie between them. A test applies all of this to a scratch copy and builds it.
Importing again without `--deepen` would take the new files out and leave the boss
room unreachable, so the tree would be refused: the way has to be written back by
hand first.

## What changed in pack 03

Nine values of `pack-03/corrected`, in `floor-02.json` and `floor-03.json`:

- `bullbous-horn` and `regina-silk-heart` come by `boss-part` and are certain
  (1000), which is how pack 03 received them: it had made them drops at 200 because
  the tree held a field boss as a creature. `bullbous-horn` is had when the horns
  are `broken`, as every boss's part is; `regina-silk-heart` still asks for the
  spinnerets `intact`, which is the opposite of what a broken part yields and is
  allowed in the life checker by name.
- Four chests stand on the levels their cards name: `lapis-die-coffer` on Wind
  Shaft Stairs, `throneward-supply-box` on Throne Approach, `mistwall-sewing-case`
  on Fogbound Ascent, `frontier-mending-cache` on Sanctum Stair.

The two packs name each other's things, and each import is tried against the tree
with the other's files in it. So the first time, the two keys were turned by hand
between the two imports. Both imports now go into the tree and change nothing.

Three more things of the upper floors moved with the rewrite, none of them built.
Floor 4's boss lost the suffix on its pattern names, because floors 2 and 3 no
longer use "Opening Measure", "Broken Rhythm" and "Last Gate". A status of floor 5
(`blinded`) is now written with the first creature that causes it there. And made
weapons of floors 2 to 8 are measured against the new shop weapons of floors 2 and
3 where their type had none below them.

## What to know before building floors 2 and 3

- **Nothing here is tuned.** `tests/battle/floors/` has a scenario for each of the
  thirty creatures and bosses. Three hunters of the creature's level in the floor's
  shop sword and coat win every fight of every one and none of them dies; a raid
  of the size a boss asks for kills it in eight to twenty seconds. The numbers are
  the importer's rules applied to the cards and are a place to start.
- **Four small creatures die in under two blows**: windwasp, storm hornet, fog bat
  and mist moth. Their bulk is a few hundred permille of a person's and a hunter's
  blow is fifty to ninety.
- **A raid is not told the false story.** A boss's patterns are in the world and the
  battle pack by name, and its techniques do not carry the tags a briefing teaches.
- **The queen's silk heart is never had.** A boss yields a key when a part breaks.
  Nothing yet gives one for a part left whole.
- **Groups of five and six** wait on the world meeting more than four of a creature.
- **The bandage and the net are in a rare book.** A floor has no shop book of
  tailoring, which pack 03's README already says of its plain leather.

The shipped dungeon geometry was taken over by hand on 2026-10-08: Floor 1 has
two tiers and Floors 2–10 have three. These cards remain the received authoring
archive. The source world, labyrinth and discovery files use the existing manual
ownership convention, so ordinary reimport keeps their shortened topology and
retargeted references. The unused first-floor eight-level expansion requires an
explicit deepen operation and is not the current playable first floor; deepening it
takes out the hand-kept ways from Town Watch Beat to Burrow Depths and from Burrow
Depths to Illfang's Chamber, which would skip the levels written between them.
`check-cards` names where these cards differ from the files kept by hand (the
first floor's tiers, the chests of the shortened climbs) as superseded, not as
problems.

The corrected Floor 3 bestiary names `mist-moth-wing-buffet` a "buffeting wing-beat".
The received `parts/` JSON retains "blinding wing-beat" for provenance; the move
promises impact and has no eye-destruction or blinding mechanism.
