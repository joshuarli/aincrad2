# Knowledge and social systems

Two systems that the thesis depends on:
**what people believe** (and how it spreads, decays and misleads), and **what
people owe each other** (relationships, commitments, parties).

## 1. Truth and belief

The world holds the truth. Each player holds beliefs. They are different types
and live in different places:

- `World::truth(&FactKey) -> Option<i32>` exists, but only resolvers,
  perception and observation code may call it. `AgentView` has no path to it.
- A player's beliefs are `Beliefs`, a bounded sorted set of `Belief` records.
- Planning, selectors and considerations read beliefs. Resolvers read truth.
  When they disagree, the agent finds out the hard way, its belief is corrected
  by observation, and whoever told it the wrong thing pays in trust.

Some fact kinds are **opinions** (e.g. reputation) and have no truth; the world
returns `None` and they can never be "corrected", only outweighed.

For `zone-danger`, a safe location reports zero. An unsafe location with an
active encounter table reports the floor-rounded weighted mean of active
monster levels: `sum(group.weight × monster.level) / sum(group.weight)`.
Group multiplicity does not weight this statistic; zero-count groups and
legacy retired monsters/tables/locations are excluded; normal packs contain
only active authored definitions. An unsafe location without an
encounter table uses its authored maximum level; no active positive-weight
groups produces no value. Direct observation teaches only the player's current
location's danger. Knowing that a remote location exists reveals no danger
truth there.

## 2. The fact schema

Fact kinds are declared in content and compiled. Every fact is a key of a kind
plus up to two typed arguments, and an `i32` value whose meaning the kind defines.

```rust
pub struct FactKey { pub kind: FactKindId, pub a: u32, pub b: u32 } // 12 bytes with padding
```

```kdl
fact "location-exists" {
    args "location"
    value "bool"
    secrecy 200          // base reluctance to share (permille)
    news 300             // base news value
    decay-per-day 0      // never forgotten
    price 40             // base col value when sold
    track-if "location.hidden"   // log propagation for hidden places
}
```

### MVP fact kinds

| Kind | Args | Value | Truth | Notes |
|---|---|---|---|---|
| `location-exists` | location | bool | yes | gates travel planning; hidden places need this |
| `route` | location, location | minutes | yes | hidden edges |
| `zone-danger` | location | characteristic encounter level | yes | learned locally by hunting/scouting, or told |
| `zone-material` | location, item kind | yield band | yes | where materials come from |
| `quest-available` | location, quest | bool | yes | quest givers |
| `vendor-price` | location, item kind | col | yes | learned by visiting |
| `market-price` | item kind | col | rolling mean of recent player trades | merchants and smiths care |
| `boss-pattern` | boss, phase | pattern id | yes | **beta testers hold stale values** |
| `boss-strength` | boss | recommended raid power | yes | learned by scouting or failing |
| `raid-meeting` | boss, location | window start (`SimTime`) | yes | when and where a raid sign-up meets |
| `raid-organizer` | boss | player | yes | whom to propose to, to sign up |
| `player-alive` | player | bool | yes | the Monument of Life reveals all |
| `player-location` | player | location | yes | decays within a day |
| `player-occupation` | player | occupation label | **none** (opinion) | "she's a smith": formed by seeing what someone does (upgrading, brokering, frontline hunting) or being told |
| `player-skill` | player, skill | proficiency band | yes | "his upgrades usually work" |
| `player-is-beta` | player | bool | yes | beta testers rarely volunteer this |
| `reputation` | player, aspect | signed opinion | **none** | aspects: reliable, honest-info, fair-trader, strong-fighter |
| `monster-technique` | monster | bool | yes | "I know how these fight": the look of that kind's telegraphed attacks. Learned by watching them in a fight; enters the next fight with that kind as a briefing |

Eighteen kinds. Adding a kind is a content change plus, if it has truth, one
`truth` arm in Rust.

## 3. Beliefs

```rust
pub struct Belief {
    pub key: FactKey,          // 12 B
    pub value: i32,            // 4
    pub confidence: Permille,  // 2
    pub source: Source,        // 5: Observed | Told(PlayerId) | Book(ItemId) | Innate
    pub hops: u8,              // 1: 0 = observed
    pub learned: SimTime,      // 4
    pub flags: u8,             // 1: contested, pinned, sold-to-someone
}                              // ≈ 32 B with padding
```

