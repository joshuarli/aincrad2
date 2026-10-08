# Floor 1: the world of the MVP

The MVP world is the first floor of Aincrad during the first weeks of the death
game. Everything here is **content** (`content/floors/1/` and `content/rules/`);
the engine knows none of these names. The numbers are what the content says now and
are tuned with `worldlab batch` against the targets in §12 ([TUNING.md](TUNING.md)).

## 1. Two layers of actors

- **The game ("Cardinal")**: system vendors, the system NPC smith, quest
  givers, monsters, drops, the boss. These are the only true NPCs: fixed,
  rule-bound, mechanical. They anchor prices, create money sources and sinks,
  and pose the problems.
- **The players**: 1,000 of them in the current canonical campaign. Every role (smith, broker, merchant, raid
  leader, coward, hero) is theirs to take, and all of them start knowing the same.

## 2. Map

A graph of 12 locations. No positions within a location.

```
                                                                   [Hidden Hollow]*
                                                                         ┆ 40m (hidden route)
[Town of Beginnings]──20m──[West Field]──60m──[Horunka]──20m──[Horunka Forest]
        │                                        │
        │                                       90m
        │                                        │
        └──────────────── 240m ─────────────[East Hills]──60m──[Tolbana]
                                                                  │ 30m
   [Town Watch Beat]──[Kobold Warrens]──[Sunken Spider Den]──[Burrow Depths]──[Illfang's Chamber]
   (30m between each; the main passage is visible from each adjacent location)

  * hidden: unreachable for planning until a player believes it exists
```

| Location | Kind | Safe | Level band | Pool / respawn per h | Notes |
|---|---|---|---|---|---|
| Town of Beginnings | town | yes | none | none | start; cheapest inn (10 col); basic vendor; **Monument of Life**; tavern |
| West Field | field | | 1–3 | 60 / 15 | Frenzy Boar, Dire Wolf; boar hide, wolf fang |
| Horunka | village | yes | none | none | inn 30; potion vendor; tavern; quest giver (*Secret Medicine of the Forest*) |
| Horunka Forest | field | | 3–6 | 40 / 10 | Little Nepent, rare Flowering Nepent (quest drop), Dire Wolf |
| Hidden Hollow | field, hidden (difficulty 450) | | 4–7 | 12 / 1 | Warren Burrower; *hollow amber*; found by exploring Horunka Forest |
| East Hills | field | | 5–8 | 32 / 8 | Thornback Wasp, Hill Wolf; the road to Tolbana |
| Tolbana | town | yes | none | none | inn 60; better vendor; **system NPC smith**; tavern; raid meetings happen here by habit, not rule |
| Town Watch Beat | labyrinth tier 1 | | 6–8 | 24 / 6 | Ruin Kobold Sentry; *kobold iron* |
| Kobold Warrens | labyrinth tier 2, visible passage | | 7–9 | 24 / 6 | Ruin Kobold Guard |
| Sunken Spider Den | labyrinth tier 3, visible passage | | 8–10 | 24 / 6 | Ruin Kobold Trooper |
| Burrow Depths | labyrinth tier 4, visible passage | | 9–11 | 24 / 6 | Ruin Kobold Vanguard |
| Illfang's Chamber | boss | | none | none | Illfang the Kobold Lord and his Sentinels; found by exploring Burrow Depths |

Each tier is found by exploring the previous one. The three towns share one tavern
schedule: 12:00 to 13:00, 19:00 to 21:00 and 21:00 to 23:00.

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
- `rest` at an inn (safe towns only, ≤ 6 h per episode): −150 fatigue/h and full HP
  over 6 h. The inn price is paid once per stay (a rest started within 12 h of
  a paid one is free).

Fatigue is the only "needs" mechanic: it forces daily returns to towns, which
creates logistics, money sinks and co-location. Automatic tavern gossip is disabled
(`gossip-facts 0`); explicit Tell and information exchanges remain.

## 4. Bodies

| Stat | Formula |
|---|---|
| HP max | 200 + 40 × level |
| XP | a level is 1000 XP; a won fight pays a share of a level set by its danger (§5, *Progression without grind*) |
| Level range on Floor 1 | 1–12 realistic; a frontliner reaches ~10 in 40–70 won fights |

