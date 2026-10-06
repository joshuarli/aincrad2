# Content request: what floors 1 to 3 still need

You are writing game content for a fantasy simulation. Your output is data, not prose:
**238 JSON "content cards" in eight parts**, in exactly the shapes of §3, returned as one
JSON document (§7). A program reads and checks them. A card that does not match its shape,
breaks a bound of §4 or names an id that does not exist is rejected. Read all of this first.

## 1. The game, and what you are for

A few thousand people are trapped in a sword-fighting world: a floating castle of a hundred
floors, each a land of its own about ten kilometres across. Dying in the game is dying. To
go up a floor, players cross it, kill the **field boss** that bars the way into its
labyrinth tower, climb the tower level by level, and kill the **floor boss** in the room at
the top. The simulation follows two hundred of them as individuals, each with beliefs that
can be wrong, a trade, friends and a room somewhere. Every card you write is read by rules
and ends up in someone's biography.

The first three floors exist: towns and wild zones, creatures, bosses, shops, and their
whole life (what is caught, cooked, made, read and lived in). §5 lists what your cards must
name or agree with. This request is for the four things those floors still lack:

- **Creatures and bosses of floors 2 and 3, rewritten.** Today they are one script with the
  nouns changed: a hornet fights with a bull-man's shoulder check, bull-men and elves all
  carry the same sword, a wasp drops ox horn, and both bosses call their phases "Opening
  Measure", "Broken Rhythm" and "Last Gate". You rewrite each under its id and name, and
  add two creatures to each labyrinth.
- **A field boss for each floor.** Floors 2 and 3 have theirs as an ordinary creature;
  floor 1 has none.
- **Labyrinths as levels**: eight on floor 1 where there are four, six each on floors 2
  and 3 where there is one. With them, the open country of floors 2 and 3, re-peopled to
  fit the rewritten creatures.
- **What the shops of floors 2 and 3 lack**, and **more beds on all three floors**: the
  dwellings were written for a world half this size.

What you need to know of how it works:

**A fight** runs on a clock of ticks, about twenty to a second. A technique (a *move*) takes
`startup` ticks to land, lands for `active` ticks, and leaves its user open for `recovery`.
Anything heavy can be seen coming: a move lists what an onlooker sees while it winds up,
each a **cue** at a tick with a `specificity` (1: could be several things; 2: narrows it;
3: unmistakable). Fighters who know a move read it early and get out of the way; fighters
who were told wrongly step into it. Two moves that share their first cue and differ only
late are the most interesting thing you can write: mark the pair with `lookalike_of`. A
creature has a **body plan** of parts, each of which can be crippled and some cut off, and
losing a part can take a move away (no tail, no tail sweep). Damage is `slash`, `pierce`,
`blunt` or `fire`, and hides stop each differently. A creature fights by a **doctrine**, a
ready-made way of fighting (§5), and you say in words what else is particular to it.

**What a creature leaves.** *Bulk* materials are fuel for crafts, a few kinds per floor;
each creature leaves the ones it is made of. *Keys* are rare named things taken from one
creature only if the fight left a named part of its body `intact`, `broken` or `severed`.
The keys of these floors are already written. §5 says which creature and which part each
one needs: your rewrite keeps that part on the body, and makes the condition cost the
hunter something (sparing the horns of a thing that gores; cutting a wing from a thing that
never holds still).

