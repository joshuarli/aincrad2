# Performance

Status: **Seams budget met on 2026-10-06; later scaling work remains.** The near one keeps
the loop fast while six campaigns add to every decision and every fight; it is part of
the Seams campaign ([SEAMS.md](SEAMS.md) §4) and comes before any of their features.
The far one is the single large world, a thousand people on ten floors; it is designed
below and waits for the frontier's later floors.

The first performance campaign (no accidental work in a decision; closed at the owner's
request with its allocation targets unmet) is recorded in
[perf/campaign-1.md](perf/campaign-1.md).

## Where it stands

The subsequent [collection audit](perf/collections-2026-10-07.md) records a
2% native-command and 7% report-command reduction with exact output equality.

### Headless runtime follow-up, 2026-10-07

Against `af23f00`, including the HTML reporting overhaul, three alternating
baseline/candidate pairs used the `iteration` profile, seed 42, 200 players,
three built floors and a 30-day cap. Median complete command time fell from
20.05 s to 10.27 s (1.95×); measured simulation time fell from 18.59 s to
8.84 s (2.10×). All six final world hashes, 3,160 non-timing metric values
and metric availability lists match exactly. Each command validates final
world invariants. [Raw timing evidence](perf/headless-2026-10-07.json) includes
individual timings and binary hashes. Host load varied in the last pair;
its complete-command ratio was still 1.93×. These are focused iteration
measurements, not release acceptance or a complete CI result.

An external 99 Hz CPU profile attributed 46.6% of samples to stat aggregation
and 18.6% to the repeated trait/Cold scan. Nerve stat queries now aggregate
Steadiness modifiers once and apply them to each threshold base, and check
for Cold only when calculating warmth. `ModifierTotals::collect/apply` is
an additive content API; existing `modified` delegates to it. Checked
overflow, source clamps, rounding and lazy early returns are unchanged.
No player state, schema, dependency or simulation behavior changes.

Hidden-place knowledge metrics now scan propagation once instead of once
per place and day. On the frozen earlier campaign, this calculation fell
from 219.27 ms to 0.77 ms; all metric values and availability matched.
That local ratio is not a whole-run speedup.

Headless run, batch and matrix paths do not call the HTML renderer. They
still compute requested metrics and story recognition; ordinary batch
evaluation additionally verifies replay and runs its correctness gates.
The older `origin/codex/perf-walltime-4x` tip is already an ancestor of
main, and its applicable decision fast paths remain incorporated.

Focused checks pass: seven content stat tests, two independent legacy
reducer comparisons, and two hidden-knowledge tests. Three broader
analysis combat fixture failures also reproduce on pristine `af23f00`;
this pass leaves those failures unchanged. Full `make ci` verification
is deferred at the owner's request. The optimized rebuild itself took
123.62 s, separately from the runtime timings above.

### Earlier integrated baseline

Measured at `ccda78e` with the `iteration` profile (optimized, no LTO, the profile
`make run` and `make probe` use), seed 42, three built floors, on a 32-core machine.
Release is somewhat faster; these are the numbers the daily loop sees.

**By population**, twenty days (`worldlab bench --players 100,200,400,1000 --day-cap 20`):

| People | Run | Per player-day | Per decision |
|---:|---:|---:|---:|
| 100 | 1.09 s | 0.54 ms | 62.6 µs |
| 200 | 2.13 s | 0.53 ms | 61.7 µs |
| 400 | 4.69 s | 0.59 ms | 69.3 µs |
| 1,000 | 18.4 s | 0.92 ms | 108.1 µs |

**By length**, two hundred people (`--players 200 --day-cap 40`, `80`, `100`):

| Days | Run | Per decision | Snapshot | Chronicle |
|---:|---:|---:|---:|---:|
| 40 | 4.4 s | 64.8 µs | 7.5 MB | 6.4 MB |
| 80 | 8.9 s | 70.4 µs | 12.8 MB | 11.2 MB |
| 100 | 11.1 s | 72.7 µs | 15.1 MB | 13.4 MB |

