# Battle expansion campaign

Proposed 2026-10-30. Nothing here is built, and nothing here is decided until it is recorded in
[DECISIONS](DECISIONS.md). When the campaign ends, the contracts it creates move into
[BATTLE](BATTLE.md), [GRAMMAR](battle/GRAMMAR.md) and [AUTHORING](battle/AUTHORING.md), its decisions stay
in DECISIONS, and this file is deleted.

Five requests, one campaign:

1. **Ranged combat**: archers and slingers that fight from a distance.
2. **Realistic ammunition**: finite, typed, carried, partly recoverable.
3. **Dual roles**: a primary and a secondary role, so a ranged fighter can also be the party's medic.
4. **A richness audit**: find the moves that risk nothing and give them a price, such as the Branch Ape's
   Full Body Crush hurting the ape when it misses.
5. **Dungeons that are not formulaic**: anomalously strong monsters (an *Alpha* or *Chief* prefix) and other
   mechanics that make a floor surprising.

## 1. Sequencing

[D218](DECISIONS.md#d218--put-the-battle-expansion-ahead-of-the-speed-work) puts this campaign first and pauses
the speed work of [D206](DECISIONS.md#d206--make-the-simulation-fast-and-freeze-the-clients). The speed figures
become budgets: no slice may raise the cost of a fight, a player-day or a worker's memory beyond the spread between
seeds without saying so. Battle content for floors 11 to 100 ([BACKLOG](BACKLOG.md#scaling-follow-ups)) stays
undone; floors 1 to 10 are this campaign's scope. The engine is still built and measured in `battlelab` first
(BATTLE §1, goal 5), so the world changes of phases 3 and 4 land on engine primitives that are already proven.

Every integrating slice changes the battle pack fingerprint and run hashes, so each is screened on paired seeds
of the 500-person, five-floor stage, comparing deaths, clear days, careers and cost per player-day against the
build before it.

## 2. What the code does today

Checked against the source on 2026-10-30.

**Range.** Space is three bands (`engaged`, `close`, `far`); a fight opens two bands apart in the open, one in
woods and none in a narrow place or at a boss ([TEMPO](TEMPO.md) §3.4). A weapon has a `reach`, the farthest
band distance it strikes at (`WeaponDef::reach`, `Battle::reach` in `crates/battle/src/space.rs`). Every
shipped weapon has reach 0 or 1; none has 2. The bow has `reach=1`, the same as the spear, staff, halberd,
flail and greatsword. Its shots are tagged `melee` and resolve by contact at the end of startup
(`content/arsenal/bow.kdl`). The sling is the same. So a bow is a long spear with a slow draw.

**Projectiles.** The engine already has `delivery "projectile" travel-ticks=N`: the payload is frozen at launch,
lands later, and outlives its archer ([GRAMMAR](battle/GRAMMAR.md#abilities-delivery-contact-restrictions)).
No shipped ability uses it.

**Ammunition.** None. Every bow and sling shot costs stamina only. Consumables exist as `(ItemRef, count)`
pairs on a combatant, spent by an item's own ability, and the checks require them to be conserved
(BATTLE §7). Gauges can start at a value the setup supplies (`start_gauges`) and persistent gauges leave the
fight in `Carryover`. No world item or shop stands for an arrow.

**Roles.** The engine has no role. A combatant has one doctrine: ordered rules, first actionable wins, then a
utility fallback. A person's doctrine comes from their fighting style, else the bridge's `player` doctrine
(`World::fighting_doctrine`). `medic` and `support` are whole doctrines; `first-aid` is a build node from a
slotted skill; Medic is a world career. BATTLE §4.11 says "role switching is a doctrine swap" and nothing
implements it.

**Miss and failure consequences.** A damage effect has `on-hit`, `on-contact` and `on-guard` follow-ups, and
statuses can trigger on `parried`. There is no follow-up for a miss. The Full Body Crush is `body-crush` in the
`slam` family (`content/arsenal/natural/slam.kdl`): damage scale 2800, accuracy -7, pins on hit, cooldown 400,
and a recovery of 40 ticks. It costs the attacker only stamina and that recovery, whether it lands or not. 58
content files declare a weapon of the slam family, so a change to the family reaches every one of them.

**Dungeons.** A labyrinth is a chain of levels climbed by stairs, the first barred by a field boss. A place
holds traps, hidden rooms found by searching, chance events, alarms and lairs
(`crates/sim/src/dungeon.rs`), plus ground tags that set a fight's footing (`content/floors/8/labyrinth.kdl`).
An ordinary encounter is `ScheduledEncounter { monster, count }`: a count of one kind drawn from the
location's `encounter-table` at `encounters-per-hour`. Nothing about a given encounter varies but the count.
That is the formula the request objects to.

**Variance hooks that already exist.** A battle `Setup` combatant can carry attribute overrides, starting
statuses, starting gauges and a doctrine; a species gauge has a `scale`; a boss fight can script arrivals and
swap doctrines by phase; the `Summon` effect and the `commander` flag exist; the opening decides who is
surprised and whether a side may decline. Alpha monsters and several other dungeon ideas need little or no
new engine code because of these.

### Answers to the open facts (slice A0)

Read from the source on 2026-10-30.

1. **A projectile is judged at impact, aimed at launch.** `resolve_action` launches the payload and schedules
   its impact `travel_ticks` later (`crates/battle/src/engine.rs`). At impact `deliver_action` rebuilds the
   targets from the band and reach recorded at launch, and `strike` computes the margin then, so the target's
   evasion and posture at impact decide the shot (`pipeline.rs`). A target that moves out of reach in flight is
   still struck; one that has started a guard, or is recovering from a blow, is judged as such. Accuracy and
   power are frozen at launch. Missiles therefore reward timing, not stepping aside.
2. **A follow-up list is applied to an explicit subject.** `apply_effects(effects, ctx, target)` passes `target` to
   each effect, and a nested `damage` strikes it. An `on-miss` list applied with the attacker as `target`
   therefore needs no new subject machinery for damage; E1 must still check that `strike` accepts attacker and
   target as one, and choose the part the recoil lands on (`ctx.source_part`).
3. **A miss already has one hook.** The miss branch of `strike_inner` staggers a user of a slow move on soft
   ground. `on-miss` generalizes that branch into content.
4. **Falls are not implemented.** `heights` and `narrow` ground appear in world prose and as ground tags,
   but nothing in the engine moves a fighter off a ledge or deals fall damage. Pattern 5 of §3.4 and idea 5 of
   §3.5 are new work, not content.
5. **The bridge already carries items both ways.** `World::links.consumables` maps a world item kind to a battle
   `ItemRef`; `belt_carried` puts the belt in the setup; the engine's `consumed` comes back through
   `encounter_consumed` (`crates/sim/src/bridge.rs`, `encounters.rs`). The item-stack form of ammunition (§3.2)
   fits that path; the gauge form needs a conversion at both ends.
6. **Variants have a hook.** `encounter_setup` builds each monster with `monster_combatant` and already adjusts it
   per encounter (an enraged creature gets a starting status). A variant is the same kind of adjustment:
   `attributes`, `start_shares` and `start_statuses` on the creature's `CombatantSetup`, drawn from a stream
   keyed by episode and encounter index so the same encounter always draws the same fight. It needs a new
   append-only `RngTag` and a species name for the dossier.
7. **A monster's strength is its species.** `experience` and the other attributes are authored on the species
   (`attribute "experience" 29` on the Branch Ape), not derived from a world level at fight time, so a variant
   scales them through `attributes`.

## 3. Design

### 3.1 Ranged combat

Make the range bands matter instead of adding a new space model (BATTLE §11 keeps "no grid").

- **Reach 2 for true missile weapons.** Bow, crossbow and sling reach `far`; thrown weapons reach `close`. In
  the open, where a fight opens two bands apart, the archer shoots from the first tick and the spear-bearer
  must close; in woods, narrow places and bosses the archer starts in contact. That gives ground a job:
  open fields favor missiles, labyrinths and bridges favor the blade. Check this against the existing
  per-ground distances before it is kept.
- **Missiles are not melee.** Missile abilities carry a `ranged` tag, use `delivery "projectile"`, and travel for
  a time that grows with the band distance. The payload is frozen at launch, so a target who is already
  moving, guarding or out of line when it lands is judged as the engine judges that today. The open
  question for slice A0 is whether evasion is judged at launch or at impact; the answer fixes whether
  moving out of the line is a real defense.
- **The cost of standing back.** An archer who is engaged shoots at a penalty (point blank, cramped) and
  provokes the same reactions as anyone leaving reach. A front line already stands between the rear and
  melee attackers through interception; whether it also intercepts missiles is settled in E2. Guards and
  shields should work against missiles; smoke, dim ground and rain (already ground and weather inputs)
  lower missile accuracy.
- **Kiting needs a doctrine.** `thrower` holds its band and `strays` waits for a lone target, but nothing
  steps back when closed on. A `skirmisher` doctrine shoots, falls back a band when engaged if it has stamina
  and room, and calls for the front line when it cannot. The `Move` effect's careful form already makes
  backing away a choice with a price.
- **Creatures.** Spitters, quill-throwers, rock-hurlers and dart-casters use the same abilities with natural
  ammunition (§3.2). The audit (§3.4) finds which existing creatures should fight this way.
- **Narration.** Every missile ability needs cues and a verb table (arrow nocked, string drawn, the shot in
  the air, the shot arriving). A flight in the air is a new moment between launch and impact, which the
  telling must handle without breaking the "cause-closed beats" rule (BATTLE §5.5).

### 3.2 Ammunition

Realistic means finite, typed, heavy, partly lost and partly recovered, and a reason to go back to town.

- **Finite and carried.** A quiver has a capacity. Arrows, bolts and sling stones are separate stocks with
  weight, counted against carry capacity like any other load. Running dry mid-fight leaves the sidearm: an
  archer without arrows fights with a knife, or not at all.
- **Typed.** Plain, bodkin (more penetration, less damage to the unarmored), broadhead (bleeds), blunt (stuns
  small game, safe on a prisoner), fire and so on. A type changes the shot's power, penetration, channel or
  rider. Each tier of floor sells better types.
- **Spent at launch, recovered after.** The arrow is gone when loosed, hit or miss. After a fight won, a share
  of those that missed are found, a smaller share of those that hit are whole, and none are found if the
  party fled. Recovery draws from a new keyed stream (`RngTag` is append-only, BATTLE §7) so it never shifts
  combat.
- **Made and sold.** Fletching is craft work: shafts, heads and feathers. It is no new skill: shafts and heads are Carpentry and
  Smithing work (§7). Shops stock ammunition by floor and town.
- **Conditions.** Rain slackens a bowstring; a wet quiver is a worse quiver. Dim and wooded ground cost
  accuracy rather than ammunition.
- **Knowledge.** A fighter knows their own count. An enemy's quiver is observed qualitatively ("the quiver
  hangs light"), never as a number, so a party can learn that the archers are nearly out. This is the same
  subjective-information rule as every other fact (BATTLE §4.10).
- **Creatures.** A natural missile weapon draws on a gauge instead of an item (`quills`, `spittle`, `stones`)
  that refills slowly or not at all. It needs no new engine rule.

Two mechanisms can carry a person's count, and slice E3 spikes both before choosing:

| | Gauge per ammunition type | Item stack spent by the weapon |
|---|---|---|
| Spending | The existing `cost <gauge>=n` and `Unaffordable` check | A new rule: a weapon ability spends an item that is not its own ability |
| Leaving the fight | `Carryover` persistent gauges | `Carryover.consumed` |
| Per-type effect | One ability per type, or a "loaded" status | An `ammo` modifier on the shot |
| Cost | Few new concepts; more abilities | One new concept; fewer abilities |
| Orthogonality | Reuses a closed set | Adds to it |

The gauge form is favored because Cardinal already refuses an ability no holder can afford, but the number of
per-type abilities may argue for the item form. Measure the pack size and the Cardinal build time of each.

The world side is separate work (phase 3): new item kinds, a recipe, shop stock, the weight, and an agent
rule that packs ammunition for a hunt the way a person packs potions and meals today. That rule adds a
decision term for every ranged career, so it is costed against the speed budgets before it is kept.

### 3.3 Dual roles

A *role* is a named bundle: a block of doctrine rules plus the abilities it needs. The engine keeps one
decision procedure, the ordered rules of BATTLE §4.11. A combatant gets a **primary** and an optional
**secondary** role, and the doctrine is composed from them rather than chosen whole.

```
rules, in order:
  1. survival       flee, recover a dropped weapon           (from the primary; always first)
  2. duty           the secondary's rules, each with its own trigger
                    ("an ally is bleeding and the next blow is more than 16 ticks away")
  3. work           the primary's ordinary rules
  4. fallback       the primary's utility weights
```

- **The secondary only acts when its trigger holds**, so a bow-and-bandage fighter shoots until someone is
  bleeding, binds the wound if the enemy is not about to land a blow, and shoots again. The composition is
  ordinary content, validated by Cardinal, with no scripting.
- **The price is hands.** BATTLE §4.7 already says switching equipment costs draw time and needs free hands. A
  two-handed bow and a bandage cannot both be held, so the dual role costs ticks in the exact moments it is
  used. No separate penalty is needed.
- **Promotion.** When the primary holder of a role falls (the party's medic is downed), a secondary holder of
  that role takes it up. This is the one case of "role switching is a doctrine swap" the engine implements,
  and the one that makes a story: the archer sets down the bow to bind the medic's leg.
- **Where roles come from.** For a person, the primary is their fighting style (today's source of a doctrine);
  the secondary comes from a slotted skill or a held career (First Aid gives *medic*), so no new thing needs to
  be chosen by the agent. Whether an agent may decide to train a secondary on purpose is an agent-layer
  question for [agents](agents.md), and is out of this campaign.
- **Creatures.** A species may carry two roles: a shaman that shoots and rallies, a hornbill that scouts and
  screams for help. Composition is the same.
- **Narration.** One storylet recognizes a role taken up outside the primary ("set down the bow to bind a
  wound").

### 3.4 The richness audit

The Branch Ape's Full Body Crush is the model finding: a move with a large payoff, a long recovery and no
consequence for being wrong. The audit looks for every move of that shape. It is a measurement pass first and
authoring second.

**Method.**

1. **Census.** Extend `battlelab audit` with a *risk profile* per ability: tags, cost, cooldown, telegraph,
   interrupt, recovery length, follow-up kinds and the part that carries it. A move with high damage per
   tick, few costs and no failure follow-up is a candidate. As with damage-per-tick outliers (BATTLE §8), the
   output is a question, not a rule, and nothing refuses a pack.
2. **Read fights.** Run `battlelab narrate` and `measure` on the floor scenarios and read the sameness:
   which creatures win or lose the same way, which moves never change the shape of a fight.
3. **Author, then sweep.** For each pattern below, change one exemplar creature, sweep it, and only then
   spread the pattern. Fights are the unit; balance is read on distributions, never a win rate alone (BATTLE
   §7).

**Patterns to look for.** Each names the primitive that carries it and whether the engine already has it.

| # | Pattern | Example | Carried by |
|---|---|---|---|
| 1 | **A miss costs something.** Recoil damage to the striking part, loss of poise, an off-balance window | Full Body Crush that misses hurts the ape and leaves it down | New `on-miss` follow-up; damage or wound aimed at the actor (needs checking) |
| 2 | **A parry or block costs something.** A blocked horn charge stuns the charger; a parried slam bounces | Boar tusk caught in a shield | `on-guard` and the `parried` trigger exist |
| 3 | **A hit that sticks.** The weapon is caught and its holder is held for a few ticks | Tusk or beak stuck in a trunk or a shield | Status on the attacker after a hit; exists |
| 4 | **Exhaustion after a flourish.** A heavy move leaves the user winded | Stamina floor after an ultimate | A status applied by the move; exists |
| 5 | **The ground bites back.** A heavy blow on a ledge or bridge can send the user over | Bridge shake on a weakening bridge | Ground tags exist; falling and forced movement exist; whether a fall is implemented is for A0 |
| 6 | **Moves depend on the body.** Losing the forelimbs ends the slam | Crippled arm removes the crush | Natural weapons already need a working part |
| 7 | **Death throes.** A creature does something when it dies or loses a part | A spore sac that bursts, a swarm that scatters | `kill` and `part-lost` status triggers exist |
| 8 | **Combos with the ground.** Oil and fire, water and shock, ice and a fall | The reaction table is tiny on purpose | Zone states exist; table additions are small |
| 9 | **Calls for help.** A creature summons or rallies | A scream that brings a second pack | `Summon`, `speech` abilities and `commander` exist |
| 10 | **Fear of its own side.** Enraged or fleeing by parts | Enraged-by-parts nerve | Species `NerveProfile` exists; later floors may flee (the no-flee rule binds floor 1) |
| 11 | **Home advantage.** Speed or accuracy on its own ground | Apes quick on heights, serpents in water | Ground tags with status or modifier; exists |
| 12 | **Weapons wear and break.** A hard blow on plate chips the weapon | Gear wears with integrity lost | Wear exists; extend to natural weapons only if it changes a decision |

A status that changes no decision does not exist (BATTLE §4.8). Each pattern that survives must change what
the opponent or the user does next; patterns that only add numbers are dropped. The register of findings
(creature, pattern, evidence, decision) lives in this file's §8 during the campaign.

**The recoil example, specifically.** The first exemplar is `body-crush`, because the family reaches 58 files.
Proposed: on a miss the user takes a small share of the move's own damage on the part that carries the weapon,
and the user is `off-balance` for a short window. Authored at family level so every slam creature gets it,
with any creature that should not (a boss) overriding. Damage plus an off-balance window was chosen (§7). Needs `on-miss` in the grammar and a damage or wound effect that can take the actor as
its subject (slice E1).

### 3.5 Dungeons that are not formulaic

The problem is that every encounter is the same kind of event: a count of one creature from a table, met on a
roll. The cures below change the *shape* of an encounter, a level or a visit. Each is scored on how much of it
is content and how much engine, and on whether it adds per-person cost to the hot loop.

#### Anomalous monsters: Alpha and Chief

A **variant** is a rare modifier applied when an encounter is spawned: a prefix, a set of changes and a
reward. It is data. The bridge builds the `Setup` from the species and the variant, using what a combatant
already accepts (attribute overrides, starting statuses and gauges, a doctrine) and names it in the dossier.

```
variant "alpha" prefix="Alpha" {
    chance          per-mille by location and level band
    attributes      might, endurance scaled
    gauges          vitality and poise scaled
    status          "alpha-presence"  (a modifier and an ally-down trigger)
    ability         one extra move the species lacks
    drops           a rare trophy, a larger share of the usual
    tags            "alpha"
}
```

- **Alpha** is one individual that is stronger and has more than larger numbers: an extra move and a different
  fighting shape, so it is a different problem, not the same one with more health.
- **Chief** is a variant that leads a group. It carries `commander`, buffs its pack, can call reinforcements
  with `Summon`, and when it falls the group's morale breaks (the cascade test already measures this). A
  Chief is a pack with a head to cut off.
- **A family of prefixes** from one mechanism: *Ancient* (slow, heavy, armored), *Bloated* (bursts on death),
  *Starving* (reckless, never flees), *Brood-mother* (fights for young, calls them). Authored as variants, not
  code. Ship Alpha and Chief first.
- **Rare, and tough luck when met.** The chance is a per-mille draw on its own keyed stream at spawn. It is
  legible, not hidden: the dossier and cues show the size and marks of the thing when it is seen, so a party
  that notices first can use the existing opening to decline (BATTLE §9; `Policy.encounters`). A party that
  is noticed first has no such choice, which is the point.
- **Knowledge.** Seeing an Alpha produces a world fact, `alpha-sighted` at a place, that travels by gossip
  ([knowledge-and-social](knowledge-and-social.md)). People who hear it avoid the place, or hunt the beast.
  Nothing is scripted: a hunter career sees a bounty on a fact it believes, a guild sees a raid target. This
  makes rarity create stories and is the reason variants belong to the simulation, not to a loot table.
- **Floor 1.** The injury calibration (BATTLE §8) needs lasting injuries to outnumber deaths on floor 1, so variants
  start on floor 2 (§7).
- **Death budget.** A variant must not become the main way people die. The rate is tuned against the
  deaths attributable to variants in a paired-seed screen, with a stated cap set after the baseline is
  measured (the proposal is a few percent of deaths).
- **Later: individuals that persist.** An Alpha that wins a fight and survives could be the *same* Alpha next
  time, wounded, scarred and known by name. The engine already returns a carryover for every combatant, but the
  bridge applies it only to people. This is the largest step and the most story-rich one; it is its own slice
  and deferred (§7).

#### Other mechanics

Ordered by the value they add per unit of risk to the speed budgets. Each names its carrier.

| # | Idea | What the player meets | Carried by | Cost |
|---|---|---|---|---|
| 1 | **Level affixes of the day.** Each labyrinth level rolls a condition each day from a keyed stream: flooded, blacked out, echoing, overgrown | The same level fights differently today; scouts and the Searching skill learn the affix as a fact | Ground tags and statuses that exist; one daily draw per level | Low |
| 2 | **Expedition heat.** The longer a group stays in a level, the more it sends: patrols, then an alarm-grade wave, then something that hunts them | A reason to leave; exploration becomes a decision about supplies, ammunition and nerve | Alarms and `Summon` exist; add a per-visit counter | Low to medium |
| 3 | **Ecology: a third side.** Predators and prey fight each other; a party can lure, wait, or take the winner | Apes against serpents on one bridge; carrion doctrine arriving late | Sides and objectives are per side in the engine; the encounter builder must compose it | Medium |
| 4 | **Mimics and lures.** A chest, a body or a hidden room that is a creature | Greed has a price; Searching and perception matter | Traps and hidden rooms exist; a trap kind that starts a fight | Low |
| 5 | **Terrain that changes during a fight.** A bridge strains with each blow and gives way; a flooded root floor rises | The fight has a clock and a place to lose | Zone states and `push` exist; add a counter that crosses a threshold | Medium |
| 6 | **Loot on the body.** What a monster carries can be seen, and severing the part that holds it drops it | Go for the tail to get the ring | Equipment is attached to anatomy and drops on sever (BATTLE §4.4) | Low |
| 7 | **Reinforcement waves.** A horn, a scream or a burning torch brings a second group some ticks later | The first fight has a deadline | `Summon`, scripted arrivals and `speech` exist | Low |
| 8 | **Wandering field boss.** A roaming hunter on a floor that follows noise and blood rather than waiting at a door | Being hunted; a front that is not safe | World movement for a monster; new | High |
| 9 | **Monsters that learn.** A surviving creature remembers a repeated tactic and counters it | The party's habit becomes a liability | Pattern memory exists for people; give it to persisting monsters | High |

Not new, and not proposed here: idols and chance events already exist (`TrapState.idol_active`,
`meet_chance`), and labyrinth and quest graphs are already on the roadmap's [Later](ROADMAP.md#later) list.

**Shortlist for this campaign:** Alpha and Chief (requested), 1, 2, 4, 6 and 7. They are the low-risk ones and
they combine: ammunition and heat make an expedition a budget of arrows, nerve and time. Ideas 3 and 5 follow
if the shortlist works; 8 and 9, and persistent Alphas, wait for an owner call and the scaling gates.

## 4. Contract changes

These change a contract and are surfaced for approval before their slice, then land with tests and docs
together.

- **Pack grammar** (`crates/battle/src/pack.rs`, [GRAMMAR](battle/GRAMMAR.md)): an `on-miss` follow-up; damage or
  wound with the actor as subject; reach 2 as a value; a `ranged` tag convention; per-band projectile travel;
  ammunition (gauges or an item rule); `role` blocks and doctrine composition; `variant` blocks.
- **Setup and Outcome** (`crates/battle/src/setup.rs`): ammunition counts in; recovered and lost out.
- **Narration pack**: new cues, verbs, phrases and storylets; the lint and `measure` columns stay at zero.
- **World content and the bridge**: ammunition items, recipes and shops; variant spawn; the `alpha-sighted` fact
  and any chronicle event kinds. The history page is frozen, so a new event kind needs only to render and keep
  its tests passing.
- **Persistence**: a new battle pack fingerprint at each slice; old snapshots and runs no longer load, as the
  content-fingerprint invariant requires. If a controller's observation shows its own ammunition, that changes
  `PROTOCOL_VERSION` ([D215](DECISIONS.md#d215--the-owner-takes-the-coarse-layer-and-delegates-fidelity-to-scaling)
  lets the SDK follow only to keep the build passing).

## 5. Order of work

Each slice is one commit or a few, passes its checks, and records its measurement in the commit body. A slice
that changes run hashes says so.

**Phase 0. Settle facts and take baselines (no behavior change).**

| Slice | Work | Done when |
|---|---|---|
| A0 | Answer the open facts about projectiles, self-subject damage, falls, the item path and monster strength. | Done: §2, "Answers to the open facts" |
| A1 | Baselines: `battlelab check`, `measure --seeds 1..20`, the standard sweeps, `bench` for fight cost, and one paired-seed world screen. | Done 2026-10-30: check all ok (31 suites); measure 1..20 zero lint findings; bench floor1-hill-wolf-party 241µs off / 249µs log/full; tournament --seeds 20 exits nonzero with 48 FAILs; world 500p/5f/60d seeds 1..8 deaths 43–70, lasting-injury events 15–26, clear floor5 days 47–60 (seeds 5–6 stalled), career share aligned 888–905‰ |
| A2 | The risk-profile census and the register of §3.4. | Done 2026-10-30: §8 register filled; top scale band 3500–3600 with rec 40–44 and no miss price; exemplars body-crush (E1) and charge/stoop (C1) |

**Phase 1. Engine primitives (`battlelab` only).** Each ships with scenario fixtures, physics tests, the
fast/full equivalence check and the conservation and determinism invariants.

| Slice | Work |
|---|---|
| E1 | `on-miss` follow-up and a self-subject damage effect. Exemplar: `body-crush`. |
| E2 | Reach 2, `ranged` tag, projectile travel by band, guard against missiles, ground and weather effects on accuracy, the `skirmisher` doctrine. |
| E3 | Ammunition: spike the gauge form and the item form, pick on the measurements in §3.2. |
| E4 | Roles and doctrine composition; promotion when a primary falls. |
| E5 | Variants applied to a `Setup`; the `alpha` status; the `commander` Chief. |

**Phase 2. Content for floors 1 to 10.**

| Slice | Work |
|---|---|
| C1 | Recoil and the audit's patterns on the slam family and the exemplar creatures; spread by sweep. |
| C2 | Bow, crossbow, sling and thrown weapons rewritten as missile weapons; natural missile creatures; the first ammunition types. |
| C3 | Role doctrines (archer-medic, shaman, scout) and the creatures that use them. |
| C4 | Alpha and Chief for the floors chosen in §7; their trophies and cues. |
| C5 | Narration for all of it, to zero lint and `measure` findings. |

**Phase 3. World integration.**

| Slice | Work |
|---|---|
| W1 | Ammunition items, recipes, shops, weight, the pack-for-the-hunt rule, recovery after a fight. |
| W2 | Roles from slotted skills and careers; promotion across a party. |
| W3 | Variant spawning in the encounter builder; `alpha-sighted` as a fact that spreads; bounty and raid behavior. |
| W4 | The paired-seed screen of the whole phase against the A1 baseline. |

**Phase 4. Dungeon mechanics.** One slice each, in the order of the shortlist in §3.5: level affixes, expedition
heat, mimics and lures, loot on the body, reinforcement waves. Each is screened alone.

**Floors 11 to 100.** The slam-family and ranged changes reach every creature that uses the family on its own.
Variants and roles on those floors wait for the battle declarations in
[BACKLOG](BACKLOG.md#scaling-follow-ups) and use the same generator.

## 6. Verification

- **Engine:** `battlelab check` including the equivalence, conservation (an arrow launched is either left,
  recovered or lost, never created), replay and trace-diff suites; new scenario fixtures for an archer in the
  open, an archer engaged, an empty quiver, a medic-archer with a bleeding ally, and a recoiling slam; `make
  determinism` for the shared engine.
- **Balance:** the weapon tournament already exits nonzero with 46 findings ([STATUS](battle/STATUS.md#tournament)).
  New missile weapons enter that field and cannot be allowed to dominate it; judge them on distributions across
  ground types, and track the share of fights ended by an empty quiver. Judge a variant by the deaths
  attributable to it. Stated targets are set after the A1 baseline, not before.
- **World:** 500-person, five-floor, 60-day paired seeds (eight or more), `--screen`, sized to memory as
  [AGENTS](../AGENTS.md#memory) requires. Compare deaths, the injury ratio, clear days, careers and CPU per
  player-day. A change must stay within the observed seed spread or be explained.
- **Narration:** zero lint findings on `battlelab measure --seeds 1..20`; `coverage` shows each new event kind
  told; storylet positive and near-miss fixtures.
- **Performance:** time-based gates run only when `perf-gate-ready` exits 0; memory and size gates always run.

## 7. Decisions taken

Recorded in [D218](DECISIONS.md#d218--put-the-battle-expansion-ahead-of-the-speed-work) on 2026-10-30.

1. **Sequencing.** This campaign first; the speed work is a budget (§1).
2. **Reach 2 for missile weapons.** Bows, crossbows and slings reach the far band; thrown weapons the close band.
3. **Recoil.** A miss in the slam family costs the user damage on the striking part and a short off-balance
   window, authored at family level with per-creature overrides.
4. **Fletching.** No new skill; shafts and heads are Carpentry and Smithing work.
5. **Variants start on floor 2.** Alpha and Chief only, with the death budget of §3.5.
6. **Persistent individuals.** Not yet; reconsider after variants are measured.

## 8. Register of findings

Filled in by A2 and the slices after it: one row per creature or family, with the pattern, the evidence and
the outcome. Removed with this file.

| Creature or family | Pattern | Evidence | Outcome |
|---|---|---|---|
| `slam` family (`body-crush`) | 1: a miss costs nothing | 58 files; recovery 40, no failure follow-up | Exemplar for E1 |
| charge family (`thorn-tusker-track-charge`, scale 3600, rec 44) | 1: a miss costs nothing | Highest scale band; startup 36, cooldown 340, no miss price | Candidate for C1 after E1 |
| stoop / pounce family (`burn-hawk-long-stoop`, `khoruth pounce`, scale 3600) | 1: a miss costs nothing | Aerial commit, rec 44, accuracy -2..+3, no miss price | Candidate for C1 |
| `ground-pound` (slam family) | 2/5: area slam risks nothing on guard/miss | Area, rec 38, on-hit off-balance only | Gets recoil with body-crush in C1 |
| boar / horn charge | 2: a parry or block costs nothing | `on-guard` exists but unused on charge moves | C1: add stun on guarded charge |
| tusk / beak stickers | 3: a hit never sticks | Status on attacker after hit exists, unused | C1: tusk stuck 2–4 ticks |
| ultimates (scale 3500–3600, cooldown 300–400) | 4: no exhaustion after a flourish | Stamina cost only; no winded status | C1: winded status on exemplar bosses |
| bridge / ledge fights | 5: the ground never bites back | Falls not implemented (A0); ground tags exist | Deferred: needs fall primitive, not content |
| forelimb slam users | 6: moves survive the body | Natural weapons need working part; crippled arm untested | C1: verify crush requires forelimbs |
| spore / swarm creatures | 7: no death throes | `kill` and `part-lost` triggers exist | C1: burst on death exemplar |
| oil/fire, water/shock | 8: tiny reaction table | Zone states exist | C1: add 1–2 reactions, not a table rewrite |
| screamers / callers | 9: no calls for help | `Summon` + `commander` exist | Covered by Chief in E5/C4 |
| enraged-by-parts nerve | 10: fear of its own side | `NerveProfile` exists; no-flee binds floor 1 | C1: flee exemplar on floors 2+ only |
| apes on heights, serpents in water | 11: no home advantage | Ground tags + statuses exist | C1: ape-quickness on heights |
| hard-on-plate weapons | 12: weapons never wear | Wear exists; natural weapons excluded | C1: extend only if it changes a decision |
