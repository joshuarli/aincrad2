# Battle system status

Where the battle system stands: what exists, the numbers that hold and how to reproduce
them, what is known not to be as intended, and where to start looking. How the system
works is in [../BATTLE.md](../BATTLE.md); how to add to it is in [AUTHORING.md](AUTHORING.md).

## What exists

- **The engine** (`crates/battle`) resolves a fight as a deterministic, event-driven
  timeline of phased actions on per-source clocks. It has anatomy with per-part armor,
  categorical wounds, bleeding, fractures, severing and prosthetics; guard, dodge, called
  shots, stamina debt, poise, shock and morale; range bands, formations, engagement,
  interception, flight and routs; statuses, triggers with a depth cap, items as
  abilities, speech acts and a small environment reaction table. A fight is reproduced
  from its pack, its setup and the intents submitted, and the fast run (no log) and the
  full run (log and trace) end in the same state.
- **Decisions** are made from a perception-limited view. Doctrines are ordered rules
  over a utility fallback. What a fighter knows decides fights with the same body and the
  same throw: a veteran who has watched a cast breaks its first use every time, a novice
  never does and becomes the veteran by the fourth cast; a party told the wrong weakness
  wastes its first shards and sees for itself; a repeated cut is slipped more often each
  time; a feint catches only someone taught to answer a skill's first sign. The one
  mechanism is how specifically a blow is read.
- **Parties** fight on a line. Wolves hunt as a pack and kobolds as a line, morale is a
  gauge that losing companions breaks harder when the leader falls, a living leader
  steadies and rallies, and a front-liner cuts what reaches the rear by more than half.
- **Narration** (`crates/battle-text`) tells any fight at three tiers and from the
  chronicler's or a participant's viewpoint, from the event log alone. Twenty-three
  storylets recognize story shapes (first blood, rescues, last stands, disarms, comebacks,
  tells recognized, wrong briefings, rout cascades, ironic reversals, and the lord's
  turns). `battlelab narrate --explain` names the phrase and evidence behind every
  sentence, `explain` prints a blow's calculation from the trace, and a telling can recall
  one thing known of the principal from before the fight, checked against the dossier.
  Summaries tell witnessed deeds beside the moments that caused them; omitted repeated
  deeds with the same doer, target and meaning share a counted account. Each account
  cites the deeds and their reactions without changing the significance or length limits.
- **The bridge** (`crates/sim/src/bridge.rs`, `combat.rs`, `boss.rs`) makes every world
  encounter and the floor boss a fight in the engine. People carry injuries that mend by
  the day or never, stress, wear on their gear and what their weapon family has taught
  them between fights; three verbs every controller shares (`treat`, `rest-to-heal`,
  `craft-prosthetic`) tend them. What a fight teaches about a monster kind becomes a
  belief that goes into the next fight as a briefing. A kept fight is stored as what went
  into it and resolved again when read, so the history report opens any of them.
- **The lord of Floor 1** has a tail that acts on its own clock and can be broken, three
  phases that begin as his life falls (the second brings a sentinel for every three
  raiders), and the old story of a talwar whose techniques start like the long blade's.
  A wrong story is worse than none because people act on it.
- **A fight can be played by hand** through the same protocol as everything else, by a
  person whose policy says so; habit is the default for every controller.
- **Content** is one tree. Sixteen weapon types, the twelve monsters, three swords, three
  coats and the lord of Floor 1 are built. Floors 2 to 10 are in the tree and not built.
  `a2-cardinal` lints every battle pack and checks that every world monster, weapon,
  armor and potion has one battle counterpart.
- **Tools** (`battlelab`): `run`, `sweep`, `narrate`, `coverage`, `explain`, `html`,
  `trace-diff`, `bench`, `tournament`, `check`. The history report (`make run`) shows fights
  in stacked dialogs with an explanation of every term built from the packs.

## Numbers that hold

Measured on the current tree in a release build. Each names the command that reproduces
it; the suites are described in BATTLE.md §10.