**The climb.** A labyrinth is a chain of levels, each a place of its own with its own
wandering creatures and a stair on that has to be found (`stair_difficulty`, against the
finder's Searching). Until the field boss has fallen once, nobody enters. A party or two
can kill it. The floor boss takes a raid and fights in **phases** that begin as its life
falls, each with a name people use for it ("Axe and Buckler") and its own moves. Every boss
has **a part worth breaking**, which takes a move away from it. And every boss has **a
false story**: a pattern earlier visitors describe that the boss never uses, with moves
that *begin* like real ones. A scout who watched one wind-up and ran can honestly bring it
back, a raid can be briefed on it, and people die of it.

**The shelf.** Remedies differ in kind, not in size: one stops bleeding, one ends a
poisoning, one gives wind back. Field tools heal nobody: smoke to get away under, a net to
hold something, fire, venom for an edge. All are made by a craft from what the floor grows.

**A place to live.** Above an inn's bunk come named places: a **let room** in someone's
house, paid weekly, and a **lease**, a house or shop shared among its beds. Each is scarce
and has a reason to want it and a reason not to.

## 2. The voice

- Plain fantasy in the manner of Sword Art Online: swords, spears, axes, armor; inns,
  farms, mills. No magic, no guns, no machines, nothing modern. A creature may spit venom
  or breathe fire; people never cast anything.
- Grounded, a little austere, warm in small things. Say what is seen, heard and felt
  underfoot: "a ledge two carts wide with the mesa wall on one side and four hundred feet
  of air on the other", not "a perilous, breathtaking path".
- Names are short and concrete: "Windcut Shelf", "The Dairy Loft", "Sting Salve". No jokes,
  no puns, no pop-culture references, no modern idiom, nothing exotic for its own sake.
- **A description is true of one card.** If a sentence would still be true with another
  card's name in it, it is not a description. Every text field is compared with every
  other and near-copies are refused.
- **No two creatures fight alike.** Vary doctrine, group size, how they open, what they do
  when losing, which part matters. A family (the oxen, the bull-men, the spiders, each elf
  people) shares a look, not a script. A `tell` is the one sentence a veteran would give a
  newcomer, and it is true of the card.
- Nothing declares an outcome: no "the hall where the guild will fall".
- Where Sword Art Online and Sword Art Online: Progressive establish something about these
  floors, use it. Where they are silent, choose plainly and do not claim canon. The ids
  and names of §5 outrank the source, and nobody in the game knows its later story.

## 3. The shapes

Types are for precision; your output is JSON. `T | null` may be null, `T[]` is a list.
**Every field is required**: write `null` or `[]` where a shape allows it. Comments are
notes to you. Each example is an existing thing of floor 1 or 2 written as a card, to show
the shape and the level of detail. None of them is to be written again, except where noted.

### `move`: one technique of a creature

```ts
type Tell   = { at: number /* ticks after the move starts; below startup; never falling */, cue: string /* an id; a new one begins with the creature's name */,
                looks_like: string /* a noun phrase: "the axe going up overhead" */, specificity: number /* 1-3 */ };
type Effect = { effect: "apply-status", status: string, ticks: number, on_self: boolean, chance: number /* permille, 1-1000 */ }
            | { effect: "drain", gauge: string, amount: number } | { effect: "push", bands: number }
            | { effect: "summon", monster: string, count: number } | { effect: "heal", amount: number /* permille of its own vitality */ };
type Move   = { card: "move", id: string /* begins with its creature's or family's name */, name: string /* what an onlooker would call it: "plunging sting" */,
                known_as: null, user: "natural", kind: string /* move kind, §5 */, channel: string | null /* null only if damage is 0 */,
                damage: number, accuracy: number, startup: number, active: number, recovery: number, stamina: number, cooldown: number,
                aimable: boolean /* can be placed on a chosen body part */, area: boolean /* catches everyone in reach */, min_proficiency: 0, interruptible: boolean,
                effects: Effect[], tells: Tell[], lookalike_of: string | null, verbs: string[] /* three or more, third person past */, description: string };
```

```json
[{"card": "move", "id": "thornback-wasp-plunge", "name": "plunging sting", "known_as": null, "user": "natural", "kind": "heavy", "channel": "pierce",
  "damage": 3000, "accuracy": -10, "startup": 20, "active": 2, "recovery": 30, "stamina": 12, "cooldown": 400, "aimable": true, "area": false,
  "min_proficiency": 0, "interruptible": true, "effects": [{"effect": "apply-status", "status": "wasp-venom", "ticks": 20, "on_self": false, "chance": 1000}],
  "tells": [{"at": 0, "cue": "thornback-wasp-climbing", "looks_like": "the wasp climbing a body's length straight up", "specificity": 1},
            {"at": 9, "cue": "thornback-wasp-stinger-plunging", "looks_like": "the stinger coming down point first", "specificity": 2}],
  "lookalike_of": null, "verbs": ["impaled", "ran through", "skewered"], "description": "Climbs, folds its wings and drops on the sting with its whole weight behind it."},
 {"card": "move", "id": "thornback-wasp-false-dive", "name": "climb and veer", "known_as": null, "user": "natural", "kind": "mobility", "channel": null,
  "damage": 0, "accuracy": 0, "startup": 12, "active": 1, "recovery": 14, "stamina": 6, "cooldown": 120, "aimable": false, "area": false,
  "min_proficiency": 0, "interruptible": false, "effects": [{"effect": "push", "bands": 1}],
  "tells": [{"at": 0, "cue": "thornback-wasp-climbing", "looks_like": "the wasp climbing a body's length straight up", "specificity": 1}],
  "lookalike_of": "thornback-wasp-plunge", "verbs": ["veered from", "slid past", "dropped away from"], "description": "Climbs as if to plunge and slides off sideways, out of reach of whoever braced for it."}]
```

### `monster`: one creature

```ts
type Protection = { slash: number, pierce: number, blunt: number, fire: number };
type Monster = { card: "monster", id: string, name: string, plural: string, floor: number,
                 zones: string[] /* every open-country zone whose `zone` card meets it, and the floor's labyrinth id if any level does */,
                 level: number, role: string /* §5 */, body: string /* body plan, §5 */, bulk: number,
                 attributes: { might: number, agility: number, endurance: number, perception: number, will: number, experience: number },
                 natural_weapons: { id: string /* begins with the creature's name */, name: string, type: string /* a creature weapon type, or a held type for an armed humanoid; §5 */,
                                    power: number, channel: string, accuracy: number, penetration: number }[] /* one or two */,
                 wears: string[] /* armor ids of §5; [] for a beast */, hide: Protection | null /* its own hide; null if it wears armor */,
                 moves: string[] /* the moves you wrote for it; its weapon type's plain attack comes with the weapon */,
                 behavior: { doctrine: string /* §5 */, boldness: number, retreat_below: number /* 0 fights to the death */, focus: "nearest" | "weakest" | "threat",
                             notes: string /* what it does that the doctrine does not say; and what it fears or will not cross, if anything */ },
                 group_min: number, group_max: number, resists: { channel: string, share: number }[], weak_to: { channel: string, share: number }[],
                 breakable: { part: string /* of its body plan */, drop: string | null /* a key of §5, for a boss's part only */, disables: string[] /* its moves lost with the part */ }[],
                 drops: { item: string /* a bulk material of its floor, §5 */, chance: number, quantity: 1 }[],
                 col_min: number, col_max: number, world: { hp: number, attack: 0, defense: 0 },
                 lore: string /* two sentences: what it is, and what meeting one is like */, tell: string, verbs: string[] /* three or more */ };
```

```json
{"card": "monster", "id": "thornback-wasp", "name": "Thornback Wasp", "plural": "Thornback Wasps", "floor": 1, "zones": ["east-hills"], "level": 6,
 "role": "skirmisher", "body": "insect", "bulk": 700, "attributes": {"might": 7, "agility": 13, "endurance": 2, "perception": 11, "will": 6, "experience": 6},
 "natural_weapons": [{"id": "thornback-wasp-sting", "name": "sting", "type": "sting", "power": 4, "channel": "pierce", "accuracy": 0, "penetration": 300}],
 "wears": [], "hide": {"slash": 2, "pierce": 3, "blunt": 0, "fire": 0}, "moves": ["thornback-wasp-plunge", "thornback-wasp-false-dive"],
 "behavior": {"doctrine": "mob", "boldness": 800, "retreat_below": 0, "focus": "nearest",
              "notes": "Comes in pairs from the sunward side. One climbs and feints while the other stings low, and neither will follow into thick smoke."},
 "group_min": 2, "group_max": 2, "resists": [], "weak_to": [{"channel": "blunt", "share": 300}],
 "breakable": [{"part": "left-wing", "drop": null, "disables": ["thornback-wasp-false-dive"]}, {"part": "right-wing", "drop": null, "disables": ["thornback-wasp-false-dive"]}],
 "drops": [{"item": "wasp-chitin", "chance": 500, "quantity": 1}], "col_min": 24, "col_max": 48, "world": {"hp": 290, "attack": 0, "defense": 0},
 "lore": "A wasp as long as a forearm, plated across the back like a beetle, that nests in the dry banks of the East Hills. The sting is small and the arm it found is useless for a minute after.",
 "tell": "When it climbs it will plunge or veer, and only the plunge folds its wings: watch the wings, not the sting.", "verbs": ["stung", "jabbed", "lanced"]}
```

### `boss`: a field boss or a floor boss

```ts
type Boss = { card: "boss", id: string, title: string /* its full name */, floor: number, room: string /* the zone it is fought in */,
              creature: Monster /* the boss as a creature: every field of a monster except `card`; same id; role "field-boss" */,
              phases: { below: number /* permille of its life at which the phase begins; 1000 for the first, each lower than the last */,
                        pattern: string /* the name people use for it */, moves: string[] /* from creature.moves */,
                        adds: { monster: string, count: number, per_raiders: number /* that many for every this many raiders; 0 for a fixed number */ } | null,
                        status: string | null /* a status of §5 the phase puts on the boss */, behavior: string /* how its fighting changes */ }[],
              rumor: { phase: number /* the phase the false story is about, from 1 */, believed: string /* a pattern name no phase has */,
                       moves: string[] /* in creature.moves and in no phase; each a `lookalike_of` a move of that phase */ },
              reward: string /* an item id */, recommended_party: number, recommended_level: number };
```

(Illfang's moves, weapon types, doctrine and phase statuses are his own and older than the
rules here: your move ids begin with their creature's name, and you use only what §5 lists.)

```json
{"card": "boss", "id": "illfang-the-kobold-lord", "title": "Illfang the Kobold Lord", "floor": 1, "room": "illfang-s-chamber",
 "creature": {"id": "illfang-the-kobold-lord", "name": "Illfang the Kobold Lord", "plural": "Kobold Lords", "floor": 1, "zones": ["illfang-s-chamber"], "level": 11,
  "role": "field-boss", "body": "kobold-lord", "bulk": 12000, "attributes": {"might": 16, "agility": 10, "endurance": 14, "perception": 12, "will": 16, "experience": 13},
  "natural_weapons": [{"id": "lord-axe", "name": "bone axe", "type": "lord-axe", "power": 5, "channel": "slash", "accuracy": 0, "penetration": 250},
                      {"id": "lord-nodachi", "name": "long blade", "type": "nodachi", "power": 8, "channel": "slash", "accuracy": 0, "penetration": 300}],
  "wears": ["lord-mail"], "hide": null, "moves": ["cleave", "skull-splitter", "tail-sweep", "gengetsu", "ukifune", "tsumujiguruma", "talwar-arc", "talwar-drop"],
  "behavior": {"doctrine": "lord-axe", "boldness": 900, "retreat_below": 0, "focus": "threat",
               "notes": "Turns on whoever has hurt him most and is not drawn off by a shout. He keeps the middle of the hall until his guards are called."},
  "group_min": 1, "group_max": 1, "resists": [], "weak_to": [], "breakable": [{"part": "tail", "drop": "lord-s-tail-spine", "disables": ["tail-sweep"]}],
  "drops": [], "col_min": 0, "col_max": 0, "world": {"hp": 4800, "attack": 0, "defense": 0},
  "lore": "A kobold half again a man's height, in mail, with a bone axe in one hand, a hide buckler on the other arm and something long and wrapped across his back. He waits at the far end of his hall and lets a raid walk the whole length of it to him.",
  "tell": "The overhead blow takes more than a second to arrive and ends whoever is under it: when the axe passes his shoulder, nobody stands in front of him.",
  "verbs": ["hewed", "clove", "smashed"]},
 "phases": [
  {"below": 1000, "pattern": "Axe and Buckler", "moves": ["cleave", "skull-splitter"], "adds": null, "status": null,
   "behavior": "Stands his ground and trades single heavy blows with whoever is in front of him."},
  {"below": 500, "pattern": "Sentinels", "moves": ["cleave", "tail-sweep"], "adds": {"monster": "ruin-kobold-sentinel", "count": 1, "per_raiders": 3}, "status": "lord-wary",
   "behavior": "Gives ground behind his guards and sweeps the tail at anyone who gets round them."},
  {"below": 250, "pattern": "Nodachi", "moves": ["gengetsu", "ukifune", "tsumujiguruma"], "adds": null, "status": "lord-enraged",
   "behavior": "Throws down axe and buckler, draws the long blade and stops defending himself at all."}],
 "rumor": {"phase": 3, "believed": "Talwar", "moves": ["talwar-arc", "talwar-drop"]},
 "reward": "coat-of-midnight", "recommended_party": 14, "recommended_level": 10}
```

### `zone`: a stretch of open country

```ts
type Zone = { card: "zone", id: string, floor: number, name: string, kind: string /* as §5 gives it */, safe: false, hidden: boolean, level_min: number, level_max: number,
              description: string /* one or two sentences: what it looks and sounds like */, connects: { to: string, minutes: number }[] /* as §5 gives them */,
              encounters: { monster: string, count_min: number, count_max: number, weight: number /* relative; make a zone's weights add to 100 */ }[],
              encounters_per_hour: number, inn_price: null };
```

```json
{"card": "zone", "id": "east-hills", "floor": 1, "name": "East Hills", "kind": "field", "safe": false, "hidden": false, "level_min": 5, "level_max": 8,
 "description": "Dry grass ridges with the road to Tolbana along their spine. The wind carries a wasp's drone a long way, and a wolf's less far.",
 "connects": [{"to": "horunka", "minutes": 90}, {"to": "town-of-beginnings", "minutes": 240}, {"to": "tolbana", "minutes": 60}],
 "encounters": [{"monster": "thornback-wasp", "count_min": 2, "count_max": 2, "weight": 60}, {"monster": "hill-wolf", "count_min": 2, "count_max": 2, "weight": 40}],
 "encounters_per_hour": 2, "inn_price": null}
```

### `weapon` and `armor`: what a shop sells, and a field boss's trophy

```ts
type From   = { how: "shop" /* from: a vendor id */ | "boss-reward" /* from: the boss's id */, from: string };
type Weapon = { card: "weapon", id: string, name: string, type: string /* a held weapon type, §5 */, floor: number, rarity: "common" | "rare", power: number,
                channel: "slash" | "pierce" | "blunt", accuracy: number, penetration: number, durability: number, encumbrance: number, upgrade_cap: 5,
                buy_price: number | null /* null for a trophy */, sell_price: number, sources: From[] /* exactly one */, flavor: string /* one sentence */ };
type Armor  = { card: "armor", id: string, name: string, floor: number, rarity: "common" | "rare", slot: "head" | "torso" | "arms" | "legs" | "shield" | "cloak",
                class: "cloth" | "leather" | "hide" | "mail" | "scale" | "plate", protection: Protection, coverage: number /* permille */, encumbrance: number,
                durability: number, buy_price: number | null, sell_price: number, sources: From[], flavor: string };
```

```json
[{"card": "weapon", "id": "mesa-fleuret", "name": "Mesa Fleuret", "type": "rapier", "floor": 2, "rarity": "common", "power": 3, "channel": "pierce",
  "accuracy": 7, "penetration": 140, "durability": 164, "encumbrance": 3, "upgrade_cap": 5, "buy_price": 240, "sell_price": 80,
  "sources": [{"how": "shop", "from": "urbus-smith"}], "flavor": "A narrow blade with a horn cup for a guard, light enough that the wind on the mesa tops moves it in the hand."},
 {"card": "armor", "id": "windward-cap", "name": "Windward Cap", "floor": 2, "rarity": "common", "slot": "head", "class": "leather",
  "protection": {"slash": 4, "pierce": 3, "blunt": 3, "fire": 1}, "coverage": 760, "encumbrance": 3, "durability": 166, "buy_price": 790, "sell_price": 263,
  "sources": [{"how": "shop", "from": "urbus-armorer"}], "flavor": "Boiled ox leather with a long flap on one side, worn with the flap to whichever side the wind is on."}]
```

### `level`: one level of a labyrinth

```ts
type Level = { card: "level", id: string, name: string, floor: number, labyrinth: string /* the floor's labyrinth id, §5 */, order: number /* from 1 */,
               level_min: number, level_max: number, stair_difficulty: number /* to find the way on from here; the last level's finds the boss room */,
               barred_by: string | null /* the field boss's id on the one level §6 names; null elsewhere */,
               describe: string /* two sentences: what it looks and sounds like */, ground: string[] /* one to three, §5 */,
               encounters: { monster: string, count_min: number, count_max: number, weight: number }[] /* its wandering groups; weights add to 100 */,
               encounters_per_hour: number, chests: string[] /* existing chests of this labyrinth (§5) that stand on this level; [] if none */,
               holds: string /* one sentence: what is hidden on this level and on no other, and worth knowing before going */ };
```

This one is the third of floor 1's eight levels. Put it in your answer, changing only its
`stair_difficulty` if your other levels need it to.

```json
{"card": "level", "id": "sunken-spider-den", "name": "Sunken Spider Den", "floor": 1, "labyrinth": "town-watch-beat", "order": 3, "level_min": 8, "level_max": 10,
 "stair_difficulty": 340, "barred_by": null,
 "describe": "A warren floor that has dropped a man's height and half filled with black water, so that the old web anchors hang from the ceiling over it. Every step is heard two rooms away, and the troopers who hold it wade without lifting their feet.",
 "ground": ["dark", "loose-footing"], "encounters": [{"monster": "ruin-kobold-trooper", "count_min": 1, "count_max": 3, "weight": 100}], "encounters_per_hour": 2,
 "chests": ["den-drowned-shelf", "den-web-sack"], "holds": "A dry ledge above the waterline at the north wall, reached by the web anchors, where a party can rest unseen."}
```

### `zone-ground` and `creature-kinds`: what a place and a creature are, for those who fear them

```ts
type ZoneGround    = { card: "zone-ground", zone: string, ground: string[] /* one to three, §5 */, note: string /* one sentence: what makes it so, and what the air and weather do there */ };
type CreatureKinds = { card: "creature-kinds", floor: number, of: { creature: string, kinds: string[] /* one to three, §5 */ }[] };
```

```json
[{"card": "zone-ground", "zone": "east-hills", "ground": ["open", "heights"], "note": "Bare ridges with nothing taller than grass, a long fall on the eastern side, and a wind that takes a hat."},
 {"card": "creature-kinds", "floor": 1, "of": [{"creature": "thornback-wasp", "kinds": ["insect"]}, {"creature": "illfang-the-kobold-lord", "kinds": ["kobold", "humanoid"]}]}]
```

### `remedy` and `field-tool`: the shelf

```ts
type Mix    = { id: string | null /* an ingredient of §5 */, group: string | null /* or any of a food group; exactly one of the two is not null */, qty: number };
type Making = { craft: string, station: string, difficulty: number, minutes: number, makes_qty: number,
                ingredients: Mix[], fuel: { stock: string, amount: number }[], parts: { id: string /* a part, §5 */, qty: number }[] };
type Remedy = { card: "remedy", id: string, name: string, floor: number, rarity: "common" | "uncommon", kind: string /* remedy kind, §5, which says which fields below it sets */,
                describe: string /* what it is, and what it is no use for */, heals: number | null, over_ticks: number | null, treats: string | null /* the status it ends */,
                gives: string | null /* the status it puts on whoever takes it */, lasts_ticks: number | null, price: number, sold_by: string[] /* vendor ids */, making: Making };
type FieldTool = { card: "field-tool", id: string, name: string, floor: number, rarity: "common" | "uncommon", kind: string /* field tool kind, §5 */, describe: string,
                   puts: string /* the status it puts on what it catches */, lasts_ticks: number, price: number, sold_by: string[], making: Making };
```

```json
[{"card": "remedy", "id": "quickening-tonic", "name": "Quickening Tonic", "floor": 1, "rarity": "uncommon", "kind": "tonic",
  "describe": "Hill thyme steeped in honey water until it bites. It gives a winded fighter breath and quick hands for half a minute, and it closes no wound.",
  "heals": null, "over_ticks": null, "treats": "winded", "gives": "hasted", "lasts_ticks": 600, "price": 90, "sold_by": ["horunka-potions"],
  "making": {"craft": "mixing", "station": "still", "difficulty": 220, "minutes": 60, "makes_qty": 2,
             "ingredients": [{"id": "hill-thyme", "group": null, "qty": 3}, {"id": "wild-honey", "group": null, "qty": 1}, {"id": null, "group": "spice", "qty": 1}], "fuel": [], "parts": []}},
 {"card": "field-tool", "id": "weighted-net", "name": "Weighted Net", "floor": 1, "rarity": "common", "kind": "net",
  "describe": "A cord net a stride across with kobold-iron slugs knotted round its rim. It holds a boar for as long as the boar takes to find the edge.",
  "puts": "netted", "lasts_ticks": 200, "price": 60, "sold_by": ["tolbana-general"],
  "making": {"craft": "tailoring", "station": "loom", "difficulty": 120, "minutes": 90, "makes_qty": 1, "ingredients": [], "fuel": [{"stock": "fibre", "amount": 8}, {"stock": "metal", "amount": 2}], "parts": []}}]
```

### `dwelling`: a named place to live

```ts
type Dwelling = { card: "dwelling", id: string, name: string, floor: number, zone: string /* a town or village */, rung: "let-room" | "lease",
                  rent_weekly: number, price: null, beds: number, comfort: number, features: string[] /* §5; no feature twice */, furnish_slots: number,
                  describe: string /* what it is and the reason to want it */, drawback: string /* the reason not to */ };
```

```json
{"card": "dwelling", "id": "the-dairy-loft", "name": "The Dairy Loft", "floor": 1, "zone": "tolbana", "rung": "let-room", "rent_weekly": 420, "price": null,
 "beds": 2, "comfort": 3, "features": ["bath", "larder"], "furnish_slots": 4,
 "describe": "A loft over a dairy farmer's kitchen at the edge of town. The only private bath in Tolbana, and fresh milk on the stair every morning.",
 "drawback": "Twenty minutes' walk from the square, and the herd is brought in under the floorboards before first light every day of the week."}
```

## 4. The bounds

All are checked. "Permille" is 0 to 1000. F1, F2, F3 are the floors.

| Creatures and bosses | Bound |
|---|---|
| `level` | F1: new creatures 10–12, field boss 9 or 10. F2: a rewritten creature within 1 of its level in §5; new ones 14–16; field boss 15; floor boss 16 or 17. F3: likewise; new ones 18–20; field boss 19; floor boss 20 or 21 |
| `attributes` | 1–20 each. A new adventurer has 6–7 in each; a level-10 armored sentinel 12/10/8/10/12 (might, agility, endurance, perception, will); a boss 16–18 in what it is best at. `experience` is about the level, at most 20 |
| `bulk` | permille of a grown person: a wasp 120–700, a wolf 750, a bull-man 950, an ox 2600, a field boss 1800–5500, a floor boss 9000–14000 |
| natural weapon | `power` 1–10 for its level: 5 ordinary, 8 a brute's main weapon, 2 a nuisance. `accuracy` −10 to 10, `penetration` 0–400 |
| `hide`, per channel | 0–12: soft hide 1–3; scale, shell or bark 5–8; stone 8–11 |
| `boldness`, `retreat_below`, `share`, `chance` | permille |
| `group_min`–`group_max` | within 1–6; a boss 1–1 |
| `drops` | one to three bulk materials of the floor; `chance` 400–700 for a common one, 150–400 for an uncommon one. A boss may have none |
| `col_min`–`col_max` | F1's new creatures 40–120, F2 80–160, F3 128–256; an elite up to half again; a boss 0–0 |
| `world.hp` | 48 a level; an elite half again; a field boss three to four times a creature of its level; a floor boss eight to ten times |
| phases | a field boss has two, the second `below` 400–500; a floor boss three. Exactly one phase of each boss has `adds` |
| `recommended_party` / `recommended_level` | field boss 6–12, floor boss 18–24 (12–18 on floor 1) / the top of the floor's level range (§5) |

| Moves | Bound |
|---|---|
| `damage` | permille of an ordinary blow: basic 1000; skill 1300–1800; heavy 2400–3600; area 900–1500; 0 for one that does none |
| `startup` / `active` / `recovery` | 6–36 / 1–3 / 12–44. A quick thrust 7/1/12; a plain cut 10/2/18; a skill lands in 12–18 and recovers in 22–30; a heavy move lands in 20–36 |
| `accuracy` | −20 to 20 |
| `stamina` / `cooldown` | 0–30 / 0–600: basic 5–8, skill 12–20, heavy 12–18. Every heavy or area move has a cooldown of 200–400 |
| `tells` | every move with `damage` of 1500 or more has at least one; each `at` is below `startup` |
| an effect's `ticks` | 20–240 |

| Places | Bound |
|---|---|
| a zone's `level_min`–`level_max` | its band in §5, or one either way |
| `encounters` | two to four entries a zone or level (floor 1's first four levels keep their one), each count within 1–6; no two zones or levels with the same list |
| `encounters_per_hour` | 1–4 |
| a level's `level_min`–`level_max` | two or three levels wide, never falling as `order` rises. F1: orders 1–4 as §5 has them, 5–8 within 9–12. F2: within 13–16. F3: within 17–20 |
| `stair_difficulty` | order 1: F1 200–350, F2 230–380, F3 260–410. Each level after is 30–50 above the one before |

| Gear and the shelf | F1 | F2 | F3 |
|---|---|---|---|
| a shop weapon's `power` / `buy_price` | | 3 / 240–300 | 4 / 384–480 |
| a trophy's `power` (weapon), `rarity` `rare`, `buy_price` null / `sell_price` | 3 / 250–400 | 4 / 400–640 | 5 / 640–1000 |
| weapon `durability` | 110–140 | 160–200 | 185–230 |
| plain armor: `protection` per channel (`fire` 0–1) / `durability` / `buy_price` | | 3–5 / 165–185 / 790–950 | 4–6 / 195–215 / 1265–1500 |
| a trophy that is armor: `protection` per channel | 4–6 | 5–7 | 6–8 |
| remedy and field tool `price` | | 80–260 | 130–420 |
| a slow draught's `heals` | | 320 | 390 |
| `making.difficulty`, common / uncommon | | 40–190 / 240–390 | 80–230 / 280–430 |
| let room `rent_weekly` | 150–450 | 240–720 | 384–1152 |
| lease `rent_weekly` (the whole house) | 900–2400 | 1440–3840 | 2304–6144 |

Everywhere: weapon `accuracy` −10 to 10, `penetration` 0–350, `encumbrance` 2 (a knife) to
12 (a greataxe); armor `coverage` 700–850, `encumbrance` 3–7; a shop thing's `sell_price`
is a third of its `buy_price`. A slow draught's `over_ticks` is 1200–3600. `lasts_ticks`:
a net 150–300, smoke 300–600, fire 60–200, a coated edge 300–600, a tonic 400–900, an
antidote that keeps the poison off afterwards 300–1200. `making.minutes` 20–120,
`makes_qty` 1–4. Dwelling `beds` 1–6, `comfort` 1–5, `furnish_slots` 2–8: a garret is
1/1/2, a good let room 2/3/4, a lease 4–6/3/6.

## 5. What already exists

Refer to all of it by id. Define none of it again, except what §6 tells you to write **under
its existing id**: the creatures, bosses and zones, a labyrinth's first level, and two
remedies a floor. An id is the thing's name in lower case with every run of other
characters one hyphen (`illfang-s-chamber` for Illfang's Chamber), and a name is its id
with spaces and capitals unless given. Your new ids are made the same way and must be none
of the ids below.

### Closed lists

| List | Values |
|---|---|
| held weapon type | `sword` `curved-sword` `rapier` `knife` `spear` `mace` `hammer` `staff` `hand-axe` `greataxe` `greatsword` `halberd` `war-pick` |
| creature weapon type | `bite` `wolf-jaws` `claw` `horn` `tusk` `sting` `mandible` `beak` `tail` `lash` `slam` `breath` (fire); kobolds only: `kobold-spear` `kobold-blade` `kobold-maul` |
| role | `fodder` `skirmisher` `bruiser` `pack-hunter` `ambusher` `guardian` `swarm` `elite` `field-boss` |
| move kind | `basic` `skill` `heavy` `area` `defensive` `mobility` `utility` |
| gauge a move can drain | `stamina` `poise` `shock` `focus` `morale` |
| status a move can put on its target | `bleeding` `poisoned` `burning` `staggered` `stunned` `slowed` `off-balance` `pinned` `dazed` `armor-cracked` `hamstrung` `constricted` `netted` `shaken` `winded` `smoke-blind` |
| status a move or a phase can put on its user | `hasted` `braced` `berserk` |
| ground | `open` `wooded` `narrow` `overlooked` `loose-footing` `dark` `deep-water` `heights` |
| creature kind | `beast` `insect` `spider` `serpent` `bat` `bird` `plant` `humanoid` `giant` `kobold` `taurus` `elf` |
| remedy kind, and the fields it sets (the rest are null) | `slow-draught`: `heals`, `over_ticks`. `bandage`: `treats` `bleeding`. `antidote`: `treats` `poisoned`, and `lasts_ticks` if it keeps the poison off afterwards. `tonic`: `gives` one of `hasted` `braced`, with `lasts_ticks`; may also `treats` one of `winded` `dazed` `smoke-blind`. `nerve-draught`: `treats` `shaken` |
| field tool kind, and what it `puts` | `smoke-pot`: `smoke-blind`. `net`: `netted`. `fire-flask`: `burning`. `venom-phial`: `poisoned`, on whatever the coated edge cuts while it lasts |
| craft / station | `mixing` at a `still` or a `kitchen`; `tailoring` at a `loom` (what is woven or sewn: a bandage, a net); `smithing` at a `forge` |
| stock (fuel) / part | `hide` `metal` `wood` `fibre` `bone` / `fittings` `pot` `cask` `grip` `haft` |
| food group | `greens` `mushroom` `fruit` `spice` `grain` `dairy` `sweet` `red-meat` `fowl` `fish` |
| staple ingredients, sold everywhere | `flour` `salt` `butter` `eggs` `milk` `cream` `rice` `sugar` `cooking-oil` `vinegar` `tea-leaf` `hops` `barley` `black-pepper` |
| dwelling feature | `bath` `kitchen` `larder` `cellar` `forge` `bench` `loom` `still` `curing-rack` `garden` `shopfront` `dock` `view` `stable` |

Remedy and field tool ids taken on every floor: `herbal-draught`, `strong-draught`,
`bandage`, `quickening-tonic`, `smoke-pot`, `weighted-net`, `fire-flask`, `venom-phial`.

**Body plans** and their parts (`*` can be severed; leave the asterisk out). `humanoid`:
torso, head, left-arm\*, left-hand\*, right-arm\*, right-hand\*, left-leg\*, right-leg\*.
`giant`: torso, head, left-arm\*, right-arm\*, left-leg, right-leg. `quadruped` and
`tusker`: body, head, left-foreleg\*, right-foreleg\*, left-hindleg\*, right-hindleg\*.
`burrower`: back, snout, left-digger\*, right-digger\*, left-hindleg\*, right-hindleg\*.
`ox`: body, head, horns\*, forelegs, hindlegs, tail\*. `insect`: thorax, head, abdomen,
left-wing\*, right-wing\*. `spider`: abdomen, thorax, head, left-legs, right-legs,
spinnerets\*. `serpent`: body, head, neck, tail\*. `bat` and `bird`: body, head,
left-wing\*, right-wing\*, legs. `lizard`: body, head, forelegs, hindlegs, tail\*. `turtle`:
body, shell, head, forelegs, hindlegs. `plant`: stalk, bulb, left-vine\*, right-vine\*,
roots.

**Doctrines.** `bold`: presses whatever it costs, never covers up, never leaves. `mob`:
comes on until dead, at whoever hurt it most. `cautious`: guards and turns blows, and gets
out while it still can. `guard-when-low`: trades blows while strong, covers up when hurt.
`opportunist`: waits for the long recovery of a slow blow; outnumbered, goes for the
weakest. `wolf-pack`: all on the weakest, breaks off when hurt. `skilled`: leads with its
skill and leaves when it has gone wrong. `duelist`: slips what it can time and shows blows
that are not coming. `honorable`: fights fair and yields rather than die. `kobold-guard`:
holds the line and goes for whoever hurt it. `vanguard`: stands where the enemy must come.
`captain`: as the vanguard, and steadies the others when one falls. `support`: stays
behind the line and strikes past it.

### Floor 1: grassland, woods and kobold ruins. Levels 1 to 10

The labyrinth is `town-watch-beat`, reached from `tolbana`. Its four levels are four zones
today, and they become orders 1 to 4 with their ids, bands and wandering groups unchanged:

| Order | Id | Levels | Wandering now | Chests on it |
|---|---|---|---|---|
| 1 | `town-watch-beat` | 6–8 | `ruin-kobold-sentry`, 1 to 3 | `old-mill-cellar`, `watch-post-strongbox` |
| 2 | `kobold-warrens` | 7–9 | `ruin-kobold-guard`, 1 to 3 | `warrens-forge-niche` |
| 3 | `sunken-spider-den` | 8–10 | `ruin-kobold-trooper`, 1 to 3 | `den-drowned-shelf`, `den-web-sack` |
| 4 | `burrow-depths` | 9–11 | `ruin-kobold-vanguard`, 1 to 3 | `depths-armour-stand` |

Above them is `illfang-s-chamber`, where `illfang-the-kobold-lord` is fought. Do not
rewrite him or any creature of this floor.

- **Kobolds**, all `humanoid`, kinds `kobold` and `humanoid`, doctrine `kobold-guard`:
  `ruin-kobold-sentry` (level 6, a `kobold-spear`, wears `ruin-hide`), `ruin-kobold-guard`
  (7, `kobold-blade`, `ruin-hide`), `ruin-kobold-trooper` (8, `kobold-maul`, `ruin-hide`),
  `ruin-kobold-vanguard` (9, `kobold-blade`, `ruin-scale`), `ruin-kobold-sentinel` (10,
  `kobold-maul`, `sentinel-plate`; Illfang's guard, in no wandering group today).
- **Other creatures of the floor**: `frenzy-boar`, `dire-wolf`, `hill-wolf`, `little-nepent`,
  `flowering-nepent`, `thornback-wasp`, `warren-burrower`.
- **Bulk materials**: `kobold-iron` (uncommon), `wolf-fang`, `wolf-pelt`, `wasp-chitin`
  (common), `burrower-hide` (uncommon).
- **Weapon and armor ids taken**: every `recruit-s-practice-…` and `tolbana-iron-…`,
  `anneal-blade`, `amber-set-rapier`, `fang-edged-falchion`, `stinger`,
  `sap-cured-wading-staff`, `the-lord-s-edge`, every `kobold-iron-…`,
  `novice-s-traveling-cloak`, `kobold-hide-vest`, `coat-of-midnight`, `hollow-charm`,
  `sentinel-coat`, `burrower-gauntlets`, `kingscale-mail`.
- **Towns**: `town-of-beginnings` (where everyone starts), `horunka` (a forest village),
  `tolbana` (the labyrinth town).
- **Dwellings, 26 beds**: in `tolbana` `the-dairy-loft` (2), `over-the-whetstone` (1),
  `the-bell-room` (1), and the leases `miller-s-rest` (4), `the-chandler-s-shop` (3),
  `the-old-forge` (2); in `horunka` `the-tanner-s-back-room` (1) and the farm `hollow-farm`
  (5); in `town-of-beginnings` `the-gatehouse-garret` (1) and `the-church-dormitory` (6).

### Floor 2, The Table Mountains: table mountains and highland pasture. Levels 9 to 15

Dry, windy, warm by day. A town cut into the top of a mesa; cattle everywhere, so milk,
cream and beef are plentiful; bull-men (the taurus) who fight with hammers and thrown
rings hold the labyrinth.

| Zone | Kind | Levels | Ways out (minutes) | About, and what is already there |
|---|---|---|---|---|
| `urbus` | town | | `taran` 15, `south-pasture` 20 | A town hollowed into the crown of a broad mesa |
| `taran` | village | | `urbus` 15, `windcut-shelf` 25 | A stockaded village nearest the northern labyrinth road |
| `south-pasture` | `field` | 9–12 | `urbus` 20, `windcut-shelf` 30 | Knee-high yellow grass with no cover from a charging herd. A shallow tarn; wild leek and rye; a rise that looks over the herds |
| `windcut-shelf` | `mountain` | 10–13 | `taran` 25, `south-pasture` 30, `redstone-gully` 30 | A long ledge where the wind blows dust straight across the path. Juniper; a view down the cut |
| `redstone-gully` | `mountain` | 11–14 | `windcut-shelf` 30, `north-table` 30, `bullbous-den` 20 | A dry cut between mesas, littered with loose red stone. A spring pool; rock cress |
| `north-table` | `field` | 12–15 | `redstone-gully` 30, `hornet-cave` 30 | Broad grazing ground below the labyrinth mesa. Puffballs and clover |
| `hornet-cave` | `cave` | 13–15 | `north-table` 30, `lapis-labyrinth` 40 | A shallow limestone cave warmed by dense hornet nests. Two store chests |
| `bullbous-den` | `hidden`; `hidden` is true | 14–15 | `redstone-gully` 20 | A trampled hollow behind a split boulder, marked by broken horns. A stone basin of water; a herders' grain chest |
| `lapis-labyrinth` | labyrinth | | `hornet-cave` 40, `taurus-throne` 45 | Blue-veined ramps and chambers built at the scale of horned giants |
| `taurus-throne` | boss room | | | A round hall of pillars and deep hoof-scored grooves |

Chests of the labyrinth, with how hard each is to find: `lapis-sewing-box` (390),
`lower-horn-store` (460), `lapis-die-coffer` (620), `throneward-supply-box` (790).

| Creature | Level | Body now | Already written about it, which your rewrite must leave true |
|---|---|---|---|
| `rocky-cow` | 9 | `ox` | |
| `trembling-ox` | 10 | `ox` | a key from it only if its `horns` are `intact`; leaves shin meat |
| `mesa-goat` | 10 | `quadruped` | leaves flank meat |
| `windwasp` | 10 | `insect` | leaves grubs anglers use as bait |
| `jagged-worm` | 11 | `serpent` | |
| `lesser-taurus-striker` | 12 | `humanoid` | |
| `storm-hornet` | 12 | `insect` | a key from it only if its `right-wing` is `severed` |
| `redstone-burrower` | 13 | `tusker` | leaves belly meat |
| `taurus-ringhurler` | 13 | `humanoid` | |
| `taurus-ironguard` | 14 | `humanoid` | |
| `crag-bull` | 14 | `ox` | wanders nowhere today |
| `bullbous-bow`, the field boss | 15 | `ox` | fought in `bullbous-den`; its `horns`, `severed`, are the key `bullbous-horn` |
| `asterius-the-taurus-king`, the floor boss, named "Asterius The Taurus King" | | `giant` | fought in `taurus-throne`; reward `kingbreaker-axe`; a horn-shaped brace on his `left-arm` comes away with the arm when it is `severed`: the key `asterius-king-horn` |

- **Bulk materials**: common `highland-hide`, `ox-horn`, `windwasp-wing`; uncommon
  `hornet-venom-sac`, `taurus-iron-ring`, `redstone-core`. Each must be left by at least
  one creature, and townsfolk ask for `ox-horn` and `highland-hide` by the handful.
- **Armor a bull-man may wear**: `windward-cap` (head), `highland-jerkin` (torso),
  `taurus-mail-sleeves` (arms), `redstone-greaves` (legs), `mesa-guard` (shield).
- **Shops**, all in `urbus`: `urbus-smith` sells `mesa-fleuret` (rapier), `wind-hook`
  (hand-axe), `herdsman-mace` (mace), `redstone-spear` (spear), `ur-broadblade`
  (greatsword), `taurus-pick` (war-pick). `urbus-armorer` sells the five pieces above: the
  cap and the jerkin are common, the rest uncommon mail and plate. `urbus-general` sells
  `highland-draught`, a quick draught that heals 160, for 120. `urbus-apothecary` sells
  `sting-salve` (160) and `wind-tonic` (200), which do nothing when used.
- **Other weapon, armor and remedy ids taken**: `gale-staff`, `horn-ferrule-spear`,
  `wing-rib-fleuret`, `seal-head-staff`, `bullbous-hook-axe`, `broadback-war-pick`,
  `herd-king-greataxe`, `cooper-s-cap`, `square-rivet-jerkin`, `cress-draught`,
  `strong-cress-draught`.
- **Ingredients a remedy may use**, beside the staples: `rock-cress`, `highland-leek`,
  `white-clover-tips` (greens), `mesa-juniper-berry` (spice), `puffball-buttons`
  (mushroom), `wild-rye-heads` (grain).
- **Dwellings, 24 beds**: in `urbus` `the-cream-room` (2), `the-west-lip-room` (1),
  `the-bath-landing` (2), `the-horn-carver-s-room` (2), the lease `the-redstone-smithy` (4)
  and the house `the-mesa-rim-house` (5); in `taran` `the-trough-loft` (1),
  `the-herder-s-spare-room` (1), `the-rye-attic` (1) and the lease `the-low-pasture-house`
  (5).

### Floor 3, The Wavering Mists: a great misty forest. Levels 13 to 19

Cool, wet and still, with fog under the branches most days. A town grown through three
great hollow trees; forest elves and dark elves at war, their patrols crossing in the mist.

| Zone | Kind | Levels | Ways out (minutes) | About, and what is already there |
|---|---|---|---|---|
| `zumfut` | town | | `dessel` 15, `south-mistwood` 20 | A walled town built through three enormous hollow trees |
| `dessel` | village | | `zumfut` 15, `rootway` 25 | A damp logging village at the edge of the northern roots |
| `south-mistwood` | `forest` | 13–16 | `zumfut` 20, `rootway` 30 | Pale trunks vanish after twenty paces in the standing fog. A river reach under a fallen beech; chestnuts; a clearing of pale trunks |
| `rootway` | `forest` | 14–17 | `dessel` 25, `south-mistwood` 30, `elf-frontier` 30 | A maze of giant roots forming bridges, walls and sudden hollows. Velvet mushrooms and fern |
| `elf-frontier` | `forest` | 15–18 | `rootway` 30, `spider-glade` 30, `moonroot-grove` 20 | Marked trees and abandoned camps show where the two elf patrols cross. Rowan; a gap where the rain comes through |
| `spider-glade` | `forest` | 16–19 | `elf-frontier` 30, `queen-spider-cave` 30 | A clearing roofed in old web, too quiet even for birds. Nettles |
| `queen-spider-cave` | `cave` | 17–19 | `spider-glade` 30, `mist-labyrinth` 40 | A low cave where web sheets divide the passages into chambers. Three chests |
| `moonroot-grove` | `hidden`; `hidden` is true | 18–19 | `elf-frontier` 20 | A ring of silver-barked trees reached only through a false wall of roots. A black pool; beech nuts; a coffer of thread |
| `mist-labyrinth` | labyrinth | | `queen-spider-cave` 40, `treant-sanctum` 45 | A timber and stone tower whose halls are open to drifting fog |
| `treant-sanctum` | boss room | | | A roofless circular court built around a black-rooted stump |

Chests of the labyrinth, with how hard each is to find: `mistwall-sewing-case` (450),
`lower-mist-iron-chest` (510), `frontier-mending-cache` (660).

| Creature | Level | Body now | Already written about it, which your rewrite must leave true |
|---|---|---|---|
| `fog-bat` | 13 | `bat` | leaves breast meat |
| `mist-wolf` | 14 | `quadruped` | leaves rib meat |
| `glassweb-spider` | 14 | `spider` | leaves grubs from its silk nest, used as bait |
| `brood-spider` | 15 | `spider` | leaves leg meat |
| `walking-sapling` | 15 | `plant` | |
| `forest-elf-scout` | 15 | `humanoid` | |
| `greyback-wolf` | 16 | `quadruped` | |
| `dark-elf-skirmisher` | 16 | `humanoid` | |
| `forest-elf-lancer` | 17 | `humanoid` | a key from it only if its `left-arm` is `severed`: a long rivet under the elbow of its sleeve |
| `ironbark-treant` | 18 | `plant` | a key from it only if its `roots` are `intact`: crippling the roots is what anchors it |
| `dark-elf-sentinel` | 18 | `humanoid` | wanders nowhere today |
| `nephila-regina`, the field boss | 19 | `spider` | fought in `queen-spider-cave`; the key `regina-silk-heart` is had only if her `spinnerets` are `intact` when she dies |
| `nerius-the-evil-treant`, the floor boss, named "Nerius The Evil Treant" | | `plant` | fought in `treant-sanctum`; reward `nerius-cleaver`; his `left-vine`, `severed`, is the key `nerius-black-heartwood` |

- **Bulk materials**: common `mist-wolf-pelt`, `greyback-fang`, `glassweb-silk`; uncommon
  `spider-venom-sac`, `ironbark-knot`, `elf-tempered-rivet`. Each must be left by at least
  one creature, and townsfolk ask for `glassweb-silk` and `elf-tempered-rivet`.
- **Armor an elf may wear**: `mist-hood` (head), `wolfhide-coat` (torso),
  `glassweb-bracers` (arms), `elf-mail-chausses` (legs), `barkward-cloak` (cloak).
- **Shops**, all in `zumfut`: `zumfut-smith` sells `fog-needle` (rapier), `root-crescent`
  (curved-sword), `mistwood-staff` (staff), `silk-cutter` (hand-axe), `elf-pike` (spear),
  `blackbark-maul` (hammer). `zumfut-armorer` sells the five pieces above: the hood and
  the coat are common, the rest uncommon. `zumfut-general` sells `mist-draught`, a quick
  draught that heals 195, for 192. `zumfut-apothecary` sells `antivenom-paste` (256) and
  `clear-sight-tonic` (320), which do nothing when used.
- **Other weapon, armor and remedy ids taken**: `sentinel-greatsword`, `root-crook-hammer`,
  `sleeve-rivet-sword`, `weaver-s-beech-staff`, `regina-thread-rapier`,
  `rootfather-splitter`, `grove-silk-greatsword`, `moonroot-silk-hood`,
  `shear-plate-bracers`, `rain-nettle-draught`, `strong-rain-nettle-draught`.
- **Ingredients a remedy may use**, beside the staples: `rain-nettle`, `fern-crozier`
  (greens), `velvet-mushroom` (mushroom), `rowan-fruit` (fruit), `forest-chestnut`,
  `beech-nut` (grain).
- **Dwellings, 24 beds**: in `zumfut` `the-beech-window` (2), `the-weaver-s-high-room` (2),
  `the-still-bath-room` (2), `the-frontier-clerk-s-room` (1), the lease `the-rivet-court`
  (4) and the house `the-beech-fork-house` (5); in `dessel` `the-root-crawl` (1),
  `the-nettle-kitchen-room` (1), `the-mushroom-landing` (1) and the lease
  `the-chestnut-cellar-house` (5).

## 6. What to write

Eight parts, in this order, so that a later part names only ids of §5 and of the parts
before it. The counts are exact.

### `floor-01-bestiary`: 13 cards

| Card | How many | Notes |
|---|---|---|
| `boss` | 1 | Floor 1's field boss, new: the captain of a kobold warband that holds the Town Watch Beat. `humanoid`, `room` `town-watch-beat`, two phases, a false story, one part worth breaking (its `drop` is null). Its `adds` are kobolds of §5 |
| `monster` | 2 | New, for the four deeper levels, with `zones` `["town-watch-beat"]`: not a sixth rank of kobold with a bigger number, but something the kobolds keep or something that moved into the ruins under them. Each leaves bulk of §5 |
| `move` | 9 | Five for the captain, the false story's among them, and two for each new creature |
| `weapon` or `armor` | 1 | The captain's trophy, which is his `reward`: `rare`, its one source `boss-reward` from him |

### `floor-01-places`: 21 cards

| Card | How many | Notes |
|---|---|---|
| `level` | 8 | Orders 1 to 4 as §5 gives them (order 3 is the example of §3). The captain holds order 1, so it is order 2, `kobold-warrens`, that is `barred_by` him. Orders 5 to 8 are new and go down to Illfang's door: each meets the two new creatures or the sentinel in a mix no other level has, and has `chests` `[]` |
| `creature-kinds` | 1 | For the captain and the two new creatures |
| `dwelling` | 12 | 8 let rooms and 4 leases whose `beds` add up to exactly 40. At least 16 of those beds in `town-of-beginnings` and at least 8 in `horunka`; the rest in `tolbana` |

### `floor-02-bestiary`: 56 cards

| Card | How many | Notes |
|---|---|---|
| `monster` | 13 | The eleven ordinary creatures of §5 under their ids and names, and two new ones for the labyrinth. Choose each one's body again where the present one is borrowed, but keep any part §5 names for it. Where a key wants a part `intact` or `severed`, list the part in `breakable` with `drop` null and make it matter. Bull-men carry a held weapon type, hammers and maces before swords, and may wear the armor of §5 |
| `boss` | 2 | `bullbous-bow` as a field boss: two phases, a false story, `breakable` `horns` with `drop` `bullbous-horn`, `reward` its trophy. `asterius-the-taurus-king` as the floor boss: three phases with names of their own, a false story, `breakable` `left-arm` with `drop` `asterius-king-horn`. The one phase with `adds` names the boss's sentinel, a creature of this part |
| `move` | 40 | Two for each of the 13 creatures, five for the field boss, nine for the floor boss. Each boss's count includes its false story's moves. No creature lists a move written for another family |
| `weapon` or `armor` | 1 | Bullbous Bow's trophy, as on floor 1 |

Every creature is placed by the next two parts, the two that wander nowhere today among
them: write `zones` to match.

### `floor-02-country`: 15 cards

| Card | How many | Notes |
|---|---|---|
| `zone` | 6 | `south-pasture`, `windcut-shelf`, `redstone-gully`, `north-table`, `hornet-cave`, `bullbous-den`, each under its id, name, kind and ways out, with new wandering groups from the rewritten creatures. A cave of hornet nests has hornets in it. The den's groups are the herd around the field boss, never the boss |
| `weapon` | 7 | One plain weapon for each type the smith lacks: `sword`, `curved-sword`, `knife`, `greataxe`, `staff`, `halberd`, `hammer`. `common`, sold by `urbus-smith` |
| `armor` | 2 | A `common` piece of `leather`, `hide` or `cloth` for `arms` and one for `legs`, the two slots in which the armorer sells nothing plain. Sold by `urbus-armorer` |

### `floor-02-places`: 31 cards

| Card | How many | Notes |
|---|---|---|
| `level` | 6 | Order 1 takes the id `lapis-labyrinth` and is `barred_by` `bullbous-bow`. Five more, with new ids, climb to the throne. Bull-men hold the tower; the two new creatures are met only above order 3. Each of the four chests of §5 stands on exactly one level, the harder to find the higher |
| `zone-ground` | 6 | One for each zone of `floor-02-country` |
| `creature-kinds` | 1 | For all 15 creatures and bosses of `floor-02-bestiary` |
| `remedy` | 4 | `sting-salve` as an `antidote` and `wind-tonic` as a `tonic`, under those ids and at those prices; and two of other kinds, not both the same. All `sold_by` `urbus-apothecary` |
| `field-tool` | 2 | Of two different kinds, at least one that this floor's creatures make worth carrying. `sold_by` `urbus-apothecary` |
| `dwelling` | 12 | 8 let rooms and 4 leases whose `beds` add up to exactly 42, at least 14 of them in each of `urbus` and `taran` |

### `floor-03-bestiary`: 56 cards

As `floor-02-bestiary`, for floor 3: 13 `monster`, 2 `boss`, 40 `move`, 1 trophy.
`nephila-regina` is the field boss. Her key asks for her spinnerets intact, so list
`spinnerets` in `breakable` with `drop` null and make breaking them worth it: it should
disable what she does with silk. `nerius-the-evil-treant` is the floor boss, `breakable`
`left-vine` with `drop` `nerius-black-heartwood`. The two elf peoples do not fight alike or
carry the same weapon, and an elf may wear the armor of §5.

### `floor-03-country`: 15 cards

As `floor-02-country`: 6 `zone` (`south-mistwood`, `rootway`, `elf-frontier`,
`spider-glade`, `queen-spider-cave`, `moonroot-grove`); 7 `weapon` (`sword`, `knife`,
`mace`, `greatsword`, `greataxe`, `halberd`, `war-pick`, sold by `zumfut-smith`); 2 `armor`
(`common` `arms` and `legs`, sold by `zumfut-armorer`). The Queen Spider Cave has spiders
in it and its groups are the queen's brood, never the queen. The hidden grove is quiet: one
or two rare things live there.

### `floor-03-places`: 31 cards

As `floor-02-places`: 6 `level` (order 1 takes the id `mist-labyrinth` and is `barred_by`
`nephila-regina`; elves of both peoples hold the tower; the three chests of §5 each on one
level); 6 `zone-ground`; 1 `creature-kinds`; 4 `remedy` (`antivenom-paste` as an
`antidote`, `clear-sight-tonic` as a `tonic`, and two of other kinds, all `sold_by`
`zumfut-apothecary`); 2 `field-tool`; 12 `dwelling` (8 let rooms and 4 leases, 42 beds, at
least 14 in each of `zumfut` and `dessel`).

### What makes these cards good

- **A boss is two or three fights and a lie.** Each phase changes what the party must do,
  not how hard it is hit. The false story names a pattern that would fit the creature, and
  its moves share their first cue with real ones.
- **A level is worth a chart.** Something on it is worth knowing before going: a stair that
  hides, ground that kills, the one place something is met.
- **A place is a choice.** The bath and the long walk; the forge and the noise; cheap and
  cold. Two rooms that differ only in rent are one room. Among a floor's twelve, some are
  for one person and some for six, in more than one part of each town.
- **A remedy is a choice of belt.** This floor's venom, this floor's wind and falls, this
  floor's long fights. Say in `describe` what it is no use for.
- **A floor is itself.** The mesa's hazards are wind and drop; the forest's are fog, web
  and what waits in it. Nothing of one floor turns up on another.

## 7. The answer

- **One JSON document**, as a file named `floors-1-3.json`, and nothing else in it:
  `{"parts": [{"part": "floor-01-bestiary", "cards": [ ... ]}, ... ]}`, with the eight parts
  in the order of §6.
- Every card is an object with `"card": "<kind>"` and exactly the fields of its shape. No
  comments, no trailing commas, no extra fields, no `...`.
- A part holds only the kinds §6 lists for it.
- Beside the file, reply with one line for each part counting its cards by kind, and
  nothing more: no commentary, no design notes.

## 8. Before you answer, check

- The document parses, has eight parts in order, and each part's count by kind is §6's:
  13, 21, 56, 15, 31, 56, 15, 31, which is 238.
- Every id is lower-case words joined by hyphens. Every new id is unique in the document
  and is none of §5's. Every card written under an existing id has exactly that id.
- Every id a card refers to is in §5 or is defined in the same part or an earlier one.
- Every number is within §4, and every word from a closed list is spelled as §5 spells it.
- Every creature is met: it is in the `encounters` of a zone or a level, or it is a boss, or
  it is a boss's `adds`. Its `zones` say the same. No boss is in any `encounters`.
- Every `breakable.part` is a part of the creature's body plan, and every `disables` and
  every phase move is in that creature's `moves`. The parts §5 names are still on the
  bodies that have keys.
- Every rumor move is in the boss's `moves`, in none of its phases, and has a
  `lookalike_of`; the pair's first cue is the same cue id.
- Every bulk material of floors 2 and 3 is in some creature's `drops`.
- Levels are numbered from 1 with bands and stairs that never fall; exactly one level a
  floor has `barred_by`; every chest of §5 is on exactly one level.
- Each floor's dwellings add up to its beds: 40, 42, 42.
- No two descriptions could be swapped between their cards.