**A batch**: `worldlab batch --seeds 1,2,42 --day-cap 180` took 68 s of wall time and
wrote 2.9 GB. All three worlds ended as stalled on days 102 to 115 and not at the cap
(see [CAMPAIGNS.md](CAMPAIGNS.md) §2). Inside the batch a decision cost about 113 µs
against 73 µs alone, and each seed kept 838 MB of daily snapshots.

What the numbers say:

- **A world of two hundred is cheap and steady.** About a ninth of a second a day,
  from the first day to the hundredth. A run of 180 days is about twenty seconds of
  simulation. Nothing about the current tree is too slow to iterate on.
- **The crowd costs something, and not the square.** This document used to suspect
  that a decision's cost grew with how many people stand in one place, so that a
  thousand would cost twenty-five times what two hundred does. Measured, a thousand
  costs 8.6 times as much: a decision costs 1.75 times more, not five times more.
  The suspicion is retired. What grows with the crowd is real and modest.
- **A decision grows slowly with a life.** Twelve percent dearer on day 100 than on
  day 40. Worth watching over 180 days as people accumulate more to weigh, and not a
  problem now.
- **The cost of the loop is around the simulation, not in it.** Three seeds side by
  side each run half again slower than one alone, and write nearly a gigabyte of
  snapshots apiece. Sixty-eight seconds of batch held perhaps eighteen seconds of
  simulation a seed.
- **The belief change landed** ([DECISIONS.md](DECISIONS.md) D67): what a person
  knows of other people is on the relationship, which is bounded. That was the
  first step of this document's old order.
- **The first campaign's targets are still unmet**: under 40 µs and under 65
  allocations a decision. They were set for a hundred people on one floor and remain
  comparison points, not gates.

## Near: keep the loop fast

This is Seams' milestone A4 ([SEAMS.md](SEAMS.md) §4), done before any campaign adds a
feature, and a standing budget after it.

**Why before.** Tempo adds events and witnesses to every party fight. Nerve adds a
draw and a ledger to every strain. Renown adds a term to every chance and a fact kind
to every head. Guilds add a weekly review and a store. Each is small; five at once on
an unmeasured base is how a twenty-second run becomes two minutes with nobody able to
say which campaign did it.

**The budget**, for the run the campaigns are judged on (two hundred people, 180
days, three floors, the `iteration` profile):

| Measure | Quiet reference | Exercise guard | Budget | Stop line |
|---|---:|---:|---:|---:|
| Simulation, one seed alone | 19.104 s, instrumented | 20.078 s, maximum seed | 30 s | 45 s |
| Three seeds, wall | 42.036 s, original threaded kernel | 70.129 s, serial exercise | 90 s | 180 s |
| Per decision during day 100 | 82.519 µs, instrumented | 88.157 µs, maximum seed | 90 µs | 120 µs |
| A kept fight resolved | 101.728 µs | 103.594 µs | 127.160 µs | 203.456 µs |
| A saved seed directory | 2,650,159,926 bytes, largest original seed | 99,560,528 bytes, largest seed | 150,000,000 bytes | 300,000,000 bytes |
| Per-player state | 73,431 bytes, largest original seed | 73,477 bytes | 393,215 bytes | 393,215 bytes |

The budget column is where the tree sits before the campaigns begin. The last is
the line a milestone stops at: it does not merge until it is back under, or the owner
moves the line with the reason written here. Between the two a milestone reports its
cost and goes on. This is the one place the six campaigns have a gate beyond those of
[CAMPAIGNS.md](CAMPAIGNS.md) §3, and it is measured by the command that gate already
runs.

**The work**, in order:

1. **Measure by phase** at two hundred people and 180 days with the
   `allocation-audit` feature: view, review, offers, decision, fight, and everything
   else. Record the table here.
2. **Snapshots.** A daily snapshot of a growing world is most of a run directory and
   much of a batch's wall time. Keep one a week and the last; `trace` and `why`
   replay from the nearest one, which then costs under a second.
3. **Three seeds at once.** Find why a seed in a batch runs half again slower than
   alone (allocator contention, memory bandwidth, or writing): the phase table of a
   batched seed against a lone one says which.
4. **The largest phase**, if one stands out in step 1. Campaign 1 named the two
   remaining opportunities in a decision: explanations built eagerly in review, and
   temporary binding vectors. They are taken only if step 1 still shows them on top.
