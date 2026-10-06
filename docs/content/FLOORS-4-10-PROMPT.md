# Content request: what floors 4 to 10 still need

> Sized to be answered a run of floors at a time: 1057 lines (the limit is about 1,300); 102 cards a floor
> and 104 on floor 10, 716 in all.
> Leave this note out when sending.

You are writing game content for a fantasy simulation. Your output is data, not prose:
**JSON "content cards" for floors 4 to 10, three parts a floor**, in exactly the shapes of
§3, each part returned as one JSON file (§7). A program reads and checks them. A card that
does not match its shape, breaks a bound of §4 or names an id that does not exist is
rejected. Read all of this first.

**You may be asked for a run of floors, not all seven**: "write floors 4 to 6", then later
"write floors 7 to 10". Everything here holds for either; write only the floors you are
asked for, each from its own section of §5 and its own row of §6. A later run agrees with
an earlier one: its new ids are none of the earlier run's, and its creatures take no pair
of body and doctrine the earlier run took (§5). You are given the earlier run's reply
lines for that.

## 1. The game, and what you are for

A few thousand people are trapped in a sword-fighting world: a floating castle of a hundred
floors, each a land of its own about ten kilometres across. Dying in the game is dying. To
go up a floor, players cross it, kill the **field boss** that bars the way into its
labyrinth tower, climb the tower level by level, and kill the **floor boss** in the room at
the top. The simulation follows two hundred of them as individuals, each with beliefs that
can be wrong, a trade, friends and a room somewhere. Every card you write is read by rules
and ends up in someone's biography.

The first three floors are finished. Floors 4 to 10 have their towns and zones, a first
draft of their creatures and bosses, their shops, and their whole life (what is caught,
cooked, made, read and lived in). §5 lists what your cards must name or agree with. This
request is for what those seven floors still lack:

- **Creatures and bosses, rewritten.** Today they are one script with the nouns changed:
  every armed thing carries the same sword, a heron drops serpent fangs, a gargoyle has a
  bird's body, and all seven bosses call their phases "Opening Measure", "Broken Rhythm"
  and "Last Gate". You rewrite each under its id and name, and add two creatures to each
  labyrinth.
- **A field boss for each floor.** Each has one written as an ordinary creature.
- **Labyrinths as levels**: six on each floor where there is one place. With them, each
  floor's open country, re-peopled to fit the rewritten creatures, and what its ground is.
- **What the shops lack**: a plain weapon of every type the smith does not sell, plain
  armor for arms and legs, a shelf of remedies and field tools in place of two things that
  are sold and do nothing; and **more beds**: the dwellings were written for a world a
  third this size.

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

**What a creature leaves.** *Bulk* materials are fuel for crafts, six kinds a floor; each
creature leaves the ones it is made of. *Keys* are rare named things taken from one
creature only if the fight left a named part of its body `intact`, `broken` or `severed`.
The keys of these floors are already written. §5 says which creature and which part each
one needs: your rewrite keeps that part on the body, and makes the condition cost the
hunter something (sparing the neck of a thing that strikes with it; cutting a hand from a
thing that never lowers its guard). **A boss's key is had by breaking the part**: the part
is in the boss's `breakable` with the key as its `drop`.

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
You say how each is made in its card; you write no recipe cards, and none for the plain
gear either.

**A place to live.** Above an inn's bunk come named places: a **let room** in someone's
house, paid weekly, and a **lease**, a house or shop shared among its beds. Each is scarce
and has a reason to want it and a reason not to. A company that becomes a guild wants a
lease as its hall.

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
  other, across all the floors of your answer, and near-copies are refused. The drafts you
  replace say "belongs to the family of Floor 4" and "watch its late tell" of everything:
  write nothing of that sort.
- **No two creatures fight alike.** Vary doctrine, group size, how they open, what they do
  when losing, which part matters. A family (the fish-men, the lizards, the apes, the
  hounds) shares a look, not a script. A `tell` is the one sentence a veteran would give a
  newcomer, and it is true of the card.
- Nothing declares an outcome: no "the hall where the guild will fall".
- Where Sword Art Online and Sword Art Online: Progressive establish something about these
  floors, use it. Where they are silent, choose plainly and do not claim canon. The ids
  and names of §5 outrank the source, and nobody in the game knows its later story.

## 3. The shapes

Types are for precision; your output is JSON. `T | null` may be null, `T[]` is a list.
**Every field is required**: write `null` or `[]` where a shape allows it. Comments are
notes to you. Each example is a card of floor 2 or 3 as it was accepted, to show the shape
and the level of detail. None of them is to be written again.

### `move`: one technique of a creature

```ts
type Tell   = { at: number /* ticks after the move starts; below startup; never falling */, cue: string /* an id; a new one begins with the creature's name */,
                looks_like: string /* a noun phrase: "the axe going up overhead" */, specificity: number /* 1-3 */ };
type Effect = { effect: "apply-status", status: string, ticks: number, on_self: boolean, chance: number /* permille, 1-1000 */ }
            | { effect: "drain", gauge: string, amount: number } | { effect: "push", bands: number }
            | { effect: "summon", monster: string, count: number } | { effect: "heal", amount: number /* permille of its own vitality */ };
type Move   = { card: "move", id: string /* begins with its creature's name, or a word of it */, name: string /* what an onlooker would call it: "plunging sting" */,
                known_as: null, user: "natural", kind: string /* move kind, §5 */, channel: string | null /* null only if damage is 0 */,
                damage: number, accuracy: number, startup: number, active: number, recovery: number, stamina: number, cooldown: number,
                aimable: boolean /* can be placed on a chosen body part */, area: boolean /* catches everyone in reach */, min_proficiency: 0, interruptible: boolean,
                effects: Effect[], tells: Tell[], lookalike_of: string | null, verbs: string[] /* three or more, third person past */, description: string };
```

```json
[{"card": "move", "id": "forest-elf-scout-mist-thrust", "name": "thrust out of the mist", "known_as": null, "user": "natural", "kind": "skill", "channel": "pierce", "damage": 1600,
  "accuracy": 5, "startup": 14, "active": 2, "recovery": 24, "stamina": 13, "cooldown": 0, "aimable": true, "area": false, "min_proficiency": 0, "interruptible": true, "effects": [],
  "tells": [{"at": 0, "cue": "forest-elf-scout-mist-stilling", "looks_like": "the mist going still at shoulder height", "specificity": 1}, {"at": 9, "cue": "forest-elf-scout-spear-showing",
  "looks_like": "a spearhead showing through the grey", "specificity": 3}], "lookalike_of": null, "verbs": ["thrust", "spitted", "transfixed"], "description": "Stands motionless in the fog until the patrol is past, then puts the spear through the last walker's back from two paces."},
 {"card": "move", "id": "forest-elf-scout-fall-back", "name": "step back into the fog", "known_as": null, "user": "natural", "kind": "mobility", "channel": null, "damage": 0, "accuracy": 0,
  "startup": 8, "active": 1, "recovery": 14, "stamina": 6, "cooldown": 120, "aimable": false, "area": false, "min_proficiency": 0, "interruptible": false, "effects": [{"effect": "push",
  "bands": 1}], "tells": [{"at": 0, "cue": "forest-elf-scout-mist-stilling", "looks_like": "the mist going still at shoulder height", "specificity": 1}], "lookalike_of": "forest-elf-scout-mist-thrust",
  "verbs": ["melted from", "slipped from", "gave ground before"], "description": "Takes one quiet step backwards into thicker fog instead of thrusting, leaving the spear's line empty for whoever rushed it."}]
```

### `monster`: one creature

```ts
type Protection = { slash: number, pierce: number, blunt: number, fire: number };
type Monster = { card: "monster", id: string, name: string, plural: string, floor: number,
                 zones: string[] /* every open-country zone whose `zone` card meets it, and the floor's labyrinth id if any level does */,
                 level: number, role: string /* §5 */, body: string /* body plan, §5 */, bulk: number,
                 attributes: { might: number, agility: number, endurance: number, perception: number, will: number, experience: number },
                 natural_weapons: { id: string /* begins with the creature's id */, name: string, type: string /* a creature weapon type, or a held type for something armed; §5 */,
                                    power: number, channel: string, accuracy: number, penetration: number }[] /* one or two */,
                 wears: string[] /* armor ids of its floor's section; [] for a beast */, hide: Protection | null /* its own hide; null if it wears armor */,
                 moves: string[] /* the moves you wrote for it; its weapon type's plain attack comes with the weapon */,
                 behavior: { doctrine: string /* §5 */, boldness: number, retreat_below: number /* 0 fights to the death */, focus: "nearest" | "weakest" | "threat",
                             notes: string /* what it does that the doctrine does not say; and what it fears or will not cross, if anything */ },
                 group_min: number, group_max: number, resists: { channel: string, share: number }[], weak_to: { channel: string, share: number }[],
                 breakable: { part: string /* of its body plan */, drop: string | null /* a key, for a boss's part only */, disables: string[] /* its moves lost with the part */ }[],
                 drops: { item: string /* a bulk material of its floor, §5 */, chance: number, quantity: 1 }[],
                 col_min: number, col_max: number, world: { hp: number, attack: 0, defense: 0 },
                 lore: string /* two sentences: what it is, and what meeting one is like */, tell: string, verbs: string[] /* three or more */ };
```

```json
{"card": "monster", "id": "forest-elf-scout", "name": "Forest Elf Scout", "plural": "Forest Elf Scouts", "floor": 3, "zones": ["elf-frontier", "mist-labyrinth"], "level": 15, "role": "skirmisher",
 "body": "humanoid", "bulk": 850, "attributes": {"might": 9, "agility": 14, "endurance": 8, "perception": 15, "will": 10, "experience": 15}, "natural_weapons": [{"id": "forest-elf-scout-spear",
 "name": "spear", "type": "spear", "power": 5, "channel": "pierce", "accuracy": 4, "penetration": 200}], "wears": ["mist-hood"], "hide": null, "moves": ["forest-elf-scout-mist-thrust",
 "forest-elf-scout-fall-back"], "behavior": {"doctrine": "skilled", "boldness": 600, "retreat_below": 350, "focus": "weakest", "notes": "Leads with the single thrust from the fog and is gone if the thrust fails to kill; it will not stand a second exchange and never follows into the open."},
 "group_min": 1, "group_max": 2, "resists": [], "weak_to": [], "breakable": [{"part": "right-arm", "drop": null, "disables": ["forest-elf-scout-mist-thrust"]}], "drops": [{"item": "mist-wolf-pelt",
 "chance": 500, "quantity": 1}, {"item": "elf-tempered-rivet", "chance": 250, "quantity": 1}], "col_min": 150, "col_max": 240, "world": {"hp": 720, "attack": 0, "defense": 0}, "lore": "A forest elf of the outer patrols, grey-cloaked and patient, who watches the frontier crossings for days without moving. It kills with one spear-thrust from the fog and carries the news home before the body is cold.",
 "tell": "Still mist at shoulder height is not mist: put your back to a trunk until it moves or shows steel.", "verbs": ["spitted", "thrust through", "evaded"]}
```

### `boss`: a field boss or a floor boss