Stored sorted by `key`; capped at the authored **128 per player** with per-kind sub-caps from
content (e.g. at most 40 `player-location` beliefs).

For a new key at capacity, victim selection evaluates the held set plus the
incoming candidate before allocation. It uses the existing per-kind/global
ordering, evicts selected held victims first, and inserts only if the candidate
survives. This avoids a transient vector growth beyond a full authored cap
without changing selected beliefs or learning events. Intention assumptions and
friend-related facts keep their existing protection exceptions.

### Acquiring beliefs

| Route | Confidence | Source |
|---|---|---|
| Direct observation (resolver `learns` lists, perception) | 1000 | `Observed`, hops 0 |
| Told by a player (gossip, message, sale) | `sender_conf × trust_factor(listener→sender) × hop_decay` | `Told(sender)`, hops + 1 |
| Read in a guide | `trust_factor(author's honest-info reputation, default 600)` | `Book(item)` |
| Beta knowledge at spawn | content-specified (high, e.g. 850) | `Innate` |

`trust_factor` maps relationship trust (−1000..1000) through a content curve to
0..1000. For strangers, the listener's `reputation(sender, honest-info)` belief
is used, else a default.

### Beliefs and combat facts

A fight has its own, smaller store of what a combatant knows (`docs/BATTLE.md`
§4.10). The bridge is the only translator between the two:

- **Going in.** A belief `monster-technique(kind) = true` becomes, for each
  telegraphed technique of that kind's battle species, a `signature` fact at the
  belief's confidence (permille to 0..255). Its provenance is the belief's source:
  observed, innate (trained), told at first hand (briefed), or further removed (rumor).
  A wrong or stale belief goes in exactly like a right one.
- **Coming out.** What a living fighter ends a fight sure of about those techniques
  comes back as an observed belief at the surest reading. It replaces the confidence
  held and is not combined with it, because the fight started from that belief.
- **In between.** Whoever fights by hand sees a `BattleRequest` built from the view the
  engine gave their decision: the blows they could read, as specifically as they could
  read them, and nothing the view did not hold. What a doctrine cannot see, a
  controller cannot either.

### Merging

When a new belief arrives for a key the player already holds:

- **Same value**: confidence combines as noisy-OR,
  `c = c_old + (1000 − c_old) × c_new / 1000`. Provenance ranks Observed,
  Innate, Book, Told, then fewer hops, then ascending typed source ID. An equal
  or weaker incoming source keeps the selected existing provenance and receipt
  time. Equal direct observations refresh freshness; genuinely better directness
  or a lower tied source ID changes provenance and records that transition.
  A fully confident identical selected claim creates no duplicate propagation
  or history and does not renew its receipt time.
- **Same value, read again in a fight** (`monster-technique`): the fighter went in
  holding the belief, so what the fight left them sure of already contains it. The
  surer of the two stands; they are not combined as independent evidence.
- **Different value, existing is a fresh observation**: keep the observation,
  ignore the hearsay (but remember who said it: `contested` flag).
- **Different value otherwise**: the higher-confidence one wins; the winner's
  confidence drops by half the loser's. Contested beliefs are flagged.
- **Observation contradicts a held belief**: replace with the observation, and
  **blame the source** if it was `Told(p)` with hops 1: apply the
  *misinformed-me* relationship rule to `p`, scaled by the confidence they
  conveyed, and harsher if the bad information preceded harm in the same episode
  (a party member died, the agent nearly died).

Observed corrections are committed and their propagation recorded before
secondary relationship, drift and trust feedback. The original teller and
confidence are captured first, so blame retains its evidence while feedback
cannot recursively re-correct a still-uncommitted reputation belief.

Agents cannot tell a lie from an honest mistake; both look like misinformation.
The simulation knows the difference and records it in the chronicle, so
worldlab can.

### Forgetting

At daily review each belief loses `decay-per-day` confidence (per kind);
below the kind's floor it is removed, unless pinned (referenced by the current
intention's assumptions, or the subject is a friend). When the cap is hit, evict
the belief with the lowest `confidence × news × recency`.

## 4. Gossip (deferred for the current MVP)

