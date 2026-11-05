# Numeric envelope of the Rust reference

Audited from `2899eab9` and the numeric handoff changes on 2026-10-10. This is an
arithmetic contract, not a claim that a campaign has run for the entire clock.
The operational target is 100 floors and 10,000 people. Supported boundary
inputs retain the full `u16` roster (65,535), `u32` wallets and minute clock,
`u64` seed and lifetime ledgers, and signed `i32` authored/personal stats. No
new population, wealth, duration or content-capacity setting is introduced.

`u32::MAX = 4,294,967,295` minutes is **8,171 complete 365-day years, 201 days,
4 hours and 15 minutes** since the initial time. The clock starts at 18:00:
`SimTime(u32::MAX).day() = 2,982,616` and `minute_of_day() = 1,335`.
These follow from `(minute + 1,080) / 1,440` and remainder, calculated in `u64`.
Both projections fit `u32`; adding a positive offset at the end of time fails
with `simulation time overflow`. A future deadline must fit, even when a caller
would subsequently clamp it to an earlier deadline.

The width envelope includes computations that **fail**. In particular, day
marks store `u16` days and nights store `NonZeroU16`: a long-lived person's diary
fails at day 65,536 (`a run's days fit a day mark`), and night identity fails at
noon of day 65,534 (`a world's nights fit`). The diary transition is minute
94,370,760. These existing boundaries are around 179.5 years, not 8,171 years.
Keeping these widths requires keeping their named failures; silently truncating
them or narrowing the declared clock would change the reference.

## Reading the tables

`U8`, `U16`, `U32`, `U64` mean the maxima 255, 65,535, 4,294,967,295 and
18,446,744,073,709,551,615. `I32` means the entire `i32::MIN..=i32::MAX`
interval; `I16` likewise. A type maximum is an exact storage boundary, **not a
proof that every value occurs in an autonomous shipped run**. Where content and
input sequences determine the maximum, the table gives a conservative upper
bound or a formula. Computing the exact reachable maximum over every accepted
pack/controller is not justified by seven-day samples.

Policies are stated per owner and operation. **Checked panic** includes plain
Rust `+`, `-`, `*`, `+=` and `sum()` under the workspace's overflow checks in
all profiles. The Goose port must explicitly check those operations; their lack
of `checked_add` spelling is not a proof of safety. **Refusal** means the named
`Failure` is returned before the corresponding numeric mutation. **Saturate**
means the source explicitly uses saturating arithmetic: it is existing domain
or reporting behavior, not permission to saturate other counters. Any
pre-clamp sum/product remains checked unless the source explicitly saturates it.

## World, identity, clock and population

| Field | Type | Largest supported value / upper bound | Derivation | Overflow policy and source |
|---|---|---|---|---|
| `World.seed`; RNG stream key and `Pcg32.state/inc` | `u64` | U64 | Full unsigned seed; RNG state cycles within 64 bits | Intentional wrapping multiply/add/rotate in [rng.rs](../crates/base/src/rng.rs); no ordinary-counter rule applies to RNG state. |
| `World.time`; every `SimTime` timestamp, activity start/end, opening/fallen time, commitment window, input/propagation/chronicle time, cooldown | `u32` minutes | U32 | Declared clock above; absolute timestamps cannot exceed it | Checked `plus_minutes` panic and checked episode-end addition; day conversion uses `u64`. [time.rs](../crates/base/src/time.rs), [world.rs](../crates/sim/src/world.rs), [verbs.rs](../crates/sim/src/verbs.rs). |
| `World.seq`; `InputRecord.seq`, `PendingDecision.seq` | `u64` | U64 | One sequence per scheduled event; no positive minimum duration proof bounds rescheduling count | Checked panic `scheduler sequence exhausted` in `World::schedule`. |
| `World.next_episode`; activity/episode identity | `u32` | U32; last successfully allocated ID is U32−1 | Increment before installing each episode; no identity reuse | Checked panic `episodes exhausted` / `episode IDs exhausted`. [verbs.rs](../crates/sim/src/verbs.rs), [social.rs](../crates/sim/src/social.rs), [relationships.rs](../crates/sim/src/relationships.rs). |
| `World.fight_count`, `expedition_count`; `bridge::work::Work.count` | `u32` | U32; allocated IDs stop before wrap | Lifetime identifiers, including records no longer retained | Checked panic `fight count fits`, `expeditions fit`, work count's checked increment. [bridge.rs](../crates/sim/src/bridge.rs), [expedition.rs](../crates/sim/src/expedition.rs), [work.rs](../crates/sim/src/bridge/work.rs). |
| Persistent `PlayerId`, `ItemId`, `EventId`, `PartyId`, `RaidId`, commitment/message/group/marriage/lot IDs | `u32` | Player slot ≤65,534; other identities ≤U32 | Population is `u16`; other IDs come from checked vector-length conversions and are never recycled | Checked conversion panic before unsupported ID; retain old slots. [ids.rs](../crates/base/src/ids.rs), [world.rs](../crates/sim/src/world.rs), [social.rs](../crates/sim/src/social.rs). |
| Authored IDs, locations and species/skill IDs | usually `u16` | U16 | Content compiler's checked dense-ID assignment | Checked compiler error/panic; 100 floors does not imply only 100 locations. [ids.rs](../crates/base/src/ids.rs). |
| `Player.wake_gen` | `u32` | U32 | Increment per schedule/in validation; a full clock does not bound invalidations by one per minute | Checked panic `wake generations exhausted` / `wake generation fits`; some social removal paths use ordinary `+=1` and rely on profile checks. [verbs.rs](../crates/sim/src/verbs.rs), [social.rs](../crates/sim/src/social.rs). |
| `DayMark.day`; `DayMark.level/held/wallet` | `u16`; `u8/u8/u32` | U16; body level; bitset ≤31; U32 | Day conversion checked; five Boolean bits, wallet copied | Diary conversion fails at day65,536; copied values do not accumulate. [world.rs](../crates/sim/src/world.rs), [state.rs](../crates/sim/src/state.rs). |
| `home::Night` | `NonZeroU16` | U16 | `day + (minute_of_day>=720) + 1` | Checked conversion panic `a world's nights fit`; not a wrapping calendar. [home.rs](../crates/sim/src/life/home.rs). |
| `KnowledgeSales.week`; review/drift/weather/registry/fortune/day-row/day-marker fields | `u32` | Calendar day 2,982,616; week 426,088 | Division by7 after clock day projection; copied absolute days | Day/week additions by authored `u16` durations fit `u32` (≤3,048,151); minute deadlines still check. [state.rs](../crates/sim/src/state.rs). |
| `PendingDecision.attempt`, `InputRecord.attempt`; per-turn act index | `u8` | Attempts ≤3, act index ≤declared turn limit−1 | Three retries and checked act-count gate | Checked conversion; attempted turn larger than `MAX_ACTS_PER_TURN` is refused. [world.rs](../crates/sim/src/world.rs), [verbs.rs](../crates/sim/src/verbs.rs). |
| `BattleInput.index`, `PendingBattle.index`, actor fields | `u16` | U16 | Full supported battle input/actor widths, not a population-derived narrowing | Checked index conversion; fail before identity wraps. [world.rs](../crates/sim/src/world.rs), [bridge.rs](../crates/sim/src/bridge.rs). |

## Money, prices, inventory and cumulative flows

