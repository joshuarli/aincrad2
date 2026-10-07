# Learning and XP diagnosis, 2026-10-07

No candidate is adopted. Three initial learning screens and the already-started three-seed combat/search confirmation all finished without a Floor 1 clear or boss attempt. The confirmation found no consistent paired benefit. The owner subsequently changed the workflow to B1 at day cap 7, then 14/30 after the earlier gates pass; these completed day-30 runs are historical diagnostics, not stage acceptance. No new day-30 job was launched after that instruction.

## Inputs and evidence

Frozen executable: `/home/josh/d/a2-perf-evidence-2026-10-07/mimalloc-program/worldlab`; frozen world, battle and narration directory: the sibling `content`. SHA256 is saved in `program.sha256`; recorded pack identities and final hashes in `identities.json` and each run's `meta.json`. Code identity is `83a555d35ee13fe54185eb0afca0cfd451cba66dfc53550c3417a9db45b31910`; battle fingerprint is `d61ab5d052b0ed722bb697bbe462b1137d1206e9f92aa2853b2c075f3ba9bdbb` throughout. Baseline content fingerprint is `1c9422ef8da1add4cc78eefa3c2f5453a8dbc17e0db8c83750a6874ead64fe51`.

All jobs used A2_WORKERS=1, one process at a time within this study, population 1,000, three floors, cap 30, no exercise profile. Other studies ran concurrently, so timings cannot judge performance. Saved results, health/source histories, stuck reports, weekly evidence and aggregate extraction are under `/home/josh/d/a2-balance-1000-2026-10-07/learning/`; the shared baseline is `/home/josh/d/a2-balance-1000-2026-10-07/baseline/health.json`.

Exact batch command shape (substitute the named variant, seeds and fresh output):

```sh
A2_WORKERS=1 /home/josh/d/a2-perf-evidence-2026-10-07/mimalloc-program/worldlab batch --players 1000 --floors 3 --day-cap 30 --seeds 1 --content /home/josh/d/a2-perf-evidence-2026-10-07/mimalloc-program/content --battle-content /home/josh/d/a2-perf-evidence-2026-10-07/mimalloc-program/content --battle-text /home/josh/d/a2-perf-evidence-2026-10-07/mimalloc-program/content --overlay experiments/balance-1000-20261007/learning/practice-moderate.kdl -o /home/josh/d/a2-balance-1000-2026-10-07/learning/practice-moderate-s1
```

`practice-low` and `combat-practice` seed-1 jobs used the same options and their named overlay/output. Confirmation used `combat-practice.kdl`, `--seeds 1,2,42` and output `learning/combat-practice-3seeds`. `run-screen.sh` preserves the two later screen commands. Health JSON, stuck and weekly readers ran after each job completed. No production edits, build, test, formatter or dependency changes were made.

## Initial screens

The skill target is about 20 distinct living people with ANY rank II+ skill at the Floor 1 clear, divided by starting 1,000; rank V effectively absent. Every at-clear rank measurement here is **unavailable: no clear**. Horizon ranks and ever-attainment by day 7 below are distinct diagnostics. Ever-attainment includes casualties and possible subsequent slot loss.

| Variant, seed 1 | Knobs | F1 clear / attempts | Deaths through day 30 | Living II+ / V at horizon | Ever II by day 7 | First II elapsed day | Current level 8+ / usable route |
|---|---|---|---:|---:|---:|---:|---:|
| Baseline | unchanged | none / 0 | 6 | 64 / 0 | 13 | 3.76 | 46 / 1 |
| Moderate practice | fishing 5→2, first aid 15→3 | none / 0 | 5 | 41 / 0 | 0 | 8.76 | 51 / 4 |
| Low practice | fishing 5→1, first aid 15→1 | none / 0 | 4 | 26 / 0 | 0 | 16.76 | 49 / 3 |
| Combat/search practice | combat 6→12, search 4→8; XP/HP unchanged | none / 0 | 6 | 71 / 0 | 12 | 3.76 | 50 / 8 |

Both safe-practice reductions suppress healthy early rank II attainment as well as excessive later growth. The low candidate repeats the historical overlay as an explicitly unadopted comparator. No rank V was present even in this baseline, so these screens do not establish that a mastery problem currently needs this rate reduction.

