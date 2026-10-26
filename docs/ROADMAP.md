# Roadmap

**Aincrad2 is the active implementation. Aincrad3 is paused while Goose develops.**
Preserve determinism, subjective information and ordinary game rules as aincrad2 changes.

## Now: a fast simulation

[D206](DECISIONS.md#d206--make-the-simulation-fast-and-freeze-the-clients) makes the simulation's
speed and memory the only priority: first so the balance loop turns over in minutes, then step by step
toward 10,000 players over 100 floors. The browser client in `game/`, the SDK in `packages/sdk/` and the
history page (`crates/worldlab/src/report/`, `experiments/visual/`) are frozen until the 10,000-player,
100-floor world is worked out.

The unit of the balance loop is one stage B seed: 500 people, five floors, 60 days. Today it takes
83 s of simulation, 113 s with `--metrics-only` and a 1.8 GiB peak, and 290 s and 3.4 GiB as a full
batch worker. `batch --screen` (metrics only, nothing saved) takes 75 s and 1.25 GiB on this host ([PERF](PERF.md#where-a-batch-workers-memory-goes)).

1. **Make the balance loop fast.** Done when that seed screens in under 30 s with `--screen` and a
   worker peaks under 1 GiB, so a sixteen-seed screen runs in a few minutes on this host. Profile it by
   phase first. The candidates are the evaluation (metrics and replay are two thirds of a full worker,
   and each rebuilds the whole history), the chronicle held in memory, the size of an event, and the
   per-person cost of view, decision, apply and event recording.
2. **Remove what grows faster than the world.** Done when the cost of a player-day is flat from 1,000 to
   10,000 players (2.3 and 6.1 ms today) and a run's resident size stops growing with its length.
   [SCALING](SCALING.md) records the measured limits and the order of work.
3. **Reach 100 floors.** Build floors 11 to 100 into the runtime pack (the battle declarations they lack),
   give a floor nobody is on no scheduled work, and run 10,000 players across them.

Balance work continues on the faster loop: stage B and the later stages are defined in
[TUNING](TUNING.md), and their status is in [BALANCE](BALANCE.md#open).

## Frozen

Until step 3 is done, change `game/`, `packages/sdk/` and the history page only to keep the workspace
building and its existing tests passing when a simulation change requires it. No features, polish,
redesign or visual review. Their open findings stay in [BACKLOG](BACKLOG.md#browser-prototype) and
[STORY](STORY.md#8-open).

## Later

1. **Make the realm playable.** A person plays a live realm through the browser client, under the same
   rules as everyone else.
2. **Depth.** Competing weapon and support builds and tempering; labyrinth and quest graphs; earned
   relationship roles; incidents in written media; local markets; floor-specific travel or progression
   turns. Constraints and content needs are in [CONTENT](CONTENT.md#4-open) and the owning subsystem
   docs.

The longer horizon includes harassment protection and the upgrade-swap scam; authored field and
seasonal events; relationship-band crossings; quest journal and dialogue; emergent culture; and realm
lifecycle support. A new content DSL needs evidence that KDL strains; any LLM realization is optional
presentation with a template fallback, never authority over the world.

Owner-graded biography packets, memory-audit certificates and freeze packets gate nothing. Read lives
as well as metrics. Record changes of direction in [DECISIONS](DECISIONS.md). The [vision](VISION.md)
and repository invariants remain the boundary: no human-only causality, observation-dependent
outcomes, manufactured drama or authored outcomes masquerading as emergence.