| Field | Type | Largest supported value / upper bound | Derivation | Overflow policy and source |
|---|---|---|---|---|
| `Player.wallet`; `Group.purse`; bounty amount; duty/payment amounts; sale-lot price; group ledger amount | `u32` | U32 | Full stored money width, no balance cap below it | Shop sale/trade validation refuses `InvalidParams`; resolved promised pay/incoming transfer uses `wallet overflow` panic; guild purse increments checked. [verbs.rs](../crates/sim/src/verbs.rs), [social.rs](../crates/sim/src/social.rs), [guilds.rs](../crates/sim/src/guilds.rs), [crime.rs](../crates/sim/src/crime.rs). |
| `World.money_initial` | `u64` | 65,535×U32 =281,470,681,677,825 | Initial money is roster size times `u32` starting wallet | Product and sum fit `u64`; no lifetime accumulation. [world.rs](../crates/sim/src/world.rs). |
| `World.money_sources`, `money_sinks`; ledger money/source/sink/service cells | `u64` | U64 storage boundary; no tighter lifetime proof | Transfers can recycle money and cause arbitrary cumulative turnover within controller/pack constraints; count of transactions is not roster size | Ledger writes check `flow counter overflow`; world mirrors often use ordinary `+=` (Rust overflow panic). Category totals check `flow total overflow`; load/validation returns this as integrity error. [ledger.rs](../crates/sim/src/ledger.rs). |
| `Flow.sources/losses`, `col_spent/col_earned`, all item/stock/part flows | `u64` arrays/cells | U64 | Lifetime ingress/egress and turnover, independent of instantaneous holdings | Every one of13 mutation routes calls checked `add`; totals and deltas checked separately. A category total can fail even if each cell fits. [ledger.rs](../crates/sim/src/ledger.rs). |
| `Holdings.col/estates_col` | `u64` | player purses ≤65,535×U32; plus guild purses and escrow | Physical holdings include all retained player estates, guilds and crime escrow; full sum depends on number of retained owners | Every contribution uses checked `add`; no claim that player-only bound covers guild/escrow money. [ledger.rs](../crates/sim/src/ledger.rs). |
| `Holdings.items/stocks/parts` | `u64` cells | U64, with player stacks alone ≤65,535×U16 per kind | Also includes pantry entries, unique instances, houses, guild stores and batches | Checked `add`; owner/store count has no new cap. |
| Authored item `buy_price/sell_price`, vendor stock price, location `inn_price`, dish and book price, town `bathhouse_fee`, monster `col_min/col_max` | `u32` | I32::MAX, enforced when a pack loads (`money … is at most 2147483647`); the ladder's floor 100 asks at most 4,089,777 of these and pays at most 1,542,748 a kill ([LADDER.md](LADDER.md)) | Content fields keep the width the recorded transaction needs; personal haggle/grade adjustment occurs before charging | [content pack](../crates/content/src/lib.rs), [integrity.rs](../crates/content/src/integrity.rs), [materials.rs](../crates/sim/src/life/making/materials.rs), [reckon.rs](../crates/model/src/reckon.rs). Adjusted prices use checked narrowings; never silently truncated. Fees the floors do not scale (`kitchen_fee`, station, pastime, medicine, cask, material `worth`) and `u32` dwelling rent and price stay as declared. |
| Kill pay: `col_min..col_max` draw × creatures slain, split among the winners | `u32` | U32; `col_max` ≤ I32::MAX, and the ladder's floor 100 ordinary draw is at most 1,542,748 | One draw per fight, scaled by the count of the dead | The product with the count of the dead is checked (`kill pay fits`); each share narrows with `col fits`. [combat.rs](../crates/sim/src/combat.rs). |
| Buy/sell/graded-sale `cost`, `price`, per-bundle col | `u32`, then recorded `i32` | ≤I32::MAX for recorded transaction | Charge×quantity checked, then filtered to fit chronicle signed value | `InvalidParams` refusal before wallet/stock mutation. Wider wallet still remains supported. [verbs.rs](../crates/sim/src/verbs.rs), [water.rs](../crates/sim/src/life/water.rs), [larder.rs](../crates/sim/src/life/larder.rs). |
| `graded_worth` and personal vendor charge/payment | `u32` | U32 | `floor(u32 price×u16 grade share/1000)`, at most 268,023,535 for the ladder's dearest floor-100 price (4,089,777) and the largest share, and past U32 for any price above 65,537,000 at that share; subsequent personal stat may amplify it | Checked `mul_div`/narrowing (`a graded price fits`) for all further scaling; adjustment can fail before cost is clamped. Agent valuations of a stack (`graded_worth × qty`) are `i64`. [reckon.rs](../crates/model/src/reckon.rs), [materials.rs](../crates/sim/src/life/making/materials.rs). |
| `Player.inventory[kind]`, pantry `Graded.qty`, lots/lot-held/bad-serving quantity | `u16` | U16 per count | Pantry may hold24 kind/grade entries; quantities retain full width | Add stock/pantry refuses `InvalidParams` on count overflow; missing units refuse `MissingItems`; transfer after validation uses checked `inventory overflow`. [larder.rs](../crates/sim/src/life/larder.rs), [social.rs](../crates/sim/src/social.rs). |
| `Making.stocks[5]`, `parts[5]` | `u16`, `u8` | U16 and U8; carry/room may be lower | Structural five resource enums; width checked independently of carry capacity | `add_stock`: `NoRoom` first, then `InvalidParams`; `add_parts`: `InvalidParams`; spending: `MissingItems`. [making.rs](../crates/sim/src/life/making.rs). |
| Legacy `World.market[kind][]` price samples | `u32` | U32 stored price | Initialized empty; no production writer populates this legacy field | Truth sums with `market price sum overflow`, checks sample count, then checks the mean with `market price fits belief`. Full u32 samples remain supported when their mean fits the signed belief field. [social.rs](../crates/sim/src/social.rs). |
| `Making.dealings.spent/earned`; `Larder.tally.spent_food/spent_drink`; `Stalking.earned`; `Angling.earned`; medicine fees/paid/paid_town | `u32` | U32 | Lifetime per-person reporting totals | Explicit saturating counters, not exact conservation ledger. [making.rs](../crates/sim/src/life/making.rs), [larder.rs](../crates/sim/src/life/larder.rs), [game.rs](../crates/sim/src/life/game.rs), [water.rs](../crates/sim/src/life/water.rs), [medicine.rs](../crates/sim/src/life/medicine.rs). |
| `Membership.earnings` | `u32` | U32 | Weekly receipts can exceed purse because spending permits turnover | Checked `weekly earnings fit`; dues use checked guild purse additions. [guilds.rs](../crates/sim/src/guilds.rs). |
| `Renown.restitution` | `u32` | Authored restitution amount ≤U32 | Assigned as maximum of existing amount and configured restitution; cleared after payment | Assignment cannot overflow. Payment validates the victim wallet with `InvalidParams` refusal. [crime.rs](../crates/sim/src/crime.rs). |
| `Home.rent_paid/inn_paid`; `CounterTally.takings`; `Tavern.takings[2]`; `Arrears.owed` | `u32` | U32 | Lifetime paid totals, business turnover, and accumulated rent arrears | Explicit saturating addition at each owner; exact conservation remains in the flow ledger. [home.rs](../crates/sim/src/life/home.rs), [counter.rs](../crates/sim/src/life/counter.rs), [tavern.rs](../crates/sim/src/life/tavern.rs). |

