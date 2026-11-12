# Working in aincrad2

aincrad2 is the active Rust implementation of a persistent shared JRPG realm simulation. Aincrad3 is paused while Goose develops.

**Now:** accelerate tuning at 10,000 people through targeted, parallel experiments ([D254](docs/DECISIONS.md#d254--run-targeted-experiments-in-parallel), [ROADMAP](docs/ROADMAP.md#now-tune-at-10000-people)). The campaign is active; the 2026-11-12 winddown is superseded. The immediate bottleneck is the 35-floor world's frontier around floors 22 to 26. One integrator dispatches independent mechanism lanes in separate worktrees, with a shared compute budget and a short result deadline. Read the executable command recipes and orchestration queue in [experiments](experiments/README.md#rapid-tuning-campaign) and [rapid-tuning.json](experiments/rapid-tuning.json); the queue is a work specification, not a `worldlab matrix` input.

Start with a focused exposure check and a two-seed, one- or two-day diagnostic; extend to ten simulated days only when the next transition needs it. Only promising, implemented mechanisms earn four- and eight-seed screens and fresh confirmation. Judge the affected stage with paired effects and a predeclared useful effect; earlier floors are regression checks. A raw between-seed spread, an unrelated checkpoint's changed hash, and improvement in every secondary metric are not acceptance rules. `time-from` alone is a timing/progression probe: it retains the saved pack, its `--tuning` changes only tuning and curves, and it does not report deaths or explicitly check invariants. Require a validated diagnostic or fresh `batch --screen` before promotion.

[D207](docs/DECISIONS.md#d207--clear-aincrad-at-canons-pace)'s pace, [D249](docs/DECISIONS.md#d249--deaths-are-a-floor-not-a-ceiling)'s mortality minimum, determinism and truthful subjective views remain binding. [D246](docs/DECISIONS.md#d246--tune-up-to-a-hundred-floors-in-steps)'s 10/20/35/50/75/100-floor gates judge integrated candidates, not every probe. Speed work runs beside tuning under [D253](docs/DECISIONS.md#d253--make-one-seed-faster-while-tuning-continues); prioritize changes that shorten measured experiment turnaround. Existing speed budgets still apply. The battle expansion is done; the playable Tolbana MVP is complete and parked ([TOLBANA-MVP](docs/TOLBANA-MVP.md), [TOLBANA-MVP-RESULTS](docs/TOLBANA-MVP-RESULTS.md)). `packages/sdk/` and the history page (`crates/worldlab/src/report/`) stay frozen except for required compatibility and generated protocol types.

Record a measurement in its commit body. Keep each experiment's plan, patch identity, paired metrics, failures and verdict in compact machine-readable evidence; retain rejected mechanisms so another lane does not repeat them. Change a doc only when the contract or current state it owns changes; do not add a doc, section or row per experiment.

Read the owning topic before changing it. [ROADMAP](docs/ROADMAP.md) owns sequencing, [TODO](TODO.md) owns prioritized findings, [BACKLOG](docs/BACKLOG.md) retains deferred design and qualification context, and [DECISIONS](docs/DECISIONS.md) records decisions.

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

All lanes share one simulation-worker pool; `A2_WORKERS` is a per-process limit, not a host-wide scheduler. Before a wave, count other workloads, measure a representative worker, and allocate slots within about 80 percent of total RAM and the available CPU cores. The recorded 64 GiB host has eight performance cores. A 35-floor screen exceeded 16 GiB per worker: reserve 24 GiB per worker until a lower peak is demonstrated, so at most two such jobs run together on that host, fewer if other work needs the memory. Eight light jobs are a ceiling only when their measured peaks fit; never give each agent eight workers. Builds and metric extraction count too.

Watch resident size and swap throughout the run (`ps -axo rss,etime,args | rg 'worldlab|a2-server|cargo'`; on macOS `sysctl vm.swapusage`, on Linux `free -m` and `/proc/meminfo`). The coordinator stops only its own recorded process groups when the campaign crosses its allocation, the host's total exceeds 80 percent, swap grows, or free disk falls below 40 GiB. On the recorded host, keep campaign RSS at or below 50 GiB as well. Do not kill unrelated worldlab processes. Reduce slots and resume from verified artifacts rather than restart a whole wave. A run left unwatched is not verified.

Disk is finite too. `--metrics-only` still saves every run, with a world snapshot each day: about 40 GiB a seed at 10,000 people over twenty floors and 150 days, and 85 GiB for the eight-seed ten-floor screen. Screens and checks use `--screen`, which writes only `metrics.json` and `metrics.csv`. Save runs only to diagnose them; share the verified diagnostic runs and checkpoints required by the active queue across lanes. Once a batch is decided, retain its identities, metrics, logs and candidate patch before trimming unneeded bulk snapshots.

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
| Playable Tolbana MVP, scene contracts, 2D client | [TOLBANA-MVP](docs/TOLBANA-MVP.md), [D223](docs/DECISIONS.md#d223--the-tolbana-mvp-is-a-server-backed-2d-jrpg) |
| Historical browser prototype and captures | [BROWSER-PROTOTYPE](docs/BROWSER-PROTOTYPE.md) |
| Content authoring, cards, floors, level and price ladder, castle rules and cooking | [CONTENT](docs/CONTENT.md), [content compiler](docs/content-cardinal.md), [card format](docs/content/card-format.md), [pack prompt](docs/content/pack-prompt.template.md), [LADDER](docs/LADDER.md), [CASTLE](docs/CASTLE.md), [COOKING](docs/COOKING.md), [floor import hazards](docs/floors/FLOOR-BRIEF.md), [floor guides](docs/floors/) |
| Scaling to 10,000 players and 100 floors: measured limits and the order of work | [SCALING](docs/SCALING.md) |
| Tuning, balance, performance, instrumentation and tiered verification | [TUNING](docs/TUNING.md), [BALANCE](docs/BALANCE.md), [BALANCE-MARKERS](docs/BALANCE-MARKERS.md), [PERF](docs/PERF.md), [INSTRUMENTATION](docs/INSTRUMENTATION.md), [VERIFICATION-GATES](docs/VERIFICATION-GATES.md) |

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
