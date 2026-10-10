# Performance

The budget that keeps the development loop fast, the build and allocator choices, and
the design for the day one large run is what is slow. Timings are machine measurements,
not portable promises.

## The exercise budget

`make exercise` runs the exercise profile ([TUNING.md](TUNING.md) §3: 200 people, three
floors, seeds 1, 2 and 42, 180 days, built with the `iteration` profile) and prints six
measures beside their reference, budget and stop line. The values live in
[`experiments/exercise-profile.kdl`](../experiments/exercise-profile.kdl), not here. The
command refuses a pack whose population is not 200. Over budget is reported; past the
stop line it fails, and a change does not merge until it is back under or the line is
moved with its reason written in this file.

| Measure | What it counts |
|---|---|
| `simulation_micros` | simulation time of the slowest seed |
| `wall_micros` | wall time of the three seeds |
| `day100_ns_per_decision` | elapsed simulation time during day 100 divided by the decisions made in it (not time inside the decision function alone) |
| `kept_fight_ns` | mean time to re-resolve a kept fight, measured outside the simulation so it cannot change the world |
| `directory_bytes` | actual file bytes of the largest complete seed directory (the shared executable is separate) |
| `state_bytes_per_player` | the conservative owned allocation bound per player, chronicle backing excluded ([architecture.md §11](architecture.md#11-memory-budget-per-player)) |

The profile runs its seeds serially: worlds run side by side slow each other's
simulation, so only serial seeds are comparable with the one-seed budget. Ordinary
`batch` keeps its parallel seed workers.

`worldlab batch` also applies hard gates of its own (`crates/worldlab/src/main.rs`):
native determinism and replay; under 5 s of simulation per seed, judged only on an
uninstrumented release build; the sampled allocation bound under 393,216 B per player;
and under 2,048 B per player-day of encoded chronicle, dictionaries included.

Storage layout and checkpoints are specified in
[architecture.md §10](architecture.md#10-storage-tiers); `trace`, `why` and
`keep-decisions` replay from the nearest stored checkpoint, and `stuck --at DAY` reads
exactly that daily checkpoint. `make run` keeps the executable once under
`runs/programs/<code identity>` and writes its relative path to the run's `program.txt`,
so a run directory carries no debug symbols; batch commands keep one executable outside
the seed directories likewise.

## Build, allocator and workers

- **Profiles** (`Cargo.toml`). `release` keeps overflow checks, limited debug info,
  thin LTO and 16 codegen units. `iteration` (opt-level 2, no LTO, incremental) is the
  feedback default of `make run`, `make probe` and `make exercise`: nearly as fast as
  release and much quicker to rebuild. `iteration-test` adds debug assertions for tests.
- **Allocator.** `worldlab` uses mimalloc as its global allocator; it was faster on
  large worlds with every saved causal artifact identical. The `allocation-audit`
  feature wraps it with counters (`a2-allocation-audit`, the workspace's one crate
  that may use `unsafe`); bench and phase measurements are in [worldlab.md](worldlab.md).
- **Tried and not adopted:** profile-guided builds (a few percent, doubled build time),
  CPU-specific flags, rebuilt standard-library memory routines, geometric history growth
  (no gain, larger state bound), a streaming snapshot hash (slower history), view, stat
  and consideration caches (no repeatable gain), a faster hasher (about 1% on report
  compaction, not worth a dependency). A narrower stranger-attention quota saved too
  little to justify the fidelity change; the `local-attention-strangers` curve stays at 32.
- **Workers.** `A2_WORKERS` bounds native workers for independent jobs (default: the
  available cores, at most four); results come back in input order. `cargo xtask ci`
  builds first, then runs tests (`A2_WORKERS=1`), determinism and the battle checks
  concurrently. A shared setting of ten for the whole gate measured slower.

## Collections

Simulation crates use `Vec` indexed by ID, `BTreeMap` or sorted `Vec`; the scheduler
queue is a `BTreeMap` keyed by `(time, sequence)`. Persistent sparse state (inventories,
proficiency, traits, storylet cooldowns, metric histograms) stays in ordered maps because
snapshot bytes and borrowed view types depend on them. Transient sets are sorted,
deduplicated vectors searched by binary search; bounded ID domains use dense scratch.
Read-side tools may use `hashbrown` for lookup-only indexes (rule in
[architecture.md §3](architecture.md#collections-rules)).

## One large world

The qualification target is one world of 1,000 people on ten floors over 180 days, where
a single run rather than a batch is slow.

**Known.**

- The scheduler is serial on purpose. `World::advance_to` takes one `(time, seq)`
  event at a time; a decision is applied before the next one queued for the same minute
  is made, so later deciders see what earlier ones did. Threads are allowed only for
  independent work on frozen inputs, with every mutation applied in the existing order.
- The decision path still mixes view building, updates to the person's own mind,
  chronicle records and the turn's application. It would have to be pulled apart before
  any of it ran on another thread.
- Cost per decision grows with population (about 1.75 times from 200 to 1,000 people
  when last compared), so the crowd costs something but not its square.

**First, find the 1.75.** Run the phase table at 200 and at 1,000 people and see which
phase carries the difference (the list of who is here in every view, tavern talk, looking
for someone to propose to). Bound it (an index of people by place, a cap on how many
others a person attends to, anything rebuilt per decider that could be built once per
place and minute) before reaching for a second core.

**Ways to use more than one core**, in order of how much they change:

1. *Parallel decisions that change nothing.* Make a minute's queued decisions in
   parallel against the world as it stood, apply them in the existing order, and remake
   serially any whose inputs an earlier application touched. Bit-identical, but people in
   one place invalidate each other, so the gain is least where the run is slowest. Needs
   the decision path separated and a cheap, sound "did that application touch what this
   decision read" test.
2. *Simultaneous turns.* Everyone who decides in a minute sees the minute's start;
   turns are applied in ID order. Deterministic and cleanly parallel, but it changes
   behavior (more turns fail on application) and must be judged by batch.
3. *Shards.* Places or floors run in parallel within a minute and their events merge in
   a fixed order; what crosses places arrives next minute. Scales to the target and
   changes how events are numbered, so it is a format and behavior change made once,
   deliberately.

**Shape of the parallel part.** No locks and no async: freeze (the world is borrowed
immutably for the step), map (`a2_base::native_parallel` scoped workers return owned
results), apply (one thread, fixed order). The event queue already is the lightweight-task
scheduler; an async runtime would add an executor and a completion order to undo. Async
belongs at the edge where the simulation waits on a controller.

**Not doing:** threads inside a run before a measurement says they are the answer;
anything that makes a run depend on the machine, the core count or thread finishing
order; a parallel scheduler bolted onto the serial one.

## Report grouping

The history page groups the final world once (`a2_analysis::episodes`, built by
`report/told.rs`) and every tab slices that grouping by its stretch. The work is one pass
over the told events, a union-find over their edges with capped scene sizes
(`SCENE_EVENTS`) and a fold per scene; nothing grows with the number of tabs.
`worldlab episodes` prints the timing with the run's cause coverage.
