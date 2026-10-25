# Working in aincrad2

aincrad2 is the active Rust implementation of a persistent shared JRPG realm simulation. Aincrad3 is paused while Goose develops.

**Next task:** none is queued; take the work the user names. The cost-aware verification and performance campaign is closed and its record deleted: do not resume it, rerun its proofs, or reopen rejected speed trials. Release speed stays a known red at about 24.0M µs against 5,000,000 µs, and closing it is a requalification campaign, not a continuation. The biography packet is accepted by [D196](docs/DECISIONS.md#d196--accept-the-diagnostic-biographies-and-stop-the-speed-campaign), and the freeze packet is certified for seeds 1–3 under the owner's scope cut. Progression qualification is under way: three floors with 200 people pass (20 of 20) and five floors with 500 people do not (9 of 20), per [BALANCE](docs/BALANCE.md#open). Run its stages and the manual gates whenever the work needs them. The roadmap owns the separate storytelling prerequisites. The [text-client incident feature](docs/DEEP-SIMULATION.md) and history page-size target are complete; visual acceptance is out of scope. The original deep-simulation implementation is complete; Lean qualification is [paused and incomplete](docs/VERIFICATION-STATUS.md).

Read the owning topic before changing it. [ROADMAP](docs/ROADMAP.md) owns sequencing, [BACKLOG](docs/BACKLOG.md) owns deferred findings, and [DECISIONS](docs/DECISIONS.md) records decisions.

## Invariants

- Determinism: code, content fingerprint, seed and input log reproduce a run; causal code uses keyed randomness and integer arithmetic ([architecture](docs/architecture.md), [numeric envelope](docs/NUMERIC-ENVELOPE.md)).
- Agents decide from subjective `AgentView`s; only resolvers and observation code read world truth ([architecture](docs/architecture.md), [protocol](docs/protocol.md)).
- Decisions return a `Turn`; `World::apply` validates and mutates it ([protocol](docs/protocol.md), [architecture](docs/architecture.md)).
- Each verb has one content definition, action type and resolver shared by simulated and external controllers ([protocol](docs/protocol.md), [STRUCTURE](docs/STRUCTURE.md) §8).
- Human participants are external controllers and receive no special rules ([protocol](docs/protocol.md)).
- Content IDs are dense within a pack; runs and snapshots require the matching content fingerprint ([STRUCTURE](docs/STRUCTURE.md) §4, [content compiler](docs/content-cardinal.md)).

## Commands

`make help` lists targets; `make check` runs static determinism checks; `make quick` is the test subset; `make test` runs all Rust tests; `make determinism` checks replay; `make ci` is the complete gate. See [local operations](docs/OPERATIONS.md) for focused commands, release and realm procedures.

## Memory

A 500-person, five-floor world holds about 4 to 5.5 GiB at day 60 and grows through the run, and `worldlab batch` runs several at once (`A2_WORKERS`). Memory is a shared, finite resource on this host: stay at or under about 80 percent of RAM counting everything else running, and never let swap grow. Before starting any batch, run or test sweep, size the workers from free memory and a measured per-worker figure; while it runs, watch the resident size of every aincrad process (`ps -axo rss,etime,args | rg 'worldlab|a2-server|cargo'`) and swap (`sysctl vm.swapusage`), not only the exit status. If resident size is still climbing past the figure you sized for, or swap moves, stop your own runs first and find out why. A run you left unwatched is a run you did not verify.

## Topics

| Topic | Owner |
|---|---|
| Product direction and limits | [VISION](docs/VISION.md) |
| Crate inventory, dependency boundaries, formats, versions and change checklists | [STRUCTURE](docs/STRUCTURE.md) |
| Simulation state, scheduler, IDs, arithmetic, RNG, persistence and memory budget | [architecture](docs/architecture.md) |
| Controller decisions, observations, wire contract and text client | [protocol](docs/protocol.md) |
| Release artifacts, production, worldlab inputs and bounded decoding | [RELEASE-FORMAT](docs/RELEASE-FORMAT.md), [RELEASE-PRODUCER](docs/RELEASE-PRODUCER.md), [RELEASE-WORLDLAB](docs/RELEASE-WORLDLAB.md), [PACK-DECODING](docs/PACK-DECODING.md) |
| Local realm and development commands | [OPERATIONS](docs/OPERATIONS.md) |
| Numeric portability and engine identity | [PORTABILITY](docs/PORTABILITY.md), [NUMERIC-ENVELOPE](docs/NUMERIC-ENVELOPE.md) |
| Agent cognition, beliefs, gossip, commitments and parties | [agents](docs/agents.md), [knowledge-and-social](docs/knowledge-and-social.md) |
| Relationships, guilds, renown, stress, combat tempo and moments | [RELATIONSHIPS](docs/RELATIONSHIPS.md), [GUILDS](docs/GUILDS.md), [RENOWN](docs/RENOWN.md), [STRESS](docs/STRESS.md), [TEMPO](docs/TEMPO.md), [WHIMSY](docs/WHIMSY.md) |
| Battle engine, status, authoring, grammar and narration | [BATTLE](docs/BATTLE.md), [STATUS](docs/battle/STATUS.md), [AUTHORING](docs/battle/AUTHORING.md), [GRAMMAR](docs/battle/GRAMMAR.md), [NARRATION-EXAMPLES](docs/battle/NARRATION-EXAMPLES.md) |
| Story recognition, storylets and house style | [STORY](docs/STORY.md), [STORYLETS](docs/STORYLETS.md), [STORY-STYLE](docs/STORY-STYLE.md) |
| Run inspection, experiments, reports and history page | [worldlab](docs/worldlab.md), [DESIGN-SYSTEM](docs/DESIGN-SYSTEM.md), [experiments](experiments/README.md) |
| Browser prototype, captures and checks | [BROWSER-PROTOTYPE](docs/BROWSER-PROTOTYPE.md) |
| Content authoring, cards, floors, level and price ladder, castle rules and cooking | [CONTENT](docs/CONTENT.md), [content compiler](docs/content-cardinal.md), [card format](docs/content/card-format.md), [pack prompt](docs/content/pack-prompt.template.md), [LADDER](docs/LADDER.md), [CASTLE](docs/CASTLE.md), [COOKING](docs/COOKING.md), [floor import hazards](docs/floors/FLOOR-BRIEF.md), [floor guides](docs/floors/) |
| Scaling to 10,000 players and 100 floors: measured limits and the order of work | [SCALING](docs/SCALING.md) |
| Tuning, balance, performance, instrumentation and tiered verification | [TUNING](docs/TUNING.md), [BALANCE](docs/BALANCE.md), [BALANCE-MARKERS](docs/BALANCE-MARKERS.md), [PERF](docs/PERF.md), [INSTRUMENTATION](docs/INSTRUMENTATION.md), [VERIFICATION-GATES](docs/VERIFICATION-GATES.md) |
| Development-only formal verification | [workspace](verification/README.md), [status](docs/VERIFICATION-STATUS.md), [contracts](docs/VERIFICATION-CONTRACTS.md), [operations](docs/VERIFICATION-OPERATIONS.md), [matrix captures](docs/VERIFICATION-MATRIX.md), [trust boundaries](docs/VERIFICATION-TRUST.md) |
| Retained review and reading records | [verification source review](docs/VERIFICATION-REVIEW.md), [verification report](verification/REPORT.md), [story reading](docs/story-reading/reader-1.md) |

## Crates

`battlelab check --docs` requires every crate path here and in [STRUCTURE](docs/STRUCTURE.md).

| Path | Role |
|---|---|
| `crates/base/` | IDs, fixed-point math, time, keyed RNG and calibration |
| `crates/allocation-audit/` | Opt-in allocation and phase counters |
| `crates/content/` | Compiled pack types, loading and fingerprints |
| `crates/release/` | Immutable release artifacts and build identities |
| `crates/protocol/` | Controller contract |
| `crates/model/` | Shared state, subjective views and pure reckonings |
| `crates/agent/` | Deterministic decisions over model views |
| `crates/sim/` | World, scheduler, resolvers and battle bridge |
| `crates/runtime/` | Deterministic sessions, plans, inputs and checkpoints |
| `crates/server/` | Wall pacing, PostgreSQL durability and publication |
| `crates/gateway/` | Trusted local HTTP over the existing realm writer |
| `crates/analysis/` | Chronicle queries, biographies and metrics |
| `crates/story/` | Bounded recognition over typed events |
| `crates/battle/` | Battle engine, pack types and doctrine AI |
| `crates/battle-text/` | Battle narration |
| `crates/battlelab/` | Battle CLI, scenarios, sweeps and checks |
| `crates/cardinal/` | KDL compiler, content locks and release producer |
| `crates/cards/` | Content-card checks, schemas, prompts and imports |
| `crates/worldlab/` | Simulation and inspection CLI |
| `xtask/` | Determinism checks, lints and gate orchestration |
