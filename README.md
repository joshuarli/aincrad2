# aincrad2

A single-player JRPG set inside a simulated MMORPG, a death game in the
floating castle of Aincrad, where almost everyone you meet is an autonomous
simulated *player*, not an NPC. They have beliefs that can be wrong, goals that
last weeks, promises they keep or break, friends, grudges, careers, and one life.
The human is mechanically just another one of them.

> The authored world is the grammar. The simulation writes the history.

## Status

One KDL tree compiles into the world, battle, narration, story, codex and telling
packs. Ten floors are built; the standard exercise run is 200 people on three floors.
The simulation is deterministic and covers cognition, knowledge, social commitments,
the economy, guilds, renown, nerve, relationships and the bosses; every fight is a
real fight in the battle engine, told from its log. A run is read through the offline
HTML history `make run` writes, and ends at the first clear, everyone dying, or the
day cap. The project is native tools only for now: the browser build, the MCP server
and the generated TypeScript/JSON Schema contracts were removed during prototyping
([D53](docs/DECISIONS.md)).

The human 100-biography review and the scripted external replay remain pending
([success criteria](docs/worldlab.md#success-criteria)). What is left to do is in
[docs/ROADMAP.md](docs/ROADMAP.md).

```
make setup     # once (installs the pinned Rust toolchain)
make help      # everything else
make ci        # the gate a change must pass: check, test, determinism, battle suites
make run       # simulate 90 days and write runs/run.*/history.html (SEED=n, DAYS=n)
# Optional detailed choice scores: target/iteration/worldlab keep-decisions runs/run.…
```

## Headless tools

```sh
cargo run -p a2-cardinal -- build content --out /tmp/floor1.pack
cargo run -p a2-worldlab -- run --seed 1 --output runs/seed-1
cargo run -p a2-worldlab -- summary runs/seed-1
cargo run -p a2-worldlab -- sample runs/seed-1 --alive 5 --dead 5 --why
cargo run -p a2-worldlab -- verify runs/seed-1
cargo run -p a2-worldlab -- batch --seeds 1..10 --output runs/baseline
cargo run -p a2-worldlab -- compare runs/baseline runs/variant
cargo run -p a2-worldlab -- play --as 0 --seed 1 --output runs/human
```

`worldlab --help`, `battlelab --help` and `a2-cardinal --help` list every command.
Run output paths must be new directories.

## Documents

| Doc | What it covers |
|---|---|
| [docs/VISION.md](docs/VISION.md) | Thesis, design principles, what "working" means |
| [docs/ROADMAP.md](docs/ROADMAP.md) | What is left to do, and later directions |
| [docs/DECISIONS.md](docs/DECISIONS.md) | Decisions made so far and why |
| [docs/STRUCTURE.md](docs/STRUCTURE.md) | Workspace layout, crate graph, boundaries, formats and versions, Makefile |
| [docs/PORTABILITY.md](docs/PORTABILITY.md), [NUMERIC-ENVELOPE.md](docs/NUMERIC-ENVELOPE.md) | Arithmetic, parsing, capacity and template contracts a port must keep; per-field widths and overflow policy |
| [docs/architecture.md](docs/architecture.md) | Simulation core: time, scheduler, state, numbers, RNG, determinism, storage, memory budget |
| [docs/agents.md](docs/agents.md) | Agent cognition: traits, goals, careers, methods, intentions, replanning |
| [docs/knowledge-and-social.md](docs/knowledge-and-social.md) | Facts and beliefs, gossip, relationships, commitments, parties |
| [docs/RELATIONSHIPS.md](docs/RELATIONSHIPS.md), [GUILDS.md](docs/GUILDS.md), [RENOWN.md](docs/RENOWN.md) | Courtship and marriage; bands and guilds; deeds, fame, karma, luck, crime |
| [docs/STRESS.md](docs/STRESS.md), [TEMPO.md](docs/TEMPO.md), [WHIMSY.md](docs/WHIMSY.md) | Nerve; how a fight swings; moments and the journal |
| [docs/STORY.md](docs/STORY.md), [STORYLETS.md](docs/STORYLETS.md) | Story recognition and the telling; offer storylets |
| [docs/BATTLE.md](docs/BATTLE.md) | The battle system: model, narration, persistence, the world boundary, checks |
| [docs/battle/AUTHORING.md](docs/battle/AUTHORING.md), [NARRATION-EXAMPLES.md](docs/battle/NARRATION-EXAMPLES.md) | How to author battle content; reading a battle telling |
| [docs/protocol.md](docs/protocol.md) | Controllers, lockstep, the text client |
| [docs/worldlab.md](docs/worldlab.md) | Chronicle, biographies, causal inspection, experiments, evaluation, the report |
| [docs/content-cardinal.md](docs/content-cardinal.md) | Cardinal: the content tree, KDL, verbs, the compiler |
| [docs/CONTENT.md](docs/CONTENT.md) | The ten floors as built, how a floor is made, the voice, what is open |
| [docs/CASTLE.md](docs/CASTLE.md), [docs/floors/](docs/floors/) | The castle and its floors: the rules of the setting, and a book per floor |
| [docs/floor1.md](docs/floor1.md) | The Floor 1 world: places, bodies, economy, the boss |
| [docs/ICONS.md](docs/ICONS.md) | Icons: shapes, materials, recipes |
| [docs/TUNING.md](docs/TUNING.md), [BALANCE.md](docs/BALANCE.md), [BALANCE-MARKERS.md](docs/BALANCE-MARKERS.md) | How to tune; the current settings and why; what a working world looks like as numbers |
| [docs/PERF.md](docs/PERF.md), [INSTRUMENTATION.md](docs/INSTRUMENTATION.md) | Performance budgets; inspecting a stalled world |
| [experiments/README.md](experiments/README.md) | Content overlays and the batch report scripts |
| [AGENTS.md](AGENTS.md) | Engineering invariants for anyone (human or AI) writing code here |
