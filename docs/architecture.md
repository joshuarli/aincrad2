# Architecture: the simulation core

This document specifies the kernel: time, scheduling, state layout, numbers,
randomness, the decide/apply boundary, determinism, storage, and budgets. The agent
model built on top of it is in [agents.md](agents.md). The crate graph and the table of
formats and versions are in [STRUCTURE.md](STRUCTURE.md).

## 1. Time

`SimTime(pub u32)` is minutes since t0 (`crates/base/src/time.rs`).

- `t0` is **day 0, 18:00**, right after the announcement that logging out is
  impossible. `day(t) = (t + 18*60) / 1440`, `minute_of_day(t) = (t + 18*60) % 1440`.
- There is no global tick. Time jumps from event to event.
- Adding a duration is checked: a deadline beyond `u32::MAX` panics with
  `simulation time overflow`. Explicit `u32::MAX` window sentinels are values, not
  saturated additions. The clock width does not remove narrower calendar or
  lifetime-counter limits; [NUMERIC-ENVELOPE.md](NUMERIC-ENVELOPE.md) records those.
- `SimInstant { minute, subminute_millis }` (fraction below 60,000) is the fine instant
  used by live sessions; conversion is checked.

Decisions happen at three timescales, but only the first is scheduled:

| Scale | When | What |
|---|---|---|
| Episode | an episode completes | resolve outcome, take the next step of the current intention |
| Instant | inside a decision | process inbox, send messages, speech acts (the `acts` of a turn cost no time) |
| Daily review | first decision after a day boundary | re-score goals, career check, belief/relationship decay, intention validity |

