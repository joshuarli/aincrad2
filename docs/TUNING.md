# Tuning Floor 1

Start with [tuning.kdl](../content/floor1/tuning.kdl) for shared simulation
parameters and named balance curves. This guide is the central index for the
remaining settings: each value is authored once, either there or on the entity
it describes. It does not duplicate default values or claim that every Rust
constant has been moved into content.

## Find the value to change

| Desired change | Source of truth |
|---|---|
| HP, attack/defense scaling, XP, party rewards, combat variance, fatigue, recovery, episode durations, service fees, proficiency gains | [tuning.kdl](../content/floor1/tuning.kdl), shared scalar fields and XP tables |
| Risk tolerance, uncertainty, utility shapes, gossip worth/stake and other nonlinear response curves | [tuning.kdl](../content/floor1/tuning.kdl), named `curve` declarations |
| Career/plan inertia, review thresholds, confidence, drift, raid readiness, social thresholds and global significance bonuses | [tuning.kdl](../content/floor1/tuning.kdl), shared scalar fields |
| Influence of an input on career, method or offer choice | [considerations.kdl](../content/floor1/considerations.kdl), input, curve reference and weight |
| Career goal priorities and preferred skills | [careers.kdl](../content/floor1/careers.kdl) |
| Goal completion, abandonment and available plans; plan gates, steps and minimum protection | [goals.kdl](../content/floor1/goals.kdl), [methods.kdl](../content/floor1/methods.kdl) |
| Population, starting money/items/friends, trait distributions and names | [population.kdl](../content/floor1/population.kdl) |
| Traits, event-driven drift and initial beta knowledge | [traits.kdl](../content/floor1/traits.kdl), [beta-pack.kdl](../content/floor1/beta-pack.kdl) |
| Locations, route time/risk, inn prices, hunting capacity, respawn and tavern schedules | [world.kdl](../content/floor1/world.kdl) |
| Monster stats, rewards, material drops and encounter group weights/counts | [monsters.kdl](../content/floor1/monsters.kdl) |
| Equipment, consumables, item prices, vendor stock/quotes and upgrade recipes | [items.kdl](../content/floor1/items.kdl) |
| Quest requirements and rewards | [quests.kdl](../content/floor1/quests.kdl) |
| Boss phases, power, damage, targets, patterns and rewards | [boss.kdl](../content/floor1/boss.kdl) |
| Fact news/secrecy/price, confidence floor, retention cap and daily decay | [facts.kdl](../content/floor1/facts.kdl) |
| Relationship changes and commitment-specific parameters | [social.kdl](../content/floor1/social.kdl) |
| Offer/observe matching, price/quantity terms, windows, cooldown and recognition weight | [storylets.kdl](../content/floor1/storylets.kdl) |
| Event importance and narrative text | [chronicle.kdl](../content/floor1/chronicle.kdl) |
| Verb duration bounds and declared learning/resolver behavior | [verbs.kdl](../content/floor1/verbs.kdl) |

A curve changes how an input behaves across its range; a consideration weight
changes how strongly that input competes with others. Career goal weights set
priorities, while method/offer gates determine admissibility. Increasing a
weight cannot overcome a failed gate. Entity-local prices and rewards belong
with that entity so a shared scalar never silently replaces a specific price.

## Units and constraints

Probabilities, confidence, traits and most fractional multipliers use permille:
1,000 represents a whole. Multipliers may exceed that where the typed field
allows it. Utility contributions use signed integer scores; they are not
probabilities. Curve points inherit the input's unit: a wallet/price input is
col, a travel input is minutes, a level gap is signed levels, and relevance is
permille. Check the named input and its curve together before moving points.

Time fields use simulation minutes unless named per-hour or per-day. Tavern
sessions are minutes of the simulated day. Fatigue is a bounded integer;
`hunt-fatigue` is the hourly hunting cost. HP, attack, defense, XP, col and item
quantities use their own integer units. The XP danger table gives absolute XP points;
the party-size table gives reward multipliers in permille. Fact decay is a confidence change per day.

