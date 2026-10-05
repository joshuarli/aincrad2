# Battle system review notes

Artifacts for the owner to look at, per milestone. Generated files live under
`runs/battle-review/<milestone>/` (gitignored); regenerate them with the commands
listed. Nothing here waits for feedback.

## Known gaps

What is not as the plan describes, with what it costs. Each has its entry in
`DEVIATIONS.md`.

- **Raids are small and unprepared.** World raids are two to six people, 72% of raiders
  go in already hurt, with one draught each. The boss is tuned to the raids worlds
  send, not to the fifteen to thirty-five the design describes, so raid roles and
  orders are engine vocabulary no world raid uses.
- **About one world in ten does not clear the floor** (36 of 40 at the last batch;
  the seeds that fail change with any content change). The plan asks for 14 of 20.
- **Plain aggression beats the defensive doctrines** in a duel between people: the
  dominant-strategy search still flags two doctrines. It matters most for the
  character sheet planned in `docs/ENRICHMENT.md`, which hands people different
  styles, and is that plan's first task.
- **Everyone on the first floor carries a sword.** The battle pack has sixteen weapon
  types; the world sells three swords. Closed by the same sheet.
- **Only warnings are shouted.** Call-outs, orders and taunts work and are tested, and
  no shipped doctrine uses them: a call-out spreads knowledge of a monster's technique
  through the world far faster than fighting does.
- **Made parts are exercised by tests, not by worlds.** Almost nothing on the first
  floor takes a whole limb, so in forty worlds nobody was fitted with one.
- **Gear dropped in a fight is never lost**, even when its owner ran.
- **Floors 2 to 10 are in the tree and not built**: they compile, fight and are
  narrated, and are neither calibrated nor properly written.
