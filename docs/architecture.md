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
- Adding a duration is checked. A deadline beyond `u32::MAX` panics with
  `simulation time overflow`; healing and trap deadlines follow the same rule.
  Explicit `u32::MAX` window sentinels remain values, not saturated additions.
  The clock width does not remove narrower calendar or lifetime-counter limits;
  [NUMERIC-ENVELOPE.md](NUMERIC-ENVELOPE.md) records those stops.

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
    GuildMeal { day: u32 },                       // the day's guild-hall effects on members
    GuildMeetingDeadline { group: GroupId, until: SimTime }, // a guild meeting closes and is reviewed
}
```

The guild events, like `ConditionEnd`, carry what they were scheduled for (a day,
a meeting's end) and do nothing if that no longer holds when they pop.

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
        BossReset { boss } => /* boss whole again, unless it has fallen */,
        GuildMeal { day } => /* if still that day: daily_guild_halls() */,
        GuildMeetingDeadline { group, until } => /* if that meeting still ends then: guild_meeting_review(group) */,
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
        let view = /* the player's borrowed AgentView */;
        let mind = a2_agent::review_counted_in_view(&mut view, &self.content, ..); // career, goals, intention
        /* record career, goal and intention changes in the chronicle */
        let turn = a2_agent::decide_counted_view(&view, &self.content, ..);
        if self.apply(p, turn).action_failure.is_none() { return; } // schedules the next wake
    }
    self.wait_after_rejection(p);                        // three rejected actions: wait 30 minutes
}
```

The fallback wait is the world physics' `rejected_turn_wait_minutes` (30, set in
`crates/base/src/calibration.rs`).

Paid hub journeys can complete without advancing the clock. An intention advances
past a completed travel step when the person's own location proves arrival.
Replacement-weapon routes require room for the remembered item alongside purchases
already queued in the turn. A full pack therefore cannot send someone between
instant gates seeking stock they could not buy at either destination.

Instant work is permitted while it makes finite progress. An `advance_to` call
counts decisions since its clock last changed and panics after
`64 * max(retained_population, 1)` decisions in one minute. This is a shared
budget: one person may consume it, and the diagnostic ranks the last decision
makers with their latest turns. A separate per-person ceiling is deliberately
not added; it would change accepted cooperative wake batches. The decision counter and its minute persist with the world so yielding or
restoring cannot reset the structural guard. The diagnostic tail is transient. A tripped ceiling is an
integrity failure, not `Wait`, an action refusal, or a recorded run end. The
general ceiling and the fixed instant-journey/supplier regressions do not
establish that the final full-year controller comparison completes.

**Legacy laboratory lockstep.** An external controller is not called by the
world. `run_until` returns with
`pending` set; the harness reads the observation, calls
`submit_external(player, turn)`, and runs the world on again. Each submitted turn
is appended to the input log with `(time, seq, player, attempt)`. A rejected action
leaves the decision pending with `attempt + 1`; the third rejection makes the
player wait 30 minutes (or, inside a fight, lets habit choose). Because the loop is
single-threaded and strictly ordered, only one external decision can ever be
pending, so lockstep needs no synchronization. [protocol.md](protocol.md) specifies
the exchange.

In legacy lockstep, a player who fights by hand can also be owed a choice inside
an episode. The world
tries the episode on a copy first; if a fight stops for want of a choice, the
question is put to the controller and the episode is ended again from its start once
it is answered, with every earlier choice replayed. How an encounter becomes a fight
is specified in [BATTLE.md](BATTLE.md) section 9.

### Live sessions and fine time

`a2-runtime::GameSession` is the transport-free execution root. Hosts submit
ordered normalized inputs and a permitted simulation horizon. Its fine instant
is `{minute: SimTime, subminute_millis: u16}` with the fraction below 60,000;
conversion and overflow are checked. JSON fields remain exact integers. Initial
live pacing is one real minute per world minute and one simulation second per
battle tick. CPU time and renderer speed never determine those conversions.

Advancement has a work budget and can yield without advancing past due work.
Inputs already admitted at a cutoff settle before the opportunity at that instant;
inputs submitted after settlement cannot replace the completed slot. The host
records authoritative input order, never client timestamps. Missing intentions
use standing behavior and do not block other characters. Takeover and revocation
are ordered causal inputs, and commands recheck the active generation when used.

Live encounters retain the battle engine state and explicit episode continuations
for hunting, travel, exposed gathering, stalking, and dungeon alarms and lairs.
Duels and assaults use the same retained owner through a typed player-combat
settlement context. The bridge owns translation and settlement; the engine owns
mutable combat body and equipment while participants are engaged. Ordinary world
actions cannot use committed equipment or independently heal a stale body.
Fine battle work interleaves with world events; legacy whole-episode replay is only
a laboratory mode. On a hostile interruption, safe rest earns only its elapsed
recovery before combat; unfinished atomic work is cancelled, its paid costs remain
spent, and its old wake is invalidated. It earns no full completion output.

Participant ownership remains indexed while an encounter frame is temporarily
removed for stepping. Native trauma, relief and condition callbacks target that
owner through typed boundary inputs, including callbacks caused by another fight.
Their instant cannot precede the latest active owner frontier. Incremental stress
publication retains source links and separate watermarks; terminal publication
finishes before native death and aftermath callbacks, so final carryover neither
erases nor repeats grief received during combat.

Each retained encounter adds an 8 B fine causal frontier, and each nerve source link
adds an 8 B delivery instant. These distinguish a physical boundary between combat
ticks from its engine tick label, preserve reprieve reset timing after later work,
and keep terminal cleanup monotone after owner release. The census includes these
inline fields through the existing frame and source-vector element sizes.
Each typed boundary receipt also adds a 4 B processed-occurrence watermark. It is
derived from the running engine's issued sequence and queue length, so no engine
state counter or native outcome changes. Receipt-vector capacity uses its updated
element size in the same census.

Server pacing uses a monotonic clock outside the causal crates. A service outage
resumes from the durable simulation horizon, with a new wall anchor. It never
authorizes advancement over the missing real-time interval. Persistence fences
every authoritative commit by owner epoch and expected committed position.

### Why event-driven

An agent hunting for three hours costs nothing for three hours. Decisions happen only
when an episode ends or something wakes a player, which leaves the budget for richer
cognition per decision.

## 3. State layout

