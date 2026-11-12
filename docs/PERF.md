# Performance

The budget that keeps the development loop fast, the build and allocator choices, and
the design for the day one large run is what is slow. Timings are machine measurements,
not portable promises; compare user CPU and instruction counts, and read wall time only
from a quiet host.

## The exercise budget

`make exercise` runs the exercise profile ([TUNING.md](TUNING.md) §3: 200 people, three
floors, seeds 1, 2 and 42, 180 days, built with the `iteration` profile) and prints six
measures beside their reference, budget and stop line. The values live in
[`experiments/exercise-profile.kdl`](../experiments/exercise-profile.kdl), not here. The
command refuses a pack whose population is not 200. Over budget is reported; past the
stop line it fails, and a change does not merge until it is back under or the line is
moved with its reason written in this file.
The exercise overlay keeps the society running after the final boss falls; day 100 still
requires actual decisions and is measured in every seed.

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
An `iteration-test` build with `memory-audit` also splits the sampled peak into players,
content packs, commitments, fights, propagation, observer trace and unclassified state.
Those components sum to the allocation bound; `other_bytes` remains the aggregate of
everything except propagation and observer trace. The commitment total is also split into
page storage and nested details; those two rows add to `commitments_bytes` and are
diagnostic subrows, not additional components.

Storage layout and checkpoints are specified in
[architecture.md §10](architecture.md#10-storage-tiers); `trace`, `why` and
`keep-decisions` replay from the nearest stored checkpoint, and `stuck --at DAY` reads
exactly that daily checkpoint. `make run` keeps the executable once under
`runs/programs/<code identity>` and writes its relative path to the run's `program.txt`,
so a run directory carries no debug symbols; batch commands keep one executable outside
the seed directories likewise.

## Where a batch worker's memory goes

Measured on one seed (500 people, 5 floors, 60 days, shipped pack, one worker) by sampling resident
size every two seconds and taking stack samples with `sample` during each phase. The process is not
leaking: the figures are bounded per seed and gone at exit, and `MIMALLOC_PURGE_DELAY=0` gave the
same peak, so the allocator is not holding freed pages. The first column is before
[D204](DECISIONS.md#d204--record-no-learning-event-for-a-deed-tally-a-person-watches), the second after.

| Phase | Wall | Resident, before | Resident, after |
|---|---|---|---|
| Simulation | 83 s | 0.2 GiB at day 1, 2.1 GiB at day 60 (about 35 MB a day) | 0.6 GiB at day 60 |
| Metrics after the run: restores the daily checkpoints and rebuilds the chronicle and propagation history in memory (`restore_checkpoint_bytes`, `CommitmentChunk::decode`, `PropagationChunk::decode`, `chronicle_storage::encode`) | about 15 s | jumps to 7.5 GiB | 1.8 GiB |
| Replay verification (`replay` in `evaluation`): a second run from the input log whose world keeps its whole history, with `World::hash` serialising the whole world into one buffer | about 170 s | climbs to 11.8 GiB | 3.35 GiB |

The simulation's own state stays near its budget (`peak-state-bytes.txt` 0.11 GiB); the rest of its
resident size is the chronicle and propagation history, which the running world keeps in memory for
the whole run (a checkpoint takes them out only to encode the body, then puts them back). One event is
112 bytes inline plus a heap block for actors and each cause, about 220 bytes. Before D204 a run
recorded 8.6M events, 97 percent of the `fact-learned` ones being first-hand reads of reputation
tallies (`Deed` and `GuildDeed`); now it records 1.5M. A `--metrics-only` worker needs about 1.8 GiB at
its peak and a full `batch` worker about 3.4 GiB; size workers from those figures and the host's free
memory. `--metrics-only` produced the same chronicle, inputs and 8,127 of 8,131 metrics (the four others
are wall-clock timings) in 113 s against 290 s, so use it for candidate screens and keep the full batch
for confirmation. What remains is the history itself: one copy in the run, a second in the evaluation's
loaded run, a third in its replay. Keeping it out of memory (a smaller event, fewer events, or paged
storage read back on demand) is the change that removes it.

`batch --screen` saves nothing, so it has no checkpoint restores and no floor replays: on the same
seed it simulates to 0.64 GiB, story recognition takes it to 0.9 GiB, and the metrics add little now
that `snapshot_bytes` and `chronicle_bytes` are counted without building the bytes and `World::hash`
is fed the serialised world in chunks (each had held a whole copy, about 300 MB together). Its peak is
0.9 GiB against 1.24 before.

## Profiling a run

Every `make run` is an `allocation-audit` build and profiles itself into the run directory;
there is no separate profiling target.

- `profile-phases.txt`, two tables. The first is the simulation's time by phase (view, review,
  offers, decision, fight, apply, event, day start, and `other`), each as exclusive time, share
  and allocation requests per call. `apply` is a whole applied turn with its resolvers, `event`
  is the scheduler's dispatch of one popped event (fights and day start inside it are charged
  to their own rows), and `other` is what remains: the scheduler loop, decision glue and clock
  movement. Shares sum to the simulation's time; the clocks include the counting cost, so
  rank phases by share and do not read the milliseconds as release speed. The second table is the
  command's wall time by stage (content/release load, world and writer setup, simulation,
  per-day validation, snapshot submit, weekly and tuning sampling, recognise, save_final, history
  load and render) plus `unaccounted`; these are tool `Instant` timings that never enter the world.
