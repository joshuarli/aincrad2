# Performance: a thousand people, ten floors

Status: **shelved, with a plan.** Nothing here is built or measured. The first
performance campaign (no accidental work in a decision; closed at the owner's request)
is recorded in [perf/campaign-1.md](perf/campaign-1.md) with its measurements.

## The question

A world of a thousand people is slow enough that it is not run. A batch already uses
every core, one seed to a core, so tuning is not held back; what is slow is the single
large world, and with ten floors and three hundred people that is where the project is
going.

## What is known, and what is only suspected

- **The scheduler is serial on purpose.** `World::advance_to` takes one `(time,
  sequence)` event at a time; each may change shared state, schedule more events or queue
  decisions; and a decision is applied before the next one queued for the same minute is
  made, so later deciders see what earlier ones did. A run must reproduce bit for bit
  (the determinism invariant in `AGENTS.md`), which allows threads only for independent
  work on frozen inputs, with every mutation applied in the existing total order.
- **Decision and mutation are already separate.** A decision is a function of a view
  and the pack; the world applies the turn. The decision path still mixes view building,
  updates to the person's own mind, chronicle records and the turn's application, and
  would have to be pulled apart before any of it ran on another thread.
- **Suspected, not measured: the cost is the crowd, not the core count.** Everyone starts
  in one town. What a decision costs grows with how many people stand where the decider
  stands: the list of who is here in every view, tavern talk, looking for someone to
  propose to. If so, the whole grows with the square of the population, a thousand costs
  twenty-five times what two hundred does, and no number of cores buys that back.
- **In flight:** beliefs about other people (where they were last seen, whether they are
  alive, what they do) are about three fifths of what a person holds, and grow with the
  population. They are moving onto the relationship record, which is bounded
  ([DECISIONS.md](DECISIONS.md) D67).

## The first thing to do

One measurement, before any design: the cost of a decision at two hundred people against
a thousand, over the first few days, from `worldlab batch` (`ns_per_decision`, the turn
count, time per phase with the `allocation-audit` feature). Flat means the crowd is not
the problem and threads are worth their cost. Rising with the population means find
what scales with who is present and bound it first: an index of people by place, a cap on
how many others a person attends to, anything rebuilt for each decider that could be
built once for a place and a minute.

## The ways to use more than one core

In order of how much they change.

1. **Parallel decisions that change nothing.** For the decisions queued in one minute:
   make them all in parallel against the world as it stood, apply them in the existing
   order, and make again, serially, any whose inputs an earlier application touched. The
   result is bit-identical to today's. People in one place invalidate each other, and
   most people are in a few towns, so the gain is expected to be least exactly where the
   run is slowest. Needs: the decision path separated as above, and a cheap, sound test of
   "did this application touch what that decision read".
2. **Simultaneous turns.** Everyone who decides in a minute sees the minute's start;
   turns are applied in id order. Still deterministic, cleanly parallel, and arguably
   more honest. It is a change to how the world behaves: more turns fail on application
   (two people buy the last one), and it must be judged by batch like any other.
3. **Shards.** A minute in one place does not see the same minute in another. Places, or
   whole floors, are processed in parallel within a minute and their events merged in a
   fixed order (place, then the order within it); what crosses between places (a message,
   a price, news) arrives at the next minute. This is the design that scales to a
   thousand people and ten floors, it carries the semantics of (2) across places, and it
   changes the order events are numbered in, so it is a format and behaviour change made
   once, deliberately. It belongs with the frontier's later floors, not as a patch.

## Order

1. Land the belief change.
2. Make the measurement.
3. Bound what grows with the crowd.
4. Only then choose between (1), (2) and (3), with numbers.

## The shape of the parallel part, whichever is chosen

No locks, and no async. The work is computation, never waiting, so there is nothing for
an async runtime to schedule around; it would add an executor, an order of completion to
be undone, and a second scheduler beside the event queue, which already is the
lightweight-task scheduler of this program (a person's continuation is their next wake
event). What avoids locks is the shape of the work, not the kind of thread:

1. freeze: the world is borrowed immutably for the step;
2. map: bounded workers (`a2_base::native_parallel`, scoped threads, no new dependency)
   each take a slice of the step's deciders, or a place, and return what they would do
   as values they own;
3. apply: one thread applies the results in the fixed order.

Nothing is shared and written at once, so there is nothing to lock. Async belongs at the
edge, where the simulation waits on a controller outside it (a person in a browser, a
model over a network), not inside a run.

## Not doing

- Threads inside a run before the measurement says they are the answer.
- Any parallelism that makes a run depend on the machine, the core count or the order
  threads finish in.
- A parallel scheduler bolted onto the serial one: either decisions are made in parallel
  and applied in order, or the world is sharded by design.
