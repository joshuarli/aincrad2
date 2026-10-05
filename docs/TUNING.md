# Tuning Floor 1

Start with [tuning.kdl](../content/rules/world/tuning.kdl) for shared simulation
parameters and named balance curves. This guide is the central index for the
remaining settings: each value is authored once, either there or on the entity
it describes. It does not duplicate default values or claim that every Rust
constant has been moved into content.

## Find the value to change

| Desired change | Source of truth |
|---|---|
| HP, XP, party rewards, fatigue, recovery, episode durations, service fees, proficiency gains | [tuning.kdl](../content/rules/world/tuning.kdl), shared scalar fields and XP tables |
| Risk tolerance, uncertainty, utility shapes, gossip worth/stake and other nonlinear response curves | [tuning.kdl](../content/rules/world/tuning.kdl), named `curve` declarations |
| Career/plan inertia, review thresholds, confidence, drift, raid readiness, how far ahead a raid is called (`raid-notice-minutes`), what an accepted obligation is worth (`obligation-base`, which also holds a mustered raid together), how long a boss keeps its wounds (`boss-reset-minutes`), social thresholds and global significance bonuses | [tuning.kdl](../content/rules/world/tuning.kdl), shared scalar fields |
| Influence of an input on career, method or offer choice | [considerations.kdl](../content/rules/world/considerations.kdl), input, curve reference and weight |
| Career goal priorities and preferred skills | [careers.kdl](../content/rules/world/careers.kdl) |
| Goal completion, abandonment and available plans; plan gates, steps and minimum protection | [goals.kdl](../content/rules/world/goals.kdl), [methods.kdl](../content/rules/world/methods.kdl) |
| Population, starting money/items/friends, trait distributions and names | [population.kdl](../content/rules/world/population.kdl) |
| Traits, event-driven drift and initial beta knowledge | [traits.kdl](../content/rules/world/traits.kdl), [beta-pack.kdl](../content/floors/1/beta-pack.kdl) |
| Locations, route time/risk, inn prices, hunting capacity, respawn and tavern schedules | [world.kdl](../content/floors/1/world.kdl) |
| Monster stats, rewards, material drops and encounter group weights/counts | [monsters.kdl](../content/floors/1/bestiary/) |
| Equipment, consumables, item prices, vendor stock/quotes and upgrade recipes | [items.kdl](../content/floors/1/items.kdl) |
| Quest requirements and rewards | [quests.kdl](../content/floors/1/quests.kdl) |
| Boss phase thresholds, pattern names, sentinel, reward and recommended power (the world's side) | [boss.kdl](../content/floors/1/boss.kdl) |
| How any fight goes: weapons, armor, techniques, creatures' bodies and doctrines, wounds, the rules of reading a blow | [content](../content), tuned with `battlelab sweep` and judged with a world batch ([BATTLE.md](BATTLE.md)) |
| What the boss is and does in each phase: body, tail, techniques, gauge `scale`, phase doctrines and statuses, sentinels per raider, part drops | [boss1.kdl](../content/floors/1/boss.kdl) and the `boss` block of the bridge in [floor1.kdl](../content/floors/1/); measured by the `boss-floor1` scenarios ([boss.kdl](../tests/battle/scenarios/boss.kdl)) |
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
`hunt-fatigue` is the hourly hunting cost. HP, attack, defense, XP, col and item
quantities use their own integer units. The XP danger table gives a permille share of `xp-per-level`;
the party-size table gives another reward multiplier in permille. At the
authored level cost of 1,000, the share and resulting solo XP happen to be
numerically equal; changing the level cost changes those XP rewards. Fact decay is a confidence change per day.

Cardinal rejects invalid references, curve shapes and inconsistent content.
Positive hourly hunt fatigue must fit within both attack-penalty onset and the
emergency threshold, allowing at least one hour from full recovery. When gossip
is enabled, its worth/stake curves must start at zero with
nonnegative, nondecreasing bonuses.
Do not bypass validation or add silent defaults to make a tuning change fit.

## Current difficulty calibration

A world monster's `hp`, `attack` and `defense` are what people estimate danger
from; what it does in a fight is its battle species. Raid formation needs two
participants, and the boss is tuned against that least raid: two adventurers of the
eighth level, told the truth about him, clear him in 35 to 75% of fights (61%
shipped), far less often on the stale story, and one alone never
(`battlelab check --only boss-clears`). Exact numbers belong in
[monsters.kdl](../content/floors/1/bestiary/),
[boss.kdl](../content/floors/1/boss.kdl) and the battle pack, not a duplicate
defaults table here.
[original-difficulty.kdl](../experiments/original-difficulty.kdl) patches the world
pack only; since every fight, the boss's included, is resolved from the battle pack,
it changes what people believe about danger and no longer restores the earlier
fight budgets. Diagnostic survivorship does not establish clear-rate or acceptance
success; the reduced emergence requirements and all hard checks still apply.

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
   Determinism checks compare runs with each other and store no hashes, so
   intentional behavior changes need no acknowledgement step. Passing them does
   not establish that the new behavior is good or that acceptance passed.

Pack fingerprints identify the exact compiled content and overlays. Keep the
run artifacts and matching binary/content identity when comparing or replaying;
editing content does not make old snapshots compatible with the new pack.
Content IDs are dense indexes within the fingerprinted pack. Delete unused
definitions and rebuild `ids.lock`; changed packs may renumber IDs and cannot
load snapshots made with an earlier fingerprint.

## Shared balance coefficients

These formulas now read required typed fields in
[tuning.kdl](../content/rules/world/tuning.kdl), rather than embedded balance literals:

| Behavior | Authored fields |
|---|---|
| Player upgrade multiplier | `player-upgrade-success-base` plus Smithing proficiency divided by `player-upgrade-skill-divisor` |
| Successful Smithing gain | `smithing-success-gain-multiplier` |
| Conflicting belief confidence penalty | `conflicting-evidence-divisor` |
| Misinformation trust penalty | `misinformation-trust-divisor` |
| Extra danger from encounter group size | `encounter-group-danger-after`, `encounter-group-danger-cap` |

All seven fields use `u16`. The three divisors must be positive; the base,
gain multiplier, count threshold and cap may be zero within that representation.
The success base contributes permille, divisors and the gain multiplier are
integer coefficients, and the group fields describe monster count and added
levels. Existing probability and gain clamps still apply. The migration
preserves the prior formulas; it does not establish that all remaining engine
literals are balance settings or that complete tuning coverage has been audited.

These additions make the content pack format **3**. Rebuild packs and update
older KDL sources to include every required field: format-2 packs are rejected,
and older source without the fields fails compilation rather than receiving
hidden defaults. Existing content IDs remain unchanged.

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
