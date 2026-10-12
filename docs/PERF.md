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

## Profiling a run

Every `make run` is an `allocation-audit` build and profiles itself into the run directory;
there is no separate profiling target.

- `profile-phases.txt`, two tables. The first is the simulation's time by phase (view, review,
  offers, decision, fight, apply, event, day start, and `other`), each as exclusive time, share
  and allocation requests per call. `apply` is a whole applied turn with its resolvers, `event`
  is the scheduler's dispatch of one popped event (episode completion, commitments, gossip,
  conditions; fights and day start inside it are charged to their own rows), `day start` is the
  daily bookkeeping event, and `other` is what remains: the scheduler loop, decision glue and
  clock movement. Shares sum to the simulation's time; the clocks include the counting cost, so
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

### Reading at scale: 200 people, 10 floors, 60 days (seed 1, macOS, iteration build)

`make run PLAYERS=200 FLOORS=10 DAYS=60`: 198 s wall, of which the simulation was 108 s
(instrumented). The world stalled rather than ending, 191 million allocation requests.

| Phase | Share | Allocs/call | Calls |
|---|---:|---:|---:|
| decision (own glue) | 19.1% | 73 | 208 k |
| offers | 17.7% | 85 | 373 k |
| view | 14.7% | 175 | 379 k |
| review | 10.4% | 40 | 208 k |
| fight | 2.5% | 1,232 | 13 k |
| other | 35.3% | | |

From 100 people over 7 days to 200 over 60, view allocations per call went from 118 to 175 and
offers from 66 to 85, so the per-decision cost still grows with the crowd. Fights are cheap
overall but allocate heavily per call.

What to scale, in order of evidence:

1. **Daily snapshots were quadratic on disk.** Each `snapshots/dNNN.bin` held the whole world
   with its propagation records, and was hashed whole: 1.3 MB on day 1, 27 MB on day 30, 55 MB
   on day 59, 1.7 GB for the 64 files. Checkpoints now leave the chronicle and the propagation
   records to `chronicle.bin` and `propagation.bin` and carry each prefix's length and digest
   ([architecture.md](architecture.md) §10): 0.96 MB on day 1, 4.9 MB on day 30, 7.9 MB on day
   59, 295 MB in all, and nothing hashes the complete world while the run goes on. In the
   whole-process sample, `World::hash` fell from 15.8 k to 3.9 k samples and BLAKE3 from 7.6 k
   to 2.3 k; the economy's 60 day reads (`saved_day`) from 20.2 k to 7.8 k, since a loaded run
   digests each part of its histories once. The commitments and messages and the people still
   grow in every checkpoint, about 0.12 MB a day here.
2. **`other` is 35% of the simulation.** The scheduler, applying turns and per-day
   `validate_invariants` (saved runs validate each day) live here and are not split further.
   Add phase scopes for turn application and the daily validation before optimizing it.
3. **Belief lookup and name resolution.** `Beliefs::get`, `World::held_name`,
   `Content::hub_travel_fee`, `Content::book_of` and `agent::life::means` rank high in the
   sample; these are called per view and per decision, so they are the first candidates for
   the "build once per place and minute" bound below.
4. **History page.** `analysis::highlights::felt_near` and `analysis::retelling` appear among
   the hottest functions, and the 90 s of wall time outside the simulation includes rendering
   a 16 MB page. It is not simulation cost, but it dominates a short `make run`.
5. **Allocation traffic.** 324 GB requested over the run; `mi_free`/memmove and the audit
   counter itself are visible. Views at 175 requests per call are the largest allocator
   consumer by call count.

The sample is whole-process and the stage split of the 90 s outside the simulation (saving,
snapshots, hashing, validation, history render) is inferred from function names, not measured.
Timing those stages is the next instrumentation to add.

### Saved-run reads and writes (seed 1, 200 people, 10 floors, 60 days)

Three costs of saving and reading a run were cut; the final hash and `history.html` are
unchanged (`cmp`). Figures are iteration builds on a shared 10-core machine (load average 6 to
25), medians of three interleaved runs; instructions retired are the steady figure.