Automatic tavern gossip and unsolicited ShareFacts opportunities are disabled
by the authored `gossip-facts = 0` setting. HangOut still schedules valid social
episodes; it does not automatically transfer facts. Explicit Tell, paid
information exchanges, guidebooks, messages and direct perception remain.
Each successful nonempty Tell also applies the authored conversation relationship
effect once to each participant, regardless of how many facts were included.
Invalid or empty assertions add no contact. This lets repeated introductions
recognize people already contacted without a disclosure ledger.
Hidden-location three-hop propagation is optional analysis, not an acceptance
requirement. No disclosure ledger or new controller schema is introduced.

The session mechanics below describe the retained implementation when gossip
is enabled, rather than work required to accept the current MVP.

When enabled, automatic gossip runs at taverns. Each safe town has a tavern with fixed
**sessions** (content, e.g. 12:00–13:00, 19:00–21:00, 21:00–23:00).

- `hang-out` is a verb whose episode ends at the end of the chosen session.
  Arriving mid-session still counts.
- At session end a single `TavernSession { location, slot }` event resolves
  every attendee together, then wakes them in ascending `PlayerId`. One
  resolution per session, no pairwise race conditions.

### Session resolution

1. **Pairing.** Each attendee wants `k` conversations, `k` from sociability
   (1–4). Attendees are processed in ID order; each picks partners by
   `familiarity + affinity + wants-something-from-them + jitter(Gossip stream)`
   among those with remaining capacity.
2. **Topics.** In each conversation, each side offers up to 3 facts, chosen by
   the shared score
   `news(kind) × inverse-age × (1000 + worth(price) + stake(relevance))`, with
   fixed-point floor rounding at each stage. Inverse age is
   `floor(1000 / (age_in_days + 1))`. The authored worth curve takes col; the
   stake curve takes permille relevance. Relevance uses only the speaker's
   familiarity or retained memory magnitude for declared player-typed subjects;
   an exact current intention fact assumption has relevance 1000. No listener
   mind is read. Gossip and ShareFacts use the same ordering; sales keep their
   separate ordering. Bulk-session topic contexts are frozen before conversation
   learning.
3. **Share policy.** The shared episode policy filters the speaker's held
   beliefs for every controller: **Open** allows any eligible held fact;
   **Guarded** withholds secrecy ≥ 300 even from friends; **Secretive** allows
   only death reports (`player-alive = 0`) and reputation. Accepted facts retain
   their held values, including misinformation. The gossip resolver never
   invents false values on a speaker's behalf. Lying requires an explicit
   `Tell` with a supplied value through the ordinary controller path; an
   automatic heuristic choice to fabricate gossip is not implemented.

   Before the topic budget, local perception suppresses positive survival and
   current-location reports about visibly present non-traveling players. Remote
   reports, reports about traveling players and deaths remain eligible. These
   filters use the speaker's perception and policy, not the listener's private
   mind. Information sales remain separate proposal opportunities rather than
   automatic substitutions for gossip.
4. **Reception** follows the merge rules in §3.
5. **Relationship effects**: familiarity +10 per conversation; affinity moves
   by trait compatibility (two sociable people warm to each other).

Reputation spreads exactly like other facts: telling someone
`reputation(Ren, reliable) = −600` is just sharing a belief.

### Propagation tracking

Fact kinds with `track-if` (hidden locations, boss patterns, raid meetings) emit a
compact propagation record (~36 B) every time any player acquires them:
`(time, learner, fact key, value, confidence, source)`. This is what lets worldlab draw
"who knew about the hidden hollow, from whom, and when", including the branch
that started from a beta tester's stale belief.

## 5. Information as goods

Facts are tradable goods alongside items and col:

```rust
pub enum Good { Col(u32), Items(ItemKindId, u16), Item(ItemId), Fact(FactKey) }
pub struct Bundle(SmallVec<[Good; 4]>);
pub struct Offer { pub give: Bundle, pub want: Bundle }
```

A buyer sees *which* fact is offered (the key: "where the hidden hollow is",
"the boss's last phase") but not its value until the trade settles. Pricing:
`price(kind) × secrecy multiplier × greed curve` for the seller;
`fact-value-for-me(kind, goals) × trust(seller, honest-info)` for the buyer.

Facts can be delivered by message at any distance; col and items require the two
players to be in the same place (a trade window, as in canon). A remote sale
therefore produces either a meeting or a debt (a `Pay` commitment).

