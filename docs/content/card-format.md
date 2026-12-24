The exact shape of a part. A part is one JSON object:

- `part` (string): `shared`, or `floor-` and the floor's number, two digits at least: `floor-01`, `floor-100`. A part of a floor written as a frontier pack (every floor above the tenth) adds the half it holds, `-bestiary`, `-country` or `-places`: `floor-11-bestiary`, `floor-100-places`.
- `cards` (list of cards): the cards of the part, each one of the kinds below.

Rules that hold everywhere:

- Every card is an object with `"card": "<kind>"` and exactly the fields listed for that
  kind. A field that is not listed is refused, and so is a card kind that is not listed.
- Every field is written. A field described as "or null" is written as `null` when it has
  no value; a list with nothing in it is written as `[]`.
- Integers are whole numbers within the stated range; there are no decimals anywhere.
  Share and chance fields are permille (0 to 1000 unless stated).
- Ids and references are lowercase words joined by hyphens.
- Choosing among named values: the value is one of the words listed, spelled exactly.

Value ranges by integer width, used below: `u8` 0 to 255, `u16` 0 to 65535, `u32` 0 to
4294967295, `i8` -128 to 127, `i32` -2147483648 to 2147483647.

## `floor` card

An arsenal card, one per floor. Frontier parts do not accept `floor` cards; they rewrite the floor through bestiary, country and places cards.

- `id` (string): `floor-` and the floor's number, two digits at least: `floor-01`, `floor-100`.
- `floor` (u8): the floor number.
- `name` (string)
- `theme` (Theme, below)
- `summary` (string): two or three sentences: what the floor is like to live and fight on.
- `level_min` (u8): level of the weakest thing that lives here.
- `level_max` (u8): level of the strongest.
- `towns` (list of strings): zone ids of its towns and villages.
- `labyrinth` (string): zone id of its labyrinth.
- `boss` (string): boss id.
- `field_bosses` (list of strings): monster ids.

## Frontier `game-species` card

A catalog identity for a noncombat species. It creates neither a monster nor a harvest record when imported.

- `id` (string)
- `name` (string)
- `floor` (u8)

## Frontier `material-source` card

Records where a floor material comes from when no combat creature drops it. The card does not create a world item or change the compiled pack.

- `item` (string): id of a material on this floor.
- `floor` (u8)
- `sources` (list of one or more MaterialOrigin): the material's sources on this floor or a lower floor.

Each MaterialOrigin is an object with `how` and, except for `garden`, `from`:

- `shop`: `from` is a vendor id that sells the material.
- `trade`: `from` is a vendor that supplies the material to this floor.
- `forage`: `from` is a field, labyrinth, or labyrinth level id where the material is gathered.
- `game`: `from` is a game animal id in the floor's game inventory.
- `boss-part`: `from` is a boss id whose broken part has a reward.
- `garden`: the material is a crop's yield; it has no `from` field.

The checker rejects duplicate sources and checks each source against the world content. Put combat drops on the monster or boss card instead.

## Frontier `utility-tool` card

A world-only utility tool. Import creates an ordinary tool item, recipe and shop stock without a battle item or a game action.

- `id` (string)
- `name` (string)
- `floor` (u8)
- `rarity` (one of `common`, `uncommon`)
- `describe` (string)
- `price` (u32)
- `sold_by` (list of vendor ids)
- `making` (Making, below)

### Making

- `craft` (one of `mixing`, `tailoring`, `smithing`, `carpentry`)
- `station` (one of `still`, `kitchen`, `loom`, `forge`, `bench`; the craft determines which station is valid)
- `difficulty` (u32)
- `minutes` (u32)
- `makes_qty` (u32)
- `ingredients` (list of Mix: one ingredient `id` or food `group`, and `qty`)
- `fuel` (list of Fuel: `stock` and `amount`)
- `parts` (list of Need: `id` and `qty`)

## `zone` card