All twelve early II crossings in the doubled-combat/search seed-1 screen were **fishing**, which that overlay does not change. Those people invested 42–48 recorded fishing hours to reach II. No combat or searching player reached II even at day 30: maxima were 136 combat and 144 searching. Increased route-ready count in one screen warranted inspecting paired route/preparation outcomes; early fishing II was not causal evidence for adopting faster combat practice.

## Three-seed comparison

| Seed | Deaths baseline→candidate | Current level 8+ | Current usable route | Horizon living II+ | Ever II by day 7 | F1 clear / attempts |
|---|---:|---:|---:|---:|---:|---|
| 1 | 6→6 | 46→50 | 1→8 | 64→71 | 13→12 | none / 0 on both |
| 2 | 8→12 | 47→42 | 7→7 | 78→70 | 25→24 | none / 0 on both |
| 42 | 10→9 | 52→51 | 9→4 | 75→93 | 29→29 | none / 0 on both |

All requested jobs completed; no invariant error or detected mechanical failure was reported. That detector has coverage limits; this does not claim the full gate passes. Three seeds are smoke evidence only, not a stage gate or reliability estimate. All V counts were zero. Seed-1 repetition produced the same final hash across screen and confirmation.

The first-current-shortfall often names attendance, but `stuck` shows calls whose meeting lay beyond the cap. Low-practice seed 1 called at minute 42,750 for minute 45,630; cap was 43,200. Terminal no-show/closure cannot establish a failed attended muster. Cumulative unknown-room and unknown-meeting refusals precede unevaluated arrival/muster/attempt gates. These are coordination and opportunity diagnostics; no fight difficulty was exercised.

## Learning quantity, work and delivered benefit

General skill gain uses upward rounding of `base gain × personal rate × unlearned fraction`; positive gain 1 still supplies at least one proficiency point per application. Rate reductions alone cannot make repetitive easy-work mastery impossible. First aid has remedy, combat-aid, treatment and dungeon-aid sources; treatment multiplies the base by the wounds handled. Zero-duration and unmeasured-duration gains are retained separately in health. Leisure practice is another independent authored source (10/hour). Craft already scales gains by tier and limits training to 200/400/650/1000; this study did not change it.

| Seed-1 candidate | Fishing hours, all participants | Empty-hour share | Caught | Vendor income | Cook transfers | Slotted fishing learning hours / points |
|---|---:|---:|---:|---:|---:|---:|
| Moderate | 26,198 | 79.6% | 5,339 | 12,864 col | 0 | 12,442 / 21,538 |
| Low | 26,180 | 79.4% | 5,387 | 10,951 col | 0 | 12,706 / 12,334 |
| Combat/search | 26,648 | 79.5% | 5,454 | 20,405 col | 0 | 13,352.5 / 44,268 |

The work denominator includes unslotted anglers; the learning denominator covers recorded slotted applications and is narrower. Lower practice cuts vendor income substantially while barely changing total effort/catches. None delivered a fish to cooks. This does not measure net profit or fish-attributed consumption, but it identifies a downstream value question before adjusting rates further.

Combat/search seed 1 spent 883.9 recorded exploration practice hours for 6,955 search points, versus moderate's 901.9 hours / 3,687 points; combat learning was 6,946 points from 1,101 unmeasured-duration applications versus moderate's 3,568 from 1,110. These are skill-learning totals, not distinct fights or full opportunity cost. Full source totals are saved in `learning/summary.json`.

## XP and encounter feasibility before B1

Level cost is flat 1,000 XP. Starting level 1 to boss ask level 8 takes 7,000 XP each; 60 such living qualifiers require at least 420,000 XP before losses. Median front level 9–11 requires 8,000–10,000 each. At default modifiers, each previously unvisited location gives 200 XP; twelve Floor 1 locations include the starting town, so an optimistic eleven other discoveries contribute at most 2,200/person, reducing the ideal 60-person fight requirement to 288,000 XP. This bound grants successful access/discovery and survival; actual native beliefs do not provide that for free.

Encounter award is `xp_per_level × danger-share × party-factor`, then personal XP modifiers. The highest member's level determines the whole group's danger share. Authored party factors are 1000/750/600/500/450/400 permille for 1..6; 6 or more retains 400. Danger shares range from zero when sufficiently weak through 250/600/1000/1500/2250/3250. A slain count of two does not double encounter XP. Lowering xp-per-level scales both combat award and cost, so it does not proportionally speed combat leveling; fixed discovery rewards and integer rounding change instead. Weapon-family learning is separate from world combat rank.

