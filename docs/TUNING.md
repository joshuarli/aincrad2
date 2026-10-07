# Tuning and outcome inspection

Current combat and crafting changes, measured evidence and outstanding validation
are recorded in [BALANCE.md](BALANCE.md). The generated catalogue below predates
those changes and must not be read as the current pack's defaults.

Start with [tuning.kdl](../content/rules/world/tuning.kdl) for shared simulation
parameters and named balance curves. This guide is the central index for the
remaining settings: each value is authored once, either there or on the entity
it describes. The generated inventory records values from a frozen pack; authored content remains
the source of truth. It does not claim that every Rust constant is a balance knob.

## Nerve settings

[Nerve tuning](tuning/nerve.md) indexes the new authored tables and their runtime
readers. These settings are unmeasured; the frozen generated inventory below has
not been regenerated or relabeled as current evidence.

## Generated inventory and measured effects

The [complete inventory](tuning/README.md) enumerates **2,446 authored numbers**
across 42 categories, including all 92 scalar/table cells in `tuning`, 64 boss-local
numbers, aliases, integer properties and numeric keys. Each entry gives its value,
authored source, compiled destination, native reader evidence and compiler outcomes.
Use the [shared tuning table](tuning/tuning.md), [boss table](tuning/boss.md),
[TSV](tuning/catalogue.tsv) or [JSON](tuning/catalogue.json).

The scope is every active world declaration under `rules/` plus every active world
boss declaration. It includes shared medicine, crafting, fighting, fare, population,
career and curve coefficients. Other floor-local items, monsters, locations and
battle-local coefficients are outside this inventory. It is a broad set of possible
influences, not a proven call graph from every number to a fallen boss.

Compiler proofs changed one numeric token at a time in frozen copies. Integer
perturbations use ten per cent of the magnitude, rounded down, with at least a
one-point change; zero is tried as one. Both invalid directions remain in the table.
A `source-edit` result retains an exact compiled source variant when an overlay would
append a keyed row or change additional fields. Five interior XP threshold keys have
no valid adjacent integer perturbation because they would duplicate another key;
their failed probes are listed rather than skipped.

Static readers are type-level evidence. A typed access shows what a function reads,
not that a particular authored entity reaches it in a run. Ambiguous matches stay
uncertain; no discovered reader is not proof of runtime unreachability. An unsupported
compiler perturbation with no serialized change is different from a measured zero
world effect. **Only one scalar has paired world measurements here; the other 2,445
numbers are unmeasured.** This inventory does not rank their sensitivity or establish
that any number will make a floor clear.

The measured scalar is `boss["Bullbous Bow"].raid-min-size.arg[0]`: the experimental
ask changed from three people to two. Seeds 1, 2 and 42 used the shipped 200-player,
three-floor pack and a 200-day cap. Both whole and changed runs passed invariants.
Intervals below are deterministic paired bootstrap intervals; changes are medians of
within-seed differences, not differences between the two batch medians.

| Number and experimental change | Funnel rate | Paired change, permille | 95% interval |
|---|---|---:|---|
| Bullbous Bow raid minimum, 3 → 2 | Muster checks passing / muster checks attempted | +92 | [69, 100] |
| Same | Formed raids / called raids | +67 | [56, 74] |
| Same | Signups accepted / signup attempts | +21 | [3, 80] |

Formed/called rates by seed were 50/29/6 → 106/96/80 permille. Calls rose from
99/168/148 to 150/218/198; formed raids rose from 5/5/1 to 16/21/16. Seed 1 reached
and defeated this field boss once; the other two did not fight it. No run cleared
floor 2. Deaths changed by +8 [−6, 9], which is inconclusive. The experiment also
reduced the aggregate commitment-due pass rate by 63 [9, 72] permille. A local gate
adjustment can move other behavior; this is evidence about roster formation, not a
recommendation to weaken raid asks. Authored content remains at three.

The separate eating ablation increased this boss's arrival pass rate by +45 [13, 68]
permille, while formed/called changed by −13 [−15, 45], an inconclusive movement.
Deaths increased by +12 [2, 17]; first-floor clear day changed by −2 [−4, 6], also
inconclusive. This subsystem result is not assigned as an effect of every food number.
The complete [scalar experiment](tuning/boss-minimum-experiment.json) and
[eating ablation](tuning/eating-experiment.json) preserve all paired figures,
code/content identities and pilot sensitivity estimates.