## Body, knowledge, relationships, fame and stats

| Field | Type | Largest supported value / upper bound | Derivation | Overflow policy and source |
|---|---|---|---|---|
| `Body.level`, item plus/grade, held trait/condition grade | `u8` | Level ≤U8; plus ≤min(U8, authored cap); normal graded product 1–5 | Bounded content progression and grade rules | Body level checks `level overflow`; item plus is a validated u8 assignment, with an unrepresentable next plus refused `InvalidParams`; graded conditions clamp 1–5; invalid product grade refused. [verbs.rs](../crates/sim/src/verbs.rs), [conditions.rs](../crates/sim/src/conditions.rs), [making.rs](../crates/sim/src/life/making.rs). |
| `Body.xp`, xp-next/reward accumulators | `u32` | U32 | Progression can award signed stat-scaled XP; no bound from 100 floors alone | Checked XP addition/growth and narrowing; some group reward aggregation explicitly saturates. [verbs.rs](../crates/sim/src/verbs.rs), [combat.rs](../crates/sim/src/combat.rs). |
| Unmodified player `hp_at_level` | `u32` | 65,535 + 255×65,535 =16,776,960 | Authored base/per-level are u16; level is u8 and positive | This base formula cannot overflow u32; subsequent combat-kind multiplier is separately checked (`level HP fits`). [definitions.rs](../crates/content/src/definitions.rs), [verbs.rs](../crates/sim/src/verbs.rs). |
| XP cost recurrence; reconstructed lifetime XP | `u32/u64` | Cost U32; total ≤255×U32 =1,095,216,660,225 | At most254 completed costs plus current remainder; each cost already checked before adding | Recurrence narrows with `level XP cost exceeds u32` and requires growth; total sum provably fits u64. [definitions.rs](../crates/content/src/definitions.rs). |
| `Body.hp/hp_max`; boss HP and phase HP sum | `u32` | HP ≤HP max≤U32 | Player max formula uses base+per-level; boss max is sum of authored phase HP | Recovery uses `saturating_add(...).min(hp_max)`; damage cannot exceed heldHP; max construction/phase sum checked before clamp. [world.rs](../crates/sim/src/world.rs), [verbs.rs](../crates/sim/src/verbs.rs), [boss.rs](../crates/sim/src/boss.rs). |
| `Body.fatigue` | `u16` | 1,000 in valid world state | Gain clamps to1,000, recovery subtracts to0 | Rate-grown fatigue checks its wide quotient and i64 addition before the 1,000 cap; trap fatigue uses explicit saturating u16 addition; recovery saturates toward zero. [verbs.rs](../crates/sim/src/verbs.rs), [dungeon.rs](../crates/sim/src/dungeon.rs). |
| `Nerve.stress`; recent `LedgerLine.after/change` | `u16`; `i16` change | Stress≤U16; changeI16 | Full meter ingress allowsU16; changes from amplified rates can be wider than signed ledger | Gain adds in checked i64 before its configured cap; easing subtracts to zero; history delta narrowed explicitly (`stress delta fits`), not clipped to fit. [leisure.rs](../crates/sim/src/life/leisure.rs), [nerve.rs](../crates/sim/src/life/nerve.rs). |
| Proficiency, personality axes, belief confidence, familiarity/respect | `Permille(u16)` | 1,000 | Constructor clamps signed input to0–1,000 | Intentional clamp. Input computation still checked. [fixed.rs](../crates/base/src/fixed.rs). |
| Relationship trust/affinity, trait drift and reliability[4] | `Signed(i16)` / `i16` | Signed meter−1,000..1,000; drift configured limit; reliability−1,000..1,000 | Meter constructors and drift clamps | Safe sums of two capped meters fit i32. `pending_drift`/`DriftWeek.changes[7]` are i16 staging sums and need checks before later clamp. [fixed.rs](../crates/base/src/fixed.rs), [memory.rs](../crates/sim/src/memory.rs), [sheet.rs](../crates/sim/src/sheet.rs). |
| Relationship `routine_kept/routine_broken/fights`; mend count; song taught | `u16` | U16 | Repeated encounters/transactions over lifetime can exceed 65,535 | Routine and fights, mend count and songs use explicit saturation. [social.rs](../crates/sim/src/social.rs), [fighting.rs](../crates/sim/src/fighting.rs), [bridge.rs](../crates/sim/src/bridge.rs), [songs.rs](../crates/sim/src/life/songs.rs). |
| Courtship dates | `u16` | U16 | Repeated dates over a long lifetime | Checked panic `date count fits`. [relationships.rs](../crates/sim/src/relationships.rs). |
| `Memory.magnitude`, propagation/chronicle/belief value/second, song value | `i16` / `i32` | I16 / I32 | Typed payloads; several record counters are narrowed from unsigned | Checked conversion; no implicit signed reinterpretation. [state.rs](../crates/model/src/state.rs), [receipt.rs](../crates/sim/src/receipt.rs). |
| Belief/propagation/song hops; repeated evidence counters | `u8` / protocol width | U8 (or declared protocol max) | Successive retellings/reinforcement | Explicit saturating increment. [social.rs](../crates/sim/src/social.rs), [songs.rs](../crates/sim/src/life/songs.rs). |
| `Renown.deeds[kind]`, guild deeds; known deed units | `u32`, recorded `i32` | U32 raw units; observed quotient≤I32::MAX | Divide raw units by positive authored `every`; every=1 reaches signed limit first | `deed count fits`, `observed units fit`, `known deeds fit` panic. [renown.rs](../crates/sim/src/renown.rs). |
| Holder `Name.weight/standing`, `RegistryName.weight/standing/count` | `u32` / `i32` | U32 / I32 storage boundary | Per deed: floor(weight×max(count,0)×confidence/1000) | Checked `name weight fits`, `standing fits`, `local fame fits`, `local standing fits`. |
| World fame totals/history, guild deed totals and prestige | `u64` | U64 | Sum of living holders' `u32` name weights: at most 65,535×(2^32−1), which fits | A front-liner known to 10,000 people passed 2^32 (seed 603, 120 days). Checked `fame fits`; validation detects `held fame total overflow`. A guild's prestige is told on the wire as `u32`, at most its largest value. [model renown](../crates/model/src/renown.rs), [sim renown](../crates/sim/src/renown.rs). |
| `FameDay.day`, series length | `u32`, vector | day≤2,982,616; ≤2,982,617 rows/person | Includes day0 and every calendar day | Count fits u32, grows storage; no lossy truncation. At65,535 people full horizon is195,471,809,595 rows, so arithmetic fit does not establish affordable storage. |
| `Renown.karma/ceiling`, Fortune.lean | `i16` | Authored karma limit/ceiling within I16 | Karma updates calculate i32 sum then clamp; violence also uses signed saturation | Two i16 terms fit i32 (max 65,534). Intentional configured clamp/saturation. Fortune ring index next<8. [renown.rs](../crates/sim/src/renown.rs), [consequences.rs](../crates/sim/src/consequences.rs), [violence.rs](../crates/sim/src/violence.rs). |
| All world personal `Stat` results | `i32` | I32 | Includes fatigue/rest/mending/HP/stress/fade/shaken/steadiness/leisure, warmth/trust/proposal/duty/plainfood/persuasion/comfort, speed/habit/fight/XP/proficiency/family/carry/belief/haggle/reach/yield/enjoyment/tolerance/notice | Every finished stat checks `a modified stat fits`; nerve applies a second checked stage. A final clamp does not rescue an earlier overflow. [stats.rs](../crates/content/src/stats.rs), [reckon.rs](../crates/model/src/reckon.rs). |
| Modifier own/total flat and scale loop sums | `i64` | Each term≤32,768×255=8,355,840 in magnitude; sum bounded by row count×8,355,840 | Authored i16 amount, held u8 level; no invented row-count cap | Ordinary sum needs port check where no row-count bound is established. `(base+flat)×max(0,1000+scale)` is checked i64; i32 conversion then checked. Fight-flat clamp applies per source after its own checked sum. |
| World utility contribution and total | `i32`; product `i64` | I32, not inferred from Score saturation | Weight is u16 and curve output is i32: product magnitude ≤65,535×2^31 (<2^47), fits i64; quotient/aggregate can exceed i32 | Checked `utility contribution fits`, `utility sum overflow`. [scoring.rs](../crates/agent/src/agent/scoring.rs). |
| `Score` addition | `i32` | I32 | Deliberately saturating utility wrapper | Explicit saturation only for this operator; does not apply to raw i32 utilities. [fixed.rs](../crates/base/src/fixed.rs). |
| Battle doctrine utility, notice/hit/force/stat/capacity/expression intermediates | `i32/i64` | Per-stage width, no pack-independent safe sum bound | Authoritative battle pack may supply i32 terms, scaling, stack levels and arbitrary authored term lists | Ordinary sums/products checked before later gauge/rate/stat clamps; wide products use audited helper. [decide.rs](../crates/battle/src/decide.rs), [stats.rs](../crates/battle/src/stats.rs), [expr.rs](../crates/battle/src/expr.rs), [pipeline.rs](../crates/battle/src/pipeline.rs). |

