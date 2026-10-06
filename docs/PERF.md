# Performance

Status: **measured on 2026-10-06; two pieces of work, far apart.** The near one keeps
the loop fast while six campaigns add to every decision and every fight; it is part of
the Seams campaign ([SEAMS.md](SEAMS.md) §4) and comes before any of their features.
The far one is the single large world, a thousand people on ten floors; it is designed
below and waits for the frontier's later floors.

The first performance campaign (no accidental work in a decision; closed at the owner's
request with its allocation targets unmet) is recorded in
[perf/campaign-1.md](perf/campaign-1.md).

## Where it stands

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

| Measure | Today | Budget | A campaign milestone may not pass |
|---|---:|---:|---:|
| Simulation, one seed alone | about 20 s | 30 s | 45 s |
| `make exercise`, three seeds, wall | to be measured at A0 | 90 s | 3 min |
| Per decision, day 100 | 73 µs | 90 µs | 120 µs |
| A kept fight resolved | to be measured | today's + 25% | today's × 2 |
| A run directory | 0.95 GB a seed | 150 MB | 300 MB |
| Per-player state | under the 128 KB gate | unchanged | unchanged |

The middle column is where the tree should sit when the campaigns begin. The last is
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