Hit points are how much of someone is left between fights. A fight is decided by
the battle rules ([BATTLE.md](BATTLE.md)): a level is a point of the battle
attribute `experience`, and weapon, armor, Combat and Searching proficiency enter
through the bridge (§5). No fight is decided by attack and defense as single
numbers, the boss included (§11). An item's authored attack and per-plus survive as
the quality a weapon enters a fight at (authored attack plus per-plus times plus,
over authored attack) and as what people compare between two blades. A world
monster has no hit points, attack or defense: its `level` is its danger, and its
battle species is what it does.

A body also carries what fights leave on it: **injuries** (a part, a wound, when
it mends, or that it never will), **stress**, and what its weapon family has taught
its hands by use. A wound that mends does so by the day; one that needed setting
and never got it takes twice as long; a lost finger, a ruined knee or a lost eye
stays. Every injury is brought into every later fight.

Three verbs see to a body, the same for every controller:

| Verb | Where | Time | What it does |
|---|---|---|---|
| `treat(patient)` | safe place, patient present (or oneself) | Authored course, adjusted by care | Sets and dresses useful wounds. A trained hand may also support an untreated serious closed wound when its actual healing deadline becomes earlier. Permanent damage remains. The patient remembers who did it. |
| `rest-to-heal(hours)` | an inn | 4–6 h | Everything `rest` restores. Each hour also counts as three more hours of mending for wounds that are mending (not for a bone nobody has set) and eases stress by 5. |
| `craft-prosthetic(patient, part)` | safe place, Smithing, patient present (or oneself) | 2 h | Makes and fits a part where one was lost: an Iron Hand, a Braced Arm, a Peg Leg. The patient pays 200 col (`prosthetic-fee`) or what they have of it. The part is theirs, remembers its maker, gives back part of what the limb did (an iron hand closes on a hilt at three fifths of a hand's grip), and stays until a blow knocks it off. |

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

Encounters are **few and substantial**: a zone's rate is two encounter groups per
hour (`encounters-per-hour`, the same in every zone), each a coordinated group of
1–2 monsters, so a 3-hour hunt is a handful of real fights, not a stream of trash.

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
| Town Watch Beat, Kobold Warrens, Sunken Spider Den, Burrow Depths | the tier's kobold ×1 (85), ×2 (15) |

Floor 1 groups have one fewer creature, with a minimum of one, so new arrivals
have time to find company. Merged identical entries retain their combined weight.
The old guardroom's fixed lair likewise holds one Vanguard.

**Spawn pools.** Each zone holds a finite number of encounter groups that
Cardinal respawns at a fixed rate (§2). Every group fought is taken from the pool;
when it is empty, hunters find nothing. A zone cannot be farmed indefinitely, and a
secret hunting ground stays valuable only while it stays secret.

**The monsters.**

| Monster | Level | Col | Drop (chance) |
|---|---|---|---|
| Frenzy Boar | 1 | 2–6 | Boar Hide (60%) |
| Dire Wolf | 3 | 8–16 | Wolf Fang (70%) |
| Little Nepent | 4 | 12–24 | Wolf Fang (30%) |
| Flowering Nepent | 5 | 20–40 | Nepent Ovule (100%) |
| Thornback Wasp | 6 | 24–48 | Wolf Fang (50%) |
| Warren Burrower | 6 | 25–50 | Hollow Amber (70%) |
| Ruin Kobold Sentry | 6 | 25–50 | Kobold Iron (65%) |
| Hill Wolf | 7 | 28–56 | Wolf Fang (80%) |
| Ruin Kobold Guard | 7 | 30–60 | Kobold Iron (70%) |
| Ruin Kobold Trooper | 8 | 35–70 | Kobold Iron (75%) |
| Ruin Kobold Vanguard | 9 | 40–80 | Kobold Iron (80%) |
| Ruin Kobold Sentinel | 10 | 80–120 | Kobold Iron (100%); met only in the boss room |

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

1. **XP is a share of a level, set by danger to the group.** A level is always
   1000 XP.
   - **Encounter level** = the strongest monster's level, +1 if the group has 3
     monsters, +2 if it has 4 (`encounter-group-danger-after 2`, `-cap 2`).
   - **Danger** = encounter level − the **highest** level in the party (a solo
     player is a party of one). Carrying a weak friend through strong monsters
     gives them almost nothing.
   - Each member receives `share(danger) × party_factor(size)`:

   | Danger | −3 or less | −2 | −1 | ±0 | +1 | +2 | +3 or more |
   |---|---|---|---|---|---|---|---|
   | Share of a level (‰) | 0 | 50 | 120 | 200 | 300 | 450 | 650 |

   | Party size | 1 | 2 | 3 | 4 | 5 | 6 |
   |---|---|---|---|---|---|---|
   | Party factor (‰) | 1000 | 750 | 600 | 500 | 450 | 400 |

   About five fair solo fights make a level, about eight in a party of three
   (which is safer). Fighting up is faster and deadlier; fighting down is
   worthless.
2. **Every win pays out.** Encounter groups carry meaningful drop tables
   (materials that upgrades actually need, col that matters against prices);
   the rarest drops come from the most dangerous groups.
3. **Discovery is progression.** The first time a player *physically reaches*
   a location (or finds it with `explore`), they gain 200‰ of a level
   (`discovery-xp`). Learning that a place exists from a tell, a guide or a sale
   pays nothing: XP can't be traded, only the knowledge that leads to it.
4. **Zones run dry** (spawn pools), so the answer to "how do I get stronger" is
   to go somewhere new, trade, or take a risk, not to repeat.
5. **No filler fights.** Travel encounters happen only on edges with an encounter
   rate, into zones with an encounter table, and use the destination zone's
   groups; safe routes are safe.
6. **Fighting is tiring.** Hunting costs +200 fatigue per hour and a hunt is
   budgeted to stay below 700. A Hunt lasts at most one hour, with at most two
   ordinary encounters at Floor 1 frequency, before another decision. Fatigue,
   healing and finite shared pools constrain daily participation. The current
   1,000-player pacing candidate awaits stage validation; historical leveling
   estimates from smaller populations do not describe its expected outcome.
7. **Levels top out before the floor does.** Floor 1 has nothing worth XP above
   level ~12. The last stretch before the boss is about gear, knowledge,
   discovery and organizing a raid, by design, not a grind wall.
8. **Skills grow by danger too.** Combat proficiency grows per won encounter and
   Searching per explore/hunt hour, both scaled by the same danger curve (zero at
   −3 or less). Smithing grows per attempt, more for harder upgrades.

Regular-encounter deaths by (pre-fight level − monster base level, initial living
group size) and participant victories by starting level are measured by the
`encounters.band.<difference>.group.<size>` and `victories.starting_level.<level>`
metrics. They are judged first: if they are off, every later judgment about agent
behavior is confounded.

## 6. Skills

Two slots, three skills: **Combat**, **Smithing**, **Searching**
([agents.md §3](agents.md#3-skills-two-slots)). Proficiency is 0..1000 and grows by
the rules in §5 (rule 8); Smithing grows 20 × the target plus per attempt, doubled on
success. Unslotting resets proficiency.

## 7. Items, vendors, quest

### Materials (stackable)

| Material | Source (drop chance) | Vendor buys at | Used for |
|---|---|---|---|
| Boar Hide | Frenzy Boar (60%) | 5 | upgrade +1 |
| Wolf Fang | Dire Wolf (70%), Hill Wolf (80%), Thornback Wasp (50%), Little Nepent (30%) | 8 | upgrades +2, +3 |
| Nepent Ovule | Flowering Nepent (100%) | none | quest item |
| Hollow Amber | Warren Burrower (70%), Hidden Hollow only | 25 | upgrades +3, +4 |
| Kobold Iron | every Ruin Kobold (65% to 100%) | 30 | upgrades +4 and up |
| Lord's Tail Spine | the lord's broken tail (§11) | 400 | nothing; a trophy that sells |

Vendors buy at a quarter of an item's `buy-price` (20, 32, 100, 120 for the four
materials above), the worth agents reckon it at when they budget an upgrade; the
gap leaves room for trade.

### Equipment (unique items with provenance)

| Item | Source | Base attack / defense | Per plus | Max plus | Durability |
|---|---|---|---|---|---|
| Recruit's Practice Blade | Town of Beginnings vendor, 100 col (everyone starts with one) | 20 | 4 | +6 | 100 |
| Anneal Blade | quest reward | 32 | 5 | +8 | 120 |
| Tolbana Iron Sword | Tolbana vendor, 900 col | 30 | 4 | +6 | 120 |
| Novice's Traveling Cloak | Town of Beginnings vendor, 150 col | defense 6 | none | none | 60 |
| Kobold Hide Vest | Tolbana vendor, 700 col | defense 12 | none | none | 90 |
| Coat of Midnight | boss last-attack prize | defense 20 | none | none | 140 |

Unique items carry provenance: maker/upgraders, owners (bounded list), kill
count, notable events (boss fights, deaths of owners).

### Consumables and supplies

Herbal Draught (50 col, +150 HP) and Blank Page (20 col, for guides) are stocked by
all three vendors (Town of Beginnings, Horunka, Tolbana).

### The quest

*Secret Medicine of the Forest* (Horunka): bring a Nepent Ovule, receive an
Anneal Blade. The ovule drops only from Flowering Nepents, which are rare (5 in
100 groups in the Forest). Taking the quest teaches two facts: the Forest holds
Nepent Ovules, and the Forest exists. Others learn it from Tell, sales or guides.
It creates early competition, early parties, and an early wealth gap between those
who know and those who don't.

## 8. Smithing

### Upgrade

`upgrade(weapon, +n)`, 60 min, in a safe town, requires the Smithing skill
slotted and the materials for that level.

| Target | Materials | Base success (‰) |
|---|---|---|
| +1 | 4 Boar Hide | 900 |
| +2 | 4 Wolf Fang | 800 |
| +3 | 3 Wolf Fang + 1 Hollow Amber | 650 |
| +4 | 2 Hollow Amber + 2 Kobold Iron | 500 |
| +5 | 3 Kobold Iron | 380 |
| +6 | 4 Kobold Iron | 280 |
| +7 | 5 Kobold Iron | 200 |
| +8 | 6 Kobold Iron | 140 |

Player smith success = `base × (500 + proficiency / 2) / 1000`
(`player-upgrade-success-base`, `player-upgrade-skill-divisor`). Failure
consumes the materials; the weapon is unchanged. A weapon's `max-plus` bounds the
target. Every attempt is a chance to build (or lose) reputation.

**The system NPC smith** in Tolbana (act `npc-service`) upgrades at 60% of base
success for a fixed fee of 300 col, and repairs for 120 col. Repair at the NPC
smith needs no skill; player `repair` needs Smithing. The NPC smith is the price
ceiling player smiths must beat, and the fallback when a seed has no good player
smith, which makes the death or departure of the top player smith measurable.

### Repair

`repair(item)`, 20 min, for weapons and armor the smith owns. Their own repair
costs nothing; the NPC smith charges 120 col. Durability loss gives smiths steady
repeat demand.

Armor wears as weapons do: it loses durability by the share of its integrity fights
take from it, protects in full until it has none left, and then not at all until
mended. A mending leaves a piece as whole as the smith is practiced: 70% of full
durability from a beginner rising to all of it from a master, 85% from the NPC
smith, and never less than it had. The piece remembers whose work it was.

A blade or coat that falls in a party's fight goes by turn and remembers who did
most to win it; if that is not who took it, the one with the claim (three fifths of
the party's damage) remembers that too.

### Commissions

The normal way a non-smith gets an upgrade: a `Commission` commitment
([knowledge-and-social.md §9](knowledge-and-social.md#9-commitments)). Payment
settles after the smith attempts the upgrade and returns the item, whether it
succeeds or fails. Heuristic customers offer the materials and 20 col (`player-repair-fee`). An up-front transfer is a separate `Exchange`; deferred
payment is an explicit `Pay` commitment, which is how debts enter the world.

## 9. Economy

| Flow | Examples |
|---|---|
| **Sources** (col enters) | monster col drops (scaled by level), vendor buyback |
| **Sinks** (col leaves) | inn, potions, vendor gear, pages, NPC smith fees, prosthetic fees |
| **Transfers** (player to player) | materials, commissions, repairs, facts, guides, weapons, debts |

Starting wallet: 300 col. Property test: `Σ wallets = initial + sources − sinks`.

Where the spreads are:

- **Materials**: hunters return to Horunka (supply); frontliners upgrade in
  Tolbana (demand); the East Hills road is the risk in between. Merchants carry.
- **Upgrades**: player smiths vs the NPC smith's ceiling.
- **Information**: the hidden hollow, the quest, labyrinth routes, boss patterns.
  Valuable early, worthless once common; brokers must stay ahead.

## 10. Exploration

`explore` (120 min) meets the zone's groups at its encounter rate for two hours
and adds discovery rolls:

- hidden locations and routes adjacent to the zone: each hidden edge from the
  current location is found with probability `1000 + Searching proficiency −
  difficulty` (‰, capped at certainty) of the place it leads to. Hidden Hollow has
  difficulty 450; the labyrinth tiers have none, so exploring a tier finds the next
  one. Exploring from the zone is what finds the way, so tiers are found in order;
- zone facts (danger, materials).

The first discovery of a location by anyone is a chronicle event; every discovery
is a `location-exists` belief that can be shared, withheld, sold or lied about.

## 11. The boss

**Illfang the Kobold Lord**, with Ruin Kobold Sentinels. His room is Illfang's
Chamber and the reward is the Coat of Midnight. His world record advises a power
of 1200 (`recommended-power`), which is what the `boss-strength` fact tells.

| Phase | Begins when his vitality falls below | What he does | True pattern |
|---|---|---|---|
| 1 | (the fight opens in it) | presses with the axe: a plain cleave, and the slow Skull Splitter aimed at a limb | Axe and Buckler |
| 2 | 50% | stops pressing, holds the middle of the room behind his guard (`lord-wary`), and one sentinel arrives for every three who came against him | Sentinels |
| 3 | 25% | throws the axe away and draws the long blade (`lord-enraged`: harder, faster, guard thrown away): Gengetsu, the whirling Tsumujiguruma, the lifting Ukifune | **Nodachi** |

Everything about him is in [boss.kdl](../content/floors/1/boss.kdl): the world's
side (patterns, `below-hp` thresholds, sentinel, reward, `recommended-power`) and
the battle side (body, techniques, doctrines, statuses, and the `boss mirrors-boss`
entry mapping phases to doctrines, statuses and sentinels, patterns to technique
tags, and the tail to its item). `a2-cardinal check-bridge` refuses a battle pack whose
phases, sentinel, patterns or part drops do not match the world's boss. The
world's per-phase `hp` (1500, 750, 250) is only how his remaining strength is
counted between attempts.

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
6. **Victory.** The floor is cleared. The climb continues unless this is the
   highest built floor. Before the run ends,
   the final event applies everything a clear causes, so it appears in biographies
   and the final snapshot: the last-attack prize (Coat of Midnight) to whoever
   struck the blow that ended it, or failing that to whoever of the living did the
   most damage, with its respect and envy effects (`last-attack-envy-divisor`). If
   the winner has no room for another unique item, the prize remains in the boss
   room; the award chronicle still identifies the winner and the item. The clear
   also applies participation drift, relationship effects among those who lived,
   and chronicle entries for players who had the Clear Boss goal and weren't there.

Only one group can be in the room at a time; a second arriving while a fight is
under way finds it occupied. Boss attempts stay out of the encounter calibration
bands and pay no experience.

### Raids

A raid forms from a meeting its organizer announced. The organizer must be at least
level `raid-min-level` (3) and know a complete route to the boss room.
Illfang admits a company of at least one (`raid-min-size`); announced meetings
give twelve hours for word and arrivals. At the meeting,
`raid-grace-minutes` (60) after its start, the raid forms if at least `raid-min-size`
(1) of those who signed up are present; a raid that falls below that size dissolves.
A raid is called twelve hours ahead (720 minutes), in both planned and opportunity calls, for word to
go round and for those who hear it to finish what they are doing and get there.
Having mustered is an obligation like any other that was accepted: while the raid's
next move takes it toward its boss room, a member weighs leaving against
`obligation-base` (1500) on top of their own wish to see the boss dead. A raid that
is waiting, or going somewhere else, holds nobody. A follower below `raid-min-level`
leaves the group rather than follow it into the boss room.

### Calibration

The boss is measured against the least the floor lets through the door as a raid:
three adventurers of the eighth level with the sword the floor's smiths sell, in the
cloaks they started in, one draught each
([boss.kdl scenarios](../tests/battle/scenarios/boss.kdl), `battlelab check
--only boss-clears`). Across 400 seeds, told the truth they clear him in 68.0% of
fights; told the Talwar story, 34.5%; told nothing, 20.7%; one alone, never. The pair
remains a diagnostic and clears in 14.2% told the truth. The clear-rate bound stays
35–75%, the stale-briefing cost at least 20 percentage points, and the lone clear
rate under 5%. An earlier Floor 1-only revision cleared 9 of 10 worlds by day 365,
with median day 21 (16–46); that historical batch does not validate the current
three-floor campaign. Exact values are defined in content and the battle pack.

## 12. Population and calibration targets

### Current canonical campaign

The canonical campaign now has 1,000 players, three floors and a day cap that rises from 7 to 14 to 30,
confirmed over 180 days.
Use the shipped [population](../content/rules/world/population.kdl), authored cast
and starting conditions without an easing overlay. The current agreed targets are:

| Metric | Target |
|---|---|
| Floor 1 clear by day 7 | Approximately 90% of runs, soundly |
| Floor 2 clear by day 14 | Approximately 75% of runs |
| Floor 3 clear by day 30 | Approximately 90% of runs |
| Living players with any skill at rank II or above at the Floor 1 clear | About 2% of the initial 1,000: roughly 20 distinct living players |
| Rank V before the Floor 1 clear | Effectively absent; investigate every occurrence |

[TUNING-DESIGN.md](TUNING-DESIGN.md#1-balance-contract) defines denominators,
failure handling and unresolved guardrails. The earlier combat/world measurements
above are historical and do not establish these targets for the current pack.

### Earlier benchmarks requiring revalidation

These additional benchmarks came from the earlier 100-player calibration. Review
them for the current campaign before treating them as acceptance gates. Historical
medians below used ten seeds unless noted.

| Metric | Target |
|---|---|
| Deaths before the clear | 15–35% of players |
| Town-stayers (never past West Field after day 3) | 15–30% |
| Raid size on the clearing attempt | 15–35 |
| Raiders' median level at the clear | 9–12 |
| Won fair fights per level (solo / party of 3) | 4–6 / 7–9 |
| Won fights for a frontliner to reach level 10 (mostly in parties, discovery XP included) | 40–70 |
| Day a frontliner reaches level 10 | 15–30 |
| Seeds with ≥ 1 failed attempt before the clear | at least 5 of 10 |
| Smith careers per seed | 1–6 |
| Players who ever learn the hidden hollow | 20–70% (varies by seed, which is the point) |

In the ten-seed batch above the clear comes earlier than the target (median day 21),
deaths are 11 to 26 per world (median 17, inside the band), town-stayers run 21 to 53
(median 41, above the band), 8 of 10 worlds have a failed attempt, and one seed
stalls. The other rows have not been re-measured.

Calibration is by batch over overlays, never by hand-tuning to one seed
([TUNING.md](TUNING.md)); fight difficulty is tuned in the battle pack.

### Travelling bands

The cast's existing friendships can now become persistent bands through ordinary
membership offers. A band is limited to six, has a shared purse and addressed store,
and survives a temporary party ending or one member dying. Its dues and default loot
policy are authored in `rules/world/bands.kdl`; founders receive no cast exception.

The built second and third floors advertise level ranges that include every
creature in their authored encounter rosters. A compiler regression checks those
ranges across the whole built pack; group size and dungeon depth remain separate
parts of encounter danger.