Cardinal rejects invalid references, curve shapes and inconsistent content.
Positive hourly hunt fatigue must fit within both attack-penalty onset and the
emergency threshold, allowing at least one hour from full recovery. Gossip
worth/stake curves must start at zero with nonnegative, nondecreasing bonuses.
Do not bypass validation or add silent defaults to make a tuning change fit.

## Compare histories, not one lucky run

1. State the behavior you expect to change and choose a small content change.
   Use an overlay for entity/curve experiments where supported; the examples in
   [experiments](../experiments/README.md) keep baseline content intact. Shared
   scalar changes can use separate copied content directories. Keep the same
   binary, population, day cap and seed list for the paired runs.
2. Run `make probe` for quick feedback. It is a three-seed, 60-day diagnostic
   using the iteration profile, not full acceptance or a release speed result.
3. Compare at least 20 identical seeds. For an existing overlay experiment:

   ```sh
   cargo build --profile iteration -p a2-worldlab
   target/iteration/worldlab batch --seeds 1..20 --day-cap 365 -o batches/tuning-base
   target/iteration/worldlab batch --seeds 1..20 --day-cap 365 --overlay experiments/hard-forest.kdl -o batches/tuning-variant
   target/iteration/worldlab compare batches/tuning-base batches/tuning-variant
   ```

   Use new output directories and inspect invariant failures before interpreting
   the comparison. Read biographies, storylet evidence, preparedness and ending
   outcomes alongside aggregate metrics. Record missing evidence as missing.
4. Freeze the chosen content before final verification. Run
   `make check test determinism REQUIRE_WASM=1`, release performance/memory
   evaluation and the required emergence/biography checks. Scripted external
   input replay verifies the controller boundary; paid model trials are optional.
   After an intentional simulation behavior change, run `make bless` and record
   why the golden histories changed. Blessing acknowledges behavior; it does
   not establish that the new behavior is good or that acceptance passed.

Pack fingerprints identify the exact compiled content and overlays. Keep the
run artifacts and matching binary/content identity when comparing or replaying;
editing content does not make old snapshots compatible with the new pack.
Content IDs are append-only: retire definitions rather than reusing IDs.

## Remaining balance formulas in Rust

The central content file covers shared authored settings and curves; these
verified balance formulas still live in code and are migration candidates:

| Behavior | Current definition |
|---|---|
| Player upgrade success multiplier and successful Smithing proficiency bonus | [verbs.rs](../crates/sim/src/verbs.rs#L245): `500 + smithing / 2`, and successful gain × 2 |
| Conflicting belief confidence penalty | [social.rs](../crates/sim/src/social.rs#L39): subtract half the losing evidence confidence |
| Misinformation trust penalty | [social.rs](../crates/sim/src/social.rs#L85): conveyed confidence / 5 |
| Extra danger from encounter group size | [combat.rs](../crates/sim/src/combat.rs#L53): `count.saturating_sub(2).min(2)` |

These are code locations, not supported content overrides. Moving them requires
precise typed parameters and preserving the existing formula unless a behavior
change is intended. This inventory makes remaining work visible; it does not
claim complete centralization or turn representation constants into balance
knobs.

## Limits and developer settings

Authored belief/relationship budgets affect balance and memory, but Rust/wire
representation bounds, turn limits, role/cast limits, RNG tags, ID widths and
protocol/pack/save versions are contracts. Changing those requires code and
contract review, not a balance tweak. Neither capacities nor version numbers
should become a generic bag of tunable settings. Typed entity schemas and
resolver logic still constrain what content can express; a remaining Rust
literal may need a focused code change rather than an invented override.

Developer settings are separate: [Makefile](../Makefile) selects commands,
probe/run inputs and tool versions; [Cargo.toml](../Cargo.toml) defines build
profiles and dependencies; [rust-toolchain.toml](../rust-toolchain.toml),
[package.json](../package.json), [deno.json](../deno.json) and the TypeScript/lint
configs pin development tooling. These do not rebalance simulated lives.
Overflow checks, integer-only simulation, deterministic ordering and shared
controller rules remain invariants throughout tuning.