- `id` (string)
- `floor` (u8)
- `name` (string)
- `kind` (one of `town`, `village`, `field`, `forest`, `cave`, `ruin`, `swamp`, `mountain`, `water`, `dungeon`, `labyrinth`, `boss-room`, `hidden`)
- `safe` (boolean): nothing attacks here and people can rest.
- `hidden` (boolean): has to be found before anyone can go there.
- `level_min` (u8)
- `level_max` (u8)
- `description` (string)
- `connects` (list of Connection)
- `encounters` (list of Encounter): one to four groups in a place with combat; an explicitly quiet place has an empty list and rate 0.
- `encounters_per_hour` (u8): how many encounters an hour of hunting here meets; 0 where nothing is met.
- `inn_price` (u32 or null): Col for a night at the inn; null where there is none.
- `tavern_sessions` (optional list of TavernSession): custom tavern hours; omit it for the three usual sessions.

## `level` card

One level of a floor's labyrinth. The first takes the labyrinth zone's id.

- `id` (string)
- `name` (string)
- `floor` (u8)
- `labyrinth` (string): id of the first level.
- `order` (u8): level number, starting at 1.
- `level_min` and `level_max` (u8)
- `stair_difficulty` (u16): the searching, 0 to 1000, past which someone begins to find the way up. The import writes the stair a thousand more.
- `barred_by` (string or null): field-boss id, on the one level it bars.
- `describe` (string)
- `ground` (list of one to three distinct WorldGround values)
- `encounters` (list of Encounter): one to four groups where combat occurs; an explicitly quiet level has an empty list and rate 0.
- `encounters_per_hour` (u8): how many encounters an hour of hunting here meets; 0 where nothing is met.
- `chests` (list of chest ids)
- `holds` (string): the tell that shows the way up.

## `weapon-type` card

A kind of weapon: what it is to fight with one, and the techniques it gives.

- `id` (string)
- `name` (string)
- `plural` (string)
- `hands` (u8): 1 or 2.
- `reach` (one of `short`, `medium`, `long`)
- `channels` (list of damage kinds, see Damage kinds)
- `identity` (string): one sentence: what choosing this over the others gets and costs.
- `basic_move` (string): move id of the plain attack anyone holding one can make.
- `moves` (list of strings): move ids.
- `first_floor` (u8): floor on which the first weapon of the type can be had.

## `weapon` card

- `id` (string)
- `name` (string)
- `type` (string): weapon type id.
- `floor` (u8)
- `rarity` (Rarity)
- `power` (u8): tier, 1 to 12. The Recruit's Practice Blade is 1, a first-floor shop sword 2, the first floor's rare quest blade 3. Up to the tenth floor a floor's shop weapons sit about one above its number, its rare finds one more, a boss's reward two more; the tier ends at 12, so the request's table gives the tier of a shop weapon and of a trophy for the floors above.
- `channel` (damage kind)
- `accuracy` (i8): added to every attack's accuracy, -20 to 20.
- `penetration` (u16): share of armor this weapon ignores, permille.
- `durability` (u16)
- `encumbrance` (u8): 0 (a knife) to 20 (a great hammer).
- `upgrade_cap` (u8): highest `+N` a smith can bring it to.
- `buy_price` (u32 or null)
- `sell_price` (u32)
- `sources` (list of Source)
- `flavor` (string)

## `armor` card

- `id` (string)
- `name` (string)
- `floor` (u8)
- `rarity` (Rarity)
- `slot` (one of `head`, `torso`, `outer-torso`, `arms`, `legs`, `shield`, `cloak`)
- `class` (one of `cloth`, `leather`, `hide`, `mail`, `scale`, `plate`, `wood`)
- `protection` (Protection)
- `coverage` (u16): share of blows to the covered part that meet the armor, permille.
- `encumbrance` (u8)
- `durability` (u16)
- `buy_price` (u32 or null)
- `sell_price` (u32)
- `sources` (list of Source)
- `flavor` (string)