Three pairs exposed this large roster effect. They do not establish the seed count
needed for a tenth's change across all rates or final outcomes. The recorded pilot
estimates use interval width and square-root scaling assumptions: the formation
rate's estimate is three pairs for a 100-permille change; the deaths estimate is
12 pairs for its seven-death target. The scalar's unchanged clear-day interval had
zero width and reports noise as unmeasured, not as perfect power. Re-estimate on a
larger pilot before treating these as a sampling budget.

## Diagnose before sweeping

Start with saved evidence, then perturb the relevant gate:

```sh
target/iteration/worldlab stuck RUN
target/iteration/worldlab weekly RUN
target/iteration/worldlab ablate --only eating --seeds 1,2,42 --players 200 --day-cap 200 -o batches/eating-off
target/iteration/worldlab sweep 'boss["Bullbous Bow"].raid-min-size.arg[0]=2..2' --seeds 1,2,42 --players 200 --day-cap 200 -o batches/raid-minimum
```

`stuck` reads the saved state, gate tallies and last call. `--at DAY` requires an exact
saved snapshot and never substitutes replayed or earlier state. `weekly` shows when
level, purses, health, housing, trade output or another line stalled. Compare those
facts with biographies and the week's money/item flows before interpreting a ratio.
A field boss can block a room even when a raid does muster.

### Floor 1 and 2 feedback loop

Keep the population, floor cap, profile, day cap and seeds explicit. A successful
run with no invariant errors does not establish that either floor can clear.
Start with a small repeatable campaign:

```sh
cargo build --profile iteration -p a2-worldlab
target/iteration/worldlab batch --profile exercise --players 200 --floors 2 --seeds 1,2,42 --day-cap 60 -o batches/frontier-baseline
target/iteration/worldlab stuck batches/frontier-baseline/s1
target/iteration/worldlab weekly batches/frontier-baseline/s1
```

Read the first missing transition: desired boss, call candidate, announcement,
signup, arrival, muster, room, attempt and win. Inspect both the frontier boss's
gates and the campaign-wide boss gates: binding can refuse before a boss identity
is recorded. Missing denominators mean the gate was not evaluated. They do not
mean the gate passed. Check readiness and subjective route knowledge alongside
those counts; increasing a preference cannot repair an inaccessible target.

When a floor cap removes floor definitions, progression must exclude bosses on
the removed floors even though their dense content definitions remain in the
pack. Otherwise their places acquire floor number zero and sort ahead of the
first built floor. A regression checks both one- and two-floor runs before any
combat calibration is interpreted.

Change one cause, repeat the same three seeds into a new output directory, and
use `worldlab compare` plus `stuck` to check whether the intended transition
improved. Content experiments use the same binary. A mechanics fix uses the
archived baseline binary and the corrected binary, with identical content and
run options; record both code identities. Advance to isolated battle scenarios
only when actual attempts expose a combat bottleneck, then repeat the world
campaign after selecting the battle change.

For reliability, freeze the candidate and run ten seeds to 365 days with the
same explicit population, floor cap and profile. Report the number clearing each
floor, each floor's clear days, terminal reasons, deaths and invariant failures.
Keep stalls and missing Floor 2 clear days in the report. The three-seed probe is
diagnosis; it is not evidence of reliable clearing. Run the same seeds again for
a paired comparison when deciding between candidates.

Independent hypotheses can run concurrently. For example, compare eating and
leisure ablations with a raid-size sweep, all against the same campaign settings:

```sh
target/iteration/worldlab ablate --only eating --profile exercise --players 200 --floors 2 --seeds 1,2,42 --day-cap 60 -o batches/frontier-eating > batches/frontier-eating.log 2>&1 &
experiment_eating_pid=$!
target/iteration/worldlab ablate --only leisure --profile exercise --players 200 --floors 2 --seeds 1,2,42 --day-cap 60 -o batches/frontier-leisure > batches/frontier-leisure.log 2>&1 &
experiment_leisure_pid=$!
target/iteration/worldlab sweep 'boss["Bullbous Bow"].raid-min-size.arg[0]=2..2' --profile exercise --players 200 --floors 2 --seeds 1,2,42 --day-cap 60 -o batches/frontier-size > batches/frontier-size.log 2>&1 &
experiment_size_pid=$!
experiment_status=0
for experiment_pid in "$experiment_eating_pid" "$experiment_leisure_pid" "$experiment_size_pid"; do
    wait "$experiment_pid" || experiment_status=1
done
test "$experiment_status" -eq 0
```

