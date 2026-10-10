# Tuning

How to find a balance problem, change its cause and judge the result. The current
settings and the reasons for them are in [BALANCE.md](BALANCE.md); what a working
world looks like, as numbers, is in [BALANCE-MARKERS.md](BALANCE-MARKERS.md). Exact
command syntax and artifact formats are in [worldlab.md](worldlab.md); following a
stalled world down to its causes is in [INSTRUMENTATION.md](INSTRUMENTATION.md).

## 1. Central calibration

Application-wide balance controls have a Rust-owned contract in
[`crates/base/src/calibration.rs`](../crates/base/src/calibration.rs) and complete
[`CalibrationProfile`](../crates/base/src/calibration/profile.rs) inputs. The checked-in
[`calibration/baseline.json`](../calibration/baseline.json) exports `CALIBRATION` without
changing its values. Individual
creature, item, location and floor values stay authored in KDL. Cardinal applies the
calibration after authored overlays and stores the effective values in the packs;
decisions and resolvers read only the packs.

Multipliers use thousandths: `1000` keeps the authored value, `500` halves it, `2000`
doubles it. Positive durations round upward and an authored zero stays zero; other
integer products round down. Exact optional overrides (`tuning: TuningOverrides`)
apply after multipliers, and `None` keeps the resulting value. Accuracy offsets are
signed additions, not multipliers of existing penalties.

The controls cover pacing, combat, progression, economy, supplies, recovery, stress,
knowledge, relationships, guild coordination, agent weights, difficulty, boss asks and
typed world and battle policy overrides. Native agent scoring and battle doctrine
scoring values are also stored in the packs, so saved observations and decisions keep
their original settings. Guild cohesion has twelve controls under
`agent_scoring.guild_cohesion` (loyalty, sociability, pride, leadership, leader fame
and standing weights; prestige and leader fame scales, each giving half the asymptotic
influence; a utility bound; the leader resolve multiplier; the voluntary contribution
share; and ambition's weight for a rival guild's prestige); they add no per-player
state. Structural IDs, representation limits,
calendar identity, the triangular trait point pricing law and deterministic ordering
remain code contracts. Invalid bounds, overflows and incompatible world/battle settings
fail compilation or bridge validation.

World and battle pack fingerprints include the calibration identity. A saved pack is
never recalibrated on load; inspect an older run with its frozen producer.

### Complete profiles and immutable candidates

A complete profile has `format: 1`, an explicit `parent_digest` (null for a root), and
all `controls`. Every optional override is present, even when null. Missing, duplicate
and unknown fields, invalid integer widths, unsupported profile versions and malformed
parent digests fail. No missing field adopts a compiler default. Profiles own curve and
policy tables; compiler views borrow those tables for the duration of compilation.
The existing signed offsets, null overrides, zero behavior and rounding remain intact.
Authored declarations must pass their domain checks before a multiplier or override can
be applied. Domain checks involving authored tables remain compilation checks.

```sh
a2-cardinal calibration export-default --out calibration/baseline.json
a2-cardinal calibration schema --out calibration/profile.schema.json
a2-cardinal calibration catalogue --out calibration/parameters.json
a2-cardinal calibration validate calibration/baseline.json
a2-cardinal release build content --calibration calibration/baseline.json --out dist/baseline.a2
a2-cardinal release diff dist/baseline.a2 dist/candidate.a2 --json
```

The generated schema and parameter catalogue come from the Rust profile contract.
The catalogue gives stable field keys, units, integer representation ranges, scope,
affected packs and balance, native-policy or structural classification. World storylet weights
affect native offers and are native policy; this control set has no observer-only
parameters.
Representation bounds are accompanied by profile and authored cross-field validation;
a legal integer width alone does not promise that authored content will compile.
Structural fields are excluded from candidate generation.

`world_physics.battle_tick_millis` is the explicit live encounter clock policy,
with a baseline of 1000 simulation milliseconds per battle tick and a legal range
of 1 through 65535. It is persisted in world pack format 66 and excluded from the
optimizer grid. Every live encounter uses the selected pack value. The field
extends the complete calibration identity, so world/battle calibration stamps and
dependent fingerprints change even when every older control remains unchanged.
Comparisons with world format 65 must identify this field/format/stamp change and
compare the original effective fields explicitly; old packs require their archived
compatible host. The baseline tick duration is an initial live pacing policy, not
a claim that live encounters preserve the legacy atomic fight schedule.

