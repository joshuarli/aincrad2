# aincrad2

A single-player JRPG set inside a simulated MMORPG — a death game in the
floating castle of Aincrad — where almost everyone you meet is an autonomous
simulated *player*, not an NPC. They have beliefs that can be wrong, goals that
last weeks, promises they keep or break, friends, grudges, careers, and one life.
The human is mechanically just another one of them.

This is a cleanroom successor to the `joshuarli/aincrad` experiment. The old
project proved MMO-scale simulation is cheap; it also produced flat lives,
because agents reacted locally instead of pursuing anything. aincrad2 starts
from the agent model instead of the feature list.

> The authored world is the grammar. The simulation writes the history.

## Status

The headless Floor 1 implementation includes content compilation, deterministic
simulation, cognition, knowledge and social commitments, economy, the boss,
persistent runs and replay, causal inspection, batch evaluation, a text client
and an MCP controller. Runs contain 100 players by default and end at the first
clear, everyone dying, or the experiment day cap.

Automatic tavern gossip and unsolicited fact sharing are deferred. Explicit
Tell, paid information exchanges, guidebooks and direct perception remain.
The hidden-location three-hop detector remains available as optional analysis.

Implementation is not an MVP verdict: full hard-gate validation, the 20-seed
emergence assessment, deterministic scripted external replay and the human 100-biography
review remain pending. See [the success criteria](docs/mvp/README.md).

```
make setup     # once
make help      # everything else
make check test determinism
```

## Headless tools

```sh
cargo run -p a2-cardinal -- build content/floor1 --out /tmp/floor1.pack
cargo run -p a2-worldlab -- run --seed 1 --output runs/seed-1
cargo run -p a2-worldlab -- summary runs/seed-1
cargo run -p a2-worldlab -- sample runs/seed-1 --alive 5 --dead 5 --why
cargo run -p a2-worldlab -- verify runs/seed-1
cargo run -p a2-worldlab -- batch --seeds 1..20 --output runs/baseline
cargo run -p a2-worldlab -- compare runs/baseline runs/variant
cargo run -p a2-worldlab -- play --as 0 --seed 1 --output runs/human
cargo run -p a2-mcp -- --content content/floor1 --seed 1 --external 0 --run runs/mcp
```

Use `worldlab --help` for chronicle, item provenance, fact propagation,
relationships, stories, `why --deep`, replay traces and benchmarks. Run output
paths must be new directories. MCP uses stdio JSON-RPC; connect it to an MCP
client. Its external player's turns use the same rules as heuristic turns.

## Documents

| Doc | What it covers |
|---|---|
| [docs/VISION.md](docs/VISION.md) | Thesis, design principles, what "working" means |
| [docs/ROADMAP.md](docs/ROADMAP.md) | The whole game, phase by phase, with gates |
| [docs/TUNING.md](docs/TUNING.md) | Central balance/settings index, units and deterministic experiment workflow |
| [docs/DECISIONS.md](docs/DECISIONS.md) | Decisions made so far and why |
| [docs/STRUCTURE.md](docs/STRUCTURE.md) | Monorepo layout, crate graph, Rust ↔ WASM ↔ TypeScript contracts, Makefile |
| [docs/STORYLETS.md](docs/STORYLETS.md) | Storylets: authored situations cast from simulated history (quests, recognition, events) |
| [docs/mvp/README.md](docs/mvp/README.md) | MVP scope, success criteria, milestones |
| [docs/mvp/architecture.md](docs/mvp/architecture.md) | Simulation core: time, scheduler, state, numbers, RNG, determinism, storage |
| [docs/mvp/agents.md](docs/mvp/agents.md) | Agent cognition: traits, goals, careers, methods, intentions, replanning |
| [docs/mvp/knowledge-and-social.md](docs/mvp/knowledge-and-social.md) | Facts and beliefs, gossip, relationships, commitments, parties |
| [docs/mvp/floor1.md](docs/mvp/floor1.md) | The Floor 1 world: places, combat, economy, the boss |
| [docs/mvp/content-cardinal.md](docs/mvp/content-cardinal.md) | Cardinal: KDL content, verbs, the compiler |
| [docs/mvp/protocol.md](docs/mvp/protocol.md) | Controllers, lockstep, the MCP server, the text client |
| [docs/mvp/worldlab.md](docs/mvp/worldlab.md) | Chronicle, biographies, causal inspection, experiments, evaluation |
| [AGENTS.md](AGENTS.md) | Engineering invariants for anyone (human or AI) writing code here |
| [docs/reference/original-brainstorm.md](docs/reference/original-brainstorm.md) | The original long-form brainstorm, kept for reference |

## Note on IP

Sword Art Online and its names belong to Reki Kawahara / Kadokawa. All
SAO-specific names, places and flavor live in the content pack
(`content/`), never in engine code, so the engine stays reskinnable.
