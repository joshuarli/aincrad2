# Roadmap

## Current execution order

The owner's executive order on 2026-10-09 stops campaign expansion for now.
First finish and commit the current work, then simplify the supported numeric
domain, KDL integer handling and a few confirmed semantic boundaries in Rust
before a Goose port. Preserve exact supported game behavior and leave a tested
reference revision. The campaign qualification sequence below remains unfinished.

The owner's order on 2026-10-07 is [performance, balance, then campaigns and frontier](perf/PERFORMANCE-SEQUENCE.md).
The owner accepts the performance work after the requested mimalloc integration
and focused verification. The current balance sequence is incremental:

1. Integrate waves two and three and the authoritative daily fame history.
2. Make three floors at 200 players solid, with Guilds as the main source of
   cooperative strength against bosses. Verify membership and consent, supplies,
   standards, command authority, shared fights and their recorded consequences;
   then judge autonomous guild formation and boss progress across seeds.
3. Qualify five floors at 500 players: at least 18 of 20 fresh seeds clear Floor 5
   within 90 days. Freeze the candidate before qualification and use shipped
   content without easing overlays.
4. Qualify ten floors at 1,000 players: at least 18 of 20 fresh seeds clear Floor 10
   within 180 days, after the earlier stages pass. A clear must retain a functioning
   society and a viable surviving front; solo boss wins do not prove guild strength.

On 2026-10-08 the owner chooses a macro pacing change before further individual
agent tuning: halve the actual authored dungeon routes across all ten shipped
floors. Floor 1 has two tiers (down from four); Floors 2–10 have three levels each
(down from six). The owner subsequently authorizes harder, scarier bosses: floor bosses ask for
a company of at least three and receive calibrated combat threat increases. Level
asks, rewards and field boss entry bars retain their existing values. The focused
[difficulty record](tuning/boss-party-budget-20261008.md) preserves the counterfactual
and prepared-party evidence. This is a candidate for the current 200-player,
three-floor stage, judged first with paired three-seed runs, then eight paired
seeds for screening; twenty fresh seeds remain the final qualification. A shorter
route is not evidence of cooperative boss fights or of a qualified clear rate.

The owner subsequently asks for a steeper combat curve from Floor 4 through
Floor 10, while retaining roughly the current difficulty of Floors 1–3. Later
floor content values are provisional. Tune actual battle endurance, attacks,
equipment and supplies together, then screen prepared companies and judge
autonomous world runs. Higher floor numbers and larger persistent world HP
alone do not establish a harder fight. The curve must give guild preparation
and coordination meaningful consequences within the existing shared rules.

The same owner request halves authored travel durations, rounding positive minutes
up, and halves labyrinth exploration from 120 to 60 minutes. Field exploration
remains 120 minutes. [The pacing record](tuning/faster-travel-explore-20261008.md)
records the content format change and the shared resolver and planning estimates.
Screen the combined harder-boss and faster-pacing candidate against the previous
half-length dungeon content with one executable and paired seeds before widening.

On 2026-10-08 the owner additionally asks for nearby boss rooms and varied floor
graphs. All ten floors now have distinct outdoor circuits, hubs and branches,
with shorter town-to-boss approaches and the existing field gates and ordered
dungeon tiers preserved. [The layout record](tuning/compact-varied-floor-layouts-20261008.md)
measures paths, documents the full adjacency maps and verifies that every field
gate still cuts off its dungeon. Freeze and judge this content with the combined
200-player, three-floor candidate before wider qualification.

The earlier 1,000-player early-clear deadlines below remain diagnostic history;
they are not the current acceptance gate. Economy and role-distribution work
continues alongside guild calibration. Use focused verification while iterating;
run `make ci` and clean its failures only after the balance target and waves two
and three are complete. Determinism and shared transaction rules remain hard
invariants. `make run` defaults to 90 days and accepts
`PLAYERS=200 FLOORS=3 DAYS=n`.


## Story: recognising what happened

**Prototype note.** A partial `a2-story` runtime, Cardinal reader and Worldlab
integration are being built ahead of this slot to test the design. They do not
complete S0 or S2, and the campaign order and exit gates below still apply.

**Why third.** Enrichment adds dozens of things a person can do, and the chronicle
still cannot say what the second actor of an event is, or what caused most events.
The frontier's roles, guild histories and story shapes all need that said, and so
does a journal a person plays from.

