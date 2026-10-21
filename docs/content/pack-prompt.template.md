# Content pack request: Aincrad, floors {{FIRST_FLOOR}} to {{LAST_FLOOR}}

You are writing game content for a fantasy simulation. Read all of this before writing
anything. Your output is data, not prose: JSON "content cards" in the exact shape given
below, which a program reads and checks. Anything that does not match the shape is
rejected, so the shape matters as much as the ideas.

## 1. The game

A few thousand people are trapped in a sword-fighting world: a floating castle of a
hundred floors, each floor a land of its own, stacked one above another, the first about
ten kilometres across. Dying in the game is dying. To go up a floor, players must cross the
floor, climb its labyrinth tower, and kill the boss in the room at the top.

The setting is **plain fantasy in the manner of Sword Art Online**:

- Swords, spears, axes, maces, daggers and armor. **No magic spells, no guns, no
  machines, no science fiction.** A handful of creatures may breathe fire or spit venom;
  people never cast anything.
- Weapon techniques are **sword skills**: named, practised motions that the game
  itself assists once a fighter takes the opening stance. They have names like "Slant",
  "Vertical", "Linear", "Sonic Leap".
- Each floor has **one environment**, and everything on it follows from that: its towns,
  its wild zones, its creatures, its materials, what its smiths can make.
- Tone: grounded, a little austere. Creatures are animals, humanoid tribes and the odd
  monster of legend. Names are short and concrete ("Dire Wolf", "Ruin Kobold Sentinel",
  "Anneal Blade"). No jokes, no pop-culture references, nothing exotic.

The floors below {{FIRST_FLOOR}} exist in the game with their well-known places and floor
bosses (Floor 1's lord is Illfang the Kobold Lord; Floor 2's is a great bull-headed king
in highland pasture; Floor 3 is a misty forest where two elf kingdoms are at war; Floor 4
is canals and lakes; Floor 10 has an eastern cast, with a serpent castle and the first
katanas). Whatever you add must sit in the same register.

The castle is a cone: each floor is a little narrower than the one beneath it, so higher
floors hold fewer kinds of creature, less farmland and smaller towns, and above the
seventy-fifth the survivors are few and strange. The second table of section 3 says how
much a floor holds.

## 2. How a fight works, as far as content needs to know

Fights are simulated moment by moment on a clock of **ticks** (about twenty to a
second). Content gives the simulation its nouns and numbers:

- **Techniques ("moves")** take a number of ticks to land (`startup`), a moment in which
  they land (`active`), and a number of ticks before the user can act again
  (`recovery`). A plain sword cut is 10 / 2 / 18 and costs 6 stamina. A sword skill hits
  harder, costs more and leaves its user open longer: Slant is 14 / 2 / 24, 14 stamina,
  1.5 times the damage. A creature's heavy attack may take 24 ticks to arrive and deal
  three times its ordinary blow.
- **Tells.** Anything heavy can be seen coming. A move lists what an onlooker sees
  while it winds up, each a **cue** with a moment and a `specificity`: 1 means "could be
  several things", 2 narrows it, 3 is unmistakable. Fighters who have seen or been told
  about a move read it earlier and get out of the way; fighters who were told wrongly
  step into it. **Two different moves that share their early cues and differ only late
  are the most interesting thing you can write**: mark the pair with `lookalike_of`.
- **Bodies.** Every creature has a body plan: parts hanging from one another, each with
  its own toughness, each able to be wounded, crippled or (if `severable`) cut off.
  Breaking a part can take moves away from a creature (no tail, no tail sweep) and can
  yield a key that nothing else does.
- **Damage kinds ("channels")**: `slash`, `pierce`, `blunt`, `fire`. Armor and hides stop
  each differently. Mail turns edges and gives way to points; plate turns nearly
  everything and is slow; a shell shrugs off cuts and cracks under a hammer.
- **Gauges** every fighter has: `vitality` (life), `blood`, `stamina`, `poise` (how hard
  they are to stagger), `shock` (pain), `morale`. Moves can drain these.
- **Statuses**: things a fighter is for a while (bleeding, poisoned, staggered, slowed).
- **Behavior.** A creature fights by a **doctrine**, a ready-made way of fighting. Pick
  one from the inventory for each creature and say in words what else is particular
  about it. Use `trigger: "interaction"` only when the book says a creature acts after
  someone approaches or handles something, and it does not wander into fights.
- **Weapon types** differ in what they are good at, not only in numbers: reach, speed,
  whether they go through armor, whether they can parry, which skills they have.
- **Floor bosses** fight in **phases** that begin as their life falls (for example at
  100%, 50%, 25%). Each phase has a name people use for it ("Axe and Buckler"), its own
  moves, and may bring several distinct reinforcement species or an enrage. List each
  reinforcement separately, with its own count and party scaling; phase one's list is
  present when the encounter starts. Every boss also has a **rumor**: one
  phase that earlier visitors describe wrongly, naming a pattern the boss never uses,
  with its own look-alike moves. Parties that trust the rumor are hurt by it.

## 3. Scales