- **The economy cache fill reads days without restoring them.** A cold render decoded each of
  the 60 days through a full restore: a clone of its chronicle prefix, the packs rebound and
  every invariant validated, two days at a time. `storage::read_saved_days` checks the same
  digests and run identity, digests the history prefixes once in day order, and hands the
  economy the live state without histories on the tools' workers (architecture.md §10). The
  fill went from about 132 G instructions (21 s user) to 16 G (about 2 s).
- **The final world is hashed once at save and once at load**, shared with the weekly series
  (`weekly::read` and `Writer::checkpoint` take the hash); it had been hashed three times at
  save and twice at load.
- **Floors are proven by their checkpoint's digest** (`FloorMeta.checkpoint`, `RUN_FORMAT` 29)
  rather than by hashing each floor's world at load, and load digests the floors' history
  prefixes on its one pass over each history.

| Command | Before | After |
|---|---:|---:|
| load (`item RUN 0`) | 41.5 G instr, 2.74 s user, 2.76 GB | 25.6 G, 1.97 s, 2.54 GB |
| `history --no-decisions`, cold | 410 G, 50.3 s user, 5.28 GB | 279 G, 36.6 s, 3.50 GB |
| `history --no-decisions`, warm | 279 G, 34.8 s user, 3.44 GB | 263 G, 34.2 s, 3.44 GB |
| `world` (allocation-audit, one run each) | 1,685 G; save_final 6.8 s, history 45.7 s | 1,515 G; 5.3 s, 34.9 s |