One `World` owns domain state. A live `GameSession` owns that world plus pending
normalized inputs, control generations, bounded plans and decision opportunities.
No globals, no interior mutability, no caches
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
    pub items: Vec<ItemInstance>,       // unique items only (weapons, armor, guides, books, keepsakes...)
    pub groups: Vec<Group>,             // persistent bands and registered guilds
    pub parties: Vec<Party>,
    pub raids: Vec<Raid>,
    pub standing: CommitmentHistory,    // complete commitments and message histories
    pub marriages: Vec<MarriageStatus>,

    // per-content-entity runtime state (index = content ID)
    pub locations: Vec<LocationState>,  // spawn pool, last replenishment, discovered flag
    pub bosses: Vec<BossState>,         // hp, phase, engaged-by, attempts, injuries and guards
    pub floors: Vec<FloorState>,        // one for each built floor
    pub market: Vec<Vec<u32>>,          // per item kind: recent player-trade unit prices (truth of `market-price`)
    pub traps: Vec<TrapState>, pub rooms: Vec<RoomState>, // see "Traps, hidden rooms and chance"
    pub waters: Vec<WaterState>, pub chests: Vec<ChestState>, pub dwellings: Vec<DwellingState>,
    pub moments: Vec<MomentState>,      // first finders and names of authored moments
    pub weather: Weather,               // today's, plus a two-day history

    // scheduling and history
    pub queue: BTreeMap<(SimTime, u64), EventKind>,
    pub decision_queue: Vec<PlayerId>,  // players owed a decision, in order
    pub chronicle: Vec<ChronicleEvent>, // Tier 2
    pub goal_events: Vec<[Option<(GoalKindId, EventId)>; 3]>, // each active goal's adoption event
    pub career_events: Vec<Option<EventId>>, // the event that put each person in their career, by person
    pub wedding_events: Vec<EventId>,   // the wedding event of each marriage, indexed like `marriages`
    pub fights: Vec<FightRecord>,       // encounters worth keeping, ascending by id
    pub expeditions: Vec<Expedition>, pub told: Vec<ExpeditionId>, pub outings: OutingCounts,
    pub registries: Vec<RegistryBoard>, // posted names, per town
    pub propagation: Vec<PropagationRecord>, // who learned which fact from whom (never readable by agents)
    pub storylet_cooldowns: BTreeMap<(StoryletId, [u32; 4]), SimTime>, // keyed by exact cast (unused roles = u32::MAX)
    pub input_log: Vec<InputRecord>,    // every external turn submitted
    pub pending: Option<PendingDecision>,
    pub pending_battle: Option<PendingBattle>, // the fight a pending decision is about, if any
    pub ended: Option<EndReason>,       // FloorCleared { boss } | AllDead | Stalled
    pub money_initial: u64, pub money_sources: u64, pub money_sinks: u64, // conservation ledger
    pub tallies: Tallies, pub ledger: Ledger, // gate counts and the physical ledger (§11)
    pub combat_metrics: CombatMetrics,  // passive, never read by controllers
    pub misinformation_metrics: MisinformationMetrics, // passive, never read by controllers

    #[serde(skip)] pub content: Arc<Content>,    // the world pack, restored beside the snapshot
    #[serde(skip)] pub battle: Arc<BattlePack>,  // the battle pack, likewise
    #[serde(skip)] pub telling: Arc<TellingPack>, // words only: nothing decides on them or hashes them
    #[serde(skip)] pub traces: Vec<DecisionRecord>, // Tier 3, off unless a traced player is set
}
```

A player keeps domain state in its owner modules (`life::leisure::Nerve`,
`fighting::FightingCarry`, `social::Standing`, `renown::Renown`,
`relationships::Romance`, `guilds::Membership` and the `life` structs). The world
keeps the full commitment and message histories in `social::CommitmentHistory`;
people hold bounded references into them. Those histories grow with the run: a meal
offered at a host's table is one commitment and one message whether it is taken or not,
and hosts offer their spare servings most days, so they are the largest routine source
of that growth. Snapshots of an earlier `SAVE_FORMAT` are rejected rather than migrated.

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
    pub group: Option<Membership>,     // a persistent band or guild
    pub party: Option<PartyId>,
    pub raid: Option<RaidId>,
    pub expedition: Option<ExpeditionId>, // the outing they are on; none in a safe place
    pub wallet: u32,                   // col
    pub wealth_history: [u32; 7],      // wallet at the last 7 daily reviews (for "lost half my wealth")
    pub policy: Policy,                // reflexes: thresholds, tavern talk, lodging, encounters (protocol.md §8)
    pub inventory: BTreeMap<ItemKindId, u16>, // stacks
    pub unique_items: Vec<ItemId>,     // sorted
    pub weapon: Option<ItemId>, pub armor: ArmorLoadout,

    // read at decisions
    pub traits: BTreeMap<TraitId, Permille>, // current; base_traits and drift maps beside it
    pub slots: [Option<SkillId>; 3],   // skill slots; the third opens at `third-slot-level`
    pub proficiency: BTreeMap<SkillId, Permille>,
    pub mind: Mind,                    // career, goals, active plan with its decision receipt
    pub map: Map,                      // places stood in and ways seen: bits, kept for good, no belief
    pub beliefs: Vec<Belief>,          // bounded, see knowledge-and-social.md
    pub relations: Vec<Relationship>,  // relationship edges, what is known of each person, and their memory rings
    pub standing: Standing,            // bounded commitment and inbox references
    pub renown: Renown,                // karma, fortunes, deed counts, the system's mark
    pub romance: Romance,              // preference, courtships, marriage references

    // wounds and the body's long account (see BATTLE.md)
    pub fighting: FightingCarry,       // injuries and build retained between fights
    pub nerve: Nerve,                  // stress, leisure and the nerve course, including mourning
    // what they are carrying for now, and what has hold of them
    pub conditions: Vec<ActiveCondition>, // kind, grade, until; in the order taken on; at most 10
    pub habits: Vec<HabitState>,          // kind, level, last use day; ascending by kind; at most 4
    // daily life: whimsy (journal and ways), sheet (background), making, larder, home,
    // apothecary, medicine, and one DayMark per day decided on
    // ... plus quests, explored locations, the last outcome, failures,
    // drift bookkeeping and passive cognition metrics
}
```

`Controller::External(slot)` is hashed state; what stands behind the slot (a live
harness or a replay) is outside the world.

A person holds at most one condition in each of the seven slots (`meal`, `drink`,
`stimulant`, `mood`, `sleep`, `bleeding`, `infection`) and at most three with no slot. `World::apply_condition`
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
  alone, a party, a raid against a boss), its purpose (the method of the leader's
  intention when they set out, if they had one; recorded, never read by a rule), its members and its lost, how it would end if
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
  what groups them. Most outings are of this kind; keeping a header for every one
  would grow with the length of the run.
