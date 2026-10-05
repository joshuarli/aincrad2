# Roadmap: from Floor 1 to the full game

The project moves through six phases. Each ends at a **gate**: a test that must
pass before the next phase starts. Failing a gate sends work *inward* (deeper
simulation), never *outward* (more content). Durations assume one strong systems
programmer working with AI assistance; anything past Phase 3 is a direction, not
a schedule.

| Phase | Name | What it adds | Rough length |
|---|---|---|---|
| 0 | **MVP: Floor 1, headless** | cognition, knowledge, commitments, economy, boss; worldlab | 10–12 weeks |
| 1 | **Observer** | WASM in the browser, WebGPU view of the living floor, inspector, browser play | 6–8 weeks |
| 2 | **Society** | Floors 2–3, guilds as institutions, crime, more professions, 1,000 players | 3–4 months |
| 3 | **JRPG vertical slice** | spatial/tactical layer for the human, dramaturgy, dialogue, art, audio: Floors 1–3 as a real game | 4–6 months |
| 4 | **Depth and scale** | floor authoring pipeline to ~Floor 25, DSL v2, culture, 2–10k players | open |
| 5 | **The full castle** | 100 floors, multi-year runs, polish, distribution, public benchmark mode | open |

```
P0 ──gate: lives worth reading──► P1 ──gate: watching changes nothing──► P2
   ──gate: institutions with history──► P3 ──gate: players tell unscripted stories──►
P4 ──gate: depth holds at scale──► P5
```

---

## Phase 0 — MVP: Floor 1, headless

Specified in [mvp/README.md](mvp/README.md). The headless simulation of Floor 1
with 100 players, the cognition model, knowledge and gossip, commitments,
parties and raids, the material and information economy, the boss, worldlab,
and the text client.

**Gate:** hard gates pass; each emergence-checklist item met in ≥ 14/20 seeds; the
100-biography review passes; deterministic scripted external replay passes.
Model-driven life trials and blind lineups are optional research (the MCP
server that would carry them was removed during prototyping; see
[DECISIONS.md](DECISIONS.md) D53). Go/no-go written into [DECISIONS.md](DECISIONS.md).

**If it fails:** the next iteration is more cognition (better goals, methods,
considerations, social policy), not Phase 1.

---

## Phase 1 — Observer

Make the living floor visible, without letting visibility touch causality.

The browser build (`crates/wasm`, the `wasm32-unknown-unknown` target), the MCP
server, the generated TypeScript and JSON Schema contracts, the projection layout
and the TypeScript toolchain were removed during prototyping (see
[DECISIONS.md](DECISIONS.md) D53). They return with this phase.

### Deliverables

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

### Decision to make at phase start

Renderer language: **TypeScript + raw WebGPU** (small WASM, fast iteration, DOM
UI next to it) vs. **Rust `wgpu` compiled to WASM** (one language, shared types).
Current lean: TypeScript for the client, with the projection format defined in
Rust and generated as TS types.

### Gate

- CI runs a seed headless and the same seed through the browser runtime with the
  projection being read every step: identical world hash.
- 100 players at 60 fps on a mid-range laptop; simulation ≥ 1 sim-day per
  second in the browser at full speed.
- A person who has never seen the project can watch a seed and point at a
  story ("that party keeps going back to the forest", "everyone went to Tolbana").

---

## Phase 2 — Society

Extend depth into institutions and conflict, and the world to three floors.

### Deliverables

- **Floors 2 and 3.** Clearing a floor opens the next for everyone, with a
  teleport gate between town hubs. Max floor becomes a run parameter (end
  condition unchanged: max floor cleared or everyone dead). Each floor brings new
  materials, a boss with stale-able knowledge, and new hidden places.
- **Guilds as institutions.** Unlocked by a Floor 3 guild quest (canon). Guilds
  are strategic agents in their own right: members, leader and officers,
  treasury, shared inventory, **shared beliefs** (a guild knowledge pool with
  access rules), policies (loot, recruitment, secrecy), goals, reputation,
  alliances and rivalries. Guild-level commitments (contracts with smiths, raid
  pacts). The core tension is modeled explicitly: personal goals vs guild goals,
  friendships across guild lines, defection with knowledge.
  Guilds are founded by players whose recurring parties and relationships make it
  worth it — never assigned.
- **Crime.** Player-killing and the orange cursor system, theft and fraud
  (including the upgrade-swap scam), bounties, safe-zone rules, harassment
  protection. Criminal careers become possible and costly. This is where the
  reputation system gets its sharpest test.