- **Nothing compares a browser build's hashes with native ones.** The WASI target is
  gone (owner's instruction); determinism is checked by two native processes, and the
  browser build is compiled but not run.
- Balance of person against person is relational, not tuned for feel: armor is very
  strong, a sword does almost nothing to mail, and a 20% rate advantage wins 85% of
  duels. All authored numbers in `content/rules/battle/`.

## What to look at first

1. `make battle-demo`, then `runs/battle-demo/index.html`: thirteen fights with what
   to look for in each.
2. `make mvp SEED=1`, then the history it writes: click anything underlined; open a
   fight from someone's life.
3. `make battle-dashboard`: who beats whom.
4. `docs/battle/AUTHORING.md`: how to add a creature, a weapon, a status, a storylet.

## Not built, and worth building

From the parking lot of the plan, in the order I would take them:

- Harvest conditions: drops that depend on which parts a fight broke or spared. The
  engine already knows; `docs/ENRICHMENT.md` §2.5 builds a materials system on it.
- A fighting style per person, chosen from who they are, once defense pays.
- Raid roles and orders used by world raids, once raids are large enough to need them.
- Ground and weather in a fight (the engine has zones; no floor-1 fight uses one).
- A drawn interface for a human in a fight; the protocol for it exists.

## M0. Kernel

- The loop exists end to end: KDL → battle pack → scenario → engine → digest.
- `battlelab run kernel-mirror-pair --seed 3` prints the raw typed log (no prose yet).
- `battlelab check` runs seven suites: content, dependencies, determinism,
  recorder-equivalence, order-independence, snapshot-resume, limits.
- Bench baseline: `docs/battle/BENCH.md`.
- Artifacts: `runs/battle-review/m0/` (sample logs, check and bench output).

## M1. Vertical-slice duel and first narrator

- Two humans now fight with anatomy (8 parts), three weapon families, twelve armor
  pieces, twelve wound kinds, guard, dodge, called shots, stamina debt, bleeding,
  fractures, severing, disarming and taking a weapon back up, collapse and death.
- The narrator tells any fight at three tiers. `battlelab narrate duel-mirror --seed 3
  --tier summary` reads: a blow cripples a torso, the fighter folds, is finished.
  `--explain` lists the phrase and evidence events behind every sentence.
- `battlelab explain <scenario> --seed N --event ID` prints a blow's calculation in
  pipeline order from the Trace: stats, margin and its named perturbation, location,
  each armor piece, the damage that got through, the wound and what it cost.
- Weapon identities from `duel-channel-matrix` (attacker win rate vs a longsword):
  unarmored sword 51% / spear 55% / hammer 44%; against mail 3% / 38% / 47%;
  against plate 2% / 30% / 36%. Swords are close to useless against armor: see
  "Known gaps" if that is not the intent.
- Artifacts in `runs/battle-review/m1/`: narrated duels (`*-full.txt`,
  `*-summary.txt`, `*.html`), a hammer against plate (`hammer-vs-plate-s4.html`),
  and the four duel sweeps as JSON. Regenerate with `battlelab narrate|html|sweep`.

## M2. Decision layer

- Fighters now decide from what they can perceive. An ordinary eye sees that a blow is
  coming but cannot time it; timing takes sharper perception or knowing the technique's
  signature, which is learned by watching it land a few times in the same fight.
- Three doctrines play differently from the same rules: bold only attacks; cautious
  blocks what it sees coming, answers with a quick riposte in the recovery, and leaves at
  30% vitality; opportunist watches, slips the blow and punishes. Blocking is paid for in
  breath and footing, so a guard beaten on long enough breaks.
- Retreat and potion thresholds are quantities a doctrine's rules act on, not built-in
  behavior; surrender is a rule conditioned on believing the other side takes prisoners,
  and a wrong belief is refused on the field.
- Narration from a participant names a sword skill ("Slant") only if that participant
  knows it; otherwise it is "a rapid diagonal cut".
- Balance note: opportunist beats bold 84% of the time. Bold has no answer to a timed
  dodge except that novices mistime it; feints arrive with knowledge warfare.
- Artifacts in `runs/battle-review/m2/`: the doctrine matrix sweep and three narrated
  doctrine duels (bold vs cautious, bold vs opportunist, cautious vs opportunist).

## M3. Party combat

- Fights now have a line: bands, a front rank that stops whoever advances into it,
  engagements, careful and careless withdrawal, opportunity reactions, parry and the
  answering cut, protecting a companion, stabilizing and rousing the fallen.
- Morale is a gauge. Wounds alone never break anyone; losing companions does, harder as
  cohesion thins, and hardest when the leader falls. A leader who is alive steadies the
  rest and can rally them. A broken fighter can only try to leave.
- Wolves fight as a pack (all on the weakest, break off when hurt) and kobolds as a line.
  A level-appropriate pack is a real fight: the party wins about 78% and loses 18% of
  its members per fight, most of them run down after the party breaks.
- Summaries of party fights stay within twelve sentences and still tell every death,
  severing, rout and rescue (`runs/battle-review/m3/wolves-s2-summary.txt`).
- Shallow wounds now clot; before that, winners routinely bled to death from scratches.
- Artifacts in `runs/battle-review/m3/`: five sweeps, three narrated wolf fights and
  a leader-death fight (text and HTML).

## M4. Skill vocabulary and battle storylets

- Statuses are the one attachment for everything lasting: stacking, duration, modifiers,
  periodic harm, triggers, control with resistance and immunity afterwards. Gauges hold
  statuses at thresholds (winded, reeling, flowing, berserk). Items are abilities: a
  draught is slow and wasted if the drinker is struck, a bandage treats and never heals.
- Four sword skills, two spells and a summon (test layer), seven consumables, coatings,
  a sidearm draw, thrown area items, and a small environment reaction table.
- The Cardinal linter rejects trigger and derived-stat cycles, abilities nobody can use or
  afford, statuses with no way on or off, abilities without an intent, and reports
  effect-budget outliers.
- Battle storylets are a new engine in `a2-battle-text` with the world's surface syntax:
  an anchor event, up to four roles cast from the anchor and the two sides, requirements,
  and temporal predicates over the log. Thirteen ship for the ten story shapes
  (first blood, two kinds of rescue, last stand, disarm, comeback, telegraph punished,
  friendly fire, two rout cascades, two ironic reversals, near miss). They read the
  finished log and cannot change a fight (tested by re-running it).
- `battlelab coverage <scenario>` shows which event kinds reached prose, what told them,
  and which storylets never fired; `battlelab narrate --explain` names the storylet or
  phrase and the evidence behind every sentence.
- Summaries now end the middle of a long fight with one sentence counting the blows that
  left a mark but had no room of their own, with those blows as its evidence. Without it
  a twelve-sentence summary accounted for about 69% of weighty events; with it, 93%.
- Known gaps: `rescue-interposed`, `friendly-fire` and (nearly) `telegraph-punished` do
  not fire in the four corpus scenarios, because none of them has interception next to
  an area attack or frequent interruption; their fixtures cover them. Some strike
  phrases add manner ("turned the wrist", "got in close") that no event records.
- Artifacts in `runs/battle-review/m4/`: two wolf-fight summaries, a leader-death
  summary, an explained full-tier duel, coverage reports for the duel and the wolves,
  and one HTML sheet.

## B1. Bridge v1 (encounters)

- Every encounter in the world is now a fight in the battle engine. One module,
  `sim::bridge`, turns people, monsters and gear into a `Setup` and reads the `Outcome`
  back: hit points by the share vitality moved, deaths, draughts drunk, weapon wear, new
  wounds, stress, kills, and what people did to each other. The boss fight alone keeps
  the old exchange loop, in `sim::legacy_boss`.
- People now carry things between fights: injuries that mend by the day or never,
  stress, and what their weapon family has taught them. A carried injury is brought
  into every later fight and the fight's log says so.
- The world lands close to the old resolver without being told to: 20 of 20 clears,
  median clear on day 17.0 (17.5 before), 14.6 deaths a run (19.2 before), and death
  rates by level band within about a factor of 1.5 of the old ones. Per death there are
  1.8 permanent injuries and 12 serious ones that mend.
- What calibration turned up, each a real fault and not a number:
  wounds carried between fights reopened and bled in every later fight; monsters nobody
  had hurt all chose the lowest-numbered party member, who then left every raid;
  groups of kobolds made the labyrinth impassable to anyone alone, which stalled worlds;
  and flight was free whatever the difference in level.
- Floor 1 has twelve monsters on four body plans (the boar's, the wolf's, a plant, a
  wasp) and the kobold family, three swords, three coats and the draught, in
  `content/floors/1/`. Each monster has a telegraphed heavy attack aimed at a
  limb. Someone with the searching skill reads it in time to step out of it, which is
  what that skill now does in a fight.
- A kept fight is stored as what went into it (a few hundred bytes a combatant) and
  resolved again when read; the report's fight sheet is the narrator's three tiers with
  each blow's calculation from the trace. Per-player memory fell (52 KB against 59 KB).
- Fights taken from real runs are told within the same quality bounds as the
  scenarios (`kept_fights_from_real_runs_are_narrated_within_the_quality_bounds`).
  Getting there added: one beat for everything a combatant brought in hurt, venom told
  once, failed escapes counted in the summary, a sentence never said twice.
- Known gaps: the bridge passes no knowledge into a fight yet; armor does not wear
  between fights; agents do not yet act on being hurt (they hunt with a lost finger as
  before, and nothing treats a fracture); nearly all deaths are still at one zone;
  the release-profile slowest run is 4.7 s against a 5 s limit, so later milestones
  have little room before fights need to get cheaper.
- Artifacts in `runs/battle-review/b1/`: `sweep-floor1.txt` (every monster, alone and
  in a pair, against levels three under to three over), `batch-1-20.txt`,
  `kept-fights-s1.txt` (the twelve kept fights of seed 1, told) and `history-s1.html`
  (the full report with fight sheets).

## M5. Knowledge warfare

- What a fighter knows now decides fights with the same body and the same throw. Someone
  who has watched a cast three times breaks its first use every time; a novice never
  does, and becomes that veteran by the fourth cast of the same fight. A party told a
  shelled creature is weak to a point spends its first 3.7 shards on the shell, takes
  1.77 times as long over the first kill, sees for itself, and is within 18% of a
  rightly briefed party on the second. A cut repeated five times is slipped 40% of the
  time by the fifth against never on the first.
- The mechanism is one thing: how specifically a blow is read. Perception, knowing a
  technique's look and having watched the same opponent do it before all add to the same
  reading, against the same thresholds. A feint is an ordinary ability that shows a
  skill's first sign and lands before the skill would; it catches whoever sets a guard
  on that sign and nobody who waits to time the blow.
- Facts can contradict (`resists` and `weak-to`). Becoming sure of one by sight discards
  the other when it was only told, and the log says what was overturned. That is what
  lets the narrator tell a correction from a discovery.
- The world side: one fact kind, `monster-technique`. What a fight left someone sure of
  becomes a belief, and the belief goes into their next fight with that kind as a
  briefing (seen, told, or rumor by how they came by it). It can be told and sold like
  any other fact.
- A finding worth knowing about the world, not the battle: with that fact at an
  ordinary news value two of twenty worlds stopped clearing the floor. People relearn
  it daily, so it was always fresh, and freshness times news value decides what is
  remembered and passed on; word of raid meetings lost. It ships as low-priority shop
  talk. The sensitivity is in belief retention and topic ranking, which any future
  frequently relearned fact will meet again.
- Five storylets for the four shapes, each with fixtures and each seen firing in real
  fights: `tell-recognized` (replaces the plainer `telegraph-punished` for the same
  moment), `wrong-briefing` and `wrong-briefing-disaster`, `pattern-exploited`,
  `conditioned-counter`.
- Known gaps: nothing on Floor 1 feints, and no shipped player doctrine answers a
  skill's first sign early, so conditioning is real in the engine and the test layer
  and waits for the boss for its first use in the world. Resistances learned in a
  fight do not leave it (no Floor 1 creature has a hide that teaches one). The briefing
  a fighter gets is one confidence for all of a monster kind's techniques.
- Artifacts in `runs/battle-review/m5/`: `recognition.txt`, `wrong-briefing.txt`,
  `conditioning-and-feint.txt` (narrated fights), `storylet-coverage.txt`, `check.txt`,
  `batch-1-20.txt`. Regenerate the narrated ones with `battlelab narrate <scenario>
  --seed <n> --cell <n>`.

## M6. Persistence and consequences

- A body now has an afterlife between fights. A broken bone that nobody sets takes
  twice its days; set, its days run from the setting. A rest taken in bed brings
  mending forward and settles the nerves. Nerve that has not settled makes a person
  break off sooner. Armor wears by what fights take from it and protects until it has
  nothing left; a mending leaves a piece as whole as the smith is practiced, and the
  piece remembers whose work it was. All of it is three verbs every controller shares
  (`treat`, `rest-to-heal`, `craft-prosthetic`) and numbers in the bridge block.
- A made part is real in the engine: it stands for the lost limb and what hung from
  it, gives back only what it was built for (an iron hand closes at three fifths of a
  hand's grip), has no flesh to wound and can be knocked off. It is real in the world
  too, as an item with a maker. Floor 1 almost never takes a limb (two in forty
  worlds, neither fitted before the run ended), so worlds do not show one yet.
- Speech acts are ordinary abilities chosen by doctrine: rally, taunt, warning,
  call-out, order. On Floor 1 only the warning is in use; the others changed the
  balance or had nothing to act on and wait in the test layer.
- Tellings recall the past and can be checked. Before the ending, a telling may say
  one thing the world knew of the fight's principal: who was beside them, whose work
  was in their hand, what they carried in. Each such sentence carries what it cites,
  and a batch fails if any citation is not in the dossier. 87% of kept-fight summaries
  recall something; most often a wound not yet mended.
- Story shapes found in kept fights enter the lives of the people in them, in the
  narrator's own sentence, where fights are read. Nothing is written back into the
  simulation: narration content never changes the world hash.
- Loot still goes by turn, but a blade or coat that falls remembers who did most to
  win it, and when that is not who took it, they remember that too.
- The open problem is not in the battle system. About one seeded world in sixty has an
  organizer calling a raid for a year that nobody joins. It happens at the same rate
  with every new behavior switched off, but it now sits in the 1..20 acceptance set
  (seed 7), and a world that runs 365 days fails the batch's memory and speed gates by
  itself. Two things this milestone did add to it were found and removed (armor
  repairs redirecting a company; a leader tending themself mid-company). The milestone
  is marked PARTIAL for that reason alone.
- Artifacts in `runs/battle-review/m6/`: `batch-1-40.txt`, `stall-rates.txt`.

## M7. Boss and raid layer

- The lord of the first floor is fought by the same engine as a boar. An attempt is a
  kept fight like any other and is read back and told the same way; the old exchange
  loop, its record types and its sheet are gone.
- What he is, in content: a body with a tail that acts on its own clock; three phases
  that begin as his life falls (axe, then holding back behind his guard with a sentinel
  for every three raiders, then the long blade and no caution); a tail that can be
  broken, which ends its sweeps and yields a spine nothing else drops; and the old
  story of a talwar, whose techniques start exactly like the long blade's and land at
  a different moment.
- What knowing does: the pair the boss is measured against clears him 61% of the time
  told the truth, 19% told the old story and 9% told nothing. A wrong story is worse
  than none because people act on it.
- What changed in the world around him, and why it is in this milestone: with a boss
  that takes about two attempts instead of one, worlds stopped clearing (2 of 20) for
  reasons that were never his. Raids were called six hours ahead and attended by their
  organizer; members left on the road for any better errand; and he was whole again an
  hour after every attempt. Raids are now called two days ahead, having mustered is an
  obligation while the raid is going to the door, and he keeps his wounds for a week.
  Seeds 1..40 clear 39 of 40, as before the boss moved.
- In those worlds first attempts win about one time in five and later ones about
  seven in ten. Attempts are made by two people 65% of the time.
- To look at: `runs/battle-review/m7/boss-summary.txt` and `boss-full.txt` (three
  veterans, the sentinel, the long blade, a hand lost to it, and the last blow),
  `world-calibration.txt` (every batch behind the numbers above),
  `boss-floor1.json` and `boss-floor1-veterans.json` (the sweeps). Regenerate with
  `battlelab narrate boss-floor1-veterans --seed 2 --cell 1 --tier summary|full` and
  `battlelab sweep boss-floor1 --json`.
- Known gaps: world raids are still small (the design's target for the clearing raid is
  15 to 35 people; worlds send 2 to 6), so raid roles and orders are engine vocabulary
  that no world raid uses. Raiders go in as they are: 72% of those who stepped through
  the door in one batch carried an injury, with one draught each and gear at 79% of
  its integrity at the median. Nobody prepares for the boss as for something different
  from a hunt. One world in forty never gets a raid to the door at all (seed 11: nine
  raids formed, none arrived). The boss's lines in the calculation view still name him
  by his species key.

## Content: one tree, cards, the ten-floor pack

- All content is one tree, `content/`: `rules/` (what belongs to no floor),
  `arsenal/` (a file per weapon type), `floors/<n>/` (a floor's places, gear, quests,
  boss and a bestiary entry per creature). A bestiary entry holds the creature's
  world side, its fighting side and its words together; read
  `content/floors/1/bestiary/wolves.kdl` to see the shape.
- Large packs arrive as content cards. `docs/content/PACK-PROMPT.md` is the request
  (regenerated from what exists), `a2-cardinal check-cards` says what is wrong with
  what comes back, `a2-cardinal import-cards` writes it into the tree.
- Card pack 01 is in: sixteen weapon types with their techniques are built now;
  floors 2 to 10 are in the tree and not built. `content/cards/pack-01/README.md`
  says plainly what state it is in: it compiles, fights and is narrated; its
  creatures are not calibrated and most of its writing is one template with the
  names changed.
- To look at: `docs/battle/AUTHORING.md` (every example in it is compiled by a test);
  `battlelab narrate` on a scenario of your own against a tree with more floors
  enabled (copy `content/`, list the floors in `pack.kdl`, pass `--content` and
  `--text`).
- Known gaps: floors 2 to 10 need tuning and real writing before `pack.kdl` lists
  them; the pack's additions to floor 1 are not in; the world still ends when the
  first floor's boss dies.

## M8. Industrialize

- `make battle-dashboard` writes `runs/battle-review/dashboard.html`: every practised
  weapon against every other, bare and in mail, and every doctrine against every
  other, with what each pairing costs on each cell.
- What it shows today: no weapon is dominant (best about 70% of its fights, worst
  about 37%; halberd and staff are the weak ones, the rapier holds its own). Among
  doctrines, plain aggression with skills beats everything, the players' own doctrine
  included (81%). Defense does not yet pay for itself in a duel between people; that
  is recorded as a deviation and not tuned, because the numbers that would fix it are
  the ones the whole first floor is calibrated on.
- The narration-quality suite also bounds echoing, verb variety and summary length.
- `make battle-demo` writes `runs/battle-demo/index.html`: thirteen fights chosen for
  what happens in them, each with what to look for, its headline and summary, and a
  page with the blow by blow and the calculations. Start here to see what the
  engine and the narrator do.
- Floor 1's monsters no longer repeat each other: the burrower and the flowering
  nepent have their own bodies, the hill wolves hunt as a pack, and each kobold rank
  fights its own way. Kobolds with mauls now use their slow swing; they never had.
- The history report opens everything in stacked dialogs, a fight in a wide one headed
  by who went in with what and came out with what, and every term of the game has an
  explanation built from the packs (hover or click any underlined word).
- Known gaps: every weapon a person can own on the first floor is still a sword (the
  character sheet in `docs/ENRICHMENT.md` is what gives people different weapons);
  plain aggression still beats the defensive doctrines in a duel.

## M9. Human interface

- A fight can be played by hand through the same protocol as everything else. Whoever
  sets their policy to fight by hand is asked at each of their decisions: the
  observation carries a `battle` request (their own state exactly, everyone else as
  they perceive them, the blows they can read, and what they may do, all by name), and
  the answer is a turn whose action is `battle-move`. Habit remains the default for
  every controller, so nobody is asked who did not ask to be.
- The world never holds a half-run battle. The ending episode is tried on a copy; a
  fight that needs a choice discards the copy and asks; each answer re-resolves the
  episode's fights with the choices so far. Mid-fight snapshots are ordinary snapshots
  and the input log is still a list of turns, which alone reproduce the world hash.
- A kept fight stores the choices made in it, so a fight a human played is read back
  and told exactly as it was played.
- The engine does not know who decides. It is handed one `Deciders` per fight; a test
  fails if its sources ever name a kind of controller.
- To try it: `worldlab play --player 0`, then
  `set-policy {"potion_below":400,"retreat_below":300,"tavern_talk":1,"share":"open","fights":"by-hand"}`,
  travel to a field, `hunt 1`, and answer each request with `battle-move <option>`.
- Known gaps: the request shows hurt parts and health bands but not armor or weapons
  seen on others; a by-hand member of a heuristic leader's party is asked like anyone
  else, which pauses the whole world for them (it is lockstep, as all decisions are).