`cargo run -q --release -p a2-battlelab -- check` passes every suite (about 27 s);
`check --full` adds `no-stalls` (0 of 10,008 duels end at a structural limit) and
`recorder-cost` (`Off` costs 795‰ of `Full` per fight, bound 850‰).

*Duels* (`check`, or `battlelab sweep <scenario>`):

- Mirror duel: 50.2% / 49.8% over 2,000 seeds.
- Armor ladder, 0 to 4 covered pieces: vitality lost per landed hit 10.6, 8.5, 7.7, 7.0,
  5.9 (in vitality points); the defender wins 49.8%, 70.4%, 78.1%, 97.6%, 98.3%.
- Channels: per limb hit, edged severs 208 of 9,358 and blunt 24 of 8,004; blunt fractures
  1,822 limbs against edged 34; against plate blunt ablates 1,819 per hit and edged 1,549;
  against mail pierce gets 11.5 through per hit and edged 8.0.
- Speed: relative action pace at agility 7, 8, 10, 12, 14 is 685, 791, 1,000, 1,217,
  1,367‰; the faster of two fighters wins 5%, 14%, 50%, 85%, 96% of duels.
- Weapons against a longsword (attacker's win rate, 1,000 seeds,
  `battlelab sweep duel-channel-matrix`): bare sword 50.9%, spear 60.2%, warhammer 55.2%;
  against a mail shirt 1.7%, 42.8%, 64.3%; against plate 1.7%, 28.7%, 57.3%.
- Doctrines (`duel-doctrine-matrix`, nobody trained in a sword skill): cautious flees in
  50.4% of its fights and bold in none; bold dies in 55.0% and cautious in 4.7%. Bold and
  cautious are near even (bold wins 48.0% from one seat, cautious 54.1% from the other);
  opportunist beats bold (62.5% against 38.1%) and cautious (68.9% against 31.5%).

*Parties:* a front-liner cuts the damage reaching the rear-rank ally by 56.1%; flights get
away in 95.2%, 89.1%, 84.6%, 79.5% of attempts against 1 to 4 pursuers; after the leader
falls someone routs in 100% of fights, with the leader standing in 0%; a level-appropriate
wolf pack (`party-3v3-wolves`) loses to the party 20.0% of the time and costs 14.7% of its
members per fight.

*Knowing:* first cast broken by a veteran in 100.0% of fights and by a novice in 0.0%; a
party told the wrong weakness takes 149 ticks to its first kill against 81 told true (3.6
shards a fight wasted on the shell) and 111 against 98 on the second; one cut repeated is
slipped 0.0%, 47.0%, 43.9%, 42.7%, 39.7% by use; 65.7% of 190 feints catch a watcher
taught to answer the first sign and none of 334 catch one who waits.

*The lord* (`check --only boss-clears`, `boss-tail`; `battlelab sweep boss-floor1-veterans`):
the reference raid (three of the eighth level, one draught each) clears him 68.0% told the
truth, 34.5% told the old story, 20.7% told nothing, and one alone 0.0%. A pair told
the truth clears 14.2%; it remains a diagnostic, below the authored raid minimum. What worlds
usually send (the eleventh level, starting blades, told nothing) clears 47.0% as two and
78.3% as three. A company told to take the tail breaks it in 181 of 200 fights, after 401
tail sweeps and before none.

*Narration* (`check --only narration-quality`): summaries cover 948‰ of weighty events,
32 beat kinds appear, 82‰ of five-word runs echo an earlier sentence of the same fight
(allowed 150‰), 106 of the pack's 185 blow verbs are reached, summaries average 10.5
sentences, and 12 of 23 storylets fire in the corpus (all have fixtures).

