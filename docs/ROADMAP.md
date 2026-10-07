# Roadmap

## Current execution order

The owner's order on 2026-10-07 is [performance, balance, then campaigns and frontier](perf/PERFORMANCE-SEQUENCE.md).
The owner accepts the performance work after the requested mimalloc integration
and focused verification; the tenfold target and separate 90-day performance
stage no longer block progress. Resume canonical balance at 1,000 players, in the
[stages below](#balance-tooling-and-canonical-calibration): Floor 1 within 7 days,
Floor 2 within 14 and Floor 3 within 30, confirmed over 180. Town of Beginnings
retention and failure to reach the boss are its first two diagnoses. Then complete
waves two and three and finish the ten-floor frontier. Fan out independent balance
experiments and compare their saved outcomes. Use focused verification while
iterating; run `make ci` and clean its failures only after the balance target and
waves two and three are complete.
Determinism and shared transaction rules remain hard invariants. `make run`
defaults to 90 days and accepts `PLAYERS=1000 FLOORS=3 DAYS=n`.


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
| **B1** First floor | 7 | Floor 1 clears in about 90% of seeds | People leave town, and those who are ready find the boss and each other |
| **B2** Second floor | 14 | Floor 2 clears in about 75% of seeds | The front survives its own win, crosses, and learns a new floor without starting again |
| **B3** Third floor | 30 | Floor 3 clears in about 90% of seeds | The economy and the supply of new frontliners keep pace over a month |
| **B4** Confirmation | 180 | Floor 3 clears by day 30 in about 90% of seeds never used for tuning | The frozen candidate holds; the worlds that miss day 30 are still advancing, not stalled |

Three seeds smoke-test a change and judge nothing; eight paired seeds screen it; a
stage gate is read on twenty (eighteen for 90%, fifteen for 75%), reported with its
interval; B4 uses twenty fresh ones. A stage also needs its markers below met in the
median seed, none missed in more than a quarter of seeds, and no ablation finding
open. The outcome gate alone passes nothing.

**A sound clear** is one where the raid met the boss's authored asks, the front that
remains the day after still meets the next boss's roster ask with people fit to fight,
no mechanical failure is open in that run, and the same thing happens across the seed
set. One lucky raid that spends the front is a failed clear that happened to win.

**The markers.** What a working world of 1,000 looks like, as numbers. They are the
owner's intent, set by judgement before measurement, and they are meant to be argued
with: a marker that measurement shows to be wrong in kind is changed by a decision
written into the stage record, never left to drift. Shares are of the living unless
said otherwise. A column is read on that day; a stage answers for its own column and
every one before it.

*Who is doing what.* Each living person is placed once a day in the first tier that
fits: **front** (meets the level ask of the boss not yet fallen), **field** (fought
or explored outside a safe place in the last three days), **support** (in the last
three days made, sold, mended, cooked, healed or told something that someone else
used), **sheltering** (none of these).

| Marker | Day 7 | Day 14 | Day 30 |
|---|---:|---:|---:|
| Front | 5–10% | 6–12% | 8–15% |
| Field | 40–55% | 35–50% | 30–45% |
| Support | 15–25% | 18–28% | 20–30% |
| Sheltering | 10–20% | 8–18% | 5–15% |
| Has fought outside a safe place at least once | 75% by day 3 | 85% | 90% |
| Any one career | at most 40% | at most 40% | at most 35% |
| Each of the seven careers | at least 2% | at least 2% | at least 2% |
| Smiths | 1.5–4% | 2–4% | 2–5% |
| Any one gathering or making trade (fishing, foraging, cooking, mixing, tailoring, carpentry) as a person's main work | at most 5% | at most 5% | at most 6% |
| All gathering and making trades together | 8–15% | 10–18% | 12–20% |
| Waking hours spent waiting with no step that can bind | at most 8% | at most 5% | at most 5% |
| Waking hours of the field and front spent recovering | at most 25% | at most 20% | at most 20% |

Sheltering has a floor as well as a ceiling: a death game in which nobody hides is
false. What is not allowed is sheltering that grows, or a support tier whose output
nobody used.

*The front.*

| Marker | Floor 1 | Floor 2 | Floor 3 |
|---|---:|---:|---:|
| Living people meeting the boss's level ask on the day of the clear | at least 60 | at least 70 | at least 90 |
| Of those, fit to fight (above 80% health, no serious wound, nerve not in its two worst levels, a working weapon) | at least 70% | at least 70% | at least 70% |
| Their median level | 9–11 | 14–16 | 18–20 |
| Raiders killed in the clear | at most a tenth | at most a tenth | at most a tenth |
| Its survivors who meet the next boss's ask within five days | n/a | at least 60% | at least 60% |
| New qualifiers in the week before the clear, against front deaths in it | at least 3 to 1 | at least 2 to 1 | at least 2 to 1 |

Across twenty seeds, at least five see a failed boss attempt on some floor and at most
one sees a raid wiped out. A boss that never beats anyone is a formality. How many
go, who leads, how they are arranged and whether they are the same people as last
time are the players' to work out and are not marked; only what their choice cost
and what it left standing is. By day 30
at least 40% of the living meet the first floor's ask: the middle has followed the
front, at a distance.

*The way to the boss.* Counted from the day the floor opens (day 0 for the first).

| Marker | Floor 1 | Floor 2 | Floor 3 |
|---|---:|---:|---:|
| First person meets the level ask | by day 3 | by day 2 | by day 4 |
| First usable route to the boss room known | by day 4 | by day 3 | by day 6 |
| Half the front knows that route | within 2 days of it | within 2 days | within 2 days |
| First raid call | by day 5 | by day 4 | by day 9 |
| First muster | by day 6 | by day 5 | by day 11 |
| The floor falls | by day 7 | by day 7 | by day 16 |
| Calls that muster | at least 40% | at least 50% | at least 50% |
| Signers who arrive | at least 80% | at least 80% | at least 85% |
| Longest stretch with fit qualifiers enough for the boss's roster ask, a known route and no open call | at most 1 day | at most 1 day | at most 1 day |

*The economy.*

| Marker | Day 7 | Day 14 | Day 30 |
|---|---:|---:|---:|
| Coin leaving the world in the week, against coin entering it | 60–100% | 70–100% | 80–105% |
| Coin held by the richest tenth | at most 45% | at most 50% | at most 50% |
| Coin lying in dead estates | at most 3% | at most 5% | at most 8% |
| Payments between players, per living person per week | at least 1 | at least 2 | at least 3 |
| Front carrying a weapon better than the one they started with | at least 60% | at least 80% | at least 90% |
| Front wearing armour bought or made since the start | at least 60% | at least 80% | at least 90% |
| Raiders' median weapon plus at the clear of that stage's floor | at least 1 | at least 2 | at least 3 |
| Days from being able to afford the next upgrade to having it, median on the front | at most 2 | at most 2 | at most 2 |
| Upgrades done by player smiths | at least 15% | at least 30% | at least 50% |
| Made goods in use, sold or eaten within a week of making | at least 60% | at least 70% | at least 75% |
| Meals eaten that a player cooked | at least 5% | at least 10% | at least 20% |
| Fish caught that are eaten or cooked, not sold to a shop | at least 25% | at least 40% | at least 50% |
| A full-time maker's median weekly net income against a hunter's | at least 50% | at least 60% | at least 70% |
| The poorest tenth who slept in a bed and ate that day | at least 85% | at least 90% | at least 90% |
| Field and front who leave a safe place carrying a potion | at least 70% | at least 80% | at least 85% |

At 200 players about 1% of meals eaten were player-cooked and about 1% of fish caught
went into a recipe. Those two rows are where the economy is known to be idle today.

*Cohesion.*

| Marker | Day 7 | Day 14 | Day 30 |
|---|---:|---:|---:|
| Field hours spent in a group of two or more | at least 50% | at least 60% | at least 65% |
| Death rate per fight alone, against in a group, at the same level difference | at least twice | at least twice | at least twice |
| Have at least one friend | at least 50% | at least 65% | at least 75% |
| In a party that has gone out together three times, or in a band | at least 20% | at least 30% | at least 40% |
| Promises kept, of those that came due | at least 85% | at least 85% | at least 85% |
| Deaths laid to wrong information | at most 5% of deaths | at most 5% | at most 5% |

*What it costs.*

| Marker | Day 7 | Day 14 | Day 30 |
|---|---:|---:|---:|
| Dead, of the initial 1,000 | 2–6% | 4–10% | 7–15% |
| Deaths in the last seven days against the first seven | n/a | at most 80% | at most 50% |
| Deaths in a place two or more levels above the one who died | at most 30% of deaths | at most 25% | at most 20% |
| Living with a permanent injury | at most 2% | at most 3% | at most 5% |
| In nerve's two worst levels | at most 8% | at most 8% | at most 8% |

Deaths have a floor too. The existing pacing targets stand beside these: about 2% of
the initial population at rank II or above at the Floor 1 clear, rank V effectively
absent. So do the anti-flatness measures in
[agents.md](agents.md#13-anti-flatness-metrics), which must not get worse: a world
that clears because everyone became a frontliner has failed.

**What is owed.** Reference battle scenarios for floors 2 and 3 beside the
`floor1-*` ones; the owner has put them off for now, and B2 does not begin its
tuning without the second floor's. And the readers
for the markers nothing prints yet: the daily tier census, the front's depth and
fitness, the funnel counted in calls and people, coin velocity and idle coin, gear on
the front, goods followed to their use. Each is read-side analysis over saved runs,
adds no causal state, and is built when the stage that answers for it starts; a
marker that cannot be read is reported as unread, never as met.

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

**Order of work.** One stage at a time, raising the cap only when its gate and
markers pass. Within a stage: mechanical failures
first, since they invalidate the evidence; then the earliest failed link; then the
markers furthest from their bands; then pacing. Record each stage in
`docs/tuning/` with its candidates, the class of each adopted change, the markers
before and after and what stayed uncertain.

**Exit.** B4 passes on fresh seeds with every marker met, the difficulty budget
accounted for, no subsystem that ablation shows to be idle or harmful, focused checks and
the performance budget passing (`make ci` waits for waves two and three, by the
owner's order above), and the owner having read one history from a world
that cleared and one from a world that did not. This does not replace feature-campaign
exit checks.

## Before the upper floors: six campaigns on three floors

**Why here.** The frontier calibrates each stage of floors against the front that
will really reach it. A front without guilds, without nerve, without names and
without fights that turn is not that front, and floors 4 to 10 tuned before these
exist would be tuned twice. So they are built now, on the three floors that exist,
where a run takes seconds.

**What.** [CAMPAIGNS.md](CAMPAIGNS.md) holds what the six share. In order:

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
3. **Wave two**, after canonical balance above, where the campaigns start to read
   each other: Tempo T3 and T4
   (acting together; the telling in tempo), Nerve N3 and N4 (stress in the fight),
   Renown R2 and R3 (crime: theft, witnesses and bribery; then duels, killing and
   the marks), Guilds G1 to G3 (registration, works and
   standards, command), Whimsy W1.
4. **Wave three**: Guilds G4 and G5 (politics; between guilds), Renown R4 (prestige,
   red guilds), Whimsy W2 and W3.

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
when every milestone of the six has passed that and the exercise overlay lists what
is owed.

## The frontier: ten floors, and the people who clear them together

**Order within it, after the six.** F0 (floors 1 to 3) is built; its exit gates were
suspended for the six campaigns above and are met first, with the day cap and the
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
  Growth from level 12 to level 48 stays horizontal. A world of ten floors has a
  front, a middle and a great many people who settled, and the cleared floors are
  where most of them live.

**Content.** Floors 2 to 10 have their life and rewritten creatures, field bosses,
six labyrinth levels, ground, shop gear, remedies, field tools and additional beds.
Card pack 05 answers [content/FLOORS-4-10-PROMPT.md](content/FLOORS-4-10-PROMPT.md)
for the seven upper floors. Floors 1 to 3 are built; floors 4 to 10 remain unbuilt
until their stage is calibrated. Floors 1 to 3 have rooms and traps; markets,
manuals and the remaining frontier content are still to come.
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
  killing and the marks are one of the six campaigns before the upper floors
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

- **100 floors.** The complete death game: the end condition is the original one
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
- Breadth before depth: no new floor until the current ones produce lives worth
  reading.