The release's `effective-calibration.json` format is now 2. It requires the full
selected profile and its digest (the `a2-calibration-profile-v1` domain, a zero
separator, a little-endian 64-bit canonical byte length, then canonical JSON), alongside the existing causal control
identity and world/battle fingerprints. Parent metadata changes the profile digest;
it does not change the causal stamp when control values remain equal. Packs remain
authoritative and the report is never reapplied at runtime. Format-1 reports require
their archived compatible host. A release diff keeps authored input changes, retained
effective values from all six packs, calibration fields, definition additions/removals,
formats, engine requirements and producer provenance separate; equal numeric fields
never establish equivalence between engines.

A deterministic grid names the exact parent profile digest, one to four distinct
axes and a maximum of 64 candidates. The first axis varies slowest; each axis follows
its authored value order. The initial scalar surface includes travel pacing, floor-boss
vitality/damage, rewards, treatment time share and guild contribution share. Each
proposal becomes a complete profile with its parent digest. Invalid proposals retain
their original profile bytes, digest, index and error in `candidates.json`.

```sh
a2-cardinal calibration grid calibration/example-grid.json --parent calibration/baseline.json --out candidates
```

Candidate generation supplies profiles only. Freeze releases before evaluating them
with release-based experiment plans, use disjoint selection and confirmation seeds,
and report every failed or missing execution. Prepared-party difficulty, mortality,
specialist economics and coherent lives remain separate guardrails. A single aggregate
score cannot approve a candidate that fails one of them.

### The current profile

Every multiplier is neutral (1000) except these. The `world_physics`, `battle_physics`,
`agent_scoring` and `doctrine_scoring` sections are not multipliers: they hold the
values of shared rules and scoring that have no authored source.

| Control | Value | Effect |
|---|---:|---|
| `supplies.encounter_frequency` | 500 | Halves encounter exposure. Authored hourly rates stay in the pack; the resolver scales exact exposure before stochastic rounding, so a one-per-hour hazard becomes half per hour. |
| `supplies.drop_quantity` | 2000 | Doubles ordinary monster item quantities. Drop chances, XP and col per fight, boss rewards and combat difficulty are unchanged. |
| `pacing.raid_notice` | 2000 | The authored 720-minute raid notice becomes 24 hours. Native method announcements read the notice field; storylet announcements keep their authored start window. |
| `guilds.coordination_weights` | 2000 | Doubles held guild-aim priority and membership and standing benefit, cost and grievance weights, penalties included. Initial aim selection and ordinary obligation weights are unchanged. |
| `tuning.raid_grace_minutes` | `Some(180)` | Raid grace becomes three hours instead of the authored one. |
| `tuning.gossip_facts` | `Some(2)` | Pins automatic gossip to two facts, the authored value. |

## 2. Find the value to change

