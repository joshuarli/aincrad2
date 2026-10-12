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

`make run PLAYERS=200 FLOORS=10 DAYS=60`, before and after the optimization campaign. The world
stalls rather than ending; its final hash (`b6bb63ac…`) is the same in both, as is the hash of
100 people over 7 days (`50167f6c…`). The host is shared and noisy: trust user CPU, instructions
retired and allocation counts over wall time.

| | Before | After |
|---|---:|---:|
| command wall time | about 198 s | 85.6 s |
| simulation (instrumented) | 108.5 s | 49.0 s |
| simulation, uninstrumented `elapsed_micros`, median of 3 | 93.1 s | 39.9 s |
| allocation requests / requested bytes | 191.6 M / 324 GB | 134.9 M / 258 GB |
| content/release load | 6.5 s (measured at 100 people, 7 days) | 0.9 s |
| run directory / daily snapshots | 1.8 GB / 1.7 GB | 429 MB / 295 MB |
| history load and render | not timed (about 90 s outside the simulation) | 22.6 s |

Simulation phases after (exclusive time, share): decision 21.3%, view 15.7%, apply 12.1%,
event 13.9%, offers 10.7%, review 9.7%, `other` 9.5%, fight 5.8%, day start 0.9%. Before, `other`
was 35% and nothing split it; the new `apply`, `event` and `day start` scopes did.

What changed, in order of weight:

1. **Decision path** (simulation 2.3 times faster at 200/60). Offers were the largest win: the
   news to share was a full copy and sort of everything known, for each storylet; it now keeps
   only the best few. Replies no longer build a full view and every offer to record refusal
   reasons. Learning a deed recomputed every name the holder knows; now only the touched names.
   Relationship eviction read the whole run's commitment history; it reads a derived list of
   commitments that may still be open. Views check adjacency before pricing edges, narrow belief
   scans to the beliefs asked about (`Beliefs::of_subject`, `matching`), reuse purse and stats
   within one deliberation, search only each place's own routes, and use lookup tables built when
   the pack loads for `book_of`, `food_group` and tempering. Interface changes: additive
   `a2_model` accessors, `World.live_commitments` (derived, unserialized), `FameTouch`,
   `TopicContext.subjects` in player order, and `&Deliberation` parameters inside `a2_agent`.
2. **Saved runs** (`RUN_FORMAT` 29). Checkpoints leave the chronicle and the propagation records
   to `chronicle.bin` and `propagation.bin` and carry each prefix's length and digest
   ([architecture.md](architecture.md) §10), so nothing hashes the complete world while the run
   goes on: 1.7 GB of snapshots became 295 MB (0.96 MB on day 1, 7.9 MB on day 59). The economy
   cache fill reads days without restoring them (`storage::read_saved_days`: same digests and run
   identity checks, no cloned chronicle prefix, no repeated invariant validation): 21 s to about
   2 s of user CPU. The final world is hashed once at save and once at load. Floors are proven by
   their checkpoint's digest (`FloorMeta.checkpoint`).
3. **History page.** Per-life scans of the chronicle became indexed (`OwnEvents`, `Landmarks`),
   the cause index is built once per tab and shared, and `knowledge::travels` and
   `places::figures` stopped computing `world.truth` per belief. A warm render went from about
   35 s to 21 s of user CPU, a cold one from 62 s to 44 s, page byte-identical. A second pass
   (see "History page, second pass" below) took it to 7.5 s warm and 9.5 s cold.
4. **Content compile.** The world, battle and narration trees, one directory, were each staged
   with all 1,870 icons (about 7,400 file creations); a release now stages once and holds KDL and
   icon bytes in memory: about 5.0 s to 1.3 s.
5. **`make determinism`** runs 90 days per seed (`DETERMINISM_DAYS`) on at most cores minus two
   workers; it ran 365 days on every core.

Measured and not adopted: delta checkpoints (days 2 to 60 take 291 MB; a zstd delta would take
58 MB, but writing is no cheaper because the body is still encoded and hashed whole, every day
read and replay start would walk a chain, and plain compression needs a new dependency;
checkpoint writing is 4.7 s of a 150 s run).

Still hot, in order:

- **History load and render.** What is left of it is listed under "History page, second pass".
- **Snapshot submit (5.0 s).** About 85% of each submit is `World::validate_invariants`, which
  scans the whole chronicle every day (11 ms on day 1, 65 to 90 ms from day 30); the body encode
  is 10 ms and the history digests (5 ms) run beside the validation. Commitments, messages and
  people are edited in place and still grow in every checkpoint, about 0.12 MB a day.