```ts
type Boss = { card: "boss", id: string, title: string /* its full name; the creature's `name` is the same */, floor: number, room: string /* the zone it is fought in */,
              creature: Monster /* the boss as a creature: every field of a monster except `card`; same id; role "field-boss"; `zones` is its room alone */,
              phases: { below: number /* permille of its life at which the phase begins; 1000 for the first, each lower than the last */,
                        pattern: string /* the name people use for it */, moves: string[] /* from creature.moves */,
                        adds: { monster: string, count: number, per_raiders: number /* that many for every this many raiders; 0 for a fixed number */ } | null,
                        status: string | null /* a status of §5 the phase puts on the boss */, behavior: string /* how its fighting changes */ }[],
              rumor: { phase: number /* the phase the false story is about, from 1 */, believed: string /* a pattern name no phase has */,
                       moves: string[] /* in creature.moves and in no phase; each a `lookalike_of` a move of that phase */ },
              reward: string /* an item id */, recommended_party: number, recommended_level: number };
```

```json
{"card": "boss", "id": "bullbous-bow", "title": "Bullbous Bow", "floor": 2, "room": "bullbous-den", "creature": {"id": "bullbous-bow", "name": "Bullbous Bow", "plural": "Bullbous Bows",
 "floor": 2, "zones": ["bullbous-den"], "level": 15, "role": "field-boss", "body": "ox", "bulk": 3200, "attributes": {"might": 17, "agility": 9, "endurance": 16, "perception": 10,
 "will": 12, "experience": 15}, "natural_weapons": [{"id": "bullbous-bow-horns", "name": "great bowed horns", "type": "horn", "power": 8, "channel": "pierce", "accuracy": 0, "penetration": 350},
 {"id": "bullbous-bow-tail", "name": "knotted tail", "type": "tail", "power": 5, "channel": "blunt", "accuracy": 0, "penetration": 150}], "wears": [], "hide": {"slash": 5, "pierce": 4,
 "blunt": 3, "fire": 1}, "moves": ["bullbous-bow-gore-sweep", "bullbous-bow-trample-round", "bullbous-bow-horn-hook", "bullbous-bow-bellow-charge", "bullbous-bow-false-paw"], "behavior": {"doctrine": "bold",
 "boldness": 900, "retreat_below": 0, "focus": "threat", "notes": "Holds the hollow's middle and turns on whoever has hurt him most, whatever it costs. The herd scatters when he bellows and the ironguard of the ramps comes at his call."},
 "group_min": 1, "group_max": 1, "resists": [{"channel": "pierce", "share": 400}], "weak_to": [{"channel": "slash", "share": 300}], "breakable": [{"part": "horns", "drop": "bullbous-horn",
 "disables": ["bullbous-bow-horn-hook"]}], "drops": [], "col_min": 0, "col_max": 0, "world": {"hp": 2400, "attack": 0, "defense": 0}, "lore": "A bull twice the weight of any herd ox, his horns grown out and thickened from years of scraping the split boulder. He stands over the hollow's water basin and lets whoever comes walk the whole trampled slope down to him.",
 "tell": "When the dust line is pawed, watch the shoulders and not the foot: hunched shoulders mean the horns are coming, and a head turned to the basin means only a drink.", "verbs": ["gored",
 "trampled", "hooked"]}, "phases": [{"below": 1000, "pattern": "Pawing the Dust", "moves": ["bullbous-bow-gore-sweep", "bullbous-bow-trample-round"], "adds": null, "status": null,
 "behavior": "Holds the middle of the hollow and trades the sweep and the circling round for whoever holds the slope."}, {"below": 450, "pattern": "Hook and Guard", "moves": ["bullbous-bow-horn-hook",
 "bullbous-bow-bellow-charge"], "adds": {"monster": "taurus-ironguard", "count": 1, "per_raiders": 4}, "status": "berserk", "behavior": "Sets his horns on the boulder, calls the guard down from the ramps, and runs through whoever shouted last without guarding himself at all."}],
 "rumor": {"phase": 1, "believed": "Dust and Turn", "moves": ["bullbous-bow-false-paw"]}, "reward": "bullbous-horn-maul", "recommended_party": 8, "recommended_level": 15}
```

### `zone`: a stretch of open country

```ts
type Zone = { card: "zone", id: string, floor: number, name: string, kind: string /* as §5 gives it */, safe: false, hidden: boolean, level_min: number, level_max: number,
              description: string /* one or two sentences: what it looks and sounds like */, connects: { to: string, minutes: number }[] /* as §5 gives them */,
              encounters: { monster: string, count_min: number, count_max: number, weight: number /* relative; make a zone's weights add to 100 */ }[],
              encounters_per_hour: number, inn_price: null };
```

```json
{"card": "zone", "id": "redstone-gully", "floor": 2, "name": "Redstone Gully", "kind": "mountain", "safe": false, "hidden": false, "level_min": 11, "level_max": 14, "description": "A dry cut between two mesas floored with loose red stone that slides underfoot. A spring pool gathers at its narrow end, with rock cress growing in the damp around it.",
 "connects": [{"to": "windcut-shelf", "minutes": 30}, {"to": "north-table", "minutes": 30}, {"to": "bullbous-den", "minutes": 20}], "encounters": [{"monster": "jagged-worm", "count_min": 1,
 "count_max": 2, "weight": 30}, {"monster": "lesser-taurus-striker", "count_min": 1, "count_max": 3, "weight": 35}, {"monster": "redstone-burrower", "count_min": 1, "count_max": 2,
 "weight": 35}], "encounters_per_hour": 2, "inn_price": null}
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

A shop weapon, a shop piece of armor and a trophy:

```json
[{"card": "weapon", "id": "mesa-plain-sword", "name": "Mesa Plain Sword", "type": "sword", "floor": 2, "rarity": "common", "power": 3, "channel": "slash", "accuracy": 0, "penetration": 120,
  "durability": 180, "encumbrance": 5, "upgrade_cap": 5, "buy_price": 270, "sell_price": 90, "sources": [{"how": "shop", "from": "urbus-smith"}], "flavor": "A straight urbus-forged blade with a horn grip, made for close work among cattle that shy at anything bright."},
 {"card": "armor", "id": "mesa-hide-bracers", "name": "Mesa Hide Bracers", "floor": 2, "rarity": "common", "slot": "arms", "class": "hide", "protection": {"slash": 4, "pierce": 3,
  "blunt": 5, "fire": 0}, "coverage": 780, "encumbrance": 4, "durability": 172, "buy_price": 840, "sell_price": 280, "sources": [{"how": "shop", "from": "urbus-armorer"}], "flavor": "Layered ox hide sewn with horn toggles, cut to turn a grazing horn without catching on rope."},
 {"card": "weapon", "id": "bullbous-horn-maul", "name": "Bullbous Horn Maul", "type": "hammer", "floor": 2, "rarity": "rare", "power": 4, "channel": "blunt", "accuracy": 0, "penetration": 250,
  "durability": 180, "encumbrance": 8, "upgrade_cap": 5, "buy_price": null, "sell_price": 520, "sources": [{"how": "boss-reward", "from": "bullbous-bow"}], "flavor": "A maul headed with one horn of Bullbous Bow, heavy enough that the swing finishes what the aim begins."}]
```

### `level`: one level of a labyrinth

```ts
type Level = { card: "level", id: string, name: string, floor: number, labyrinth: string /* the floor's labyrinth id, §5 */, order: number /* from 1 */,
               level_min: number, level_max: number, stair_difficulty: number /* to find the way on from here; the last level's finds the boss room */,
               barred_by: string | null /* the field boss's id on the first level; null elsewhere */,
               describe: string /* two sentences: what it looks and sounds like */, ground: string[] /* one to three, §5 */,
               encounters: { monster: string, count_min: number, count_max: number, weight: number }[] /* its wandering groups; weights add to 100 */,
               encounters_per_hour: number, chests: string[] /* chests of this labyrinth (§5) that stand on this level; [] if none */,
               holds: string /* one sentence: what is hidden on this level and on no other, and worth knowing before going */ };
```

```json
{"card": "level", "id": "wind-shaft-stairs", "name": "Wind Shaft Stairs", "floor": 2, "labyrinth": "lapis-labyrinth", "order": 4, "level_min": 14, "level_max": 16, "stair_difficulty": 410,
 "barred_by": null, "describe": "A vertical shaft cut through the mesa cap lets the sky in, with stairs winding round its walls past juniper roots. Gusts climb the shaft without warning and throw dust across the steps, so the edge rail is polished by gripping hands.",
 "ground": ["heights", "loose-footing"], "encounters": [{"monster": "taurus-ironguard", "count_min": 1, "count_max": 2, "weight": 35}, {"monster": "lapis-winder", "count_min": 1,
 "count_max": 3, "weight": 40}, {"monster": "vein-tender", "count_min": 1, "count_max": 2, "weight": 25}], "encounters_per_hour": 2, "chests": ["lapis-die-coffer"], "holds": "A ledge curtained by juniper roots halfway up stays out of the gusts, and its worn footholds mark the only safe rest above the shaft floor."}
```

### `zone-ground` and `creature-kinds`: what a place and a creature are, for those who fear them

```ts
type ZoneGround    = { card: "zone-ground", zone: string, ground: string[] /* one to three, §5 */, note: string /* one sentence: what makes it so, and what the air and weather do there */ };
type CreatureKinds = { card: "creature-kinds", floor: number, of: { creature: string, kinds: string[] /* one to three, §5 */ }[] /* every creature and boss of the floor */ };
```

```json
[{"card": "zone-ground", "zone": "redstone-gully", "ground": ["narrow", "loose-footing"], "note": "A dry cut floored with loose red stone that slides underfoot, with walls that throw back heat and funnel every gust into dust."},
 {"card": "creature-kinds", "floor": 2, "of": [{"creature": "mesa-goat", "kinds": ["beast"]}, {"creature": "taurus-ironguard", "kinds": ["taurus", "humanoid"]}, {"creature": "bullbous-bow",
  "kinds": ["beast"]}]}]
```

### `remedy` and `field-tool`: the shelf

```ts
type Mix    = { id: string | null /* an ingredient of the floor's section, or a staple */, group: string | null /* or any of a food group; exactly one of the two is not null */, qty: number };
type Making = { craft: string, station: string, difficulty: number, minutes: number, makes_qty: number,
                ingredients: Mix[], fuel: { stock: string, amount: number }[], parts: { id: string /* a part, §5 */, qty: number }[] };
type Remedy = { card: "remedy", id: string, name: string, floor: number, rarity: "common" | "uncommon", kind: string /* remedy kind, §5, which says which fields below it sets */,
                describe: string /* what it is, and what it is no use for */, heals: number | null, over_ticks: number | null, treats: string | null /* the status it ends */,
                gives: string | null /* the status it puts on whoever takes it */, lasts_ticks: number | null, price: number, sold_by: string[] /* the floor's apothecary alone */, making: Making };
type FieldTool = { card: "field-tool", id: string, name: string, floor: number, rarity: "common" | "uncommon", kind: string /* field tool kind, §5 */, describe: string,
                   puts: string /* the status it puts on what it catches */, lasts_ticks: number, price: number, sold_by: string[], making: Making };