5. **The guard.** `make exercise` prints each row of the budget beside the A0
   reference, and fails past the last column.

Not part of it: release-profile tuning, a faster allocator, threads inside a run, the
codec. Campaign 1's reasons stand.

## Seams reference and storage contract

A0 was captured from an isolated checkout of `294282b`, before the crate and state
moves, with the iteration build. The 60-day references use shipped content; the
180-day reference uses the exercise overlay, with both stall limits raised to 180.
The population is 200 and all three built floors are present.

| Seed | Days | Original world hash |
|---:|---:|---|
| 1 | 60 | `3aa175e116ff43496d6edb8b291bf9a4d792f61ab56d91fbcc8db2f0563b37d5` |
| 2 | 60 | `a05d50e34d2b938becdb320cad625a82b31420b1eb977d255f9f874143060f2a` |
| 3 | 60 | `ea08fa914bccbe3ff8d98a1f02ea4f2fa67928fa41d28a8b3333923ec0f03b3a` |
| 4 | 60 | `9021090e62621576f1f3088cb88d541f3e6711e4aafcc63d2372ae5c48dbc3e1` |
| 5 | 60 | `fe5d104734cc8882bf76a7ae7b1789d844bf0d09643923341a00f9e12f727dfc` |
| 42 | 60 | `fb4c153fe2089f00f692d3978d7d88a6832956c4e8ab2de180b909c2b9302175` |
| 1 | 180 | `11f5b8c8dc4a501f5e3bdacdbd10015ee8bbc843eaf5366f91ab6c55cd14b517` |

The first 180-day sample took 20.245 s of simulation and 27.029 s including
persistence and story recognition. A separate allocation-audit replay produced the
same hash. Its final world was 22.5 MB, including 20.1 MB of chronicle. Serializing
all 180 daily checkpoints wrote 2,307,747,629 bytes of repeated snapshot state;
including packs, initial/final/floor state and run artifacts totals about 2.357 GB.
These timings were collected while other isolated builds were active; the final
budget measurement below uses a quiet machine.

The quiet instrumented reference and the same seed inside the original threaded
batch give this phase table. Times are exclusive, so they sum without counting
nested work twice:

| Phase | Lone seed | Seed 1 in threaded batch | Invocations |
|---|---:|---:|---:|
| View | 3.330 s | 5.084 s | 363,325 |
| Review | 4.779 s | 6.305 s | 240,571 |
| Offers | 1.715 s | 2.853 s | 359,191 |
| Decision, excluding nested phases | 5.789 s | 8.991 s | 240,571 |
| Fight | 0.375 s | 0.525 s | 6,470 |
| Everything else | 3.117 s | 4.884 s | |
| Total simulation | 19.104 s | 28.642 s | |

The reference has `allocation-audit` enabled; the final budget guard uses an
uninstrumented iteration build. The reference's day-100 interval averaged 82.519 µs
per decision. Re-resolving its 64 retained fights with `Recorder::Log` averaged
101.728 µs, producing the 127.160 µs budget and 203.456 µs stop line. Kept fights
are timed outside the simulation, so this measurement does not change the world.

All three original threaded seeds reached day 180. Their simulation times were
28.641, 30.364 and 30.076 s; the kernel finished its saved runs and metrics in
42.036 s. That wall measurement stops before the old batch's biography review and
two additional simulation checks per seed, which are not part of the new exercise
counter gate. Snapshot writes are outside each seed's simulation timer. The
roughly 50% inflation inside simulation spans every phase, so snapshot I/O alone
does not explain it. The evidence identifies contention from concurrent worlds;
it does not distinguish allocator contention from shared memory bandwidth. Running
the exercise profile serially removes that inflation and makes its seed timings
comparable with the lone-seed budget. Ordinary batches retain their workers.

No phase dominates enough to justify changing decision work: exclusive decisions
are about 30% of the lone total, review 25%, view 17%, offers 9% and fights 2%.
Eager explanations and temporary bindings remain possible future work; they were
not needed to meet this budget.

