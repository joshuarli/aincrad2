# Performance

The budgets, workload identities and measurement rules below keep the development loop
useful. Timings describe the measured host; they are not portable promises. Record the
effective CPU quota and memory limit as well as the machine model. A container's host-wide
core and RAM counts are not its available allocation.

## Cloud measurement policy

The balance campaign has standing authority to run the relevant named workloads under
[AGENTS.md](../AGENTS.md) and [TUNING](TUNING.md). A broad workload still needs an explicit
selection, frozen inputs and a finite cost ceiling; it is never an automatic fallback
from a failed cheap check. The agent chooses that selection without another owner review.

Run baseline and candidate on the same host, with the same profile, inputs, worker count
and cache regime. Keep their executables and content immutable during the comparison.
Build and fixture preparation are separate costs. Count successful completed work before
interpreting a faster result, and keep crashes, timeouts and missing outputs in the
requested-run accounting.

On a busy cloud host, continue deterministic correctness, paired balance effects,
allocation/work counters and applicable storage or memory checks. For a relative speed
claim, use a predeclared bounded sequence of interleaved baseline/candidate runs, report
the paired CPU or elapsed ratios, spread and host conditions, and retain inconclusive
results. A concurrent campaign's total wall time measures experiment throughput, not
per-seed latency. Absolute latency and tail claims require conditions that can establish
them; defer only those claims, then continue the next useful campaign task. Never divide
timings by load average, discard candidate-caused OOM or pressure as host noise, or retry
until a favorable result appears.

Memory evidence must name its scope. The owned-state allocation bound excludes chronicle
backing, allocator overhead and temporary allocations. Sampled process-tree RSS can miss
short peaks and double-count shared pages. Neither proves a whole-workload peak. Use a
fresh delegated cgroup peak when available, identify its cache/kernel charges, and leave
the strict peak claim unmeasured when the host cannot supply it. Preserve the existing
absolute budgets and an accepted long-lived anchor alongside the immediate comparison.

## Benchmark pyramid and entrypoints

[`experiments/bench.py`](../experiments/bench.py) gives the campaign a bounded native
screen runner. Its catalogue separates driver contracts, a small real workload, named
balance scenarios and a comprehensive ascent. The workload names below are the stable
selectors; `list` prints their current parameters, estimated reservations and prerequisites.

| Tier and workload | Question and work | Seeds per arm; per-slot timeout; RAM reservation |
|---|---|---|
| Edit: `make bench-edit` | Do selection, immutable inputs, accounting, cleanup and resume preserve their contracts? Standard-library tests use disposable fixtures and bounded child processes | No simulation; the catalogue allows 120 s for the suite |
| Change: `smoke` | Does a fresh world finish a real native screen with valid metrics and invariants? 6 people, 1 floor, cap 2 days | Seeds 1 and 2; 120 s; 1 GiB |
| Scenario: `frontier` | Does the proposed mechanism improve the failing frontier? 10,000 people, 35 floors, cap 150 days | Seeds 601 and 603 initially; 3,600 s; 24 GiB |
| Scenario: `earlier-10`, `earlier-20` | Does the candidate preserve earlier-stage behavior? 10,000 people, respectively 10/20 floors and 60/100-day caps | Eight selection seeds each; 3,600 s; 24 GiB |
| Scenario: `confirm-frontier` | Does the frozen candidate retain its effect on fresh holdouts? 10,000 people, 35 floors, cap 240 days | Exactly four explicitly supplied fresh seeds; 5,400 s; 24 GiB |
| Full: `ascent` | Supply 10,000-person, 100-floor, 790-day fresh-seed ascent evidence | Exactly twenty explicitly supplied fresh seeds; 7,200 s; initial 24 GiB reservation, remeasure at this scale |

Each seed has a baseline and candidate slot. One round of `frontier` therefore requests
four executions; `plan` prints the exact commands, every excluded workload and the sum
of slot timeouts. These are finite estimated ceilings, not measured costs or balance
targets. After the first useful run, record build/preparation separately from execution
and update the next budget from observed cost. Repeated rounds are repeated measurements
of the same seeds; they do not create independent balance trials. Confirmation freshness
is the integrator's check against experiment history, not a property inferred from the
seed number. The day-240 confirmation cap does not move the roughly day-200 floor-35
target. A completed ascent screen still needs D249 and the other qualification evidence
specified in [TUNING](TUNING.md).

The driver requires Python 3.11+, Git and a Unix host. `list` and the Edit fixtures need
no simulation build. `plan`, `check` and `run` require two matching-profile frozen bundles;
only building those binaries needs the pinned Rust toolchain and the selected native
build dependencies. Build each arm in its recorded checkout, then use `freeze` to copy
its executable and complete content tree into a new bundle. Record whether the build is
`iteration`, `release` or instrumented. The driver verifies executable/content digests
and records commit/patch identity; the integrator must establish that the executable was
actually built from that recorded checkout. It cannot reconstruct that relationship
from a caller-supplied executable.

```sh
make bench-list
make bench-edit

# After building the candidate in this checkout; freeze the accepted baseline likewise.
python3 -B experiments/bench.py freeze --binary target/iteration/worldlab \
  --profile iteration --output .work/frozen/candidate

make bench-plan BENCH_ARGS='--workload smoke --baseline .work/frozen/baseline --candidate .work/frozen/candidate --output .work/bench/smoke-01'
make bench-check BENCH_ARGS='--workload smoke --baseline .work/frozen/baseline --candidate .work/frozen/candidate --output .work/bench/smoke-01'
make bench BENCH_ARGS='--workload smoke --baseline .work/frozen/baseline --candidate .work/frozen/candidate --output .work/bench/smoke-01'
python3 -B experiments/bench.py status --output .work/bench/smoke-01
```

`plan` and `run --dry-run` print the selection without running, compiling or writing
results. `check` validates the selected identities and capacity without starting a world.
Use repeated `--workload NAME` for a bounded set; `--area` filters that selection.
Scenario requires its name and `--tier scenario`; Full requires its name and `--tier full`.
Raising the tier does not add workloads. With no workload selector, the default is the
small `smoke`, and missing bundles produce an explicit error. No operation silently
builds a binary, invokes all tests, adds all balance scenarios or escalates a failed run.

Execution interleaves the two arms in AB/BA order, runs one seed per process with
`A2_WORKERS=1`, and takes the repository's shared performance lease across worktrees.
The world inherits that lease and each slot records its PID/process group, so killing the
wrapper without cleanup cannot release admission while its native world is still running.
The driver checks memory capacity and the declared free-disk reserve before every slot,
then monitors its own process group, timeout, memory headroom, swap, OOM counters and
disk while running. The default screen-only disk reserve is 1 GiB; set a measured larger
reservation when the selected output needs it. The 24 GiB worker reservation comes from
the campaign's large-world evidence; do not lower it solely to fit a cloud container.
Missing capacity leaves that selected workload pending while smaller useful work
continues. It is not a failed balance trial. If effective host/cgroup capacity is unreadable,
including Linux without usable cgroup-v2 accounting, preflight requires an independently
verified `--available-memory-gib` declaration. Host-wide RAM alone cannot establish a
container's allocation. With that fallback, runtime monitoring retains visible host
memory and the owned process group's sampled RSS; it cannot enforce an unreadable
cgroup limit or claim its peak.

Per-slot logs, native metrics, identity and result records stay under the chosen output.
The driver counts every requested slot and records incomplete work. A bounded
`--max-slots N` run checkpoints after that many new executions. Resume with the same
selection, budgets and output plus `--resume`: completed artifacts are revalidated and
not replayed. A changed selection or bundle requires a new experiment output. An
explicit `--retry-incomplete SLOT --retry-reason 'cause and correction'` with `--resume`
archives the original attempt and diagnosis. It does not erase a failure or turn a retry
into a fresh seed. Completed slots cannot be retried. `status` revalidates saved outputs
without launching work.

The summary reports paired deaths, clear days, completed days/decisions, simulation time,
wall time and owned-state bounds. Its `complete` state means every requested execution
produced validated evidence. The agent still applies the predeclared useful effect,
earlier-stage controls, D249 and fresh confirmation before promotion. Native screen
completion may mean the cap, all deaths, the final selected floor or a native `Stalled`
outcome. Each remains in the requested-seed accounting. Pair summaries preserve both
termination reasons and flag `timing_comparable` only when the reasons and basic work
counters match; review more detailed work before making a performance claim. A world
that stops earlier is not automatically a speed improvement.

### Coverage and measurement limits

This applies usr's bench-pyramid to the campaign and runner boundary. It does not supply
an isolated benchmark for every hot function. Existing exact Rust tests and
`worldlab/work-signals` remain available: the latter is an explicitly named, instrumented
100-person, one-day Scenario for deterministic work and allocation signals. Its elapsed
time is diagnostic. No production speed or broad balance claim follows from Edit tests,
`smoke`, synthetic fixture timings, or the gate runner's own duration.

The native screen has invariant and metrics checks, but omits full replay, saved snapshots
and several evaluation gates. Release-speed, encoded storage, complete memory peak,
full replay and final reliability remain named qualification work under [TUNING](TUNING.md).
Pairwise ratios preserve observations; review work equivalence, spread and host conditions
before treating them as performance evidence. Missing CPU attribution, strict process
peak or timing isolation remains explicit. The driver does not load-normalize results,
declare a candidate balanced, or replace the existing absolute budgets.

## The exercise budget

`make exercise` runs the exercise profile ([TUNING.md](TUNING.md) §3: 200 people, three
floors, seeds 1, 2 and 42, 180 days, built with the `iteration` profile) and prints six
measures beside their reference, budget and stop line. The values live in
[`experiments/exercise-profile.kdl`](../experiments/exercise-profile.kdl), not here. The
command refuses a pack whose population is not 200. Over budget is reported; past the
stop line it fails. A new regression blocks adoption. When the accepted baseline already
fails a stop line, an independently useful candidate may advance under D255's paired
nonregression rule while that absolute gate stays red; it does not qualify the whole
project. Agents may not move a stop line or rename the workload to turn red evidence green.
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
tallies (`Deed` and `GuildDeed`); now it records 1.5M. A `--metrics-only` worker needed about 1.8 GiB at
its peak and a full `batch` worker about 3.4 GiB in this historical 500-person workload.
These figures do not size a 10,000-person worker; use the active campaign's measured
reservation and the host/container's remaining capacity. `--metrics-only` produced the
same chronicle, inputs and 8,127 of 8,131 metrics (the four others are wall-clock timings)
in 113 s against 290 s. Current candidate screens use `--screen`: `--metrics-only` still
writes full run artifacts and daily snapshots. Keep saved runs for named diagnostic or
qualification needs. What remains is the history itself: one copy in the run, a second in the evaluation's
loaded run, a third in its replay. Keeping it out of memory (a smaller event, fewer events, or paged
storage read back on demand) is the change that removes it.

