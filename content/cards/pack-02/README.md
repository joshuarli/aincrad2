# Card pack 02: the life of the ten floors

The answer to the first request for the life of the ten floors: the life of the
enrichment campaign. "The request" below means
that first request, which has since been retired. `a2-cards check-cards` reads and checks
every card. `a2-cards import-cards` writes every kind the world pack has a table for
into the content tree, which is every kind but the cast: the cast's files under
`content/cast/` are written and kept by hand, and their cards are only checked. What
the import writes, and by what rules, is under "What the import writes".

The current tree keeps every floor's `library.kdl`, floor 1's `larder.kdl`,
`town.kdl` and `waters.kdl`, and `rules/world/traits.kdl` and `conditions.kdl`
by hand. The libraries
retain authored chest locations. The larder and tavern retain the
participation campaign's prices: Sardines on Toast costs 150 and sells for 65;
Fisherman's Chowder costs 120 and sells for 45. Fish retain their tuned prices;
traits retain the authored nerve modifiers and rank wording. Original card data
remains unchanged here. The cooking work added `violent-sickness` and `poisoning`
to the shared condition file, with ingredient references and a sickness transition
that the original cards do not define. That file now preserves these authored
conditions, including their order and values. Reimport reports these fifteen files
as kept and preserves their
exact source, while files still carrying the import mark are regenerated.

The subsequent cooking ownership review also keeps these exact twenty-six files by
hand: `floors/3/larder.kdl` through `floors/10/larder.kdl`; `floors/2/town.kdl`
through `floors/10/town.kdl`; `waters.kdl` on floors 3, 4, 5, 6, 7, 8 and 10;
and `larder/dishes.kdl` and `larder/staples.kdl`. This brings the total to forty-one
kept files. Owner commits `4e2b3833` and `1d4aa9c4` authored the kitchen fees,
plain-food ingredients, poison risks and preparation steps absent from the received
cards. Every promotion changes only the ownership header: declaration values, order
and original card JSON remain exact. The other generated files remain replaceable.

## What is here

Four parts of thirteen: `shared-rules` (166 cards in two files, as it arrived),
`shared-cast`, `shared-larder` and `floor-01`.

