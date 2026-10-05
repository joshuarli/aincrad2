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
  `trace-diff`, `bench`, `tournament`, `check`. The history report (`make mvp`) shows fights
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
- Doctrines (`duel-doctrine-matrix`): cautious flees in 61.7% of its fights and bold in
  none; bold dies in 38.9% and cautious in 5.4%. Bold beats cautious 91.8% and is beaten
  by opportunist (42.6% against 59.3%); opportunist beats cautious 60.0%.

*Parties:* a front-liner cuts the damage reaching the rear-rank ally by 56.1%; flights get
away in 94.8%, 89.2%, 84.9%, 80.4% of attempts against 1 to 4 pursuers; after the leader
falls someone routs in 100% of fights, with the leader standing in 0%; a level-appropriate
wolf pack (`party-3v3-wolves`) loses to the party 20.0% of the time and costs 14.7% of its
members per fight.

*Knowing:* first cast broken by a veteran in 100.0% of fights and by a novice in 0.0%; a
party told the wrong weakness takes 149 ticks to its first kill against 81 told true (3.6
shards a fight wasted on the shell) and 111 against 98 on the second; one cut repeated is
slipped 0.0%, 47.0%, 43.9%, 42.7%, 39.7% by use; 65.7% of 190 feints catch a watcher
taught to answer the first sign and none of 334 catch one who waits.

*The lord* (`check --only boss-clears`, `boss-tail`; `battlelab sweep boss-floor1-veterans`):
the reference pair (two of the eighth level, one draught each) clears him 60.5% told the
truth, 18.7% told the old story, 9.2% told nothing, and one alone 0.0%. What worlds
usually send (the eleventh level, starting blades, told nothing) clears 47.0% as two and
78.3% as three. A company told to take the tail breaks it in 181 of 200 fights, after 401
tail sweeps and before none.

*Narration* (`check --only narration-quality`): summaries cover 948‰ of weighty events,
32 beat kinds appear, 82‰ of five-word runs echo an earlier sentence of the same fight
(allowed 150‰), 105 of the pack's 182 blow verbs are reached, summaries average 10.5
sentences, and 12 of 23 storylets fire in the corpus (all have fixtures).

*Weapons and doctrines* (`battlelab tournament`, 300 fights a pairing; `make
battle-dashboard` for the page): among thirteen plain weapons nothing wins 70% against 80%
of the field, bare (hand-axe 64.8% best, halberd 26.6% worst) or in mail (mace 65.1% best,
halberd 26.1% worst; the staff and the halberd are the weak ones). Among doctrines with a
longsword `skilled` wins 83.8%, `duelist` 79.0%, `adventurer` 56.2%, `swing` 50.7%, `bold`
50.5%, `opportunist` 43.2%, `honorable` 23.5%, `cautious` 12.7%, and the tournament exits
nonzero because `skilled` wins 70% or more against all seven others and `duelist` against
six (see the gaps).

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

**Plain aggression beats the defensive doctrines in a duel between people.**
`battlelab tournament` flags two doctrines (`skilled`, `duelist`); defense is worth less
than the tempo it costs when the other fighter simply keeps cutting. It was not tuned
because what defense returns is set by numbers (the `dodging` status, `riposte`,
`read-evasion` in `content/rules/battle/`) that every world fight depends on, the lord's
calibration included, so changing them is a recalibration of Floor 1, not a content tweak.
It matters most for the character sheet planned in [../ENRICHMENT.md](../ENRICHMENT.md),
which hands people different fighting styles. To close it, raise what defense returns
until `duelist` holds its own against `skilled`, then re-run `check` (`boss-clears` and
the floor scenarios), `battlelab tournament` and a ten-seed world batch.

**Everyone on Floor 1 carries a sword.** The battle pack has sixteen weapon types and
measures them against each other, but every weapon a person can buy or win on the floor is
a sword. Which weapon a person carries has to come from the person (an aptitude, a
preference kept when they buy), and the world has none; adding weapons to the smith's
shelf would send everyone to the cheapest. The character sheet in ENRICHMENT.md gives each
person a weapon type and the world's weapons their types.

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

**Gear dropped in a fight is never lost**, even when its owner ran: it stays the owner's.
Closing it means transferring dropped gear (`Carryover::dropped`) to the location on a
flight, and with it the repair-and-replacement economy that armor wear began.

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

**Only warnings are shouted.** The `adventurer` doctrine warns a companion of a blow it
can time. No shipped doctrine calls out, orders or taunts; the test layer and
`party-voices` exercise them. In three-adventurer fights a call-out left win, death and
flight rates unchanged but moved vitality lost by +19% against hill wolves and -15%
against wasps and kobolds, and a listener who then watches the technique once is nearly
as sure as a veteran, which would spread `monster-technique` through the world far faster
than fighting does. Orders weigh only in the utility fallback, and every shipped party
doctrine picks its attacks by rule. To close it, add a `call-out` rule to `adventurer` and
recalibrate with a world batch; give leaders an `order` rule once a party doctrine weighs
orders in its attack rules.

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

**The world pack keeps two dead fields.** A boss phase's `attack` and `targets` in
`content/floors/1/boss.kdl` are read by nothing in a fight (`hp` still sets where phases
begin and how much of the lord is left between attempts). They can be deleted when
nothing reports them.

**Floors 2 to 10 are in the tree and not built.** They compile, fight and are narrated,
and are neither calibrated nor properly written (most of the writing is one template with
the names changed; `content/cards/pack-01/README.md` says so). Floor 1's additions from
the card pack are not in, and the world still ends when the first floor's boss dies.

**Balance of person against person is relational, not tuned for feel.** Armor is very
strong (a longsword wins 1.7% against mail), a sword does almost nothing to it, and a 20%
rate advantage wins 85% of duels. The authored numbers are in `content/rules/battle/`.

## What to look at first

1. `make mvp SEED=1`, then the history it writes: click anything underlined; open a fight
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