Each paid `fact-sold` or `guide-sold` event records the whole incoming bundle's
col payment in `value`, even when one exchange contains several facts or guides.
Its wording identifies an exchange payment, not an allocated price per asset.
Revenue aggregation must deduplicate by commitment and seller rather than sum
these repeated per-asset amounts. Weekly progress remains one paid transaction,
and distinct-buyer detectors keep their existing counting contract.

### Guidebooks

A guide is a unique item carrying up to 16 facts:

- `write-guide` (60 min, consumes one *blank page* from a vendor): copies the
  author's beliefs above a confidence threshold, chosen by the author's share
  policy. The author's stale or wrong beliefs go in too.
- `copy-guide` (30 min, one page): duplicates a guide; the copy records the
  author and the copier.
- `read` (instant act): each fact enters the reader's beliefs with source
  `Book(item)` and confidence from the author's `honest-info` reputation.
- Guides are sold like any item. A Broker career is largely "observe, write,
  copy, sell".

### The Monument of Life

The Town of Beginnings has the Monument of Life (as in canon): anyone present
perceives `player-alive` truth for every player. It is the one place where
deaths become certain, which makes visiting it, and spreading what you saw
there, meaningful.

## 6. Misinformation (three sources)

1. **Stale beta knowledge.** The 10 beta testers spawn with `Innate` beliefs from
   a content "beta pack": mostly correct (where good hunting is, the hidden
   hollow, the quest), some deliberately wrong because "the game changed since
   the beta" — above all the boss's final-phase pattern. They hold these at high
   confidence, write them into guides, and share them.
2. **Decay and hops.** Second- and third-hand facts arrive at low confidence and
   stale player locations mislead.
3. **Lies.** Rare, greed-driven, about competitive facts. Discovered only as
   contradiction.

The design target: in most seeds, at least one death is causally downstream of a
wrong belief, and worldlab can show the chain from the original source.

## 7. Relationships

Directed edges, sparse, sorted by target:

```rust
pub struct Edge {
    pub to: PlayerId,
    pub familiarity: Permille,  // how well I know them
    pub trust: Signed,          // do they keep promises / tell the truth
    pub affinity: Signed,       // do I like them
    pub respect: Permille,      // do I think they're good at things
    pub friend: bool,           // on my friend list (messaging)
    pub last_contact: u16,      // day
    pub memories: [Memory; 4],  // most significant, ring with significance eviction
}
pub struct Memory { pub kind: MemoryKindId, pub day: u16, pub magnitude: i16, pub event: EventId }
```

Cap: **64 edges** per player; evict the lowest
`familiarity + |trust| + |affinity|` non-friend. Four dimensions because each
drives different decisions: trust → promises and information; affinity →
companionship and party choice; respect → who to follow, who to commission;
familiarity → who you even consider.

### Update rules (content table, trait-modulated)

| Event (from my point of view) | Familiarity | Trust | Affinity | Respect | Memory |
|---|---|---|---|---|---|
| hunted together (per episode) | +15 | +5 | +5 | ± by contribution | — |
| a party member died beside us | +60 | | +40 | | yes |
| they saved me (see below) | +40 | +100 | +150 | +60 | yes |
| they kept a commitment to me | +10 | +40 | +10 | | if significant |
| they broke a commitment to me | | −150 | −60 | | yes |
| they withdrew in advance | | −50 | −10 | | — |
| fair trade | +5 | +20 | | | — |
| I later learned they overcharged me | | −40 | −20 | | — |
| their information was wrong | | −(conveyed conf / 5) | | | if harm followed |
| tavern conversation | +10 | | ± compatibility | | — |
| they took the last-attack bonus | | | −(ambition / 10) | +80 | yes |
| they refused my proposal | | | −10 | | — |
| they upgraded my weapon successfully | +10 | +20 | +10 | +40 | if ≥ +3 |

**"Saved"** is defined mechanically by the combat resolver: if X ends an
encounter alive at ≤ 15% HP and Y dealt the killing blow of that encounter, Y
saved X. Deterministic, observable, and it's how it would feel from inside.

Modulation: high-loyalty agents gain trust faster and lose it slower; greedy
agents weigh fairness more; ambitious agents resent being outdone.