| File | Cards |
|---|---|
| `shared-rules-1.json` | 13 scales, 29 conditions, 3 habits |
| `shared-rules-2.json` | 91 traits (7 temperament axes, 16 gifts, 14 flaws, 5 fears, 23 aptitudes, 8 knacks, 2 appetite, 2 keeping, 14 lifestyle), 16 backgrounds, 14 pastimes |
| `shared-cast.json` | 35 cast members: 14 core, 21 extended (Sachi's four clubmates, Klein's five friends, twelve others) |
| `shared-larder.json` | 108 cards: 17 ingredients (the grocer's staples), 14 dishes, 13 drinks, 22 furnishings, 31 recipes (9 for the five parts, 22 for the furnishings), 6 books (five primers and one of facts), 5 feast days |
| `floor-01.json` | 160 cards: 1 floor-life, 10 materials, 8 keys, 12 ingredients, 16 fish, 4 waters, 14 dishes, 6 drinks, 3 towns, 14 gear (5 uncommon, 7 rare, 2 epic), 2 tools, 3 furnishings, 34 recipes, 10 books, 8 chests, 10 dwellings, 2 vistas, 3 errands |

`shared-larder.json` and `floor-01.json` did not arrive from outside: they were written
here to the same request, with the first-floor life plan as their design spec.

`shared-rules-1.json` was pasted into a conversation and written out from it; its
whitespace is not the sender's.

## What is not here

`floor-02` to `floor-10` (each floor's materials, keys, fish, waters, ingredients,
dishes, drinks, towns, made gear, tools, recipes, books, chests, dwellings, vistas and
errands). They were never written for this pack. A second answer to the same request
brought them: card pack 03, whose corrected floors 2 to 10 are in the tree beside
this pack's floor 1 (`content/cards/pack-03/README.md`). The two directories are one
life pack and are checked and imported together; importing this one by itself takes
the upper floors' files out of the tree:

```
a2-cards import-cards content/cards/pack-02 content/cards/pack-03/corrected --into content
```

The floors were asked for again, amended by what is listed under "What to know before
using it", and answered by pack 03.

## How it was checked

`a2-cards check-cards content/cards/pack-02 --world content --battle content` checks
every file here against what the request promises: every card has exactly its kind's
fields; ids are well formed, unique within their kind and not those of things that
exist; every id referred to resolves within the pack or in the compiled world and
battle packs, a harvest condition's part to the body plan of the creature named; every
value is on its closed list, and every stat a modifier names with its argument a real
skill, weapon type, pastime, food group, stress cause or habit; numbers are on their
scales; each part holds as many cards of each kind as the request asks; the tier rule
holds (common and uncommon ask for fuel and parts, rare for one key, epic for two with
one from the boss or the named fish); the economy closes (every key wanted by a
recipe, every recipe in one book, every chest book in its chest, every ingredient in
a dish, every fish in a water and a dish, every made thing with one recipe); catch
tables and the weather add to 1000; every cast sheet adds up to its budget exactly;
and no descriptive text is within 0.72 of another, each compared against every other
in the pack.

It reports no problem. Twenty places where the cards leave the request are
allowances in the checker, each for one problem by its exact words and with its
reason; the command prints them as `allowed:`. All of them are listed under "What to
know before using it". Two more were allowances until the floors above arrived and
are now rules for every floor: one let room a floor is nearly free, and a floor may
hold furnishing cards.

The writing is specific. No card's description would be true of another card.

Before the checker there were two throwaway scripts, which it replaces. Three things
they looked at are not in it. Floor 1 was compared with the plan's keys, fish, dishes,
house specialties, books, made things and ten dwellings; that comparison was made once
and is not repeated. The scripts held prices of fish and ingredients, book prices,
chest col, bath and kitchen fees and gear durability to ranges of their own, which the
request does not give. And they held the prose of `shared-larder` and `floor-01` to
plain ASCII, full stops and a length.

## What to know before using it

- **A savour grows with the grade of the dish, in a fight stat.** `fish-savour` is +1
  perception per grade and `red-meat-savour` +1 endurance per grade, so a superb dish
  is +5. The request capped fight stats at 1 or 2. Each card's amount is 1, which the
  checker accepts; the import writes them as they are, and the game holds what one
  source adds to a fight attribute to 2.
- **The stress scale is on 0 to 1000.** Stress in the game is 0 to 100 with nerve
  shaken at 60. The import writes each rung at `(at + 50) / 10`, so "shaken" is at 60.
  It writes the belief-age scale's rungs at `at / 100`, in whole days.
- **A modifier whose argument the world pack lacks is left out.** The import writes a
  comment in its place, and it comes back by itself when the pack defines the thing
  and the cards are imported again. Nothing is left out for that reason now: `jittery`
  slows carpentry, which the game has.
- **There are 91 traits where the request asked for 70 to 90.** The least it asks of
  each family (7 axes, 16 gifts, 14 flaws, 5 fears, 23 aptitudes, 8 knacks, 4 of
  appetite and keeping, 14 lifestyle) comes to 91.
- **Temperament changes nothing by itself.** The seven axes carry no modifiers, which
  is right (the game reads them as numbers), but no pastime is `liked_by` a
  temperament either: liking comes only from lifestyle traits and a few gifts. Who
  enjoys what by nature (the timid a bath, the bold dice) is still to be written.
- **Nobody holds drink differently.** No trait touches `alcohol-tolerance` or
  `habit-gain:alcohol`; only Dice regular touches a habit at all.
- **Bodies barely differ in a fight.** Only Iron will and Weak nerve touch a fight
  attribute (will). Strength, speed and a keen eye in a fight are not here; Strong-
  backed is carrying, Light-footed is pace, Keen-eyed is searching.
- **Seven body cards were amended here so that bodies differ in a fight.** As
  received, only will reached a fight. `light-footed` and `heavy-footed` now move
  agility by 1 a level in place of their `speed:combat` (combat is not work that has a
  pace); `strong-backed` and `slight-build` also move might, `hardy` and
  `tires-easily` endurance, and `keen-eyed` perception, each by 1 a level. The game
  holds what one source adds to a fight attribute to 2, so a level past the second
  adds nothing more in a fight.
- **Lifestyle traits are all regulars of a pastime.** The ones that come from what
  happened to someone (scarred, a survivor, an oath kept or broken) are not here.
- **Knacks all carry the same placeholder modifier.** What a knack does is a battle
  build node, which a card cannot say.
- **Fears differ only by what is feared**, in words. Tying each to zones and creature
  tags is for the importer.
- **The cast's sheets add up, so some differ from their original sketches.**
  A sheet lists every trait it holds, the background's grants included, at its final
  level; a grant is free at its granted level and a raise pays the difference. Each
  sheet spends its budget exactly. Where the sketch did not fit:
  - Kirito: the sketch whole costs 48 of 40; Tongue-tied II and Slight build I pay
    for it.
  - Asuna: the sketch costs 61 of 40. Rapier V, Riposte and Light-footed IV are kept;
    Cooking aptitude IV became III, Tailoring II became I, Quick study III became II;
    Slight build II, Afraid of dark places I and Restless sleeper I refund 9.
  - Klein: 22, not 24 (the source's 24 is two years on). The sketch costs 12 of 30,
    so Persuasive II, Hardy II, Iron will I and four one-point traits fill it. He and
    Kirito list each other: they met on day one.
  - Agil: the sketch costs 43. Iron will II became I; Heavy-footed II and Clumsy I
    refund 7.
  - Argo: the sketch costs 63. Capacious memory IV became III, Light-footed III became
    II, Persuasive III is dropped; Slight build II refunds 6.
  - Diavel: Sword aptitude III became II, to afford Persuasive IV.
  - Kibaou: Tongue-tied III refunds 12, over the cap of 10; it is II.
  - Sachi: Weak nerve III and Afraid of dark places III refund 30 against a cap of 10.
    Weak nerve is II, the fear is dropped, and Restless sleeper I (the source's)
    takes the last point.
  - Nishida: Cool under pressure IV alone costs the whole budget; it is III, paid for
    with Tires easily II.
  - Lind, Coper, Lisbeth, Silica and Sasha keep their sketch whole and add to it,
    because it left points unspent; so does Kibaou, but for the level above.
- **Four cast weapons have no type and take the nearest**, each listed in `guessed`:
  Argo's claws are `knife`, Mito's scythe `halberd`, Yulier's whip `staff`, Nezha's
  chakram `hammer`.
- **There are 35 cast cards where the request asked for 22 to 28**, because Klein's
  five friends could be named. Asuna's one friend, Mito, is in the extended tier.
  Nezha is alone: the Legend Braves he logged in with have no cards.

### `shared-larder` and `floor-01`

Where the first-floor life plan and the request disagree, or §5 of the request
lacks something, this is what was chosen. Four of them were closed when
the pack was imported, by amending the cards; each says so, and "What was amended at
import" lists the cards.

- **The plan's five shop books are split between the two parts.** The request wants
  five primers sold everywhere and two or three shop books a floor; the plan gives
  floor 1 five. *The Joiner's Rule* and *Small Beer and Better* are the carpentry and
  mixing primers, because what the plan puts in them (haft, cask, plain bed, table,
  chest; the herbal and strong draughts) belongs to no floor. *The Apprentice's
  Hammer*, *Needle and Awl* and *A Forester's Table* are floor 1's shop books. The
  other three primers are new titles: *Hoops and Hinges*, *Straight Seams*, *The
  Common Pot*.
- **The trout rod is in *The Joiner's Rule*, as the plan says.** It was in *Lake and
  Pan*, because a shared book cannot teach a floor's recipe and floor 1 has no
  carpentry shop book; no rod could then be made in a world until that chest was
  found. The primer now teaches it, the one recipe of a floor a primer teaches, and
  the checker allows that by name. The pike rod stays in *Lake and Pan*.
- **The plan's plain gear is written.** The game now has a practice weapon and a
  Tolbana weapon for each of eleven weapon types, and the Tolbana ones are common. Each
  of the eleven has a common recipe in *The Apprentice's Hammer*, the hafted ones
  (spear, mace, hatchet, greataxe, staff, halberd) asking for a `haft` and the rest for
  a `grip`. Five kobold-iron weapons (sword, scimitar, rapier, spear, mace) are new
  `gear` cards, uncommon, with their recipes in *Kobold Ironwork*; each asks for a
  part and no key. A `gear` card may therefore be uncommon, which the request's shape
  did not allow: an uncommon made weapon has the power of its floor's shop weapons.
  The Novice's Traveling Cloak and the Kobold Hide Vest still stand for the plan's
  wolf-pelt cloak and boar-hide vest. Floor 1 has 34 recipes where the request asks
  24 to 32 and 14 gear cards where it asks 7 to 10.
- **Sixteen fish, three of them rare.** That is the plan's vocabulary; the request
  asks 11 to 14 with two rare. Drop on import if the count matters.
- **The Millrace Widow gives no key and no dish names her.** The plan's eight keys
  hold one fish's scale, the Old King's. She is a trophy and a price. She, pond carp,
  river dace and speckled char reach a table only as "any fish" in Fish on a Stick.
- **Three `furnishing` cards are in `floor-01`**, a kind the floor table does not
  list. Its recipe row asks for furniture in the floor's materials, and with fuel
  fungible there is no way to say that but a furnishing of the floor's own.
- **No draught card on floor 1.** The floor's healing draught is §5's Herbal Draught,
  and the plan teaches it and the strong draught from *Small Beer and Better*, so both
  are `shared-larder` drinks. `herbal-draught` reuses the §5 consumable's id on a
  `drink` card. Both ask for "any greens", and no staple is of group `greens` (onions
  were left out for this), so greens are always foraged.
- **Nepent Ovule is a key.** §5 had it as an uncommon material dropped every time; the
  plan makes it a key, so it is a rare `key` with chance 200 and has no `material`
  card. The game now agrees: the item is a rare key and a Flowering Nepent drops it
  one time in five. The quest that asks for one (Secret Medicine of the Forest) still
  asks for one, so it is finished about a fifth as often as before.
- **Every stock has a source on floor 1.** As received, three bulk materials fed hide,
  bone and metal and nothing fed wood or fibre. The floor's creatures now leave what
  they are made of, each a `material` card: a nepent its stalk (wood 2) and its vine
  (fibre 1), a wolf its pelt (hide 2) beside the fang, the wasp its chitin (bone 2),
  the burrower its hide (hide 3). Horunka's shop sells Sawn Timber (wood 1, 30 col) and
  Tolbana's Bolt of Cloth (fibre 1, 36 col): a bought unit costs 30 or 36 col where a
  stalk that holds two units is worth 20, so hunting is the better source. `scarce`
  still names fibre.
- **Hollow Amber is found, not dropped.** §5 and the game had the Warren Burrower
  drop it at 700‰; the plan has it a rare find in the Hidden Hollow. The card follows
  the plan (`find`, `hidden-hollow`). §4 gives no chance for a find; it is 60, on the
  creature scale. The game now agrees: the burrower drops its hide and not the amber,
  and the amber is a key. Until exploring the Hollow turns keys up, no amber enters a
  world, and the third and fourth temper of a weapon, which ask for it, cannot be
  done.
- **`lord-s-tail-spine` keeps §5's id and rarity (rare) and takes the plan's name**,
  The Lord's Tail-Spike.
- **A harvest condition names one part.** Burrower's Claw is `right-digger` severed,
  where the plan means either forelimb. Sentinel's Plate is `torso` intact: the plate
  is equipment, not a part, so the torso under it stands for it.
- ***Lake and Pan* crosses crafts.** Its `craft` is carpentry (the pike rod and a
  staff) and it also lists six fish dishes. Every other book teaches one craft.
- **House dishes and house drinks are in no book**, which is how they stay found
  nowhere else. Feast-day dishes are in *The Common Pot*: a tavern serves them one day
  a year and a cook may make them on any.
- **There are more attempts at the food of home than the request counts.** It asks
  `shared-larder` for four or five and a floor for one. The larder has nine: five plain
  dishes and the four the feast days are kept with (Christmas cake, ozoni, hanami
  dango, sekihan). Floor 1 has two, eel over rice and salt salmon with rice.
- **Cream is a shared staple that no grocer on floor 1 stocks** (`grocer_lacks` in all
  three towns). The errand Wolves at the Dairy is its only source there.
- **Two floor ingredients are not from a creature or the wild.** Field hare is
  `forage` (the plan names hare; §5 has no hare). Mutton, for the plan's mutton pie,
  is `shop` at `tolbana-general`. Hops, coffee beans and crab apples go only into
  drinks. Honey is not a staple: floor 1's is wild.
- **Things the plan names that needed a shape.** Hollow Charm is `armor`, slot `arms`:
  nothing else can hold a charm. The Lord's Edge is a `greatsword`. The second key of
  each epic is a choice: Kingscale Mail also asks a Sentinel's Plate, the Lord's Edge
  a Hollow Amber. The Sap-Cured Wading Staff is not in the plan: Nepent Ovule needed a
  recipe to want it and gear needed a third craft.
- **Gear `power` is on the request's scale** (rare 3, epic 4), not the game's, where
  the Tolbana Iron Sword is 15.
- **The pike rod alone holds the Widow, and asks for the Old King's Scale.** So the
  Old King must be landed first, on a lesser rod. The scale's `from` is the water
  (`fish`, `the-mere`), as the shape allows, not the fish.
- ***The Cellarman's Hand* is "under Tolbana's old mill" and its chest is in
  `town-watch-beat`.** The request keeps chests to labyrinth and hidden zones, so the
  cellar is walled off from the town and reached from the labyrinth side. *Lake and
  Pan* is in a hut by the hidden water, in `hidden-hollow`. *The Lord's Armory* is
  `find` at `illfang-s-chamber`.
- **The Church Dormitory's rent is 30**, under the let-room scale of 150 to 450. It is
  the nearly free one. Tolbana and Horunka have no bathhouse, so the Dairy Loft's bath
  is the only one in either; the Town of Beginnings has one at 15.
- **Only Tolbana has a market day** (5). The Millrace is in zone `tolbana`, so it is
  fished in safety; the Mere is in `west-field`.
- **Furnishings give 1 plain and 2 fine**, except the bookcase and the iron-bound
  chest, which hold more and comfort no more.
- **Feast days** are 21 December (45), 1 January (56), 21 March (135), 21 June (227)
  and 23 September (321), counted from 6 November.

## What was amended at import

The cards here are no longer as they were first written in these places:

- `floor-01`, seven new `material` cards: `wolf-pelt`, `burrower-hide`, `wasp-chitin`,
  `nepent-stalk`, `nepent-vine`, `sawn-timber`, `bolt-of-cloth`.
- `floor-01`, five new `gear` cards, all uncommon: `kobold-iron-sword`,
  `kobold-iron-scimitar`, `kobold-iron-rapier`, `kobold-iron-spear`,
  `kobold-iron-mace`; and their five new `recipe` cards, `make-` and the same ids.
- `floor-01`, ten new `recipe` cards for the Tolbana weapons: `make-tolbana-iron-sabre`,
  `-rapier`, `-spear`, `-mace`, `-knife`, `-hatchet`, `-greatsword`, `-greataxe`,
  `-halberd` and `make-tolbana-ironshod-staff`.
- `floor-01` / recipe `make-tolbana-iron-sword`: common where it was uncommon, at
  difficulty 120 where it was 220.
- `floor-01` / recipe `make-trout-rod`: its book is `the-joiners-rule` where it was
  `lake-and-pan`.
- `floor-01` / book `the-apprentices-hammer`: teaches the ten new Tolbana recipes, and
  its description says so.
- `floor-01` / book `kobold-ironwork`: teaches the five kobold-iron recipes, and its
  description says so.
- `floor-01` / book `lake-and-pan`: no longer teaches `make-trout-rod`, and its
  description speaks of one rod.
- `shared-larder` / book `the-joiners-rule`: teaches `make-trout-rod`, and its
  description names the rod.

## What the import writes

Every generated file carries the line `// Imported from content cards.`; a file that
loses it has been taken over by hand and an import leaves it alone. What belongs to no
floor is under `content/rules/world/` (scales, conditions, habits, traits,
backgrounds, pastimes, furnishings, parts, library, calendar) and `content/larder/`
(staples, dishes, drinks). A floor's things are in six files of its directory:
`waters.kdl`, `larder.kdl`, `workshop.kdl`, `library.kdl`, `dwellings.kdl` and
`town.kdl`.

- **A holdable thing is an item and an entry in its kind's table**, keyed by the
  item's display name. A reference by card id is written as that name, the tree's own
  where the tree already had the thing under that id.
- **Prices.** A thing whose card gives a price costs that and sells back for a quarter
  of it; a fish sells for the whole of its price. A thing whose card gives none (a
  key, made gear, a rod, a furnishing, a book no shop sells, a dish no tavern serves)
  has no price.
- **A dish or a drink is three things**: its item, its `dish` or `drink` entry, and a
  `recipe` named by the card's id. A drink's card says no minutes: a cup made in a
  kitchen is 10 minutes, a brew or a still's run 60 minutes of work before it stands.
  A drink that heals is a consumable with a counterpart in a fight.
- **Made gear** is a world item, its battle equipment and its name. A weapon's attack
  is 14 and 8 more for each point of the card's power, and it tempers two steps for
  each point and two more. In a fight it starts from the dearest weapon of its type a
  shop of its floor sells, or of the nearest floor below that sells one (the plain
  weapon of the type where none does), and has two points of power more for each point
  of the card's above that weapon's own; a main-hand weapon whose family can parry is able to. Armor
  follows the rules every imported armor does.
- **Towns become shops.** Each town's tavern is a vendor (`<zone>-tavern`) selling the
  drinks of no floor, but for draughts and for what a feast day is kept with, and the
  town's house drink. Dishes remain cooking recipes; the house dish remains the town's
  named speciality and is never vendor stock. Each town's
  grocer (`<zone>-grocer`) sells every staple the town's card does not say it lacks,
  and every book sold everywhere. An ingredient or a book whose card names one vendor
  goes on that vendor's counter, as a `shelf` of it. No tool is sold: no tool's card
  says a shop sells it.
- **Traits.** The seven temperament axes are written under the names the game reads
  them by: courage as boldness, drive as ambition, steadfastness as loyalty, grasping
  as greed. A knack's placeholder modifier is left out and its technique written; a
  fear writes what is feared.