**What.** [STORY.md](STORY.md), milestones S0 to S3: a schema on every chronicle
kind (named roles, typed fields) with every recorded event checked against it; an
audit and repair of what the chronicle records as each event's cause; story shapes
written in content as patterns over typed events, in a runtime crate the simulation
does not depend on, with `explain` and `why-not`; the six existing detectors
migrated and their Rust deleted; then enrichment's eight story shapes and its
epithets authored without new Rust. Offer storylets are not touched.

**Order.** It follows enrichment and the frontier's three floors (D65). Its first milestone, S0
(schemas and causes), comes before the browser game, planned separately, whose
journal needs named roles. S1 to S3 come before the frontier, which authors its own
eight shapes in the language as it builds what they recognise.

**Exit.** The plan's own: no kind without a schema and none that nothing records;
one definition of cause, used by `why`, biographies and patterns; the migrated
detectors recognise the same casts; a new story shape is a content change with a
fixture and no Rust; behaviour metrics unchanged throughout.

## Balance tooling and canonical calibration

**Why here.** Waves two and three are where the campaigns start to read each other.
Built now, they would be coupled onto a world whose people are held in the Town of
Beginnings, whose ready fighters do not reach the boss and whose front dies on the
second floor, and every coupling would be tuned twice. So the three floors are made to work first, at the canonical 1,000
players, and the waves are then built on a society that functions.

**The aim is harmony, not ease.** A clear is the last step of a chain: people leave
town, train without dying, turn earnings into gear, learn the way, find each other,
muster, win, and are still alive and willing for the next floor. The targets below are
met by repairing the weakest link of that chain, not by lowering what the boss asks.
Three rules hold that line:

- **A difficulty budget.** The battlelab bands for a reference party are frozen
  when this campaign starts: the `floor1-*` scenarios as they stand, and reference
  scenarios for floors 2 and 3 once written. A change that moves one is a
  difficulty change, is listed as such, and needs battlelab evidence that a prepared
  party of the size and level the boss asks for was outside its band. It is the last
  kind of change tried.
- **Every adopted change is classed**: mechanical fix, knowledge and coordination,
  economy, pacing content, or difficulty. The record of a stage shows how much of its
  gain each class bought. A stage passed mostly on difficulty has not passed.
- **Every subsystem earns its place.** With a subsystem ablated, the world must clear
  later, less reliably or at a higher cost in lives. A subsystem whose removal changes
  nothing, or helps, is a finding to act on before the stage closes.

[TUNING.md](TUNING.md) is the operating guide and [TUNING-DESIGN.md](TUNING-DESIGN.md)
defines metric semantics, health reports and experiment matrices. Health reports and
bounded matrices are implemented; connected investigation and interaction analysis
remain planned. All evidence recorded so far is from 200 players and judges nothing
here.

**Stages.** One campaign whose day cap rises. Each stage has one outcome gate and one
question. The shipped pack is used throughout, with no easing overlay and the stall
rule on. A shorter cap is a prefix of a longer run on the same seed and pack, so every
later batch re-checks the earlier gates and a stage cannot pass by breaking the one
before it.

| Stage | Day cap | Outcome gate | What it has to show |
|---|---:|---|---|
| **B0** Markers | 30 | none | Every gate marker in [BALANCE-MARKERS.md](BALANCE-MARKERS.md) printed by `worldlab health` from saved runs |
| **B1** First floor | 7 | Floor 1 clears in about 90% of seeds | People leave town, and those who are ready find the boss and each other |
| **B2** Second floor | 14 | Floor 2 clears in about 75% of seeds | The front survives its own win, crosses, and learns a new floor without starting again |
| **B3** Third floor | 30 | Floor 3 clears in about 90% of seeds | The economy and the supply of new frontliners keep pace over a month |
| **B4** Confirmation | 180 | Floor 3 clears by day 30 in about 90% of seeds never used for tuning | The frozen candidate holds; the worlds that miss day 30 are still advancing, not stalled |

Three seeds smoke-test a change and judge nothing; eight paired seeds screen it; a
stage gate is read on twenty (eighteen for 90%, fifteen for 75%), reported with its
interval; B4 uses twenty fresh ones. On 2026-10-07 the owner explicitly allowed
reliable clears to unblock feature waves while economy and role-distribution
calibration continues alongside them. The earlier median and seed-frequency
marker requirements remain calibration targets, rather than wave prerequisites.
Unobserved and missed markers remain reported honestly.