*Weapons and doctrines* (`battlelab tournament`, 300 fights a pairing; `--only <title>`
for one table; `make battle-dashboard` for the page): the tournament exits zero. Among
fourteen plain weapons nothing wins 70% against 80% of the field, bare (longsword 65.4%
best, rapier 40.2% worst) or in mail (staff 57.2% best, greatsword 39.7% worst); the
warhammer wins 54.3% and 56.4%. Among doctrines with a longsword `cautious` and `duelist`
win 54.0%, `bold` 53.8%, `skilled` 51.9%, `opportunist` 50.7%, `honorable` 50.2%,
`adventurer` 44.7% and the plain `swing` 40.3%; over 2,000 fights a pairing
(`--seeds 1000`) the seven win 46.5% to 53.8% and the widest pairing is `duelist` over
`bold` at 69.2%. What a style pays for its wins differs more than how many it has: `bold`
never breaks off and dies in 40.2% of its fights; the other six die in 3.6% (`honorable`)
to 10.2% (`opportunist`) and break off in 38.8% to 50.2%.

*Styles by weapon* (the same command: one round-robin of the seven styles for each plain
weapon, the same weapon in both hands, its family trained): share of all its fights each
style wins, and the most one-sided pairing. The tournament exits nonzero if, with a
weapon people are handed on arrival (the first eleven rows), a style wins under 30% or a
pairing goes past 80 to 20.

| weapon | cautious | duelist | opportunist | honorable | skilled | bold | adventurer | widest pairing |
|---|---|---|---|---|---|---|---|---|
| longsword | 54.2 | 50.8 | 49.7 | 46.0 | 53.7 | 51.6 | 43.7 | duelist over opportunist 71.0 |
| curved-sword | 44.7 | 55.3 | 42.3 | 50.0 | 61.5 | 47.1 | 48.7 | honorable over bold 76.0 |
| rapier | 48.0 | 67.1 | 44.8 | 36.8 | 52.2 | 57.1 | 43.6 | duelist over honorable 80.0 |
| mace | 51.3 | 59.4 | 41.1 | 53.1 | 48.1 | 59.5 | 37.2 | duelist over adventurer 73.0 |
| hand-axe | 54.3 | 48.7 | 56.6 | 48.8 | 51.3 | 50.1 | 40.0 | bold over opportunist 75.6 |
| spear | 45.0 | 57.1 | 54.8 | 36.2 | 52.6 | 60.2 | 43.8 | duelist over honorable 70.3 |
| knife | 44.8 | 63.3 | 56.4 | 37.0 | 52.5 | 54.5 | 41.3 | duelist over cautious 74.6 |
| greatsword | 48.9 | 58.7 | 41.1 | 42.1 | 54.3 | 57.8 | 46.8 | duelist over honorable 74.3 |
| greataxe | 59.5 | 65.1 | 56.6 | 35.7 | 41.4 | 50.6 | 40.8 | cautious over honorable 75.0 |
| staff | 53.1 | 47.5 | 58.0 | 49.9 | 43.2 | 57.1 | 40.8 | opportunist over honorable 66.3 |
| halberd | 44.4 | 60.5 | 46.6 | 41.5 | 54.5 | 51.6 | 50.6 | adventurer over honorable 73.6 |
| katana | 55.3 | 60.6 | 59.0 | 37.4 | 48.6 | 46.7 | 42.1 | cautious over bold 73.0 |
| war-pick | 55.0 | 55.7 | 43.1 | 48.4 | 50.3 | 56.1 | 41.1 | skilled over opportunist 76.3 |
| warhammer | 44.6 | 64.1 | 47.2 | 33.8 | 54.3 | 61.5 | 44.2 | duelist over cautious 90.6 |

*Knacks* (the same command, 2,000 fights a level): a fighter's wins against the same
opponent, same weapon in both hands, holding no knack and holding one at levels 1, 3
and 5.

| knack | fought as | without | 1 | 3 | 5 |
|---|---|---|---|---|---|
| `knack-riposte` | `duelist` against `duelist` | 49.7 | 55.3 | 59.1 | 66.5 |
| `knack-parry` | `cautious` against `skilled` | 55.6 | 64.4 | 64.4 | 71.5 |
| `knack-feint` | `duelist` against `opportunist` | 66.0 | 66.8 | 67.8 | 69.2 |
| `knack-charge` | `bold` against `bold`, starting a band apart | 50.0 | 51.7 | 56.9 | 61.8 |
| `knack-aimed-blow` | `skilled` against `skilled`, both ordered to go for a limb | 48.8 | 49.9 | 60.2 | 63.5 |
| `knack-guard` | `guard-when-low` against itself | 50.3 | 51.0 | 53.5 | 55.3 |
| `knack-dodge` | `opportunist` against `skilled` | 54.5 | 59.2 | 66.4 | 72.9 |
| `knack-first-strike` | `skilled` against `skilled` | 49.4 | 51.6 | 54.8 | 56.0 |

