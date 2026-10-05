# MVP: Floor 1, headless

## One-line summary

Simulate the first floor of the death game — 100 players, from login day until
the floor boss falls or nobody is left trying — with no renderer, and find out
whether the lives it produces are worth reading.

## What the MVP must answer

1. **Does the thesis work?** Do persistent intentions, a truth/belief split,
   commitments and explicit knowledge transfer produce biographies that are distinct and causally
   coherent, rather than Brownian motion?
2. **Is the core API right?** Can an external controller act using only the
   shared verbs and its own beliefs, and replay its input log exactly? Verify
   this locally with scripted inputs; paid LLM or MCP trials are optional.
3. **Is it cheap?** Does a full run fit comfortably in the native budget, with
   identical world hashes every time it is repeated, from sources the browser
   build also compiles?

Everything after the MVP (WebGPU, more floors, guilds, the JRPG layer) builds on
those answers. A "no" to (1) means the next work is deeper cognition, not more
content.

For practical balance changes, start with [the central tuning guide](../TUNING.md).
It maps shared parameters, curves, policy weights and entity-local values to
their single authored definitions and explains paired-seed experiments.

## Fixed parameters

| Parameter | Value |
|---|---|
| Players | 100 (10 beta testers) |
| World | Floor 1 only, ~12 locations as a graph |
| End condition | Floor boss defeated **or** all players dead; experiments also cap at 365 days ("stalled") |
| Expected run length | 30–60 sim-days to first clear (tuning target) |
| Death | Permanent for everyone, human included |
| External controllers | Lockstep only |
| Numbers | Integers / fixed-point only; ordered mutation, native parallel calculations |
| Content | KDL compiled by Cardinal; logic as named Rust functions |
| Targets | Native (tools, tests, determinism) + `wasm32-unknown-unknown` (must build for the browser) |

## In scope

- **Kernel**: discrete-event scheduler, typed IDs, keyed RNG, fixed-point math,
  snapshots, world hash. → [architecture.md](architecture.md)
- **Cognition**: traits, careers, goals, methods (HTN-lite), considerations
  (utility), intentions with inertia, replanning, reason codes, trait drift.
  → [agents.md](agents.md)
- **Knowledge**: compiled fact schema, bounded beliefs with confidence and
  provenance, observation, explicit Tell, guidebooks, information sales,
  lies, beta testers with stale knowledge, the Monument of Life.
  → [knowledge-and-social.md](knowledge-and-social.md)
- **Social**: 4-dimension relationships with memory rings, friend lists and
  messages, commitments with a full lifecycle, parties, raid groups, decentralized
  reputation. Automatic tavern gossip and unsolicited fact sharing are deferred.
  → [knowledge-and-social.md](knowledge-and-social.md)
- **World**: Floor 1 locations, leveling, three skills in two
  slots, materials, weapon upgrades and durability, system vendors and quests,
  the labyrinth and the floor boss. → [floor1.md](floor1.md)
- **Battle**: every encounter and every boss attempt is a real fight in the battle
  engine (anatomy, armor, techniques with tells, doctrines, wounds that last),
  narrated from its log. → [../BATTLE.md](../BATTLE.md), [../battle/AUTHORING.md](../battle/AUTHORING.md)
- **Storylets**: offer storylets as the agents' social initiatives (asks,
  escorts, info sales, raid recruitment — player-to-player quests as real
  commitments) and observe storylets as worldlab's pattern detectors.
  → [../STORYLETS.md](../STORYLETS.md)
- **Content pipeline**: Cardinal compiler, `ids.lock`, ~two dozen verbs, fingerprint,
  overlays for experiments. → [content-cardinal.md](content-cardinal.md)
- **Controllers**: one protocol for heuristic agents, a text client for humans,
  and an MCP server for AI agents; input log; replay. → [protocol.md](protocol.md)
- **Performance**: bounded native workers for independent seed runs and
  verification, with frozen-input calculations permitted inside a simulation
  when measurements justify them. Preserve ordered event application and
  repeatable hashes.
- **Tooling**: `worldlab` with chronicle queries, biographies, provenance,
  knowledge-propagation timelines, `why`, on-demand traces, batch runs and A/B
  comparison. → [worldlab.md](worldlab.md)

## Explicitly out of scope

- Any renderer, WebGPU or otherwise. (WASM builds; nothing draws.)
- Floors beyond 1.
- Guilds (canon unlocks them on Floor 3) and any formal organization beyond
  parties and raid groups.
- Player-killing, orange players, theft. Betrayal comes from broken commitments,
  unpaid debts and lies.
- A drawn tactical interface. Every fight is resolved by the battle engine inside an
  episode, and an external controller answers its decisions through `battle-move`;
  nothing draws it.
- Tile maps or positions within a location.
- Custom DSL syntax. Content is KDL data.
- Hunger, cooking, tailoring, housing, marriage, mail attachments, auctions.
- Generated dialogue or invented narrative events. The curated offline world
  history report summarizes recorded events and their causal links.
- Invented narrative events or motives. Biographies curate recorded events with
  authored templates and recognized storylet evidence.
- LLM-generated dialogue. LLMs only appear as external players.
- Scaling work beyond keeping per-agent budgets honest.
- Parallel causal mutation or concurrent scheduler event application.
  Native independent calculations and independent simulation runs may use threads;
  WASM keeps a serial calculation with identical results.

## Success criteria

### Hard gates (must pass)