`batch --screen` saves compact metrics instead of snapshots, so it has no checkpoint restores or floor replays: on the same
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
page bytes and peak resident size at 30 and 90 days, read from the
rendered file and the process, under conditions that support the comparison. The reference host used the external
`perf-gate-ready` helper before and after; that helper is not a cloud prerequisite.
Record equivalent host and workload observations, apply the cloud measurement policy
above, and leave an unestablished timing claim pending while other checks continue. A render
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
  limit. The worldlab executable shrank from 53,258,632 to 36,809,352 bytes. One candidate release build took 3m07s;
  build time was not compared. `iteration` (opt-level 2, no LTO, incremental, 16 codegen
  units) is the feedback default of `make run`, `make probe` and `make exercise`: nearly as fast as
  release on small worlds and much quicker to rebuild. A run of hours at 10,000 people is
  [built as `release`](#the-baseline-for-a-sixfold-cheaper-research-run-2026-12-26). `iteration-test` adds debug assertions for tests.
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

The single-world performance qualification workload is 1,000 people on ten floors over
180 days, where a single run rather than a batch is slow. This diagnoses scaling; the
balance campaign's 10,000-person targets and stage checks still apply.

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
render is far under it. Busy-host wall time is observational: retain paired work, CPU
and host evidence before making a speed claim. The output HTML must
be byte-identical before and after a change that is not meant to alter it (`cmp`).

### Method

The recorded command below uses macOS `time -l`. On Linux, use the corresponding GNU
`time -v` process high-water mark or an isolated cgroup measurement, naming what it counts;
do not silently compare different memory scopes. Missing platform-specific tooling does
not block unrelated campaign work.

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

## Exact-engine baseline and optimization tranches (2026-12-20)

Measured on an E2 Linux `x86_64` VM (Intel Xeon Platinum 8581C, 4 uncapped vCPUs, 15.13 GiB cgroup
`memory.max`, Ubuntu 24.04.5 LTS, static `x86_64-unknown-linux-musl` `iteration` profile built with
`nightly-2026-11-09` and `mold 3.0.0`, one simulation at a time, zero swap growth).

Pre-optimization anchor: `256567132` (`worldlab-iter`). Candidate: `228bf24f4` (six exact-engine
optimization commits `997b9f44d`, `2e573b330`, `75c522945`, `6a002cfd7`, `6dff3ea6f`, `d57513c7f`,
plus randomized differential tests and `receipt.rs` cause-count order fix in `228bf24f4`).
Reference runs apply `patch tuning { settle-full-every 0 }`. All runs are interleaved AB/BA pairs;
sim-only user CPU subtracts the measured 10-floor KDL startup/compile floor (`INIT-10f`: 6 people,
1 day: `1.23 s` anchor, `1.34 s` candidate).

| Workload (10 floors, 15 days, seed 1) | Exact hash (16 hex) | Anchor `256567132` user (sim) | Candidate `228bf24f4` user (sim) | Sim-only delta | Peak RSS (anchor → cand) |
|---|---|---:|---:|---:|---:|
| `100p` production | `65480df74b3c2c6f` | `8.51 s` (`7.28 s`) | `6.90 s` (`5.56 s`) | −23.6% | `169 → 170 MiB` |
| `100p` reference | `d711c381d4f10dd4` | `9.25 s` (`8.02 s`) | `8.39 s` (`7.05 s`) | −12.1% | `169 → 170 MiB` |
| `500p` production (mean 2 pairs) | `e2adc247d09286ed` | `26.70 s` (`25.47 s`) | `25.05 s` (`23.71 s`) | −6.9% | `196 → 197 MiB` |
| `500p` reference (mean 2 pairs) | `592d988c8cff44e7` | `35.11 s` (`33.88 s`) | `30.79 s` (`29.45 s`) | −13.1% | `226 → 226 MiB` |
| `1,000p` production | `0a4496938fdb5362` | `44.13 s` (`42.90 s`) | `41.05 s` (`39.71 s`) | −7.4% | `279 → 282 MiB` |
| `1,000p` reference | `34d9e022e50e7efc` | `69.37 s` (`68.14 s`) | `53.84 s` (`52.50 s`) | −23.0% | `328 → 322 MiB` |

Every paired hash matched byte for byte. **A run's hash covers its overlays' paths and bytes.** The pack
lists each source file with its digest and the world hash covers the pack's fingerprint, so two
overlays that set the same value give different hashes. The reference hashes above belong to
`--overlay .work/item2/ref-overlay.kdl` holding exactly `patch tuning {`, four spaces and
`settle-full-every 0`, and `}`, each on its own line. `--profile reference` reads
`experiments/reference-profile.kdl` and has its own hashes, under [2026-12-22](#second-e2-host-2026-12-22).

A seventh candidate tranche (`worldlab-opt10`, cached kind
metadata in global belief eviction and borrowed `CandidateIndex` bypass) preserved all hashes but
regressed reference CPU (`33.50 s` vs `31.00 s` mean user on `500p` ref) and was rejected.

## Memory architecture audit and 10,000-person mobile budget (2026-12-20)

Measured on the same E2 VM via `--features memory-audit` (`500p`, `10f`, `15d`, `reference`, seed 1),
`memory_architecture_audit` (`100p`, `10f`, `10d`, shipped pack), and `Play` (`worldlab game --policy cautious --check`):

- **Owned-state attribution (`500p`, `10f`, `15d`, `reference`, before `StoredEvidence`)**:
  - `peak_allocation_bound_bytes`: `58.20 MiB` (`116.4 KiB/person` excluding chronicle)
    - `players_bytes`: `36.22 MiB` (`72.44 KiB/p`, **62.2%** of owned state)
    - `commitments_bytes`: `8.00 MiB` (`16.01 KiB/p`, **13.8%**: `5.50 MiB` storage, `2.50 MiB` details)
    - `content_bytes`: `4.80 MiB` (fixed for 10f; ~15–20 MiB projected for 100f)
    - `unclassified_bytes`: `4.52 MiB` (`9.04 KiB/p`, **7.8%**)
    - `propagation_bytes`: `4.15 MiB` (`8.30 KiB/p`, **7.1%**)
    - `fights_bytes`: `0.52 MiB` (**0.9%**)
- **Per-player breakdown (`100p`, `10f`, `10d`, shipped pack)**:
  - Before `StoredEvidence`: `62,869 B/p` total — `beliefs` `33,629 B/p` (**53.5%**, `Belief=188 B`, `EvidenceStatus=136 B`, 64% empty `prior_receipts`/`support`), `relations` `10,652 B/p` (**16.9%**, `Relationship=128 B` + `presumed`/`memories`), `incidents` `7,242 B/p` (**11.5%**, `Incident=176 B`, 86% empty trails), inline `Player` `5,447 B/p` (`4,256 B` struct), 7 `BTreeMap` bounds `2,593 B/p`, rest `3,306 B/p`.
  - After `StoredEvidence` (`Belief`: `188 B → 96 B`, `40 B` inline + `Option<Arc<EvidenceTrail>>` spilled only when non-empty, exact `EvidenceStatus` wire serialization): `beliefs` dropped `33,629 → 21,096 B/p` (**−37.3%**), total `players_bytes` dropped `62,869 → 50,336 B/p` (**−19.9%**).
  - Interleaved AB/BA `500p` (`10f`, `15d`, seed 1): production `31.20 → 30.45 s` (**−2.4%** CPU) and RSS `196.9 → 188.9 MiB` (**−8.0 MiB**); reference `41.44 → 39.16 s` (**−5.5%** CPU) and RSS `224.2 → 212.2 MiB` (**−12.1 MiB**), with byte-identical hashes (`e2adc247d09286ed`, `592d988c8cff44e7`).
- **Batch measurement & `Play` RSS**:
  - AINC-9 sealed-segment batch measurement (`8fa731490`) cut `500p, 10f, 20d` `batch --screen` peak RSS from `380.4 → 304.4 MiB` (**−20.0%**) with 7,965/7,965 non-timing metrics and 26/26 story patterns identical.
  - `Play` (`cautious --check`): `100p, 3f, 10d` = `153.4 MiB` RSS, `5.8 MiB` save; `1,000p, 10f, 5d` = `424.4 MiB` RSS, `23.0 MiB` save (both replay-verified).
- **Path to S6 (`< 300 MiB` at 10,000 people)**:
  - Compact `EvidenceStatus` on `Belief` (landed: saves ~125–300 MiB at 10,000p) and `Incident` (next: saves ~40–100 MiB).
  - Cold-boxing sparse `Player` subsystems (`4,256 B → ~1.5 KiB`: saves ~28 MiB) and flat-vec sparse maps for empty drift `BTreeMap`s (~20 MiB).
  - Disk-paged / bounded sealed segments for `chronicle` and `propagation` in `Play` so resident memory stays flat with run length.

## Second E2 host (2026-12-22)

A fresh cloud VM: 4 vCPU Intel Xeon at 2.10 GHz (model 207), 15 GiB, no swap, Ubuntu 24.04, static musl
`iteration` build with `nightly-2026-11-09` and Mold 3.0.0. Every hash recorded above was reproduced at
`9641aed85`, so figures from the two hosts differ in speed and in nothing else. `--profile reference` hashes,
seed 1, 10 floors, 15 days: 100 people `f61488c15abc793a`.

**Hundred-floor startup.** `perf record` on 6 people, 100 floors, one day put about 55 percent of the time in the
compiler's duplicate check, which read every earlier declaration for each new one, in the world pack and again in
the battle and text packs. Looking the name up instead (`source::Entities`), hashes identical, single runs in AB/BA order:

| 6 people, 1 day, seed 1 | `9641aed85` user | With the lookup |
|---|---:|---:|
| 100 floors (`3c1387e31a5fc077`) | 16.93 s | 9.62, 9.64 s (**−43%**) |
| 10 floors (`2f535c506aa498f4`) | 1.47 s | 1.41 s |

`crates/cardinal/src/calibrate.rs` and `crates/base/src/calibration.rs` are hashed into every pack's calibration
stamp: any edit to either, tests included, moves every hash without changing the world.

The repeated names in placed declarations and in life rules are now looked up too (`c06aa9d72`, whose subject line is
wrong: it is a `perf(cardinal)` change). 100 floors then start in 7.4 to 8.7 s. A run from a compiled `--release` skips the
compiler altogether: 0.77 s and 156 MiB against 230 MiB for the same hash, so repeated runs of one pack should use one.

**Copies in the static build.** musl's x86-64 `memcpy` and `memmove` use `rep movsq` and single-byte loops at every length.
Encoding and decoding copy a few bytes at a time, so they took 10.3 percent of a simulated day and 44 percent of continuing a
checkpoint. A routine of our own replaced both on that target only; `crabc-memory` has since taken its
place ([below](#the-copy-routine-qualified-on-its-own-2026-12-22)). macOS and arm64 keep their own.

| `--profile iteration`, user CPU, AB/BA | Before | After |
|---|---:|---:|
| `run`, 500 people, 10 floors, 15 days, seed 1, reference (`592d988c8cff44e7`), 4 pairs | 42.17 s (41.05–44.32) | 36.29 s (35.15–37.56), **−13.9%** |
| `time-from` day 60 for a day, 1,000 people, 35 floors, seed 3, reference (`0e552eae129329ee`), 4 pairs | 25.40 s | 14.51 s, **−42.9%** |

"Before" is `c06aa9d72` for the run, and the same with the smaller incidents below for the continuation.

**Restoring a world to run on.** `time-from` and `diagnose-from` now read both histories a piece at a time, no further than
the checkpoint, and hold the chronicle sealed as a run does: 2.46 million events held whole were the largest thing in memory.
The same continuation, with the same hash:

| 1,000 people, day 60 to 61 | User CPU | Peak RSS |
|---|---:|---:|
| `c06aa9d72` | 24.95 s | 1,163 MiB |
| With the copies and streamed files | 14.51 s | 1,024 MiB |
| With the chronicle sealed as it is read | 14.8 s | **552 MiB** |

A simulated day is about 6.3 s of that. Hashing the world at the end is another 3.5 s, because the hash covers both histories.
`scripts/checkpoints.sh` checks all seven library checkpoints, a day each, in 54 s.

**What a mature world holds.** `cargo run --example state-memory -- RUN DAY` over that checkpoint (1,000 people, day 60):

| Bytes a person | | | |
|---|---:|---|---:|
| Commitments | 33,982 | Relationships | 8,003 |
| Beliefs | 32,851 | Relationship memories | 8,195 |
| Propagation, compressed | 29,823 | Incidents and impressions | 4,655 |
| `Player` itself, with spare capacity | 8,375 | Seven maps | 2,605 |
| Everything else of a person | 3,814 | The world in all, packs included | 177,397 |

- `Incident.evidence` is now a `StoredEvidence`, as a belief's is: 176 to 80 bytes, the wire format and hashes unchanged, CPU
  unchanged (24.95 against 24.45 s for the continuation above, within noise).
- The chronicle is outside that table. A run seals its old events and so, now, does a restored world.
- Saving a run built the propagation file in memory every fifth day, and loading read it whole. Both now stream, and a
  checkpoint's body is written without a second copy.
- **Commitments, 33,982 to 8,227 bytes a person.** A page of 256 was compressed only once all of it was settled, so one
  guild membership kept 255 old meals and outings in full: 431 of 892 pages, 24 MB, never closed. A page is now sealed
  around at most 16 that are not settled, and sealed again when they are. A restored history is sealed as it is read. The
  world falls from 177 to 135 MB and `time-from` day 60 from 552 to 414 MiB (`0e552eae129329ee`), CPU unchanged. A
  `run` of 1,000 people, 10 floors, 15 days (seed 1, production, `0a4496938fdb5362`) peaks at 231 MiB against 245.
- **Propagation, 29,823 to 15,616 bytes a person.** The log of who learned what is written and never read by a running
  world. Each stretch of 4,096 records is now kept as columns, like with like, before it is compressed. The saved form is
  the same. The world falls to 120 MB, and to 116 once a restored one gives back the room for 1,000 more people it was read with.
- `state-memory` now lists the parts outside the people too. After both changes the largest are propagation 15.6 MB,
  messages 8.4, commitments 8.3, the packs 7.3 (once a process) and parties, one for every party ever formed, 4.3.

- **Beliefs, 32,851 to 19,616 bytes a person.** Nearly nine in ten were seen once by their holder, at the minute they were
  learned, and nothing else is on record: of 156,903 held by the living here, 89 percent name themselves and that minute as
  their origin, and 59 percent hold nothing more. `StoredEvidence` now keeps the origin alone for those, in 24 bytes for 40, and
  packs the rest behind it only where there is any, about 28 bytes in place of 80. A belief's own `origin` was equal to the
  known one in all of them, so it is packed with the rest when it differs; a belief is 64 bytes for 96 and is saved as before.
  All five checkpoints tried and their next days keep their hashes. CPU is unchanged: `time-from checkpoints/spread 20 4`,
  five interleaved pairs, median 16.6 against 16.7 s. The world falls from 116 to 102 MB.

- **History that is closed, to disk.** The table leaves out the largest thing of all: the sealed chronicle, 27.9 MB here by day 60,
  and with propagation the only part that grows for as long as a run does, 44 KB a person by then. A saved run now keeps both in an
  unnamed file on its own disk and only their places in memory (`World::keep_history_in`). `world`, 1,000 people, 20 floors, 30 days,
  seed 3, production, with `MIMALLOC_PURGE_DELAY=0` so that freed memory is not counted: 236 MB resident at the end for 253, 304 at
  its peak for 320, and the same final hash (`6b9dc99b19ed492a`). At 500 people the saved chronicle, propagation and day 30
  checkpoint are the same bytes, and CPU is 77.9 s for 76.2, one run each. Most of what is left at that size does not grow: about 90 MB
  is there before the first day (the program, the packs, the codex).

- **What the dead knew, asleep.** 302 of these 1,000 are dead and kept 42 KB each of beliefs, incidents, ties and places seen.
  Taking those away for a day showed that nothing reads the beliefs or the places, and next to nothing the rest. They are now
  packed when the day turns (`World::rest_what_is_past`) and opened again by whoever does ask, so no reader has to know
  (`a2_model::pages::Dormant`). The world falls from 102 to 91.8 MB, the next days of `town` 3 and 10, `spread` 20 and 40 and `front` 60
  keep their hashes, and CPU is the same: medians 6.60 s against 6.76 on `spread` 20 for 2 days (6 pairs), 11.44 against 11.38
  on `front` 60 (3 pairs).

  *Corrected 2026-12-23.* That figure was taken just after they were packed. In a running world the same midnight woke the beliefs and
  incidents of every one of them again: strain fades for everyone, which asked how many beliefs they hold, and impressions are read afresh for
  everyone. So the world held 102 MB for the rest of the day, and paid for packing them anew each night. Both now read without waking
  (`Dormant::count`, `Dormant::peek`), and of 303 dead all 303 still sleep at the end of a day (`front` 60 for 3 days), so the 91.8 MB and
  what follows hold from here on.

- **Old mail and old parties, asleep.** Both are lists that only grow, and 1,000 people had 8.4 MB of messages and 4.3 MB of parties by
  day 60, nearly all of it finished with. They are now a `Ledger` (`a2_model::pages`): pages of 1,024 records, all but the last two packed
  when the day turns and opened for whoever asks. It is saved as the plain list it was. Two readers went over the whole of it every time
  and no longer do: an offer of a raid looks only at mail since the raid was called, and the invariants look only at parties that are
  awake, since a packed one has not changed. Messages fall to 2.0 MB, parties to 0.4 and the world from 91.8 to 81.4. The next days of
  `town` 3 and 10, `spread` 20 and 40 and `front` 60 keep their hashes. CPU is the same within the noise: medians 6.68 s against 6.77 on
  `spread` 20 for 2 days (6 pairs), 12.17 against 11.96 on `front` 60 (3 pairs, minima 11.49 and 11.68).

- **Old promises, to disk.** Of the 8.3 MB of commitments here, 4.2 are sealed pages, and they grow for as long as a run does. A page that
  waits on nothing is never sealed again, so a saved run now moves it to its history file as the day turns
  (`CommitmentStore::put_away`); a page still waiting stays, since it will be written again. A world with no store, as in the table, keeps them in
  memory as before. The five next days above keep their hashes, a saved run (`world`, 300 people, 10 floors, 14 days, seed 3,
  production) leaves the same checkpoints, chronicle and final hash, and CPU is no higher: medians 7.23 s against 7.60 on `spread` 20 for
  2 days (5 pairs), 12.68 against 13.43 on `front` 60 (3 pairs), both within the noise. Another 3.6 MB is the 64 pages kept open.
  Not taken: keeping 32, 16 or 8 of them saves 1.8, 2.7 or 3.2 MB, and `front` 60 then takes 4, 4 or 8% longer (median of 3).

**A phone's budget for 10,000 people.** S6 asks for 300 MiB. With 10 MB for the packs that is 30 KB a person. A person on day
60 held 95 KB and 28 more of sealed chronicle before those last four changes, and no 10,000-person world has been measured since, so this is a plan and not a
result:

| KB a person | Day 60, 1,000 people | Budget | What it takes |
|---|---:|---:|---|
| Beliefs | 19.6, now 13.7 | 10 | The dead's are packed. Then the living's not read in a week, which first needs a decision not to read them all |
| Relationships, memories, what others are presumed to know | 16.2, now 12.3 | 6 | 62 ties, each with 2 memories and 4 presumed facts; the same |
| Propagation | 15.6 | 0 | Done for a saved run: on its disk |
| Chronicle, sealed | 27.9 | 0 | Done for a saved run: on its disk |
| `Player` itself | 4.3 | 3 | Rare parts behind a pointer |
| Commitments and messages | 16.7, now 10.3 | 4 | Old messages are packed, and 4 KB of what is left goes to a saved run's disk. The 64 open pages do not grow with the run |
| Incidents, maps and the rest of a person | 11.0 | 4 | |
| Everything else in the world | 12.0, now 8.1 | 3 | Old parties are packed. Then expeditions and fights that are over |

Beliefs decide it: nothing else brings 10,000 people under 300 MiB while they are held as they are.

**The living's beliefs hold no unread block (2026-12-23).** `front` 60, 697 living people run a day on: 157,246 beliefs in lists with room for 169,726, 43,632 ties, 86,303
memories, 170,286 presumed facts with no spare room. All the room to spare is worth 1.0 MB of 81. Every kind of belief is gone through by some decision, so packing one means unpacking it
again the same day; 30 percent are over 14 days old, and packing those without cost would save 2.5 MB. A smaller `Belief` (64 bytes) saves 8 a belief at the price of a second allocation
for those that hold more evidence. None is worth its complexity while the whole must fall by half.

**Reading a screen's results.** The full screen's metrics go over the chronicle some twenty times, and a run holds its old
events sealed, so each pass decoded them again: 43 percent of the reading. A chronicle of at most 524,288 events is now
opened once for them; a longer one is still read a stretch at a time. `batch --screen --profile production`, 500 people, 10
floors, 20 days, seed 1 (`3a392cf8b3d31d14`), two AB/BA pairs: 4.97 to 2.27 s of 47, with equal metrics, and 326 against
273 MiB of peak memory.

## The accelerated profile (2026-12-22)

`--profile accelerated` differs from production in two ways. A routine day is decided in full once a day instead of every
eight hours (`settle-full-every 1440`). And someone whose wait is cut short by mail, to them or their company, answers it and
waits out the rest instead of thinking their day over (`World::wait_on`). Only this profile does the second, so production
and reference keep their hashes. On seeds 1 and 2 it took 4 to 9 percent off a run that already settled by the day.

**What it costs and shifts.** E2, 500 people, 10 floors, 15 days, seeds 201 to 208, `batch --screen`; paired differences from
the reference with 95 percent intervals. Builds and tests ran beside part of the reference runs, so read the times as rough.

| | Reference | Production | Accelerated |
|---|---:|---:|---:|
| Simulation time a world | 38.5 s | 27.7 s (−28%) | 21.6 s (−44%) |
| Full decisions | 106,395 | −24% | −47% |
| Levels held by the living | 2,158 | −106 ± 53 (−5%) | −360 ± 39 (−17%) |
| Deaths | 8.4 | +0.6 ± 4.2 | −1.9 ± 2.9 |
| Money held | 1,851,169 | −136,805 ± 221,643 | −67,257 ± 137,857 |
| Promises kept | 12,894 | −2,999 ± 526 (−23%) | −5,891 ± 311 (−46%) |
| Career changes, permille | 1,032 | 0 ± 9 | −12 ± 8 |

Its levels and promises are therefore wrong by themselves. Only a difference between two accelerated arms means anything.

**Does it predict what a change does?** 15 interventions on those eight seeds under both profiles, by the
[rule](../experiments/trust/README.md) written first (`5c98d10c4`; every arm in `experiments/trust/results-20261222.tsv`):

| Domain | Clear on the reference | Same direction | False promotions | Verdict |
|---|---:|---:|---:|---|
| Progression (levels) | 5 | 5 | 0 | **Trusted** |
| Economy (money held) | 5 | 5 | 0 | **Trusted** |
| Commitments (promises kept) | 5 | 5 | 0 | **Trusted** |
| Mortality (deaths) | 2 | 2 | 0 | Not tested |
| Careers (changes) | 2 | 2 | 0 | Not tested |

- Trust is thin outside progression: each domain has exactly the five clear effects the rule asks for. With 70 comparisons
  three or four pass as clear by chance, and `offers-easy` on money and `hp-more` on promises barely do.
- It sees small effects poorly, and can see one that is not there: `xp-less` cost promises clearly (−793 ± 393) under it and
  not on the reference (+154 ± 277). So a candidate it ranks still needs its reference pair.
- About 8 deaths a world are too few to test mortality at 500 people in 15 days. That needs more deaths, not more arms.
- **S3's tenth is out of reach this way.** With no decisions at all, about 30 percent of a 500-person run would remain: fights,
  witnesses, daily reviews and events. Only a day settled for a town together (D217) removes those.

### Town days (2026-12-22)

**The profile above saved almost nothing in a grown world.** Over the seven worlds of the checkpoint library (one or two days
from each checkpoint, seed 1, E2, interleaved runs) it took 55.5 s against the reference's 60.7. By wake, 75 to 85 percent of a
grown world's time goes to people behind the front: a third or more to those alone in town, a sixth to those there in a party,
a quarter to those out in the fields. Mail, company and outgrown fields kept nearly all of them deciding in full.

So in an accelerated world each floor behind the front now lives one day in four in full, everyone there on the same day, and
is settled for the other three (`World::town_day`). On a settled day people answer mail, eat, rest and earn their career's
measured day. Company, a level above the fields and unread mail no longer hold them back. These still do: a wound, an
infection, a nerve break, a romance in progress, a way up to a higher floor, a raid, a boss goal, a promise falling due, and
being outside the town. Production and reference take none of this and keep their hashes. (Promises changed [later](#promises-kept-by-rule-2026-12-22).)

| | Reference | Before | Town days |
|---|---:|---:|---:|
| Checkpoint library | 60.7 s | 55.5 s | 31.7 s (0.52) |
| 500 people, days 1 to 15, seeds 201 to 208, a world | 38.5 s | 21.6 s | 19.7 s (0.51) |

What it shifts on those eight seeds, against the reference: levels −274 ± 57 (−13%), deaths −1.9 ± 3.8, money −367,296 ±
217,832 (−20%), promises kept −7,064 ± 524 (−55%), career changes −14 ± 11 permille.

What it does to a grown world, one run each, so only a first look:

| Continued from | | Levels gained | Arrivals on a new floor | Deaths | Floors cleared, on day |
|---|---|---:|---:|---:|---|
| `town` 7, 10 days | Reference | 246 | 574 | 4 | 3 (8.9), 4 (12.7) |
| | Town days | 235 | 647 | 5 | 3 (9.1), 4 (11.9), 5 (15.0) |
| `spread` 20, 10 days | Reference | 618 | 1,896 | 55 | 7 (24), 8 (28) |
| | Town days | 496 | 1,334 | 37 | 7 (25.4), 8 (28.3) |
| `spread` 40, 8 days | Reference | 190 | 1,197 | 31 | 11 (42.8) |
| | Town days | 133 | 645 | 13 | 11 (42.5) |

The front keeps its pace. Behind it people move, risk and die less, so deaths in a grown world are not to be read from it.

**The trust corpus again**, same rule, changes and seeds (`experiments/trust/results-20261222-town.tsv`). The reference arms
are the ones above. Nothing was tuned on these seeds, but they had been looked at once for the earlier form, so this is a
second look and not a first.

| Domain | Clear on the reference | Same direction | False promotions | Verdict |
|---|---:|---:|---:|---|
| Progression (levels) | 5 | 5 | 0 | **Trusted** |
| Commitments (promises kept) | 5 | 4 | 0 | **Trusted**, at the rule's edge |
| Economy (money held) | 5 | 3 | 0 | **No longer trusted** |
| Mortality (deaths) | 2 | 2 | 0 | Not tested |
| Careers (changes) | 2 | 2 | 0 | Not tested |

It misses the two small effects of proposal appetite on money. Summed levels are not how far the front gets: floor clears, raids
and deaths need a test of their own, on grown worlds.

**Tried and dropped.** One lived day in seven: 12 percent cheaper than one in four, with fewer promises and levels. Not waking
people for a promise that is only proposed: slower (36.1 s over the library), as the mail it leaves unanswered costs more.

**What is left**, on `spread` day 40: the lived days 40 percent, promises falling due 16, the front 14, people outside 12.
A settled day costs about a fourteenth of a lived one.

### Promises kept by rule (2026-12-22)

Counted by what kept people deciding on a settled day, the promises were nearly all of the kind that asks only for being there: a
meeting, a party invitation or a meal, half of them not yet answered. Such a promise is now kept without a decision
(`World::kept_by_rule`): the person goes to the place, if it is safe and one road away on their floor, or stays at it until its time is over.
What the promise does when both are there, and what comes of not turning up, are the ordinary rules, so the deeds and ties stay each
person's own. One that asks for goods or col they lack, or for more than being there, or that leads out of the town, is decided as before.
Two faults came to light. An offer they said yes to and could not take up was accepted again each minute. And a settled day credited a
career's measured day by the minutes of 24 hours though only the 15 waking ones were waited, at the xp of level 1 however high the level.

| Checkpoint library, wall time, one core, mean of 2 | Reference | Town days | With promises by rule |
|---|---:|---:|---:|
| `town` 3, 7, 10 for 2 days | 6.06 s | 4.62 s | 4.00 s |
| `spread` 20, 40 for 2 days | 13.66 s | 6.89 s | 4.77 s |
| `front` 60 for a day | 6.89 s | 3.82 s | 3.51 s |
| All | 26.61 s | 15.33 s (0.58) | **12.28 s (0.46)** |

`spread` 40 is now at 0.28. On the four tuning worlds (500 people, 20 floors, seeds 11 to 14, days 20 to 28), against the reference,
where the control is the mean of three near-equal arms and four worlds say little about small differences:

| | Reference | Town days | With promises by rule |
|---|---:|---:|---:|
| Days left when floors fell, summed | 8.8 | 8.8 | 9.1 |
| Raiders at musters | 133 | 126 | 129 |
| Deaths | 49 | 45 | 47 |
| Promises kept, whole run | 23,309 | 20,432 | 19,491 |
| Friendships | 569 | 511 | 494 |
| Levels gained | 437 | 364 | 396 |

People still promise less, since they decide less, and have made fewer friends for it. Whether it predicts what a change does is for the
seeds kept back, 301 to 308.

**Does it predict what a change does to a grown world?** Judged once, with the profile fixed beforehand, on eight worlds nobody had looked
at (seeds 301 to 308, 500 people, 20 floors, day 20 to 28), with 13 kinds of change the first corpus never used and the mean of three
near-equal arms as control (`experiments/trust/results-20261222-late.tsv`, rule in `experiments/trust/README.md`):

| Domain | Clear on the reference | Same direction | False promotions | Verdict |
|---|---:|---:|---:|---|
| Front (days left when floors fell) | 5 | 4 | 0 | **Trusted**, at the rule's edge |
| Society (friendships) | 5 | 4 | 0 | **Trusted**, at the rule's edge |
| Progression (levels gained) | 7 | 6 | 0 | **Trusted** |
| Commitments (promises kept) | 9 | 6 | 0 | **Not trusted** |
| Mortality (deaths) | 4 | 3 | 0 | Not tested |
| Raids (people at musters) | 2 | 2 | 0 | Not tested |

What it gets wrong is small beside its noise. On promises it finds the one large effect (choosier offers, −1,104 on the reference,
−818 here) and misses three under 300 of 23,666. On floor clears it misses `meeker-levels` (−0.9 ± 0.8). No change that did clear
harm came out clearly good. Its own bias is not small: 16 percent fewer promises kept, 18 percent fewer deaths, 15 percent fewer levels, 12
percent fewer friendships and 7 percent less of the front, raiders equal. So it compares changes and does not state what a world is like. Effects also come out
smaller than they are, about half on friendships and levels.

This replaces the older verdict for grown worlds. Promises were trusted on young ones under the form before; careers and that
corpus have not been judged again under this one. The accelerated arms took 23.7 s a world with restoring and measuring, against 43.3
for the controls, timed beside other work and so only roughly.

`diagnose-from --measure` also unpacks a history of up to a million events once instead of some twenty times: such a run, 8 days of a
500-person world grown to day 20, takes 16.4 s of CPU in place of 19.3 and 402 MB in place of 326, with every metric the same.

**Raids and deaths, asked again.** The same profile, twelve unseen worlds (seeds 401 to 412, else as above) and ten changes chosen for moving
raids or deaths, written down first (`experiments/trust/results-20261222-raids.tsv`, worldlab of `7d80e50d8`, E2, judged once):

| Domain | Clear on the reference | Same direction | False promotions | Verdict |
|---|---:|---:|---:|---|
| Mortality (deaths) | 6 | 5 | 0 | **Trusted**, but blind to `few-strangers` |
| Raids (people at musters) | 3 | 3 | 0 | Not tested: too few changes move it |
| Economy (money held) | 5 | 5 | 0 | **Trusted**, at the rule's edge |
| Front | 6 | 6 | 0 | Still trusted |
| Progression | 7 | 7 | 0 | Still trusted |
| Society | 3 | 3 | 0 | Too few to add or take away |
| Commitments | 6 | 6 | 0 | Passed here, failed above |

Raiders who do not wait to be ready cost 18.1 ± 4.1 deaths of 47 on the reference and 17.1 ± 2.3 here, 19.6 ± 6.6 raiders of 125 and
27.2 ± 7.1, and 5.8 ± 1.8 days of front and 5.2 ± 1.6. The one death effect it does not see is `few-strangers` (−6.1 ± 5.6 against
0.1 ± 3.9). On raids every clear effect is found, in both corpora, but there are only three kinds of change behind them, so turnout stays without a
verdict, and it leans: `loners`, `sleepless` and `hunts-tire` read 7 to 10 raiders lower here than on the reference, `loners` clearly so where the
reference shows nothing. Promises stay untrusted. Passing once was not written down as enough to undo a failure, and the two corpora share changes. In level the
profile has 12 percent fewer deaths, 24 percent less money, 16 percent fewer promises kept, 14 percent fewer levels, 12 percent fewer friendships and 8
percent less of the front, with raiders 2 percent up. A run took 23.2 s with restoring and measuring against 37.2 s, beside other work.

**Tried and dropped.** One lived day in seven again, now that promises are cheap: no faster over those 8 days (24.7 against 24.5 s a run), though
15 to 30 percent faster over 7 to 14 days of the checkpoint library, and further from the reference in every measure but friendships: levels fall to 368,
deaths to 42, raiders to 122. Not worth it. A lived day from 06:00 to 06:00 in place of midnight to midnight, which the text above said and the code never did: 12 percent dearer, for the
night that nobody has reason to live.

### How far this can go (2026-12-23)

Where the accelerated profile's time goes was asked by switching parts of it off, in throwaway builds of the tree this section lands with (E2, one
core, reference pack, seconds of simulation, the lower of two, `time-from` over the checkpoint library: 2 days each, `front` 1; tests ran beside it, so to within a tenth):

| | Reference | Accelerated | No lived days | Nobody behind the front but boss hunters decides | Nobody behind the front decides |
|---|---:|---:|---:|---:|---:|
| `town` 3, 7, 10 | 5.06 | 2.66 | 1.49 | 1.76 | 0.84 |
| `spread` 20, 40 | 8.50 | 2.99 | 2.63 | 1.78 | 1.13 |
| `front` 60 | 5.58 | 2.45 | 1.93 | 0.92 | 0.73 |
| All | 19.13 | 8.10 (**0.42**) | 6.05 (0.32) | 4.47 (0.23) | **2.70 (0.14)** |

(The third and fourth columns also have no lived days. Timed again alone, over the library remade after the gates' fault below, it is 18.58 against 8.63 s, **0.46**, so take 0.42 for the noise of that day.)

**S3's tenth is out of reach with the front lived in full.** Even with every wound, promise, journey and boss hunt behind the front left alone, 0.14
remains: the front's own people, their fights, and what follows from any act. Each step toward it takes away something people do: a quarter
of what is left is the lived days, a fifth is those with a reason of their own to act, a fifth is the hunt for the boss.

**Tried and dropped: thinking once on a lived day.** Deciding once and settling the rest of the day, as the profile did before towns were settled, makes
accelerated runs four times faster (18.4 to 4.5 s over the library, 4 days each, `spread` 20 for 2). That is a tenth of the reference, and it is a different world. On the
four tuning worlds, mean of three near-equal arms, against the reference:

| | Reference | Accelerated | Thinking once |
|---|---:|---:|---:|
| Days left when floors fell | 8.8 | 9.1 (+3%) | 6.4 (−28%) |
| Raiders at musters | 133 | 129 (−3%) | 110 (−17%) |
| Deaths | 49 | 47 (−5%) | 20 (−60%) |
| Promises kept, whole run | 23,309 | 19,491 (−16%) | 17,203 (−26%) |
| Friendships | 569 | 494 (−13%) | 450 (−21%) |
| Levels gained | 437 | 396 (−9%) | 257 (−41%) |

### Judged again after the pause between gates (2026-12-23)

Engine `27640131a`, unchanged profile, 16 changes and two controls, twelve worlds of 500 people grown to day 20 and run for 8 days, judged once by
the rule in [experiments/trust](../experiments/trust/README.md#after-the-pause-between-gates), written before. `results-20261223-gates.tsv` holds every effect.

| Domain | Clear effects | Same direction | False promotions | Verdict |
|---|---:|---:|---:|---|
| Front | 8 | 8 | 0 | **Trusted** |
| Mortality (deaths) | 5 | 5 | 0 | **Trusted** |
| Progression (levels gained) | 10 | 10 | 0 | **Trusted** |
| Economy (money held) | 7 | 7 | 0 | **Trusted** |
| Society (friendships) | 7 | 5 | 0 | **No longer trusted** |
| Commitments (promises kept) | 12 | 12 | 0 | Passed, still not trusted |
| Raids (raiders) | 3 | 3 | 0 | Not tested |

Friendships fail on two changes that touch them in passing: people who take only good offers make 22.4 ± 5.7 more friends on the reference and 1.5 ± 6.7 fewer here, and
`meeker-levels` 6.9 ± 5.6 more against 0.8 ± 4.0 fewer. The changes aimed at friendship come out in the right direction at about half their size (`friends-hard` −111 against −45,
`forgetful` −61 against −28), probably because most friendships form on days a town does not live in full here. Promises passed with all twelve; the page said beforehand that a pass here
would not undo their failure on seeds 301 to 308, so it does not, and they need a corpus that says it may. Of four new changes meant for raiders only `doubting` moved them. One effect on money
shows here and not on the reference: `offers-choosy` −307,000 ± 161,000 against 73,000 ± 217,000. In level the profile has 11 percent fewer deaths, 14 percent fewer levels, 12
percent fewer friendships, 16 percent fewer promises kept, 23 percent less money and 4 percent less of the front, raiders 1 percent down.

**Careers.** Asked by themselves on young worlds, eleven changes on seeds 601 to 608 ([rule](../experiments/trust/README.md#whether-people-change-what-they-do), `results-20261223-careers.tsv`):
eight clear effects, seven in the same direction, so **trusted**. The miss is a small one, characters that drift further (3.2 ± 2.8 changes per thousand people against −0.1 ± 2.4). Order
holds better than size: no margin before a change makes 110 ± 22 more changes on the reference and 67 ± 6 here, but making all traits and skills weigh the same makes 27 ± 11 there and 78 ± 15 here,
so do not rank such a change against others by its size. The same change also costs the reference 3,156 ± 406 promises kept and this profile 31 ± 284, one more reason to leave promises out.

## Reading less for each decision (2026-12-23)

Profiled with frame pointers on `spread` 40 and `front` 60 and on fresh worlds of 300 people with 10 and with 100 floors. The same people for the
same 8 days took 2.2 times the CPU with 100 floors, though none of them had left the first, because every decision went over all the pack holds. Nothing here changes a result:
the next days of `town` 3, 7 and 10, `spread` 20 and 40 and `front` 60 and the runs below keep their hashes.

- **Recipes.** A craft has 687 to 1,874 recipes in a hundred floors and books teach most of them. A maker now goes over what they know and
  what no book teaches (4 to 888) in place of the craft, and what a decision works out about their craft is shared by its review, its offers and its choice.
- **Beliefs and memories.** Choosing where to go or what to buy unpacked the evidence behind every belief it looked at and never read it. It now
  reads outlines. Whether a tie holds a refusal or a betrayal no longer looks up when each memory happened.
- **Commitments.** Inviting someone to share a home and the fall of a boss each decoded every promise ever made, to find those still open, which are held apart.
- **Places.** Which bosses are plainly fallen and what can be stolen here went over every road and home there is; now those of the place.
- **Decompressing** keeps one decompressor for the thread. Making one took about as long as a small page.

| Reference, E2, `iteration` musl | `593c9bd3c` | After | |
|---|---:|---:|---:|
| Instructions, 100 people, 100 floors, days 3 to 5, seed 3 (`fc4625a596efb40d`) | 13.8 G | 10.7 G | −22% |
| Seconds of simulation, `spread` 40 for 2 days, median of 4 | 4.98 | 4.47 | −10% |
| Seconds of simulation, `front` 60 for a day, median of 3 | 5.85 | 5.18 | −11% |
| CPU, `run`, 200 people, 100 floors, 8 days, seed 3, median of 4 | 19.7 s | 18.1 s | −8% |

The host's speed moved by a quarter between runs, so the instructions, counted by `valgrind --tool=cachegrind`, are the surer figure. What is left is flat: on
`spread` 40 no function has 3 percent of the simulation to itself.

**Choosing what news to tell.** Whoever could tell somebody something scored everything they know to keep the best few, 5 percent of
a day at the front. A fact is now first held against the most its kind and age could score (`TopicScorer::ceiling`), which passes over nearly all
of a long memory. `front` 60, one day more: 26.0 to 25.0 G instructions (**−4%**), all six checkpoint hashes the same.

**What is left.** By `perf` on `town` 10 and `front` 60, no single piece is above about 3 percent: building a person's view is 12 to 16 percent but in fourteen parts of at most
2.2; views built again for an act or a reply 2; route searches 1 to 3; learning a deed 3, spread over all who saw it. What remains
is what people do: decisions, promises kept and witnessed, meals and fights.

## Ten thousand people on a 15 GiB host (2026-12-23)

`world --no-history`, production, 10,000 people, 100 floors, 60 days, seed 3, `6f9be601b`, `iteration` musl, one worker on E2 (15 GiB, cgroup
limit 13.35 GiB): finished, **2.05 GB at the peak**, no swap, 5,582 s of wall time beside other work. Between saves it held 1.2 to 1.5 GB from day 20 to 50. By
`state-memory` the world itself is 421 MB on day 30 (42 KB a person) and **499 MB on day 50** (50 KB), against S6's 300 MiB. A snapshot is
260 MB on day 60. Of a person's 42 KB on day 30, beliefs are 12, relationships and their memories 9, and the `Player` itself 4.

**What a process holds beside its world.** At 3,000 people on day 6, by a counting allocator in a scratch build: 240 MB asked for, of which 114 is the world and about 100 the rules
and texts, held from the start whatever the population; the process is 342 MB resident, so about 100 more goes to the allocator's size classes
and spare pages. A save encoded the day whole in memory and passed it to a thread; it is now written as it is encoded, and the files are the same.

**People who jumped to and fro.** From day 60 a reference day took 555 s, though ten times the people of `front` should take about 50. A gate
joins any two hubs in no time, for 5 col. An angler who found the water fished out took the gate to the next, found that one empty too and, with only the
last one seen counted empty, went back: one person decided 35,891 times in a day, most of it within one minute, and paid each time. Medics and people
keeping someone company did the same. Now whoever a gate has just let out waits half an hour before going through another (`turns_back`).

| 10,000 people from day 60, a day, E2 | Before | After |
|---|---:|---:|
| Reference | 555.4 s | **89.3 s** (`34ff16406e2b`) |
| Production | 60.7 s | **43.3 s** (`bdca2deac737`) |

Results change where it happened, so the checkpoint library was remade. Over the library's worlds the time is the same within noise. On four tuning worlds
(seeds 11 to 14, three near-equal arms each, reference) clears go 8.8 to 8.4, raiders 133 to 129, deaths 49 to 49, promises kept 23,309 to 23,453, friendships 569 to 570 and
levels 437 to 425: all within what the seeds alone move. The trust corpora above were judged on the engine before it. They were
[asked again](#judged-again-after-the-pause-between-gates-2026-12-23) on it, on seeds 501 to 512.

Tried and not taken: having anglers count remote waters as empty as the fullest one here. It cured only the anglers (148 s), and beside the pause it adds nothing.

**Old events kept open.** Weighed by taking the world apart field by field after a day from day 60, the largest part was one `state-memory` left out: the
chronicle, 646 MB of the 1,178 asked for. 178 MB is its sealed stretch, which a saved run has on disk. The rest was 1.7 million old events that stay open
because the state still names them or their kind is rare, at some 200 bytes each. They now sleep in pages of 1,024 between days (`Kept`), with the id, time and kind of
each at hand. Most that woke them asked only when something happened, for a tie's memory or for the cause of a deed, and `ChronicleLog::time_of` answers that without
opening one; `of_kind` opens only pages that hold the kind searched for. A crowded world also seals by the day in place of every second one.

| 10,000 people, day 60 to 61, production, E2 | `27640131a` | After |
|---|---:|---:|
| Asked for at the end of the day | 1,178 MB | 832 MB |
| Resident through the day | 1.34 to 1.43 GB | **1.00 to 1.08 GB** |

Results and CPU are the same (`bdca2deac737`; `front` 60 `6db8b075e178`, 10.97 and 10.96 s against 11.77 and 10.22 s of CPU). Of the 832, the people are 365, the sealed
chronicle 178, the rules and texts 73, commitments and messages 55 and propagation 47.

**The same run again.** After the pause between gates, old events asleep, single promises read and the release let go (`0f2690761`, the same options): finished in 2,682 s with one other
build or read-only tool beside it at times, **1.56 GB at the peak**, 0.9 to 1.1 GB to day 40 and 1.4 to 1.5 from day 48. The peak came at a save on day 56, no longer at the end. The snapshot of day 60 is
still 261 MB. The pause changes the world, so the time is not all speed: floor 15 fell on day 56.6 in place of 57.5.

**What ten times the people cost.** A reference day from day 60 decides 178,438 times against 10,867 in `front` 60, at 0.50 ms a decision against 0.43. The rest of the
difference is people: 86 percent of them are alive against 70, and each decides a third more often. By `perf` two things stood out at this size:

- **Settled promises.** A view lists what a person promised for some time after it is settled, and reading one unpacked and decoded its page of 256: 140,000 pages
  in a day, 13 percent of the samples. The cache now holds pages unpacked but not decoded, 10 KB in place of some 50, and a read decodes only its record. It holds three times the pages in less memory.
- **Places and waters.** The places a person knows are gathered as marks and not sorted, and the way to a water is looked for only while its worth could still beat the best one found.

| 10,000 people from day 60, a day, E2, two of each interleaved | `f0794f38b` | After | |
|---|---:|---:|---:|
| Reference (`34ff16406e2b`) | 97.8, 97.2 s | **74.4, 70.8 s** | −26% |
| Production (`bdca2deac737`) | 49.6, 45.0 s | **39.4, 38.1 s** | −18% |

The six library worlds keep their next day's hashes.

**Tried and dropped: a nap between acts.** Putting everyone's beliefs, ties, incidents and maps to sleep every hour, or every four, takes 120 MB of 830 off at the end of a
day and makes a production day 100 or 50 percent slower, since within the hour most are met, watched or asked again.

**What a run holds beside its world.** `run` and `world` kept the whole release to their last day: the bytes of every pack, 23 MB, and the codex read from them, some 15.
Neither is used once the release is stored beside the run, so both are now let go of there. 1,000 people, 100 floors, production, seed 9, saved, sampled every four seconds
through five days: 138 to 272 MB before and 124 to 184 after, with the same final snapshot.

**A tight host can ask the allocator for less.** `MIMALLOC_ALLOW_THP=0 MIMALLOC_PURGE_DELAY=0` in the environment takes the same run from 162–257 MB to 104–162, and a day
of 10,000 people down by some 80. It costs CPU: `front` 60 went from 4.07 to 4.22 s and the 10,000 from 39.9 to 43.5 s, on a host whose own spread was as wide. Not a default.
Asking the allocator once, after the packs are compiled, would do most of it for nothing, but the call is `unsafe` and the workspace forbids that.

**Running, not just restored.** The 81 MB of 1,000 people on day 60 is what the state holds as restored. After one day of running it is **85 MB**; before
`f46189c70` the beliefs of the dead were unpacked again every night, so more of that saving was lost than this.

## What a thousand days would cost (2026-12-24)

An estimate, not a run: 10,000 people, 100 floors, production, one worker on E2, drawn from the 60-day world above (seed 3, `0f2690761`).

| | Measured to day 60 | If it goes on so to day 1,000 |
|---|---|---|
| CPU, production | 45 s a day over the run, 38 to 39 s on day 60 | about 11 hours; 19 to 21 at the reference |
| The world in memory | 421 MB on day 30, 499 on day 50: 3.9 MB a day | about 4 GB |
| The sealed chronicle, also in memory | 178 MB | about 3 GB |
| Resident at the peak | 1.56 GB | 8 to 12 GB of the 13.35 allowed |
| Saved records | 1.2 GB (599 MB of tuning trace, 424 of propagation, 184 of chronicle) | about 20 GB |
| Snapshots | 261 MB each, growing 2 MB a day | 2 GB each |

CPU fits a day's work. Memory may just fit and is not known to: it leans on straight lines, and people die, which bends them down. The disk does not fit while the
tuning trace is kept and every tenth day saved (E2 has some 8 GB free), so a long run must drop the trace and keep two snapshots. S6 and S8 are what stands
between this host and the whole ascent; a stage of 170 days (floor 25) asks for about 2 hours, 2.5 to 3 GB and 4 GB of disk, and is within reach now.

## What day 330 costs, and what a phone needs (2026-12-25)

The natural world of 10,000 people, seed 793, from day 330 to 331: 6,363 living, 41 floors known, production profile, `iteration` musl, one worker on E2.

**One road asked of the whole map.** By `perf` some 20 percent of the day went to two questions of one kind: is there a way between these two places, on this person's map or in the pack.
Both read every way on every floor. The pack already lists the ways that touch a place, in its own order, so now only those are read.

| Day 330 to 331, production, E2 | Before | After |
|---|---:|---:|
| Time to run it | 72.8, 72.5 s | **58.8, 57.9 s** (−20%) |

The world's hash is the same. The cost grew with each floor opened, so the younger worlds measured above gain less.

**Two more of the kind.** What a person takes stock of before each decision had two pieces that grew with the world's age. A town's register went through every company there ever was to list the guilds that stand, and
where a guild member could sleep if they left was asked by walking their whole map over and over until nothing new was reached. The first now reads the index of guilds, and the second joins the map's places in one pass, and only
where there is a bed to be had. The homes of a town come from the pack's own list. The same day, on the same machine with other builds beside it: **56.9 → 54.3 s**, and the same hash.

**Asked again and answered again.** Three more questions were worked out from nothing at every decision, though their answers seldom move ([thought that costs what it is worth](rfc/adaptive-thought.md) counts how seldom).
The register of guilds that every town shows was written out for each onlooker, titles and all; it is now written once and shared until a guild changes. The roads from where somebody stands were searched for anew;
an answer is now kept by a digest of the whole question, in 8,192 places, and somebody who waits or comes home finds theirs again. And how fast a person cooks was reckoned for each recipe.
Together, six rounds side by side in one process, two hours from ten in the morning of day 330: **6.17 → 5.49 s** at the median, 11 percent, and the same hash. A single run of a day cannot show it, since this machine's own speed moves by a fifth between hours.

**Whether, and not which.** Everybody who weighs their plans asks whether there is a water worth fishing and a field worth stalking, and the answer was got by finding the best of all of them, with the walk to each.
Now the first that will do ends the search, and only who goes there looks for the best. And a kitchen is looked over once in a decision, where a meal, a hall's table, a contest and a counter each looked it over anew.
The first takes 12.0 percent of all instructions and the second 0.6 (`callgrind` on one hour, 10 to 11 in the morning of day 60, 1,000 people, seed 781: 1,603 million, 1,594 with the kitchen, 1,403 with both), and the hash stays.
Instructions are counted because seconds were no help: seven to ten rounds side by side on day 330 of the great world gave medians of 5.4, 5.4 and 5.0 s, each of them wavering by a fifth.

**One look at daily life a turn.** What daily life offers a person was worked out twice in most turns, once to choose what to do and once for what to do in passing. It is now kept for the turn (`Chores`), but for looking for a home and seeing to the body, whose askings are counted.
Two hours of day 330 of the great world (seed 793, from four in the morning), five rounds side by side: 37.6 s in all before and 35.8 after, with the same hash.

**Reasons once, and places for the turn.** A review writes down why each goal was taken up or let go. For each goal it weighed every career anew, from an empty start, to say what speaks for the one the goal comes from. The goals of one review now share one such look and all the turn has worked out before.
That is 4.8 percent of all instructions. The best grounds to hunt, train, fish and stalk, the way up and the kitchen are kept for the whole turn, where the review and the choice each sought them: another 0.7. And whether there is a field worth stalking at all is asked once a turn, of the fields the person knows and not of every field with game: 1.8. On the same hour of 1,000 people as above: 1,402 million, 1,392 with the places, 1,325 with the reasons, 1,300 with all three, and the same hash.

**What nobody here can do is not looked at.** Everyone in a town went through the pack's hundreds of potion recipes at every turn to find what they could brew, though nearly all of them have no craft to brew with. The craft is asked for first now, and only for those who have it are its recipes gone over.
And whether a dish can be made was told by sharing out all that is held between its lines, which was made ready for every kind of its food group; a line that nobody could fill is now seen before that. Together 7.3 percent: 1,300 → 1,205 million on the same hour, and the same hash.

What did not pay: looking at the water where one stands before the others (52.8 s in all against 52.4, seven rounds). And one thing to know when timing: the first day after a restore packs the records of all the dead again, 4 percent of that day, which a run that goes on does not pay.

**Who the time goes to.** The day takes 78,658 decisions, 12.4 for each living person at 0.61 ms, and those are 47.8 of the 58 s. The rest is fights, events and the day's turn.

| Levels | Living | Decisions | Time |
|---|---:|---:|---:|
| 1 to 10 | 4,878 | about 55,000 | about 28 s |
| 11 to 17 | 817 | about 13,000 | about 9 s |
| 18 and up | 668 | about 10,000 | about 11 s |

What they decide is mostly small. 22,424 decisions, 12.4 s, end in waiting in town: more than everything decided afield, 9.7 s. Setting out from a town is the next, 9.8 s.

**Who the memory goes to**, by `state-memory` after that day, with the closed past on disk as a run keeps it:

| | MB |
|---|---:|
| The people | 485 (beliefs 159, relationships and their memories 100, cognition metrics 70, inline 43, incidents 31, maps 26) |
| Promises, open or being settled | 40 |
| Everything else in the world | 146, of which packs are 15 |
| Events of the last days, open | about 70 for each day kept, two to three of them |

That is some 850 MB asked for and 1.26 GB resident; the 2.3 GB peak of the long run came at a save. The past itself, 326 MB of who told whom what, 881 MB of sealed
events and 110 MB of settled promises and messages, is on disk already and cost the run nothing but its places. An earlier form of this note counted it as memory, because a world
restored without a page file holds it.

**The change that matters most: let a quiet day be one decision.** Going on shaving meets neither target: 58 s has to become 4.5, and 850 MB has to become 300. Three in four of the living are below level 11. They take
half the time to wait, eat, make and set out, and two thirds of the people's memory, because somebody who may be asked anything within the hour can never be put to sleep: a nap every hour or every four was tried and cost 50 to 100 percent more time.
Both have one cause, so one change answers both. Plan such a day once, in the morning; live it by rule; wake the person only for what breaks the plan, which is a message that needs them, a wound, an empty purse, or the player coming near. Then

- 55,000 decisions become some 5,000 to 10,000, 3 to 6 s in place of 28;
- they sleep packed or on disk from one morning to the next, as the dead do now, and only the thousand or two who are awake are held in full.

The accelerated profile already lives such days by rule at 0.46 of the reference. What it changes about friendships and promises keeps it out of production, and that is the problem to solve: chance meetings, invitations and gossip have to come to a planned day as
what they are for the people in it, and not as an average. The design, with what wakes a person, what stays exact and the first thing to measure, is [a quiet day as one decision](rfc/planned-day.md).

**The second: a decision at the front that reads only what changed.** Some 1,500 people of level 11 and up take 20 s in 22,000 decisions. Each builds the whole view of its person anew. What a person knows, owes and holds rarely changes between two decisions an hour apart, and every place where it can
change is known to the engine. This is the less certain of the two, and hashes can prove each step of it.

Small and certain beside them: the cognition metrics are measurement and need not be held in a game. They held 70 MB; a day now takes 6 bytes of each person's record where it took 12, and room is made for 32 days at a time instead of twice as many as before, which leaves **30 MB** (`state-memory`, the same world on day 330, paged) and the saved bytes as they were. And a save that writes people as it goes would take the peak away.

## The baseline for a sixfold cheaper research run (2026-12-26)

The owner asks for qualified research simulations at least six times cheaper, measured on grown worlds of 10,000 people. Gains measured on different workloads cannot be multiplied, so everything from here on is read against one day of one world.

**The baseline, 1×.** Seed 793, the world of [Question 28](../experiments/opening/README.md) from its saved day 360 to day 361: 45 floors known, 6,187 living, 61,718 decisions. Production profile, engine `e227ab477`, `iteration` musl, one worker on E2, no other simulation running.
A clone of the restored world lives the whole day: **49.2 and 50.1 s**. The hash after it begins `080669c4`, and an exact change has to end there too. Every row added to this table is that same day.

| Day 360 to 361 | Time | Against the baseline | The world |
|---|---:|---:|---|
| `e227ab477` | 49.2, 50.1 s | 1 | `080669c4` |
| A map and a larder read once, a road looked for only as far as asked, promises that are over not read | 42.3 s, with the profiler on | **1.17** | `080669c4` |
| Gates between towns passed once, and no road sought to where one would not dare to go | 40.6 s, 41.0 with the profiler on | **1.22** | `080669c4` |
| Settled promises kept as they were seen, what a place always holds read once a day | 38.8 s, right after 40.7 without the second | **1.28** | `080669c4` |
| Three small mends of the same kinds, and built as `release` (thin LTO, one codegen unit) instead of `iteration` | 36.0 s | **1.38** | `080669c4` |
| The tempering keys sorted only for whoever is after one, and one compressor kept for all that is packed (`iteration` again) | 34.1, 32.7, 33.4, 33.2 s, among 35.6, 34.3, 35.6 without | **1.35** | `080669c4` |
| An offer checked by what it rests on alone | 34.6 s, right after 35.6 without it | **1.39**, reckoned on from the row above | `080669c4` |
| A tale that rests counted and not put together | 33.1 s, right after 34.2 without it | **1.43**, reckoned the same way | `080669c4` |

A tenth between two runs is within this machine's moods, so a smaller gain is claimed only from counted instructions, on half an hour of the same day (9:00 to 9:30).

**Small worlds mislead here.** A decision costs 0.23 million instructions in a world of 1,000 on day 60 and about seventeen times that in this one, because people know forty floors and some 2,500 ways. What a small world's profile puts first is not what costs here.

**The machine is not always as quick.** The same build that took 38.8 s in the morning took 34.3 to 35.6 in the afternoon, so a row's time is read against the builds timed around it, in turn, and not against the rows above. The factor carries the gain on: 1.28 for that build, times the 1.055 its pairs show.

**1.6 s of this day are paid once.** A world just read from disk holds its whole past open and packs it on its first midnight. A world that lives on packed it long ago. Timed apart on the same day: 1.62 s. So a run's days are a little cheaper than this one, and what packs faster gains less than it seems to here.

**Where the day goes**, by `perf` over the whole of it (12,563 samples, inclusive, on the working copy that follows `a86da5498`):

| | percent |
|---|---:|
| Deciding | 59 |
| - looking around and at oneself | 19 |
| - reviewing one's aims | 17 |
| - choosing what to do | 17 |
| - weighing stories and offers | 7 |
| What comes of it: episodes, fights, promises, news | 25 |
| The turn of the day, half of it packing the past for the disk | 9 |
| Everything else | 7 |

Finding one's way runs through all of the first part and is the largest single thing in it, 9 to 12 percent. After it nothing alone takes more than 5.

**A look around, taken apart** (every one of the 7,376 living of seed 797 on its saved day 190 looks once, in shuffled order; a reading of a saved state and no day). The digest of all that was seen has to stay the same.

| | microseconds a look: least | middle of 23 to 42 rounds |
|---|---:|---:|
| before | 74 | 110 |
| promises settled for good kept as they were seen, and unpacked pages found by their place | 52 | 70 |
| shelves and the lie of the plots worked out once a day, halls gathered once a look | 37 | 59 |

The machine's mood moves these figures by half from one minute to the next, so the three programs were held in memory together and took turns of two seconds, beside a running world.

A person lists 5.5 promises and four of them are over for good, each found by walking a list of 1,666 unpacked pages from the front. They are kept as seen, at most four to a person; such a promise can never change again. What a shop asks before anybody haggles, and which plots lie where, is the pack's and the day's alone. A crop, a home, a mark and a posted menu are read as they are at every look, which a test holds one change after another.

**Checking an offer.** Someone who takes up an offer has it checked again against the world as it is. That took a whole look around for one storylet; now it looks only at what matching an offer reads (who is near, what is held, known and promised, the ways out, what a town pays for materials). Over the living of seed 797 on its saved day 190 that is 12.7 microseconds instead of 55, and all thirteen storylets came out the same for each of them. A storylet that weighs a consideration still gets the whole look, and a new predicate or kind of offer does not build until it is placed.

**Tales that rest.** Whoever has told a friend some news does not offer that friend another tale for a day. On the day 190 of seed 797, 49,335 decisions weighed telling a friend something, and in 28,811 of them every friend was at rest: all the news a person holds was ranked to put tales together that were then passed over. Now a tale that rests is counted, as it always was, and not put together. That there is something to tell has to be known for the count, and is, whenever a person holds more news than their friend can be taken to know. The day took 39.0 and 37.7 s in turn with 40.4 and 44.0 before it, to the same hash.

**What a verdict costs today.** Question 37 is one verdict at the size the [trial rule](../experiments/opening/README.md) asks for: two seeds, a changed and an unchanged world of each, from day 0 to about day 200. The unchanged world of seed 797 took 11,578 CPU-seconds to day 190, 3.2 hours, so the verdict costs about thirteen: **0.08 an hour.** (A first estimate here said 0.13.)
The 2.0 an hour of [S4](roadmap.md) was for worlds of 1,000 people and questions they could settle; since the trial rule those no longer decide anything that saves a fifth of the lives.

**A map read once** (the first round for people who know much). Whoever asked for a road had the way list of their whole map gathered, sorted and hashed, then went through all of it, and one look at the news to tell wrote out every way on the map as a statement.
Now a search walks the map itself, place by place, and stops where the answer is; the next question of the same turn goes on from there. That made the kept answers of 2026-12-25 and their 8,192 places needless, and they are gone.
The larder and the shelves are gone over once a turn for all recipes, a harmful double is looked up and not searched for, and a promise that is over is told by its page and not unpacked.
Two of these were built and measured together: 49.2, 50.1 against 44.1, 45.0 s, alternating; the search that stops and the promises took the rest.

**What nobody dares needs no road.** Every town gate leads to every other, forty of them in this world, and a search for a road went on from each gate to all the rest, keeping each roundabout way by a second and a third gate because its first step had a lower number.
Whoever stands somewhere as soon as another and has paid less can do all the other can, so those are dropped, and the answers are the same (the tests hold them against a plain search of every way).
And how risky a place seems depends on the walk only where its danger is unknown. A place that is too much for somebody even next door is now refused without looking for the way (`dares`). Roads took 11.7 percent of the day before and take 7.5 after.

**Long runs are worth a `release` build.** It takes about six minutes to make and a day of this world about a tenth less time to run (a small part of the last row is its three mends), more than small worlds gain, so it pays for itself after an hour of simulation. Everything short stays with `iteration`.

### How much is asked again for nothing

*2026-12-26. Every decision of the baseline day written down as it was made: 61,718, the same as without writing them down. Making and carrying them out took 25.9 s of it.*

| | Decisions | End in waiting | Were waiting, do nothing else, wait again | Stand by silently while a leader acts |
|---|---:|---:|---:|---:|
| Anglers | 16,026 | 4,064 | 574 | 349 |
| Crafts | 13,980 | 3,605 | 485 | 399 |
| Merchants and brokers | 9,769 | 3,523 | 721 | 532 |
| Hunters | 9,500 | 3,795 | 488 | 362 |
| Townsfolk | 6,484 | 1,291 | 199 | 140 |
| Frontliners and scouts | 5,959 | 1,227 | 261 | 200 |
| All | 61,718 | 17,505 | **2,728** | **1,982** |

**Waiting is seldom polling.** 5,804 of the 17,505 waits ran their full six hours. About 4,540 were cut short by the companions they had joined or were joining, 3,643 were followers whose leader did something else, some 860 ended by a letter, and 2,117 were the person's last of the day.
What only asks again and what only stands by take 1.2 s together, 3 percent of the day. An event to wait for is what most of them have already.

**Nor is going on with a plan.** 11,354 decisions keep the plan in hand and do nothing in passing, in 3.7 s. Of them 5,579 take the plan's own step or the road to it, in 1.9 s, 5 percent of the day. That is the most that could be asked for nothing, not what is: each comes after an act that ended, so place, hour and strength have changed, and whether anything the choice *rests on* has was not measured.

**No early test for "nothing beats waiting".** Waiting is what is left when meals, bed, bench, promises, offers and the plan have all said no, so it cannot be known before they are asked. And 13,154 of the 17,505 also do something in passing, which needs the whole look. The other 4,351 take 1.1 s.

So a day's thought is spread over real turns of real days, and neither waiting nor repetition is a way to six.

### How six could add up

*Second version, 2026-12-26. The first leaned on a cheaper profile, and both there are [failed](../experiments/trust/README.md#the-accelerated-twin-of-seed-797-it-fails).*

**One verdict is two seeds, each with a changed and an unchanged world:** 731 days of 10,000 people lived for Question 37, at 61 s each about **13 CPU-hours**. That is the 1× here.

| Each row on top of the one before | Days lived for one question | Hours | Against 13 | Known how |
|---|---:|---:|---:|---|
| As Question 37 was done | 731 | 13 | 1 | measured |
| Today's engine, built as `release` | 731 | 9.4 | 1.4 | measured on day 360 alone; younger days are assumed to gain as much |
| **Start where the question starts.** Both arms go on from one saved day 100, and the unchanged arms are there already | 231 | 3.0 | 4.4 | counted, not tried as a whole |
| End when the answer cannot change any more, by a limit written before | about 210 | 2.7 | 4.8 | estimate |
| Six wants | | 2.2 | 6 | a fifth less for a day than now: 29 s in place of 36 |

*Later the same day:* everything built and proved exact by then, with the two savings in the offers that end the table above, built as `release`, takes **30.1 s** where the build of the second row takes 35.3 beside it (seed 793, day 360, `080669c4`). That is 1.17, and makes a verdict 2.6 hours, 5.1 times cheaper, and about 5.6 with an early end.

**How 231 comes about.** Five questions share one pair of unchanged worlds: 136 days each for two changed arms from day 100 to about 168. One of the five passes and is asked again on two fresh seeds, 136 days more, and the fresh unchanged worlds this needs, 340 days, are the ones the next five questions start from. That is 1,156 days for five.
So the confirmation is in the figure, and nobody is confirmed on the seeds that suggested them.

**What it costs in trust: nothing in the measure, something in the reach.** Every world is lived in full. But a change that acts before day 100 cannot be asked this way: it starts from a world that never had it. The opening stays a check of its own, in small worlds for large harm and once from day 0 before anything lands. A question about the opening itself still costs nine hours.

**So: about five times is within reach by what is known now, without giving up any trust, and six needs a day a fifth cheaper than today's.** Exact work has given 1.28 in a day and is spread so thin that no single part is worth more than 3 percent, finding one's way apart (7). That fifth is likely and not certain.

**Beside it, not counted:**
- *A cheap pair for dropping ideas* is out. Two worlds of a failed profile were asked [which of two ideas is better](../experiments/trust/README.md#may-a-cheap-pair-speak-for-the-difference-between-two-arms), and missed the one point that had decided it.
- *The selective profile* might have had one fault to mend. It [has two](../experiments/trust/README.md#the-selective-twin-of-seed-793-it-fails-the-same-way), one of them not found, and is left.
- *A fight before a world.* What bleeding costs was seen in 84,000 fights on two saved days, minutes of work, and not in a world.
- *Several cores* shorten the wait and save no hour, so they are not in the table. Deciding in parallel was tried and dropped.
- *[A planned day](rfc/planned-day.md)* stays a design. It is what a phone needs, and a verdict does not.

## The copy routine, qualified on its own (2026-12-22)

`crates/worldlab/native/copy.c` replaced musl's `memcpy` and `memmove` in the static x86-64 build until this section. It asks whether it is right,
what it is worth by size, and whether one shared routine would do instead. Compared with musl 1.2.5 as Rust ships it, crabc's
owned routine (`joshuarli/crabc` `fefe681`, `libc/src/c_abi/x86_64/memory.rs`, SSE2 only) and glibc.

**Correct.** Each ran 2,514,251 copies against a byte loop: every length to 1,200 and around each power of two to 65,536, flush
against unreadable pages at both ends of source and target; 64 by 64 alignments; every overlap to 420 bytes; 900,000 random
ones. All pass, with nothing written outside the target, the target returned and the direction flag clear. The harness catches
a planted read one byte past the end and a planted forward-only overlap.

**By size**, nanoseconds a copy at random offsets in 16 KB, best of nine, E2 (Xeon 2.1 GHz with FSRM):

| Bytes | musl | crabc | crabc with a block loop | `copy.c` | glibc |
|---:|---:|---:|---:|---:|---:|
| 8 | 51.8 | 1.8 | 1.9 | 1.6 | 2.1 |
| 64 | 45.7 | 2.1 | 2.3 | 2.5 | 2.5 |
| 65 | 46.9 | 28.3 | 3.1 | 2.6 | 2.4 |
| 256 | 63.1 | 42.4 | 8.6 | 7.7 | 5.1 |
| 1,024 | 80.0 | 59.4 | 21.5 | 17.3 | 10.7 |
| 4,096 | 184.7 | 155.6 | 83.3 | 71.8 | 34.6 |
| The simulation's own mix | 49.5 | 5.6 | 5.1 | 7.5 | 7.9 |

A day of 500 people (`spread` 20) makes 63 million copies, 93 percent of them of 8 bytes or fewer. That is what musl's
`rep movsq` start is worst at.

**In the whole program**, CPU seconds, median of interleaved runs, the same binary but for the routine:

| | musl | crabc | crabc with a block loop | `copy.c` |
|---|---:|---:|---:|---:|
| `time-from checkpoints/spread 20 1`, 6 runs | 7.43 | 5.28 | | 5.01 |
| The same, a second set of 6 | | 5.60 | 5.75 | 5.49 |
| `time-from checkpoints/front 60 1`, 4 runs | 24.89 | 13.51 | | 13.93 |

The three replacements cannot be told apart here, so AVX2 earns nothing and there is no case for a routine of our own. What
matters is to stop using musl's. crabc's is owned, documented and proven at guard pages already, needs no CPU feature beyond
x86-64, and has musl's Arm routine on aarch64. Its one weakness is a cliff from 65 bytes, where it falls back to a `rep` start:
a 64-byte SSE2 block loop to 4,096 bytes, tried here, makes those copies 2 to 10 times faster.

**How other programs would use it.** The assembly in a small `no_std` crate, named once with `use … as _;`, replaces musl's pair in
an ordinary static musl Rust binary: checked by disassembly, with no build script, C compiler or linker flag. This suits any
static musl tool that copies small pieces; one that mostly copies large blocks gains little, since past 1 MB all are alike. On
aarch64 musl's own routine is already the good one.

**Done.** crabc now holds the block loop and the crate, `crabc-memory` (`joshuarli/crabc` `2f238667e`, its PR 64). `worldlab` names
it at that revision, and `copy.c`, its build step and the `cc` dependency are gone. The binary's five memory routines are crabc's
by disassembly, all six checkpoints tried keep the hash of their next day, and CPU is the same, interleaved, median: 5.87 s
against 6.03 on `spread` 20 (5 pairs) and 16.72 against 16.76 on `front` 60 (3 pairs).

## Before simlib, 2026-12-25

What the research tools' move to simlib must not change. `2ce712a7f`, `iteration` for x86-64 gnu, 4 vCPU cloud host, one worker, builds running beside it, so times are contended and only the hashes are exact.
500 people, 10 floors, 15 days, seed 1 (`make microcosm`), each profile twice with the same hash:

| Profile | Hash | CPU s, both runs |
|---|---|---|
| reference | `378ee0286d59a86d` | 26.6, 27.6 |
| production | `647a77ff34911148` | 18.8, 18.5 |
| accelerated | `20b0af5aac5c8976` | 14.9, 17.3 |
| selective | `7baaa79046084b48` | 29.2, 27.7 |

`checkpoints/town` continues on all three days, but its pack, checkpoints and next days (`077247fd5f472554` to `28dbc039252a6742`, `41bc26bcbc3de8d3` to `bb14a55c6007b430`, `9e46a1f2313ebb49` to `3ba18459dd6fb05d`) are not those of
`experiments/checkpoints.tsv`: the manifest was last recorded before the canon campaign changed the pack.

**After (2026-12-26, `7bded25ca` with trials):** all four hashes are the same, production with three workers as well. The tools' own cost: `trust judge` on 456 worlds takes 0.03 s (`trust.awk` 0.01 s), `trial judge` about 14 s a world of 1,000 people and 170 days, which it
restores and hashes, against half an hour to make one.
