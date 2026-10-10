# Knowledge and social systems

Two systems that the thesis depends on:
**what people believe** (and how it spreads, decays and misleads), and **what
people owe each other** (relationships, commitments, parties).

Code: `crates/sim/src/social.rs` (beliefs, proposals, commitments, parties, raids, tavern
sessions), `map.rs` (the map), `people.rs` (what is known of the people one knows) and
`topics.rs` (topic ranking).
Content: `content/rules/world/{facts,social,tuning}.kdl`.

Built on these: deeds, fame and crime in [RENOWN.md](RENOWN.md); bands and guilds in
[GUILDS.md](GUILDS.md); courtship and marriage in [RELATIONSHIPS.md](RELATIONSHIPS.md);
stress, loss, confiding and wakes in [STRESS.md](STRESS.md) §3.

## 1. Truth and belief

The world holds the truth. Each player holds beliefs. They are different types
and live in different places:

- `World::truth(&FactKey) -> Option<i32>` exists, but only resolvers,
  perception and observation code may call it. A player's view has no path to it.
- A player's beliefs are a `Vec<Belief>` sorted by key and bounded.
- Planning, selectors and considerations read beliefs. Resolvers read truth.
  When they disagree, the agent finds out the hard way, its belief is corrected
  by observation, and an inaccurate immediate source can lose information reliability without being judged dishonest.

Some fact kinds are **opinions** (`reputation`) and have no truth; the world
returns `None` and they can never be "corrected", only outweighed.

### What is a belief and what is not

A belief is kept for what can be wrong and matters when it is: a boss's patterns, a hidden
place heard of, how dangerous a zone is, where a key falls, what a creature does, what
someone is said to be like. Beliefs are bounded, decay, can be told false and are crowded
out by newer ones. Three things a person knows are **not** beliefs:

- **The map** (`Player.map`): the places they have stood in and the ways they have seen
  from an end, found or walked. It is two bits to a place and two to a way, it is never
  evicted and nothing said can change it. Standing somewhere puts the place, and every way
  out of it in plain sight, on the map; a hidden way goes on it when it is found or walked.
  A place or a way a person has only been told of is a `location-exists` or `route`
  belief, and leaves the belief list the moment they stand there or see it: a belief the
  map answers is settled against what was seen (whoever told it false answers for it, §3)
  and dropped, and nothing told of what is already on the map is kept.
  Whether a way is open is as its owner last saw it. One seen barred (a field boss in
  it, a gate not yet opened) is on the map as barred and is not walked; if it opens while
  they are away they learn of it as news, a `route` belief told by whoever saw it open,
  and it becomes map when they stand before it again. A way that has opened stays open.
- **What is known of the people one knows** (on the relationship, §7): where each was last
  seen and when, that they are dead, and what they do. It is kept as long as the
  relationship is and bounded by `relationship-limit`. Of a stranger nothing is kept:
  there is no knowing where someone one has never dealt with was last seen.
- **Prices on the board.** Whoever stands at a shop reads everything it charges from the
  view. A price is carried away as a `vendor-price` belief only by someone with a use for
  the thing (§2).

What the map shows can still be said, sold and written down: a Tell, a fact in an
exchange and a guide read the map as well as the beliefs, and it reaches whoever hears
it as an ordinary belief of theirs, with a source, hops and a confidence.

For `zone-danger`, a safe location reports zero. An unsafe location with an
active encounter table reports the floor-rounded weighted mean of active
monster levels: `sum(group.weight × monster.level) / sum(group.weight)`.
Group multiplicity does not weight this statistic; zero-count groups and
legacy retired monsters/tables/locations are excluded; normal packs contain
only active authored definitions. An unsafe location without an
encounter table uses its authored maximum level; no active positive-weight
groups produces no value. Direct observation teaches only the player's current
location's danger. Knowing that a remote location exists reveals no danger
truth there. The local value is the game's own rating of the place, an explicit
system interface like a vendor's board, not an estimate the player makes of unseen
encounter frequencies.