Daily decay: familiarity −2 without contact; trust drifts toward 0 at a rate
proportional to `(1000 − loyalty)`; affinity drifts slowly. Memories persist
until evicted by more significant ones.

Fights and their aftermath feed the same table. A rescue (`saved`), an abandonment,
a blow that landed on a companion (`friendly-fire`) and a spared enemy come from the
battle engine's social events; `treated-me` and `made-my-limb` from the verbs that
see to a body; `loot-envy` when someone who did most of the killing watches the prize
go by turn to another. Each moves trust, and trust is what the holder's `reputation`
belief about the other person records, so what people do to each other in a fight
reaches what is said of them.

### Friend lists and messages

- Friending is a proposal (both must accept), allowed above a familiarity
  threshold. Friend cap 32.
- **Friends can message at any distance**; strangers can only talk when
  co-located. (Canon-compatible, and it means remote coordination requires a
  relationship.)
- Messages are delivered instantly to the inbox and processed at the recipient's
  next wake. A player in a `wait` episode is woken by a message.
- Inbox cap 32; overflow drops the oldest informational messages, never
  proposals.

## 8. Reputation

Reputation is not a number on the player. It is what each player believes:
`reputation(subject, aspect)` beliefs.

- **Formed** from one's own experience: writing a memory about someone also
  updates one's own `reputation` belief about them (observed).
- **Spread** through explicit Tell, information trades and guides like other
  beliefs; automatic gossip remains deferred.
- **Used** when evaluating proposals, choosing smiths, choosing sources:
  for people one knows, the direct edge (weighted by familiarity) dominates;
  for strangers, reputation beliefs decide.

So a smith becomes "the best smith in Tolbana" when enough people hold high
`player-skill(smith, smithing)` and `reputation(smith, reliable)` beliefs, which
happens only because customers had good outcomes and talked about them.

## 9. Commitments

Commitments are first-class: they are the substrate for every promise, deal,
debt, appointment and raid.

```rust
pub struct Commitment {
    pub id: CommitmentId,
    pub kind: CommitmentKind,
    pub created: SimTime,
    pub created_by: PlayerId,
    pub window: (SimTime, SimTime),      // when it must happen
    pub location: Option<LocationId>,
    pub obligations: Vec<Obligation>,    // per participant; raids can have dozens
    pub phase: CPhase,
}
pub struct Obligation { pub who: PlayerId, pub duty: Duty, pub status: OStatus }
pub enum Duty { BePresent, Give(Bundle), Upgrade { item: ItemId, to: u8 }, ReturnItem(ItemId), Pay(u32) }

// Each obligation ends in exactly one terminal status:
pub enum OStatus { Pending, Met, Broken(BreakReason), Withdrawn, Void(VoidReason) }
pub enum BreakReason { NoShow, GoodsUnavailable, InsufficientCol, LeftEarly }

// The commitment as a whole only tracks negotiation and whether it is still open:
pub enum CPhase { Proposed, Refused, Expired, Open, Closed }
```

A commitment is `Closed` when every obligation is terminal. Its outcome is
derived, not stored: **kept** if every obligation is `Met` (or `Void`), **broken**
if any is `Broken`, **mixed** for a raid kept by some and broken by others. The
property test is per obligation: each ends in exactly one terminal status.

### MVP commitment kinds

| Kind | Obligations | Settles when |
|---|---|---|
| **Exchange** | each side `Give` a bundle, `BePresent` | both present in window → goods swap atomically |
| **Commission** | customer `Give`s weapon + materials; smith `Upgrade` then `ReturnItem`; customer `Give`s the payment | see below |
| **Pay** | debtor `Pay(n)` | debtor and creditor co-located in window with enough col → transfer |
| **Meet** | all `BePresent` | everyone present (used for "let's party tomorrow") → optional follow-up (party forms) |
| **Escort** | escort and client `BePresent` at the start; travel together as a party to the destination; client `Give`s payment on arrival | both arrive at the destination together within the window; a death on the way voids the client's payment and is chronicled with the escort's role |
| **Raid sign-up** | all `BePresent` at the raid meeting | at `CommitmentWindowOpen` + the authored 60 min grace, those present form the raid; absentees `Broken(NoShow)` individually |

### Commissions in detail