Create the log parent directory first and choose new output names for every
matrix. Freeze the binary and source tree while the matrix runs. Each command
preserves its own baseline, variants and `experiment.json`; compare funnel
effects and their uncertainty before selecting a candidate. Concurrent timings
include resource contention and are not performance evidence. A run failure is
a failed experiment, never a zero clear rate. These independent perturbations
identify candidate causes; test combinations separately if interactions matter.

#### Current three-seed floor probe

The [recorded probe](tuning/frontier-probe-2026-10-07.json) uses the explicit
200-player, two-floor, 60-day exercise settings above after the floor-cap and
repeated-signup fixes. All four independent experiment processes reproduced
identical baseline final hashes for each seed.

| Candidate | Floor 1 clears | Clear days by seed 1 / 2 / 42 | Floor 2 clears | Paired median change in deaths by day 60 |
|---|---|---|---|---|
| Corrected baseline | 1/3 | — / 53 / — | 0/3 | — |
| Eating disabled | 2/3 | — / 50 / 45 | 0/3 | +5 |
| Leisure disabled | 3/3 | 24 / 24 / 36 | 0/3 | +22 |
| Bullbous Bow minimum size 3 → 2 | 1/3 | — / 53 / — | 0/3 | 0 |
| Illfang minimum size 3 → 2 | 3/3 | 53 / 51 / 50 | 0/3 | +1 |

The original capped-run baseline made no calls in any seed. The corrected
baseline makes 49, 29 and 47 calls; its musters number 1, 5 and 4. Most rejected
musters lack signers. In seed 2, twelve people reach Floor 2 by day 60, seven
meet the field boss's level ask, and none of those seven knows a usable route to
it. Floor 2 raid-size changes therefore do not repair its preceding discovery
and call gates in this probe.

These perturbations identify preparation, recruitment and later-floor discovery
as candidates for closer inspection. The leisure ablation changes an entire
subsystem; it does not isolate leisure scheduling from its modifiers. Its extra
deaths are counted through day 60, including time after a clear. A clear-day
comparison has only one paired observation when the baseline clears just one
seed, even when the variant clears all three. Keep the per-seed outcomes rather
than interpreting the paired median alone. No perturbation here has been adopted
or establishes reliable clearing of both floors.

A sweep accepts `NAME=A..B[:STEP]` with signed integers. A unique scalar has a generated
shorthand such as `raid-notice-minutes`; repeated entity names require the full selector,
and vector cells require selectors such as `tuning.party-xp.arg[5]`. An ambiguous
`raid-min-size` fails rather than choosing a boss. Explicit zero or wrongly directed
steps fail. Baseline overlays are frozen and preserved; an overlay masking the
selected scalar is an explicit unsupported point.

