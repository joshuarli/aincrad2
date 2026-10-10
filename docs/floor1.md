# Floor 1: the Town of Beginnings

The first floor of Aincrad during the first weeks of the death game, and the rules
every floor shares as they apply on it. Everything here is **content**
(`content/floors/1/` and `content/rules/`); the engine knows none of these names.
Numbers are the authored values. Where the calibration in
`crates/base/src/calibration.rs` changes one at compile time, the effective value is
given too. Tuning is by `worldlab batch` ([TUNING.md](TUNING.md)).

## 1. Two layers of actors

- **The game ("Cardinal")**: system vendors, the shop smith, quest givers, monsters,
  drops, the boss. These are the only true NPCs: fixed, rule-bound, mechanical. They
  anchor prices, create money sources and sinks, and pose the problems.
- **The players**: 200 by default (`count` in `population.kdl`; a run may ask for
  another number with `--players`). Every role (smith, broker, merchant, raid leader,
  coward, hero) is theirs to take, and all of them start knowing the same.

## 2. Map

A graph of ten locations, with a five-stop settlement circuit and an optional
forest branch. The boss approach from Tolbana is three six-minute walks through
two labyrinth tiers; the Town of Beginnings reaches it in 42 travel minutes.

```mermaid
graph LR
    start["Town of Beginnings"] ---|"10m"| west["West Field"]
    west ---|"12m"| horunka["Horunka"]
    horunka ---|"12m"| tolbana["Tolbana"]
    tolbana ---|"12m"| hills["East Hills"]
    hills ---|"12m"| start
    horunka ---|"10m"| forest["Horunka Forest"]
    forest ---|"20m hidden"| hollow["Hidden Hollow"]
    tolbana ---|"6m"| watch["Town Watch Beat"]
    watch ---|"6m"| depths["Burrow Depths"]
    depths ---|"6m"| boss["Illfang's Chamber"]
```

| Location | Kind | Safe | Level band | Pool / respawn per h | Notes |
|---|---|---|---|---|---|
| Town of Beginnings | town | yes | none | none | start; cheapest inn (10 col); basic vendor; **Monument of Life**; tavern |
| West Field | field | | 1 | 250 / 11 | Frenzy Boar, Dire Wolf |
| Horunka | village | yes | none | none | inn 30; apothecary; tavern; quest giver (*Secret Medicine of the Forest*) |
| Horunka Forest | field | | 1–2 | 180 / 8 | Little Nepent, rare Flowering Nepent, Dire Wolf |
| Hidden Hollow | field, hidden (difficulty 450) | | 1–2 | 60 / 3 | Warren Burrower; *Hollow Amber* is found here; found by exploring Horunka Forest |
| East Hills | field | | 2 | 120 / 5 | Thornback Wasp, Hill Wolf; the short eastern road to Tolbana |
| Tolbana | town | yes | none | none | inn 60; better vendor; the **shop smith**; tavern; raid meetings happen here by habit, not rule |
| Town Watch Beat | labyrinth tier 1 | | 2 | 70 / 3 | Ruin Kobold Sentry and Guard |
| Burrow Depths | labyrinth tier 2 | | 3 | 40 / 2 | Ruin Kobold Trooper and Vanguard |
| Illfang's Chamber | boss | | none | none | Illfang the Kobold Lord and his Sentinels |

The labyrinth passages are public and charted from adjacent locations; the Hidden
Hollow route requires discovery. The three towns share one tavern schedule: 12:00 to
13:00, 19:00 to 21:00 and 21:00 to 23:00. Floor 1 has no field boss and no
`labyrinth` declaration: its two tiers are ordinary locations of kind `labyrinth`.
The Town of Beginnings briefs everyone who arrives on the danger of the West Field
(`briefing.kdl`).

Every edge has a travel time and an encounter rate per hour. All are 1 except
Town of Beginnings to West Field (0). An edge produces fights on a trip only when
the destination has an encounter table (§5, *Encounters*): the walk into a field or
labyrinth zone does, the walk into a town does not.

## 3. Daily rhythm: fatigue and rest