The final guard ran all three seeds to minute 259,200 (180 complete days), and all
six rows were inside their budget. Its seed simulation times were 18.817, 20.078
and 20.010 s. The day-100 value is the elapsed simulation time during that single
day divided by decisions made in the same interval; it is not just time spent
inside the decision function. This 88.157 µs sample is close to the 90 µs budget and
should be watched as features arrive. The guard uses maximum seed costs for
simulation, day-100 cost, directory size and state; fight cost is the mean across
all retained fights. These are machine measurements, not portable performance
promises.

That performance guard used run storage format 11. A run kept its initial state, exact weekly
checkpoints, the final state and each floor's completion. Intermediate checkpoints
hold the live state, a chronicle prefix length and the complete world's hash. They
share the chronicle stored with the final run, instead of repeating its growing
history every week. Restoring reconstructs that prefix, verifies the hash, then
validates the complete world through the ordinary snapshot reader. Final and floor
snapshots retain complete ordinary world bytes. Old run directories are rejected;
there is no migration.

Run format 15 shares encoded history with final and floor checkpoints as well.
The lossless chronicle dictionaries retain every event field and ordered reason;
the canonical simulation snapshot and world hash remain unchanged. The current
chronicle storage gate measures actual encoded bytes, including the version,
fingerprint and dictionaries. Raw postcard event size remains a separate
diagnostic. Propagation records retain their original serialized bytes with a
32 B native backing instead of 36 B. These storage changes do not establish
release speed or transient encoding-memory bounds; both costs need their own
measurement.

`trace`, `why` and the decisions kept for the page choose the nearest stored
checkpoint and replay the intervening days. Filename minutes select the checkpoint
before decoding, so finding a week no longer decodes every snapshot in a run.
`stuck --at` asks for an exact stored boundary, so its available days are now weekly.

`experiments/exercise-profile.kdl` owns the cap, smoke cap, floors, seeds, overlay,
counter table and measured budget references. `make run` defaults to a 90-day cap
(`DAYS=n` overrides it);
`make probe` uses its 60-day smoke cap; `make exercise` runs three seeds to 180 days.
The profile runs seeds serially so each simulation cost is measured alone, comparable
with the lone-seed budget, while ordinary unprofiled `batch` retains its independent
seed workers. The history footer identifies the exercise profile. `make run` keeps the exact
executable once under `runs/programs/<code identity>` and writes its relative path
to the run's `program.txt`, so its debug symbols are not copied into every run
directory. Batch commands likewise retain one executable outside the seed directories.
The directory budget covers each complete seed directory; the shared executable
(about 148 MB with iteration debug symbols) is separate reproducibility storage.
Generating seed 1's full history and keeping the 3,597 decisions it links to produced
a 103,078,705-byte run directory: the HTML added 14,582,787 bytes and decision data
391,013 bytes. This remains inside the 150 MB budget. Its final snapshot hash was
unchanged after the history and decision projections were generated.

A `counter "events.kind"` row counts an existing chronicle kind, including zero
occurrences. A `counter "metric.name"` row reads a measured metric. Each must be
positive in two seeds; `rare=#true` requires one. A `seen "metric.name"` row prints an
observation without gating. Unknown kinds, unavailable metrics, duplicate rows and
malformed configuration fail loudly. The initial table is empty because Seams adds
no behavior. The guard prints each cost beside the reference, budget
and stop line. Exceeding the budget is reported; exceeding the stop line fails the
command. Kept-fight cost is the mean of all retained fights, directory size counts
actual file bytes, and per-player state uses the existing conservative allocation
bound excluding chronicle backing.

The isolated HEAD battle check reported a preexisting misinformation-suite failure:
the informed party took 101 ticks against 71 for the party told the truth from the
start. The documentation check passed. Baseline battle output is retained with the
measurement artifacts; this failure is not evidence of a Seams behavior change.

## Far: a thousand people, ten floors

Not scheduled. It belongs with the frontier's later floors, when a single world is
three hundred people on ten floors and one run is what is slow.

### What is known

- **The scheduler is serial on purpose.** `World::advance_to` takes one `(time,
  sequence)` event at a time; each may change shared state, schedule more events or
  queue decisions; and a decision is applied before the next one queued for the same
  minute is made, so later deciders see what earlier ones did. A run must reproduce
  bit for bit, which allows threads only for independent work on frozen inputs, with
  every mutation applied in the existing total order.