**A sound clear** is one where the raid met the boss's authored asks, the front that
remains the day after still meets the next boss's roster ask with people fit to fight,
no mechanical failure is open in that run, and the same thing happens across the seed
set. One lucky raid that spends the front is a failed clear that happened to win.

**The markers.** [BALANCE-MARKERS.md](BALANCE-MARKERS.md) says what a working world
of 1,000 looks like, as numbers: twenty tables read on days 7, 14 and 30 and at each
clear, with a coverage index that gives every subsystem at least one. They are the
owner's intent, set by judgement before measurement, and changed only by a decision
written into the stage record. Twenty-eight are **gate markers**, which a stage must
meet; the rest are **watch markers**, printed with them, whose misses are looked into
and answered but block nothing. How the players organise a raid is not marked at all.

**B0: the gate markers are implemented first.** Before B1 opens and before any
content number is changed for balance, `worldlab health` prints every gate marker,
per seed and for the batch, from saved runs. What exists today is outcome, deaths,
group-size death rates, the gate tallies, the ledger, the weekly floor census, rank
attainment, route milestones and the nerve metrics; the rest is this stage's work.
Most readers are analysis over saved runs; some need new passive trace records, which
add no causal state and change no hash. A marker a run cannot observe is printed as
unobserved, never as met. B0 passes when a 30-day, three-seed batch on the shipped
pack prints every gate marker; what it prints is the baseline the stages start from,
and it judges nothing. Each stage's watch markers are implemented before it closes.

**Also owed.** Reference battle scenarios for floors 2 and 3 beside the `floor1-*`
ones; the owner has put them off for now, and B2 does not begin its tuning without
the second floor's.

**How it is attacked.** Several ways at once, because one view of a stalled world
misleads:

1. **A feasibility bound, first.** From the authored numbers alone: the
   experience the boss's level ask needs, what the encounter pools can supply a day,
   the coin a prepared raider costs. If perfect play cannot field a raid by day 7, the
   target or the content is wrong and no behaviour change will find it.
2. **A per-head audit of everything that does not scale with population.** Encounter
   pools, beds, tavern sessions, vendor stock and safe training ground were sized for
   200. Each is restated per living person at 1,000. This is the first suspect for
   town retention and is a hypothesis until measured.
3. **The first failed transition, upstream first.** For each seed, the earliest link
   of the chain that fails; repair the earliest across seeds before anything after it.
   At 200 players the losses were unknown routes and unknown rooms long before any
   fight. Whether that holds at 1,000 is the first thing B1 measures.
4. **Cohorts read as lives.** A fixed sample of people who never left town and of
   people who qualified and never fought the boss, read through `bio`, `trace` and
   `why` and sorted by cause: no goal that leads out, a risk gate, no route, no coin or
   gear, waiting on a promise, recovering, or a defect. The sort is then counted over
   the whole population from the saved trace.
5. **Ceilings.** Labelled diagnostic overlays that give one thing away to price its
   absence: the boss route known to all, the front fully geared, everyone willing to
   leave town. Each says how much of the gap that link can
   close at most. None is ever adopted.
6. **The fight alone.** The raids that actually mustered, replayed as battlelab
   scenarios. This separates a boss that is too hard from a front that arrives weak
   or does not arrive, and is the only evidence that opens the difficulty budget.
