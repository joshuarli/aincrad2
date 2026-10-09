# Content

What the world is made of and how it is written. [CASTLE.md](CASTLE.md) is the canon
for all hundred floors that the content may not contradict;
[content-cardinal.md](content-cardinal.md) is the reference for the KDL compiler and
the content cards; [ICONS.md](ICONS.md) says how things are drawn and
[WHIMSY.md](WHIMSY.md) what makes a floor delightful to live on. Each built floor has
a book in `floors/` (§2). `a2-cardinal check-bridge content content` and
`a2-cardinal codex-gaps content` say what a floor still lacks.

## 1. The ten floors

`content/pack.kdl` builds floors 1 to 10, the Lowlands of [CASTLE.md](CASTLE.md) §4.
Every world monster, weapon, armor, remedy and field tool has its battle counterpart,
every item, place and creature has its words, every creature its sign and diet, and
every item and creature its icon.

| Floor | Hub; other settlements | Ordinary creatures (levels) | Field boss | Labyrinth | Floor boss |
|---|---|---|---|---|---|
| 1 | Town of Beginnings; Horunka, Tolbana | 12 (1–3) | none | two tiers: Town Watch Beat, Burrow Depths | Illfang the Kobold Lord |
| 2 | Urbus; Taran | 13 (3–4) | Bullbous Bow | Lapis Labyrinth | Asterius the Taurus King |
| 3 | Zumfut; Dessel | 13 (4–5) | Nephila Regina | Mist Labyrinth | Nerius the Evil Treant |
| 4 | Rovia; Usco | 13 (4–5) | Great Shellback | Floodgate Labyrinth | Wythege the Hippocampus |
| 5 | Karluin; Shiyaya | 13 (5–6) | The Buried Centurion | Colossus Labyrinth | Fuscus the Vacant Colossus |
| 6 | Stachion; Gosukai | 13 (6–7) | Great Stoneback | Pentagonal Labyrinth | The Irrational Cube |
| 7 | Rixio; Volupta (a town) | 13 (7–8) | Sunscale Crocodile | Wyrm Labyrinth | Aghiera the Igneous Wyrm |
| 8 | Frieven; Sluve | 13 (8–9) | Silk Matron | the Black Crown Tree | Orun the Canopy King |
| 9 | Karn; Veld | 13 (9–10) | Blackfang Wyvern | the Black Keep | Varang the Black Wyvern |
| 10 | Sazanka; Kuroe | 13 (10–11) | White-Coil General | Thousand Snake Castle | Kagachi the Samurai Lord |

