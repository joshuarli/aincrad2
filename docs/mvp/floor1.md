# Floor 1: the world of the MVP

The MVP world is the first floor of Aincrad during the first weeks of the death
game. Everything here is **content** (KDL in `content/floor1/`); the engine knows
none of these names. All numbers are **starting values** to be calibrated with
`worldlab batch` against the targets in §12.

## 1. Two layers of actors

- **The game ("Cardinal")**: system vendors, the system NPC smith, quest
  givers, monsters, drops, the boss. These are the only true NPCs: fixed,
  rule-bound, mechanical. They anchor prices, create money sources and sinks,
  and pose the problems.
- **The players**: 100 of them, 10 of whom played the beta. Every other role
  (smith, broker, merchant, raid leader, coward, hero) is theirs to take.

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
                                         [Labyrinth T1]──[T2]──[T3]──[T4]──[Boss Room]
                                               (tiers must be discovered in order)

  * hidden: unreachable for planning until a player believes it exists
```

| Location | Kind | Safe | Level band | Notes |
|---|---|---|---|---|
| Town of Beginnings | town | ✓ | — | start; cheapest inn (10 col); basic vendor; **Monument of Life**; tavern |
| West Field | field | | 1–3 | Frenzy Boar, Dire Wolf; boar hide, wolf fang |
| Horunka | village | ✓ | — | inn 30; potion vendor; tavern; quest giver (*Secret Medicine of the Forest*) |
| Horunka Forest | field | | 3–6 | Little Nepent, rare Flowering Nepent (quest drop), Dire Wolf |
| Hidden Hollow | field, hidden | | 4–7 | best XP/risk on the floor early on; *hollow amber*; known to betas, found by Searching |
| East Hills | field | | 5–8 | Thornback Wasp, Hill Wolf; the road to Tolbana |
| Tolbana | town | ✓ | — | inn 60; better vendor; **system NPC smith**; tavern; raid meetings happen here by habit, not rule |
| Town Watch Beat → Kobold Warrens → Sunken Spider Den → Burrow Depths | labyrinth | | 6–8 … 9–11 | Ruin Kobold Sentry through Vanguard; *kobold iron*; each tier found by exploring the previous one |
| Illfang's Chamber | boss | | — | Illfang the Kobold Lord and Sentinels; found by exploring Burrow Depths |

Edges have travel minutes and an encounter rate for the trip; field edges can
produce fights during travel (resolved inside the travel episode).

## 3. Daily rhythm: fatigue and rest

- `fatigue` 0..1000. Hunting +200/h, exploring +120/h, travel +40/h.
- Above 700: combat penalty (−15% attack). At the authored 850 emergency threshold, retreat to the
  nearest safe town.
- `rest` at an inn (safe towns only, ≤ 6 h per episode): −150/h and full HP
  over 6 h. The inn price is paid once per stay (a rest started within 12 h of
  a paid one is free).

This is the only "needs" mechanic, and it earns its place: it forces daily
returns to towns, which creates logistics (how far from town can you hunt?),
money sinks and co-location for social interactions. Automatic tavern gossip
is deferred in the current MVP; explicit Tell and information exchanges remain.

## 4. Bodies

| Stat | Formula (starting) |
|---|---|
| HP max | 200 + 40 × level |
| XP | a level is 1000 XP; a won fight pays a share of a level set by its danger (§5, *Progression without grind*) |
| Level range on Floor 1 | 1–12 realistic; a frontliner reaches ~10 in 40–60 won fights |

Hit points are how much of someone is left between fights. What they can do in a
fight is decided by the battle rules (`content/battle`, `docs/BATTLE.md`): a level
is a point of the battle attribute `experience`, which adds to accuracy, evasion,
power, toughness, sturdiness of limb and fleetness of foot. Weapon kind and plus,
armor kind, Combat proficiency and Searching proficiency all enter the fight
through the bridge (§5). Attack and defense as single numbers survive only in the
boss fight, which is still resolved by the old exchange loop (§11): there attack is
`10 × level + weapon base + per-plus × plus + Combat / 20` and defense is
`2 × level + armor defense`.

A body also carries what fights leave on it: **injuries** (a part, a wound, when
it mends, or that it never will), **stress**, and what its weapon family has taught
its hands by use. A wound that mends does so by the day; one that needed setting
and never got it takes twice as long; a lost finger, a ruined knee or a lost eye
stays. Every injury is brought into every later fight.

Three verbs see to a body, the same for every controller:

| Verb | Where | Time | What it does |
|---|---|---|---|
| `treat(patient)` | safe place, patient present (or oneself) | 45 min | Sets and dresses every wound on the patient that needs it. From then each mends in its authored days instead of twice that. The patient remembers who did it. |
| `rest-to-heal(hours)` | an inn | 4–6 h | Everything `rest` restores. Each hour also counts as three more hours of mending for wounds that are mending (not for a bone nobody has set) and eases stress by 5. |
| `craft-prosthetic(patient, part)` | safe place, Smithing, patient present (or oneself) | 2 h | Makes and fits a part where one was lost: an Iron Hand, a Braced Arm, a Peg Leg. The patient pays 200 col or what they have of it. The part is theirs, remembers its maker, gives back part of what the limb did (an iron hand closes on a hilt at three fifths of a hand's grip), and stays until a blow knocks it off. |

Stress (0–100) fades by 10 a day. At 60 or more, nerve is shaken: the person breaks
off a fight at one and a half times their chosen retreat threshold.

Agents treat themselves at the first safe place, take a rest in bed when something
is mending or nerve is shaken, and a smith fits a part for whoever in front of them
lacks one, themself first. No Floor 1 monster severs a limb in practice, so made
parts wait for the boss's blade.

## 5. Combat

Combat happens inside `hunt`, `explore`, `travel` (field edges) and `fight-boss`
episodes, resolved when the episode completes. Every encounter is a real fight in
the battle engine: the same timeline, anatomy, wounds, doctrines and narration as
any other battle. The boss fight alone still uses the old exchange loop.

The boss episode uses the authored `fight-boss` verb's maximum duration, bounded
by the global episode cap. Its local verb budget must not be replaced by the
global cap before validation.

### Encounters

Encounters are **few and substantial**: a zone's rate is about 1–2 encounter
groups per hour, each a coordinated group of 1–4 monsters, so a 3-hour hunt is a
handful of real fights, not a stream of trash.

An episode of `D` minutes in a zone produces `floor(rate_per_hour × D / 60)`
encounters, plus one more with probability equal to the remainder (`Encounter`
stream), capped by what the zone's **spawn pool** holds (below). Each encounter
draws a group from the zone's weighted table.

**Spawn pools.** Each zone holds a finite number of encounter groups that
Cardinal respawns at a fixed rate (content). Every group fought is taken from
the pool; when it is empty, hunters find nothing. A zone cannot be farmed
indefinitely, crowded hunting grounds yield less per player, and a secret
hunting ground stays valuable only while it stays secret.

### One encounter

The bridge (`crates/sim/src/bridge.rs`) is the only code that knows both the world
and the battle engine.

**Going in.** The living members of the group, in id order, stand against the
monsters, all within reach of each other. Each person enters as:

- the player species and the `adventurer` doctrine named by the battle pack's
  `bridge` block, with `experience` equal to their level;
- their weapon, at the integrity its durability leaves it and the quality its
  plus gives it, and their armor, whole;
- proficiency with the weapon in hand equal to their Combat proficiency, plus
  what that kind of weapon has taught them by use (this gates sword skills);
- perception sharpened by Searching, if that skill is equipped;
- their draughts; their injuries; their stress;
- vitality at the share their hit points stand at, and stamina reduced by fatigue;
- the thresholds of their `policy`: they drink below `potion_below` when they have
  a moment, and break off the fight below `retreat_below`.

Each monster is the battle species that mirrors it (`a2-cardinal check-bridge`
refuses a battle pack that leaves a world monster, weapon, armor or draught
without exactly one counterpart). The fight's seed is drawn from the world seed,
the episode and the encounter's place in it, so the same encounter is always the
same fight.

**The fight.** Monsters of this floor do not flee and go for whoever has hurt them
most. Each kind has one slow, plain-to-see attack several times its ordinary force,
aimed at an arm or a leg: it maims more often than it kills, and a keen eye steps
out of it. Running from something is a contest of fleetness, which a level adds to:
nobody outruns what is far above them, and wolves and wasps are fast.

**Coming out.** The change in vitality becomes a change in hit points in the same
proportion. The dead are dead (chronicled with cause, zone, monster and the
beliefs held about the zone); someone who went down and whose side held the field
is brought back with one hit point and remembers who reached them. Draughts drunk
are gone. The weapon loses durability in proportion to the integrity it spent (a
point per blow landed or stopped; a fresh weapon lasts roughly as it used to), and
counts its kills. New wounds join the body; ones that will not mend, or need
setting, are chronicled. Those who fled are recorded as having fled, and anyone
they left on the ground remembers it, as does everyone who saw.

A group that wins is paid (below) in the persons of those still on the field.
A group that neither won nor died broke off, and its episode ends there. After any
encounter, if a member is below the leader's `policy.retreat_below`, the episode
ends early ("retreated"), win or not.

- **Readable danger**: outcomes are decided mostly by level, gear, numbers and
  knowing when to leave. A death should be explainable by what the party met and
  what they brought to it; the kept record of the fight says exactly how.
- **Learning**: survivors observe `zone-danger` and `zone-material` for the zone
  (`learns` list of the verb). Danger is the floor-rounded encounter-weighted
  mean monster level, ignoring group multiplicity, rather than the location
  band maximum. This local observation does not reveal remote zone danger.
- **Death**: permanent. The dead player's unique items pass round-robin to the
  members who held the field (chronicled: "took X's sword after X died"); if
  nobody did, they lie where their owner fell.

### Kept fights

Most fights are fought and forgotten. A fight is kept when someone died in it,
someone was maimed, it was a raid's, or people did something to each other in it
(a rescue, an abandonment); the weights are in the `bridge` block and a run keeps
at most `retained-fights` of them, dropping the least significant, oldest first.

A kept fight is its **setup**, not a transcript: who went in and as what, the
seed, and the digest of how it ended. The engine is deterministic, so resolving
the setup again under the same battle pack is the fight, with its full log and
trace, whenever someone wants to read it. Every invariant check does exactly that
and compares the end. Kept fights link the chronicle events they produced
(deaths, rescues, flights, lasting injuries, the retreat that followed).

Every boss attempt is kept as a legacy battle record of the exchange loop:
participants' level, HP, fatigue, attack, defense, proficiencies, equipment and
policy; phases with the preparation used; ordered hits with their arithmetic;
draughts and deaths.

Routine level gains update XP, level and maximum/current HP without emitting a
chronicle event.

### Progression without grind

Every fight should be hard-fought and worth it. These rules apply to every
player, simulated or human — the simulation obeys the same economy of effort
the human will feel.

1. **XP is a share of a level, set by danger to the group.** A level is always
   1000 XP.
   - **Encounter level** = the strongest monster's level, +1 if the group has 3
     monsters, +2 if it has 4.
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
   a location (or finds it with `explore`), they gain 200‰ of a level. Learning
   that a place exists from a tell, a guide or a sale pays nothing — XP can't be
   traded, only the knowledge that leads to it.
4. **Zones run dry** (spawn pools), so the answer to "how do I get stronger" is
   to go somewhere new, trade, or take a risk — not to repeat.
5. **No filler fights.** Travel encounters happen only on dangerous edges and use
   the destination zone's groups; safe routes are safe.
6. **Fighting is tiring.** Hunting costs +200 fatigue per hour, so a player
   fights about 3 hours a day (4–5 encounters) before needing rest. Together
   with spawn pools shared by 100 players, this paces leveling: a frontliner
   reaches level ~10 around day 15–30.
7. **Levels top out before the floor does.** Floor 1 has nothing worth XP above
   level ~12. The last stretch before the boss is about gear, knowledge,
   discovery and organizing a raid — by design, not a grind wall.
8. **Skills grow by danger too.** Combat proficiency grows per won encounter and
   Searching per explore/hunt hour, both scaled by the same danger curve (zero at
   −3 or less). Smithing grows per attempt, more for harder upgrades.

Calibration priority: regular-encounter participant death rate by
(pre-fight player level − encountered monster base level, initial living group
size), and participant victories by pre-XP starting level, must land in target
bands in M2 *before* any cognition exists,
otherwise every later judgment about agent behavior is confounded.

## 6. Skills

Two slots, three skills: **Combat**, **Smithing**, **Searching**
([agents.md §3](agents.md#3-skills-two-slots)). Proficiency 0..1000 grows with use
along a diminishing-returns curve: Combat per won encounter and Searching per
explore/hunt hour, both scaled by danger (rule 8 above); Smithing per attempt
(double on success, more for higher targets). Unslotting resets proficiency.

## 7. Items, vendors, quest

### Materials (stackable)

| Material | Source | Vendor buys at | Used for |
|---|---|---|---|
| Boar hide | West Field | 5 | upgrades +1 |
| Wolf fang | West Field, Horunka Forest | 8 | upgrades +2, +3 |
| Nepent ovule | Flowering Nepent (rare) | — | quest item |
| Hollow amber | Hidden Hollow | 25 | upgrades +3, +4 |
| Kobold iron | Labyrinth | 30 | upgrades +4 and up |

Vendors buy at ~25% of what a smith will pay, which leaves room for trade.

### Equipment (unique items with provenance)

| Item | Source | Base atk/def | Per plus | Max plus |
|---|---|---|---|---|
| Small Sword | TOB vendor, 100 col (everyone starts with one) | 20 | 4 | +6 |
| Anneal Blade | quest reward | 32 | 5 | +8 |
| Tolbana Iron Sword | Tolbana vendor, 900 col | 30 | 4 | +6 |
| Leather Coat | TOB vendor, 150 | def 6 | — | — |
| Studded Leather | Tolbana vendor, 700 | def 12 | — | — |
| Coat of Midnight | boss last-attack bonus | def 20 | — | — |

Unique items carry provenance: maker/upgraders, owners (bounded list), kill
count, notable events (boss fights, deaths of owners).

### Consumables and supplies

Herbal Draught (50 col, +150 HP), Blank Page (20 col, for guides).

### The quest

*Secret Medicine of the Forest* (Horunka): bring a Nepent ovule, receive an
Anneal Blade. The ovule drops only from Flowering Nepents, which are rare and
spawn among ordinary Nepents. Betas know this; others learn it from the quest
giver, explicit Tell, information sales or guides. It creates early competition, early parties, and an
early wealth gap between those who know and those who don't.

## 8. Smithing

### Upgrade

`upgrade(weapon, +n)`, 60 min, in a safe town, requires the Smithing skill
slotted and the materials for that level.

| Target | Materials | Base success |
|---|---|---|
| +1 | 4 boar hide | 900 |
| +2 | 4 wolf fang | 800 |
| +3 | 3 wolf fang + 1 hollow amber | 650 |
| +4 | 2 hollow amber + 2 kobold iron | 500 |
| +5 | 3 kobold iron | 380 |
| +6 | 4 kobold iron | 280 |
| +7 | 5 kobold iron | 200 |
| +8 | 6 kobold iron | 140 |

Player smith success = `base × (500 + proficiency / 2) / 1000`. Failure
consumes the materials; the weapon is unchanged. Every attempt is a chance to
build (or lose) reputation.

**The system NPC smith** in Tolbana (act `npc-service`) upgrades at 60% of base
success for a fixed high fee, and repairs at a high price. Repair at the NPC
smith or a vendor needs no skill; player `repair` needs Smithing. It is the price ceiling player smiths must
beat, and the fallback when a seed has no good player smith — which makes the
death or departure of the top player smith measurable.

### Repair

`repair(item)`, 20 min, for weapons and armor. Player smiths repair cheaply (and
gain a little proficiency); vendors and the NPC smith repair expensively.
Durability loss gives smiths steady repeat demand.

Armor wears as weapons do: it loses durability by the share of its integrity fights
take from it, protects in full until it has none left, and then not at all until
mended. A mending leaves a piece as whole as the smith is practiced: 70% of full
durability from a beginner rising to all of it from a master, 85% from a shop, and
never less than it had. The piece remembers whose work its last mending was, and
tellings of fights it is carried into can say so. A broken blade is worth a
journey to a smith; worn-out armor is mended when the road next passes one.

Something of its own that falls in a party's fight (a blade, a coat) goes by turn,
as before, and remembers who did most to win it and from what. When that is not who
took it, the one with the claim (three fifths of the party's damage or more)
remembers that too.

### Commissions

The normal way a non-smith gets an upgrade: a `Commission` commitment
([knowledge-and-social.md §9](knowledge-and-social.md#9-commitments)). Payment
in the MVP `Commission` settles only after the smith actually attempts the
upgrade and returns the item; the attempt earns payment whether it succeeds or
fails. An up-front transfer is a separate `Exchange`, and deferred payment is
an explicit `Pay` commitment. Deferred payment is how debts — and unpaid debts —
enter the world.

## 9. Economy

| Flow | Examples |
|---|---|
| **Sources** (col enters) | monster col drops (level-scaled), vendor buyback |
| **Sinks** (col leaves) | inn, potions, vendor gear, pages, NPC smith fees, vendor repair |
| **Transfers** (player ↔ player) | materials, commissions, repairs, facts, guides, weapons, debts |

Starting wallet: 300 col. Property test: `Σ wallets = initial + sources − sinks`
at every snapshot.

Where the spreads are:

- **Materials**: hunters return to Horunka (supply); frontliners upgrade in
  Tolbana (demand); the East Hills road is the risk in between. Merchants carry.
- **Upgrades**: player smiths vs the NPC smith's ceiling.
- **Information**: the hidden hollow, the quest, labyrinth routes, boss patterns.
  Valuable early, worthless once common — brokers must stay ahead.

## 10. Exploration

`explore(zone)` (120 min): fewer encounters than a hunt, plus discovery rolls:

- hidden locations and routes adjacent to the zone (Searching proficiency vs
  the hidden place's difficulty);
- the next labyrinth tier (from the current deepest tier; base chance + Searching
  + party size);
- zone facts (danger, materials).

The first discovery of any location by anyone is a chronicle event; every
discovery is a `location-exists` belief that can be shared, withheld, sold or
lied about.

## 11. The boss

**Illfang the Kobold Lord**, with Ruin Kobold Sentinels.

| Phase | Resolution budget | True pattern | Beta-pack belief |
|---|---|---|---|
| 1 | first authored phase HP pool | Axe and Buckler | correct |
| 2 | second authored phase HP pool | Sentinels pattern | correct |
| 3 | third authored phase HP pool | **Nodachi** | **Talwar** (stale) |

The resolver consumes authored phase HP pools sequentially. `below-hp` is
retained content metadata, not a percentage trigger in the current resolver.
Each phase uses its authored attack and target count; the sentinel label does
not spawn a separate set of sentinel combatants. Numeric budgets live in
[boss.kdl](../../content/floor1/boss.kdl).

### Resolution

1. **Briefing.** The raid records a phase-by-phase snapshot from members'
   `boss-pattern` beliefs, choosing highest confidence and ascending player ID
   ties. This resolver preparation remains when automatic tavern gossip is
   disabled. A survivor who learned a phase can contribute its true pattern;
   stale beta knowledge can instead win the confidence comparison.
2. **Fight.** This is the one fight still resolved by the old exchange loop,
   until the raid layer of the battle system replaces it. Phase by phase, up to
   ten exchanges each, every living member deals their attack (§4) to the phase's
   HP pool; the boss then strikes its authored number of targets, picked in
   proportion to their attack, for `attack − defense` (at least 1) times a ±10%
   variance. A member below `policy.potion_below` drinks, for +150 HP; a weapon
   loses 6 durability per attempt and deals half at zero. If the prepared pattern for a phase is wrong, the first exchanges of
   that phase take the authored **surprise multiplier** on incoming damage.
   Missing preparation also triggers surprise; proving misinformation harm
   requires an actually supplied wrong belief that adds damage.
3. **Retreat.** If losses exceed the raid leader's `policy.retreat_below` tolerance,
   the raid retreats; the boss resets after 60 minutes.
4. **Learning.** Survivors observe the true pattern of every phase reached.
   Failed attempts teach, if anyone survives to tell.
5. **Victory.** The floor is cleared and **the run ends** (MVP). Before it
   ends, the final event applies everything a clear causes, so it appears in
   biographies and the final snapshot: the last-attack bonus (Coat of Midnight)
   to one member by a contribution-weighted draw from the `LastAttack` stream,
   with its respect and envy effects. If the designated winner has no room
   for another unique item, the bonus remains in the boss room; the award
   chronicle still identifies the winner and the item. The clear also applies
   participation drift, relationship effects among the raid, and chronicle
   entries for players who had the Clear Boss goal and weren't there.

Only one raid can engage the boss at a time; a second raid arriving finds the
room occupied.

Current calibration deliberately uses gentler regular enemies: roughly half the
original attack and four-fifths of original HP/defense. Boss phase pools and
attacks are reduced so a small prepared raid can plausibly finish
within the existing ten-exchange phase budget. Surprise, target counts, levels,
encounter rates and rewards retain their rules, so stale or missing preparation
can still be fatal. This is calibration intent, not evidence of a clear or a
passing MVP gate. Exact values remain defined once in
[monsters.kdl](../../content/floor1/monsters.kdl) and
[boss.kdl](../../content/floor1/boss.kdl); the
[original-difficulty overlay](../../experiments/original-difficulty.kdl) restores
the earlier combat budgets for paired-seed comparison.

## 12. Population and calibration targets

### Spawn

- 100 players, names drawn from content name tables (`Names` stream).
- 10 beta testers chosen by the `Spawn` stream; traits skewed bold and ambitious;
  each receives the beta belief pack.
- ~20 players placed in pre-made friend groups of 2–5 (they logged in together):
  friends, familiarity 600, trust 400, affinity 400.
- Everyone starts in the Town of Beginnings at day 0, 18:00: level 1, Recruit's
  Practice Blade +0, no armor, 300 col, 2 Herbal Draughts.

### Targets (median over 20 seeds unless noted)

| Metric | Target |
|---|---|
| Day of first clear | 30–60 (median ~40) |
| Deaths before the clear | 15–35% of players |
| Town-stayers (never past West Field after day 3) | 15–30% |
| Raid size on the clearing attempt | 15–35 |
| Raiders' median level at the clear | 9–12 |
| Won fair fights per level (solo / party of 3) | 4–6 / 7–9 |
| Won fights for a frontliner to reach level 10 (mostly in parties, discovery XP included) | 40–70 |
| Day a frontliner reaches level 10 | 15–30 |
| Seeds with ≥ 1 failed attempt before the clear | ≥ 50% |
| Seeds with ≥ 1 death attributable to stale beta beliefs | ≥ 70% |
| Seeds that stall (no clear by day 365) | ≤ 10% |
| Smith careers per seed | 1–6 |
| Players who ever learn the hidden hollow | 20–70% (varies by seed — that's the point) |

Calibration is done by `worldlab batch` over content overlays (e.g. scaling
monster attack in one zone), never by hand-tuning to a single seed.
