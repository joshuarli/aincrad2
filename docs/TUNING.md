# Tuning operating guide

Use this loop to find a balance problem, change its cause and judge the tradeoffs.
The [tooling design](TUNING-DESIGN.md) defines the detailed plan; the
[reference](tuning/reference.md) holds knob locations, units and recorded evidence.
Current implementation changes and outstanding checks are in [BALANCE.md](BALANCE.md).
The [initial diagnostic matrix](tuning/campaign-probe-2026-10-07.md) and
[earlier calibration](tuning/campaign-calibration-2026-10-07.md) record historical
candidates and mechanical fixes. The current authored combat candidate is recorded
in the [boss difficulty budget](tuning/boss-party-budget-20261008.md).
The latest [raid and storage screen](tuning/raid-news-storage-20261008.md)
separates coordination repairs from the subsequent cast and floor layout changes.

## Central application calibration

Edit global balance controls in [`crates/base/src/calibration.rs`](../crates/base/src/calibration.rs).
Its `CALIBRATION` constant is the single application settings surface. Individual
creature, item and floor values remain authored in KDL; the compiler applies the
global settings after authored overlays. Transformation code lives in Cardinal,
and decisions and resolvers consume the resulting pack values.

Multiplier values use thousandths: `1000` retains an authored value, `500` halves
it, and `2000` doubles it. Positive durations round upward and authored zero stays
zero. Other integer products use floor rounding. Exact optional overrides apply
after multipliers; `None` retains the resulting authored value. Accuracy offsets
are signed additions, rather than multipliers of existing penalties.

The controls cover pacing, combat, progression, economy, supplies, recovery,
stress, knowledge, relationships, guild coordination and agent weights. Typed
policy overrides expose shared rule thresholds and tables. Native agent and
battle doctrine scoring values are also stored in their packs. Structural IDs,
representation limits, calendar identity, the triangular trait point pricing law
and deterministic ordering remain code contracts. Invalid bounds, overflows and incompatible world/battle settings fail
compilation or bridge validation.

Both world and battle pack fingerprints include the effective calibration
identity. A saved pack is not recalibrated when loaded. World pack format 50 and
battle pack format 14 require older compiled packs to be rebuilt; use their frozen
producer to inspect older run evidence. Controller protocol 27 and world save format 47 carry campaign evidence, loss and response state. Run format 15 stores one lossless encoded chronicle and makes
final and floor checkpoints reference its verified prefixes. Inspect older runs
with their frozen producer.

Shared world mechanics include modifier source limits, fallback retail markup,
guild deadlines, recovery shares, forage quality, trait acquisition and evidence
confidence. Native controls include career shock response, housing preferences,
raid route sharing and optional purchase/offer batch sizes. These values are
stored in the packs, so saved observations and decisions use their original
settings. Generic stat aggregation helpers now require the packed fight attribute
source limit explicitly; there is no current-global fallback.

The neutral profile preserves the authored candidate and existing scoring values. The scoring
migration also corrects fractional negative doctrine scores to floor rounding,
which can differ by one from their former truncation toward zero. The independent
source audit at the earlier checkpoint accounts for 818 typed controls, with no missing setters, runtime
readers or identity entries. Focused compiler, model, native decision and
simulation checks pass. Campaign and performance qualification remain separate.

The current profile halves encounter frequency (`500`) and doubles ordinary
monster item quantities (`2000`). Drop probabilities, XP and col per fight,
boss rewards and combat difficulty retain their existing values. Authored hourly
rates stay intact in the pack; the resolver applies frequency to exact exposure
before stochastic rounding, so a one-per-hour hazard becomes half per hour.
Compiler validation bounds effective rates without rounding away fractions.

Guild cohesion adds twelve packed controls under `agent_scoring.guild_cohesion`:
loyalty, sociability, pride, leadership, leader fame and institutional standing
weights; prestige and leader fame normalization scales; a signed utility bound;
leader resolve multiplier; voluntary contribution share; and ambition's weight
for a known alternative guild's relative prestige. A normalization scale gives
half of the asymptotic influence, and all arithmetic uses integer helpers.
These decision values add no persistent per-player state. The current source
audit accounts for 830 typed controls. Focused decision and compiler checks cover
the new rules; campaign qualification remains outstanding. The earlier audit
and smoke results do not establish their acceptance.

The frozen coordination pilot doubles raid notice and guild coordination weights,
and overrides raid grace to 180 minutes. The compiled notice field becomes
24 hours instead of 12 and grace becomes three hours instead of one. Native
method announcements read that notice field and retain their episode end limit;
storylet announcements retain their authored start window and read the new grace.
Held guild-aim priority, membership and standing benefit/cost/grievance weights
double, including penalties; the initial aim selection and ordinary
obligation weights retain their existing values. This is an unqualified global
coordination pilot at 200 players and three floors. Boss force, asks, rewards and
guild combat effects retain their recorded difficulty budget. Judge it against
a neutral baseline built from the same implementation and using the same seeds
before widening. Its three smoke seeds clear Floors 1 and 2 but stall before
Floor 3 at day 90; recorded guild companies and standards occur in two boss
fights, with no entering guild commands. These results do not qualify the candidate.

The expanded-content baseline at `f7c739e0` preserves the three smoke seeds'
Floor 1 and 2 clear days. Seed 2 forms four Floor 3 floor-boss raids of three,
three, six and five members; each dissolves before attacking. Thirteen exact
decision captures reproduce native turns and match borrowed/owned views. Three
leaders retain expired quest plans despite stronger allowed raid continuation,
because quest goal cleanup also blocks method reconsideration. The fourth leader
scouts generic frontier locations despite already knowing a complete boss route.

The repair separates quest goal cleanup from ordinary method retention, preserving
quest acceptance and return/turn-in work. An additive `boss-navigation-needed`
input gates only the boss-route scouting method. These are a mechanical correction
and a navigation correction, with no difficulty, reward or calibration changes.
Pack and protocol layouts remain unchanged. The repaired smoke clears Floor 3
in all three seeds. The [eight-pair screen](tuning/floor3-raid-retention-repair-20261008.md)
improves Floor 3 clears from one to seven worlds without changing battle fingerprints.
All candidate worlds pass invariants, duplicate hashes and replay. The remaining
miss fails to recruit a minimum roster; notice confidence, held reputation, stale
progress news and private exploration each matter. This is screened evidence,
with fresh qualification and the memory, chronicle and release-speed gates still open.

The current qualification order is 200 players over three floors with actual
guild cooperation, then at least 18 of 20 fresh seeds clearing Floor 5 at 500
players within 90 days, followed by at least 18 of 20 fresh seeds clearing Floor
10 at 1,000 players within 180 days. Freeze each candidate and use shipped content
without easing overlays. The earlier timing targets below are diagnostic history,
not the current qualification contract.

The owner accepts performance after mimalloc integration and focused verification.
The active balance stage is 200 players over three floors, followed by the frozen
five- and ten-floor qualifications above. The earlier tenfold and separate 90-day
performance gates are waived. [The execution sequence](perf/PERFORMANCE-SEQUENCE.md)
records the order; [ROADMAP.md](ROADMAP.md) records the current acceptance gates.

## 1. Earlier diagnostic contract

| Setting or outcome | Earlier diagnostic target |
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
