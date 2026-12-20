# Working in aincrad2

aincrad2 is the active Rust implementation of a headless-first offline
single-player JRPG: one human participant and 9,999 autonomous adventurers
across 100 floors. Aincrad3 is paused while Goose develops.

**Now:** execute the reorientation in [roadmap](docs/roadmap.md#status).
The old 35-floor hillclimb is paused and its queue is historical evidence.
**C0 scope cleanup is the immediate blocking priority.** Delete retired
multiplayer/client and other obsolete code, dependencies, tooling and docs per
[roadmap](docs/roadmap.md#c0-ruthless-scope-cleanup-first-blocking). Do not
start any other lane until C0 is integrated and verified. Afterwards natural
progression, mobile-oriented performance, player contract and E2E playthroughs
run in parallel; do not gate the player contract on a full natural clear.
Keep routine runs headless. Use `batch --progression-screen` for progression and
`world --no-history` for saved diagnostics. Preserve the existing world/history
HTML renderer and its explicit saved-run export for the owner's personal use;
no rendering or visual checks on the routine headless path. Remove obsolete
client, server-only and SDK/MCP surfaces in C0. No app shell, graphical
implementation or multiplayer expansion. The typed player contract and headless
CLI are active after C0. Use `make quick` plus focused regressions for edits. Reserve broad manual gates for qualification. The project
[charter](docs/charter.md) owns scope. The original final targets are unchanged, but
first feasibility is not final acceptance.

One integrator owns shared interfaces, workspace and integration. Use disjoint
worktrees, small tested merges and finite resource budgets. The owner authorizes
ordinary implementation and experiment choices within the new roadmap; no separate
owner approval for each probe. Do not dispatch the old campaign, loosen final targets,
reopen unchanged rejected mechanisms or launch unbounded runs. Use the existing
tooling; no new orchestration or formal-proof infrastructure. Record exact identities,
failed checks and meaningful outcomes, not progress bureaucracy.

Roadmap owns sequencing; [TODO](TODO.md) owns findings, [BACKLOG](docs/BACKLOG.md)
deferred work, and [DECISIONS](docs/DECISIONS.md) historical decisions. When those
historical instructions conflict with the 2026-12-20 roadmap, the roadmap controls
work scope and sequencing. Correctness contracts remain binding.

## Invariants

- Determinism: code, content fingerprint, seed and input log reproduce a run; causal code uses keyed randomness and integer arithmetic ([architecture](docs/architecture.md), [numeric envelope](docs/NUMERIC-ENVELOPE.md)).
- Agents decide from subjective `AgentView`s; only resolvers and observation code read world truth ([architecture](docs/architecture.md), [protocol](docs/protocol.md)).
- Decisions return a `Turn`; `World::apply` validates and mutates it ([protocol](docs/protocol.md), [architecture](docs/architecture.md)).
- Each verb has one content definition, action type and resolver shared by simulated and external controllers ([protocol](docs/protocol.md), [STRUCTURE](docs/STRUCTURE.md) §8).
- The human and headless playtest controllers use the same high-level player
  contract, subject to ordinary verbs, consent and subjective views. No special
  rules, direct world mutations or privileged information ([protocol](docs/protocol.md)).
- Session time advances only on explicit play or authorized bounded plans; UI,
  wall clock and observation queries do not affect causal state.
- Content IDs are dense within a pack; runs and snapshots require the matching content fingerprint ([STRUCTURE](docs/STRUCTURE.md) §4, [content compiler](docs/content-cardinal.md)).

## Commands

`make help` lists targets; `make check` runs static determinism checks; `make quick` adds exact core simulation and experiment tests; `make test` runs all Rust tests; `make determinism` checks replay; `make ci` is the complete gate. See [local operations](docs/OPERATIONS.md) for focused commands, release and realm procedures.

## Memory

Historical workload sizes below are admission estimates, not a requirement to run the old campaign.

All lanes share one simulation-worker pool; `A2_WORKERS` is a per-process limit, not a host-wide scheduler. Before a wave, count other workloads and measure a representative worker, including its end-of-run metric extraction. On Linux, effective RAM is the lower of host RAM and the applicable cgroup memory limit; effective CPUs also obey affinity/cpuset and CPU quota. Account for current use and reserve at least 20 percent of that capacity for the host and other work. On other hosts use the corresponding available limits. The recorded 64 GiB host has eight performance cores. A 35-floor screen exceeded 16 GiB per worker: reserve 24 GiB per worker until a lower peak is demonstrated, so at most two such jobs run together on that host, fewer if other work needs the memory. A smaller cloud allocation may admit zero heavy workers; that is a capacity gap, not a balance result. Eight light jobs are a reference-host ceiling only when their measured peaks fit; never give each agent eight workers. Builds and metric extraction count too.

Watch resident size and swap throughout the run (`ps -axo rss,etime,args | rg 'worldlab|a2-server|cargo'`; on macOS `sysctl vm.swapusage`, on Linux `/proc/meminfo` and the applicable cgroup's usage, limits and OOM counters). The coordinator stops only its own recorded process groups when the campaign crosses its allocation, memory headroom is exhausted, swap grows, or its declared disk reservation is exhausted. On the recorded host, keep campaign RSS at or below 50 GiB as well. Derive disk admission from the selected workload's expected output and a free-space reserve; 40 GiB is the recorded large-run host's reserve, not a prerequisite for a cloud edit check or screen-only probe. Do not kill unrelated worldlab processes. Reduce slots and resume from verified artifacts rather than restart a whole wave. A run left unwatched is not verified. Shared-host timings are labeled; paired CPU/scaling ratios and deterministic counters can guide work while absolute latency claims remain pending.

Disk is finite too. `--metrics-only` still saves every run, with a world snapshot each day: about 40 GiB a seed at 10,000 people over twenty floors and 150 days, and 85 GiB for the eight-seed ten-floor screen. Use `--progression-screen` for progression checks or `--screen` for full metrics. Both retain the request, per-seed outcomes and aggregate metrics without snapshots. Save runs only to diagnose them; share the verified diagnostic runs and checkpoints required by the active queue across lanes. Once a batch is decided, retain its identities, metrics, logs and candidate patch before trimming unneeded bulk snapshots.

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
