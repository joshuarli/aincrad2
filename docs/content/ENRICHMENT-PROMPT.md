# Content request: the life of Aincrad's first ten floors

You are writing game content for a fantasy simulation. Read all of this before writing
anything. Your output is data, not prose: JSON "content cards" in the exact shapes given
in §7, which a program will read and check. Anything that does not match a shape is
rejected, so the shapes matter as much as the ideas.

The fighting side of these ten floors already exists: their zones, creatures, bosses,
weapons, armor and shops (§5 lists all of it). **This request is for everything else**:
what people on these floors catch, cook, eat, drink, make, read, find in chests, live
in, and are like. It is a large request. Take it one part at a time (§6).

## 1. The game

A few thousand people are trapped in a sword-fighting world: a floating castle of a
hundred floors, each floor a land of its own about ten kilometres across, stacked one
above another. Dying in the game is dying. To go up a floor, players must cross the
floor, climb its labyrinth tower, and kill the boss in the room at the top. They will
be here for years, and they know it.

The simulation follows a hundred of them as individuals. Each has beliefs that can be
wrong, goals that last weeks, promises kept and broken, friends, a trade. What we are
adding now is the rest of a life: a body that is fed or hungry, rested or worn down; a
temperament and a few gifts and flaws; a room somewhere; a craft; a favourite pool to
fish; a drink that is becoming a problem. None of it is decoration. Every piece is read
by rules, and every piece ends up in someone's biography.

The setting is **plain fantasy in the manner of Sword Art Online**:

- Swords, spears, axes, armor; inns, taverns, farms, mills, markets. **No magic, no
  guns, no machines, no science fiction, no modern objects.** Food and drink are what a
  pre-industrial town with good trade would have, plus what the floor's own creatures
  and waters give. Coffee, tea, sugar, rice and spices exist.
- The people are players from present-day Japan trapped in a game. They miss home, and
  the food of home. That is allowed to show in what they try to cook.
- Each floor has **one environment** (§5 gives it). Everything on a floor follows from
  it: what swims in its water, what grows, what its houses are built of, what its
  taverns are known for.
- Tone: grounded, a little austere, warm in small things. Names are short and concrete:
  "Rainbow Trout", "Hunter's Stew", "The Dairy Loft", "On the Curing of Hides". No
  jokes, no puns, no pop-culture references, nothing exotic for its own sake.

Where Sword Art Online and Sword Art Online: Progressive establish something about
these floors, use it: black bread with cream on the first floor; the bath in the
farmhouse room near Tolbana; the Tremble Shortcake of Urbus on the second; the canals
and gondolas of Rovia on the fourth; the gambling town on the seventh; the first soy
sauce, made by a player from what the game had. Invent everything else in the same
register, and do not claim canon for what you invent.

## 2. How it works, as far as content needs to know

### Materials: fuel and keys

Creatures drop materials. They are of two kinds, by rarity.

- **Bulk** (poor, common, uncommon) is **fuel**: a number. There are five **stocks**:
  `hide`, `metal`, `wood`, `fibre`, `bone`. A bulk drop feeds one stock and has a
  `worth`: a boar hide is hide 1, a kobold's iron is metal 4. A recipe asks for "metal
  18" and any metal pays it. Every bulk material in §5 needs a stock and a worth.
- **Keys** (rare, epic) are **things**: named, counted, asked for by name, with no
  substitute. Each has one way into the world: a particular creature, a boss, a named
  fish, a hidden place, a chest, a quest.