`experiment.json` reports funnel rates before final outcomes. Invalid values and
unsupported targets remain explicit point results. IO/setup failures abort the
experiment; they are not reported as invalid numbers. Paired comparisons preserve
missing rates when no denominator exists. New experiments need new output directories.
See [worldlab](worldlab.md) for flags and saved-run compatibility, and the
[inventory's regeneration instructions](tuning/README.md#provenance-and-regeneration)
for compiler/source identity checks and the documented legacy proof review.

## Find the value to change

| Desired change | Source of truth |
|---|---|
| HP, XP, party rewards, fatigue, recovery, episode durations, service fees, proficiency gains | [tuning.kdl](../content/rules/world/tuning.kdl), shared scalar fields and XP tables |
| Risk tolerance, uncertainty, utility shapes, gossip worth/stake and other nonlinear response curves | [tuning.kdl](../content/rules/world/tuning.kdl), named `curve` declarations |
| Career/plan inertia, review thresholds, confidence, drift, how far ahead a raid is called (`raid-notice-minutes`), what an accepted obligation is worth (`obligation-base`, which also holds a mustered raid together), how long a boss keeps its wounds (`boss-reset-minutes`), social thresholds and global significance bonuses | [tuning.kdl](../content/rules/world/tuning.kdl), shared scalar fields |
| Influence of an input on career, method or offer choice | [considerations.kdl](../content/rules/world/considerations.kdl), input, curve reference and weight |
| Career goal priorities and preferred skills | [careers.kdl](../content/rules/world/careers.kdl) |
| Goal completion, abandonment and available plans; plan gates, steps and minimum protection | [goals.kdl](../content/rules/world/goals.kdl), [methods.kdl](../content/rules/world/methods.kdl) |
| Population, starting money/items/friends, trait distributions and names | [population.kdl](../content/rules/world/population.kdl) |
| Traits and event-driven drift | [traits.kdl](../content/rules/world/traits.kdl) |
| Locations, route time/risk, inn prices, hunting capacity, respawn, tavern schedules and encounter tables | [world.kdl](../content/floors/1/world.kdl) |
| Monster level, col and material drops | [bestiary](../content/floors/1/bestiary/) (`monster` in each file's `world` block) |
| Equipment, consumables, item prices, vendor stock/quotes and upgrade recipes | [items.kdl](../content/floors/1/items.kdl) and [world.kdl](../content/floors/1/world.kdl) (vendors) |
| Quest requirements and rewards | [quests.kdl](../content/floors/1/quests.kdl) |
| Boss phase thresholds, pattern names, sentinel, reward, recommended power and raid asks (`raid-min-level`, `raid-min-size`) (the world's side) | [boss.kdl](../content/floors/1/boss.kdl), `world` block |
| How any fight goes: weapons, armor, techniques, creatures' bodies and doctrines, wounds, the rules of reading a blow | [content](../content), tuned with `battlelab sweep` and judged with a world batch ([BATTLE.md](BATTLE.md)) |
| How a person becomes a combatant (fatigue to stamina, wear, mending, stress) and which fights are kept | [bridge.kdl](../content/rules/battle/bridge.kdl) |
| What the boss is and does in each phase: body, tail, techniques, gauge `scale`, phase doctrines and statuses, sentinels per raider, part drops | [boss.kdl](../content/floors/1/boss.kdl), `battle` block; measured by the `boss-floor1` scenarios ([boss.kdl](../tests/battle/scenarios/boss.kdl)) |
| Fact news/secrecy/price, confidence floor, retention cap and daily decay | [facts.kdl](../content/rules/world/facts.kdl) |
| Relationship changes and commitment-specific parameters | [social.kdl](../content/rules/world/social.kdl) |
| Offer/observe matching, price/quantity terms, windows, cooldown and recognition weight | [storylets.kdl](../content/rules/world/storylets.kdl) |
| Event importance and narrative text | [chronicle.kdl](../content/rules/world/chronicle.kdl) |
| Verb duration bounds and declared learning/resolver behavior | [verbs.kdl](../content/rules/world/verbs.kdl) |

A curve changes how an input behaves across its range; a consideration weight
changes how strongly that input competes with others. Career goal weights set
priorities, while method/offer gates determine admissibility. Increasing a
weight cannot overcome a failed gate. Entity-local prices and rewards belong
with that entity so a shared scalar never silently replaces a specific price.

**Fights are not tuned here.** The world pack has no attack, defense or hit points
for a creature and none for a boss phase beyond its `hp` (which sets where phases
begin and how much of the lord is left between attempts). A monster's `level` is
read: it sets encounter danger, the XP a win pays and the danger agents believe a
zone has. To change how a fight goes, change the battle pack.

The current MVP authors `gossip-facts` as zero, disabling automatic tavern gossip
and unsolicited ShareFacts opportunities. Keep explicit Tell, information
exchanges, guides and perception available. Gossip curves describe retained
optional behavior; tuning them while gossip is disabled does not enable it.

## Units and constraints

Probabilities, confidence, traits and most fractional multipliers use permille:
1,000 represents a whole. Multipliers may exceed that where the typed field
allows it. Utility contributions use signed integer scores; they are not
probabilities. Curve points inherit the input's unit: a wallet/price input is
col, a travel input is minutes, a level gap is signed levels, and relevance is
permille. Check the named input and its curve together before moving points.

Time fields use simulation minutes unless named per-hour or per-day. Tavern
sessions are minutes of the simulated day. Fatigue is a bounded integer;
`hunt-fatigue` is the hourly hunting cost. HP, XP, col and item
quantities use their own integer units. The XP danger table gives a permille share of `xp-per-level`;
the party-size table gives another reward multiplier in permille. At the
authored level cost of 1,000, the share and resulting solo XP happen to be
numerically equal; changing the level cost changes those XP rewards. Fact decay is a confidence change per day.

Cardinal rejects invalid references, curve shapes and inconsistent content
(the checks are listed in [content-cardinal.md](content-cardinal.md) §6).
A positive hourly hunt-fatigue cost must be no greater than the smaller of
`emergency-fatigue` and `fatigue-penalty-at`, allowing at least one hour from
full recovery; `fatigue-penalty-at` is the planning limit of a safe hunt. When
gossip is enabled, its worth/stake curves must start at zero with
nonnegative, nondecreasing bonuses.
Do not bypass validation or add silent defaults to make a tuning change fit.

## Current difficulty calibration

Fights are resolved from the battle pack. The current floor bosses ask for three
raiders and minimum levels 8, 13 and 17 respectively, in their own world declarations.
Field bosses have their own asks; use the generated boss table rather than copying a
floor boss's requirement onto every encounter. Isolated battle fixtures exercise
fighting conditions separately from the world's admission and muster gates.

Run `battlelab check --only boss-clears` for the current battle calibration and judge
it alongside a paired world batch. [floor1.md §12](floor1.md#12-population-and-calibration-targets)
lists the whole-world targets. Diagnostic survivorship and a successful roster
experiment do not establish clear-rate or acceptance success.

## Compare histories, not one lucky run

1. State the behavior you expect to change and choose a small content change.
   Use an overlay ([experiments](../experiments/README.md)) so baseline content stays
   intact; shared scalar changes can use separate copied content directories. Fights
   belong to the battle pack, so a world overlay does not change how one goes (see
   above). Keep the same
   binary, population, day cap and seed list for the paired runs.
2. Run `make probe` for quick feedback. It is a three-seed, 60-day diagnostic
   using the iteration profile, not full acceptance or a release speed result.
3. Compare ten identical seeds. For an existing overlay experiment:

   ```sh
   cargo build --profile iteration -p a2-worldlab
   target/iteration/worldlab batch --seeds 1..10 --day-cap 365 -o batches/tuning-base
   target/iteration/worldlab batch --seeds 1..10 --day-cap 365 --overlay experiments/cautious-frontier.kdl -o batches/tuning-variant
   target/iteration/worldlab compare batches/tuning-base batches/tuning-variant
   ```

   `worldlab batch --help` lists the options. Use a new `-o` directory each time.
   Inspect invariant failures before interpreting the comparison. `compare` reports
   each batch's median, the paired median effect and a deterministic 95% bootstrap
   interval; a missing metric stays missing. Read biographies, storylet evidence and
   ending outcomes alongside the aggregates.
4. Freeze the chosen content before final verification. Run `make ci` (lints, tests,
   determinism and the battle suites), the release performance and memory
   evaluation ([PERF.md](PERF.md)) and the required emergence and biography checks
   (`experiments/README.md`: `acceptance.py` over a release batch). Scripted external
   input replay verifies the controller boundary; paid model trials are optional.
   Determinism checks compare runs with each other and store no hashes, so
   intentional behavior changes need no acknowledgement step. Passing them does
   not establish that the new behavior is good or that acceptance passed.

Pack fingerprints identify the exact compiled content and overlays. Keep the
run artifacts and matching binary/content identity when comparing or replaying;
editing content does not make old snapshots compatible with the new pack.
Content IDs are dense indexes within the fingerprinted pack. Delete unused
definitions and rebuild the locks; changed packs may renumber IDs and cannot
load snapshots made with an earlier fingerprint.

## Shared balance coefficients

These formulas read required typed fields in
[tuning.kdl](../content/rules/world/tuning.kdl), not embedded balance literals:

| Behavior | Authored fields |
|---|---|
| Player upgrade multiplier | `player-upgrade-success-base` plus Smithing proficiency divided by `player-upgrade-skill-divisor` |
| Successful Smithing gain | `smithing-success-gain-multiplier` |
| Conflicting belief confidence penalty | `conflicting-evidence-divisor` |
| Misinformation trust penalty | `misinformation-trust-divisor` |
| Extra danger from encounter group size | `encounter-group-danger-after`, `encounter-group-danger-cap` |

All seven fields use `u16`. The three divisors must be positive; the others may be
zero. The success base is permille; the group fields count monsters and added
levels. Existing probability and gain clamps still apply. A source that omits a
required field fails compilation and receives no hidden default. Not every
remaining engine literal is a balance setting.

## Limits and developer settings

Authored belief/relationship budgets affect balance and memory, but Rust
representation bounds, turn limits, role/cast limits, RNG tags, ID widths and
protocol/pack/save versions are contracts: changing them needs code and contract
review, not a balance tweak. A remaining Rust literal may need a focused code
change rather than an invented override.

Developer settings ([Makefile](../Makefile), [Cargo.toml](../Cargo.toml),
[rust-toolchain.toml](../rust-toolchain.toml)) do not rebalance simulated lives.
Overflow checks, integer-only simulation, deterministic ordering and shared
controller rules remain invariants throughout tuning.
