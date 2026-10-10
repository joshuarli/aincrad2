# Tuning

How to find a balance problem, change its cause and judge the result. Commands live in
`crates/cardinal` (`a2-cardinal calibration`, `a2-cardinal release`) and `crates/worldlab`
(`batch`, `health`, `stuck`, `weekly`, `ablate`, `sweep`, `matrix`, `compare`); central
controls are in `crates/base/src/calibration.rs` and `calibration/`, authored numbers in
`content/`. Current settings and why are in
[BALANCE.md](BALANCE.md); what a working world looks like, as numbers, is in
[BALANCE-MARKERS.md](BALANCE-MARKERS.md); command syntax and artifact formats in
[worldlab.md](worldlab.md); tracing a stalled world in [INSTRUMENTATION.md](INSTRUMENTATION.md).

## 1. Central calibration

Application-wide balance controls are the Rust-owned `CALIBRATION` in
[`crates/base/src/calibration.rs`](../crates/base/src/calibration.rs), carried by complete
[`CalibrationProfile`](../crates/base/src/calibration/profile.rs) inputs;
[`calibration/baseline.json`](../calibration/baseline.json) exports it unchanged. Individual
creature, item, location and floor values stay authored in KDL. Cardinal applies the
calibration after authored overlays and stores the effective values in the packs, whose
fingerprints include the calibration identity; decisions and resolvers read only the packs.
A saved pack is never recalibrated on load. Structural IDs, representation limits and
deterministic ordering stay code contracts; invalid bounds, overflows and incompatible world
and battle settings fail compilation or bridge validation.

- **Multipliers** use thousandths: `1000` keeps the authored value, `500` halves it, `2000`
  doubles it. Positive durations round upward and an authored zero stays zero; other
  integer products round down. Exact optional overrides (`tuning: TuningOverrides`) apply
  after multipliers, and `None` keeps the resulting value. Accuracy offsets are signed
  additions.
- **Complete profiles** have `format`, an explicit `parent_digest` (null for a root) and all
  `controls`, every optional override present even when null; missing, duplicate or unknown
  fields fail and no missing field adopts a compiler default.

```sh
a2-cardinal calibration export-default --out calibration/baseline.json
a2-cardinal calibration schema --out calibration/profile.schema.json
a2-cardinal calibration catalogue --out calibration/parameters.json
a2-cardinal calibration validate calibration/baseline.json
a2-cardinal calibration grid calibration/example-grid.json --parent calibration/baseline.json --out candidates
a2-cardinal release build content --calibration calibration/baseline.json --out dist/baseline.a2
a2-cardinal release diff dist/baseline.a2 dist/candidate.a2 --json
```

The schema and parameter catalogue are generated from the Rust contract: field keys, units,
integer ranges, scope, affected packs and a balance, native-policy or structural class
(structural fields are excluded from candidate generation). `release diff` keeps authored
input changes, effective values from all six packs, calibration fields, formats, engine
requirements and producer provenance separate; equal numeric fields never establish
equivalence between engines.

A grid (`GridPlan` in `crates/cardinal/src/calibration.rs`) names the parent profile digest,
one to four distinct axes and at most 64 candidates; the first axis varies slowest. The
axes are the `GridParameter` set: travel pacing, floor-boss vitality and damage, rewards,
treatment time share and guild contribution share. Each proposal becomes a complete
profile; invalid ones keep their bytes, digest, index and error in `candidates.json`.
Candidate generation supplies profiles only: freeze releases before evaluating them
(`worldlab experiment`), use disjoint selection and confirmation seeds, and report every
failed or missing execution. No aggregate score approves a candidate that fails a guardrail
(prepared-party difficulty, mortality, specialist economics, coherent lives).

## 2. Find the value to change