- **Of the rest**, the `kept` heaviest keep their record without the detail (168 B and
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
the place's creatures. The charnel pit, the whispering idol and the snuffer do no
harm and strain the nerve of everyone there instead; a snuffer also puts out their
light ([STRESS.md](STRESS.md)). A death is laid to the trap (`DeathCause::Trap`, with the
springing as its reason). A hidden room holds nothing, a cache (there once), a rest
(there every time) or a lair (cleared once). The chance events are a hurt party (tended
only if someone has given a slot to first aid), a fallen passage, a spring, a cache, and
another group met in the dark, which is two real groups standing in one place telling
each other what they hold of its traps and rooms. The chance events are not storylets:
they happen to a group rather than being offers one person makes another, and the
meeting in the dark is resolved the same way for both groups at once. A labyrinth
level is an ordinary place (`crates/content/src/labyrinth.rs`).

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

### Recording and consequences

Every chronicle event goes through `World::record`, which checks it against its
kind's schema (roles and typed fields), stamps its expedition, writes the
expedition's log line and then applies the kind's **consequence lines** in the order
they are written in content: `strain` and `ease` on a role's nerve, `deed` for
renown, `karma` and `luck`. A role that is a group applies the line to each of its
members. A resolver therefore records what happened and the kind says what that does
to the people in it; adding a consequence is a content change. Some strain stays in
its resolver where moving it would change the order of mutation: a witnessed death
(after inheritance and trait drift), a near death, daily and rent strain. A broken
promise passes its precise break reason to the consequence loop as transient context,
since one person may owe several duties in one commitment; it is not saved and adds no
chronicle field.

Native receipt fields are defined once in `content::native_chronicles` and expanded
into both the pack's expected schemas and `sim::receipt::Receipt`. Rust checks that
each field type agrees with its declared domain and group bound. Native writers cannot
supply an undeclared field, omit a required field or substitute another ID domain.
Pack compilation and loading reject a native schema that differs from that contract;
runtime checks still validate dynamic entity IDs and causal order.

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

Every ID is a `#[repr(transparent)]` newtype with `Ord` and no arithmetic, defined
in `crates/base/src/ids.rs`. Two families:

- **Content IDs** (compiled, `u16`): `LocationId`, `EdgeId`, `MonsterId`, `BossId`,
  `ItemKindId`, `SkillId`, `FactKindId`, `GoalKindId`, `CareerId`, `MethodId`,
  `ChronicleKindId`, `TraitId`, `StoryletId`, `ConditionId`, `RecipeId`, `MomentId`,
  `TrapId`, `RoomId`, `StressCauseId` and the rest of that file. Assigned by Cardinal
  and regenerated in `ids.lock` in deterministic source order. They are dense within
  one fingerprinted pack; deleting authored content requires no retained source
  declaration. Changed packs may renumber IDs, and snapshots reject a mismatched
  content fingerprint.
- **Runtime IDs** (`u32`): `PlayerId`, `ItemId`, `GroupId`, `PartyId`, `RaidId`,
  `CommitmentId`, `MarriageId`, `MessageId`, `EpisodeId`, `EventId` (chronicle),
  `FightId`, `WorkBoutId`, `ExpeditionId`, `LotId`, `PostingId`. Allocated from
  monotonic counters and never reused. Most are the index of their table; the
  records that are dropped when they stop mattering (ended expeditions, unkept
  fights) are found by id.

Behaviour that is code is a Rust enum rather than an ID: the proposal kinds
(`a2_protocol::Proposal`), duties and `ReasonRef`. Content supplies their numbers
(`obligation-base`, the relationship rules) by name.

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
fn mul_div(a: i64, b: i64, c: i64) -> i64;      // floor(a*b/c), c > 0; a*b must fit i64
fn ceil_div(a: i64, b: i64) -> i64;             // for durations: positive work never rounds to zero time
fn lerp(a: i32, b: i32, t: Permille) -> i32;
```

**Curves.** A `Curve` is 2 to 8 `(x: i32, y: i32)` points, x strictly ascending,
evaluated by linear interpolation with `mul_div`, clamped at the ends. Construction
and deserialization require each adjacent segment's `dy * (span - 1)` to fit `i64`;
endpoint queries never multiply the full span. Deserialization retains unused
storage so valid pack bytes and fingerprints do not change. All
non-linear shapes (bells, thresholds, diminishing returns) are authored as curves
in content. There are no `exp`, `log`, `pow`, or `sqrt` calls anywhere.

Composed relief, utility, recovery, Gini and lifetime reporting have local wide
calculations where their supported input types require them. They preserve the
original successive floors and checked conversions. The shared helper has no
wide fallback; supported domains and enforced ingress rules are in
[PORTABILITY.md](PORTABILITY.md).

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
state.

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
  `a2_base::rng`, re-exported with `stream` by `a2_sim::rng`.
- **Generator**: an in-house PCG32 (PCG-XSH-RR 64/32), with its own test vectors. We
  do not use `rand`, whose algorithms are not stability-guaranteed across versions.
- **Draws**: `roll(p: Permille) -> bool` uses `(next_u32() as u64 * 1000) >> 32 <
  p`; `range(lo, hi)` uses Lemire's method with rejection.
- **Tags** name the purpose (`Spawn`, `Encounter`, `Drop`, `Upgrade`, `Gossip`,
  `BattleSeed`, `Weather`, `Forage`, `Trap`, `Moment`, `Break`, `LocalAttention`,
  `Crime` and the rest of the enum). `Combat`, `Boss` and `LastAttack` are no longer
  drawn from (fights have their own seeded streams under `BattleSeed`) and stay
  defined because discriminants are append-only. Typical keys:
  `(Encounter, player, episode_id)`.

Keyed streams mean a new draw in one system never shifts another system's results.
A/B experiments therefore compare like with like (common random numbers), and code
changes in one subsystem leave unrelated runs intact.

**Chance that favours or harms a person** goes through one gateway,
`World::chance(kind, person, a, b, odds) -> Drawn` (`crates/sim/src/chance.rs`). Each
kind of such draw (a drop, a find, a bite, a grade, a wound going bad, a trap's notice,
a hidden room, who is taken) is a `chance-draw` row in `rules/world/chance.kdl`, naming
its `RngTag`, which way is good (`success`, `failure`, `higher`, `lower`, or `choice`
for a weighted or victim pick whose indices do not order outcomes) and its karma lean.
The gateway opens the row's stream, shifts the odds by the person's karma times the
row's lean (bounded by the karma limit), draws, and returns the value with the odds it
was drawn at, so a page can say how much luck moved it. A site that draws several times
from one stream keeps its generator through the gateway (`ChanceStream`), including
rejection and conditionally consumed draws. Draws with no person on either side
(weather, names, spawning, market prices, population generation, subjective offer
sampling) keep their own streams outside it.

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

**Complete session digest.** The session checkpoint has its own magic and format
and contains the world together with every future-causal session field. Its BLAKE3
digest differs when two otherwise identical worlds have different future inputs
or authority. Transport delivery counts, wall timing and diagnostics remain outside
the causal session. Restoration validates the exact original world/battle pack
bindings. Equal legacy world hashes alone do not prove live replay equivalence.

**Snapshot validation.** Restoring a snapshot validates every state invariant.
Full validation walks the chronicle in order: a cause must name a strictly earlier
(time, ID) pair in the preceding prefix, never a current or later event. Each
commitment also retains its earliest receipt ID, set by the writer before
consequences run, so recording checks causes in constant time; full validation checks
that ID against the ordered pass, using a temporary dense vector.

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
| 0 | `meta.json` (seed, content and battle fingerprints, executable digest, players, day cap, profile, floors completed, end reason, final hash), the compiled packs, and the input log | always | replay and analysis |
| 1 | initial snapshot: full `World`; daily, final and floor checkpoints: live state plus a shared chronicle prefix and complete world hash | initial state, elapsed-day boundaries, floor completions and the end | replay, worldlab |
| 1 | weekly aggregate state, prices and classified flow differences | initial state, elapsed-week boundaries and one replaceable final checkpoint | worldlab inspection |
| 2 | chronicle: significant events with reason codes; fight records; propagation records; derived typed story matches (never read by the simulation) | always, bounded | biographies, worldlab |
| 3 | decision traces with full consideration breakdowns | on demand, by replaying between two snapshots with a trace player set; `history` replays the ones its page links to and `keep-decisions` stores them | worldlab only |

A run lives in a directory:

```
runs/<name>/
  meta.json          seed, fingerprints, executable digest, params, floors, end reason (RUN_FORMAT)
  release/           immutable manifest, build recipe, calibration and six packs
  inputs.log         length-prefixed postcard frames, one InputRecord each; empty if no externals
  snapshots/d000.bin … dNNN.bin, floor-NN.bin, final.bin
  weekly.bin         checksummed aggregate samples; completion binds the final world hash
  chronicle.bin  fights.bin  propagation.bin  story-log.bin   Tier 2, kept apart for fast queries
  observations.json  peak-state-bytes.txt                    emergence detections; peak of the memory bound
  decisions.bin      optional: the Tier 3 scoring a history links to (`worldlab keep-decisions`)
  tuning.bin         optional: the opt-in tuning trace (§11)
  decisions-replayed.bin  economy-days.bin   derived by a history render and bound to its executable; safe to delete
```

Daily, final and floor checkpoints store a chronicle prefix length and the complete
world's hash. Restoring adds that prefix from the shared `chronicle.bin`, checks its
hash and validates the reconstructed world before replaying. `chronicle.bin` stores
that history through the lossless `A2CH` codec: a version and content fingerprint,
first-appearance dictionaries for event headers, typed tails, ordered reasons and
names, and reversible integer distances for times and causal references. Every
event field, reason, weight and name is retained. Dictionaries live outside `World`;
its canonical serialization and hashing remain unchanged. Initial snapshots retain
the complete canonical format; later saved checkpoints do not duplicate the raw
chronicle. The checkpoint envelope and codec belong to run storage.

Checkpoint loading passes its already-decoded state to `World::restore_decoded`
after checking the encoded save format, shared chronicle prefix and complete world
hash. This entry point validates native functions and pack fingerprints, rebinds
runtime content and battle links, and checks all state invariants just as byte
snapshot restoration does, without an extra serialization and decode.

Run output paths must be new directories. Loading a run checks `RUN_FORMAT`, both
fingerprints, the final hash and the input log against the final snapshot, and
the required weekly series' identity, cadence, holding balances and completion.
It refuses on any mismatch. Runs and snapshots are not migrated across format versions
([STRUCTURE.md](STRUCTURE.md#4-the-contracts) lists the current ones); a run
needs the immutable release stored within it. The release loader verifies bounded
payloads, every pack owner's invariants and cross-pack links before execution.
Read-only inspection can examine a compatible archived release from another
engine; replay requires matching engine semantics and actual state reproduction
([RELEASE-WORLDLAB.md](RELEASE-WORLDLAB.md)).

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
64-bit native target (the memory tests in `crates/sim/src/memory.rs` assert the main
ones) and differ on others; collection backing is capacity times element size plus
nested owned allocations.

| Component | Bound / allocation accounting |
|---|---|
| Core `Player` | `size_of::<Player>()` inline, 4,160 B on the native target: body, activity, policy, wealth history, build, mind, cognition metrics, collection handles and the inline parts of the rows below (including the 68 B optional membership, 112 B romance, 40 B armor loadout, gender, the 48 B optional counter, the 272 B making and the 304 B larder). Player vector capacity × `size_of::<Player>()` counts this storage once, including unused retained slots. Nested collection capacities are separate backing |
| Armor loadout | Five named optional item IDs (head, torso, arms, legs, shield), 40 B inline, no heap. Each slot retains one item, and replacing it leaves the other slots intact |
| Encounter policy | `Policy.encounters`, a three-variant enum of one byte before alignment, no heap. The policy saved in a crafting session is enlarged by alignment: `Making` is 272 B |
| Dungeon strain carry | A 2 B inline remainder retains felt strain in minute-permille units between visits, no allocation. Values stay below 60,000, including after snapshot restore |
| Episode attribution | `EpisodeAttribution` is 40 B, inside the 104 B `Activity`, whose action is 40 B; the cause `EventId` list is separately counted at capacity × 4 B |
| Wealth history | 7 × 4 B inline, plus the review day |
| Renown | 184 B inline including the visible cursor, last harm time and outstanding restitution, alongside signed karma and recovery ceiling (4 B), eight optional fortune receipts of 12 B (96 B), receipt cursor, and three vector handles for objective deed counts, floors where the person read their own posted name, and per-town publication receipts. Deed counts use 4 B per authored kind, allocated on the first deed; named floors use 1 B per encountered floor and publication receipts use 8 B per read town. Deed and luck beliefs use the existing bounded belief storage, each capped at 24. Registry board history is world-owned: 32 B per board plus 20 B per posted name at its authored bound; all capacities are counted |
| Daily fame | World-owned running totals use 4 B per subject and a 24 B history handle per subject, plus two 24 B outer vector handles. Each `FameDay { day, fame }` uses 8 B per subject per calendar day, including day 0, days spent wholly in an activity, and days after the subject died. Each series initially holds one sample and grows in steps of 32, so spare backing stays below 256 B per subject. At day 180, samples occupy 1,448 B per subject plus spare backing. Deed mutations and holder deaths update running totals; advancing the calendar appends those totals without scanning beliefs. Temporary before/after contribution lists contain at most one 8 B `(PlayerId, weight)` row per subject in that holder's deed range (normally at most the authored cap of 24 beliefs, and always within the 768-belief structural memory bound). All retained capacities are counted. Snapshots persist both totals and histories, and restore validates the totals against independently reckoned held deeds |
| Paid knowledge sales | `KnowledgeSales { week, count }`, 8 B inline, no heap |
| Recent shock | `ShockStatus { event, time }` is 8 B; its `Option` is 12 B, inline in the mind, no heap |
| Causal references | Per person, an 8 B optional decision receipt owned within the active plan, three optional `(GoalKindId, EventId)` pairs (36 B) in one world-owned vector indexed by `PlayerId`, and an 8 B optional career-change event in a second such vector. Per marriage, a 4 B wedding event in `World.wedding_events`; per raid, an 8 B optional muster event in `Raid.muster`; per wound, an 8 B optional `Wounding.dealt_in`, the fight or trap that dealt it. Vector capacities are counted |
| Traits and drift | current and base traits, cumulative and pending drift (ordered maps) and per-trait weekly drift buckets; all tree backing counted. Each `DriftWeek` is 16 B (seven `i16` buckets and a flag). Review day 4 B and wealth-loss latch 1 B inline |
| Skills and inventory | three inline skill slots; proficiency and stack-inventory ordered maps; unique item reference vector |
| Live session control | On the pinned 64-bit target, `Control` is 224 B per retained player, a current opportunity slot is 56 B, and each queued intention is 80 B plus its turn buffers. The session's observed-debit watermark and the world's gross-debit counter each use 8 B per player. World consent projections retain one optional record per player with activity and commitment vectors; remaining spending is an inline `u32`. Plans are bounded to 5 activity categories, 64 destinations, 32 exact instant acts, 32 commitments and 64 resource ceilings. Resource counters use an ordered map bounded by authored item kinds. `GameSession::resident_state_bytes` counts capacities, nested plans/turns, future inputs, retained decision/input logs and encounter resource watermarks separately from the world's census and packs. A short shipped-content fixture measured 106,384 B of additional session state; this is not a production population capacity claim |
| Live encounters | Active engine snapshot byte capacity, participant and choice buffers, typed boundaries, admission setup, wound origins and boss preparation are counted by the world census. The per-player owner index and pending boundary inbox have inline rows; nerve publication retains three capacity-counted vectors for event links, stress causes and boundary source links. Activity continuations include the original activity, encounters, member bindings and admission inventory/belief baselines. Finished execution state is released after its completion wake; terminal all-dead activities release it without waiting for a nonexistent wake. Combat held by current activities is separate from retained historical fight records |
| Mind | Owned `Mind` is 1,176 B inline, including its active intention and receipt; the controller projection `MindStatus` is 1,168 B with its optional 904 B intention. `FixedVec` stores at most 3 goals (176 B), 8 intention steps (648 B), 4 assumptions (104 B) and 3 reasons (128 B) inline, including slot discriminants and length fields, counted within `Player`; the fixed arrays are resident even when empty and must not be counted again. Careers, goals and methods hold IDs; repeat conditions are fixed `a2_base::Condition` values with no string backing. Trait projections, nested action payloads, goal abandonment records (up to 256 authored conditions) and consideration names in reasons retain counted backing. The 24 B training memory handle holds sorted unique `UnproductiveTrainingStatus { location, day }` rows of 8 B each, bounded by the pack's location count and counted at vector capacity; only the person's completed empty training outcomes create rows, and a new public calendar day permits retry |
| Map | `Map`, 48 B inline: two word lists, two bits to a place (known to be there; stood in) and two to a way (on the map; barred when last seen), so 8 B of backing for every 32 places and every 32 ways of the pack, laid out when the world is made and no larger however far a person walks |
| Beliefs | Bounded by the shipped `belief-limit` of 480 (structural ceiling `MAX_BELIEFS`, 768) and per-kind caps. Evidence stores original observation time, one known root plus four supporting roots, the latest delivery identity plus four recent receipt keys, a saturating repetition count and personally observed fractional deed units. Auditor-only origin never enters controller projections. Vector spare capacity is counted. Temporary retrieval penalties change accessible confidence while retaining evidence; legitimate insertion and positive-capacity expiry can still compact facts. A native belief is 180 B, including 136 B of subjective evidence and 12 B of auditor origin; 480 slots use 86,400 B before spare capacity |
| Identity | `Gender` is a one-byte enum stored inline in each `Player`, with no backing allocation. Own and present controller projections carry it; present profiles add the existing one-byte sheet age. Generated identity uses one keyed draw per person and no retained RNG state |
| Relationships | Shipped bound 64; 72 B per edge, including four signed reliability domains and two saturating routine counters. Four vivid memories remain bounded at 20 B each. Live commitments protect counterpart ties and memory anchors; aggregate history never fabricates an exact incident. Spare capacity is counted |
| Persistent membership | `Option<Membership>` is bounded to 80 B inline with no heap: group ID, open membership receipt, weekly earnings, join time, own standing and five terms, private backing, an accepted explicit attack order, one knowledge visit day, and grievance provenance. This is the reserved membership reference; active membership does not occupy one of the eight ordinary work refs. The shared founding receipt retains a separate terminal obligation for each founder |
| Standing | `Standing { commitments, inbox }`, 48 B inline, two vector handles: at most 8 commitment refs (active commitments, the terminal results the current intention still references, and the person's own refused proposals until their windows close, so a refusal keeps answering a repeat of the same offer), at most 32 inbox refs; the full history is world-owned |
| Quests, exploration and failures | active and completed quest refs, completed explorations (`explored_locations`), rewarded discoveries and failures, each a vector at capacity × element size (2 B for a location id); the last action outcome (136 B inline, its 40 B action included, its loot, learned facts and event strings on the heap) |
| Active battle readings | Each fighter owns one 24 B vector handle of `TrackedIntent` rows, bounded by the active opponents × their at most 256 action clocks. Backing is vector capacity × `size_of::<TrackedIntent>()`; each row has the exact private `u8` clock alongside an inline subjective reading and owns no nested allocation. Controllers receive only the reading, whose emitting clock is optional when concealed. Resolved fights discard this tracking state. |
| Fighting carry | `FightingCarry { injuries, build, equipment, life, blood, next_injury, stabilized_ticks, stabilization_checked }` is 144 B inline on the 64-bit target. Each `Wounding` is 104 B, including a persistent identity, typed world source and encounter receipt, historic event, the optional chronicle event of the fight or trap that dealt it, elapsed clotting, structural condition and damage, detachment and separate treatment dimensions. The equipment vector stores one 8 B `(ItemId, EquippedMount)` per carried unique battle piece, retaining its actual holding/stowed slot, part and visor state. The `Build` is 72 B inline and keeps one 8 B proficiency entry per weapon family used. Wound records remain until explicit recovery; their monotonic counter prevents identity reuse. Remaining stabilization ticks consume elapsed world time. Item ownership stays in the existing 144 B item instance |
| Conditions | `Vec<ActiveCondition>`: 8 B each (kind, grade, the minute it ends), at most 8 (one per slot and three unslotted): 64 B of backing plus the 24 B handle inline. Each held condition also has one `ConditionEnd` in the world's scheduler (12 B payload, counted with the queue) |
| Habits | `Vec<HabitState>`: 8 B each (kind, level, last use day), at most 4: 32 B of backing plus the 24 B handle inline |
| Making | `Making`, 272 B inline, includes five `u16` stocks, five `u8` part counts, the known-recipe handle, existing production bookkeeping and the count of apprentices graduated under the person (`graduates`, 2 B in existing padding) and the 4 B optional brewery place (where the person last laid a drink down to stand; it fits existing padding); known recipes use a vector at capacity × 2 B |
| Apprenticeships | World-owned, not per person: `World.apprenticeships`, one 40 B `Term` (the opening agreement, master, apprentice, skill, fee, start and end, the place agreed, lessons given and the day of the last) for each term under way, ascending by agreement. A person is master in at most one term and apprentice in at most one, so at most half the population is in training; an ended term is removed and survives only in the chronicle. Vector capacity is counted. A controller sees its own terms in `self.making.apprenticeships` |
| Songs | World-owned `World.songs`, one 28 B `Song` (town, subject, deed, the count and hops its maker held it at, maker, when it was made, how many first heard of the deed from it) for each song a town's tavern sings: at most the `bar` rules' `songs-per-town` (4 shipped) a town, so at most 112 B a town and a few kilobytes for every town of the ten floors; capacity grows in history steps and is counted. A song teaches a deed people already have room for (the `deed` fact's cap), so it adds no belief store |
| Standing batches | World-owned `Vec<Batch>`, 24 B each: owner, recipe, place, grade, ready time, how far the maker's craft reached when it was laid down (2 B, what says whether it has gone wrong when opened), whether the cask is the owner's (1 B; otherwise a cellar's own or a brewhouse's let cask) and the optional `EventId` of its vintage's laying down (8 B). At most four per living person (`MAX_BATCHES`), so at most 96 B per person; capacity is counted. What is drawn from a vintage is followed as a `Lot` (20 B in the world, 8 B `LotHeld` in the holder's pantry lots, within the existing bounds of 12 held and the world's lot cap) so the telling can name the vintage where it is sold |
| Larder | `Larder`, 376 B inline, includes pantry and followed-lot handles, angling, the 20 B stalking tally (hours, kills taken and spoiled, hide and bone dressed, meat, cured game and hide sold as `u16` counts, and the col they brought as a `u32`; read by no rule), meal/drink marks and tallies (cooked servings lost uneaten, and departures with whether they went fed or carrying food that keeps, fit existing padding; the meals of their cooking served to a guest, the meals eaten as a guest and the meals eaten at a guild hall table from a member's pot are three `u16` counters, 8 B with padding; the bad servings eaten is a fourth, in that padding), the 64 B countryside state (the tallies of finds, mistakes, doubles spotted, consumed, treats, and now of doubles that made their eater ill and of steps of preparation that went wrong), and the 8 B optional sitting (the place and day the cooked servings in the pantry were made or served for; none while the pantry holds no cooked serving), the optional dish their cooking is called by (4 B, in existing padding), the handle of the praise their dishes have had (24 B), the handle of the counters they have been served at (24 B) and the handle of the bad servings in the pantry (24 B; read by the eating rule and shown to nobody). Pantry backing is capacity × 6 B (a kind, a grade and a count), at most 24 entries: 144 B of backing; praise backing is at most four dishes at 4 B each (a kind and a count): 16 B; houses backing is at most four counters at 12 B each (keeper, visits, last day, left): 48 B; bad-serving backing is 12 B a kind, grade, condition and server of bad servings held (a kind, a grade, a count, a condition and a server), never more servings than the pantry holds and in practice none: they exist only within a sitting, for the pots whose step of preparation went wrong |
| Counter | `Player.counter: Option<Counter>`, 72 B inline (the menu handle's niche holds the `None`): the place, the kind (house, stall or bar), the menu handle, the places left in the shift under way, the day it opened, its tally of servings and takings (two `u32`), and the handle of the rumours a bar sells (24 B). The menu's backing is capacity × 8 B (an item kind and a price), at most the pack's `menu-lines` (6 shipped): 48 B; a bar's rumours are capacity × 16 B (a fact key and a price), at most the `bar` rules' `rumour-lines` (4 shipped): 64 B, and none at a house or stall. None for most people. Its stock is the keeper's own pantry, so a counter adds no store of servings, and a rumour is a belief the keeper already holds, so it adds no store of facts |
| Cook-offs | `World.cook_offs`: one `CookOff` (town, day and an entries handle) for each town whose feast-day cook-off has an entry, each entry 12 B (cook, dish, recipe, presented and judged grades), one a person; all are judged and dropped at the cook-off's minute and the next day begins with none, so it never holds more than a day's entrants |
| Followed lots | `Larder.lots`: a vector of `LotHeld` (a lot and how many of it the pantry holds), 8 B each, at most 12: 96 B of backing plus the 24 B handle inline. The world keeps one 20 B `Lot` for each count it follows (kind, grade, count, the event that tells its making or its catch, and the lot its main ingredient was taken from). Kept for the telling: no rule reads it and no view shows it |
| Day marks | `Vec<DayMark>`: 8 B each (the day, the level, the states held and the purse), one for each day a person was asked what to do on, with room taken 32 marks at a time: 2,920 B after a year of days, plus the 24 B handle inline |
| Journal and ways | `Whimsy` adds 56 B inline: two vector handles and the last-discovery minute. Each sorted `JournalFirst` is 8 B, storing a typed first and its day, each once; the maximum is derived from authored moments, dishes, fish, plants, places and songs, independent of run duration. Each active way is 4 B, at most five (20 B backing). Ownership history already held by unique items determines whether a native gift is new; no extra gift ledger is needed. World discovery records add 40 B per authored moment, plus the one optional name, at most 64 characters. All backing participates in the allocation bound |
| Retained work | World `Work` owns two counted vector handles, four counters (all bouts, cooking, fishing, stalking), at most the authored retained-fight count of work records (64 shipped), and sorted unique `(PlayerId, RecipeId)` first-attempt rows (8 B each on the native target). Attempt rows are bounded by population × recipe count rather than run duration. Each record owns one ordinary engine setup; its two combatants and nested vectors are counted by `Setup::heap_bytes`. Recipe, fish and game profile links and all compiled profile strings, phases, thresholds and bindings are included in the pack and world allocation bounds. Two optional past weathers and the last weather day add bounded scalar world state. |
| Countryside | `Larder.countryside` adds 64 B inline: eleven `u32` read-only counters (44 B; the last two count doubles that made their eater ill and steps of preparation gone wrong in a cook's hands), one optional thrown offering (monster, ingredient and location IDs, 8 B including padding), and an optional actual enraged encounter marker (monster and minute, 12 B). It has no heap storage. Two optional weather values and the day last resolved add bounded world state and survive snapshots; no weather history grows with run duration. |
| Game stock | World-owned, not per person: `World.game`, one 16 B `GameStock` for each game of the pack, indexed by `GameId` (the head the place holds now, `u16`; the days in a row it has stood hunted out at the day's turn and the longest such run, `u16` each; kills taken and spoiled, `u32` each). About thirty game in the ten floors: under 500 B of backing, fixed by the pack and independent of population and run length. Only the head is read by a rule (the stalk resolver and the place's observation); the rest is kept for the measures |
| Hazards and steps | Content, not per-person state: `Content.hazards` (one row for each ingredient or fish that harms eaten raw: a condition, an optional chance and an optional preparation step, about 110 rows of 12 B) and `Content.recipe_steps` (a recipe and a step, 3 B, about 30 rows), loaded once and shared. What a person knows of a double is a belief of the `ingredient-harm` kind in their existing belief set, at most 24 of them (the kind's cap), with no state of its own |
| Gardens | World-owned, no per-person field. `World.garden` holds one `PlotState` per plot of the pack (the optional standing `Crop`: owner, crop, sown, ripe and last-tended times, care and dry days; how many times the plot was sown and when last), about 40 B each and 102 plots in the shipped pack, so about 4 KB a world whatever the population; `grown`, the counts of harvested produce still in pantries (person, kind, count; 8 B each, at most 8 kinds a person), kept only for the reading; `after_loss`, the people whose last crop was lost and the cause (8 B each, at most one a person); and fixed counters (about 100 B). Dead owners' crops pass to an heir or are lost and their rows go. The garden rules, soils, crops and plots are content, loaded once and shared |
| Patronage | World-owned, no per-person field. `World.patronage` holds `visits`, each person's last meal at a counter while it may still be reviewed (diner, keeper, dish kind, grade, day: 16 B each, at most one a person, dropped at the day's turn after the patronage rules' `review-days` or when reviewed), and `reviews`, the reviews standing on the towns' notice boards (town, keeper, critic, stars, day, event: 20 B each, at most one per keeper on each town's board, dropped after `review-stands` days). Both are bounded by the population, not run length; their backing is counted. Ingredient orders are ordinary commitments, a soup kitchen is an ordinary guild work, and meals given are chronicle events, so none adds state. `Content.in_season` (an item kind and its seasons, about 30 rows) and `Content.patronage` (the rules' scalars and two deed ids, under 32 B) are content, loaded once and shared |
| Home and nerve | `Home` is 36 B inline. `Nerve` is 344 B and its `Course` 192 B. Recent ledger: at most 16 × 12 B. Wakes kept tonight: one 12 B `KeptWake` (dead friend, night, the `wake-kept` event) for each friend whose wake the person has kept on the night of their latest wake, pruned to that night when they keep another; the chronicle tells a wake once for each host, friend and night. Response provenance: 28 B per grade, at most three grades per authored entry, including onset event and optional expiry. Exact loss identities: at most eight; overflow preserves an explicitly anonymous maximum burden horizon. All vector backing and spare capacity are included in the allocation bound |
| Marriage and courtship | `Romance` adds 112 B inline: the active `MarriageId`, three vector handles, the shared-consent reservation and recent invitation/care times. Canonical bounds are eight courtships at 20 B each and eight evidence records at 40 B each: 480 B backing at those lengths, plus spare capacity. Own marriage-history references use 4 B per record and survive relationship-memory eviction. World-owned marriage records are 28 B each and retained through separation and death. Own history references avoid scanning every marriage when projecting a view. All collection capacities are counted by the memory audit |
| Expedition | `Player.expedition` and `Activity.expedition`, each an `Option<ExpeditionId>` of 8 B inline, no heap, counted within the `Player`'s inline size. The expedition itself is world-owned; its `purpose: Option<MethodId>` (the method of the leader's intention when it set out) is 4 B inline in the 168 B record, which grew from 160 B by 8 B of alignment, so a kept outing costs 8 B more and a person nothing |
| Passive cognition metrics | 136 B inline, including four `u32` attempted-turn, rejected-action, rejected-act and retry-fallback counters, decision, switch and intention counters, a duration-frequency map (grows with distinct completed intention durations), a daily persistence vector (grows with run length) and the current day's intention vector. They are causal snapshot state, never controller inputs, and are counted |

Native entry sizes such as the belief's are measured in
`memory::tests::nerve_counts_reserved_ledger_and_mark_provenance`.

### Shared packs and derived tables

These add no player state.

- **Calibration.** Native scoring, shared world physics and remedy quality policy are
  inline values in the shared content pack; doctrine scoring and battle physics are
  inline values in the battle pack. Each species additionally owns its intrinsic
  modifier vector and damage scale. Content and battle memory accounting includes
  these inline sizes and any modifier backing. Compiler settings and override tables
  are not retained; compiled pack source metadata records their calibration identity.
  Generic person stat aggregation receives the pack's per-source combat attribute
  limit explicitly; shared model queries pass the same value for ordinary and strain
  modifiers.
- **Packs are shared.** World content and battle packs are immutable shared `Arc`
  handles. The world's inline size includes those handles; the allocation bound
  additionally charges each complete pack's inline storage and backing once per world,
  plus its 16 B `Arc` reference-count header. Derived runtime reference tables and
  prelinked battle tables are included. This is conservative for a concurrent batch:
  several worlds may share a pack, but each world's bound charges the complete pack.
  The battle pack's size is counted by `BattlePack::memory_bytes`.
- **Taught recipes.** Resolved content owns the sorted unique recipe IDs taught by
  every book: an optional vector of 24 B inline and capacity × 2 B of shared backing,
  counted by `RuntimeRefs::heap_bytes`. Prepared recipe selection uses this index
  after its runtime resolution check. Book availability and retirement do not change
  membership. Rebuild runtime references after changing the taught-ID union; cache
  validation rejects a stale union. The raw `Content::trade_recipe` query still reads
  current book definitions directly, including unresolved content.
- **Steadiness masks.** Compiled runtime references include dense trait and condition
  masks saying whether each definition has any steadiness modifier. Native nerve and
  personal stat reads omit sources marked false and keep the ordered checked reducer
  for all others; generic model and observation reads inspect the authored definitions
  directly. Their resident size is
  `2 * size_of::<Vec<bool>>() + (trait_capacity + condition_capacity) * size_of::<bool>()`:
  48 B of handles and one byte per trait and condition. They are rebuilt on pack
  loading and are excluded from pack bytes, fingerprints and snapshots. After editing
  authored definitions, call `Content::resolve_runtime` before using or sharing the
  pack. Adding or removing a steadiness row changes its source mask; changing an
  amount without changing the row's stat leaves its classification unchanged.
- **Guild cohesion** is derived from existing subjective membership, standing,
  relationships, traits and held deeds; there is no stored cohesion meter. Its twelve
  coefficients occupy 44 bytes of shared native scoring fields before struct padding.
  Leader resolve enters ordinary method scoring; membership and contribution
  decisions reuse the same personal attachment judgment.
- **Encounter frequency** is one shared 4 B scalar in the world pack. Authored hourly
  rates remain integers; the encounter resolver combines them with the packed
  multiplier using exact rational exposure.

### World-owned state

Counted in the same bound but not per player:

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
  unique item's owner, home stores and estate sale stock, and reserved batch casks
  (only a cask the batch's owner brought; a brewhouse's let cask or a home cellar's
  own is nobody's holding, and a bad cask thrown out is an explicit loss).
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

- **Kept fights.** At most `retained-fights` (64 shipped) records of ordinary fights,
  and every attempt on a boss besides, each 288 B inline plus backing for the setup,
  choices, players, events and rewards. Each entrant carries an 8 B optional opaque
  company identity plus bounded personal bonds and optional frozen nerve levels and
  weighted fight entries, and a scoped command list (a 24 B vector handle and 16 B per
  command, at most one per issuer, sorted by actor ID). Engine stress and test ledgers
  are transient, bounded by the fight event limit, and are not retained with the
  record. The battle-local `Tempo` record owns prepared sources, warned actors, used
  second winds, fallen actors and voice causes, and keeps tide, the latest precise
  attack cause and aftermath attribution inline; kept fights serialize it and their
  optional opening. The battle log is produced by resolving the setup again; reward
  receipts preserve the XP, currency and loot applied by the world afterward. A boss
  attempt is a kept fight like any other, and its setup also carries the script that
  brings the boss through its phases. Kept fights are passive, are hashed with the
  world, and never reach a controller. World-level tempo metrics are integer counters.
- **Expeditions.** Bounded by the pack's `expeditions` block, whatever the length of
  the run. Each outing that is out, and each of at most `kept` (2,000 shipped) ended
  ones, is a 168 B record (its `purpose`, an `Option<MethodId>`, is 4 B of that) with 4 B for each member, 16 B for their nerve tally (entry
  and after stress, total strain and easing) and 4 B for each lost. While it is out,
  and afterwards for at most `told` (96 shipped) of them, an 80 B `Detail` more plus
  8 B for each place it came to, 12 B for each retained nerve stage and 36 B for each
  log line, at most `log-entries` (400 shipped): 14.4 KB for a full log. Every other
  ended outing costs nothing: it is in the 88 B of `OutingCounts`. At the shipped
  bounds that is about 340 KB of records before their people and under 1.4 MB of logs if every log were
  full. The person's recent nerve ring is for live inspection; retained chronicle
  events reconstruct a report's complete nerve course. Passive, hashed with the world,
  never shown to a controller.
- **Bands and guilds.** A group has an inline slot bounded to 768 B, retained after
  dissolution. The shelter-effect bit records whether the current prestige reader
  applies the authored marked-member penalty. A registered guild has at most
  forty-eight ascending members; a band has six. Shared backing is bounded by the
  level table, 32 household `Lot` entries (20 B each), sixteen ledger entries (40 B
  each), and 96 carried-loot references (4 B each). Registered backing additionally
  counts six offices, two hall references, ten works, five standards, eight squads of
  six, sixty-four pooled claims, eight stances, forty-eight private backing references,
  nine commands and forty-eight expiring visitor grants. Every nested capacity,
  including spare capacity, participates in `state_allocation_bound`. Dissolution
  releases the backing, returns the purse to the last member (or their estate), leaves
  unique store items at its address, and classifies discarded bulk as lost. Its typed
  name, founding date and ending date remain available to histories. Band names are
  held once in the world pack; controllers receive display names and typed group
  identity. Group purses and goods participate in the financial and physical ledger
  checks. Store transfers validate the complete bundle and restore the carrier's state
  on any failure before changing unique ownership.
- **Combat metrics.** Two ordered maps (72 B inline): encounter bands keyed by
  `(i32, u16)` and victories keyed by `u8` level. Their backing is charged at the tree
  bound. Passive; in snapshots and hashes; controllers never read them.
- **Misinformation metrics.** Three inline `u32` counters (12 B): injured episodes,
  causally attributed harms, and injured episodes with unknown decision attribution.
  Passive.
- **Propagation records.** Each native record occupies 32 B; every observation and its
  order are exact. The Rust API constructs a record with typed `FactKey` and `Source`
  values and reads them through `key()` and `source()`.
- **Taverns.** One `Tavern` for each town of the pack, in the towns' order, whatever
  the length of the run: the keeper and since when, the day the rent is paid to, two
  weeks of takings, the weeks short, the standing (`u16` per mille), the night's let
  beds, and the regular crowd, a sorted `Vec<Regular>` of 12 B entries bounded by
  `tavern-regulars` (8 shipped: 96 B of backing), and whom the keeper lets run a tab, a
  sorted `Vec<PlayerId>` bounded by `tab-patrons` (4: 16 B), and the guild the house belongs
  to (`Option<GroupId>`, 8 B). About 96 B inline per town.
  A tab is an ordinary commitment and is counted with them. Nothing
  per player: who keeps a house is found by scanning the towns.
- **Everything else the world holds**: items (144 B each plus owner, upgrade and fact
  vectors), parties, raids, commitments, messages, location and boss state, price
  rings, the scheduler, storylet cooldowns (pruned at each day start once expired),
  propagation records, story matches, the input log, enabled traces and the packs.

### Battle injury and boss storage

Measured with the pinned nightly on x86_64: `Wounding` is 104 B, battle `Injury`
is 48 B, `Equipped` is 20 B and `BossState` is 208 B inline. Boss state retains
vector handles for injuries, gear, extraction identities, originating receipts,
boss-specific contribution and surviving guard setups; `CombatantSetup::heap_bytes` accounts
for each guard's nested collections. The world memory audit counts these
capacities. Injury records no longer silently evict active injuries at twelve.

The exact native nerve timer uses `u64` durations and deadlines: `NerveSetup` is
48 B inline, `Fighter` is 872 B, `Carryover` is 280 B and `CombatantSetup` is
456 B on that target. Collection backing remains accounted separately. World
player carry remains 144 B; World minutes and controller fields retain `u32`.
The native timer preserves the full minute/rate product and native clock offset.
Export uses the shared unsigned ceiling helper and rejects a new deadline outside
the finite World minute domain instead of shortening the real window.

Battle parts retain detachment and attributable stump trauma; wounds retain
a 64-bit treatment mask and causal attribution. Each battle fighter carries an
explicit anatomy admission flag: snapshots require completed admission, and
physiology emits its first baseline only after carried statuses and exact life
are applied. Perception adds complete
source postures, factored live part choices and the viewer's usable carried
weapon techniques. Impact/death/phase ledgers survive recorder-off operation
and participate in outcome equality and hashing. These are per-fight vectors,
not additional inline fields on every world player. Bodies support 64 parts,
256 source keys and 256 gear instances. Snapshot frames bind state to the
compiled battle content fingerprint; hashing is deferred to snapshot use.

Native battle offers store exact actor-local source slots separately from shared
target lists. A source slot carries a `u32` ability instance and source generation;
there are at most `258 × 65,536` distinct gear, unbound ability and consumable
identity combinations. Source generation is currently zero because source replacement
and regrowth are rejected. Snapshots retain the admission order and reject duplicated
or reordered source slots, so restoration cannot alias or reassign instance IDs.
A target list contains at most 65,536 actor identities
plus a self-only entry. Native counts use `u64`, while owned protocol selection uses
`u32` option/instance and `u16` actor IDs; no Cartesian pair index crosses the protocol.
The owned request also shares target and part lists across ability options, so
its representation does not multiply target storage by the number of abilities.
Anatomical lists are shared by target set, reach class, restriction and authored
height. Doctrine choices iterate these factored offers without allocating a second
Cartesian list. Per-fight released work has stable slots and an explicit active
registry; owned control states refer to those slots and retire with their owner.

Berserk compulsion ranks targets by perceived distance and ascending actor ID.
Visual range or existing contact supplies proximity; detected targets with unknown
distance follow known distances and tie by actor ID. Hidden placement cannot narrow
otherwise identical offers through compulsion.

Battle logs retain immutable, sorted audience sets for grouped public anatomy
observations and separate private observations of a person's own body. Snapshots
retain the complete log and reject unknown audience references, unsorted or duplicate
members, and members outside the retained roster. Historical viewers remain valid
after death or departure. Kept world fights retain setup, choices and digest; replay
regenerates both events and audience sets, with no duplicate log stored per player.

Decisive-death knowledge occupies the existing bounded combat fact store. Battle
tempo adds two ordered sets of speaker/defeated and listener/defeated identities
to keep calls and news rewards distinct and prevent repeats. These are per-fight
collections, with two 24 B handles on the 64-bit target and backing proportional
to actual witnessed or reported receipts. Reports cite a real death and retain
their hearing audience in the battle log; they never recreate the objective defeat
or its tactical tide change. A report requires the speaker's own attested sight
or credible hearing receipt as well as a confident current belief; confidence
alone cannot cause repeated unverifiable calls or query hidden death. Later sight
of the actual corpse can provide the missing attestation. No inline state is
added to world players.

### The bound and its verification

**The bound.** `a2_sim::memory::state_allocation_bound` counts the world, collection
capacity, shared content and battle packs, retained runtime entity slots and nested
allocations. Only chronicle backing is excluded. The B-tree estimate depends on the
pinned standard-library node layout: a node holds at most 11 entries and every
non-root node at least 5, so `n` entries need at most `N(0) = 1`,
`N(n > 0) = 1 + floor((n - 1) / 5)` nodes, each charged the full internal-node
allocation. Belief insertion selects eviction victims before inserting a new retained
key, so a full cap triggers no temporary growth.

Belief capacity is reconciled in the mutations that change it: strain crossings,
temporary and enduring responses, lifestyle and collection grades, and the
application, replacement, expiry or removal of conditions that affect memory or
steadiness. Eviction preserves active plan assumptions and friend facts and retains
the ordering by news, confidence, age and fact key. The invariant check identifies
the player, collection, held count and limit if a writer violates a bound.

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

### Temporary working data

None of the following survives a simulation mutation or adds persistent per-agent
state.

- **Hearsay and gossip.** Native hearsay reads select a subject's contiguous deed range
  from the holder's sorted belief keys before adapting them to the shared name
  reducer. Gossip retains its frozen belief and stake snapshots, sorts each speaker's
  topics once at their first actual conversation, and applies current sharing policy
  in each pair; one temporary ordering flag per attendee lives only for that session.
  Registry read receipts are checked before copying a board that the player already
  read.
- **Deed witnesses.** The authored `local-audience` deed witness policy reuses the
  performer's local attention projection once, includes living event participants and
  the performer at the event location, then deduplicates and orders witnesses by
  player ID. This bounds ordinary direct deed broadcasts while retaining gossip and
  registry propagation. It allocates a temporary witness vector.
- **Learned causes.** Learning borrows direct event-cause IDs until a changed tracked
  belief survives retention; the chronicle then owns the final reasons. Empty decision
  terms allow the supplied cause vector to become that persisted backing; stable
  deduplication keeps the first causal weight and repeated noncausal terms. Cause
  validation counts and walks the existing reason slice without a temporary
  collection.
- **Quotes and stat queries.** Vendor and bulk-market projections reuse one lazy
  haggling value within their quote batch. A steadiness query reuses its personal
  modifier totals for its strain thresholds, retaining the separate rounding and
  checked applications.

### Reports

Report data is read-side and adds no simulation, snapshot or pack state.

- Fight narration uses `a2_analysis::fights::DossierIndex` borrowed from a frozen
  world and content pack. It stores the minimum retained fight ID per player and only
  two-person friendship and rescue records. Each relation retains the maximum
  chronicle timestamp through its position, so even an unrelated future event stops a
  historical reading at the same point.
- Frozen reports collect dealings, reputation and hearing references once per saved
  world. `a2_analysis::knowledge::dealings_all` returns every player's dealings in
  retained player-slot order. Hearing references use two native indices per entry,
  death references use one event ID, and sparse reputation and judgment maps hold
  only represented subjects. Biography outcome queries borrow the existing per-player
  event lists. Registry publication groups borrowed deed beliefs per holder for that
  publication only; each holder's checked name subtotal and the original player order
  remain unchanged.
- One HTML render shares reduced daily economies across floor tabs. A present
  snapshot is decoded and validated once; tabs retain their own cutoff and final
  state. `render_with_timings` exposes passive render durations; ordinary renders do
  not collect phase timings. The `report-timings` example uses the same allocator as
  Worldlab and reports those costs for a saved run.
- HTML report layout is authored in templates (`crates/worldlab/src/report/templates`),
  including mention tags, library entries, inline asides, icon symbols, fragment-bank
  wrappers and battle sheets. The canonical battle templates are reached through the
  `battle` symlink there into `crates/battle-text/src/templates`; an external asset
  directory supplies that nested directory along with the other templates. Copy the
  source asset directory with `cp -RL` to materialize the symlink in an independent
  asset set. `a2_battle_text::sheet::Templates` lets a caller supply the presentation;
  the standalone sheet functions retain built-in assets. Beat grouping, viewpoint
  filtering, evidence, damage accounting and narration phrase choice remain typed
  Rust. Explanation wording is authored in text templates; its interpolation
  preserves typed mention spans and the plain-text representation.
- Frequently repeated report tags accept only named scalar slots, optionally marked
  `safe` for already-rendered markup. Their literal pieces are compiled when assets
  load; unsupported expressions and missing fields fail loudly. Ordinary templates use
  the shared strict HTML environment from `a2_battle_text::sheet::html_environment`.
  Templates, scalar tags and standalone sheets use the same five-character
  streaming escape writer, `sheet::escape_into`, with explicit safe markup and
  lowercase Boolean spelling. Plain explanation templates retain their separate
  environment and typed spans.

## 12. Modules

The crate graph is in [STRUCTURE.md](STRUCTURE.md). `a2-model` owns shared state,
subjective views, and pure reckonings; `a2-agent` owns decision code; `a2-sim` owns
the world, scheduler, and resolvers. `a2-sim::bridge` is the only code that knows
both the world and the battle engine.

A crate exists where it separates a dependency set or a contract. Decision code is
its own crate so that invariant 2 is a compile error rather than a convention:
`a2-agent` cannot name `World`. The plain state a view borrows and the reckonings
that decisions and resolvers share (what a pastime eases, what a stock is worth,
whether a rod bites here) live below both, in `a2-model`. `Player` and world-owned
scheduler and resolver state stay in `a2-sim`; a borrowed view names the person's own
fields through `a2_model::view::Own` rather than borrowing a whole player. The view's
backing stays private to `a2-model`.

The systems inside `a2-sim` (life, social, dungeon, combat, guilds) are modules, not
crates. They share one dependency set and one state, and the invariant that matters
across them is the total order of mutation, which a crate boundary does not express;
Rust also lets only the defining crate add inherent methods to `World`. They meet
along module seams instead: one gateway for chance (§8), state grouped by its owner
module (§3), consequences declared on chronicle kinds (§3), and the history page's
ordered list of panels.

## 13. Performance

- The speed gate is in [worldlab.md](worldlab.md#success-criteria); the standing
  runtime budget that `make exercise` checks, and the measurements behind it, are in
  [PERF.md](PERF.md). If a run takes much more, profile before adding cognition.
- Decisions are the cost center: method scoring is bounded by
  `goals × methods × considerations` curve evaluations plus selector queries over
  beliefs.
- `worldlab batch` records decisions per second and ns per decision for every run;
  `worldlab bench` appends complete metrics, population, day cap and instrumentation
  flags to `experiments/bench.json`. Its default cap is 60 days. No new mechanic may
  raise ns-per-decision by more than 2x without a decision entry.
- A review or decision asks the same subjective questions many times (how far, do I
  know it, how dangerous, where would I train). `a2_agent::Deliberation` borrows one
  observation and the pack for one call and keeps those answers: one shortest-path
  search answers every destination. It is working memory, never state: it is not
  stored, not serialized, and reads only what the observation holds. A helper that
  asks such a question takes the deliberation; a new one must be opened for any other
  observation, including a modified copy.