## Persistent counters by owner

These rows enumerate the scalar and array cells, including counters that are
passive. A passive counter is still serialized and must not wrap. Saturated
reporting totals are not substitutes for the exact flow ledger.

| Field | Type | Largest supported value / upper bound | Derivation | Overflow policy and source |
|---|---|---|---|---|
| `KnowledgeSales.count`; item `kills`; party `hunts/loot_cursor`; raid `loot_cursor`; boss `attempts/next_injury/stabilized_ticks`, phase | `u32`; phase`u16` | Declared width maxima; phase≤phase-list length−1 | Weekly/lifetime activity and internal identities; no 100-floor bound on repeated hunts/replacement | Checked or ordinary Rust increment panic; signed receipt conversion may fail first. [state.rs](../crates/sim/src/state.rs), [model state](../crates/model/src/state.rs), [combat.rs](../crates/sim/src/combat.rs), [boss.rs](../crates/sim/src/boss.rs), [bridge.rs](../crates/sim/src/bridge.rs). |
| `MisinformationMetrics.injured_episodes/attributed_harms/unknown_episodes` | `u32` | U32 | One or more counted observations per completed episode | Checked `injured episode count exhausted`, `attributed harm count exhausted`, `unknown episode count exhausted`. [attribution.rs](../crates/sim/src/attribution.rs). |
| `EncounterCounts.attempts/deaths`; `StyleCounts.entered/deaths/flights/wins`; combat wins-by-level/flights/rescues; `InjuryCounts.permanent/serious/light` | `u32` | U32 | Some count participants, not fights: 65,535 participants × number of encounters may exceed U32 | Checked counters, including `fight count fits`, `death count fits`, `flight count fits`, `win count fits`; others ordinary checked increments. [fighting.rs](../crates/sim/src/fighting.rs), [combat.rs](../crates/sim/src/combat.rs). |
| `TempoMetrics.openings/ambushes/blunders/declined/ambush_deaths/meeting_deaths/unchosen_fights/unchosen_deaths/first_blood_wins/first_blood_fights/first_heartened_wins/first_heartened_fights/no_turn/one_turn/several_turns` | `u32` | U32 | Lifetime encounter statistics | Ordinary Rust checked `+=` at each field in combat resolution; generic overflow panic. [combat.rs](../crates/sim/src/combat.rs). |
| `CognitionMetrics.decisions/turn_attempts/rejected_actions/rejected_acts/retry_fallbacks/voluntary_switches/intentions_started/intentions_completed`; duration-histogram frequency | `u32` | U32 | Decisions/retries/switches, not elapsed minutes; per-call same minute ceiling restarts on reentry | Checked named `decision count overflow`, `turn attempt count overflow`, `action rejection count overflow`, `act rejection count overflow`, `retry fallback count overflow`, `switch count overflow`, `intention count overflow`, and `intention duration frequency overflow`. [cognition_metrics.rs](../crates/sim/src/cognition_metrics.rs), [world.rs](../crates/sim/src/world.rs). |
| Cognition `completed_intention_minutes/waking_minutes/career_aligned_minutes` | `u64` | U64 checked storage; ordinary disjoint episodes≤U32/person | Shared episode completion can preserve repeated rows; do not infer every stored aggregate from calendar span alone | `intention time overflow`, `waking time overflow`, `aligned time overflow`. |
| `DayPersistence.day/waking_minutes/longest_intention_minutes`; `current_intentions[].2` | `u32` | Day≤2,982,616; duration≤U32 storage | Episode splitter's day boundary uses u64; rows retain completion order, including repeated days | `daily time overflow`, `daily intention time overflow`; duration histogram keys≤U32. |
| Instrumentation `Tallies.all[]`, boss `Rows.entries[].1`; gate passed/refused/attempts | `u64` | U64 | Counts actual evaluations/units; independent of roster and runtime | `gate count overflow`; sum across reasons checks `gate denominator overflow`. [instrumentation.rs](../crates/model/src/instrumentation.rs). |
| Transient `DecisionTallies.all[]`, boss totals | `Cell<u32>`, `u64` | U32/U64 | Per-decision predicates can iterate authored content; no arbitrary iteration cap | `decision gate count overflow`, `decision boss count overflow`; merge checks destination count. |
| `Work.cooking/fishing/stalking/count` | `u32` | U32 | Every independent resolved work bout increments subtype and lifetime ID count | `work count fits`; validator checks subtype sum equals count. [work.rs](../crates/sim/src/bridge/work.rs). |
| `Player.episode_damage/episode_remedies`; boss contribution[].1 | `u32/u16/u32` | Width maxima | Multiple harms/remedies can accumulate during one paced/ordinary activity | Combat episode damage checks `episode damage fits`; trap episode damage explicitly saturates; remedies checks `episode remedies fit`; contribution ordinary checked sum. [dungeon.rs](../crates/sim/src/dungeon.rs), [apothecary.rs](../crates/sim/src/life/apothecary.rs), [boss.rs](../crates/sim/src/boss.rs). |
| Expedition `Tally.won/fled/lost/stalled/kept/remedies` | `u16` | U16 | Repeated fights/support over one expedition | Explicit saturating increments. [expedition.rs](../crates/sim/src/expedition.rs). |
| Expedition `Tally.harm/xp/col`; member nerve `strain/eased`; detail `unlogged`; significance | `u32` | U32 | Sum fights/receipts/nerve changes; significance sums count×authored weight | Explicit saturation for tally/unlogged/significance; member nerve strain/eased also explicitly saturate. |
| Expedition `Tally.chests/finds/sprung/spotted/disarmed/chance/wounds/left/reached` | `u8` | U8 | Repeated small expedition counters | Explicit saturation; depth≤7 for detail retention bucket, stored depth u8. |
| `OutingCounts.ended/sizes[4]/depths[8]/endings[5]/fights/lost/minutes/col` | `u32` | U32 | Completed expeditions, including ones discarded from retained detail; minutes sum across people/groups | Explicit saturation, even though aggregate minutes can exceed full clock. |
| `Larder.tally.meals/fed_days/days/cups/drinks/drunk_days/wasted/departures/departed_fed/departed_packed/hosted/guested/hall_meals/sickened` | `u16` | U16 | Lifetime consumption/days/departures; full clock has 2,982,616 days | Explicit saturation. [larder.rs](../crates/sim/src/life/larder.rs), [feast.rs](../crates/sim/src/life/larder/feast.rs). |
| `Larder.drunk_today`; last meal memory grades; meal/cup/review day fields | `u16`; `u8/u32` | U16 strength; grade1–5; clock day | Alcohol strength adds within day; memories copy grade/day | Strength saturates; memories are values, not counters. |
| `Angling.hours/caught`; water `hooked/lost/landed` | `u16` | U16 | An angling hour can repeat >65,535 times within full clock | Named checked panic `hours by the water fit`, `a catch count fits`, `hookings fit`, `losses fit`, `landings fit`. [water.rs](../crates/sim/src/life/water.rs). |
| `Angling.traded/to_cooks/sold`; `WaterTally.hours/empty/caught[6][5]` | `u16`; `u32` | U16/U32 | Repeated transactions/attempts/catches, water totals shared by all players | Personal trade/sold saturate; water ordinary increments check. |
| `WaterState.stock`; `LocationState.pool`; `GameStock.head` | `u16` | Authored u16 stock≤U16 | Depletion bounded by availability; replenishment clamps to authored stock | Saturating depletion/regrowth/stock cap; no replenishment wrap. [water.rs](../crates/sim/src/life/water.rs), [game.rs](../crates/sim/src/life/game.rs), [combat.rs](../crates/sim/src/combat.rs). |
| `GameStock.low_days/longest_low`; Stalking `hours/taken/spoiled/hides/bones/sold_meat/sold_cured/sold_hide` | `u16` | U16 | Days/bouts/units over lifetime | Explicit saturation. [game.rs](../crates/sim/src/life/game.rs). |
| `GameStock.taken/spoiled` | `u32` | U32 | Shared kills/failed dressing across population | `kills fit` checked; spoiled uses ordinary `+=1`, requiring explicit port check. |
| `Shelf.used/used_out[REMEDY_KINDS]/packed/treated/made/bought/left/stowed/full_trips/ran_out/saved/aided/aided_out/lives`; `Shelf.restored` | `u16`, restored`u32` | U16/U32 | Lifetime remedy use/trips/aid and HP restored | Shelf totals explicitly saturate. [apothecary.rs](../crates/sim/src/life/apothecary.rs). |
| `Apothecary.trips/packed_for` | `u16` | U16; the next trip beyond it fails | Trip identity increments on departure; packed marker predicts the next trip; identities must not be recycled | Checked `trip identity exhausted` in departure, safe-place packing before belt mutation, and next-trip observation. The former wrap could mistake an old zero marker for packing for a new trip. Width and save layout remain unchanged. [apothecary.rs](../crates/sim/src/life/apothecary.rs). |
| `Casebook.dressed_own/dressed_others[5]/fight_dressed/town_dressed/infections/cured/staunched/limbs_taken/patients/foraged/forage_finds/kit_trips`; `forage_minutes` | `u16`, minutes`u32` | U16/U32 | Lifetime medicine activity | Explicit saturation. [medicine.rs](../crates/sim/src/life/medicine.rs). |
| `Works.made[5][5]`; `Making.graduates`; apprentice `Term.lessons`; praise count; house visits | `u16` | U16 | Lifetime crafting by kind/grade, graduated apprentices, lessons, repeated serving/visits | Explicit saturation. [crafting.rs](../crates/sim/src/life/crafting.rs), [apprenticeship.rs](../crates/sim/src/life/making/apprenticeship.rs), [served.rs](../crates/sim/src/life/served.rs), [houses.rs](../crates/sim/src/life/houses.rs). |
| `PlotState.sowings`, `Grown.qty`; `Crop.care/dry` | `u16/u16/u16/u8` | U16/U16; care≤1,000; dry≤U8 | Repeated sowings/provenance goods; care meter and consecutive drought | Explicit saturation/clamp. [garden.rs](../crates/sim/src/life/garden.rs). |
| `GardenTally.sown/tended/harvests/produce/lost[5]/recovered[5]/strays_spotted/strays_taken/strays_kept/seed_saved/cooked/brewed/remedies/made/eaten/sold/passed_to_cooks/passed_to_mixers/passed_to_others` | `u32` | U32 | All players' repeated quantities/actions, not bounded by 100 floors | Ordinary checked `+=` at individual operations, fatal Rust overflow. |
| `CountrysideTally.named_found/timed_found/mistakes/doubles_spotted/consumed/treats_taken/treats_wasted/driven_off/enraged/harmed/slipped` | `u32` | U32 | Repeated discoveries/consumption/encounters | Ordinary checked increments; no sampling proof. [countryside.rs](../crates/sim/src/life/countryside.rs) and its submodules. |
| `CounterTally.served/takings`; Counter.shift/opened; patronage Visit.day, Review.day/stars | `u32/u16/u32`; `u32/u8` | Counters U32; shift≤authored rule; day≤clock day; stars≤5 | Serving totals saturate, shifts/day/ratings values copied or bounded | Explicit saturation for totals; values check at authoring/resolution. [counter.rs](../crates/sim/src/life/counter.rs), [patronage.rs](../crates/sim/src/life/patronage.rs). |
| `Home.nights[4]/away`; arrears missed/owed; dwelling `stows_refused/storage_added`; regular evenings; tavern short_weeks/standing | `u16/u8`; `u8/u32`; `u32/u16`; `u8`; `u8/u16` | Corresponding width maxima | Lifetime nights/storage; consecutive absence/arrears/business use | Nights, away, arrears, storage and business counters explicitly saturate; standing clamps to 0–1,000 then narrows with `standing fits`. Home/tavern night identity has earlier named stop. [home.rs](../crates/sim/src/life/home.rs), [tavern.rs](../crates/sim/src/life/tavern.rs). |
| `Leisure.days/shaken_days`, earning days/count, minutes.1; course drink_return | `u16`; earning days`u8` | Width maxima; minutes is daily saturating total | Lifetime days; lifestyle qualification and nerve crossings can repeat | Explicit saturation. [leisure.rs](../crates/sim/src/life/leisure.rs), [nerve.rs](../crates/sim/src/life/nerve.rs). |
| Course `breaks[5]/holds[5]` | `u16` | U16 | One checked count per applied nerve response, across a lifetime | Checked panic `nerve test counter exhausted`; no saturation. [nerve.rs](../crates/sim/src/life/nerve.rs). |
| Course `armed/highest`, remainder; MarkGrade.grade; background/poor_sleep/unfed/collapse/wandering and leisure withdrawn/mourning deadlines | `u8/u16/u32` | Armed 5-bit mask≤31, highest≤5, grade≤authored levels; remainder<divisor; day≤clock day+u16 duration | Closed 5-level nerve contract; remainder after division, days from clock | Bit/remainder calculations fit given domain; ordinary minute deadline additions checked. |
| Guild `level/dues/missed_fees/grievance`; membership standing/standing_terms[5]; probation days | `u8/i16/u16` | Level ≤authored level count; dues, probation copied within their widths; standing bounded by configured calculation | Level index validated before increment; missed fees use ordinary checked increment and reset at downgrade threshold; grievance meter saturates; standing terms calculate in wider signed arithmetic then checked narrowing | Ordinary level increment must check before wrap; standing calculation checks and clamps as configured. [guilds.rs](../crates/sim/src/guilds.rs), [guild_admin.rs](../crates/sim/src/guild_admin.rs), [guild_politics.rs](../crates/sim/src/guild_politics.rs). |
| Guild `deeds[kind]/prestige` | `u32` | U32 | Count × authored weight, then sum all deed classes; no roster-only bound | Personal fame sum checks `guild name fits`; weighted deed narrowing checks `guild fame fits`; complete sum checks `guild prestige fits`; shelter penalty subtracts saturating to zero. [guild_admin.rs](../crates/sim/src/guild_admin.rs). |
| `Mind.candidate_reviews`; training attempt/goal/intention progression counters | `u8` and protocol types | Stored maximum or authored review threshold | Daily candidate persistence/method-step progress | Candidate reviews and failures explicitly saturate; intention step uses checked `bounded intention`. [mind.rs](../crates/sim/src/mind.rs), [methods.rs](../crates/agent/src/agent/methods.rs). |
| Trap `sprung/spotted/disarmed`; safe_until; boss/player wounds next identity/bled/damage/care | `u16`, `SimTime`, `u32/u16/i32/u64` | Width maxima; damage bounded by anatomy/HP where capped | Repeated trap traversal/wound care; injury IDs never reused | Trap counts/bled explicitly saturate; identity checked `injury identity fits`; damage/care formulas checked; future deadlines checked. [dungeon.rs](../crates/sim/src/dungeon.rs), [bridge.rs](../crates/sim/src/bridge.rs), [fighting.rs](../crates/sim/src/fighting.rs). |

