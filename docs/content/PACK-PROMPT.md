# Content pack request: Aincrad, floors 1 to 10

You are writing game content for a fantasy simulation. Read all of this before writing
anything. Your output is data, not prose: JSON "content cards" in the exact shape given
below, which a program reads and checks. Anything that does not match the shape is
rejected, so the shape matters as much as the ideas.

## 1. The game

A few thousand people are trapped in a sword-fighting world: a floating castle of a
hundred floors, each floor a land of its own about ten kilometres across, stacked one
above another. Dying in the game is dying. To go up a floor, players must cross the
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

Where the first ten floors of Aincrad have well-known places and floor bosses, use them
(Floor 1's lord is Illfang the Kobold Lord and already exists; Floor 2's is a great
bull-headed king in highland pasture; Floor 3 is a misty forest where two elf kingdoms
are at war; Floor 4 is canals and lakes; Floor 10 has an eastern cast, with a serpent
castle and the first katanas). Invent everything else in the same register.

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
  yield a drop that nothing else does.
- **Damage kinds ("channels")**: `slash`, `pierce`, `blunt`, `fire`. Armor and hides stop
  each differently. Mail turns edges and gives way to points; plate turns nearly
  everything and is slow; a shell shrugs off cuts and cracks under a hammer.
- **Gauges** every fighter has: `vitality` (life), `blood`, `stamina`, `poise` (how hard
  they are to stagger), `shock` (pain), `morale`. Moves can drain these.
- **Statuses**: things a fighter is for a while (bleeding, poisoned, staggered, slowed).
- **Behavior.** A creature fights by a **doctrine**, a ready-made way of fighting. Pick
  one from the inventory for each creature and say in words what else is particular
  about it.
- **Weapon types** differ in what they are good at, not only in numbers: reach, speed,
  whether they go through armor, whether they can parry, which skills they have.
- **Floor bosses** fight in **phases** that begin as their life falls (for example at
  100%, 50%, 25%). Each phase has a name people use for it ("Axe and Buckler"), its own
  moves, and may bring reinforcements or an enrage. Every boss also has a **rumor**: one
  phase that earlier visitors describe wrongly, naming a pattern the boss never uses,
  with its own look-alike moves. Parties that trust the rumor are hurt by it.

## 3. Scales

Stay on these scales. They are checked.

| Thing | Scale | Reference points |
|---|---|---|
| Creature and player **level** by floor | F1 1–10, F2 9–15, F3 13–19, F4 17–23, F5 21–27, F6 25–31, F7 29–35, F8 33–39, F9 37–43, F10 41–48 | a floor's boss is 1–2 above its top |
| **Attributes** (might, agility, endurance, perception, will) | 1–20 | new adventurer 6–7 each; Dire Wolf 7/11/3/9/6; a level-10 armored sentinel 12/10/8/10/12; a floor boss 16–18 in what it is best at |
| `experience` attribute | 1–20 | about the creature's level on F1; cap at 20 |
| **Bulk** | permille of a grown person | boar 900, wolf 750, ogre 4000, floor boss 9000–14000 |
| **Weapon `power`** (things players hold) | tier 1–12 | Practice Blade 1; F1 shop sword 2; F1 rare quest sword 3; a floor's shop weapons about floor+1, rare finds +1, boss reward +2 |
| **Natural weapon `power`** (claws, horns) | 1–10, relative to the creature's level | 5 ordinary, 8 a brute's main weapon, 2 a nuisance |
| **Armor protection**, per channel | 0–12 | cloth 1–2; leather, hide 3–4; mail 5–8 vs slash and half that vs pierce and blunt; plate 8–11 |
| Move **`damage`** | permille of an ordinary blow | basic 1000; skill 1300–1800; heavy 2400–3600; area 900–1500 |
| Move **timing** in ticks | `startup` 6–36, `active` 1–3, `recovery` 12–44 | quick thrust 7/1/12; plain cut 10/2/18; skill 12–18 to land, 22–30 to recover; heavy 20–36 to land |
| Move **`stamina`** | 0–30 | basic 5–8; skill 12–20; heavy 12–18 for creatures |
| Move **`min_proficiency`** | permille, 0–1000 | basic 0; first skill 150–300; later skills 400–900 |
| **World stats** (`hp` / `attack` / `defense`) | by level | L1 48/9/2; L5 192/24/8; L10 480/48/20; about +48/+4/+2 per level; elites half again; floor boss about 8–10 times a creature of its level in `hp` |
| **Col** dropped per kill | by level | L1 2–6; L5 20–40; L10 80–120; about doubling every five levels |
| **Prices** in Col | by floor | F1 potion 20–30, shop sword 150, armor 700–900; multiply by about 1.6 per floor |
| **Drop `chance`** | permille | common material 500–700; uncommon 150–300; rare 20–60 |
| `boldness`, `retreat_below`, `coverage`, `penetration`, resist/weak `share` | permille, 0–1000 | |

## 4. What already exists

This is everything the game already defines. **Do not define any of these again.** You
may, and should, refer to them by id wherever they fit: reuse existing cues in your
tells, existing statuses in your effects, existing doctrines for behavior, existing
moves in new weapon types where a move is truly shared.

Floor 1 exists and is playable. For Floor 1, write only **additions**: more weapon
types in its shops, a few more creatures for zones that have only one or two, more
drops and quests. Do not rewrite what is there.

