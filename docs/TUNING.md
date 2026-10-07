# Tuning operating guide

Use this loop to find a balance problem, change its cause and judge the tradeoffs.
The [tooling design](TUNING-DESIGN.md) defines the detailed plan; the
[reference](tuning/reference.md) holds knob locations, units and recorded evidence.
Current implementation changes and outstanding checks are in [BALANCE.md](BALANCE.md).
The [initial diagnostic matrix](tuning/campaign-probe-2026-10-07.md) and
[active calibration](tuning/campaign-calibration-2026-10-07.md) record the measured
candidates and subsequent mechanical fixes; no learning or combat candidate is adopted.

The owner accepts performance after mimalloc integration and focused verification.
Resume this balance loop with parallel independent experiments; keep 1,000 players
and raise the day cap from 7 to 14 to 30 as each stage passes. The tenfold and separate 90-day performance
gates are waived. [The execution sequence](perf/PERFORMANCE-SEQUENCE.md) records the order.

## 1. Fix the campaign contract

| Setting or outcome | Current target |
|---|---|
| Population and scope | 1,000 players, three floors, shipped starting conditions |
| Horizon | Day cap 7, then 14, then 30 as each stage passes; 180 days to confirm |
| Floor 1 | Sound clear by day 7 in approximately 90% of runs |
| Floor 2 | Clear by day 14 in approximately 75% of runs |
| Floor 3 | Clear by day 30 in approximately 90% of runs |
| Health markers | The population, front, route, economy, cohesion and cost markers in [BALANCE-MARKERS.md](BALANCE-MARKERS.md); its gate markers are implemented before tuning begins |
| Skill progression at the Floor 1 clear | About 2% of the starting population reaches rank II or above: roughly 20 distinct living players |
| Floor 1 mastery | Rank V should be effectively absent |

Use the shipped pack without an easing overlay for canonical evidence. An exercise
profile or another overlay is a labeled diagnostic variant. Keep failed clears,
stalls and missing observations visible; a successful simulation is not a successful
campaign. Definitions and unresolved guardrails are in the
[balance contract](TUNING-DESIGN.md#1-balance-contract).

## 2. Establish a repeatable baseline

```sh
cargo build --profile iteration -p a2-worldlab
target/iteration/worldlab batch --players 1000 --floors 3 --seeds 1,2,42 --day-cap 7 -o batches/tuning-probe
```

Three seeds at the current stage's cap smoke-test a change and judge nothing.
Screen candidates on eight paired seeds, then read each stage gate on twenty
seeds with its uncertainty interval and health markers. Raise the cap from 7 to
14 to 30 only after the earlier stage passes. Confirm the frozen candidate on
twenty fresh seeds at 180 days, retaining the day-30 clear gate.
Use fresh output directories. Freeze the binary, content, starting conditions,
seeds and run options throughout each content comparison. Preserve identities and
artifacts; compare a mechanics fix using its archived baseline and corrected binaries.

## 3. Find the first failed transition

```sh
target/iteration/worldlab health batches/tuning-probe
target/iteration/worldlab stuck batches/tuning-probe/s1
target/iteration/worldlab weekly batches/tuning-probe/s1
```

Read `health`'s mechanical failures and behavioral review candidates, with actor,
time and fight evidence. Sustained weak farming, repeated refusals and premature
mastery are investigation candidates, not automatic bugs. New saved campaigns
include attainment/source history, bounded route milestones, preparation losses
and actual subsystem delivery; old runs label unavailable observations.

Read campaign outcomes, then the floor's discovery and preparation, calls, signups,
arrival, muster, room, attempt and win. Inspect both boss-specific and campaign-wide
gates; some refusals occur before a boss identity is available. A missing denominator
means unobserved or unevaluated, and a present-state count does not prove a past cause.

Follow the relevant time window into `bio`, `chronicle`, `why`, `player --at` and
`trace`. Weekly and floor snapshots anchor deterministic replay. See
[worldlab](worldlab.md) for exact syntax and compatibility requirements.

## 4. Choose a cause and its knobs

| Symptom | First places to inspect |
|---|---|
| Slow leveling or excessive mastery | XP and proficiency gains in [tuning.kdl](../content/rules/world/tuning.kdl); training ceilings in [crafting.kdl](../content/rules/world/crafting.kdl); activity duration, challenge and skill modifiers |
| Missing discovery or raid participation | [goals](../content/rules/world/goals.kdl), [methods](../content/rules/world/methods.kdl), [considerations](../content/rules/world/considerations.kdl), [facts](../content/rules/world/facts.kdl), floor routes and boss asks |
| Weak subsystem value or economy | Its production, consumption, service prices, time costs and downstream flows |
| Fights lose despite adequate preparation | Battle declarations and [battlelab](BATTLE.md); validate the selected change in a world batch |

Use the [full knob map](tuning/reference.md#find-the-value-to-change),
[generated catalogue](tuning/README.md) and [nerve reference](tuning/nerve.md).
The catalogue is frozen evidence, not current defaults or measured sensitivity.
A failed admission gate cannot be repaired by increasing a preference weight.

## 5. Run independent experiments together

Ablate a subsystem to locate an effect; sweep a precise selector to isolate a knob.
Run independent commands concurrently against the same baseline settings, with
separate output directories and logs. Wait for every command and surface failures.
`matrix` shares one baseline per seed and bounds workers with the manifest’s `jobs`.
It saves per-seed status, paired effects and per-variant `health.json`; execution
failures remain failures. See [the manifest contract](worldlab.md#campaign-health-and-experiment-matrices).

```sh
target/iteration/worldlab matrix experiments/tuning-campaign.json
```

These are diagnostic examples, not recommended balance changes. Existing concurrency
and comparison details are in [the experiment workflow](TUNING-DESIGN.md#5-parallel-experiment-workflow).
Concurrent timings include contention and do not establish performance.

## 6. Compare outcomes and costs, then verify

Read `matrix.json` (or `experiment.json`), per-variant `health.json`, per-seed
metrics and saved histories. For two batches:

```sh
target/iteration/worldlab compare batches/tuning-base batches/tuning-candidate
```

Report clear counts and floor durations alongside deaths, skill ranks, subsystem
benefits, time costs and anomalies. Retain paired sample counts and uncertainty.
Clear-day comparisons omit seeds without a clear on either side; always show the
failed clears beside them. An ablation changes a whole subsystem, so follow a useful
result with a focused experiment and test combinations separately.

After the 7-, 14- and 30-day stages pass, freeze a selected candidate and evaluate
it on twenty fresh seeds at 1,000 players, three floors and 180 days.
Check repeatability, invariants and the balance guardrails with focused checks.
Defer `make ci` until this balance target and roadmap waves two and three are
complete; then run it and clean its failures. Retain emergence and biography checks
([experiments](../experiments/README.md)). Passing correctness checks does not establish
balance. Store the candidate, identities, results and remaining uncertainty together.