```

```json
[{"card": "remedy", "id": "sting-salve", "name": "Sting Salve", "floor": 2, "rarity": "common", "kind": "antidote", "describe": "Rock cress pounded with salt pork fat into a green paste that draws hornet venom from a sting. It cools the swelling but sets no bone and closes no cut.",
  "heals": null, "over_ticks": null, "treats": "poisoned", "gives": null, "lasts_ticks": 600, "price": 160, "sold_by": ["urbus-apothecary"], "making": {"craft": "mixing", "station": "still",
  "difficulty": 140, "minutes": 60, "makes_qty": 2, "ingredients": [{"id": "rock-cress", "group": null, "qty": 3}, {"id": "salt", "group": null, "qty": 1}], "fuel": [], "parts": []}},
 {"card": "field-tool", "id": "windwasp-snare", "name": "Windwasp Snare", "floor": 2, "rarity": "common", "kind": "net", "describe": "A cord net weighted with taurus-iron slugs, sized to throw over a swooping windwasp. It tangles wings for a breath but cuts nothing and smokes nothing out.",
  "puts": "netted", "lasts_ticks": 220, "price": 180, "sold_by": ["urbus-apothecary"], "making": {"craft": "tailoring", "station": "loom", "difficulty": 150, "minutes": 90, "makes_qty": 1,
  "ingredients": [], "fuel": [{"stock": "fibre", "amount": 8}, {"stock": "metal", "amount": 2}], "parts": []}}]
```

### `dwelling`: a named place to live

```ts
type Dwelling = { card: "dwelling", id: string, name: string, floor: number, zone: string /* a town or village */, rung: "let-room" | "lease",
                  rent_weekly: number, price: null, beds: number, comfort: number, features: string[] /* §5; no feature twice */, furnish_slots: number,
                  describe: string /* what it is and the reason to want it */, drawback: string /* the reason not to */ };
```

```json
{"card": "dwelling", "id": "the-juniper-room", "name": "The Juniper Room", "floor": 2, "zone": "urbus", "rung": "let-room", "rent_weekly": 640, "price": null, "beds": 3, "comfort": 4,
 "features": ["kitchen", "garden"], "furnish_slots": 5, "describe": "A juniper-beamed room behind a baker's oven, warm through the night from the day's firing. Lodgers get hot ryecakes when the bake runs long.",
 "drawback": "Juniper smoke hangs low on still mornings and the oven door bangs until the bread is out."}