The nested protocol values stored by these owners retain the same widths; a
subjective observation copies them and does not impose a narrower numerical
domain.

| Additional stored field | Type | Largest supported value / upper bound | Derivation | Overflow policy and source |
|---|---|---|---|---|
| Character `Sheet.age/budget`, sheet/whimsy/lifestyle trait levels; `HabitState.level`; item durability and mend quality | `u8/u16` | Age/budget U8; held trait levels 1–5; habit level 0–1,000; durability ≤authored durability; mend quality 0–1,000 | Sheet dealt once; levels and meters follow content bounds | Sheet budget calculations use checked i32 sums; habit gain and durability recovery clamp at their domain cap. [sheet.rs](../crates/content/src/sheet.rs), [conditions.rs](../crates/sim/src/conditions.rs), [bridge.rs](../crates/sim/src/bridge.rs). |
| `GoalStatus.target/priority`; intention utility; reason weight; assumption value | `i32` | I32 | Goal targets and utility come from authored calculations; reason is a checked contribution | Utility checks documented above; copied target/reason/assumption does not accumulate. [observation.rs](../crates/protocol/src/observation.rs), [scoring.rs](../crates/agent/src/agent/scoring.rs). |
| `GoalStatus.failures`, `IntentionStatus.failures`, candidate reviews | `u8` | U8 | Retry/failed plan counts can repeat indefinitely before an authored abandonment gate | Explicit saturating increment. [careers.rs](../crates/agent/src/agent/careers.rs). |
| Intention goal/step, pending step, goal-abandon condition, memory slot | `u8` | Goal index <3; executable step ≤8; other indices within validated authored list / memory | Existing fixed domain budgets, validated before use | Step increment checks `bounded intention`; oversized index fails validation rather than wrapping. [methods.rs](../crates/agent/src/agent/methods.rs), [observation.rs](../crates/protocol/src/observation.rs). |
| Raid meeting minute fact; action outcome col difference | `i32` | I32 | Absolute u32 time or difference of two u32 wallets may exceed the signed fact/receipt representation | Checked `meeting time fits fact`, `wallet difference fits`; full clock/wallet storage is not narrowed to make these observations fit. [social.rs](../crates/sim/src/social.rs), [verbs.rs](../crates/sim/src/verbs.rs). |
| `EvidenceStatus.repetitions/observed_remainder`; `HandedDown.hands`; learned day/last contact/last use/lesson day | `u16/u32/u8/u32` | Repetitions U16; remainder U32; hands U8; day ≤2,982,616 | Repetition and transmission histories; observed deed units are measured before `every` division | Repetitions saturate; observed units use checked `observed units fit`; handed-down hands increment saturates; calendar fields copy a day. [social.rs](../crates/sim/src/social.rs), [renown.rs](../crates/sim/src/renown.rs), [family.rs](../crates/sim/src/life/making/family.rs). |
| Accusation/posting weight; registry per-deed confidence sum; crime attempted day | `u32` | Weight U32; registry confidence ≤65,535×1,000 =65,535,000 per deed/person; day ≤2,982,616 | Living holders count at most once per deed; accusations may sum across distinct receipts | Accusation/posting totals checked; confidence sum fits u32 by roster bound; attempted day assigned. [crime.rs](../crates/sim/src/crime.rs), [renown.rs](../crates/sim/src/renown.rs). |
| `ChronicleValueType::Group.max`, lifecycle receipt historical participant count | `u16` / growable vector | 65,534 other roster members | Full u16 roster minus primary actor, deduplicated; replacements can make history larger than the current raid's 48 members | Roster-derived schema maximum and growable receipt actor list; restored current raid still enforces 48-member rule. This changes pack/story schema widths, not stored chronicle actor width. [definitions.rs](../crates/content/src/definitions.rs), [receipt.rs](../crates/sim/src/receipt.rs). |
| Curve active length and point coordinates | `u8`; eight `(i32,i32)` pairs | Active length 2–8; full I32 coordinates | Active points strictly ascending; unused decoded padding preserved | Constructor and every decode check `dy*(span−1)` fits i64; interpolated quotient checked. [fixed.rs](../crates/base/src/fixed.rs). |