- **More professions.** One or two more crafts that interlock with smithing
  (e.g. cooking for raid buffs from field ingredients), player stalls/shops,
  rented rooms. Each must create demand for at least two existing activities.
- **1,000 players.** Hot/cold split of player state if profiling demands it;
  hierarchical fidelity *only if measured* and only keyed to simulation state.
- **Event storylets (Cardinal events).** Field bosses, rare spawns, floor-clear
  quests and seasonal events as authored interventions by the game layer, triggered
  by world state — scarce opportunities that create competition and news
  ([STORYLETS.md §1](STORYLETS.md#event-storylets--cardinal-acts)).
- **Synthetic beta pre-history.** A cheap generator for the closed beta (who
  partied, rivalries, legends, stale knowledge) seeding beta testers'
  relationships and beliefs ([STORYLETS.md §7](STORYLETS.md#7-pre-history-the-beta)).
- **Relationship band crossings** in the chronicle, enabling `held-for`
  temporal storylet predicates.

### Gate

- Guild histories pass a biography-style review (founding causes, membership
  turnover with reasons, at least one schism or merger in most seeds).
- The emergence checklist from Phase 0 still passes at 1,000 players across
  three floors (depth didn't dilute).
- Full three-floor 1,000-player run within the native budget set at phase start.

---

## Phase 3 — JRPG vertical slice

Turn the simulation into a game a person wants to play: Floors 1–3, from login
to the Floor 3 clear, as the human.

### Deliverables

- **Spatial layer.** Tile maps for each location. The human's avatar moves in
  real space; other players present are placed and animated according to their
  current episodes. Positions are presentation unless the human interacts.
- **Tactical combat for the human.** Every encounter already runs on the battle
  engine ([BATTLE.md](BATTLE.md), [D37](DECISIONS.md)): sword skills, timing,
  anatomy, party positioning and doctrines for every participant, simulated or
  human. What this phase adds is the human's seat in it: the pause API surfaced
  as an interface (what they perceive, what is legal, what it would cost), so the
  human's fights are the same fights with one decider replaced. Fights are few,
  hard and decisive ([D18](DECISIONS.md)): readable enemy patterns, outcomes
  decided by preparation, knowledge and execution rather than dice, and every
  victory paying out in something that matters. There is no second resolver to
  keep in step, so the world cannot behave differently around the human.
- **Dramaturgy v1: the director.** Recognition, not manufacture
  ([STORYLETS.md §5](STORYLETS.md#5-the-director-and-realization-phase-3)):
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

### Gate

Playtests: players can recount at least one story that happened to them which
nobody scripted, and want to play another seed to see what else happens. The
simulation's gates still pass with the human present (no protagonist drift in
the metrics).

---

## Phase 4 — Depth and scale

### Directions

- **Floor authoring pipeline.** Floors as authored grammar: floor archetypes
  (field town, labyrinth style, boss mechanics with phase patterns that can go
  stale), materials tiers, hidden places, landmark floors with fully authored
  set-pieces. Aim for ~Floor 25, with the floor-25 boss as the major dramatic
  wall.
- **DSL v2.** If the corpus of KDL methods, considerations and storylets shows
  that data definitions are straining, design a real language from that
  evidence ([content-cardinal.md §9](mvp/content-cardinal.md#9-when-to-design-a-real-dsl)).
  Storylets (roles, joins, temporal predicates) are the most likely first
  candidate.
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

### Gate

Depth holds at scale: random biographies on Floor 20 read as well as random
biographies on Floor 1, and societies at 5,000 players still produce
recognizable individuals.

---

## Phase 5 — The full castle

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

---

## Cross-cutting tracks (every phase)

- **Determinism CI**: determinism seeds run natively twice, replay of external runs (a native-vs-browser hash comparison returns with Phase 1).
- **Budgets**: per-agent memory, ns per decision, chronicle bytes per day,
  tracked in `experiments/bench.csv`.
- **Evaluation**: every gate includes reading lives, not only numbers.
- **Decisions log**: every change of direction gets a `DECISIONS.md` entry.

## Never

- LLMs as the decision engine of simulated players.
- Protagonist-only causality (rules that check whether a player is human).
- Fidelity or outcomes that depend on what is being watched.
- Dramaturgy that rewrites causality to manufacture drama.
- Content that declares outcomes ("the legendary smith", "the betrayal on day 30").
- Breadth before depth: no new floor until the current ones produce lives worth
  reading.