- **Decision and mutation are already separate**, and Seams' first milestone puts
  decision code in a crate that cannot name the world. The decision path still mixes
  view building, updates to the person's own mind, chronicle records and the turn's
  application, and would have to be pulled apart before any of it ran on another
  thread.
- **A thousand people today** is 0.9 s a day: a 180-day run of about three minutes on
  one core. Slow to iterate on, not out of reach.

### The first thing to do, when its time comes

Find the 1.75. Run the phase table at two hundred and at a thousand and see which
phase carries the difference: the list of who is here in every view, tavern talk,
looking for someone to propose to. Bound that (an index of people by place, a cap on
how many others a person attends to, anything rebuilt for each decider that could be
built once for a place and a minute) before reaching for a second core.

### The ways to use more than one core

In order of how much they change.

1. **Parallel decisions that change nothing.** For the decisions queued in one
   minute: make them all in parallel against the world as it stood, apply them in the
   existing order, and make again, serially, any whose inputs an earlier application
   touched. The result is bit-identical to today's. People in one place invalidate
   each other, and most people are in a few towns, so the gain is expected to be least
   exactly where the run is slowest. Needs: the decision path separated as above, and
   a cheap, sound test of "did this application touch what that decision read".
2. **Simultaneous turns.** Everyone who decides in a minute sees the minute's start;
   turns are applied in id order. Still deterministic, cleanly parallel, and arguably
   more honest. It is a change to how the world behaves: more turns fail on
   application (two people buy the last one), and it must be judged by batch like any
   other.
3. **Shards.** A minute in one place does not see the same minute in another. Places,
   or whole floors, are processed in parallel within a minute and their events merged
   in a fixed order (place, then the order within it); what crosses between places (a
   message, a price, news) arrives at the next minute. This is the design that scales
   to a thousand people and ten floors, it carries the semantics of (2) across
   places, and it changes the order events are numbered in, so it is a format and
   behaviour change made once, deliberately.

### The shape of the parallel part, whichever is chosen

No locks, and no async. The work is computation, never waiting, so there is nothing
for an async runtime to schedule around; it would add an executor, an order of
completion to be undone, and a second scheduler beside the event queue, which already
is the lightweight-task scheduler of this program (a person's continuation is their
next wake event). What avoids locks is the shape of the work, not the kind of thread:

1. freeze: the world is borrowed immutably for the step;
2. map: bounded workers (`a2_base::native_parallel`, scoped threads, no new
   dependency) each take a slice of the step's deciders, or a place, and return what
   they would do as values they own;
3. apply: one thread applies the results in the fixed order.

Nothing is shared and written at once, so there is nothing to lock. Async belongs at
the edge, where the simulation waits on a controller outside it (a person in a
browser, a model over a network), not inside a run.

## Not doing

- Threads inside a run before a measurement says they are the answer.
- Any parallelism that makes a run depend on the machine, the core count or the order
  threads finish in.
- A parallel scheduler bolted onto the serial one: either decisions are made in
  parallel and applied in order, or the world is sharded by design.

## Decoded refactor equivalence

Verified on 2026-10-06 against the original `294282b` snapshots: 200 people on the
three shipped floors, six seeds at 60 days without overlays, and seed 1 at 180 days
with the exercise overlay. All seven comparisons passed exact decoded-state byte
equality, including the complete chronicle and every retained fight.

Snapshot formats 36 and 37 differ because state now belongs to `Nerve`,
`FightingCarry`, `Standing` and `CommitmentHistory`. The private simulation test
`state_groups_tests::decoded_reference_run_is_unchanged` decodes both formats and
serializes the current state in the original field order. It zeroes only the content
fingerprint, because the new chance and consequence declarations change the pack;
the seed, time and battle fingerprint must still match. The table records the
BLAKE3 hash of those equal decoded bytes, excluding the snapshot header.