A knack for a technique the weapon in hand lacks changes nothing: `knack-charge` with a
spear ends every fight in the same state as no knack at all.

*A world batch* (`worldlab batch --seeds 1..40 -o <dir>`, release, 365-day cap):

- 36 of 40 worlds clear the floor, median clear day 22 (mean 23.9). Seeds 2, 21, 24 and 36
  do not.
- 17.6 deaths a world, 705 in all. Hill wolves caused 52% of them and thornback wasps
  40%; the lord 4% (28 deaths), warren burrowers 4%.
- Per death, 2.0 permanent injuries and 11.0 serious ones that mend (the targets are 2 to 4
  and 15 to 30; see the gaps). Fatal and maiming fights are kept for the report.
- 69 attempts on the lord, 36 of them clears.
- Armor and weapons are mended: 154 pieces by a player smith and 2,146 by a shop.
  14 players lost a part in forty worlds and one prosthetic was made.

## Known gaps

Each says what is not as intended, why it was left and what would close it.

**Three knacks have no style that uses their technique in an ordinary world fight.** No
style of the seven holds a plain guard while it has a weapon in hand that can turn a blow
(`cautious` guards only disarmed), so `knack-guard` is measured with `guard-when-low`. No
style places its blows without an order to go for a part: `opportunist`'s rule for a
measured blow sits behind a rule that always fires first for a weapon that can parry, so
`knack-aimed-blow` is measured under such an order. And a blow that closes the distance
needs distance: only the sword family has one (`sonic-leap`), only `bold` uses it, and
world fights now start at the place’s distance, with approaches, notice and ground. To close it, give
`cautious` a guard for when it has no breath left to parry, move `opportunist`'s measured
blow ahead of its pause, and re-run the tournament and a
world batch for each: all three change how a style fights with every weapon.

**The style tables hold as measured and not by much.** A duel between two fixed ways of
fighting settles into a rhythm, and a tick more or less of recovery on one technique can
move a pairing by twenty points. The numbers of each family's return blow, turn and false
start (`content/arsenal/`) were found by search against that family's own table, so a
change to a style's rules or to a shared action (`guard`, `dodge`, `watch`) moves all
fourteen tables at once. The rapier's widest pairing sits exactly on the bound, and with a
warhammer, which nobody is handed, `duelist` beats `cautious` nine times in ten. To close
it, a style needs some spread in when it acts, so that two of them do not lock step.

**The defensive styles stand on the price of a parry.** A held parry costs its bearer the
blow's force in stamina (`parrying`, `content/rules/battle/statuses.kdl`) and `cautious`
parries only above 55% of its breath, so it turns the first two or three blows of a duel
and then one in several. Those are few and large events, and the stamina arithmetic behind
them moves in steps: with the price a tenth lower `cautious` wins 63.3% of its fights and
beats `honorable` and `adventurer` 83%; a tenth higher, 47.9%. `knack-parry` shows the same
step: the first point of breath it saves on a parried cut is worth nine duels in a hundred. A fighter with more
endurance than the ordinary ten sits on a different step. It was left because a parry
turns a blow whole or not at all, and nothing in content makes it turn part of one. No
world fight parries, ripostes or feints, so pricing the parry moved nothing in a world
(ten seeds, every metric the same). To close it, let a parry fail by degrees or cost
footing as a guard does, so that a duel does not hang on three of them, and re-run the
tournament.