1. **Handover.** When customer and smith are both present in the window, the
   customer's handover `Give` executes: weapon and materials move into the
   smith's custody. That handover obligation becomes `Met`.
2. **Work.** The smith now has a pending `Upgrade` obligation. It is just an
   obligation: the smith's own controller chooses to perform it with the normal
   `upgrade` action (bound to the commission), or not. The world never takes an
   action on a player's behalf. A heuristic smith with custody and materials
   can travel to a known safe workshop before working, then return to the
   original agreed meeting; neither handover nor return moves to that workshop.
3. **The roll.** Success or failure, the upgrade attempt fulfils `Upgrade`
   (`Met`): the smith did the work. Materials are consumed either way and were
   the customer's. Payment is for an actual attempt, regardless of its outcome;
   the MVP proposal has no success-contingent payment term.
4. **Return.** `ReturnItem` is met when the smith and customer are next
   co-located within the window (the customer usually `wait`s nearby). Keeping
   the weapon past the deadline is `Broken(NoShow)` — and is, in effect, theft
   by default.
5. **Payment.** Only after the upgrade attempt and return are both `Met` does
   the customer's separate payment `Give` execute. Merely accepting the
   commission or handing over materials never earns payment.

Monetary `Pay` amounts, individual `Col` goods and the aggregate col in each
bundle above `i32::MAX` are rejected as invalid parameters before mutation,
even though wallets use `u32`. Bundle
validation also checks aggregate affordability and recipient capacity.

### Lifecycle

```
Proposed ──accept──► Open ──every obligation terminal──► Closed (outcome derived)
    │                   per obligation:
    ├─refuse─► Refused     Pending ──duty done─────────────► Met
    └─no reply─► Expired   Pending ──withdraw before window─► Withdrawn
                           Pending ──deadline, duty unmet──► Broken(reason)
                           Pending ──who died / target gone─► Void(reason)
```

- `CommitmentWindowOpen` fires at `window.start`: raid formation, and waking
  participants already waiting.
- `CommitmentDeadline` fires at `window.end` and resolves every `Pending`
  obligation.
- Obligations are checked eagerly whenever a participant arrives at the
  location or wakes there during the window.
- At first clear, all-dead or the experiment day cap, every remaining `Pending`
  obligation becomes `Void`, including duties whose windows are still in the
  future. Proposed commitments become `Expired`; open ones become `Closed`.
  Terminal duties are never transitioned again, so repeat settlement cannot
  duplicate transfers or terminal relationship effects.

The eight local commitment references include active work and terminal
attendance results still referenced anywhere in the current intention. Those
results remain available through subsequent steps, so a failed raid meeting
cannot become successful merely because history was compacted. Unreferenced
terminal results can be pruned; the complete history remains world-owned.
If all eight slots remain required, a new proposal fails before mutation.

### Effects

