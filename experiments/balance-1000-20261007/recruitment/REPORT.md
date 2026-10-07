# Recruitment and scout handoff evidence

No tuning change is recommended for adoption. The original day-30 timing screens
never reached a raid call. A lowered level ask bought late calls on two seeds,
but no boss attempt on any of three; it is a **difficulty diagnostic**, not a
candidate under the frozen difficulty budget. The later day-7 sharing screen
still misses initial route discovery and the B1 clear.

## Frozen settings and provenance

Executable: `/home/josh/d/a2-perf-evidence-2026-10-07/mimalloc-program/worldlab`.
Code identity: `83a555d35ee13fe54185eb0afca0cfd451cba66dfc53550c3417a9db45b31910`.
World, battle and text arguments all use its adjacent `content` directory.
Battle fingerprint remains
`d61ab5d052b0ed722bb697bbe462b1137d1206e9f92aa2853b2c075f3ba9bdbb`.
Every command uses `A2_WORKERS=1`, 1,000 players, three floors, no profile, and
only the named overlay. This study ran one worldlab process at a time, alongside
other independent studies. Simulation durations and decision rates include
contention and do not establish performance acceptance.

Exact run paths, world fingerprints, hashes, elapsed microseconds, decision counts,
gate reasons and first milestones are in `results.json`. All saved worlds had no
reported invariant error and no detected mechanical failure. The later trace
established a map-sharing defect outside the health detector's coverage; zero
detected failures does not discharge that defect.

| Variant | Seed | Cap | F1/F2/F3 clears | Calls | Successful signup acts | Musters | Boss attempts | Living/dead | Living II+/V+ at horizon | Sim seconds | Decisions/s |
|---|---:|---:|---|---:|---:|---:|---:|---|---|---:|---:|
| Planned notice 720m | 1 | 30 | 0/0/0 | 0 | 0 | 0 | 0 | 994/6 | 64/1 | 17.18 | 15,608 |
| Commitment grace 180m | 1 | 30 | 0/0/0 | 0 | 0 | 0 | 0 | 994/6 | 64/1 | 20.92 | 12,820 |
| First boss level ask 6 | 1 | 30 | 0/0/0 | 1 | 8 | 0 | 0 | 993/7 | 67/0 | 21.06 | 12,610 |
| First boss level ask 6 | 2 | 30 | 0/0/0 | 5 | 21 | 1 | 0 | 991/9 | 79/0 | 19.01 | 14,313 |
| First boss level ask 6 | 42 | 30 | 0/0/0 | 0 | 0 | 0 | 0 | 994/6 | 91/0 | 20.48 | 13,041 |
| Nearby discovery sharing | 1 | 7 | 0/0/0 | 0 | 0 | 0 | 0 | 998/2 | 13/0 | 4.28 | 14,925 |

Signup acts are successful resolver applications, not a unique-person census.
Ranks are at the horizon; clear-time ranks are unavailable because no floor fell.
The earlier notice/grace screens match seed-1 canonical frontier counts at day 30.
Canonical seed-2 horizon has 992 living, 78 II+, no V, and no calls; seed 42 has
990 living, 75 II+, one V, one call, no signup and no muster. Those are retained
controls at `/home/josh/d/a2-balance-1000-2026-10-07/baseline`.

## What stops recruitment

For planned notice 720m and commitment grace 180m, all 68,872 first-boss call
candidate evaluations failed `unknown-room`. There are 46 level-8 qualifiers at
day 30, 18 with the clear-boss goal, and one usable subjective boss route. Changing
meeting timing cannot repair this mismatch before a call is made.

The level-6 seed-1 call was made by actor 906 at minute 42,270 (day 30 02:30),
for minute 45,150 (day 32 02:30), with eight accepted applicants. At the 43,200
cap, arrival and muster had never been evaluated. End-of-run closure voids future
obligations; it is not evidence of a no-show. Seed 2 has a formed roster but no
boss attempt; seed 42 never calls. Three failed worlds judge neither pacing nor
reliability and provide no basis for lowering the authored ask.

The timing bindings are separate. `raid-notice-minutes` changes the planned
organize-raid method. The opportunistic frontliner offer instead uses its
`window-minutes` (2880) as lead time. Planned meetings get a 360-minute window;
opportunistic meetings get the `raid-grace-minutes` (60) deadline. Formation uses
the raid-sign-up commitment grace clamped to the window end. The first timing
screen did not change the opportunistic offer's lead time; the grace screen did
not extend its short window. These are precise negative screens, not a claim that
all timing channels were tested.

## Baseline scout handoff

The baseline seed-1 first route holder is actor 382, Akira Yamada, a scout.
The milestone is sampled between minutes 10,080 and 11,520. The focused trace
pins the discovery: it explores Burrow Depths from 10,965 to 11,085, then leaves
for recovery. At minute 11,520 the actor is level 12, has charted boss edge 11,
and has **no location-exists or route belief entries**. It has no friends and
uses guarded sharing. The day-30 state has a discover goal and no clear-boss goal.

