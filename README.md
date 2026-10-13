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
HTML history `make run` writes. Releases freeze the six packs into an immutable
artifact that sessions and a local durable server execute without the compiler. The
project is native tools only: the browser build and the MCP server were removed (D53).
What is left is in [docs/ROADMAP.md](docs/ROADMAP.md).

```
make setup     # once (installs the pinned Rust toolchain)
make help      # everything else
make quick     # about two minutes: everything compiles, core crates' tests run
make ci        # the gate a change must pass: check, test, determinism, battle suites
make run       # simulate 90 days and write runs/run.*/history.html (SEED=n, DAYS=n)
# Optional detailed choice scores: target/iteration/worldlab keep-decisions runs/run.…
```

## Headless tools

```sh
cargo run -p a2-cardinal -- build content --out target/content/world.pack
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
| [docs/VISION.md](docs/VISION.md), [ROADMAP.md](docs/ROADMAP.md), [DECISIONS.md](docs/DECISIONS.md) | Thesis and principles; what is left; the decision log |
| [docs/STRUCTURE.md](docs/STRUCTURE.md) | Crate layout, dependency boundaries, formats and versions, Makefile |
| [docs/architecture.md](docs/architecture.md) | Simulation core: time, scheduler, state, numbers, RNG, determinism, storage, memory budget |
| [docs/protocol.md](docs/protocol.md) | Controllers, lockstep, the text client |
| [docs/RELEASE-FORMAT.md](docs/RELEASE-FORMAT.md), [RELEASE-PRODUCER.md](docs/RELEASE-PRODUCER.md), [RELEASE-WORLDLAB.md](docs/RELEASE-WORLDLAB.md), [PACK-DECODING.md](docs/PACK-DECODING.md), [OPERATIONS.md](docs/OPERATIONS.md) | Immutable release artifacts, producing and consuming them, bounded pack decoding; the local realm server and the development loop |
| [docs/PORTABILITY.md](docs/PORTABILITY.md), [NUMERIC-ENVELOPE.md](docs/NUMERIC-ENVELOPE.md) | What a port must preserve; the arithmetic envelope of the Rust reference (hashed into the engine identity: edit it only deliberately) |
| [docs/agents.md](docs/agents.md), [knowledge-and-social.md](docs/knowledge-and-social.md) | Agent cognition; facts and beliefs, gossip, relationships, commitments, parties |
| [docs/RELATIONSHIPS.md](docs/RELATIONSHIPS.md), [GUILDS.md](docs/GUILDS.md), [RENOWN.md](docs/RENOWN.md), [STRESS.md](docs/STRESS.md), [TEMPO.md](docs/TEMPO.md), [WHIMSY.md](docs/WHIMSY.md) | Courtship and marriage; guilds; deeds, fame and crime; nerve; fight tempo; moments and the journal |
| [docs/BATTLE.md](docs/BATTLE.md), [battle/STATUS.md](docs/battle/STATUS.md), [battle/AUTHORING.md](docs/battle/AUTHORING.md), [battle/GRAMMAR.md](docs/battle/GRAMMAR.md), [battle/NARRATION-EXAMPLES.md](docs/battle/NARRATION-EXAMPLES.md) | The battle system, where it stands, how to author for it, the scenario and narration grammar, a gallery of how a fight reads |
| [docs/STORY.md](docs/STORY.md), [STORYLETS.md](docs/STORYLETS.md), [STORY-STYLE.md](docs/STORY-STYLE.md) | Story recognition and the telling; offer storylets; house style |
| [docs/story-reading/](docs/story-reading/reader-1.md) | Reader reports ([1](docs/story-reading/reader-1.md), [2](docs/story-reading/reader-2.md), [3](docs/story-reading/reader-3.md)) and the page dumps and answer sheets they read from |
| [docs/worldlab.md](docs/worldlab.md), [DESIGN-SYSTEM.md](docs/DESIGN-SYSTEM.md) | Chronicle, biographies, causal inspection, experiments, evaluation, the report; the history page's design contract |
| [docs/content-cardinal.md](docs/content-cardinal.md), [content/card-format.md](docs/content/card-format.md), [content/pack-prompt.template.md](docs/content/pack-prompt.template.md) | Cardinal: the content tree, KDL, verbs, the compiler; the content-card format and the request template for a large pack |
| [docs/CONTENT.md](docs/CONTENT.md), [CASTLE.md](docs/CASTLE.md), [COOKING.md](docs/COOKING.md), [docs/floors/](docs/floors/) | The floors as built and how one is made; the castle's rules; cooking and provisioning; a book per floor (Floor 1's also holds its rules) |
| [docs/TUNING.md](docs/TUNING.md), [BALANCE.md](docs/BALANCE.md), [BALANCE-MARKERS.md](docs/BALANCE-MARKERS.md) | How to tune; current settings and why; what a working world looks like as numbers |
| [docs/PERF.md](docs/PERF.md), [INSTRUMENTATION.md](docs/INSTRUMENTATION.md) | Performance budgets; inspecting a stalled world |
| [docs/CAMPAIGN-IMPROVE-STORYTELLING.md](docs/CAMPAIGN-IMPROVE-STORYTELLING.md) | Record of the storytelling campaign: decisions that bind, results, unmet gates, open items |
| [experiments/README.md](experiments/README.md) | Content overlays, experiment plans and the batch report scripts |
| [AGENTS.md](AGENTS.md) | Engineering invariants for anyone (human or AI) writing code here |