**What a floor holds.** Each floor directory has the same files
([content-cardinal.md §1](content-cardinal.md#1-layout)): its places and roads, towns,
dwellings and lodgings, shops, workshop and making, larder, waters, game, library, quest,
bestiary, field boss, labyrinth and boss; the raid's ground in `dungeon.kdl` (11 to 14
traps, 3 or 4 hidden rooms and 2 to 9 places where chance events happen); 24 moments
with their keepsakes; and a whimsy larder of 12 finds, 4 or 5 look-alikes and 10 fare
rules ([WHIMSY.md](WHIMSY.md)). Floor 1 has no field boss and no labyrinth, making or
shelf file: its two labyrinth tiers are locations of its graph. It alone has a briefing
(`briefing.kdl`: the Town of Beginnings tells arrivals the West Field's danger) and
stock markets (`stocks.kdl`); its world is described in [floor1.md](floor1.md).

**How floors join.** A floor's field boss bars its labyrinth's door until it first
falls. The labyrinth's levels climb by visible stairs to the floor boss's room. The
boss's fall opens the stair from that room to the next floor's hub, and every pair of
opened hubs is joined by a gate that costs `gate-fee` (5 col) a traveller; a group
crosses only if each member can pay. The rules Cardinal applies are in
[content-cardinal.md §2](content-cardinal.md#2-examples-by-category). The fall of the
highest floor's boss ends the run (`final-boss-ends-run`); `worldlab --floors` runs a
world to a lower floor than the highest built. A first floor that stands uncleared for
`stall-days-first` (120) days, or a later floor for `stall-days` (75) after its stair
opened, ends the run as stalled.

**Levels.** A floor's ordinary creatures stand at about its own number, so the front
starts each floor inside its content. A floor boss asks a raid of at least three, led
by someone a level above the floor's number (`raid-min-level`, `raid-min-size` in each
`boss.kdl`); a field boss lets a party in at about the floor's number. Level costs
grow by `xp-growth` (1,150‰) a level while what an encounter pays stays fixed, so costs
outgrow repetition, and hit points grow by a fixed amount a level.

**What a floor asks.** A floor is long because there is more to do before its boss can
fall, never because it is padded: a labyrinth to climb, a field boss at its door,
preparation (made gear, remedies, knowing the boss) and a raid of real size brought to
one door on one morning. No floor is lengthened by a timer, a level requirement on a
door, a larger pool of hit points or a hunting ground that pays less. A later floor is
not made quick by thinning it either: it asks the same things and falls sooner because
the people who arrive are organised, geared and practised. Nothing sends anyone up.
Hunting on a cleared floor pays what it always paid, which for anyone who has outgrown
it is nothing; what keeps people living there is cheaper rent, the keys its recipes
still ask for, and the homes they have.

**A reader for every number.** Every field a floor's content sets names the resolver,
consideration or battle rule that reads it, and a kind of content nothing reads is not
written.

## 2. How a floor is made

Floor book, then cards, then KDL.

1. **Stratum sketch** at `docs/floors/NN-NN-stratum.md` ([01-10](floors/01-10-stratum.md)):
   a paragraph for each of the ten floors, settled before any book, because floors lean
   on neighbours (what falls from above, what the tower shows, trade both ways) and the
   stratum needs its quiet, feared and rich floors chosen.
2. **Floor book** at `docs/floors/NN-name.md`: the whole floor in prose, no numbers, no
   KDL. It answers CASTLE.md §3 and §9, keeps the design reasons the content does not
   carry, and contains:
   - the country (ground and water, light, the one sound, the edge, what falls from
     above, the night, the day of the year, quiet or feared or rich or plain);
   - the places (towns and why each is where it is, open country, hidden places, waters,
     the levels of the tower);
   - who eats whom: the food web from what grows to what nothing hunts, naming every
     creature, fish and plant at least once, written before the entries;
   - what lives here: each creature's place, diet, predators, readable sign, way of
     fighting, lineage and what this country did to it; both bosses with the false story
     told about each; plants and fish, including the floor's one flower. Each creature's
     sign and diet become the `sign` and `eats` of its codex entry, and `eats` names only
     what this book or a lower one names;
   - what people make of it: materials and their sources, food, remedies, gear, library,
     rooms to live in;
   - a description of every thing a person can hold, the plain sword and the cheap dish
     as much as the trophy, in the standard of the Materials section of
     [the first floor's book](floors/01-town-of-beginnings.md);
   - what the First Company left and what the floor has wrong about them;
   - what is left without a name.
3. **Cards or KDL** from the book. Large packs come as content cards (`content/cards/`,
   checked by `a2-cards check-cards`); the request is printed by `a2-cards pack-prompt`
   from `docs/content/pack-prompt.template.md`. Small passes go straight into KDL.

When writing a book, start from the floor's real country and trade (the "Built on"
column of CASTLE.md §4), take facts into your own notes and write from the notes, and
transpose: nothing keeps its real name. Grep earlier books before naming anything, so
no name is used twice in the castle and a lineage's branch agrees with its cousins. Floors
narrow as they climb (CASTLE.md law 5): a floor in the eighties holds a handful of
creatures and one hamlet.

Read the finished book once as a stranger, and ask:

- Could any sentence move to another floor's book and still be true? Then cut it or make
  it specific.
- Does everything come from somewhere (a hide from a named animal in a named place, a dish
  from what is caught or grown here)?
- Do two creatures fight or read alike? A family shares a body, not a script, and entries
  must not all share one sentence shape.
- Is the fortieth thing described as well as the fourth, and this book as full as the first
  of its stratum?
- Is anything here only because floors usually have one? Is there one thing someone would
  tell a friend about?

### Fitting a floor to be climbed

A floor's fights are made to the standard of [battle/AUTHORING.md](battle/AUTHORING.md):
no two of its creatures read or fight alike, and its field boss and boss have their own
patterns, a part worth breaking, and one false story whose techniques begin like a true
one's. Then its fights are swept: `tests/battle/scenarios/frontier.kdl` holds a
`floor<n>-<creature>` scenario for every ordinary creature of floors 2 to 10 over a ladder
of levels, and `field-floor<n>` and `boss-floor<n>` for its bosses against a reference
company told the truth, the false story and nothing (`battlelab sweep`). Prices and stat
lines are set against the floor below. A world batch to that floor then judges it, and
content numbers are fixed from the batch, not from reading.

### Whimsy and ecology

The whimsy files of a floor (`whimsy-larder.kdl`, `moments.kdl`, `dungeon.kdl`) are read against the floor book:

- **A find must fit the floor's plant list.** A scarce floor (the fifth, the sixth) grows what its book says grows; new
  finds there come up only after rain, in cracks, seeps, graves, drill holes or the dark, and a treeless floor (the ninth) has no tree
  crops. A look-alike grows beside the thing it is mistaken for.
- **A creature's taste follows its diet.** What it loves is something in its `eats` line, or the meat or bait of what it
  hunts, or (for a moth, a gecko, a spider) the light its prey gathers at; a herbivore's loved plant is added to its
  `eats` line. What it hates is a strong smell (pepper, garlic, mint, thyme, horseradish, resin).
- **A floor carries a trace of the First Company and of what falls over its rim** in at least one moment, as its book says
  (the pale arch, the boat with no sail, the ninth figure in the block, the heap of keel offcuts, the eight notches, the
  cairn, the eight posts; chaff, flour, driftwood, spinners, hail, petals, wool).
- Three things a moment may not do: foretell, name a day of the year (`days` only gates when it first appears), or say what a
  floor has wrong about the company (the book says that; the moment shows only the thing).

### Food

A dish that `keeps` (dried, cured, hard-baked; `dish "Hardtack" { keeps #true }`) travels; any other dish is cooked
to be eaten at once and is lost when its sitting ends, so it is never found, dropped, paid or put in a store. No shop
stocks a dish of any kind and no creature, boss, quest or errand gives one; Cardinal refuses a table that does (the
one dish ever found is a `genuine` favourite, in a chest). Plain fare (a dish of the craft's own trade, common tier, difficulty no more than `plain-difficulty`)
asks no slotted craft. `larder/provisions.kdl` holds the plainest dishes and the food for the road; a new one needs
its item, dish, recipe and codex line like any dish.

#### Counters

`rules/world/counters.kdl` holds the `counter "rules"` block (diners a keeper serves an hour, menu lines, a street
stall's grade and price caps and daily pitch, a restaurant kitchen's cap, a keeper's markup), the counter verbs and
the chronicle kinds. A house is any dwelling with both `feature "kitchen"` and `feature "shopfront"`: the shopfront's
front room is the dining room. `floors/<n>/cookshops.kdl` hold cheap leases of that kind in the first three floors'
main towns, written by hand. A bar is a town's tavern counter and needs no content of its own beyond
`rules/world/bar.kdl`: the `bar "rules"` block (how many rumours a bar posts, and how much more a
bartender weighs news they lack, since it sells again), the rumour verbs and their chronicle kind. A
drink of the mixing craft made at once at a kitchen without a cask is mixed to order at a bar; a
drink may be an ingredient only of such a drink (`larder/drinks.kdl`'s mulled wine, cider punch,
ale flip and shandy are each made of one).

A `feast-day` may hold a cook-off in every town: `cook-off judged=1080` is the minute of the day it is judged and
its feast shared (1 to 1439). All five shipped feasts hold one.

A dish cooked to be eaten at its table may be a comfort for a passing nerve response: `soothes "light-sleeper"
eases=4` names the response's mark (a lifestyle trait some acute, unheld `nerve-entry` leaves) and what eating it
eases. Eaten at a town's table by someone holding that mark, it ends the response at once with its standing effect
([STRESS.md](STRESS.md) §6.2). A dish may soothe several marks; Cardinal refuses one on a dish that keeps or is
genuine, on a lasting or held mark, twice for one mark, or with `eases` 0.

`rules/world/patronage.kdl` holds the `patronage "rules"` block, what a house's dealings beyond its menu run by: how
many days on a keeper asks a gatherer to bring an ingredient no shop sells (`want-days`) and what they offer for it
(`want-markup`, per mille of a shop's price at the plain grade), with the chronicle kind `ingredient-brought`. What a
house can ask for is any ingredient a gatherer brings (a fish, something foraged or found, game, produce) that a recipe
of a cooked meal names by name. The same block says who a guild's soup kitchen feeds (those holding less than
`alms-below` col) and how long before its meal someone hard up waits for it (`alms-wait` minutes); the file holds the
`fed-the-hungry` deed and the `meal-given` chronicle kind that tells a meal given away. The soup kitchen itself is a guild
work, `work "soup-kitchen"` in `guilds.kdl`, whose `effect` is the places it lays. Last, the block says how a counter
is reviewed: for how many days after a meal (`review-days`) and how long a review stands on a town's notice board
(`review-stands`), the stars that praise and that pan a house (`praise-stars`, `pan-stars`) and the deeds they are
(`praise-deed`, `pan-deed`: `well-reviewed` and `ill-reviewed` in the file), and how curious someone is who reviews
what they eat (`critic-curiosity`); the file holds the `review` verb and the `counter-reviewed` chronicle kind.

An `ingredient` that is to be had only part of the year says so with a `season "spring"` line for each season it is in,
by the garden calendar (`garden.kdl`); one that is in season all year names none. Out of its seasons a shop asks the
patronage rules' `out-of-season` per mille of its price for it, and the countryside does not yield it to a forager. A
keeper's menu, the cheapest meal they can cook at the prices the shops ask, follows; every menu posted is told
`menu-posted`. The staples, the first three floors' forage and the dairy and eggs have seasons; hill thyme, the other
staples and the countryside's named finds have none.

#### What harms raw

An ingredient or a fish that harms eaten raw says so beside its other fields:
`raw-risk "violent-sickness" chance=400` (the condition it brings on, and the chance for a serving in
per mille; without `chance=` the pack's shared `raw-risk` stands) and, if cooking alone does not take the harm
out, `prepare "soak"`, `"boil"` or `"dress"`. A recipe for a dish or a drink that uses such a thing by name must
carry the same `step "boil"`, and a recipe that takes any ingredient of a group never takes one it does not prepare;
a cook who is not skilled enough fails the step. Food that keeps and drink are then found spoiled at the making and the
cook is sickened; a dish to be eaten at once is made and looks sound, and every serving of it is bad: whoever eats one
is made ill by the hazard's condition, and a diner it was served to at a counter or a table holds it against whoever
served it (a `bad-meal`). Medicines and goods
that are not swallowed take no step. The sicknesses are `food-poisoned` (mild, six hours, a meal ends it),
`violent-sickness` (a day) and `poisoning` (two days); the last two have no slot, so a meal does not end them.
`docs/ingredient-judgement.tsv` holds the judgement of every ingredient and fish (safe raw, poisonous, or dangerous unless
prepared, and why); a new ingredient or fish is added to it, and its codex line says the reason if it is not safe.
A look-alike double (`find ... look-alike`) harms certainly, raw or in its dish, with its `harm=` condition; the fact
`ingredient-harm` is how a person comes to know it.

#### Game

Each floor's `game.kdl` holds the wild animals of its fields that are stalked, not fought: two to four game a
floor, each in an unsafe field near a town or village, with the head the place holds, how many come back a day,
its wariness, the hide and bone a kill gives, and where it is fitting an hour, a sky or seasons (a third of the
game keeps to a season: the deer of floor 1 are not come on in spring, its grouse only in autumn and winter).
Every floor keeps at least one game that is about all day and all year. A game gives one of four shared meats
(`Field Hare`, `Game Bird`, `Venison`, `Wild Pork`), each dangerous raw, in `larder/game.kdl` with the smoked
game, jerky and dishes made of any of them. Deer want the Hunting Bow and boar the Boar Spear (tools of game,
sold beside the Wire Snare on every floor where they are needed). A game has no codex line of its own; its
meat and tools do. Each new game is added to one of the three stalking bouts of `rules/battle/work-stalking.kdl`.

#### Gardens

Each floor's `gardens.kdl` holds a `plot` for every dwelling with the `garden` feature (named for the dwelling,
`dwelling`, `area` 1..8 beds, `soil`) and three allotments for each town with a grocer (`location`, `rent` for one
crop, `area`, `soil`), and the `crop`s and `seed` items of the floor's own plants, so a pack built without a floor
grows none of its plants. Plants every floor shares are in `garden/` with their seeds, produce (`from how="garden"`)
and codex. A crop is named for the ingredient it yields; a new one needs its seed item, its seasons and, if a wild
look-alike can come up among it, a `stray` that is that find's double. A grocer sells seed of a floor's own plant
only on that floor and above.

## 3. Voice

Plain, concrete, a little austere, warm in small things. Say what is seen, heard and felt
underfoot ("a ledge two carts wide with the mesa wall on one side and four hundred feet of
air on the other", not "a perilous, breathtaking path").

- Plain fantasy: swords, spears, axes, armor; inns, farms, mills. No magic in people's
  hands, no guns, no machines, nothing modern. A creature may spit venom or breathe fire.
- Names are short and concrete: "Windcut Shelf", "The Dairy Loft", "Sting Salve". No jokes,
  puns, pop-culture references or modern idiom.
- **A description is true of one thing**: with another name in it, it would be false. It
  says where the thing is from.
- **It may remember and may not foretell**: one trace of the time behind it ("The handle
  is the third; the head is the first."), never what will happen.
- **No two creatures fight alike**: vary doctrine, group size, opening, behaviour when
  losing, and the part that matters. A `tell` is the one sentence a veteran would give a
  newcomer.
- Do not give a species an individual's blemish (a white patch on the left ear). Describe
  the kind.
- Nothing declares an outcome. Time is measured by what grew; nobody writes "long ago".
- Strange is allowed above floor 75; unexplained is not.
- Where the source novels establish something about a floor, use it; where silent, choose
  plainly and do not claim canon. Ids and names already in the tree outrank the source.

## 4. Open

- **Judge the floors against a population.** The ten floors have reference battle
  sweeps but are not qualified by world batches at the canonical population
  ([TUNING.md §3](TUNING.md#3-runs-and-sample-sizes)). The trap difficulties,
  moment `notice`, hours and `days` of floors 4 to 10 were set by eye from floors 1 to 3.
- **The col ladder.** Prices and kill rewards climb about 1.6 times a floor (an inn bed
  is 40 col on floor 2 and 1,718 on floor 10, where an ordinary kill pays some 17,000)
  while hit points grow by a fixed amount a level. One ladder for prices, rents and what
  a kill pays, set against what a day at the front buys on each floor behind it, is
  still to be chosen.
- **Labyrinth words.** The level descriptions of floors 5 to 10 in `labyrinth.kdl` still
  count courts, stairs and levels ("the fifth hall") from when each labyrinth had six
  levels.
- **Floor 1's extras.** The briefing and the stock markets exist only on floor 1.
- **Stair difficulty.** Floors 2 and 3 give their labyrinth stairs a `difficulty`
  (floors 4 to 10 give 0); the stairs are visible, so nothing in the world reads it.
- **What the unbuilt frontier systems will ask of content.** Builds (weapon and support
  skills, a loadout of techniques, rare techniques taught by manuals, kinds of tempering)
  want manuals on every floor; prepared raids (authored rooms with elites and their
  kits, scouting, a briefing with tasks) want rooms and kits; town markets with
  finite stock and order boards want a market for every town; and a quest chain with
  sides (the elf war of floors 3, 6 and 9) wants its steps and camps. The floor-specific
  turns sketched for them (fares and boats on floor 4's water, floor 7's second road
  through Volupta, the katana opened to whoever made the curved sword an Expert's
  weapon) are not built. `crates/cards/src/frontier_check.rs` still bounds the frontier
  packs by the older level scale and six levels.
- **Floors 11 and above.** Written top-down from CASTLE.md, one stratum of ten at a time
  (§2), and not listed in `pack.kdl` until the floors below them are calibrated.
