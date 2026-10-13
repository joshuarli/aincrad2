# Working in aincrad2

A deterministic simulation of a game world's people: a Rust monorepo of native tools.
Read `docs/VISION.md` and `docs/ROADMAP.md` before changing anything non-trivial. The
design docs are the spec; if code and docs disagree, fix one of them in the same change
and say which. This file routes; the detail is in `docs/`.

## Hard invariants

The simulation is worthless if any of these break.

1. **Determinism.** `code version + content fingerprint + seed + input log` reproduce a
   run bit for bit (`make determinism`). In the causal crates: no floats, no
   hash-ordered collections, no wall clock or unkeyed randomness. Every draw comes from
   `a2_sim::rng::stream(seed, RngTag, a, b)` and `RngTag` is append-only. Integer
   division goes through the `a2_base::fixed` helpers, overflow is a bug, and ties end in
   ascending ID. [architecture.md](docs/architecture.md) §5, §8, §9;
   [STRUCTURE.md](docs/STRUCTURE.md) §3.
2. **Agents cannot see the world.** `a2-agent` receives a borrowed `AgentView` and returns
   a `Turn`; its production dependency graph cannot reach `a2-sim`, and `a2-model` reaches
   neither. Information in a decision comes from a belief, a perception or the agent's own
   state; only resolvers and observation code read truth. External controllers get an
   owned `a2_protocol::Observation` with the same subjective fields.
   [architecture.md](docs/architecture.md) §6.
3. **Decision and mutation are separate.** `a2_agent::decide_view(&AgentView, &Content)
   -> Turn`; `a2_sim::World::apply(player, turn)` validates against truth and mutates.
4. **One verb, one definition.** A verb is content plus one resolver in `sim::verbs`.
   Heuristic agents and the human client go through the same `Turn`/`Act` types; never
   add a code path only one controller kind can use.
5. **No protagonist exceptions.** The human is a `Controller::External`; no rule checks
   whether a player is human. [protocol.md](docs/protocol.md).
6. **Content IDs are dense within one pack.** Cardinal regenerates the `*.lock` files;
   commit them. Never load a history or snapshot with a different content fingerprint.
   [architecture.md](docs/architecture.md) §4; [content-cardinal.md](docs/content-cardinal.md) §1.

## Conventions

- Typed newtype IDs for everything persistent; no string identity at runtime.
- Individual creature, item and floor values live in content. Application-wide balance
  controls and runtime policy defaults live only in `crates/base/src/calibration.rs`;
  runtime reads compiled pack values, never a profile ([TUNING.md](docs/TUNING.md) §1).
- Fights are resolved only by `a2-battle`, and only `a2_sim::bridge` knows both the world
  and the engine ([BATTLE.md](docs/BATTLE.md)).
- A new verb, chronicle kind, story pattern, piece of per-agent state, protocol type or
  crate has a checklist: [STRUCTURE.md](docs/STRUCTURE.md) §8.
- One thing is one file in `content/`; bump `PROTOCOL_VERSION` or `PACK_FORMAT` on any
  change that makes an old file misread ([STRUCTURE.md](docs/STRUCTURE.md) §4).
- No formatter anywhere: add no rustfmt config, `cargo fmt` or format targets. Clippy is
  not a gate and nobody is asked to clear its warnings.

## Commands and verification

`make help` lists everything. There is no CI service: `make ci` (`check`, `test`,
`determinism` and the battle suites) is the gate. `make quick` (about two minutes) is the
cheap subset of `make test`. Run one test as [OPERATIONS.md](docs/OPERATIONS.md)
("Development loop") says: a `-p` selection rebuilds every dependency.

Verify changed behavior with focused tests and reuse existing artifacts. Run
workspace-wide tests or `make ci` only for an explicit request or a specific integration
risk that focused checks leave uncovered, and state the reason first. The complete gate
is required before claiming full gate success.

Determinism stores no pinned hashes, so an intentional behavior change needs no
acknowledgement step. Judge it with `worldlab batch` over three seeds (its default) and
`worldlab compare`; one seed smoke-tests a merge and judges nothing.

## Where to look