Stay on these scales. They are checked.

| Thing | Scale | Reference points |
|---|---|---|
| Creature, boss and player **level** by floor | the ladder below, one row a floor | a floor's creatures are of the two levels in its row; its field boss is fought at the first and its floor boss at the second |
| **Attributes** (might, agility, endurance, perception, will) | 1–20 | new adventurer 6–7 each; Dire Wolf 7/11/3/9/6; a level-10 armored sentinel 12/10/8/10/12; a floor boss 16–18 in what it is best at |
| `experience` attribute | 1–20 | about the creature's level on F1; cap at 20 |
| **Bulk** | permille of a grown person | boar 900, wolf 750, ogre 4000, floor boss 9000–14000 |
| **Weapon `power`** (things players hold) | tier 1–12 | Practice Blade 1; F1 shop sword 2; F1 rare quest sword 3; on the floors asked for, the ladder below gives the tier of a shop weapon and of a trophy when its book names one |
| **Natural weapon `power`** (claws, horns) | 1–10, relative to the creature's level | 5 ordinary, 8 a brute's main weapon, 2 a nuisance |
| **Armor protection**, per channel | 0–12 | cloth 1–2; leather, hide 3–4; mail 5–8 vs slash and half that vs pierce and blunt; plate 8–11 |
| Move **`damage`** | permille of an ordinary blow | basic 1000; skill 1300–1800; heavy 2400–3600; area 900–1500 |
| Move **timing** in ticks | `startup` 6–36, `active` 1–3, `recovery` 12–44 | quick thrust 7/1/12; plain cut 10/2/18; skill 12–18 to land, 22–30 to recover; heavy 20–36 to land |
| Move **`stamina`** | 0–30 | basic 5–8; skill 12–20; heavy 12–18 for creatures |
| Move **`min_proficiency`** | permille, 0–1000 | basic 0; first skill 150–300; later skills 400–900 |
| **World stats** (`hp` / `attack` / `defense`) | by level | L1 48/9/2; L5 192/24/8; L10 480/48/20; about +48/+4/+2 per level; elites half again; floor boss about 8–10 times a creature of its level in `hp` |
| **Col** dropped per kill | by floor | the ladder below; an elite carries half again |
| **Prices** in Col | by floor | the ladder below; F1 for comparison: potion 20–30, shop sword 150, armor 700–900 |
| **Drop `chance`** | permille | common material 500–700; uncommon 150–300; rare 20–60 |
| `boldness`, `retreat_below`, `coverage`, `penetration` | permille, 0–1000 | |

**The ladder** holds each floor asked for here to these levels and prices. Money is in Col;
a range is its least and its most.

{{LADDER}}
**What each floor holds** when it is done. Its creatures are the ordinary ones, not the
bosses. A later pass rewrites every creature written here and adds the last few to reach
the total, so write only the number in the column *Written here*. A settlement is a town
or a village; country zones include the book's open places, hidden places, settlements,
the labyrinth and the boss room. Write one `zone-ground` for every country zone except the
boss room. The labyrinth is cut afterwards into the number of levels the table gives, each
a step up within the floor's levels. The first level is barred by the field boss, on a floor
that has one. A country route to a later labyrinth level names its boss in `barred_by` when
that boss must open the route. An unsafe zone may have no random encounters when the book
says nothing there starts a fight: write `encounters: []` and `encounters_per_hour: 0`.

{{VOLUME}}

## 4. What already exists

This is everything the game already defines. **Do not define any of these again.** You
may, and should, refer to them by id wherever they fit: reuse existing cues in your
tells, existing statuses in your effects, existing doctrines for behavior, existing
moves in new weapon types where a move is truly shared.

Every floor the inventory lists exists and is playable. For each, write only
**additions**: more weapon types in its shops, a few more creatures for zones that have
only one or two, more drops and quests. Do not rewrite what is there. A floor the
inventory lacks, as the floors of this request are, is written whole, as section 5
describes.

```json
{{INVENTORY}}
```

## 5. What to write

### Shared (`"part": "shared"`)

Things that belong to no one floor.

- **Weapon types for players.** The inventory above lists the types that exist. Aim for
  fourteen or so, each with a clear identity: sword, spear, hammer, knife, rapier, curved
  sword, two-handed sword, hand axe, two-handed axe, mace, halberd, war pick, staff, katana
  (first found on Floor 10, by way of the curved sword), and claws or a whip if you want
  more. Add only those the inventory lacks and the floors of this request need. Say on
  which floor of this request each first appears.
- **Moves for each weapon type**: 8 to 11 each. One basic attack, one aimed attack that
  can be placed on a body part, one defensive or parting move, and 4 to 7 sword skills
  with rising `min_proficiency`, and then the weapon's one `ultimate` (its last word,
  `min_proficiency` 900, the look-alike of its heaviest skill). Give every skill tells. Within and across weapon types,
  write several look-alike pairs.
- **Body plans** for creature shapes the inventory lacks; each creature needs a plan, and
  a shape no plan fits needs a new one. Put plans shared by the stratum in `shared`; put
  a plan used only by one floor in that floor's `bestiary` part.
