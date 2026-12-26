# Knowledge and social systems

What people believe (how it is acquired, spreads, decays and misleads) and what people
owe each other (relationships, commitments, parties, raids).

Code: `crates/sim/src/social.rs` (beliefs, proposals, commitments, parties, raids, tavern
sessions), `relationships.rs` (who knows an event), `people.rs` (what is known of people
one knows), `topics.rs` (topic ranking), `map.rs` (the map), `life/larder.rs` (share policy,
slips), `life/songs.rs`. Content: `content/rules/world/{facts,social,bar,tuning}.kdl` and
the `facts-*.kdl` companions.

Built on these: deeds, fame and crime in [RENOWN.md](RENOWN.md); bands and guilds in
[GUILDS.md](GUILDS.md); courtship and marriage in [RELATIONSHIPS.md](RELATIONSHIPS.md); stress,
loss and confiding in [STRESS.md](STRESS.md) §3. How an agent decides on a belief or proposal is
in [agents.md](agents.md).

## 1. Truth and belief

The world holds the truth; each player holds beliefs. `World::truth(&FactKey) -> Option<i32>`
may be called only by resolvers, perception and observation code; a player's view has no path to
it. Planning, selectors and considerations read beliefs. When they disagree, observation
corrects the belief, and an inaccurate immediate source loses information reliability without
being judged dishonest. Opinions (`reputation`, `deed`, `luck`) have `truth "none"` and can only
be outweighed.

### What is a belief and what is not

A belief is kept for what can be wrong and matters when it is: bounded, decaying, possibly
told false. Three things a person knows are **not** beliefs:

- **The map** (`Player.map`): places stood in and ways seen from an end, found or walked.
  Never evicted; nothing said changes it. A place or way only heard of is a
  `location-exists` or `route` belief and leaves the belief list the moment the person
  stands there or sees it (`map_answers`): whoever told it false answers for it (§3), and
  nothing told of what the map shows is kept. A way seen barred (a field boss in it, a gate
  not yet opened) stays barred on the map and is not walked; if it opens in their absence
  they learn it as a `route` belief from whoever saw it open. A way that has opened stays open.
- **What is known of the people one knows** (on the relationship, §7): where each was last
  seen and when, that they are dead, what they do. Of a stranger nothing is kept.
- **Prices on the board.** Whoever stands at a shop reads what it charges from the view; only
  someone with a use for the thing carries a price away as a `vendor-price` belief (§2).

`zone-danger` truth: 0 for a safe location or one without an encounter table; otherwise the
worst a tenth of its meetings bring: each active group's danger as a fight reckons it (the
monster's level, plus one for each of the pack beyond `encounter-group-danger-after`, up to
`encounter-group-danger-cap`), taken from the worst down until the groups reached make up a
tenth of the table's weight (zero-count groups and retired definitions excluded). Observation
teaches only the current location's danger.

