# aincrad2

A single-player JRPG set inside a simulated MMORPG, a death game in the
floating castle of Aincrad, where almost everyone you meet is an autonomous
simulated *player*, not an NPC. They have beliefs that can be wrong, goals that
last weeks, promises they keep or break, friends, grudges, careers, and one life.
The human is mechanically just another one of them.

> The authored world is the grammar. The simulation writes the history.

## Status

One floor, a hundred simulated players, headless. One KDL tree compiles into a
world, a battle and a narration pack. The simulation is deterministic and covers
cognition, knowledge, social commitments, the economy and the boss; every fight is a
real fight in the battle engine, told from its log. A run is read through the offline
HTML history `make run` writes, and ends at the first clear, everyone dying, or the
day cap. The project is native tools only for now: the browser build, the MCP server
and the generated TypeScript/JSON Schema contracts were removed during prototyping
([D53](docs/DECISIONS.md)). Automatic tavern gossip is deferred.

Implementation is not an MVP verdict: the human 100-biography review and the
scripted external replay remain pending ([success criteria](docs/worldlab.md#success-criteria)).
Next come performance, enrichment, then ten floors ([docs/ROADMAP.md](docs/ROADMAP.md)).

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
| [docs/ROADMAP.md](docs/ROADMAP.md) | The story campaign, remaining frontier plan, and later directions |
| [docs/PERF.md](docs/PERF.md) | Performance measurements and remaining targets |
| [docs/TUNING.md](docs/TUNING.md) | Short balance operating guide and canonical campaign targets |
| [docs/TUNING-DESIGN.md](docs/TUNING-DESIGN.md) | Health metrics, connected diagnosis, parallel experiments and tooling delivery plan |
| [docs/DECISIONS.md](docs/DECISIONS.md) | Decisions made so far and why |
| [docs/STRUCTURE.md](docs/STRUCTURE.md) | Workspace layout, crate graph, boundaries, formats and versions, Makefile |
| [docs/STORYLETS.md](docs/STORYLETS.md) | Storylets: authored situations cast from simulated history (quests, recognition, events) |
| [docs/BATTLE.md](docs/BATTLE.md) | The battle system: model, narration, persistence, the world boundary, checks |
| [docs/battle/STATUS.md](docs/battle/STATUS.md), [AUTHORING.md](docs/battle/AUTHORING.md) | Where the battle system stands; how to author battle content |
| [docs/content/FLOORS-4-10-PROMPT.md](docs/content/FLOORS-4-10-PROMPT.md), [WHIMSY-PROMPT.md](docs/content/WHIMSY-PROMPT.md) | The content requests that are out: what floors 4 to 10 still need, and the words of the whimsy plan |
| [docs/ROADMAP.md](docs/ROADMAP.md) | MVP scope, fixed parameters, success criteria |
| [docs/architecture.md](docs/architecture.md) | Simulation core: time, scheduler, state, numbers, RNG, determinism, storage, memory budget |
| [docs/agents.md](docs/agents.md) | Agent cognition: traits, goals, careers, methods, intentions, replanning |
| [docs/knowledge-and-social.md](docs/knowledge-and-social.md) | Facts and beliefs, gossip, relationships, commitments, parties |
| [docs/floor1.md](docs/floor1.md) | The Floor 1 world: places, bodies, economy, the boss, calibration |
| [docs/content-cardinal.md](docs/content-cardinal.md) | Cardinal: the content tree, KDL, verbs, the compiler |
| [docs/protocol.md](docs/protocol.md) | Controllers, lockstep, the text client |
| [docs/worldlab.md](docs/worldlab.md) | Chronicle, biographies, causal inspection, experiments, evaluation |
| [experiments/README.md](experiments/README.md) | Content overlays and the batch report scripts |
| [AGENTS.md](AGENTS.md) | Engineering invariants for anyone (human or AI) writing code here |
