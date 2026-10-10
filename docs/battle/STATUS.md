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
  chronicler's or a participant's viewpoint, from the event log alone. Storylets
  recognize story shapes (first blood, rescues, last stands, disarms, comebacks,
  tells recognized, wrong briefings, rout cascades, ironic reversals, and the lord's
  turns). `battlelab narrate --explain` names the phrase and evidence behind every
  sentence, `explain` prints a blow's calculation from the trace, and a telling can recall
  one thing known of the principal from before the fight, checked against the dossier.
  A telling is short (about 25 lines for a party against three, 35 for a floor's lord,
  a handful for a hunt): damage and nerve are in the ledger beside each sentence, and
  prose tells a deed the others saw only where it decided something. `battlelab measure`
  reports lines, sentence shapes, nerve chatter and what the lint finds.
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
  coats and the lord of Floor 1 are built. All ten floors are built. Upper-floor balance qualification remains pending.
  `a2-cardinal` lints every battle pack and checks that every world monster, weapon,
  armor and potion has one battle counterpart.
- **Tools** (`battlelab`): `run`, `sweep`, `narrate`, `coverage`, `explain`, `html`,
  `trace-diff`, `bench`, `tournament`, `check`, `audit`. The history report (`make run`) shows fights
  in stacked dialogs with an explanation of every term built from the packs.

## Published reference measurements

These release measurements predate the battle-completion changes. Each names its
original reproduction command; the suites are described in BATTLE.md §10. Current
candidate qualification is tracked in the completion status below.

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

*The lord* (`battlelab sweep boss-floor1`; `check --only boss-tail`;
`battlelab sweep boss-floor1-veterans`; historical measurements):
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

## Reconciled gaps

Source review on the battle-completion branch keeps the earlier measurements above as
history. Static conversion and fixture presence do not establish current world use or
balance. The qualification record retains the outstanding execution evidence.

| Earlier entry | Current disposition | Current mechanism or evidence still required |
|---|---|---|
| Guard, aim and closing-distance knacks lack ordinary world use | Still open in qualification | All techniques and style bindings exist; record actual uses in the joint battle matrix and world census before changing style rules. |
| Style pairing rhythm and defensive parry price cliffs | Historical measurement; current qualification open | Preserve the old tables above. Judge current preparation, weapons, armor and doctrine jointly; no new price or style redesign follows from old rates alone. |
| Everyone fights as adventurer | Fixed wiring; use remains to measure | `Links::styles` and `World::fighting_style` choose authored doctrines from each player's actual traits and proficiency. Current world fight counts determine diversity. |
| Everyone carries a sword | Fixed wiring; use remains to measure | World weapon types, starting kits, aptitude and carried family feed ordinary battle setups. Record families actually used in fights. |
| Raids have no orders, preparation or voices | Fixed wiring; use remains to measure | Squad and company command authority, retreat/focus orders, briefings, supplies and speech enter ordinary fights. Qualify issued and acted-on commands, not only sheet fields. |
| About one world in ten does not clear | Historical measurement | The forty-world Floor 1 result predates the current built ten-floor pack. Current screening uses the roadmap's 200-player, three-floor stage and recorded seeds. |
| Dropped gear returns after retreat | Fixed mechanism; round-trip qualification pending | Ground location, dropped ownership receipts, held/stowed mount and visor state now travel through the world bridge. Focused persistence results and final frozen gate remain in the qualification record. |
| Prosthetics are rarely exercised and injuries per death are low | Historical measurement; current qualification open | Runtime care, prosthetic replacement and injury retention exist. Recheck organ loss, care dimensions and recovery in real world fights before quoting a new distribution. |
| Party voices are absent | Fixed mechanism | Native warning, rally, switch, command and cover speech is shipped. Their current use and participant telling remain part of the exercise. |
| Feints and conditioning never occur | Fixed wiring; use remains to measure | Shipped doctrine rules include feint and expects predicates. Current use requires observed fight counters; declarations alone do not establish it. |
| Fight knowledge leaves as one fact | Still open outside anatomical conversion | Current phase witness and report ledgers prevent phantom knowledge; broader resistance/technique-learning export is a separate knowledge contract. |
| Loot uses rotation | Outside this anatomical campaign | The existing social loot rule remains explicit; target-specific boss death attribution and detached-instance extraction are reviewed separately. |
| Fists originate from the torso after hand loss | Corrected source; production before/after case passes | The frozen baseline lands four Punch impacts in 80 ticks after both hands are lost; current production lands none and retains both losses. Fist mounts demand the exact free functional hand. Gel attacks use a finite handless pseudopod; local-grip isolation and final frozen tests remain in the acceptance ledger. |
| Narration makes unsupported claims | Compiler and content conversion; qualification ongoing | Typed mechanical claims, actual-contact terms and source facts constrain functional prose. Perspective and recorded narration acceptance are required before closing the whole row. |
| Floors 2–10 are not built or reviewed | Fixed build/review claim; balance remains open | All ten floors are built. The named semantic review artifact covers their actual abilities, natural grants, bodies, species, wounds, statuses and boss phases; their joint balance is still a qualification task. |
| PvP balance is relational rather than tuned for feel | Outside this anatomical campaign | Historical armor and rate results are retained. A product balance redesign needs its own measured justification. |

`battlelab audit --check` validates the checked-in semantic review against current named
mechanical contracts and exact evidence/fixture references. It rejects missing fields,
missing mechanisms, stale digests and impossible references. It does not execute those
fixtures or claim world qualification from a row count.

Current focused native engine evidence passes 77 of 77 tests, including 38 physics
cases for exact sources, local control and modifiers, delivery, restricted contact,
privacy and retained admission. The transcript is
`.work/battle-completion/native-current-all-frozen.log`. This evidence covers that native
artifact; production matrix and world qualification remain separate gates.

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
