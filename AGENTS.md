# Working in aincrad2

aincrad2 is the active Rust implementation of a persistent shared JRPG realm simulation. Aincrad3 is paused while Goose develops.

**Now:** hillclimb the balance goals unattended at 10,000 people ([D255](docs/DECISIONS.md#d255--delegate-the-balance-campaign-to-cloud-agents), [D254](docs/DECISIONS.md#d254--run-targeted-experiments-in-parallel), [ROADMAP](docs/roadmap.md#campaign-10000-person-balance)). The campaign is active; the 2026-11-12 winddown is superseded. The immediate bottleneck is the 35-floor world's frontier around floors 22 to 26. One integrator dispatches independent mechanism lanes in separate worktrees, with a shared compute budget and a short result deadline. Read the executable command recipes and orchestration queue in [experiments](experiments/README.md#rapid-tuning-campaign) and [rapid-tuning.json](experiments/rapid-tuning.json); the queue is a work specification, not a `worldlab matrix` input.

Start with a focused exposure check and a two-seed, one- or two-day diagnostic; extend to ten simulated days only when the next transition needs it. Only promising, implemented mechanisms earn four- and eight-seed screens and fresh confirmation. Judge the affected stage with paired effects and a predeclared useful effect; earlier floors are regression checks. A raw between-seed spread, an unrelated checkpoint's changed hash, and improvement in every secondary metric are not acceptance rules. `time-from` alone is a timing/progression probe: it retains the saved pack, its `--tuning` changes only tuning and curves, and it does not report deaths or explicitly check invariants. Require a validated diagnostic or fresh `batch --screen` before promotion.

[D207](docs/DECISIONS.md#d207--clear-aincrad-at-canons-pace)'s pace, [D249](docs/DECISIONS.md#d249--deaths-are-a-floor-not-a-ceiling)'s mortality minimum, determinism and truthful subjective views remain binding. [D246](docs/DECISIONS.md#d246--tune-up-to-a-hundred-floors-in-steps)'s 10/20/35/50/75/100-floor gates judge integrated candidates, not every probe. Speed work runs beside tuning under [D253](docs/DECISIONS.md#d253--make-one-seed-faster-while-tuning-continues); prioritize changes that shorten measured experiment turnaround. Existing speed budgets still apply. The battle expansion is done; the playable Tolbana MVP is complete and parked ([TOLBANA-MVP](docs/SCENES.md), [TOLBANA-MVP-RESULTS](docs/TOLBANA-MVP-RESULTS.md)). `packages/sdk/` and the history page (`crates/worldlab/src/report/`) stay frozen except for required compatibility and generated protocol types.

Record a measurement in its commit body. Keep each experiment's plan, patch identity, paired metrics, failures and verdict in compact machine-readable evidence; retain rejected mechanisms so another lane does not repeat them. Change a doc only when the contract or current state it owns changes; do not add a doc, section or row per experiment.

Roadmap: [docs/roadmap.md](docs/roadmap.md) holds all current and future work; its Status is the resume point. Read the owning topic before changing it. [TODO](TODO.md) owns prioritized findings, [BACKLOG](docs/BACKLOG.md) retains deferred design and qualification context, and [DECISIONS](docs/DECISIONS.md) records decisions.

## Unattended campaign authority

The owner's 2026-11-20 instruction delegates implementation, balance mechanisms, experiment order, finite run budgets, evidence review, candidate rejection/promotion, and direct commits and pushes to the integrator. Choose and record those decisions without asking the owner. This includes the named diagnostics, 2/4/8-seed selection, fresh confirmation, earlier-stage regression checks, D246 stages, final fresh-seed reliability and required integration checks when earned. Broad runs are selected explicitly and costed first; they are never an automatic fallback for a small edit. Generic skill rules requesting new permission for each Full run do not override this campaign authority.

Preserve the game targets and invariants below, required measurement claims and test budgets. Agents may change the means, including gameplay and representation within those contracts; they may not relax a target, hide a failed guardrail, reuse exposed holdouts as fresh evidence, or relabel incomplete evidence as accepted. The integrator can obtain independent agent review; landing does not wait for an owner review. Historical rejected arms stay rejected. New evidence and a different predeclared mechanism may reopen a question without reopening an unchanged failed arm.

Continue after each accepted or rejected experiment. A 60-minute wave is a decision/checkpoint boundary, not the end of the campaign. Keep the accepted revision and input identities, completed and unfinished seed jobs, rejected hypotheses, next concrete command and its budget durable in the campaign evidence. On a new cloud host, rebuild matched baselines locally; historical `/Users/josh/` paths and `usr` tooling are optional provenance, not prerequisites. Cancel the old closeout only if that host actually has it. A busy host, unavailable large-run capacity, or a parked speed candidate leaves that work pending while diagnosis, correctness, smaller probes or memory work continue. Checkpoints let the next invocation resume; they do not restart a terminated cloud agent.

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

All lanes share one simulation-worker pool; `A2_WORKERS` is a per-process limit, not a host-wide scheduler. Before a wave, count other workloads and measure a representative worker, including its end-of-run metric extraction. On Linux, effective RAM is the lower of host RAM and the applicable cgroup memory limit; effective CPUs also obey affinity/cpuset and CPU quota. Account for current use and reserve at least 20 percent of that capacity for the host and other work. On other hosts use the corresponding available limits. The recorded 64 GiB host has eight performance cores. A 35-floor screen exceeded 16 GiB per worker: reserve 24 GiB per worker until a lower peak is demonstrated, so at most two such jobs run together on that host, fewer if other work needs the memory. A smaller cloud allocation may admit zero heavy workers; that is a capacity gap, not a balance result. Eight light jobs are a reference-host ceiling only when their measured peaks fit; never give each agent eight workers. Builds and metric extraction count too.

Watch resident size and swap throughout the run (`ps -axo rss,etime,args | rg 'worldlab|a2-server|cargo'`; on macOS `sysctl vm.swapusage`, on Linux `/proc/meminfo` and the applicable cgroup's usage, limits and OOM counters). The coordinator stops only its own recorded process groups when the campaign crosses its allocation, memory headroom is exhausted, swap grows, or its declared disk reservation is exhausted. On the recorded host, keep campaign RSS at or below 50 GiB as well. Derive disk admission from the selected workload's expected output and a free-space reserve; 40 GiB is the recorded large-run host's reserve, not a prerequisite for a cloud edit check or screen-only probe. Do not kill unrelated worldlab processes. Reduce slots and resume from verified artifacts rather than restart a whole wave. A run left unwatched is not verified. Shared-host timings are labeled; paired CPU/scaling ratios and deterministic counters can guide work while absolute latency claims remain pending.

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
| Battle engine, status, authoring, grammar and narration | [BATTLE](docs/BATTLE.md), [STATUS](docs/BATTLE.md#historical-battle-qualification), [AUTHORING](docs/battle/AUTHORING.md), [GRAMMAR](docs/battle/GRAMMAR.md), [NARRATION-EXAMPLES](docs/battle/NARRATION-EXAMPLES.md) |
| Story recognition, storylets and house style | [STORY](docs/STORY.md), [STORYLETS](docs/STORYLETS.md), [STORY-STYLE](docs/STORY-STYLE.md) |
| Run inspection, experiments, reports and history page | [worldlab](docs/worldlab.md), [DESIGN-SYSTEM](docs/DESIGN-SYSTEM.md), [experiments](experiments/README.md) |
| Playable Tolbana MVP, scene contracts, 2D client | [TOLBANA-MVP](docs/SCENES.md), [D223](docs/DECISIONS.md#d223--the-tolbana-mvp-is-a-server-backed-2d-jrpg) |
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
| `crates/help/` | Owned-tool help footer and help-contract checks shared by the command-line tools |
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