A cold render now costs what a warm one did. **Delta checkpoints were measured and not
adopted.** Days 2 to 60 take 291 MB; a zstd delta of each day against the day before would take
58 MB (1.3 MB on day 60, still growing), and zstd alone 127 MB. Neither makes writing cheaper
(the body is still encoded and hashed whole) and a delta makes every day read, replay start
and `stuck --at` reconstruct a chain; compression would need a new dependency. Checkpoint
writing is 4.7 s of the run's 150 s wall.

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
--players 200 -o RUN`, 4.6 million chronicle events, two floors cleared).

### Method

`/usr/bin/time -l worldlab history RUN --assets crates/worldlab/src/report --telling content
--story content -o OUT.html`, once with `--no-decisions`, and `worldlab prose RUN --telling
content --story content`. Two figures matter and they differ: the maximum resident set size
(what `time` calls it, and what the budget below is stated in) and the peak memory footprint
(`time -l` prints both; the footprint counts compressed pages, so it is the steadier of the two
when the machine is under pressure). Every figure below is a whole-process figure for one
command. Sample the resident size while a command runs with `ps -o rss= -p PID` every two
seconds, and put a temporary probe that prints it at each phase (loaded, tabs built, decisions
replayed, each page) to find which phase raises it; an allocator that keeps what it freed
means the resident size only ever steps up, so the step names the phase. The first render by
any new build decodes every saved day for its economy cache (`economy-days.bin`), so measure
both a cold render (delete that file) and a warm one; the history of a build you have not
rendered with yet is the cold one. Machines shared with other builds make wall time
meaningless (the load average was 15 to 60 during these measurements): compare user CPU time,
and read wall time only from a quiet machine. The output HTML must be byte-identical before
and after a change (`cmp`).

### Where the memory was

A chronicle event is a couple of hundred bytes in memory (the struct and the heap behind its
actors and reasons), so one copy of this run's chronicle is about a gigabyte, and every world
holds its own. The report held many copies at once:

- the load held the decoded chronicle and a clone of it in the final world at the same time;
- each floor's stored world, and the tab built from it, held a prefix of the chronicle, and the
  last tab cloned the whole final world;
- the first render of a build decoded every saved day on four workers, each clone-and-validate
  of a day carrying its own prefix, and the decisions replay did the same on four workers;
- each saved day was validated twice.

### What changed

- `SharedWorld` (an `Arc` that copies on write) replaces the owned world in `SavedRun` and
  `FloorSnapshot`, so building a tab costs a reference. The final checkpoint takes the decoded
  chronicle itself instead of a copy.
- A saved day is validated once (the restore already validates).
- The decisions replay runs only the days a want touches, stops the last day of each stretch at
  the last minute wanted, and runs three stretches at a time (`storage::map_worlds` deals jobs
  out in turn, so the split does not depend on which finishes first). The worker count is a
  constant beside its use (`REPLAY_WORKERS`) with the figure that chose it. The economy cache
  fill later stopped holding a chronicle per day (see "Saved-run reads and writes"), so it reads
  days on the tools' workers.
- What a history replayed is kept in `decisions-replayed.bin`, bound to the executable, the
  run's final hash and the list of wanted stretches, so the next render by the same build, a
  `prose` or a `motive`, reads it. `prose`'s stand-in directory leaves it out as it does the
  economy cache.

### Measured

Seed 3, 200 people, 60 days; baseline is the tree before these changes, same run directory,
both rendering to the same bytes. Maximum resident set size / peak footprint, user CPU:

| Command | Before | After |
|---|---:|---:|
| `history --no-decisions`, warm | 6.4 GB / 6.2 GB, 47 s | 4.7 GB / 4.5 GB, 37 s |
| `history --no-decisions`, cold | 12.3 GB / 11.4 GB | 6.9 GB / 6.7 GB, 62 s |
| `history`, cold (first render of a build) | 12.8 GB / 11.7 GB, 213 s | 7.7 GB / 6.6 GB, 173 s |
| `history`, warm (`--no-decisions` measured 37 s) | 7.8 GB / 6.3 GB, 188 s | 4.7 GB / 4.4 GB, 50 s |
| `prose`, cold | 13.3 GB / 12.2 GB, 298 s | 7.3 GB / 6.7 GB, 243 s |

The resident size of the cold history is within the 8 GB the budget sets and the warm one is
far under it. Wall time was not measured on a quiet machine, and a cold replay is not within
15 s of `--no-decisions` and cannot be: it re-simulates the days that its 200 or so wanted
windows touch (about 110 s of CPU for this run), which is why the replayed decisions are kept. A warm history with kept decisions costs about 14 s of CPU more than
`--no-decisions`, most of it finding the wanted windows (`explained`, which builds every
tab's life stories once before the render builds them again).

### What is left

- The retell (`--story`) rebuilds the typed events of the whole chronicle to recognise stories
  again: about 1.2 GB for a moment, which the allocator keeps, so a history with `--story` loads
  at 4.4 GB resident where the load before the retell is 3.2 GB.
- The floors' stored worlds still hold their chronicle prefixes (about 1.1 GB here). A world
  that shared one chronicle by reference between its checkpoints would remove that and the
  replay's per-world prefix (most of a gigabyte each); it is a change to the world's type and
  not to the report.
- `explained` and the render each compute the scores and life stories of every tab; sharing
  them is worth about 10 s of CPU at this size.

### The worldlab test suite

`cargo test --profile iteration-test -p a2-worldlab --lib -- --test-threads=1 -Z unstable-options
--report-time` times each test by itself (289 tests, 930 s serially on a machine at load 60;
155 s on four threads on a quieter one, peak resident size of the test process 3.6 to 3.9 GB).
The slowest are the ones that simulate a real world as a fixture, and the first test to use a
shared fixture pays for it: `report::tests::kept_fights_from_real_runs_are_narrated_within_the_quality_bounds`
(four seeds run on, 199 s), `karma_replayed_from_the_chronicle_ends_where_the_world_left_it`
(115 s, the `climb()` fixture), `by_default_every_listed_person_has_the_full_sheet_however_large_the_world`
(88 s, same fixture), `tuning_catalogue::tests::overlay_context_is_preserved_and_masked_points_are_explicit`
(43 s) and `report::tests::why::the_decisions_a_page_links_to_are_kept_and_are_the_same_however_the_days_are_replayed`
(43 s). Those five are about half of the serial time.