| Desired change | Source of truth |
|---|---|
| Global rates, durations, rewards, prices, recovery, boss asks, policy thresholds | the calibration profile (§1) |
| HP, XP, party rewards, fatigue, recovery, episode durations, service fees, skill gains, review and inertia thresholds, raid notice and grace, `obligation-base` (which also holds a mustered raid together), `boss-reset-minutes`, stall days, social thresholds; risk tolerance, uncertainty and other nonlinear responses | [tuning.kdl](../content/rules/world/tuning.kdl): scalar fields, the `xp-danger` and `party-xp` tables, and named `curve` declarations |
| Influence of an input on career, method or offer choice | [considerations.kdl](../content/rules/world/considerations.kdl): input, curve and weight |
| Career goal priorities and preferred skills; goal completion and abandonment; plan gates, steps and minimum protection | [careers.kdl](../content/rules/world/careers.kdl), [goals.kdl](../content/rules/world/goals.kdl), [methods.kdl](../content/rules/world/methods.kdl) |
| Population size, starting money, items and friends, trait distributions, names; traits and drift | [population.kdl](../content/rules/world/population.kdl), [traits.kdl](../content/rules/world/traits.kdl), [drift.kdl](../content/rules/world/drift.kdl); the named cast in `content/cast/` |
| Locations, route minutes, inn prices, hunting pools and refill, tavern schedules, encounter tables; monster level, col and drops; equipment, prices, vendor stock and recipes; quests | `content/floors/<n>/` (`world.kdl`, `bestiary/` `monster` blocks, `items.kdl` and vendor files, `quests.kdl`) |
| Floor boss phase thresholds, sentinel, reward, recommended power and raid asks (`raid-min-level`, `raid-min-size`) | `content/floors/<n>/boss.kdl`, `world` block; field bosses in `field-boss.kdl` |
| How any fight goes: weapons, armor, techniques, bodies, doctrines, wounds; how a person becomes a combatant | the battle declarations and [bridge.kdl](../content/rules/battle/bridge.kdl), tuned with `battlelab sweep` and judged with a world batch ([BATTLE.md](BATTLE.md)) |
| A boss's body, phases, gauges and sentinels | `content/floors/<n>/boss.kdl`, `battle` block; measured by [boss-party-budget.kdl](../tests/battle/scenarios/boss-party-budget.kdl) and [boss.kdl](../tests/battle/scenarios/boss.kdl) |
| Nerve thresholds, crossing odds, break table, relief and strain gain | [nerve.kdl](../content/rules/world/nerve.kdl); strain cause amounts in [leisure.kdl](../content/rules/world/leisure.kdl); light fuel in the floor's tools |
| Facts, relationships and commitments, offers and observation, event significance, verb durations, crafting and brewing | [facts.kdl](../content/rules/world/facts.kdl), [social.kdl](../content/rules/world/social.kdl), [storylets.kdl](../content/rules/world/storylets.kdl), [chronicle.kdl](../content/rules/world/chronicle.kdl) (words are in `content/rules/telling/` and change no fingerprint), [verbs.kdl](../content/rules/world/verbs.kdl), [crafting.kdl](../content/rules/world/crafting.kdl), [brewing.kdl](../content/rules/world/brewing.kdl) |

A curve changes how an input behaves across its range; a consideration weight changes how
strongly it competes with others. Goal weights set priorities, while method and offer gates
decide admissibility: no weight overcomes a failed gate. Entity-local prices and rewards
belong with that entity, so a shared scalar never silently replaces a specific price.

**Fights are not tuned in the world pack.** It holds no attack, defense or hit points for a
creature, and none for a boss phase beyond its `hp`, which sets where phases begin and how
much of the lord is left between attempts. A monster's `level` is read: it sets encounter
danger, the XP a win pays and the danger agents believe a zone has.

### Units and constraints

Probabilities, confidence, traits and most fractional multipliers use permille; time fields
are simulation minutes unless named per hour or per day. Cardinal rejects invalid references,
curve shapes and inconsistent content ([content-cardinal.md](content-cardinal.md) §6). Do not bypass validation or add silent defaults to make a change
fit. Rust representation bounds, turn limits, role and cast limits, RNG tags, ID widths and
format versions are contracts: changing one needs code and contract review, not a balance
edit.

## 3. Runs and sample sizes

**The exercise profile** ([`experiments/exercise-profile.kdl`](../experiments/exercise-profile.kdl);
used by `make run`, `make probe` and `make exercise`) is the run feature work is shown on:
three floors, seeds 1, 2 and 42, a 180-day cap (60 for `make probe`), the overlay
[`experiments/exercise.kdl`](../experiments/exercise.kdl), the counter table
[`experiments/exercise-counters.kdl`](../experiments/exercise-counters.kdl) and the
performance budget of [PERF.md](PERF.md). Intended numbers stay in the content tree; eased
numbers live only in the overlay, each line saying what it eases, added only when a
mechanism did not happen in two of three seeds at its intended number.

**A feature's gate**: focused checks pass; `make exercise` shows the feature happening (each
`counter` row positive in at least two of three seeds, one for a row marked `rare=#true`;
`seen` rows decide nothing; a measure past its budget stop line fails the command); and the
owner reads one history (`make run SEED=1`) in which the new part reads clearly.

**A balance judgment** uses the shipped pack without an easing overlay; a profile or overlay
run is a labeled diagnostic variant. `worldlab health` labels a run canonical when it has
1,000 players, floors 1 to 3, a cap of 7, 14, 30 or 180 days and no profile: the
configuration the markers are written for. Stages: [ROADMAP.md](ROADMAP.md).

- Three seeds smoke-test a change and judge nothing. Eight paired seeds screen a candidate.
  Twenty fresh seeds judge a gate, with the completion-proportion interval and its method
  beside the markers.
- Freeze the binary, content, starting conditions, seeds and options for a comparison, use
  fresh output directories, and confirm a frozen candidate on fresh seeds so selection on
  favorable seeds does not pass for reliability.
- A completion fraction uses the requested seed set: stalls and all-dead runs are
  unsuccessful clears, and a missing or invalid run makes the evaluation incomplete. Never
  drop a run to improve a denominator; keep execution failures apart from valid runs that
  did not clear.