Career changes are daily review with strong hysteresis, not a separate clock
([agents.md](agents.md#4-careers)).

## 2. Scheduler

A single ordered queue of events keyed by `(time, seq)`, where `seq` is a global `u64`
incremented every time an event is scheduled. The pair is a total order, so processing
order is fully deterministic. The queue is a `BTreeMap<(SimTime, u64), EventKind>`, not
a `BinaryHeap`, so its serialized form is canonical: a snapshot restored mid-run hashes
and behaves exactly like the uninterrupted run.

| `EventKind` | Meaning |
|---|---|
| `Wake { player, generation }` | an episode is done, or a wait is woken |
| `CommitmentWindowOpen { id }` | a commitment's window opens; raid sign-ups form the raid |
| `CommitmentDeadline { id }` | settle anything still open |
| `TavernSession { location, slot }` | a gossip session ends: resolve all attendees |
| `BossReset { boss }` | boss whole again, a set time after the last failed attempt |
| `DayStart` | mend, the day's renown, crime, habit, life and group work, the front-stall check (`EndReason::Stalled`), prune cooldowns, replenish spawn pools, schedule the next |
| `ConditionEnd { player, condition, until }` | a condition has run its time |
| `GuildMeal { day }` | the day's guild-hall effects on members |
| `GuildMeetingDeadline { group, until }` | a guild meeting closes and is reviewed |
| `CookOffJudged { day }` | the day's cook-offs are judged and the feast shared |

Events that carry what they were scheduled for (`ConditionEnd`, `GuildMeal`,
`GuildMeetingDeadline`, `BossReset`) do nothing if that no longer holds when they pop.

**Cancellation by generation.** Each player has a `wake_gen: u32`. Scheduling a wake
records the current generation; starting a new episode or cutting a wait short bumps it.
A wake that pops with a stale generation is discarded. This is how `wait` is woken early
without searching the queue: a waiting player is woken when a message arrives or raid
formation includes it. A `wait` is otherwise capped by `max-episode-minutes`
(`rules/world/tuning.kdl`), like every episode.

**A condition ends by its own event.** Taking on a condition schedules one
`ConditionEnd` for the minute it runs out. When it pops, the player still holding that
kind until exactly that minute loses it, and if the condition names a `then` and the
player is alive, takes that on at grade 1. A condition replaced or renewed meanwhile
ends at another minute, so the earlier event finds nothing. Nothing polls.

**Groups act as one.** A party or raid episode is one episode: every living member
receives the same `Activity` (same `EpisodeId`), and only the leader's wake is
scheduled; completing it resolves the episode for all members at once. If the leader
dies, the surviving member with the lowest `PlayerId` becomes leader before decisions
are taken. When raid formation suspends a party, members who do not join the raid keep
their episodes and receive individual completion wakes at the original end time. A
proposal that interrupts a shared wait finishes the matching group episode for every
participant, then queues the leader first and survivors in ascending ID order. At a
stable boundary a living player's retained episode cannot end before the world's time;
invariant validation rejects overdue activity.

**Episodes never swallow an obligation.** When `apply` starts an action, its duration is
truncated so it ends no later than the player's *leave-by* time: the earliest open
commitment's window start minus believed travel time (`start_action` in
`crates/sim/src/verbs.rs`). A group's leave-by is the earliest of its members', so a
leader's 4-hour hunt becomes a 2-hour hunt if someone has a meeting. Atomic actions
(travel, make, repair, guide writing and copying, treating, picnic, the boss fight) are
rejected if they cannot fit their full duration. When a leave-by time has already
arrived, a nonzero `wait` still advances the clock: a player may knowingly miss a
promise, and its deadline settles the violation.

### The loop

`World::run_until(t)` and `advance_until_external()` (both over `advance_bounded`) stop
at the end time, at the end of the run, or when a decision is owed to an external
player. Each pass:

1. Stop if the run ended or a decision is pending.
2. If the decision queue is non-empty, take its first player and `decide_player`.
3. Otherwise pop the first event. Beyond the end time the clock stops there. Set the
   clock to the event's time and dispatch it: a current `Wake` completes the episode
   (the resolver runs against truth, for the whole group), settles commitments, and
   puts survivors at the front of the decision queue (leader first, then ascending
   `PlayerId`); the other kinds call their handler; a stale wake is dropped.
4. If everyone is dead, finish with `AllDead`.

`decide_player` is the only place controllers differ. It runs the daily review once
per day; an External controller sets `pending` and the world stops. Otherwise, up to
three times: review (career, goals, intention), record the changes in the chronicle,
`decide` (`a2_agent::decide_counted_view`), `apply`. The first turn whose action is not
rejected ends it and schedules the next wake; after three rejections the player waits
`rejected_turn_wait_minutes` (30, `crates/base/src/calibration.rs`).

Instant work is permitted while it makes finite progress. The scheduler counts
decisions since its clock last changed and panics after
`64 * max(retained_population, 1)` decisions in one minute (`DECISIONS_A_MINUTE_EACH`).
The budget is shared: one person may consume it, and the diagnostic ranks the last
decision makers with their latest turns. No per-person ceiling is added, since it would
change accepted cooperative wake batches. The counter and its minute persist with the
world so yielding or restoring cannot reset the guard; the diagnostic tail is transient.
A tripped ceiling is an integrity failure, not a `Wait`, an action refusal or a recorded
run end.

**Legacy laboratory lockstep.** An external controller is not called by the world.
`run_until` returns with `pending` set; the harness reads the observation, calls
`submit_external(player, turn)`, and runs the world on again. The loop is
single-threaded and strictly ordered, so at most one external decision is ever pending
([protocol.md](protocol.md) specifies the exchange, input log and rejection rule). In
this mode a fight by hand can also owe a choice inside an episode: the world tries the episode on a copy first; if a fight stops for want of a
choice, the question is put to the controller and the episode is ended again from its
start once it is answered, with every earlier choice replayed. How an encounter becomes a
fight is in [BATTLE.md](BATTLE.md) section 9.

### Live sessions and fine time

`a2_runtime::GameSession` is the transport-free execution root: it owns the `World` plus
pending normalized inputs, control generations, bounded plans and decision
opportunities. Hosts submit ordered normalized inputs and a permitted simulation
horizon.

- Pacing is one real minute per world minute and `battle_tick_millis` (calibration,
  1,000) per battle tick. CPU time and renderer speed never determine those conversions.
  The server paces with a monotonic clock outside the causal crates; an outage resumes
  from the durable horizon with a new wall anchor and never advances over the missing
  interval. Persistence fences every authoritative commit by owner epoch and expected
  position (`crates/server`).
- Live encounters retain the battle engine state and explicit episode continuations for
  hunting, travel, exposed gathering, stalking, and dungeon alarms and lairs; duels and
  assaults use the same retained owner through a typed settlement context. The bridge
  translates and settles; the engine owns mutable combat body and equipment while
  participants are engaged. Fine battle work interleaves with world events; whole-episode
  replay is only the laboratory mode. On a hostile interruption, safe rest earns only its
  elapsed recovery; unfinished atomic work is cancelled, its paid costs stay spent and
  its old wake is invalidated.

Inputs, plans, checkpoints and encounter ownership are in [protocol.md](protocol.md) section 9.

### Why event-driven

An agent hunting for three hours costs nothing for three hours. Decisions happen only
when an episode ends or something wakes a player, which leaves the budget for richer
cognition per decision.

## 3. State layout

One `World` owns domain state. No globals, no interior mutability, no caches that affect
results unless rebuilt deterministically. `crates/sim/src/world.rs` and `state.rs` are
the definition; the groups are:

| Group | Fields |
|---|---|
| Identity of the run | `seed`, `content_fp`, `battle_fp`, `time`, `seq` |
| Entities (`Vec` by ID, slots retained after death) | `players`, `items` (unique items only), `groups` (bands and registered guilds), `parties`, `raids`, `standing: CommitmentHistory` (all commitments and messages), `marriages` |
| Per content entity (index = content ID) | `locations`, `bosses`, `floors`, `market` (recent player-trade prices), `traps`, `rooms`, `waters`, `chests`, `dwellings`, `moments`, `game`, `garden`, `taverns`, `songs`, `batches`, `lots`, `apprenticeships`, `cook_offs`, `patronage`, `weather` and its history |
| Scheduling and history | `queue`, `decision_queue`, `chronicle`, `goal_events`, `career_events`, `wedding_events`, `fights`, `expeditions`/`told`/`outings`, `registries`, `propagation`, `storylet_cooldowns`, `input_log`, `pending`, `pending_battle`/`battle_inputs`, `ended` |
| Conservation and measurement | `money_initial`/`money_sources`/`money_sinks`, `tallies`, `ledger`, `work`, `combat_metrics`, `misinformation_metrics`: passive, never read by controllers |
| Live execution | `active_encounters`, `live_episodes`, `encounter_owners`, `encounter_boundaries`, the scheduler decision guard, `wallet_debits`, `external_consent` |
| Crime and renown | `crimes`, `violence`, the daily fame totals and series |
| Not saved (`serde(skip)`) | `content`, `battle`, `telling` (shared `Arc` packs; the telling pack's words are decided on by nothing and hashed by nothing), `links`, `traces`, `trace_player`/`traced`, the opt-in tuning trace, the decision scratch |

A `Player` holds identity and `controller` (`Heuristic` or `External(slot)`, which is
hashed state; what stands behind the slot is outside the world), `life`, `body`,
`activity`, `wake_gen`, party/raid/expedition/band references, wallet, inventory,
unique items, weapon and armor, skill slots (three; the third opens at
`third-slot-level`), traits with base and drift, proficiency, `mind`, `map`, `beliefs`,
`relations`, `standing` (bounded commitment and inbox references), quests, and the
domain structs kept by their owner modules: `renown::Renown`, `relationships::Romance`,
`fighting::FightingCarry`, `life::leisure::Nerve`, `whimsy`, `sheet`, `life::{Making,
Larder, Home, Apothecary, Medicine, Counter}`, `conditions`, `habits`, one `DayMark` per
day decided on, and passive cognition metrics. The world keeps the full commitment and
message histories; people hold bounded references into them. Those histories grow with
the run (a meal offered at a host's table is one commitment and one message whether
taken or not). Snapshots of an earlier `SAVE_FORMAT` are rejected rather than migrated.
Format 82 includes the run mode and barrier counters, the next ready minute, and a sparse
sequence of suspended turns. The sequence contains only pending actors, in ascending order;
restore rejects actors outside the population and turns with no ready decision. Serial
snapshots cannot carry suspended barrier turns. Worker budgets and active minute scratch
are execution state and are excluded; a restored barrier uses one worker until changed.
Encounter pools are allocated before company merges, with a keyed order for each seed,
minute and place. Copies record the slots they attempted; companies needing a rerun consume
only their assigned quota. Pool deltas and first-discovery writes are checked before any
company state is placed. A refused encounter attempt suspends the actor until the next
minute, then applies the configured rejection wait. Unused allocations stay available in
the pool for a later minute. Serial execution keeps its existing encounter resolver.
Water stock uses the same allocation. Each fishing hour reads the minute-start stock, and a
catch is granted by company, water, episode and hour, so a rerun keeps its original requests
and a failed bite that spends bait leaves the stock alone. A refused catch suspends the party
leader; members wait for that turn instead of deciding alone in the same minute.
A company is everyone joined through active raids and parties, led by its lowest raid leader,
else its lowest party leader. A write that touches one person (learning, witnessing, strain,
ease, presumption, relationship feedback) made outside that person's company, or by the
barrier between companies, waits in the barrier inbox and is received inside the person's
company at the start of the next minute, before it decides. The delivering company's own
people take their writes at once. Companies with only writes to receive share a copy, 32 to
a copy in leader order. Serial execution applies every write at once.

**Conditions and stats.** A person holds at most one condition in each of seven slots
(`meal`, `drink`, `stimulant`, `mood`, `sleep`, `bleeding`, `infection`) and at most
`MAX_UNSLOTTED_CONDITIONS` (3) with none, `MAX_CONDITIONS` (10) in all.
`World::apply_condition` puts one on from now for its authored minutes: into an occupied
slot it takes the occupant's place; an unslotted kind already held is renewed; a fourth
unslotted one replaces the one ending soonest (lowest id on a tie). The dead take on
nothing. `World::stat(player, stat, base)` is the one reader of a person's stats:
`floor((base + flats) × max(0, 1000 + scales) / 1000)` over the modifiers of everything
the person holds (`a2_content::stats::modified`), which is `base` when nothing touches
the stat. Rates (fatigue, rest, mending, stress, warmth, skill speed, habit gain) are
read at base 1000 and applied as a permille share of the tuning number at the point of
use. `ModifierTotals::collect` aggregates the same sources once per query; fight
attribute flats are clamped per source.

**Habits.** `World::use_habit` raises a habit's level by its authored gain (scaled by
`habit-gain`, capped at 1000) and marks today; past `MAX_HABITS` (4) a new habit takes the
place of the one with the least hold. At each day start every living person's habits fall
by the authored fade; a habit not given in to for `dry-days-to-clear` days is dropped;
one at or above `dependence-at` and dry for `withdrawal_hold_after_days` (world physics)
puts its `without` condition on the person.

### Expeditions

An `Expedition` (`crates/sim/src/expedition.rs`) is one group's outing beyond a safe
place: it begins when a group starts walking from a safe place to one that is not
(`start_action`), and ends when the last of its people stands in a safe place or is
dead. It is the one record of "what happened on that trip": a chronicle event, a kept
fight, an action and a person each carry `expedition: Option<ExpeditionId>`, stamped
where they are made.

- **While out** it is whole: when and where from, the furthest place and labyrinth depth,
  leader, what it set out as (`Band`: alone, a party, a raid against a boss), its purpose
  (the method of the leader's intention at departure; recorded, never read by a rule),
  members and lost, how it would end if it turned home now (`Ending`: home, turned back,
  fled, wiped out, boss fell), a fixed `Tally`, and a `Detail` (each place with its
  minute, and an ordered log). `World::record` writes log lines by chronicle kind, so
  nothing out there needs a hook of its own. A log holds at most `log-entries` lines and
  counts what it had no room for.
- **When it ends** it is counted in `World::outings` (`OutingCounts`: by size, depth and
  ending, with fights, dead, minutes and col) and weighed by the `expeditions` block's
  weights.
- **One that weighs nothing** (a walk between towns, an hour's hunting) is then its count
  and no more, though its chronicle events still carry its id. Keeping a header for every
  outing would grow with the run.
- **Of the rest**, the `kept` heaviest keep their record without the detail, and the
  `told` heaviest of those keep the detail too; among equals the oldest goes first.
  `World::expeditions` is ascending by id and holds exactly these and the ones still
  out; `World::told` lists those with a log. The bounds are in
  `content/rules/world/expeditions.kdl`.

`World::expedition`, `expeditions_of_raid`, `expedition_of_fight` and
`expedition_of_event` find them. A group that parts while out stays one expedition until
each is home; two groups that meet out there stay two, and a shared fight is in both
logs. Every attempt on a boss, floor boss or field boss is kept for good and counts
against no bound.

### Traps, hidden rooms and chance

`crates/sim/src/dungeon.rs` is what a wild place has waiting beyond its creatures. It is
all content (`rules/world/dungeon.kdl` for the kinds and numbers, `floors/<n>/dungeon.kdl`
for what is where) and no new verb: it happens to a group through the two things people
already do in a place.

- **Walking in** (end of a `travel` into a wild place, `World::walk_into`): each armed
  trap is noticed or sprung in table order (odds: best searching reach in the group plus
  `notice walking=`, less the trap's difficulty); a noticed trap is gone round. Then at
  most one of the place's chance events happens, the first whose odds come up.
- **Searching** (end of an `explore` not driven off, `World::search_dungeon`): the same
  traps at `notice searching=`; a noticed one is made safe by whoever has the reach its
  kind asks, for `rearm-minutes`. Then each hidden room off the place is looked for as a
  hidden way is: best reach plus 1000, less its difficulty.

A sprung trap does what its kind says to one of the group: hit points, fatigue, a
condition, an ordinary wound (made by `trap_wound` as a fight's aftermath makes one), and
for an alarm one more fight with the place's creatures. Some traps do no harm and strain
the nerve of everyone there instead ([STRESS.md](STRESS.md)). A death is laid to the trap
(`DeathCause::Trap`). The chance events are not storylets: they happen to a group, and the
meeting in the dark is resolved the same way for both groups at once. A labyrinth level
is an ordinary place (`crates/content/src/labyrinth.rs`).

**Where a trap or a room is, is a fact** (`trap-set`, `hidden-room`, each with a truth
function and a price). Everyone there when one is noticed, sprung or found holds it as
observed; it is told, sold and written into guides by the machinery every fact uses; and a
trap someone in a group holds to be set is looked for and found. State: `World::traps`,
`World::rooms`; draws are `RngTag::Trap`, `Room`, `Chance`, keyed by episode and by trap,
room or place. A trap's or lair's fight takes its place among an episode's fights past
every encounter an hour's hunting can hold, so it resolves the same whoever else fought
that hour.

### Recording and consequences

Every chronicle event goes through `World::record`, which checks it against its kind's
schema (roles and typed fields), stamps its expedition, writes the expedition's log line
and applies the kind's **consequence lines** in content order: `strain` and `ease` on a
role's nerve, `deed` for renown, `karma` and `luck`. A role that is a group applies the
line to each member. A resolver records what happened and the kind says what that does to
the people in it; adding a consequence is a content change. Some strain stays in its
resolver where moving it would change mutation order (witnessed death after inheritance
and trait drift, near death, daily and rent strain). A broken promise passes its precise
break reason to the consequence loop as transient context; it is not saved.

Native receipt fields are defined once in `content::native_chronicles` and expanded into
both the pack's expected schemas and `sim::receipt::Receipt`; Rust checks each field
type against its declared domain and group bound. Pack compilation and loading reject a
native schema that differs from that contract; runtime checks still validate dynamic
entity IDs and causal order.

### Collections rules

- Entity tables: `Vec<T>` indexed by ID. IDs are never reused.
- Small per-entity sets: bounded sorted `Vec`; sparse causal maps: `BTreeMap`.
  Build-once ordered indexes with sparse IDs use sorted `Vec` and binary search.
- `HashMap`/`HashSet` are banned in the causal crates (`base`, `content`, `protocol`,
  `model`, `agent`, `sim`, `runtime`, `battle`; `make lint-banned`). Read-side analysis,
  narration, story recognition and tools may use `hashbrown` for lookup-only indexes.
  Hash order never selects an outcome, assigns an ID, orders evidence or enters
  serialization; observable iteration is sorted explicitly.
- Any iteration over a set of players that can affect results is in ascending `PlayerId`.

## 4. Identifiers

Every ID is a `#[repr(transparent)]` newtype with `Ord` and no arithmetic, defined in
`crates/base/src/ids.rs`. Two families:

- **Content IDs** (compiled, `u16`): `LocationId`, `EdgeId`, `MonsterId`, `BossId`,
  `ItemKindId`, `SkillId`, `FactKindId`, `GoalKindId`, `CareerId`, `MethodId`,
  `ChronicleKindId`, `TraitId`, `StoryletId`, `ConditionId`, `RecipeId`, and the rest of
  that file. Assigned by Cardinal and regenerated in `ids.lock` in deterministic source
  order. They are dense within one fingerprinted pack; deleting authored content leaves no
  tombstone. A changed pack may renumber IDs, and snapshots reject a mismatched content
  fingerprint. The legacy append-only enforcement is disabled outside its own tests.
- **Runtime IDs** (`u32`): `PlayerId`, `ItemId`, `GroupId`, `PartyId`, `RaidId`,
  `CommitmentId`, `MarriageId`, `MessageId`, `EpisodeId`, `EventId` (chronicle),
  `FightId`, `WorkBoutId`, `ExpeditionId`, `LotId`, `PostingId`. Allocated from monotonic
  counters and never reused. Most are the index of their table; records dropped when they
  stop mattering (ended expeditions, unkept fights) are found by id. Players and items
  keep their `Vec` slot after death or destruction, so history can reference them within
  a run; removed authored content definitions need not be retained.

Behaviour that is code is a Rust enum, not an ID: the proposal kinds
(`a2_protocol::Proposal`), duties and `ReasonRef`. Content supplies their numbers by name.

## 5. Numbers

No floats in the deterministic crates (`make lint-floats` bans the tokens `f32` and
`f64`). Types are in `crates/base/src/fixed.rs`:

| Type | Repr | Range / meaning |
|---|---|---|
| `Permille` | `u16` | 0..=1000. Probabilities, confidence, trait values, skill proficiency |
| `Signed` | `i16` | -1000..=1000. Relationship dimensions, trait drift |
| `Score` | `i32` | Utility, ×1000 scale. Saturating adds |
| col | `u32` per wallet, `u64` for world totals | Money. There is no newtype |

Fights use the battle engine's own integer quantities ([BATTLE.md](BATTLE.md)); a world
fact such as a zone's danger or a boss's level is an `i32`.

Helpers are floor-rounding and panic on overflow: `mul_pm(x, p)` = floor(x·p/1000),
`mul_div`, `ceil_div` (so positive work never rounds to zero time), `lerp(a, b, t)`. Their
exact contracts, the wide variants and supported domains are in
[PORTABILITY.md](PORTABILITY.md).

**Curves.** A `Curve` is 2 to 8 `(x: i32, y: i32)` points with x strictly ascending,
evaluated by linear interpolation with `mul_div` and clamped at the ends. Construction
and deserialization require each adjacent segment's `dy * (span - 1)` to fit `i64`.
All non-linear shapes (bells, thresholds, diminishing returns) are authored as curves in
content. There are no `exp`, `log`, `pow` or `sqrt` calls anywhere.

## 6. The decide/apply boundary

The native agent's **view** is a borrowed `AgentView`, built by the world's observation
code. External controllers receive an owned `a2_protocol::Observation` with the same
subjective fields. Both hold only:

- the agent's own state (body, wallet, inventory, skills, mind, commitments);
- its beliefs and relationships;
- **perception** of its current location: which players are visibly present (levels,
  equipped weapon kind and visible upgrade level), which system vendors and quest givers
  are here, and its own inbox;
- the opportunities its own offer storylets found.

A view carries ids, not names; whoever shows something to a person looks the name up
(`World::player_name`, `content.<kind>[id].name`). Static content tables every player
could know (item stats, verb definitions) are read from the pack beside the view, never
from the world.

There is no path to truth about anything not perceived. `a2_agent::decide_view` takes
`(&AgentView, &Content)` and does not import `World`. The production dependency graph of
`a2-agent` cannot reach `a2-sim` (checked by `battlelab check`, dev-dependencies
excluded) and a compile-fail doctest in `a2-agent` shows production code cannot import
`a2_sim::World`. `a2-model` owns the view and the plain state and reckonings that
decisions and resolvers share, and cannot reach `a2-agent` or `a2-sim`. Native decisions
borrow inventory, skills, beliefs, relationships and memories; large `SelfView` statuses
use `Cow` backing so converting an owned observation or reopening a frozen perception
borrows existing storage. The text client serializes the owned `Observation` adapter.

Both adapters apply the same local attention limit before building expensive
perceptions. Visible living members of the observer's active party or raid, bandmates,
friends, open commitment counterparties, obligation holders and unread-message senders
always remain. The `local-attention-strangers` curve limits other visible people
(32 in the shipped pack); a keyed observer/day draw (`RngTag::LocalAttention`) samples
strangers without changing world state, ordered by ascending player ID. The limit changes
which strangers can prompt social choices and adds no persistent state.

A `Turn` is up to 32 instant `acts` plus one time-consuming `action` or `Wait`
([protocol.md](protocol.md)). `apply` validates each act and the action against truth.
Invalid requests do not panic; they fail with a `Failure` reason that is fed back into the
agent's next view and into replanning (and, for external controllers, returned over the
protocol). Example: an agent believes a smith is in Tolbana and travels there; the smith
is dead; the `propose` act fails with `TargetUnavailable`, and perception corrects the
belief.

## 7. Conflicts

Events are processed one at a time in `(time, seq)` order, so most conflicts resolve by
"first processed wins" with a recorded reason:

| Conflict | Rule |
|---|---|
| Two acceptances for one party slot | first processed wins; the second gets `PartyFull` |
| An item promised to two buyers | whichever exchange settles first; in the other, the seller's obligation becomes `Broken(GoodsUnavailable)`, a betrayal, deliberately |
| Two raids aiming for one boss | the first to enter the boss room fights; the second finds it occupied (`BossEngaged`) and waits or leaves |
| Last-attack bonus | whoever of the living struck the blow that ended the fight, by the fight's own record; failing that the largest share of damage, ties to lowest `PlayerId`. No draw is made |

Tie-breaks always end in ascending ID order. Hidden random selection is used only where
the fiction is genuinely random (drops, hits), always from a keyed stream.

## 8. Randomness

`a2_sim::rng::stream(seed, RngTag, a, b) -> Pcg32` (re-exported from `a2_base::rng`).

- **Keying** (`stream_key`): `key = seed ^ splitmix64(tag) ^ splitmix64(a).rotate_left(17)
  ^ splitmix64(b).rotate_left(41)`; the stream is `Pcg32::new(key, splitmix64(key))`.
  `RngTag` is an append-only enum; discriminants never change.
- **Generator**: an in-house PCG32 (PCG-XSH-RR 64/32) with its own test vectors. `rand` is
  not used, since its algorithms are not stability-guaranteed across versions.
- **Draws**: `roll(p: Permille)` is `(next_u32() as u64 * 1000) >> 32 < p`; `range(lo,
  hi)` is Lemire's method with rejection.
- **Tags** name the purpose (`Encounter`, `Drop`, `Upgrade`, `Gossip`, `BattleSeed`,
  `Weather`, `Forage`, `Trap`, `Moment`, `Break`, `LocalAttention`, `Crime` and the rest
  of the enum). `Combat`, `Boss` and `LastAttack` are no longer drawn from (fights have
  their own seeded streams under `BattleSeed`) and stay because discriminants are
  append-only. Typical key: `(Encounter, player, episode_id)`.

Keyed streams mean a new draw in one system never shifts another's results, so A/B
experiments compare like with like (common random numbers).

**Chance that favours or harms a person** goes through one gateway,
`World::chance(kind, person, a, b, odds) -> Drawn` (`crates/sim/src/chance.rs`). Each
kind of such draw (a drop, a find, a bite, a grade, a wound going bad, a trap's notice, a
hidden room, who is taken) is a `chance-draw` row in `rules/world/chance.kdl` naming its
`RngTag`, which way is good (`success`, `failure`, `higher`, `lower`, or `choice` for a
weighted or victim pick) and its karma lean. The gateway opens the row's stream, shifts
the odds by the person's karma times the lean (bounded by the karma limit), draws, and
returns the value with the odds it was drawn at, so a page can say how much luck moved
it. A site that draws several times keeps its generator through the gateway
(`ChanceStream`). Draws with no person on either side (weather, names, spawning, market
prices, population generation, subjective offer sampling) keep their own streams.

## 9. Determinism

`code version + content fingerprint + seed + input log` reproduces a run bit for bit.

| Risk | Mitigation |
|---|---|
| Floats, libm differences | no floats; curves are integer tables |
| Hash iteration | hash tables banned in causal crates; read-side lookup indexes preserve explicit output order |
| Parallelism | independent work uses scoped standard-library workers (`a2_base::native_parallel`: at most four by default, or `A2_WORKERS`), results collected in input order; nested work stays on its worker. A barrier advance keeps one scoped crew up for all its minutes rather than starting threads for each batch. The scheduler and causal mutation are serial |
| Event ordering ties | `(time, seq)` total order |
| Planning ties | candidates sorted by `(score desc, id asc)` |
| RNG algorithm drift | in-house generator with test vectors |
| Serialization | `postcard` over `serde`; struct field order is the format; sorted containers only |
| Wall clock | banned (`make lint-banned`: no `std::time`, `Instant`, `SystemTime`, `thread::spawn`) |
| Pointer/address-dependent behavior | none (no `Rc` identity, no sorting by address) |
| Platform integer widths | only fixed-width types in serialized or hashed state; no `usize` |
| External players | every submitted `Turn` is logged with `(time, seq, player, attempt)`; whether the harness is live or replaying is outside hashed state |
| Snapshot restore | queue is a `BTreeMap`, so restored state serializes identically |

**World hash**: `blake3` of the snapshot bytes: magic `A2SV`, `SAVE_FORMAT`, then
`postcard(World)` without the `serde(skip)` fields.

**Snapshot validation.** Restoring validates every state invariant
(`World::validate_invariants`). Full validation walks the chronicle in order: a cause must
name a strictly earlier (time, ID) pair in the preceding prefix. Each commitment also
retains its earliest receipt ID, set before consequences run, so recording checks causes
in constant time while full validation checks that ID against the ordered pass.

**Verification.** `cargo xtask determinism` (`make determinism`) builds worldlab and
battlelab in release, then runs each determinism seed (1, 2, 3, 42, 1337) of
`worldlab run --day-cap 90` twice in separate single-worker processes (on at most cores minus two workers, also under `make ci`) and requires equal hashes, and
does the same for the digests of every battle scenario marked for it
(`battlelab digests`). It compiles the content tree on every run, so the compiler is
inside what must repeat. No hash is stored, so a failure always means real
nondeterminism. `worldlab batch` also re-simulates every run and replays it from its
snapshots and input log, requiring both to reach the saved hash. Behavior drift is judged
separately with multi-seed `worldlab batch` and `worldlab compare`. `make ci` runs the
whole gate, including `battlelab check --docs` (every crate named in the layout blocks of
`AGENTS.md` and `STRUCTURE.md`).

## 10. Storage tiers

| Tier | Content | When | Who reads it |
|---|---|---|---|
| 0 | `meta.json` (seed, content and battle fingerprints, executable digest, players, day cap, profile, floors completed, end reason, final hash), the immutable release, and the input log | always | replay and analysis |
| 1 | initial snapshot: full `World`; daily, final and floor checkpoints: the world without its chronicle and propagation records, the length and digest of each history's prefix, and a body digest | initial state, elapsed-day boundaries, floor completions and the end | replay, worldlab |
| 1 | weekly aggregate state, prices and classified flow differences | initial state, elapsed-week boundaries and one replaceable final checkpoint | worldlab inspection |
| 2 | chronicle: significant events with reason codes; fight records; propagation records; derived typed story matches (never read by the simulation) | always, bounded | biographies, worldlab |
| 3 | decision traces with full consideration breakdowns | on demand, by replaying between two snapshots with a trace player set; `history` replays the ones its page links to and `keep-decisions` stores them | worldlab only |

A run lives in a directory (`crates/worldlab/src/storage.rs`):

```
runs/<name>/
  meta.json          seed, fingerprints, executable digest, params, floors, end reason (RUN_FORMAT)
  release/           immutable manifest, build recipe, calibration and six packs
  inputs.log         length-prefixed postcard frames, one InputRecord each; empty if no externals
  snapshots/d000.bin … dNNN.bin, floor-NN.bin, final.bin
  weekly.bin         checksummed aggregate samples; completion binds the final world hash
  chronicle.bin  fights.bin  propagation.bin                 Tier 2, kept apart for fast queries
  peak-state-bytes.txt                                       peak of the memory bound
  story-log.bin  observations.json                           derived by a load and kept by `history`, bound to its executable and the final hash
  decisions.bin      optional: the Tier 3 scoring a history links to (`worldlab keep-decisions`)
  tuning.bin         optional: the opt-in tuning trace
  decisions-replayed.bin  economy-days.bin   derived by a history render and bound to its executable; safe to delete
```

The chronicle and the propagation records are append-only and are the bulk of a long
run's state, so they are stored once, in `chronicle.bin` and `propagation.bin`, and no
checkpoint holds them. While a run simulates, `ChronicleLog` seals its old events every two days
into compressed segments of up to 65,536 (`World::seal_chronicle_older_than`): only the events of
rare kinds and those the world's state still names stay resident, which is all the simulation reads
by reference, and `ChronicleLog::held` reads the sealed ones back for the hash, snapshots, checkpoint
digests and the saved history. A floor's checkpoint is written as its boss falls
(`World::run_until_floor_falls` stops once that minute has settled), so saving a run replays nothing. `World.propagation` uses `PropagationHistory`, which seals 4,096
records into independently compressed chunks. Company copies share both the chunk table and
the unsealed prefix, append their own suffix, and return that suffix for placement at the barrier.
After the copies are gone, the world takes back its unsealed prefix. Its sequence serialization remains the
flat `Vec<PropagationRecord>` sequence, so snapshots and `propagation.bin` keep their
existing postcard bytes. The in-memory field's Rust type changes. A daily, final or floor
checkpoint (`A2C2`) is a head (the world's
`SAVE_FORMAT`; for each history, its length at that moment and the BLAKE3 digest of its
items' postcard encodings, one after another; the BLAKE3 digest of the body) followed by
the body, the postcard `World` with both histories empty. Its size follows the live
state, not the run's past; what still grows in it is live state that changes in place
(commitments and messages in `standing`, and the people). The run's writer feeds each history's digest only what
was appended since its previous checkpoint and hashes only the body, so writing one costs
the day's growth plus the live state (the final checkpoint is written by that same writer, and a
floor's by a writer that shares the run's digests); nothing hashes the complete world while the run
goes on. Restoring checks the body digest, takes each prefix from the stored history
(the run's, or a live world's that went on from the checkpoint), refuses it unless its
digest matches, so an altered or wrong history cannot become a replay boundary, and
validates the reconstructed world (`World::restore_decoded`: native functions, pack
fingerprints, runtime link rebinding and every invariant, without an extra serialization
round trip). The final world restored from its checkpoint and both histories must have
`meta.json`'s final hash, which saving and loading each compute once and share with the
weekly series' completion check. Each floor's entry lists its world's hash and its
checkpoint's digest (BLAKE3 over the magic and encoded head, which names the body digest
and both prefix digests, so it stands for the complete world the checkpoint restores to);
loading requires the floor checkpoint to have that digest instead of hashing the floor's
world again. The floor hashes, the final hash and the weekly completion are the
complete-world hashes a saved run keeps. Loading digests the floors' history prefixes on its
one pass over each stored history, so floors cost no further digesting.

A reader that needs only a day's live state (a history's daily economy) reads days with
`read_saved_days`: each checkpoint's body digest and both prefix digests are checked
(prefixes in day order, so the histories are digested once), and the minute, seed,
population and inputs must be the run's, but the histories are not attached, the run's
already-bound packs are shared rather than rebound, and the invariants the run validated
before writing that state are not validated again. Such a state never leaves the reader and
is never a replay boundary; replay, `saved_day` and floors take the full restore. The initial snapshot
`d000.bin` stays a complete `World`. `chronicle.bin` stores the history through the lossless `A2CH` codec: a
version and content fingerprint, first-appearance dictionaries, reversible integer
distances for times and causal references. Version 4 compresses the complete encoded
payload with Zstandard; the bounded reader also accepts DEFLATE version 3 and
uncompressed version 2 files and rejects decoded payloads above 512 MiB and trailing
compressed bytes. Dictionaries live outside `World`; canonical
serialization and hashing are unchanged, and only the initial snapshot keeps the raw
chronicle.

Run output paths must be new directories. Loading a run checks `RUN_FORMAT`, both
fingerprints, the final hash, each floor's checkpoint digest, the input log against the final snapshot, and the weekly
series' identity, cadence, balances and completion, and refuses on any mismatch. Runs and
snapshots are not migrated across format versions ([STRUCTURE.md](STRUCTURE.md#4-the-contracts)
lists the current ones); a run needs the immutable release stored within it. The release
loader verifies bounded payloads, every pack owner's invariants and cross-pack links
before execution. Read-only inspection can examine a compatible archived release from
another engine; replay requires matching engine semantics and actual state reproduction
([RELEASE-WORLDLAB.md](RELEASE-WORLDLAB.md)).

Tier 3 is regenerated by replay, so it needs an executable that behaves as the one that
recorded the run. worldlab does not infer that from an identity: before a trace or an
intermediate state it replays from the snapshot before the requested span to the next
recorded state and requires the stored hash, refusing with both hashes otherwise.
`verify` replays the whole run to its final hash. `meta.code` is archival: the BLAKE3
digest of the executable that wrote the run. It names one compiled program (toolchain,
profile and features included) and is never a replay guard; two builds with different
digests may still reproduce each other's runs.

### Fidelity and retention

Lossless encoding, grouping and lossy compaction are all permitted; keeping every
intermediate historical receipt is not an invariant. A retention policy must state what
stays exact, what is summarized and what is discarded, and report its cost and its effect
on causal explanations and biographies.

Authoritative current state, the subjective evidence decisions use, active commitments
and the seed/input record for replay stay exact. Consequential events keep causal
anchors. Grouped history records its time range, participants and aggregate meaning
honestly, without inventing an individual event or redirecting a reference to unrelated
history, and must first account for references held by items, relationships,
commitments, stories and replay checkpoints. Grouping and eviction follow deterministic
domain rules and simulation time; their policy belongs to the versioned run inputs, and
camera activity, wall clock, allocator pressure and machine load cannot change a run. A
change to retention or history semantics is a contract change.

## 11. Memory budget (per player)

The budget is **< 384 KB (393,216 B) of resident state per player**, measured as an
allocation bound ([the gate](worldlab.md#success-criteria)); chronicle backing is
measured separately. This section lists each piece of per-agent state and its bound.
**Every change that adds per-agent state adds a row.** Inline sizes are `size_of` on the
64-bit native target; the tests in `crates/sim/src/memory.rs` (and `guilds/tests.rs`,
`state.rs`) assert those marked (T), and they differ on other targets. Collection backing
is capacity × element size plus nested owned allocations. Bounds named in `kebab-case` are
authored in content; capital names are code constants.

### Inline in `Player` (4,232 B total, T)

`Player` vector capacity × `size_of::<Player>()` counts this storage once, including
retained slots of the dead. Nested collection capacities are separate backing, listed in
the next table.

| Component | Inline | Notes |
|---|---|---|
| `Mind` | 1,176 B (T); controller `MindStatus` 1,168 B (T) | `FixedVec` inline arrays are resident even when empty: ≤3 goals, ≤8 intention steps, ≤4 assumptions, ≤3 reasons; careers, goals and methods hold IDs; repeat conditions are fixed `a2_base::Condition` values with no string backing. Also inline: recent shock (`ShockStatus { event, time }`, 8 B), paid knowledge sales (`KnowledgeSales { week, count }`, 8 B) and an optional 8 B decision receipt |
| `Larder` | 376 B (T) | pantry, followed-lot, praise, counter-visit and bad-serving handles; angling; stalking tally; countryside counters; optional sitting; optional dish name |
| `Making` | 272 B (T) | stocks, part counts, known-recipe handle, production bookkeeping, apprentices graduated, optional brewery place |
| `Nerve` | 344 B (T), with `Course` 192 B (T) | stress, leisure, mourning, marks |
| `FightingCarry` | 144 B | injuries, build (72 B), equipment, life, blood, stabilization |
| `Activity` | 104 B (T) | 40 B action, 40 B `EpisodeAttribution`, optional `ExpeditionId` |
| `Apothecary` | 112 B (T), `Home` 36 B (T), `Sheet` 32 B (T) | |
| `Option<Membership>` | 68 B (bound ≤ 80, T) | group, receipt, weekly earnings, join time, standing, terms, private backing, attack order, grievance provenance; reserved, not one of the eight ordinary work refs |
| `Romance` | 112 B | marriage reference, three handles, consent reservation, recent invitation/care times |
| `Renown` | 184 B | karma and ceiling, eight optional 12 B fortune receipts, cursors, handles |
| `Map` | 48 B (T) | two bit lists, see below |
| `Standing` | 48 B | two vector handles |
| `IncidentStore` | 48 B (T) | two vector handles: the incidents and, beside each, the event it was learned at |
| Impressions | 24 B (T) | one vector handle: what the incidents add up to, as last read |
| `Counter` (`Option`) | 72 B | house, stall or bar; `None` for most people |
| `ArmorLoadout` | 40 B | five optional item IDs, no heap |
| Wealth history, drift review day, wealth-loss latch, `Gender`, cognition metrics | `[u32; 7]`, 4 B, 1 B, 1 B, 136 B | cognition metrics grow by backing only (below) |

### Per-player backing

| Component | Backing bound |
|---|---|
| Beliefs | `belief-limit` (480 shipped; structural ceiling `MAX_BELIEFS` 768), per-kind caps (deed and luck beliefs 24 each). Eviction chooses victims before inserting, so a full cap triggers no temporary growth; gradual growth reserves 32 belief slots at a time. Evidence per belief: original observation time, one known root plus four supporting roots, the latest delivery identity plus four recent receipt keys, a saturating repetition count, personally observed deed units; auditor-only origin and the 8 B event that taught the belief never reach a controller view. A belief is 188 B (T), 136 B of it evidence. Vector spare capacity is counted |
| Incidents | `incident-limit` (64 shipped; 0 keeps none), with a cap of its own per kind where one is authored (`kept-word` 12, `broke-word` 16). An incident is 176 B (T), 136 B of it evidence, and the event it was learned at 8 B (T) in a vector beside it, never shown to a controller: 184 B each, 11,776 B at the shipped bound. Room is made before an arrival is put in and capacity is reserved no further than the bound, so a full store's backing is exactly the bound (T) |
| Impressions | `impression-limit` (16 shipped; 0 holds none). An impression is 88 B (T): two ids and the keys of up to four supporting incidents at 20 B each, never a copy of an incident. 1,408 B at the shipped bound; the list is reserved only as far as the most it has held |
| Presumed | `presumed-limit` (4 shipped; 0 presumes nothing), per relationship. An entry is 24 B (T): a fact with the value the holder last knew the other to have it, or the 20 B key of an act, and when. At the shipped bound, up to 4 entries on each of up to 64 relationships, 6,144 B beside the 3,584 B the edges grew by; a relationship's ring is reserved no further than the bound |
| Answers | Per relationship, five classes of proposal at three saturating `u16` counts: 30 B inline on the edge (T), no allocation and no bound but `relationship-limit` |
| Relationships | `relationship-limit` (64, also the structural cap; ≤32 friends); 128 B per edge (T), the ring header and the answer counts included, including four signed reliability domains and two routine counters; four vivid memories at 20 B. Live commitments protect counterpart ties and memory anchors |
| Map | 8 B per 32 places and per 32 ways of the pack, laid out when the world is made and no larger however far a person walks. Membership is one bit test; a scan lifts the set bits out of each word, so reading everything on the map costs a word per 32 ids (a few hundred words at a hundred floors) rather than a test of each id (T) |
| Standing refs | ≤8 commitment refs (active, terminal ones the current intention still references, own refused proposals until their windows close), ≤32 inbox refs; histories are world-owned |
| Traits and drift | current and base traits, cumulative and pending drift (ordered maps), per-trait weekly drift buckets (`DriftWeek`, 16 B); tree backing counted |
| Skills and inventory | proficiency and stack-inventory ordered maps (≤ `MAX_STACK_KINDS` 48 kinds); unique item reference vector (≤16) |
| Conditions, habits | `ActiveCondition` and `HabitState` are 8 B each (T): ≤10 conditions (80 B), ≤4 habits (32 B), plus 24 B handles. Each held condition has one `ConditionEnd` in the scheduler |
| Quests, exploration, failures | quest refs, `explored_locations`, rewarded discoveries and failures, each at capacity × element size; the last action outcome (136 B inline, its loot, learned facts and event strings on the heap) |
| Unproductive training | sorted `UnproductiveTrainingStatus { location, day }` rows of 8 B (T), at most one per pack location |
| Goal abandonment | `GoalAbandonStatus` records on each goal, up to 256 authored conditions |
| Fighting carry | each `Wounding` 104 B; equipment vector 8 B per carried unique battle piece; 8 B proficiency entry per weapon family used; wound records stay until explicit recovery |
| Larder backing | pantry ≤ `MAX_PANTRY` 24 entries of 6 B (`Graded`, T); followed lots ≤12 `LotHeld` of 8 B (T); praise ≤4 dishes of 4 B; counters served at ≤4 of 12 B; bad servings (exist only within a sitting) |
| Counter backing | menu ≤ `menu-lines` (6) of 8 B; a bar's rumours ≤ `rumour-lines` (4) of 16 B |
| Making backing | known recipes at capacity × 2 B (T) |
| Nerve backing | recent ledger ≤16 `LedgerLine` of 12 B (T); response provenance 28 B per grade (`MarkGrade`, T) ≤3 grades per authored entry; exact loss identities ≤8; one 12 B `KeptWake` per friend whose wake was kept on the latest wake night |
| Romance backing | ≤8 courtships (20 B), ≤8 evidence records (40 B), own marriage-history refs at 4 B |
| Journal and ways | `Whimsy` adds 56 B inline; sorted `JournalFirst` 8 B each, bounded by authored moments, dishes, fish, plants, places and songs; ≤5 active ways of 4 B |
| Day marks | `DayMark` 8 B (T) per day decided on, room taken 32 at a time: 2,920 B after a year |
| Cognition metrics | sorted duration-frequency vector (distinct completed intention durations, serialized as the former map), a daily persistence vector (grows with run length), the current day's intention vector. Causal snapshot state, never controller input |
| Renown backing | deed counts 4 B per authored kind (allocated on first deed), floors where the person read their own posted name 1 B each, per-town publication receipts 8 B each |
| Armor, wealth, identity | no heap |
| Live session control | per retained player: a `Control`, a current opportunity slot, queued intentions with turn buffers, an observed-debit watermark and the world's gross-debit counter (8 B each), and a consent projection. Plans are bounded to 5 activity categories, 64 destinations, 32 exact instant acts, 32 commitments and 64 resource ceilings. `GameSession::resident_state_bytes` counts all of it, including future inputs and decision/input logs, separately from the world's census |
| Live encounters | engine snapshot bytes, participant and choice buffers, typed boundaries, admission setup, wound origins and boss preparation, counted by the world census. Each retained encounter adds an 8 B fine causal frontier, each nerve source link an 8 B delivery instant, each typed boundary receipt a 4 B processed-occurrence watermark. Finished execution state is released after its completion wake |
| Active battle readings | per fighter, a 24 B handle of 36 B `TrackedIntent` rows bounded by active opponents × at most 256 action clocks; controllers receive only the reading. Resolved fights discard it |

### World-owned state (counted in the bound, not per player)

| State | Bound |
|---|---|
| Gate `Tallies` | `Tallies::state_bytes`: 48 B inline + 8 B per allocated global enum cell + 24 B per authored boss row handle + 16 B per allocated `(stage, refusal, count)` slot. Keys come from fixed enums, so rows are bounded by the pack's boss count, whatever the run length. A reusable decision scratch (skipped by serialization, empty after clone/restore) and the opt-in tuning trace are counted by `World::instrumentation_state_bytes`. Meaning: each stage counts one predicate or candidate invocation once, with one immediate refusal or a pass; boss goals count adoptions, calls announcements, signups requests, musters processed calls, attempts and wins resolved fights; qualification counts subjective decision gates (the resolver enforces no minimum-level muster gate). Disposition counts (`made-sold`, `items-used`, ...) add no origin state, and fungible holdings erase origin, so they are not exclusive fates of one made output |
| Physical `Ledger` | `Ledger::state_bytes`: 1,896 B inline plus 160 B per authored item row (`Flow`). Company copies share these rows and retain indexed writes until settlement; owned state never grows with run duration, and weekly writers own the previous counters outside the world. Holdings cover living and dead inventories and pantries, every surviving unique item's owner, home stores, estate stock and a batch's reserved cask (only one the owner brought); equipment, belts and lots refer to holdings and add no units. Raw materials enter under their item kind, leave as `converted-to-stock` and create only the stock actually accepted; trades, stowing and inheritance are neutral; money sources and sinks balance all purses (dead wallets are held estates). `validate_invariants` checks every physical row and the classified money totals |
| Opt-in tuning trace | one optional boxed buffer (8 B), off by default, skipped by serialization; buffer capacity, nested vectors and a conservative map-node bound count toward `instrumentation_state_bytes` and the bound but are observer allocations: excluded from causal allocation counts and phase clocks, never in views, snapshots or hashes |
| Kept fights | ≤ `retained-fights` (`rules/battle/bridge.kdl`, 64) ordinary records plus every boss attempt, each 408 B inline plus backing for setup, choices, players, events, rewards and per-entrant bonds, frozen nerve levels and a scoped command list (24 B handle + 16 B per command). Passive, hashed with the world, never in views. A boss attempt's setup carries the script that brings the boss through its phases |
| Expeditions | bounded by the `expeditions` block (`kept`, `told`, `log-entries`), whatever the run length. A kept record is 168 B (T) with 4 B per member and per lost, 16 B nerve tally per member (T); an outing out or told adds an 80 B `Detail` (T), 8 B per place (T) and 36 B per log line (T), 12 B per nerve stage. Every other ended outing is in the one 88 B `OutingCounts` (T). Passive, hashed |
| Bands and guilds | `Group` inline (bound ≤ 768 B, T), retained after dissolution; guild and band membership are bounded in `guilds.rs` (members, offices, works, standards, squads, claims, stances, commands, visitor grants), ledger entries 40 B each (T) ≤ `LEDGER_ENTRIES` 16, carried-loot refs 4 B, household `Lot` 20 B. Every nested capacity counts in `state_allocation_bound`. Dissolution releases the backing |
| Traps and rooms | `TrapState` 12 B, `RoomState` 16 B per pack entry (T) |
| Combat and misinformation metrics | two ordered maps (encounter bands, victories by level); three inline `u32` counters. Passive |
| Propagation history | 32 B per pending record (T); completed 4,096-record chunks use compressed backing | `World.propagation` is a `PropagationHistory`; its allocation bound counts pending record capacity, chunk headers and compressed bytes. Its serialized sequence remains compatible with the former flat record vector |
| Commitment history | complete terminal pages of 256 records use compressed backing; the newest 64 records remain mutable | `CommitmentHistory.commitments` is a `CommitmentStore`; ordered readers preserve dense IDs and its serialized sequence remains compatible with the former flat record vector |
| Taverns | one 88 B `Tavern` per town: keeper, rent day, takings, standing, regulars (`Regular` rows ≤ `tavern_regulars`), credit list (≤ `tab_patrons`), guild; both limits are world physics in `calibration.rs`. A tab is an ordinary commitment |
| Songs | `World.songs`: 24 B per song, ≤ `songs-per-town` (`rules/world/bar.kdl`) per town; capacity grows in history steps. A song teaches a deed people already have room for, adding no belief store |
| Standing batches | `Vec<Batch>`: at most `MAX_BATCHES` (4) per living person; what is drawn from a vintage is followed as a 20 B `Lot` (T) |
| Apprenticeships | `World.apprenticeships`: one `Term` per term under way, ≤ half the population; ended terms survive only in the chronicle |
| Cook-offs, gardens, patronage, game stock | cook-offs hold at most a day's entrants (judged and dropped at the cook-off's minute); `Gardens` has one `PlotState` per plot of the pack plus `grown`/`after_loss` rows bounded by the population; `Patronage` holds ≤ one counter visit per diner (dropped after `review-days`) and ≤ one review per keeper per town board (dropped after `review-stands`); `World.game` has one `GameStock` per game of the pack, fixed by the pack |
| Fame | per subject: running total (4 B), a history handle (24 B), and one `FameDay { day, fame }` (8 B) per calendar day, growing in steps of 32; deed mutations and holder deaths update the totals, and restore validates them against independently reckoned held deeds. Registry boards: per-board bound plus per-posted-name bytes |
| Everything else | items (144 B each plus owner, upgrade and fact vectors), parties, raids, commitments, messages, location and boss state (`BossState` 208 B inline plus handles for injuries, gear, guards), price rings, the scheduler, storylet cooldowns (pruned at each day start once expired), story matches, the input log, enabled traces and the packs |

### Shared packs and derived tables

These add no player state.

- **Calibration.** Native scoring, world physics and remedy quality policy are inline
  values in the world pack; doctrine scoring and battle physics in the battle pack. Each
  species owns its modifier vector and damage scale. Compiler settings and override
  tables are not retained; pack source metadata records the calibration identity.
- **Packs are shared.** World content and battle packs are immutable `Arc` handles. The
  allocation bound charges each complete pack's inline storage and backing once per world
  plus its 16 B `Arc` header, so it is conservative for a concurrent batch. Derived runtime
  reference tables and prelinked battle tables are included (`BattlePack::memory_bytes`,
  `RuntimeRefs::heap_bytes`).
- **Derived tables** rebuilt on pack load and excluded from pack bytes, fingerprints and
  snapshots: the taught-recipe union (sorted unique recipe IDs from every book), dense
  trait and condition masks saying whether a definition has any steadiness modifier
  (`2 * size_of::<Vec<bool>>()` plus one byte per trait and condition). After editing
  authored definitions call `Content::resolve_runtime` before using or sharing the pack.
- **Guild cohesion** is derived from existing membership, standing, relationships, traits
  and held deeds; there is no stored meter. **Encounter frequency** is one shared 4 B
  scalar in the world pack.
- **Hazards and recipe steps** (`Content.hazards`, `Content.recipe_steps`),
  `Content.in_season` and `Content.patronage` are content, loaded once; what a person
  knows of a double is an `ingredient-harm` belief in their existing set.

### Battle injury and boss storage

Measured with the pinned nightly on x86_64: `Wounding` 104 B, battle `Injury` 48 B,
`Equipped` 20 B, `BossState` 208 B inline; `NerveSetup` 48 B, `Fighter` 872 B,
`Carryover` 280 B, `CombatantSetup` 456 B. Collection backing is accounted separately,
and `CombatantSetup::heap_bytes` covers each boss guard's nested collections. Injury
records never silently evict active injuries. The native nerve timer uses `u64`
durations and deadlines; export rejects a deadline outside the finite world-minute
domain instead of shortening the real window.

Per-fight vectors, not world-player fields: complete source postures, factored part
choices, impact/death/phase ledgers (kept when the recorder is off; part of outcome
equality and hashing), and the battle log's immutable sorted audience sets for public
and private anatomy observations (snapshots reject unknown, unsorted, duplicate or
out-of-roster members; replay regenerates them, so no per-player duplicate is stored).
Bodies support 64 parts, 256 source keys and 256 gear instances. Native offers store
actor-local source slots (a `u32` ability instance and a source generation, currently
zero) apart from shared target lists of at most 65,536 actors plus a self-only entry;
the owned protocol selection uses `u32` option/instance and `u16` actor IDs and shares
target and part lists across ability options, so no Cartesian pair index crosses the
protocol. Snapshot frames bind to the compiled battle content fingerprint.

Decisive-death knowledge occupies the existing bounded combat fact store. Battle tempo
adds two ordered sets (speaker/defeated, listener/defeated) per fight to keep calls and
news rewards distinct. A report requires the speaker's own attested sight or credible
hearing receipt as well as a confident belief, and never recreates the objective defeat
or its tide change.

### The bound and its verification

**The bound.** `a2_sim::memory::state_allocation_bound` counts the world, collection
capacity, shared packs, retained entity slots and nested allocations; only chronicle
backing is excluded. B-tree maps are charged from the pinned standard-library node
layout: a node holds at most 11 entries and every non-root node at least 5, so `n > 0`
entries need at most `1 + floor((n - 1) / 5)` nodes, each at the full internal-node
size (`tree_node_bound`).

Belief capacity is reconciled in the mutations that change it: strain crossings,
responses, lifestyle and collection grades, and conditions that affect memory or
steadiness. Eviction preserves active plan assumptions and friend facts and orders by
news, confidence, age and fact key. The invariant check names the player, collection,
held count and limit if a writer violates a bound.

`worldlab` samples the bound initially, daily and at the end of a run and divides the
peak by the player count against `MEMORY_GATE_BYTES_PER_PLAYER` (393,216). A pass is a
sampled allocation-bound check, not measured RSS or the true peak: allocator metadata,
fragmentation, temporaries, caller-owned copies and unsampled intra-day peaks are
outside it. The peak's minute, propagation backing, live observer backing and remaining
counted storage are reported under `peak_allocation_bound.*` from the same live sample;
restored snapshots omit the observer and can reserve different capacities, so they
cannot reconstruct them.

**Peak verification.** Build worldlab with `--features memory-audit` and run `worldlab
audit-memory RUN`. The replay uses the retained release's decoded shared packs, daily
checkpoint preparation and tuning observations. It requires the exact saved final hash
and rejects an observed maximum below the saved daily sampled bound. The report's `code`
identifies the saved executable; `auditor_code` identifies the executable performing the audit.

`memory-audit-diagnostic.json` records the measured peak, with `peak_acceptance` set to `measured`.
The measured peak includes a decoded commitment page held during validation before the
page cache evicts it, and the tuning observer after final events are recorded and before
that observer is cleared. `observed_below_gate_per_player` compares that maximum with
393,216 times the player count. It does not measure allocator metadata, fragmentation,
temporary allocations, or chronicle backing, and it does not by itself establish the
release memory gate. The command writes `memory-audit.json` and succeeds only when the
replay hash matches, the peak covers the saved daily sample, and the peak is under the
per-player gate. Otherwise it exits unsuccessfully. Each attempt removes `memory-audit.json`
before replay, so failure cannot leave an old certificate in its place. Audit state lives
outside `World`; normal builds compile the hooks out, so take release timing from the normal build.

**Chronicle.** Chronicle storage is measured separately against **< 2 KB per player per
sim-day** using `chronicle_storage_bytes_per_player_day`: the actual lossless encoding,
including version, fingerprint and every dictionary, produced by the same encoder that
writes `chronicle.bin`. `chronicle_bytes` and `chronicle_bytes_per_player_day` are raw
postcard sizes of the decoded events, diagnostics only. Encoding temporaries and runtime
are separate costs.

### Reports

Report data is read-side and adds no simulation, snapshot or pack state. Frozen reports
collect dealings, reputation and hearing references once per saved world
(`a2_analysis::knowledge::dealings_all`); fight narration borrows a
`a2_analysis::fights::DossierIndex` from a frozen world. One HTML render shares reduced
daily economies across floor tabs and decodes a present snapshot once. HTML layout is
authored in templates under `crates/worldlab/src/report/templates`, with the battle
templates reached through the `battle` symlink into `crates/battle-text/src/templates`
(copy the asset directory with `cp -RL` to materialize it). Beat grouping, viewpoint
filtering, evidence, damage accounting and phrase choice stay typed Rust; explanation
wording is in text templates. Template tags accept only named scalar slots; unsupported
expressions and missing fields fail loudly, and every path uses `sheet::escape_into`.

## 12. Modules

The crate graph and what each crate owns are in [STRUCTURE.md](STRUCTURE.md). A crate exists where it separates a dependency set or a contract. Decision code is its
own crate so that invariant 2 is a compile error rather than a convention: `a2-agent`
cannot name `World`. The plain state a view borrows and the reckonings decisions and
resolvers share live below both, in `a2-model`. `Player` and world-owned scheduler and
resolver state stay in `a2-sim`; a borrowed view names the person's own fields through
`a2_model::view::Own` rather than borrowing a whole player.

The systems inside `a2-sim` (life, social, dungeon, combat, guilds) are modules, not
crates. They share one dependency set and one state, the invariant that matters across
them is the total order of mutation (which a crate boundary does not express), and Rust
lets only the defining crate add inherent methods to `World`. They meet along module
seams: one gateway for chance (§8), state grouped by its owner module (§3), consequences
declared on chronicle kinds (§3), and the history page's ordered list of panels.

## 13. Performance

- The speed gate is in [worldlab.md](worldlab.md#success-criteria); the standing runtime
  budget that `make exercise` checks, and the design for one large world, are in
  [PERF.md](PERF.md). If a run takes much more, profile before adding cognition.
- Decisions are the cost center: method scoring is bounded by `goals × methods ×
  considerations` curve evaluations plus selector queries over beliefs.
- `worldlab batch` records decisions per second and ns per decision for every run;
  `worldlab bench` appends metrics, content and battle fingerprints, population, day cap
  (default 60) and instrumentation flags to `experiments/bench.json`. No new mechanic may
  raise ns-per-decision by more than 2x without a decision entry.
- A review or decision asks the same subjective questions many times (how far, do I know
  it, how dangerous, where would I train). `a2_agent::Deliberation` borrows one
  observation and the pack for one call and keeps those answers: one shortest-path search
  answers every destination. It is working memory, never state: not stored, not
  serialized, reading only what the observation holds. A new one must be opened for any
  other observation, including a modified copy.
