# Performance

The budget that keeps the development loop fast, the storage contract behind it, the
build and allocator choices, and the design for one large world when a single run
becomes what is slow. All measurements are machine measurements, not portable promises.

## The exercise budget

`make exercise` runs the exercise profile ([TUNING.md](TUNING.md) §3: 200 people, three
floors, seeds 1, 2 and 42, 180 days, the `iteration` profile) and prints six measures
beside their reference, budget and stop line, all authored in
[`experiments/exercise-profile.kdl`](../experiments/exercise-profile.kdl). The profile
refuses a pack whose population is not 200. Over budget is reported; past the stop line
the command fails, and a change does not merge until it is back under or the line is
moved with its reason written here.

| Measure | Reference | Budget | Stop line |
|---|---:|---:|---:|
| Simulation, slowest seed (`simulation_micros`) | 19.104 s | 30 s | 45 s |
| Three seeds, wall (`wall_micros`) | 42.036 s | 90 s | 180 s |
| Per decision during day 100 (`day100_ns_per_decision`) | 82.519 µs | 90 µs | 120 µs |
| A kept fight re-resolved, mean (`kept_fight_ns`) | 101.728 µs | 127.160 µs | 203.456 µs |
| A saved seed directory, largest (`directory_bytes`) | 2,650,159,926 B | 150,000,000 B | 300,000,000 B |
| Per-player state, largest (`state_bytes_per_player`) | 73,431 B | 393,215 B | 393,215 B |

The reference column is the tree the budget was set from, before the storage contract
below; its directory size was 180 full daily snapshots. The day-100 value is elapsed
simulation time during that day divided by the decisions made in it, not time inside the
decision function alone. Kept fights are re-resolved outside the simulation, so timing
them cannot change the world. Directory size counts actual file bytes of a complete seed
directory; the shared executable is separate. Per-player state is the conservative owned
allocation bound, excluding chronicle backing.

The profile runs its seeds serially. Worlds run side by side inflate each other's
simulation time by about half across every phase (allocator contention or shared memory
bandwidth; the evidence does not separate them), so only serial seeds are comparable
with the one-seed budget. Ordinary `batch` keeps its parallel seed workers.

`worldlab batch` evaluation also applies hard gates of its own: native determinism and
replay; at most 5 s of simulation per seed, judged only on an uninstrumented release
build; a sampled owned allocation bound under 393,216 B per player; and under 2,048 B
per player-day of encoded chronicle, version, fingerprint and dictionaries included.

At the 200-person, 180-day reference, exclusive phase shares were decision 30%, review
25%, view 17%, offers 9% and fights 2%, the rest 16%. No phase dominated enough to
justify restructuring decision work; eager review explanations and temporary binding
vectors are the remaining known allocation sources in a decision.

## Run storage

A run directory holds one lossless encoded chronicle (`chronicle.bin`: every event field,
reason, weight and name, with its own dictionaries) and checkpoints of the initial state,
every day boundary (`snapshots/dNNN.bin`), each floor's completion and the final state. A
checkpoint holds the live state, its chronicle prefix length and the complete world's
hash; restoring rebuilds the prefix from the shared chronicle, verifies the hash and
validates invariants through the ordinary snapshot reader. The canonical simulation
snapshot and world hash are unchanged by this storage. Older run formats are rejected;
there is no migration.

`trace`, `why`, `keep-decisions` and the decisions kept for the history page replay from
the nearest stored checkpoint. Snapshot names encode their minute, so only the selected
checkpoint is decoded. `stuck --at DAY` reads that exact daily checkpoint and never
substitutes another.

`make run` keeps the exact executable once under `runs/programs/<code identity>` and
writes its relative path to the run's `program.txt`, so debug symbols are not copied into
every run; batch commands likewise keep one executable outside the seed directories.

## Build, allocator and workers

- **Profiles.** `release` keeps overflow checks, limited debug info, thin LTO and
  16 codegen units. `iteration` (opt-level 2, no LTO, incremental) is the feedback
  default used by `make run`, `make probe` and `make exercise`; a release build measured
  about 3% faster on a 1,000-player, 30-day world but takes minutes longer to rebuild.
  `iteration-test` adds debug assertions for tests.
