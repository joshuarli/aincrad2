# MVP: Floors 1–3, headless

## One-line summary

Simulate the first three floors of the death game, 100 players from login day until
the third floor boss falls, everyone dies, or the run stalls, with no renderer, and
find out whether the lives it produces are worth reading.

## What the MVP answers

1. **Does the thesis work?** Do persistent intentions, a truth/belief split,
   commitments and explicit knowledge transfer produce biographies that are distinct
   and causally coherent, rather than Brownian motion?
2. **Is the core API right?** Can an external controller act using only the shared
   verbs and its own beliefs, and replay its input log exactly? This is verified
   locally with scripted inputs; paid LLM trials are optional.
3. **Is it cheap?** Does a full run fit comfortably in the native budget, with
   identical world hashes every time it is repeated?

Everything after the MVP ([ROADMAP.md](../ROADMAP.md)) builds on those answers. A "no"
to (1) means the next work is deeper cognition, not more content.

For practical balance changes, start with [the central tuning guide](../TUNING.md).
It maps shared parameters, curves, policy weights and entity-local values to their
single authored definitions and explains paired-seed experiments.

## Fixed parameters

| Parameter | Value |
|---|---|
| Players | 100 |
| World | Floors 1–3 as a connected climb. Floors 4 to 10 sit in the content tree and are not built (`content/pack.kdl` lists the built floors) |
| End condition | The highest built floor's boss defeated **or** all players dead; runs also cap at 365 days ("stalled") |
| Expected run length | 30 to 60 sim-days to the first clear (Floor 1; tuning target; [floor1.md](floor1.md#12-population-and-calibration-targets) says where the content stands). The three-floor run is not yet calibrated. |
| Death | Permanent for everyone, human included |
| Starting knowledge | The same for everyone: no player begins knowing more than another |
| External controllers | Lockstep only |
| Numbers | Integers and fixed-point only; ordered mutation |
| Content | KDL compiled by Cardinal; logic as named Rust functions |
| Targets | Native only (tools, tests, determinism). The browser build was removed during prototyping ([D53](../DECISIONS.md)) |

## In scope

- **Kernel**: discrete-event scheduler, typed IDs, keyed RNG, fixed-point math,
  snapshots, world hash. See [architecture.md](architecture.md).
- **Cognition**: traits, careers, goals, methods (HTN-lite), considerations
  (utility), intentions with inertia, replanning, reason codes, trait drift.
  See [agents.md](agents.md).
- **Knowledge**: compiled fact schema, bounded beliefs with confidence and
  provenance, observation, explicit Tell, guidebooks, information sales, lies, the
  Monument of Life. See [knowledge-and-social.md](knowledge-and-social.md).
- **Social**: 4-dimension relationships with memory rings, friend lists and
  messages, commitments with a full lifecycle, parties, raid groups, decentralized
  reputation. Automatic tavern gossip and unsolicited fact sharing are deferred
  (`gossip-facts 0` in the tuning). See [knowledge-and-social.md](knowledge-and-social.md).
- **World**: Floors 1–3's locations, leveling, three skills in two slots, materials,
  weapon upgrades and durability, system vendors and quests, the labyrinth and the
  floor boss. See [floor1.md](floor1.md).
- **Battle**: every encounter and every boss attempt is a real fight in the battle
  engine (anatomy, armor, techniques with tells, doctrines, wounds that last),
  narrated from its log. See [../BATTLE.md](../BATTLE.md) and
  [../battle/AUTHORING.md](../battle/AUTHORING.md).
- **Storylets**: offer storylets as the agents' social initiatives (asks, escorts,
  info sales, raid recruitment: player-to-player quests as real commitments) and
  observe storylets as worldlab's pattern detectors. See [../STORYLETS.md](../STORYLETS.md).
- **Content pipeline**: the Cardinal compiler, three `ids.lock` files, 31 verbs,
  fingerprints, overlays for experiments, content cards. See
  [content-cardinal.md](content-cardinal.md).
- **Controllers**: one protocol for heuristic agents and a text client for humans;
  input log; replay. See [protocol.md](protocol.md).
- **Performance**: independent seed runs and the evaluation checks share a bounded
  native worker pool; one simulation runs serially. The determinism rules allow
  frozen-input calculations inside a simulation when measurements justify them
  (AGENTS.md); none is built. See [../PERF.md](../PERF.md).
- **Tooling**: `worldlab` with chronicle queries, biographies, provenance,
  knowledge-propagation timelines, `why`, on-demand traces, batch runs, A/B
  comparison and the offline HTML history. See [worldlab.md](worldlab.md).

## Explicitly out of scope

- Any renderer, WebGPU or otherwise. Nothing draws.
- Floors beyond 3 in the built world. Floors 4 to 10 are built by the campaign in
  [FRONTIER.md](../FRONTIER.md), which follows enrichment, three or four floors at
  a time ([ROADMAP.md](../ROADMAP.md)).
- Guilds (canon unlocks them on Floor 3) and any formal organization beyond parties
  and raid groups. They are planned in [FRONTIER.md](../FRONTIER.md) and not built.
- Player-killing, orange players, theft. Betrayal comes from broken commitments,
  unpaid debts and lies.
- A drawn tactical interface. Every fight is resolved by the battle engine inside an
  episode, and an external controller answers its decisions through `battle-move`;
  nothing draws it.
- Tile maps or positions within a location.
- Custom DSL syntax. Content is KDL data.
- Marriage, mail attachments and auctions. Food, drink, housing, five crafts, a
  character sheet and a cast are in scope as the enrichment campaign
  ([ENRICHMENT.md](../ENRICHMENT.md), which says milestone by milestone what is
  built); hunger is never fatal.
- Generated dialogue and invented narrative events or motives. The offline world
  history and the biographies curate recorded events with authored templates and
  recognized storylet evidence.
- LLM-generated dialogue. LLMs only appear as external players.
- Scaling beyond keeping per-agent budgets honest.
- Parallel causal mutation or concurrent scheduler event application.

## Success criteria

A run is judged by `worldlab batch` over three seeds, which writes
`evaluation.json` (hard gates, emergence, the qualitative review's status and the
go/no-go) beside the batch's `metrics.json` and `metrics.csv`. The decision is
recorded in [DECISIONS.md](../DECISIONS.md). [worldlab.md](worldlab.md#8-evaluation)
describes the evaluation.

### Hard gates (must pass)

| Gate | Threshold | How it is evaluated |
|---|---|---|
| Determinism | Same seed gives an identical world hash from two separate native runs | `cargo xtask determinism` runs each determinism seed twice in separate processes. The batch evaluation also re-simulates every run in-process and compares the hash |
| Replay | A run with an external player replays from its input log to the same hash | The evaluation replays every saved run from its snapshots and input log to its saved hash, and reports `external_replay` as pending until a scripted external run (`experiments/external_replay.py`) is verified |
| Speed | 100-player run to first clear (or 365 days) in **< 5 s** | Elapsed time of each run; the gate reads `pending-release-build` unless worldlab is a release build |
| Memory | Peak simulation state **< 128 KB per player** (excluding chronicle) | The sampled allocation bound ([architecture.md](architecture.md#11-memory-budget-per-player)); `audit-memory` gives the instrumented peak |
| Chronicle | **< 2 KB per player per sim-day** average | `chronicle_bytes_per_player_day`, from the serialized Tier 2 events |
| Invariants | Property tests pass; no run's final world fails validation: col conserved except at documented sources and sinks, every item has exactly one owner or location, no player in two places, every commitment ends in exactly one terminal state | `cargo test`, and `validate_invariants` on every run |

### Required emergence (across three seeds; each item in at least 2 of them, none hardcoded)

- A town-stayer group (alive after day 3 and never past the West Field, the first
  field) of at least 5 players, whose mean boldness is below the population's.
- A broken commitment followed by the wronged player later refusing a proposal from
  the breaker, with the broken commitment in the refusal's causal chain.
- A recurring party (the same 3 members, at least 5 hunts together).

The floor must clear through normal simulation in at least 7 of the 10 seeds by the
365-day cap. The 30 to 60 day range remains a balance target.

The patterns are detected by `a2_analysis::stories` from recorded events and their
causal references. The evaluation computes the required occurrences as
`floor(14 * seeds / 20)` (2 for three seeds, 7 for ten) and reports pass or fail when the batch has
at least three seeds of 100 players with a 365-day cap; any smaller batch reports
`diagnostic`.

### Emergence diagnostics (reported, without required occurrence rates)

These systems and their evidence detectors are kept, and counted in every batch:

- A smith who upgrades at least five other players' weapons.
- An information or guide seller with at least five distinct customers.
- A career change caused by a witnessed death (reason codes show it).
- Hidden-location knowledge spreading through three hops.

First-clear day variation is also reported (the range, with a 10 day target)
without a minimum spread. These diagnostics do not block acceptance; the hard and
qualitative gates still apply.

### Qualitative gate

For three seeds, sample 5 survivors and 5 dead per seed (30 biographies), read them,
and grade each from 0 to 2 on: distinct, coherent, shaped by relationships, shaped
by knowledge, shaped by material conditions, persistent across time. Pass: median
total at least 8 of 12, and fewer than 10% of biographies scoring 4 or less.
`worldlab batch` extracts the sample and writes `biography-grades.csv` and
`qualitative-review.json`; the status stays pending until a reader grades. Failing
this gate sends the next work to cognition, not to more content.

Paid LLM play trials and a blind lineup mixing LLM-played lives with simulated lives
are optional experiments, not verification requirements.

## Order of reading

1. [architecture.md](architecture.md): the kernel everything sits on.
2. [agents.md](agents.md): the part most likely to decide success.
3. [knowledge-and-social.md](knowledge-and-social.md)
4. [floor1.md](floor1.md)
5. [../BATTLE.md](../BATTLE.md): how fights work.
6. [content-cardinal.md](content-cardinal.md)
7. [protocol.md](protocol.md)
8. [worldlab.md](worldlab.md)

Beside these: [../VISION.md](../VISION.md) (the thesis), [../ROADMAP.md](../ROADMAP.md)
(what comes next), [../STRUCTURE.md](../STRUCTURE.md) (crates and formats),
[../STORYLETS.md](../STORYLETS.md), [../TUNING.md](../TUNING.md) and
[../DECISIONS.md](../DECISIONS.md).