```json
{
  "zone": [{"id":"town-of-beginnings", "name":"Town of Beginnings"}, {"id":"west-field", "name":"West Field"}, {"id":"horunka", "name":"Horunka"}, {"id":"horunka-forest", "name":"Horunka Forest"}, {"id":"hidden-hollow", "name":"Hidden Hollow"}, {"id":"east-hills", "name":"East Hills"}, {"id":"tolbana", "name":"Tolbana"}, {"id":"town-watch-beat", "name":"Town Watch Beat"}, {"id":"kobold-warrens", "name":"Kobold Warrens"}, {"id":"sunken-spider-den", "name":"Sunken Spider Den"}, {"id":"burrow-depths", "name":"Burrow Depths"}, {"id":"illfangs-chamber", "name":"Illfang's Chamber"}],
  "weapon-type": ["curved-sword", "greataxe", "greatsword", "halberd", "hammer", "hand-axe", "katana", "knife", "mace", "beak", "breath", "horn", "mandible", "slam", "tail", "rapier", "spear", "staff", "sword", "unarmed", "war-pick", "tusk", "lash", "kobold-spear", "kobold-blade", "kobold-maul", "sting", "claw", "wolf-jaws", "lord-axe", "lord-tail", "nodachi", "talwar", "bite", "cleaver"],
  "weapon": ["curved-sword", "greataxe", "greatsword", "halberd", "warhammer", "hand-axe", "katana", "dagger", "mace", "rapier", "spear", "staff", "longsword", "fists", "war-pick", "boar-tusks", "nepent-vines", "flowering-vines", "ruin-spear", "ruin-cleaver", "ruin-mace", "ruin-falchion", "sentinel-poleaxe", "wasp-stinger", "burrower-claws", "dire-wolf-fangs", "hill-wolf-fangs", "lord-axe", "lord-nodachi", "lord-talwar", "lord-tail", {"id":"practice-blade", "name":"Recruit's Practice Blade"}, {"id":"anneal-blade", "name":"Anneal Blade"}, {"id":"tolbana-iron-sword", "name":"Tolbana Iron Sword"}, "nepent-maw", "fangs", "kobold-cleaver", {"id":"recruits-practice-blade", "name":"Recruit's Practice Blade"}],
  "armor": ["ruin-hide", "ruin-scale", "sentinel-plate", "lord-mail", {"id":"traveling-cloak", "name":"Novice's Traveling Cloak"}, {"id":"kobold-hide-vest", "name":"Kobold Hide Vest"}, {"id":"coat-of-midnight", "name":"Coat of Midnight"}, "padded-cap", "padded-jack", "padded-sleeves", "padded-leggings", "mail-coif", "mail-shirt", "mail-sleeves", "mail-chausses", "plate-helm", "plate-cuirass", "plate-vambraces", "plate-greaves", "kobold-hide", {"id":"novices-traveling-cloak", "name":"Novice's Traveling Cloak"}],
  "move": ["curved-sword-cut", "curved-sword-placed-cut", "curved-sword-parting-arc", "crescent-draw", "wheel-cut", "hooking-moon", "falling-reed", "greataxe-hew", "greataxe-placed-hew", "greataxe-parting-butt", "timber-fall", "broad-reap", "grave-arc", "red-wedge", "greatsword-hewing-cut", "greatsword-placed-hew", "greatsword-receding-cut", "iron-gate", "cleaving-step", "half-sword", "kings-fall", "halberd-cut", "halberd-placed-thrust", "halberd-parting-hook", "long-reap", "crows-beak", "gate-break", "banner-fall", "smash", "aimed-smash", "parting-blow", "concussive-blow", "hand-axe-chop", "hand-axe-placed-chop", "hand-axe-check", "bearded-hook", "splitter-step", "close-hew", "returning-bite", "katana-cut", "katana-placed-cut", "katana-passing-cut", "draw-cut", "rising-cut", "crossing-cut", "falling-reed-katana", "stab", "hamstring", "mace-swing", "mace-placed-blow", "mace-checking-blow", "bell-ringer", "iron-knell", "shield-breaker", "pilgrims-fall", "beak-jab", "beak-hammer", "fire-breath-gout", "fire-breath-line", "horn-toss-shared", "horn-charge", "horn-rake", "mandible-shear", "mandible-clamp", "body-shove", "body-crush", "ground-pound", "tail-whip-shared", "tail-sweep-shared", "tail-crush", "rapier-thrust", "rapier-placed-thrust", "rapier-slip", "needle-line", "glass-step", "piercing-rain", "last-measure", "thrust", "aimed-thrust", "parting-thrust", "linear", "staff-strike", "staff-placed-strike", "staff-retreating-jab", "long-guard", "ash-sweep", "vaulting-blow", "rooted-thrust", "slash", "aimed-cut", "riposte", "slant", "parry", "counter-cut", "parting-cut", "vertical", "horizontal", "sonic-leap", "feint", "punch", "war-pick-strike", "war-pick-placed-strike", "war-pick-backstep-blow", "nail-driver", "raven-pick", "plate-cracker", "quarry-stroke", "gore", "charge", "lash", "vine-slam", "lunge", "overhead-chop", "crushing-swing", "sting", "impale", "parting-sting", "rake", "rend", "savage", "cleave", "skull-splitter", "tail-sweep", "gengetsu", "tsumujiguruma", "ukifune", "talwar-arc", "talwar-drop", "guard", "dodge", "wait", "watch", "flee", "surrender", "recover-weapon", "stabilize", "advance", "withdraw", "disengage", "protect", "rally", "bite", "parting-snap", "rouse", "drink-draught", "bind-wound", "throw-flask", "throw-smoke", "throw-net", "coat-blade", "draw-sidearm", "drink-tonic", "taunt", "warning", "call-out", "order"],
  "status": ["wasp-venom", "lord-wary", "lord-enraged", "guarding", "dodging", "staggered", "downed", "faint", "winded", "reeling", "collapsed", "disarmed", "shaken", "broken", "protecting", "taunted", "parrying", "stabilized", "bleeding", "poisoned", "burning", "stunned", "slowed", "hasted", "netted", "coated-venom", "flowing", "berserk", "smoke-blind", "off-balance", "pinned", "dazed", "armor-cracked", "hamstrung", "braced", "constricted"],
  "body-plan": ["kobold-lord", "humanoid", "quadruped", "plant", "flowering-plant", "insect", "tusker", "burrower", "serpent", "bird", "giant", "ox", "spider", "fish", "bat", "turtle", "lizard", "ooze"],
  "monster": [{"id":"frenzy-boar", "name":"Frenzy Boar"}, {"id":"little-nepent", "name":"Little Nepent"}, {"id":"flowering-nepent", "name":"Flowering Nepent"}, {"id":"ruin-kobold-sentry", "name":"Ruin Kobold Sentry"}, {"id":"ruin-kobold-guard", "name":"Ruin Kobold Guard"}, {"id":"ruin-kobold-trooper", "name":"Ruin Kobold Trooper"}, {"id":"ruin-kobold-vanguard", "name":"Ruin Kobold Vanguard"}, {"id":"ruin-kobold-sentinel", "name":"Ruin Kobold Sentinel"}, {"id":"thornback-wasp", "name":"Thornback Wasp"}, {"id":"warren-burrower", "name":"Warren Burrower"}, {"id":"dire-wolf", "name":"Dire Wolf"}, {"id":"hill-wolf", "name":"Hill Wolf"}, "illfang", "human", "great-wolf", "kobold"],
  "boss": [{"id":"illfang-the-kobold-lord", "name":"Illfang the Kobold Lord"}],
  "item": [{"id":"herbal-draught", "name":"Herbal Draught"}, "bandage", "fire-flask", "smoke-pot", "weighted-net", "venom-phial", "quickening-tonic", {"id":"boar-hide", "name":"Boar Hide"}, {"id":"wolf-fang", "name":"Wolf Fang"}, {"id":"nepent-ovule", "name":"Nepent Ovule"}, {"id":"hollow-amber", "name":"Hollow Amber"}, {"id":"kobold-iron", "name":"Kobold Iron"}, {"id":"blank-page", "name":"Blank Page"}, {"id":"guide", "name":"Guide"}, {"id":"iron-hand", "name":"Iron Hand"}, {"id":"braced-arm", "name":"Braced Arm"}, {"id":"peg-leg", "name":"Peg Leg"}, {"id":"lords-tail-spine", "name":"Lord's Tail Spine"}],
  "quest": [{"id":"secret-medicine-of-the-forest", "name":"Secret Medicine of the Forest"}],
  "vendor": ["tob-general", "horunka-potions", "tolbana-general", "tolbana-smith"],
  "cue": ["curved-sword-low-draw", "crescent-draw-rise", "wheel-cut-turn", "curved-sword-wide-guard", "hooking-moon-return", "curved-sword-high-draw", "falling-reed-drop", "greataxe-high-set", "timber-fall-line", "broad-reap-level", "greataxe-low-drag", "grave-arc-lift", "greataxe-deep-wind", "red-wedge-step", "greatsword-low-cross", "iron-gate-rise", "cleaving-step-stride", "greatsword-shortened-grip", "half-sword-point", "greatsword-overhead-set", "kings-fall-drop", "halberd-middle-guard", "long-reap-edge", "crows-beak-point", "halberd-rear-load", "gate-break-butt", "halberd-high-banner", "banner-fall-tilt", "hammer-hefted", "hand-axe-side-cock", "bearded-hook-turn", "splitter-step-drop", "hand-axe-low-ready", "close-hew-rise", "hand-axe-wide-wind", "returning-bite-reverse", "katana-sheathed-grip", "draw-cut-thumb", "rising-cut-knee", "katana-side-guard", "crossing-cut-step", "katana-high-guard", "falling-reed-katana-line", "mace-shoulder-cock", "bell-ringer-rise", "iron-knell-drop", "mace-forward-set", "shield-breaker-drive", "mace-high-reach", "pilgrims-fall-hop", "bird-neck-drawn", "beak-locked-down", "deep-chest-inhale", "throat-glowing-red", "jaw-aimed-low", "hoof-scrape", "horns-lowered", "horned-head-cocked", "horn-rake-turn", "mandibles-spread", "mandibles-angle-in", "mass-drawing-back", "mass-surging-forward", "heavy-limbs-raised", "body-bunched-down", "tail-drawn-wide", "tail-dropping-low", "tail-rising", "tail-tip-folding", "rapier-narrow-guard", "needle-line-flash", "glass-step-turn", "rapier-high-line", "piercing-rain-beat", "rapier-long-lunge", "last-measure-flash", "point-drawn-back", "linear-flash", "staff-level-set", "long-guard-sweep", "ash-sweep-drop", "staff-ground-plant", "vaulting-blow-lift", "staff-rear-chamber", "rooted-thrust-drive", "weapon-raised", "quick-return", "skill-stance", "blade-light", "diagonal-arc", "blade-angled", "overhead-heft", "blade-high", "vertical-fall", "wide-wind-up", "sweeping-arc", "leaping", "fist-cocked", "war-pick-tight-cock", "nail-driver-line", "raven-pick-hook", "war-pick-cross-body", "plate-cracker-turn", "war-pick-high-cock", "quarry-stroke-drop", "head-lowered", "charging", "pawing-ground", "full-charge", "vine-drawn-back", "vine-whipping", "vines-coiling", "vines-coming-down", "spear-drawn-back", "blade-overhead", "maul-wound-back", "stinger-curled", "diving", "abdomen-arched", "stinger-plunging", "claws-raised", "rearing-up", "claws-sweeping", "haunches-set", "jaws-lunging", "axe-hauled-back", "axe-overhead", "axe-falling", "tail-coiled", "tail-whipping", "long-blade-low", "long-blade-turning", "long-blade-rising", "curved-blade-high", "curved-blade-falling", "turning-to-run", "hands-raised", "reaching-down", "kneeling-down", "closing-in", "backing-off", "stepping-between", "drawing-breath", "jaws-open", "hauling-up", "bottle-raised", "binding", "arm-cocked", "phial-uncorked", "hand-to-belt", "cut-committed", "point-leveled", "thrust-committed", "smash-committed", "measuring-stance", "crouch"],
  "doctrine": ["ruin-sentry", "ruin-guard", "ruin-trooper", "ruin-vanguard", "ruin-sentinel", "hill-pack", "lord-axe", "lord-guarded", "lord-nodachi", "swing", "idle", "guard-when-low", "bold", "cautious", "opportunist", "skilled", "honorable", "wolf-pack", "kobold-guard", "vanguard", "captain", "support", "duelist", "mob", "adventurer"],
  "gauges": ["vitality", "blood", "stamina", "shock", "poise", "focus", "momentum", "rage", "stress", "barrier", "control", "morale"],
  "stats": ["rate", "accuracy", "evasion", "guard", "power", "perception", "resolve", "leadership", "fleet", "frame", "toughness", "wind", "footing"],
  "part-tags": ["abdomen", "arm", "back", "bloom", "body", "bulb", "core", "fins", "forelegs", "hand", "head", "hindlegs", "horn", "horns", "left-arm", "left-digger", "left-foreleg", "left-hand", "left-hindleg", "left-leg", "left-legs", "left-vine", "left-wing", "leg", "legs", "limb", "neck", "pseudopods", "right-arm", "right-digger", "right-foreleg", "right-hand", "right-hindleg", "right-leg", "right-legs", "right-vine", "right-wing", "root", "roots", "sense", "shell", "snout", "spinnerets", "stalk", "tail", "thorax", "torso", "vine", "vital", "wing"]
}
```

## 5. What to write

### Shared (`"part": "shared"`)

Things that belong to no one floor.

- **Weapon types for players.** The game has `sword`, `spear`, `hammer` and `knife`.
  Add about ten more so that fourteen or so exist, each with a clear identity: for
  example rapier, curved sword, two-handed sword, hand axe, two-handed axe, mace, halberd,
  war pick, staff, claws, whip, katana (first found on Floor 10, by way of the curved
  sword). Say on which floor each first appears; spread them over floors 1 to 6.
- **Moves for each weapon type**: 7 to 10 each. One basic attack, one aimed attack that
  can be placed on a body part, one defensive or parting move, and 4 to 7 sword skills
  with rising `min_proficiency`. Give every skill tells. Within and across weapon types,
  write several look-alike pairs.
- **Body plans** for creature shapes the game lacks (it has `humanoid`, `quadruped`,
  `plant`, `insect`, `tusker`): for example serpent, bird, giant, ox, spider, fish, bat,
  turtle, lizard, ooze. 8 to 12 new plans.
- **Statuses** you need that do not exist: 8 to 14.
- **Creature weapon types** (horn, claw, tail, wing, slam, breath and so on) and their
  moves, when several floors' creatures share them.
- **Armor sets** that are sold on many floors, if any.

### Each floor (`"part": "floor-01"` to `"floor-10"`)

| Card | How many per floor |
|---|---|
| `floor` | exactly 1 |
| `zone` | 8 to 10: 1 or 2 towns or villages, 4 or 5 wild zones, 1 dungeon or cave, 1 hidden place, the labyrinth, the boss room |
| `monster` | 11 to 14 ordinary, of which 2 are elites, plus 1 field boss |
| `boss` | exactly 1, with 3 phases (2 is allowed on floors 1 to 3), a rumor, and at least one breakable part |
| `move` | whatever the floor's creatures need that is not shared: usually 12 to 20 |
| `weapon` | 8 to 10, across at least 6 weapon types, including 1 rare quest reward and the boss's last-attack reward if it is a weapon |
| `armor` | 5 to 7, across slots and classes |
| `item` | 12 to 16: one or two drops per creature family, 2 or 3 consumables, quest items, the boss's part drops |
| `quest` | 3 to 5 |
| `vendor` | 3 or 4 |

(For Floor 1: 4 to 6 new monsters, 6 to 8 new weapons across the new types, 3 or 4 armor
pieces, 6 to 8 items, 2 or 3 quests, vendors as needed, and no `floor` or `boss` card.)

Suggested environments. Keep them unless you have a simpler, better one; never give two
floors the same.