- **Allocator.** `worldlab` uses mimalloc as its global allocator. On a 1,000-player,
  30-day world it cut simulation time from 19.4 to 16.4 s and complete history time from
  27.5 to 23.2 s, for about 125 MiB more peak RSS, with every saved causal artifact
  identical. The `allocation-audit` feature wraps the same allocator with counters
  (`a2-allocation-audit`, the workspace's one permitted `unsafe` crate); see
  [worldlab.md](worldlab.md) for the bench and phase measurements.
- **Tried and not adopted:** profile-guided builds (about 6% on `iteration`, more with
  release flags, but doubled build times), CPU-specific flags, rebuilt standard-library
  memory routines, geometric history growth (no gain, a larger state bound), a streaming
  snapshot hash (slower history), and several view, stat and consideration caches (no
  repeatable gain). A narrower stranger-attention quota saved too little to justify the
  fidelity change; it stays at 32.
- **Workers.** `A2_WORKERS` bounds native workers for independent jobs (default: the
  available cores, at most four); results are collected in input order. `cargo xtask ci`
  builds first, then runs tests (with `A2_WORKERS=1`), determinism (up to one worker
  per determinism seed) and the battle checks concurrently. Raising the shared worker
  setting to ten for the whole gate measured slower through contention.

## Collections

Simulation crates use `Vec` indexed by ID, `BTreeMap` or sorted `Vec`. The scheduler
queue is a `BTreeMap` keyed by `(time, sequence)`, the causal total order. Persistent
sparse state (inventories, proficiency, traits and drift, storylet cooldowns, metric
histograms) stays in ordered maps because snapshot bytes and borrowed view types depend
on them. Transient sets are built once as sorted, deduplicated vectors searched by
binary search, and bounded ID domains use dense ID-indexed scratch. Read-side tools may
use `hashbrown` with its default hasher for lookup-only indexes; full equality is still
checked on collisions and no hash iteration reaches output. A faster hasher measured
about 1% better on report compaction, not enough for another dependency.

## One large world

The qualification target is a single world of 1,000 people on ten floors over 180
days, where one run, not a batch, is what is slow.

### What is known

- **The scheduler is serial on purpose.** `World::advance_to` takes one `(time,
  sequence)` event at a time; each may change shared state, schedule more events or
  queue decisions, and a decision is applied before the next one queued for the same
  minute is made, so later deciders see what earlier ones did. A run must reproduce bit
  for bit, which allows threads only for independent work on frozen inputs, with every
  mutation applied in the existing total order.
- **Decision and mutation are separate**, and decision code lives in a crate that
  cannot name the world. The decision path still mixes view building, updates to the
  person's own mind, chronicle records and the turn's application, and would have to be
  pulled apart before any of it ran on another thread.
- **The crowd costs something, not the square.** When last compared, a decision at
  1,000 people cost 1.75 times one at 200.

### The first thing to do

Find the 1.75. Run the phase table at 200 and at 1,000 people and see which phase carries
the difference: the list of who is here in every view, tavern talk, looking for someone
to propose to. Bound that (an index of people by place, a cap on how many others a person
attends to, anything rebuilt for each decider that could be built once for a place and a
minute) before reaching for a second core.

### The ways to use more than one core

In order of how much they change.

1. **Parallel decisions that change nothing.** For the decisions queued in one minute:
   make them all in parallel against the world as it stood, apply them in the existing
   order, and make again, serially, any whose inputs an earlier application touched. The
   result is bit-identical. People in one place invalidate each other, and most people
   are in a few towns, so the gain is expected to be least exactly where the run is
   slowest. Needs the decision path separated as above, and a cheap, sound test of "did
   this application touch what that decision read".
2. **Simultaneous turns.** Everyone who decides in a minute sees the minute's start;
   turns are applied in ID order. Still deterministic and cleanly parallel. It changes
   how the world behaves: more turns fail on application (two people buy the last one),
   and it must be judged by batch like any other change.
3. **Shards.** A minute in one place does not see the same minute in another. Places, or
   whole floors, are processed in parallel within a minute and their events merged in a
   fixed order (place, then the order within it); what crosses between places (a
   message, a price, news) arrives at the next minute. This scales to 1,000 people on ten
   floors, carries the semantics of (2) across places, and changes the order events are
   numbered in, so it is a format and behavior change made once, deliberately.

### The shape of the parallel part

No locks and no async. The work is computation, never waiting, so an async runtime would
add an executor, an order of completion to undo and a second scheduler beside the event
queue, which already is this program's lightweight-task scheduler (a person's
continuation is their next wake event). What avoids locks is the shape of the work:

1. freeze: the world is borrowed immutably for the step;
2. map: bounded workers (`a2_base::native_parallel`, scoped threads) each take a slice
   of the step's deciders, or a place, and return what they would do as owned values;
3. apply: one thread applies the results in the fixed order.

Async belongs at the edge, where the simulation waits on a controller outside it, not
inside a run.

### Not doing

- Threads inside a run before a measurement says they are the answer.
- Any parallelism that makes a run depend on the machine, the core count or the order
  threads finish in.
- A parallel scheduler bolted onto the serial one: either decisions are made in parallel
  and applied in order, or the world is sharded by design.

## Report grouping

The history page groups the final world once (`a2_analysis::episodes`, built by
`report/told.rs`) and every tab slices that grouping by its stretch. On a 4.6 million
event chronicle (a 200 person, 60 day run) the grouping takes about 1.5 seconds. Its work is one pass over the
told events, a union-find over their edges with capped scene sizes
(`SCENE_EVENTS`), and a fold per scene; nothing in it grows with the number of tabs.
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
  the last minute wanted, and runs three stretches at a time; the economy cache fill reads two
  days at a time (`storage::map_worlds` deals jobs out in turn, so the split does not depend on
  which finishes first). The workers are constants beside their uses
  (`REPLAY_WORKERS`, `DAYS_READ_AT_ONCE`) with the figure that chose them.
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
  that shared one chronicle by reference between its checkpoints would remove that, the
  replay's per-world prefix (most of a gigabyte each) and the day reads' prefix; it is a change to
  the world's type and not to the report.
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
