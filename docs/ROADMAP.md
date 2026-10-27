# Roadmap

**Aincrad2 is the active implementation. Aincrad3 is paused while Goose develops.**
Preserve determinism, subjective information and ordinary game rules as aincrad2 changes.

## Now: a fast simulation

[D206](DECISIONS.md#d206--make-the-simulation-fast-and-freeze-the-clients) makes the simulation's
speed and memory the only priority: first so the balance loop turns over in minutes, then step by step
toward 10,000 players over 100 floors. The browser client in `game/`, the SDK in `packages/sdk/` and the
history page (`crates/worldlab/src/report/`, `experiments/visual/`) are frozen until the 10,000-player,
100-floor world is worked out.

The unit of the balance loop is one stage B seed: 500 people, five floors, up to 90 days (the figures here were measured at 60). On 2026-10-26 it
screens (`batch --screen`, metrics only, nothing saved) in about 58 s of CPU and 0.9 GiB; sixteen seeds
on sixteen workers take 96 s and 8.5 GiB, eight on eight 80 s. A full batch worker with replay remains
the confirmation ([PERF](PERF.md#where-a-batch-workers-memory-goes)).

1. **Make the balance loop fast.** Done when that seed screens in under 30 s with `--screen` and a
   worker peaks under 1 GiB, so a sixteen-seed screen runs in a few minutes on this host. Profile it by
   phase first. The candidates are the evaluation (metrics and replay are two thirds of a full worker,
   and each rebuilds the whole history), the chronicle held in memory, the size of an event, and the
   per-person cost of view, decision, apply and event recording.
   Status, 2026-10-26: a worker peaks at 0.9 GiB and sixteen seeds screen in 96 s, so the loop's purpose
   is met; one seed alone still takes about 57 s of CPU. What is left is the per-person decision and
   social cost, which [SCALING](SCALING.md#order-of-work) step 4a proposes to take in layers.
2. **Remove what grows faster than the world.** Done when the cost of a player-day is flat from 1,000 to
   10,000 players (2.3 and 6.1 ms today) and a run's resident size stops growing with its length.
   [SCALING](SCALING.md) records the measured limits and the order of work.
   Status, 2026-10-27 (prompt: "resume the campaign"), `main` green (`make check` and `cargo test -p a2-sim --lib`
   pass). A screen's resident size no longer grows with its length ([D211](DECISIONS.md#d211--screen-a-long-run-with-a-window-of-its-chronicle),
   [D212](DECISIONS.md#d212--keep-a-week-of-the-halls-services-apart-and-let-a-window-be-two-days)), and the cost of a
   player-day is flat from 1,000 to 10,000 people as this step words it: 10 floors, 60 days, `--chronicle-window 2`,
   seed 3, 1.88 ms at 1,000, 1.66 at 2,500, 1.55 at 5,000 and 1.91 at 10,000 (user CPU, one run each, host not idle;
   10,000 was 2.37 before carried fame, the settled-company draw and the open-commitment index). It still rises by a
   quarter from 5,000 to 10,000. Peak resident size is about 0.45 MB a person (4.5 GiB at 10,000).
   A census of every decision at 10,000 people puts the reach of skipping quiet ones at 1.35x: over days 30 to 59 half
   the decisions carry no act and no unread message but take 26 percent of the time (travel hops with nothing done are
   29 percent of decisions and 12.5 of the time); a decision costs 107 µs on average and a person makes 14.5 a day.
   The 0.45 ms of the final acceptance therefore needs either decisions about 3.4 times cheaper or a coarser rule that
   also resolves decisions that act, which is the owner's choice under
   [D214](DECISIONS.md#d214--cut-the-cost-of-people-away-from-the-front-not-the-cores). The largest block of decision
   time is the view (24 percent of a 10,000-person profile), most of it the 32 or more people each person perceives,
   built in full on every decision; perceiving them lazily changes the observation contract. Profiled side by side,
   what grows in share from 5,000 to 10,000 people is the weekly guild reckoning (carried since, 1 percent over 60
   days), luck witnessed by everyone present (1.3 to 4.6 percent: each witness learns it, which is a rule, not a
   scan) and thefts noticed by everyone present (0.6 to 2.9: each bystander's notice and perception are reckoned).
   Parked: `fix/memory-audit-lifecycle` and `park/visual-acceptance-review` predate this work and are untouched.
   Next slice: the D214 choice and the perceived company wait for the owner; without them, the theft and luck
   witnesses are the remaining crowd terms, and a bystander's reckoning can only be skipped exactly with a bound on
   their notice.
3. **Reach 100 floors.** Build floors 11 to 100 into the runtime pack (the battle declarations they lack),
   give a floor nobody is on no scheduled work, and run 10,000 players across them. The rungs on the way
   are 1,000 players over 10 floors, 2,500 over 25 and 5,000 over 50; each must meet the per-player-day
   and memory figures below before the next is built.

## Final acceptance: 10,000 players, 100 floors

[D207](DECISIONS.md#d207--clear-aincrad-at-canons-pace) sets the pace. Ten thousand players are a great
deal of firepower: a front of a few hundred does little but clear floors, so they fall far faster than
the 500-person stages do. The pace is judged only at 10,000 players.

- **The ascent.** Floor 100 falls on day 760 ± 30 (two years and a month) in at least 18 of 20 fresh
  seeds, with the shipped pack and no easing overlay.
- **The curve.** Floor 1 takes about a week (median 5 to 9 days) while everyone works things out; floor 2
  about a week; floors 3 to 28 three to five days each, about four on average and quickening; from floor 29
  the floors slow gradually, about nine days each on average, with no floor's median over 30 days.
- **Who clears.** A front of a few hundred players (about 200 to 500) fights most floor bosses.
- **Who dies.** About 4,000 of the 10,000 by the last clear (canon has 3,853), between 3,000 and 5,000.
- **Lives stay full.** Every floor's few days are busy: the anti-flatness targets in
  [agents](agents.md#13-anti-flatness-metrics) hold over the whole ascent.
- **It runs.** One seed's full ascent screens in under an hour on this host (about 0.45 ms of CPU per
  player-day, against 2.3 to 6.1 ms today) and peaks under 8 GiB, flat in the run's length, so an
  eight-seed screen of the whole ascent finishes overnight. Determinism and the invariants hold
  throughout.

Balance work continues on the faster loop: stage B and the later stages are defined in
[TUNING](TUNING.md), and their status is in [BALANCE](BALANCE.md#open).

## Frozen

Until step 3 is done, change `game/`, `packages/sdk/` and the history page only to keep the workspace
building and its existing tests passing when a simulation change requires it. No features, polish,
redesign or visual review. Their open findings stay in [BACKLOG](BACKLOG.md#browser-prototype) and
[STORY](STORY.md#8-open).

## Later

1. **Make the realm playable.** A person plays a live realm through the browser client, under the same
   rules as everyone else.
2. **Depth.** Competing weapon and support builds and tempering; labyrinth and quest graphs; earned
   relationship roles; incidents in written media; local markets; floor-specific travel or progression
   turns. Constraints and content needs are in [CONTENT](CONTENT.md#4-open) and the owning subsystem
   docs.

The longer horizon includes harassment protection and the upgrade-swap scam; authored field and
seasonal events; relationship-band crossings; quest journal and dialogue; emergent culture; and realm
lifecycle support. A new content DSL needs evidence that KDL strains; any LLM realization is optional
presentation with a template fallback, never authority over the world.

Owner-graded biography packets, memory-audit certificates and freeze packets gate nothing. Read lives
as well as metrics. Record changes of direction in [DECISIONS](DECISIONS.md). The [vision](VISION.md)
and repository invariants remain the boundary: no human-only causality, observation-dependent
outcomes, manufactured drama or authored outcomes masquerading as emergence.