On every terminal state, relationship rules apply to each pair of
counterparties (kept, broken, withdrawn), memories are written when the stakes
exceed a threshold, the wronged party forms an observed `reputation(…, reliable)`
belief, and **every break and withdrawal** is chronicled with reason codes
(significance scales with the stakes, so a 90-col deal is a minor line and a
raid no-show a major one); kept commitments are chronicled only when
significant (raids, commissions, debts ≥ 200 col). Breaks feed the betrayal
storylets, so they must never be filtered out (from the breaker's keep/alt
decision; see [agents.md §11](agents.md#11-evaluating-proposals-and-keeping-promises)).

## 10. Parties and raids

```rust
pub struct Party {
    pub id: PartyId,
    pub leader: PlayerId,
    pub members: SmallVec<[PlayerId; 6]>,   // ≤ 6 (canon)
    pub formed: SimTime,
    pub hunts_together: u16,
    pub loot_cursor: u8,                    // round-robin
    pub activity: Activity,
    pub wake_gen: u32,
}
```

- **Forming**: `party-invite` requires co-location and joins on acceptance,
  subject to the episode rule below. Remote friends first propose an explicit
  `Meet` with a location and window; the party forms when that meeting settles.
  A unit `PartyInvite` carries no appointment terms and does not create an
  implicit meeting. An eligible busy solo recipient can receive the queued
  invitation without interrupting their episode, then decides at their next
  wake. Proposal validation checks membership, raid and capacity eligibility;
  acceptance additionally requires idle, waiting or tavern readiness.
- **Willingness**: heuristic invitation proposals and matching invite storylets
  require no own relationship edge to the recipient, or own trust plus affinity
  at least zero. A soured relationship can block another invitation after the
  refusal pause ends; repaired relations can restore willingness without
  deleting refusal memory. This is subjective selection, not a permanent
  blacklist or new resolver restriction on explicit external proposals.
- **Acting**: the party is one actor for time-consuming verbs (travel, hunt,
  explore, rest, hang-out, fight the boss). At each party wake the **leader
  decides first**, with the leader's beliefs; then members decide in ID order,
  seeing the party's next action. Members' acts apply first. A nonzero `wait`
  acknowledges the leader's group action without a separate episode; other
  actions fail with `NotAllowedHere`. A member may `leave-party` if the next
  action conflicts with their obligations, exceeds their risk tolerance, or
  they've soured on the leader; after leaving, their own action can proceed.
  Leaving is chronicled when the party had ≥ 5 hunts together.
- **Joining mid-episode**: an accepted co-located invite to a party that is in
  an episode takes effect at the party's next wake; the joiner `wait`s. Dead
  members are pruned before deferred attachment. If the leader died, a living
  successor leads the attachment; if no viable party remains, pending members
  are released instead of joining a dead roster.
- **Leave-by**: each member's earliest obligation (minus travel time) is
  visible to the leader and caps the party's episode durations
  ([architecture.md §2](architecture.md#2-scheduler)).
- **Loot**: item drops round-robin; col split evenly, remainder to the lowest
  `PlayerId`.
- **Rest**: a party in a safe town rests at the inn together; dissolving at that
  point is common and cheap.

**Recurring parties** (the same core members re-forming) are not a mechanic;
they emerge from familiarity and affinity in partner selection. worldlab
detects them, and they are the precursor data for guilds in Phase 2.

### Raids

```rust
pub struct Raid {
    pub id: RaidId,
    pub boss: BossId,
    pub leader: PlayerId,
    pub members: Vec<PlayerId>,       // ≤ 48, sorted
    pub signup: CommitmentId,
    pub prepared: SmallVec<[(u8, PatternId); 4]>, // per phase, from the briefing
    pub activity: Activity,
    pub wake_gen: u32,
}
```

A raid organizer first uses `announce-raid(boss, at, window)` to establish an
open sign-up commitment with their own attendance obligation. Heuristic organizers
call the meeting `raid-notice-minutes` ahead (two days shipped), so that word can go
round and those who hear it can get there. This validates
the boss, meeting place and future window through the same resolver for every
controller. A second open meeting for the same organizer and boss is rejected.
The organizer observes `raid-meeting` and `raid-organizer` facts; they are then
spread by ordinary explicit messages or information exchange, and
players join by proposing to the organizer, which creates obligations in one
`Raid sign-up` commitment. Heuristic organizers with their own live announcement
tell their held meeting and organizer facts, plus the boss location when
known, to local raid-ready players and friends. Planned acts and inbox replies
retain priority within the shared turn budget. This recruitment works while
automatic tavern gossip is disabled. When its window opens at the meeting place
(Tolbana, by convention rather than rule) and the grace period passes, the present
members become a **raid** led by the organizer (or, if absent, the present
member with the highest respect among the rest, ties to lowest ID). Members'
parties are suspended (not dissolved) while they are in the raid. The plan is
fixed as it forms: for each phase, the `boss-pattern` belief held most surely among
those present ([floor1.md §11](floor1.md#11-the-boss)). The raid then acts as one
group, exactly like a party with up to 48 members: the leader decides travel to
the boss room and `fight-boss`, members can only leave. Having mustered is an
obligation: while the leader's next move takes the raid toward its boss room, a
member weighs leaving against `obligation-base` on top of their own wish to see the
boss dead; a raid that waits or goes elsewhere holds nobody. The raid dissolves after
the attempt, or when fewer than the authored minimum participants remain. Who showed up, who didn't, and
who died are all chronicled.

An agent already signed up reuses that meeting rather than creating a competing
one. A trusted known meeting suppresses a new announcement when the agent has
a conversation channel to its organizer and a subjective route that reaches
the meeting before its start. Formation evaluates final-grace attendance before
the deadline can assign no-show penalties, including equal-time events.
