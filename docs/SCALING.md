# Scaling to 10,000 players and 100 floors

The product direction is a persistent realm of 10,000 players over 100 floors
([VISION](VISION.md)); it is the [roadmap](roadmap.md#campaign-10000-person-balance)'s work after the battle expansion
([D206](DECISIONS.md#d206--make-the-simulation-fast-and-freeze-the-clients)). Today the largest world that
screens is 10,000 players over 100 floors for 20 days (395 s of simulation, 1.66 GiB); the balance loop
is 500 players over 5 floors for 60 to 90 days, and 1,000 players over 10 floors screens for 20 days.
The roadmap's [simulation campaign](roadmap.md#campaign-simulation-speed-and-fidelity) sets the current goals and
order of work; the order below is the evidence behind it. Since D217 the shipped pack settles routine days, so
figures here after that decision are not from an exact world.
This page records what was measured on 2026-10-25, 26 and 30, what that implies at the
target, what has been done about it, and the order in which to remove what is left. Every figure is one
seed of the shipped pack on one shared host; measured, extrapolated and unknown are marked. Timings on
a busy host are not used: comparisons that matter use instructions retired, which do not depend on load.

## Measured

Single worker, `worldlab batch --metrics-only`, seed 3, sampled resident size (RSS) every one or two
seconds.

| Quantity | Result |
|---|---|
| Simulation time, 10 days, 3 floors | 100 players 1.5 s, 250 players 4.3 s, 500 players 8.4 s, 1,000 players 18.7 s |
| Steady cost of a simulated day (days 2 and 3), before the location index | 2,000 players 4.6 s, 5,000 players 16.9 s, 10,000 players 60.7 s: 2.3, 3.4 and 6.1 ms per player-day |
| 10,000 players, 3 floors, seed 3, `--screen`, 2026-10-26 | days 1 to 3: 1,499 G instructions before the work of that day, 937 G after; days 1 to 10: 3,845 G to 3,427 G (before the last two of those changes), about 3.0 ms of CPU per player-day; peak 4.7 GiB |
| 10,000 players, 100 floors, 20 days, seed 3, `--screen`, 2026-10-30 | 395 s of simulation, 6.05 T instructions, peak 1.66 GiB; floor 1 fell on day 10 |
| Rungs over 20 days, seed 3, 2026-10-30: 1,000/10, 2,500/25, 5,000/50 | 15.7, 41.4 and 100.2 s of simulation; 0.79, 0.83 and 1.00 ms a player-day; peaks 0.28, 0.51 and 0.86 GiB |
| 1,000 players, 10 floors, 120 days, seed 3, `--screen` | 266 s of simulation, peak 3.7 GiB; floor 7 fell on day 73, then the run stalled with 500 dead |
| Where a day goes, 1,000 players, 10 days (`allocation-audit` build) | view 18.5%, review 9.6%, offers 3.8%, decision 18.6%, apply 21.1%, event 18.9%, fight 2.9%, day start 1.3%, other 4.9% |
| Simulation RSS, 10 days | 0.27, 0.70, 1.04 and 1.41 GiB for 100, 250, 500 and 1,000 players; 2.1 GiB for 10,000 at day 3 |
| Simulation RSS, 500 players, 5 floors | 0.19 GiB at day 1, 1.5 GiB at day 32, 2.1 GiB at day 58 |
| Simulation RSS, 1,000 players, 5 floors, day 30 | 1.81 GiB |
| Owned-state bound the budget measures | 0.115 GiB at 500 players, day 60 (chronicle not counted) |
| Events recorded, 500 players, 60 days | 8.6 million before D204, of which 7.3 million were `fact-learned` (97 percent of those first-hand reads of `Deed` and `GuildDeed` tallies); 1.5 million after |
| One chronicle event in memory | 112 bytes inline, a heap block for its actors, 40 bytes for each reason: about 220 bytes |
| Disk per player-day, 500 players, 60 days | chronicle 1.6 KB, daily snapshots about 28 KB |
| Evaluation after the run, 500 players, 60 days | before D204 7.5 GiB peak with `--metrics-only`, 11.8 GiB with replay; after 1.8 and 3.35 GiB ([PERF](PERF.md#where-a-batch-workers-memory-goes)) |
| Population cap | was 1,000 (the name pool); now 10,500 names, 65,535 at most |
| Floors in the runtime pack | 10 in the shipped manifest; `--floors N` builds the tree's floors 1 to N, and all 100 link and run |
| Resident cost of floors | 5 to 10 floors adds about 0.01 GiB at startup, about 2 MB a floor |

## What the numbers say

**Time is superlinear in players, and the cause is scans.** Up to 1,000 players the cost per
player-day looked flat; at 2,000 to 10,000 it grows with the population (2.3, 3.4 and 6.1 ms per
player-day). A sample of a 10,000-player day put 57 percent of its time in scans over the whole
player list: finding who is at a place for every observation, care lookup and counter lookup, plus
the event-queue walk of `reschedule_group_episode`. The location index in `presence.rs` removes the
first kind, which cut instructions retired at 10,000 players for 3 days from 1,990 G to 1,688 G (15
percent) with byte-identical output. What remains is partly inherent: on day 1 all 10,000 people
stand in the start town, so "who is here" really is 10,000 for each of them, and the local-attention
model visits all of them to draw its strangers. A wake counter that replaced the queue walk was exact
and saved 0.1 percent, so it was not kept. Compute is still not the limit for a live realm (30 to 60
seconds of work for each day of 86,400), but it is for batch qualification.

**A hundred floor trees cost a ten-floor run.** The compiler keeps every built floor's places, items
and recipes in the pack's tables, and a decision reads those tables. A 10,000-person 20-day run (seed 3,
`--screen --chronicle-window 2`) costs 113.6 s of user CPU and 1.49 T instructions with only ten
floors' content and 398.9 s and 6.05 T with the hundred floor trees in the pack. The extra cost is per-decision
work over content: a route table and danger table sized to every place, the ways at a place, the
recipes a person could cook and the facts a place can teach. A run now builds only the floors it asks
for, so the balance loop is back to the ten-floor figure; the routes, the ways at a place, the places a
person knows and the cooking tables are indexed or read sparsely. The hundred-floor world still pays
for every recipe and fact a decision walks, which is the next measurement: over these first 20 days it
is 1.99 ms of simulation a player-day, against the 0.45 the acceptance asks for.

**The simulation's resident size is its own chronicle.** The world keeps its whole chronicle and
propagation history in memory for the entire run: a checkpoint takes them out only to encode the
body and puts them back. At about 220 bytes an event it was 70 KB per player-day (287 events per
player-day), 640 GiB extrapolated for 10,000 players over 1,000 days. Counting what the events were
found the lever: 97 percent of the `fact-learned` ones, and 84 percent of all events, were first-hand
reads of reputation tallies, 13 to 19 per (learner, fact) pair. [D204](DECISIONS.md#d204--record-no-learning-event-for-a-deed-tally-a-person-watches)
stops recording them: 51 events per player-day instead of 287 at 500 players over 60 days, the run's
peak from 2.14 to 0.61 GiB. Extrapolated, that is about 100 GiB for 10,000 players over 1,000 days, so
the history still has to leave memory, but the order of the problem fell by a factor of six.

**Evaluation holds the history two more times.** The metrics step and the replay each rebuild the
whole chronicle and propagation history, and the replay's `World::hash` serialises the whole world
into one buffer. A 500-person batch worker peaked at 7.5 GiB (`--metrics-only`) or 11.8 GiB; after
D204 it peaks at 1.8 or 3.35 GiB.

**Parallel decisions are not the lever.** View, review, offers and decision are about 50 percent of
the time and are pure functions of a frozen view, so Amdahl allows at most 2× even with many cores
(1.8× at 8). And it is not behaviour-preserving: today a person deciding later in the same minute
sees the effects an earlier one applied, so decisions on frozen views would change runs. Cheaper wins
come first.

**Disk is large but possible.** 10 million player-days is about 16 GB of chronicle and 280 GB of
daily snapshots at the measured rates; snapshots dominate by a factor of 17.

**The first hard limits were not performance limits.** The name pool stopped at 1,000 players (lifted
below); the runtime pack builds every authored floor on request; and the replay and metrics steps
cannot hold the history.

## Done

- **Names.** `population` takes append-only `more-given-names` and `more-family-names`; the shipped pack
  has 100 given and 105 family names (10,500 pairs). Existing name IDs and `ids.lock` entries did not
  move. A 10,000-player world now starts.
- **Streamed history** ([D226](DECISIONS.md#d226--close-the-streaming-world-campaign-on-the-serial-path)). The
  chronicle seals into compressed segments, checkpoints and final histories stream to disk, and the
  page loads the log lazily. The serial 10,000-person, 100-floor, 90-day run simulates in 1,296.3 s
  at a 4.24 GiB peak and renders in 331.5 s at 23.80 GiB. A parallel mode that divided each
  minute by company was removed: on 2,000 people, 10 floors and 20 days its merge alone cost more than
  half a serial run, and cross-company proposals mostly never landed.
- **Location index.** `presence.rs`: people bucketed by place in id order while the clock runs,
  rebuilt on entry to `advance_bounded`, checked against a rebuild in debug builds. Output is
  byte-identical to the scan it replaces.
- **Fewer events.** D204: no separate learning event for a deed tally a person watches. The
  chronicle falls from 8.6 to 1.5 million events at 500 players over 60 days, and a worker's peak by
  about 75 percent, with the same inputs and the same metrics apart from event counts.
- **Fewer refused decisions.** D210: a mourner is not offered a wake the world just refused, and a person
  waiting to join a party is not woken by messages. Decision attempts in a 500-person run fell from
  450,000 to 345,000 and instructions by 5.5 percent.
- **A window of the chronicle.** D211: `batch --screen --chronicle-window DAYS` retires old events of the commonest kinds, so a
  run's resident size stops growing with its length. D212 let the window be two days. 4,000 people over 40 days peak at 1.19
  GiB against 2.69, with the same decisions, clears and deaths; what stays resident is mostly the events the state names (about
  260 a person). What it gives up is the whole-history metrics, the story pass, the propagation history and saving.
- **Measurement.** `--metrics-only` for screens, per-phase and per-stage memory, and the 80 percent
  memory rule for sizing workers (see `AGENTS.md`).

## Order of work

1. **Get the history out of memory, behind one type.** About 700 sites in 100 files read the
   chronicle as a `Vec<ChronicleEvent>`. Introduce an `EventLog` that exposes the handful of access
   patterns actually used (`len`, `get`, `iter`, `range`, `push`), first backed by a `Vec`, then by
   sealed on-disk segments with an in-memory tail and a decode cache. The evaluation, replay and the
   running world all benefit; without it nothing beyond a few hundred days of 10,000 people fits.
   Done when a run's resident size stops growing with its length.
   Measured on 2026-10-26 at 10,000 players and day 10: 7.5 million events, about 1.65 GB in memory,
   291 MB as postcard and 38.9 MB in the chronicle storage encoding, so sealed segments compressed in
   memory, as the propagation and commitment histories already are, would shrink the running history
   about 40 times without touching disk; 760 days would be about 3 GB instead of about 125 GB. About
   1,000 sites in `sim`, `analysis` and `worldlab` read it; indexed reads can keep returning
   `&ChronicleEvent` from a per-segment decode cache cleared at day start. This step cannot land alone:
   the end of a run scans the whole chronicle a hundred or more times (metrics, recognition), so a
   cached iteration brings the whole history back into memory at the end, and a streaming one decodes
   it again for every scan (about a second each at that size). It lands with step 3.
2. **Make the event smaller.** D204 took the one dominant source; what is left has no single kind to
   remove (`fact-learned` 13 percent, `conversation` 13, `intention-change` 8.5, `commitment-proposed`
   8.5, `commitment-kept` 7, `travel-arrived` 7). At 51 events and about 11 KB per player-day, 10,000
   players over 1,000 days is about 110 GiB, so the event itself must shrink (inline actors and one
   reason, no `String` in `Reason`, 168 bytes to 40 to 60) as well as leave memory. Thin the daily
   snapshots at the same time (daily for the first week, then weekly, plus one at each floor's fall):
   `stuck --at DAY` reads a named day, so the cadence is a contract to change deliberately.
3. **Stream the evaluation.** After step 1 the metrics step and the replay read segments, not a
   resident history; hash through a writer instead of a `snapshot()` buffer. Done when a `batch`
   worker's peak is a small multiple of the simulation's.
4. **Remove the remaining quadratic terms.** Re-profile at 10,000 players once people have spread
   over the floors (the start town on day 1 is the worst case), and take the next scan: the
   `observe_projection` closure, `attended_players` (done, 2026-10-27: a settled observer draws the
   same few strangers by position from who is settled there, without listing the crowd), the crime board and
   `capture_decision_evidence` (done: the episode's company is remembered where it is started), the
   counter keepers, booked medics, leisure company, raid board and guild prestige (done, 2026-10-26).
   What is left there scales with the crowd one person attends to, not the population.
4a. **Resolve trivial decisions in layers.** A person costs about 2 ms of CPU a day at 500 and at
   10,000 alike, against the 0.45 ms the final acceptance needs, and it is spread over the decision
   (view, review, offers, daily life) and the social settling it starts, so exact work alone will not
   close it. Through day 40 of a 500-person run, of about 320,000 decisions 27,000 continued a
   journey with nothing else done, 20,000 waited with nothing to read, 11,000 kept a vigil, and about
   70,000 waited and only answered proposals. Candidate layers, each its own decision, screened on
   eight paired seeds against clear days, deaths and careers: a journey travelled hop by hop by the
   engine, the traveller woken only at its end, on danger, need or a message; followers who wait out
   the leader's episode without deliberating; proposals answered by the reply rule alone while
   waiting; a vigil kept without a new decision. Renown and trust are sensitive: witnessing kept words
   among actors only, or giving meals no public deed, moved deaths and floor 5 clears beyond the seed
   spread and were not kept.
   Measured on 2026-10-26 (seed 3, 500 people, five floors, 60 days, after
   [D210](DECISIONS.md#d210--do-not-spend-a-decision-on-what-the-world-will-refuse-or-defer), which took
   the refused attempts from 14 to 6 percent: 345,000 attempts) these layers have a low ceiling, because
   most decisions do real social work. Of the accepted turns, 33 percent carry a reply, 31 a proposal,
   23 nothing at all and 21 some other act (purchases, tellings, belts, meals). A follower's decision
   carries an act in two cases of three, so a follower who did not deliberate would stop answering
   its messages and buying. The ceilings: followers 8.7 percent of attempts, leaders waiting 5.6; solo
   travel 20, of which 23,600 hops (6.8 percent) carry no act and are the only ones a journey runner
   could drop; waits that only reply 12.5. Inside the simulation 78 percent of the time is in
   `decide_player` (the world applying the turn 34 percent of that, the agent's decision 29, offers 17,
   view and review 20), and the single largest chain is a reply opening a meal commitment that settles at
   once and spreads its deed (9 percent of the run). Of 115,000 commitments in the run, 43,700 are
   meal invitations (56 percent expire unanswered) and 41,000 party invitations (46 percent refused).
   All three layers together are bounded at roughly a fifth of decision cost, not four times. Getting
   to 0.45 ms needs either simultaneous decisions on frozen views run on several cores (at most 2x on
   half the work, and a change to what a person sees within a minute) or coarser resolution for people
   away from the front, which D214 chooses.
   Measured at 10,000 people on 2026-10-27 (10 floors, seed 3, days 20 to 39): people behind the front make
   95 percent of decisions, travel is half of all decisions and a third of their time, and no one pattern
   dominates; the commonest life is a hunt-and-sell loop decided step by step. A journey layer (a lone
   traveller's later hops on their plan's shortest believed route walked without a decision while nothing
   reached them) was built and screened on eight paired 500-person seeds over 90 days: journeys rarely start,
   because an agent's hop is usually not the plain shortest route to its plan's end or not on a plan at all,
   it saved no time, and deaths rose by 11 (interval 5 to 22), since a traveller who does not reassess at each
   hop walks into what they would have turned back from. It was not kept. A layer over the whole loop is bounded
   too. Measured at 2,000 people on 2026-10-27 (10 floors, seed 3, 20 days, each decision and its turn timed):
   decisions are 73 percent of the run, the hunting methods 30 percent of their time (about a fifth of the run),
   and only 7 percent of their time is spent on hunting steps that carry no act: 69 percent of all decisions
   carry one (proposals in 28 percent, replies in 20), and waits, nearly all of them answering or proposing, are
   37 percent of decision time. A hunting layer that keeps every act saves at most about 5 percent; one that
   removed hunting decisions entirely, at most about 22. A coarse layer that reaches the target has to settle
   the social acts of people away from the front as well, across every kind of life. Settling one person alone
   while nothing reaches them is too narrow: live commitments leave 26 percent of decision time at 2,000 people
   and 3 percent at 500 to such a rule, so the layer settles a town's people together
   ([D217](DECISIONS.md#d217--the-coarse-layer-settles-a-towns-day-together-not-one-persons)).
   A prototype, since lost, settled one person at a time, screened on four paired seeds at 2,000 people,
   10 floors, 30 days. Before it, decisions outside 06:00 to 20:00 are 43 percent of decisions and 48 percent of
   their time. Settled people waiting in town with no credit save 44 percent and halve deaths, since nobody
   progresses. Credited with what the same people earned at that moment of their day in full runs (XP, col and
   skill a minute by career), deaths, clear days and careers hold while the saving stays near a fifth. Settling
   the days of people whose plan goes out saves 38 percent but leaves 206 more people on floor 1 at day 30,
   because their one full decision of the day is often a chore and they never leave. Giving a person a full
   decision whenever their last was 4, 8 or 12 hours ago saves 18, 25 or 27 percent, and keeping at full
   detail anyone above the highest field level of their floor halves the stall (floor 1 +48 at 8 hours, clear
   days and careers held, deaths -4, interval -42 to -2). The pool of people safe in town behind the front caps it
   there; the rest needs a hunting trip, its hunts and its return, settled by measured outcomes as well.
   The kept form (`settle-full-every` 480) saves 6 percent at 500 people and 32 at 10,000, where more of the
   population is behind the front. At 10,000 people the front floor itself holds 59 percent of the decision time
   left, so careers that do not fight there are settled on it as well (`at-the-front`): another 30 percent at
   10,000, 20 at 500. Exempting the first floor until its boss falls removed the whole saving at 10,000, where the
   first week's crowd is most of the cost; sixteen pooled pairs showed it unneeded. What is then decided in full
   at 10,000 people (10 floors, 20 days, seed 3) is 22 percent of the time people in a party or raid, 21 fighting
   careers in the front floor's town, 21 people in town due their full decision, 20 people out in a field, 9 those
   bound for the boss and 6 answering messages; settled turns are 23 percent of turns and 0.7 of the time. The
   hunting life, alone or in a party, is most of what remains. The owner kept fights at the front real. Settling
   lone hunting below the front by measured outcomes (four 2,000-person seeds: about 14 XP and 5 col an hour,
   four deaths in 94,000 hours) held sixteen 500-person seeds but saved 2 percent at 10,000 people while deaths
   fell from 109 to 71 and floor 2 cleared three days later; it was not kept. Below the front, solo hunting is
   neither costly nor safe enough to settle. With fights at the front allowed to be simplified too, lone hunting
   was measured at every scale (seed 3 at 10,000 people over 20 days, two 2,000-person and four 500-person seeds):
   its stretches almost never end in death (none of 59,000 at 10,000), and a crowded front field yields about 3 XP an
   hour, so the deaths lost by settling it come from the injuries, lost health and strain real fights leave. Keeping
   the fights and only repeating a plain hunt hour without a decision held sixteen 500-person seeds and saved 6
   percent there but nothing at 10,000 people, where few hunt hours are plain; it was not kept. After it, at 2,000 people (10 floors, 30 days, seed 3), the time of the
   decisions still taken in full is 36 percent people at the front, 19 in a party or raid, 16 answering an unread
   message, 15 in town but due a full decision or a commitment, 9 out in a field and 4 bound for the boss; settled
   turns are 15 percent of turns and 0.3 of the time. Answering a message without a full decision and settling a
   party behind the front are the next forms by size. Leaving a settled person's messages unread until their next
   full decision saves 13 percent at 500 people but was not kept: kept commitments fell 14 percent and career
   changes 3 percent beyond the seed spread.
5. **Build floors 11 to 100 into the runtime pack.** Done: the floor trees have carried their
   world, battle and text declarations since the cards program, and a run or release that asks
   with `--floors N` stages a manifest listing every floor to N, so the hundred link and run
   while the shipped manifest keeps the ten the balance stages are written against. What remains
   is to list the hundred in the shipped manifest at acceptance, give a floor nobody is on no
   scheduled work, and shard on floors (stored floor snapshots are already independent worlds).
   A 10,000-person, 100-floor screen reaches day 20 in 395 s of simulation at 1.66 GiB, and
   over the same content the same run with ten built floors makes the same deaths, clears and
   chronicle: the ninety empty floors cost nothing the simulation does.
6. **Re-plan qualification at scale.** A 10,000-person world cannot be qualified with twenty full
   seeds. Qualify the mechanisms at 500 to 1,000 players, then run the target world a few times for
   resource and soundness, not completion statistics. Use `--metrics-only` for screens and the full
   batch (replay) for confirmation.

Parallel decisions are rejected ([D214](DECISIONS.md#d214--cut-the-cost-of-people-away-from-the-front-not-the-cores)): the gain is bounded below 2× and changes behaviour.

## Not decided

Whether 100 floors takes 1,000 or more days at 10,000 players is a pacing question, not a scaling
one: at about 10 days a floor it is 1,000 days, but more people clear floors sooner or later and the
asks for floors 11 to 100 (still three of every lord in the generator, two on floors 2 to 5 in the
shipped pack) are unqualified. Whether the shipped realm needs 10,000 on one shard, or several smaller
realms, is a product decision, as is whether every fact a person learns should stay an event.
