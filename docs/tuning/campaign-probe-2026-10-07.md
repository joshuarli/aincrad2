# Canonical campaign diagnostic matrix, 2026-10-07

Historical evidence: these runs used 200 players. The canonical campaign now
uses 1,000 players, with a first-week Floor 1 target; see [the current contract](../TUNING.md).


This is a three-seed diagnostic, not reliability acceptance or adopted tuning.
The manifest is [tuning-campaign.json](../../experiments/tuning-campaign.json).
All 12 jobs completed with valid invariants: 200 players, three floors, a 180-day
cap, seeds 1, 2 and 42, and four workers. Normal stall rules ended these runs
before the cap. Concurrent timings do not establish performance.

## Outcomes

| Candidate | F1 clears | F1 clear days, seeds 1/2/42 | Living II+ at F1 clear | Retained V at F1 clear | Horizon deaths | F2/F3 clears |
|---|---|---|---|---|---|---|
| Baseline | 3/3 | 83/53/62 | 30/22/29 | 3/6/6 | 47/44/52 | 0/0 |
| F1 raid minimum 2 | 3/3 | 53/51/50 | 25/17/30 | 0/5/4 | 41/42/49 | 0/0 |
| Fishing and first-aid learning gain 1 | 3/3 | 56/47/56 | 5/5/10 | 0/0/0 | 47/56/39 | 0/0 |
| Both changes | 3/3 | 63/75/56 | 5/8/10 | 0/0/0 | 45/49/39 | 0/0 |

Each rank-II count includes distinct living players with any qualifying skill.
Retained rank V includes casualties' proficiency at death. These are snapshots at
the floor clear, not first-attainment histories. Horizon deaths are measured at
each run's terminal minute, which varies; they are not equal-duration mortality
comparisons. The paired effects and identities are in
[matrix.json](../../batches/tuning-campaign-20261007/matrix.json); each candidate
directory contains `health.json`, per-seed metrics and complete saved runs.

## What this narrows

The raid minimum improves Floor 1 timing but leaves excessive proficiency.
Slower learning removes early rank V in this sample and brings rank-II counts
closer to four, with variable casualties. The combination slows Floor 1 relative
to either separate candidate. No candidate reaches the 23–37 day timing band,
and none establishes Floor 2 or 3 completion. Keep these changes as candidates.

Baseline seed 2 stalled on Floor 2 at day 128. Ten players on that floor met the
requested level; none knew a usable route to Bullbous Den. All 16,156 retained
call-candidate evaluations for Bullbous Bow refused with `unknown-room`, and no
raid call or attempt against that boss occurred. This is evidence for inspecting
discovery and route knowledge before further easing combat or roster asks.
It does not establish the same historical cause in every seed.

Fishing produced catches and vendor income, but the baseline reports no transfers
to cooks. Production and gross sales alone do not demonstrate delivered food or
net economic benefit. Route-history, rank-attainment, preparation-loss and actual
delivery traces motivated the instrumented follow-up below.

## Instrumented follow-up

A fresh 200-player, three-floor seed-2 campaign with a 60-day cap now retains the
passive trace. Its [health report](../../runs/tuning-observed-complete-20261007-s2/health.json)
has complete trace evidence, zero mechanical failures and 29 behavioral review
candidates: six early rank-V crossings, two high instantaneous-learning cases,
three cases of repeated rejected actions and 18 sustained-waiting cases. No
sustained weak-farming candidate met this run's explicit review thresholds.
Synthetic weak-farming fixtures do trigger the detector; normal fights, larger
dangerous groups, short bursts and sampled recovery are near misses.

The run clears Floor 1 on day 53 and stops at the diagnostic cap without clearing
Floor 2 or 3. Actor 10 first met Floor 1's level ask at minute 1,990, first had a
sampled usable route between minutes 23,040 and 24,480, and made the first raid
call at minute 33,775. Floor 2 opened at minute 76,155; its boss rooms, usable
routes and raid calls remain unobserved through minute 86,400. These observations
separate readiness, discovery and recruitment delays without reconstructing
unknown decisions.

The delivery report counts 3,412 fish caught, 3,310 sold to vendors and 36 used in
recipes. Native makers produced 83 meal servings while 8,427 servings were eaten;
six made servings have recipes that necessarily use fish. Ordinary meal ancestry
is not followed, so those figures do not establish which catches were eaten.
Known fish vendor revenue less fish, bait and rod purchases is 13,821 Col, about
2.015 Col per captured fishing work-hour. Full net income, indirect costs and
opportunity costs remain unavailable.

Preparation observations include exact death receipts, cumulative new combat
injury categories and clipped care/exposure time. Attainment records survive
skill-slot resets and Nerve-driven skill losses; the trace recorded 36 such Nerve
losses. A first capture omitted that removal path and was rejected by the strict
proficiency reader. The regression and missing event are now fixed; the rejected
artifact remains separate from the complete evidence.

The complete run's day-56 snapshot is byte-identical to the matrix baseline, and
its final snapshot is byte-identical to the earlier capture. Focused checks cover
sources, loss/relearning, interrupted activity, all-encounter retention, actual
consumed effects, temporal consistency, policy near misses and serial/parallel
equality. The existing allocation audit also preserves exact causal allocation
counts with and without saved telemetry. The trace occupies approximately 4.2 MiB
for this run; its observer buffer is drained daily.

A second fresh native process reproduced both the complete final snapshot and
`tuning.bin` byte for byte on the same seed and frozen binary. This confirms this
trace's repeatability; it is not a multi-seed balance or performance certificate.