Two separate barriers follow directly from code and saved state:

1. `chart_way` moves geographic knowledge into the subjective map and removes
   beliefs answered by that map. Tavern gossip freezes only `player.beliefs`,
   excluding the mapped route and room knowledge. At minutes 11,580 and 11,700
   the scout attends tavern sessions, and its chronicle retains repeated later
   conversations, but those sessions cannot draw these facts from the map.
2. The explicit `share-useful-discovery` offer correctly reads map-inclusive
   `view.knowledge(content)`, but its audience is friends. This scout has none.
   The opportunistic raid-call offer requires the frontliner occupation, so the
   scout cannot bridge that gap by calling itself.

Guarded sharing is an additional authored constraint: route secrecy is 300,
and guarded tavern sharing withholds secrecy >=300. Location-exists secrecy is
200. Correcting map-inclusive gossip must preserve this withholding and therefore
does not guarantee that this guarded scout will tell its route. Explicit Tell is
a deliberate assertion, with the existing validation and confidence rules.

Trace evidence under `/home/josh/d/a2-balance-1000-2026-10-07/recruitment`:

- `baseline-382-10080-11520.trace.jsonl`: acquisition and return to recovery.
- `baseline-382-at11520.json`: map edge 11, empty geographic beliefs, no friends,
  guarded policy.
- `baseline-382-11520-12960.trace.jsonl`: post-discovery tavern attendance and
  repeated friend proposals rejected as target-unavailable.
- `baseline-382-conversations.txt`: multiple actual conversations after discovery.
- `baseline-room-propagation.jsonl`: empty, because this room is not hidden and
  location-exists propagation is recorded only for hidden locations. This is
  an instrumentation limit, not proof of no conversation or no route acquisition.

The navigation agent was assigned the minimal map-backed gossip regression and
root-cause correction. This study changes no production code. Future comparisons
must pair mechanically equivalent binaries; do not attribute the repair's effect
to an overlay.

## Day-7 sharing diagnostic and stage markers

`nearby-discovery-sharing.kdl` changes only the existing explicit sharing offer's
audience from friends to trustworthy nearby people. Its topic ranking, fact count,
confidence, qualification, prices, routes and battle definitions are untouched.
The cap-7 seed-1 run has 17 qualifiers, two qualified goal holders and zero routes,
calls or attempts, matching the baseline's saved day-7 frontier counts. It does
not repair the earliest failed transition, which is route availability by day 4.

Front is 17/998 (1.7%), below the 5–10% day-7 marker. Deaths are 2/1000 (0.2%),
below the 2–6% marker. There is no clear and no first eligible route, so the
clear, call, muster and route timing markers fail. Living skill counts at the
clear and next-day front fitness are unavailable. The other daily tier, career,
gear, economy, production-use, cohesion and recovery markers were not measured
by this study and must remain **unread**, never passed. No ablation findings have
been discharged. This is one smoke screen, not the three-seed smoke, eight-seed
paired screen or twenty-seed stage gate.

## Reproduction

The original notice screen used `batch --seeds 1`; later screens used `run
--seed N` to avoid batch's additional full replay/evaluation overhead. A saved
`run` still validates checkpoints and invariants. The invocation is:

```sh
A2_WORKERS=1 /home/josh/d/a2-perf-evidence-2026-10-07/mimalloc-program/worldlab run \
  --players 1000 --floors 3 --seed 1 --day-cap 7 \
  --content /home/josh/d/a2-perf-evidence-2026-10-07/mimalloc-program/content \
  --battle-content /home/josh/d/a2-perf-evidence-2026-10-07/mimalloc-program/content \
  --battle-text /home/josh/d/a2-perf-evidence-2026-10-07/mimalloc-program/content \
  --overlay experiments/balance-1000-20261007/recruitment/nearby-discovery-sharing.kdl \
  -o /home/josh/d/a2-balance-1000-2026-10-07/recruitment/nearby-sharing-b1-s1
```

For each saved run, `health RUN --json` and `stuck RUN` were written beside it.
The scout trace commands use `trace BASELINE/s1 --player 382 --from 10080 --to
11520` and the adjacent `11520..12960` window; the player command uses `player
BASELINE/s1 382 --at 11520`. These read the matching frozen baseline.

No builds, dependency additions, formatter, tests, make-ci, push or commits were
performed by this study. All overlays are retained unchanged from their measured
invocations. The original 30-day diagnostics predate the revised B1 instruction;
no additional day-30 campaign was launched afterward.

## Subsequent decision-gap mechanical audit

The B0 soundness reader exposed five day-long gaps by day 7. Saved scheduler
queues confirmed those five actors and two shorter-gap front actors were alive,
inactive and had no future Wake or queued decision. Idle follower acknowledgements
and party/raid callback departures now retain bounded reviews using the existing
authored episode maximum, without conflicting activities or delaying an earlier
valid wake. The focused social suite passed 80 tests; no content number changed.
Evidence and contract details are in `experiments/b1-20261007/decision-gaps/REPORT.md`.
The parent owns the newly frozen native controls and balance judgment.