| Desired change | Source of truth |
|---|---|
| Global rates, durations, rewards, prices, recovery, boss asks, policy thresholds | Complete profile controls in [calibration/baseline.json](../calibration/baseline.json); Rust owns the schema |
| HP, XP, party rewards, fatigue, recovery, episode durations, service fees, skill gains | [tuning.kdl](../content/rules/world/tuning.kdl), scalar fields and the `xp-danger` and `party-xp` tables |
| Risk tolerance, uncertainty, utility shapes and other nonlinear responses | [tuning.kdl](../content/rules/world/tuning.kdl), named `curve` declarations |
| Career and plan inertia, review thresholds, confidence, raid notice and grace, what an accepted obligation is worth (`obligation-base`, which also holds a mustered raid together), how long a boss keeps its wounds (`boss-reset-minutes`), stall days, social thresholds, significance bonuses | [tuning.kdl](../content/rules/world/tuning.kdl), scalar fields |
| Influence of an input on career, method or offer choice | [considerations.kdl](../content/rules/world/considerations.kdl): input, curve and weight |
| Career goal priorities and preferred skills | [careers.kdl](../content/rules/world/careers.kdl) |
| Goal completion and abandonment; plan gates, steps and minimum protection | [goals.kdl](../content/rules/world/goals.kdl), [methods.kdl](../content/rules/world/methods.kdl) |
| Population size, starting money, items and friends, trait distributions, names | [population.kdl](../content/rules/world/population.kdl); the named cast in `content/cast/` |
| Traits and event-driven drift | [traits.kdl](../content/rules/world/traits.kdl), [drift.kdl](../content/rules/world/drift.kdl) |
| Locations, route minutes, inn prices, hunting pools and refill, tavern schedules, encounter tables | `content/floors/<n>/world.kdl` |
| Monster level, col and material drops | `content/floors/<n>/bestiary/` (`monster` in each file's `world` block) |
| Equipment, consumables, prices, vendor stock and upgrade recipes | `content/floors/<n>/items.kdl` and the floor's vendors |
| Quest requirements and rewards | `content/floors/<n>/quests.kdl` |
| Floor boss phase thresholds, sentinel, reward, recommended power and raid asks (`raid-min-level`, `raid-min-size`) | `content/floors/<n>/boss.kdl`, `world` block; field bosses in `field-boss.kdl` |
| How any fight goes: weapons, armor, techniques, bodies, doctrines, wounds | the battle declarations, tuned with `battlelab sweep` and judged with a world batch ([BATTLE.md](BATTLE.md)) |
| How a person becomes a combatant (fatigue to stamina, wear, mending, stress) and which fights are kept | [bridge.kdl](../content/rules/battle/bridge.kdl) |
| A boss's body, phases, gauges and sentinels | `content/floors/<n>/boss.kdl`, `battle` block; measured by the prepared-party scenarios in [boss-party-budget.kdl](../tests/battle/scenarios/boss-party-budget.kdl) and [boss.kdl](../tests/battle/scenarios/boss.kdl) |
| Nerve thresholds, crossing odds, break table, relief and strain gain | [nerve.kdl](../content/rules/world/nerve.kdl) (`nerve`, `nerve-entry`); strain cause amounts in [leisure.kdl](../content/rules/world/leisure.kdl); light fuel in the floor's tools |
| Fact news, secrecy, price, confidence floor, retention and decay | [facts.kdl](../content/rules/world/facts.kdl) |
| Relationship changes and commitment parameters | [social.kdl](../content/rules/world/social.kdl) |
| Offer and observe matching, terms, windows, cooldowns, recognition weight | [storylets.kdl](../content/rules/world/storylets.kdl) |
| Event significance | [chronicle.kdl](../content/rules/world/chronicle.kdl); the words are in `content/rules/telling/` and change no fingerprint |
| Verb duration bounds and declared learning and resolver behavior | [verbs.kdl](../content/rules/world/verbs.kdl) |
| Craft practice, training ceilings and stations | [crafting.kdl](../content/rules/world/crafting.kdl) |
| Brewing: cups to a cask, a brewhouse's cask hire, how often a batch goes wrong (bad cask, soured, stuck ferment) and how long a drink that does not age keeps | [brewing.kdl](../content/rules/world/brewing.kdl); what a town's cellars do to a kind of drink is a `cellar` beside its `town` in the floor's `town.kdl` |

A curve changes how an input behaves across its range; a consideration weight changes
how strongly that input competes with others. Career goal weights set priorities, while
method and offer gates decide admissibility: no weight overcomes a failed gate.
Entity-local prices and rewards belong with that entity, so a shared scalar never
silently replaces a specific price.

**Fights are not tuned in the world pack.** It holds no attack, defense or hit points
for a creature, and none for a boss phase beyond its `hp`, which sets where phases begin
and how much of the lord is left between attempts. A monster's `level` is read: it sets
encounter danger, the XP a win pays and the danger agents believe a zone has.

### Units and constraints

Probabilities, confidence, traits and most fractional multipliers use permille. Utility
contributions are signed integer scores, not probabilities. Curve points take the
input's unit: col for a wallet or price, minutes for travel, signed levels for a level
gap, permille for relevance. Time fields are simulation minutes unless named per hour or
per day; tavern sessions are minutes of the day; `hunt-fatigue` is the hourly hunting
cost. The `xp-danger` table gives a permille share of the fixed `encounter-xp` award and
`party-xp` another permille multiplier; `xp-first-level` and `xp-growth` set the
independently growing level cost.

Cardinal rejects invalid references, curve shapes and inconsistent content
([content-cardinal.md](content-cardinal.md) §6). A positive `hunt-fatigue` must permit
one full hour within both `emergency-fatigue` and `fatigue-penalty-at`, the planning
limit of a safe hunt. Gossip worth and stake curves must start at zero with
nonnegative, nondecreasing bonuses. Do not bypass validation or add silent defaults to
make a change fit.

These shared formulas read required `u16` fields of `tuning.kdl`, not embedded literals;
a source that omits one fails compilation:

| Behavior | Authored fields |
|---|---|
| Player upgrade chance | `player-upgrade-success-base` plus Smithing proficiency divided by `player-upgrade-skill-divisor` |
| Successful Smithing gain | `smithing-success-gain-multiplier` |
| Conflicting belief confidence penalty | `conflicting-evidence-divisor` |
| Misinformation trust penalty | `misinformation-trust-divisor` |
| Extra danger from encounter group size | `encounter-group-danger-after`, `encounter-group-danger-cap` |

Authored belief and relationship budgets affect balance and memory. Rust representation
bounds, turn limits, role and cast limits, RNG tags, ID widths and format versions are
contracts: changing one needs code and contract review, not a balance edit. Developer
settings (Makefile, `Cargo.toml`, `rust-toolchain.toml`) do not rebalance simulated lives.

## 3. Runs and sample sizes

**The exercise profile** ([`experiments/exercise-profile.kdl`](../experiments/exercise-profile.kdl))
is the run feature work is shown on: the pack's default 200 people, three floors, seeds
1, 2 and 42, a 180-day cap (60 for `make probe`), the overlay
[`experiments/exercise.kdl`](../experiments/exercise.kdl), the counter table
[`experiments/exercise-counters.kdl`](../experiments/exercise-counters.kdl) and the
performance budget of [PERF.md](PERF.md). `make run`, `make probe` and `make exercise`
use it, and the history page's footer names it. Intended numbers stay in the content
tree; eased numbers live only in the overlay, each line saying what it eases. A line is
added only when a mechanism did not happen in two of three seeds at its intended number,
never to make a result look good. The overlay currently raises both stall limits to 180
days, so a run ends when its last floor falls or at the cap, and eases courtship
thresholds so relationships form inside a short run.

**A feature's gate** is three things: focused checks pass; `make exercise` shows the
feature happening (each `counter` row positive in at least two of the three seeds, one
for a row marked `rare=#true`; `seen` rows are printed and decide nothing; past a budget
stop line the command fails); and the owner reads one history (`make run SEED=1`) in
which the new part says what happened in words a reader follows. Clear rates, windows,
ten-seed batches and biography reviews are not part of it. `make ci` remains the gate
every change must pass.

**A balance judgment** uses the shipped pack without an easing overlay; a profile or
overlay run is a labeled diagnostic variant. `worldlab health` labels a run canonical
when it has 1,000 players, floors 1–3, a cap of 7, 14, 30 or 180 days and no profile:
the configuration the markers are written for. The current qualification stages and
their populations are in [ROADMAP.md](ROADMAP.md).

- Three seeds smoke-test a change and judge nothing. Eight paired seeds screen a
  candidate. Twenty seeds judge a gate (eighteen clears for 90%, fifteen for 75%), with
  the completion-proportion interval and its method beside the markers.
- Freeze the binary, content, starting conditions, seeds and options for a comparison,
  and use fresh output directories. A mechanics fix is compared against its archived
  baseline and corrected binaries.
- Confirm a frozen candidate on fresh seeds, so selection on favorable seeds does not
  pass for reliability.
- A completion fraction uses the requested seed set: stalls and all-dead runs are
  unsuccessful clears, and a missing or invalid run makes the evaluation incomplete.
  Never drop a run to improve a denominator; keep execution failures apart from valid
  runs that did not clear.
- Report completion probability by day, clear-time quantiles among successful runs, and
  time to clear with uncleared runs censored, not zeroed. Read floor intervals within
  each seed; subtracting two batch medians does not measure time on a floor.
- The early rank target (about 2% of the initial population at rank II or above at the
  Floor 1 clear, rank V effectively absent) counts each player once at the recorded
  clear; also show shares among survivors, among practitioners and of everyone who ever
  qualified, so deaths cannot hide advancement. A seed without that
  clear has no clear-time rank reading. Rank and item quality are reported separately.
- Deaths, injury burden, provisioning, skill progression and coherent histories
  constrain a candidate alongside completion. No composite score may hide a guardrail
  failure.

Record the class of each adopted change, because they are judged differently: a
mechanical fix (a defect with a failing regression), a pacing change, a difficulty
change, or a knowledge or coordination change.

## 4. Find the first failed transition

```sh
cargo build --profile iteration -p a2-worldlab
target/iteration/worldlab batch --players 1000 --floors 3 --seeds 1,2,42 --day-cap 30 -o batches/probe
target/iteration/worldlab health batches/probe
target/iteration/worldlab stuck batches/probe/s1 --at 7
target/iteration/worldlab weekly batches/probe/s1
```

`health` prints the markers, clear coverage, ranks at clears, casualties, raid
shortfalls, subsystem delivery, and mechanical failures beside behavioral review
candidates with actor, time and fight evidence. Mechanical anomalies (invariant
violations, impossible or overlapping episode chronology, trace records outside an
actor's lifetime, negative skill gains) invalidate the affected run and are fixed before
balancing, as are the soundness markers and a failed replay in `batch`'s evaluation.
Behavioral ones (early rank V, very high instantaneous learning, repeated rejected
actions, sustained idle waiting, sustained farming of creatures that cannot hurt the
farmer) are investigation candidates, not bugs.

Read the floor's chain in order: discovery and preparation, calls, signups, arrival,
muster, room, attempt, win. The first link that fails is the one to repair; a later
link's numbers mean little until it holds. Follow the time window into `bio`,
`chronicle`, `why`, `player --at` and `trace` ([INSTRUMENTATION.md](INSTRUMENTATION.md)).

A subsystem earns its place by an observable contribution to another part of the world.
Ratios name their numerator, denominator, window and coverage. Keep apart zero
participation, activity with no output, output nobody used, and use that was not
recorded; do not invent a money value for social benefit, and do not count one fish, the
meal it went into and that meal's benefit as three independent gains.

## 5. Run experiments

Ablate a subsystem to locate an effect (`worldlab ablate --only eating,leisure,...`;
the subsystems are eating, leisure, medicine, shelf, styles, cast and gossip). Sweep a
single authored number to isolate a knob:

```sh
target/iteration/worldlab sweep 'boss["Illfang the Kobold Lord"].raid-min-size.arg[0]=2..2' --seeds 1,2,42 -o batches/roster-two
```

A selector is `declaration["name"].property.arg[i]` (or `.prop[...]`, or
`declaration.property.arg[i]` for an unnamed block such as `tuning`); argument zero may
be shortened to its field path or final field name when unambiguous. Every active world
declaration under `rules/` and every boss declaration can be swept. Invalid values are
reported, never clamped, and the baseline runs unchanged beside the variants.

`worldlab matrix PLAN.json` runs several candidates against one shared baseline per seed,
with `jobs` bounding the workers. A plan names `output`, `seeds` and `variants` (each a
`name` with `overlays`, `disable` (subsystems to ablate) and at most one scalar `changes`
entry; combine scalars through an authored overlay), and may set `players` (200), `floors` (3), `day_cap` (180),
`jobs` (1) and the content directories. [`experiments/tuning-campaign.json`](../experiments/tuning-campaign.json)
is an example. Results collect in plan order with per-seed status, paired effects and
per-variant `health.json`; failures stay failures. An existing output directory is
rejected.

Only sweep a number the gate in question actually reads. A no-effect result outside an
exercised gate does not show a knob inert: on a world stalled by undiscovered routes, a
smaller raid roster moves the muster rate and leaves the floor uncleared. To test two
changes together, compare baseline, A, B and A+B on the same seeds. Concurrent timings
include contention and are never performance evidence.

## 6. Compare and verify

```sh
target/iteration/worldlab compare batches/base batches/candidate
```

`compare` reports paired effects: medians of within-seed differences with deterministic
bootstrap intervals, over the seeds valid on both sides. Clear-day comparisons omit
seeds that did not clear on either side, so always show failed clears beside them.
Report clear counts and floor durations with deaths, ranks, subsystem benefits, time
costs and anomalies. An ablation changes a whole subsystem; follow a useful result with
a focused experiment. When a change touches combat, rerun the implicated battle
scenarios, then judge the world. Keep correctness, balance, performance and qualitative
review as separate evidence, and store the candidate, its identities, results and
remaining uncertainty together. Retain emergence and biography checks
([experiments/README.md](../experiments/README.md)): passing correctness checks does not
establish balance.

## Open

- Allowable clear-time tails and the tolerance around the early rank target are not
  agreed, so neither is an automatic acceptance gate.
- `matrix` has no verified resume and no memory budget.
- Health reports do not yet navigate from a changed aggregate or an anomaly to the
  contributing seeds, time windows, people and decisions, offer bookmarks (floor
  opening, first qualified person, first room found, first call and muster, failed
  attempts, sustained shortages), or compare fixed days across variants.
- Subsystem reports do not yet give delivered benefit per invested hour, opportunity
  cost or dependencies for every subsystem.