| Gate | Threshold |
|---|---|
| Determinism | Same seed → identical world hash from two separate native runs |
| Replay | A run with an external player replays from its input log to the same hash |
| Speed | 100-player run to first clear (or 365 days) in **< 5 s** native release build |
| Memory | Peak simulation state **< 64 KB per player** (excluding chronicle) |
| Chronicle | **< 2 KB per player per sim-day** average, Tier 2 |
| Invariants | Property tests pass: col conserved except at documented sources/sinks, every item has exactly one owner or location, no player in two places, every commitment ends in exactly one terminal state |

### Required emergence (across 20 seeds; each item must occur in ≥ 14 of them, none hardcoded)

- A town-stayer group (never past the West Field after day 3) of ≥ 5 players,
  correlated with low risk tolerance.
- A broken commitment followed by the wronged player later refusing a proposal
  from the breaker, with the broken commitment in the refusal's reason codes.
- A recurring party (same ≥ 3 members, ≥ 5 hunts together).

The floor must clear through normal simulation in at least 14 of the 20 seeds
by the 365-day cap. The 30–60-day range remains a balance target.

### Emergence diagnostics (reported, without required occurrence rates)

The user reduced the required scope to prioritize finishing a simpler MVP.
Retain these systems and their evidence detectors:

- A smith who upgrades at least five other players' weapons.
- An information or guide seller with at least five distinct customers.
- Stale beta-tester beliefs causing a death in the boss room or labyrinth.
- A career change caused by a witnessed death (reason codes show it).
- Hidden-location knowledge spreading through three hops.

First-clear day variation is also reported without a minimum spread. These
diagnostics do not block acceptance; hard and qualitative gates still apply.

### Qualitative gate

For 10 seeds, sample 5 survivors and 5 dead per seed (100 biographies), read
them, and grade each: distinct / coherent / shaped by relationships / shaped by
knowledge / shaped by material conditions / persistent across time. Failing
this gate means the next milestone is more cognition work, not Phase 1.

The existing MCP server remains in scope. Paid LLM play trials and a blind
lineup mixing LLM-played lives with simulated lives are optional experiments,
not MVP verification requirements.

## Milestones

Rough estimate: 10–12 weeks for one strong systems programmer working with AI
assistance. Each milestone has an acceptance test; don't start the next one
without it.

| # | Milestone | Weeks | Acceptance |
|---|---|---|---|
| **M0** | **Kernel.** Workspace, lints, CI, `fixed`, `rng`, IDs, time, scheduler, snapshot, world hash, repeated-run hash check | 1 | Empty world with dummy agents ticking 365 days produces the same hash from two separate native runs |
| **M1** | **Cardinal + Floor 1 data.** KDL parsing, schema validation, `ids.lock`, fingerprint, overlays; locations, edges, monsters, items, verbs, vendors | 1–2 | `cardinal build content` produces a pack; a broken reference fails with a file:line error |
| **M2** | **Bodies.** Spawning, travel, hunt, rest, vendors, leveling, durability, death, Monument of Life, chronicle v0, `worldlab run/summary/bio`. Placeholder policy | 2–3 | `worldlab batch` over 20 seeds shows death rate per encounter by (level − zone band) and won fights per level inside target bands |
| **M3** | **Cognition.** Traits, careers, goals, methods, considerations, intentions, inertia, replanning, `AgentView`, reason codes, `decide → Turn` | 3–5 | Sampled agents hold the same intention for ≥ 70% of their waking hours across a day; career distribution shifts measurably with trait distributions; thrash metric under budget |
| **M4** | **Knowledge.** Fact schema, beliefs, observation, truth/belief split in planning, explicit Tell, beta beliefs, guidebooks, tracked facts; automatic gossip deferred | 5–6 | Two agents with identical state but different beliefs choose different plans; explicit knowledge transfer and propagation can be inspected in worldlab |
| **M5** | **Social.** Relationships, memory rings, friend lists, messages, commitments, parties, reputation facts, trait drift, lies, offer storylets | 6–8 | Broken-commitment → refusal chain appears with reason codes; recurring parties appear |
| **M6** | **Economy.** Material trade, smithing skill and upgrades, repair, merchants, information sales, deferred payment | 8–9 | Shared trading and crafting paths settle correctly; specialist density and removing the top smith are diagnostic experiments |
| **M7** | **Boss and ending.** Labyrinth discovery, raid meetings, raid commitments, boss resolver with patterns, last-attack bonus, end condition | 9–10 | Normal simulation clears at least 14 of 20 seeds by the cap; 30–60 days remains the target, and stale-belief deaths are diagnostic |
| **M8** | **External controllers.** Protocol, text client, MCP server, input log, replay | 10–11 | A scripted external-controller run replays from its input log to the same hash without paid services |
| **M9** | **Evaluation.** Tier 3 traces, `why --deep`, `batch`/`compare`, observe storylets as detectors, the 100-biography review | 11–12 | All hard gates pass; emergence checklist evaluated; go/no-go recorded in `DECISIONS.md` |

The controller protocol's types (`AgentView`, `Turn`, `Act`) are designed in M3
so that M8 is an adapter, not a retrofit.

## Order of reading

1. [architecture.md](architecture.md) — the kernel everything sits on.
2. [agents.md](agents.md) — the part most likely to decide success.
3. [knowledge-and-social.md](knowledge-and-social.md)
4. [floor1.md](floor1.md)
5. [content-cardinal.md](content-cardinal.md)
6. [protocol.md](protocol.md)
7. [worldlab.md](worldlab.md)