**The styles are tuned as duels between people, not against a pack.** Nobody in a world
fights by any of them but `adventurer` yet. Alone against two hill wolves at the fourth
level (`floor1-hill-wolf-pair` with the hunter's doctrine as a `matrix` axis, one
draught, sword proficiency 600 and a retreat threshold of 300; 200 seeds) `adventurer`
wins 47% and dies in 8%; `cautious` 56% and 5%; `honorable` 50% and 3%; `skilled` 49% and
8%; `duelist` 39% and 8%; `opportunist` 19% and 9%, leaving 71% of the time, because
slipping one blow and answering it cannot keep pace with two quick biters; and `bold` wins
46% and dies in 54%, since it has no rule for leaving and ignores the retreat threshold a
person carries. To close it, judge each style with such a matrix over the `floor1-*`
scenarios and a world batch before it is handed out, and give `bold` out, if at all,
knowing what it costs.

**Everyone on Floor 1 carries a sword.** The battle pack has sixteen weapon types and
measures them against each other, but every weapon a person can buy or win on the floor is
a sword. Which weapon a person carries has to come from the person (an aptitude, a
preference kept when they buy), and the world has none; adding weapons to the smith's
shelf would send everyone to the cheapest. The character sheet gives each person a
weapon type, and world weapons declare their types.

**Raids are small and unprepared, so raid roles and orders are engine vocabulary that
no world raid uses.** World raids are two to six people, and most attempts on the lord
are made by two. Orders (focus a target or a part, retreat at a share, hold the rear),
per-member retreat thresholds and knowledge carried from a failed attempt exist and are
used by the scenarios (`boss-floor1-tail` exercises a focus-part order end to end); every
raider fights by the `adventurer` doctrine and no world raid issues an order. Raiders go
in as they are, with one draught each and worn gear; nobody prepares for the lord as for
something different from a hunt. No hazard is authored for the lord's fight: scripts bring
reinforcements, change a doctrine and put on a status. Roles need raids of six or more to
have anyone to assign.

**About one world in ten does not clear the floor** (36 of 40 above; the seeds that fail
change with any content change). A stalled world has one organizer calling a raid, over
and over (302 announced and 16 formed in seed 21), that nobody joins, and its run takes ten
times as long and three times the memory of a world that clears. When last compared it happened at
the same rate with the battle system's newer behaviors switched off, and nothing in `crates/battle`
or the bridge decides it. Raid recruitment (who hears a call and why they do not come) is
where to look.

**Dropped gear now stays at the encounter location.** The bridge transfers a dropped
item out of its former owner's inventory; retreat cannot restore it on reentry.
Battle recovery checks the item's range band and a free functional hand. Player
mount and visor state across world reentry remain unfinished; see the
[audit completion review](AUDIT-COMPLETION-REVIEW.md).

**Made parts are exercised more by tests than by worlds.** Prosthetics are complete in the
engine, the bridge, the verb and the agents, with tests at each level, but 14 players lost
a part in forty worlds and one was fitted. Floor 1 monsters bite, gore and thrust, and
severing needs an edged blow through a whole limb's integrity; the lord's blade and the
sentinels' poleaxes do it (536 limbs severed over 1,000 fights of `boss-floor1-veterans`).
Making monsters sever more would move the injury calibration. The cause of how few are
fitted before a run ends was not investigated.

**Injuries per death are under the target.** 11.0 serious temporary injuries per death
against a target of 15 to 30; permanent injuries (2.0) are inside 2 to 4. Wound weights
and the heavy attacks aimed at limbs in `content/floors/1/` set it, and a change there
moves the death rates by level band as well.

**Party voices are shipped.** Adventurers warn, rally, steady, call switches and
cover the fallen. A read technique can be called out at rumour confidence; it does
not teach a sighting's certainty. Leaders can issue orders. Wolves howl to strain a
party and sentinels bark to steady kobolds. Earlier three-adventurer call-out
measurements remain historical calibration data; no new balance rates are claimed.

**Feints and conditioning have no use in a Floor 1 world.** The `feint` ability is in the
rules and the swords, and `duel-feint` and `duel-conditioning` exercise both, but no
Floor 1 creature feints and no shipped player doctrine answers a skill's first sign early
(`expects`). Closing it means giving an elite creature the `duelist` doctrine and the
`adventurer` an `expects` rule.