Frontier floors request plain shop armor for arms and legs. Floors 88 and 91
request shop armor for torso and shield to match their floor books. `outer-torso`
is a distinct torso layer worn over torso armor; it imports as torso armor on
battle layer 2 and covers only the torso. Its coverage scale starts at 400.
Head armor has an encumbrance scale of 2 to 7; other plain armor has a scale of
3 to 7.

## `move` card

A technique, of a weapon type or of a creature's own body.

- `id` (string)
- `name` (string): what it is when nobody knows its name: "rapid diagonal cut".
- `known_as` (string or null): the name it is known by once learned: "Slant". Null for plain attacks.
- `user` (string): the weapon type that grants it, or `natural` for a creature's own.
- `kind` (one of `basic`, `skill`, `heavy`, `area`, `defensive`, `mobility`, `utility`, `ultimate`): `ultimate` is a held weapon type's last word, and a held weapon type (one with a move that asks for skill) has exactly one: `min_proficiency` 900, `interruptible` true, at least three tells, `damage` 2000 to 3200 (a front rank at the low end, one target at the high), and, as the others are, the look-alike of its heaviest skill. It is paid for in the fight and used once a fight, which the import writes. A creature has none.
- `channel` (damage kind or null)
- `damage` (u16): damage as permille of the weapon's ordinary blow; 0 for a technique that does none.
- `accuracy` (i8)
- `startup` (u16): ticks from starting to landing.
- `active` (u16): ticks while landing.
- `recovery` (u16): ticks before the user can act again.
- `stamina` (u16)
- `cooldown` (u16): ticks before it can be used again; 0 for none.
- `aimable` (boolean): can be placed on a chosen part of the body.
- `area` (boolean): catches everyone in reach rather than one target.
- `min_proficiency` (u16): skill with the weapon needed to use it, permille.
- `interruptible` (boolean): a stagger while it is winding up stops it.
- `effects` (list of Effect)
- `tells` (list of Tell)
- `lookalike_of` (string or null): another technique that looks the same until late; null if none.
- `verbs` (list of strings): verbs a narrator can use for it landing, third person past: "raked", "hewed".
- `description` (string)

## `status` card

- `id` (string)
- `name` (string)
- `tags` (list of strings)
- `duration` (u16): ticks it lasts when nothing says otherwise.
- `modifiers` (list of StatModifier)
- `damage_over_time` (u16): vitality lost every 20 ticks while it lasts; 0 for none.
- `control` (boolean): stops its bearer from acting. Needs a nonzero `immunity`.
- `immunity` (u16): ticks after it ends during which it cannot be put on again.
- `seen_as` (string): how it reads on someone, to finish "X was ___ now".

## `body-plan` card

- A shared body plan belongs in `shared`; a plan used only by one floor may appear in that floor's `bestiary` part.
- `id` (string)
- `name` (string)
- `parts` (list of BodyPart): each part comes after the one it hangs from.
- `notes` (string)

## `monster` card

