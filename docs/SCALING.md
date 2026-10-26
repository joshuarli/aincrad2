# Scaling to 10,000 players and 100 floors

The product direction is a persistent realm of 10,000 players over 100 floors
([VISION](VISION.md), [ROADMAP](ROADMAP.md) item 4). Today the largest world that runs is 1,000
players over 10 floors, and the largest one qualified is 500 players over 5 floors. This page records
what was measured on 2026-10-25, what that implies at the target, and the order in which to remove the
limits. Every figure is one seed of the shipped pack on one host; measured, extrapolated and unknown
are marked.

## Measured

Single worker, `worldlab batch --metrics-only`, seed 3, sampled resident size (RSS) every one or two
seconds; the host was shared, so wall times are indicative.

| Quantity | Result |
|---|---|
| Simulation time, 10 days, 3 floors | 100 players 1.5 s, 250 players 4.3 s, 500 players 8.4 s, 1,000 players 18.7 s |
| Simulation time per player-day | about 1.7 ms at day 10, 2.3 ms for 1,000 players at day 30, 2.8 ms for 500 players at day 60 |
| Simulation RSS, 10 days | 0.27, 0.70, 1.04 and 1.41 GiB for 100, 250, 500 and 1,000 players |
| Simulation RSS, 500 players, 5 floors | 0.19 GiB at day 1, 1.5 GiB at day 32, 2.1 GiB at day 58 |
| Simulation RSS, 1,000 players, 5 floors, day 30 | 1.81 GiB |
| Owned-state bound the budget measures | 0.115 GiB at 500 players, day 60 (chronicle not counted) |
| Events recorded, 500 players, 60 days | 8.6 million, of which 7.3 million (85 percent) are `fact-learned` |
| Disk per player-day, 500 players, 60 days | chronicle 1.6 KB, daily snapshots about 28 KB |
| Evaluation after the run, 500 players, 60 days | 7.5 GiB peak with `--metrics-only`, 11.8 GiB with replay ([PERF](PERF.md#where-a-batch-workers-memory-goes)) |
| Floors in the runtime pack | 10; `--floors 20` and above fail with "floor N is not built in the content pack" |
| Resident cost of floors | 5 to 10 floors adds about 0.01 GiB at startup, about 2 MB a floor |
| Population cap | 1,000: the generated given-name and family-name pairs run out (`population N exceeds 1000 generated unique names`) |

## What the numbers say

**Compute is not the limit.** Time is close to linear in players (about 15 to 19 ms per player for ten
days across 100 to 1,000 players) and about 2.5 ms per player-day. Extrapolated, 10,000 players for
1,000 days is 10 million player-days, about 7 hours serial per seed. A live realm paces at one
simulated millisecond per wall millisecond, so it needs about 30 seconds of compute for each day of
86,400 seconds. The cost is in batch qualification, which wants many seeds quickly, not in play.

**The simulation's resident size is its own chronicle.** Doubling the population from 500 to 1,000 at
about day 30 raised RSS from about 1.5 to 1.8 GiB, because the world keeps its whole chronicle and
propagation history in memory for the entire run: a checkpoint takes them out only to encode the
body and puts them back. One `ChronicleEvent` is 112 bytes plus a heap block for its actors and one
40-byte `Reason` per cause, about 220 bytes, and a 500-person run records 8.6 million of them, which is
the 1.9 GiB the process grows by (the owned-state bound of 0.115 GiB does not count them). That is
about 70 KB per player-day (extrapolated: 10,000 players for 1,000 days is about 640 GiB resident),
on top of a fixed 0.65 GiB and a marginal 0.6 to 0.8 MB per player.

**Evaluation is what does not scale.** After the run, the metrics step and the replay each hold the
whole chronicle and propagation history in memory. At 287 events per player-day and about 250 bytes
an event, 10,000 players for 1,000 days is about 2.9 billion events and roughly 700 GiB per copy
(extrapolated), and the run itself holds one copy for its whole length, so even one is too many.

**Disk is large but possible.** At the measured rates, 10 million player-days is about 16 GB of
chronicle and about 280 GB of daily snapshots. Snapshots dominate by a factor of 17.

**Three hard limits come before any performance limit.** The name pool stops at 1,000 players; the
runtime pack stops at floor 10; and the replay and metrics steps cannot hold the history.

## Order of work

1. **Stream the evaluation.** Make the metrics step and the replay read the saved checkpoints one day
   at a time and drop each day's history, as the run does, and hash through a writer instead of
   building a `snapshot()` buffer. Done when a `batch` worker's peak is within a small multiple of the
   simulation's, and the replay still proves the same final hash. This removes the only term that
   grows with events.
2. **Attribute the simulation's resident growth.** Done by measurement above: it is the in-memory
   chronicle (and propagation). The work is therefore item 4, and it is the largest single item.
3. **Lift the name cap.** Generate names from enough parts that 10,000 are unique and seeded, or
   permit disambiguating suffixes for the overflow. A small content-compiler change that gates the
   population stages above 1,000.
4. **Shrink the history.** `fact-learned` is 85 percent of events and 7.3 million of 8.6 million
   records at 500 players. Candidates, to be judged against the consumers that read them (biographies,
   `why`, story recognition): record the learning as a change to a player's belief table with one event
   per telling, not per fact; keep per-fact events only for facts that are notable. Do not choose
   until the consumers' needs are listed. Separately, thin the daily snapshots (for example every day
   for the first week, then weekly, plus one at each floor's fall); `stuck --at DAY` reads a named
   day, so the cadence is a contract to change deliberately.
5. **Build floors 11 to 100 into the runtime pack, and simulate only the floors that have people.**
   Authored floor content costs about 2 MB a floor at startup, so 100 floors is cheap to hold. The
   cost is the per-tick work and state of floors nobody is on: give a floor with no one on it no
   scheduled events and no per-day work, and activate it when the first person arrives. Floors are
   already independent worlds in the stored floor snapshots, which is the natural shard.
6. **Use more cores inside a run.** A decision is a pure function of a frozen view of the world
   (`AgentView`), so decisions made in the same minute can be computed in parallel and applied in the
   fixed scheduler order, keeping runs deterministic. Measure the decision share of the time first
   (`profile-phases.txt`); the gain is bounded by it. Batch parallelism across seeds already exists
   and is limited by memory, not cores.
7. **Re-plan qualification at scale.** A 10,000-person world cannot be qualified with twenty full
   seeds. Qualify the mechanisms at 500 to 1,000 players, then run the target world a few times for
   resource and soundness, not completion statistics. Use `--metrics-only` for screens and keep the
   full batch (replay) for confirmation.

Items 1 and 2 are prerequisites for everything else, because without them there is no way to size or
even to evaluate a larger world. Items 3 and 5 are needed to run one at all. Items 4 and 6 are what
make the larger runs affordable.

## Not decided

Whether 100 floors takes 1,000 or more days at 10,000 players is a pacing question, not a scaling
one: at about 10 days a floor it is 1,000 days, but more people clear floors sooner or later and the
floors 11 to 100 asks (still three of every lord in the generator) are unqualified. Whether the
shipped realm needs 10,000 on one shard, or several smaller realms, is a product decision.