## Fight state and loop arithmetic

A fight is an explicit state owner and its snapshot/carryover is persistent.
World minutes do not bound fight ticks, event count, or the number of effects
inside one tick. In particular, the event budget is a timeout rule, not proof
that every scheduled-event/UID/actor counter fits: one event can schedule many
other events. Full declared field widths remain the support boundary.

| Field / loop | Type | Largest supported value / upper bound | Derivation | Overflow policy and source |
|---|---|---|---|---|
| Battle `State.now`, occurrence tick/source/seq; `seq/next_event/next_uid`; clock generation/ready_at/reaction_delay; action start/resolve/counter; status until/nexttick/UID | `u32` | U32 | Local tick/causal sequence/identity widths; durations may exceed the remaining tick domain | Ordinary checked sequence/identity/generation increments; reaction recovery checks `reaction recovery fits ticks`. Some action travel/active addition explicitly ends battle as timeout on checked overflow. [engine.rs](../crates/battle/src/engine.rs), [statuses.rs](../crates/battle/src/statuses.rs), [state.rs](../crates/battle/src/state.rs). |
| Fighter `counter/nerve_counter/next_injury/moments[]/joined/frozen_until/nerve_berserk_until/immune_until`; releasedwork source generation/until | `u32` | U32 | Counts scheduled actions/nerve crossings; copied tick values | Ordinary checked counters, injury identity checked; copied tick values do not accumulate. [engine.rs](../crates/battle/src/engine.rs), [nerve.rs](../crates/battle/src/nerve.rs). |
| Fighter `dealt/mended`; gauge cur/max; part damage, gear integrity/quality; frozen offense worth/power/accuracy/tuned power/tuned accuracy/damage scale/quality; action debt | `i32` | I32 or authored gauge cap | Many impacts/heals can accumulate past maximum HP (damage/healing turnover), modifiers calculate before clamp | Ordinary checked per-stage additions/products, explicit meter clamps where written; aggregate dealt/mended can panic before battle ends. [pipeline.rs](../crates/battle/src/pipeline.rs), [effects.rs](../crates/battle/src/effects.rs), [stats.rs](../crates/battle/src/stats.rs). |
| Fighter kills/assists/rescues/tended/downed_for; knowledge pattern seen; wound bled; tempo turns | `u16` | U16 | Repeated fight activity | Kill/support counters ordinary checked; downed_for, pattern/wound bled/tempo turns preserve explicit saturation. [engine.rs](../crates/battle/src/engine.rs), [knowledge.rs](../crates/battle/src/knowledge.rs), [tempo.rs](../crates/battle/src/tempo.rs). |
| Known ability uses; status stacks; consumed item uses; resistance confidence; held node level | `u8` | U8 or authored stack/charge cap | Bounded charge/stack domains; repeated uses can reach U8 | Known ability uses/resistance explicitly saturating; item consumed counts are ordinary checked; stack/charge gate applies as written. |
| Fighter nerve_reprieve_until / setup/carryover reprieve ticks/remaining; wound care | `u64` | U64 | Difference/sum of battle/world ticks, with authored u32 tick rates | Checked / source-explicit saturation; never apply RNG wrap policy. |
| Gear grips/covered masks, fighter hands/band/slot/side, body part/clock/actor references | `u64` mask; `u8/u16` IDs | Mask 64 bits; declared ID maxima | Closed body/clock identity representation; bit position/actor count validated by battle boundary | Bit operations require valid indices; unsupported representation fails explicitly. [boundary.rs](../crates/battle/src/boundary.rs), [ids.rs](../crates/battle/src/ids.rs). |
| Anatomy capacity loop sums, flat stat terms, stacks, damage/bleed/transfer sums, notice/tide/net company sums | `i32/i64` | Storage width unless per-site checked bound | Content i32 terms can accumulate even when the final stat/gauge is capped | Must check every unproven sum/product before clamp. `abs(i32::MIN)` and negation also fail under Rust checks. [stats.rs](../crates/battle/src/stats.rs), [pipeline.rs](../crates/battle/src/pipeline.rs), [tempo.rs](../crates/battle/src/tempo.rs). |
| Batch/ingredient/pantry pledged quantity and selected item aggregate loops | `u16/u32/i64` | Quantity sums need width checks; pantry≤24rows, carried kinds≤48 | A same-kind ingredient can occur on several lines; no new recipe line cap | `ingredients_from` checked pledged addition can refuse `InvalidParams`; ordinary `sum::<u16>()` and `held.qty+=take` still check. [reckon.rs](../crates/model/src/reckon.rs). |
| Bundle normalized stacks/stocks/parts/graded loops; incoming/outgoing wallet+stock validation | `u32`, `i64` | Per-kind sums ≤width before failure; validated outcome ≤owner count width | `Bundle.goods` is growable, not assumed one entry per kind; can repeat same kind | Ordinary sums checked; col uses checked fold/refusal; receiving outcome validates count and carry, then checked mutation. [social.rs](../crates/sim/src/social.rs). |
| Weighted roll totals for fortune/weather/game/deeds/battle part/nerve entries | `u32/i64` | For≤65,535 authored rows×U16 weights:4,294,836,225≤U32; other row/weight widths need checked total | Counts bound only where the authored typed ID/domain actually provides it | Explicit checked roll total or ordinary checked fold; zero invalid total rejected before RNG range. [chance.rs](../crates/sim/src/chance.rs), [renown.rs](../crates/sim/src/renown.rs), [pipeline.rs](../crates/battle/src/pipeline.rs). |
| Gini n/sum/weighted/denominator/numerator | `u64/i64`, wide product | n≤65,535; sum≤281,470,681,677,825; n×sum≤18,446,181,123,756,261,375 (<U64); weighted≤4,611,545,279,865,323,520 (<I64) | Conservative `weighted≤n×sum` fits u64; the ordered-weight maximum `U32×floor(n²/4)` fits i64; scaled numerator needs about 73 bits | Gini’s u64 divisor wide primitive; no i64 denominator narrowing. [statistics.rs](../crates/analysis/src/statistics.rs). Exact bounds below. |
| Notability rarity weight/count/limit; known-by counts; `Parts` rarity/consequence/stakes/novelty/closure and followed-cause totals | `i64` | Rarity weight ≤I32::MAX+U16; event count ≤U32+1; rare limit ≤floor(65,535/10)=6,553; known-by ≤65,535 | Rarity product ≤(2,147,549,182)×6,554 =14,075,037,338,828 (<i64); cause propagation depends on the complete causal graph | Rarity ingress asserts its domains and its product fits i64. Cause totals use ordinary checked addition before the final consequence cap; the final capped score does not prove the earlier propagation safe. [notability.rs](../crates/analysis/src/notability.rs). |
| Population reporting sums of u32 money/HP/counters, u16 counts; per-person lifetime u64 ledger totals | `u64`, sometimes `i64` | u32 sum≤65,535×U32; u16 sum≤65,535×U16=4,294,836,225; u64 sum has no tighter bound | Roster bounds prove money/small counter sums fit both i64/u64; full u64 ledger sum can overflow at 2 people | Reporting folds/sum mustcheck u64 totals; ratio helper checks quotient even if the product is wide. [metrics.rs](../crates/analysis/src/metrics.rs), [worldlab](../crates/worldlab/src). |
| HomeCounts living/housed/sharing/counted; rent/inn/night sums; storage places/used/refused totals | `u32/u64` | Census counts≤65,535; paid≤65,535×U32; nights≤65,535×U16; storage totals may exceed U32 | People bound census; dwellings and per-store capacities bound storage only by their actual types | Census small counts safe; monetary/night totals fit u64; storage u32 sums ordinary checked. [home.rs](../crates/sim/src/life/home.rs). |
| Narration transient occurrence, sweep, exchange, carried-injury and failed-escape counts | `u32` | At most the recorded u32 event-identity envelope | Counts distinct eligible receipts or their groups; rescue pairs count only receipts admitted by the viewpoint, with no duplicate receipt increment | Checked addition or checked length conversion; a malformed larger log fails explicitly. Authored count thresholds remain `u16`; narrative counts are not stored world or pack fields. [reading.rs](../crates/battle-text/src/reading.rs), [narrate.rs](../crates/battle-text/src/narrate.rs). |
| Host vector length/byte/backing/offset/index counters | `usize/u64` | Platform allocation/representation limit | Memory capacity×element width must fit; no simulation capacity invented | Checked allocation/length/size conversion or ordinary Rust overflow; allocation failure stops the run. Platform storage is not a numerical game cap. [memory.rs](../crates/sim/src/memory.rs). |