- `profile-samples.txt`: the 25 hottest leaf functions by self time over the whole process
  (`scripts/sample-run.sh`: `sample` on macOS, `perf record` on Linux, unsampled with a
  message if `perf` is missing). It covers content compilation, saving, snapshots, hashing and
  the history page as well as the simulation, which the phase table does not. Names are raw
  mangled Rust symbols.

Both are single-seed, instrumented measurements for deciding where to look. Speed claims still
come from an uninstrumented release build (`batch`'s gate); allocation stacks on Linux come from
Heaptrack ([worldlab.md](worldlab.md) §7).

## Tiered verification records

[`cargo xtask gate`](VERIFICATION-GATES.md) records bounded correctness checks and their
preparation, selector discovery and execution wall times. Monitored classes include host
observation overhead. The durations do not measure CPU time. They are not paired
performance results and cannot satisfy release-speed budgets. The current runner records
sampled process-tree RSS, not whole-workload peak memory. On Linux, process-group CPU ticks
and host PSI deltas estimate whether observed CPU pressure was dominated by the selected
workload or other host activity. PSI is host-wide, so this cannot prove which process caused
a stall; macOS leaves interval attribution unavailable. These signals do not make the
verification durations a performance claim. The explicit `worldlab/work-signals` Scenario
records the existing owned-state allocation bound and per-player normalization, allocation
traffic, snapshot size and encoded chronicle size for one fixed sample; its instrumented
timing stays diagnostic.
Ordinary gates leave those metrics unmeasured, and whole-workload peak and saved-run
directory bytes remain unmeasured.

### Where to look

Find the cost with the two tables above before changing anything; a hot spot recorded in
prose goes stale with the next optimization. Two constraints hold regardless: the daily
validation (`World::validate_invariants_after`) and the checkpoint digests must stay on the
path that proves a run replayable, so a cheaper check that weakens them is a design decision,
not an optimization; and the chronicle and propagation records are stored once per run
(`chronicle.bin`, `propagation.bin`), with checkpoints carrying only each prefix's length and
digest. Completed propagation chunks are compressed inside `World` and counted by the memory
gate; their postcard sequence remains unchanged for snapshots and the saved propagation stream.

Measured and not adopted: delta checkpoints (writing is no cheaper because the body is still
encoded and hashed whole, every read would walk a chain, and plain compression needs a new
dependency); dense tables for the work ledger's per-place and per-person counts; a kind index
for the four kinds `Tab::events` looks for; parallel life-story candidates (the same CPU);
Lesson settlement clone bypass, terminal-obligation clone removal, lazy settlement cloning,
and chronicle schema scan consolidation (paired timings were inconclusive or showed no gain).

### The history render

Sharing is what keeps a render cheap. `a2_analysis::frozen` is the one mechanism: `scoped`
opens a scope on the thread (`render` opens one; `worldlab history` opens one around listing
and rendering), and inside it `memo`, `resolved`, `narrated` and the typed finders return what
the first reader of a world found. A world is known by where it stands, where its chronicle
stands and how long that is; a scope reads each world against the content its run was made
with. Outside a scope every reader reads for itself and gets the same answer. The last floor's
tab and the world's tab stand on one world, so everything derived from a world is found once
for every tab on it.

Other constraints that held the render down: a life story asks for lines only of the kinds the
functions that read lines name (`READ_KINDS` in `a2-analysis`, held to those functions by a
test); per-life scans of the chronicle go through indexes (`OwnEvents`, `Landmarks`,
`Chronicled`); a digest is read once per event for all the surfaces and tabs of a world; the
cause index is built once per tab and shared; and nothing computes `world.truth` per belief.

The render's time gate is 1.1 times the pristine-binary figures: cold render CPU,
page bytes and peak resident size at 30 and 90 days, read with `scripts/visual/vis page`,
on a quiet host (`perf-gate-ready` exits 0 before and after). A render
with the run's derived caches dropped is the cold one, and the first render by any new build is
cold. Where a render's time goes is printed by `crates/worldlab/examples/report-timings.rs`
(`report-timings RUN`: the render without loading or writing); it reads the run's own telling
pack, so it needs a run made by the current build. A page that grows is found by the second
table of `profile-phases.txt` first, then by `report-timings`.

## Build, allocator and workers

- **Profiles** (`Cargo.toml`). `release` keeps overflow checks, limited debug info,
  thin LTO and one codegen unit. Five interleaved seed-10 release pairs measured a median
  paired improvement of 875,574 µs (3.3%) against 16 codegen units, preserving the final
  world hash. The 100-person, five-floor, 90-day run still exceeds the 5,000,000 µs speed
  limit. The worldlab executable shrank from 53,258,632 to 36,809,352 bytes, and
  `a2-server` from 23,330,392 to 15,283,256 bytes. One candidate release build took 3m07s;
  build time was not compared. `iteration` (opt-level 2, no LTO, incremental, 16 codegen
  units) is the feedback default of `make run`, `make probe` and `make exercise`: nearly as fast as
  release and much quicker to rebuild. `iteration-test` adds debug assertions for tests.
- **Allocator.** `worldlab` uses mimalloc as its global allocator; it was faster on
  large worlds with every saved causal artifact identical. The `allocation-audit`
  feature wraps it with counters (`a2-allocation-audit`, the workspace's one crate
  that may use `unsafe`); bench and phase measurements are in [worldlab.md](worldlab.md).
- **Tried and not adopted:** fat LTO (2026-10-26, seed 3, 500 people, five floors, 60 days,
  `--screen`: 796.1 G instructions and 58.1 s of CPU against 787.3 G and 56.5 s with thin LTO, though the
  executable is 8 percent smaller), profile-guided builds (a few percent, doubled build time),
  CPU-specific flags, rebuilt standard-library memory routines, geometric history growth
  (no gain, larger state bound), a streaming snapshot hash (slower history), view, stat
  and consideration caches (no repeatable gain), a faster hasher (about 1% on report
  compaction, not worth a dependency). A narrower stranger-attention quota saved too
  little to justify the fidelity change; the `local-attention-strangers` curve stays at 32.
- **Workers.** `A2_WORKERS` bounds native workers for independent jobs (default: the
  available cores, at most four); results come back in input order. `cargo xtask ci`
  builds first, then runs tests (`A2_WORKERS=1`), determinism and the battle checks
  concurrently. A shared setting of ten for the whole gate measured slower. A barrier run
  keeps one scoped crew of workers for each advance (`native_parallel::with_crew`); starting
  threads for each minute's batch was about 15 percent of its main thread. That parked mode's
  scaling on 2k/10/5: serial 5.4 s, one barrier worker 10.3 s, two 8.0 s, four 6.7 s, eight
  6.6 s.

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

**First, find the 1.75.** Compare the phase tables of `make run` at 200 and at 1,000
people (above) and see which phase carries the difference (the list of who is here in every
view, tavern talk, looking for someone to propose to). Bound it (an index of people by place,
a cap on how many others a person attends to, anything rebuilt per decider that could be built
once per place and minute) before reaching for a second core.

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

## Report budget

The report path is `worldlab history`, `prose` and `motive` on a saved run: load the run,
build the tabs, replay the decisions the page links to, render every tab. The reference run
is the exercise profile at 60 days (`worldlab world --profile exercise --seed 3 --day-cap 60
--players 200 -o RUN`, 4.6 million chronicle events, two floors cleared). The budget is 8 GB
maximum resident size for the cold first render of a build with kept decisions; a warm
render is far under it. Wall time on a loaded host means nothing, and the output HTML must
be byte-identical before and after a change that is not meant to alter it (`cmp`).

### Method

`/usr/bin/time -l worldlab history RUN --assets crates/worldlab/src/report --telling content
--story content -o OUT.html`, once with `--no-decisions`, and `worldlab prose RUN --telling
content --story content`. Two figures matter and they differ: the maximum resident set size
(what the budget is stated in) and the peak memory footprint (`time -l` prints both; the
footprint counts compressed pages, so it is the steadier under pressure). Sample the resident
size with `ps -o rss= -p PID` every two seconds, and put a temporary probe that prints it at
each phase to find which phase raises it; an allocator that keeps what it freed means the
resident size only ever steps up, so the step names the phase. The first render by a new build
decodes every saved day for its economy cache (`economy-days.bin`), so measure both a cold
render (delete that file) and a warm one.

### Memory design

A chronicle event is a couple of hundred bytes in memory (the struct and the heap behind its
actors and reasons), so one copy of a 4.6-million-event chronicle is about a gigabyte, and every
world holds its own. Hence:

- `SharedWorld` (an `Arc` that copies on write) is the world in `SavedRun` and `FloorSnapshot`,
  so building a tab costs a reference. The final checkpoint takes the decoded chronicle itself
  instead of a copy.
- A saved day is validated once (the restore already validates).
- The decisions replay runs only the days a want touches, stops the last day of each stretch at
  the last minute wanted, and runs `REPLAY_WORKERS` stretches at a time (`storage::map_worlds`
  deals jobs out in turn, so the split does not depend on which finishes first); the constant
  carries the figure that chose it. The economy cache fill reads days on the tools' workers
  without holding a chronicle per day.
- What a history replayed is kept in `decisions-replayed.bin`, bound to the executable, the
  run's final hash and the list of wanted stretches, so the next render by the same build, a
  `prose` or a `motive`, reads it. `prose`'s stand-in directory leaves it out as it does the
  economy cache. A cold replay re-simulates the days its wanted windows touch (about 110 s of
  CPU for the reference run), which is why the replayed decisions are kept.

### What is left

- The retell (`--story`) rebuilds the typed events of the whole chronicle to recognise stories
  again: about 1.2 GB for a moment, which the allocator keeps.
- The floors' stored worlds still hold their chronicle prefixes (about 1.1 GB for the
  reference run). A world that shared one chronicle by reference between its checkpoints would
  remove that and the replay's per-world prefix; it is a change to the world's type and not to
  the report.
