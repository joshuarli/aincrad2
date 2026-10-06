# Roadmap

Where the project is, what comes next in what order, and what waits beyond that.

## Where it stands

One floor, a hundred simulated players, headless. Every player holds beliefs that can
be wrong, pursues goals through plans, makes and breaks commitments, has relationships
with memory, takes a career. Every fight is a real fight in the battle engine, told
from its log. A run is read through the HTML history `make run` writes.

| What | Where it is described |
|---|---|
| The thesis and the principles | [VISION.md](VISION.md) |
| The world, the agents, knowledge, the first floor | [architecture.md](architecture.md), [agents.md](agents.md), [knowledge-and-social.md](knowledge-and-social.md), [floor1.md](floor1.md) |
| The battle system and where it stands | [BATTLE.md](BATTLE.md), [battle/STATUS.md](battle/STATUS.md) |
| How the repository is put together | [STRUCTURE.md](STRUCTURE.md) |
| Why things are the way they are | [DECISIONS.md](DECISIONS.md) |

The project is native tools only for now. The browser build, the MCP server and the
generated contracts were removed during prototyping ([DECISIONS.md](DECISIONS.md) D53)
and return with the observer, below.

## The plan

Four campaigns, in this order. Each has its own document, its own milestones and its
own exit. A campaign that fails its exit sends work *inward* (a better simulation),
never *outward* (more content).

```
performance ──► enrichment ──► three floors ──► story ──► the rest of the frontier ──► (the observer, society, the game)
   PERF.md       ENRICHMENT.md   FRONTIER.md F0    STORY.md    FRONTIER.md F1 on
```

The frontier's first milestone, three longer floors on the content expansion, is built
before the story campaign, and the rest of the frontier after it
([DECISIONS.md](DECISIONS.md) D65). The numbered sections below are in the older order.

Nothing waits between them: when enrichment closes, without a tuning pass, the three floors begin. The owner
reads the HTML history as it is built and says what to change; that review was once a
stopping point after enrichment and no longer is ([DECISIONS.md](DECISIONS.md) D66).
There was a fifth, "ten floors"; the frontier has absorbed it
([DECISIONS.md](DECISIONS.md) D64).

### 1. Performance

**Status.** Most optimizations are implemented; this pass is closed at the owner's
request. [PERF.md](PERF.md) records the measured results and remaining allocation,
build and final measurement targets. The original exit below is not a claim that
every target passed.

**Why first.** Enrichment puts a sheet, conditions, stocks and a home into every view
of every decision, and ten floors multiply a run's player-days by twenty. Both are
cheap on a simulation that does no accidental work and ruinous on one that does.

**What.** [PERF.md](PERF.md): take the remaining accidental work out of a decision
(views that borrow instead of copy; ids in place of names; names resolved when the pack
loads), make offer matching scale past a hundred players, and finish thinning the
build.

**Exit.**
- A decision allocates a tenth of what it does now and takes under 40 µs.
- A thousand players on one floor finish a sixty-day run in minutes.
- A clean build of the tools and the whole test suite each take under a minute and a half.
- Every behaviour metric of a ten-seed batch is what it was before the campaign,
  except where a milestone says it changes behaviour and is judged for it.

### 2. Enrichment

**Why second.** Ten floors of people who differ by six numbers and do nothing between
fights but mend would be ten times nothing. The first floor has to produce lives worth
reading before there are more floors to read.

**What.** [ENRICHMENT.md](ENRICHMENT.md), milestones E0 to E9: a character sheet
bought from points; food, drink, fishing and pastimes; materials as fuel and keys,
recipes found in books, five crafts; housing; a cast of canon characters built from
more points; words in place of bare numbers everywhere a person reads.

**Content.** The campaign needed far more content than existed. It was asked for and
came back as card pack 02 (`content/cards/pack-02/`): the vocabulary of people, what
belongs to no floor, the cast, and the whole life of the first floor, checked and
imported the way the first pack was ([content-cardinal.md](content-cardinal.md)).
The life of floors 2 to 10 was asked for by the same request and came later, as card
pack 03.

**Exit.** The plan's own: all hard gates pass; the hundred-biography review grades
lives more distinct than before; nothing added is left without two measured effects
on things that already existed. E0 to E3 (primitives, the sheet, the cast, making)
stand as a release on their own.

### 3. Story: recognising what happened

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

### 4. The frontier: ten floors, and the people who clear them together

**Why fourth.** Enrichment deepens one life at a time. What stays thin is what several
people do together over weeks, and there is no time for it: floor 1 clears on day 18
to 49 (median about 22) and the run ends there. Enrichment reports honestly where a
gate could not be met for want of time; this campaign's first milestone is what lifts
that limit.

**What.** [FRONTIER.md](FRONTIER.md), milestones F0 to F9. The floors come in three
stages inside the campaign, each rewritten, given its life, calibrated with
`battlelab sweep`, judged by world batch and only then listed in `pack.kdl`, so that
it is never ten uncalibrated floors at once:

- **Floors 1 to 3, each longer** (F0). Clearing a floor opens the next and a gate
  between town hubs; the highest floor becomes a run parameter, and a batch may stop
  at any floor. Every floor is made long enough to live on by giving the world more
  to do before its boss can fall (a labyrinth with depth, a field boss at its door,
  a boss that wants a prepared raid of real size), never by padding or grind. The
  first floor takes six to eight weeks. Later floors take two to four, and are
  quicker only because the front arrives organised and geared. Enrichment's gates
  that went unmet for want of time are measured again here.
- **Organisations** (F1, F4): companies from the first day, guilds by charter from
  the third floor's quest, with seven floors to live on; a purse, a store, a hall,
  policies and pooled knowledge. No group mind: leaders decide with their own
  beliefs, and membership is a commitment.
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
planned in [FRONTIER.md](FRONTIER.md).

**Deliverables**

- **Renown.** Fame as how many have heard of a person's deeds, karma as a small lean
  the world gives the kind and takes from the cruel, and player-killing with the orange
  and red marks, bounties and safe-zone rules: planned in [RENOWN.md](RENOWN.md).
- **Crime short of killing.** Theft and fraud (including the upgrade-swap scam) and
  harassment protection. Criminal careers become possible and costly.
- **1,000 players.** Hot/cold split of player state if profiling demands it;
  hierarchical fidelity *only if measured* and only keyed to simulation state.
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