## Bounds that permit unchecked arithmetic in the port

The population-only sum bound is 65,535×4,294,967,295 =
281,470,681,677,825 (<2^48). The analogous `u16` sum is 4,294,836,225
(<2^32). These prove ordinary census and wallet reporting sums fit `i64`;
they do not prove sums of full `u64` lifetime ledger cells fit.

For Gini, `n*sum` is at most 18,446,181,123,756,261,375, which is below
`u64::MAX` but above `i64::MAX`. The sorted weighted sum is maximized by
zero wallets followed by maximum wallets at the positive coefficients:
`u32::MAX * floor(n²/4) = 4,611,545,279,865,323,520`. Every individual
weighted term has magnitude at most 65,534×U32 =281,466,386,710,530.
Negative coefficients occur first; their cumulative magnitude has the same
bound as the positive sum. Thus all intermediate prefix sums fit `i64`,
including a flat maximum-wealth roster whose final weighted sum is zero.
The numerator times 1,000 is at most 4,611,545,279,865,323,520,000 and
requires the wide primitive. Integer inequality remains in 0–1,000.

An `i32*i32` product, including `i32::MIN*i32::MIN`, fits signed `i64`
(maximum 2^62). A product of two arbitrary signed `i64` operands fits signed
`i128` (maximum 2^126). These facts justify broader battle stat products and the audited wide quotient's internal representation;
they do not justify a narrower quotient or a sum of several results.

