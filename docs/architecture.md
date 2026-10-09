# Architecture: the simulation core

This document specifies the kernel: time, scheduling, state layout, numbers,
randomness, the decide/apply boundary, determinism, storage, and budgets. The
agent model built on top of it is in [agents.md](agents.md). The crate graph and
the table of formats and versions are in [STRUCTURE.md](STRUCTURE.md).

## 1. Time

```rust
pub struct SimTime(pub u32); // minutes since t0
```

- `t0` is **day 0, 18:00**, right after the announcement that logging out is
  impossible. One year is 525,600 minutes, comfortably inside `u32`.
- `day(t) = (t + 18*60) / 1440`, `minute_of_day(t) = (t + 18*60) % 1440`.
- There is no global tick. Time jumps from event to event.

Decisions happen at three timescales, but only the first is scheduled:

| Scale | When | What |
|---|---|---|
| Episode | an episode completes | resolve outcome, take the next step of the current intention |
| Instant | inside a decision | process inbox, send messages, speech acts (the `acts` of a turn cost no time) |
| Daily review | first decision after a day boundary | re-score goals, career check, belief/relationship decay, intention validity |

Career changes are daily review with strong hysteresis, not a separate clock
([agents.md](agents.md#4-careers)).

## 2. Scheduler

A single ordered queue of events keyed by `(time, seq)`, where `seq` is a
global `u64` counter incremented every time an event is scheduled. The pair is a
total order, so processing order is fully deterministic.

The queue is a `BTreeMap<(SimTime, u64), EventKind>`, not a `BinaryHeap`, so its
serialized form is canonical: a snapshot restored mid-run hashes and behaves
exactly like the uninterrupted run.

```rust
enum EventKind {
    Wake { player: PlayerId, generation: u32 },   // an episode is done, or a wait is woken
    CommitmentWindowOpen { id: CommitmentId },    // a commitment's window opens; raid sign-ups form the raid
    CommitmentDeadline { id: CommitmentId },      // settle anything still open
    TavernSession { location: LocationId, slot: u8 }, // a gossip session ends: resolve all attendees
    BossReset { boss: BossId },                   // boss whole again, a set time after the last failed attempt
    DayStart,                                     // heal, ease habits, replenish spawn pools, prune cooldowns, schedule the next
    ConditionEnd { player: PlayerId, condition: ConditionId, until: SimTime }, // a condition has run its time
}
```

**Cancellation by generation.** Each player has a `wake_gen: u32`. Scheduling a
wake records the current generation; starting a new episode or cutting a wait
short bumps it. When a wake pops with a stale generation, it is discarded. This is
how `wait` gets woken early without searching the queue: a waiting player is woken
when a message arrives or raid formation includes it. A `wait` is otherwise capped by
`max-episode-minutes` (360), like every episode.

**A condition ends by its own event.** Taking on a condition schedules one
`ConditionEnd` for the minute it runs out, carrying that minute. When it pops, the
player still holding that kind until exactly that minute loses it, and if the
condition names a `then` and the player is alive, takes that on at grade 1 (which
schedules its own end). A condition replaced or renewed in the meantime ends at
another minute, so the earlier event finds nothing and is discarded. Nothing polls.

**Groups act as one.** A party or raid episode is one episode: every living member
receives the same `Activity` (same `EpisodeId`), and only the leader's wake is
scheduled. Completing it resolves the episode for all members at once. At a stable
boundary a living player's retained episode cannot end before the world's current
time; invariant validation rejects overdue activity.

Shared travelers perceive their active companions when location and the leader's
episode identity, action and timing agree. Dungeon company caution and recruitment
use this existing perception and group state; they add no persistent per-agent
storage. Hypothetical recruits only inform recruitment choices, never entry safety.

**Episodes never swallow an obligation.** When `apply` starts an action, its
duration is truncated so that it ends no later than the player's *leave-by*
time: the earliest open obligation's window start minus believed travel time.
A group's leave-by is the earliest of its members', so a leader's 4-hour hunt
becomes a 2-hour hunt if someone has a meeting. Atomic actions (travel, upgrade,
repair, guide writing and copying, treating, prosthetics, the boss fight) are
rejected if they cannot fit their full duration; truncation never accelerates
completed work. When a leave-by time has already arrived, a nonzero `wait` is still
allowed to advance the clock: a player may knowingly miss a promise, and its
deadline settles the violation.

### The loop

`World::run_until(t)` and `advance_until_external()` pop events in order and stop
at the end time, at the end of the run, or when a decision is owed to an external
player.

```rust
loop {
    if ended || pending.is_some() { break; }
    if let Some(p) = decision_queue.pop_front() { decide_player(p); continue; }
    let ((time, _), event) = queue.pop_first();   // beyond `until`: the clock stops there
    world.time = time;
    match event {
        Wake { player, generation } if players[player].wake_gen == generation => {
            complete_episode(player);   // the resolver runs here, against truth, for the whole group
            settle_commitments(player);
            // survivors join the front of the decision queue: leader first, then ascending PlayerId
        }
        TavernSession { location, slot } => gossip(location, slot),
        CommitmentWindowOpen { id } => open_commitment(id),
        CommitmentDeadline { id } => deadline(id),
        BossReset { boss } => /* boss whole again */,
        DayStart => day_start(),
        ConditionEnd { player, condition, until } => end_condition(player, condition, until),
        _ => {} // stale wake
    }
    if everyone is dead { finish(AllDead) }
}
```

If a group's leader dies in the episode, the surviving member with the lowest
`PlayerId` becomes leader before decisions are taken. When raid formation
suspends a party, members who do not join the raid retain their current episodes
and receive individual completion wakes at the original end time; cancelling a
participant's shared wake must not strand them. A proposal that interrupts a
shared wait finishes the matching group episode for every participant, then
queues the leader first and surviving members in ascending ID order. Members
retain a decision opportunity to reply to the delivered proposal.

`decide_player` is the only place controllers differ:

```rust
fn decide_player(&mut self, p: PlayerId) {
    daily_review(p);                                     // once per day, before the first decision
    if players[p].controller is External { pending = Some(PendingDecision { .. }); return; } // the world stops
    for _ in 0..3 {
        let view = self.observe_view_minding(p, ..);
        let turn = a2_agent::decide_with_evidence_view(&view, &self.content).0;
        if self.apply(p, turn).action_failure.is_none() { return; } // schedules the next wake
    }
    self.wait_after_rejection(p);                        // three rejected actions: wait 30 minutes
}
```

An external controller is not called by the world. `run_until` returns with
`pending` set; the harness reads the observation, calls
`submit_external(player, turn)`, and runs the world on again. Each submitted turn
is appended to the input log with `(time, seq, player, attempt)`. A rejected action
leaves the decision pending with `attempt + 1`; the third rejection makes the
player wait 30 minutes (or, inside a fight, lets habit choose). Because the loop is
single-threaded and strictly ordered, only one external decision can ever be
pending, so lockstep needs no synchronization. [protocol.md](protocol.md) specifies
the exchange.

A player who fights by hand can also be owed a choice inside an episode. The world
tries the episode on a copy first; if a fight stops for want of a choice, the
question is put to the controller and the episode is ended again from its start once
it is answered, with every earlier choice replayed. How an encounter becomes a fight
is specified in [BATTLE.md](BATTLE.md) section 9.

### Why event-driven

An agent hunting for three hours costs nothing for three hours. A 100-player run to
the first clear is about 20,000 decisions (seed 1: 18,288 in 21 days), which leaves
the budget for richer cognition per decision.

## 3. State layout

One `World` owns all causal state. No globals, no interior mutability, no caches
that affect results unless they are rebuilt deterministically. The fields below are
abridged; `crates/sim/src/world.rs` and `state.rs` are the definition.

```rust
pub struct World {
    // identity of the run
    pub seed: u64,
    pub content_fp: [u8; 32],           // fingerprint of the world pack
    pub battle_fp: [u8; 32],            // fingerprint of the battle pack fights resolve under
    pub time: SimTime,
    pub seq: u64,

    // runtime entities retain their slots so events can reference dead or destroyed entities
    pub players: Vec<Player>,
    pub items: Vec<ItemInstance>,       // unique items only (weapons, armor, guides)
    pub parties: Vec<Party>,
    pub raids: Vec<Raid>,
    pub standing: CommitmentHistory, // complete commitments and message histories

    // per-content-entity runtime state (index = content ID)
    pub locations: Vec<LocationState>,  // spawn pool, last replenishment, discovered flag
    pub bosses: Vec<BossState>,         // hp, phase, engaged-by, attempts
    pub market: Vec<Vec<u32>>,          // per item kind: recent player-trade unit prices (truth of `market-price`)

    // scheduling and history
    pub queue: BTreeMap<(SimTime, u64), EventKind>,
    pub decision_queue: Vec<PlayerId>,  // players owed a decision, in order
    pub chronicle: Vec<ChronicleEvent>, // Tier 2
    pub goal_events: Vec<[Option<(GoalKindId, EventId)>; 3]>, // each active goal's adoption event
    pub fights: Vec<FightRecord>,       // encounters worth keeping, ascending by id
    pub propagation: Vec<PropagationRecord>, // who learned which fact from whom (never readable by agents)
    pub storylet_cooldowns: BTreeMap<(StoryletId, [u32; 4]), SimTime>, // keyed by exact cast (unused roles = u32::MAX)
    pub input_log: Vec<InputRecord>,    // every external turn submitted
    pub pending: Option<PendingDecision>,
    pub pending_battle: Option<PendingBattle>, // the fight a pending decision is about, if any
    pub ended: Option<EndReason>,       // FloorCleared | AllDead | Stalled
    pub money_initial: u64, pub money_sources: u64, pub money_sinks: u64, // conservation ledger
    pub combat_metrics: CombatMetrics,  // passive, never read by controllers
    pub misinformation_metrics: MisinformationMetrics, // passive, never read by controllers

    #[serde(skip)] pub content: Content,       // the world pack, restored beside the snapshot
    #[serde(skip)] pub battle: BattlePack,     // the battle pack, likewise
    #[serde(skip)] pub traces: Vec<DecisionRecord>, // Tier 3, off unless `trace_player` is set
}
```

A player keeps domain state in its owner modules: `life::leisure::Nerve`,
`fighting::FightingCarry` and `social::Standing`. The world keeps the full
commitment and message histories in `social::CommitmentHistory`; people hold
bounded references into them. All values and collection orders are preserved.
The grouping used snapshot format 37; Whimsy extended it to format 38 with personal journals and world first discoveries. Format 39 owns a decision receipt inside its active plan and removes the separate decision-event vector. `SAVE_FORMAT` 40 adds a person's exact bad-night recovery expiry, distinct from their longer poor-sleep course. Format 41 guards pending battles whose full morale trace also records the company multiplier. Company support adds no persistent per-agent state; each retained full morale breakdown gains one integer. Format 42 gives each commitment its own optional earliest receipt ID, so recording later causes no longer searches accumulated history. Format 44 adds authored/generated gender, standing marriage records, personal marriage-history references, bounded courtship and evidence, and shared-consent reservations. Earlier snapshots are rejected rather than migrated.

```rust
pub struct Player {
    pub id: PlayerId,
    pub name: NameId,                  // from content name tables
    pub gender: Gender,                // authored or independently generated identity
    pub controller: Controller,        // Heuristic | External(slot)
    pub life: Life,                    // Alive | Dead { at, event }

    // read every wake
    pub body: Body,                    // level, xp, hp, hp_max, fatigue, location
    pub activity: Option<Activity>,    // current episode (id, action, started, ends, attribution)
    pub wake_gen: u32,
    pub party: Option<PartyId>,
    pub raid: Option<RaidId>,
    pub wallet: u32,                   // col
    pub wealth_history: [u32; 7],      // wallet at the last 7 daily reviews (for "lost half my wealth")
    pub policy: Policy,                // reflexes: potion/retreat thresholds, tavern behavior (protocol.md §8)
    pub inventory: BTreeMap<ItemKindId, u16>, // stacks
    pub unique_items: Vec<ItemId>,     // sorted
    pub weapon: Option<ItemId>, pub armor: ArmorLoadout,

    // read at decisions
    pub traits: BTreeMap<TraitId, Permille>, // current; base_traits and drift maps beside it
    pub slots: [Option<SkillId>; 2],   // two skill slots
    pub proficiency: BTreeMap<SkillId, Permille>,
    pub mind: Mind,                    // career, goals, active plan with its decision receipt
    pub map: Map,                      // places stood in and ways seen: bits, kept for good, no belief
    pub beliefs: Vec<Belief>,          // bounded, see knowledge-and-social.md
    pub relations: Vec<Relationship>,  // relationship edges, what is known of each person, and their memory rings
    pub standing: Standing,           // bounded commitment and inbox references

    // wounds and the body's long account (see ../BATTLE.md)
    pub fighting: FightingCarry,       // injuries and build retained between fights
    pub nerve: Nerve,                  // stress and leisure, including mourning
    // what they are carrying for now, and what has hold of them
    pub conditions: Vec<ActiveCondition>, // kind, grade, until; in the order taken on; at most 8
    pub habits: Vec<HabitState>,          // kind, level, last use day; ascending by kind; at most 4
    // ... plus quests, explored locations, the last outcome, failures,
    // drift bookkeeping and passive cognition metrics
}
```

`Controller::External(slot)` is hashed state; what stands behind the slot (a live
harness or a replay) is outside the world.

A person holds at most one condition in each of the five slots (`meal`, `drink`,
`stimulant`, `mood`, `sleep`) and at most three with no slot. `World::apply_condition`
puts one on from now for its authored minutes: into an occupied slot it takes the
occupant's place; an unslotted kind already held is renewed (new grade, new end); a
fourth unslotted one takes the place of the one ending soonest (lowest id on a tie).
The dead take on nothing. `World::stat(player, stat, base)` is the one reader of a
person's stats: `floor((base + flats) × max(0, 1000 + scales) / 1000)` over the
modifiers of everything the person holds (`a2_content::stats::modified`), which is
`base` when nothing they hold touches the stat. Rates (fatigue, rest, mending, hit
point recovery, stress gain and fade, warmth gain, the speed of a skill, habit gain)
are read at base 1000 and applied as a permille share of the tuning number at the
point of use; `shaken-at` is read over the bridge's threshold and a fight attribute
over 0, as the points to add.

`a2_content::stats::ModifierTotals::collect` aggregates the same sources once;
`apply` evaluates distinct bases with the existing floor rounding, scale clamp
and checked result conversion. Fight attribute flats are still clamped per
source. Nerve thresholds reuse these totals locally within one stat query;
there is no persistent cache or added player state.

`World::use_habit` raises a habit's level by its authored gain (scaled by the
person's `habit-gain` for it, capped at 1000) and marks today; a fifth habit takes
the place of the one with the least hold. At each day start, for every living
person's habits in order, the level falls by the authored fade; a habit not given
in to for `dry-days-to-clear` days is dropped; otherwise one at or above
`dependence-at` that was not given in to on the day just ended or today puts its
`without` condition on the person.

### Expeditions

An `Expedition` (`crates/sim/src/expedition.rs`) is one group's outing beyond a safe
place: it begins when a group starts walking from a safe place to one that is not
(`start_action`), and ends when the last of its people is standing in a safe place or
dead. It is the one record of "what happened on that trip": a chronicle event, a kept
fight, an action and a person each carry `expedition: Option<ExpeditionId>`, stamped
where they are made (`World::record`, the end of `engage`, `start_action`).

- **While it is out** it is whole: when it set out, where from, the furthest place it
  got to and how many labyrinth levels down, its leader, what it set out as (`Band`:
  alone, a party, a raid against a boss), its members and its lost, how it would end if
  it turned for home now (`Ending`: home, turned back and why, fled, wiped out, a boss
  fell), a fixed `Tally` (fights by outcome, harm, remedies, experience and col, chests,
  finds, traps, chance events, wounds, things left behind, places first stood in), and
  its `Detail`: each place it came to with the minute, and an ordered log. A fight's
  line carries its `FightId`, what was met and how many, the result, harm, remedies,
  experience and col, because most fights are not kept; every other line is a `Mark`
  and the `EventId` of the chronicle event that holds the rest. `World::record` writes
  those lines by chronicle kind, so nothing that happens out there needs a hook of its
  own. A fight's line stands before the lines of what it caused. A log holds at most
  `log-entries` lines and counts what it had no room for.
- **When it ends** it is counted in `World::outings` (`OutingCounts`: how many, by
  size, depth and ending, with their fights, dead, minutes and col) and weighed: the
  `expeditions` block's weights times what it had (someone lost, a raid, a boss fallen,
  a kept fight, a find, a trap, a chance event, a chest, each level of depth).
- **One that weighs nothing** (a walk between towns, an hour's hunting in the fields)
  is then its count and no more. Its chronicle events still carry its id, which is
  what groups them.
- **Of the rest**, the `kept` heaviest keep their record without the detail (160 B and
  20 B a member), and the `told` heaviest of those keep the detail as well. Among
  equals the oldest goes first. `World::expeditions` is ascending by id and holds
  exactly these and the ones that are out; `World::told` lists the ones with a log.

`World::expedition` finds one by id, if the run still holds it; `expeditions_of_raid`,
`expedition_of_fight` and `expedition_of_event` find them by what they held. A group
that parts while out stays one expedition until each of them is home; two groups that
meet out there stay two, and a fight they share is in both logs and names the first's.
Every attempt on a boss, floor boss or field boss, won or lost, is kept for good and
counts against no bound, so a boss's sheet and a raid's sheet can always open every battle
fought against it.

### Traps, hidden rooms and chance

`crates/sim/src/dungeon.rs` is what a wild place has waiting beyond its creatures. All
of it is from content (`rules/world/dungeon.kdl` for the kinds and the numbers,
`floors/<n>/dungeon.kdl` for what is where), and none of it is a new verb: it happens
to a group through the two things people already do in a place.

- **Walking in** (the end of a `travel` into a wild place, `World::walk_into`). Each
  armed trap of the place is noticed or sprung, in the order of the trap table: the odds
  of noticing are the best searching reach in the group plus `notice walking=`, less the
  trap's difficulty. A trap noticed is gone round. Then chance: at most one of the
  chance events the place lists happens, the first whose odds come up.
- **Searching** (the end of an `explore` that was not driven off,
  `World::search_dungeon`). The same traps at `notice searching=`, and one that is
  noticed is made safe by whoever in the group has the reach its kind asks, for
  `rearm-minutes`. Then each hidden room off the place is looked for as a hidden way
  is: the best reach plus 1000, less its difficulty.

A trap sprung does what its kind says to one of the group: hit points, fatigue, a
condition, an ordinary wound (made by `trap_wound` exactly as a fight's aftermath makes
one, so medicine dresses it and it can go bad), and for an alarm one more fight with
the place's creatures. A death is laid to the trap (`DEATH_TRAP` as the death's value,
the springing as its reason). A hidden room holds nothing, a cache (there once), a rest
(there every time) or a lair (cleared once). The chance events are a hurt party (tended
only if someone has given a slot to first aid), a fallen passage, a spring, a cache, and
another group met in the dark, which is two real groups standing in one place telling
each other what they hold of its traps and rooms.

**Where a trap or a room is, is a fact** (`trap-set`, `hidden-room`, each about its own
kind of thing, with a truth function and a price). Everyone there when one is noticed,
sprung or found holds it as observed; it is told, sold and written into guides by the
machinery every other fact uses; and a trap someone in a group holds to be set is
looked for and found, so that knowing is worth what it cost. Deciding how to meet a
dungeon is therefore deciding with what one believes: explore before walking on, or
buy what someone else saw.

State: `World::traps` and `World::rooms`, 12 B for each trap and 16 B for each room
of the pack. Random draws are `RngTag::Trap`, `Room` and `Chance`, keyed by episode and
by the trap, room or place. A trap's or a lair's fight takes its place among an
episode's fights past every encounter an hour's hunting can hold, so it resolves the
same whoever else fought that hour, and stops for someone who fights by hand as any
other does.

### Collections rules

- Entity tables: `Vec<T>` indexed by ID. IDs are never reused.
- Small per-entity sets: bounded sorted `Vec`; sparse causal maps: `BTreeMap`.
- Build-once ordered indexes with sparse IDs use sorted `Vec` and binary search.
- `HashMap`/`HashSet` are banned in causal crates (`base`, `content`, `protocol`,
  `model`, `agent`, `sim`, `battle`). Read-side analysis, narration, story recognition
  and tools may use `hashbrown`'s default hasher for lookup-only indexes. Hash order
  never selects an outcome, assigns an ID, orders evidence, or enters serialization;
  observable iteration is sorted explicitly. Fast hashing is confined to trusted
  local packs, recorded IDs and local tool inputs, outside hostile request boundaries.
- Any iteration over a set of players that can affect results iterates in
  ascending `PlayerId`.

## 4. Identifiers

Two families:

- **Content IDs** (compiled, `u16`): `LocationId`, `EdgeId`, `MonsterId`,
  `EncounterTableId`, `BossId`, `ItemKindId`, `VerbId`, `QuestId`, `SkillId`,
  `FactKindId`, `GoalKindId`, `CareerId`, `MethodId`, `ConsiderationId`, `CurveId`,
  `ChronicleKindId`, `NameId`, `TraitId`, `MemoryKindId`, `PatternId`, `VendorId`,
  `TavernId`, `RelRuleId`, `DriftRuleId`, `StoryletId`, `ConditionId`, `HabitId`,
  `ScaleId`. Assigned by Cardinal and
  regenerated in `ids.lock` in deterministic source order. They are dense within
  one fingerprinted pack; deleting authored content requires no retained source
  declaration. Changed packs may renumber IDs, and snapshots reject a mismatched
  content fingerprint.
- **Runtime IDs** (`u32`): `PlayerId`, `ItemId`, `PartyId`, `RaidId`,
  `CommitmentId`, `MessageId`, `EpisodeId`, `EventId` (chronicle), `FightId`.
  Allocated from monotonic counters (a runtime ID is its table index) and never
  reused.
- **Fixed Rust enums with content parameters**: `CommitmentKind` and
  `ReasonRef` are Rust enums (their behavior is code); content supplies their
  tuning (base obligation, penalties) in tables indexed by discriminant.

All are `#[repr(transparent)]` newtypes with `Ord`, no arithmetic.

## 5. Numbers

No floats in the deterministic crates (`make lint-floats` bans the tokens `f32` and
`f64` outright).

| Type | Repr | Range / meaning |
|---|---|---|
| `Permille` | `u16` | 0..=1000. Probabilities, confidence, trait values, skill proficiency |
| `Signed` | `i16` | -1000..=1000. Relationship dimensions, trait drift |
| `Score` | `i32` | Utility, ×1000 scale. Saturating adds |
| col | `u32` per wallet, `u64` for world totals | Money. There is no newtype |

Fights are resolved by the battle engine with its own integer quantities
([BATTLE.md](BATTLE.md)); a world fact such as a zone's danger or a boss's level
is an `i32`.

Helpers in `a2_base::fixed` (all floor-rounding, `i64` intermediates, panic on
overflow):

```rust
fn mul_pm(x: i32, p: Permille) -> i32;          // floor(x * p / 1000)
fn mul_div(a: i64, b: i64, c: i64) -> i64;      // floor(a*b/c), c > 0; 128-bit only when the product overflows
fn ceil_div(a: i64, b: i64) -> i64;             // for durations: positive work never rounds to zero time
fn lerp(a: i32, b: i32, t: Permille) -> i32;
```

**Curves.** A `Curve` is 2 to 8 `(x: i32, y: i32)` points, x strictly ascending,
evaluated by linear interpolation with `mul_div`, clamped at the ends. All
non-linear shapes (bells, thresholds, diminishing returns) are authored as curves
in content. There are no `exp`, `log`, `pow`, or `sqrt` calls anywhere.

## 6. The decide/apply boundary

The native agent's **view** is a borrowed `AgentView`, built by the world's
observation code. External controllers receive an owned `a2_protocol::Observation`
with the same subjective fields. Both hold only:

- the agent's own state (body, wallet, inventory, skills, mind, commitments);
- its beliefs and relationships;
- **perception** of its current location: which players are visibly present
  (levels, equipped weapon kind and visible upgrade level), which system vendors
  and quest givers are here, and its own inbox;
- the opportunities its own offer storylets found.

A view carries ids, not names: a referenced player, place or item is an `id`, and a
belief carries no text. Whoever shows something to a person looks the name up
(`World::player_name`, `content.<kind>[id].name`). Static content tables that every
player could know (item stats, verb definitions) are read from the pack beside the
view, never from the world.

It has no path to truth about anything not perceived. `a2-agent` owns native
decision code: `a2_agent::decide_view` takes `(&AgentView, &Content)` and does not
import `World`. The production dependency graph cannot reach `a2-sim`, a restriction
checked by `battlelab check`; dev-dependencies are excluded from that walk. A
compile-fail example in `a2-agent` shows that production code cannot import
`a2_sim::World`. `a2-model` owns the view and the plain state and reckonings that
decisions and resolvers share, and it cannot reach `a2-agent` or `a2-sim`. Native
decisions borrow inventory, skills, beliefs, relationships and memories; visible
perception and message projections are built once per wake. A native wake keeps
that derived observation locally across review recording, moves its mind separately,
and borrows the current subjective sets again afterward. `SelfView` registry,
nerve, pack and leisure statuses use `Cow` backing, so converting an external
observation or reopening the frozen native perception borrows their existing
backing. `Beliefs::of_kind` selects the contiguous kind range in sorted native
keys before projecting it; the owned adapter filters raw keys in supplied order,
including duplicates. This query adds no working cache or persistent backing.
The text client serializes the owned `Observation` adapter.

Both adapters apply the same local attention limit before building expensive
perceptions. Physically visible living members of the observer's active,
unsuspended party or active raid, bandmates, friends, open commitment
counterparties and obligation holders, and unread-message senders remain in
attention. The authored `local-attention-strangers` curve limits other visible
people (currently 32). A keyed observer/day draw samples strangers without
changing world state; the result is ordered by ascending player ID. Travel
visibility still requires a shared active travel episode. The limit changes
which strangers can prompt social choices, but adds no persistent per-agent
state. World pack format 40 introduced this required curve; older packs are rejected.

Full snapshot validation walks the chronicle in order and retains each
commitment's earliest preceding receipt in a temporary dense vector. Causes
must still name a strictly earlier time/ID pair in the preceding prefix;
current or later events cannot justify them. Each commitment also retains its
earliest receipt ID for constant-time cause validation while recording. The
writer sets it before consequences run, and full validation checks it against
the ordered pass. This adds an 8 B optional event ID per retained commitment on
the native target, with no new per-agent allocation. Snapshot format 42 guards
the changed commitment layout; protocol and content formats are unchanged.

A `Turn` is up to 32 instant `acts` plus one time-consuming `action` or `Wait`
([protocol.md](protocol.md)).

`apply` validates each act and the action against truth. Invalid requests do not
panic; they fail with a `Failure` reason that is fed back into the agent's next view
and into replanning (and, for external controllers, returned over the protocol).
Example: an agent believes a smith is in Tolbana and travels there; the smith is
dead; the `propose` act fails with `TargetUnavailable`, and the agent's belief is
corrected by perception.

## 7. Conflicts

Because events are processed one at a time in `(time, seq)` order, most conflicts
resolve by "first processed wins" with a recorded reason:

| Conflict | Rule |
|---|---|
| Two acceptances for one party slot | first processed wins; the second gets `PartyFull` |
| An item promised to two buyers | whichever exchange settles first; in the other, the seller's obligation becomes `Broken(GoodsUnavailable)`, a betrayal, deliberately |
| Two raids aiming for one boss | the first to enter the boss room fights; the second finds it occupied (`BossEngaged`) and waits or leaves |
| Last-attack bonus | whoever of the living struck the blow that ended the fight, by the fight's own record; failing that the largest share of damage, ties to lowest `PlayerId`. No draw is made |

Tie-breaks always end in ascending ID order. Hidden random selection is used only
where the fiction is genuinely random (drops, hits), always from a keyed stream.

## 8. Randomness

```rust
pub fn stream(seed: u64, tag: RngTag, a: u64, b: u64) -> Pcg32;
```

- **Keying** (`a2_base::rng::stream_key`): `key = seed ^ splitmix64(tag) ^
  splitmix64(a).rotate_left(17) ^ splitmix64(b).rotate_left(41)`; the stream is
  `Pcg32::new(key, splitmix64(key))`. Tags are the append-only `RngTag` enum in
  `a2_sim::rng`.
- **Generator**: an in-house PCG32 (PCG-XSH-RR 64/32), with its own test vectors. We
  do not use `rand`, whose algorithms are not stability-guaranteed across versions.
- **Draws**: `roll(p: Permille) -> bool` uses `(next_u32() as u64 * 1000) >> 32 <
  p`; `range(lo, hi)` uses Lemire's method.
- **Tags** name the purpose: `Spawn`, `Traits`, `Names`, `Encounter`, `Combat`, `Drop`,
  `Upgrade`, `Gossip`, `Boss`, `LastAttack`, `Storylet`, `BattleSeed`. `Combat`,
  `Boss` and `LastAttack` are no longer drawn from (fights have their own seeded
  streams under `BattleSeed`) and stay defined because discriminants are append-only.
  Typical keys: `(Encounter, player, episode_id)`.

Keyed streams mean a new draw in one system never shifts another system's results.
A/B experiments therefore compare like with like (common random numbers), and code
changes in one subsystem leave unrelated runs intact.

## 9. Determinism

`code version + content fingerprint + seed + input log` reproduces a run bit for bit.

| Risk | Mitigation |
|---|---|
| Floats, libm differences | no floats; curves are integer tables |
| Hash iteration | hash tables banned in causal crates; read-side lookup indexes preserve explicit output order |
| Parallelism | independent work uses scoped standard-library workers (`a2_base::native_parallel`: at most four workers by default, or `A2_WORKERS`), and results are collected in input order. Frozen subjective calculations may run in parallel when measured useful; current method scoring remains serial. Nested work runs on its current worker. The scheduler and causal mutation are serial |
| Event ordering ties | `(time, seq)` total order |
| Planning ties | candidates sorted by `(score desc, id asc)` |
| RNG algorithm drift | in-house generator with test vectors |
| Serialization | `postcard` over `serde`; struct field order is the format; sorted containers only |
| Wall clock | banned; no `std::time` in the simulation |
| Pointer/address-dependent behavior | none (no `Rc` identity, no sorting by address) |
| Platform integer widths | only fixed-width types (`u32`, `i64`…); no `usize` in serialized or hashed state |
| External players | every submitted `Turn` is logged with `(time, seq, player, attempt)`; whether the harness is live or replaying is outside hashed state |
| Snapshot restore | queue is a `BTreeMap`, so restored state serializes identically |

**World hash**: `blake3` of the snapshot bytes, which are the magic and `SAVE_FORMAT`
followed by `postcard(World)` with the `serde(skip)` fields excluded.

**Snapshot regrouping.** The private simulation test
`state_groups_tests::decoded_reference_run_is_unchanged` compares an original format
36 snapshot with a current snapshot of the same completed run. Set
`A2_SEAMS_BASELINE_SNAPSHOT` and `A2_SEAMS_CURRENT_SNAPSHOT`, then run
`cargo test -p a2-sim decoded_reference_run_is_unchanged -- --ignored --nocapture`.
It decodes both layouts, writes every current field in the original order, and
requires exact byte equality after zeroing only the content fingerprint (the
chance declarations changed the compiled pack). It separately checks the seed,
time, battle fingerprint, complete chronicle and retained fights, and prints the
normalized decoded hash. The old layout lives only in this verification test;
restore accepts the current format alone.

**Verification.** `cargo xtask determinism` (`make determinism`) builds worldlab and
battlelab in release, then runs each determinism seed (1, 2, 3, 42, 1337) of
`worldlab run` twice in separate processes and requires equal hashes, and does the
same for the digests of every battle scenario marked for the determinism run
(`battlelab digests`). It compiles the content tree on every run, so the compiler is
inside what must repeat. Each process runs with one worker thread. No hash is stored,
so a failure always means real nondeterminism. `worldlab batch` also re-simulates
every run in the batch and replays it from its snapshots and input log, and requires
both to reach the saved hash. Behavior drift is judged separately with multi-seed
`worldlab batch` and `worldlab compare`. `make ci` runs the whole gate.

## 10. Storage tiers

| Tier | Content | When | Who reads it |
|---|---|---|---|
| 0 | `meta.json` (seed, content and battle fingerprints, executable digest, players, day cap, end reason, final hash), the compiled packs including `story.pack`, and the input log | always | replay and analysis |
| 1 | initial snapshot: full `World`; daily, final and floor checkpoints: live state plus a shared chronicle prefix and complete world hash | initial state, elapsed-day boundaries, floor completions and the end | replay, worldlab |
| 1 | weekly aggregate state, prices and classified flow differences | initial state, elapsed-week boundaries and one replaceable final checkpoint | worldlab inspection |
| 2 | chronicle: significant events with reason codes; fight records; propagation records; derived typed story matches (never read by the simulation) | always, bounded | biographies, worldlab |
| 3 | decision traces with full consideration breakdowns | on demand, by replaying between two snapshots with a trace player set | worldlab only |

A run lives in a directory:

```
runs/<name>/
  meta.json          seed, content and battle fingerprints, executable digest, params, end reason (RUN_FORMAT)
  content.pack  battle.pack  battle-text.pack  story.pack
  inputs.log         length-prefixed postcard frames, one InputRecord each; empty if no externals
  snapshots/d000.bin … dNNN.bin, final.bin
  weekly.bin         checksummed aggregate samples; completion binds the final world hash
  chronicle.bin  fights.bin  propagation.bin  story-log.bin   Tier 2, kept apart for fast queries
  observations.json  peak-state-bytes.txt                    emergence detections; peak of the memory bound
```

Daily, final and floor checkpoints store a chronicle prefix length and the complete
world's hash. Restoring adds that prefix from the shared `chronicle.bin`, checks its
hash and validates the reconstructed world before replaying. Run format 15 stores
that history through the lossless `A2CH` codec: a version and content fingerprint,
first-appearance dictionaries for event headers, typed tails, ordered reasons and
names, and reversible integer distances for times and causal references. Every
event field, reason, weight and name is retained. Dictionaries live outside `World`;
its canonical serialization and hashing remain unchanged. Initial snapshots retain
the complete canonical format; later saved checkpoints do not duplicate the raw
chronicle. The checkpoint envelope and codec belong to run storage.

Run output paths must be new directories. Loading a run checks `RUN_FORMAT`, both
fingerprints, the final hash and the input log against the final snapshot, and
the required weekly series' identity, cadence, holding balances and completion.
It refuses on any mismatch. Runs and snapshots are not migrated across format versions
([STRUCTURE.md](STRUCTURE.md#4-the-contracts) lists the current ones); a run
needs the packs stored beside it.

Tier 3 is regenerated by replay, so it needs an executable that behaves as the one
that recorded the run. worldlab does not infer that from an identity: before a trace
or an intermediate state it replays from the snapshot before the requested span to
the next recorded state and requires the stored hash, and it refuses with both
hashes otherwise. `verify` replays the whole run to its final hash.

`meta.code` is archival: the BLAKE3 digest of the executable that wrote the run. It
names one compiled program (toolchain, profile and features included), so evidence
from different builds cannot be taken for one build's. It is never a replay guard:
two builds with different digests may still reproduce each other's runs.

### Fidelity and retention

Scalability and fidelity are balanced together. Lossless encoding, grouping and
lossy compaction are all permitted; keeping every intermediate historical receipt
is not an invariant. A retention policy must identify what stays exact, what is
summarized and what detail is discarded, and report both its cost and its effect
on causal explanations and biographies.

Authoritative current state, the subjective evidence used by decisions, active
commitments and the seed/input record needed for deterministic replay remain exact.
Consequential events retain causal anchors. Grouped history records its time range,
participants and aggregate meaning honestly, without inventing an individual event
or redirecting an existing reference to unrelated history. A policy must account
for references retained by items, relationships, commitments, stories and replay
checkpoints before removing or combining their source records.

Grouping and eviction follow deterministic domain rules and simulation time. Their
policy belongs to the versioned run inputs; camera activity, wall clock, allocator
pressure and machine load cannot change a run. A change to retention or history
semantics is a contract change with explicit documentation and behavior checks.

## 11. Memory budget (per player)

The budget is **< 384 KB of resident state per player**, measured as an allocation
bound ([the gate](worldlab.md#success-criteria)); chronicle backing is measured
separately. This section lists each piece of per-agent state and its bound. Every
change that adds per-agent state adds a row. Inline sizes are `size_of` on the
indicated 64-bit target and differ on others; collection backing is capacity times
element size plus nested owned allocations.

Application calibration adds no fields to player records. Native scoring, shared
world physics and remedy quality policy are inline values in the shared content
pack; doctrine scoring and battle physics are inline values in the battle pack.
Each species additionally owns its intrinsic modifier vector and damage scale.
Content and battle memory accounting includes these inline sizes and any modifier
backing. Compiler settings and override tables are not retained per player;
compiled pack source metadata records their calibration identity. Generic person
stat aggregation receives the pack's per-source combat attribute limit explicitly;
shared model queries pass the same value for ordinary and strain modifiers.

Resolved content also owns the sorted unique recipe IDs taught by every book.
Its optional vector adds 24 B inline on the native 64-bit target and capacity ×
2 B of shared backing, counted by `RuntimeRefs::heap_bytes`; it adds no player
state. Prepared recipe selection uses this index after its existing runtime
resolution check. Book availability and retirement do not change membership.
Rebuild runtime references after changing the taught-ID union; cache validation
rejects a stale union. The raw `Content::trade_recipe` query still reads current
book definitions directly, including unresolved content.

Native personal stat reads reuse the existing resolved Steadiness source masks
for strain thresholds. This adds no storage. Modifier amounts, source levels,
conditions and stress remain live; changing source membership requires rebuilding
runtime references. Observation stat reads retain their raw definition queries.

Guild cohesion is derived from existing subjective membership, standing,
relationships, traits and held deeds. It adds **0 bytes per player** and no
stored cohesion meter. Its twelve coefficients occupy 44 bytes of shared
native scoring fields before any struct padding, included in content's inline
accounting. Leader resolve enters ordinary method scoring; membership and
contribution decisions reuse the same personal attachment judgment.

Encounter frequency adds one shared 4 B scalar to the world pack and no
per-player state. Authored hourly rates remain integers; the encounter resolver
combines them with the packed multiplier using exact rational exposure.

| Component | Bound / allocation accounting |
|---|---|
| Core `Player` | `size_of::<Player>()` inline after the subjective training memory handle, owned decision receipt, renown, whimsy, guild membership, encounter policy and the nerve course: body, activity, policy, wealth history, build, mind, cognition metrics and collection handles. Player vector capacity × `size_of::<Player>()` counts this storage once, including unused retained slots |
| Armor loadout | Five named optional item IDs (head, torso, arms, legs, shield), 40 B inline on the native target, replacing one 8 B optional item ID: 32 B more per player, with no heap allocation. Each slot retains one item, and replacing it leaves the other slots intact. |
| Dungeon strain carry | A 2 B inline remainder retains felt strain in minute-permille units between visits; it replaces the previous 2 B minute remainder and adds no allocation. Values stay below 60,000, including after snapshot restore. |
| Episode attribution | `EpisodeAttribution` is 40 B, inside the 88 B `Activity`; the cause `EventId` list is separately counted at capacity × 4 B |
| Wealth history | 7 × 4 B inline, plus the review day |
| Renown | 184 B inline including the visible cursor, last harm time and outstanding restitution, alongside signed karma and recovery ceiling (4 B), eight optional fortune receipts of 12 B (96 B), receipt cursor, and three vector handles for objective deed counts, floors where the person read their own posted name, and per-town publication receipts. Deed counts use 4 B per authored kind, allocated on the first deed; named floors use 1 B per encountered floor and publication receipts use 8 B per read town. Deed and luck beliefs use the existing bounded belief storage, each capped at 24. Registry board history is world-owned: 32 B per board plus 20 B per posted name at its authored bound; all capacities are counted |
| Daily fame | World-owned running totals use 4 B per subject and a 24 B history handle per subject, plus two 24 B outer vector handles on the native target. Each `FameDay { day, fame }` uses 8 B per subject per calendar day, including day 0, days spent wholly in an activity, and days after the subject died. Each series initially holds one sample and grows in steps of 32, so spare backing stays below 256 B per subject. At day 180, samples occupy 1,448 B per subject plus spare backing. Deed mutations and holder deaths update running totals; advancing the calendar appends those totals without scanning beliefs. Temporary before/after contribution lists contain at most one 8 B `(PlayerId, weight)` row per subject in that holder's deed range (normally at most the authored cap of 24 beliefs, and always within the 768-belief structural memory bound). All retained capacities are counted. Snapshot format 46 persists both totals and histories and validates the current totals against independently reckoned held deeds on restore; earlier saves are rejected. |
| Paid knowledge sales | `KnowledgeSales { week, count }`, 8 B inline, no heap |
| Recent shock | `ShockStatus { event, time }` is 8 B; its `Option` is 12 B, inline in the mind, no heap |
| Causal references | Per person, an 8 B optional decision receipt owned within the active plan, and three optional `(GoalKindId, EventId)` pairs (36 B) in one world-owned vector indexed by `PlayerId`. The receipt adds 8 B to `Player` and replaces the former world-owned optional decision-event vector; no new backing allocation is added. Goal-vector capacity is counted |
| Traits and drift | current and base traits, cumulative and pending drift (ordered maps) and per-trait weekly drift buckets; all tree backing counted. Each `DriftWeek` is 16 B (seven `i16` buckets and a flag). Review day 4 B and wealth-loss latch 1 B inline |
| Skills and inventory | two inline skill slots; proficiency and stack-inventory ordered maps; unique item reference vector |
| Mind | Owned `Mind` is 1,176 B inline, including its active intention and receipt; the controller projection `MindStatus` is 1,168 B with its optional 904 B intention. `FixedVec` stores at most 3 goals (176 B), 8 intention steps (648 B), 4 assumptions (104 B) and 3 reasons (128 B) inline, including slot discriminants and length fields, counted within `Player`. Careers, goals and methods hold IDs; repeat conditions are fixed `a2_base::Condition` values. Trait projections, goal abandonment records (up to 256 authored conditions) and consideration names in reasons retain counted backing. The 24 B training memory handle holds sorted unique `UnproductiveTrainingStatus { location, day }` rows of 8 B each, bounded by the pack's location count and counted at vector capacity; only the person's completed empty training outcomes create rows, and a new public calendar day permits retry |
| Map | `Map`, 48 B inline: two word lists, two bits to a place (known to be there; stood in) and two to a way (on the map; barred when last seen), so 8 B of backing for every 32 places and every 32 ways of the pack, laid out when the world is made and no larger however far a person walks. The three built floors (42 places, 44 ways) take 32 B of backing a person. It replaced the list of places visited (24 B inline and 2 B a place) |
| Beliefs | Bounded by the shipped `belief-limit` of 480 and per-kind caps. Evidence stores original observation time, one known root plus four supporting roots, the latest delivery identity plus four recent receipt keys, a saturating repetition count and personally observed fractional deed units. Auditor-only origin never enters controller projections. Vector spare capacity is counted. Temporary retrieval penalties change accessible confidence while retaining evidence; legitimate insertion and positive-capacity expiry can still compact facts. A native belief is 180 B (formerly 32 B), including 136 B of subjective evidence and 12 B of auditor origin; 480 slots use 86,400 B before spare capacity. Native entry sizes are measured in `memory::tests::nerve_counts_reserved_ledger_and_mark_provenance`. |
| Identity | `Gender` is a one-byte enum stored inline in each `Player`, with no backing allocation. Own and present controller projections carry it; present profiles add the existing one-byte sheet age. Generated identity uses one keyed draw per person and no retained RNG state. The full player allocation includes alignment padding |
| Relationships | Shipped bound 64; 72 B per edge, up from 64 B, including four signed reliability domains and two saturating routine counters. Four vivid memories remain bounded at 20 B each. Live commitments protect counterpart ties and memory anchors; aggregate history never fabricates an exact incident. Spare capacity is counted. |
| Persistent membership | `Option<Membership>` is bounded to 80 B inline with no heap: group ID, open membership receipt, weekly earnings, join time, own standing and five terms, private backing, an accepted explicit attack order, one knowledge visit day, and grievance provenance. This is the reserved membership reference; active membership does not occupy one of the eight ordinary work refs. The shared founding receipt retains a separate terminal obligation for each founder |
| Standing | `Standing { commitments, inbox }`, 48 B inline on the 64-bit target, contains the existing two vector handles: at most 8 commitment refs (active commitments and the terminal results the current intention still references), at most 32 inbox refs; the full history is world-owned. Grouping adds no allocation |
| Quests, exploration and failures | active and completed quest refs, completed explorations (`explored_locations`), rewarded discoveries and failures, each a vector at capacity × element size (2 B for a location id); the last action outcome (128 B inline, its loot, learned facts and event strings on the heap) |
| Fighting carry | `FightingCarry { injuries, build }` is 96 B inline on the 64-bit target: the `Vec<Wounding>` handle (56 B per wound on the 64-bit target, including condition, structural damage, detachment and a 64-bit treatment mask; records are retained until recovery rather than evicted at twelve injuries), and a `Build` of three vectors (72 B inline; one 8 B entry per weapon family used). Grouping adds no allocation or injury. A piece of gear remembers its last mending and what it was won from inside its 144 B item instance, no heap |
| Conditions | `Vec<ActiveCondition>`: 8 B each (kind, grade, the minute it ends), at most 8 (one per slot and three unslotted): 64 B of backing plus the 24 B handle inline. Each held condition also has one `ConditionEnd` in the world's scheduler (12 B payload, counted with the queue) |
| Habits | `Vec<HabitState>`: 8 B each (kind, level, last use day), at most 4: 32 B of backing plus the 24 B handle inline |
| Native player inline | `Player` is 3,808 B on the pinned native target. This includes the 68 B optional membership, 112 B romance, 40 B five-slot armor loadout, gender and the 216 B larder. These existing domains supersede the earlier 3,504 B figure; Rust field repacking makes their net increase 304 B. Nested collection capacities remain separate backing, and the observer's tree-accounting correction introduces no player state |
| Making | `Making`, 240 B inline, includes five `u16` stocks, five `u8` part counts, the known-recipe handle and existing production bookkeeping; known recipes use a vector at capacity × 2 B |
| Larder | `Larder`, 216 B inline, includes pantry and followed-lot handles, angling, meal/drink marks and tallies (cooked servings lost uneaten, and departures with whether they went fed or carrying food that keeps, fit existing padding), the 64 B countryside state (the tallies of finds, mistakes, doubles spotted, consumed, treats, and now of doubles that made their eater ill and of steps of preparation that went wrong), and the 8 B optional sitting (the place and day the cooked servings in the pantry were made or served for; none while the pantry holds no cooked serving). Pantry backing is capacity × 6 B (a kind, a grade and a count), at most 24 entries: 144 B of backing |
| Followed lots | `Larder.lots`: a vector of `LotHeld` (a lot and how many of it the pantry holds), 8 B each, at most 12: 96 B of backing plus the 24 B handle inline. The world keeps one 20 B `Lot` for each count it follows (kind, grade, count, the event that tells its making or its catch, and the lot its main ingredient was taken from). Kept for the telling: no rule reads it and no view shows it |
| Day marks | `Vec<DayMark>`: 8 B each (the day, the level, the states held and the purse), one for each day a person was asked what to do on, with room taken 32 marks at a time: 2,920 B after a year of days, plus the 24 B handle inline |
| Journal and ways | `Whimsy` adds 56 B inline on the 64-bit target: two vector handles and the last-discovery minute. Each sorted `JournalFirst` is 8 B, storing a typed first and its day, each once; the maximum is derived from authored moments, dishes, fish, plants, places and songs, independent of run duration. Each active way is 4 B, at most five (20 B backing). Ownership history already held by unique items determines whether a native gift is new; no extra gift ledger is needed. World discovery records add 40 B per moment (2,880 B for 72), plus the one optional name, at most 64 characters. All backing participates in the allocation bound. |
| Retained work | World `Work` owns two counted vector handles, three counters, at most the authored retained-fight count of work records (64 shipped), and sorted unique `(PlayerId, RecipeId)` first-attempt rows (8 B each on the native target). Attempt rows are bounded by population × recipe count rather than run duration. Each record owns one ordinary engine setup; its two combatants and nested vectors are counted by `Setup::heap_bytes`. Recipe/fish profile links and all compiled profile strings, phases, thresholds and bindings are included in the pack and world allocation bounds. Two optional past weathers and the last weather day add bounded scalar world state. |
| Countryside | `Larder.countryside` adds 64 B inline: eleven `u32` read-only counters (44 B; the last two count doubles that made their eater ill and steps of preparation gone wrong in a cook's hands), one optional thrown offering (monster, ingredient and location IDs, 8 B including padding), and an optional actual enraged encounter marker (monster and minute, 12 B). It has no heap storage. Two optional weather values and the day last resolved add bounded world state and survive snapshots; no weather history grows with run duration. |
| Hazards and steps | Content, not per-person state: `Content.hazards` (one row for each ingredient or fish that harms eaten raw: a condition, an optional chance and an optional preparation step, about 110 rows of 12 B) and `Content.recipe_steps` (a recipe and a step, 3 B, about 30 rows), loaded once and shared. What a person knows of a double is a belief of the `ingredient-harm` kind in their existing belief set, at most 24 of them (the kind's cap), with no state of its own |
| Home and nerve | `Home` remains 36 B inline. `Nerve` is 320 B, up from 288 B; `Course` is 168 B, up from 136 B. Recent ledger: at most 16 × 12 B. Response provenance: 28 B per grade, at most three grades per authored entry, including onset event and optional expiry. Exact loss identities: at most eight; overflow preserves an explicitly anonymous maximum burden horizon. All vector backing and spare capacity are included in the allocation bound. |
| Marriage and courtship | `Romance` adds 112 B inline on the 64-bit target: the active `MarriageId`, three vector handles, the shared-consent reservation and recent invitation/care times. Canonical bounds are eight courtships at 20 B each and eight evidence records at 40 B each: 480 B backing at those lengths, plus spare capacity. Own marriage-history references use 4 B per record and survive relationship-memory eviction. World-owned marriage records are 28 B each and retained through separation and death. Own history references avoid scanning every marriage when projecting a view. All collection capacities are counted by the memory audit. |
| Expedition | `Player.expedition` and `Activity.expedition`, each an `Option<ExpeditionId>` of 8 B inline, no heap: `Activity` is 96 B with them; both references are counted within the grouped `Player`'s 3,808 B inline size. The expedition itself is world-owned |
| Passive cognition metrics | 136 B inline, up from 120 B: four `u32` attempted-turn, rejected-action, rejected-act and retry-fallback counters add exactly 16 B. Existing storage includes decision, switch and intention counters, a duration-frequency map (grows with distinct completed intention durations), a daily persistence vector (grows with run length) and the current day's intention vector. They are causal snapshot state, never controller inputs, and are counted |

The shipped base belief capacity is 480, with a structural ceiling of 768. The
resident-state gate is 384 KB per player; both memory allowances were tripled on
2026-10-07.

HTML report layout is authored in templates, including mention tags, library
entries, inline asides, icon symbols, fragment-bank wrappers and battle sheets.
Worldlab assets include the canonical battle templates through
`templates/battle/`; an external asset directory supplies that nested directory
along with the other templates. Copy the source asset directory with `cp -RL`
to materialize the canonical battle-template symlink in an independent asset set.
`a2_battle_text::sheet::Templates` lets a caller
supply the presentation; the existing standalone sheet functions retain built-in
assets. Beat grouping, viewpoint filtering, evidence, damage accounting and
narration phrase choice remain typed Rust. Explanation wording is authored in
text templates; its interpolation preserves typed mention spans and the
plain-text representation.

Frequently repeated report tags accept only named scalar slots, optionally
marked `safe` for already-rendered markup. Their literal pieces are compiled
when assets load; unsupported expressions and missing fields fail loudly.
Ordinary templates use strict MiniJinja evaluation. Both write escaping into
the output buffer instead of allocating intermediate escaped strings.

One HTML render shares reduced daily economies across floor tabs. A present
snapshot is decoded and validated once; tabs retain their own cutoff and final
state. This cache is temporary presentation data and adds no simulation,
snapshot or pack state. `render_with_timings` exposes passive render durations;
ordinary renders do not collect phase timings. The `report-timings` example
uses the same allocator as Worldlab and reports those costs for a saved run.

Checkpoint loading passes its already-decoded state to `World::restore_decoded`
after checking the encoded save format, shared chronicle prefix and complete
world hash. This entry point validates native functions and pack fingerprints,
rebinds runtime content and battle links, and checks all state invariants just as
byte snapshot restoration does. It avoids an extra serialization and decode;
the checkpoint integrity hash and every existing validation remain required.

Frozen reports collect dealings, reputation and hearing references once per saved
world. `a2_analysis::knowledge::dealings_all` returns every player's dealings in
retained player-slot order, replacing the single-player query. These temporary
report collections add no simulation or snapshot state: hearing references use
two native indices per entry, death references use one event ID, and sparse
reputation and judgment maps hold only represented subjects. Biography outcome
queries borrow the existing per-player event lists. Registry publication groups
borrowed deed beliefs per holder for that publication only; each holder's checked
name subtotal and the original player order remain unchanged.

Fight narration uses `a2_analysis::fights::DossierIndex` borrowed from a frozen
world and content pack, replacing the free `dossier` query. It stores the minimum
retained fight ID per player and only two-person friendship and rescue records.
Each relation retains the maximum chronicle timestamp through its position, so
even an unrelated future event stops a historical reading at the same point.
Vendor and bulk-market projections reuse one lazy haggling value within their
quote batch. A steadiness query reuses its personal modifier totals for its
strain thresholds, retaining the separate rounding and checked applications.
None of these derived calculations survives a simulation mutation.

Belief capacity is reconciled in the mutations that change it: strain crossings,
temporary and enduring responses, lifestyle and collection grades, and the application, replacement,
expiry or removal of conditions that affect memory or steadiness. Eviction preserves
active plan assumptions and friend facts and retains the existing ordering by news,
confidence, age and fact key. The invariant check identifies the player, collection,
held count and limit if a writer violates a bound.

Native receipt fields are defined once in `content::native_chronicles` and expanded
into both the pack's expected schemas and `sim::receipt::Receipt`. Rust checks that
each field type agrees with its declared domain and group bound. Native writers cannot
supply an undeclared field, omit a required field or substitute another ID domain.
Pack compilation and loading reject a native schema that differs from that contract;
runtime checks still validate dynamic entity IDs and causal order.

Measured with pinned `nightly-2026-09-15` (`rustc 1.100.0-nightly`,
`574ff7d98`) on `x86_64-unknown-linux-musl`, comparing upstream `8cd0431` with
the integrated implementation:

| Inline type | Upstream | Integrated | Change |
|---|---:|---:|---:|
| `Player` | 1,208 B | 2,168 B | +960 B |
| `World` | 3,120 B | 992 B | −2,128 B |
| `MindStatus` | 184 B | 1,080 B | +896 B |
| `IntentionStatus` | 96 B | 840 B | +744 B |
| `CognitionMetrics` | 120 B | 136 B | +16 B |

These are inline layouts, not total resident allocations or snapshot sizes. The
fixed goal and intention arrays remain resident even when empty; mind, intention
and cognition storage are already inside `Player` and must not be added again.
Nested action payloads, goal abandonment records and explanation strings retain
separately counted backing. Repeat conditions have no string backing.

World content and battle packs are immutable shared `Arc` handles. The world's
992 B includes those handles; the allocation bound additionally charges each
complete pack's inline storage and backing once per world, plus its 16 B `Arc`
reference-count header on this target. Derived runtime reference tables and
prelinked battle tables are included. This is conservative for a concurrent batch:
several worlds may share a pack, but each world's bound charges the complete pack.

Compiled runtime references include dense trait and condition masks indicating
whether each definition has any steadiness modifier. Native nerve reads omit
sources marked false and keep the existing ordered checked reducer for all other
sources; generic model reads continue to inspect the authored definitions directly.
The masks add no player state. Their resident size is
`2 * size_of::<Vec<bool>>() + (trait_capacity + condition_capacity) * size_of::<bool>()`:
48 B of handles on the native 64-bit target and one byte of backing per trait and
condition at construction. They are rebuilt on pack loading and are excluded from
pack bytes, fingerprints and snapshots. After editing authored definitions, call
`Content::resolve_runtime` before using or sharing the pack. Adding or removing a
steadiness row changes its source mask; changing an amount without changing the
row's stat leaves its classification unchanged.

World-owned state is counted in the same bound but not per player:

- **Gate tallies.** No per-player state. On the native 64-bit target, `Tallies` is
  48 B inline, each authored boss adds a 24 B sparse-row handle, each allocated
  global enum cell is 8 B, and each allocated boss `(stage, refusal, count)` slot
  is 16 B. Exact resident bytes are
  `48 + 8 × global_cell_capacity + 24 × boss_table_capacity + 16 × Σ boss_row_capacity`;
  `Tallies::state_bytes` reports this and the allocation bound includes its backing.
  Keys come only from fixed domain enums, so the maximum row count is bounded by
  the pack's boss count and enum sizes, independently of run duration. Each native
  review/decision borrows one reusable world-owned dense array of `u32` enum counts,
  touched keys held inline with a spill vector, and sparse per-boss working counts.
  Only touched cells are cleared after applying their counts. This working allocation
  is skipped by serialization, and clones/restores start with empty working capacity;
  no diagnostic data reaches a controller. `World::instrumentation_state_bytes`
  adds the 16 B scratch handle and, once allocated, a 17,560 B collector plus
  `2 × spill_key_capacity + 16 × working_boss_key_capacity` to the saved aggregate
  bytes above and the physical ledger described below on this target. The memory
  bound includes these allocations. Snapshot serialization
  uses compact integers for the fixed global cells and occupied boss rows. Weekly rows are owned
  by the native run writer, not by `World`.
  Each stage counts a specific predicate or candidate invocation once with one
  immediate refusal or a pass. Recipe knowledge, output stock room, station
  availability/price, treatment quality/price/availability, and offer prerequisites,
  scoring/resources/cooldowns are separate denominators. Boss goals count adoptions;
  calls count announcements; signups count requests; arrivals count attendance duties;
  musters count processed calls; attempts and wins count resolved fights. The
  formed-per-called rate divides formed raids by successful announcements, including
  calls that expired or were withdrawn before muster. Qualification counts subjective
  decision gates; the resolver does not enforce a minimum-level muster gate. An absent
  caller can still have a successful muster through the normal successor rule.

- **Opt-in tuning trace.** No saved state or persistent player fields. `World` holds
  one optional boxed buffer (8 B inline on the native 64-bit target), disabled by
  default and skipped by serialization. Enabling it allocates an event vector and
  an ordered map with at most one open activity per actor. The map keeps each
  observed activity's original location, observation start, cumulative XP and
  wallet so completion, interruption and death report the actual interval and
  net gains once. Capture begun during an activity marks the earlier minutes as
  unobserved. Ending capture emits censored intervals without completing work.
  The native writer drains event rows daily; buffer capacity, nested action,
  injury, condition and lot vectors, and a conservative map-node allocation bound
  participate in `World::instrumentation_state_bytes` and the memory bound.
  Passive gate capture also caches nerve tuples and waiting/sleep state per actor,
  plus provenance for fungible goods, stored goods and unique items. Provenance uses
  FIFO accounting for indistinguishable servings and preserves unknown stock rather
  than assigning it a maker. Each supplier action is counted only after another
  person uses its result; repeated use by that person is emitted once. State caches
  use ordered maps and supplier-use identities use an ordered set. Their map-node
  bounds and nested origin/count vector capacities are included in the memory bound.
  These are observer allocations only: no per-agent causal bytes are added, the
  world still carries the same 8 B optional pointer, and snapshots omit the caches.
  Actual aid in fights is attributed by replaying only fights with aid contributions
  against their frozen setup and accepted choices, asserting the same final digest.
  Bytes grow with events since the last drain plus currently open activities;
  the trace is an optional measurement cost outside the simulation's normal
  resident-state allowance. Every resolved encounter emits an actor row before
  significance retention, including weak fights; nonlethal duels are identified
  because their engine injuries are discarded. Skill rows identify the real
  learning source, the final capped proficiency and measured practice minutes.
  Skill loss retains the existing nerve outcome receipt as its cause and the
  proficiency that was removed. Instantaneous care has zero timed practice;
  unmeasured combat time is absent.
  Trace allocation, emission, cloning and destruction are excluded from native
  causal allocation counts and phase clocks through the existing audit scope;
  the run's total wall time still includes observer CPU work. These measurements
  never enter controller views, snapshots or world hashes.

- **Physical ledger.** No per-player or per-object state. On the native 64-bit
  target, `Ledger` is 1,872 B inline, including fixed money/service counters and
  five stock and five part rows. Each authored item row is a 160 B `Flow`:
  eight `u64` sources, ten losses, and shop col spent/earned. Exact resident bytes
  are `1872 + 160 × item_row_capacity`, reported by `Ledger::state_bytes` and
  included in `World::instrumentation_state_bytes` and the allocation bound.
  The count and allocation never grow with run duration. Postcard writes compact
  integers for these cells; a zero cell costs one byte, with 31 money/service
  cells and 20 cells per item/stock/part row plus the item-vector length. Native
  weekly writers own previous counters and sparse differences outside the world;
  the simulation stores no weekly or event history for the ledger.
  Physical holdings include living and dead inventories/pantries, every surviving
  unique item's owner, home stores and estate sale stock, and reserved batch casks.
  Equipment, belts, prosthetic references, and retained lots refer to those holdings
  and add no units. Broken gear still held is not a physical loss. A standing batch
  has its recipe and cask; its output quantity is created by the existing collection
  resolver, so no future output or made provenance is invented while it stands.
  Raw materials enter under their authored item kind, leave as `converted-to-stock`,
  and create only the stock units actually accepted. Recipe burns then affect that
  fungible stock pool. Returned casks transfer from the batch back to its owner;
  a discarded batch or a cask that cannot return has an explicit loss. Shop stock
  sales retain their stock identity because the simulation no longer knows which
  raw material those units came from. Trades, stowing and inheritance are neutral.
  Money sources/sinks balance all purses, with dead wallets shown as held estates.
  Service payments include fees transferred between people; they are shown separately
  from fees leaving the world. Economy money parts read these exact counters and
  contain no inferred remainder. `validate_invariants` checks every physical row,
  classified money totals, and shop col columns against their money categories.

- **Kept fights.** At most `retained-fights` (64 shipped) records of ordinary fights, and every attempt on a boss besides, each 288 B inline plus
  backing for the setup, choices, players, events and rewards. Each entrant carries an
  8 B optional opaque company identity plus bounded personal bonds and optional
  frozen nerve levels and weighted fight entries. Engine stress and test ledgers are
  transient, bounded by the fight event limit, and are not retained with the record.
  The battle log is produced by resolving the setup again; reward receipts preserve the
  XP, currency and loot applied by the world afterward. A boss attempt is a kept fight
  like any other, and its setup also carries the script that brings the boss through
  its phases. Kept fights are passive, are hashed with the world, and never reach a
  controller.
- **Expeditions.** Bounded by the pack's `expeditions` block, whatever the length of
  the run. Each outing that is out, and each of at most `kept` (2,000 shipped) ended
  ones, is a 160 B record with 4 B for each member, 16 B for their nerve tally and
  4 B for each lost. While it is out, and afterwards for at most `told` (96 shipped)
  of them, 80 B more plus 8 B
  for each place it came to, 12 B for each retained nerve stage and 36 B for each log line, at most `log-entries` (400
  shipped): 14.4 KB for a full log. Every other ended outing costs nothing: it is in
  the 88 B of `OutingCounts`. At the shipped bounds that is under 300 KB of records and
  under 1.4 MB of logs if every log were full; seed 1 at day 116 holds 313 KB, 1.6 KB
  a player, for 24,926 outings begun. Passive, hashed with the world, never shown to a
  controller.
- **The battle pack.** 285 KB as compiled from `content` (2.9 KB per player at 100
  players), counted by `BattlePack::memory_bytes`.
- **Combat metrics.** Two ordered maps (72 B inline): encounter bands keyed by
  `(i32, u16)` and victories keyed by `u8` level. Their backing is charged at the tree
  bound. Passive; in snapshots and hashes; controllers never read them.
- **Misinformation metrics.** Three inline `u32` counters (12 B): injured episodes,
  causally attributed harms, and injured episodes with unknown decision attribution.
  Passive.
- **Everything else the world holds**: items (144 B each plus owner, upgrade and fact
  vectors), parties, raids, commitments, messages, location and boss state, price
  rings, the scheduler, storylet cooldowns (pruned at each day start once expired),
  propagation records, story matches, the input log, enabled traces and the packs.

**The bound.** `a2_sim::memory::state_allocation_bound` counts the world, collection
capacity, shared content and battle packs, retained runtime entity slots and nested
allocations. Only chronicle backing is excluded. The B-tree estimate depends on the pinned
standard-library node layout: a node holds at most 11 entries and every non-root node
at least 5, so `n` entries need at most `N(0) = 1`, `N(n > 0) = 1 + floor((n - 1) / 5)`
nodes, each charged the full internal-node allocation. Belief insertion selects eviction victims
before inserting a new retained key, so a full cap triggers no temporary growth.

`worldlab` samples the bound initially, daily and at the end of a run, and divides the
peak sample by the player count against the 384 KB gate (393,216 bytes). A passing
result is a sampled allocation-bound check, not measured RSS or proof of the true
peak: allocator metadata, fragmentation, temporary allocations, caller-owned copies
and unsampled intra-day peaks are outside that evidence.

The sampled metrics also record the peak's minute, propagation vector backing,
live observer backing and the remaining counted storage under
`peak_allocation_bound.*`. These components come from that same live sample.
Restored snapshots omit the observer and can reserve different vector capacities,
so their allocation bounds cannot reconstruct these peak components. The observer
uses the same conservative tree-node bound as the rest of the world, including
empty retained roots, the boxed trace and every owned nested buffer.

Each native propagation record occupies 32 B, down from 36 B by sharing padding
between its typed fact and source fields. Every observation and its order remain
exact. The Rust API constructs a record with typed `FactKey` and `Source` values
and reads them through `key()` and `source()`; its serialized fields and bytes are
unchanged, including registry provenance. This changes no per-player state or
snapshot/protocol format.

**Peak verification.** Build worldlab with `--features memory-audit` and run
`worldlab audit-memory RUN`. It replays the seed and input log, requires the exact
saved final hash, and writes `memory-audit.json` (carrying the run's `code`) with the
peak of the same bound against 393,216 bytes times the player count. It captures
immediately before every operation that can reduce the bound (scheduler removals,
map pruning, relationship eviction, nested replacement, inventory removal, party
replacement, drift extraction, and each loop element that drops owned backing) and at
the initial and final boundaries; the bound cannot decrease between captures, so this
covers peaks inside a resolver. Audit state lives outside `World` and creates no
threads or saved fields. Normal builds compile the hooks out; take release timing
from the normal build.

**Chronicle.** Chronicle storage is measured separately against **< 2 KB per player
per sim-day**, using `chronicle_storage_bytes_per_player_day`: the actual lossless
encoding, including its version, fingerprint and every dictionary. The encoder is
the same one that writes `chronicle.bin`. `chronicle_bytes` and
`chronicle_bytes_per_player_day` retain their original meaning: raw postcard
serialization of the decoded events, reported as diagnostics rather than the
storage gate. Encoding temporaries and runtime are separate costs; the resident
state bound does not qualify them.

## 12. Modules

The crate graph is in [STRUCTURE.md](STRUCTURE.md). `a2-model` owns shared state,
subjective views, and pure reckonings; `a2-agent` owns decision code; `a2-sim` owns
the world, scheduler, and resolvers. `a2-sim::bridge` is the only code that knows
both the world and the battle engine.

## 13. Performance

- The gate is < 5 s for a full 100-player run in a release build. Seed 1 clears the
  floor in about one second (21 sim-days, 18,288 decisions). If a run takes much
  more, profile before adding cognition. The performance campaign and its measured
  shares are in [PERF.md](PERF.md).
- Decisions are the cost center: method scoring is bounded by
  `goals × methods × considerations` curve evaluations plus selector queries over
  beliefs.
- `worldlab batch` records decisions per second and ns per decision for every run;
  `worldlab bench` appends complete metrics, population, day cap and instrumentation
  flags to `experiments/bench.json`. Its default cap is 60 days. No new mechanic may raise ns-per-decision by more than
  2x without a decision entry.
- A review or decision asks the same subjective questions many times (how far, do I
  know it, how dangerous, where would I train). `a2_agent::Deliberation` borrows one
  observation and the pack for one call and keeps those answers: one shortest-path
  search answers every destination. It is working memory, never state: it is not
  stored, not serialized, and reads only what the observation holds. A helper that
  asks such a question takes the deliberation; a new one must be opened for any other
  observation, including a modified copy.

Gate disposition counts do not add made-origin state. `making-collected` counts batch
collection actions. `made-sold`, `made-equipped` and `made-transferred` count transactions
of unique items bearing the existing maker metadata, including workmanship on an item;
repeated transactions are counted again. `items-sold` counts item units sold to shops,
`items-used` counts food, drink and remedies used, and `funnel.items.held_units` counts
physical item units in all player and dwelling holdings and non-destroyed unique items,
including dead players. Belt, lot and equipment references add no extra physical units.
Bulk stocks and parts have different units and are outside these item totals. Fungible
holdings erase origin, so these counts cannot be divided into an individual made output's
completion probability or treated as exclusive sold/used/kept fates.

### Persistent travelling bands

A group has an inline slot bounded to 768 B, retained after dissolution. The shelter-effect bit records whether the current prestige reader applies the authored marked-member penalty. A registered
guild has at most forty-eight ascending members; a band has six. Shared backing is bounded
by the level table, 32 household `Lot` entries (20 B each), sixteen ledger
entries (40 B each), and 96 carried-loot references (4 B each). Vector spare capacity
is counted by `state_allocation_bound`; the former band was about 2 KB at those bounds. Registered backing additionally counts six offices, two hall references, ten works, five standards, eight squads of six, sixty-four pooled claims, eight stances, forty-eight private backing references, nine commands and forty-eight expiring visitor grants. Every nested capacity participates in the allocation bound.
Dissolution releases the backing, returns the purse to the last member (or their
estate), leaves unique store items at its address, and classifies discarded bulk as
lost. Its typed name, founding date and ending date remain available to histories.
Band names are held once in the world pack; controllers receive display names and
typed group identity. Group purses and goods participate in the existing financial
and physical ledger checks. Store transfers validate the complete bundle and restore
the carrier's state on any failure before changing unique ownership.

### Tempo storage

`Policy.encounters` adds one field of a three-variant enum (one byte before
struct alignment), with no per-player heap allocation. The battle-local `Tempo`
record owns prepared sources, warned actors, used second winds, fallen actors and
voice causes; it keeps tide, the latest precise attack cause and aftermath
attribution inline. Kept fights serialize that record and their optional opening.
The world-level tempo metrics are integer counters, with no per-player storage.
Each entering combatant's scoped command list adds a 24 B vector handle to its
retained setup and 16 B per command of backing, including spare capacity. Commands
are bounded to one per issuer and sorted by actor ID. This adds no inline player
state; retained setup backing is included in the existing fight memory audit.

The encounter policy enlarges the policy saved in a crafting session by alignment;
`Making` is 240 B and the combined player gains 8 B from that session layout.
### Nerve expedition storage

Each expedition is 160 B inline (24 B added for its member nerve vector). Its
permanent member tally is 16 B per member: entry/after stress, total strain and
easing. A retained `Detail` is 80 B (24 B added for nerve stages), with 12 B per
stage, bounded by the authored expedition log limit. The recent nerve ring is
for live inspection; retained chronicle source events reconstruct the report's
complete course without retaining another per-person timeline in world state.

Native hearsay reads select a subject's contiguous deed range from the holder's
sorted belief keys before adapting them to the shared name reducer. Gossip
retains its frozen belief and stake snapshots, sorts each speaker's topics once
at their first actual conversation, and applies current sharing policy in each
pair. One temporary ordering flag per attendee lives only for that session; no
per-agent state or mutation order changes. Registry read receipts are checked
before copying a board that the player already read.

The authored `local-audience` deed witness policy reuses the performer's local
attention projection once, includes living event participants and the performer
at the event location, then deduplicates and orders witnesses by player ID.
This bounds ordinary direct deed broadcasts while retaining gossip and registry
propagation. It allocates a temporary witness vector and adds no persistent
per-agent state. World pack format 41 includes the new witness vocabulary.

Learning borrows direct event-cause IDs until a changed tracked belief survives
retention. The chronicle then owns the final reasons. Empty decision terms allow
the supplied cause vector to become that persisted backing; stable deduplication
keeps the first causal weight and repeated noncausal terms. Cause validation
counts and walks the existing reason slice without a temporary collection.
Causal order, schema checks and receipt-before-consequence recording stay unchanged;
these ownership changes add no persistent per-agent state.

### Anatomical battle campaign storage

Measured with the pinned nightly on x86_64: `Wounding` is 56 B, battle `Injury`
is 24 B, `Equipped` is 20 B and `BossState` is 136 B inline. Boss state adds
three vector handles for retained injuries, gear and extraction identities,
and one for surviving guard setups; `CombatantSetup::heap_bytes` accounts
for each guard's nested collections. The world memory audit counts these
capacities. Injury records no longer silently evict active injuries at twelve.

Battle parts retain detachment and attributable stump trauma; wounds retain
a 64-bit treatment mask and causal attribution. Perception adds complete
source postures, factored live part choices and the viewer's usable carried
weapon techniques. Impact/death/phase ledgers survive recorder-off operation
and participate in outcome equality and hashing. These are per-fight vectors,
not additional inline fields on every world player. Bodies support 64 parts,
256 source keys and 256 gear instances. Snapshot frames bind state to the
compiled battle content fingerprint; hashing is deferred to snapshot use.