- **Saved-run tail, second wave** (median of 3, `recognise` plus `save_final`: 8.8 s to 2.5 s;
  tuning sampling 1.5 s to 1.0 s; instructions retired 810 G to 784 G; every run directory file
  but `meta.json`'s timings and the profile is byte-identical). The final world is hashed once
  (the tuning record's hash serves the metadata and the weekly series). Story recognition, the
  floors' replays and the history files read the finished world and nothing else, so they run
  together, and the floors replay on the tools' workers. The final checkpoint is written by the
  run's own checkpoint writer (histories digested only past the last day) and is validated once;
  floor checkpoints and their restores start from the digests of the day they replay from
  (`HistoryDigests`), and a floor's replay must reproduce the run's histories exactly. The
  progression recorder classifies each new chronicle event once rather than once per boss, builds
  a person's view only when a milestone could use it, and reads people on the tools' workers.
  What is left in the tail: the floor replays (about 0.9 s of simulation each plus restore and a
  complete-world hash for the floor's metadata entry) and `chronicle_storage::encode` (about 1 s
  for 44 MB); story recognition itself (1.3 s, in `a2-analysis`) is now hidden behind them.
- **Daily fight validation**, about 7% of samples: `validate_invariants` re-resolves every kept
  fight. Validating each kept fight once per process would recover it but weakens a check, so it
  is left for a decision.
- **Belief eviction** scans all beliefs to choose a victim whenever memory is full; per-viewer
  perception rebuilds each perceived person's nerve level and each vendor's quotes for every
  viewer; the offer pass and the decision could share route and purse results (about 1 to 2%).
- **Allocation traffic**, 258 GB requested. Views allocate 164 requests per call and fights
  1,232.
- `health` and `stage_health` read days 0 to 30 through a full restore and may use
  `read_saved_days`.
- Not yet run on the merged tree: `make ci`, `make determinism`, and other seeds.

### History page, second pass

Same run (`worldlab world --profile exercise --seed 1 --day-cap 60 --players 200 --floors 10`,
final hash `6020ecde…`, four tabs: floors 1 and 2 cleared, the third floor's tab, and the world,
the last two standing on one final world of 4.58 million events). `worldlab history RUN` on the
run, user CPU / instructions retired from `/usr/bin/time -l`, median of three, baseline and new
build interleaved on a machine at load 4 to 14 (instruction counts repeat to 0.1%; user CPU
does not). The page is byte-identical (`cmp`) in every mode, and the run's final hash is the same.

| `history` | Before | After |
|---|---:|---:|
| `--no-decisions`, cold (economy cache removed) | 22.4 s / 181.8 G | 9.5 s / 91.5 G |
| `--no-decisions`, warm | 20.6 s / 165.8 G | 7.5 s / 75.2 G |
| with kept decisions, warm | 24.5 s / 206.2 G | 7.7 s / 76.1 G |

Resident size falls from 3.96 to 3.65 GB. The first render of a build that also replays decisions
rises from 5.9 to 6.9 GB, because what listing the page's decisions read stays for the render
(inside the 8 GB budget below). The cold render is the warm one plus about 16 G instructions
that `storage::read_saved_days` spends decoding and checking the 60 saved days for the economy
cache; the same stage's verification of the chronicle prefix digests, and `World::hash` at load,
are what is left in `storage::load` (about 17% of a warm render).

Where a warm `--no-decisions` render's main thread went (share of samples; the baseline run was
sampled under load, so read the shares, not the counts):

| Stage | Before | After |
|---|---:|---:|
| sheets (`Ctx::entries`) | 39% | 36% |
| life stories (`BiographyIndex::build`, kept fights read for them) | 24% | 16% |
| chapters | 8% | 9% |
| load | 6% | 18% |
| tabs (`Told::new`) | 6% | 4% |

Inside them, before: motive digests 7%, `Reading::new` of kept fights 7%, `fights::promoted` 5%,
`knowledge::held` (a linear `World::truth` per belief) 4%, `way_began` 4%, `cards::apply` 3%,
`expeditions::went` and `lines` 5%, `Reckoning::new`/`CauseShape::of` repeated per surface 5%.
What changed, by weight:

- **Digests (Motive).** `believed_value` read the whole propagation record backwards for every
  belief reason: it reads the person's own records (`CauseTables.learned`); a decision's digest
  went from 1.3 ms to 64 µs. A plan is looked for among the person's own events, rents missed are
  counted back from the event inside their window, a consideration's words are found once
  (`CauseTables.worded`), `tidy` and `without_reasons` copy a sentence with nothing to mend, and a
  digest is read once per event for all the surfaces and all the tabs of a world.
- **Kept fights.** `Reading::new` looked back through the log for the tide and anatomy of every
  beat (`tempo::tides_before`, per-actor anatomy tables): 190 ms to 20 ms for the run's 69
  fights. A fight sheet makes one reading, not three. A scope resolves each kept fight once, keeping
  everything (`frozen::resolved`), and tells what is worth a life in it once (`frozen::narrated`).
- **Tabs on one world.** The last floor's tab and the world's tab stand on one world; the
  reckoning, the cause shape and relation, the life stories, the landmarks, ties, travels,
  dealings, floors completed and digests of a world are found once for every tab that stands on it,
  and the render and the listing of the page's decisions read each world once between them
  (`a2_analysis::frozen`, below).
- **Per-event string matches.** A life story asks for lines only of the kinds the functions that
  read lines name (`READ_KINDS`, held to those functions by a test): of every other kind there is
  nothing to ask, and they are most of a life. Kinds are compared by number in the page's own
  passes.
- **Indexes.** Events of an outing by expedition (`Chronicled`: `went`, `lines`, the musters and
  departures of raids), the bands a person was of, the day each way of life began, where each dead
  person took a home, the nerve chapter in one reading, the cause relation forwards by a counting
  sort, the sheets a sheet opens read once, story titles counted once, the births of a life's
  events sized by a count.

`a2_analysis::frozen` is the one mechanism behind sharing: `scoped` opens a scope on the thread
(`render` opens one; `worldlab history` opens one around listing and rendering), and inside it
`memo`, `resolved`, `narrated` and the typed finders return what the first reader of a world found.
A world is known by where it stands, where its chronicle stands and how long that is; a scope reads
each world against the content its run was made with. Outside a scope every reader reads for itself
and gets the same answer.

Measured and not adopted: dense tables for the work ledger's per-place and per-person counts (0.4%),
a kind index for the four kinds `Tab::events` looks for (no cheaper than four scans),
parallel life-story candidates (the same CPU; the report is otherwise one thread).

What is left, as a share of a warm render: the page's sheets (36%, flat: the template engine
5%, `cards::apply` 5%, person sheets, mostly time lines and why links, 15%, fight sheets 3%); `storage::load`
(18%: verification hashing of the chronicle prefix and the world, outside the report); life stories
(16%, half of it the per-event passes of `candidates`, `Ledger::of` and `nerve_chapter`); chapters
(9%); the per-world passes that remain (`Reckoning::new`, `CauseIndexParts::of`, `knowledge::travels`,
`Ties::new`, about 2% each).