**What perception teaches.** At spawn, at each daily review and when a travel, hunt or
explore episode ends, a player takes in the place it stands in. Onto the map go the
place and the ways out of it in plain sight, open or barred. Onto the relationship with
each person they know who is here goes that they were seen here and now, and at the
Monument of Life that those of them who are dead are dead. As beliefs, at confidence
1000, they observe `zone-danger` of the place; `zone-material` of what its monsters
drop, after hunting or exploring; `quest-available` for quests given there;
`vendor-price` for what its vendors stock that they have a use for; and the
`player-skill` of their own skills. Hidden routes are found only by exploring
([agents.md §3](agents.md#3-skills-three-slots)).

### Who learns of an event

An event's participants, the people it merely names, its actual witnesses, the people
later told of it and the omniscient reader are distinct. One contract in
`relationships.rs` decides who knows a recorded event (`event_known`: a person's
journal and action outcomes) and who may be taught a deed from it
(`event_witness_allowed`). By default an event is known to the people it names and
its deeds go to their authored witnesses. Private kinds are narrower:

- a change of one's own preference or support availability, a deliberate lie, and a
  forgiveness are known only to the person who made them;
- a theft is known to the thief and its actual witnesses;
- a date is known to the couple and to whoever holds an allegation from seeing it;
- an affair's discovery is known only to the learner; an accusation, denial or
  confession only to the two people speaking, not to the absent lover it names;
- intimacy, a fidelity breach and an interrupted episode teach no deed beyond those
  who know them.

So a named absent lover, a hidden witness or a remote guild member receives nothing
merely because an event references them, and a deed's audience cannot turn a private
event into public knowledge.

## 2. The fact schema

Fact kinds are declared in content (`facts.kdl`) and compiled. Every fact is a key of a kind
plus up to two typed arguments, and an `i32` value whose meaning the kind defines.

A `fact` block gives its `args` and `value` types, the `truth` function (`"none"` for an opinion), and
`secrecy` and `news` (permille), `floor` (below this confidence the belief is dropped), `cap` (most
beliefs of the kind one player holds), `decay-per-day`, `price` (col), `lie-allowed` (whether a Tell may
assert a value other than the one held) and `track` (log propagation; for `location-exists`, hidden places
only). A `FactKey` is the kind and two `u32` arguments. Store sizes are in the memory budget of
[architecture.md](architecture.md).

### Fact kinds

| Kind | Args | Value | Truth | Secrecy | News | Floor / cap | Decay /day | Price | Lie | Track |
|---|---|---|---|---|---|---|---|---|---|---|
| `location-exists` | location | bool | yes | 200 | 300 | 100 / 16 | 0 | 40 | yes | hidden places |
| `route` | location, location | minutes | yes | 300 | 400 | 100 / 16 | 0 | 60 | yes | no |
| `zone-danger` | location | characteristic encounter level | yes | 100 | 400 | 100 / 40 | 2 | 30 | yes | no |
| `zone-material` | location, item kind | yield band | yes | 300 | 300 | 100 / 40 | 5 | 60 | yes | no |
| `quest-available` | location, quest | bool | yes | 200 | 500 | 100 / 16 | 0 | 40 | yes | no |
| `vendor-price` | location, item kind | col | yes | 0 | 100 | 100 / 40 | 10 | 10 | yes | no |
| `market-price` | item kind | col | rolling mean of recent player trades | 100 | 200 | 100 / 16 | 50 | 20 | yes | no |
| `boss-pattern` | boss, phase | pattern id | yes | 300 | 900 | 100 / 16 | 5 | 120 | no | yes |
| `boss-strength` | boss | recommended raid power | yes | 100 | 800 | 100 / 16 | 5 | 80 | no | no |
| `raid-meeting` | boss, organizer (player) | window start (`SimTime`) | yes (that organizer's open sign-up) | 0 | 1000 | 100 / 8 | 100 | 0 | no | yes |
| `raid-meeting-location` | boss, organizer (player) | location | yes (that organizer's open sign-up) | 0 | 900 | 100 / 8 | 100 | 0 | no | no |
| `player-skill` | player, skill | proficiency | yes | 100 | 400 | 100 / 40 | 15 | 20 | yes | no |
| `reputation` | player, aspect | signed opinion | **none** | 0 | 700 | 100 / 40 | 10 | 0 | yes | no |
| `monster-technique` | monster | bool | yes (always true) | 200 | 100 | 50 / 16 | 0 | 10 | no | no |

`facts.kdl` also declares `boss-fallen`, the opinions `deed` and `luck`
([RENOWN.md](RENOWN.md)) and `ingredient-harm`. The home, the materials and the water add
their own (`facts-*.kdl`), and other systems declare theirs beside their rules: `bounty`
(`crime.kdl`), `player-attacked` and `player-killed` (`violence.kdl`), `plot`,
`guild-deed` and `guild-attacked` (`guilds.kdl`), `trap-set` and `hidden-room`
(`dungeon.kdl`), `zone-venom`, `vista`, `moment-place`, and `signature-dish` (which dish a
cook's name is on) and `home-dish` (what a keeper learns would taste of home to a regular;
both in `tables.kdl`). Adding a kind is a content
change plus, if it has truth, one `truth` arm in Rust. Notes:

- `location-exists` and `route` are beliefs only of what has been heard of and not yet
  walked or seen; what a person has walked is on their map (§1). Nobody is taught
  `market-price` by anything yet.
- `vendor-price` is carried away from a shop only by someone with a use for the thing,
  by one rule (`World::price_is_kept`): a kind they carry (and so trade in, use up or
  would sell; what they wear and wield is not carried); a kind a recipe they know is made
  from; and a kind a method for one of their goals buys at a shop, which of arms and armor
  is only a piece better than their own that they would wield. Bulk has one price to a
  stock and a town (`stock-price`), kept by whoever traded it there. Every other price is
  read off the board.
- `boss-pattern` is learned by facing a phase; a mis-told fact can make it wrong.
  `boss-pattern`, `boss-strength` and the raid kinds disallow lies so that a lie cannot
  poison a raid.
- `reputation` aspects are indices 0 to 3. The engine writes aspect 0 (the holder's trust
  in the subject, after any rule that writes a memory, §7); aspects 1 to 3 are unused
  (§8).
- `monster-technique` is "I know how these fight": learned by watching a kind's telegraphed attacks and
  carried into the next fight with that kind as a briefing. It is shop talk, so its news value is the
  lowest and its cap small; at a higher news value it crowded word of raid meetings out of memory
  ([BATTLE.md §9](BATTLE.md#9-the-world-boundary)).

## 3. Beliefs

A belief (`Belief`) holds a key, a `value`, a `confidence` (permille), a `source`, the
`hops` from an observation (0 = observed), the time `learned` (received), a `contested`
flag, and bounded `evidence`. The source is `Observed`, `Told(player)`, `Book(item)` or
`Registry(town)`; the protocol shows a book as `Guide { author, item }`.

Evidence (`EvidenceStatus`) keeps what the holder can know of where a claim came from:
the known original observer or asserter, when it was observed, the latest delivery's
receipt and the four before it, up to four further supporting roots, a bounded
repetition count, and the remainder of observed deed units. The auditor's `origin` is
kept beside it for analysis and is never projected to a controller.

- **Delivery is idempotent.** A same-value delivery whose receipt matches the latest
  or one of the four prior receipts changes nothing; older receipts rotate out.
- **Copies are not corroboration.** A delivery whose root the holder already knows, or
  that arrives once five roots are held, is a repetition: confidence becomes the
  stronger of the two instead of combining. An unknown common origin is not inferred
  from auditor data, so a copied claim whose origin the holder cannot see can still
  mislead them.
- **Receipt is not observation.** Receiving an old report does not make it fresh; only
  a direct re-observation refreshes the observation time.
- A Tell with `cite_source=false` withholds the known origin, observation time and
  support. Copies and sales keep this contract.

A belief is *pinned* (§3, Forgetting) when the current intention's assumptions name it
or its first argument is a friend; pinning is computed, not stored.

Stored sorted by `key`; capped at `belief-limit` (**480 per player** in the shipped pack)
with the per-kind `cap` from content (the table above; `deed` and `luck` hold 24 each).
`worldlab batch` reports holdings (`beliefs.living_p50`, `_p90`, `_p99`,
`beliefs.at_limit_permille`, and the count and the most held of each kind).

Nerve can lower a person's memory capacity for a while. That lowers how surely they can
currently recall a belief (a retrieval share applied to the projected confidence; the
stored `retained_confidence` is kept) without discarding anything below the ordinary
limit, and access returns when it expires. Positive extra retention adds storage that is
compacted when it ends. Both controller kinds receive the same projection, and a
teller's retrieval share also scales what they convey.

For a new key at capacity, victim selection evaluates the held set plus the
incoming candidate before allocation. A kind over its cap loses the belief with the lowest
`(confidence, learned, key)`; a store over its total cap loses the lowest
`(confidence × news × freshness, learned, key)`, where freshness is
`1000 / (days since observed + 1)` (the receipt time when there is no observation time)
and a deed uses its own kind's news. Pinned beliefs are never victims. The victim may be
the incoming candidate, which is then not inserted. This avoids a transient vector growth
beyond a full cap without changing selected beliefs or learning events.

### Acquiring beliefs

| Route | Confidence | Source |
|---|---|---|
| Direct observation (resolver `learns` lists, perception) | 1000 | `Observed`, hops 0 |
| Told by a player (message, sale, an explicit Tell) | `sender_conf × sender_retrieval × trust_factor × hop_decay (900)` | `Told(sender)`, hops + 1 |
| Read in a guide | `confidence-tell` (700) | `Book(item)`, hops + 1 |
| Read on a Registry board | `board-confidence` (500) | `Registry(town)`, hops 1 ([RENOWN.md](RENOWN.md) §2.5) |

`trust_factor` maps the listener's integrity trust plus information reliability in the
sender (§7), clamped to −1000..1000, through the content curve `trust-factor` (−1000
gives 0, 0 gives 500, 1000 gives 1000). With no edge to the sender it uses the standing of
the name the listener holds of them from deeds ([RENOWN.md](RENOWN.md) §2.2), when that
name has any weight; with neither the factor is `confidence-tell` (700). A teller's
account of their own deeds is capped at `brag-confidence`. A belief below its kind's
floor is not stored.

### Beliefs and combat facts

A fight has its own, smaller store of what a combatant knows ([BATTLE.md
§4.10](BATTLE.md#410-perception-and-knowledge)); the bridge is the only translator
([§9](BATTLE.md#9-the-world-boundary)). **Going in**, a belief `monster-technique(kind) = true` becomes a
`signature` fact for each telegraphed technique of that kind's species, at the belief's confidence (permille
to 0..255) and with the belief's provenance (observed, briefed, rumor); a wrong or stale belief goes in
like a right one. **Coming out**, what a living fighter ends sure of comes back as an observed belief at the
surest reading; it replaces the confidence held and is not combined with it. **In between**, whoever fights
by hand sees only what the engine's view gave their decision.

### Merging

When a new belief arrives for a key the player already holds:

- **Same value**: confidence combines as noisy-OR,
  `c = c_old + (1000 − c_old) × c_new / 1000`, unless the delivery is a repetition (§3),
  which keeps the stronger. Provenance ranks Observed, Registry,
  Book, Told, then fewer hops, then ascending typed source ID. An equal
  or weaker incoming source keeps the selected existing provenance and receipt
  time. Equal direct observations refresh freshness; genuinely better directness
  or a lower tied source ID changes provenance and records that transition.
  A fully confident identical selected claim creates no duplicate propagation
  or history and does not renew its receipt time.
- **Same value, read again in a fight** (`monster-technique`): the fighter went in
  holding the belief, so what the fight left them sure of already contains it. The
  surer of the two stands; they are not combined as independent evidence.
- **Different value, the incoming belief is an observation**: replace the held belief
  and flag the contradiction. When the replaced belief was a one-hop tell from someone
  else, the correction records `misinformed`, applies the `misinformed-me` rule, and
  lowers the teller's information reliability by conveyed confidence /
  `misinformation-trust-divisor` (5). This is accuracy evidence: it carries no intent,
  betrayal drift or integrity penalty.
- **Different value, hearsay, the retained observation is at least as recent as the
  incoming claim**: retain the observation and mark it contested. Midnight has no
  special role.
- **Different raid meeting time or location, another direct notice from its owner**:
  when the incoming claim is a one-hop tell from the organizer named in the key and the
  held one is an observation or a one-hop tell from that organizer, a later receipt
  replaces the earlier appointment at the
  incoming trust-adjusted confidence. Equal-minute receipts follow causal delivery
  order. Confidence in the old appointment is not evidence for its replacement.
  Below-floor notices remain ignored; books, relays, other organizers and observed
  claims retain the normal rules.
- **Different value otherwise**: the higher-confidence one wins (ties keep the held belief);
  the winner's confidence drops by the loser's divided by `conflicting-evidence-divisor` (2).
  Contested beliefs are flagged.

Observed corrections are committed and their propagation recorded before
secondary relationship and accuracy feedback. The original teller and
confidence are captured first, so correction retains its evidence while feedback
cannot recursively re-correct a still-uncommitted reputation belief.

An observed contradiction alone cannot distinguish deception from an honest mistake or a
changed world, so actors need warrant for intentional blame. The engine's private `lie`
receipt is visible to its speaker, not the listener. A speaker who admits to the
listener that they deliberately fabricated a claim they told them (`admit-fabrication`)
supplies that warrant: the `admitted-fabrication` rule lowers the listener's integrity
trust in them. The engine neither inspects intent nor asserts the confession is true.
The simulation knows the difference and records it in the chronicle (`lie`,
`misinformed`, `fabrication-admitted`), so worldlab can.

Harm from a wrong belief is measured, not acted on. When a decision's executed branch used a
belief that differs from truth, the chronicle records `wrong-belief-use`; when the same episode
then injures someone the chronicle records `misinformation-harm` with that use as its cause, or
`misinformation-attribution-unknown` when no recorded belief explains the injury. These feed
worldlab's metrics and nothing in the simulation.

### Forgetting

At each daily review every belief loses its kind's `decay-per-day` confidence; below the kind's `floor` it is
removed unless pinned. When a cap is hit, evict as above.

## 4. Gossip

Automatic tavern gossip passes `gossip-facts` (2) facts each way per conversation, and
friends make unsolicited share-a-discovery offers (the `share-useful-discovery`
storylet). Zero disables both: `hang-out` then still schedules social episodes and each
conversation still applies its relationship effect, but no facts move.
`worldlab ablate --only gossip` runs that comparison as fingerprinted paired runs.
Explicit Tell, paid exchanges, guidebooks, proposals and direct perception work either
way. Each successful Tell applies the `conversation` rule once to each participant,
however many facts it carried, none included; a Tell with an invalid assertion adds no
contact. Hidden-location three-hop propagation is optional analysis (the observe
storylet `hidden-location-three-hops`).

Each safe town has a tavern with fixed **sessions** (content; the pack's towns have
12:00–13:00, 19:00–21:00 and 21:00–23:00). `hang-out` is a verb whose episode ends at
the end of the chosen session; arriving mid-session still counts. At session end the
attendees are resolved together, then woken in ascending `PlayerId`: one resolution per
session, no pairwise race conditions.

### Session resolution

1. **Pairing.** Each attendee wants `k` conversations, `k` from the player's
   `tavern_talk` policy (1–4, from sociability); each pairing uses a slot on both
   sides. Initiators go in order of a keyed draw on the Gossip stream, then ascending
   ID, so low IDs are not permanently first. Each picks partners by
   `familiarity + affinity + jitter(Gossip stream, 0..99)` among those with remaining
   capacity that it has not already paired with this session; ties go to the lower ID.
   Speakers' facts and stakes are frozen before any pair talks.
2. **Topics.** What a speaker can say is their beliefs plus what their map shows
   (charted places and open ways), less any claim they were paid to keep quiet
   ([RENOWN.md](RENOWN.md) §4.4). Each side offers up to `gossip-facts` facts by the score
   `news(kind) × inverse-age × (1000 + worth(price) + stake(relevance))`, floor-rounded at
   each stage; inverse age is `floor(1000 / (age_in_days + 1))`, from the observation
   time when there is one. A deed uses its own kind's news. The `gossip-worth-by-price`
   and `gossip-stake-by-relevance` curves take col and permille relevance. Relevance uses
   only the speaker's familiarity or retained memory magnitude for player-typed
   subjects, and 1000 for an exact current intention assumption; no listener mind is
   read. The share-a-discovery offer uses the same ordering; sales keep their own.
3. **Share policy.** The shared episode policy filters the speaker's held
   beliefs for every controller: **Open** allows any eligible held fact;
   **Guarded** withholds secrecy ≥ 300 even from friends; **Secretive** allows
   only reputation, and of people says only who has died (below). Accepted facts retain
   their held values, including misinformation. The gossip resolver never
   invents false values on a speaker's behalf. Lying requires an explicit
   `Tell` with a supplied value through the ordinary controller path, and only for a kind
   with `lie-allowed`; the heuristic agent never fabricates.

4. **Reception** follows the merge rules in §3.

Before anyone talks, the drunk may let a secret slip (`slips`) and the tavern sings its
songs: every song of the town ([RENOWN.md §2.3](RENOWN.md#23-fame-is-local-and-late)) is heard
by everyone at the session but its subject, its deed held at the `bar` rules'
`song-confidence`, told by the song's maker one hop further from the deed, with the song
as its known origin, so hearing it again is a repetition. A song that was news to someone is
chronicled (`song-sung`, with how many). What the songs taught is what the room then holds
when it talks.
5. **Relationship effects**: each conversation applies the `conversation` rule (familiarity +10,
   affinity +10) in both directions.

### Bartenders hear things

A drink ordered at a bar (agents.md, Counters) is a word with the bartender: the
`conversation` rule applies both ways and what each knows of people passes (below), once a day
for a pair (not when the drinker has already had contact with the keeper that day). A regular,
someone whose familiarity with the keeper is at least the `bar` rules' `regular-familiarity`,
may let slip one belief their own share policy keeps to themself, chosen as a drunk's slip at a
session is: `confide-drunk` per mille a drink when drunk, `confide-sober` otherwise, one draw a
drink on the `fare` stream. It is told to the keeper as any telling (with the keeper's trust in
the regular) and chronicled (`heard-at-the-bar`). The bartender passes things on in the same
talk: with each drink they serve they tell the drinker `bar-talk` of what they hold, the first in
the tavern's order of topics (as above) that their own share policy allows, that they did not
hear from that drinker and that they do not sell over the counter (§5, the rumour market). Zero
`gossip-facts` turns this off as it turns off a session's talk. What a bartender hears thus
surfaces elsewhere by their own policy and their own trade: told on, or sold.

### News of people

Whatever `gossip-facts` is, whenever two people talk (a tavern pairing, a successful
Tell, becoming friends) they pass each other what they know of people, and it lands on the
relationship, never in the belief list (`World::exchange_news`):

- Each says what they do: the other's record of them takes their career, and, when they
  stand together, that they were seen here and now.
- Of anyone both know, the hearer takes a death, a sighting later than the one they hold,
  and a trade if they hold none. What someone does is taken from them and only filled in
  from hearsay.
- Nothing said of someone the hearer has no relationship with is kept.
- A **Secretive** speaker says who has died and nothing else, of others or of themself.

Each speaks from what they held before the other spoke. There is no confidence to it and
no lying: a sighting carries its time, a death cannot be untrue, and the value of a Tell
cannot name a person's whereabouts or trade.

A Tell that asserts nothing is valid and is an **introduction**: the two have spoken, so
the `conversation` rule applies and what they know of people passes. It is how someone
with a trade makes it known (the `own-occupation` step of a method).

### Propagation tracking

Fact kinds with `track` (hidden locations, boss patterns, raid meetings) emit a propagation record
`(time, learner, key, value, confidence, source, hops)` and a `fact-learned` event whenever a player acquires
them (a new belief, or a change of value, confidence, source, hops or contested flag). That is what lets
worldlab draw "who knew about the hidden hollow, from whom, and when" (`worldlab fact`), including the branch
that started from a lie.

## 5. Information as goods

Facts are tradable goods alongside items and col:

A good is `Col { amount }`, `Items { kind, qty }`, `Item { item }` or `Fact { fact }`; a `Bundle` is a list of goods.
A proposal such as `Exchange { give, want, at, window }` carries bundles. A buyer sees *which* fact is
offered (the key: "where the hidden hollow is", "the boss's last phase") but not its value until
the trade settles. A fact delivered by trade enters the buyer's beliefs as a Tell from the seller
(§3). Heuristic agents value a fact they would receive at its `price` times how little they
already believe it, and a fact they would give at its `price` times their greed.

An explicit Tell reaches a friend at any distance, and anyone co-located. Goods, including facts
in an exchange, move only when both players are at the meeting place within the window. A remote
sale therefore produces either a meeting or a debt (a `Pay` commitment).

**Boss routes.** Someone who holds the room of the boss they believe still stands, and a
complete route to it, may offer that whole set of claims for sale to a nearby trusted
frontliner (the `route-holder-offers-boss-navigation` offer storylet). Every way must be
held knowledge, at most sixteen claims; a partial route, or one their map now shows
barred, is not offered. The ordinary exchange settles the claims and payment together.
Receiving the claims does not chart the buyer's map, and native buyers refuse navigation
they already know to be usable, even when regard for the seller would outweigh the cost.

### The rumour market

A bar ([agents.md §5](agents.md#5-goals), Counters) sells news over its counter. Its keeper
posts at most the `bar` rules' `rumour-lines` rumours (`post-rumours`): facts they hold (a
belief at `assumption-confidence` or more, or their map) of kinds that have a price, and that
nobody has paid them to keep quiet about, each at a price they set. A rumour is named by its
key, as a fact in an exchange is, and says nothing until it is bought. Anyone at the bar while
it is kept with a place left in its shift may buy one (`buy-rumour`): the price passes from
buyer to keeper on the spot, the keeper's sale counts to their week's knowledge sales, the
buyer is told it as any telling is told (§3: `Told(keeper)`, the buyer's trust in the
keeper, hop decay), and the sale is chronicled (`rumour-sold`). A line the keeper no longer
holds surely enough is neither quoted nor sold.

News comes to the bar by the ordinary paid exchange: the knowledge methods' `fact-buyers`
selector asks a bartender serving where the seller stands first, and the keeper of a bar
weighs a fact they would receive at `rumour-resale` per mille of what it is worth to anyone
else, since it sells again over the counter. A bartender posts the dearest of what they hold
(its kind's price at the confidence they hold it with), and someone at the bar buys, in
passing and out of what is spare, a rumour that bears on them: whether something in their
pantry harms whoever eats it, a belief their plan rests on, or where the material their next
tempering lacks is to be had, when what it is worth to them (its price, for as little as they
hold it surely) covers the asking.

Each paid `fact-sold` or `guide-sold` event records the whole incoming bundle's
col payment in `value`, even when one exchange contains several facts or guides.
Its wording identifies an exchange payment, not an allocated price per asset.
Revenue aggregation must deduplicate by commitment and seller rather than sum
these repeated per-asset amounts. Weekly progress remains one paid transaction,
and distinct-buyer detectors keep their existing counting contract.

### Guidebooks

A guide is a unique item carrying up to 16 facts:

- `write-guide` (`write-guide-minutes`, 60; safe place; consumes one *blank page* from a vendor):
  copies the beliefs the author names. The author's stale or wrong beliefs go in too. A
  heuristic author names its beliefs of at least `assumption-confidence` that have a price,
  newest news first.
- `copy-guide` (`copy-guide-minutes`, 30; one page): duplicates a guide; the copy keeps the
  author and records the copier as its maker.
- `read` (instant act): each fact enters the reader's beliefs with source `Book(item)` and
  confidence `confidence-tell`.
- Guides are sold like any item. A Broker career is largely "observe, write,
  copy, sell".

### The Monument of Life

The Town of Beginnings has the Monument of Life (as in canon): anyone present
can read every player's life status. What a person carries away from it is who,
among the people they know, has died: it goes on their relationship with each. They
carry nothing away of strangers. A death is also known to whoever was in the dead
one's company when it happened, and passes in talk between two people who both knew
them. This makes visiting the monument, and talking of what you saw there, meaningful.

## 6. Misinformation (two sources)

Everyone starts knowing the same: nothing beyond what any new player knows.
A wrong belief therefore comes from what happens, never from a head start.

1. **Decay and hops.** Second- and third-hand facts arrive at low confidence. Where
   someone was last seen is not a belief and cannot be told false, but it is as old as
   its time says: a person is walked to where they were, not where they are.
2. **Lies.** An explicit Tell with a value other than the one the speaker holds, for a kind
   that allows it. Discovered only as contradiction.

A wrong belief that matters can be traced by worldlab from the belief to the
player it started with.

## 7. Relationships

Directed edges, sparse, sorted by target:

| Field | Meaning |
|---|---|
| `familiarity` (permille) | how well I know them; who I even consider |
| `trust` (signed) | integrity: do they mean to keep promises and tell the truth; drives promises and information |
| `reliability` (four signed) | how well things go in each domain: information, craft and trade, care, promises (below) |
| `routine_kept`, `routine_broken` | saturating counts of their ordinary kept and broken obligations to me |
| `affinity` (signed) | do I like them; companionship and party choice |
| `respect` (permille) | do I think they're good at things; who to follow and commission |
| `friend` | on my friend list (messaging) |
| `last_contact` | day |
| `fights` | same-side fights fought together, read by combat collaboration |
| `memories` | up to 4, each `{ kind, event, day, magnitude, commitment }` |
| `seen` | where they were last seen and when (`{ at, time }`), by the holder or by whoever told them; absent until then |
| `dead` | known to be dead |
| `occupation` | the career they are held to follow; absent if never heard |

The last three are what a person knows of someone as a person in the world (§1, §4). They
are set by seeing and by talk, kept as long as the edge is, and go with it when it is
evicted. Everything that asks where a friend or a smith is, who is dead, or who does what
reads them: the smith a commission goes to and where they are sought, the cook fish is
carried to, the friend to accompany, an heir, a raid's organizer, the roles of storylets,
and who is offered wares, parts, bait and lessons.

Cap: **64 edges** per player (`relationship-limit`); evict the lowest
`familiarity + |trust| + |affinity|`, then the lowest ID. Friends and anyone the holder
shares an open commitment with are never evicted; when nobody can be, no new edge is made.
A memory's magnitude is the largest absolute value among the rule's trust, affinity and
respect. A full memory list replaces its weakest (lowest magnitude, then oldest) only when
the weakest is not stronger than the new one; a memory anchored to an open commitment is
never replaced.

**Integrity, reliability and routine.** Four vivid memories are not a relationship's
whole history. Integrity (`trust`) asks whether someone means well; reliability asks how
things go with them, per domain, so warm company does not establish medical skill and a
failed difficult repair does not prove dishonesty:

| Domain | Written by | Read by |
|---|---|---|
| information | `misinformed-me` and observed contradiction | how surely their word is held (§3) |
| craft and trade | `made-my-limb`, `fair-trade` | exchange, commission and lesson proposals |
| care | `treated-me`, `saved` | choosing a confidant, and between equally priced medics |
| promises | `commitment-kept`, `commitment-broken`, and breaks for want of col or goods | time-bound practical proposals |

The routine counts summarize ordinary kept and broken obligations. They are aggregate
history and are never narrated as a specific invented incident.

### Update rules (content table, loyalty-modulated)

Each rule in `social.kdl` (`rel-rule`) changes the holder's edge to the other person by
familiarity, trust, affinity and respect, and may write a memory. The rules from the holder's
point of view:

| Event | Rule | Familiarity | Trust | Affinity | Respect | Memory |
|---|---|---|---|---|---|---|
| hunted together (each other winner, per won encounter) | `party-hunt` | +15 | +5 | +5 | | |
| a party member died (each survivor, toward the dead) | `party-member-died` | +60 | | +40 | | yes |
| they saved me | `saved` | +40 | +100 | +150 | +60 | yes |
| they left an ally down in a fight and ran (each survivor, toward the one who ran) | `abandoned` | +20 | −200 | −120 | −100 | yes |
| they struck me by accident | `friendly-fire` | +10 | −40 | −30 | −30 | |
| they spared me | `spared` | +30 | +60 | +40 | +80 | yes |
| someone who did most of a kill watched the prize go to another (toward the taker) | `loot-envy` | +10 | −20 | −60 | −10 | yes |
| they set my wounds | `treated-me` | +30 | +80 | +80 | +30 | yes |
| they made me a limb | `made-my-limb` | +40 | +120 | +120 | +150 | yes |
| a boss clear (each living member, toward each other) | `boss-clear` | +50 | +80 | +60 | +100 | yes |
| they took the last-attack bonus (toward the winner) | `last-attack-envy` | | | − ambition / 10 | +80 | yes |
| they kept a commitment to me | `commitment-kept` | +10 | +40 | +10 | | yes |
| they broke a commitment to me | `commitment-broken` | | −150 | −60 | | yes |
| they withdrew in advance | `withdrew-in-advance` | | −50 | −10 | | |
| fair trade (a settled exchange) | `fair-trade` | +5 | +20 | | | |
| their information was wrong (a told belief an observation contradicted) | `misinformed-me` | | integrity unchanged; information reliability −(conveyed confidence / 5) | | | yes |
| they refused my proposal | `refused-my-proposal` | | | −10 | | yes |
| conversation (a tavern session, a Tell, or becoming friends) | `conversation` | +10 | | +10 | | |

**"Saved"** is defined by the battle engine's rule-level social events: a rescue it records
becomes the chronicle kind `saved` (which records what the companion was rescued from, as `opponent`)
and the rule above, with the `saved` drift for the one rescued. Abandonment, friendly fire and mercy come the same way
([BATTLE.md §9](BATTLE.md#9-the-world-boundary)). `treated-me` and `made-my-limb` come from the
verbs that see to a body, and `loot-envy` from whoever did most of the killing watching the
prize go by turn to another. Each moves trust, and trust is what the holder's `reputation`
belief about the other person records: whenever a rule writes a memory, the holder's
`reputation(other, 0)` is set to the edge's trust as an observation. What people do to each
other in a fight reaches what is said of them.

The table lists `social.kdl`'s commerce, fight and promise rules. The same file holds the
nerve rules (`heartened`, `confided`, `nerve-snapped`, `nerve-quarrel`, `nerve-accused`,
`nerve-clinging`), `encounter-disagreed` and `admitted-fabrication` (§3); other systems
author theirs beside them: `taught-me` (`social-materials.kdl`), `killed-friend`
(`violence.kdl`), the housemate rules (`household.kdl`), `outing` and `spar`
(`leisure.kdl`), `gift-welcomed` and `gift-slighted` (`rituals.kdl`), `moment-shared` and
`keepsake-given` (`whimsy.kdl`). Romance uses its own parameters
([RELATIONSHIPS.md](RELATIONSHIPS.md)).

Modulation: a positive trust change is raised by the holder's loyalty
(`trust × (1 + loyalty)`) and their trust-gain rate, and a positive affinity change by their
warmth rate. Negative integrity evidence keeps its authored magnitude at every loyalty, so
a devoted person can stay attached while recognising a deliberate betrayal. Ambition
widens last-attack envy as shown.

Daily decay, for an edge with no contact today: familiarity −`relationship-familiarity-decay` (2);
trust moves toward 0 by `relationship-trust-decay × (1000 − loyalty) / 1000` (2 at most);
affinity moves toward 0 by `relationship-affinity-decay` (1). Memories persist until evicted
by more significant ones.

### Friend lists and messages

- Friending is a `Friend` proposal (both must accept), allowed when each side's familiarity
  with the other passes the `friendship-eligibility` curve (300 or more) and neither has 32 friends.
- **Friends can message at any distance**; strangers can only talk when
  co-located. (Canon-compatible, and it means remote coordination requires a
  relationship.) The same rule governs Tell.
- A proposal is delivered instantly to the recipient's inbox and processed at their
  next wake. A player in a `wait` episode is woken by it.
- Inbox cap 32; a proposal to a full inbox fails. Messages carry only proposals.

## 8. Reputation

Reputation is not a number on the player. It is what each player believes:
`reputation(subject, aspect)` beliefs.

- **Formed** from one's own experience: writing a memory about someone also
  updates one's own `reputation(subject, 0)` belief about them (observed). It is the one
  kind a Secretive speaker shares.
- **Spread** through gossip, explicit Tell, information trades and guides like other
  beliefs.
- **Used** through what people did: with an edge to the sender, a proposal is weighed by
  the edge's trust and affinity, and a stranger's trust is nought; either way each deed
  the holder holds of the sender adds a reason ([RENOWN.md](RENOWN.md) §2.2). No decision
  reads the `reputation` opinion itself. Choosing smiths ranks known smiths by
  `trust + respect` plus the standing of their held name.

So a smith becomes "the best smith in Tolbana" when enough people hold high
`player-skill(smith, smithing)` beliefs and deeds such as `crafted-finest` of them, which
happens only because customers had good outcomes and talked about them.

## 9. Commitments

Commitments are first-class: they are the substrate for every promise, deal,
debt, appointment and raid.

A `Commitment` records its `id`, creation time, `created_by`, `recipient`, the `proposal` it came from
(which fixes its kind), the `window` in which it must happen, an optional `location`, its
`obligations`, its `phase`, and the storylet it came through if any (`via`).

An obligation is `{ who, duty, status }`. Duties: `BePresent`, `Give(bundle)`, `Make { recipe, item }`,
`Deliver`, `ReturnItem(item)`, `Pay(n)`, and the standing duties of a company (`Membership`, `Dues`,
`GuildBacking`, `GuildPact`; [GUILDS.md](GUILDS.md)). Each obligation ends in exactly one terminal status: `Met`, `Broken(reason)`
(`NoShow`, `GoodsUnavailable`, `InsufficientCol`, `LeftEarly`), `Withdrawn` or `Void`. The commitment as a
whole tracks only negotiation and openness: `Proposed`, `Refused`, `Expired`, `Open`, `Closed`.

A commitment is `Closed` when every obligation is terminal. Its outcome is
derived, not stored: **kept** if every obligation is `Met` (or `Void`), **broken**
if any is `Broken`, **mixed** for a raid kept by some and broken by others. The
property test is per obligation: each ends in exactly one terminal status.

### Commitment kinds

A kind is a proposal variant. Only the raid sign-up has a `commitment` rule in `social.kdl`:
the grace of 60 minutes after the window opens before the raid forms.

| Kind | Obligations | Settles when |
|---|---|---|
| **Exchange** | each side `BePresent` and `Give`s a bundle | both present in window → goods swap atomically; a `fair-trade` |
| **Commission** | customer `Give`s the materials (and, for tempering, the piece); maker `Make`s the recipe, then `ReturnItem`s the piece or `Deliver`s what was made; customer `Give`s the payment | see below |
| **Pay** | debtor `Pay(n)` | debtor and creditor co-located in window with enough col → transfer |
| **Meet** | all `BePresent` | everyone present (used for "let's party tomorrow") → the party forms |
| **PartyInvite** | both `BePresent` at the proposer's place, window now to `max-episode-minutes` | co-located and eligible → the invitee joins the proposer's party |
| **Friend** | both `BePresent`, window as above | accepted → both edges become friends (§7) |
| **Escort** | escort and client `BePresent` at the start; travel together as a party to the destination; client `Give`s payment on arrival | both arrive at the destination together within the window; a death on the way voids the client's payment and is chronicled with the escort's role; the escort leaving the party breaks `LeftEarly` |
| **Raid sign-up** | all `BePresent` at the raid meeting | at the window's start + 60 min grace (but not past its end), those present form the raid; absentees `Broken(NoShow)` individually |

Other proposals create commitments for the systems that own them: `Membership`,
`GuildBacking`, `GuildPact`, `GuildMerger`, `GuildOrder` and `GuildAttackOrder`
([GUILDS.md](GUILDS.md)); `Duel` and `Bribe` ([RENOWN.md](RENOWN.md)); `Date`,
`Marriage`, `Intimacy` and `Reconcile` ([RELATIONSHIPS.md](RELATIONSHIPS.md));
`Lesson`, `Apprenticeship`, `Outing`, `Spar`, `Tenancy` and `Loan`. A tavern's tab is a `Pay` the world opens when a keeper
stands a regular col (`run-tab`, [agents.md](agents.md#taverns)), owed from the next morning. An `Exchange` agreed for a later day may
ask for goods the other does not hold yet: an order. What an order may await is a key, or a
graded *gathered* ingredient (a fish, a find of the countryside or of foraging, game, or the
produce of a garden); nothing a shop sells is awaited. A gathered ingredient ordered is met
at the grade asked **or better**: when the giver does not hold the asked grade, their lowest
grades of that kind that reach it are handed over instead. This is how a house asks a
gatherer for an ingredient no shop sells, and the settlement of such an order is told
`ingredient-brought` (gatherer, orderer, the ingredient, the col) beside its `fair-trade`.


### Lessons and apprenticeships

A `Lesson { recipe, fee, at, window }` passes one recipe the teacher knows to a pupil who
could follow it and does not know it, when the two have been together at the place for a
lesson's length (`lesson-minutes`); the pupil pays the fee, gains a `taught-me` tie and the
teacher a `taught-craft` deed (`lesson-given`).

An `Apprenticeship { skill, fee, days, at, window }` is a standing arrangement over lessons.
The proposer, who must have the skill slotted, is the master. When both are at `at` in the
window the term opens (`apprenticed`), provided the apprentice has the skill slotted by then
(they are waited for until the window closes) and neither is already master or apprentice
of another term; otherwise the agreement comes to nothing. A term lasts `days` days. Whenever
the master finishes a piece of work in the term's skill with the apprentice at hand (at the
same place and not travelling, resting, hunting, exploring, fighting a boss, foraging or
fishing), the apprentice has that day's lesson if they have not had one and can pay `fee`:
it is a `lesson-given` like any other, naming the term as its agreement, with its tie and
deed. It teaches the recipe if a book teaches it and the apprentice could follow it, and
`apprentice-lesson-gain` points of the skill (before their learning rate and the room left),
as far as the master's work can take anyone (its tier's training ceiling) and never past the
master's own proficiency. Work the master begins with the apprentice at hand takes
`apprentice-labour` per mille less time; the station is still paid for the work's hours. The
skill is the term's and the station and recipe the master's own work's, so the arrangement
serves any trade.

A term ends, and the end is told:

| Outcome | When |
|---|---|
| `apprentice-graduated` | its days are out with at least `graduation-lessons` lessons, or the apprentice's proficiency has reached the master's |
| `apprentice-left` | the apprentice ends it (`end-apprenticeship`), no longer has the skill slotted, or dies |
| `apprentice-released` | the master ends it, no longer has the skill slotted, dies, is on another floor than the one the term was agreed on, or has no col at a day's turn; or its days are out short of lessons |

Whatever ended it, the apprentice keeps the proficiency and recipes they have, and their
goods are untouched: a term moves nothing and each lesson is paid for when it is given, so
nothing is owed either way. A graduate counts to the master (`Making.graduates`), and the
master whose graduates reach `pupils-for-name` is told as `master-of-pupils`; graduation
and that name carry the `taught-craft` deed. Both parties see their terms in
`self.making.apprenticeships`.

### Commissions in detail

A `Commission { recipe, item, materials, payment, at, window }` asks someone to make what
a recipe makes: a new thing, or one more plus on the customer's own piece (`item`).
A prosthetic, made for whoever is to wear it, and a batch that stands for days are not
commissioned.

1. **Handover.** When customer and maker are both present in the window, the
   customer's handover `Give` executes: the materials, and the piece for tempering, move
   into the maker's custody. That handover obligation becomes `Met`.
2. **Work.** The maker now has a pending `Make` obligation. It is just an obligation:
   the maker's own controller chooses to perform it with the ordinary `make` action
   bound to the commission, or not. The world never takes an action on a player's
   behalf. A heuristic maker with custody and materials can travel to a known safe
   workshop before working, then return to the original agreed meeting; neither
   handover nor return moves to that workshop.
3. **The attempt.** Success or failure, the attempt fulfils `Make` (`Met`): the maker
   did the work. Tempering is the one work that can fail. Materials are consumed either
   way and were the customer's. Payment is for an actual attempt, regardless of its
   outcome; the proposal has no success-contingent payment term.
4. **Return.** `ReturnItem` (or `Deliver`, which becomes the handing over of the made
   thing) is met when maker and customer are next co-located within the window (the
   customer usually `wait`s nearby).
5. **Payment.** Only after the work and the return are both `Met` does the customer's
   separate payment `Give` execute. Merely accepting the commission or handing over
   materials never earns payment.

At the deadline nothing of the customer's stays with the maker: finished work is handed
back and paid for as it would have been had they met, and where the work was never done,
the piece and whatever else was handed over and is still held go back. If the customer
is at the agreed meeting with the promised things and the living maker is absent when
the commission expires, the maker's work is `Broken(NoShow)`; the ready customer's
handover is `Void`, as are the return of a piece never lent and payment for work never
done. The customer can feel let down by that maker's broken word, without receiving a
broken-word deed or karma penalty of their own. Otherwise, without a handover the
dependent work and return are `Void`; undone work is `Broken(GoodsUnavailable)`, and
the customer's own missing goods or absence keep their ordinary failure judgments. If
the return does not happen, payment is `Void`.

Monetary `Pay` amounts, individual `Col` goods and the aggregate col in a bundle above `i32::MAX` are
rejected as invalid parameters before mutation, even though wallets use `u32`. Bundle validation also checks
aggregate affordability and recipient capacity.

### Lifecycle

```
Proposed ──accept──► Open ──every obligation terminal──► Closed (outcome derived)
    │                   per obligation:
    ├─refuse─► Refused     Pending ──duty done─────────────► Met
    └─no reply─► Expired   Pending ──withdraw before window─► Withdrawn
                           Pending ──deadline, duty unmet──► Broken(reason)
                           Pending ──who died / target gone─► Void
```

- `CommitmentWindowOpen` fires at `window.start`: raid formation, and waking
  participants already waiting.
- `CommitmentDeadline` fires at `window.end` and resolves every `Pending`
  obligation.
- Obligations are checked eagerly whenever a participant arrives at the
  location or wakes there during the window.
- A proposal expires at the end of its window if unanswered.
- Withdrawing is allowed before the window opens; for a two-party commitment it voids every
  other obligation too.
- When the run ends (the last floor cleared, everyone dead, or a stall), every remaining `Pending`
  obligation becomes `Void`, including duties whose windows are still in the
  future. Proposed commitments become `Expired`; open ones become `Closed`.
  Terminal duties are never transitioned again, so repeat settlement cannot
  duplicate transfers or terminal relationship effects.

A player's local list of commitment references holds at most eight. It includes active work and terminal
attendance results still referenced anywhere in the current intention. Those
results remain available through subsequent steps, so a failed raid meeting
cannot become successful merely because history was compacted. Unreferenced
terminal results can be pruned; the complete history remains world-owned.
If all eight slots remain required, a new proposal fails before mutation. Band and guild
membership and accepted guild backing hold their own reserved references
([GUILDS.md](GUILDS.md)); a marriage is a standing bond, not a commitment.

### Effects

On every terminal state, relationship rules apply from each counterparty to the one
whose obligation ended (kept, broken, withdrawn); memories are written by the rules that
carry them; and a break for not showing up or leaving early also applies the `betrayed`
drift to each counterparty. A break for want of col or goods is physical inability, not
betrayal: it applies no rule, memory or drift and no broken-word deed or karma; each
counterparty's promise reliability in the breaker falls and their routine broken count
rises. Every
terminal state is chronicled (`commitment-kept`, `-broken`, `-withdrawn`, `-void`); a break
has authored significance 900 and a kept commitment 100. Breaks feed the betrayal
storylets, so they must never be filtered out. The breaker's keep-or-drop decision is in
[agents.md §11](agents.md#11-evaluating-proposals-and-keeping-promises).

## 10. Parties and raids

A party holds its `id`, `leader`, `members` (sorted, at most 6, as in canon), `pending_members`
(accepted joiners who attach at the party's next wake), `active`, `suspended` (while its members are
in a raid), the number of `hunts` together and a `loot_cursor` for round-robin loot.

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
  A former member with an own invitation receipt still covering the current
  minute is not a fresh native invitation target. They become eligible again
  when that receipt's window ends. An old receipt cannot prove a fresh
  invitation was accepted.
- **Acting**: the party is one actor for time-consuming verbs (travel, hunt,
  explore, rest, hang-out, fight the boss). At each party wake the **leader
  decides first**, with the leader's beliefs; then members decide in ID order,
  seeing the party's next action. Members' acts apply first. A nonzero `wait`
  acknowledges the leader's group action without a separate episode; other
  actions fail with `NotAllowedHere`. Proposal delivery during a shared wait
  completes that group wait for all participants and queues leader then members
  in ID order, so every recipient can submit a reply. A member may `leave-party` if the next
  action conflicts with their obligations, exceeds their risk tolerance, or
  they've soured on the leader; after leaving, their own action can proceed. A
  party left with fewer than two members dissolves; when the leader leaves, the
  lowest-ID member leads. Leaving is chronicled (`party-left`), with the hunts the party had made
  (`hunts`) and whether the leaving ended it (`came-apart`: one or none left in the party), so a party
  left as soon as it formed can be told apart from one that hunted together and then went its ways.
- **Dungeon company**: native scouting adds the authored
  `dungeon-caution-by-companions` penalty to subjective labyrinth danger: two
  levels alone, one with one companion, none with two or more. Only perceived,
  credible members of the active party or raid count. Refused invitations,
  remote members and suspended parties supply no safety credit. A blocked
  discovery or boss-scouting goal can recruit locally through ordinary party
  invitations, repeat recruitment until actual company makes the route safe,
  and then travel and explore together. Recipients value help toward their own
  goals; useful shared scouting also gives followers a reason to stay. Own
  danger beliefs, distrust, urgent obligations and refusal rules still apply.
- **Travel perception**: companions remain visible during their shared travel
  only when active membership, location, leader episode, destination and timing
  agree. Unrelated travelers remain absent from local perception. Native and
  external controllers receive the same subjective company.
- **Joining mid-episode**: an accepted co-located invite to a party that is in
  an episode takes effect at the party's next wake; the joiner `wait`s. Dead
  members are pruned before deferred attachment. If the leader died, a living
  successor leads the attachment; if no viable party remains, pending members
  are released instead of joining a dead roster.
- **Leave-by**: each member's earliest obligation (minus travel time) is
  visible to the leader and caps the party's episode durations
  ([architecture.md §2](architecture.md#2-scheduler)).
- **Loot**: item drops round-robin by `loot_cursor`, except that someone who did most of the
  killing keeps a claim on a thing of its own (a weapon, armor, a guide) and, if the turn falls
  to another, remembers (`loot-envy`); col is split evenly, the remainder to the first
  winner. Fights are the battle engine's ([BATTLE.md §9](BATTLE.md#9-the-world-boundary)).
- **Rest**: a party in a safe town rests at the inn together; dissolving at that
  point is common and cheap.

**Recurring parties** (the same core members re-forming) are not a mechanic;
they emerge from familiarity and affinity in partner selection. worldlab
detects them (the `recurring-party` observe storylet).

### Raids

A raid holds its `id`, `boss`, `leader`, `members` (sorted, at most 48), whether it is `active`,
a `loot_cursor`, and the `prepared` plan: for each boss phase, the `boss-pattern` value and
confidence agreed at formation.

A raid organizer first uses `announce-raid(boss, at, window)` to establish an
open sign-up commitment with their own attendance obligation. Heuristic organizers
call the meeting `raid-notice-minutes` ahead (1440, a day, in the shipped pack: 720
authored, scaled by the calibration's pacing), so that word can go round and those who
hear it can get there. This validates
the boss, meeting place and future window through the same resolver for every
controller. A second open meeting for the same organizer is rejected. The boss and
organizer keys identify that organizer's current call; they are not a permanent
call ID. A later direct notice from that same organizer revises an earlier direct
notice at its current conveyed confidence. Relayed or otherwise conflicting
time and location claims still use the normal belief conflict rules.
The organizer observes `raid-meeting` and `raid-meeting-location` facts, both keyed
by boss and organizer. Concurrent organizers keep separate appointments even when
they gather at the same place. A signup requires sufficiently confident time and
location facts for the same organizer, an available conversation channel, and a
held route arriving before the start. Equally early calls prefer the lower location
ID, then the lower organizer ID. These facts are then
spread by ordinary explicit messages or information exchange, and
players join by proposing to the organizer, which creates obligations in one
`Raid sign-up` commitment. Heuristic organizers with their own live announcement
tell their held meeting time and location facts, the boss location when known,
the shortest held routes into the venue, and sufficiently confident held news
that preceding bosses fell, to local players not in a raid who meet the call's level
ask (or are friends), then to friends in their own band or guild who are elsewhere and
not known dead, each list in ascending ID.
Unknown, uncertain and later clears supply no progress news. Each ordinary Tell
preserves the listener's trust and confidence rules; hearing a call does not compel
signup. Planned acts and inbox replies retain priority within the shared turn budget.
This recruitment does not depend on tavern gossip. When its window opens at the meeting place
(Tolbana, by convention rather than rule) and the grace period passes, the members present
and not busy with other work become a **raid** if at least the boss's `raid-min-size` (3 for Illfang) are there,
led by the organizer (or, if absent, the present member with the highest summed respect from the
rest, ties to lowest ID). Members' parties are suspended (not dissolved) while they are in the raid.
The plan is fixed as it forms: members tell each other their `boss-pattern` beliefs, then for each
phase the belief held most surely among those present is chosen
([Floor 1, the boss attempt](floors/01-town-of-beginnings.md#the-boss-attempt)). The raid then acts as one
group, exactly like a party with up to 48 members: the leader decides travel to
the boss room and `fight-boss`, members can only leave. Having mustered is an
obligation: while the leader's next move takes the raid toward its boss room, a
member weighs leaving against `obligation-base` on top of their own wish to see the
boss dead; a raid that waits or goes elsewhere holds nobody. The raid dissolves after
the attempt, or when fewer than `raid-min-size` members remain. Who showed up, who didn't, and
who died are all chronicled. The attempt itself is the battle engine's
([BATTLE.md §9](BATTLE.md#bosses)).

An agent already signed up reuses that meeting rather than creating a competing
one. A trusted known meeting suppresses a new announcement when the agent has
a conversation channel to its organizer and a subjective route that reaches
the meeting before its start. Formation evaluates final-grace attendance before
the deadline can assign no-show penalties, including equal-time events.

After a muster, native members weigh the raid's boss objective through preparation as
well as a known route or the fight itself. An advertised rest at a safe, affordable inn
carries that objective when the leader is visibly tending a dressed wound or recovering
from nerve strain, the rest fits the verb's authored duration and the episode bound, and
the member meets the boss's level ask and does not believe it already defeated. It is
expected preparation, not route knowledge or a promise that a hidden injury will heal;
its value is the accepted commitment's weight plus the member's own clear-boss
priority, so stronger private work can still win, and treatment, shaken nerve, danger,
held relationships and other deadlines keep their departure choices. Ordinary parties
gain no raid objective this way.

## 11. Deeds, luck, companies and crime

These are beliefs and commitments like the rest, specialised in their own documents:

- **Deeds and luck** ([RENOWN.md](RENOWN.md) §2, §3.3). `deed(person, kind)` is taught
  to an event's direct witnesses and then told like any belief; a person's account of
  their own deeds is held at brag confidence and a Registry board at board confidence,
  so direct evidence stays stronger than a delayed posted account. `luck(person)` is an
  opinion inferred from witnessed outcomes. Neither ever contains karma, the recovery
  ceiling or a chance lean; only resolvers and the omniscient report read those.
- **Bands and guilds** ([GUILDS.md](GUILDS.md)). Membership is an open commitment with
  a reserved reference. Pooled claims are learned only by consultation, and `plot` is an
  ordinary typed fact. Standing and private backing are projected only to their owners;
  offices, standards and Registry entries are visible terms.
- **Crime** ([RENOWN.md](RENOWN.md) §4). A theft is private ledger truth: its witnesses
  learn their own observed lower bound as a deed, and telling it creates ordinary told
  provenance. `player-attacked` and `player-killed` keep witness provenance and have no
  public truth. Paid silence withholds a named claim from gossip. A visible mark is
  perception, never an inferred belief. No controller receives hidden karma, the crime
  ledger or another person's beliefs.