- Report completion probability by day, clear-time quantiles among successful runs, and time
  to clear with uncleared runs censored, not zeroed. Read floor intervals within each seed;
  subtracting two batch medians does not measure time on a floor.
- The early rank target (about 2% of the initial population at rank II or above at the
  Floor 1 clear, rank V effectively absent) counts each player once at the clear; show
  shares among survivors, practitioners and everyone who ever qualified, so deaths cannot
  hide advancement. A seed without that clear has no reading.
- Deaths, injury burden, provisioning, skill progression and coherent histories constrain a
  candidate alongside completion; no composite score may hide a guardrail failure. Record
  the class of each adopted change (mechanical fix, pacing, difficulty, knowledge or
  coordination): they are judged differently.

## 4. Find the first failed transition

```sh
cargo build --profile iteration -p a2-worldlab
target/iteration/worldlab batch --players 1000 --floors 3 --seeds 1,2,42 --day-cap 30 -o batches/probe
target/iteration/worldlab health batches/probe
target/iteration/worldlab stuck batches/probe/s1 --at 7
target/iteration/worldlab weekly batches/probe/s1
```

`health` prints the markers, clear coverage, ranks at clears, casualties, raid shortfalls,
subsystem delivery, and mechanical failures beside behavioral review candidates. Mechanical anomalies (invariant violations,
impossible episode chronology, trace records outside an actor's lifetime, negative skill
gains) invalidate the affected run and are fixed before balancing, as are the soundness
markers and a failed replay in `batch`'s evaluation. Behavioral ones (early rank V, very
high instantaneous learning, repeated rejected actions, sustained idle waiting, farming of
creatures that cannot hurt the farmer) are investigation candidates, not bugs.

Read the floor's chain in order: discovery and preparation, calls, signups, arrival, muster,
room, attempt, win. The first link that fails is the one to repair; a later link's numbers
mean little until it holds. Follow the time window into `bio`, `chronicle`, `why`,
`player --at` and `trace` ([INSTRUMENTATION.md](INSTRUMENTATION.md)). A subsystem earns its
place by an observable contribution to another part of the world; ratios name numerator,
denominator, window and coverage, and one fish, the meal it went into and that meal's
benefit are not three independent gains.

## 5. Run experiments

Ablate a subsystem to locate an effect (`worldlab ablate --only eating,leisure,...`; the
subsystems are eating, leisure, medicine, shelf, styles, cast and gossip). Sweep a single
authored number to isolate a knob:

```sh
target/iteration/worldlab sweep 'boss["Illfang the Kobold Lord"].raid-min-size.arg[0]=2..2' --seeds 1,2,42 -o batches/roster-two
```

`ablate` and `sweep` require `-o` and a fresh output directory. A selector is
`declaration["name"].property.arg[i]` (or `.prop[...]`; `declaration.property.arg[i]` for an
unnamed block such as `tuning`); argument zero may be shortened to its field path or final
field name when unambiguous. Every active world declaration under `rules/` and every boss
declaration can be swept. Invalid values are reported, never clamped, and the baseline runs
unchanged beside the variants.

`worldlab matrix PLAN.json` runs several candidates against one shared baseline per seed,
with `jobs` workers. A plan names `output`, `seeds` and `variants` (each a
`name` with `overlays`, `disable` (subsystems to ablate) and at most one scalar `changes`
entry; combine scalars through an authored overlay), and may set `players` (200), `floors`
(3), `day_cap` (180), `jobs` (1) and the content directories.
[`experiments/tuning-campaign.json`](../experiments/tuning-campaign.json) is an example.
Results collect in plan order with per-seed status, paired effects and per-variant
`health.json`; failures stay failures.

Only sweep a number the gate in question reads: a no-effect result outside an exercised gate
does not show a knob inert (on a world stalled by undiscovered routes, a smaller raid roster
moves the muster rate and leaves the floor uncleared). To test two changes together, compare
baseline, A, B and A+B on the same seeds.

## 6. Compare and verify

```sh
target/iteration/worldlab compare batches/base batches/candidate
```

`compare` reports paired effects: medians of within-seed differences with deterministic
bootstrap intervals, over the seeds valid on both sides. Clear-day comparisons omit seeds
that did not clear on either side, so always show failed clears beside them. Report clear
counts and floor durations with deaths, ranks, subsystem benefits, time costs and anomalies.
When a change touches combat, rerun the implicated battle scenarios, then judge the world.
Keep correctness, balance, performance and qualitative review as separate evidence;
passing correctness checks does not establish balance
([experiments/README.md](../experiments/README.md)).

## Open

- Allowable clear-time tails and the tolerance around the early rank target are not agreed,
  so neither is an automatic acceptance gate.
- `matrix` has no verified resume or memory budget.
- Health reports do not yet navigate from a changed aggregate or anomaly to the contributing
  seeds, windows, people and decisions, compare fixed days across variants, or give
  delivered benefit per invested hour for every subsystem.
