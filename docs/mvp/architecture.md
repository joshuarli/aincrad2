# Architecture: the simulation core

This document specifies the kernel: time, scheduling, state layout, numbers,
randomness, the decide/apply boundary, determinism, storage, and budgets. The
agent model built on top of it is in [agents.md](agents.md).

## 1. Time

```rust
pub struct SimTime(pub u32); // minutes since t0
```

- `t0` is **day 0, 18:00** — right after the announcement that logging out is
  impossible. One year is 525,600 minutes, comfortably inside `u32`.
- `day(t) = (t + 18*60) / 1440`, `minute_of_day(t) = (t + 18*60) % 1440`.
- There is no global tick. Time jumps from event to event.

Decisions happen at three timescales, but only two are scheduled explicitly:

| Scale | When | What |
|---|---|---|
| Episode | an episode completes | resolve outcome, take the next step of the current intention |
| Instant | inside a wake | process inbox, send messages, speech acts (cost no time) |
| Daily review | first wake after a day boundary | re-score goals, career check, belief/relationship decay, intention validity |

Week-scale behavior (career changes) is not a separate clock; it is daily review
with strong hysteresis (see [agents.md](agents.md#4-careers)).

## 2. Scheduler

A single ordered queue of events keyed by `(time, seq)`, where `seq` is a
global `u64` counter incremented every time an event is scheduled. The pair is a
total order, so processing order is fully deterministic.

The queue is a `BTreeMap<(SimTime, u64), EventKind>` — not a `BinaryHeap` —
so its serialized form is canonical: a snapshot restored mid-run hashes and
behaves exactly like the uninterrupted run.

```rust
enum EventKind {
    Wake { player: PlayerId, gen: u32 },          // episode done, or wait woken
    GroupWake { group: GroupRef, gen: u32 },      // party or raid episode done
    CommitmentWindowOpen { id: CommitmentId },    // raid sign-ups form the raid; wakes waiting participants
    CommitmentDeadline { id: CommitmentId },      // settle anything still open
    TavernSession { location: LocationId, slot: u8 }, // gossip session ends: resolve all attendees
    BossReset { boss: BossId },                   // boss whole again, a set time after the last failed attempt
    DayStart,                                     // daily snapshot, run metrics
}
pub enum GroupRef { Party(PartyId), Raid(RaidId) }
```

**Cancellation by generation.** Each player, party and raid has a
`wake_gen: u32`. Scheduling a wake records the current generation; rescheduling
bumps it. When a wake pops with a stale `gen`, it is discarded. This is how
`wait` gets woken early without searching the queue.

**What wakes a `wait`.** A player in `wait` is woken early (its wake
rescheduled to now) by: a counterparty of one of its commitments arriving at
its location; a message arriving in its inbox; a commitment window it is party
to opening. `wait` is otherwise capped at 6 hours, like every episode.

**Episodes never swallow an obligation.** When `apply` starts an action, its
duration is truncated so that it ends no later than the player's
*leave-by* time: the earliest open obligation's window start minus believed
travel time. A party's leave-by is the earliest of its members' (each member's
leave-by is shared with the party as part of membership), so a leader's
4-hour hunt becomes a 2-hour hunt if someone has a meeting. Atomic travel,
upgrade, repair, guide creation/copying and boss actions are rejected if they
cannot fit their full duration; truncation never accelerates completed work.
When a leave-by time has already arrived, a nonzero `wait` is still allowed to
advance the clock: a player may knowingly miss a promise, and its deadline
settles the violation.

### The loop

```rust
while let Some(((time, _seq), ev)) = world.queue.pop_first() {
    if world.ended() { break; }
    world.time = time;
    match ev {
        Wake { player, gen } if world.players[player].wake_gen == gen => {
            world.complete_episode(player);        // resolver runs here, against truth
            world.deliver_due_messages(player);
            if world.players[player].is_alive() {
                world.decide_and_apply(player);    // see below
            }
        }
        GroupWake { group, gen } if world.group(group).wake_gen == gen => {
            world.complete_group_episode(group);   // one resolver run for all members
            // leader first, so members see the group's next action; then members in ID order
            let leader = world.group(group).leader;
            if world.players[leader].is_alive() { world.decide_and_apply(leader); }
            for m in world.group(group).members_sorted_except(leader) {
                world.decide_and_apply(m);         // acts first; follower wait acknowledges the group
            }
        }
        TavernSession { location, slot } => {
            world.resolve_tavern_session(location, slot); // gossip for every attendee at once
            for p in world.session_attendees_sorted(location, slot) { world.decide_and_apply(p); }
        }
        CommitmentWindowOpen { id } => world.open_commitment_window(id),
        CommitmentDeadline { id } => world.settle_commitment(id),
        BossReset { boss } => world.reset_boss(boss),
        DayStart => world.day_start(),
        _ => {} // stale
    }
}
```

If a group's leader dies in the episode, the surviving member with the lowest
`PlayerId` becomes leader before decisions are taken.

When raid formation suspends a party, members who do not join the raid retain
their current episodes and receive individual completion wakes at the original
end time. Cancelling a participant's shared wake must not strand those members.
At a stable boundary, a living player's retained episode cannot end before the
world's current time; invariant validation rejects that overdue activity.

`decide_and_apply` is the only place controllers differ:

```rust
fn decide_and_apply(&mut self, p: PlayerId) {
    for attempt in 0..3 {
        let view = AgentView::new(self, p);          // subjective; see §6
        let turn = match self.players[p].controller {
            Controller::Heuristic => agent::decide(&view, &self.content),
            Controller::External(slot) => self.external.request(slot, attempt, &view), // blocks (lockstep)
        };
        // acts apply one by one (failures recorded, others continue);
        // then the action is validated
        if self.apply(p, turn).action_ok() { return; }  // schedules the next wake
    }
    self.start_wait(p, 30);                          // 3 invalid actions in a row
}
```

Because the loop is single-threaded and strictly ordered, only one external
decision can ever be pending, so lockstep needs no extra synchronization.

### Why event-driven

Agents spend almost all their time inside episodes. An agent hunting for three
hours costs nothing for three hours. At 100 players a run of 60 days is on the
order of 100 × 60 × ~10 wakes ≈ 60,000 decisions — trivially cheap, which leaves
the budget for richer cognition per decision rather than more decisions.

## 3. State layout

One `World` owns all causal state. No globals, no interior mutability, no caches
that affect results unless they are rebuilt deterministically.

```rust
pub struct World {
    // identity of the run
    pub seed: u64,
    pub content_fp: [u8; 32],      // fingerprint of the content pack
    pub time: SimTime,
    pub seq: u64,
    pub next_ids: IdCounters,

    // runtime entities retain their slots so events can reference dead or destroyed entities
    pub players: Vec<Player>,
    pub items: Vec<ItemInstance>,       // unique items only (weapons, armor, guides)
    pub parties: Vec<Party>,
    pub raids: Vec<Raid>,
    pub commitments: Vec<Commitment>,

    // per-content-entity runtime state (index = content ID)
    pub locations: Vec<LocationState>,  // spawn pool, tavern session attendance, discovered-by-anyone flags
    pub bosses: Vec<BossState>,         // hp, phase, engaged-by
    pub market: Vec<PriceRing>,         // per item kind: last 16 player-trade unit prices (truth of `market-price`)

    // scheduling and history
    pub queue: BTreeMap<(SimTime, u64), EventKind>,
    pub messages: MessageStore,         // in-flight messages, per-recipient inboxes
    pub chronicle: Chronicle,           // Tier 2
    pub storylet_cooldowns: BTreeMap<(StoryletId, [u32; 4]), SimTime>, // offer/event cooldowns, keyed by exact cast (unused roles = u32::MAX)
    pub ended: Option<EndReason>,

    #[serde(skip)] pub content: Arc<Content>,
    #[serde(skip)] pub external: ExternalControllers,
    #[serde(skip)] pub tracer: Option<Box<dyn TraceSink>>, // Tier 3, off by default
}
```

Player state is split by how often it is touched, but stays a single struct in
the MVP (100 players don't justify SoA; keep the split in the type so it can
move later):

```rust
pub struct Player {
    pub id: PlayerId,
    pub name: NameId,                  // from content name tables
    pub controller: Controller,
    pub life: Life,                    // Alive | Dead { at, event }
    pub is_beta: bool,

    // hot: read every wake
    pub body: Body,                    // level, xp, hp, hp_max, fatigue, location
    pub activity: Activity,            // current episode (verb, started, ends, params)
    pub wake_gen: u32,
    pub party: Option<PartyId>,
    pub raid: Option<RaidId>,
    pub wallet: Col,
    pub wealth_history: [Col; 7],      // wallet at the last 7 daily reviews (for "lost half my wealth")
    pub policy: Policy,                // reflexes: potion/retreat thresholds, tavern behavior (protocol.md §8)
    pub inventory: Inventory,          // ordered stack map + sorted unique ItemIds
    pub equipped: Equipped,            // weapon, armor

    // mind: read at decisions
    pub traits: Traits,                // see agents.md
    pub skills: Skills,                // two slots + proficiencies
    pub mind: Mind,                    // career, goals, intention, last review day
    pub beliefs: Beliefs,              // bounded, see knowledge-and-social.md
    pub social: Social,                // relationship edges, friend list
    pub commitments: Vec<CommitmentId>, // bounded work and current-plan result references
}
```

### Collections rules

- Entity tables: `Vec<T>` indexed by ID. IDs are never reused.
- Small per-entity sets: bounded `Vec`, kept **sorted by key**, binary-searched.
- Sparse maps: `BTreeMap`.
- `HashMap`/`HashSet` are banned in `sim` and `content` (clippy
  `disallowed-types`).
- Any iteration over a set of players that can affect results iterates in
  ascending `PlayerId`.

## 4. Identifiers

Two families:

- **Content IDs** (compiled, `u16`): `LocationId`, `EdgeId`, `MonsterId`,
  `BossId`, `ItemKindId`, `VerbId`, `QuestId`, `SkillId`, `FactKindId`,
  `GoalKindId`, `CareerId`, `MethodId`, `ConsiderationId`, `CurveId`,
  `ChronicleKindId`, `NameId`, `TraitId`, `MemoryKindId`, `PatternId`,
  `VendorId`, `TavernId`, `RelRuleId`, `DriftRuleId`. Assigned by Cardinal and
  regenerated in `ids.lock` in deterministic source order. They are dense within
  one fingerprinted pack; deleting authored content requires no retained source
  declaration. Changed packs may renumber IDs, and snapshots reject a mismatched
  content fingerprint.
- **Runtime IDs** (`u32`): `PlayerId`, `ItemId`, `PartyId`, `RaidId`,
  `CommitmentId`, `MessageId`, `EpisodeId`, `EventId` (chronicle). Allocated
  from monotonic counters in `World::next_ids`.
- **Fixed Rust enums with content parameters**: `CommitmentKind` and
  `ReasonRef` are Rust enums (their behavior is code); content supplies their
  tuning (base obligation, penalties) in tables indexed by discriminant.

All are `#[repr(transparent)]` newtypes with `Ord`, no arithmetic.

## 5. Numbers

No floats in `sim` or `content` (`#![deny(clippy::float_arithmetic)]`).

| Type | Repr | Range / meaning |
|---|---|---|
| `Permille` | `u16` | 0..=1000. Probabilities, confidence, trait values, skill proficiency |
| `Signed` | `i16` | -1000..=1000. Relationship dimensions, trait drift |
| `Score` | `i32` | Utility, ×1000 scale. Saturating adds |
| `Col` | `u32` per wallet, `i64` for totals | Money |
| `Power` | `u32` | What a fact says of how strong something is (a zone's danger, a boss's level); fights themselves are resolved by the battle engine ([floor1.md](floor1.md#5-combat)) |

Helpers in `a2_base::fixed` (all floor-rounding, i64 intermediates):

```rust
fn mul_pm(x: i32, p: Permille) -> i32;          // x * p / 1000
fn mul_div(a: i64, b: i64, c: i64) -> i64;      // floor(a*b/c), c > 0
fn lerp(a: i32, b: i32, t: Permille) -> i32;
fn clamp_pm(x: i32) -> Permille;
```

**Curves.** A `Curve` is up to 8 `(x: i32, y: i32)` points, x ascending,
evaluated by linear interpolation with `mul_div`, clamped at the ends. All
non-linear shapes (bells, thresholds, diminishing returns) are authored as
curves in content. There are no `exp`, `log`, `pow`, or `sqrt` calls anywhere.

## 6. The decide/apply boundary

```
 wake ──► complete_episode (resolver, truth) ──► deliver messages
                                                       │
                       AgentView (subjective, read-only)◄┘
                                │
                       decide(view) -> Turn         ◄── heuristic, human, or MCP
                                │
                       world.apply(player, turn)    ── validate vs truth, mutate,
                                                       schedule next wake
```

`AgentView<'w>` borrows the world but exposes only:

- the agent's own state (body, wallet, inventory, skills, mind, commitments);
- its beliefs and relationships;
- **perception** of its current location: which players are visibly present
  (names, levels, equipped weapon kind and visible upgrade level), which system
  vendors and quest givers are here, and its own inbox;
- static content tables that every player could know (item stats, verb
  definitions, the names of places they believe exist).

It has no method that returns truth about anything not perceived. `decide` lives
in a module that does not import `World`. This is the mechanical guarantee
against accidental omniscience, and the same `AgentView` is what the MCP server
serializes for AI agents.

```rust
pub struct Turn {
    pub acts: Vec<Act>,           // at most 32 instant acts
    pub action: Action,           // one time-consuming verb, or Wait
}
```

`apply` validates each act and the action against truth. Invalid requests do
not panic; they fail with a `Failure` reason that is fed back into the agent's
next view and into replanning (and, for external controllers, returned over the
protocol). Example: an agent believes a smith is in Tolbana and travels there;
the smith is dead; the `propose` act fails with `TargetUnavailable`, and the
agent's belief is corrected by perception.

## 7. Conflicts

Because events are processed one at a time in `(time, seq)` order, most
conflicts resolve by "first processed wins" with a recorded reason:

| Conflict | Rule |
|---|---|
| Two acceptances for one party slot | first processed wins; the second gets `PartyFull` |
| An item promised to two buyers | whichever exchange settles first; in the other, the seller's obligation becomes `Broken(GoodsUnavailable)` — a betrayal, deliberately |
| Two raids aiming for one boss | the first to enter the boss room fights; the second finds it occupied (`BossEngaged`) and waits or leaves |
| Last-attack bonus | whoever of the living struck the blow that ended the fight, by the fight's own record; failing that the largest share of damage, ties to lowest `PlayerId`. No draw is made (`Combat` and `LastAttack` stay defined, since tags are append-only, and are unused) |

Tie-breaks always end in ascending ID order. Hidden random selection is used
only where the fiction is genuinely random (drops, hits), always from a keyed
stream.

## 8. Randomness

```rust
pub fn stream(seed: u64, tag: RngTag, a: u64, b: u64) -> Rng;
```

- **Keying** (`a2_base::rng::stream_key`): `key = seed ^ splitmix64(tag) ^
  splitmix64(a).rotate_left(17) ^ splitmix64(b).rotate_left(41)`; the stream is
  `Pcg32::new(key, splitmix64(key))`. Tags are the append-only `RngTag` enum in
  `a2_sim::rng`.
- **Generator**: an in-house PCG32 (or xoshiro128++) seeded from `key`, ~30
  lines, with its own test vectors. We do not use `rand`'s `SmallRng`/`StdRng`,
  whose algorithms are not stability-guaranteed across versions.
- **Draws**: `roll(p: Permille) -> bool` uses `(next_u32() as u64 * 1000) >> 32 <
  p`; `range(lo, hi)` uses Lemire's method.
- **Tags** name the purpose: `Spawn`, `Traits`, `Encounter`, `Combat`, `Drop`,
  `Upgrade`, `Gossip`, `Boss`, `LastAttack`, `Names`, `Storylet`, … Typical keys:
  `(Combat, party_or_player, episode_id)`.

Keyed streams mean a new draw in one system never shifts another system's
results. A/B experiments therefore compare like with like (common random
numbers), and code changes in one subsystem leave unrelated runs intact.

## 9. Determinism checklist

| Risk | Mitigation |
|---|---|
| Floats, libm differences | no floats; curves are integer tables |
| Hash iteration | `HashMap`/`HashSet` banned |
| Parallelism | native calculations read frozen inputs; results collected in input order; scheduler and causal mutation remain serial; the browser build takes the serial path, which computes the same result |
| Event ordering ties | `(time, seq)` total order |
| Planning ties | candidates sorted by `(score desc, id asc)` |
| RNG algorithm drift | in-house generator with test vectors |
| Serialization | `postcard` over `serde`; struct field order is the format; sorted containers only |
| Wall clock | banned; no `std::time` in `sim` |
| Pointer/address-dependent behavior | none (no `Rc` identity, no sorting by address) |
| Native vs browser integer widths | only fixed-width types (`u32`, `i64`…); never `usize` in serialized or hashed state. No gate compares the two targets' hashes; `a2-wasm` exports `run_hash` for checking one by hand |
| External players | every submitted `Turn` is logged with `(time, seq, player, attempt)`; slot backend (live/replay) is outside hashed state |
| Snapshot restore | queue is a `BTreeMap`, so restored state serializes identically |

**World hash**: `blake3(postcard(World))` with skipped fields excluded.
CI (`cargo xtask determinism`): run each determinism seed, and each battle
scenario marked for it, twice in separate native processes; the hashes must
match. No hash is stored, so a failure always means real nondeterminism. Behavior
drift is judged separately with multi-seed `worldlab batch` and `worldlab compare`.

## 10. Storage tiers

| Tier | Content | When | Who reads it |
|---|---|---|---|
| 0 | `meta` (seed, content fingerprint, executable digest, params) + input log | always | replay |
| 1 | snapshots: full `World` | every sim-day + at end | replay, saves, worldlab |
| 2 | chronicle: significant events with reason codes; story log: observe-storylet matches (never readable by agents) | always, bounded | biographies, worldlab, later the game UI |
| 3 | decision traces with full consideration breakdowns | on demand, by replaying between two snapshots with `tracer` set | worldlab only |

A run lives in a directory:

```
runs/<name>/
  meta.json          seed, content and battle fingerprints, executable digest, params, end reason
  inputs.log         postcard frames: (time, seq, player, Turn)  — empty if no externals
  snapshots/d000.bin … dNNN.bin, final.bin
  chronicle.bin      also embedded in snapshots; kept separate for fast queries
```

Tier 3 is regenerated by replay, so it needs an executable that behaves as the
one that recorded the run. worldlab does not infer that from an identity: before
a trace or an intermediate state it replays from the snapshot before the
requested span to the next recorded state and requires the stored hash, and it
refuses with both hashes otherwise. `verify` and `audit-memory` replay the whole
run to its final hash. Tiers 0–2 remain readable across versions as long as the
content pack and serialization format are compatible.

`meta.code` is archival: the BLAKE3 digest of the executable that wrote the run,
read from its own bytes when the run is saved. It names one compiled program
(toolchain, profile and features included), so evidence gathered by different
builds cannot be taken for one build's. It is never a replay guard: two tools,
or the same source in two profiles, have different digests and may still
reproduce each other's runs. Nothing is hashed at compile time, so no source edit
outside a crate rebuilds that crate.

Snapshot format 6 adds made parts on injuries and the mending and winning of items. Snapshot format 4 includes retained significant battle records, their chronicle
event links, per-episode belief-use attribution and the global injury counters. Restoring an older format fails explicitly; archived runs
require the executable that wrote their snapshots.

## 11. Memory budget (per player, MVP)

The following describes the implemented resident state, rather than a fixed
serialized-size estimate. Inline sizes use `size_of` for the compilation target;
collection backing includes spare capacity and nested owned allocations.

| Component | Bounds / allocation accounting |
|---|---|
| Core `Player` | `size_of::<Player>()`, including body, activity handle, equipment, policy, episode damage and potion counts, collection handles and inline mind/metrics state |
| Episode attribution | `EpisodeAttribution` is 40 B native within the 80 B `Activity`/`Option<Activity>`; at most 4 logical cause `EventId` refs with separately counted vector capacity × 4 B |
| Wealth history | 7 × 4 B inline, plus review day |
| Paid knowledge sales | `KnowledgeSales { week: u32, count: u32 }`, 8 B inline, no heap |
| Recent shock | `ShockStatus { event: EventId, time: SimTime }` is 8 B; its `Option` is 12 B on the pinned native target, inline with no heap |
| Traits and drift | Current/base traits, cumulative/pending drift ordered maps plus per-trait weekly drift buckets; all tree backing counted. Native weekly-map handle is 24 B; each `DriftWeek` is 16 B (14 B buckets, flag and padding). Inline review day is 4 B and wealth-loss latch is 1 B |
| Skills and inventory | Two inline skill slots; proficiency and stack inventory ordered maps; unique item reference vector |
| Mind | Trait projections, career and candidate career, goals, bound intention steps, assumptions and reasons; vector capacity and every owned name/condition string counted |
| Beliefs | Content-bounded (128 current limit); vector capacity × actual belief size. `monster-technique` adds at most 16 beliefs per player (its cap) inside that limit, no new storage |
| Relationships | Content-bounded (64 target); relationship vector plus each edge's separately allocated memory ring (≤ 4 memories) |
| Commitments and inbox | ≤ 8 combined active refs and terminal attendance results referenced by the current intention, ≤ 32 inbox refs; full terminal history remains world-owned |
| Quest, exploration and failures | Active/completed quest refs, actual visited locations, completed explorations, separately rewarded discoveries, failures and last action outcome, including nested owned names and reasons |
| Injuries, stress and build | `Vec<Wounding>` (28 B each with the made part worn, at most the battle pack's `injury-limit`, 12 shipped: ≤ 336 B plus the 24 B handle), `stress: u16`, and a `Build` of three vectors (72 B inline; one 8 B entry per weapon family used). About 100 B inline and at most ~450 B with backing. A piece of gear remembers its last mending and what it was won from: 24 B more per item instance (144 B), no heap |
| Passive cognition metrics | Decision/switch/intention counters; duration-frequency ordered map, daily persistence vector (12 B per day entry before capacity), current-day intention vector; all resident backing counted |

On the pinned native target, the current inline sizes are `Player` 1,280 B,
`MindStatus` 272 B and `World` 3,064 B (which holds the battle pack's inline part). Mind and its inline shock are already
included in `Player`; these sizes must not be added twice. The weekly drift map
uses the conservative tree bound (422 B × `N(entries)` on that target),
which is an allocation estimate rather than a measurement of actual nodes.

Two world-owned costs of fighting are shared by all players and counted in the
same bound. **Kept fights**: at most `retained-fights` (64 shipped) records of
240 B inline plus the setup's backing, about 350 B per combatant (a solo fight
against three monsters is 1.4 KB), so a run of 100 players spends under 2 KB per
player on them at the bound. They hold what went into a fight, not its log; the
log is produced by resolving the setup again. **The battle pack**: 115 KB as
compiled from `content`, 1.15 KB per player at 100 players, counted by
`BattlePack::memory_bytes`. A boss attempt is a kept fight like any other and is
counted with them; its setup also carries the script that brings the boss through
its phases, each arriving sentinel as one more combatant's backing.

Belief insertion selects eviction victims before inserting a new retained key,
so a full authored cap does not trigger temporary vector growth merely to evict
a belief afterwards. Protection exceptions remain unchanged; allocated spare
capacity is still counted, and no new persistent state is added.

The passive metrics are never controller inputs. Duration-frequency entries grow
with distinct completed intention durations; daily entries grow with run length.
They are causal snapshot state and are not excluded from memory accounting.
Persistent `MindStatus` and action outcomes contain named protocol projections,
so their strings are real heap allocations even though runtime identity uses IDs.
Rewarded discoveries use a separate `Vec<LocationId>` because finding an adjacent
hidden place does not mean entering it. Its handle is 24 B on native 64-bit
targets or 12 B on WASM, plus capacity × 2 B for IDs. Completed explorations
use another `Vec<LocationId>` (`explored_locations`) with the same handle and
2 B per allocated location slot. It distinguishes entering a place from
completing its scouting episode, so planners do not repeat completed scouting.

`a2_sim::memory::state_allocation_bound` counts the world, collection capacity,
owned content, retained runtime entity slots and nested allocations. Only chronicle backing is
excluded: propagation records, story logs, input turns, enabled traces, scheduler,
item histories and global commitment history remain counted. Its conservative
B-tree estimate depends on the pinned standard-library node layout. Its
verified minimum of five entries per non-root node gives
`N(0) = 1`, `N(n > 0) = 1 + floor((n - 1) / 5)`; each possible node is charged
the conservative full internal-node allocation. Tightening this estimate
changes accounting evidence, not allocations or simulation policy. Worldlab
samples the bound initially, daily and at the end and divides the peak sample by
the player count against the **< 64 KB per player** gate. A successful result is a
sampled allocation-bound check, not measured RSS or proof of the true peak:
allocator metadata, fragmentation, temporary allocations, caller-owned copies
and unsampled intra-day peaks are outside that evidence.

For peak verification, build worldlab with `--features memory-audit` and run
`worldlab audit-memory RUN`. It replays the seed and input log from the initial
world and requires the exact saved final hash before writing
`memory-audit.json`, which carries the run's own `code`. The certificate counts the same
conservative owned-state allocation bound, including capacity and nested
storage, against the strict total limit of 65,536 bytes times player count.
It remains distinct from RSS or temporary allocation measurement.

The audit captures immediately before every operation that can reduce that
bound, and at initial/final boundaries. The bound cannot decrease between
captures, so the terminal capture covers the maximum of each interval, including
peaks inside a resolver. Hooks cover scheduler removals, ordered-map pruning,
relationship eviction, nested activity/outcome/mind replacement, inventory
removal, party-vector replacement and pending drift extraction. Each loop that
can drop owned backing captures before each element's replacement. Audit state
lives outside `World` on the caller's existing thread, and creates no threads or
saved fields. Normal builds compile out the hooks. Release timing evidence
must come from the normal build, separately from instrumented replay.

Passive world-level `CombatMetrics` adds two ordered maps, with a combined
48 B inline handle on the pinned native target. Encounter bands use
`(i32, u16)` keys and 8 B attempt/death values; victories use `u8` level keys
and `u32` counts. The memory bound counts their backing as
`400 B × N(bands.len()) + 279 B × N(wins_by_level.len())` on that
target. These are global resident allocations, not new per-player fields;
controllers never read them. They remain in snapshots and world hashes.

The world owns no other record of a fight. Routine encounters are resolved and
released before returning; stack and resolver temporaries remain outside the
resident allocation bound. Kept fights are passive snapshot state, included in
world hashes, and never controller inputs.

Global `MisinformationMetrics` adds three inline `u32` counters (12 B):
injured episodes, causally attributed harms and injured episodes with unknown
decision attribution. The world and activity sizes above include their inline
metadata; cause-vector backing is additional resident allocation. These passive
counters never feed controller decisions.

Chronicle storage is measured separately against **< 2 KB per player per
sim-day** using the actual serialized Tier 2 events. World-level storylet
cooldowns are pruned at daily review when their expiry is at or before current
time. Pruning changes neither eligibility nor retained story history;
unexpired entries, location pools and all other resident tables are included
in state accounting. Every change that adds per-agent state updates
this table.

## 12. Crates and dependencies

The crate graph, dependency rules and cross-language contracts are specified in
[STRUCTURE.md](../STRUCTURE.md). In short: `a2-base` (IDs, fixed-point, time,
RNG) and `a2-protocol` (the contract) sit under `a2-content` and `a2-sim`; the
simulation depends only on those plus `serde`, `postcard` and `blake3`;
`fixed`, `rng`, `ids` and `time` live in `a2-base` so the content
pack, the protocol and the simulation share them.

Modules inside `a2-sim`:

```
world        state        rng          bridge
agent        observation  storylet     cognition_metrics
verbs        combat       social       memory
```

## 13. Performance stance

- The MVP gate is < 5 s for a full 100-player run in release. Expect far less;
  if a run takes more than a second, profile before adding cognition.
- Decisions are the cost center. Method scoring evaluates at most
  `goals × methods × considerations` ≈ 3 × 6 × 6 = ~100 curve evaluations per
  decision, plus selector queries over beliefs (bounded by belief caps).
- Track in `worldlab bench`: decisions/sec, ns per decision, beliefs per agent
  (p50/p99), edges per agent, chronicle bytes per day, snapshot size.
- No new mechanic may raise ns-per-decision by > 2× without a decision entry.
- A review or decision asks the same subjective questions many times (how far, do I
  know it, how dangerous, where would I train). `agent::Deliberation` borrows one
  observation and the pack for one call and keeps those answers: one shortest-path
  search answers every destination. It is working memory, never state: it is not
  stored, not serialized, and reads only what the observation holds. A helper that
  asks such a question takes the deliberation; a new one must be opened for any
  other observation, including a modified copy.
- Measured shares of a 100-player run (release, `sample` over five seeds, after the
  2026-10 optimization pass): decisions are a little under 60% (review 22%,
  building the observation 13% and dropping it 10%, matching offers 10%), applying
  turns 13%, finishing episodes 21% (belief learning 10%, fights 9.5%, of which the
  battle engine itself is 7%). A run fights about 3,400 times at roughly 27 µs and
  215 allocations each, under 3% of the run's allocations. The allocator and `memmove`
  are a third of the run: about 27 million allocations, almost all of them the
  owned names in per-decision observations. That, not arithmetic, is the next cost.