1. Grassland, woods and kobold ruins (exists)
2. Table mountains and highland pasture: herds, hornets, bull-men
3. Great misty forest: wolves, spiders, walking trees, two warring elf kingdoms
4. Canals, lakes and reed marsh: travel by boat; fish-men, crabs, water snakes
5. Old ruins and catacombs under dry hills: the restless dead, stone guardians
6. Stone canyons and quarries: lizards, golems, cliff birds
7. Warm coast and river plain: a gambling town; lizardmen, coastal beasts
8. Giant trees: towns in the branches; apes, great insects, tree serpents
9. Black-rock highlands and a dark elf castle: knights, wyverns, hounds
10. Eastern hills and a serpent castle: armored warriors, snake-folk, the first katanas

### What makes a card good

- **Every creature is worth knowing something about.** Its `tell` is one sentence a
  veteran would tell a newcomer, and it must be true of the card: a move with a long
  wind-up, a weak channel, a part worth breaking, what it does when hurt.
- **No two creatures on a floor fight alike.** Vary body plan, role, doctrine, group
  size, what they resist, how they open and what they do when losing.
- **Families.** A floor's creatures come in three or four families (a beast, a tribe of
  humanoids, something of the environment), each with weaker and stronger members that
  share drops and some moves.
- **Zones make a journey.** Town → near fields (lowest levels) → far zones → dungeon →
  labyrinth → boss room, with levels rising along the way and every zone reachable.
- **Weapons differ by more than power.** Use accuracy, penetration, encumbrance and
  durability so that two weapons of a tier are a real choice.
- **Economy closes.** Every material is dropped by something and wanted for something;
  every weapon and armor piece has a source; every vendor sells things that exist.

## 6. Output format

- Write **one JSON object per part**, in a fenced `json` block, in this order:
  `shared`, then `floor-01` to `floor-10`. One part per message is fine. If a part is too
  long for one message, stop at the end of a card, close the JSON properly, and continue
  in the next message with a **new object with the same `part`** and the remaining cards.
- Every card is an object with `"card": "<kind>"` and exactly the fields of that kind.
  **Every field is required**; where the schema allows `null` or an empty list, write
  `null` or `[]`. No comments, no trailing commas, no extra fields, no `...`.
- **Ids** are lowercase words joined by hyphens, unique within their kind across the
  whole pack and against the inventory. Refer to things only by id. A cue id used in a
  `tell` is defined by using it; reuse one cue id for the same sight everywhere.
- After each part, outside the JSON, add a one-line count of cards by kind. Nothing else:
  no commentary, no design notes.
- Before sending a part, check: every id you refer to is defined in this part, an
  earlier part, or the inventory; every number is on its scale; every creature has a
  body plan, a doctrine, moves, drops and at least three verbs; every boss phase uses
  only moves its creature has.

### Schema

The exact shape of a part. Field descriptions carry the scales.