- `fatigue` 0..1000. Hunting +200/h, exploring +120/h, travel +40/h.
- Fatigue lowers the stamina a person enters a fight with, by up to two fifths at
  1000 (`fatigue-stamina` in the battle pack's `bridge` block). Nothing else about a
  fight changes with it.
- Planning treats 700 (`fatigue-penalty-at`) as the edge of a safe hunt: a hunt is
  budgeted to end below it. At 850 (`emergency-fatigue`) the emergency routine sends
  the person to the nearest safe town.
- `rest` in a safe place (1 to 6 h an episode): −450 fatigue/h, and full HP in two
  hours (`rest-fatigue-per-hour`, `rest-full-hp-minutes`). A bed away from home is a
  bunk at the inn's price or a room at three times it (`household.kdl`); what was paid
  covers that bed until the night it was paid in ends (nights run noon to noon). One's
  own home is free; sleeping rough is free, restores less and is remembered.

Fatigue forces daily returns to towns, which creates logistics, money sinks and
co-location. At taverns people trade up to `gossip-facts` (2) facts a session
([knowledge-and-social.md](knowledge-and-social.md)); explicit Tell and paid
exchanges work anywhere the rules allow.

## 4. Bodies

| Stat | Formula |
|---|---|
| HP max | 160 + 320 × level (`hp-base`, `hp-per-level`): 480 at level 1 |
| XP | the first level costs 1,000 XP and each one after it 1,150‰ of the one before (`xp-first-level`, `xp-growth`); a won fight pays by its danger (§5, *Progression without grind*) |
| Level range on Floor 1 | its creatures are levels 1 to 3, and its encounters pay nothing from level 4 |

Hit points are how much of someone is left between fights. A fight is decided by
the battle rules ([BATTLE.md](BATTLE.md)): each world level adds four points of the
battle attribute `experience` (`bridge` block), and weapon, armor, Combat and
Searching proficiency enter through the bridge (§5). No fight is decided by attack
and defense as single numbers, the boss included (§11). An item's authored attack
and per-plus survive as the quality a weapon enters a fight at (authored attack plus
per-plus times plus, over authored attack) and as what people compare between two
blades. A world monster has no hit points, attack or defense: its `level` is its
danger, and its battle species is what it does.

A body also carries what fights leave on it: **injuries** (a part, a wound, when
it mends, or that it never will), **stress**, and what its weapon family has taught
its hands by use. A wound that mends does so by the day; one that needed setting
and never got it takes twice as long; a lost finger, a ruined knee or a lost eye
stays. Every injury is brought into every later fight.

Three kinds of work see to a body, the same for every controller:

| Work | Where | Time | What it does |
|---|---|---|---|
| `treat(patient)` | safe place, patient present (or oneself) | Authored course, adjusted by care | Sets and dresses useful wounds. A trained hand may also support an untreated serious closed wound when its actual healing deadline becomes earlier. Permanent damage remains. The patient remembers who did it. |
| `rest-to-heal(hours)` | an inn | 4–6 h | Everything `rest` restores. Each hour also counts as three more hours of mending for wounds that are mending (not for a bone nobody has set) and eases stress by 5. |
| `make` a limb (`make-iron-hand`, `make-braced-arm`, `make-peg-leg` in `crafting.kdl`) | a town forge, Smithing, patient present (or oneself) | 2 h | Makes and fits a part where one was lost: an Iron Hand, a Braced Arm, a Peg Leg. The patient pays the smith 200 col (`prosthetic-fee`) or what they have of it. The part is theirs, remembers its maker, gives back part of what the limb did (an iron hand closes on a hilt at three fifths of a hand's grip), and stays until a blow knocks it off. |

Each successful treatment course earns one authored First Aid practice award,
regardless of wound count. Repeated care with no benefit is refused. A paid
practitioner accepts one concurrent patient course while present, alive and idle,
waiting or resting at their practice. Waiting party followers share that reservation;
only the named patient receives care. Fees and kit use settle at completion after
revalidating both patient and practitioner. Own observations report the trained
self-care deadline and whether an available practitioner offers useful closed-wound
support; decisions need no hidden injury constants or clinician skill.

Stress (0–100) has authored thresholds at 20, 40, 60, 80 and 100, shifted by
steadiness. Every armed upward crossing tests nerve and leaves a permanent graded
mark or a held gift. Relief must reach below the previous rung to rearm it. The
meter never kills directly. Armed crossings also test inside fights; a break can
freeze, flee, berserk or drop a weapon, and the permanent mark is saved once. Rally,
steady words, witnessed deeds and winning ease combat strain. At the shaken level a person breaks off a fight at one
and a half times their chosen retreat threshold. Worn people decline raids;
broken people withdraw and break obligations due during their withdrawal.

A comfortable furnished home eases nerve overnight. Baths wash away a share of
strain once a day; drinking returns a share next morning. Trusted friends can
confide for an hour, and friends can keep a paid wake. Below ground, hourly strain
grows with depth and doubles in darkness. Torchlight lasts three hours, an oil
lantern six. A camp needs fire, food, song or a discovered quiet room to ease nerve.
Charnel pits, whispering idols and snuffers strain victims and witnesses; a member
can ask to turn back, and a leader who pushes on is remembered in later breaks.

Agents treat themselves at the first safe place, rest in bed when something is
mending or nerve is shaken, and a smith fits a part for whoever in front of them
lacks one, themself first. No Floor 1 monster severs a limb in practice, so made
parts wait for the boss's blade.

## 5. Combat

Combat happens inside `hunt`, `explore`, `travel` (edges into a zone with an
encounter table) and `fight-boss` episodes, resolved when the episode completes.
Every encounter, and every attempt on the boss (§11), is a real fight in the battle
engine. How an encounter becomes a fight, what comes back out of it, kept fights,
fights played by hand and the boss attempt are described once, in
[BATTLE.md §9](BATTLE.md#9-the-world-boundary); this section says what they mean
on Floor 1.

The boss episode uses the `fight-boss` verb's maximum duration (180 minutes),
bounded by `max-episode-minutes` (360); the global cap must not replace the verb's
budget before validation.

### Encounters

Encounters are **few and substantial**. Every zone authors two encounter groups an
hour (`encounters-per-hour`); the calibration's `encounter_frequency` (500‰) halves
that, so a zone meets one group an hour. A hunt lasts at most an hour, so it is one
real fight, not a stream of trash.

An episode of `D` minutes in a zone produces `floor(rate_per_hour × D / 60)`
encounters, plus one more with probability equal to the remainder (`Encounter`
stream), capped by what the zone's **spawn pool** holds. Each encounter draws a
group from the zone's weighted table:

| Zone | Groups (count, weight) |
|---|---|
| West Field | Frenzy Boar ×1 (80), Dire Wolf ×1 (20) |
| Horunka Forest | Little Nepent ×1 (85); Flowering Nepent ×1 (5); Dire Wolf ×1 (10) |
| Hidden Hollow | Warren Burrower ×1 (100) |
| East Hills | Thornback Wasp ×1 (60), Hill Wolf ×1 (40) |
| Town Watch Beat | Ruin Kobold Sentry and Ruin Kobold Guard, each ×1 (85) and ×2 (15) |
| Burrow Depths | Ruin Kobold Vanguard and Ruin Kobold Trooper, each ×1 (85) and ×2 (15) |

The old guardroom, a hidden room of Burrow Depths, holds one Vanguard as a fixed lair.

**Spawn pools.** Each zone holds a finite number of encounter groups that
Cardinal respawns at a fixed rate (§2). Every group fought is taken from the pool;
when it is empty, hunters find nothing. A zone cannot be farmed indefinitely, and a
secret hunting ground stays valuable only while it stays secret.

**The monsters.** Each drop is a stack of five (ten after the calibration's
`drop_quantity`).

| Monster | Level | Col | Drops (chance) |
|---|---|---|---|
| Frenzy Boar | 1 | 10–30 | Boar Hide (60%) |
| Dire Wolf | 1 | 40–80 | Wolf Fang (70%), Wolf Pelt (30%) |
| Little Nepent | 1 | 60–120 | Wolf Fang (30%), Nepent Stalk (40%), Nepent Vine (30%) |
| Flowering Nepent | 2 | 100–200 | Nepent Stalk (60%), Nepent Vine (50%); its intact bloom may hold a Nepent Ovule |
| Thornback Wasp | 2 | 120–240 | Wolf Fang (50%), Wasp Chitin (50%) |
| Warren Burrower | 2 | 125–250 | Burrower Hide (70%) |
| Ruin Kobold Sentry | 2 | 125–250 | Kobold Iron (65%) |
| Hill Wolf | 2 | 140–280 | Wolf Fang (80%), Wolf Pelt (40%); its intact head may hold an Alpha Fang |
| Ruin Kobold Guard | 2 | 150–300 | Kobold Iron (70%) |
| Ruin Kobold Trooper | 3 | 175–350 | Kobold Iron (75%) |
| Ruin Kobold Vanguard | 3 | 200–400 | Kobold Iron (80%) |
| Ruin Kobold Sentinel | 3 | 400–600 | Kobold Iron (100%); its intact torso may hold a Sentinel's Plate; met only in the boss room |

**How they fight.** Monsters of this floor do not flee, and most go for whoever has
hurt them most; the Hill Wolves are a pack and all go for whoever is nearest to
falling. Each kind has one slow, plain-to-see attack several times its ordinary
force, aimed at an arm or a leg: it maims more often than it kills, and a keen eye
steps out of it. The kobold ranks differ in where that blow goes and how readily they
cover up. Running is a contest of fleetness, which a level adds to: nobody outruns
what is far above them, and wolves and wasps are fast.

**What a win and a loss mean for the world.** A group that wins is paid (below) in
the persons of those still on the field. A group that neither won nor died broke
off, and its episode ends there. After any encounter, if a member is below the
leader's `policy.retreat_below`, the episode ends early ("retreated"), win or not.
The dead are dead; someone who went down and whose side held the field is brought
back with one hit point and remembers who reached them; those who fled are recorded
as having fled, and anyone they left on the ground remembers it.

- **Learning**: survivors observe `zone-danger` and `zone-material` for the zone
  (`learns` list of the verb). Danger is the floor-rounded encounter-weighted
  mean monster level, ignoring group multiplicity, rather than the location
  band maximum. This local observation does not reveal remote zone danger.
- **Death**: permanent. The dead player's unique items pass round-robin to the
  members who held the field (chronicled: "took X's sword after X died"); if
  nobody did, they lie where their owner fell.

### Kept fights

Most fights are fought and forgotten. A fight is kept when someone died or was
maimed in it, it was a raid's, or people did something to each other in it. The
`bridge` block weighs them (`retain death=1000 maimed=400 raid=200 social=100`) and
a run keeps at most `retained-fights` (64) of them, dropping the least significant, oldest
first; an attempt on a boss is never dropped and is not counted. A kept fight is its setup, not a transcript: resolving it again is the fight.
Kept fights link the chronicle events they produced.

Every attempt on the boss is kept, and the chronicle events it left (attempt,
surprises, retreat or clear, last attack, deaths) are linked to it. Routine level
gains emit no chronicle event.

### Progression without grind

Every fight should be hard-fought and worth it. These rules apply to every player,
simulated or human.

1. **XP is set by danger to the group.**
   - **Encounter level** = the strongest monster's level, +1 if the group has more
     than two monsters (`encounter-group-danger-after 2`, `-cap 1`).
   - **Danger** = encounter level − the **highest** level in the party (a solo
     player is a party of one). Carrying a weak friend through strong monsters
     gives them almost nothing.
   - Each member receives `encounter-xp` (200) × `share(danger)` × `party_factor(size)`:

   | Danger | −1 or less | ±0 | +1 | +2 | +3 or more |
   |---|---|---|---|---|---|
   | Share (‰, `xp-danger`) | 0 | 1000 | 1500 | 2250 | 3250 |

   | Party size | 1 | 2 | 3 | 4 | 5 | 6 |
   |---|---|---|---|---|---|---|
   | Party factor (‰, `party-xp`) | 2000 | 1500 | 1200 | 1000 | 900 | 800 |

   A fair fight alone pays 400 XP, two fifths of the first level. Fighting up is
   faster and deadlier; fighting down pays nothing. Someone who fled a fight their
   party went on to win keeps half of what their part earned (`fled-xp-share`).
2. **Every win pays out.** Encounter groups carry meaningful drop tables
   (materials that tempering actually burns, col that matters against prices);
   the rarest drops come from the most dangerous groups.
3. **Discovery is progression.** The first time a player *physically reaches*
   a location (or finds it with `explore`), they gain `discovery-xp` (80). Learning
   that a place exists from a tell, a guide or a sale pays nothing: XP can't be
   traded, only the knowledge that leads to it.
4. **Zones run dry** (spawn pools), so the answer to "how do I get stronger" is
   to go somewhere new, trade, or take a risk, not to repeat.
5. **No filler fights.** Travel encounters happen only on edges with an encounter
   rate, into zones with an encounter table, and use the destination zone's
   groups; safe routes are safe.
6. **Fighting is tiring.** Hunting costs +200 fatigue per hour and a hunt is
   budgeted to stay below 700. A hunt lasts at most one hour before another
   decision. Fatigue, healing and finite shared pools constrain daily participation.
7. **Levels top out before the floor does.** Floor 1's creatures are levels 1 to 3
   and come at most two together, so nothing here pays experience to anyone of level
   4 or more. The last stretch before the boss is about gear, knowledge, discovery
   and organizing a raid, by design, not a grind wall.
8. **Skills grow by danger too.** Combat proficiency grows per won encounter and
   Searching per explore/hunt hour, both scaled by the same danger shares (nothing at
   −1 or less). Smithing grows per tempering attempt, more for a higher plus (§8).

Regular-encounter deaths by (pre-fight level − monster base level, initial living
group size) and participant victories by starting level are measured by the
`encounters.band.<difference>.group.<size>` and `victories.starting_level.<level>`
metrics. They are judged first: if they are off, every later judgment about agent
behavior is confounded.

## 6. Skills

Everyone starts with **Combat** slotted; a third slot opens at level 2
(`third-slot-level` in `rules-materials.kdl`). Ten skills compete for the slots
(`skills.kdl`): Combat, Smithing and Searching, the crafts (tailoring, carpentry,
cooking, mixing), fishing, first aid and foraging
([agents.md §3](agents.md#3-skills-three-slots)). Proficiency is 0..1000 and grows by
the rules in §5 (rule 8); Smithing grows by `smithing-skill-gain` (8) × the target
plus per tempering attempt, doubled on success. Unslotting resets proficiency.

## 7. Items, vendors, quest

### Materials (stackable)

A material is worth so many units of a bulk **stock** (hide, bone, metal, wood,
fibre; `workshop.kdl`), and recipes burn stock, not named materials.

| Material | Source (drop chance) | Stock (units) | Vendor buys at |
|---|---|---|---|
| Boar Hide | Frenzy Boar (60%) | hide 1 | 5 |
| Wolf Fang | Dire Wolf (70%), Hill Wolf (80%), Thornback Wasp (50%), Little Nepent (30%) | bone 1 | 8 |
| Wolf Pelt | Dire Wolf (30%), Hill Wolf (40%) | hide 2 | 10 |
| Burrower Hide | Warren Burrower (70%) | hide 3 | 15 |
| Wasp Chitin | Thornback Wasp (50%) | bone 2 | 8 |
| Nepent Stalk | Little Nepent (40%), Flowering Nepent (60%) | wood 2 | 5 |
| Nepent Vine | Little Nepent (30%), Flowering Nepent (50%) | fibre 1 | 4 |
| Kobold Iron | every Ruin Kobold (65% to 100%) | metal 4 | 30 |
| Sawn Timber, Bolt of Cloth | the Horunka and Tolbana shops | wood 1, fibre 1 | 7, 9 |

Vendors buy at a quarter of an item's `buy-price`, the worth agents reckon it at when
they budget; the gap leaves room for trade. Each town's shops also price a unit of
each stock (`stock-market` in `stocks.kdl`), and that price moves by up to 15% either
way each week (`stock-swing` in `rules-materials.kdl`).

**Keys** are single things, not stock. The Nepent Ovule (from a Flowering Nepent's
intact bloom, 20%) is the quest's. Hollow Amber (found in the Hidden Hollow), the
Alpha Fang (a Hill Wolf's intact head) and the Sentinel's Plate (a Sentinel's
intact torso) are the floor's **tempering keys** (`tempering-key` in `town.kdl`),
which tempering from +4 asks for (§8). The Lord's Tail Spine (§11) is a trophy that
sells for 400.

### Equipment (unique items with provenance)

The floor's first gear; `items.kdl` holds every piece, and each town's vendor sells a
practice or iron weapon of every common type.

| Item | Source | Base attack / defense | Per plus | Max plus | Durability |
|---|---|---|---|---|---|
| Recruit's Practice Blade | Town of Beginnings vendor, 100 col (the sword aptitude's starting weapon) | 20 | 4 | +6 | 100 |
| Anneal Blade | quest reward | 32 | 5 | +8 | 120 |
| Tolbana Iron Sword | Tolbana vendor, 900 col | 30 | 4 | +6 | 120 |
| Novice's Traveling Cloak | Town of Beginnings vendor, 150 col | defense 6 | none | none | 60 |
| Kobold Hide Vest | Tolbana vendor, 700 col | defense 12 | none | none | 90 |
| Coat of Midnight | boss last-attack prize | defense 20 | none | none | 140 |

Everyone arrives with the practice weapon of their weapon aptitude (or the Practice
Blade without one) and two Herbal Draughts (`population.kdl`). Unique items carry
provenance: maker/upgraders, owners (bounded list), kill count, notable events (boss
fights, deaths of owners).

### Consumables and supplies

Herbal Draught (50 col) and Blank Page (20 col, for guides) are stocked by all three
towns' vendors. A draught is drunk in a fight (`drink-draught` in the battle pack);
the apothecary's other remedies, tools and lights are in `content/apothecary/`.

### The quest

*Secret Medicine of the Forest* (Horunka): bring a Nepent Ovule, receive an
Anneal Blade. The ovule comes only from Flowering Nepents, which are rare (5 in
100 groups in the Forest), and only from a bloom the fight left whole. Taking the
quest teaches two facts: the Forest holds Nepent Ovules, and the Forest exists.
Others learn it from Tell, sales or guides. It creates early competition, early
parties, and an early wealth gap between those who know and those who don't.

## 8. Smithing

### Tempering

A weapon gains a plus by `make` with the recipe `temper-<n>` (`crafting.kdl`), an
hour at a town forge (10 col an hour), by someone with Smithing slotted. The recipe
burns stock; from +4 it also asks one of the floor's tempering keys.

| Target | Stock | Base success (‰) |
|---|---|---|
| +1 | 4 hide | 900 |
| +2 | 4 bone | 800 |
| +3 | 3 bone, 4 metal | 650 |
| +4 | 8 metal, a key | 500 |
| +5 | 12 metal, a key | 380 |
| +6 | 16 metal, a key | 280 |
| +7 | 20 metal, a key | 200 |
| +8 | 24 metal, a key | 140 |
| +9 | 28 metal, a key | 100 |

Player smith success = `base × (500 + proficiency / 2) / 1000`
(`player-upgrade-success-base`, `player-upgrade-skill-divisor`). Failure
consumes what was burned; the weapon is unchanged. A weapon's `max-plus` bounds the
target. Every attempt is a chance to build (or lose) reputation.

**The shop smith** in Tolbana (act `npc-service`) tempers at 60% of base success
(`npc-success-multiplier`) for 50 col (`npc-upgrade-fee`) from the stock the customer
brings, and repairs for 20 col (`npc-repair-fee`). It does no rare work, so nothing
from +4. Repair at the shop needs no skill; player `repair` needs Smithing. The shop
smith is the price ceiling player smiths must beat, and the fallback when a seed has
no good player smith, which makes the death or departure of the top player smith
measurable.

### Repair

`repair(item)`, 20 min, for weapons and armor the smith owns or holds for a customer.
Durability loss gives smiths steady repeat demand.

Armor wears as weapons do: it loses durability by the share of its integrity fights
take from it, protects in full until it has none left, and then not at all until
mended. A mending leaves a piece as whole as the smith is practiced: 70% of full
durability from a beginner rising to all of it from a master, 85% from the shop
smith, and never less than it had. The piece remembers whose work it was.

A blade or coat that falls in a party's fight goes by turn and remembers who did
most to win it; if that is not who took it, the one with the claim (three fifths of
the party's damage) remembers that too.

### Commissions

The normal way a non-smith gets a plus: a `Commission` commitment
([knowledge-and-social.md §9](knowledge-and-social.md#9-commitments)). Payment
settles after the smith attempts the work and returns the item, whether it
succeeds or fails. Heuristic customers offer the materials and 20 col (`player-repair-fee`). An up-front transfer is a separate `Exchange`; deferred
payment is an explicit `Pay` commitment, which is how debts enter the world.

## 9. Economy

| Flow | Examples |
|---|---|
| **Sources** (col enters) | monster col drops (scaled by level), boss col, vendor buyback |
| **Sinks** (col leaves) | inn and room, remedies, vendor gear, pages, forge hours, shop smith fees |
| **Transfers** (player to player) | materials, commissions, repairs, prosthetic fees, facts, guides, weapons, debts |

Starting wallet: 300 col. Property test: `Σ wallets = initial + sources − sinks`.

Where the spreads are:

- **Materials**: hunters return to Horunka (supply); frontliners temper in
  Tolbana (demand); the East Hills road is the risk in between. Merchants carry.
- **Tempering**: player smiths vs the shop smith's ceiling, and only player smiths
  do rare work.
- **Information**: the hidden hollow, the quest, labyrinth routes, boss patterns.
  Valuable early, worthless once common; brokers must stay ahead.

## 10. Exploration

`explore` (120 min in a field, 60 in a labyrinth: `explore-minutes`,
`dungeon-explore-minutes`) meets the zone's groups at its encounter rate and adds
discovery rolls:

- hidden locations and routes adjacent to the zone: each hidden edge from the
  current location is found with probability `1000 + Searching proficiency −
  difficulty` (‰, capped at certainty), using the larger of the edge's and the
  place's difficulty. Hidden Hollow has difficulty 450; the labyrinth passages are
  not hidden;
- zone facts (danger, materials);
- in the labyrinth, its traps, hidden rooms and chance events (`dungeon.kdl`; the
  rules are in `rules/world/dungeon.kdl`).

The first discovery of a location by anyone is a chronicle event; every discovery
is a `location-exists` belief that can be shared, withheld, sold or lied about.

## 11. The boss

**Illfang the Kobold Lord**, with Ruin Kobold Sentinels. His room is Illfang's
Chamber and the reward is the Coat of Midnight. His world record advises a power
of 600 (`recommended-power`), which is what the `boss-strength` fact tells.

| Phase | Begins when his vitality falls below | What he does | True pattern |
|---|---|---|---|
| 1 | (the fight opens in it) | presses with the axe: a plain cleave, and the slow Skull Splitter aimed at a limb | Axe and Buckler |
| 2 | 50% | stops pressing, holds the middle of the room behind his guard (`lord-wary`), and one sentinel arrives for every three who came against him | Sentinels |
| 3 | 25% | throws the axe away and draws the long blade (`lord-enraged`: harder, faster, guard thrown away): Gengetsu, the whirling Tsumujiguruma, the lifting Ukifune | **Nodachi** |

Everything about him is in [boss.kdl](../content/floors/1/boss.kdl): the world's
side (patterns, `below-hp` thresholds, sentinel, reward, `recommended-power`, the
raid he asks for, what his fall pays) and the battle side (body, techniques,
doctrines, statuses, and the `boss mirrors-boss` entry mapping phases to doctrines,
statuses and sentinels, patterns to technique tags, and the tail to its item).
`a2-cardinal check-bridge` refuses a battle pack whose phases, sentinel, patterns or
part drops do not match the world's boss. The world's per-phase `hp` (750, 374, 124)
is only how his remaining strength is counted between attempts.

He is one body with two things acting in it. His **tail** strikes on its own moment
for as long as it is whole: a sweep at knee height that catches everyone in front of
him. Break the tail and the sweeps stop for the rest of the fight, and someone who
lived carries home a **Lord's Tail Spine**, which nothing else yields. He is several
times a man's size (`scale` on his gauges): it takes that much more to bleed him,
make him reel, knock him off his feet or hold him.

The **Talwar** is a pattern nobody will ever see him use. Its techniques are slower
than his long blade and begin with the same sights, so whoever was told to expect
them takes the long blade for them and is still waiting when it arrives. This harms
the timing of that phase; the same briefing can still teach the earlier phases.

### An attempt

An attempt is a fight like any other (§5), resolved by the battle engine through the
same bridge ([BATTLE.md §9](BATTLE.md#bosses)), with these additions.

1. **What they go in believing.** A raid fights on the plan agreed when it formed:
   for each phase, the `boss-pattern` belief held most surely among those who
   mustered (ascending player id on ties). A group that is not a raid uses what its
   surest member believes now. Believing a phase follows a pattern is knowing the
   look of that pattern's techniques: every member enters with that knowledge, as
   sure as the plan was. A phase nobody believes anything about is fought blind.
2. **The fight.** Everyone enters as they are and drinks and breaks off by their own
   thresholds; one member leaving does not end the attempt for the rest, and those
   who left before a clear still share in it. The boss enters with whatever earlier
   attempts left of him (5).
3. **What it teaches.** Every phase the fight reached is now something everyone who
   lived has seen: an observed `boss-pattern` belief at full confidence. Where the
   plan said otherwise, or nothing, a `boss-surprise` is chronicled with the attempt
   and the belief as its reasons. Harm taken in an attempt made on a wrong plan for
   a phase it reached is laid to that belief and to whose plan it was
   (`misinformation-harm`); having no plan is ignorance and is attributed to nothing.
4. **Parts.** A part of him broken off in the fight goes to someone who lived, by
   the group's loot turn.
5. **Failure.** If he is alive at the end, or nobody is, the attempt is a
   `boss-retreat` and the raid is over. The room is open at once to whoever comes
   next. He keeps his wounds until he has been left alone for `boss-reset-minutes`
   (10080, a week); a later failed attempt starts that time over.
6. **Victory.** The floor is cleared and the stair to the second floor opens. Each
   who saw the fight through gains the boss's `xp` (500) and a share of its `col`
   (7,200); whoever fled gains part of the experience. The last-attack prize (Coat of
   Midnight) goes to whoever struck the blow that ended it, or failing that to
   whoever of the living did the most damage, with its respect and envy effects
   (`last-attack-envy-divisor`). If the winner has no room for another unique item,
   the prize remains in the boss room; the award chronicle still identifies the
   winner and the item. The clear also applies participation drift, relationship
   effects among those who lived, and chronicle entries for players who had the
   Clear Boss goal and weren't there. When this is the run's highest floor, the run
   ends with the clear, after a final event has applied all of that.

Only one group can be in the room at a time; a second arriving while a fight is
under way finds it occupied. A failed attempt pays no experience.

### Raids

A raid forms from a meeting its organizer announced. The organizer must be at least
level `raid-min-level` (2) and know a complete route to the boss room. Illfang admits
a company of at least three (`raid-min-size`). A raid is called a day ahead, in both
planned and opportunity calls: `raid-notice-minutes` (720) doubled by the
calibration's `raid_notice`, for word to go round and for those who hear it to finish
what they are doing and get there. At the meeting, `raid-grace-minutes` after its start
(180 after calibration; 60 authored), the raid forms if at least `raid-min-size` of
those who signed up are present; a raid that falls below that size dissolves.
Having mustered is an obligation like any other that was accepted: while the raid's
next move takes it toward its boss room, a member weighs leaving against
`obligation-base` (1500) on top of their own wish to see the boss dead. A raid that
is waiting, or going somewhere else, holds nobody. A follower below `raid-min-level`
leaves the group rather than follow it into the boss room.

### Calibration

The boss is measured against the least the floor lets through the door as a raid:
three adventurers of the second level with the sword the floor's smiths sell, in the
cloaks they started in, one draught each
([boss.kdl scenarios](../tests/battle/scenarios/boss.kdl), `battlelab sweep
boss-floor1`, 400 seeds). Clear rates for the true, Talwar and absent briefings,
and the pair and solo companies, are diagnostics. The owner removed the
`boss-clears` rate gate on 2026-10-10. Structural limits, invariants, determinism,
recorder equivalence and tail behavior remain checked. The roster test keeps
the reference company tied to the authored minimum raid. Exact values are
defined in content and the battle pack.

## 12. Population and calibration targets

The campaign's balance targets (population, horizon, clear rates by floor, skill
ranks at the Floor 1 clear) are in [TUNING.md §3](TUNING.md#3-runs-and-sample-sizes) and [BALANCE-MARKERS.md](BALANCE-MARKERS.md).
Floor 1's older guardrails, still to be reviewed for that campaign:

| Metric | Target |
|---|---|
| Deaths before the clear | 15–35% of players |
| Town-stayers (never past West Field after day 3) | 15–30% |
| Seeds with ≥ 1 failed attempt before the clear | at least 5 of 10 |
| Smith careers per seed | 1–6 |
| Players who ever learn the hidden hollow | 20–70% (varies by seed, which is the point) |

Calibration is by batch over overlays, never by hand-tuning to one seed
([TUNING.md](TUNING.md)); fight difficulty is tuned in the battle pack.