Calendar arithmetic uses `u64(minute)+1,080`, at most 4,294,968,375.
The day is ≤2,982,616. A calendar day plus any `u16` authored day duration
is ≤3,048,151, so those day counters fit `u32`. Multiplying that result by
1,440 to produce a minute deadline can exceed `u32` and must check.
Within a validated episode, an angling/stalking hour's start is no later
than the already checked activity end: `started + floor(minutes/60)*60 <= end`.
This permits those local hour-offset additions; it does not justify an
unvalidated restored activity or arbitrary future deadline.

There is no inferred bound on the length of a generic content term list,
`Bundle.goods`, retained history, or the number of causal events per tick.
Their accumulations need explicit width checks unless a narrower per-owner
rule above supplies a derivation. Do not turn allocation capacity into a
new simulation policy.

## Boundary regressions and evidence

[Sim owner boundary tests](../crates/sim/src/numeric_envelope_tests.rs) exercise
all 13 ledger mutation routes, ledger category totals, scheduler sequence,
episode and wake generation, full-width pantry and parts, wallet sale's last
col and refusal before mutation, intentional shop-total saturation, global
and local gate cells and derived denominators, diary/night identity ends,
signed personal-stat maxima, cognition review/lifetime/day accumulation,
stress-history narrowing, expedition identity/takings, and trip identities.
[Utility boundary tests](../crates/agent/src/agent/scoring_numeric_envelope_tests.rs)
exercise both signed ends of contribution narrowing and sum accumulation.
These set boundary state directly and execute the real operation, avoiding
centuries of activity or enormous allocations merely to reach a counter.

Existing exact numeric regressions remain relevant: `infection_numeric_tests`,
`rarity_numeric_tests`, Gini's 65,535-wallet tests, extreme stat/nerve reducer
checks, relief stage overflow, the full-`u32` meal-week regression, battle
boundary validation and capacity tests. The full-clock meal-week test remains
ignored by default because it allocates about 1.3 GB; its earlier evidence is in
[PORTABILITY.md](PORTABILITY.md), not rerun as part of this targeted handoff.

Focused commands (results recorded after execution):

```sh
/home/josh/.cargo/bin/cargo test -p a2-sim numeric_envelope -- --nocapture
/home/josh/.cargo/bin/cargo test -p a2-agent numeric_envelope -- --nocapture
```

The new tests cover each numeric owner/failure mechanism, not every occurrence
of an ordinary arithmetic instruction in every resolver. The source-linked
field tables explicitly classify those remaining occurrences as checked
panic or source-explicit saturation; they never infer them safe from runtime
samples. Final portability comparisons, full CI and full-year runs are outside
this change's requested implementation verification.

Trip identity regression baseline used the already-built sim test binary
`target/debug/build/a2-sim/a2bdbfd80c5f9a0f/out/a2_sim-a2bdbfd80c5f9a0f`,
compiled before the trip repair. Each of the three focused commands returned 101
with “numeric boundary must fail” (the required failure was absent):

```sh
target/debug/build/a2-sim/a2bdbfd80c5f9a0f/out/a2_sim-a2bdbfd80c5f9a0f numeric_envelope_trip_identity --nocapture
target/debug/build/a2-sim/a2bdbfd80c5f9a0f/out/a2_sim-a2bdbfd80c5f9a0f numeric_envelope_next_trip_observation --nocapture
target/debug/build/a2-sim/a2bdbfd80c5f9a0f/out/a2_sim-a2bdbfd80c5f9a0f numeric_envelope_packing_for_an_exhausted_trip --nocapture
```

The checked trip repair is an intentional behavior change at the identity end:
it prevents stale belt credit by stopping before a new trip or its predicted
marker can reuse zero. The three checks also stop a next-trip-dependent
observation of the exhausted state. Ordinary shipped outcomes before this
boundary retain their original arithmetic and widths. No long-run outcome
comparison is claimed from these synthetic boundary regressions.

Other explicit wrapping sites are not ordinary counters: medicine foul-zero
lookup and analysis grade indexing subtract one to produce a failed lookup;
analysis biography variation keys wrap for presentation; the agent's rent-week
phase calculation explicitly uses `wrapping_sub`. These existing operations
remain unchanged. They do not authorize wrapping any accumulated owner state.

The legacy market-price truth boundary was also reproduced before repairing its
unchecked signed cast. Running the same pre-repair test binary with
`numeric_envelope_market_mean --nocapture` returned 101: the mean at i32::MAX
passed, while the mean above it failed the regression because the requested
integrity panic was absent. The fix retains every u32 sample and the existing
floor mean; only an unrepresentable signed belief now stops explicitly. A
sample above i32::MAX may still participate in a lawful mean (for example
`[0,u32::MAX]`), so this does not impose a new sample-price cap.

Post-repair focused results (2026-10-10):

| Command | Result |
|---|---|
| `/home/josh/.cargo/bin/cargo test -p a2-sim numeric_envelope` | 23 passed; 4.90s rebuild and 1.10s test execution. |
| `/home/josh/.cargo/bin/cargo test -p a2-agent numeric_envelope` | 2 passed; 9.84s rebuild and 0.00s test execution. |
| Current sim test binary, `setting_out_and_coming_back_are_counted_and_a_belt_hung_on_the_road_is_nobodys_packing` | 1 passed, 2.05s; existing normal trip-credit behavior. |
| Current sim test binary, `a_belt_holds_what_is_carried_and_fought_with_one_kind_to_a_place` | 1 passed, 2.02s; existing belt validation/packing behavior. |

The first sim run had 22 passes and one incorrect assertion about the standard
library's debug spelling of a conversion error; it was corrected to assert the
local named diary failure. The initial agent test compile caught a test helper
using i32 for the authored u16 consideration weight; both the helper type and
this document's utility-product derivation were corrected. These were test
mistakes, not production failures. The final focused commands above passed.
There is no final CI or long autonomous comparison result for this handoff.