- Most keys from creatures have a **harvest condition**: the drop depends on what the
  fight did to the body. Every creature has a body plan made of parts (§5 lists each
  plan's parts; `*` marks one that can be cut off). A condition names one part and a
  state: `intact` (never damaged enough to stop working), `broken` (crippled) or
  `severed` (cut off; only for `*` parts). "The flowering nepent's ovule, only if its
  bloom is intact." "The burrower's claw, only from a digger that was severed." This
  makes hunting for a key a decision about *how* to fight. A good condition costs the
  hunter something: sparing the easiest target, or going for a hard one.

### Making: recipes, grades, crafts

One mechanism makes everything: a sword, a stew, a cask of ale, a bed.

- A **recipe** has a craft, a station, a time, a difficulty, and inputs: **fuel**
  (stock and amount), **keys**, **parts**, and for food **ingredients**.
- Five **crafts**: `smithing` (metal, bone: blades, heads, metal armor, fittings, hooks),
  `tailoring` (hide, fibre: leather and cloth armor, cloaks, packs, grips, bedding),
  `carpentry` (wood: hafts, staves, rods, casks, furniture, chests), `cooking` (meals),
  `mixing` (ale, cider, wine, mead, spirits, and healing draughts).
- Five **parts** exist that one craft makes for another: `haft`, `grip`, `fittings`,
  `cask`, `pot`. A spear is a smith's head on a carpenter's haft. Do not invent more.
- **Stations**: `forge`, `bench` (carpentry), `loom` (tailoring), `curing-rack`,
  `kitchen`, `campfire` (simple dishes only), `still`, `cellar`.
- **Tier rule, checked**: a `common` or `uncommon` thing asks for fuel and parts only.
  A `rare` thing asks for fuel and **exactly one key of its own floor**. An `epic`
  thing asks for fuel and **two keys**, one of them from the floor's boss, field boss
  or named fish.
- Everything made or caught has a **grade** from 1 to 5 (crude, plain, fine, superior,
  masterwork; for food: poor, plain, good, excellent, superb). You do not write
  grades; you write `difficulty`, and the maker's skill against it decides the grade.
- **Tempering** raises a weapon from +1 upward. Steps to +3 take metal only. Each step
  from +4 takes one key of the weapon's own floor. You say which keys (§6, `floor-life`).

### Books and chests

Nobody knows a recipe until they learn it. The main way is a **book**: a handful of
related recipes under one title. Where a book comes from is what makes it matter.

- **Shop books** hold the plain recipes of a craft for that floor. Any number exist.
- **Quest books**: one per person who does the errand.
- **Chest books** exist in **one to three copies in a whole world**. Whoever finds one
  decides whether anyone else ever makes what is in it. These hold the rare recipes.
- **A boss book**: one copy, in the boss's room after it falls. It holds the epic ones.
- A book of a floor teaches recipes that ask for **that floor's keys**.
- Some books hold no recipes, only facts: an almanac of where and when each fish of a
  floor rises; a field guide to its mushrooms.

**Chests** stand in dungeons, hidden places and labyrinths (zones of those kinds in
§5), are found by exploring, and are opened once in a world. A chest's loot table may
hold a book, a key, a made thing no shop sells, and col.

### Food

- A meal lasts about ten hours and helps in proportion to its grade. Each dish also has
  one **savour**, from its main ingredient: `fish` sharpens the senses, `red-meat`
  gives stamina in a fight, `greens` (and broths) mend wounds faster, `sweet` lifts the
  mood at once, `grain` keeps fatigue off, `dairy` steadies the nerves.
- Eating the same dish twice running gives half its savour, so a floor needs **variety**.
- **Ingredients** come from fishing, from creatures (meat beside their other drops),
  from foraging in wild zones, and from the grocer (staples). Ingredients have grades,
  set by the game; you write rarity and price.
- **Cooked is always better than raw.** Some raw things carry a risk (a river fish, an
  unknown mushroom).
- Every tavern has a **house dish and a house drink** found nowhere else.
- Every person has a **comfort food** from home. Trying to make the food of home out of
  what a floor has is a thing players do, and some recipes should be exactly that.

### Fishing

- A **water** belongs to a zone and has a catch table: which fish, how likely, the
  least proficiency at which it ever bites, and optionally the hours, the weather and
  the bait. A water holds a day's stock; a crowded bank yields less.
- A **hidden water** is found by exploring and has a better table. Knowing where it is,
  is worth money.
- Each large water has **one named fish** at the top of its table: a creature of
  legend among anglers, landed in few worlds. Its scale, tooth or bone is a **key**.
- Rods are carpenter's work and come in tiers; bait is bought or comes from creatures.

### Drink, and what it costs

- **Stimulants** (coffee, strong tea): alert for some hours; a second cup makes the
  hands unsteady. Everyone ends up paying for a cup a day.
- **Drink** has a `strength`. A little eases the nerves and warms company; too much in
  an evening is *drunk*: secrets told, promises made, a bad morning. Regular drinking
  builds a habit, then tolerance, then dependence.
- **Draughts** heal. They are made by the mixing craft from herbs.
- People under twenty do not drink alcohol in this world. Write for a population where
  many are children: soft drinks, tea, milk, fruit.

### A place to live

Lodging is a ladder: a **bunk** in an inn's common room, an **inn room**, then named
places. You write the named places.

- A **let room** is a room in someone's house, paid weekly: a bed, a chest, an address.
- A **lease** is a house or shop with several beds, shared. Stations can be fitted.
- A **deed** is a property bought outright. One per floor at most; very dear.
- Named places are **scarce and different**: a town has perhaps six or eight let rooms
  and two or three leases, and each has a reason someone would want it and a reason
  someone would not. Features: `bath`, `kitchen`, `larder`, `cellar`, `forge`, `bench`,
  `loom`, `still`, `curing-rack`, `garden`, `shopfront`, `dock`, `view`, `stable`.
- A home has **comfort** (1 to 5) and slots for **furnishings**, which are made things.

### People

A person is a **character sheet** bought from a budget of 20 points.

- **Temperament**: axes with a named end either way, in levels I to V: Timid ↔ Brave,
  Content ↔ Driven, Settled ↔ Curious, Solitary ↔ Gregarious, Fickle ↔ Steadfast,
  Open-handed ↔ Grasping, At Home Here ↔ Longing.
- **Gifts** cost points; **flaws** and **fears** give points back. Levels I to V cost
  1, 3, 6, 10, 15 times the trait's `weight`.
- **Aptitudes**: one per weapon type and per craft (faster learning). **Knacks**: one
  fighting technique a person has a feel for.
- **Lifestyle traits** are not bought: they are earned by what a person does (hours
  fished, evenings drunk, weeks at one address) and fade with neglect.
- A **background** is who they were outside the game: an age range, a couple of traits,
  a comfort food, and the first line of their biography.
- A trait or a condition changes a person through **modifiers** on a closed list of
  **person stats** (§3). You may not invent stats.

A **condition** is a timed state a person is in: well fed, peckish, tipsy, hungover,
alert, grieving, clean and rested. It has a slot (a new one in the same slot replaces
the old), a duration, modifiers, and optionally what it turns into when it ends.

A **pastime** is a way to spend an hour that eases stress: fishing, a bath, a meal
out, dice, sparring, a walk to a view, an evening in. Who enjoys which depends on
their traits.

A **scale** turns a number into a word for the reader. Nobody is shown "Smithing
312‰"; they are shown "Smithing II (Journeyman)".

**The cast.** A few people in every world are recognisable characters from the source
(Kirito, Asuna, Klein, Agil, Argo and others). Their sheet and their friends on day
one are written by hand, and they are built from more points than other people. That
is their whole advantage: they start knowing nothing anyone else does not, and their
lives are not written. Nobody is protected. You write their sheets (§6).

## 3. The closed lists

Use exactly these ids where a shape asks for one.

| List | Values |
|---|---|
| stock | `hide` `metal` `wood` `fibre` `bone` |
| craft | `smithing` `tailoring` `carpentry` `cooking` `mixing` |
| skill | the five crafts, plus `fishing` `searching` `combat` |
| part | `haft` `grip` `fittings` `cask` `pot` |
| station | `forge` `bench` `loom` `curing-rack` `kitchen` `campfire` `still` `cellar` |
| rarity | `poor` `common` `uncommon` `rare` `epic` |
| food group | `fish` `red-meat` `fowl` `greens` `mushroom` `grain` `dairy` `sweet` `fruit` `spice` `bait` |
| savour | `fish` `red-meat` `greens` `sweet` `grain` `dairy` |
| condition slot | `meal` `drink` `stimulant` `mood` `sleep` or none |
| dwelling feature | `bath` `kitchen` `larder` `cellar` `forge` `bench` `loom` `still` `curing-rack` `garden` `shopfront` `dock` `view` `stable` |
| furnishing kind | `bed` `bedding` `table` `chairs` `lamp` `rug` `shelf` `stove` `tub` `curtains` `chest` `mantel-piece` |
| weather | `clear` `overcast` `rain` `fog` `snow` `wind` `heat` |
| harvest state | `intact` `broken` `severed` |
| part state source | a part name of the creature's body plan, from §5 |
| stress cause | `friend-died` `saw-death` `near-death` `betrayed` `debt` `slept-rough` `unfed` `craving` `homesick` `fear` |
| **person stat** | `fatigue-rate` `rest-rate` `mending-rate` `hp-recovery` `alcohol-tolerance` `carry` `stress-gain` `stress-fade` `shaken-at` `leisure-need` `xp-gain` `belief-capacity` `haggle` `warmth-gain` `persuasion` `comfort-need`; with an argument: `stress-gain:<cause>` `proficiency-gain:<skill>` `family-gain:<weapon type>` `reach:<skill>` `yield:<skill>` `speed:<skill>` `enjoys:<pastime id>` `enjoys:<food group>` `habit-gain:<habit id>`; and in a fight: `might` `agility` `endurance` `perception` `will` |

## 4. Scales

Stay on these. They are checked.

| Thing | Scale | Reference points |
|---|---|---|
| **Worth** of one bulk drop, by floor | common / uncommon | F1 1–2 / 3–4; F2 2–3 / 5–6; F3 3–4 / 7–9; F4 4–6 / 10–13; F5 6–9 / 15–20; F6 9–13 / 22–30; F7 13–20 / 33–45; F8 20–30 / 50–68; F9 30–45 / 75–100; F10 45–68 / 110–150 |
| **Fuel a recipe asks**, in units of its floor's common worth | times | part 3–6; plain weapon 10–16; plain armor piece 14–26; furniture 8–20; a rare thing half again; an epic thing double |
| Recipe **difficulty** (proficiency, 0–1000) | by floor and tier | F1: common 0–150, uncommon 200–350, rare 400–550, epic 600–650. Add 40 per floor. Never above 950 |
| Recipe **minutes** | | part 30–60; plain 60–180; rare 180–360; epic 360–600; a dish 20–90 |
| **Batch days** (drink, cured goods) | 2–14 | small beer 2; ale 4; cider 6; wine 10; spirits 14 |
| Dish **servings** | 1–12 | most 2–4; a pot for a party 6–8; a feast dish 12 |
| **Prices** in col | by floor | F1: plain fare 3–8, tavern meal 25–40, a fine dish 80–200, coffee 15, ale 12, wine 40–150, herbal draught 50. Multiply by about 1.6 per floor |
| Fish **min_proficiency** | by rarity | poor 0; common 0–100; uncommon 150–350; rare 400–650; epic (named) 750–900. Add 30 per floor, cap 950 |
| Catch **weight** | permille of a water's table | a table's weights add to 1000 |
| Named fish **strength** | 0–1000 | 600 on F1 rising to 950 on F10 |
| Drink **strength** | 0–1000 | soft 0; small beer 100; ale 250; cider 300; wine 400; mead 450; spirit 800 |
| Draught **heal** | hit points | F1 150 (the Herbal Draught that exists); about half again per floor; a strong draught double |
| Key **chance** | permille, once its condition is met | from a creature 40–200; from a boss part, a named fish, a quest or a chest 1000 |
| **Rent** per week, col | by floor | F1: let room 150–450, lease 900–2400 (shared among its beds). Multiply by about 1.6 per floor |
| **Deed** price | col | F1 40,000–120,000; multiply by about 1.6 per floor |
| Dwelling **beds** / **comfort** / **furnish_slots** | 1–6 / 1–5 / 2–8 | a garret 1/1/2; a good let room 2/3/4; a lease 3–5/3/6; a deed 4–6/4/8 |
| Furnishing **comfort** | 1–3 | most 1; a fine bed or a tub 2; nothing gives 3 below grade 5 |
| Condition **lasts_minutes** | 30–1440 | a meal 600; a cup of coffee 240; tipsy 180; a hangover 480 |
| **Modifier** amount | permille for `scale`, small integers for `flat` | per grade or level: scale 10–60, flat 1–3. Fight stats (`might`…): flat 1–2 only |
| Trait **weight** | 1–3; flaws and fears −1 to −3 | a gift that wins fights or keeps someone alive is 3 |
| Chest **searching_min** | 0–800 | in plain sight 0; behind a false wall 400; the best on a floor 650–800. Add 30 per floor |
| Book **copies** | 1–3 for chest books | shop books: `null` (any number); boss books: 1 |
| Weather weights | add to 1000 | by the floor's climate in §5 |
| Pastime **eases_per_hour** | 4–18 | a nap 6; fishing 8; a good meal 10; a bath 14; an evening in a fine home 16 |
| Scale **rungs** | ascending `at`, 0–1000 | five or six rungs |

## 5. What already exists

Everything below is in the game. **Do not define any of it again.** Refer to it by id.
Zone, creature, boss, material, weapon and armor ids are the only ones you may use for
those things; a harvest condition's part must be a part of that creature's body plan
(an asterisk marks a part that can be severed; leave the asterisk out of what you
write). Each floor's `gear` is what its shops, quests and boss already give: your plain
recipes should let players **make** much of it, by referring to those ids.

```json
{
  "weapon_types": ["curved-sword", "greataxe", "greatsword", "halberd", "hammer", "hand-axe", "katana", "knife", "mace", "rapier", "spear", "staff", "sword", "unarmed", "war-pick"],
  "body_plans": {"humanoid": ["torso", "head", "left-arm*", "left-hand*", "right-arm*", "right-hand*", "left-leg*", "right-leg*"], "quadruped": ["body", "head", "left-foreleg*", "right-foreleg*", "left-hindleg*", "right-hindleg*"], "plant": ["stalk", "bulb", "left-vine*", "right-vine*", "roots"], "flowering-plant": ["stalk", "bulb", "bloom*", "left-vine*", "right-vine*", "roots"], "insect": ["thorax", "head", "abdomen", "left-wing*", "right-wing*"], "tusker": ["body", "head", "left-foreleg*", "right-foreleg*", "left-hindleg*", "right-hindleg*"], "burrower": ["back", "snout", "left-digger*", "right-digger*", "left-hindleg*", "right-hindleg*"], "serpent": ["body", "head", "neck", "tail*"], "bird": ["body", "head", "left-wing*", "right-wing*", "legs"], "giant": ["torso", "head", "left-arm*", "right-arm*", "left-leg", "right-leg"], "ox": ["body", "head", "horns*", "forelegs", "hindlegs", "tail*"], "spider": ["abdomen", "thorax", "head", "left-legs", "right-legs", "spinnerets*"], "fish": ["body", "head", "fins*", "tail*"], "bat": ["body", "head", "left-wing*", "right-wing*", "legs"], "turtle": ["body", "shell", "head", "forelegs", "hindlegs"], "lizard": ["body", "head", "forelegs", "hindlegs", "tail*"], "ooze": ["body", "core", "pseudopods"], "kobold-lord": ["torso", "head", "left-arm*", "left-hand*", "right-arm*", "right-hand*", "left-leg*", "right-leg*", "tail*"]},
  "statuses": ["armor-cracked", "berserk", "bleeding", "braced", "broken", "burning", "coated-venom", "collapsed", "constricted", "dazed", "disarmed", "dodging", "downed", "faint", "flowing", "guarding", "hamstrung", "hasted", "netted", "off-balance", "parrying", "pinned", "poisoned", "protecting", "reeling", "shaken", "slowed", "smoke-blind", "stabilized", "staggered", "stunned", "taunted", "winded"],
  "skills_now": ["combat", "smithing", "searching"],
  "floors": [
    {
      "floor": 1,
      "name": "The First Floor",
      "environment": "grassland, woods and kobold ruins",
      "climate": "mild, temperate; early winter when the game begins",
      "level": [1, 10],
      "zones": [
        {"id": "town-of-beginnings", "name": "Town of Beginnings", "kind": "town", "inn_price": 10},
        {"id": "west-field", "name": "West Field", "kind": "field"},
        {"id": "horunka", "name": "Horunka", "kind": "village", "inn_price": 30},
        {"id": "horunka-forest", "name": "Horunka Forest", "kind": "field"},
        {"id": "hidden-hollow", "name": "Hidden Hollow", "kind": "field", "hidden": true},
        {"id": "east-hills", "name": "East Hills", "kind": "field"},
        {"id": "tolbana", "name": "Tolbana", "kind": "town", "inn_price": 60},
        {"id": "town-watch-beat", "name": "Town Watch Beat", "kind": "labyrinth"},
        {"id": "kobold-warrens", "name": "Kobold Warrens", "kind": "labyrinth"},
        {"id": "sunken-spider-den", "name": "Sunken Spider Den", "kind": "labyrinth"},
        {"id": "burrow-depths", "name": "Burrow Depths", "kind": "labyrinth"},
        {"id": "illfang-s-chamber", "name": "Illfang's Chamber", "kind": "boss"}
      ],
      "monsters": [
        {"id": "frenzy-boar", "name": "Frenzy Boar", "level": 1, "body": "tusker", "drops": ["boar-hide"]},
        {"id": "little-nepent", "name": "Little Nepent", "level": 4, "body": "plant", "drops": ["wolf-fang"]},
        {"id": "flowering-nepent", "name": "Flowering Nepent", "level": 5, "body": "flowering-plant", "drops": ["nepent-ovule"]},
        {"id": "ruin-kobold-sentry", "name": "Ruin Kobold Sentry", "level": 6, "body": "humanoid", "drops": ["kobold-iron"]},
        {"id": "ruin-kobold-guard", "name": "Ruin Kobold Guard", "level": 7, "body": "humanoid", "drops": ["kobold-iron"]},
        {"id": "ruin-kobold-trooper", "name": "Ruin Kobold Trooper", "level": 8, "body": "humanoid", "drops": ["kobold-iron"]},
        {"id": "ruin-kobold-vanguard", "name": "Ruin Kobold Vanguard", "level": 9, "body": "humanoid", "drops": ["kobold-iron"]},
        {"id": "ruin-kobold-sentinel", "name": "Ruin Kobold Sentinel", "level": 10, "body": "humanoid", "drops": ["kobold-iron"]},
        {"id": "thornback-wasp", "name": "Thornback Wasp", "level": 6, "body": "insect", "drops": ["wolf-fang"]},
        {"id": "warren-burrower", "name": "Warren Burrower", "level": 6, "body": "burrower", "drops": ["hollow-amber"]},
        {"id": "dire-wolf", "name": "Dire Wolf", "level": 3, "body": "quadruped", "drops": ["wolf-fang"]},
        {"id": "hill-wolf", "name": "Hill Wolf", "level": 7, "body": "quadruped", "drops": ["wolf-fang"]}
      ],
      "boss": {
        "id": "illfang-the-kobold-lord",
        "name": "Illfang the Kobold Lord",
        "body": "kobold-lord",
        "room": "illfang-s-chamber",
        "reward": "coat-of-midnight",
        "breakable": [
          {"part": "tail", "disables": ["tail-sweep"], "drop": "lord-s-tail-spine"}
        ]
      },
      "materials": [
        {"id": "boar-hide", "name": "Boar Hide", "rarity": "common", "from": ["frenzy-boar"]},
        {"id": "wolf-fang", "name": "Wolf Fang", "rarity": "common", "from": ["little-nepent", "thornback-wasp", "dire-wolf", "hill-wolf"]},
        {"id": "nepent-ovule", "name": "Nepent Ovule", "rarity": "uncommon", "from": ["flowering-nepent"]},
        {"id": "hollow-amber", "name": "Hollow Amber", "rarity": "rare", "from": ["warren-burrower"]},
        {"id": "kobold-iron", "name": "Kobold Iron", "rarity": "uncommon", "from": ["ruin-kobold-sentry", "ruin-kobold-guard", "ruin-kobold-trooper", "ruin-kobold-vanguard", "ruin-kobold-sentinel"]},
        {"id": "lord-s-tail-spine", "name": "Lord's Tail Spine", "rarity": "rare", "from": ["illfang-the-kobold-lord"]}
      ],
      "gear": [
        {"id": "recruit-s-practice-blade", "name": "Recruit's Practice Blade", "rarity": "poor", "kind": "weapon"},
        {"id": "anneal-blade", "name": "Anneal Blade", "rarity": "rare", "kind": "weapon"},
        {"id": "tolbana-iron-sword", "name": "Tolbana Iron Sword", "rarity": "uncommon", "kind": "weapon"},
        {"id": "novice-s-traveling-cloak", "name": "Novice's Traveling Cloak", "rarity": "common", "kind": "armor"},
        {"id": "kobold-hide-vest", "name": "Kobold Hide Vest", "rarity": "uncommon", "kind": "armor"},
        {"id": "coat-of-midnight", "name": "Coat of Midnight", "rarity": "epic", "kind": "armor"}
      ],
      "consumables": [
        {"id": "herbal-draught", "name": "Herbal Draught", "rarity": "common"}
      ],
      "vendors": [
        {"id": "tob-general", "zone": "town-of-beginnings", "smith": false},
        {"id": "horunka-potions", "zone": "horunka", "smith": false},
        {"id": "tolbana-general", "zone": "tolbana", "smith": false},
        {"id": "tolbana-smith", "zone": "tolbana", "smith": true}
      ],
      "quests": [
        {"id": "secret-medicine-of-the-forest", "name": "Secret Medicine of the Forest", "giver": "horunka", "needs": "nepent-ovule", "reward": "anneal-blade"}
      ]
    },
    {
      "floor": 2,
      "name": "The Table Mountains",
      "environment": "table mountains and highland pasture",
      "climate": "dry, windy, warm by day",
      "level": [9, 15],
      "zones": [
        {"id": "urbus", "name": "Urbus", "kind": "town", "inn_price": 40},
        {"id": "taran", "name": "Taran", "kind": "village", "inn_price": 40},
        {"id": "south-pasture", "name": "South Pasture", "kind": "field"},
        {"id": "windcut-shelf", "name": "Windcut Shelf", "kind": "mountain"},
        {"id": "redstone-gully", "name": "Redstone Gully", "kind": "mountain"},
        {"id": "north-table", "name": "North Table", "kind": "field"},
        {"id": "hornet-cave", "name": "Hornet Cave", "kind": "cave"},
        {"id": "bullbous-den", "name": "Bullbous Den", "kind": "hidden", "hidden": true},
        {"id": "lapis-labyrinth", "name": "Lapis Labyrinth", "kind": "labyrinth"},
        {"id": "taurus-throne", "name": "Taurus Throne", "kind": "boss-room"}
      ],
      "monsters": [
        {"id": "trembling-ox", "name": "Trembling Ox", "level": 10, "role": "bruiser", "body": "ox", "zones": ["south-pasture", "redstone-gully"], "drops": ["highland-hide"]},
        {"id": "rocky-cow", "name": "Rocky Cow", "level": 9, "role": "fodder", "body": "ox", "zones": ["south-pasture", "redstone-gully"], "drops": ["highland-hide", "ox-horn"]},
        {"id": "mesa-goat", "name": "Mesa Goat", "level": 10, "role": "skirmisher", "body": "quadruped", "zones": ["south-pasture", "redstone-gully"], "drops": ["highland-hide", "wasp-wing"]},
        {"id": "windwasp", "name": "Windwasp", "level": 10, "role": "swarm", "body": "insect", "zones": ["windcut-shelf", "north-table"], "drops": ["hornet-venom-sac", "ox-horn"]},
        {"id": "storm-hornet", "name": "Storm Hornet", "level": 12, "role": "ambusher", "body": "insect", "zones": ["windcut-shelf", "north-table"], "drops": ["ox-horn", "taurus-iron-ring"]},
        {"id": "jagged-worm", "name": "Jagged Worm", "level": 11, "role": "ambusher", "body": "serpent", "zones": ["north-table", "lapis-labyrinth"], "drops": ["hornet-venom-sac", "redstone-core"]},
        {"id": "lesser-taurus-striker", "name": "Lesser Taurus Striker", "level": 12, "role": "bruiser", "body": "humanoid", "zones": ["redstone-gully", "hornet-cave"], "drops": ["wasp-wing"]},
        {"id": "taurus-ringhurler", "name": "Taurus Ringhurler", "level": 13, "role": "skirmisher", "body": "humanoid", "zones": ["redstone-gully", "hornet-cave"], "drops": ["wasp-wing"]},
        {"id": "taurus-ironguard", "name": "Taurus Ironguard", "level": 14, "role": "elite", "body": "humanoid", "zones": ["redstone-gully", "hornet-cave"], "drops": ["wasp-wing"]},
        {"id": "crag-bull", "name": "Crag Bull", "level": 14, "role": "elite", "body": "ox", "zones": ["south-pasture", "redstone-gully"], "drops": ["highland-hide"]},
        {"id": "redstone-burrower", "name": "Redstone Burrower", "level": 13, "role": "guardian", "body": "tusker", "zones": ["north-table", "lapis-labyrinth"], "drops": ["hornet-venom-sac"]},
        {"id": "bullbous-bow", "name": "Bullbous Bow", "level": 15, "role": "field-boss", "body": "ox", "zones": ["bullbous-den"], "drops": ["bullbous-horn", "highland-hide"]}
      ],
      "boss": {
        "id": "asterius-the-taurus-king",
        "name": "Asterius The Taurus King",
        "body": "giant",
        "room": "taurus-throne",
        "reward": "kingbreaker-axe",
        "breakable": [
          {"part": "left-arm", "disables": ["asterius-butt-strike"], "drop": "asterius-king-horn"}
        ]
      },
      "materials": [
        {"id": "highland-hide", "name": "Highland Hide", "rarity": "common", "from": ["trembling-ox"]},
        {"id": "ox-horn", "name": "Ox Horn", "rarity": "common", "from": ["rocky-cow"]},
        {"id": "wasp-wing", "name": "Windwasp Wing", "rarity": "common", "from": ["mesa-goat"]},
        {"id": "hornet-venom-sac", "name": "Hornet Venom Sac", "rarity": "uncommon", "from": ["windwasp"]},
        {"id": "taurus-iron-ring", "name": "Taurus Iron Ring", "rarity": "uncommon", "from": ["storm-hornet"]},
        {"id": "redstone-core", "name": "Redstone Core", "rarity": "uncommon", "from": ["jagged-worm"]}
      ],
      "consumables": [
        {"id": "highland-draught", "name": "Highland Draught", "rarity": "common"},
        {"id": "sting-salve", "name": "Sting Salve", "rarity": "uncommon"},
        {"id": "wind-tonic", "name": "Wind Tonic", "rarity": "uncommon"}
      ],
      "other_items": [
        {"id": "cracked-taurus-seal", "name": "Cracked Taurus Seal", "kind": "quest"},
        {"id": "bullbous-horn", "name": "Bullbous Horn", "kind": "trophy"},
        {"id": "asterius-king-horn", "name": "Asterius King Horn", "kind": "trophy"}
      ],
      "gear": [
        {"id": "mesa-fleuret", "name": "Mesa Fleuret", "kind": "weapon", "type": "rapier", "rarity": "common", "source": "shop"},
        {"id": "wind-hook", "name": "Wind Hook", "kind": "weapon", "type": "hand-axe", "rarity": "common", "source": "shop"},
        {"id": "herdsman-mace", "name": "Herdsman Mace", "kind": "weapon", "type": "mace", "rarity": "common", "source": "shop"},
        {"id": "redstone-spear", "name": "Redstone Spear", "kind": "weapon", "type": "spear", "rarity": "common", "source": "shop"},
        {"id": "ur-broadblade", "name": "Ur Broadblade", "kind": "weapon", "type": "greatsword", "rarity": "uncommon", "source": "shop"},
        {"id": "taurus-pick", "name": "Taurus Pick", "kind": "weapon", "type": "war-pick", "rarity": "uncommon", "source": "shop"},
        {"id": "gale-staff", "name": "Gale Staff", "kind": "weapon", "type": "staff", "rarity": "rare", "source": "quest"},
        {"id": "kingbreaker-axe", "name": "Kingbreaker Axe", "kind": "weapon", "type": "greataxe", "rarity": "epic", "source": "boss-reward"},
        {"id": "windward-cap", "name": "Windward Cap", "kind": "armor", "slot": "head", "class": "leather", "rarity": "common", "source": "shop"},
        {"id": "highland-jerkin", "name": "Highland Jerkin", "kind": "armor", "slot": "torso", "class": "hide", "rarity": "common", "source": "shop"},
        {"id": "taurus-mail-sleeves", "name": "Taurus Mail Sleeves", "kind": "armor", "slot": "arms", "class": "mail", "rarity": "uncommon", "source": "shop"},
        {"id": "redstone-greaves", "name": "Redstone Greaves", "kind": "armor", "slot": "legs", "class": "mail", "rarity": "uncommon", "source": "shop"},
        {"id": "mesa-guard", "name": "Mesa Guard", "kind": "armor", "slot": "shield", "class": "plate", "rarity": "uncommon", "source": "shop"}
      ],
      "vendors": [
        {"id": "urbus-smith", "zone": "urbus", "kind": "smith"},
        {"id": "urbus-armorer", "zone": "urbus", "kind": "armorer"},
        {"id": "urbus-general", "zone": "urbus", "kind": "general"},
        {"id": "urbus-apothecary", "zone": "urbus", "kind": "apothecary"}
      ],
      "quests": [
        {"id": "horns-for-the-smith", "name": "Horns for the Smith", "giver": "urbus", "reward": "gale-staff"},
        {"id": "venom-on-the-wind", "name": "Venom on the Wind", "giver": "urbus", "reward": null},
        {"id": "the-broken-seal", "name": "The Broken Seal", "giver": "urbus", "reward": null}
      ]
    },
    {
      "floor": 3,
      "name": "The Wavering Mists",
      "environment": "great misty forest",
      "climate": "cool, wet and still",
      "level": [13, 19],
      "zones": [
        {"id": "zumfut", "name": "Zumfut", "kind": "town", "inn_price": 64},
        {"id": "dessel", "name": "Dessel", "kind": "village", "inn_price": 64},
        {"id": "south-mistwood", "name": "South Mistwood", "kind": "forest"},
        {"id": "rootway", "name": "Rootway", "kind": "forest"},
        {"id": "elf-frontier", "name": "Elf Frontier", "kind": "forest"},
        {"id": "spider-glade", "name": "Spider Glade", "kind": "forest"},
        {"id": "queen-spider-cave", "name": "Queen Spider Cave", "kind": "cave"},
        {"id": "moonroot-grove", "name": "Moonroot Grove", "kind": "hidden", "hidden": true},
        {"id": "mist-labyrinth", "name": "Mist Labyrinth", "kind": "labyrinth"},
        {"id": "treant-sanctum", "name": "Treant Sanctum", "kind": "boss-room"}
      ],
      "monsters": [
        {"id": "mist-wolf", "name": "Mist Wolf", "level": 14, "role": "pack-hunter", "body": "quadruped", "zones": ["south-mistwood", "elf-frontier"], "drops": ["mist-wolf-pelt"]},
        {"id": "greyback-wolf", "name": "Greyback Wolf", "level": 16, "role": "bruiser", "body": "quadruped", "zones": ["south-mistwood", "elf-frontier"], "drops": ["greyback-fang", "mist-wolf-pelt"]},
        {"id": "glassweb-spider", "name": "Glassweb Spider", "level": 14, "role": "ambusher", "body": "spider", "zones": ["rootway", "spider-glade"], "drops": ["glassweb-silk", "greyback-fang"]},
        {"id": "brood-spider", "name": "Brood Spider", "level": 15, "role": "swarm", "body": "spider", "zones": ["rootway", "spider-glade"], "drops": ["greyback-fang", "spider-venom-sac"]},
        {"id": "walking-sapling", "name": "Walking Sapling", "level": 15, "role": "fodder", "body": "plant", "zones": ["elf-frontier", "queen-spider-cave"], "drops": ["glassweb-silk", "ironbark-knot"]},
        {"id": "ironbark-treant", "name": "Ironbark Treant", "level": 18, "role": "elite", "body": "plant", "zones": ["elf-frontier", "queen-spider-cave"], "drops": ["elf-tempered-rivet", "glassweb-silk"]},
        {"id": "forest-elf-scout", "name": "Forest Elf Scout", "level": 15, "role": "skirmisher", "body": "humanoid", "zones": ["spider-glade", "mist-labyrinth"], "drops": ["spider-venom-sac"]},
        {"id": "forest-elf-lancer", "name": "Forest Elf Lancer", "level": 17, "role": "guardian", "body": "humanoid", "zones": ["spider-glade", "mist-labyrinth"], "drops": ["spider-venom-sac"]},
        {"id": "dark-elf-skirmisher", "name": "Dark Elf Skirmisher", "level": 16, "role": "skirmisher", "body": "humanoid", "zones": ["spider-glade", "mist-labyrinth"], "drops": ["spider-venom-sac"]},
        {"id": "dark-elf-sentinel", "name": "Dark Elf Sentinel", "level": 18, "role": "elite", "body": "humanoid", "zones": ["spider-glade", "mist-labyrinth"], "drops": ["spider-venom-sac"]},
        {"id": "fog-bat", "name": "Fog Bat", "level": 13, "role": "swarm", "body": "bat", "zones": ["south-mistwood", "elf-frontier"], "drops": ["mist-wolf-pelt"]},
        {"id": "nephila-regina", "name": "Nephila Regina", "level": 19, "role": "field-boss", "body": "spider", "zones": ["moonroot-grove"], "drops": ["greyback-fang", "regina-silk-heart"]}
      ],
      "boss": {
        "id": "nerius-the-evil-treant",
        "name": "Nerius The Evil Treant",
        "body": "plant",
        "room": "treant-sanctum",
        "reward": "nerius-cleaver",
        "breakable": [
          {"part": "left-vine", "disables": ["nerius-splinter-rake"], "drop": "nerius-black-heartwood"}
        ]
      },
      "materials": [
        {"id": "mist-wolf-pelt", "name": "Mist Wolf Pelt", "rarity": "common", "from": ["mist-wolf"]},
        {"id": "greyback-fang", "name": "Greyback Fang", "rarity": "common", "from": ["greyback-wolf"]},
        {"id": "glassweb-silk", "name": "Glassweb Silk", "rarity": "common", "from": ["glassweb-spider"]},
        {"id": "spider-venom-sac", "name": "Spider Venom Sac", "rarity": "uncommon", "from": ["brood-spider"]},
        {"id": "ironbark-knot", "name": "Ironbark Knot", "rarity": "uncommon", "from": ["walking-sapling"]},
        {"id": "elf-tempered-rivet", "name": "Elf-Tempered Rivet", "rarity": "uncommon", "from": ["ironbark-treant"]}
      ],
      "consumables": [
        {"id": "mist-draught", "name": "Mist Draught", "rarity": "common"},
        {"id": "antivenom-paste", "name": "Antivenom Paste", "rarity": "uncommon"},
        {"id": "clear-sight-tonic", "name": "Clear-Sight Tonic", "rarity": "uncommon"}
      ],
      "other_items": [
        {"id": "split-banner-token", "name": "Split Banner Token", "kind": "quest"},
        {"id": "regina-silk-heart", "name": "Regina Silk Heart", "kind": "trophy"},
        {"id": "nerius-black-heartwood", "name": "Nerius Black Heartwood", "kind": "trophy"}
      ],
      "gear": [
        {"id": "fog-needle", "name": "Fog Needle", "kind": "weapon", "type": "rapier", "rarity": "common", "source": "shop"},
        {"id": "root-crescent", "name": "Root Crescent", "kind": "weapon", "type": "curved-sword", "rarity": "common", "source": "shop"},
        {"id": "mistwood-staff", "name": "Mistwood Staff", "kind": "weapon", "type": "staff", "rarity": "common", "source": "shop"},
        {"id": "silk-cutter", "name": "Silk Cutter", "kind": "weapon", "type": "hand-axe", "rarity": "common", "source": "shop"},
        {"id": "elf-pike", "name": "Elf Pike", "kind": "weapon", "type": "spear", "rarity": "uncommon", "source": "shop"},
        {"id": "blackbark-maul", "name": "Blackbark Maul", "kind": "weapon", "type": "hammer", "rarity": "uncommon", "source": "shop"},
        {"id": "sentinel-greatsword", "name": "Sentinel Greatsword", "kind": "weapon", "type": "greatsword", "rarity": "rare", "source": "quest"},
        {"id": "nerius-cleaver", "name": "Nerius Cleaver", "kind": "weapon", "type": "greataxe", "rarity": "epic", "source": "boss-reward"},
        {"id": "mist-hood", "name": "Mist Hood", "kind": "armor", "slot": "head", "class": "cloth", "rarity": "common", "source": "shop"},
        {"id": "wolfhide-coat", "name": "Wolfhide Coat", "kind": "armor", "slot": "torso", "class": "hide", "rarity": "common", "source": "shop"},
        {"id": "glassweb-bracers", "name": "Glassweb Bracers", "kind": "armor", "slot": "arms", "class": "leather", "rarity": "uncommon", "source": "shop"},
        {"id": "elf-mail-chausses", "name": "Elf Mail Chausses", "kind": "armor", "slot": "legs", "class": "mail", "rarity": "uncommon", "source": "shop"},
        {"id": "barkward-cloak", "name": "Barkward Cloak", "kind": "armor", "slot": "cloak", "class": "leather", "rarity": "uncommon", "source": "shop"}
      ],
      "vendors": [
        {"id": "zumfut-smith", "zone": "zumfut", "kind": "smith"},
        {"id": "zumfut-armorer", "zone": "zumfut", "kind": "armorer"},
        {"id": "zumfut-general", "zone": "zumfut", "kind": "general"},
        {"id": "zumfut-apothecary", "zone": "zumfut", "kind": "apothecary"}
      ],
      "quests": [
        {"id": "silk-for-the-weaver", "name": "Silk for the Weaver", "giver": "zumfut", "reward": "sentinel-greatsword"},
        {"id": "between-two-banners", "name": "Between Two Banners", "giver": "zumfut", "reward": null},
        {"id": "black-heartwood", "name": "Black Heartwood", "giver": "zumfut", "reward": null}
      ]
    },
    {
      "floor": 4,
      "name": "The Waterways",
      "environment": "canals, lakes and reed marsh",
      "climate": "mild, humid and bright",
      "level": [17, 23],
      "zones": [
        {"id": "rovia", "name": "Rovia", "kind": "town", "inn_price": 102},
        {"id": "usco", "name": "Usco", "kind": "village", "inn_price": 102},
        {"id": "canal-reach", "name": "Canal Reach", "kind": "water"},
        {"id": "caldera-lake", "name": "Caldera Lake", "kind": "water"},
        {"id": "reed-marsh", "name": "Reed Marsh", "kind": "swamp"},
        {"id": "drowned-orchard", "name": "Drowned Orchard", "kind": "swamp"},
        {"id": "crab-pot-grotto", "name": "Crab-Pot Grotto", "kind": "cave"},
        {"id": "sunken-chapel", "name": "Sunken Chapel", "kind": "hidden", "hidden": true},
        {"id": "floodgate-labyrinth", "name": "Floodgate Labyrinth", "kind": "labyrinth"},
        {"id": "hippocampus-basin", "name": "Hippocampus Basin", "kind": "boss-room"}
      ],
      "monsters": [
        {"id": "reed-crab", "name": "Reed Crab", "level": 18, "role": "fodder", "body": "turtle", "zones": ["canal-reach", "reed-marsh"], "drops": ["reed-crab-shell"]},
        {"id": "iron-shell-crab", "name": "Iron-Shell Crab", "level": 21, "role": "guardian", "body": "turtle", "zones": ["canal-reach", "reed-marsh"], "drops": ["iron-shell-plate", "reed-crab-shell"]},
        {"id": "marsh-serpent", "name": "Marsh Serpent", "level": 18, "role": "ambusher", "body": "serpent", "zones": ["caldera-lake", "drowned-orchard"], "drops": ["iron-shell-plate", "serpent-scale"]},
        {"id": "lake-serpent", "name": "Lake Serpent", "level": 22, "role": "elite", "body": "serpent", "zones": ["caldera-lake", "drowned-orchard"], "drops": ["iron-shell-plate", "lake-serpent-fang"]},
        {"id": "reed-fishman", "name": "Reed Fishman", "level": 18, "role": "skirmisher", "body": "humanoid", "zones": ["reed-marsh", "crab-pot-grotto"], "drops": ["fishman-cord", "serpent-scale"]},
        {"id": "fishman-netter", "name": "Fishman Netter", "level": 19, "role": "skirmisher", "body": "humanoid", "zones": ["reed-marsh", "crab-pot-grotto"], "drops": ["marsh-oil", "serpent-scale"]},
        {"id": "fishman-spearman", "name": "Fishman Spearman", "level": 20, "role": "guardian", "body": "humanoid", "zones": ["reed-marsh", "crab-pot-grotto"], "drops": ["serpent-scale"]},
        {"id": "fishman-captain", "name": "Fishman Captain", "level": 22, "role": "elite", "body": "humanoid", "zones": ["reed-marsh", "crab-pot-grotto"], "drops": ["serpent-scale"]},
        {"id": "mud-turtle", "name": "Mud Turtle", "level": 19, "role": "bruiser", "body": "turtle", "zones": ["drowned-orchard", "floodgate-labyrinth"], "drops": ["lake-serpent-fang"]},
        {"id": "reed-heron", "name": "Reed Heron", "level": 17, "role": "skirmisher", "body": "bird", "zones": ["drowned-orchard", "floodgate-labyrinth"], "drops": ["lake-serpent-fang"]},
        {"id": "canal-leech", "name": "Canal Leech", "level": 20, "role": "ambusher", "body": "serpent", "zones": ["drowned-orchard", "floodgate-labyrinth"], "drops": ["lake-serpent-fang"]},
        {"id": "great-shellback", "name": "Great Shellback", "level": 23, "role": "field-boss", "body": "turtle", "zones": ["sunken-chapel"], "drops": ["reed-crab-shell", "shellback-keel"]}
      ],
      "boss": {
        "id": "wythege-the-hippocampus",
        "name": "Wythege The Hippocampus",
        "body": "serpent",
        "room": "hippocampus-basin",
        "reward": "hippocampus-glaive",
        "breakable": [
          {"part": "tail", "disables": ["wythege-platform-charge"], "drop": "wythege-fin-spine"}
        ]
      },
      "materials": [
        {"id": "reed-crab-shell", "name": "Reed Crab Shell", "rarity": "common", "from": ["reed-crab"]},
        {"id": "iron-shell-plate", "name": "Iron-Shell Plate", "rarity": "common", "from": ["iron-shell-crab"]},
        {"id": "serpent-scale", "name": "Marsh Serpent Scale", "rarity": "common", "from": ["marsh-serpent"]},
        {"id": "lake-serpent-fang", "name": "Lake Serpent Fang", "rarity": "uncommon", "from": ["lake-serpent"]},
        {"id": "fishman-cord", "name": "Fishman Cord", "rarity": "uncommon", "from": ["reed-fishman"]},
        {"id": "marsh-oil", "name": "Marsh Oil", "rarity": "uncommon", "from": ["fishman-netter"]}
      ],
      "consumables": [
        {"id": "canal-draught", "name": "Canal Draught", "rarity": "common"},
        {"id": "marsh-antivenom", "name": "Marsh Antivenom", "rarity": "uncommon"},
        {"id": "boatmans-tonic", "name": "Boatman's Tonic", "rarity": "uncommon"}
      ],
      "other_items": [
        {"id": "floodgate-key-tooth", "name": "Floodgate Key Tooth", "kind": "quest"},
        {"id": "shellback-keel", "name": "Shellback Keel", "kind": "trophy"},
        {"id": "wythege-fin-spine", "name": "Wythege Fin Spine", "kind": "trophy"}
      ],
      "gear": [
        {"id": "rovia-rapier", "name": "Rovia Rapier", "kind": "weapon", "type": "rapier", "rarity": "common", "source": "shop"},
        {"id": "reed-sabre", "name": "Reed Sabre", "kind": "weapon", "type": "curved-sword", "rarity": "common", "source": "shop"},
        {"id": "boat-hook-axe", "name": "Boat-Hook Axe", "kind": "weapon", "type": "hand-axe", "rarity": "common", "source": "shop"},
        {"id": "floodgate-mace", "name": "Floodgate Mace", "kind": "weapon", "type": "mace", "rarity": "common", "source": "shop"},
        {"id": "long-channel-spear", "name": "Long-Channel Spear", "kind": "weapon", "type": "spear", "rarity": "uncommon", "source": "shop"},
        {"id": "shell-pick", "name": "Shell Pick", "kind": "weapon", "type": "war-pick", "rarity": "uncommon", "source": "shop"},
        {"id": "quay-halberd", "name": "Quay Halberd", "kind": "weapon", "type": "halberd", "rarity": "rare", "source": "quest"},
        {"id": "hippocampus-glaive", "name": "Hippocampus Glaive", "kind": "weapon", "type": "halberd", "rarity": "epic", "source": "boss-reward"},
        {"id": "reed-cap", "name": "Reed Cap", "kind": "armor", "slot": "head", "class": "leather", "rarity": "common", "source": "shop"},
        {"id": "shell-lamellar", "name": "Shell Lamellar", "kind": "armor", "slot": "torso", "class": "scale", "rarity": "common", "source": "shop"},
        {"id": "canal-mail-sleeves", "name": "Canal Mail Sleeves", "kind": "armor", "slot": "arms", "class": "mail", "rarity": "uncommon", "source": "shop"},
        {"id": "boatmans-leggings", "name": "Boatman's Leggings", "kind": "armor", "slot": "legs", "class": "leather", "rarity": "uncommon", "source": "shop"},
        {"id": "floodgate-buckler", "name": "Floodgate Buckler", "kind": "armor", "slot": "shield", "class": "plate", "rarity": "uncommon", "source": "shop"}
      ],
      "vendors": [
        {"id": "rovia-smith", "zone": "rovia", "kind": "smith"},
        {"id": "rovia-armorer", "zone": "rovia", "kind": "armorer"},
        {"id": "rovia-general", "zone": "rovia", "kind": "general"},
        {"id": "rovia-apothecary", "zone": "rovia", "kind": "apothecary"}
      ],
      "quests": [
        {"id": "shells-for-the-quay", "name": "Shells for the Quay", "giver": "rovia", "reward": "quay-halberd"},
        {"id": "teeth-of-the-gate", "name": "Teeth of the Gate", "giver": "rovia", "reward": null},
        {"id": "venom-in-the-reeds", "name": "Venom in the Reeds", "giver": "rovia", "reward": null}
      ]
    },
    {
      "floor": 5,
      "name": "The Dry Ruins",
      "environment": "old ruins and catacombs under dry hills",
      "climate": "hot, dry and dusty",
      "level": [21, 27],
      "zones": [
        {"id": "karluin", "name": "Karluin", "kind": "town", "inn_price": 164},
        {"id": "shiyaya", "name": "Shiyaya", "kind": "village", "inn_price": 164},
        {"id": "ash-hills", "name": "Ash Hills", "kind": "field"},
        {"id": "broken-forum", "name": "Broken Forum", "kind": "ruin"},
        {"id": "dry-wash", "name": "Dry Wash", "kind": "field"},
        {"id": "grave-field", "name": "Grave Field", "kind": "ruin"},
        {"id": "lower-catacombs", "name": "Lower Catacombs", "kind": "dungeon"},
        {"id": "sealed-ossuary", "name": "Sealed Ossuary", "kind": "hidden", "hidden": true},
        {"id": "colossus-labyrinth", "name": "Colossus Labyrinth", "kind": "labyrinth"},
        {"id": "vacant-court", "name": "Vacant Court", "kind": "boss-room"}
      ],
      "monsters": [
        {"id": "dust-skeleton", "name": "Dust Skeleton", "level": 21, "role": "fodder", "body": "humanoid", "zones": ["ash-hills", "dry-wash"], "drops": ["grave-bone"]},
        {"id": "grave-soldier", "name": "Grave Soldier", "level": 23, "role": "guardian", "body": "humanoid", "zones": ["ash-hills", "dry-wash"], "drops": ["grave-bone", "old-bronze-clasp"]},
        {"id": "ossuary-hound", "name": "Ossuary Hound", "level": 22, "role": "pack-hunter", "body": "quadruped", "zones": ["ash-hills", "dry-wash"], "drops": ["gargoyle-stone", "grave-bone"]},
        {"id": "stone-page", "name": "Stone Page", "level": 22, "role": "bruiser", "body": "humanoid", "zones": ["broken-forum", "grave-field"], "drops": ["guardian-core", "old-bronze-clasp"]},
        {"id": "ruin-gargoyle", "name": "Ruin Gargoyle", "level": 24, "role": "ambusher", "body": "bird", "zones": ["broken-forum", "grave-field"], "drops": ["old-bronze-clasp", "scorpion-stinger"]},
        {"id": "catacomb-guardian", "name": "Catacomb Guardian", "level": 26, "role": "elite", "body": "giant", "zones": ["broken-forum", "grave-field"], "drops": ["old-bronze-clasp", "reaver-buckle"]},
        {"id": "ash-scorpion", "name": "Ash Scorpion", "level": 22, "role": "ambusher", "body": "insect", "zones": ["dry-wash", "lower-catacombs"], "drops": ["gargoyle-stone"]},
        {"id": "tomb-beetle", "name": "Tomb Beetle", "level": 21, "role": "swarm", "body": "insect", "zones": ["dry-wash", "lower-catacombs"], "drops": ["gargoyle-stone"]},
        {"id": "ruin-jackal", "name": "Ruin Jackal", "level": 23, "role": "pack-hunter", "body": "quadruped", "zones": ["dry-wash", "lower-catacombs"], "drops": ["gargoyle-stone"]},
        {"id": "dry-hill-reaver", "name": "Dry-Hill Reaver", "level": 24, "role": "skirmisher", "body": "humanoid", "zones": ["grave-field", "colossus-labyrinth"], "drops": ["guardian-core"]},
        {"id": "reaver-champion", "name": "Reaver Champion", "level": 26, "role": "elite", "body": "humanoid", "zones": ["grave-field", "colossus-labyrinth"], "drops": ["guardian-core"]},
        {"id": "the-buried-centurion", "name": "The Buried Centurion", "level": 27, "role": "field-boss", "body": "giant", "zones": ["sealed-ossuary"], "drops": ["centurion-crested-helm", "grave-bone"]}
      ],
      "boss": {
        "id": "fuscus-the-vacant-colossus",
        "name": "Fuscus The Vacant Colossus",
        "body": "giant",
        "room": "vacant-court",
        "reward": "vacant-edge",
        "breakable": [
          {"part": "left-arm", "disables": ["fuscus-headbutt"], "drop": "fuscus-empty-mask"}
        ]
      },
      "materials": [
        {"id": "grave-bone", "name": "Grave Bone", "rarity": "common", "from": ["dust-skeleton"]},
        {"id": "old-bronze-clasp", "name": "Old Bronze Clasp", "rarity": "common", "from": ["grave-soldier"]},
        {"id": "gargoyle-stone", "name": "Gargoyle Stone", "rarity": "common", "from": ["ossuary-hound"]},
        {"id": "guardian-core", "name": "Guardian Core", "rarity": "uncommon", "from": ["stone-page"]},
        {"id": "scorpion-stinger", "name": "Ash Scorpion Stinger", "rarity": "uncommon", "from": ["ruin-gargoyle"]},
        {"id": "reaver-buckle", "name": "Reaver Buckle", "rarity": "uncommon", "from": ["catacomb-guardian"]}
      ],
      "consumables": [
        {"id": "dust-draught", "name": "Dust Draught", "rarity": "common"},
        {"id": "shock-salts", "name": "Shock Salts", "rarity": "uncommon"},
        {"id": "stoneguard-tonic", "name": "Stoneguard Tonic", "rarity": "uncommon"}
      ],
      "other_items": [
        {"id": "ossuary-tablet", "name": "Ossuary Tablet", "kind": "quest"},
        {"id": "centurion-crested-helm", "name": "Centurion Crested Helm", "kind": "trophy"},
        {"id": "fuscus-empty-mask", "name": "Fuscus Empty Mask", "kind": "trophy"}
      ],
      "gear": [
        {"id": "karluin-pick", "name": "Karluin Pick", "kind": "weapon", "type": "war-pick", "rarity": "common", "source": "shop"},
        {"id": "grave-mace", "name": "Grave Mace", "kind": "weapon", "type": "mace", "rarity": "common", "source": "shop"},
        {"id": "reaver-sabre", "name": "Reaver Sabre", "kind": "weapon", "type": "curved-sword", "rarity": "common", "source": "shop"},
        {"id": "bronze-leaf-spear", "name": "Bronze-Leaf Spear", "kind": "weapon", "type": "spear", "rarity": "common", "source": "shop"},
        {"id": "catacomb-greatsword", "name": "Catacomb Greatsword", "kind": "weapon", "type": "greatsword", "rarity": "uncommon", "source": "shop"},
        {"id": "ash-halberd", "name": "Ash Halberd", "kind": "weapon", "type": "halberd", "rarity": "uncommon", "source": "shop"},
        {"id": "ossuary-hammer", "name": "Ossuary Hammer", "kind": "weapon", "type": "hammer", "rarity": "rare", "source": "quest"},
        {"id": "vacant-edge", "name": "Vacant Edge", "kind": "weapon", "type": "greatsword", "rarity": "epic", "source": "boss-reward"},
        {"id": "dust-veil", "name": "Dust Veil", "kind": "armor", "slot": "head", "class": "cloth", "rarity": "common", "source": "shop"},
        {"id": "grave-mail", "name": "Grave Mail", "kind": "armor", "slot": "torso", "class": "mail", "rarity": "common", "source": "shop"},
        {"id": "stoneguard-vambraces", "name": "Stoneguard Vambraces", "kind": "armor", "slot": "arms", "class": "plate", "rarity": "uncommon", "source": "shop"},
        {"id": "reaver-greaves", "name": "Reaver Greaves", "kind": "armor", "slot": "legs", "class": "mail", "rarity": "uncommon", "source": "shop"},
        {"id": "ossuary-shield", "name": "Ossuary Shield", "kind": "armor", "slot": "shield", "class": "plate", "rarity": "uncommon", "source": "shop"}
      ],
      "vendors": [
        {"id": "karluin-smith", "zone": "karluin", "kind": "smith"},
        {"id": "karluin-armorer", "zone": "karluin", "kind": "armorer"},
        {"id": "karluin-general", "zone": "karluin", "kind": "general"},
        {"id": "karluin-apothecary", "zone": "karluin", "kind": "apothecary"}
      ],
      "quests": [
        {"id": "names-on-the-tablet", "name": "Names on the Tablet", "giver": "karluin", "reward": "ossuary-hammer"},
        {"id": "cores-for-the-masons", "name": "Cores for the Masons", "giver": "karluin", "reward": null},
        {"id": "sting-under-stone", "name": "Sting Under Stone", "giver": "karluin", "reward": null}
      ]
    },
    {
      "floor": 6,
      "name": "The Stone Canyons",
      "environment": "stone canyons and quarries",
      "climate": "hot by day, cold in shadow",
      "level": [25, 31],
      "zones": [
        {"id": "stachion", "name": "Stachion", "kind": "town", "inn_price": 262},
        {"id": "gosukai", "name": "Gosukai", "kind": "village", "inn_price": 262},
        {"id": "sun-quarry", "name": "Sun Quarry", "kind": "mountain"},
        {"id": "split-ravine", "name": "Split Ravine", "kind": "mountain"},
        {"id": "red-canyon", "name": "Red Canyon", "kind": "mountain"},
        {"id": "cliff-road", "name": "Cliff Road", "kind": "mountain"},
        {"id": "mason-vault", "name": "Mason Vault", "kind": "dungeon"},
        {"id": "gale-cleft", "name": "Gale Cleft", "kind": "hidden", "hidden": true},
        {"id": "pentagonal-labyrinth", "name": "Pentagonal Labyrinth", "kind": "labyrinth"},
        {"id": "cube-court", "name": "Cube Court", "kind": "boss-room"}
      ],
      "monsters": [
        {"id": "quarry-lizard", "name": "Quarry Lizard", "level": 25, "role": "skirmisher", "body": "lizard", "zones": ["sun-quarry", "red-canyon"], "drops": ["quarry-scale"]},
        {"id": "redscale-lizard", "name": "Redscale Lizard", "level": 27, "role": "bruiser", "body": "lizard", "zones": ["sun-quarry", "red-canyon"], "drops": ["quarry-scale", "redscale-plate"]},
        {"id": "stoneback-gecko", "name": "Stoneback Gecko", "level": 29, "role": "guardian", "body": "lizard", "zones": ["sun-quarry", "red-canyon"], "drops": ["quarry-scale", "vulture-quill"]},
        {"id": "cliff-vulture", "name": "Cliff Vulture", "level": 26, "role": "ambusher", "body": "bird", "zones": ["split-ravine", "cliff-road"], "drops": ["golem-chiselstone", "redscale-plate"]},
        {"id": "razor-kite", "name": "Razor Kite", "level": 28, "role": "skirmisher", "body": "bird", "zones": ["split-ravine", "cliff-road"], "drops": ["redscale-plate", "warden-joint-pin"]},
        {"id": "quarry-golem", "name": "Quarry Golem", "level": 27, "role": "bruiser", "body": "giant", "zones": ["red-canyon", "mason-vault"], "drops": ["scree-chitin", "vulture-quill"]},
        {"id": "chisel-golem", "name": "Chisel Golem", "level": 30, "role": "elite", "body": "giant", "zones": ["red-canyon", "mason-vault"], "drops": ["vulture-quill"]},
        {"id": "block-warden", "name": "Block Warden", "level": 30, "role": "elite", "body": "humanoid", "zones": ["red-canyon", "mason-vault"], "drops": ["vulture-quill"]},
        {"id": "scree-centipede", "name": "Scree Centipede", "level": 26, "role": "swarm", "body": "insect", "zones": ["cliff-road", "pentagonal-labyrinth"], "drops": ["golem-chiselstone"]},
        {"id": "canyon-bat", "name": "Canyon Bat", "level": 25, "role": "swarm", "body": "bat", "zones": ["cliff-road", "pentagonal-labyrinth"], "drops": ["golem-chiselstone"]},
        {"id": "stone-tick", "name": "Stone Tick", "level": 28, "role": "ambusher", "body": "insect", "zones": ["cliff-road", "pentagonal-labyrinth"], "drops": ["golem-chiselstone"]},
        {"id": "great-stoneback", "name": "Great Stoneback", "level": 31, "role": "field-boss", "body": "lizard", "zones": ["gale-cleft"], "drops": ["quarry-scale", "stoneback-crown-scale"]}
      ],
      "boss": {
        "id": "the-irrational-cube",
        "name": "The Irrational Cube",
        "body": "giant",
        "room": "cube-court",
        "reward": "right-angle-blade",
        "breakable": [
          {"part": "left-arm", "disables": ["cube-floor-slam"], "drop": "irrational-cornerstone"}
        ]
      },
      "materials": [
        {"id": "quarry-scale", "name": "Quarry Scale", "rarity": "common", "from": ["quarry-lizard"]},
        {"id": "redscale-plate", "name": "Redscale Plate", "rarity": "common", "from": ["redscale-lizard"]},
        {"id": "vulture-quill", "name": "Cliff Vulture Quill", "rarity": "common", "from": ["stoneback-gecko"]},
        {"id": "golem-chiselstone", "name": "Golem Chiselstone", "rarity": "uncommon", "from": ["cliff-vulture"]},
        {"id": "warden-joint-pin", "name": "Warden Joint Pin", "rarity": "uncommon", "from": ["razor-kite"]},
        {"id": "scree-chitin", "name": "Scree Chitin", "rarity": "uncommon", "from": ["quarry-golem"]}
      ],
      "consumables": [
        {"id": "quarry-draught", "name": "Quarry Draught", "rarity": "common"},
        {"id": "dust-eye-wash", "name": "Dust Eye Wash", "rarity": "uncommon"},
        {"id": "surefoot-tonic", "name": "Surefoot Tonic", "rarity": "uncommon"}
      ],
      "other_items": [
        {"id": "mason-mark", "name": "Mason Mark", "kind": "quest"},
        {"id": "stoneback-crown-scale", "name": "Stoneback Crown Scale", "kind": "trophy"},
        {"id": "irrational-cornerstone", "name": "Irrational Cornerstone", "kind": "trophy"}
      ],
      "gear": [
        {"id": "stachion-war-pick", "name": "Stachion War Pick", "kind": "weapon", "type": "war-pick", "rarity": "common", "source": "shop"},
        {"id": "quarry-maul", "name": "Quarry Maul", "kind": "weapon", "type": "hammer", "rarity": "common", "source": "shop"},
        {"id": "redscale-sabre", "name": "Redscale Sabre", "kind": "weapon", "type": "curved-sword", "rarity": "common", "source": "shop"},
        {"id": "cliff-pike", "name": "Cliff Pike", "kind": "weapon", "type": "spear", "rarity": "common", "source": "shop"},
        {"id": "mason-staff", "name": "Mason Staff", "kind": "weapon", "type": "staff", "rarity": "uncommon", "source": "shop"},
        {"id": "block-halberd", "name": "Block Halberd", "kind": "weapon", "type": "halberd", "rarity": "uncommon", "source": "shop"},
        {"id": "golem-splitter", "name": "Golem Splitter", "kind": "weapon", "type": "greataxe", "rarity": "rare", "source": "quest"},
        {"id": "right-angle-blade", "name": "Right-Angle Blade", "kind": "weapon", "type": "greatsword", "rarity": "epic", "source": "boss-reward"},
        {"id": "quarry-helm", "name": "Quarry Helm", "kind": "armor", "slot": "head", "class": "plate", "rarity": "common", "source": "shop"},
        {"id": "redscale-vest", "name": "Redscale Vest", "kind": "armor", "slot": "torso", "class": "scale", "rarity": "common", "source": "shop"},
        {"id": "mason-bracers", "name": "Mason Bracers", "kind": "armor", "slot": "arms", "class": "plate", "rarity": "uncommon", "source": "shop"},
        {"id": "cliffwalker-greaves", "name": "Cliffwalker Greaves", "kind": "armor", "slot": "legs", "class": "leather", "rarity": "uncommon", "source": "shop"},
        {"id": "block-ward-shield", "name": "Block-Ward Shield", "kind": "armor", "slot": "shield", "class": "plate", "rarity": "uncommon", "source": "shop"}
      ],
      "vendors": [
        {"id": "stachion-smith", "zone": "stachion", "kind": "smith"},
        {"id": "stachion-armorer", "zone": "stachion", "kind": "armorer"},
        {"id": "stachion-general", "zone": "stachion", "kind": "general"},
        {"id": "stachion-apothecary", "zone": "stachion", "kind": "apothecary"}
      ],
      "quests": [
        {"id": "marks-of-the-masons", "name": "Marks of the Masons", "giver": "stachion", "reward": "golem-splitter"},
        {"id": "pins-from-the-wardens", "name": "Pins from the Wardens", "giver": "stachion", "reward": null},
        {"id": "quills-on-the-cliff", "name": "Quills on the Cliff", "giver": "stachion", "reward": null}
      ]
    },
    {
      "floor": 7,
      "name": "The Warm Coast",
      "environment": "warm coast and river plain",
      "climate": "hot, humid and salt-bright",
      "level": [29, 35],
      "zones": [
        {"id": "rixio", "name": "Rixio", "kind": "town", "inn_price": 419},
        {"id": "volupta", "name": "Volupta", "kind": "town", "inn_price": 419},
        {"id": "river-levee", "name": "River Levee", "kind": "field"},
        {"id": "salt-marsh", "name": "Salt Marsh", "kind": "swamp"},
        {"id": "palm-shore", "name": "Palm Shore", "kind": "field"},
        {"id": "red-dune-estuary", "name": "Red-Dune Estuary", "kind": "field"},
        {"id": "tide-cave", "name": "Tide Cave", "kind": "cave"},
        {"id": "smugglers-cove", "name": "Smuggler's Cove", "kind": "hidden", "hidden": true},
        {"id": "wyrm-labyrinth", "name": "Wyrm Labyrinth", "kind": "labyrinth"},
        {"id": "wyrm-crucible", "name": "Wyrm Crucible", "kind": "boss-room"}
      ],
      "monsters": [
        {"id": "river-lizardman", "name": "River Lizardman", "level": 29, "role": "skirmisher", "body": "humanoid", "zones": ["river-levee", "palm-shore"], "drops": ["lizardman-scale"]},
        {"id": "lizardman-spearman", "name": "Lizardman Spearman", "level": 31, "role": "guardian", "body": "humanoid", "zones": ["river-levee", "palm-shore"], "drops": ["lizardman-scale", "shieldbearer-rivet"]},
        {"id": "lizardman-shieldbearer", "name": "Lizardman Shieldbearer", "level": 34, "role": "elite", "body": "humanoid", "zones": ["river-levee", "palm-shore"], "drops": ["lizardman-scale", "palm-ape-sinew"]},
        {"id": "shore-jackal", "name": "Shore Jackal", "level": 29, "role": "pack-hunter", "body": "quadruped", "zones": ["salt-marsh", "red-dune-estuary"], "drops": ["crocodile-tooth", "shieldbearer-rivet"]},
        {"id": "palm-ape", "name": "Palm Ape", "level": 31, "role": "bruiser", "body": "giant", "zones": ["salt-marsh", "red-dune-estuary"], "drops": ["shieldbearer-rivet", "tide-shell"]},
        {"id": "surf-turtle", "name": "Surf Turtle", "level": 32, "role": "guardian", "body": "turtle", "zones": ["salt-marsh", "red-dune-estuary"], "drops": ["red-dune-hide", "shieldbearer-rivet"]},
        {"id": "river-crocodile", "name": "River Crocodile", "level": 31, "role": "ambusher", "body": "lizard", "zones": ["palm-shore", "tide-cave"], "drops": ["palm-ape-sinew"]},
        {"id": "red-dune-monitor", "name": "Red-Dune Monitor", "level": 32, "role": "skirmisher", "body": "lizard", "zones": ["palm-shore", "tide-cave"], "drops": ["palm-ape-sinew"]},
        {"id": "mudjaw-crocodile", "name": "Mudjaw Crocodile", "level": 34, "role": "elite", "body": "lizard", "zones": ["palm-shore", "tide-cave"], "drops": ["palm-ape-sinew"]},
        {"id": "tide-crab", "name": "Tide Crab", "level": 30, "role": "fodder", "body": "turtle", "zones": ["red-dune-estuary", "wyrm-labyrinth"], "drops": ["crocodile-tooth"]},
        {"id": "razor-claw-crab", "name": "Razor-Claw Crab", "level": 33, "role": "bruiser", "body": "turtle", "zones": ["red-dune-estuary", "wyrm-labyrinth"], "drops": ["crocodile-tooth"]},
        {"id": "sunscale-crocodile", "name": "Sunscale Crocodile", "level": 35, "role": "field-boss", "body": "lizard", "zones": ["smugglers-cove"], "drops": ["palm-ape-sinew", "sunscale-jawplate"]}
      ],
      "boss": {
        "id": "aghiera-the-igneous-wyrm",
        "name": "Aghiera The Igneous Wyrm",
        "body": "bird",
        "room": "wyrm-crucible",
        "reward": "igneous-greatblade",
        "breakable": [
          {"part": "left-wing", "disables": ["aghiera-tail-hammer"], "drop": "aghiera-ember-scale"}
        ]
      },
      "materials": [
        {"id": "lizardman-scale", "name": "Lizardman Scale", "rarity": "common", "from": ["river-lizardman"]},
        {"id": "shieldbearer-rivet", "name": "Shieldbearer Rivet", "rarity": "common", "from": ["lizardman-spearman"]},
        {"id": "palm-ape-sinew", "name": "Palm Ape Sinew", "rarity": "common", "from": ["lizardman-shieldbearer"]},
        {"id": "crocodile-tooth", "name": "Crocodile Tooth", "rarity": "uncommon", "from": ["shore-jackal"]},
        {"id": "tide-shell", "name": "Tide Shell", "rarity": "uncommon", "from": ["palm-ape"]},
        {"id": "red-dune-hide", "name": "Red-Dune Hide", "rarity": "uncommon", "from": ["surf-turtle"]}
      ],
      "consumables": [
        {"id": "coast-draught", "name": "Coast Draught", "rarity": "common"},
        {"id": "salt-bite-salve", "name": "Salt-Bite Salve", "rarity": "uncommon"},
        {"id": "riverwind-tonic", "name": "Riverwind Tonic", "rarity": "uncommon"}
      ],
      "other_items": [
        {"id": "volupta-gaming-token", "name": "Volupta Gaming Token", "kind": "quest"},
        {"id": "sunscale-jawplate", "name": "Sunscale Jawplate", "kind": "trophy"},
        {"id": "aghiera-ember-scale", "name": "Aghiera Ember Scale", "kind": "trophy"}
      ],
      "gear": [
        {"id": "rixio-sabre", "name": "Rixio Sabre", "kind": "weapon", "type": "curved-sword", "rarity": "common", "source": "shop"},
        {"id": "river-pike", "name": "River Pike", "kind": "weapon", "type": "spear", "rarity": "common", "source": "shop"},
        {"id": "volupta-rapier", "name": "Volupta Rapier", "kind": "weapon", "type": "rapier", "rarity": "common", "source": "shop"},
        {"id": "tide-mace", "name": "Tide Mace", "kind": "weapon", "type": "mace", "rarity": "common", "source": "shop"},
        {"id": "crocodile-pick", "name": "Crocodile Pick", "kind": "weapon", "type": "war-pick", "rarity": "uncommon", "source": "shop"},
        {"id": "palmwood-staff", "name": "Palmwood Staff", "kind": "weapon", "type": "staff", "rarity": "uncommon", "source": "shop"},
        {"id": "estuary-halberd", "name": "Estuary Halberd", "kind": "weapon", "type": "halberd", "rarity": "rare", "source": "quest"},
        {"id": "igneous-greatblade", "name": "Igneous Greatblade", "kind": "weapon", "type": "greatsword", "rarity": "epic", "source": "boss-reward"},
        {"id": "riverguard-helm", "name": "Riverguard Helm", "kind": "armor", "slot": "head", "class": "mail", "rarity": "common", "source": "shop"},
        {"id": "lizard-scale-coat", "name": "Lizard Scale Coat", "kind": "armor", "slot": "torso", "class": "scale", "rarity": "common", "source": "shop"},
        {"id": "tide-bracers", "name": "Tide Bracers", "kind": "armor", "slot": "arms", "class": "leather", "rarity": "uncommon", "source": "shop"},
        {"id": "dune-greaves", "name": "Dune Greaves", "kind": "armor", "slot": "legs", "class": "hide", "rarity": "uncommon", "source": "shop"},
        {"id": "sunscale-shield", "name": "Sunscale Shield", "kind": "armor", "slot": "shield", "class": "plate", "rarity": "uncommon", "source": "shop"}
      ],
      "vendors": [
        {"id": "rixio-smith", "zone": "rixio", "kind": "smith"},
        {"id": "rixio-armorer", "zone": "rixio", "kind": "armorer"},
        {"id": "rixio-general", "zone": "rixio", "kind": "general"},
        {"id": "rixio-apothecary", "zone": "rixio", "kind": "apothecary"}
      ],
      "quests": [
        {"id": "tokens-on-the-water", "name": "Tokens on the Water", "giver": "rixio", "reward": "estuary-halberd"},
        {"id": "teeth-for-the-cutler", "name": "Teeth for the Cutler", "giver": "rixio", "reward": null},
        {"id": "rivets-from-the-riverguard", "name": "Rivets from the Riverguard", "giver": "rixio", "reward": null}
      ]
    },
    {
      "floor": 8,
      "name": "The Giant Trees",
      "environment": "giant trees above a flooded forest floor",
      "climate": "warm, wet and green",
      "level": [33, 39],
      "zones": [
        {"id": "frieven", "name": "Frieven", "kind": "town", "inn_price": 671},
        {"id": "sluve", "name": "Sluve", "kind": "village", "inn_price": 671},
        {"id": "canopy-road", "name": "Canopy Road", "kind": "forest"},
        {"id": "bridge-grove", "name": "Bridge Grove", "kind": "forest"},
        {"id": "flooded-roots", "name": "Flooded Roots", "kind": "water"},
        {"id": "resin-glade", "name": "Resin Glade", "kind": "forest"},
        {"id": "hollow-trunk", "name": "Hollow Trunk", "kind": "dungeon"},
        {"id": "high-nest", "name": "High Nest", "kind": "hidden", "hidden": true},
        {"id": "black-crown-tree", "name": "Black Crown Tree", "kind": "labyrinth"},
        {"id": "crown-heart", "name": "Crown Heart", "kind": "boss-room"}
      ],
      "monsters": [
        {"id": "branch-ape", "name": "Branch Ape", "level": 33, "role": "bruiser", "body": "giant", "zones": ["canopy-road", "flooded-roots"], "drops": ["ape-sinew"]},
        {"id": "red-faced-ape", "name": "Red-Faced Ape", "level": 35, "role": "skirmisher", "body": "giant", "zones": ["canopy-road", "flooded-roots"], "drops": ["ape-sinew", "ironarm-knuckle"]},
        {"id": "ironarm-ape", "name": "Ironarm Ape", "level": 38, "role": "elite", "body": "giant", "zones": ["canopy-road", "flooded-roots"], "drops": ["ape-sinew", "resin-shell"]},
        {"id": "resin-beetle", "name": "Resin Beetle", "level": 34, "role": "guardian", "body": "insect", "zones": ["bridge-grove", "resin-glade"], "drops": ["ironarm-knuckle", "mantis-blade"]},
        {"id": "saw-wing-cicada", "name": "Saw-Wing Cicada", "level": 35, "role": "swarm", "body": "insect", "zones": ["bridge-grove", "resin-glade"], "drops": ["ironarm-knuckle", "tree-serpent-scale"]},
        {"id": "bridge-mantis", "name": "Bridge Mantis", "level": 38, "role": "elite", "body": "insect", "zones": ["bridge-grove", "resin-glade"], "drops": ["canopy-feather", "ironarm-knuckle"]},
        {"id": "green-tree-serpent", "name": "Green Tree Serpent", "level": 34, "role": "ambusher", "body": "serpent", "zones": ["flooded-roots", "hollow-trunk"], "drops": ["resin-shell"]},
        {"id": "ringed-tree-serpent", "name": "Ringed Tree Serpent", "level": 36, "role": "pack-hunter", "body": "serpent", "zones": ["flooded-roots", "hollow-trunk"], "drops": ["resin-shell"]},
        {"id": "bark-viper", "name": "Bark Viper", "level": 37, "role": "ambusher", "body": "serpent", "zones": ["flooded-roots", "hollow-trunk"], "drops": ["resin-shell"]},
        {"id": "canopy-hornbill", "name": "Canopy Hornbill", "level": 33, "role": "skirmisher", "body": "bird", "zones": ["resin-glade", "black-crown-tree"], "drops": ["mantis-blade"]},
        {"id": "root-turtle", "name": "Root Turtle", "level": 36, "role": "guardian", "body": "turtle", "zones": ["resin-glade", "black-crown-tree"], "drops": ["mantis-blade"]},
        {"id": "silk-matron", "name": "Silk Matron", "level": 39, "role": "field-boss", "body": "spider", "zones": ["high-nest"], "drops": ["ironarm-knuckle", "matron-silk-bundle"]}
      ],
      "boss": {
        "id": "orun-the-canopy-king",
        "name": "Orun The Canopy King",
        "body": "giant",
        "room": "crown-heart",
        "reward": "canopy-kings-axe",
        "breakable": [
          {"part": "left-arm", "disables": ["orun-bite-crush"], "drop": "orun-crown-tooth"}
        ]
      },
      "materials": [
        {"id": "ape-sinew", "name": "Ape Sinew", "rarity": "common", "from": ["branch-ape"]},
        {"id": "ironarm-knuckle", "name": "Ironarm Knuckle", "rarity": "common", "from": ["red-faced-ape"]},
        {"id": "resin-shell", "name": "Resin Shell", "rarity": "common", "from": ["ironarm-ape"]},
        {"id": "mantis-blade", "name": "Mantis Blade", "rarity": "uncommon", "from": ["resin-beetle"]},
        {"id": "tree-serpent-scale", "name": "Tree Serpent Scale", "rarity": "uncommon", "from": ["saw-wing-cicada"]},
        {"id": "canopy-feather", "name": "Canopy Feather", "rarity": "uncommon", "from": ["bridge-mantis"]}
      ],
      "consumables": [
        {"id": "canopy-draught", "name": "Canopy Draught", "rarity": "common"},
        {"id": "venom-leaf-paste", "name": "Venom-Leaf Paste", "rarity": "uncommon"},
        {"id": "bridgewalker-tonic", "name": "Bridgewalker Tonic", "rarity": "uncommon"}
      ],
      "other_items": [
        {"id": "sluve-bridge-mark", "name": "Sluve Bridge Mark", "kind": "quest"},
        {"id": "matron-silk-bundle", "name": "Matron Silk Bundle", "kind": "trophy"},
        {"id": "orun-crown-tooth", "name": "Orun Crown Tooth", "kind": "trophy"}
      ],
      "gear": [
        {"id": "frieven-fleuret", "name": "Frieven Fleuret", "kind": "weapon", "type": "rapier", "rarity": "common", "source": "shop"},
        {"id": "branch-sabre", "name": "Branch Sabre", "kind": "weapon", "type": "curved-sword", "rarity": "common", "source": "shop"},
        {"id": "resin-mace", "name": "Resin Mace", "kind": "weapon", "type": "mace", "rarity": "common", "source": "shop"},
        {"id": "mantis-pick", "name": "Mantis Pick", "kind": "weapon", "type": "war-pick", "rarity": "common", "source": "shop"},
        {"id": "canopy-spear", "name": "Canopy Spear", "kind": "weapon", "type": "spear", "rarity": "uncommon", "source": "shop"},
        {"id": "ironarm-staff", "name": "Ironarm Staff", "kind": "weapon", "type": "staff", "rarity": "uncommon", "source": "shop"},
        {"id": "crown-halberd", "name": "Crown Halberd", "kind": "weapon", "type": "halberd", "rarity": "rare", "source": "quest"},
        {"id": "canopy-kings-axe", "name": "Canopy King's Axe", "kind": "weapon", "type": "greataxe", "rarity": "epic", "source": "boss-reward"},
        {"id": "canopy-cap", "name": "Canopy Cap", "kind": "armor", "slot": "head", "class": "leather", "rarity": "common", "source": "shop"},
        {"id": "resin-shell-vest", "name": "Resin-Shell Vest", "kind": "armor", "slot": "torso", "class": "scale", "rarity": "common", "source": "shop"},
        {"id": "ironarm-bracers", "name": "Ironarm Bracers", "kind": "armor", "slot": "arms", "class": "hide", "rarity": "uncommon", "source": "shop"},
        {"id": "bridgewalker-greaves", "name": "Bridgewalker Greaves", "kind": "armor", "slot": "legs", "class": "leather", "rarity": "uncommon", "source": "shop"},
        {"id": "barkcloak", "name": "Barkcloak", "kind": "armor", "slot": "cloak", "class": "hide", "rarity": "uncommon", "source": "shop"}
      ],
      "vendors": [
        {"id": "frieven-smith", "zone": "frieven", "kind": "smith"},
        {"id": "frieven-armorer", "zone": "frieven", "kind": "armorer"},
        {"id": "frieven-general", "zone": "frieven", "kind": "general"},
        {"id": "frieven-apothecary", "zone": "frieven", "kind": "apothecary"}
      ],
      "quests": [
        {"id": "marks-on-the-bridges", "name": "Marks on the Bridges", "giver": "frieven", "reward": "crown-halberd"},
        {"id": "blades-of-the-mantis", "name": "Blades of the Mantis", "giver": "frieven", "reward": null},
        {"id": "scales-in-the-canopy", "name": "Scales in the Canopy", "giver": "frieven", "reward": null}
      ]
    },
    {
      "floor": 9,
      "name": "The Black Highlands",
      "environment": "black-rock highlands and a dark elf castle",
      "climate": "cold, windy and overcast",
      "level": [37, 43],
      "zones": [
        {"id": "karn", "name": "Karn", "kind": "town", "inn_price": 1074},
        {"id": "veld", "name": "Veld", "kind": "village", "inn_price": 1074},
        {"id": "black-moor", "name": "Black Moor", "kind": "field"},
        {"id": "basalt-steps", "name": "Basalt Steps", "kind": "mountain"},
        {"id": "hound-fields", "name": "Hound Fields", "kind": "field"},
        {"id": "wyvern-crags", "name": "Wyvern Crags", "kind": "mountain"},
        {"id": "old-watch-fort", "name": "Old Watch Fort", "kind": "dungeon"},
        {"id": "queens-way", "name": "Queen's Way", "kind": "hidden", "hidden": true},
        {"id": "black-keep", "name": "Black Keep", "kind": "labyrinth"},
        {"id": "iron-audience", "name": "Iron Audience", "kind": "boss-room"}
      ],
      "monsters": [
        {"id": "black-hound", "name": "Black Hound", "level": 37, "role": "pack-hunter", "body": "quadruped", "zones": ["black-moor", "hound-fields"], "drops": ["black-hound-hide"]},
        {"id": "iron-jaw-hound", "name": "Iron-Jaw Hound", "level": 39, "role": "bruiser", "body": "quadruped", "zones": ["black-moor", "hound-fields"], "drops": ["black-hound-hide", "iron-jaw-fang"]},
        {"id": "castle-hound", "name": "Castle Hound", "level": 42, "role": "elite", "body": "quadruped", "zones": ["black-moor", "hound-fields"], "drops": ["black-hound-hide", "wyvern-membrane"]},
        {"id": "crag-wyvern", "name": "Crag Wyvern", "level": 39, "role": "ambusher", "body": "bird", "zones": ["basalt-steps", "wyvern-crags"], "drops": ["ash-wing-talon", "iron-jaw-fang"]},
        {"id": "ash-wing-wyvern", "name": "Ash-Wing Wyvern", "level": 41, "role": "skirmisher", "body": "bird", "zones": ["basalt-steps", "wyvern-crags"], "drops": ["dark-elf-rivet", "iron-jaw-fang"]},
        {"id": "dark-elf-soldier", "name": "Dark Elf Soldier", "level": 38, "role": "guardian", "body": "humanoid", "zones": ["hound-fields", "old-watch-fort"], "drops": ["basalt-horn", "wyvern-membrane"]},
        {"id": "dark-elf-lancer", "name": "Dark Elf Lancer", "level": 40, "role": "skirmisher", "body": "humanoid", "zones": ["hound-fields", "old-watch-fort"], "drops": ["wyvern-membrane"]},
        {"id": "dark-elf-knight", "name": "Dark Elf Knight", "level": 42, "role": "elite", "body": "humanoid", "zones": ["hound-fields", "old-watch-fort"], "drops": ["wyvern-membrane"]},
        {"id": "basalt-ram", "name": "Basalt Ram", "level": 38, "role": "bruiser", "body": "ox", "zones": ["wyvern-crags", "black-keep"], "drops": ["ash-wing-talon"]},
        {"id": "blackrock-crawler", "name": "Blackrock Crawler", "level": 37, "role": "swarm", "body": "insect", "zones": ["wyvern-crags", "black-keep"], "drops": ["ash-wing-talon"]},
        {"id": "ridge-vulture", "name": "Ridge Vulture", "level": 40, "role": "ambusher", "body": "bird", "zones": ["wyvern-crags", "black-keep"], "drops": ["ash-wing-talon"]},
        {"id": "blackfang-wyvern", "name": "Blackfang Wyvern", "level": 43, "role": "field-boss", "body": "bird", "zones": ["queens-way"], "drops": ["blackfang-keelbone", "iron-jaw-fang"]}
      ],
      "boss": {
        "id": "varang-the-black-wyvern",
        "name": "Varang The Black Wyvern",
        "body": "bird",
        "room": "iron-audience",
        "reward": "wyvern-blackblade",
        "breakable": [
          {"part": "left-wing", "disables": ["varang-crag-drop"], "drop": "varang-wing-spur"}
        ]
      },
      "materials": [
        {"id": "black-hound-hide", "name": "Black Hound Hide", "rarity": "common", "from": ["black-hound"]},
        {"id": "iron-jaw-fang", "name": "Iron-Jaw Fang", "rarity": "common", "from": ["iron-jaw-hound"]},
        {"id": "wyvern-membrane", "name": "Wyvern Membrane", "rarity": "common", "from": ["castle-hound"]},
        {"id": "ash-wing-talon", "name": "Ash-Wing Talon", "rarity": "uncommon", "from": ["crag-wyvern"]},
        {"id": "dark-elf-rivet", "name": "Dark Elf Rivet", "rarity": "uncommon", "from": ["ash-wing-wyvern"]},
        {"id": "basalt-horn", "name": "Basalt Horn", "rarity": "uncommon", "from": ["dark-elf-soldier"]}
      ],
      "consumables": [
        {"id": "highland-draught-nine", "name": "Blackland Draught", "rarity": "common"},
        {"id": "wyvern-burn-salve", "name": "Wyvern Burn Salve", "rarity": "uncommon"},
        {"id": "ridge-tonic", "name": "Ridge Tonic", "rarity": "uncommon"}
      ],
      "other_items": [
        {"id": "queens-road-seal", "name": "Queen's Road Seal", "kind": "quest"},
        {"id": "blackfang-keelbone", "name": "Blackfang Keelbone", "kind": "trophy"},
        {"id": "varang-wing-spur", "name": "Varang Wing Spur", "kind": "trophy"}
      ],
      "gear": [
        {"id": "karn-greatsword", "name": "Karn Greatsword", "kind": "weapon", "type": "greatsword", "rarity": "common", "source": "shop"},
        {"id": "blackland-pick", "name": "Blackland Pick", "kind": "weapon", "type": "war-pick", "rarity": "common", "source": "shop"},
        {"id": "dark-elf-rapier", "name": "Dark Elf Rapier", "kind": "weapon", "type": "rapier", "rarity": "common", "source": "shop"},
        {"id": "castle-halberd", "name": "Castle Halberd", "kind": "weapon", "type": "halberd", "rarity": "common", "source": "shop"},
        {"id": "hound-mace", "name": "Hound Mace", "kind": "weapon", "type": "mace", "rarity": "uncommon", "source": "shop"},
        {"id": "basalt-axe", "name": "Basalt Axe", "kind": "weapon", "type": "greataxe", "rarity": "uncommon", "source": "shop"},
        {"id": "ridge-spear", "name": "Ridge Spear", "kind": "weapon", "type": "spear", "rarity": "rare", "source": "quest"},
        {"id": "wyvern-blackblade", "name": "Wyvern Blackblade", "kind": "weapon", "type": "greatsword", "rarity": "epic", "source": "boss-reward"},
        {"id": "black-iron-coif", "name": "Black-Iron Coif", "kind": "armor", "slot": "head", "class": "mail", "rarity": "common", "source": "shop"},
        {"id": "dark-elf-cuirass", "name": "Dark Elf Cuirass", "kind": "armor", "slot": "torso", "class": "plate", "rarity": "common", "source": "shop"},
        {"id": "ridge-vambraces", "name": "Ridge Vambraces", "kind": "armor", "slot": "arms", "class": "plate", "rarity": "uncommon", "source": "shop"},
        {"id": "houndskin-greaves", "name": "Houndskin Greaves", "kind": "armor", "slot": "legs", "class": "hide", "rarity": "uncommon", "source": "shop"},
        {"id": "queens-road-cloak", "name": "Queen's Road Cloak", "kind": "armor", "slot": "cloak", "class": "leather", "rarity": "uncommon", "source": "shop"}
      ],
      "vendors": [
        {"id": "karn-smith", "zone": "karn", "kind": "smith"},
        {"id": "karn-armorer", "zone": "karn", "kind": "armorer"},
        {"id": "karn-general", "zone": "karn", "kind": "general"},
        {"id": "karn-apothecary", "zone": "karn", "kind": "apothecary"}
      ],
      "quests": [
        {"id": "seals-on-the-old-road", "name": "Seals on the Old Road", "giver": "karn", "reward": "ridge-spear"},
        {"id": "talons-over-the-crags", "name": "Talons over the Crags", "giver": "karn", "reward": null},
        {"id": "rivets-from-the-knights", "name": "Rivets from the Knights", "giver": "karn", "reward": null}
      ]
    },
    {
      "floor": 10,
      "name": "The Thousand Serpents",
      "environment": "eastern hills and a serpent castle",
      "climate": "cool, clear and breezy",
      "level": [41, 48],
      "zones": [
        {"id": "sazanka", "name": "Sazanka", "kind": "town", "inn_price": 1718},
        {"id": "kuroe", "name": "Kuroe", "kind": "village", "inn_price": 1718},
        {"id": "bamboo-hills", "name": "Bamboo Hills", "kind": "forest"},
        {"id": "stone-terraces", "name": "Stone Terraces", "kind": "field"},
        {"id": "serpent-road", "name": "Serpent Road", "kind": "mountain"},
        {"id": "red-gate-pass", "name": "Red Gate Pass", "kind": "mountain"},
        {"id": "ronin-shrine", "name": "Ronin Shrine", "kind": "dungeon"},
        {"id": "hidden-forge", "name": "Hidden Forge", "kind": "hidden", "hidden": true},
        {"id": "thousand-snake-castle", "name": "Thousand Snake Castle", "kind": "labyrinth"},
        {"id": "serpent-banner-hall", "name": "Serpent Banner Hall", "kind": "boss-room"}
      ],
      "monsters": [
        {"id": "green-scale-snakefolk", "name": "Green-Scale Snakefolk", "level": 41, "role": "skirmisher", "body": "humanoid", "zones": ["bamboo-hills", "serpent-road"], "drops": ["green-scale-plate"]},
        {"id": "snakefolk-spearman", "name": "Snakefolk Spearman", "level": 43, "role": "guardian", "body": "humanoid", "zones": ["bamboo-hills", "serpent-road"], "drops": ["green-scale-plate", "white-coil-fang"]},
        {"id": "white-coil-sentinel", "name": "White-Coil Sentinel", "level": 47, "role": "elite", "body": "humanoid", "zones": ["bamboo-hills", "serpent-road"], "drops": ["castle-rivet", "green-scale-plate"]},
        {"id": "castle-ashigaru", "name": "Castle Ashigaru", "level": 42, "role": "guardian", "body": "humanoid", "zones": ["stone-terraces", "red-gate-pass"], "drops": ["samurai-mask-shard", "white-coil-fang"]},
        {"id": "serpent-castle-duelist", "name": "Serpent Castle Duelist", "level": 45, "role": "skirmisher", "body": "humanoid", "zones": ["stone-terraces", "red-gate-pass"], "drops": ["bamboo-viper-venom", "white-coil-fang"]},
        {"id": "iron-mask-samurai", "name": "Iron-Mask Samurai", "level": 47, "role": "elite", "body": "humanoid", "zones": ["stone-terraces", "red-gate-pass"], "drops": ["razorback-tusk", "white-coil-fang"]},
        {"id": "bamboo-viper", "name": "Bamboo Viper", "level": 41, "role": "ambusher", "body": "serpent", "zones": ["serpent-road", "ronin-shrine"], "drops": ["castle-rivet"]},
        {"id": "red-ring-serpent", "name": "Red-Ring Serpent", "level": 44, "role": "pack-hunter", "body": "serpent", "zones": ["serpent-road", "ronin-shrine"], "drops": ["castle-rivet"]},
        {"id": "castle-constrictor", "name": "Castle Constrictor", "level": 46, "role": "bruiser", "body": "serpent", "zones": ["serpent-road", "ronin-shrine"], "drops": ["castle-rivet"]},
        {"id": "hill-boar", "name": "Hill Boar", "level": 42, "role": "bruiser", "body": "tusker", "zones": ["red-gate-pass", "thousand-snake-castle"], "drops": ["samurai-mask-shard"]},
        {"id": "razorback-boar", "name": "Razorback Boar", "level": 45, "role": "bruiser", "body": "tusker", "zones": ["red-gate-pass", "thousand-snake-castle"], "drops": ["samurai-mask-shard"]},
        {"id": "white-coil-general", "name": "White-Coil General", "level": 48, "role": "field-boss", "body": "humanoid", "zones": ["hidden-forge"], "drops": ["green-scale-plate", "white-coil-crest"]}
      ],
      "boss": {
        "id": "kagachi-the-samurai-lord",
        "name": "Kagachi The Samurai Lord",
        "body": "humanoid",
        "room": "serpent-banner-hall",
        "reward": "kagachi-katana",
        "breakable": [
          {"part": "right-arm", "disables": ["kagachi-hilt-crush"], "drop": "kagachi-serpent-crest"}
        ]
      },
      "materials": [
        {"id": "green-scale-plate", "name": "Green-Scale Plate", "rarity": "common", "from": ["green-scale-snakefolk"]},
        {"id": "white-coil-fang", "name": "White-Coil Fang", "rarity": "common", "from": ["snakefolk-spearman"]},
        {"id": "castle-rivet", "name": "Castle Rivet", "rarity": "common", "from": ["white-coil-sentinel"]},
        {"id": "samurai-mask-shard", "name": "Samurai Mask Shard", "rarity": "uncommon", "from": ["castle-ashigaru"]},
        {"id": "bamboo-viper-venom", "name": "Bamboo Viper Venom", "rarity": "uncommon", "from": ["serpent-castle-duelist"]},
        {"id": "razorback-tusk", "name": "Razorback Tusk", "rarity": "uncommon", "from": ["iron-mask-samurai"]}
      ],
      "consumables": [
        {"id": "eastern-draught", "name": "Eastern Draught", "rarity": "common"},
        {"id": "viper-antidote", "name": "Viper Antidote", "rarity": "uncommon"},
        {"id": "steady-hand-tonic", "name": "Steady-Hand Tonic", "rarity": "uncommon"}
      ],
      "other_items": [
        {"id": "forge-seal", "name": "Hidden Forge Seal", "kind": "quest"},
        {"id": "white-coil-crest", "name": "White-Coil Crest", "kind": "trophy"},
        {"id": "kagachi-serpent-crest", "name": "Kagachi Serpent Crest", "kind": "trophy"}
      ],
      "gear": [
        {"id": "sazanka-rapier", "name": "Sazanka Rapier", "kind": "weapon", "type": "rapier", "rarity": "common", "source": "shop"},
        {"id": "kuroe-spear", "name": "Kuroe Spear", "kind": "weapon", "type": "spear", "rarity": "common", "source": "shop"},
        {"id": "serpent-guard-mace", "name": "Serpent-Guard Mace", "kind": "weapon", "type": "mace", "rarity": "common", "source": "shop"},
        {"id": "red-gate-halberd", "name": "Red-Gate Halberd", "kind": "weapon", "type": "halberd", "rarity": "common", "source": "shop"},
        {"id": "hidden-forge-katana", "name": "Hidden Forge Katana", "kind": "weapon", "type": "katana", "rarity": "uncommon", "source": "shop"},
        {"id": "iron-mask-katana", "name": "Iron-Mask Katana", "kind": "weapon", "type": "katana", "rarity": "uncommon", "source": "shop"},
        {"id": "white-coil-nodachi", "name": "White-Coil Nodachi", "kind": "weapon", "type": "greatsword", "rarity": "rare", "source": "quest"},
        {"id": "kagachi-katana", "name": "Kagachi Katana", "kind": "weapon", "type": "katana", "rarity": "epic", "source": "boss-reward"},
        {"id": "sazanka-headguard", "name": "Sazanka Headguard", "kind": "armor", "slot": "head", "class": "plate", "rarity": "common", "source": "shop"},
        {"id": "serpent-scale-do", "name": "Serpent Scale Do", "kind": "armor", "slot": "torso", "class": "scale", "rarity": "common", "source": "shop"},
        {"id": "castle-kote", "name": "Castle Kote", "kind": "armor", "slot": "arms", "class": "plate", "rarity": "uncommon", "source": "shop"},
        {"id": "hill-traveler-greaves", "name": "Hill Traveler Greaves", "kind": "armor", "slot": "legs", "class": "leather", "rarity": "uncommon", "source": "shop"},
        {"id": "white-coil-cloak", "name": "White-Coil Cloak", "kind": "armor", "slot": "cloak", "class": "leather", "rarity": "uncommon", "source": "shop"}
      ],
      "vendors": [
        {"id": "sazanka-smith", "zone": "sazanka", "kind": "smith"},
        {"id": "sazanka-armorer", "zone": "sazanka", "kind": "armorer"},
        {"id": "sazanka-general", "zone": "sazanka", "kind": "general"},
        {"id": "sazanka-apothecary", "zone": "sazanka", "kind": "apothecary"}
      ],
      "quests": [
        {"id": "seal-of-the-hidden-forge", "name": "Seal of the Hidden Forge", "giver": "sazanka", "reward": "white-coil-nodachi"},
        {"id": "venom-under-bamboo", "name": "Venom under Bamboo", "giver": "sazanka", "reward": null},
        {"id": "fragments-of-the-mask", "name": "Fragments of the Mask", "giver": "sazanka", "reward": null}
      ]
    }
  ]
}
```

## 6. What to write

Parts, in this order. One part per message is fine.

### `shared-rules`

The game's vocabulary of people. Not tied to a floor.

| Card | How many | Notes |
|---|---|---|
| `scale` | 13 | one each for: skill proficiency (Untrained · I Novice · II Journeyman · III Adept · IV Expert · V Master: write this one exactly so), belief confidence, belief age, warmth, trust, respect, stress, health between fights, fatigue, a chance of success, home comfort, a habit, armor protection |
| `condition` | 24 to 32 | fed states (`well-fed` with grades, `peckish`, `hungry`), one per savour, `alert`, `jittery`, `tipsy`, `drunk`, `hungover`, `craving`, `grieving`, `homesick`, `in-good-spirits`, `worn-down`, `broken-nerve`, `clean-and-rested`, `slept-well`, `slept-badly`, `slept-rough`, `food-poisoned`, and what else your dishes, drinks and pastimes leave |
| `habit` | 3 | `alcohol`, `caffeine`, `dice` |
| `trait` | 70 to 90 | 7 temperament axes; 16 to 20 gifts; 14 to 18 flaws; 5 to 7 fears; one aptitude per weapon type in §5 and one per skill; 8 knacks (riposte, parry, feint, charge, aimed blow, guard, dodge, first strike); 4 appetite and keeping traits; 14 to 18 lifestyle traits |
| `background` | 14 to 18 | lives a player in Japan might have had: middle-schooler, high-schooler, university student, office worker, shopkeeper, tradesman, cook, nurse, teacher, athlete, kendo club, programmer, hardcore gamer, farmer's child, retired… |
| `pastime` | 12 to 16 | fishing, a meal out, an evening's drinking, a bath, a nap in the grass, sparring, dice, a walk to a view, reading, eating together, an evening in, tending a plot, and a few more in the same plain register |

### `shared-larder`

What belongs to no floor.

| Card | How many | Notes |
|---|---|---|
| `ingredient` | 14 to 20 | the grocer's **staples** only (`from.how` = `shop`, `from.id` = null): flour, salt, butter, eggs, milk, cream, rice, sugar, honey, oil, vinegar, dried beans, onions, coffee beans, tea leaf, hops, barley, yeast… |
| `dish` | 10 to 14 | plain fare and the dishes anyone anywhere can make: black bread, porridge, rice balls, boiled eggs, a plain stew, skewers, toast with something, and four or five attempts at the food of home that need only staples |
| `drink` | 10 to 14 | water with lemon, milk, fruit juice, green tea, black tea, coffee, milk coffee, small beer, a plain ale, a plain cider, a plain table wine, a plain herbal draught recipe |
| `furnishing` | 16 to 22 | at least one of each furnishing kind, most kinds in a plain and a fine version |
| `recipe` | 30 to 40 | the five parts (one recipe each, plus a better one for `haft` and `fittings`); every furnishing above; nothing that needs a key |
| `book` | 6 | one primer per craft sold everywhere (smithing, tailoring, carpentry, cooking, mixing), each teaching the plain shared recipes of its craft, and one book of facts about housekeeping |
| `feast-day` | 4 to 6 | the game began on 6 November; days count from there (day 0). Midwinter, the turn of the year, the first day of spring, midsummer, a harvest day |

### `shared-cast`

| Card | How many | Notes |
|---|---|---|
| `cast-member` | 22 to 28 | **Core** (`"tier": "core"`), fourteen: Kirito, Asuna, Klein, Agil, Argo, Diavel, Kibaou, Lind, Coper, Lisbeth, Silica, Sachi, Nishida, Sasha. **Extended** (`"tier": "extended"`): Mito, Nezha, Keita, Tetsuo, Sasamaru, Ducker, Thinker, Yulier, Kuradeel, Godfree, Schmitt, Yolko, Caynz, Griselda, Grimlock, Rosalia, and Klein's five friends if you can name them. Leave out Heathcliff and anyone whose role is murder |

Rules for the cast: an ordinary person has 20 points; a cast member has 30, and Kirito
and Asuna 40. Traits must be ones you defined in `shared-rules`, and the sheet must add
up (levels cost 1, 3, 6, 10, 15 times the weight; flaws and fears refund, to at most a
third of the budget). Use what the source establishes: weapon, age where given,
temperament, who logged in with whom. Do not give anyone knowledge of the game in
advance: nobody has any. Where the source is silent, choose plainly and list the field
in `guessed`.

### `floor-01` to `floor-10`

Floor 1 is written in full, like the others. Nothing of this exists on any floor yet.

| Card | How many per floor | Notes |
|---|---|---|
| `floor-life` | exactly 1 | weather, market day, tempering keys |
| `material` | one for **every** poor, common or uncommon material of the floor in §5 | its stock and worth. Give a floor at least four of the five stocks between them; if its drops cannot, say which stock is scarce there in `floor-life.scarce` |
| `key` | 7 to 9 | include every `rare` or `epic` material of the floor in §5 (reuse its id), every boss `breakable` drop in §5, one from the field boss or an elite, one from the named fish, one found in the hidden place. At least four with a harvest condition |
| `ingredient` | 9 to 13 | meat from three or four creature families (`from.how` = `drop`), five or six foraged things from wild zones (`forage`), two baits |
| `fish` | 11 to 14 | 2 poor, 4 or 5 common, 3 or 4 uncommon, 2 rare, and 1 or 2 named (`epic`) |
| `water` | 3 or 4 | in zones of §5; exactly one hidden; each large one with a named fish |
| `dish` | 11 to 14 | the two or three house dishes; fish dishes at three levels; a dish for each meat; a soup or broth; something sweet; one feast dish for twelve that asks for a named fish or a boss's meat; one attempt at the food of home using this floor's things |
| `drink` | 5 to 8 | the house drinks; one or two the floor is known for; a healing draught and a strong draught for this floor's levels; something for those who do not drink |
| `town` | one for each town and village of the floor in §5 | its tavern, what the tavern is known for, whether it has a bathhouse, a brewhouse, a market day |
| `gear` | 7 to 10 | **new** made things no shop sells: 5 to 7 rare, 1 or 2 epic, across at least three crafts and four weapon types or armor slots |
| `tool` | 2 or 3 | fishing rods in rising tiers; the best asks for a key |
| `recipe` | 24 to 32 | **plain**: at least ten that make existing shop `gear` of this floor from §5 (by id), plus this floor's better haft or fittings if any; **rare**: one for each new rare `gear` and `tool`; **epic**: one for each new epic `gear`; plus two or three pieces of furniture in the floor's materials and style |
| `book` | 8 to 10 | 2 or 3 shop books (plain recipes; the floor's dishes; the floor's drinks); 1 quest book; 3 or 4 chest books holding the rare recipes between them; 1 boss book holding the epic ones; 1 book of facts (the floor's fish, or its forage) |
| `chest` | 6 to 8 | in the dungeon, hidden, cave and labyrinth zones of §5; every chest book and at least two keys are in some chest |
| `dwelling` | 9 to 12 | 6 to 8 let rooms, 2 or 3 leases, at most 1 deed; at least one with a `bath`, one with a `forge`, one with a `kitchen` and `cellar`, one with a `shopfront`; one nearly free and poor, for those with nothing |
| `vista` | 1 or 2 | a place worth walking to |
| `errand` | 2 or 3 | small quests whose reward is a quest book, a staple found nowhere else (the cream of Floor 1), or a key |

### What makes a card good

The last pack written for this game was correct and dull: 108 of 122 creatures shared
one sentence with the nouns changed. That will be rejected here.

- **A description is true of one card.** If a sentence would still be true with another
  card's name in it, it is not a description. "A hearty stew popular on Floor 3" fails.
  "Venison and chestnut, thickened with the acorn flour the forest elves grind" passes.
  The checker compares every text field against every other and refuses near-copies.
- **A floor tastes of itself.** The canal floor eats eel, crab and river rice; the dry
  ruins eat flatbread, lentils and goat, and drink date wine; the giant trees eat nuts,
  grubs, fruit and tree-ape. Nothing appears on two floors unless trade explains it.
- **Keys cost something.** Read the creature's body plan and its role in §5 before
  writing a harvest condition. Sparing the head of a thing that bites is a cost.
  Severing the tail of a thing that never turns its back is a cost. "Intact body" on a
  creature killed by wounding its body is impossible: do not write it.
- **The economy closes.** Every key is asked for by at least one recipe. Every recipe
  is in exactly one book. Every book has a source. Every chest book is in a chest.
  Every ingredient is in at least one dish; every fish in at least one water and
  (except the poorest) one dish. Every rare `gear` has exactly one recipe.
- **Crafts need each other.** On every floor, some smith's recipes need a carpenter's
  `haft` or a tailor's `grip`; some tailor's need `fittings`; a brewer needs a `cask`.
- **Places are choices.** Each dwelling has a reason to want it and a reason not to:
  the bath and the long walk; the forge and the noise; the view and the stairs; cheap
  and cold. Two rooms that differ only in rent are one room.
- **Traits make people different in what they do**, not only in numbers. A fear keeps
  someone out of a kind of place. A lifestyle trait is earned by a thing they did.
  Every trait's `describe` says what it is like to be that person, in one sentence.
- **Books have titles someone would give a book**: "Kobold Ironwork", "Lake and Pan",
  "The Cellarman's Hand", "A Forester's Table". Not "Floor 3 Smithing Recipes".
- **Named fish are legends.** A name, a water, what anglers say about it.

## 7. Output format

- Write **one JSON object per part**, in a fenced `json` block:
  `{"part": "<name>", "cards": [ ... ]}`. Order: `shared-rules`, `shared-larder`,
  `shared-cast`, then `floor-01` to `floor-10`. If a part is too long for one message,
  stop at the end of a card, close the JSON properly, and continue in the next message
  with a **new object with the same `part`** and the remaining cards.
- Every card is an object with `"card": "<kind>"` and exactly the fields of that kind.
  **Every field is required**; where a shape allows `null` or a list, write `null` or
  `[]`. No comments, no trailing commas, no extra fields, no `...`.
- **Ids** are lowercase words joined by hyphens, unique within their kind across the
  whole pack and against §5. Refer to things only by id.
- After each part, outside the JSON, add one line counting cards by kind. Nothing else:
  no commentary, no design notes.
- Before sending a part, check: every id you refer to is defined in this part, an
  earlier part, or §5; every number is on its scale; every list in §3 is used exactly;
  the tier rule holds for every recipe; a catch table's weights add to 1000 and a
  weather table's too; every cast sheet adds up to its budget.

### Shapes

Written as types for precision; your output is JSON. `A | B` means one of; `T[]` a
list; `T | null` may be null. Comments are notes to you, not part of the output.

```ts
type Modifier = { stat: string /* a person stat from §3 */, kind: "flat" | "scale", amount: number, per_level: boolean /* multiply by the trait's level or the condition's grade */ };
type Source   = { how: "drop" | "forage" | "shop" | "fish" | "find" | "boss-part" | "quest" | "chest", id: string | null /* creature, zone, vendor, water, boss, errand or chest id; null for shop staples */ };
type Fuel     = { stock: string, amount: number };
type Need     = { id: string, qty: number };

// ---- shared-rules
type Scale = { card: "scale", id: string, quantity: string /* what it measures, in a few words */, describe: string,
               below: string /* the word under the first rung */, rungs: { at: number, rank: string | null /* "I".."V" where the scale has ranks */, word: string }[] };
type Condition = { card: "condition", id: string, name: string, slot: string | null, describe: string, lasts_minutes: number,
                   graded: boolean /* true if its strength follows the grade of what caused it */, modifiers: Modifier[],
                   in_a_fight: string | null /* one sentence on what it does to someone who fights in this state; null if nothing */,
                   then: string | null /* condition id it becomes when it ends */ };
type Habit = { card: "habit", id: string, name: string, describe: string, gain_per_use: number /* 0-1000 scale */, fade_per_day: number,
               tolerance_at: number, dependence_at: number, without: string /* condition id when dependent and going without */, dry_days_to_clear: number };
type Trait = { card: "trait", id: string, family: "temperament" | "gift" | "flaw" | "fear" | "aptitude" | "knack" | "appetite" | "keeping" | "lifestyle",
               name: string /* for a temperament axis: the axis, e.g. "boldness" */,
               low: string[] | null /* temperament only: five names for the low end, I to V, e.g. ["Wary","Cautious","Timid","Fearful","Craven"] or the same word five times */,
               levels: string[] /* five names, I to V; the same word five times if the level is only a numeral; one name if the trait has no levels */,
               weight: number /* 0 for temperament and lifestyle */, describe: string, modifiers: Modifier[],
               opposite: string | null /* trait id it cannot be held with */,
               about: string | null /* aptitude: a weapon type or skill id; knack: the technique in words; fear: what is feared */,
               earned_by: string | null /* lifestyle only: what a person must have done, in one plain sentence with a number in it */ };
type Background = { card: "background", id: string, name: string, age_min: number, age_max: number, cost: number /* points, 0-6 */,
                    grants: { trait: string, level: number }[], comfort_foods: string[] /* two to four, in words: "curry rice" */,
                    first_line: string /* how a biography opens, with {age} in it: "a {age}-year-old second-year from a kendo club" */ };
type Pastime = { card: "pastime", id: string, name: string, describe: string, needs: string | null /* a dwelling feature, "water", "tavern", "vista", "partner", or null */,
                 fee: number, eases_per_hour: number, leaves: string | null /* condition id */, company: "alone" | "together" | "either",
                 liked_by: { trait: string, amount: number /* permille more enjoyed per level */ }[], also_gives: string | null };

// ---- larder (shared and per floor)
type Ingredient = { card: "ingredient", id: string, name: string, floor: number | null, rarity: string, group: string /* food group */,
                    from: Source, price: number, raw_risk: string | null /* condition id if eating it raw can go wrong */, describe: string };
type Fish = { card: "fish", id: string, name: string, floor: number, rarity: string, describe: string, price: number,
              named: boolean, strength: number | null /* named only */, lore: string | null /* named only: what anglers say */ };
type Water = { card: "water", id: string, name: string, floor: number, zone: string, hidden: boolean, describe: string, stock_per_day: number /* 20-200 */,
               named_fish: string | null,
               catch: { fish: string, weight: number, min_proficiency: number, hours: [number, number] | null /* 0-23, from-to */, weather: string | null, bait: string | null /* ingredient id of group bait */ }[] };
type Dish = { card: "dish", id: string, name: string, floor: number | null, rarity: string, savour: string, describe: string,
              station: "kitchen" | "campfire", difficulty: number, minutes: number, servings: number,
              ingredients: { id: string | null /* a fish, ingredient or key id */, group: string | null /* or any of a food group */, qty: number }[],
              price: number | null /* what a tavern charges, if a tavern serves it */, home_food: string | null /* the dish of home it is an attempt at, if any */ };
type Drink = { card: "drink", id: string, name: string, floor: number | null, rarity: string, kind: "soft" | "stimulant" | "ale" | "cider" | "wine" | "mead" | "spirit" | "draught",
               strength: number, heals: number | null /* draughts only */, describe: string, price: number,
               station: "kitchen" | "still" | "cellar", difficulty: number, batch_days: number /* 0 for what is made at once */, ages: boolean /* gains a grade if left */,
               ingredients: { id: string | null, group: string | null, qty: number }[], needs_cask: boolean };
type FeastDay = { card: "feast-day", id: string, name: string, day_of_year: number /* 0 = 6 November */, describe: string, served: string /* a dish or drink id from shared-larder */ };

// ---- making
type Material = { card: "material", id: string /* an existing bulk material id from §5 */, floor: number, stock: string, worth: number };
type Key = { card: "key", id: string /* existing id if §5 has it, else new */, name: string, floor: number, rarity: "rare" | "epic", describe: string,
             from: Source, harvest: { part: string, state: string } | null, chance: number, wanted_for: string[] /* recipe ids; at least one */ };
type Gear = { card: "gear", id: string, name: string, floor: number, rarity: "rare" | "epic", describe: string,
              weapon: { type: string /* weapon type id from §5 */, power: number /* shop weapons are floor+1; rare +1; epic +2 */, channel: "slash" | "pierce" | "blunt", accuracy: number /* -10..10 */, penetration: number /* 0-1000 */, durability: number, encumbrance: number /* 0-12 */ } | null,
              armor: { slot: "head" | "torso" | "arms" | "legs", class: "cloth" | "leather" | "mail" | "scale" | "plate", protection: { slash: number, pierce: number, blunt: number, fire: number } /* 0-12 */, coverage: number /* permille */, encumbrance: number, durability: number } | null
              /* exactly one of weapon and armor is not null */ };
type Tool = { card: "tool", id: string, name: string, floor: number, rarity: string, kind: "rod", grade_shift: number /* 0-2 */, opens: string[] /* fish ids only this rod can hold, if any */, describe: string };
type Furnishing = { card: "furnishing", id: string, name: string, floor: number | null, kind: string, comfort: number, describe: string };
type Recipe = { card: "recipe", id: string, craft: string, station: string, tier: string /* rarity of what it makes */,
                makes: string /* a gear, tool or furnishing id of this pack, a part id, or an existing weapon or armor id from §5 */, makes_qty: number,
                difficulty: number, minutes: number, fuel: Fuel[], parts: Need[], keys: Need[], book: string /* the one book that teaches it */ };
type Book = { card: "book", id: string, title: string, floor: number | null, craft: string | null /* null for a book of facts */, describe: string,
              teaches: string[] /* recipe, dish or drink ids */, facts: string[] /* for a book of facts: five to ten true sentences about this floor a reader learns */,
              min_proficiency: number, source: Source, copies: number | null, price: number | null };
type Chest = { card: "chest", id: string, floor: number, zone: string, describe: string /* where it is and why nobody has found it */, searching_min: number,
               loot: { book: string | null, key: string | null, gear: string | null, col: number } };

// ---- places
type FloorLife = { card: "floor-life", floor: number, weather: { kind: string, weight: number }[], weather_note: string /* what the weather is like here, one sentence */,
                   scarce: string | null /* a stock this floor is short of */, tempering_keys: string[] /* two or three key ids of this floor that tempering from +4 may ask for */ };
type Town = { card: "town", zone: string, tavern: string /* its name */, describe: string, house_dish: string, house_drink: string,
              bathhouse_fee: number | null, has_brewhouse: boolean, kitchen_fee: number /* per hour */, market_day: number | null /* 0-6 */, grocer_lacks: string[] /* staples this town's grocer never has */ };
type Dwelling = { card: "dwelling", id: string, name: string, floor: number, zone: string, rung: "let-room" | "lease" | "deed", rent_weekly: number | null, price: number | null,
                  beds: number, comfort: number, features: string[], furnish_slots: number, describe: string, drawback: string /* the reason not to take it */ };
type Vista = { card: "vista", id: string, name: string, floor: number, zone: string, describe: string, best_at: string /* an hour or a weather */ };
type Errand = { card: "errand", id: string, name: string, floor: number, giver: string /* zone id */, summary: string, needs: Need[] /* ingredient, fish, material or key ids */,
                reward: { book: string | null, ingredient: string | null, key: string | null, col: number } };

// ---- the cast
type CastMember = { card: "cast-member", id: string, tier: "core" | "extended", handle: string /* what they are called in the game */, real_name: string | null,
                    age: number, background: string, budget: number /* 30, or 40 for Kirito and Asuna */,
                    temperament: { axis: string /* a temperament trait id */, end: "low" | "high", level: number }[],
                    traits: { trait: string, level: number }[], weapon: string /* weapon type id */, comfort_food: string,
                    friends: string[] /* cast ids of people they logged in with or already know */, starts: string /* state on day one, one sentence */,
                    guessed: string[] /* names of fields the source does not settle */ };
```

### Example

A small slice that passes the check: a few `shared-rules` cards and a slice of Floor 2.
It shows the shapes and the level of detail, not the quantity. Its cards are not in the
game: if you want any of them, write them yourself in full.

```json
{"part": "shared-rules", "cards": [
  {"card": "scale", "id": "stress", "quantity": "how much someone is carrying", "describe": "What fear, loss and bad nights have piled up. It fades by the day and faster with rest, food and company.", "below": "calm",
   "rungs": [{"at": 20, "rank": null, "word": "uneasy"}, {"at": 60, "rank": null, "word": "shaken"}, {"at": 80, "rank": null, "word": "worn down"}, {"at": 100, "rank": null, "word": "broken"}]},
  {"card": "condition", "id": "clean-and-rested", "name": "Clean and rested", "slot": "mood", "describe": "An hour in hot water has taken the road off. Small things bother them less for the rest of the day.", "lasts_minutes": 480, "graded": false,
   "modifiers": [{"stat": "stress-fade", "kind": "scale", "amount": 150, "per_level": false}, {"stat": "warmth-gain", "kind": "scale", "amount": 50, "per_level": false}], "in_a_fight": null, "then": null},
  {"card": "trait", "id": "afraid-of-deep-water", "family": "fear", "name": "Afraid of deep water", "low": null, "levels": ["Afraid of deep water", "Afraid of deep water", "Afraid of deep water", "Afraid of deep water", "Afraid of deep water"],
   "weight": -1, "describe": "Will fish a stream from the bank all day and will not set foot in a boat.", "modifiers": [{"stat": "stress-gain:fear", "kind": "flat", "amount": 3, "per_level": true}],
   "opposite": null, "about": "water too deep to stand in: lakes, canals, the sea", "earned_by": null},
  {"card": "trait", "id": "angler", "family": "lifestyle", "name": "Angler", "low": null, "levels": ["Angler", "Angler", "Angler", "Angler", "Angler"], "weight": 0,
   "describe": "Knows what the water is doing before the float moves, and would rather be here than anywhere.", "modifiers": [{"stat": "enjoys:fishing", "kind": "scale", "amount": 60, "per_level": true}, {"stat": "yield:fishing", "kind": "scale", "amount": 20, "per_level": true}],
   "opposite": null, "about": null, "earned_by": "Twenty hours with a line in the water for the first level, and twice as many again for each level after."}
]}
```

```json
{"part": "floor-02", "cards": [
  {"card": "material", "id": "highland-hide", "floor": 2, "stock": "hide", "worth": 2},
  {"card": "key", "id": "unbroken-ox-horn", "name": "Unbroken Ox Horn", "floor": 2, "rarity": "rare", "describe": "A full curve of horn from a herd bull, uncracked from base to tip. Almost every one is split by the time the animal is down, because the horns are what it fights with.",
   "from": {"how": "drop", "id": "trembling-ox"}, "harvest": {"part": "horns", "state": "intact"}, "chance": 120, "wanted_for": ["mesa-horn-bow-rod"]},
  {"card": "fish", "id": "saddle-char", "name": "Saddle Char", "floor": 2, "rarity": "uncommon", "describe": "A grey-backed char of the cold tarns on the mesa tops, pale underneath, that takes a fly only in wind.", "price": 46, "named": false, "strength": null, "lore": null},
  {"card": "water", "id": "wind-tarn", "name": "The Wind Tarn", "floor": 2, "zone": "south-pasture", "hidden": false, "describe": "A shallow tarn in a saddle between two mesas, never still, with no tree within a mile to cast from behind.", "stock_per_day": 60, "named_fish": null,
   "catch": [{"fish": "saddle-char", "weight": 300, "min_proficiency": 210, "hours": null, "weather": "wind", "bait": null}, {"fish": "tarn-minnow", "weight": 700, "min_proficiency": 0, "hours": null, "weather": null, "bait": null}]},
  {"card": "dish", "id": "herders-milk-stew", "name": "Herder's Milk Stew", "floor": 2, "rarity": "common", "savour": "dairy", "describe": "Ox shin simmered in milk with wild onion until the milk splits, which the herders of Taran say is how you know it is done.", "station": "campfire", "difficulty": 90, "minutes": 70, "servings": 4,
   "ingredients": [{"id": "ox-shin", "group": null, "qty": 2}, {"id": "milk", "group": null, "qty": 2}, {"id": null, "group": "greens", "qty": 1}], "price": 58, "home_food": null},
  {"card": "tool", "id": "mesa-horn-bow-rod", "name": "Horn-Bow Rod", "floor": 2, "rarity": "rare", "kind": "rod", "grade_shift": 1, "opens": [], "describe": "A two-piece rod backed with a strip of ox horn, the way the highland bowyers back a bow, stiff enough to cast into the wind off the mesas."},
  {"card": "recipe", "id": "make-mesa-horn-bow-rod", "craft": "carpentry", "station": "bench", "tier": "rare", "makes": "mesa-horn-bow-rod", "makes_qty": 1, "difficulty": 450, "minutes": 240,
   "fuel": [{"stock": "wood", "amount": 30}, {"stock": "fibre", "amount": 8}], "parts": [{"id": "fittings", "qty": 1}], "keys": [{"id": "unbroken-ox-horn", "qty": 1}], "book": "the-bowyers-other-trade"},
  {"card": "book", "id": "the-bowyers-other-trade", "title": "The Bowyer's Other Trade", "floor": 2, "craft": "carpentry", "describe": "A bowyer's notes on backing wood with horn, written by someone who had clearly rather been fishing.", "teaches": ["make-mesa-horn-bow-rod"], "facts": [],
   "min_proficiency": 380, "source": {"how": "chest", "id": "taran-granary-loft"}, "copies": 2, "price": null},
  {"card": "chest", "id": "taran-granary-loft", "floor": 2, "zone": "redstone-gully", "describe": "Wedged behind the grain hoist of a collapsed herders' granary in the gully, where anyone looking for the stair has no reason to look up.", "searching_min": 330,
   "loot": {"book": "the-bowyers-other-trade", "key": null, "gear": null, "col": 400}},
  {"card": "dwelling", "id": "the-hoist-room", "name": "The Hoist Room", "floor": 2, "zone": "urbus", "rung": "let-room", "rent_weekly": 380, "price": null, "beds": 1, "comfort": 3, "features": ["view"], "furnish_slots": 3,
   "describe": "The old winch room at the lip of the mesa, glassed in when the lift was moved: the whole south pasture is under the window.", "drawback": "One hundred and forty steps, and the wind finds every gap in the glazing."}
]}
```

(The example's `tarn-minnow`, `ox-shin` and `fittings` would be defined elsewhere in a
real part or the shared ones; `fittings` is one of the five parts.)
