# Roadmap

What is left to do, in the order it is meant to happen. What exists is in the
subsystem docs; why it is shaped as it is is in [DECISIONS.md](DECISIONS.md).

## Release runtime and the pinned port reference

Owner sequencing decisions, 2026-10-10:

M1 is approved. Calibration, deterministic sessions, retained live encounters and
the local durable server milestones M2–M5 are engineering-complete in Aincrad2;
[the evidence packet](RELEASE-M2-M5-EVIDENCE.md) retains bounded tests and the
inherited morale failure. Aincrad3 foundation work remains pinned to M1. Re-pin
the live runtime only after committing and reviewing this tested Rust reference.
World qualification and intentional rebalancing remain deferred.

1. **Finish Rust portability and verification.** The numeric handoff is implemented;
   [bounded seven-day and snapshot/replay evidence](BOUNDED-PORTABILITY-EVIDENCE.md)
   is recorded. Two full `make ci` gates ran; the
   [engineering evidence](RELEASE-M2-M5-EVIDENCE.md) records remaining failures and
   focused fixes. CI covers
   software correctness, reproducibility and battle checks; it does not execute
   the twenty-seed world qualification below or impose its world-clear rates.
2. **Release-artifact M1 in Aincrad2 is approved.** Follow
   [the release-runtime campaign](../aincrad2-release-runtime-campaign.md#6-m1--first-class-release-artifact-consumed-by-worldlab)
   to freeze the six packs, support source-free execution and retain self-contained
   saved runs. This is preparation for the port, not a balance campaign. Later
   scheduler, server and deployment milestones are not prerequisites for it.
3. **Complete the Goose reimplementation in sibling `../aincrad3`.** Its
   [port plan](../../aincrad3/docs/PORTING.md) and
   [architecture](../../aincrad3/docs/ARCHITECTURE.md) govern the candidate.
   Aincrad2 remains the pinned executable reference. M0 probes are complete within
   their recorded scope; [the measured report](../../aincrad3/evidence/m0/REPORT.md)
   retains the viability and iteration limitations. Full-port implementation and
   cutover are not completed by those probes or by release packaging.
4. **Resume world qualification and intentional rebalancing after the port.**
   Choose the primary implementation at the port's acceptance/cutover gate before
   tuning it. Keep the existing clear-rate, society, difficulty and ablation gates.

During the port, fix reproducible software defects and preserve numeric,
subjective-view, deterministic and replay contracts. Do not tune calibration,
content difficulty, economy or pacing to force qualification or parity results.
Changes to the Rust reference must be committed and evaluated before re-pinning
Aincrad3; the candidate must not chase an unversioned moving reference.

## In flight

Release/runtime engineering through M5 is complete. These reference acceptance items remain
open, subject to the sequence above:

1. **Cooking overhaul: acceptance.** The world eats what its cooks make: three tiers of
   food, the carry rule, kitchens, hosting, counters (houses, stalls, bars), taverns and
   breweries, hunting, gardening, apprenticeship and the extensions are built and
   merged. What is not accepted is listed in the final report of
   [COOKING-OVERHAUL.md](COOKING-OVERHAUL.md): the poorest-tenth guard, marker bands that
   are proposals until a run reads them, and evidence that agents use each extension.
2. **Battle audit.** Findings, the acceptance matrix and what is still missing are
   [BATTLE-SYSTEM-AUDIT.md](BATTLE-SYSTEM-AUDIT.md) and
   [battle/AUDIT-COMPLETION-REVIEW.md](battle/AUDIT-COMPLETION-REVIEW.md). A battle
   rebalancing pass is deferred until after Goose cutover; preserve the current
   mechanics while completing evidence-backed correctness repairs.
3. **The Goose port in Aincrad3.** Rust preparation and M0 probes have evidence
   ([PORTABILITY-HANDOFF.md](PORTABILITY-HANDOFF.md),
   [Aincrad3](../../aincrad3/README.md)); the full reimplementation remains open.
   Follow the sequence above before balance acceptance work.

## Qualify the world

Deferred until the Goose port and cutover are accepted. These gates remain
required; they are not part of the current portability or release-artifact work.

No candidate has passed these gates ([BALANCE.md](BALANCE.md) records where the world
stands). Each stage uses the shipped pack, no easing overlay and the stall rule on, and
is judged first with three paired seeds (smoke), then eight (screen); the gate itself is
read on twenty fresh seeds, with its interval.

1. **Three floors, 200 people, solid.** Guilds are the main source of cooperative
   strength against bosses. Verify membership and consent, supplies, standards, command
   authority, shared fights and their recorded consequences, then judge autonomous guild
   formation and boss progress across seeds.
2. **Five floors, 500 people.** At least 18 of 20 fresh seeds clear floor 5 within 90
   days. Freeze the candidate before qualifying.
3. **Ten floors, 1,000 people.** At least 18 of 20 fresh seeds clear floor 10 within
   180 days. A clear must leave a functioning society and a viable surviving front; a
   solo boss win proves nothing about guild strength.

**The aim is harmony, not ease.** A clear is the last step of a chain: people leave
town, train without dying, turn earnings into gear, learn the way, find each other,
muster, win, and are still alive and willing for the next floor. A gate is met by
repairing the weakest link, not by lowering what the boss asks. Three rules hold that
line:

- **A difficulty budget.** The battlelab bands for a reference party are frozen when a
  stage starts. A change that moves one is a difficulty change, is listed as such, and
  needs battlelab evidence that a prepared party of the size and level the boss asks for
  was outside its band. It is the last kind of change tried.
- **Every adopted change is classed**: mechanical fix, knowledge and coordination,
  economy, pacing content, or difficulty. A stage passed mostly on difficulty has not
  passed.
- **Every subsystem earns its place.** With a subsystem ablated, the world must clear
  later, less reliably or at a higher cost in lives. A subsystem whose removal changes
  nothing, or helps, is a finding to act on.

**A sound clear** is one where the raid met the boss's authored asks, the front that
remains the day after still meets the next boss's roster ask with people fit to fight,
no mechanical failure is open in that run, and the same thing happens across the seed
set. One lucky raid that spends the front is a failed clear that happened to win.

The method is [TUNING.md](TUNING.md); the numbers a working world shows are
[BALANCE-MARKERS.md](BALANCE-MARKERS.md); reading a stalled world is
[INSTRUMENTATION.md](INSTRUMENTATION.md). Reference battle scenarios for floors 2 and 3
beside the `floor1-*` ones are still owed, and the second stage does not start tuning
without them. Open items of each subsystem are at the end of its doc
([GUILDS](GUILDS.md#10-open), [RENOWN](RENOWN.md#9-open),
[RELATIONSHIPS](RELATIONSHIPS.md#9-open), [WHIMSY](WHIMSY.md#open),
[STORY](STORY.md#8-open), [CONTENT](CONTENT.md#4-open), [CASTLE](CASTLE.md#12-open),
[TUNING](TUNING.md#open), [BALANCE](BALANCE.md#open),
[BALANCE-MARKERS](BALANCE-MARKERS.md#open)).

## The rest of the frontier

Floors 1 to 10 are built; floors 4 to 10 are not calibrated, and the exercise overlay
still eases some numbers that must be set properly. Not built:

- **Builds.** Weapon and support skills competing for slots, named techniques and a
  loadout chosen from them, build nodes from skills and gear, kinds of tempering.
- **The raid as a campaign.** What a labyrinth holds, scouting that can be wrong, a
  briefing, assigned tasks, blame; quest graphs that run across floors, one of them the
  elf war.
- **Relationship roles** recognised from history, and **local markets** whose prices
  move.
- **Floor-specific turns** (floor 4's water fares, floor 7's second road, the katana
  opening) and one col ladder for prices, rents and kill rewards.

[CONTENT.md](CONTENT.md#4-open) lists what each of these asks of content.

## After

Longer-term directions after port cutover and world qualification. They are not
prerequisites for the native Goose port; its accepted plan governs implementation.

- **The observer.** Make the living floor visible without letting visibility touch
  causality. The browser build, the MCP server, the generated TypeScript and JSON Schema
  contracts and the projection layout were removed during prototyping
  ([D53](DECISIONS.md)); their return needs a browser/runtime design for the accepted implementation,
  a read-only projection, a renderer, one inspector panel and browser play with the
  human as an `External` controller. Select that design after Goose cutover; the browser is a client of the persistent server; the old
  Rust/Wasm authority direction is superseded. Gate:
  the same seed headless and through the browser runtime gives an identical world hash;
  100 players at 60 fps; a person who has never seen the project can watch a seed and
  point at a story.
- **Society at scale.** Fraud that needs its own mechanism (the upgrade-swap scam) and
  harassment protection; event storylets (field bosses that appear on their own, rare
  spawns, seasonal events as authored interventions triggered by world state);
  relationship band crossings in the chronicle so `held-for` predicates work; 1,000
  players inside the performance budget ([PERF.md](PERF.md)). Gate: the emergence
  checklist still passes at 1,000 players across ten floors.
- **The JRPG slice.** Floors 1 to 3 from login to the floor 3 clear, as the human: a
  spatial layer, the human's seat in the battle engine (the pause API as an interface,
  so their fights are the same fights with one decider replaced), a director that
  recognises rather than manufactures ([STORYLETS.md](STORYLETS.md)), a quest journal
  from offer storylets, dialogue as the speech-act menu, wall-paced shared time, presentation
  and persistent-life UX. Gate: playtesters recount a story that happened to them which
  nobody scripted, and want another seed; the simulation's gates still pass with the
  human present.
- **Depth and scale.** A floor authoring pipeline toward floor 25; a real DSL only if
  the corpus of KDL methods, considerations and storylets strains
  ([content-cardinal.md](content-cardinal.md#9-when-to-design-a-real-dsl)); 2,000 to
  10,000 players, with deterministic parallel decision passes if profiling demands;
  emergent culture; optional non-authoritative LLM dialogue realization with a template
  fallback; generative music. Gate: random biographies on floor 20 read as well as on
  floor 1, and societies of 5,000 still produce recognisable individuals.
- **The full castle.** 100 floors, their content written ahead top-down from
  [CASTLE.md](CASTLE.md) and unbuilt until the floors below are calibrated; persistent realm lifecycle and admission; offline experiments may retain
  their terminal floor-clear or all-dead conditions; chronicle and snapshot
  compaction; a public benchmark mode where AI agents live in Aincrad over MCP; browser clients of durable realms.

## Throughout

- **Determinism**: every seed and every battle scenario run twice in separate processes
  and compared (`cargo xtask determinism`); replay of saved runs.
- **Budgets**: allocations and time per decision, memory per player and chronicle bytes
  per day, measured by batch and written into [PERF.md](PERF.md).
- **Evaluation**: every exit includes reading lives, not only numbers.
- **Decisions**: every change of direction gets an entry in [DECISIONS.md](DECISIONS.md).

## Never

- LLMs as the decision engine of simulated players.
- Protagonist-only causality (rules that check whether a player is human).
- Fidelity or outcomes that depend on what is being watched.
- Dramaturgy that rewrites causality to manufacture drama.
- Content that declares outcomes ("the legendary smith", "the betrayal on day 30").
- Building breadth before depth: no floor is listed in `pack.kdl` until the ones below
  it produce lives worth reading. Writing a floor's content ahead of that is allowed
  and planned (D80, [CASTLE.md](CASTLE.md)).