```

## 4. The bounds

All are checked. "Permille" is 0 to 1000. F4 to F10 are the floors.

| Creatures and bosses | Bound |
|---|---|
| `level` | a rewritten creature within 1 of its level in §5; a new one, a field boss and a floor boss as the table below |
| `attributes` | 1–20 each. A new adventurer has 6–7 in each; an armored guard of these floors 12/10/8/10/12 (might, agility, endurance, perception, will); a boss 16–18 in what it is best at. `experience` is about the level, at most 20 |
| `bulk` | permille of a grown person, above 0: a wasp 120–700, a wolf 750, a big man 950, an ox 2600, a field boss 1800–5500, a floor boss 9000–14000 |
| natural weapon | `power` 1–10 against its own level: 5 ordinary, 8 a brute's main weapon, 2 a nuisance. `accuracy` −10 to 10, `penetration` 0–400 |
| `hide`, per channel | 0–12: soft hide 1–3; scale, shell or bark 5–8; stone 8–11 |
| `boldness`, `retreat_below`, `share`, `chance` | permille |
| `group_min`–`group_max` | within 1–6; a boss 1–1 |
| `moves` | an ordinary creature exactly two; a field boss five; a floor boss nine. A boss's count includes its false story's |
| `drops` | one to three bulk materials of the floor; `chance` 400–700 for a common one, 150–400 for an uncommon one. A boss has none |
| `col_min`–`col_max` | as the table below; an elite's `col_max` up to half again; a boss 0–0 |
| `world.hp` | 48 a level, give or take a tenth. **An elite 72 a level**, give or take a tenth. A field boss 144–192 a level; a floor boss 384–480 a level |
| phases | a field boss has two, the second `below` 400–500; a floor boss three. Exactly one phase of each boss has `adds`, a creature of the same floor's bestiary part |
| `recommended_party` / `recommended_level` | field boss 6–12, floor boss 18–24 / the top of the floor's level range |

| Moves | Bound |
|---|---|
| `damage` | permille of an ordinary blow: basic 1000; skill 1300–1800; heavy 2400–3600; area 900–1500; 0 for one that does none. A defensive, mobility or utility move may do any |
| `startup` / `active` / `recovery` | 6–36 / 1–3 / 12–44. A quick thrust 7/1/12; a plain cut 10/2/18; a skill lands in 12–18 and recovers in 22–30; a heavy move lands in 20–36 |
| `accuracy` | −20 to 20 |
| `stamina` / `cooldown` | 0–30 / 0–600: basic 5–8, skill 12–20, heavy 12–18. Every heavy or area move has a cooldown of 200–400 |
| `tells` | every move with `damage` of 1500 or more has at least one; each `at` is below `startup` and none is below the one before |
| an effect's `ticks` / a `heal` | 20–240 / at most 1000 |

| Places | Bound |
|---|---|
| a zone's `level_min`–`level_max` | its band in §5, or one either way |
| `encounters` | two to four entries a zone or level, **each count within 1–4**; no two zones or levels of a floor with the same list |
| `encounters_per_hour` | 1–4 |
| a level's `level_min`–`level_max` | two or three levels wide, never falling as `order` rises, within the floor's band below |
| `stair_difficulty` | order 1 as the table below. Each level after is 30–50 above the one before |

By floor:

| | F4 | F5 | F6 | F7 | F8 | F9 | F10 |
|---|---|---|---|---|---|---|---|
| the floor's levels, and their top | 17–23, 23 | 21–27, 27 | 25–31, 31 | 29–35, 35 | 33–39, 39 | 37–43, 43 | 41–48, 48 |
| `level` of a new creature | 22–24 | 26–28 | 30–32 | 34–36 | 38–40 | 42–44 | 47–49 |
| `level` of the field boss / the floor boss | 23 / 24 or 25 | 27 / 28 or 29 | 31 / 32 or 33 | 35 / 36 or 37 | 39 / 40 or 41 | 43 / 44 or 45 | 48 / 49 or 50 |
| `col_min`–`col_max` | 204–408 | 328–656 | 524–1048 | 838–1676 | 1342–2684 | 2148–4296 | 3436–6872 |
| a shop weapon's `power` / `buy_price` | 5 / 614–768 | 6 / 983–1229 | 7 / 1573–1966 | 8 / 2517–3146 | 9 / 4027–5033 | 10 / 6442–8053 | 11 / 10308–12885 |
| a trophy's `power` (weapon), `rarity` `rare`, `buy_price` null / `sell_price` | 6 / 1020–1600 | 7 / 1640–2560 | 8 / 2620–4100 | 9 / 4190–6550 | 10 / 6710–10490 | 11 / 10740–16780 | 12 / 17180–26840 |
| weapon `durability` | 205–250 | 230–270 | 250–295 | 270–315 | 295–340 | 315–360 | 340–380 |
| plain armor: `protection` per channel / `durability` / `buy_price` | 4–6 / 220–240 / 2023–2410 | 4–6 / 250–270 / 3237–3850 | 4–6 / 275–295 / 5180–6160 | 4–6 / 305–325 / 8288–9860 | 4–6 / 330–350 / 13261–15780 | 4–6 / 360–380 / 21217–25250 | 4–6 / 390–410 / 33947–40400 |
| a trophy that is armor: `protection` per channel | 7–9 | 7–9 | 7–9 | 8–10 | 8–10 | 8–10 | 8–10 |
| remedy and field tool `price` | 210–670 | 330–1080 | 530–1720 | 850–2750 | 1360–4400 | 2180–7050 | 3490–11270 |
| a slow draught's `heals` | 460 | 530 | 600 | 670 | 740 | 810 | 880 |
| `making.difficulty`, common / uncommon | 120–270 / 320–470 | 160–310 / 360–510 | 200–350 / 400–550 | 240–390 / 440–590 | 280–430 / 480–630 | 320–470 / 520–670 | 360–510 / 560–710 |
| let room `rent_weekly` | 614–1843 | 983–2949 | 1572–4718 | 2516–7549 | 4026–12079 | 6442–19327 | 10307–30923 |
| lease `rent_weekly` (the whole house) | 3686–9830 | 5898–15728 | 9437–25165 | 15099–40265 | 24159–64424 | 38654–103079 | 61847–164926 |
| `stair_difficulty` of order 1 | 290–440 | 320–470 | 350–500 | 380–530 | 410–560 | 440–590 | 470–620 |
| a level's band lies within | 21–24 | 25–28 | 29–32 | 33–36 | 37–40 | 41–44 | 46–49 |

Everywhere: weapon `accuracy` −10 to 10, `penetration` 0–350, `encumbrance` 2 (a knife) to
12 (a greataxe); armor `coverage` 700–850, `encumbrance` 3–7, `fire` 0–1 on a plain piece;
a shop thing's `sell_price` is a third of its `buy_price`. A slow draught's `over_ticks` is
1200–3600. `lasts_ticks`: a net 150–300, smoke 300–600, fire 60–200, a coated edge
300–600, a tonic 400–900, an antidote that keeps the poison off afterwards 300–1200.
`making.minutes` 20–120, `makes_qty` 1–4. Dwelling `beds` 1–6, `comfort` 1–5,
`furnish_slots` 2–8: a garret is 1/1/2, a good let room 2/3/4, a lease 4–6/3/6.

## 5. What already exists

Refer to all of it by id. Define none of it again, except what §6 tells you to write **under
its existing id**: the creatures, bosses and zones, a labyrinth's first level, and two
remedies a floor. **Spell an existing id exactly as this section spells it**; do not make
it again from the name (it is `boatmans-tonic` here and `captain-s-net-ring` there, and
both are right). A name is its id with spaces and capitals unless given. Your new ids are
lower-case words joined by hyphens, each begins as its shape says, and none is an id below
or an id of an earlier run.

### Closed lists

| List | Values |
|---|---|
| held weapon type | `sword` `curved-sword` `rapier` `knife` `spear` `mace` `hammer` `staff` `hand-axe` `greataxe` `greatsword` `halberd` `war-pick`; and on floor 10 only, for a creature or a boss and never for a shop, `katana` |
| creature weapon type | `bite` `wolf-jaws` `claw` `horn` `tusk` `sting` `mandible` `beak` `tail` `lash` `slam` `breath` (fire) |
| role | `fodder` `skirmisher` `bruiser` `pack-hunter` `ambusher` `guardian` `swarm` `elite` `field-boss` (a boss's creature, and nothing else) |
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
torso, head, left-arm*, left-hand*, right-arm*, right-hand*, left-leg*, right-leg*.
`giant`: torso, head, left-arm*, right-arm*, left-leg, right-leg. `quadruped` and
`tusker`: body, head, left-foreleg*, right-foreleg*, left-hindleg*, right-hindleg*.
`burrower`: back, snout, left-digger*, right-digger*, left-hindleg*, right-hindleg*.
`ox`: body, head, horns*, forelegs, hindlegs, tail*. `insect`: thorax, head, abdomen,
left-wing*, right-wing*. `spider`: abdomen, thorax, head, left-legs, right-legs,
spinnerets*. `serpent`: body, head, neck, tail*. `bat` and `bird`: body, head,
left-wing*, right-wing*, legs. `lizard`: body, head, forelegs, hindlegs, tail*. `turtle`:
body, shell, head, forelegs, hindlegs. `plant`: stalk, bulb, left-vine*, right-vine*,
roots. `fish`: body, head, fins*, tail*. `ooze`: body, core, pseudopods. There are no
others: a crab is a `turtle` or a `spider`, a wyvern a `bird` or a `bat`, and a boss made
of stone blocks takes the plan whose parts it most nearly has.

**Doctrines.** `bold`: presses whatever it costs, never covers up, never leaves. `mob`:
comes on until dead, at whoever hurt it most. `cautious`: guards and turns blows, and gets
out while it still can. `guard-when-low`: trades blows while strong, covers up when hurt.
`opportunist`: waits for the long recovery of a slow blow; outnumbered, goes for the
weakest. `wolf-pack`: all on the weakest, breaks off when hurt. `skilled`: leads with its
skill and leaves when it has gone wrong. `duelist`: slips what it can time and shows blows
that are not coming. `honorable`: fights fair and yields rather than die. `kobold-guard`:
holds the line and goes for whoever hurt it (any creature may; the name is old).
`vanguard`: stands where the enemy must come. `captain`: as the vanguard, and steadies the
others when one falls. `support`: stays behind the line and strikes past it.

**Body and doctrine: no pair twice in the castle.** No two ordinary creatures, on any
floors, have the same body plan and the same doctrine; the game refuses the second. Bosses
are outside this. Taken by floors 1 to 3:

| Body plan | Doctrines taken |
|---|---|
| `humanoid` | `opportunist` `skilled` `duelist` `honorable` `kobold-guard` `vanguard` `captain` `support` |
| `quadruped` | `mob` `guard-when-low` `opportunist` `wolf-pack` |
| `ox` | `bold` `cautious` `guard-when-low` |
| `insect` | `mob` `bold` `duelist` `support` |
| `plant` | `mob` `bold` `vanguard` `captain` |
| `serpent` | `skilled` `honorable` |
| `spider` | `bold` `cautious` |
| `burrower` | `mob` `wolf-pack` |
| `bat` | `mob` |
| `tusker` | `mob` |
| `giant` `bird` `lizard` `turtle` `fish` `ooze` | none |

Every creature you write takes a pair that is not in that table and that no other creature
of your answer, on any floor, takes. `humanoid` and `giant` are the only plans a
person-shaped creature can have, they have eighteen pairs left between them, and these
floors have more armed peoples than that. So each floor's section **reserves** the pairs
its creatures may use with those two plans, and no creature is `humanoid` or `giant` with
any other. Only `humanoid` has hands and only those two have arms: a creature whose key
wants a hand or an arm takes a reserved pair whose plan has it. Whatever of a people that
leaves over is written as what it is besides a person: the least of the fish-men as a
`fish`, a golem or a statue as the beast or the block it was carved as, an ape as a
`quadruped`, a snake-bodied soldier as a `serpent`.

### Floor 4, The Waterways: canals, lakes and reed marsh. Levels 17 to 23

Mild, humid and bright. Roads become towpaths and narrow boats carry parties between stone
quays. Fish-men hold the deeper channels while crabs and water snakes crowd the reeds.
Bright mornings put a glare on the canals, then warm rain beads on the reeds without cooling
the streets. Its hazards: deep channels turn knockback into separation; reeds conceal low
creatures until they are nearly in reach.

| Zone | Kind | Levels | Ways out (minutes) | About |
|---|---|---|---|---|
| `rovia` | town |  | `canal-reach` 20, `usco` 15 | A canal town of low bridges, mooring posts and wet stone |
| `usco` | village |  | `caldera-lake` 25, `rovia` 15 | A reed-cutters' village standing on timber piles above the shallows |
| `canal-reach` | `water` | 17–20 | `caldera-lake` 30, `rovia` 20 | Straight old canals where there is nowhere to land between quays |
| `caldera-lake` | `water` | 18–21 | `canal-reach` 30, `reed-marsh` 30, `usco` 25 | A broad clear lake whose black center drops beyond sight |
| `reed-marsh` | `swamp` | 19–22 | `caldera-lake` 30, `drowned-orchard` 30, `sunken-chapel` 20 | Channels barely wider than a boat wind through head-high reeds |
| `drowned-orchard` | `swamp` | 20–23 | `crab-pot-grotto` 30, `reed-marsh` 30 | Rows of old fruit trees stand half-submerged in green water |
| `crab-pot-grotto` | `cave` | 21–23 | `drowned-orchard` 30, `floodgate-labyrinth` 40 | A limestone inlet where tide pools connect into dry chambers |
| `sunken-chapel` | `hidden`; `hidden` is true | 22–23 | `reed-marsh` 20 | A roofless stone chapel reached through a submerged arch |
| `floodgate-labyrinth` | labyrinth |  | `crab-pot-grotto` 40, `hippocampus-basin` 45 | Tiered sluice halls where gates alter which passages are dry |
| `hippocampus-basin` | boss room |  | `floodgate-labyrinth` 45 | A stone basin ringed by waist-deep water and four raised platforms |

Chests of the labyrinth, with how hard each is to find: `grotto-tool-locker` (340),
`floodgate-oilcloth-case` (510), `grotto-boatwright-box` (610), `floodgate-hinge-coffer`
(710), `grotto-cutler-chest` (870). `chapel-lining-chest` stands in `sunken-chapel` and on
no level.

| Creature | Level | Body and doctrine now | Already written about it, which your rewrite must leave true |
|---|---|---|---|
| `reed-crab` | 18 | `turtle`, `bold` | its meat is cooked; anglers use what it leaves as bait |
| `iron-shell-crab` | 21 | `turtle`, `guard-when-low` |  |
| `marsh-serpent` | 18 | `serpent`, `cautious` | its meat is cooked |
| `lake-serpent` | 22 | `serpent`, `captain` | a key from it only if its `neck` is `intact` |
| `reed-fishman` | 18 | `humanoid`, `cautious` |  |
| `fishman-netter` | 19 | `humanoid`, `cautious` |  |
| `fishman-spearman` | 20 | `humanoid`, `guard-when-low` |  |
| `fishman-captain` | 22 | `humanoid`, `captain` | a key from it only if its `left-hand` is `severed` |
| `mud-turtle` | 19 | `turtle`, `bold` |  |
| `reed-heron` | 17 | `bird`, `cautious` | its meat is cooked |
| `canal-leech` | 20 | `serpent`, `cautious` |  |
| `great-shellback`, the field boss | 23 | `turtle`, `bold` | fought in `sunken-chapel`; its `shell`, broken, is the key `shellback-keel` |
| `wythege-the-hippocampus`, the floor boss, named "Wythege The Hippocampus" | | `serpent` | fought in `hippocampus-basin`; reward `hippocampus-glaive`; its `tail`, broken, is the key `wythege-fin-spine` |

- **Bulk materials**: common `reed-crab-shell`, `iron-shell-plate`, `marsh-serpent-scale`;
  uncommon `lake-serpent-fang`, `fishman-cord`, `marsh-oil`. Each must be left by at least
  one creature.
- **Reserved for person-shaped bodies**: `humanoid` with `cautious`, `humanoid` with
  `guard-when-low`, `giant` with `captain`.
- **Armor an armed creature may wear**: `reed-cap` (head), `shell-lamellar` (torso),
  `canal-mail-sleeves` (arms), `boatmans-leggings` (legs), `floodgate-buckler` (shield).
- **Shops**, all in `rovia`: `rovia-smith` sells `rovia-rapier` (rapier), `reed-sabre`
  (curved-sword), `boat-hook-axe` (hand-axe), `floodgate-mace` (mace), `long-channel-spear`
  (spear), `shell-pick` (war-pick). `rovia-armorer` sells the five pieces above: `reed-cap`
  and `shell-lamellar` are common, the rest uncommon. `rovia-general` sells a quick draught
  that heals 230. `rovia-apothecary` sells `marsh-antivenom` (408) and `boatmans-tonic`
  (510), which do nothing when used.
- **Other weapon, armor and remedy ids taken**: `quay-halberd`, `hippocampus-glaive`,
  `throat-plate-sabre`, `net-ring-quay-knife`, `bronze-staple-cap`,
  `floodgate-fold-sleeves`, `boatwright-s-channel-staff`, `shellback-quay-mace`,
  `grandfather-glaive`, `chapel-keel-greatsword`, `canal-draught`.
- **Ingredients a remedy may use**, beside the staples: `reed-crab-meat` (fish);
  `marsh-serpent-cut` (red-meat); `heron-breast` (fowl); `river-rice`, `lake-water-chestnut`
  (grain); `canal-watercress`, `reed-hearts`, `canal-watermint` (greens);
  `drowned-orchard-pear` (fruit); `canal-soy-sauce` (spice).
- **Dwellings, 24 beds**: in `usco` `the-dry-boat-shed` (1), `the-pear-loft` (1),
  `the-net-mender-s-alcove` (1), `the-pear-cellar-house` (5); in `rovia` `the-gondola-room`
  (2), `the-bridge-bath-room` (2), `the-water-door-room` (1), `the-rice-cook-s-landing` (2),
  `the-quay-smith-house` (4), `the-three-bridges-house` (5).

### Floor 5, The Dry Ruins: old ruins and catacombs under dry hills. Levels 21 to 27

Hot, dry and dusty. Dry hills are cut by roads older than the towns built beside them.
Beneath the ruins, catacombs hold restless dead and stone guardians that fight without fear.
Dust settles into the old inscriptions by noon, and the little shade under a broken arch
becomes worth crossing a street for. Its hazards: crumbled masonry breaks footing under
heavy steps; narrow catacomb doors make retreat and formation changes difficult.

| Zone | Kind | Levels | Ways out (minutes) | About |
|---|---|---|---|---|
| `karluin` | town |  | `ash-hills` 20, `shiyaya` 15 | A market town built inside the surviving walls of an old forum |
| `shiyaya` | village |  | `broken-forum` 25, `karluin` 15 | A small hill village whose houses use stones taken from nearby ruins |
| `ash-hills` | `field` | 21–24 | `broken-forum` 30, `karluin` 20 | Dry slopes of grey grass and pale dust under a hard sun |
| `broken-forum` | `ruin` | 22–25 | `ash-hills` 30, `dry-wash` 30, `shiyaya` 25 | Fallen columns form lanes and blind corners across an abandoned plaza |
| `dry-wash` | `field` | 23–26 | `broken-forum` 30, `grave-field` 30, `sealed-ossuary` 20 | A stony riverbed used as the safest road until things climb from its banks |
| `grave-field` | `ruin` | 24–27 | `dry-wash` 30, `lower-catacombs` 30 | Low stone markers run in ranks across a treeless ridge |
| `lower-catacombs` | `dungeon` | 25–27 | `colossus-labyrinth` 40, `grave-field` 30 | Tight burial corridors descend through several generations of tombs |
| `sealed-ossuary` | `hidden`; `hidden` is true | 26–27 | `dry-wash` 20 | A white-stone chamber behind a wall that sounds hollow when struck |
| `colossus-labyrinth` | labyrinth |  | `lower-catacombs` 40, `vacant-court` 45 | A square tower of dead courts, cisterns and oversized guardian statues |
| `vacant-court` | boss room |  | `colossus-labyrinth` 45 | A broad sunken court with one empty giant throne |

Chests of the labyrinth, with how hard each is to find: `lower-catacomb-tool-chest` (400),
`labyrinth-linen-case` (570), `cistern-sounder-s-box` (660), `catacomb-eye-chest` (760),
`the-buried-pay-box` (910). `ossuary-dry-coffer` stands in `sealed-ossuary` and on no level.

| Creature | Level | Body and doctrine now | Already written about it, which your rewrite must leave true |
|---|---|---|---|
| `dust-skeleton` | 21 | `humanoid`, `bold` |  |
| `grave-soldier` | 23 | `humanoid`, `guard-when-low` |  |
| `ossuary-hound` | 22 | `quadruped`, `wolf-pack` |  |
| `stone-page` | 22 | `humanoid`, `bold` |  |
| `ruin-gargoyle` | 24 | `bird`, `cautious` |  |
| `catacomb-guardian` | 26 | `giant`, `captain` |  |
| `ash-scorpion` | 22 | `insect`, `cautious` | a key from it only if its `abdomen` is `intact`; its meat is cooked |
| `tomb-beetle` | 21 | `insect`, `bold` | its meat is cooked |
| `ruin-jackal` | 23 | `quadruped`, `wolf-pack` | its meat is cooked |
| `dry-hill-reaver` | 24 | `humanoid`, `cautious` | a key from it only if its `right-hand` is `severed` |
| `reaver-champion` | 26 | `humanoid`, `captain` |  |
| `the-buried-centurion`, the field boss | 27 | `giant`, `bold` | fought in `sealed-ossuary`; its `head`, broken, is the key `centurion-crested-helm` |
| `fuscus-the-vacant-colossus`, the floor boss, named "Fuscus The Vacant Colossus" | | `giant` | fought in `vacant-court`; reward `vacant-edge`; its `left-arm`, broken, is the key `fuscus-empty-mask` |

- **Bulk materials**: common `grave-bone`, `old-bronze-clasp`, `gargoyle-stone`; uncommon
  `guardian-core`, `ash-scorpion-stinger`, `reaver-buckle`. Each must be left by at least
  one creature.
- **Reserved for person-shaped bodies**: `humanoid` with `mob`, `giant` with `vanguard`,
  `giant` with `guard-when-low`, `giant` with `bold`.
- **Armor an armed creature may wear**: `dust-veil` (head), `grave-mail` (torso),
  `stoneguard-vambraces` (arms), `reaver-greaves` (legs), `ossuary-shield` (shield).
- **Shops**, all in `karluin`: `karluin-smith` sells `karluin-pick` (war-pick), `grave-mace`
  (mace), `reaver-sabre` (curved-sword), `bronze-leaf-spear` (spear), `catacomb-greatsword`
  (greatsword), `ash-halberd` (halberd). `karluin-armorer` sells the five pieces above:
  `dust-veil` and `grave-mail` are common, the rest uncommon. `karluin-general` sells a
  quick draught that heals 265. `karluin-apothecary` sells `shock-salts` (656) and
  `stoneguard-tonic` (820), which do nothing when used.
- **Other weapon, armor and remedy ids taken**: `ossuary-hammer`, `vacant-edge`,
  `amber-barb-pick`, `reaver-guard-sabre`, `ossuary-linen-veil`, `bronze-eye-sleeves`,
  `mason-s-square-staff`, `crest-channel-mace`, `stonemason-greatblade`,
  `linen-crest-hammer`, `dust-draught`.
- **Ingredients a remedy may use**, beside the staples: `ruin-jackal-haunch`,
  `salted-mesa-goat` (red-meat); `ash-scorpion-meat`, `tomb-beetle-grub` (fish);
  `hill-lentils`, `sieved-lentil-meal` (grain); `wash-dates`, `ruin-fig` (fruit);
  `grave-marjoram`, `dry-shallot` (greens); `wall-capers` (spice).
- **Dwellings, 24 beds**: in `shiyaya` `the-cool-niche` (1), `the-bread-oven-loft` (1),
  `the-caper-landing` (1), `the-date-cellar-house` (5); in `karluin`
  `the-fig-courtyard-room` (2), `the-cistern-bath-room` (2), `the-inscription-room` (1),
  `the-cloth-mender-s-room` (2), `the-bronze-court` (4), `the-broken-arch-house` (5).

### Floor 6, The Stone Canyons: stone canyons and quarries. Levels 25 to 31

Hot by day, cold in shadow. The floor is a cut landscape of quarries, ravines and stone
towns. Lizards own the sunlit shelves, cliff birds strike from above, and golems walk
wherever fresh rock has been quarried. Sun burns the open quarry faces while the narrow
ravines hold a cold strip of shade even at midday. Its hazards: narrow shelves make
knockback unusually dangerous; falling chips and loose scree punish fights below quarry
faces.

| Zone | Kind | Levels | Ways out (minutes) | About |
|---|---|---|---|---|
| `stachion` | town |  | `gosukai` 15, `sun-quarry` 20 | A planned stone city of square courts and numbered streets |
| `gosukai` | village |  | `split-ravine` 25, `stachion` 15 | A quarry settlement built into a deep amphitheater of worked rock |
| `sun-quarry` | `mountain` | 25–28 | `split-ravine` 30, `stachion` 20 | White quarry benches glare in the day and offer little cover |
| `split-ravine` | `mountain` | 26–29 | `gosukai` 25, `red-canyon` 30, `sun-quarry` 30 | Two narrow shelves face each other across a deep crack |
| `red-canyon` | `mountain` | 27–30 | `cliff-road` 30, `gale-cleft` 20, `split-ravine` 30 | Wind has cut red stone into ribs, spires and short blind gullies |
| `cliff-road` | `mountain` | 28–31 | `mason-vault` 30, `red-canyon` 30 | A cart road clings to a sheer wall under nesting ledges |
| `mason-vault` | `dungeon` | 29–31 | `cliff-road` 30, `pentagonal-labyrinth` 40 | A cool underground store of half-finished statues and quarried blocks |
| `gale-cleft` | `hidden`; `hidden` is true | 30–31 | `red-canyon` 20 | A wind-cut crack behind a hanging slab, audible before it is visible |
| `pentagonal-labyrinth` | labyrinth |  | `cube-court` 45, `mason-vault` 40 | A five-sided tower assembled from interlocking stone chambers |
| `cube-court` | boss room |  | `pentagonal-labyrinth` 45 | A bare pentagonal chamber scored by straight grooves in the floor |

Chests of the labyrinth, with how hard each is to find: `mason-vault-socket-chest` (460),
`pentagon-leather-case` (620), `vault-line-box` (710), `mason-angle-coffer` (800),
`the-last-gauge-box` (940). `gale-cleft-cedar-chest` stands in `gale-cleft` and on no level.

| Creature | Level | Body and doctrine now | Already written about it, which your rewrite must leave true |
|---|---|---|---|
| `quarry-lizard` | 25 | `lizard`, `cautious` | its meat is cooked; anglers use what it leaves as bait |
| `redscale-lizard` | 27 | `lizard`, `bold` | a key from it only if its `tail` is `severed` |
| `stoneback-gecko` | 29 | `lizard`, `guard-when-low` |  |
| `cliff-vulture` | 26 | `bird`, `cautious` | its meat is cooked |
| `razor-kite` | 28 | `bird`, `cautious` | a key from it only if its `right-wing` is `severed` |
| `quarry-golem` | 27 | `giant`, `bold` |  |
| `chisel-golem` | 30 | `giant`, `captain` |  |
| `block-warden` | 30 | `humanoid`, `captain` |  |
| `scree-centipede` | 26 | `insect`, `bold` | its meat is cooked |
| `canyon-bat` | 25 | `bat`, `bold` |  |
| `stone-tick` | 28 | `insect`, `cautious` |  |
| `great-stoneback`, the field boss | 31 | `lizard`, `bold` | fought in `gale-cleft`; its `head`, broken, is the key `stoneback-crown-scale` |
| `the-irrational-cube`, the floor boss, named "The Irrational Cube" | | `giant` | fought in `cube-court`; reward `right-angle-blade`; its `left-arm`, broken, is the key `irrational-cornerstone` |

- **Bulk materials**: common `quarry-scale`, `redscale-plate`, `cliff-vulture-quill`;
  uncommon `golem-chiselstone`, `warden-joint-pin`, `scree-chitin`. Each must be left by at
  least one creature.
- **Reserved for person-shaped bodies**: `giant` with `kobold-guard`.
- **Armor an armed creature may wear**: `quarry-helm` (head), `redscale-vest` (torso),
  `mason-bracers` (arms), `cliffwalker-greaves` (legs), `block-ward-shield` (shield).
- **Shops**, all in `stachion`: `stachion-smith` sells `stachion-war-pick` (war-pick),
  `quarry-maul` (hammer), `redscale-sabre` (curved-sword), `cliff-pike` (spear),
  `mason-staff` (staff), `block-halberd` (halberd). `stachion-armorer` sells the five pieces
  above: `quarry-helm` and `redscale-vest` are common, the rest uncommon. `stachion-general`
  sells a quick draught that heals 300. `stachion-apothecary` sells `dust-eye-wash` (1048)
  and `surefoot-tonic` (1310), which do nothing when used.
- **Other weapon, armor and remedy ids taken**: `golem-splitter`, `right-angle-blade`,
  `tail-collar-maul`, `kite-spar-pike`, `cedar-brow-guard`, `angle-pin-greaves`,
  `gauge-edge-staff`, `stoneback-socket-pick`, `quarry-sleeper-greatsword`,
  `cleft-crown-greataxe`, `quarry-draught`.
- **Ingredients a remedy may use**, beside the staples: `quarry-lizard-loin` (red-meat);
  `cliff-vulture-thigh` (fowl); `scree-centipede-meat` (fish); `canyon-chickpeas` (grain);
  `wild-cumin-seed` (spice); `mountain-spinach`, `canyon-thyme` (greens); `cliff-apricot`,
  `rock-melon`, `gosukai-apricot-preserve` (fruit).
- **Dwellings, 24 beds**: in `gosukai` `the-offcut-shelter` (1), `the-apricot-stair-room`
  (1), `the-spinach-kitchen-room` (1), `the-seep-cellar-house` (5); in `stachion`
  `the-noon-shade-room` (1), `the-quarry-bath-cell` (2), `the-gauge-maker-s-loft` (2),
  `the-canyon-echo-room` (2), `the-true-edge-smithy` (4), `the-split-ravine-house` (5).

### Floor 7, The Warm Coast: warm coast and river plain. Levels 29 to 35

Hot, humid and salt-bright. A broad river divides palms, warm grassland and a long coast of
white surf. Rixio handles trade while Volupta draws players to wagers, food and trouble
after dark. Salt dries white on the quay by noon, then heavy showers send warm brown water
out across the estuary. Its hazards: muddy riverbanks slow sudden direction changes;
breaking surf and tidal pools hide low attackers.

| Zone | Kind | Levels | Ways out (minutes) | About |
|---|---|---|---|---|
| `rixio` | town |  | `river-levee` 20, `volupta` 15 | A bright river-port where stone quays meet broad shaded streets |
| `volupta` | town |  | `rixio` 15, `salt-marsh` 25 | A gambling town of open courtyards, awnings and noisy gaming halls |
| `river-levee` | `field` | 29–32 | `rixio` 20, `salt-marsh` 30 | Raised dry ground above slow brown water and reeds |
| `salt-marsh` | `swamp` | 30–33 | `palm-shore` 30, `river-levee` 30, `volupta` 25 | Shallow brackish pools web the grass into narrow islands |
| `palm-shore` | `field` | 31–34 | `red-dune-estuary` 30, `salt-marsh` 30, `smugglers-cove` 20 | Hard sand and scattered palms run beside a loud white surf |
| `red-dune-estuary` | `field` | 32–35 | `palm-shore` 30, `tide-cave` 30 | A red sandbar country where river channels shift around low dunes |
| `tide-cave` | `cave` | 33–35 | `red-dune-estuary` 30, `wyrm-labyrinth` 40 | A sea cave dry at its back and flooded around its entrance |
| `smugglers-cove` | `hidden`; `hidden` is true | 34–35 | `palm-shore` 20 | A narrow beach hidden behind a split in the coastal rock |
| `wyrm-labyrinth` | labyrinth |  | `tide-cave` 40, `wyrm-crucible` 45 | A dark basalt tower warmed from within, with ramps like coiled ribs |
| `wyrm-crucible` | boss room |  | `wyrm-labyrinth` 45 | A black circular hall cut by four dry channels and a central stone mound |

Chests of the labyrinth, with how hard each is to find: `tide-cave-guard-chest` (510),
`wyrm-passage-cloth-case` (680), `tide-cave-rod-box` (770), `tide-store-swivel-box` (840),
`cove-runner-s-pay-chest` (980). `smugglers-tarred-chest` stands in `smugglers-cove` and on
no level.

| Creature | Level | Body and doctrine now | Already written about it, which your rewrite must leave true |
|---|---|---|---|
| `river-lizardman` | 29 | `humanoid`, `cautious` |  |
| `lizardman-spearman` | 31 | `humanoid`, `guard-when-low` |  |
| `lizardman-shieldbearer` | 34 | `humanoid`, `captain` | a key from it only if its `left-arm` is `severed` |
| `shore-jackal` | 29 | `quadruped`, `wolf-pack` |  |
| `palm-ape` | 31 | `giant`, `bold` |  |
| `surf-turtle` | 32 | `turtle`, `guard-when-low` | its meat is cooked |
| `river-crocodile` | 31 | `lizard`, `cautious` | its meat is cooked |
| `red-dune-monitor` | 32 | `lizard`, `cautious` |  |
| `mudjaw-crocodile` | 34 | `lizard`, `captain` | a key from it only if its `tail` is `severed` |
| `tide-crab` | 30 | `turtle`, `bold` | its meat is cooked |
| `razor-claw-crab` | 33 | `turtle`, `bold` | anglers use what it leaves as bait |
| `sunscale-crocodile`, the field boss | 35 | `lizard`, `bold` | fought in `smugglers-cove`; its `head`, broken, is the key `sunscale-jawplate` |
| `aghiera-the-igneous-wyrm`, the floor boss, named "Aghiera The Igneous Wyrm" | | `bird` | fought in `wyrm-crucible`; reward `igneous-greatblade`; its `left-wing`, broken, is the key `aghiera-ember-scale` |

- **Bulk materials**: common `lizardman-scale`, `shieldbearer-rivet`, `palm-ape-sinew`;
  uncommon `crocodile-tooth`, `tide-shell`, `red-dune-hide`. Each must be left by at least
  one creature.
- **Reserved for person-shaped bodies**: `giant` with `skilled`, `giant` with `opportunist`.
- **Armor an armed creature may wear**: `riverguard-helm` (head), `lizard-scale-coat`
  (torso), `tide-bracers` (arms), `dune-greaves` (legs), `sunscale-shield` (shield).
- **Shops**, all in `rixio`: `rixio-smith` sells `rixio-sabre` (curved-sword), `river-pike`
  (spear), `volupta-rapier` (rapier), `tide-mace` (mace), `crocodile-pick` (war-pick),
  `palmwood-staff` (staff). `rixio-armorer` sells the five pieces above: `riverguard-helm`
  and `lizard-scale-coat` are common, the rest uncommon. `rixio-general` sells a quick
  draught that heals 335. `rixio-apothecary` sells `salt-bite-salve` (1676) and
  `riverwind-tonic` (2095), which do nothing when used.
- **Other weapon, armor and remedy ids taken**: `estuary-halberd`, `igneous-greatblade`,
  `tail-ridge-halberd`, `arm-loop-rapier`, `sailcloth-brow-cap`, `swivel-tie-bracers`,
  `netmaker-s-palm-staff`, `sunscale-jaw-mace`, `harbour-gill-greatblade`,
  `cove-jaw-greataxe`, `coast-draught`.
- **Ingredients a remedy may use**, beside the staples: `river-crocodile-cut`,
  `surf-turtle-meat` (red-meat); `tide-crab-flesh` (fish); `river-cucumber`,
  `salt-glasswort` (greens); `shore-coconut`, `coast-lime`, `river-papaya` (fruit);
  `shore-ginger` (spice); `volupta-brown-sugar` (sweet).
- **Dwellings, 24 beds**: in `rixio` `the-net-drying-cot` (1), `the-coconut-loft` (1),
  `the-quay-shutter-room` (2), `the-sail-mender-s-room` (2), `the-salt-quay-smithy` (4),
  `the-river-breeze-house` (5); in `volupta` `the-lime-yard-room` (1), `the-quiet-bath-room`
  (2), `the-upper-dice-room` (1), `the-brown-sugar-house` (5).

### Floor 8, The Giant Trees: giant trees above a flooded forest floor. Levels 33 to 39

Warm, wet and green. The ground is drowned beneath dark water and travel happens along
branches, bridges and hollow trunks. Apes, immense insects and tree serpents make every
crossing a fight for footing. Warm rain runs down the enormous trunks in separate streams,
while the bridges dry much sooner than the flooded ground below. Its hazards: a fall from a
branch can drop a fighter several range bands into water; narrow rope bridges prevent wide
formations and easy flanking.

| Zone | Kind | Levels | Ways out (minutes) | About |
|---|---|---|---|---|
| `frieven` | town |  | `canopy-road` 20, `sluve` 15 | A branch-town built around a ring of platforms above the outer lake |
| `sluve` | village |  | `bridge-grove` 25, `frieven` 15 | A guarded tree settlement near the managed inner forest |
| `canopy-road` | `forest` | 33–36 | `bridge-grove` 30, `frieven` 20 | Huge limbs form a road wider than a town street, with nothing below but water |
| `bridge-grove` | `forest` | 34–37 | `canopy-road` 30, `flooded-roots` 30, `sluve` 25 | Rope and plank bridges bind together a stand of closely grown giants |
| `flooded-roots` | `water` | 35–38 | `bridge-grove` 30, `high-nest` 20, `resin-glade` 30 | The only low route, threading boats between roots thicker than houses |
| `resin-glade` | `forest` | 36–39 | `flooded-roots` 30, `hollow-trunk` 30 | Amber resin runs down pale bark and draws swarms of heavy insects |
| `hollow-trunk` | `dungeon` | 37–39 | `black-crown-tree` 40, `resin-glade` 30 | A vertical dungeon inside a dead giant tree, climbed by shelves and knots |
| `high-nest` | `hidden`; `hidden` is true | 38–39 | `flooded-roots` 20 | A woven platform hidden above the ordinary branch line |
| `black-crown-tree` | labyrinth |  | `crown-heart` 45, `hollow-trunk` 40 | A charcoal-barked giant whose hollow crown contains stacked natural chambers |
| `crown-heart` | boss room |  | `black-crown-tree` 45 | A wide chamber where five main limbs meet around a living central column |

Chests of the labyrinth, with how hard each is to find: `hollow-trunk-iron-box` (560),
`black-crown-cloth-case` (730), `trunk-wedge-chest` (820), `trunk-keeper-s-store` (890),
`the-inner-bough-box` (1010). `high-nest-silk-chest` stands in `high-nest` and on no level.

| Creature | Level | Body and doctrine now | Already written about it, which your rewrite must leave true |
|---|---|---|---|
| `branch-ape` | 33 | `giant`, `bold` | its meat is cooked |
| `red-faced-ape` | 35 | `giant`, `cautious` |  |
| `ironarm-ape` | 38 | `giant`, `captain` | a key from it only if its `right-arm` is `severed` |
| `resin-beetle` | 34 | `insect`, `guard-when-low` | anglers use what it leaves as bait |
| `saw-wing-cicada` | 35 | `insect`, `bold` |  |
| `bridge-mantis` | 38 | `insect`, `captain` |  |
| `green-tree-serpent` | 34 | `serpent`, `cautious` | a key from it only if its `tail` is `severed` |
| `ringed-tree-serpent` | 36 | `serpent`, `wolf-pack` |  |
| `bark-viper` | 37 | `serpent`, `cautious` |  |
| `canopy-hornbill` | 33 | `bird`, `cautious` | its meat is cooked |
| `root-turtle` | 36 | `turtle`, `guard-when-low` | its meat is cooked |
| `silk-matron`, the field boss | 39 | `spider`, `bold` | fought in `high-nest`; its `spinnerets`, broken, is the key `matron-silk-bundle` |
| `orun-the-canopy-king`, the floor boss, named "Orun The Canopy King" | | `giant` | fought in `crown-heart`; reward `canopy-kings-axe`; its `left-arm`, broken, is the key `orun-crown-tooth` |

- **Bulk materials**: common `ape-sinew`, `ironarm-knuckle`, `resin-shell`; uncommon
  `mantis-blade`, `tree-serpent-scale`, `canopy-feather`. Each must be left by at least one
  creature.
- **Reserved for person-shaped bodies**: `giant` with `mob`.
- **Armor an armed creature may wear**: `canopy-cap` (head), `resin-shell-vest` (torso),
  `ironarm-bracers` (arms), `bridgewalker-greaves` (legs), `barkcloak` (cloak).
- **Shops**, all in `frieven`: `frieven-smith` sells `frieven-fleuret` (rapier),
  `branch-sabre` (curved-sword), `resin-mace` (mace), `mantis-pick` (war-pick),
  `canopy-spear` (spear), `ironarm-staff` (staff). `frieven-armorer` sells the five pieces
  above: `canopy-cap` and `resin-shell-vest` are common, the rest uncommon.
  `frieven-general` sells a quick draught that heals 370. `frieven-apothecary` sells
  `venom-leaf-paste` (2684) and `bridgewalker-tonic` (3355), which do nothing when used.
- **Other weapon, armor and remedy ids taken**: `crown-halberd`, `canopy-kings-axe`,
  `ironarm-crown-mace`, `tail-sheath-spear`, `high-nest-silk-cap`, `trunk-loop-vest`,
  `bridge-wedge-staff`, `matron-bound-halberd`, `bowlback-crown-axe`,
  `high-nest-silk-greatsword`, `canopy-draught`.
- **Ingredients a remedy may use**, beside the staples: `branch-ape-shoulder`,
  `root-turtle-cut` (red-meat); `hornbill-breast` (fowl); `canopy-walnut`,
  `green-breadfruit`, `sluve-smoked-nut-meal` (grain); `rose-apple` (fruit);
  `trunk-oyster-mushroom` (mushroom); `flood-fern-tips`, `tree-lemongrass` (greens).
- **Dwellings, 24 beds**: in `sluve` `the-spare-bridge-cot` (1), `the-raised-bath-room` (2),
  `the-mushroom-shelf-room` (1), `the-resin-carver-s-nook` (1), `the-upper-cask-house` (5);
  in `frieven` `the-nut-catcher-s-loft` (1), `the-fork-window-room` (2),
  `the-silk-drying-room` (2), `the-iron-landing-house` (4), `the-three-bough-house` (5).

### Floor 9, The Black Highlands: black-rock highlands and a dark elf castle. Levels 37 to 43

Cold, windy and overcast. Black basalt hills surround a dark elf fortress whose roads are
still patrolled. Hounds range ahead of armored companies while wyverns circle the higher
crags. Cloud hangs low over the black rock, and a wind cold enough for sleet finds every
break between the highland walls. Its hazards: basalt shelves fracture into sharp drops;
crosswinds on exposed ridges make long weapon commitments risky.

| Zone | Kind | Levels | Ways out (minutes) | About |
|---|---|---|---|---|
| `karn` | town |  | `black-moor` 20, `veld` 15 | A slate-roofed town built into the lee of a black ridge |
| `veld` | village |  | `basalt-steps` 25, `karn` 15 | A small fortified village where the castle road enters the highlands |
| `black-moor` | `field` | 37–40 | `basalt-steps` 30, `karn` 20 | Dark grass and basalt boulders stretch under a low grey sky |
| `basalt-steps` | `mountain` | 38–41 | `black-moor` 30, `hound-fields` 30, `veld` 25 | Natural terraces climb toward the inner ridges in long hard shelves |
| `hound-fields` | `field` | 39–42 | `basalt-steps` 30, `queens-way` 20, `wyvern-crags` 30 | Open grazing ground cut by dry walls and patrol tracks |
| `wyvern-crags` | `mountain` | 40–43 | `hound-fields` 30, `old-watch-fort` 30 | Knife-edged ridges rise above the road, pocked with nesting holes |
| `old-watch-fort` | `dungeon` | 41–43 | `black-keep` 40, `wyvern-crags` 30 | A ruined outwork of the castle with cramped stairs and half-fallen towers |
| `queens-way` | `hidden`; `hidden` is true | 42–43 | `hound-fields` 20 | A concealed paved road behind a basalt fall, still kept strangely clear |
| `black-keep` | labyrinth |  | `iron-audience` 45, `old-watch-fort` 40 | A fortress-labyrinth of narrow baileys, stairs and black iron doors |
| `iron-audience` | boss room |  | `black-keep` 45 | A roofed court with a central dais and chains hanging from high beams |

Chests of the labyrinth, with how hard each is to find: `watch-fort-rivet-chest` (620),
`black-keep-wool-case` (790), `fort-angler-s-box` (870), `watch-fort-inner-store` (930),
`the-cold-audience-pay-chest` (1040). `queen-s-road-dry-chest` stands in `queens-way` and on
no level.

| Creature | Level | Body and doctrine now | Already written about it, which your rewrite must leave true |
|---|---|---|---|
| `black-hound` | 37 | `quadruped`, `wolf-pack` | its meat is cooked |
| `iron-jaw-hound` | 39 | `quadruped`, `bold` | a key from it only if its `head` is `intact` |
| `castle-hound` | 42 | `quadruped`, `captain` |  |
| `crag-wyvern` | 39 | `bird`, `cautious` |  |
| `ash-wing-wyvern` | 41 | `bird`, `cautious` |  |
| `dark-elf-soldier` | 38 | `humanoid`, `guard-when-low` |  |
| `dark-elf-lancer` | 40 | `humanoid`, `cautious` |  |
| `dark-elf-knight` | 42 | `humanoid`, `captain` | a key from it only if its `right-arm` is `severed` |
| `basalt-ram` | 38 | `ox`, `bold` | its meat is cooked; anglers use what it leaves as bait |
| `blackrock-crawler` | 37 | `insect`, `bold` |  |
| `ridge-vulture` | 40 | `bird`, `cautious` | its meat is cooked |
| `blackfang-wyvern`, the field boss | 43 | `bird`, `bold` | fought in `queens-way`; its `right-wing`, broken, is the key `blackfang-keelbone` |
| `varang-the-black-wyvern`, the floor boss, named "Varang The Black Wyvern" | | `bird` | fought in `iron-audience`; reward `wyvern-blackblade`; its `left-wing`, broken, is the key `varang-wing-spur` |

- **Bulk materials**: common `black-hound-hide`, `iron-jaw-fang`, `wyvern-membrane`;
  uncommon `ash-wing-talon`, `dark-elf-rivet`, `basalt-horn`. Each must be left by at least
  one creature.
- **Reserved for person-shaped bodies**: `giant` with `duelist`, `giant` with `honorable`,
  `giant` with `support`.
- **Armor an armed creature may wear**: `black-iron-coif` (head), `dark-elf-cuirass`
  (torso), `ridge-vambraces` (arms), `houndskin-greaves` (legs), `queens-road-cloak`
  (cloak).
- **Shops**, all in `karn`: `karn-smith` sells `karn-greatsword` (greatsword),
  `blackland-pick` (war-pick), `dark-elf-rapier` (rapier), `castle-halberd` (halberd),
  `hound-mace` (mace), `basalt-axe` (greataxe). `karn-armorer` sells the five pieces above:
  `black-iron-coif` and `dark-elf-cuirass` are common, the rest uncommon. `karn-general`
  sells a quick draught that heals 405. `karn-apothecary` sells `wyvern-burn-salve` (4296)
  and `ridge-tonic` (5370), which do nothing when used.
- **Other weapon, armor and remedy ids taken**: `ridge-spear`, `wyvern-blackblade`,
  `socket-fang-spear`, `guard-rivet-greatsword`, `queen-s-wool-hood`,
  `watch-clasp-leggings`, `hearth-rivet-staff`, `blackfang-keel-pick`,
  `black-bell-wing-greatblade`, `queen-s-keel-axe`, `blackland-draught`.
- **Ingredients a remedy may use**, beside the staples: `black-hound-shoulder`,
  `basalt-ram-neck` (red-meat); `ridge-vulture-breast` (fowl); `moor-oats`,
  `veld-stoneground-oatmeal` (grain); `highland-bilberry`, `yellow-cloudberry` (fruit);
  `bog-myrtle-tips`, `ridge-kale`, `black-heather-tips` (greens).
- **Dwellings, 24 beds**: in `veld` `the-coal-stair-cot` (1), `the-bilberry-window` (1),
  `the-veld-pantry-room` (1), `the-oat-cellar-house` (5); in `karn` `the-hearth-end-room`
  (2), `the-deep-bath-room` (2), `the-weaver-s-warm-loft` (2), `the-old-road-clerk-s-room`
  (1), `the-square-rivet-smithy` (4), `the-sheltered-wall-house` (5).

### Floor 10, The Thousand Serpents: eastern hills and a serpent castle. Levels 41 to 48

Cool, clear and breezy. Eastern hills rise through bamboo, terraces and tiled roads toward
the Thousand Snake Castle. Armored warriors and snake-folk guard the approaches, and the
first katanas appear in their hands. Clear air carries the sound of bamboo knocking on the
hills, with cool mist lingering in the terraces after dawn. Its hazards: steep stone stairs
compress formations into single files; bamboo and narrow walls hide late lateral movement.

| Zone | Kind | Levels | Ways out (minutes) | About |
|---|---|---|---|---|
| `sazanka` | town |  | `bamboo-hills` 20, `kuroe` 15 | A tiled hill town of straight streets, timber gates and stone drains |
| `kuroe` | village |  | `sazanka` 15, `stone-terraces` 25 | A small fortified village where the castle road begins to climb |
| `bamboo-hills` | `forest` | 41–44 | `sazanka` 20, `stone-terraces` 30 | Dense bamboo turns every path into a green corridor |
| `stone-terraces` | `field` | 42–45 | `bamboo-hills` 30, `kuroe` 25, `serpent-road` 30 | Dry stepped fields overlook long stairways and retaining walls |
| `serpent-road` | `mountain` | 43–46 | `hidden-forge` 20, `red-gate-pass` 30, `stone-terraces` 30 | A paved road coils around the mountain in narrow exposed turns |
| `red-gate-pass` | `mountain` | 44–47 | `ronin-shrine` 30, `serpent-road` 30 | A high gate and switchback path watched from stone ledges |
| `ronin-shrine` | `dungeon` | 45–48 | `red-gate-pass` 30, `thousand-snake-castle` 40 | An abandoned hill shrine with training courts and low timber halls |
| `hidden-forge` | `hidden`; `hidden` is true | 46–48 | `serpent-road` 20 | A small smithy concealed behind a waterfall and a split rock door |
| `thousand-snake-castle` | labyrinth |  | `ronin-shrine` 40, `serpent-banner-hall` 45 | A many-courted castle full of serpent carvings, stairs and narrow galleries |
| `serpent-banner-hall` | boss room |  | `thousand-snake-castle` 45 | A long polished hall beneath hanging banners, with no cover between the pillars |

Chests of the labyrinth, with how hard each is to find: `ronin-shrine-guard-box` (680),
`snake-castle-linen-case` (850), `shrine-bamboo-chest` (920), `shrine-copper-store` (980),
`the-banner-road-pay-box` (1070). `hidden-forge-clean-drawer` stands in `hidden-forge` and
on no level.

| Creature | Level | Body and doctrine now | Already written about it, which your rewrite must leave true |
|---|---|---|---|
| `green-scale-snakefolk` | 41 | `humanoid`, `cautious` |  |
| `snakefolk-spearman` | 43 | `humanoid`, `guard-when-low` |  |
| `white-coil-sentinel` | 47 | `humanoid`, `captain` |  |
| `castle-ashigaru` | 42 | `humanoid`, `guard-when-low` | its meat is cooked |
| `serpent-castle-duelist` | 45 | `humanoid`, `cautious` | a key from it only if its `right-hand` is `severed` |
| `iron-mask-samurai` | 47 | `humanoid`, `captain` |  |
| `bamboo-viper` | 41 | `serpent`, `cautious` | its meat is cooked |
| `red-ring-serpent` | 44 | `serpent`, `wolf-pack` |  |
| `castle-constrictor` | 46 | `serpent`, `bold` |  |
| `hill-boar` | 42 | `tusker`, `bold` | its meat is cooked; anglers use what it leaves as bait |
| `razorback-boar` | 45 | `tusker`, `bold` | a key from it only if its `head` is `intact` |
| `white-coil-general`, the field boss | 48 | `humanoid`, `bold` | fought in `hidden-forge`; its `head`, broken, is the key `white-coil-crest` |
| `kagachi-the-samurai-lord`, the floor boss, named "Kagachi The Samurai Lord" | | `humanoid` | fought in `serpent-banner-hall`; reward `kagachi-katana`; its `right-arm`, broken, is the key `kagachi-serpent-crest` |

- **Bulk materials**: common `green-scale-plate`, `white-coil-fang`, `castle-rivet`;
  uncommon `samurai-mask-shard`, `bamboo-viper-venom`, `razorback-tusk`. Each must be left
  by at least one creature.
- **Reserved for person-shaped bodies**: `humanoid` with `bold`, `humanoid` with
  `wolf-pack`, `giant` with `cautious`, `giant` with `wolf-pack`.
- **Armor an armed creature may wear**: `sazanka-headguard` (head), `serpent-scale-do`
  (torso), `castle-kote` (arms), `hill-traveler-greaves` (legs), `white-coil-cloak` (cloak).
- **Shops**, all in `sazanka`: `sazanka-smith` sells `sazanka-rapier` (rapier),
  `kuroe-spear` (spear), `serpent-guard-mace` (mace), `red-gate-halberd` (halberd),
  `hidden-forge-katana` (katana), `iron-mask-katana` (katana). `sazanka-armorer` sells the
  five pieces above: `sazanka-headguard` and `serpent-scale-do` are common, the rest
  uncommon. `sazanka-general` sells a quick draught that heals 440. `sazanka-apothecary`
  sells `viper-antidote` (6872) and `steady-hand-tonic` (8590), which do nothing when used.
- **Other weapon, armor and remedy ids taken**: `white-coil-nodachi`, `kagachi-katana`,
  `root-tusk-katana`, `palm-washer-fleuret`, `forge-linen-head-wrap`,
  `copper-seat-arm-wraps`, `fitter-s-bamboo-staff`, `white-coil-guard-spear`,
  `white-whisker-nodachi`, `linen-coil-katana`, `eastern-draught`.
- **Ingredients a remedy may use**, beside the staples: `hill-boar-loin`,
  `bamboo-serpent-cut` (red-meat); `castle-salted-fowl` (fowl); `terrace-buckwheat`,
  `mountain-adzuki` (grain); `young-bamboo-shoots`, `road-mugwort` (greens); `hill-maitake`
  (mushroom); `red-gate-persimmon` (fruit); `sazanka-white-miso` (spice).
- **Dwellings, 25 beds**: in `kuroe` `the-bamboo-eaves-cot` (1), `the-persimmon-landing`
  (1), `the-fitter-s-spare-nook` (1), `the-bean-cellar-house` (5); in `sazanka`
  `the-low-table-room` (2), `the-cedar-bath-room` (2), `the-terrace-view-room` (2),
  `the-coverlet-loft` (2), `the-copper-gate-smithy` (4), `the-terrace-edge-house` (5).

## 6. What to write

Three parts a floor, in this order, floor by floor, so that a later part names only ids of
§5 and of the parts before it. The counts are exact. `NN` is the floor in two digits.

### `floor-NN-bestiary`: 56 cards

| Card | How many | Notes |
|---|---|---|
| `monster` | 13 | The eleven ordinary creatures of the floor's section under their ids and names, and two new ones for the labyrinth. Choose each one's body again where the present one is borrowed, but keep any part §5 names for it. Where a key wants a part `intact` or `severed`, list the part in `breakable` with `drop` null and make it matter. An armed creature carries a held weapon type that suits its people and may wear the armor of its floor's section. Each leaves bulk of its floor, and between them every bulk material of the floor is left by something |
| `boss` | 2 | The field boss, which the section gives as a creature today: two phases, a false story, the part §5 names in `breakable` with the key as its `drop`, `reward` its trophy, `room` the hidden zone the section gives. The floor boss: three phases with names of their own, a false story, the part §5 names in `breakable` with its key, its `room` and `reward` as §5 has them. The body of each has the part its key is taken from. The one phase with `adds` names a creature of this part |
| `move` | 40 | Two for each of the 13 creatures, five for the field boss, nine for the floor boss. Each boss's count includes its false story's moves. No creature lists a move written for another |
| `weapon` or `armor` | 1 | The field boss's trophy, which is its `reward`: `rare`, its one source `boss-reward` from it |

Every creature is placed by the next two parts: write `zones` to match.

### `floor-NN-country`: 15 cards (17 on floor 10)

| Card | How many | Notes |
|---|---|---|
| `zone` | 6 | The six wild zones of the floor's section, each under its id, name, kind and ways out, with new wandering groups from the rewritten creatures. A cave of crabs has crabs in it. The hidden zone is where the field boss is fought: its groups are what lives around the boss, never the boss |
| `weapon` | 7 (9 on floor 10) | One plain weapon for each held type the floor's smith lacks, which the table below lists. `common`, sold by the floor's smith |
| `armor` | 2 | A `common` piece of `leather`, `hide` or `cloth` for `arms` and one for `legs`. Sold by the floor's armorer |

### `floor-NN-places`: 31 cards

| Card | How many | Notes |
|---|---|---|
| `level` | 6 | Order 1 takes the labyrinth's id and is `barred_by` the field boss. Five more, with new ids, climb to the boss room. **The two new creatures are met only on orders 4 to 6**, and every level meets at least two kinds of creature. Each labyrinth chest of the floor's section stands on exactly one level, the harder to find the higher; **a level lists no chest the section does not** |
| `zone-ground` | 6 | One for each zone of the floor's country part |
| `creature-kinds` | 1 | For all 15 creatures and bosses of the floor's bestiary part |
| `remedy` | 4 | The apothecary's two that do nothing, under their ids and at their prices, each as the kind the table below gives; and two new ones, of two kinds that are neither each other's nor either of those. The four are `sold_by` the floor's apothecary alone |
| `field-tool` | 2 | Of two different kinds, at least one that this floor's creatures make worth carrying. `sold_by` the apothecary |
| `dwelling` | 12 | 8 let rooms and 4 leases whose `beds` add up to exactly 42, at least 14 of them in each of the floor's two towns. **One lease is fit to be a guild's hall**: six beds, a `kitchen`, and a `forge` or a `cellar` |

By floor:

| Floor | Field boss, its part and key | Floor boss, its part and key | Plain weapons to write | The two remedies and their kinds |
|---|---|---|---|---|
| 4 | `great-shellback`; `shell`; `shellback-keel` | `wythege-the-hippocampus`; `tail`; `wythege-fin-spine` | `sword` `knife` `hammer` `staff` `greataxe` `greatsword` `halberd` | `marsh-antivenom` an `antidote`; `boatmans-tonic` a `tonic` |
| 5 | `the-buried-centurion`; `head`; `centurion-crested-helm` | `fuscus-the-vacant-colossus`; `left-arm`; `fuscus-empty-mask` | `sword` `rapier` `knife` `hammer` `staff` `hand-axe` `greataxe` | `shock-salts` a `nerve-draught`; `stoneguard-tonic` a `tonic` |
| 6 | `great-stoneback`; `head`; `stoneback-crown-scale` | `the-irrational-cube`; `left-arm`; `irrational-cornerstone` | `sword` `rapier` `knife` `mace` `hand-axe` `greataxe` `greatsword` | `dust-eye-wash` a `tonic` that `treats` `smoke-blind`; `surefoot-tonic` a `tonic` that treats nothing |
| 7 | `sunscale-crocodile`; `head`; `sunscale-jawplate` | `aghiera-the-igneous-wyrm`; `left-wing`; `aghiera-ember-scale` | `sword` `knife` `hammer` `hand-axe` `greataxe` `greatsword` `halberd` | `salt-bite-salve` an `antidote`; `riverwind-tonic` a `tonic` |
| 8 | `silk-matron`; `spinnerets`; `matron-silk-bundle` | `orun-the-canopy-king`; `left-arm`; `orun-crown-tooth` | `sword` `knife` `hammer` `hand-axe` `greataxe` `greatsword` `halberd` | `venom-leaf-paste` an `antidote`; `bridgewalker-tonic` a `tonic` |
| 9 | `blackfang-wyvern`; `right-wing`; `blackfang-keelbone` | `varang-the-black-wyvern`; `left-wing`; `varang-wing-spur` | `sword` `curved-sword` `knife` `spear` `hammer` `staff` `hand-axe` | `wyvern-burn-salve` a `slow-draught`; `ridge-tonic` a `tonic` |
| 10 | `white-coil-general`; `head`; `white-coil-crest` | `kagachi-the-samurai-lord`; `right-arm`; `kagachi-serpent-crest` | `sword` `curved-sword` `knife` `hammer` `staff` `hand-axe` `greataxe` `greatsword` `war-pick` | `viper-antidote` an `antidote`; `steady-hand-tonic` a `tonic` |

That is 102 cards a floor and 104 on floor 10: **716 for the seven floors**, 306 for
floors 4 to 6 and 410 for floors 7 to 10.

### What makes these cards good

- **A boss is two or three fights and a lie.** Each phase changes what the party must do,
  not how hard it is hit. The false story names a pattern that would fit the creature, and
  its moves share their first cue with real ones.
- **A level is worth a chart.** Something on it is worth knowing before going: a stair that
  hides, ground that kills, the one place something is met.
- **A place is a choice.** The bath and the long walk; the forge and the noise; cheap and
  cold. Two rooms that differ only in rent are one room. Among a floor's twelve, some are
  for one person and some for six, in more than one part of each town.
- **A remedy is a choice of belt.** This floor's venom, this floor's falls, this floor's
  long fights. Say in `describe` what it is no use for.
- **A floor is itself.** The waterways' hazards are deep channels and reeds; the ruins'
  are dust and narrow doors; the canyons', the coast's, the great trees', the highlands'
  and the serpent hills' are their own (§5 names them). Nothing of one floor turns up on
  another, and no two floors' creatures, levels or rooms could change places.

## 7. The answer

- **One JSON file for each part**, named for it so that the files sort in the order of §6:
  `floor-04-bestiary.json`, `floor-04-country.json`, `floor-04-places.json`,
  `floor-05-bestiary.json` and on. Each holds one object and nothing else:
  `{"part": "floor-04-bestiary", "cards": [ ... ]}`.
- Every card is an object with `"card": "<kind>"` and exactly the fields of its shape. No
  comments, no trailing commas, no extra fields, no `...`.
- A part holds only the kinds §6 lists for it.
- Beside the files, reply with two lines for each floor and nothing more: its three parts
  with their cards counted by kind; and every creature of its bestiary part as
  `id body doctrine`. No commentary, no design notes. Those lines are what a later run is
  given.

## 8. Before you answer, check

- Every file parses and is named for its part; each part's count by kind is §6's: 56, 15
  and 31 a floor, and 17 in floor 10's country part.
- Every id is lower-case words joined by hyphens. Every new id is unique in your answer and
  is none of §5's or an earlier run's. Every existing id is spelled as §5 spells it, and
  every card written under one has exactly that id and that name.
- Every id a card refers to is in §5 or is defined in the same floor's parts, in the same
  part or an earlier one. A level's `chests` are chests of its floor's section and no
  others.
- Every number is within §4 for its own floor, and every word from a closed list is
  spelled as §5 spells it. An elite has 72 hit points a level and no wandering group is of
  more than four.
- No two creatures of your answer share a body plan and a doctrine, none takes a pair
  floors 1 to 3 or an earlier run took, and none is `humanoid` or `giant` outside the
  pairs its floor reserves.
- Every creature is met: it is in the `encounters` of a zone or a level, or it is a boss, or
  it is a boss's `adds`. Its `zones` say the same. No boss is in any `encounters`.
- Every `breakable.part` is a part of the creature's body plan, and every `disables` and
  every phase move is in that creature's `moves`. The parts §5 names are still on the
  bodies that have keys, and each boss's is in `breakable` with its key as `drop`.
- Every rumor move is in the boss's `moves`, in none of its phases, and has a
  `lookalike_of`; the pair's first cue is the same cue id. No phase of any boss is called
  "Opening Measure", "Broken Rhythm" or "Last Gate".
- Every bulk material of a floor is in some creature's `drops`.
- Levels are numbered from 1 with bands and stairs that never fall; the first level alone
  has `barred_by`; the new creatures are on orders 4 to 6 only; every labyrinth chest of
  the floor is on exactly one level.
- Each floor's two old remedies are the kinds §6 gives them, at their old prices; its two
  new ones are of two other kinds; its two field tools are of two kinds.
- Each floor's dwellings are 8 let rooms and 4 leases with 42 beds, 14 or more in each
  town, one lease a hall.
- No two descriptions could be swapped between their cards, on one floor or across floors.