**What perception teaches** (`observe_facts`: at spawn, each daily review and the end of a
travel, hunt or explore episode). Onto the map: the place and the ways out in plain sight. Onto
each known person's relationship: that they were seen here and now, and at the Monument of Life
that the dead are dead. As beliefs at confidence 1000: `zone-danger`, `zone-material` (after
hunting or exploring), `quest-available`, `vendor-price` of what they have a use for,
`boss-fallen` for a fall they see (in a safe place, also every fall below a floor the hub's open
gates lead to), the tavern's standing and guild, and their own `player-skill`.
Hidden routes are found only by exploring ([agents.md §3](agents.md#3-skills-three-slots)).

### Who learns of an event

Participants, people an event merely names, its witnesses, people later told of it and the
omniscient reader are distinct. `relationships.rs` decides who knows a recorded event
(`event_known`) and who may be taught a deed from it (`event_witness_allowed`). By default an
event is known to the people it names and its deeds go to their authored witnesses. Private
kinds are narrower: a change of one's own preference or support availability, a deliberate lie
and a forgiveness are known only to whoever made them; a theft to the thief and its witnesses; a
date to the couple and whoever holds an allegation from seeing it; an affair's discovery only to
the learner; an accusation, denial or confession only to the two speaking, not the absent lover
it names; intimacy, a fidelity breach and an interrupted episode teach no deed beyond those who
know them. A deed's audience therefore cannot make a private event public.

## 2. The fact schema

Fact kinds are declared in content (`facts.kdl`, the `facts-*.kdl`, and rule files beside the
systems that use them; the set is `grep '^fact "' content/rules/world` and `FactName` in
`crates/content/src/runtime.rs`). A `FactKey` is the kind and two `u32` arguments; the value is an
`i32` the kind defines. A `fact` block gives `args`, `value`, `truth` (`"none"` for an opinion),
`secrecy` and `news` (permille), `floor` (below this confidence the belief is dropped), `cap`
(most beliefs of the kind one player holds), `decay-per-day`, `price` (col), `lie-allowed`
(whether a Tell may assert a value other than the one held) and `track` (log propagation); the
per-kind numbers live there. Adding a kind is a content change plus, if it has truth, one arm in
`World::truth`. Store sizes are in [architecture.md](architecture.md).

Notes on the core kinds (`facts.kdl`):

- `location-exists` is tracked for hidden places only. `route` is true only once the way has
  opened. `zone-danger` is the characteristic level (§1). `market-price` has the rolling mean of
  recent player trades as truth, and nothing teaches it yet.
- `boss-pattern` (per phase) and `boss-fallen` are tracked; only a fall is ever held, never
  "still stands". `raid-meeting` and `raid-meeting-location` are keyed by boss and organizer, and
  their truth is that organizer's open sign-up (§10).
- `boss-turned-back` has no truth: whoever lives through a retreat from a boss learns the highest
  level in that company, keeping a higher one already held, and holds the boss to ask one level
  more than that while the belief stays at `assumption-confidence` ([agents.md §6](agents.md#6-methods-htn-lite)).
- `reputation`, `deed` and `luck` are opinions with no truth (§8, [RENOWN.md](RENOWN.md)).
- `monster-technique` (how a kind fights) has the lowest news value: at a higher one it crowded
  raid meetings out of memory. `ingredient-harm` is learned by being made ill or told.

Other systems declare theirs beside their rules (`bounty`, `player-attacked`, `player-killed`,
`plot`, `guild-deed`, `guild-attacked`, `trap-set`, `hidden-room`, `signature-dish`, `home-dish`,
`zone-venom`, `vista`, `moment-place`, the home, materials and water facts). `boss-pattern`,
`boss-strength`, `boss-turned-back` and the raid kinds disallow lies so a lie cannot poison a raid.

- `vendor-price` is carried from a shop only by someone with a use for the thing (`World::price_is_kept`):
  a kind they carry (not what they wear or wield), one a recipe they know is made from, or one a
  method for a goal of theirs buys at a shop (arms and armor only if better than their own).
  Bulk has one price to a stock and a town (`stock-price`), kept by whoever traded it there.
- `reputation` aspect 0 is written by the engine (the holder's trust in the subject, after a
  rule that writes a memory, §7); aspects 1 to 3 are unused.

## 3. Beliefs

A `Belief` holds a key, `value`, `confidence` (permille), `source`, `hops` from an observation
(0 = observed), the time `learned` (received), a `contested` flag and bounded `evidence`. The
source is `Observed`, `Told(player)`, `Book(item)` or `Registry(town)`; the protocol shows a
book as `Guide { author, item }`.

`EvidenceStatus` keeps the original observer or asserter, the observation time, the last five
delivery receipts, up to four supporting roots and a repetition count. The auditor's `origin`
is for analysis and never projected. How a `monster-technique` belief enters and leaves a fight
is in [BATTLE.md §9](BATTLE.md#9-the-world-boundary).

A belief also remembers the chronicle event that taught it (`learned_event`), which like `origin`
is the simulation's bookkeeping and never reaches a controller. For a `track` kind it is the
`fact-learned` event that recorded the first delivery of the value held. For any other kind it is the
first event the delivery was given: the talk a Tell was part of, the tavern session, the reading,
the deed witnessed. Plain perception records no event and leaves it empty. Hearing or seeing
again the value already held leaves the first learning standing; a delivery that loses to what
is held changes nothing here, even when the doubt is recorded. A sale, a guild order, a quest's
teaching give their deliveries no event (nor does the earlier pooled muster, `pooled-muster-briefing 1`), so an untracked belief that
came by one of them names none. What a guide's page holds is its author's belief without it.
[STORY.md §3.2](STORY.md#32-cause-is-a-recorded-relation) says what cites it.

- **Delivery is idempotent:** a same-value delivery matching one of the last five receipts changes nothing.
- **Copies are not corroboration:** a delivery whose root the holder knows, or that arrives once
  five roots are held, is a repetition and confidence becomes the stronger of the two. A copied
  claim whose origin the holder cannot see can still mislead them.
- **Receipt is not observation:** only a direct re-observation refreshes the observation time.
- A Tell with `cite_source=false` withholds origin, observation time and support; copies and sales keep this.

Beliefs are sorted by key and capped at `belief-limit` (`tuning.kdl`; the belief-capacity
stat adds `belief-capacity-step` per point up to `MAX_BELIEFS` in `crates/sim/src/state.rs`)
and by each kind's `cap`. Nerve can lower memory capacity for a while: a retrieval share scales
the projected confidence and what a teller conveys without discarding anything.

**Eviction.** A belief is *pinned* (never a victim) when the current intention's assumptions
name it or, for a kind whose first argument is a player, that player is a friend. For a new key
at capacity the held set plus the incoming candidate is ranked before allocation: a kind over
its cap loses the lowest `(confidence, learned, key)`; a store over its total cap loses the
lowest `(confidence x news x freshness, learned, key)`, freshness being
`1000 / (days since observed + 1)` and a deed using its own news. The victim may be the incoming
candidate. At each daily review every belief loses its kind's `decay-per-day`; below `floor` it
is removed unless pinned.

### Acquiring beliefs

| Route | Confidence | Source |
|---|---|---|
| Direct observation (resolver `learns`, perception) | 1000 | `Observed`, hops 0 |
| Told by a player (message, sale, Tell) | `sender_conf x sender_retrieval x trust_factor x hop-decay` | `Told(sender)`, hops + 1 |
| Read in a guide | `confidence-tell` | `Book(item)`, hops + 1 |
| Read on a Registry board | `board-confidence` ([RENOWN.md](RENOWN.md) §2.5) | `Registry(town)`, hops 1 |

`trust_factor` maps the listener's integrity trust plus information reliability in the sender
(§7), clamped to -1000..1000, through the `trust-factor` curve (0 maps to 500). With no edge it
uses the standing of the name the listener holds of the sender from deeds
([RENOWN.md](RENOWN.md) §2.2) when that name has weight, else `confidence-tell`. A teller's
account of their own deeds is capped at `brag-confidence`. A belief below its kind's floor is
not stored.

### Merging

When a belief arrives for a key already held:

- **Same value**: noisy-OR, `c = c_old + (1000 - c_old) x c_new / 1000`, unless a repetition
  (stronger of the two; also for `monster-technique` re-read after a fight). Provenance ranks
  Observed, Registry, Book, Told, then fewer hops, then ascending source ID. An equal or weaker
  source keeps the existing provenance and receipt time; equal direct observations refresh
  freshness. A fully confident identical claim creates no duplicate propagation or history.
- **Different value, incoming is an observation**: replace and flag the contradiction. If the
  replaced belief was a one-hop tell, the correction records `misinformed`, applies
  `misinformed-me` and lowers the teller's information reliability by conveyed confidence /
  `misinformation-trust-divisor`: accuracy evidence only, no intent, betrayal drift or
  integrity penalty.
- **Different value, hearsay, retained observation at least as recent**: keep it, mark it contested.
- **Different raid meeting time or location, a direct notice from its owner**: a one-hop tell
  from the organizer named in the key replaces the held observation or one-hop tell from them,
  at the incoming trust-adjusted confidence; equal-minute receipts follow causal delivery order.
- **Different value otherwise**: the higher confidence wins (ties keep the held belief), loses
  the loser's confidence divided by `conflicting-evidence-divisor`, and is flagged contested.

Observed corrections are committed before relationship and accuracy feedback, with the
original teller and confidence captured first, so feedback cannot re-correct a
still-uncommitted reputation belief.

A contradiction alone cannot distinguish deception from an honest mistake, so intentional
blame needs warrant: a speaker who admits deliberately fabricating a told claim
(`admit-fabrication`) triggers `admitted-fabrication`, lowering the listener's integrity trust;
the engine does not inspect intent or assert the confession is true. The chronicle records the
difference (`lie`, `misinformed`, `fabrication-admitted`) and measures harm from wrong beliefs
(`wrong-belief-use`, `misinformation-harm`, `misinformation-attribution-unknown`) for worldlab
metrics only. A `wrong-belief-use` cites the event its belief was learned at (§3), so the harm can
be followed back to the telling.

Which beliefs a turn rested on is read from the view the turn was chosen over and the action it
takes (`a2_agent::belief_uses_view`), for a native decision and an external controller's turn
alike: at most four, the `route` belief a journey used where it is shorter than the way in sight,
and the `zone-danger` the held plan weighed for the place a journey, hunt or exploration goes to,
when that action is what the plan does next. A turn that does anything else rests on none.

### Incidents

A deed belief is a count: how often its holder takes someone to have done a kind of thing. An
**incident** is one act: who is said to have done it, to whom, on what day and where, and how its
holder came by it. A person keeps incidents in a store of their own beside their beliefs.

| Field | Meaning |
|---|---|
| `kind` | an `incident` kind of the world pack ([content-cardinal.md](content-cardinal.md)) |
| `doer`, `target` | who is said to have done it, and to whom if to anyone |
| `day`, `place` | when and where it is said to have happened; the place may be unknown |
| `source` | `took-part`, `saw`, `told` by a person, `read` in an item, or read on a town's `board` |
| `evidence` | the `EvidenceStatus` a belief carries: root, deliveries, supporting roots, repetitions |
| `confidence`, `hops`, `learned` | as on a belief |
| `status` | `held`, `contested` or `withdrawn` |

Beside each, and never shown to a controller, the simulation keeps the chronicle event at which
the holder came by it; for someone who took part or saw, that is the act's own event.

**An incident is a claim, not the act.** Its holder cannot tell a true one from a false one, and
nothing a person holds says the doer did it: the observer's chronicle is the only place an act is a
fact.

**Who gets one.** An incident kind is named on the chronicle kinds that record such an act
(`incident "<kind>" doer="<role>" target="<role>"`). When such an event is recorded, the people who
are taught its deed (§[who learns of an event](#who-learns-of-an-event), by the deed's witness
policy and the same visibility gates) and the people who are given a relationship memory of it are
given the incident, and nobody else is: an unnoticed theft is held by the thief alone, a noticed
one also by each who noticed. Whoever knows a stolen piece on its carrier holds the carrier the
doer, with no target; that is how a false incident arises without anyone lying. The doer and the
person it was done to took part and everyone else saw. Of an act done to several (a promise kept
to a party), each of them holds what was done to themselves, and an onlooker holds it as done to
the first of them. A promise that could not be paid for is no broken word and leaves no incident,
as it leaves no deed. Each witness is the root of their own incident. Storing an incident writes
no event and teaches no deed; the two come from one event to the same people and travel apart.

The shipped kinds and the events that record them:

| Kind | Recorded by | Deed it is an instance of |
|---|---|---|
| `stole` | `stole`, `robbed` (thief, victim); `caught-stealing` when a piece is known on its carrier (no target) | `thief` |
| `broke-word`, `kept-word` | `commitment-broken`, `commitment-kept` (the one bound, the other parties) | `broken-word`, `kept-word` |
| `abandoned`, `saved` | `abandoned`, `saved` | `abandoned-companions`, `saved-life` |
| `treated` | `treated` (medic, patient) | `mended-wounds` |
| `attacked`, `killed` | `attacked-player`, `killed-player` | `attacked-player`, `killed-player` |
| `misled` | `misinformed` (the teller, the one who saw otherwise) | none |
| `falsely-accused` | `posting-fell` (each accuser, the accused) | `false-accuser` |
| `refused-help` | `commitment-refused`, for a commission or an escort only | `refused-help` |

A group role may stand as the doer where the target is one required person: each of the group is
then a doer of an incident of their own.

**One incident.** Two records with the same kind, doer, target and day are one. A second arrival
merges as a belief's does: an arrival that goes back to a root not heard from before supports it
(confidence rises as two independent sources' does, and the root takes one of four support slots);
the same delivery again changes nothing; the same root by another mouth counts as a repetition and
makes nobody surer. Whoever stood nearer the act is the one the holder has it from (`took-part`
before `saw` before `told`, `read`, `board`), and the first learning stands otherwise. A status is
kept through later arrivals.

**Bounds.** A person keeps at most `incident-limit` (`tuning`), and a kind may carry a `cap` of its
own so that the commonest acts cannot fill the store (`kept-word` 12; `broke-word` 16, most of which
are onlookers' copies of other people's letdowns). Room is made before an arrival is
put in. The first to go is the lowest of confidence times the kind's `weight` times freshness
(`floor(1000 / (days since it happened + 1))`), then the oldest learned, then the lowest (kind, doer,
target, day); incidents whose target is the holder or a friend of the holder go only when nothing
else is left. The arrival itself may be the one that goes. `incident-limit 0` keeps none for anyone
and is the switch that turns incidents off: nothing else in a run differs.

**Telling.** `Tell` carries incidents beside facts (`incidents`, each an `IncidentRef` of kind, doer,
target and day, with an optional `doer`). The teller must hold the incident and still take it to be
so: one they do not hold, or hold `withdrawn`, is `invalid-params`. The hearer stores it as `told` by
that person and one hop further, with the teller's root as its root and the teller's delivery as its
receipt, and is as sure of it as of a fact from the same mouth: the one reckoning
(`World::told_confidence`: what the teller can call to mind, at the hearer's trust in them or the
name they hold for a stranger, times `hop-decay`) serves both, and an act of the teller's own that
adds to a name is capped at `brag-confidence` as a boasted deed is. Telling takes nothing from the
teller, teaches no deed, and breaks a silence bought about the incident's deed.

Naming a `doer` other than the one held is a **lie**. It is open only for a kind marked
`lie-allowed` (`stole`, `attacked`, `killed`: the acts a person can be accused of at a Registry;
anything else is `lie-not-allowed`), and only of a person who exists and is not the one it was done
to. The hearer holds the false act with the liar as its only root and nothing of the true one; the
liar still holds the truth and not their invention. Each false doer writes a `lie` event the liar
alone knows of, the `conversation` cites it, and a Tell's false facts and false doers together may
not exceed eight. The native agent never names another doer.

**Tavern talk.** In a tavern conversation each side also passes up to `gossip-incidents` (`tuning`, 1
as shipped) of the incidents they hold and still take to be so, after the facts have gone both ways.
What each can say is frozen before anyone talks, as facts are, so nothing heard in a session is
passed on in it. The order is the topic rule's (§4): an incident is news of the deed it is an
instance of (a kind with no deed is as eagerly told as any deed), its age is counted from the day it
is said to have happened, and it matters to the speaker as its doer or the person it was done to
does; ties go to the lower key. Whatever would withhold the deed withholds the incident: a
**Secretive** speaker says none, a **Guarded** one says them as long as deeds are below the secrecy
cutoff, and a speaker paid for silence about the doer's deed keeps the incident quiet too.
`gossip-incidents 0` keeps incidents out of tavern talk and changes nothing else (the switch),
and `withhold-gossip 1` stops them with the facts.

**Learning by word is recorded.** When word of an incident leaves its hearer holding one they did
not hold, or supports one they held with a root they had not heard from, the chronicle gains
`incident-learned`: the holder, the teller, the doer and target *as said*, the kind and the hops,
citing the conversation that carried it. It is to incidents what `fact-learned` is to tracked
facts, its edges read as `learned`, and it becomes the event the holder learned the incident at.
Nothing is written for the same word again, for an arrival that found no room, or for word of
something the holder took part in or saw: the act's own event is that record. Only the holder knows
the event (`event_known`): the teller cannot see whether they were believed, and the people it is
about are named in it without having been there. Its sentence says who came to hold it and on whose
word and never that the doer did the thing; Cardinal refuses a sentence for it that leaves the
holder or the teller unsaid or pending (`ChronicleName::claim_speakers`).

**Correction.** A holder who took part in or saw an act and holds, on someone's word, the same act
laid to another doer knows the word is false. "The same act" is the same kind, day and person it was
done to, for a kind that is `lie-allowed` and an act done to someone: the acts a doer can be falsely
named for, and no others (two kindnesses to one person on one day are two acts). It does not matter
which came first, the sight or the word. The told incident becomes `withdrawn`, and whoever told it
at first hand (`told`, one hop) is blamed exactly as for a told fact seen to be wrong: a
`misinformed` event naming the deed of the person falsely named, the `misinformed-me` memory, a
`misled` incident, and less reliance on the teller by the confidence the false word had. Someone
who only passed it on is disbelieved and not blamed, and hearing the same lie again blames nobody
again.

A **posting overturned** (`answer-posting`) marks as `withdrawn`, for everyone standing in the town,
the incidents they have on an accuser's word (the accuser is their root) of the accused doing the
deed that accuser charged; what they saw for themselves stands, and people elsewhere go on holding
it. A teller who **admits a fabrication** (`admit-fabrication`, naming the deed of the person they
charged) does the same for the listener; the act is accepted when the listener has from that
speaker either the fact or such an incident. A withdrawn incident is kept, is never passed on, and
counts for nothing. The overturning or the admission is its record: no `incident-learned` is written.

`posting-fell` names its accusers (a group role), and everyone taught the `false-accuser` deed
there holds a `falsely-accused` incident of each accuser, done to the accused. The accusers are
named in the event without being told of it: it is known to the accused and the answerer.

Writing incidents in guides and on boards is not built yet (`a2_model::incident::IncidentStore`, `World::hold_incident`).

### Impressions

An **impression** is what a person's own incidents of someone add up to: a reading of that person
which the holder alone holds. It is defined in the world pack (`rules/world/impressions.kdl`;
grammar in [content-cardinal.md](content-cardinal.md)) as counts over the holder's incidents of
one person, and read by one pure function, `a2_model::impression::Reading::read`, from (the pack's
impressions, one person's incidents, who they are and whom they count a friend, the day, the
bound). Nothing else is read. A person who was not there and was never told holds nothing on
account of an act, and two people who came by different parts of the same events hold different
impressions of the same person.

- **Counting.** A count takes the holder's incidents of the subject that are of its kinds, done
  to whom it says (`self`, `friend`, anyone), come by in a way it admits, sure enough, and no
  older than its window. Each incident is one however often it was told. `roots N` asks besides
  that the counted incidents go back to N different people (an incident's first root and every
  root that supports it): the same tale by many mouths is one piece of evidence. A withdrawn
  incident counts for nothing. Two acts of one kind by one person to the same person on one day
  are one incident, so an impression that asks for two asks for two days.
- **Then, requires, unless.** `then` counts incidents the holder came by after the earliest the
  first count counted; `requires` asks that the holder hold another impression of the same person
  (one step); `unless` stops the impression when its own count is met. It is a count over what
  is held: never having heard of a thing does not meet it.
- **Held, not worked out at each decision.** `Player.impressions` keeps the result, ascending by
  subject and impression, each with up to four of the incidents it rests on (their keys, not
  copies): the newest its clauses counted, at least one from each clause. The world reads a
  person's incidents again whenever one is taken in, made surer, let go or withdrawn
  (`World::hold_incident` and the two corrections), when the person makes a friend, and for
  everyone as each day starts, which is when an act ages out of a window.
  `World::validate_invariants` requires the kept impressions to equal a fresh reading, so a
  save that disagrees is refused. `impression-limit` (16) bounds them; past it the impressions
  whose newest support is oldest go first. `impression-limit 0` holds none and is the switch.
- **Recognition does not act.** Holding an impression sets no trust, affinity, goal or
  membership and writes no event. It is read at three places and nowhere else
  ([agents.md](agents.md) §10): a term in the answer to a proposal from its subject, a term in
  the holder's willingness to depend on its subject, and an offer that asks for it.
- **Seen by its holder only.** `self.impressions` in the observation and `SelfView.impressions`
  in the borrowed view ([protocol.md](protocol.md)). Another person's impressions are in nobody
  else's view (`blindness_tests`).

Shipped: `let-me-down` (two first-hand failures toward the holder within a fortnight, unless two
promises kept since), `stood-by-me` (two first-hand acts of saving, keeping word with or tending
the holder), `ill-spoken-of` (two told incidents of harm from two different roots), and
`borne-out` (holding `ill-spoken-of`, then a first-hand incident of harm).

### Other minds: what is presumed and how each has answered

Two small stores sit on each relationship and are seen through `RelationshipStatus` by every
controller ([protocol.md](protocol.md)). They are written always. What is presumed is read
for what to say and sell ([below](#what-is-presumed-is-used-for)); the answers weigh on whom a person asks
(the expected answer, [agents.md §10](agents.md#10-social-policy-opportunistic-acts)).

- **Presumed.** A ring of at most `presumed-limit` (4; 0 presumes nothing) entries per
  relationship: a fact with the value the holder last knew the other to have it, or an act by its
  identity (kind, doer, target, day), and when. It is written only when the holder told them
  (a `Tell`, a tavern conversation, a kept sale of a fact, a bar rumour or word at the counter);
  they told the holder; both were direct witnesses of the same event and the other was among the
  holder's attended people there; or both were present at the earlier pooled muster
(`pooled-muster-briefing 1`; a briefing by `Tell` is a telling). The same
  thing again replaces its entry; over the limit the oldest goes, ties by key. Of what was said
  and what was heard in the same minute, what the other said stands. Nothing is kept of a person
  the holder has no relationship with, and no rule corrects a presumption except what the holder
  later sees or hears. Witnessing writes acts only, so it needs an incident kind for the event
  and is off with `incident-limit 0`.
- **Answers.** Per relationship and per class of proposal, saturating counts of accepted,
  refused and left unanswered, as the proposer saw them: counted when the recipient replies, or
  when the window closes on a proposal nobody answered, and for a proposer who is alive and has
  a relationship with the recipient. A reply to a proposer who is gone counts for nothing. The
  class is `Proposal::class()`: commercial (exchange, commission, pay, bribe, guild backing),
  practical (meet, escort, loan, raid sign-up, tenancy, meal), social (friend, membership, party
  invitation, the romantic proposals, reconcile, outing, spar, duel, guild pact and merger),
  information (lesson, apprenticeship) and command (guild attack order, guild order). Counts do not
  decay: what a person is expected to answer is the whole of what they have answered in the class.

#### What is presumed is used for

A person leaves out what they take the listener to hold already, and passes over a buyer or friend
they take to hold it, reading only their own `presumed` entry for that person:

- **Conversation and tavern talk.** In a tavern conversation, in a `share-useful-discovery` and in a
  guide's `Tell` to a friend, the facts a speaker takes the listener to hold at the value they hold
  them at are dropped before the `gossip-facts` are counted, so the next fact takes the place. The
  same is done for the acts told at a table (`gossip-incidents`) and for what a bartender passes to
  a drinker.
- **Selling a fact.** A seller does not propose a sale to a buyer they take to hold that fact at that
  value, whether or not the buyer was truly told. A fact held at another value than the one last
  said is sold again. A route sold whole is skipped only for a buyer taken to hold all of it.
- **`warn-a-friend`.** The incidents each friend is taken to hold are left out of what that friend is
  told, and a friend taken to hold all of them is not offered the warning.

The presumption is the holder's and may be wrong in every ordinary way: a listener who forgot,
disbelieved or was corrected is still passed over until the holder sees or hears otherwise, and
nothing consults the listener's real beliefs. With `presumed-limit` 0 each of these is the decision
made without the store. Left out is not told: what a listener is taken to hold is not repeated, so
it is not corroborated by the repeat either.

## 4. Gossip

Tavern gossip passes `gossip-facts` facts each way per conversation, and friends make
unsolicited share-a-discovery offers (`share-useful-discovery`). Zero disables both: `hang-out`
still schedules episodes and applies each conversation's relationship effect, but no facts move
(`worldlab ablate --only gossip`). A successful Tell applies `conversation` once to each
participant however many facts it carried; one with an invalid assertion adds no contact.

Each safe town has a tavern with fixed **sessions** (`tavern-session` in the floor's
`world.kdl`; the first floor's are 12:00-13:00, 19:00-21:00, 21:00-23:00). `hang-out`'s episode
ends with the chosen session; arriving mid-session counts. At session end the attendees are
resolved together (`World::gossip`), then woken in ascending `PlayerId`: no pairwise races.

### Session resolution

Before anyone talks, a drunk may let a secret slip (`slips`) and the tavern sings its songs: each
song of the town ([RENOWN.md](RENOWN.md) §2.3) is heard by everyone but its subject, its deed
held at `song-confidence` (`bar.kdl`) and told by the song's maker with the song as known origin
(so hearing it again is a repetition); a song that was news is chronicled (`song-sung`).

1. **Pairing.** Each attendee wants `k` conversations from its `tavern_talk` policy (1-4, from
   sociability); each pairing uses a slot on both sides. Initiators go in keyed
   Gossip-stream draw order, then ascending ID. Each picks partners by `familiarity + affinity + jitter`
   (Gossip stream, span `gossip_partner_jitter_span` in `calibration.rs`) among those with
   capacity not yet paired; ties go to the lower ID. Facts and stakes are frozen first.
2. **Topics.** A speaker can say their beliefs plus what their map shows, less claims they were
   paid to keep quiet ([RENOWN.md](RENOWN.md) §4.4). Each side offers up to `gossip-facts` by
   `news(kind) x inverse-age x (1000 + worth(price) + stake(relevance))`, floor-rounded at each
   stage (`topics.rs`). Inverse age is `floor(1000 / (age_in_days + 1))` from the observation
   time when there is one; a deed uses its own news. Relevance is the speaker's familiarity or
   retained memory magnitude for player-typed subjects, or 1000 for an exact current intention
   assumption; no listener mind is read. The share-a-discovery offer uses this ordering.
3. **Share policy** filters held beliefs for every controller (`withheld`): **Open** allows any;
   **Guarded** withholds secrecy at or above `guarded_sharing_secrecy` (calibration) even from
   friends; **Secretive** allows only `reputation`, and of people says only who has died.
   Accepted facts keep their held values, misinformation included; the resolver never invents
   false values. Lying needs an explicit `Tell` with a supplied value for a `lie-allowed` kind;
   the heuristic agent never fabricates.
4. **Reception** follows the merge rules (§3). Each conversation applies `conversation` both ways.

### Bartenders hear things

A drink at a bar ([agents.md](agents.md#taverns)) is a word with the bartender (`conversation`
and news of people, once a day per pair). A regular (`regular-familiarity`) may let slip one
belief their share policy keeps (`confide-drunk` or `confide-sober` per mille a drink; `fare`
stream), told to the keeper as any telling and chronicled (`heard-at-the-bar`). With each drink
the bartender tells `bar-talk` of what they hold: the first in topic order their share policy
allows that they did not hear from that drinker and do not sell (§5). Zero `gossip-facts` turns
this off.

### News of people

Whatever `gossip-facts` is, when two people talk (a pairing, a successful Tell, becoming
friends) they pass each other what they know of people, onto the relationship and never into
the belief list (`World::exchange_news`): each says what they do (the other's record takes
their career, and that they were seen here and now when together); of anyone both know, the
hearer takes a death, a later sighting, and a trade if they hold none (hearsay only fills a
blank); nothing about someone the hearer has no relationship with is kept; a **Secretive**
speaker says only who has died. Each speaks from what they held before the other spoke. There
is no confidence and no lying: a sighting carries its time and a death cannot be untrue. A Tell that asserts nothing is an **introduction**
(the `own-occupation` step of a method): `conversation` applies and what they know of people passes.

### Propagation tracking

Kinds with `track` emit a propagation record `(time, learner, key, value, confidence, source,
hops)` and a `fact-learned` event whenever a player acquires them (a new belief, or a change of
value, confidence, source, hops or contested flag); `worldlab fact` draws who knew what, from
whom and when, including the branch that started from a lie.

## 5. Information as goods

A good is `Col { amount }`, `Items { kind, qty }`, `Item { item }` or `Fact { fact }`; a
`Bundle` is a list of goods; `Exchange { give, want, at, window }` carries bundles. A buyer sees
*which* fact is offered (the key) but not its value until the trade settles; it then enters
their beliefs as a Tell from the seller (§3). Heuristic agents value a fact they would receive
at its `price` times how little they already believe it, and one they give at its `price` times
their greed. Goods move only when both are at the meeting place within the window, so a remote
sale yields a meeting or a debt (a `Pay` commitment); an explicit Tell needs no meeting (§7).

**Boss routes.** Someone who holds the room of the boss they believe still stands and a complete
route to it (at most sixteen claims) may offer the set to a nearby trusted frontliner
(`route-holder-offers-boss-navigation`). Receiving the claims does not chart the buyer's map.

### The rumour market

A bar's keeper posts at most `rumour-lines` rumours (`post-rumours`, `bar.kdl`): facts they hold
(a belief at `assumption-confidence` or more, or their map) of kinds that have a price, that
nobody paid them to keep quiet, each at a price they set and named only by key. Anyone at the bar
may buy one (`buy-rumour`): the price passes to the keeper on the spot (counting to their week's
knowledge sales), the buyer is told it as any telling (`Told(keeper)`), and the sale is
chronicled (`rumour-sold`). News reaches the bar by the ordinary paid exchange (the `fact-buyers`
selector asks a serving bartender first; `rumour-resale` weights what a keeper would receive).

A paid `fact-sold` or `guide-sold` event records the whole incoming bundle's col payment in
`value` even when one exchange holds several facts or guides, so revenue aggregation must
deduplicate by commitment and seller rather than sum.

### Guidebooks

A guide is a unique item carrying up to 16 facts. `write-guide` (`write-guide-minutes`; safe
place; consumes a blank page) copies the beliefs the author names, stale or wrong ones included.
`copy-guide` (`copy-guide-minutes`; one page) duplicates a guide; the copy keeps the author and
records the copier as maker. `read` (instant act) puts each fact in the reader's beliefs as
`Book(item)` at `confidence-tell`. Guides sell like any item.

### The Monument of Life

Anyone at the Monument of Life (Town of Beginnings) can read every player's life status. What
they carry away is who, among the people they know, has died, on their relationship with each;
nothing of strangers. A death is also known to whoever was in the dead one's company and passes
in talk between two who both knew them.

## 6. Misinformation (two sources)

Everyone starts knowing the same, so a wrong belief comes from what happens. **Decay and hops**:
second- and third-hand facts arrive at low confidence (where someone was last seen is not a
belief and cannot be told false, but is as old as its time says). **Lies**: an explicit Tell
with a value other than the one held, for a kind that allows it, discovered only as
contradiction. worldlab can trace a wrong belief to the player it started with.

A Tell records its `conversation` before anything it carries is taken in, and each thing heard
in it is learned at that conversation. A `lie` is recorded once per false assertion, before the
conversation, which names each as a cause; the lie is known to its teller alone, so what its
hearer learned names the conversation and never the lie. One Tell therefore holds at most eight
false assertions (the direct-cause limit); a ninth is refused as `invalid-params`.

## 7. Relationships

Directed edges, sorted by target:

| Field | Meaning |
|---|---|
| `familiarity` (permille) | how well I know them; who I even consider |
| `trust` (signed) | integrity: do they mean to keep promises and tell the truth |
| `reliability` (four signed) | how well things go per domain: information, craft and trade, care, promises |
| `routine_kept`, `routine_broken` | saturating counts of their ordinary kept and broken obligations to me |
| `affinity` (signed) | do I like them; companionship and party choice |
| `respect` (permille) | do I think they're good at things; who to follow and commission |
| `friend` | on my friend list |
| `last_contact` | day |
| `fights` | same-side fights together, read by combat collaboration |
| `memories` | up to 4, each `{ kind, event, day, magnitude, commitment }` |
| `seen`, `dead`, `occupation` | what is known of them as a person in the world (§1, §4): set by seeing and talk, gone when the edge is evicted |

Commission targets, heirs, a raid's organizer, storylet roles and who is offered wares, parts
and lessons read `seen`, `dead` and `occupation`.

Cap: `relationship-limit` edges; evict the lowest `familiarity + |trust| + |affinity|`, then the
lowest ID. Friends and anyone the holder shares an open commitment with are never evicted; when
nobody can be, no new edge is made. A memory's magnitude is the largest absolute value among the
rule's trust, affinity and respect; a full list replaces its weakest (lowest magnitude, then
oldest) only when that is not stronger than the new one, and never a memory anchored to an open
commitment.

**Integrity, reliability, routine.** `trust` asks whether someone means well; reliability asks
how things go with them per domain, so warm company does not establish medical skill and a
failed hard repair does not prove dishonesty. Domains, written by and read by: information
(`misinformed-me`, observed contradiction; how surely their word is held, §3); craft and trade
(`made-my-limb`, `fair-trade`; exchange, commission and lesson proposals); care (`treated-me`,
`saved`; choosing a confidant, between equally priced medics); promises (`commitment-kept`,
`-broken`, breaks for want of col or goods; time-bound practical proposals). Routine counts are
aggregate history, never narrated as a specific incident.

### Update rules (`rel-rule`, `social.kdl`)

Each rule changes the holder's edge to the other person by familiarity, trust, affinity and
respect, and may write a memory; magnitudes are in `social.kdl`. From the holder's point of view:

- All four up, with a memory: `saved`, `spared`, `treated-me`, `made-my-limb`, `boss-clear`.
- Familiarity, trust, affinity up, with a memory: `commitment-kept`. Familiarity, affinity up, with
  a memory: `party-member-died`. Small gains, no memory: `party-hunt`, `fair-trade`, `conversation`.
- Trust, affinity, respect down (familiarity up): `abandoned`, `loot-envy` (did most of a kill,
  watched the prize go to another), `friendly-fire`; all with a memory except `friendly-fire`.
- Down: `commitment-broken` (trust, affinity, memory), `withdrew-in-advance` (trust, affinity),
  `refused-my-proposal` (affinity, memory), `last-attack-envy` (affinity by ambition /
  `last-attack-envy-divisor`; respect up; memory), `admitted-fabrication` (trust, affinity, respect).
- `misinformed-me`: information reliability down only, with a memory.

`saved`, `abandoned`, `friendly-fire` and `spared` come from the battle engine's rule-level
social events ([BATTLE.md §9](BATTLE.md#9-the-world-boundary)); a rescue is also the chronicle
kind `saved` and the `saved` drift for the one rescued. `treated-me` and `made-my-limb` come
from the verbs that see to a body. Whenever a rule writes a memory the holder's
`reputation(other, 0)` is set to the edge's trust as an observation, so what people do to each
other in a fight reaches what is said of them.

Other systems author rules beside their own (`grep '^rel-rule' content/rules/world`): nerve,
household, leisure, rituals, whimsy, `taught-me`, `killed-friend`, `encounter-disagreed`.
Romance uses its own parameters ([RELATIONSHIPS.md](RELATIONSHIPS.md)).

Modulation (`relation_effect_id`): a positive trust change is raised by the holder's loyalty
(`trust x (1 + loyalty)`) and trust-gain rate, a positive affinity change by their warmth rate;
negative integrity evidence keeps its authored magnitude. Daily decay for an edge with no contact
today: familiarity by `relationship-familiarity-decay`; trust toward 0 by
`relationship-trust-decay x (1000 - loyalty) / 1000`; affinity toward 0 by
`relationship-affinity-decay`. Memories persist until evicted by more significant ones.

### Friend lists and messages

Friending is a `Friend` proposal (both accept), allowed when each side's familiarity passes the
`friendship-eligibility` curve (300) and neither has 32 friends. **Friends can message and Tell
at any distance**; strangers only when co-located, so remote coordination requires a
relationship. A proposal goes instantly to the recipient's inbox (cap 32; a full inbox fails it)
and is processed at their next wake; a `wait` episode is woken by it.

## 8. Reputation

Reputation is not a number on the player; it is what each player believes:
`reputation(subject, aspect)` beliefs. It is **formed** from one's own experience (writing a
memory about someone also sets one's own `reputation(subject, 0)`, observed, §7; the one kind a
Secretive speaker shares), **spread** like other beliefs, and **used** only through what people
did: a proposal is weighed by the edge's trust and affinity (a stranger's trust is nought), and
each deed the holder holds of the sender adds a reason. No decision reads the opinion itself.
Standing from deeds, luck, the Registry and crime is in [RENOWN.md](RENOWN.md).

## 9. Commitments

Commitments are the substrate for every promise, deal, debt, appointment and raid. A
`Commitment` records its `id`, creation time, `created_by`, `recipient`, the `proposal` it came
from (which fixes its kind), `window`, optional `location`, `obligations`, `phase` and the
storylet it came through (`via`). An obligation is `{ who, duty, status }`; duties (`Duty`,
`crates/sim/src/state.rs`) are `BePresent`, `Give(bundle)`, `Make { recipe, item }`, `Deliver`,
`ReturnItem(item)`, `Pay(n)` and a company's standing duties ([GUILDS.md](GUILDS.md)). Each
obligation ends in exactly one terminal status: `Met`, `Broken(reason)` (`NoShow`,
`GoodsUnavailable`, `InsufficientCol`, `LeftEarly`), `Withdrawn` or `Void`. The commitment tracks
only negotiation and openness: `Proposed`, `Refused`, `Expired`, `Open`, `Closed` (every
obligation terminal). Its outcome is derived: **kept** if every obligation is `Met` or `Void`,
**broken** if any is `Broken`, **mixed** for a raid kept by some and broken by others.

### Commitment kinds

A kind is a `Proposal` variant (`crates/protocol/src/turn.rs`). Only the raid sign-up has a
`commitment` rule in `social.kdl` (`grace-minutes`: the wait after the window opens before it forms).

| Kind | Obligations | Settles when |
|---|---|---|
| **Exchange** | each side `BePresent` and `Give`s a bundle | both present in window: atomic swap; a `fair-trade` |
| **Commission** | customer `Give`s materials (and, for tempering, the piece); maker `Make`s, then `ReturnItem`s or `Deliver`s; customer `Give`s payment | below |
| **Pay** | debtor `Pay(n)` | debtor and creditor co-located in window with enough col |
| **Meet** | all `BePresent` | everyone present: the party forms |
| **PartyInvite**, **Friend** | both `BePresent` at the proposer's place, window now to `max-episode-minutes` | co-located and eligible: the invitee joins / both edges become friends |
| **Escort** | both `BePresent` at the start; travel together as a party; client `Give`s payment on arrival | both arrive together in window; a death on the way voids the payment; the escort leaving breaks `LeftEarly` |
| **Raid sign-up** | all `BePresent` at the meeting | at window start + grace (not past its end) those present form the raid; absentees `Broken(NoShow)` individually |

Other proposals create commitments for the systems that own them: guild proposals
([GUILDS.md](GUILDS.md)); `Duel`, `Bribe` ([RENOWN.md](RENOWN.md)); `Date`, `Marriage`,
`Intimacy`, `Reconcile` ([RELATIONSHIPS.md](RELATIONSHIPS.md)); `Lesson`, `Apprenticeship`,
`Outing`, `Spar`, `Tenancy`, `Loan`, `Meal`. A tavern's tab is a `Pay` the world opens when a
keeper stands a regular col (`run-tab`, [agents.md](agents.md#taverns)).

An `Exchange` agreed for a later day may ask for goods the other does not hold yet: an **order**.
It may await a key or a graded *gathered* ingredient (fish, countryside or foraged finds, game,
garden produce), never anything a shop sells; a gathered ingredient is met at the grade asked
**or better**, and the settlement is told `ingredient-brought` beside its `fair-trade`.

### Lessons and apprenticeships

A `Lesson { recipe, fee, at, window }` passes one recipe the teacher knows to a pupil who could
follow it and does not know it, once both have been at the place for `lesson-minutes`; the
pupil pays the fee and gains a `taught-me` tie, the teacher a `taught-craft` deed (`lesson-given`).

An `Apprenticeship { skill, fee, days, at, window }` is a standing arrangement over lessons. The
proposer (who must have the skill slotted) is the master. When both are at `at` in the window
the term opens (`apprenticed`), provided the apprentice has the skill slotted by then and
neither is already master or apprentice of another term. Whenever the master finishes work in
the term's skill with the apprentice at hand, the apprentice has that day's lesson if they have
not had one and can pay `fee`: a `lesson-given` naming the term. It teaches the recipe if a book
teaches it and the apprentice could follow it, and `apprentice-lesson-gain` skill points, up to
the work's tier training ceiling and never past the master's proficiency; work begun with the
apprentice at hand takes `apprentice-labour` per mille less time. Any trade can take apprentices.
Offering and accepting a term is in [agents.md](agents.md#3-skills-three-slots); parameters are
in `rules-materials.kdl`.

A term ends with a chronicled outcome: `apprentice-graduated` (days out with at least
`graduation-lessons` lessons, or the apprentice's proficiency reached the master's),
`apprentice-left` (the apprentice ends it with `end-apprenticeship`, loses the slot or dies) or
`apprentice-released` (the master ends it, loses the slot, dies, leaves the floor or has no col
at a day's turn; or days out short of lessons). The apprentice keeps proficiency and recipes and
a term moves no goods (each lesson is paid when given). At `pupils-for-name` graduates the master
is told as `master-of-pupils`; graduation and that name carry the `taught-craft` deed.

### Commissions in detail

A `Commission { recipe, item, materials, payment, at, window }` asks someone to make what a
recipe makes: a new thing, or one more plus on the customer's own piece (`item`). A prosthetic
(made for its wearer) and a batch that stands for days are not commissioned.

1. **Handover.** With both present in the window the customer's handover `Give` executes:
   materials (and the piece for tempering) move into the maker's custody.
2. **Work.** The maker's `Make` is only an obligation: their own controller performs it with the
   ordinary `make` action bound to the commission, or not; the world never acts for a player.
   Handover and return stay at the agreed meeting even if the maker works at a workshop elsewhere.
3. **The attempt.** Success or failure fulfils `Make` (tempering is the one work that can fail).
   Materials are consumed either way, and payment is for an actual attempt: there is no
   success-contingent term.
4. **Return.** `ReturnItem` (or `Deliver`) is met when maker and customer are next co-located in the window.
5. **Payment.** Only after work and return are both `Met` does the payment `Give` execute.

At the deadline nothing of the customer's stays with the maker: finished work is handed back
and paid for as if they had met; where the work was never done, what was handed over goes back.
If the customer is at the meeting with the promised things and the living maker is absent, the
maker's work is `Broken(NoShow)` and the customer's handover, the return of a piece never lent
and payment for work never done are `Void`; the customer feels let down but gets no broken-word
deed or karma penalty. Otherwise, without a handover the dependent work and return are `Void`,
undone work is `Broken(GoodsUnavailable)`, and the customer's own missing goods or absence keep
their ordinary failure judgments. If the return does not happen, payment is `Void`.

`Pay` amounts, `Col` goods and a bundle's aggregate col above `i32::MAX` are rejected before
mutation though wallets are `u32`; bundle validation also checks affordability and recipient capacity.

### Lifecycle

```
Proposed ──accept──► Open ──every obligation terminal──► Closed (outcome derived)
    │                   per obligation:
    ├─refuse─► Refused     Pending ──duty done─────────────► Met
    └─no reply─► Expired   Pending ──withdraw before window─► Withdrawn
                           Pending ──deadline, duty unmet──► Broken(reason)
                           Pending ──who died / target gone─► Void
```

- `CommitmentWindowOpen` fires at `window.start` (raid formation; waking waiting participants);
  `CommitmentDeadline` at `window.end` resolves every `Pending` obligation. Obligations are also
  checked eagerly whenever a participant arrives or wakes there in the window.
- A proposal expires at the end of its window if unanswered. Withdrawing before the window opens
  voids every other obligation of a two-party commitment too.
- When the run ends every remaining `Pending` obligation becomes `Void` (future windows
  included), `Proposed` becomes `Expired`, `Open` becomes `Closed`. Terminal duties are never
  transitioned again, so repeat settlement cannot duplicate transfers or terminal effects.

A player's local list of commitment references holds at most eight: active work plus terminal
attendance results still referenced by the current intention (so a failed raid meeting cannot
become successful because history was compacted). Unreferenced terminal results are pruned; the
complete history stays world-owned. If all eight remain required, a new proposal fails before
mutation. Band and guild membership and accepted backing hold their own reserved references
([GUILDS.md](GUILDS.md)); a marriage is a standing bond, not a commitment.

### Effects

On every terminal state, relationship rules apply from each counterparty to the one whose
obligation ended, memories are written by the rules that carry them, and a break for not showing
up or leaving early also applies the `betrayed` drift to each counterparty. A break for want of
col or goods is physical inability, not betrayal: no rule, memory, drift, broken-word deed or
karma; each counterparty's promise reliability in the breaker falls and their routine broken
count rises. Every terminal state is chronicled (`commitment-kept`, `-broken`, `-withdrawn`,
`-void`); a break has significance 900 and a kept commitment 100. Breaks feed the betrayal
storylets, so they must never be filtered out. The breaker's keep-or-drop decision is in
[agents.md](agents.md) (evaluating proposals and keeping promises).

## 10. Parties and raids

A party holds its `id`, `leader`, `members` (sorted, at most 6), `pending_members` (accepted
joiners who attach at the next wake), `active`, `suspended` (while its members are in a raid),
the `hunts` together and a `loot_cursor`.

- **Forming.** `party-invite` requires co-location and joins on acceptance. Remote friends first
  propose an explicit `Meet` with a location and window; the party forms when it settles. A
  `PartyInvite` carries no appointment terms. A busy solo recipient receives the queued
  invitation without interrupting their episode and decides at their next wake; acceptance needs
  idle, waiting or tavern readiness. Heuristic invitations require no own edge to the recipient,
  or own trust plus affinity at least zero (a selection rule, not a resolver restriction).
- **Acting.** The party is one actor for time-consuming verbs (travel, hunt, explore, rest,
  hang-out, fight the boss). At each wake the **leader decides first**, with the leader's
  beliefs; then members in ID order, seeing the party's next action; members' acts apply first.
  A nonzero `wait` acknowledges the group action; others fail with `NotAllowedHere`. A member may `leave-party` if the next action conflicts with their
  obligations, exceeds their risk tolerance, or they've soured on the leader. A party with fewer
  than two members dissolves; when the leader leaves the lowest-ID member leads. Leaving is
  chronicled (`party-left`) with the hunts made and whether it ended the party (`came-apart`).
- **Dungeon company.** Native scouting adds `dungeon-caution-by-companions` to subjective
  labyrinth danger (one level alone, none with any companion); only perceived
  members of the active party or raid count.
- **Joining mid-episode.** An accepted invite to a party in an episode takes effect at its next
  wake; the joiner `wait`s.
- **Leave-by.** Each member's earliest obligation (minus travel time) is visible to the leader
  and caps episode durations ([architecture.md §2](architecture.md#2-scheduler)).
- **Loot.** Item drops go round-robin by `loot_cursor`, except that someone who did most of the
  killing keeps a claim on a thing of its own and, if the turn falls to another, remembers
  (`loot-envy`). Col is split evenly, the remainder to the first winner. Fights are the battle
  engine's ([BATTLE.md §9](BATTLE.md#9-the-world-boundary)).

### Raids

A raid holds its `id`, `boss`, `leader`, `members` (sorted, at most 48), `active`, a
`loot_cursor` and its `muster` event. A raid holds no plan: what each fighter goes in believing is
the `boss-pattern` beliefs they hold themselves.

**Announcing.** An organizer calls `announce-raid(boss, at, window)`, which opens a sign-up
commitment with their own attendance obligation (a second open meeting for the same organizer is
rejected). Heuristic organizers set the meeting `raid-notice-minutes` ahead (`tuning.kdl`, scaled
by the calibration `pacing.raid_notice`) with a window of `max-episode-minutes`. The organizer observes
`raid-meeting` and `raid-meeting-location`; the boss and organizer keys identify that organizer's
current call, so concurrent organizers keep separate appointments even at the same place, and a
later direct notice from the same organizer revises an earlier one (§3). A call is also posted at
its meeting place, like a quest on a board: whoever observes that place while the call is open
learns both facts first-hand, with no telling and no conversation channel. A call is posted nowhere
else, so a person who never passes the meeting place learns of it only by being told.

**Signing up.** A signup needs sufficiently confident time and location facts for the same
organizer, a conversation channel to them, and a held route arriving before the start (equally
early calls prefer the lower location ID, then the lower organizer ID). Players join by
proposing to the organizer, creating obligations in one `Raid sign-up` commitment; an agent
already signed up reuses that meeting. Heuristic organizers tell local players not in a raid who
meet the level ask (or are friends), then friends elsewhere not known dead and not taken to know
the call already, each list in ascending ID: the meeting time and location, the boss location, held routes
to the venue and confident news that preceding bosses fell. Hearing a call compels nothing, and
recruitment does not depend on tavern gossip. The signers a person can see of a call (the pending
attendances of a call they hold, or the people standing with the caller where they stand) weigh on
answering it and on keeping their name on it, through the `raid-roster-seen` input
([agents.md §7](agents.md#7-considerations-utility)); `withhold-roster 1` withholds it.

**Forming.** When the window opens at the meeting place and the commitment kind's grace passes,
the members present and not busy become a raid if at least the boss's `raid-min-size` are there,
led by the organizer (or, if absent, the present member with the highest summed respect from the
rest, ties to lowest ID). Final-grace attendance is evaluated before no-show penalties. Members' parties are suspended, not dissolved. Forming tells nothing by itself. The briefing is
two kinds of ordinary `Tell`, made at the meeting place in the decisions that follow at once: a
native leader who holds `boss-pattern` beliefs for the boss tells each raider present what they
hold, and a native raider tells the leader the patterns they hold that the leader did not tell them. Neither tells what they presume the other already holds at that value (§presumed knowledge).
Whoever is not there then has not heard it, and the raider who spoke after the leader's briefing
reaches the leader alone. Each fighter, in a raid and in a party alike, goes in with the briefed
knowledge of their own `boss-pattern` beliefs ([floors/01-town-of-beginnings.md](floors/01-town-of-beginnings.md#the-boss-attempt)),
and a fight that proves one wrong lays the harm to that belief and to whoever told it.
`pooled-muster-briefing 1` restores the earlier muster, which told every raider's beliefs to all
of them and sent each fighter in with the surest belief held among the group;
`withhold-muster-briefing 1` leaves no one briefed at all.

**Acting.** The raid acts as one group like a party of up to 48: the leader decides travel to the
boss room and `fight-boss`; members can only leave. Having mustered is an obligation: while the
leader's next move takes the raid toward its boss room, a member weighs leaving against
`obligation-base` on top of their own wish to see the boss dead. A member can choose
`continue-formed-raid` without a new meeting. The raid dissolves after the attempt, or when fewer
than `raid-min-size` remain; attendance and deaths are chronicled. Where it breaks up in the lord's room,
whoever was making ready to fight him stops and thinks again, and does not go at him alone. The attempt itself is the
battle engine's ([BATTLE.md §9](BATTLE.md#bosses)).

## 11. Deeds, luck, companies and crime

Owned by their own documents; here only how they ride on the machinery above.

- **Deeds and luck** ([RENOWN.md](RENOWN.md) §2, §3.3): taught to an event's direct witnesses,
  then told like any belief. Neither contains karma or a chance lean.
- **Bands and guilds** ([GUILDS.md](GUILDS.md)): membership is an open commitment with a
  reserved reference; pooled claims are learned only by consultation; `plot` is an ordinary typed fact.
- **Crime** ([RENOWN.md](RENOWN.md) §4): `player-attacked` and `player-killed` keep witness
  provenance and have no public truth; paid silence withholds a named claim from gossip. No
  controller receives hidden karma, the crime ledger or another person's beliefs.