**What a fight teaches leaves it only as one fact.** The belief a fighter takes away is
one confidence for all of a monster kind's techniques, and a resistance learned in a
fight (`resists`) is not exported: no Floor 1 creature has a hide that teaches one. A
second argument on the fact kind and a `monster-resists` kind would close it when
content needs them.

**Loot goes by rotation.** A fallen item records who did most to win it and a grudge
follows when it goes to someone else, but dividing by anything but turns needs parties to
choose a rule, which is social-layer work. A `LootRule` on `Party` honored by `loot_owner`
would close it.

**Some of the narration is thin.** Twelve of 23 storylets fire in the four-scenario
corpus; the rest (including `rescue-interposed` and `friendly-fire`, which need an
interception beside an area attack) are covered by fixtures. A corpus scenario with an
area attack beside a guarded ally would show them. Some strike phrases add manner ("turned
the wrist", "got in close") that no event records. Narration ideas not built are in
BATTLE.md Appendix B.

**Floors 2 to 10 are in the tree and not built.** They compile, fight and are narrated,
and are neither calibrated nor properly written (most of the writing is one template with
the names changed; `content/cards/pack-01/README.md` says so). Floor 1's additions from
the card pack are not in, and the world still ends when the first floor's boss dies.
Many of their creatures name `bold`, `cautious` or `guard-when-low`, and the first two are
written for a person with a sword (they close the distance, `bold` turns to its heaviest
technique when hurt, `cautious` looks for a parry before it guards); those creatures need
doctrines of their own before their floors are built.

**Balance of person against person is relational, not tuned for feel.** Armor is very
strong (a longsword wins 1.7% against mail), a sword does almost nothing to it, and a 20%
rate advantage wins 85% of duels. The authored numbers are in `content/rules/battle/`.

## What to look at first

1. `make run SEED=1`, then the history it writes: click anything underlined; open a fight
   from someone's life.
2. `make battle-dashboard`: who beats whom, and the technique budget.
3. `cargo run -q --release -p a2-battlelab -- narrate floor1-hill-wolf-party --seed 3
   --tier summary` (`--tier full --explain` for the evidence behind every sentence), then
   `narrate boss-floor1-veterans --seed 2 --cell 1`; `battlelab sweep <scenario>` for what
   happens over many seeds, and `battlelab explain <scenario> --seed N --event ID` for one
   blow's calculation.
4. [AUTHORING.md](AUTHORING.md): how to add a creature, a weapon, a status, a doctrine, a
   phrase or a story shape. Every example in it is compiled by a test.
5. `make battle-check` (`FULL=1` for the heavy suites) and the gates in BATTLE.md §10.

## Tempo wave one

Openings, surprise, first moves, distance and five ground readers are built.
The fight sheet shows the opening calculation, witnessed deeds, causal gauge
chips, authored notes, tide and private nerve pips. Cohesion is replaced by
tide and two upper morale rungs with explicit counterweights. Focused behavioral
checks pass; integrated duel and world calibration measurements are pending.

The morale fixture removes its leader at tick 50, with the recruits still standing.
The health check requires the scripted death and counts routs caused by it against an
identical company with a living leader. Across seeds 1..2000, those rates are 100.0%
and 0.3%, passing the unchanged 60% minimum and 25 percentage point gap. The former
tick 70 intervention could be skipped after an early win, or meet recruits whose
witnessed victories had already buffered the morale loss.

## Tempo and nerve waves two and three

Bonds, retained same-side fight history, switches and persistent cover are built.
Combat strain and relief are logged with armed crossing tests and their real
freezing, flight, berserk or disarm effects. Outcome ledgers and tests agree with
recording disabled. The bridge saves marks without retesting. Fight sheets draw
entering/after stress and per-step chips, and telling reads tide, reversals,
reactions and seven shapes. The switch-history matrix and focused positive/near-miss
storylet fixtures provide the local checks; integrated world calibration remains
pending.