- `id` (string)
- `name` (string)
- `plural` (string)
- `floor` (u8)
- `zones` (list of strings): zone ids where it lives.
- `level` (u8)
- `role` (one of `fodder`, `skirmisher`, `bruiser`, `pack-hunter`, `ambusher`, `guardian`, `caster`, `swarm`, `elite`, `field-boss`)
- `body` (string): body plan id.
- `bulk` (u32): mass against a grown person's, permille: a boar 900, an ogre 4000.
- `attributes` (Attributes)
- `natural_weapons` (list of NaturalWeapon): 0 to 2; an ability-only creature may have no physical natural weapon, but it still needs moves.
- `wears` (list of strings): armor ids it wears.
- `hide` (Protection or null): its own hide, if it wears nothing.
- `moves` (list of strings): move ids.
- `behavior` (Behavior)
- `group_min` (u8): the fewest of it met at once, 1 or more.
- `group_max` (u8): the most, 1 to 4 on a floor above the tenth (the world meets no more than four of a creature at once; a crowd is a swarm body or a boss's adds), 1 to 6 on the floors before.
- `resists` (list of ChannelShare): `[]` on a floor above the tenth. The battle pack has no field for what a creature resists, so the import refuses a creature of a floor above the tenth that fills it; what a creature stops is its `hide` or its armor.
- `weak_to` (list of ChannelShare): `[]` on a floor above the tenth, for the same reason. A creature is weak to a kind of harm by having no `hide` against it.
- `breakable` (list of Breakable)
- `drops` (list of Drop): a creature may have no material drops; each material item it does list must be available on its floor.
- `col_min` (u32)
- `col_max` (u32)
- `world` (WorldStats)
- `lore` (string): two sentences: what it is and what meeting one is like.
- `tell` (string): what a fighter who knows it knows: the thing worth being told beforehand.
- `verbs` (list of strings): verbs for its attacks landing, third person past.

## `boss` card

- `id` (string)
- `title` (string)
- `floor` (u8)
- `room` (string): zone id of the boss room.
- `creature` (a monster card without its `"card"` field, with the fields of the `monster` card above): the boss as a creature. Its `id` is the boss's own.
- `phases` (list of Phase)
- `rumor` (Rumor): what those who were here before wrongly believe about one phase.
- `reward` (string): what whoever strikes the last blow receives; a weapon, armor or item id.
- `recommended_party` (u8)
- `recommended_level` (u8)

## `item` card

- `id` (string)
- `name` (string)
- `floor` (u8)
- `kind` (one of `material`, `consumable`, `quest`, `key`, `trophy`)
- `rarity` (Rarity)
- `buy_price` (u32 or null)
- `sell_price` (u32)
- `effect` (ItemUse or null): what using it does; null for things that are not used.
- `sources` (list of Source)
- `used_for` (string): what people want it for.

## `quest` card

- `id` (string)
- `name` (string)
- `floor` (u8)
- `giver` (string): the zone it is taken in.
- `summary` (string)
- `min_level` (u8)
- `needs` (list of Need)
- `reward_col` (u32)
- `reward_xp` (u32)
- `reward_item` (string or null): weapon, armor or item id.

## `vendor` card

An arsenal card. Frontier parts do not accept `vendor` cards; a frontier pack leaves the floor's existing vendors in place.

- `id` (string)
- `name` (string)
- `floor` (u8)
- `zone` (string): the zone it stands in.
- `kind` (one of `general`, `smith`, `armorer`, `apothecary`)
- `stock` (list of Stock)

## Shared values

Damage kinds: one of `slash`, `pierce`, `blunt`, `fire`.

Rarity: one of `common`, `uncommon`, `rare`, `epic`, `unique`.

## Nested shapes

Each is an object with exactly these fields.

### Theme

- `environment` (string): the one environment the whole floor is: grassland, forest, canals, desert and so on.
- `climate` (string)
- `mood` (string)
- `hazards` (list of strings): what the ground and weather do to a fight here, in plain words.

### Connection

- `to` (string): zone id.
- `minutes` (u16): travel time.
- `barred_by` (optional string): boss id that opens a country route to a later labyrinth level. Omit it for an open route.

### Encounter

- `monster` (string): monster id.
- `count_min` (u8)
- `count_max` (u8)
- `weight` (u16): relative likelihood among the zone's encounters.

### TavernSession

- `opens_at` (u16): minute after midnight when the session opens.
- `closes_at` (u16): minute after midnight when the session closes.

### Source

Where a thing comes from.

- `how` (one of `shop`, `drop`, `quest`, `boss-reward`, `craft`, `chest`, `starting`, `forage`, `game`, `garden`)
- `from` (string or null): the source id. An arsenal card's forage source names a compiled field or a field-kind `zone` card in the same pack. A life ingredient's forage source names a compiled field. Game names an animal in the compiled game inventory. Garden has a null id; the crop names the item it yields.

### BattleGround

- `soft`: the battle phase adds soft ground where the boss stands.
- `dim`: the battle phase dims its arena. Battle grounds are separate from a world's zone ground.

### WorldGround

The `ground` fields of frontier level and `zone-ground` cards take one to three distinct values from `open`, `wooded`, `narrow`, `overlooked`, `loose-footing`, `dark`, `deep-water`, `heights`, `broken` and `slick`.

Each labyrinth level card carries the ground of that level. A `zone-ground` card is required for each open country zone except zones of kind `labyrinth`; the boss room is not an open country zone.

- `broken`: the place's surface is split, undermined or otherwise unreliable underfoot.
- `slick`: the surface is slippery underfoot.

### Protection

How much of a blow of each kind a piece stops, each 0 to 12: cloth 1 to 2, leather and hide 3 to 4, mail 5 to 8 against edges and half that against points and weight, plate 8 to 11.

- `slash` (u8)
- `pierce` (u8)
- `blunt` (u8)
- `fire` (u8)

### Tell

One step of what an onlooker sees before a technique lands.

- `at` (u16): ticks after the technique starts.
- `cue` (string): cue id; a cue is defined by using it.
- `looks_like` (string): the cue in words, as a noun phrase: "the axe going up overhead".
- `specificity` (u8): 1 could be several things, 2 narrows it, 3 is unmistakable.

### Effect

An entry of a move's `effects`: an object with an `"effect"` field naming one of the
following, and exactly that variant's fields.

- `"effect": "apply-status"`: puts a status on whoever is hit, or on the user.
  - `status` (string): status id.
  - `ticks` (u16)
  - `on_self` (boolean): true to put it on the user.
  - `chance` (u16): permille.
- `"effect": "drain"`: takes this much of a gauge from whoever is hit.
  - `gauge` (string): `stamina`, `poise`, `shock`, `focus` or `morale`.
  - `amount` (u16)
- `"effect": "push"`: moves whoever is hit away from the user.
  - `bands` (u8): how many range bands.
- `"effect": "summon"`: brings allies into the fight.
  - `monster` (string): monster id.
  - `count` (u8)
- `"effect": "heal"`: gives the user back vitality.
  - `amount` (u16): permille of vitality.

### ItemUse

The `effect` of an item: an object with a `"use"` field naming one of the following, and
exactly that variant's fields.

- `"use": "heal"`: gives back hit points.
  - `amount` (u16)
- `"use": "cure"`: lifts statuses carrying a tag.
  - `tag` (string)
- `"use": "grant"`: puts a status on the user for some ticks.
  - `status` (string): status id.
  - `ticks` (u16)
- `"use": "throw"`: thrown; puts a status on whoever it hits.
  - `status` (string): status id.
  - `ticks` (u16)

### StatModifier

- `stat` (string): one of the engine's stats: `rate`, `accuracy`, `evasion`, `guard`, `power`, `perception`, `resolve`, `fleet`, `toughness`, `footing`.
- `kind` (one of `flat`, `permille`, `stage`)
- `amount` (i32)

### BodyPart

- `id` (string)
- `parent` (string or null): id of the part it hangs from; null for the root.
- `weight` (u16): share of blows that land here among all parts, as a relative weight.
- `integrity` (u16): how much it takes before it stops working; a man's torso is 100, his hand 18.
- `tags` (list of strings): from vital, torso, head, sense, limb, arm, hand, leg, wing, tail, horn, shell.
- `vital_share` (u16): share of damage here that the creature's life also loses, permille.
- `severable` (boolean)

### Attributes

The six attributes, each 1 to 20. A new adventurer has 6 or 7 in each.

- `might` (u8)
- `agility` (u8)
- `endurance` (u8)
- `perception` (u8)
- `will` (u8)
- `experience` (u8): how practised a fighter it is; close to its level.

### NaturalWeapon

- `id` (string)
- `name` (string)
- `type` (string): the weapon type whose techniques it uses; creature types are cards like any other.
- `power` (u8): how hard it hits for a creature of its level, 1 to 10: 5 is ordinary, 8 a brute's main weapon, 2 a nuisance.
- `channel` (damage kind)
- `accuracy` (i8)
- `penetration` (u16): permille.

### Behavior

- `doctrine` (string): an existing doctrine to fight by, from the inventory.
- `boldness` (u16): 0 (never commits) to 1000 (never holds back).
- `retreat_below` (u16): share of vitality below which it breaks off, permille; 0 fights to the death.
- `focus` (one of `nearest`, `weakest`, `threat`)
- `trigger` (optional; `interaction`): a book-authored interaction provokes the creature's move, and it does not appear in wandering encounters.
- `notes` (string): what it does that the doctrine does not say, in plain words.

### ChannelShare

- `channel` (damage kind)
- `share` (u16): share of such damage it shrugs off (in `resists`) or takes on top (in `weak_to`), permille. Floors 1 to 10 only: the import carries none of it into the battle pack.

### Breakable

A creature's part that can be broken off, and what that costs it. The battle pack knows two consequences and the card can name only the first.

- `part` (string): a part of its body plan.
- `drop` (string or null): a key item carried home by whoever is in the fight when the part is severed. The key's harvest names this creature and part and has a state other than `intact`.
- `disables` (list of strings): move ids it loses with the part. Floors 1 to 10 only, and there it is a note: the import writes nothing of it, because the battle pack has no such link. A piece of equipment stops being usable once the part it is mounted on is crippled, and every technique it grants goes with it. The import grants all of a creature's own techniques through its first natural weapon, so crippling the part that weapon is mounted on removes every one of them and crippling any other part removes none of them; the moves of a weapon type go with a weapon of that type wherever it is mounted. A floor above the tenth leaves `disables` empty, and the check refuses a card that fills it; the book and the codex say only what those mounts do.

### Drop

- `item` (string): item id.
- `chance` (u16): permille per kill.
- `quantity` (u8)

### WorldStats

The rough numbers the world once used to judge a creature before anyone has fought it. Only the hit points of a boss are still read: they set how much more killing it takes than a creature of its level (about 48 hit points a level) and how its phases divide its life. On a floor above the tenth the import takes half of a floor boss's card hit points and five sixteenths of a field boss's, because that is what floors 2 to 10 were tuned to by battle sweeps, so a card states the boss as the design scale has it (a floor boss 8 to 10 times a creature of its level, a field boss 3 to 4 times) and the fight is a fraction of that. Attack and defense are accepted and not used.

- `hp` (u32)
- `attack` (u16)
- `defense` (u16)

### Phase

- `below` (u16): the phase begins when the boss's vitality falls below this share, permille; 1000 for the first.
- `pattern` (string): what people call what it does in this phase: "Axe and Buckler".
- `moves` (list of strings): move ids.
- `adds` (list of Reinforcement): the species brought by this phase; use an empty list when there are none. A phase may bring multiple species, each listed once. Older single-object and `null` values still read as one entry and an empty list.
- `status` (string or null): a status the phase puts on the boss, if any (an enrage).
- `behavior` (string): how its fighting changes, in plain words.
- `ground` (BattleGround or null): the battle ground the phase adds where the boss stands; null clears the preceding phase's ground.

### Reinforcement

- `monster` (string): monster id.
- `count` (u8)
- `per_raiders` (u8): that many for every this many raiders; 0 for a fixed number.

### Rumor

- `phase` (u8): the phase the old story is about, counted from 1.
- `believed` (string): the pattern the old story names: one this boss never uses, with its own look-alike techniques.
- `moves` (list of strings): move ids.

### Need

- `item` (string): item id.
- `quantity` (u8)

### Stock

- `sells` (string): a weapon, armor or item id.
- `price` (u32)