```json
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "PackPart",
  "description": "One file of a pack: the shared arsenal, or everything that belongs to one floor.",
  "type": "object",
  "properties": {
    "cards": {
      "type": "array",
      "items": {
        "$ref": "#/$defs/Card"
      }
    },
    "part": {
      "description": "`shared`, or `floor-01` to `floor-10`.",
      "type": "string"
    }
  },
  "additionalProperties": false,
  "required": [
    "part",
    "cards"
  ],
  "$defs": {
    "ArmorClass": {
      "type": "string",
      "enum": [
        "cloth",
        "leather",
        "hide",
        "mail",
        "scale",
        "plate"
      ]
    },
    "ArmorSlot": {
      "type": "string",
      "enum": [
        "head",
        "torso",
        "arms",
        "legs",
        "shield",
        "cloak"
      ]
    },
    "Attributes": {
      "description": "The six attributes, each 1 to 20. A new adventurer has 6 or 7 in each.",
      "type": "object",
      "properties": {
        "agility": {
          "type": "integer",
          "format": "uint8",
          "maximum": 255,
          "minimum": 0
        },
        "endurance": {
          "type": "integer",
          "format": "uint8",
          "maximum": 255,
          "minimum": 0
        },
        "experience": {
          "description": "How practised a fighter it is; close to its level.",
          "type": "integer",
          "format": "uint8",
          "maximum": 255,
          "minimum": 0
        },
        "might": {
          "type": "integer",
          "format": "uint8",
          "maximum": 255,
          "minimum": 0
        },
        "perception": {
          "type": "integer",
          "format": "uint8",
          "maximum": 255,
          "minimum": 0
        },
        "will": {
          "type": "integer",
          "format": "uint8",
          "maximum": 255,
          "minimum": 0
        }
      },
      "additionalProperties": false,
      "required": [
        "might",
        "agility",
        "endurance",
        "perception",
        "will",
        "experience"
      ]
    },
    "Behavior": {
      "type": "object",
      "properties": {
        "boldness": {
          "description": "0 (never commits) to 1000 (never holds back).",
          "type": "integer",
          "format": "uint16",
          "maximum": 65535,
          "minimum": 0
        },
        "doctrine": {
          "description": "An existing doctrine to fight by, from the inventory.",
          "type": "string"
        },
        "focus": {
          "$ref": "#/$defs/Focus"
        },
        "notes": {
          "description": "What it does that the doctrine does not say, in plain words.",
          "type": "string"
        },
        "retreat_below": {
          "description": "Share of vitality below which it breaks off, permille; 0 fights to the death.",
          "type": "integer",
          "format": "uint16",
          "maximum": 65535,
          "minimum": 0
        }
      },
      "additionalProperties": false,
      "required": [
        "doctrine",
        "boldness",
        "retreat_below",
        "focus",
        "notes"
      ]
    },
    "BodyPart": {
      "type": "object",
      "properties": {
        "id": {
          "type": "string"
        },
        "integrity": {
          "description": "How much it takes before it stops working; a man's torso is 100, his hand 18.",
          "type": "integer",
          "format": "uint16",
          "maximum": 65535,
          "minimum": 0
        },
        "parent": {
          "type": [
            "string",
            "null"
          ]
        },
        "severable": {
          "type": "boolean"
        },
        "tags": {
          "description": "From: vital, torso, head, sense, limb, arm, hand, leg, wing, tail, horn, shell.",
          "type": "array",
          "items": {
            "type": "string"
          }
        },
        "vital_share": {
          "description": "Share of damage here that the creature's life also loses, permille.",
          "type": "integer",
          "format": "uint16",
          "maximum": 65535,
          "minimum": 0
        },
        "weight": {
          "description": "Share of blows that land here among all parts, as a relative weight.",
          "type": "integer",
          "format": "uint16",
          "maximum": 65535,
          "minimum": 0
        }
      },
      "additionalProperties": false,
      "required": [
        "id",
        "weight",
        "integrity",
        "tags",
        "vital_share",
        "severable"
      ]
    },
    "Breakable": {
      "type": "object",
      "properties": {
        "disables": {
          "description": "Techniques it loses with the part.",
          "type": "array",
          "items": {
            "type": "string"
          }
        },
        "drop": {
          "description": "What breaking it yields, if anything.",
          "type": [
            "string",
            "null"
          ]
        },
        "part": {
          "description": "A part of its body plan.",
          "type": "string"
        }
      },
      "additionalProperties": false,
      "required": [
        "part",
        "disables"
      ]
    },
    "Card": {
      "oneOf": [
        {
          "type": "object",
          "properties": {
            "boss": {
              "type": "string"
            },
            "card": {
              "type": "string",
              "const": "floor"
            },
            "field_bosses": {
              "type": "array",
              "items": {
                "type": "string"
              }
            },
            "floor": {
              "type": "integer",
              "format": "uint8",
              "maximum": 255,
              "minimum": 0
            },
            "id": {
              "description": "`floor-01` to `floor-10`.",
              "type": "string"
            },
            "labyrinth": {
              "type": "string"
            },
            "level_max": {
              "type": "integer",
              "format": "uint8",
              "maximum": 255,
              "minimum": 0
            },
            "level_min": {
              "description": "Levels of what lives here, lowest and highest.",
              "type": "integer",
              "format": "uint8",
              "maximum": 255,
              "minimum": 0
            },
            "name": {
              "type": "string"
            },
            "summary": {
              "description": "Two or three sentences: what the floor is like to live and fight on.",
              "type": "string"
            },
            "theme": {
              "$ref": "#/$defs/Theme"
            },
            "towns": {
              "type": "array",
              "items": {
                "type": "string"
              }
            }
          },
          "additionalProperties": false,
          "required": [
            "card",
            "id",
            "floor",
            "name",
            "theme",
            "summary",
            "level_min",
            "level_max",
            "towns",
            "labyrinth",
            "boss",
            "field_bosses"
          ]
        },
        {
          "type": "object",
          "properties": {
            "card": {
              "type": "string",
              "const": "zone"
            },
            "connects": {
              "type": "array",
              "items": {
                "$ref": "#/$defs/Connection"
              }
            },
            "description": {
              "type": "string"
            },
            "encounters": {
              "type": "array",
              "items": {
                "$ref": "#/$defs/Encounter"
              }
            },
            "encounters_per_hour": {
              "description": "How many encounters an hour of hunting here meets; 0 where nothing is met.",
              "type": "integer",
              "format": "uint8",
              "maximum": 255,
              "minimum": 0
            },
            "floor": {
              "type": "integer",
              "format": "uint8",
              "maximum": 255,
              "minimum": 0
            },
            "hidden": {
              "description": "Has to be found before anyone can go there.",
              "type": "boolean"
            },
            "id": {
              "type": "string"
            },
            "inn_price": {
              "description": "Col for a night at the inn; absent where there is none.",
              "type": [
                "integer",
                "null"
              ],
              "format": "uint32",
              "minimum": 0
            },
            "kind": {
              "$ref": "#/$defs/ZoneKind"
            },
            "level_max": {
              "type": "integer",
              "format": "uint8",
              "maximum": 255,
              "minimum": 0
            },
            "level_min": {
              "type": "integer",
              "format": "uint8",
              "maximum": 255,
              "minimum": 0
            },
            "name": {
              "type": "string"
            },
            "safe": {
              "description": "Nothing attacks here and people can rest.",
              "type": "boolean"
            }
          },
          "additionalProperties": false,
          "required": [
            "card",
            "id",
            "floor",
            "name",
            "kind",
            "safe",
            "hidden",
            "level_min",
            "level_max",
            "description",
            "connects",
            "encounters",
            "encounters_per_hour"
          ]
        },
        {
          "description": "A kind of weapon: what it is to fight with one, and the techniques it gives.",
          "type": "object",
          "properties": {
            "basic_move": {
              "description": "The plain attack anyone holding one can make.",
              "type": "string"
            },
            "card": {
              "type": "string",
              "const": "weapon-type"
            },
            "channels": {
              "type": "array",
              "items": {
                "$ref": "#/$defs/Channel"
              }
            },
            "first_floor": {
              "description": "Floor on which the first weapon of the type can be had.",
              "type": "integer",
              "format": "uint8",
              "maximum": 255,
              "minimum": 0
            },
            "hands": {
              "description": "1 or 2.",
              "type": "integer",
              "format": "uint8",
              "maximum": 255,
              "minimum": 0
            },
            "id": {
              "type": "string"
            },
            "identity": {
              "description": "One sentence: what choosing this over the others gets and costs.",
              "type": "string"
            },
            "moves": {
              "type": "array",
              "items": {
                "type": "string"
              }
            },
            "name": {
              "type": "string"
            },
            "plural": {
              "type": "string"
            },
            "reach": {
              "$ref": "#/$defs/Reach"
            }
          },
          "additionalProperties": false,
          "required": [
            "card",
            "id",
            "name",
            "plural",
            "hands",
            "reach",
            "channels",
            "identity",
            "basic_move",
            "moves",
            "first_floor"
          ]
        },
        {
          "type": "object",
          "properties": {
            "accuracy": {
              "description": "Added to every attack's accuracy, -20 to 20.",
              "type": "integer",
              "format": "int8",
              "maximum": 127,
              "minimum": -128
            },
            "buy_price": {
              "type": [
                "integer",
                "null"
              ],
              "format": "uint32",
              "minimum": 0
            },
            "card": {
              "type": "string",
              "const": "weapon"
            },
            "channel": {
              "$ref": "#/$defs/Channel"
            },
            "durability": {
              "type": "integer",
              "format": "uint16",
              "maximum": 65535,
              "minimum": 0
            },
            "encumbrance": {
              "description": "0 (a knife) to 20 (a great hammer).",
              "type": "integer",
              "format": "uint8",
              "maximum": 255,
              "minimum": 0
            },
            "flavor": {
              "type": "string"
            },
            "floor": {
              "type": "integer",
              "format": "uint8",
              "maximum": 255,
              "minimum": 0
            },
            "id": {
              "type": "string"
            },
            "name": {
              "type": "string"
            },
            "penetration": {
              "description": "Share of armor this weapon ignores, permille.",
              "type": "integer",
              "format": "uint16",
              "maximum": 65535,
              "minimum": 0
            },
            "power": {
              "description": "Tier, 1 to 12: the Recruit's Practice Blade is 1, a first-floor shop sword 2, the\nfirst floor's rare quest blade 3. A floor's shop weapons sit about one above its\nnumber, its rare finds one more, a boss's reward two more.",
              "type": "integer",
              "format": "uint8",
              "maximum": 255,
              "minimum": 0
            },
            "rarity": {
              "$ref": "#/$defs/Rarity"
            },
            "sell_price": {
              "type": "integer",
              "format": "uint32",
              "minimum": 0
            },
            "sources": {
              "type": "array",
              "items": {
                "$ref": "#/$defs/Source"
              }
            },
            "type": {
              "type": "string"
            },
            "upgrade_cap": {
              "description": "Highest `+N` a smith can bring it to.",
              "type": "integer",
              "format": "uint8",
              "maximum": 255,
              "minimum": 0
            }
          },
          "additionalProperties": false,
          "required": [
            "card",
            "id",
            "name",
            "type",
            "floor",
            "rarity",
            "power",
            "channel",
            "accuracy",
            "penetration",
            "durability",
            "encumbrance",
            "upgrade_cap",
            "sell_price",
            "sources",
            "flavor"
          ]
        },
        {
          "type": "object",
          "properties": {
            "buy_price": {
              "type": [
                "integer",
                "null"
              ],
              "format": "uint32",
              "minimum": 0
            },
            "card": {
              "type": "string",
              "const": "armor"
            },
            "class": {
              "$ref": "#/$defs/ArmorClass"
            },
            "coverage": {
              "description": "Share of blows to the covered part that meet the armor, permille.",
              "type": "integer",
              "format": "uint16",
              "maximum": 65535,
              "minimum": 0
            },
            "durability": {
              "type": "integer",
              "format": "uint16",
              "maximum": 65535,
              "minimum": 0
            },
            "encumbrance": {
              "type": "integer",
              "format": "uint8",
              "maximum": 255,
              "minimum": 0
            },
            "flavor": {
              "type": "string"
            },
            "floor": {
              "type": "integer",
              "format": "uint8",
              "maximum": 255,
              "minimum": 0
            },
            "id": {
              "type": "string"
            },
            "name": {
              "type": "string"
            },
            "protection": {
              "$ref": "#/$defs/Protection"
            },
            "rarity": {
              "$ref": "#/$defs/Rarity"
            },
            "sell_price": {
              "type": "integer",
              "format": "uint32",
              "minimum": 0
            },
            "slot": {
              "$ref": "#/$defs/ArmorSlot"
            },
            "sources": {
              "type": "array",
              "items": {
                "$ref": "#/$defs/Source"
              }
            }
          },
          "additionalProperties": false,
          "required": [
            "card",
            "id",
            "name",
            "floor",
            "rarity",
            "slot",
            "class",
            "protection",
            "coverage",
            "encumbrance",
            "durability",
            "sell_price",
            "sources",
            "flavor"
          ]
        },
        {
          "type": "object",
          "properties": {
            "accuracy": {
              "type": "integer",
              "format": "int8",
              "maximum": 127,
              "minimum": -128
            },
            "active": {
              "type": "integer",
              "format": "uint16",
              "maximum": 65535,
              "minimum": 0
            },
            "aimable": {
              "description": "Can be placed on a chosen part of the body.",
              "type": "boolean"
            },
            "area": {
              "description": "Catches everyone in reach rather than one target.",
              "type": "boolean"
            },
            "card": {
              "type": "string",
              "const": "move"
            },
            "channel": {
              "anyOf": [
                {
                  "$ref": "#/$defs/Channel"
                },
                {
                  "type": "null"
                }
              ]
            },
            "cooldown": {
              "description": "Ticks before it can be used again; 0 for none.",
              "type": "integer",
              "format": "uint16",
              "maximum": 65535,
              "minimum": 0
            },
            "damage": {
              "description": "Damage as permille of the weapon's ordinary blow; 0 for a technique that does none.",
              "type": "integer",
              "format": "uint16",
              "maximum": 65535,
              "minimum": 0
            },
            "description": {
              "type": "string"
            },
            "effects": {
              "type": "array",
              "items": {
                "$ref": "#/$defs/MoveEffect"
              }
            },
            "id": {
              "type": "string"
            },
            "interruptible": {
              "description": "A stagger while it is winding up stops it.",
              "type": "boolean"
            },
            "kind": {
              "$ref": "#/$defs/MoveKind"
            },
            "known_as": {
              "description": "The name it is known by once learned: \"Slant\". Absent for plain attacks.",
              "type": [
                "string",
                "null"
              ]
            },
            "lookalike_of": {
              "description": "Another technique that looks the same until late; absent if none.",
              "type": [
                "string",
                "null"
              ]
            },
            "min_proficiency": {
              "description": "Skill with the weapon needed to use it, permille.",
              "type": "integer",
              "format": "uint16",
              "maximum": 65535,
              "minimum": 0
            },
            "name": {
              "description": "What it is when nobody knows its name: \"rapid diagonal cut\".",
              "type": "string"
            },
            "recovery": {
              "type": "integer",
              "format": "uint16",
              "maximum": 65535,
              "minimum": 0
            },
            "stamina": {
              "type": "integer",
              "format": "uint16",
              "maximum": 65535,
              "minimum": 0
            },
            "startup": {
              "description": "Ticks from starting to landing, while landing, and before the user can act again.",
              "type": "integer",
              "format": "uint16",
              "maximum": 65535,
              "minimum": 0
            },
            "tells": {
              "type": "array",
              "items": {
                "$ref": "#/$defs/Tell"
              }
            },
            "user": {
              "description": "The weapon type that grants it, or `natural` for a creature's own.",
              "type": "string"
            },
            "verbs": {
              "description": "Verbs a narrator can use for it landing, third person past: \"raked\", \"hewed\".",
              "type": "array",
              "items": {
                "type": "string"
              }
            }
          },
          "additionalProperties": false,
          "required": [
            "card",
            "id",
            "name",
            "user",
            "kind",
            "damage",
            "accuracy",
            "startup",
            "active",
            "recovery",
            "stamina",
            "cooldown",
            "aimable",
            "area",
            "min_proficiency",
            "interruptible",
            "effects",
            "tells",
            "verbs",
            "description"
          ]
        },
        {
          "type": "object",
          "properties": {
            "card": {
              "type": "string",
              "const": "status"
            },
            "control": {
              "description": "Stops its bearer from acting. Needs `immunity`.",
              "type": "boolean"
            },
            "damage_over_time": {
              "description": "Vitality lost every 20 ticks while it lasts; 0 for none.",
              "type": "integer",
              "format": "uint16",
              "maximum": 65535,
              "minimum": 0
            },
            "duration": {
              "description": "Ticks it lasts when nothing says otherwise.",
              "type": "integer",
              "format": "uint16",
              "maximum": 65535,
              "minimum": 0
            },
            "id": {
              "type": "string"
            },
            "immunity": {
              "description": "Ticks after it ends during which it cannot be put on again.",
              "type": "integer",
              "format": "uint16",
              "maximum": 65535,
              "minimum": 0
            },
            "modifiers": {
              "type": "array",
              "items": {
                "$ref": "#/$defs/StatModifier"
              }
            },
            "name": {
              "type": "string"
            },
            "seen_as": {
              "description": "How it reads on someone, to finish \"X was ___ now\".",
              "type": "string"
            },
            "tags": {
              "type": "array",
              "items": {
                "type": "string"
              }
            }
          },
          "additionalProperties": false,
          "required": [
            "card",
            "id",
            "name",
            "tags",
            "duration",
            "modifiers",
            "damage_over_time",
            "control",
            "immunity",
            "seen_as"
          ]
        },
        {
          "type": "object",
          "properties": {
            "card": {
              "type": "string",
              "const": "body-plan"
            },
            "id": {
              "type": "string"
            },
            "name": {
              "type": "string"
            },
            "notes": {
              "type": "string"
            },
            "parts": {
              "type": "array",
              "items": {
                "$ref": "#/$defs/BodyPart"
              }
            }
          },
          "additionalProperties": false,
          "required": [
            "card",
            "id",
            "name",
            "parts",
            "notes"
          ]
        },
        {
          "type": "object",
          "properties": {
            "attributes": {
              "$ref": "#/$defs/Attributes"
            },
            "behavior": {
              "$ref": "#/$defs/Behavior"
            },
            "body": {
              "type": "string"
            },
            "breakable": {
              "type": "array",
              "items": {
                "$ref": "#/$defs/Breakable"
              }
            },
            "bulk": {
              "description": "Mass against a grown person's, permille: a boar 900, an ogre 4000.",
              "type": "integer",
              "format": "uint32",
              "minimum": 0
            },
            "card": {
              "type": "string",
              "const": "monster"
            },
            "col_max": {
              "type": "integer",
              "format": "uint32",
              "minimum": 0
            },
            "col_min": {
              "type": "integer",
              "format": "uint32",
              "minimum": 0
            },
            "drops": {
              "type": "array",
              "items": {
                "$ref": "#/$defs/Drop"
              }
            },
            "floor": {
              "type": "integer",
              "format": "uint8",
              "maximum": 255,
              "minimum": 0
            },
            "group_max": {
              "type": "integer",
              "format": "uint8",
              "maximum": 255,
              "minimum": 0
            },
            "group_min": {
              "type": "integer",
              "format": "uint8",
              "maximum": 255,
              "minimum": 0
            },
            "hide": {
              "description": "Its own hide, if it wears nothing.",
              "anyOf": [
                {
                  "$ref": "#/$defs/Protection"
                },
                {
                  "type": "null"
                }
              ]
            },
            "id": {
              "type": "string"
            },
            "level": {
              "type": "integer",
              "format": "uint8",
              "maximum": 255,
              "minimum": 0
            },
            "lore": {
              "description": "Two sentences: what it is and what meeting one is like.",
              "type": "string"
            },
            "moves": {
              "type": "array",
              "items": {
                "type": "string"
              }
            },
            "name": {
              "type": "string"
            },
            "natural_weapons": {
              "type": "array",
              "items": {
                "$ref": "#/$defs/NaturalWeapon"
              }
            },
            "plural": {
              "type": "string"
            },
            "resists": {
              "type": "array",
              "items": {
                "$ref": "#/$defs/ChannelShare"
              }
            },
            "role": {
              "$ref": "#/$defs/Role"
            },
            "tell": {
              "description": "What a fighter who knows it knows: the thing worth being told beforehand.",
              "type": "string"
            },
            "verbs": {
              "description": "Verbs for its attacks landing, third person past.",
              "type": "array",
              "items": {
                "type": "string"
              }
            },
            "weak_to": {
              "type": "array",
              "items": {
                "$ref": "#/$defs/ChannelShare"
              }
            },
            "wears": {
              "description": "Armor it wears, by id.",
              "type": "array",
              "items": {
                "type": "string"
              }
            },
            "world": {
              "$ref": "#/$defs/WorldStats"
            },
            "zones": {
              "type": "array",
              "items": {
                "type": "string"
              }
            }
          },
          "additionalProperties": false,
          "required": [
            "card",
            "id",
            "name",
            "plural",
            "floor",
            "zones",
            "level",
            "role",
            "body",
            "bulk",
            "attributes",
            "natural_weapons",
            "wears",
            "moves",
            "behavior",
            "group_min",
            "group_max",
            "resists",
            "weak_to",
            "breakable",
            "drops",
            "col_min",
            "col_max",
            "world",
            "lore",
            "tell",
            "verbs"
          ]
        },
        {
          "type": "object",
          "properties": {
            "card": {
              "type": "string",
              "const": "boss"
            },
            "creature": {
              "description": "The boss as a creature. Its `id` is the boss's own.",
              "$ref": "#/$defs/MonsterCard"
            },
            "floor": {
              "type": "integer",
              "format": "uint8",
              "maximum": 255,
              "minimum": 0
            },
            "id": {
              "type": "string"
            },
            "phases": {
              "type": "array",
              "items": {
                "$ref": "#/$defs/Phase"
              }
            },
            "recommended_level": {
              "type": "integer",
              "format": "uint8",
              "maximum": 255,
              "minimum": 0
            },
            "recommended_party": {
              "type": "integer",
              "format": "uint8",
              "maximum": 255,
              "minimum": 0
            },
            "reward": {
              "description": "What whoever strikes the last blow receives.",
              "type": "string"
            },
            "room": {
              "type": "string"
            },
            "rumor": {
              "description": "What those who were here before wrongly believe about one phase.",
              "$ref": "#/$defs/Rumor"
            },
            "title": {
              "type": "string"
            }
          },
          "additionalProperties": false,
          "required": [
            "card",
            "id",
            "title",
            "floor",
            "room",
            "creature",
            "phases",
            "rumor",
            "reward",
            "recommended_party",
            "recommended_level"
          ]
        },
        {
          "type": "object",
          "properties": {
            "buy_price": {
              "type": [
                "integer",
                "null"
              ],
              "format": "uint32",
              "minimum": 0
            },
            "card": {
              "type": "string",
              "const": "item"
            },
            "effect": {
              "anyOf": [
                {
                  "$ref": "#/$defs/ItemUse"
                },
                {
                  "type": "null"
                }
              ]
            },
            "floor": {
              "type": "integer",
              "format": "uint8",
              "maximum": 255,
              "minimum": 0
            },
            "id": {
              "type": "string"
            },
            "kind": {
              "$ref": "#/$defs/ItemKind"
            },
            "name": {
              "type": "string"
            },
            "rarity": {
              "$ref": "#/$defs/Rarity"
            },
            "sell_price": {
              "type": "integer",
              "format": "uint32",
              "minimum": 0
            },
            "sources": {
              "type": "array",
              "items": {
                "$ref": "#/$defs/Source"
              }
            },
            "used_for": {
              "description": "What people want it for.",
              "type": "string"
            }
          },
          "additionalProperties": false,
          "required": [
            "card",
            "id",
            "name",
            "floor",
            "kind",
            "rarity",
            "sell_price",
            "sources",
            "used_for"
          ]
        },
        {
          "type": "object",
          "properties": {
            "card": {
              "type": "string",
              "const": "quest"
            },
            "floor": {
              "type": "integer",
              "format": "uint8",
              "maximum": 255,
              "minimum": 0
            },
            "giver": {
              "description": "The zone it is taken in.",
              "type": "string"
            },
            "id": {
              "type": "string"
            },
            "min_level": {
              "type": "integer",
              "format": "uint8",
              "maximum": 255,
              "minimum": 0
            },
            "name": {
              "type": "string"
            },
            "needs": {
              "type": "array",
              "items": {
                "$ref": "#/$defs/Need"
              }
            },
            "reward_col": {
              "type": "integer",
              "format": "uint32",
              "minimum": 0
            },
            "reward_item": {
              "type": [
                "string",
                "null"
              ]
            },
            "reward_xp": {
              "type": "integer",
              "format": "uint32",
              "minimum": 0
            },
            "summary": {
              "type": "string"
            }
          },
          "additionalProperties": false,
          "required": [
            "card",
            "id",
            "name",
            "floor",
            "giver",
            "summary",
            "min_level",
            "needs",
            "reward_col",
            "reward_xp"
          ]
        },
        {
          "type": "object",
          "properties": {
            "card": {
              "type": "string",
              "const": "vendor"
            },
            "floor": {
              "type": "integer",
              "format": "uint8",
              "maximum": 255,
              "minimum": 0
            },
            "id": {
              "type": "string"
            },
            "kind": {
              "$ref": "#/$defs/VendorKind"
            },
            "name": {
              "type": "string"
            },
            "stock": {
              "type": "array",
              "items": {
                "$ref": "#/$defs/Stock"
              }
            },
            "zone": {
              "type": "string"
            }
          },
          "additionalProperties": false,
          "required": [
            "card",
            "id",
            "name",
            "floor",
            "zone",
            "kind",
            "stock"
          ]
        }
      ]
    },
    "Channel": {
      "type": "string",
      "enum": [
        "slash",
        "pierce",
        "blunt",
        "fire"
      ]
    },
    "ChannelShare": {
      "type": "object",
      "properties": {
        "channel": {
          "$ref": "#/$defs/Channel"
        },
        "share": {
          "description": "Share of such damage it shrugs off (resist) or takes on top (weak), permille.",
          "type": "integer",
          "format": "uint16",
          "maximum": 65535,
          "minimum": 0
        }
      },
      "additionalProperties": false,
      "required": [
        "channel",
        "share"
      ]
    },
    "Connection": {
      "type": "object",
      "properties": {
        "minutes": {
          "type": "integer",
          "format": "uint16",
          "maximum": 65535,
          "minimum": 0
        },
        "to": {
          "type": "string"
        }
      },
      "additionalProperties": false,
      "required": [
        "to",
        "minutes"
      ]
    },
    "Drop": {
      "type": "object",
      "properties": {
        "chance": {
          "description": "Permille per kill.",
          "type": "integer",
          "format": "uint16",
          "maximum": 65535,
          "minimum": 0
        },
        "item": {
          "type": "string"
        },
        "quantity": {
          "type": "integer",
          "format": "uint8",
          "maximum": 255,
          "minimum": 0
        }
      },
      "additionalProperties": false,
      "required": [
        "item",
        "chance",
        "quantity"
      ]
    },
    "Encounter": {
      "type": "object",
      "properties": {
        "count_max": {
          "type": "integer",
          "format": "uint8",
          "maximum": 255,
          "minimum": 0
        },
        "count_min": {
          "type": "integer",
          "format": "uint8",
          "maximum": 255,
          "minimum": 0
        },
        "monster": {
          "type": "string"
        },
        "weight": {
          "description": "Relative likelihood among the zone's encounters.",
          "type": "integer",
          "format": "uint16",
          "maximum": 65535,
          "minimum": 0
        }
      },
      "additionalProperties": false,
      "required": [
        "monster",
        "count_min",
        "count_max",
        "weight"
      ]
    },
    "Focus": {
      "type": "string",
      "enum": [
        "nearest",
        "weakest",
        "threat"
      ]
    },
    "ItemKind": {
      "type": "string",
      "enum": [
        "material",
        "consumable",
        "quest",
        "key",
        "trophy"
      ]
    },
    "ItemUse": {
      "oneOf": [
        {
          "description": "Gives back this many hit points.",
          "type": "object",
          "properties": {
            "amount": {
              "type": "integer",
              "format": "uint16",
              "maximum": 65535,
              "minimum": 0
            },
            "use": {
              "type": "string",
              "const": "heal"
            }
          },
          "additionalProperties": false,
          "required": [
            "use",
            "amount"
          ]
        },
        {
          "description": "Lifts statuses carrying this tag.",
          "type": "object",
          "properties": {
            "tag": {
              "type": "string"
            },
            "use": {
              "type": "string",
              "const": "cure"
            }
          },
          "additionalProperties": false,
          "required": [
            "use",
            "tag"
          ]
        },
        {
          "description": "Puts a status on the user for some ticks.",
          "type": "object",
          "properties": {
            "status": {
              "type": "string"
            },
            "ticks": {
              "type": "integer",
              "format": "uint16",
              "maximum": 65535,
              "minimum": 0
            },
            "use": {
              "type": "string",
              "const": "grant"
            }
          },
          "additionalProperties": false,
          "required": [
            "use",
            "status",
            "ticks"
          ]
        },
        {
          "description": "Thrown: puts a status on whoever it hits.",
          "type": "object",
          "properties": {
            "status": {
              "type": "string"
            },
            "ticks": {
              "type": "integer",
              "format": "uint16",
              "maximum": 65535,
              "minimum": 0
            },
            "use": {
              "type": "string",
              "const": "throw"
            }
          },
          "additionalProperties": false,
          "required": [
            "use",
            "status",
            "ticks"
          ]
        }
      ]
    },
    "ModifierKind": {
      "type": "string",
      "enum": [
        "flat",
        "permille",
        "stage"
      ]
    },
    "MonsterCard": {
      "type": "object",
      "properties": {
        "attributes": {
          "$ref": "#/$defs/Attributes"
        },
        "behavior": {
          "$ref": "#/$defs/Behavior"
        },
        "body": {
          "type": "string"
        },
        "breakable": {
          "type": "array",
          "items": {
            "$ref": "#/$defs/Breakable"
          }
        },
        "bulk": {
          "description": "Mass against a grown person's, permille: a boar 900, an ogre 4000.",
          "type": "integer",
          "format": "uint32",
          "minimum": 0
        },
        "col_max": {
          "type": "integer",
          "format": "uint32",
          "minimum": 0
        },
        "col_min": {
          "type": "integer",
          "format": "uint32",
          "minimum": 0
        },
        "drops": {
          "type": "array",
          "items": {
            "$ref": "#/$defs/Drop"
          }
        },
        "floor": {
          "type": "integer",
          "format": "uint8",
          "maximum": 255,
          "minimum": 0
        },
        "group_max": {
          "type": "integer",
          "format": "uint8",
          "maximum": 255,
          "minimum": 0
        },
        "group_min": {
          "type": "integer",
          "format": "uint8",
          "maximum": 255,
          "minimum": 0
        },
        "hide": {
          "description": "Its own hide, if it wears nothing.",
          "anyOf": [
            {
              "$ref": "#/$defs/Protection"
            },
            {
              "type": "null"
            }
          ]
        },
        "id": {
          "type": "string"
        },
        "level": {
          "type": "integer",
          "format": "uint8",
          "maximum": 255,
          "minimum": 0
        },
        "lore": {
          "description": "Two sentences: what it is and what meeting one is like.",
          "type": "string"
        },
        "moves": {
          "type": "array",
          "items": {
            "type": "string"
          }
        },
        "name": {
          "type": "string"
        },
        "natural_weapons": {
          "type": "array",
          "items": {
            "$ref": "#/$defs/NaturalWeapon"
          }
        },
        "plural": {
          "type": "string"
        },
        "resists": {
          "type": "array",
          "items": {
            "$ref": "#/$defs/ChannelShare"
          }
        },
        "role": {
          "$ref": "#/$defs/Role"
        },
        "tell": {
          "description": "What a fighter who knows it knows: the thing worth being told beforehand.",
          "type": "string"
        },
        "verbs": {
          "description": "Verbs for its attacks landing, third person past.",
          "type": "array",
          "items": {
            "type": "string"
          }
        },
        "weak_to": {
          "type": "array",
          "items": {
            "$ref": "#/$defs/ChannelShare"
          }
        },
        "wears": {
          "description": "Armor it wears, by id.",
          "type": "array",
          "items": {
            "type": "string"
          }
        },
        "world": {
          "$ref": "#/$defs/WorldStats"
        },
        "zones": {
          "type": "array",
          "items": {
            "type": "string"
          }
        }
      },
      "additionalProperties": false,
      "required": [
        "id",
        "name",
        "plural",
        "floor",
        "zones",
        "level",
        "role",
        "body",
        "bulk",
        "attributes",
        "natural_weapons",
        "wears",
        "moves",
        "behavior",
        "group_min",
        "group_max",
        "resists",
        "weak_to",
        "breakable",
        "drops",
        "col_min",
        "col_max",
        "world",
        "lore",
        "tell",
        "verbs"
      ]
    },
    "MoveEffect": {
      "oneOf": [
        {
          "description": "Puts a status on whoever is hit (or on the user), for some ticks.",
          "type": "object",
          "properties": {
            "chance": {
              "type": "integer",
              "format": "uint16",
              "maximum": 65535,
              "minimum": 0
            },
            "effect": {
              "type": "string",
              "const": "apply-status"
            },
            "on_self": {
              "type": "boolean"
            },
            "status": {
              "type": "string"
            },
            "ticks": {
              "type": "integer",
              "format": "uint16",
              "maximum": 65535,
              "minimum": 0
            }
          },
          "additionalProperties": false,
          "required": [
            "effect",
            "status",
            "ticks",
            "on_self",
            "chance"
          ]
        },
        {
          "description": "Takes this much of a gauge from whoever is hit: `stamina`, `poise`, `shock`, `focus` or `morale`.",
          "type": "object",
          "properties": {
            "amount": {
              "type": "integer",
              "format": "uint16",
              "maximum": 65535,
              "minimum": 0
            },
            "effect": {
              "type": "string",
              "const": "drain"
            },
            "gauge": {
              "type": "string"
            }
          },
          "additionalProperties": false,
          "required": [
            "effect",
            "gauge",
            "amount"
          ]
        },
        {
          "description": "Moves whoever is hit this many range bands away from the user.",
          "type": "object",
          "properties": {
            "bands": {
              "type": "integer",
              "format": "uint8",
              "maximum": 255,
              "minimum": 0
            },
            "effect": {
              "type": "string",
              "const": "push"
            }
          },
          "additionalProperties": false,
          "required": [
            "effect",
            "bands"
          ]
        },
        {
          "description": "Brings allies of this kind into the fight.",
          "type": "object",
          "properties": {
            "count": {
              "type": "integer",
              "format": "uint8",
              "maximum": 255,
              "minimum": 0
            },
            "effect": {
              "type": "string",
              "const": "summon"
            },
            "monster": {
              "type": "string"
            }
          },
          "additionalProperties": false,
          "required": [
            "effect",
            "monster",
            "count"
          ]
        },
        {
          "description": "Gives the user back this share of vitality, permille.",
          "type": "object",
          "properties": {
            "amount": {
              "type": "integer",
              "format": "uint16",
              "maximum": 65535,
              "minimum": 0
            },
            "effect": {
              "type": "string",
              "const": "heal"
            }
          },
          "additionalProperties": false,
          "required": [
            "effect",
            "amount"
          ]
        }
      ]
    },
    "MoveKind": {
      "type": "string",
      "enum": [
        "basic",
        "skill",
        "heavy",
        "area",
        "defensive",
        "mobility",
        "utility"
      ]
    },
    "NaturalWeapon": {
      "type": "object",
      "properties": {
        "accuracy": {
          "type": "integer",
          "format": "int8",
          "maximum": 127,
          "minimum": -128
        },
        "channel": {
          "$ref": "#/$defs/Channel"
        },
        "id": {
          "type": "string"
        },
        "name": {
          "type": "string"
        },
        "penetration": {
          "type": "integer",
          "format": "uint16",
          "maximum": 65535,
          "minimum": 0
        },
        "power": {
          "description": "How hard it hits for a creature of its level, 1 to 10: 5 is ordinary, 8 a brute's\nmain weapon, 2 a nuisance.",
          "type": "integer",
          "format": "uint8",
          "maximum": 255,
          "minimum": 0
        },
        "type": {
          "description": "The weapon type whose techniques it uses; creature types are cards like any other.",
          "type": "string"
        }
      },
      "additionalProperties": false,
      "required": [
        "id",
        "name",
        "type",
        "power",
        "channel",
        "accuracy",
        "penetration"
      ]
    },
    "Need": {
      "type": "object",
      "properties": {
        "item": {
          "type": "string"
        },
        "quantity": {
          "type": "integer",
          "format": "uint8",
          "maximum": 255,
          "minimum": 0
        }
      },
      "additionalProperties": false,
      "required": [
        "item",
        "quantity"
      ]
    },
    "Phase": {
      "type": "object",
      "properties": {
        "adds": {
          "anyOf": [
            {
              "$ref": "#/$defs/Reinforcement"
            },
            {
              "type": "null"
            }
          ]
        },
        "behavior": {
          "description": "How its fighting changes, in plain words.",
          "type": "string"
        },
        "below": {
          "description": "The phase begins when the boss's vitality falls below this share, permille; 1000 for the first.",
          "type": "integer",
          "format": "uint16",
          "maximum": 65535,
          "minimum": 0
        },
        "moves": {
          "type": "array",
          "items": {
            "type": "string"
          }
        },
        "pattern": {
          "description": "What people call what it does in this phase: \"Axe and Buckler\".",
          "type": "string"
        },
        "status": {
          "description": "A status the phase puts on the boss, if any (an enrage).",
          "type": [
            "string",
            "null"
          ]
        }
      },
      "additionalProperties": false,
      "required": [
        "below",
        "pattern",
        "moves",
        "behavior"
      ]
    },
    "Protection": {
      "description": "How much of a blow of each kind a piece stops, 0 to 12: cloth 1 to 2, leather and\nhide 3 to 4, mail 5 to 8 against edges and half that against points and weight, plate 8 to 11.",
      "type": "object",
      "properties": {
        "blunt": {
          "type": "integer",
          "format": "uint8",
          "maximum": 255,
          "minimum": 0
        },
        "fire": {
          "type": "integer",
          "format": "uint8",
          "maximum": 255,
          "minimum": 0
        },
        "pierce": {
          "type": "integer",
          "format": "uint8",
          "maximum": 255,
          "minimum": 0
        },
        "slash": {
          "type": "integer",
          "format": "uint8",
          "maximum": 255,
          "minimum": 0
        }
      },
      "additionalProperties": false,
      "required": [
        "slash",
        "pierce",
        "blunt",
        "fire"
      ]
    },
    "Rarity": {
      "type": "string",
      "enum": [
        "common",
        "uncommon",
        "rare",
        "epic",
        "unique"
      ]
    },
    "Reach": {
      "type": "string",
      "enum": [
        "short",
        "medium",
        "long"
      ]
    },
    "Reinforcement": {
      "type": "object",
      "properties": {
        "count": {
          "type": "integer",
          "format": "uint8",
          "maximum": 255,
          "minimum": 0
        },
        "monster": {
          "type": "string"
        },
        "per_raiders": {
          "description": "That many for every this many raiders; 0 for a fixed number.",
          "type": "integer",
          "format": "uint8",
          "maximum": 255,
          "minimum": 0
        }
      },
      "additionalProperties": false,
      "required": [
        "monster",
        "count",
        "per_raiders"
      ]
    },
    "Role": {
      "type": "string",
      "enum": [
        "fodder",
        "skirmisher",
        "bruiser",
        "pack-hunter",
        "ambusher",
        "guardian",
        "caster",
        "swarm",
        "elite",
        "field-boss"
      ]
    },
    "Rumor": {
      "type": "object",
      "properties": {
        "believed": {
          "description": "The pattern the old story names: one this boss never uses, with its own look-alike techniques.",
          "type": "string"
        },
        "moves": {
          "type": "array",
          "items": {
            "type": "string"
          }
        },
        "phase": {
          "description": "The phase the old story is about, counted from 1.",
          "type": "integer",
          "format": "uint8",
          "maximum": 255,
          "minimum": 0
        }
      },
      "additionalProperties": false,
      "required": [
        "phase",
        "believed",
        "moves"
      ]
    },
    "Source": {
      "description": "Where a thing comes from. `from` names the vendor, monster, boss, quest or zone.",
      "type": "object",
      "properties": {
        "from": {
          "type": [
            "string",
            "null"
          ]
        },
        "how": {
          "$ref": "#/$defs/SourceKind"
        }
      },
      "additionalProperties": false,
      "required": [
        "how"
      ]
    },
    "SourceKind": {
      "type": "string",
      "enum": [
        "shop",
        "drop",
        "quest",
        "boss-reward",
        "craft",
        "chest",
        "starting"
      ]
    },
    "StatModifier": {
      "type": "object",
      "properties": {
        "amount": {
          "type": "integer",
          "format": "int32"
        },
        "kind": {
          "$ref": "#/$defs/ModifierKind"
        },
        "stat": {
          "description": "One of the engine's stats: `rate`, `accuracy`, `evasion`, `guard`, `power`, `perception`, `resolve`, `fleet`, `toughness`, `footing`.",
          "type": "string"
        }
      },
      "additionalProperties": false,
      "required": [
        "stat",
        "kind",
        "amount"
      ]
    },
    "Stock": {
      "type": "object",
      "properties": {
        "price": {
          "type": "integer",
          "format": "uint32",
          "minimum": 0
        },
        "sells": {
          "description": "A weapon, armor or item.",
          "type": "string"
        }
      },
      "additionalProperties": false,
      "required": [
        "sells",
        "price"
      ]
    },
    "Tell": {
      "description": "One step of what an onlooker sees before a technique lands.",
      "type": "object",
      "properties": {
        "at": {
          "description": "Ticks after the technique starts.",
          "type": "integer",
          "format": "uint16",
          "maximum": 65535,
          "minimum": 0
        },
        "cue": {
          "type": "string"
        },
        "looks_like": {
          "description": "The cue in words, as a noun phrase: \"the axe going up overhead\".",
          "type": "string"
        },
        "specificity": {
          "description": "1: could be several things. 2: narrows it. 3: unmistakable.",
          "type": "integer",
          "format": "uint8",
          "maximum": 255,
          "minimum": 0
        }
      },
      "additionalProperties": false,
      "required": [
        "at",
        "cue",
        "looks_like",
        "specificity"
      ]
    },
    "Theme": {
      "type": "object",
      "properties": {
        "climate": {
          "type": "string"
        },
        "environment": {
          "description": "The one environment the whole floor is: grassland, forest, canals, desert and so on.",
          "type": "string"
        },
        "hazards": {
          "description": "What the ground and weather do to a fight here, in plain words.",
          "type": "array",
          "items": {
            "type": "string"
          }
        },
        "mood": {
          "type": "string"
        }
      },
      "additionalProperties": false,
      "required": [
        "environment",
        "climate",
        "mood",
        "hazards"
      ]
    },
    "VendorKind": {
      "type": "string",
      "enum": [
        "general",
        "smith",
        "armorer",
        "apothecary"
      ]
    },
    "WorldStats": {
      "description": "The rough numbers the world uses to judge a creature before anyone has fought it.\nOn the first floor: level 1 is 48 / 9 / 2, level 5 is 192 / 24 / 8, level 10 is\n480 / 48 / 20; each level adds about 48 hit points, 4 attack and 2 defense, and an\nelite has half again.",
      "type": "object",
      "properties": {
        "attack": {
          "type": "integer",
          "format": "uint16",
          "maximum": 65535,
          "minimum": 0
        },
        "defense": {
          "type": "integer",
          "format": "uint16",
          "maximum": 65535,
          "minimum": 0
        },
        "hp": {
          "type": "integer",
          "format": "uint32",
          "minimum": 0
        }
      },
      "additionalProperties": false,
      "required": [
        "hp",
        "attack",
        "defense"
      ]
    },
    "ZoneKind": {
      "type": "string",
      "enum": [
        "town",
        "village",
        "field",
        "forest",
        "cave",
        "ruin",
        "swamp",
        "mountain",
        "water",
        "dungeon",
        "labyrinth",
        "boss-room",
        "hidden"
      ]
    }
  }
}
```

