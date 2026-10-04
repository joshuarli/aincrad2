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

Design done; M0 (kernel) in progress. The repository skeleton builds, the
contracts generate, and the determinism check runs. The first milestone is a
**headless Floor 1 simulation**: 100 players, from login day until the floor
boss falls or nobody is left trying.

```
make setup     # once
make help      # everything else
make check test determinism
```

## Documents

| Doc | What it covers |
|---|---|
| [docs/VISION.md](docs/VISION.md) | Thesis, design principles, what "working" means |
| [docs/ROADMAP.md](docs/ROADMAP.md) | The whole game, phase by phase, with gates |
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