7. **Ablations as the test of harmony**, one subsystem at a time against the
   markers, then pairs where two are meant to feed each other (fishing and cooking,
   scouting and raid calls, smithing and the front's gear).
8. **Focused sweeps and matrices** on the few numbers a diagnosis names, paired on
   the same seeds, never a search over the catalogue.

**Order of work.** B0, then one stage at a time, raising the cap only when its gate and
markers pass. Within a stage: mechanical failures
first, since they invalidate the evidence; then the earliest failed link; then the
markers furthest from their bands; then pacing. Record each stage in
`docs/tuning/` with its candidates, the class of each adopted change, the markers
before and after and what stayed uncertain.

**Exit.** B4 passes on fresh seeds with every gate marker met, the difficulty budget
accounted for, no subsystem that ablation shows to be idle or harmful, focused checks and
the performance budget passing (`make ci` waits for waves two and three, by the
owner's order above), and the owner having read one history from a world
that cleared and one from a world that did not. This does not replace feature-campaign
exit checks.

## Before the upper floors: seven campaigns on three floors

**Why here.** The frontier calibrates each stage of floors against the front that
will really reach it. A front without guilds, without nerve, without names and
without fights that turn is not that front, and floors 4 to 10 tuned before these
exist would be tuned twice. So they are built now, on the three floors that exist,
where a run takes seconds.

**What.** [CAMPAIGNS.md](CAMPAIGNS.md) holds what the seven share. In order:

1. **Seams** ([SEAMS.md](SEAMS.md), A0 to A4), **complete on 2026-10-06**. A refactor that
   changes no behaviour, proved by equal world hashes: decision code in a crate that
   cannot name the world, one gateway for chance, consequences declared on chronicle
   kinds, a panel a file. With it, a performance budget measured and met on the tree
   as it is ([PERF.md](PERF.md)). **No campaign below adds a feature until the budget
   is met.** Tempo's T0 is the one exception: it changes no rule and starts beside
   Seams.
2. **Wave one**, implemented and integrated; final checks and exercise are in progress:
   - **Tempo** ([TEMPO.md](TEMPO.md), T0 to T2): the fight's sheet showing what the
     engine knows; how a fight begins; morale that swings for everyone watching.
   - **Nerve** ([STRESS.md](STRESS.md), N0 to N2): stress in five levels, breaks and
     marks, the dungeon as a strain, home and bath and drink and company as relief.
   - **Renown** ([RENOWN.md](RENOWN.md), R0 and R1): deeds and fame; karma and luck.
   - **Guilds** ([GUILDS.md](GUILDS.md), G0): bands (implemented; integrated exercise follows the feature waves).
   - **Whimsy** ([WHIMSY.md](WHIMSY.md), W0): moments, being inspired, the journal.
3. **Wave two**, now authorized to proceed in parallel with easier progression, where the campaigns start to read
   each other: Tempo T3 and T4
   (acting together; the telling in tempo), Nerve N3 and N4 (stress in the fight),
   Renown R2 and R3 (crime: theft, witnesses and bribery; then duels, killing and
   the marks), Guilds G1 to G3 (registration, works and
   standards, command), Whimsy W1.
4. **Wave three**: Guilds G4 and G5 (politics; between guilds), Renown R4 (prestige,
   red guilds), Whimsy W2 and W3, and **Relationships**
   ([RELATIONSHIPS.md](RELATIONSHIPS.md), L0 to L3): gender, adult courtship,
   exclusive marriage between a man and a woman, consensual private intimacy,
   infidelity learned through evidence, separation, widowhood and remarriage.
   Marriage has at most one active spouse per person. The shared mechanisms and
   focused relationship checks are implemented; integration and the three-seed
   180-day relationship exercise continue alongside progression and the other waves.

Native boundary hardening completed on 2026-10-07: active plans own their
receipts, capacity reductions reconcile memory for living players and casualties,
and typed native receipts are checked against authored schemas before execution.
Belief and resident-state allowances were tripled. The 200-player, two-floor run
completed all 180 days; wave two remains set aside.

A coupling whose provider is late is left out and added when it lands; no milestone
blocks on another campaign.

**The run they are judged on** is temporary: day cap 180, three floors, the stall
rule off, and an exercise profile (one overlay) that eases whatever would not
otherwise happen in that time, guild formation first. Clearing a floor is not a goal
of any of them. Measured before they began, the front dies on the second floor and no
world lived past day 115. Canonical balance above now takes that up before wave two,
on the shipped pack; this exercise run stays as it is for the waves.

**Exit.** Light on purpose. For this execution sequence, the owner defers `make ci`
until balance and waves two and three are complete. Each milestone uses focused
checks and `make exercise` (three
seeds, 180 days) shows each thing the milestone names happening in two of three
worlds, inside the performance budget; and the owner reads one history. No clear
rates, no windows, no ten-seed batches, no biography review. The campaign set is done
when every milestone of the seven has passed that and the exercise overlay lists what
is owed.

## The frontier: ten floors, and the people who clear them together

**Order within it, after the seven.** F0 (floors 1 to 3) is built; its exit gates were
suspended for the seven campaigns above and are met first, with the day cap and the
stall rule restored. Companies and guilds (F1, F4) are done: they are
[GUILDS.md](GUILDS.md). What remains is builds (F2), the raid as a campaign (F3),
then floors 4 to 6 (F5), calibrated against guilds that exist, with every number the
exercise overlay still eases set properly; then F6 to F9 as below.

**Why after.** Enrichment deepens one life at a time. What stays thin is what several
people do together over weeks, and there is no time for it: floor 1 clears on day 18
to 49 (median about 22) and the run ends there. Several enrichment gates went unmet
for want of time; this campaign's first milestone is what lifts that limit.

**What.** [FRONTIER.md](FRONTIER.md), milestones F0 to F9. The floors come in three
stages inside the campaign, each rewritten, given its life, calibrated with
`battlelab sweep`, judged by world batch and only then listed in `pack.kdl`, so that
it is never ten uncalibrated floors at once:

- **Floors 1 to 3, each longer** (F0). Clearing a floor opens the next and a gate
  between town hubs; the highest floor becomes a run parameter, and a batch may stop
  at any floor. Every floor is made long enough to live on by giving the world more
  to do before its boss can fall (a labyrinth with depth, a field boss at its door,
  a boss that wants a prepared raid of real size), never by padding or grind. The
  first floor falls within a week, the second within a week of opening and the
  third by day 30; each later floor takes longer than the one before. Enrichment's gates
  that went unmet for want of time are measured again here.
- **Organisations** (F1, F4): built before this campaign resumes, as
  [GUILDS.md](GUILDS.md): bands from the first day, guilds registered for fame and a
  fee, levels, hall works and standards, rank and orders, plots and coups. No group
  mind: leaders decide with their own beliefs, and membership is a commitment.
- **Builds** (F2): weapon and support skills competing for two to six slots, twelve
  named techniques a weapon type and a loadout chosen from them, build nodes from
  skills and gear, five kinds of tempering.
- **The raid as a campaign** (F3): what a labyrinth holds, scouting that can be
  wrong, a briefing, assigned tasks, blame; two quest graphs, one of which runs from
  the third floor to the ninth.
- **Floors 4 to 6** (F5), then **relationship roles** recognised from history (F6)
  and **local markets** whose prices move (F7), then **floors 7 to 10** (F8).
  Character levels track floor progression, with experienced frontliners a modest lead;
  exponential XP costs keep later growth logarithmic in lifetime XP. A world of ten floors has a
  front, a middle and a great many people who settled, and the cleared floors are
  where most of them live.

**Content.** Floors 2 to 10 have their life and rewritten creatures, field bosses,
six labyrinth levels, ground, shop gear, remedies, field tools and additional beds.
Card pack 05 supplied the seven upper floors. All ten floors are built in `pack.kdl`;
floors 4 to 10 are not yet calibrated. Floors 1 to 3 have traps; markets, manuals and
the remaining frontier content are still to come. [CONTENT.md](CONTENT.md) tracks content status.
[FRONTIER.md](FRONTIER.md) §11 lists what remains, milestone by milestone.

**Exit.** The plan's own: all hard gates pass, restated for a run of some two hundred
days and three hundred people; a world clears the tenth floor in most seeds; guild
histories pass a biography-style review; the hundred-biography review grades lives
more shaped by relationships than at the end of enrichment; random biographies from
the tenth floor, from a floor the front left and from the Town of Beginnings read as
well as each other; each floor is told apart by what people there eat, make, fear
and fight. F0 stands as a release on its own, F0 to F4 as a three-floor world with
everything collective in it, and each stage ends on a world that is whole as far as
it goes.

## After

Directions, not a schedule. They keep the order the project has always had.

### The observer

Make the living floor visible, without letting visibility touch causality.

The browser build (`crates/wasm`, the `wasm32-unknown-unknown` target), the MCP
server, the generated TypeScript and JSON Schema contracts, the projection layout
and the TypeScript toolchain were removed during prototyping (see
[DECISIONS.md](DECISIONS.md) D53). They return here.

**Deliverables**

- **Browser runtime.** `wasm-bindgen` build of `sim` with the content pack
  embedded, running in a **Web Worker** (to keep the UI responsive — the
  simulation itself stays single-threaded).
- **Projection API.** A read-only, flat, typed-array view the sim exports after
  each step: player → location, activity and its start/end time, party, HP band,
  plus the new chronicle events. The renderer interpolates movement along edges
  from episode start/end; it never asks the sim for anything else.
- **WebGPU renderer.** Floor 1 as a stylized diorama: regions for locations,
  paths for edges, instanced sprites for players moving along routes; overlays for
  deaths, parties, knowledge spread (pick a tracked fact, watch it propagate),
  trade flows, danger, career colors.
- **Inspector.** One panel (DOM), not a component per player: click a player for
  status, career, goals, intention with reasons, beliefs, relationships,
  commitments, biography. Chronicle feed. Fact propagation view. Item provenance.
  **Story threads**: observe-storylet matches listed and pinned on the map
  ([STORYLETS.md](STORYLETS.md)).
- **Time controls.** Pause, step to next event, speed up to as-fast-as-possible.
- **Browser play.** The human as an `External` controller through a turn-building
  UI (the text client's commands with buttons). Lockstep: the world waits for
  the human.

**Decision to make at the start**

Renderer language: **TypeScript + raw WebGPU** (small WASM, fast iteration, DOM
UI next to it) vs. **Rust `wgpu` compiled to WASM** (one language, shared types).
Current lean: TypeScript for the client, with the projection format defined in
Rust and generated as TS types.

**Gate**

- CI runs a seed headless and the same seed through the browser runtime with the
  projection being read every step: identical world hash.
- 100 players at 60 fps on a mid-range laptop; simulation ≥ 1 sim-day per
  second in the browser at full speed.
- A person who has never seen the project can watch a seed and point at a
  story ("that party keeps going back to the forest", "everyone went to Tolbana").

### Society

Extend depth into conflict and scale. Guilds and organisations were here; they are
planned in [GUILDS.md](GUILDS.md).

**Deliverables**

- **Renown** moved forward: fame, karma, crime (theft, bribery, accusation), duels,
  killing and the marks are one of the seven campaigns before the upper floors
  ([RENOWN.md](RENOWN.md)).
- **What crime leaves here.** Fraud that needs its own mechanism (the upgrade-swap
  scam) and harassment protection.
- **1,000 players.** The far half of [PERF.md](PERF.md): measured today at 0.9 s a
  simulated day, about 1.75 times the cost per decision of a world of two hundred.
  Hot/cold split of player state if profiling demands it; hierarchical fidelity
  *only if measured* and only keyed to simulation state.
- **Event storylets (Cardinal events).** Field bosses that appear on their own, rare
  spawns, floor-clear quests and seasonal events as authored interventions by the game layer, triggered
  by world state — scarce opportunities that create competition and news
  ([STORYLETS.md §1](STORYLETS.md#event-storylets--cardinal-acts)).
- **Relationship band crossings** in the chronicle, enabling `held-for`
  temporal storylet predicates.

**Gate**

- The emergence checklist still passes at 1,000 players across the ten floors
  (depth did not dilute), within the budget the performance campaign set.

### The JRPG slice

Turn the simulation into a game a person wants to play: Floors 1–3, from login
to the Floor 3 clear, as the human.

**Deliverables**

- **Spatial layer.** Tile maps for each location. The human's avatar moves in
  real space; other players present are placed and animated according to their
  current episodes. Positions are presentation unless the human interacts.
- **Tactical combat for the human.** Every encounter already runs on the battle
  engine ([BATTLE.md](BATTLE.md), [D37](DECISIONS.md)): sword skills, timing,
  anatomy, party positioning and doctrines for every participant, simulated or
  human. What this adds is the human's seat in it: the pause API surfaced
  as an interface (what they perceive, what is legal, what it would cost), so the
  human's fights are the same fights with one decider replaced. Fights are few,
  hard and decisive ([D18](DECISIONS.md)): readable enemy patterns, outcomes
  decided by preparation, knowledge and execution rather than dice, and every
  victory paying out in something that matters. There is no second resolver to
  keep in step, so the world cannot behave differently around the human.
- **Dramaturgy v1: the director.** Recognition, not manufacture
  ([STORYLETS.md §5](STORYLETS.md#5-the-director-and-realization)):
  - significance-ranked and storylet-recognized events relevant to the human
    (people they know, places they've been, items they've held);
  - **story threads**: recognized patterns that persist (a rivalry, a debt
    spiral, a party falling apart, a smith's rise);
  - **the quest journal**: commitments that came from offer storylets, shown as
    quests, with their real stakes;
  - town chatter and the news board, **realized from beliefs that the speaking
    players actually hold** — so rumors in the game are the real rumors, true or
    not;
  - the Monument of Life as a UI, a journal, music cues on significant events.
- **Dialogue.** The speech-act menu (tell, ask, propose, accept, refuse) as a
  JRPG conversation UI, with templated realization driven by the speaker's
  traits, relationship to the human, and beliefs, keyed by storylet `present`
  keys.
- **Time compression for the human.** Travel, rest and waiting fast-forward;
  attention goes to decisions, conversations and fights, never to walking.
- **Presentation.** Art direction, animation, UI polish, audio v1 (location
  themes, battle layers, tension transitions).
- **Save/ironman UX.** Continue, never reload.

**Gate**

Playtests: players can recount at least one story that happened to them which
nobody scripted, and want to play another seed to see what else happens. The
simulation's gates still pass with the human present (no protagonist drift in
the metrics).

### Depth and scale

**Directions**

- **Floor authoring pipeline.** Floors as authored grammar: floor archetypes
  (field town, labyrinth style, boss mechanics with phase patterns that can go
  stale), materials tiers, hidden places, landmark floors with fully authored
  set-pieces. Aim for ~Floor 25, with the floor-25 boss as the major dramatic
  wall.
- **DSL v2.** If the corpus of KDL methods, considerations and storylets shows
  that data definitions are straining, design a real language from that
  evidence ([content-cardinal.md §9](content-cardinal.md#9-when-to-design-a-real-dsl)).
  Recognition is planned already, as patterns in KDL ([STORY.md](STORY.md)); what
  waits here is cognition's logic (offers, methods, considerations) and a syntax of
  its own, each only on evidence.
- **Scale.** 2,000–10,000 players (canon is 10,000). Deterministic parallel
  decision passes on native if profiling demands (decide in parallel against a
  frozen view, apply serially by ID); browser stays single-threaded or uses a
  sharded worker design proven deterministic in CI.
- **Culture.** Conventions that emerge from repeated practice and information
  diffusion: preferred raid tactics, agreed meeting places, pricing norms,
  taboos (e.g. last-attack etiquette), naming conventions for famous items.
- **Optional LLM dialogue realization.** Non-authoritative: facts in, lines out,
  with a template fallback so the game works offline and deterministically.
- **Audio DSL / generative music.** Leitmotifs for guilds and recurring people,
  deterministic variation.

**Gate**

Depth holds at scale: random biographies on Floor 20 read as well as random
biographies on Floor 1, and societies at 5,000 players still produce
recognizable individuals.

### The full castle

- **100 floors.** Their content is written ahead of this, top-down from
  [CASTLE.md](CASTLE.md), and sits in the tree unbuilt (D80). The complete death game: the end condition is the original one
  — Floor 100 cleared, or everyone dead. Canon took two years to reach Floor 75;
  pacing must make a run of that length playable (time acceleration while the
  human rests, chapter structure from dramaturgy).
- **Long-run storage.** Chronicle compaction (old low-significance events
  summarized into chapters), snapshot compaction, bounded memory over years.
- **Public benchmark mode.** A runebench-style harness where AI agents live in
  Aincrad over MCP and are scored against heuristic players: survival, the
  clear, wealth, reputation.
- **Distribution.** Static site (WASM + assets), offline-capable, saves in the
  browser with export.

## Throughout

- **Determinism**: every seed and every battle scenario run twice in separate
  processes and compared (`cargo xtask determinism`); replay of saved runs. A
  native-against-browser comparison returns with the observer.
- **Budgets**: allocations and time per decision, memory per player, chronicle bytes
  per day; measured by batch and written into [PERF.md](PERF.md).
- **Evaluation**: every exit includes reading lives, not only numbers.
- **Decisions**: every change of direction gets an entry in [DECISIONS.md](DECISIONS.md).

## Never

- LLMs as the decision engine of simulated players.
- Protagonist-only causality (rules that check whether a player is human).
- Fidelity or outcomes that depend on what is being watched.
- Dramaturgy that rewrites causality to manufacture drama.
- Content that declares outcomes ("the legendary smith", "the betrayal on day 30").
- Building breadth before depth: no floor is listed in `pack.kdl` until the ones
  below it produce lives worth reading. Writing a floor's content ahead of that is
  allowed and planned (D80, [CASTLE.md](CASTLE.md)).