### Example

A small part of a pack that passes the check: a shared part and a slice of Floor 2. It
shows the shape and the level of detail, not the quantity; yours will be far larger. The
example's cards are not in the game: if you want a rapier or an ox, define it yourself
in full, as you see fit.

`floor-02.json`

```json
{
  "part": "floor-02",
  "cards": [
    {
      "card": "floor",
      "id": "floor-02",
      "floor": 2,
      "name": "The Table Mountains",
      "theme": {
        "environment": "flat-topped highland pasture",
        "climate": "dry, windy, warm by day",
        "mood": "wide and exposed",
        "hazards": [
          "steep edges that leave nowhere to give ground",
          "wind that carries sound and scent a long way"
        ]
      },
      "summary": "Mesas of grass and bare rock joined by switchback roads. Herds graze the tops, and what hunts them hunts whoever climbs up.",
      "level_min": 9,
      "level_max": 15,
      "towns": [
        "urbus"
      ],
      "labyrinth": "elk-king-labyrinth",
      "boss": "asterius-the-elk-king",
      "field_bosses": []
    },
    {
      "card": "zone",
      "id": "urbus",
      "floor": 2,
      "name": "Urbus",
      "kind": "town",
      "safe": true,
      "hidden": false,
      "level_min": 9,
      "level_max": 9,
      "description": "A town cut into the hollowed top of a mesa.",
      "connects": [
        {
          "to": "south-pasture",
          "minutes": 30
        }
      ],
      "encounters": [],
      "encounters_per_hour": 0,
      "inn_price": 60
    },
    {
      "card": "zone",
      "id": "south-pasture",
      "floor": 2,
      "name": "South Pasture",
      "kind": "field",
      "safe": false,
      "hidden": false,
      "level_min": 9,
      "level_max": 11,
      "description": "Grass to the knee and nothing to stand behind.",
      "connects": [
        {
          "to": "urbus",
          "minutes": 30
        },
        {
          "to": "elk-king-labyrinth",
          "minutes": 60
        }
      ],
      "encounters": [
        {
          "monster": "trembling-elk",
          "count_min": 1,
          "count_max": 2,
          "weight": 3
        }
      ],
      "encounters_per_hour": 3,
      "inn_price": null
    },
    {
      "card": "zone",
      "id": "elk-king-labyrinth",
      "floor": 2,
      "name": "Labyrinth of the Elk King",
      "kind": "labyrinth",
      "safe": false,
      "hidden": false,
      "level_min": 12,
      "level_max": 15,
      "description": "A tower of stalls and ramps, built for things with hooves.",
      "connects": [
        {
          "to": "south-pasture",
          "minutes": 60
        },
        {
          "to": "elk-king-hall",
          "minutes": 40
        }
      ],
      "encounters": [
        {
          "monster": "trembling-elk",
          "count_min": 2,
          "count_max": 3,
          "weight": 1
        }
      ],
      "encounters_per_hour": 4,
      "inn_price": null
    },
    {
      "card": "zone",
      "id": "elk-king-hall",
      "floor": 2,
      "name": "Hall of the Elk King",
      "kind": "boss-room",
      "safe": false,
      "hidden": false,
      "level_min": 15,
      "level_max": 15,
      "description": "A round hall with a floor worn into ruts.",
      "connects": [
        {
          "to": "elk-king-labyrinth",
          "minutes": 40
        }
      ],
      "encounters": [],
      "encounters_per_hour": 0,
      "inn_price": null
    },
    {
      "card": "item",
      "id": "elk-antler",
      "name": "Elk Antler",
      "floor": 2,
      "kind": "material",
      "rarity": "common",
      "buy_price": null,
      "sell_price": 40,
      "effect": null,
      "sources": [
        {
          "how": "drop",
          "from": "trembling-elk"
        }
      ],
      "used_for": "Hafts and grips; smiths on the second floor ask for it."
    },
    {
      "card": "weapon",
      "id": "wind-fleuret",
      "name": "Wind Fleuret",
      "type": "estoc",
      "floor": 2,
      "rarity": "uncommon",
      "power": 4,
      "channel": "pierce",
      "accuracy": 6,
      "penetration": 150,
      "durability": 110,
      "encumbrance": 3,
      "upgrade_cap": 6,
      "buy_price": 900,
      "sell_price": 300,
      "sources": [
        {
          "how": "shop",
          "from": "urbus-smith"
        }
      ],
      "flavor": "Light enough that the wind on the mesa tops moves it."
    },
    {
      "card": "armor",
      "id": "oxhide-jerkin",
      "name": "Oxhide Jerkin",
      "floor": 2,
      "rarity": "common",
      "slot": "torso",
      "class": "hide",
      "protection": {
        "slash": 3,
        "pierce": 2,
        "blunt": 3,
        "fire": 1
      },
      "coverage": 800,
      "encumbrance": 6,
      "durability": 120,
      "buy_price": 700,
      "sell_price": 230,
      "sources": [
        {
          "how": "shop",
          "from": "urbus-smith"
        }
      ],
      "flavor": "Stiff, heavy, and it turns a antler."
    },
    {
      "card": "vendor",
      "id": "urbus-smith",
      "name": "Urbus Smithy",
      "floor": 2,
      "zone": "urbus",
      "kind": "smith",
      "stock": [
        {
          "sells": "wind-fleuret",
          "price": 900
        },
        {
          "sells": "oxhide-jerkin",
          "price": 700
        }
      ]
    },
    {
      "card": "quest",
      "id": "antlers-for-the-smith",
      "name": "Antlers for the Smith",
      "floor": 2,
      "giver": "urbus",
      "summary": "The smith wants antler for hafts and pays in col.",
      "min_level": 9,
      "needs": [
        {
          "item": "elk-antler",
          "quantity": 5
        }
      ],
      "reward_col": 400,
      "reward_xp": 300,
      "reward_item": "wind-fleuret"
    },
    {
      "card": "monster",
      "id": "trembling-elk",
      "name": "Trembling Elk",
      "plural": "Trembling Elk",
      "floor": 2,
      "zones": [
        "south-pasture",
        "elk-king-labyrinth"
      ],
      "level": 10,
      "role": "bruiser",
      "body": "elk",
      "bulk": 2600,
      "attributes": {
        "might": 14,
        "agility": 7,
        "endurance": 12,
        "perception": 7,
        "will": 9,
        "experience": 10
      },
      "natural_weapons": [
        {
          "id": "elk-antlers",
          "name": "antlers",
          "type": "antler",
          "power": 5,
          "channel": "pierce",
          "accuracy": -10,
          "penetration": 100
        }
      ],
      "wears": [],
      "hide": {
        "slash": 3,
        "pierce": 2,
        "blunt": 4,
        "fire": 0
      },
      "moves": [
        "antler-toss",
        "elk-rush"
      ],
      "behavior": {
        "doctrine": "mob",
        "boldness": 800,
        "retreat_below": 0,
        "focus": "nearest",
        "notes": "Rushes whoever stands farthest out, then turns slowly."
      },
      "group_min": 1,
      "group_max": 3,
      "resists": [
        {
          "channel": "blunt",
          "share": 200
        }
      ],
      "weak_to": [
        {
          "channel": "pierce",
          "share": 150
        }
      ],
      "breakable": [
        {
          "part": "antlers",
          "drop": "elk-antler",
          "disables": [
            "antler-toss"
          ]
        }
      ],
      "drops": [
        {
          "item": "elk-antler",
          "chance": 500,
          "quantity": 1
        }
      ],
      "col_min": 40,
      "col_max": 70,
      "world": {
        "hp": 620,
        "attack": 52,
        "defense": 22
      },
      "lore": "Big as a cart and nervous with it. One alone will stand and stare; three will not.",
      "tell": "The rush is slow to start and cannot turn: step off its line when the head goes down.",
      "verbs": [
        "gored",
        "hooked",
        "trampled"
      ]
    },
    {
      "card": "boss",
      "id": "asterius-the-elk-king",
      "title": "Asterius the Elk King",
      "floor": 2,
      "room": "elk-king-hall",
      "creature": {
        "id": "asterius-the-elk-king",
        "name": "Asterius the Elk King",
        "plural": "Elk Kings",
        "floor": 2,
        "zones": [
          "elk-king-hall"
        ],
        "level": 16,
        "role": "field-boss",
        "body": "elk",
        "bulk": 9000,
        "attributes": {
          "might": 18,
          "agility": 8,
          "endurance": 16,
          "perception": 10,
          "will": 16,
          "experience": 16
        },
        "natural_weapons": [
          {
            "id": "elk-king-antlers",
            "name": "great antlers",
            "type": "antler",
            "power": 7,
            "channel": "pierce",
            "accuracy": -12,
            "penetration": 200
          }
        ],
        "wears": [],
        "hide": {
          "slash": 4,
          "pierce": 3,
          "blunt": 5,
          "fire": 1
        },
        "moves": [
          "antler-toss",
          "elk-rush"
        ],
        "behavior": {
          "doctrine": "bold",
          "boldness": 1000,
          "retreat_below": 0,
          "focus": "threat",
          "notes": "Keeps to the middle of the hall where a rush has room."
        },
        "group_min": 1,
        "group_max": 1,
        "resists": [
          {
            "channel": "blunt",
            "share": 300
          }
        ],
        "weak_to": [],
        "breakable": [
          {
            "part": "antlers",
            "drop": "elk-antler",
            "disables": [
              "antler-toss"
            ]
          }
        ],
        "drops": [],
        "col_min": 0,
        "col_max": 0,
        "world": {
          "hp": 4200,
          "attack": 90,
          "defense": 40
        },
        "lore": "Half again the height of the hall's doors. It has never had to hurry.",
        "tell": "Past half its strength it stops waiting and rushes without pawing first.",
        "verbs": [
          "gored",
          "flung",
          "crushed"
        ]
      },
      "phases": [
        {
          "below": 1000,
          "pattern": "Antlers",
          "moves": [
            "antler-toss"
          ],
          "adds": null,
          "status": null,
          "behavior": "Stands its ground and hooks at whoever is nearest."
        },
        {
          "below": 500,
          "pattern": "The Rush",
          "moves": [
            "elk-rush",
            "antler-toss"
          ],
          "adds": {
            "monster": "trembling-elk",
            "count": 1,
            "per_raiders": 4
          },
          "status": null,
          "behavior": "Rushes across the hall again and again."
        }
      ],
      "rumor": {
        "phase": 2,
        "believed": "The Bellow",
        "moves": []
      },
      "reward": "wind-fleuret",
      "recommended_party": 6,
      "recommended_level": 14
    }
  ]
}
```