| Topic | Read |
|---|---|
| Thesis and principles; what is left; the decision log | [VISION](docs/VISION.md), [ROADMAP](docs/ROADMAP.md), [DECISIONS](docs/DECISIONS.md) |
| Crate layout, dependency boundaries, formats and versions, Makefile, checklists | [STRUCTURE](docs/STRUCTURE.md) |
| Simulation core: time, scheduler, state, IDs, numbers, RNG, determinism, storage, memory budget | [architecture](docs/architecture.md) |
| Controllers, wire format, lockstep, the text client | [protocol](docs/protocol.md) |
| Releases, bounded pack decoding, the local realm server, the development loop | [RELEASE-FORMAT](docs/RELEASE-FORMAT.md), [RELEASE-PRODUCER](docs/RELEASE-PRODUCER.md), [RELEASE-WORLDLAB](docs/RELEASE-WORLDLAB.md), [PACK-DECODING](docs/PACK-DECODING.md), [OPERATIONS](docs/OPERATIONS.md) |
| What a port must preserve; the arithmetic envelope (hashed into the engine identity: edit only deliberately) | [PORTABILITY](docs/PORTABILITY.md), [NUMERIC-ENVELOPE](docs/NUMERIC-ENVELOPE.md) |
| Agent cognition; facts, beliefs, gossip, commitments, parties | [agents](docs/agents.md), [knowledge-and-social](docs/knowledge-and-social.md) |
| Courtship and marriage; guilds; deeds, fame and crime; nerve; fight tempo; moments and the journal | [RELATIONSHIPS](docs/RELATIONSHIPS.md), [GUILDS](docs/GUILDS.md), [RENOWN](docs/RENOWN.md), [STRESS](docs/STRESS.md), [TEMPO](docs/TEMPO.md), [WHIMSY](docs/WHIMSY.md) |
| The battle system, its status, authoring, grammar and narration | [BATTLE](docs/BATTLE.md), [STATUS](docs/battle/STATUS.md), [AUTHORING](docs/battle/AUTHORING.md), [GRAMMAR](docs/battle/GRAMMAR.md), [NARRATION-EXAMPLES](docs/battle/NARRATION-EXAMPLES.md) |
| Story recognition and the telling; offer storylets; house style | [STORY](docs/STORY.md), [STORYLETS](docs/STORYLETS.md), [STORY-STYLE](docs/STORY-STYLE.md) |
| Inspecting runs: chronicle, biographies, causal tracing, experiments, the history page | [worldlab](docs/worldlab.md), [DESIGN-SYSTEM](docs/DESIGN-SYSTEM.md), [experiments/README](experiments/README.md) |
| The content compiler, KDL, the content tree, content cards | [content-cardinal](docs/content-cardinal.md), [card-format](docs/content/card-format.md), [pack-prompt.template](docs/content/pack-prompt.template.md) |
| The floors as built, the castle's rules, cooking; a book per floor | [CONTENT](docs/CONTENT.md), [CASTLE](docs/CASTLE.md), [COOKING](docs/COOKING.md), [floors/](docs/floors/) |
| Tuning, current balance settings, what a working world looks like as numbers | [TUNING](docs/TUNING.md), [BALANCE](docs/BALANCE.md), [BALANCE-MARKERS](docs/BALANCE-MARKERS.md) |
| Performance budgets; inspecting a stalled world | [PERF](docs/PERF.md), [INSTRUMENTATION](docs/INSTRUMENTATION.md) |
| Dated records: campaigns and reader reports | `docs/CAMPAIGN-*.md`, [story-reading/](docs/story-reading/reader-1.md) |

## Layout

```
crates/base       a2-base: IDs, fixed-point, time, keyed RNG
crates/allocation-audit a2-allocation-audit: opt-in native allocation and phase counters
crates/content    a2-content: compiled pack types, load, fingerprint
crates/release    a2-release: verified immutable six-pack artifacts and build identities
crates/protocol   a2-protocol: the controller contract
crates/model      a2-model: shared state, subjective views, pure reckonings
crates/agent      a2-agent: deterministic decisions over model views
crates/sim        a2-sim: world, scheduler, resolvers, bridge
crates/runtime    a2-runtime: deterministic sessions, plans, timed inputs and checkpoints
crates/server     a2-server: wall pacing, fenced PostgreSQL durability and committed publication
crates/analysis   a2-analysis: chronicle queries, bios, metrics
crates/story      a2-story: bounded recognition over typed chronicle events
crates/battle     a2-battle: battle engine, pack types, doctrine AI
crates/battle-text a2-battle-text: battle narration, beats, prose
crates/battlelab  battlelab CLI: scenarios, sweeps, checks, bench
crates/cardinal   a2-cardinal: KDL → pack compiler, content ID locks
crates/cards      a2-cards: content-card checking, schemas, prompts and imports
crates/worldlab   worldlab CLI
xtask/            determinism, lint-floats, lint-banned, ci
calibration/      baseline calibration profile, an example grid and the parameter catalogue
tools/            build-time engine identity source, release acceptance script, slow-tests.txt (tests `make quick` skips)
scripts/          refs.sh (reference runs), sample-run.sh (profiler wrapper of `make run`), visual/ (history-page harness)
content/          one KDL tree for every pack; layout in docs/content-cardinal.md §1
experiments/      content overlays, batch configs and report scripts
tests/battle      battle scenarios and a test-only rules layer (KDL)
tests/cards       a small card pack the card checker's tests and the pack prompt use
tests/conformance protocol wire fixtures the protocol tests round-trip
docs/             design docs; "Where to look" above routes to them
```
