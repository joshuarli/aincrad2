# Roadmap

What is left, in the order it is meant to happen. What exists is in the subsystem
docs; why it is shaped as it is is in [DECISIONS.md](DECISIONS.md).

## In flight

The [local SDK and server campaign](../campaign-sdk-server.md) adds a Bun controller
SDK, a loopback gateway over the durable writer, fresh-character admission and Harbor
gameplay tasks. Its campaign records implementation and unpassed acceptance gates;
the [operator guide](OPERATIONS.md#local-gateway-and-sdk) describes the integrated
interfaces.

1. **Storytelling.** Turning the chronicle into episodes and stories a person wants to
   read, recognised from history and never manufactured. The campaign's work queue is
   empty; its record, unmet gates and the open items for the owner are in
   [CAMPAIGN-IMPROVE-STORYTELLING.md](CAMPAIGN-IMPROVE-STORYTELLING.md); the design
   that binds it is [STORY.md](STORY.md) and [STORYLETS.md](STORYLETS.md).
2. **Release artifact and port reference (owner-run).** Aincrad2 is the pinned,
   executable Rust reference for a reimplementation in a sibling repository that is not
   part of this one. Release packaging (six frozen packs, source-free execution,
   self-contained saved runs, deterministic live sessions, the local durable server) is
   built: [RELEASE-FORMAT.md](RELEASE-FORMAT.md), [RELEASE-PRODUCER.md](RELEASE-PRODUCER.md),
   [RELEASE-WORLDLAB.md](RELEASE-WORLDLAB.md). While the port is open, fix reproducible
   software defects and keep the numeric, subjective-view, determinism and replay
   contracts; do not tune calibration, content difficulty, economy or pacing to force a
   qualification or parity result, and commit and evaluate changes to the reference
   before it is re-pinned.
3. **Acceptance still open.** The cooking overhaul (poorest-tenth guard; marker bands
   that are proposals until a run reads them; evidence that agents use each extension,
   [COOKING.md](COOKING.md)); the open battle findings
   ([battle/STATUS.md](battle/STATUS.md); a battle rebalancing pass waits
   for the port); the human 100-biography review and the scripted external replay
   ([success criteria](worldlab.md#success-criteria)).

## Qualify the world

Deferred until the port is accepted. No candidate has passed these gates
([BALANCE.md](BALANCE.md) records where the world stands). Each stage uses the shipped
pack, no easing overlay and the stall rule on, judged first on three paired seeds
(smoke), then eight (screen); the gate is read on twenty fresh seeds with its interval.

1. **Three floors, 200 people, solid.** Guilds are the main source of cooperative
   strength against bosses: verify membership and consent, supplies, standards, command
   authority and shared fights, then judge autonomous formation and boss progress.
2. **Five floors, 500 people.** At least 18 of 20 fresh seeds clear floor 5 within 90
   days, with the candidate frozen before qualifying.
3. **Ten floors, 1,000 people.** At least 18 of 20 clear floor 10 within 180 days, leaving
   a functioning society and a viable surviving front.

**The aim is harmony, not ease.** A clear ends a chain: people leave town, train without
dying, turn earnings into gear, learn the way, find each other, muster, win, and are
still alive and willing for the next floor. A gate is met by repairing the weakest link,
not by lowering what the boss asks.

- **Difficulty budget.** Battlelab bands for a reference party are frozen when a stage
  starts. A change that moves one is a difficulty change, is listed as such, needs
  battlelab evidence that a prepared party of the asked size and level was outside its
  band, and is the last kind tried.
- **Classed changes.** Every adopted change is a mechanical fix, knowledge and
  coordination, economy, pacing content or difficulty. A stage passed mostly on
  difficulty has not passed.
- **Every subsystem earns its place.** With it ablated the world must clear later, less
  reliably or at a higher cost in lives; a subsystem whose removal changes nothing is a
  finding.
- **A sound clear**: the raid met the boss's authored asks, the front the day after
  still meets the next roster ask with people fit to fight, no mechanical failure is
  open, and the same happens across the seed set.

Method: [TUNING.md](TUNING.md); the numbers a working world shows:
[BALANCE-MARKERS.md](BALANCE-MARKERS.md); reading a stalled world:
[INSTRUMENTATION.md](INSTRUMENTATION.md). Reference battle scenarios for floors 2 and 3
(`tests/battle/floors/`) stand beside the `floor1-*` ones. Open items of each
subsystem end its doc ([GUILDS](GUILDS.md#10-open), [RENOWN](RENOWN.md#9-open),
[RELATIONSHIPS](RELATIONSHIPS.md#9-open), [WHIMSY](WHIMSY.md#open),
[STORY](STORY.md#8-open), [CONTENT](CONTENT.md#4-open), [CASTLE](CASTLE.md#12-open),
[TUNING](TUNING.md#open), [BALANCE](BALANCE.md#open),
[BALANCE-MARKERS](BALANCE-MARKERS.md#open)).

## Not built

Floors 1 to 10 are built; floors 4 to 10 are not calibrated and the exercise overlay
still eases some numbers.

- **Builds**: weapon and support skills competing for slots, named techniques, build
  nodes from skills and gear, kinds of tempering.
- **The raid as a campaign**: what a labyrinth holds, scouting that can be wrong, assigned
  tasks, blame; quest graphs across floors, one of them the elf war. (A briefing is built: told at
  the muster place, so a fighter can miss it, and the signers a person can see weigh on answering a
  call and keeping their name on it; [knowledge-and-social.md](knowledge-and-social.md#raids).)
- **Relationship roles** recognised from history (what one person makes of another is built, as impressions,
  [STORY.md](STORY.md#2-three-kinds-of-recognition); roles and traits earned by counted acts are not);
  **incidents in writing** (a guide or a board carries none, so none is held as read or as posted); **local markets** whose prices move.
- **Floor-specific turns** (floor 4's water fares, floor 7's second road and the katana
  opening).

[CONTENT.md](CONTENT.md#4-open) lists what each asks of content.

## After

Directions for after port cutover and qualification.

- **The observer.** Make the floor visible without letting visibility touch causality:
  a read-only projection, a renderer, one inspector panel, browser play with the human as
  an `External` controller (the browser is a client of the persistent server). The old
  browser build was removed (D53). Gate: the same seed headless and through the browser
  runtime gives an identical world hash; 100 players at 60 fps; a stranger can watch a
  seed and point at a story.
- **Society at scale.** The upgrade-swap scam and harassment protection; event storylets
  (self-appearing field bosses, rare spawns, seasonal events as authored interventions);
  relationship band crossings in the chronicle; 1,000 players inside the budget
  ([PERF.md](PERF.md)). Gate: the emergence checklist passes at 1,000 players across ten
  floors.
- **The JRPG slice.** Floors 1 to 3 from login to the floor 3 clear, as the human: a
  spatial layer, the human's seat in the battle engine (the same fights with one decider
  replaced), a director that recognises rather than manufactures, a quest journal from
  offer storylets, dialogue as the speech-act menu, wall-paced shared time. Gate:
  playtesters recount a story nobody scripted and want another seed.
- **Depth and scale.** A floor authoring pipeline toward floor 25; a real DSL only if the
  KDL corpus strains ([content-cardinal.md](content-cardinal.md)); 2,000 to 10,000
  players; emergent culture; optional non-authoritative LLM dialogue realization with a
  template fallback. Gate: biographies on floor 20 read as well as on floor 1.
- **The full castle.** The ascent campaign has authored and reviewed floors 11 to 100
  from [CASTLE.md](CASTLE.md). The runtime pack stays at floors 1 to 10 while the frontier
  remains uncalibrated ([campaign](CAMPAIGN-ASCENT-CONTENT.md)). The levels and prices for
  all floors are in [LADDER.md](LADDER.md). Realm lifecycle and admission, chronicle and
  snapshot compaction, and a public benchmark mode where AI agents live in Aincrad also
  remain unbuilt.

## Throughout

- **Budgets**: allocations and time per decision, memory per player, chronicle bytes per
  day, measured by batch ([PERF.md](PERF.md)); determinism is a gate (`make determinism`).
- **Evaluation**: every exit includes reading lives, not only numbers.
- **Decisions**: a change of direction gets an entry in [DECISIONS.md](DECISIONS.md).

## Never

- LLMs as the decision engine of simulated players.
- Protagonist-only causality (rules that check whether a player is human).
- Fidelity or outcomes that depend on what is being watched.
- Dramaturgy that rewrites causality to manufacture drama.
- Content that declares outcomes ("the legendary smith", "the betrayal on day 30").
- Breadth before depth: no floor is listed in `pack.kdl` until the ones below it produce
  lives worth reading. Writing a floor's content ahead of that is allowed (D80).