`shared.json`

```json
{
  "part": "shared",
  "cards": [
    {
      "card": "weapon-type",
      "id": "estoc",
      "name": "estoc",
      "plural": "estocs",
      "hands": 1,
      "reach": "medium",
      "channels": [
        "pierce"
      ],
      "identity": "Fast and exact, with little behind it: wins by never being where the answer lands.",
      "basic_move": "estoc-thrust",
      "moves": [
        "estoc-thrust",
        "linear-lunge"
      ],
      "first_floor": 1
    },
    {
      "card": "move",
      "id": "estoc-thrust",
      "name": "quick thrust",
      "known_as": null,
      "user": "estoc",
      "kind": "basic",
      "channel": "pierce",
      "damage": 900,
      "accuracy": 8,
      "startup": 7,
      "active": 2,
      "recovery": 12,
      "stamina": 5,
      "cooldown": 0,
      "aimable": false,
      "area": false,
      "min_proficiency": 0,
      "interruptible": false,
      "effects": [],
      "tells": [],
      "lookalike_of": null,
      "verbs": [
        "pricked",
        "pinked",
        "ran a point into"
      ],
      "description": "The plain thrust of a light blade."
    },
    {
      "card": "move",
      "id": "linear-lunge",
      "name": "straight lunge",
      "known_as": "Linear Lunge",
      "user": "estoc",
      "kind": "skill",
      "channel": "pierce",
      "damage": 1600,
      "accuracy": 12,
      "startup": 12,
      "active": 2,
      "recovery": 22,
      "stamina": 14,
      "cooldown": 0,
      "aimable": true,
      "area": false,
      "min_proficiency": 250,
      "interruptible": true,
      "effects": [
        {
          "effect": "drain",
          "gauge": "poise",
          "amount": 120
        },
        {
          "effect": "apply-status",
          "status": "chilled",
          "ticks": 60,
          "on_self": false,
          "chance": 1000
        }
      ],
      "tells": [
        {
          "at": 0,
          "cue": "point-drawn-back",
          "looks_like": "a point drawn back to the shoulder",
          "specificity": 1
        },
        {
          "at": 7,
          "cue": "estoc-glow",
          "looks_like": "pale light gathering along a thin blade",
          "specificity": 3
        }
      ],
      "lookalike_of": null,
      "verbs": [
        "transfixed",
        "ran through",
        "drove a point into"
      ],
      "description": "One long step and the whole arm behind the point."
    },
    {
      "card": "status",
      "id": "chilled",
      "name": "chilled",
      "tags": [
        "cold"
      ],
      "duration": 200,
      "modifiers": [
        {
          "stat": "rate",
          "kind": "permille",
          "amount": -150
        }
      ],
      "damage_over_time": 0,
      "control": false,
      "immunity": 0,
      "seen_as": "slow with cold"
    },
    {
      "card": "body-plan",
      "id": "elk",
      "name": "great elk",
      "parts": [
        {
          "id": "body",
          "parent": null,
          "weight": 40,
          "integrity": 160,
          "tags": [
            "vital",
            "torso"
          ],
          "vital_share": 1000,
          "severable": false
        },
        {
          "id": "head",
          "parent": "body",
          "weight": 8,
          "integrity": 80,
          "tags": [
            "vital",
            "head",
            "sense"
          ],
          "vital_share": 1400,
          "severable": false
        },
        {
          "id": "antlers",
          "parent": "head",
          "weight": 6,
          "integrity": 50,
          "tags": [
            "antler"
          ],
          "vital_share": 100,
          "severable": true
        },
        {
          "id": "forelegs",
          "parent": "body",
          "weight": 12,
          "integrity": 60,
          "tags": [
            "limb",
            "leg"
          ],
          "vital_share": 500,
          "severable": false
        },
        {
          "id": "hindlegs",
          "parent": "body",
          "weight": 12,
          "integrity": 60,
          "tags": [
            "limb",
            "leg"
          ],
          "vital_share": 500,
          "severable": false
        }
      ],
      "notes": "A heavy quadruped whose antlers are its own part."
    },
    {
      "card": "weapon-type",
      "id": "antler",
      "name": "antler",
      "plural": "antlers",
      "hands": 1,
      "reach": "short",
      "channels": [
        "pierce",
        "blunt"
      ],
      "identity": "What a antlered beast fights with: a toss of the head, or the whole animal behind it.",
      "basic_move": "antler-toss",
      "moves": [
        "antler-toss",
        "elk-rush"
      ],
      "first_floor": 2
    },
    {
      "card": "move",
      "id": "antler-toss",
      "name": "toss of the antlers",
      "known_as": null,
      "user": "antler",
      "kind": "basic",
      "channel": "pierce",
      "damage": 1000,
      "accuracy": 0,
      "startup": 10,
      "active": 2,
      "recovery": 16,
      "stamina": 6,
      "cooldown": 0,
      "aimable": false,
      "area": false,
      "min_proficiency": 0,
      "interruptible": false,
      "effects": [],
      "tells": [],
      "lookalike_of": null,
      "verbs": [
        "hooked",
        "gored",
        "tossed"
      ],
      "description": "A sideways hook of the head."
    },
    {
      "card": "move",
      "id": "elk-rush",
      "name": "headlong rush",
      "known_as": null,
      "user": "antler",
      "kind": "heavy",
      "channel": "blunt",
      "damage": 2600,
      "accuracy": -8,
      "startup": 26,
      "active": 3,
      "recovery": 40,
      "stamina": 16,
      "cooldown": 300,
      "aimable": false,
      "area": false,
      "min_proficiency": 0,
      "interruptible": true,
      "effects": [
        {
          "effect": "push",
          "bands": 1
        },
        {
          "effect": "apply-status",
          "status": "staggered",
          "ticks": 30,
          "on_self": false,
          "chance": 600
        }
      ],
      "tells": [
        {
          "at": 0,
          "cue": "pawing-ground",
          "looks_like": "a hoof raking the ground",
          "specificity": 1
        },
        {
          "at": 12,
          "cue": "head-lowered",
          "looks_like": "a head going down between the shoulders",
          "specificity": 2
        }
      ],
      "lookalike_of": null,
      "verbs": [
        "ran down",
        "trampled",
        "slammed into"
      ],
      "description": "It lowers its head and comes."
    }
  ]
}
```