| F1 encounter location | Pool capacity | Authored respawn groups/hour | Greatest monster level |
|---|---:|---:|---:|
| West Field | 10 | 15 | 3 |
| Horunka Forest | 6 | 10 | 5 |
| Hidden Hollow | 2 | 1 | 6 |
| East Hills | 5 | 8 | 7 |
| Town Watch Beat | 4 | 6 | 6 |
| Kobold Warrens | 4 | 6 | 7 |
| Sunken Spider Den | 4 | 6 | 8 |
| Burrow Depths | 4 | 6 | 9 |
| Total | **39** | **58** | |

`World::day_start` is the only replenishment reader: it multiplies elapsed time by respawn/hour, adds groups, then clamps to capacity. All these zones refill fully each normal day, making nominal hourly rates insensitive above that saturation point. Actual sustained ordinary supply is 39 groups per day, or 0.039 per initial person; at 200 it was 0.195. The first refill is minute 360, then 1,800, 3,240…; thus a generous supply bound includes initial stock plus three refills before day 3 (**156 groups**), or plus seven before day 7 (**312 groups**). Initial stock and the first partial-day refill can both be spent if perfectly scheduled.

Ordinary parties cap six. Those bounds allow at most 936 ordinary monster encounter participant slots before day 3 and 1,872 before day 7. First-fight coverage 750/1,000 would consume at least 80.1% of the day-3 bound in distinct first participants, leaving only 186 slots for repetition, losses and smaller parties, while granting immediate access to every later zone. Only West Field's ten daily slots are the directly adjacent initial opportunity; its generous day-3 supply is 40 groups / 240 participant slots. Meeting the participation marker therefore needs rapid route expansion and broad group participation, not merely higher XP per encounter.

This is **not a universal impossibility proof**. Travel/random encounters consume destination pools and do not add supply, but dungeon alarm fights bypass pools (Town Watch Beat and Burrow Depths each have an alarm bringing one group), raids can contain up to 48, and other combat paths are distinct. With perfect routing, known hidden edges and no resistance, the shortest travel to Town Watch Beat is 260 minutes; Burrow Depths is 350, with extra discovery/exploration time when hidden routes are unknown. There is no authored minimum level barring these travel edges. Risk, survival, knowledge and native admission policies make the optimistic late-zone capacity assumption unrealistic, but they do not strengthen it into a proven zero-access bound.

At maximal 3250 share and no personal modifier, 312 wins supply an unattainably generous 1,014,000 solo XP or 2,433,600 across six-person parties, well above the 420,000 front requirement. This grants maximum danger continuously even as winners level, all fights won and all capacity used. Thus the current gross XP bound proves neither impossibility nor healthy pacing. The next measurement is where finite opportunity goes: who takes each depleted pool, party size, starting level and XP/no-XP share, with first-fight and repeated-participant cohorts before day 3/7.

## Replenishment contract and next experiment

Daily replenishment is explicitly recorded in `docs/architecture.md`'s DayStart definition and `docs/BALANCE.md`'s daily pools. `docs/floor1.md` also describes a fixed rate in per-hour units, but does not override that cadence. Treat changing to hourly/on-demand replenishment as an explicit pacing contract change, not a mechanically proven defect from the field name alone.

A narrow future check can establish the existing observable contract: after a scheduled refill at minute 360, deplete a capacity-one zone with respawn one/hour; at minute 420 (and 1799) it remains empty, then is full at the next DayStart minute 1800. For a partial fractional rate, preserve the authored integer floor and capacity clamp. If a different cadence is selected, first state how residual fractional replenishment, full-pool elapsed time, causal order and snapshot/replay identity should behave, then reproduce the chosen discrepancy with a focused regression. No production change or test was made here.

Do not adopt higher combat/search gains from the negative three-seed screen. Preserve all three overlays as diagnostics. Resume with day-cap 7, dependency/participation measurements and the shared per-head capacity audit before another progression rate change. Three seeds smoke-test only; the new method requires eight paired seeds to screen and twenty for the stage gate, all markers and ablations included. The 180-day completion contract and full CI remain unassessed by this work.