### History page, front page and sheet shell

The report was redrawn as a front page, destinations opened as sheets and one sheet shell
(`worldlab.md` §9). The 90-day reference run is `make run PLAYERS=100 FLOORS=5 DAYS=90` (seed 1;
final hash `10fb0f7f…` for the current world). Every figure is `scripts/visual/vis page 90d
--cold` (the run's derived caches dropped; `--assets crates/worldlab/src/report --telling
content` for the current page, the pristine binary with its compiled-in assets for the baseline),
iteration profile, macOS arm64, 10 cores. CPU is the render process's user plus system time.

Time gate, on a quiet host (`perf-gate-ready` exited 0 before and after), min of three, with the
code of `80a3f84f`; the baseline is `origin/main`'s pristine binary and is what
`experiments/visual/baseline.json` records (`85d145f1`):

| `history`, cold | Pristine page | Redesigned page | Limit (1.1x) |
|---|---:|---:|---:|
| CPU | 29.76 s | 29.2 s (29.2, 29.2, 29.3) | 32.7 s |
| Page | 16.35 MB | 12.81 MB | 18.0 MB |
| Peak resident size | 5.50 GB | 5.34 GB | |

An earlier measurement at `3c6bb437`, on a host at load 30 to 60 on 10 cores and so not a gate
(`perf-gate-ready` exited 75, host busy), read 34.5 s and 33.7 s of CPU against 32.6 s for the
pristine render of the then-world (16.55 MB to 12.87 MB). Its wall times, 36.2 s and 22.1 s
against 19.3 s, are noise; read it only as agreeing with the gate on size and memory.

Where a render's time goes, from `crates/worldlab/examples/report-timings.rs` (`report-timings
RUN`, the render without loading or writing; milliseconds of wall time, taken at `3c6bb437` on that busy host, so read the
shares):

| Phase | ms | Share of 21,353 |
|---|---:|---:|
| pages (every tab's guide, front page, destinations) | 15,922 | 75% |
| chapters | 2,796 | 13% |
| tabs | 993 | 5% |
| document | 595 | 3% |
| progression | 283 | 1% |
| fragments | 241 | 1% |
| library | 221 | 1% |

`daily_snapshots` (2,187 ms), `templates` (1,600 ms) and `fight_telling` (307 ms) are nested inside
pages and chapters. The example reads the run's own telling pack, so it needs a run made by the
current build (an older run stops with `missing template sheet-onward-knew`); `history` prints no
stage table. Inside a whole `make run` the page is a small part: the run's `profile-phases.txt` for
the reference run (a build before the redraw) has the simulation at 52.7 s of 69.4 s wall and
"history load and render" at 11.1 s, 16%, which is the second table of that file ("Profiling a
run", above). A page that grows is found by that table first, then by `report-timings`.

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
  fill later stopped holding a chronicle per day (see "Reading at scale"), so it reads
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
`--no-decisions`, most of it finding the wanted windows (`explained`); it was built twice, once for
them and once for the render, and is built once now.

### What is left

- The retell (`--story`) rebuilds the typed events of the whole chronicle to recognise stories
  again: about 1.2 GB for a moment, which the allocator keeps, so a history with `--story` loads
  at 4.4 GB resident where the load before the retell is 3.2 GB.
- The floors' stored worlds still hold their chronicle prefixes (about 1.1 GB here). A world
  that shared one chronicle by reference between its checkpoints would remove that and the
  replay's per-world prefix (most of a gigabyte each); it is a change to the world's type and
  not to the report.
- `explained` and the render used to compute the scores and life stories of every tab each; they
  share them now (see "History page, second pass"), which took about 14 G instructions off a warm
  history with kept decisions.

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
