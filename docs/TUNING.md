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
| Career/plan inertia, review thresholds, confidence, drift, raid readiness (`raid-min-level`, `raid-min-size`), how far ahead a raid is called (`raid-notice-minutes`), what an accepted obligation is worth (`obligation-base`, which also holds a mustered raid together), how long a boss keeps its wounds (`boss-reset-minutes`), social thresholds and global significance bonuses | [tuning.kdl](../content/rules/world/tuning.kdl), shared scalar fields |
| Influence of an input on career, method or offer choice | [considerations.kdl](../content/rules/world/considerations.kdl), input, curve reference and weight |
| Career goal priorities and preferred skills | [careers.kdl](../content/rules/world/careers.kdl) |
| Goal completion, abandonment and available plans; plan gates, steps and minimum protection | [goals.kdl](../content/rules/world/goals.kdl), [methods.kdl](../content/rules/world/methods.kdl) |
| Population, starting money/items/friends, trait distributions and names | [population.kdl](../content/rules/world/population.kdl) |
| Traits and event-driven drift | [traits.kdl](../content/rules/world/traits.kdl) |
| Locations, route time/risk, inn prices, hunting capacity, respawn, tavern schedules and encounter tables | [world.kdl](../content/floors/1/world.kdl) |
| Monster level, col and material drops | [bestiary](../content/floors/1/bestiary/) (`monster` in each file's `world` block) |
| Equipment, consumables, item prices, vendor stock/quotes and upgrade recipes | [items.kdl](../content/floors/1/items.kdl) and [world.kdl](../content/floors/1/world.kdl) (vendors) |
| Quest requirements and rewards | [quests.kdl](../content/floors/1/quests.kdl) |
| Boss phase thresholds, pattern names, sentinel, reward and recommended power (the world's side) | [boss.kdl](../content/floors/1/boss.kdl), `world` block |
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

**Fields no rule reads.** Four `tuning` fields are authored and validated and read
by no resolver, because fights belong to the battle pack: `attack-per-level`,
`defense-per-level`, `proficiency-attack-divisor` and `fatigue-attack-multiplier`.
A world monster's `hp`, `attack` and `defense`, and a boss phase's `attack` and
`targets`, are likewise not read (the report shows them). Changing any of these
changes the content fingerprint and nothing about a run. A monster's `level`
is read: it sets encounter danger, the XP a win pays and the danger agents
believe a zone has. To change how a fight goes, change the battle pack.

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
(the checks are listed in [content-cardinal.md](mvp/content-cardinal.md) §6).
A positive hourly hunt-fatigue cost must be no greater than the smaller of
`emergency-fatigue` and `fatigue-penalty-at`, allowing at least one hour from
full recovery; `fatigue-penalty-at` is the planning limit of a safe hunt. When
gossip is enabled, its worth/stake curves must start at zero with
nonnegative, nondecreasing bonuses.
Do not bypass validation or add silent defaults to make a tuning change fit.

## Current difficulty calibration

Fights are resolved from the battle pack. Raid formation needs two participants
(`raid-min-size`) of at least the eighth level (`raid-min-level`), and the boss is
tuned against that least raid: two adventurers of the eighth level, told the truth
about him, clear him in 35 to 75% of fights (61% now), far less often on the stale
story (19%), and one alone never (`battlelab check --only boss-clears`). Exact
numbers belong in [bestiary](../content/floors/1/bestiary/),
[boss.kdl](../content/floors/1/boss.kdl) and the battle pack, not a duplicate
defaults table here. [floor1.md §12](mvp/floor1.md#12-population-and-calibration-targets)
lists the targets for a whole world. Diagnostic survivorship does not establish
clear-rate or acceptance success; the reduced emergence requirements and all hard
checks still apply.

## Compare histories, not one lucky run

1. State the behavior you expect to change and choose a small content change.
   Use an overlay ([experiments](../experiments/README.md)) so baseline content stays
   intact; shared scalar changes can use separate copied content directories. An
   overlay on a world monster's `attack` changes nothing (see above). Keep the same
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
