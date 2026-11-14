# raid-friends-accepted: select-4/8 paired screen (predeclared gate), 2026-11-13

Authority: owner yea on the 2026-11-13 report; gate predeclared before launch
(`gate.json`, committed 2026-11-13, e15c6496f..4e121d981) and applied verbatim.

## Verdict

**PARK the lane permanently.** Conditions 1, 2, 4 and 5 fail; 3 and 6 hold.

| cond | bar | result |
|---|---|---|
| 1 total frontier floors gained (22-25, day 150) | >= +4 | -4 (control 16, candidate 12) |
| 2 per-seed small-loss cap | gained >= -1 every seed | 606 = -4, 609 = -3 |
| 3 deaths: no collapse and <= control + 500 | all seeds | pass (2708-2828; all >= 2700) |
| 4 floors <=20 none clear day >= +5 slower | none | 608: floors 19/20 +6/+6; 610: floors 13/17/19/20 +5/+5/+7/+11 |
| 5 frontier boss-attempt.passed sum >= control | candidate >= control | 12 vs 18 |
| 6 exit code 0, invariant failures | none | pass (all 12 arms exit 0) |

Per-seed frontier clears (floors 22-25, cand vs control): 601: 3 vs 4; 603: 3 vs 0; 605: 0 vs 0; 606: 0 vs 4; 607: 1 vs 0; 608: 1 vs 1; 609: 1 vs 4; 610: 3 vs 3.

## Observations (post-hoc; NOT admissible to the verdict)

- The candidate cleared floor 22 in 6 of 8 seeds (601, 603, 607, 608, 609, 610) vs 5 for control; it loses floors 23-25 strictly more often. Control seeds 606/609/610 cleared the full frontier where candidate stalled (606 = zero).
- Muster totals are essentially even (14 vs 15 for boss22-24, all seeds); attempts 12 vs 18 favor control.
- All-35-floor clears: candidate wins 603 and 607 (+3, +2), ties 605/608/610, loses 606/609/601.
- Mechanism-side tallies confirm remote applicants were accepted and attended (seed 603: boss47 4 attendance; boss45 38) but ask-of-3 co-presence rarely formed a muster farther out; no global effect.

Effect is indistinguishable from seed-level variance except for a consistent floor-22-vs-23+ asymmetry that cannot promote anything under the committed gate; any claim from that asymmetry is exploratory and would need its own predeclared arm with owner authority.

## Final disposition

Campaign/raid-friends-accepted (2573bfc01) is parked forever in this campaign. No reruns, no retune, no further screens of this mechanism. Bundles and metrics retained for audit: `.work/tmp/ainc9-bundles/{raid-friends-accepted,original-release}-profile`, outputs `.work/tmp/ainc9-results/{rfa-601,rfa-603,rfa8-*}-*-output` (metrics.json/csv only, --screen).

The stall remains. The next live direction under the campaign is the demand-side utility wall (boss-qualification: 10,386 of 16,664 refusals on utility, untouched by all screened arms); it is a world-wide mechanism and requires explicit owner scoping before an arm is designed.