| Seed | Day cap | Normalized decoded hash before and after | Exact state, chronicle and fights |
|---|---:|---|---|
| 1 | 60 | `c034e2e06603a59cf0d39c81863128e326aaf85e8cb53c2b64f2b2b6f37578e5` | equal |
| 2 | 60 | `633aeb1e386ba86d298357c9bc0f172478b97827b0261556601b86b255878181` | equal |
| 3 | 60 | `de3470edb99f2e7296c17b2714523c5fd9f1a81797c752c347fe958871b0a98a` | equal |
| 4 | 60 | `a661a27040e890d30f941da5de13d32df24cc0322c2b9f37090f57556da6e5e6` | equal |
| 5 | 60 | `7d3617563dc4285724cd2062d98fa9097b4de0cd1d3513b484c635e8afa15af8` | equal |
| 42 | 60 | `14b9907e4a999716d47b59f2b1fd3578ea6b840f8c61266c1a44ad7d71b11b18` | equal |
| 1 | 180 | `712367b88af41b462bf6f6521932f351eda1a26e53d78c700a9e2318b93c2944` | equal |

To compare a matching original and current snapshot pair, set
`A2_SEAMS_BASELINE_SNAPSHOT` and `A2_SEAMS_CURRENT_SNAPSHOT`, then run
`cargo test -p a2-sim decoded_reference_run_is_unchanged -- --ignored --nocapture`.
The ordinary grouped snapshot test also passes and preserves the controller's
observation. These recorded hashes are the refactor's evidence; the determinism
gate continues comparing current runs in separate processes.

## CI scheduling measurements (2026-10-06)

Measured on the 10-core, 32 GiB development machine, from the merged `af23f00`
revision. Builds and timed execution ran separately. Preserved release binaries
ran five seeds (`1, 2, 3, 42, 1337`), two independent processes per seed, with a
30-day cap and one native worker per process. Every output agreed between copies
and between worker budgets. The second sweep reversed the budget order.

| Process workers | First sweep | Second sweep |
|---|---:|---:|
| 4 | 81.83 s | 79.88 s |
| 5 | 59.17 s | 57.91 s |
| 10 | 37.38 s | 36.18 s |

Ten workers reduced this execution workload by about 55% compared with four.
Standalone determinism now schedules both copies independently and can fill all
available CPUs up to its ten jobs. CI reserves a worker per seed while its other
gates execute, based on the combined measurements below.

The original gate exits early on existing test failures. To measure the complete
workload, the baseline attempted every test target with `--no-fail-fast` and timed
all gates independently: tests 226.48 s, determinism 354.15 s excluding its rebuild,
battle checks 7.43 s, and static/layout checks 0.42 s. Their combined execution was
588.48 s. This is the full gate workload, not the elapsed time of an invocation
that stops at the first failure.

After the headless runtime gain in `c2c542f`, refreshed standalone gates took
149.08 s for tests, 137.48 s for the original determinism scheduler, 6.87 s for
battle checks and 0.42 s for static/layout checks: 293.85 s combined. This
conservative baseline already includes the faster scenario-equivalence check.
Both CI variants used the same current simulation and test artifacts, with warm
build caches and unchanged optimization profiles.

| Combined CI execution | Wall time | Test gate | Determinism gate |
|---|---:|---:|---:|
| Default: five determinism workers, four battle workers | 178.81 s | 177.90 s | 98.36 s |
| Explicit `A2_WORKERS=10` | 231.09 s | 230.54 s | 101.98 s |

The default reduced the complete gate workload by 39.1%. Increasing the shared
worker setting to ten increased contention and lost, so CI keeps the bounded
default. Standalone determinism retains its larger budget. CI tests use one native
worker in both variants; their harness still runs tests concurrently.

Scenario equivalence's three alternating pairs had median times of 0.787 s
before and 0.374 s after parallelization; its full tier took 3.074 s before and
1.037 s after. Success output and fight counts matched exactly. Both complete CI
runs reproduced all 165 baseline digest lines and the same 25 existing failing
tests; the existing `boss-clears` calibration failure also remained. These runs
verify unchanged gate results, not a green CI. The combined variants were timed
once each; the worker probes and normal scenario check were repeated.
[Raw measurements](perf/ci-walltime-2026-10-07.json) record setup builds separately
from runtime and include the individual gate times and comparison results.