- **Statuses** the floors need that do not exist.
- **Creature weapon types** (horn, claw, tail, wing, slam, breath and so on) and their
  moves, when several floors' creatures share them.
- **Armor sets** that are sold on many floors, if any.

### Each floor (`"part": "{{FIRST_PART}}"` to `"{{LAST_PART}}"`)

Frontier parts do not take `floor` or `vendor` cards. The arsenal already defines the floor and its shops.

| Supported card kind | How many per floor |
|---|---|
| `zone` | the table's country zones: open and hidden places, settlements, labyrinth and boss room |
| `monster` | the table's *Written here* ordinary creatures, up to 2 of them elites, plus 1 field boss on a floor that has one |
| `boss` | exactly 1, with 3 phases, a rumor, and at least one breakable part |
| `move` | whatever the floor's creatures need that is not shared |
| `weapon` | across at least 6 weapon types, including 1 rare quest reward and the boss's last-attack reward if it is a weapon; fewer on a floor that holds fewer creatures |
| `armor` | across slots and classes; fewer on a floor that holds fewer creatures |
| `item` | authored material drops, 2 or 3 consumables, quest items, the boss's part drops |
| `material-source` | one per floor material not dropped by a combat creature; name a shop, trade supplier, field, labyrinth, labyrinth level, game animal, boss part or crop on this floor or below |
| `quest` | 3 to 5 on a floor with 12 or more ordinary creatures, fewer on a narrower one |

Each floor's country, the one environment all of it follows from, is given by its book,
which comes with this request. Write the floor the book describes, and never give two floors
the same environment. Use the volume table's country-zone card count separately from its
`zone-ground` card count; every country zone except the boss room gets a `zone-ground`. The
book's final inventory sets remedies, field tools and dwellings; do not pad a smaller list to
match another floor's counts.

### What makes a card good

- **Every creature is worth knowing something about.** Its `tell` is one sentence a
  veteran would tell a newcomer, and it must be true of the card: a move with a long
  wind-up, a weak channel, a part worth breaking, what it does when hurt.
- **No two creatures on a floor fight alike.** Vary body plan, role, doctrine, group
  size, the `hide` each is born in, how they open and what they do when losing.
- **Families.** A floor's creatures come in three or four families (a beast, a tribe of
  humanoids, something of the environment), each with weaker and stronger members that
  may share material drops and some moves. If a book gives no bulk material, leave the
  ordinary creatures' `drops` empty; fight keys are not bulk drops.
- A field boss needs trophy gear only when its book names a trophy weapon or armor. Key
  rewards alone do not add a `weapon armor` card.
- **Zones make a journey.** Town → near fields (lowest levels) → far zones → dungeon →
  labyrinth → boss room, with levels rising along the way and every zone reachable.
  A country zone with no encounters has an empty list and rate 0. A safe town or village
  has no encounters and rate 0; preserve unusual tavern hours in `tavern_sessions`.
- **Weapons differ by more than power.** Use accuracy, penetration, encumbrance and
  durability so that two weapons of a tier are a real choice.
- **Economy closes.** Every material has a source and a use. Put combat drops on creature cards and other sources on `material-source` cards.
  every weapon and armor piece has a source; every vendor sells things that exist.

## 6. Output format

- Write **one JSON object per part**, in a fenced `json` block, in this order:
  `shared`, then `{{FIRST_PART}}` to `{{LAST_PART}}`. One part per message is fine. If a part is too
  long for one message, stop at the end of a card, close the JSON properly, and continue
  in the next message with a **new object with the same `part`** and the remaining cards.
- Every card is an object with `"card": "<kind>"` and exactly the fields of that kind.
  **Every field is required unless the format marks it optional**; where a field says
  "or null" or a list may be empty, write `null` or `[]`. No comments, no trailing
  commas, no extra fields, no `...`.
- **Ids** are lowercase words joined by hyphens, unique within their kind across the
  whole pack and against the inventory. Refer to things only by id. A cue id used in a
  `tell` is defined by using it; reuse one cue id for the same sight everywhere.
- After each part, outside the JSON, add a one-line count of cards by kind. Nothing else:
  no commentary, no design notes.
- Before sending a part, check: every id you refer to is defined in this part, an
  earlier part, or the inventory; every number is on its scale; every creature has a
  body plan, a doctrine, moves, drops and at least three verbs; every boss phase uses
  only moves its creature has.
- For an arsenal card's `forage` source, name a compiled field or a `zone` card in this
  pack whose `kind` compiles as field. For `game`, name an animal in the compiled game
  inventory. Life ingredient forage sources name compiled fields. For `garden`, use a
  null source id; the crop declaration names the item it yields.

### Format

{{FORMAT}}

### Example

A small part of a pack that passes the check: a shared part and a slice of one floor, on
the ladder above. It shows the shape and the level of detail, not the quantity; yours will be
far larger. The example's cards are not in the game: if you want a rapier or an ox, define
it yourself in full, as you see fit.

{{EXAMPLES}}
