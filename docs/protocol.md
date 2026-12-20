# Controllers and lockstep

Every player is driven by a **controller**. World state knows two kinds
(`Controller` in `crates/sim/src/state.rs`, part of the hashed state):

| Kind | Who decides |
|---|---|
| `Heuristic` | `a2_agent::decide_view`, deterministic cognition ([agents.md](agents.md)) |
| `External(u16)` | a human at the text client, a script or a model; the number is a slot |

`World::setup_external(player, slot)` turns a living player into an external one.
The simulation asks a controller for a `Turn` at a decision point and gives it an
`Observation`. That is the whole contract: no verb, rule or information channel
exists for only one kind ([D6](DECISIONS.md), [AGENTS.md](../AGENTS.md) invariant 5).
Anything that can turn an `Observation` into a `Turn` can drive a player.

The contract is the plain Rust types of `crates/protocol` (`a2-protocol`): `Turn`,
`Act`, `Action`, `Proposal`, `Failure`, `TurnReport`, `Observation`, with serde
derives for JSON and postcard. The wire rules are in the crate docs
(`crates/protocol/src/lib.rs`) and [STRUCTURE.md](STRUCTURE.md). Every observation
carries `PROTOCOL_VERSION` as `protocol`; nothing is migrated across versions.
Fields marked `#[serde(default)]` and optional fields may be omitted when decoding.
Unknown-field behavior follows each Rust type's serde contract. Authoritative command
ingress additionally rejects fields that Rust would discard during reserialization.

## 1. Lockstep

- The scheduler processes events strictly in `(time, seq)` order on one thread.
- When an `External` player's wake comes up, the world stops with that decision
  pending until a `Turn` is submitted. Several external players simply take turns in
  event order.
- The simulation has no timeouts; a harness may impose budgets.

`World::advance_until_external` implements this and is the laboratory mode used by
`worldlab play` and replay. Live hosting uses the session boundary in §9, which never
stops the whole world for one answer.

## 2. Observation

Native agents borrow an `AgentView` with the same subjective fields; an external
controller gets an owned `Observation`. Its top-level fields are `protocol`, `run_end`,
`time`, `self`, `mind`, `here`, `last_outcome`, `map`, `beliefs`, `relationships`,
`inbox`, `commitments`, `opportunities`, `failures` and `battle` (present only while a
fight waits, §5). Every nested shape is defined by the crate; `worldlab play --json`
prints a live one.

Rules that bind every consumer:

- **Ids, not names.** References are bare typed ids, serialized as JSON numbers
  (`"location": 3`, `"members": [17, 23]`). Presentation looks names up in the loaded
  pack or with `World::player_name`. The strings that remain are the player's own
  `self.name`, the names of combatants in a fight request, and descriptive text (quest, offer, memory
  and journal descriptions).
- **Subjective only.** `self` is the player's own state (body, purse, equipment,
  skills, inventory, quests, party and raid, `policy`, and the person's domains: injuries,
  stress, conditions, habits, nerve, making, larder, home, leisure, medicine, whimsy,
  romance, band or guild, crime mark, fame rung, counter, kept tavern, `incidents` and
  `impressions`).
  `self.incidents` are the particular acts the person holds of people
  ([knowledge-and-social.md](knowledge-and-social.md#incidents)), ascending by kind, doer,
  target and day: each has `kind`, `doer`, `target`, `day`, `place`, `source` (`"took-part"`,
  `"saw"`, `{"told":{"by":…}}`, `{"read":{"item":…}}`, `{"board":{"location":…}}`),
  `evidence`, `confidence`, `hops`, `learned` and `status` (`"held"`, `"contested"`,
  `"withdrawn"`). They are claims the person keeps, never the act; the event at which one
  was learned is not sent. `tests/conformance/incidents.json` has one of each source.
  `self.impressions` are what those incidents add up to
  ([knowledge-and-social.md](knowledge-and-social.md#impressions)), ascending by `about` and
  then `impression`: each has `impression` (the pack's impression ID), `about` (whom it is
  of) and `support`, always four entries, each `null` or the `kind`, `doer`, `target` and
  `day` of one of the person's own incidents that it rests on, newest first. They are the
  person's own reading and nobody else's is shown. A reason may name one:
  `{"ref":{"impression":{"impression":0,"about":4}},"weight":-300}` is a term that weighed, not
  a cause. `tests/conformance/impressions.json` is the wire fixture. A proposer's expectation of
  the one they asked is a reason term too, `{"ref":{"expected-answer":{"of":4,"class":"practical"}},"weight":-34}`:
  `weight` is how far it moved the choice of whom to ask, and the expectation itself, per mille, is
  `commitment-proposed`'s `expected-answer` field in the chronicle, absent when the proposer had none.
  Each of `relationships` carries two small stores that are the holder's own reckoning of that
  person: `presumed`, at most `presumed-limit` entries ascending by what, each `{"what":{"fact":{"fact":{…},"value":-20}},"when":4300}`
  or `{"what":{"incident":{"incident":{…}}},"when":…}`, what the holder takes them to know; and `answers`,
  saturating `accepted`, `refused` and `unanswered` counts for each of `commercial`, `practical`, `social`,
  `information` and `command`, how they answered the holder's proposals. Neither says anything of the other's
  truth. `tests/conformance/minds.json` is the wire fixture. `here` is local
  perception. Beliefs and relationships are bounded. There is no way to ask for truth:
  an external player learns what any player does, by being there, by being told, by
  reading. The chronicle is not pushed; the text client's `journal` reads it on request.
- **The map is not beliefs.** `map.places` are places the person has stood in and
  `map.ways` every way they have seen from an end, with `open` as last seen. A place or
  way only heard of is a belief, not map.
- **Beliefs** carry fact, value, confidence, `retained_confidence`, times, hops, a
  `source` (`"observed"`, `{"registry": {"location"}}`, `{"told": {"source"}}` or
  `{"guide": {"author","item"}}`) and an `EvidenceStatus` with known origin and
  observation time, the latest receipt and up to four earlier ones, up to four
  supporting roots and a repetition count. Lineage known only to auditors is never
  projected.
- **Relationships** carry the person's ties and reliability records and what they
  know of the other: where last seen, known dead, believed occupation. Nothing of the
  kind is told of someone with no relationship.
- **Own records only.** Another person's apprenticeship terms, nerve, plans and purse
  are never shown; a person's own nerve, crafts and larder are (`self.nerve`,
  `self.making`, `self.larder`).
- **Own groups.** A party or raid roster lists member ids and the leader's committed
  `next_action`. It never reveals another group's plan. A party's `suspended` flag keeps
  membership during a raid while ordinary party actions are suspended.
- **`opportunities`** lists the offer storylets that match this player's view now, each
  with its cast and the act it would submit. Heuristic agents choose among exactly the
  same matches; an external player may submit, edit or ignore them. An offer is not always a
  proposal: `warn-a-friend` arrives here as an `Act::Tell` to a friend standing in the same
  place, carrying the incidents (`incidents`, each an `IncidentAssertion` with no `doer`) behind the
  `borne-out` impression the player holds of the person warned of (named in `cast` beside the
  friend), with `via` set to the offer's storylet. It is offered only to the owned `Observation`; a decision over the borrowed view never
  takes it. The player may submit it as given, drop incidents from it, or ignore it; a `Tell` that
  names the storylet in `via` with other incidents is not the offer.
- **`mind`** holds traits, career, goals with origin and abandonment timers, and the
  intention with its bound steps. A repeat step's `until` is a registered
  `a2_base::Condition`, serialized as its kebab-case name; unknown names are rejected on
  decoding.
- **`commitments`** include offered items with their tempering, durability, author and
  guide fact keys; a loan names its item before custody moves. Offered guides list fact
  keys, never unread values.
- **`run_end`** is the public terminal notification: `floor-cleared` (the highest built
  floor's boss has fallen), `all-dead`, `stalled` or `null`. A death is separately
  `self.alive = false`, after which `here` shows no players, vendors, quests, landmarks or
  routes. A controller stops submitting turns after its death or a terminal notification.

### What a person can see

Native and external controllers share one local attention limit on strangers
([architecture.md](architecture.md#6-the-decideapply-boundary)). Membership alone does
not make anyone visible.

A visible person shows level, age, gender, equipped weapon, parts plainly gone, the
state of their wounds, party, raid and band or guild ids with any guild rank, a spouse,
a crime mark and how their nerve looks (a band, and whether they have asked to turn
back). Nothing reveals distant players, other rosters or private intentions.

`here` also carries what the place offers: the inn's fee, vendors' stock, buyback,
repair and upgrade quotes (with recipe and advertised chance), routes with minutes and
fees, barred ways and the boss that bars them, the crime board (postings, wanted entries and the weapons and
stores a thief could take; never a purse, whose size a thief reckons for themselves), and daily life
(`here.life`: weather, waters, prices, beds, stations, pastimes, healers, game in season,
counters being kept, the tavern, songs, the cook-off). A service nobody visible offers is
absent, and a person with a crime mark sees a town's services closed to them.

## 3. The `Turn`

```json
{
  "acts": [
    { "reply": { "message": 912, "accept": true } },
    { "tell": { "to": 23, "facts": [ { "fact": { "kind": 0, "a": 4, "b": 0 }, "value": null, "cite_source": true } ], "incidents": [], "via": null } },
    { "tell": { "to": 40, "facts": [ { "fact": { "kind": 2, "a": 4, "b": 0 }, "value": 9, "cite_source": true } ],
                "incidents": [ { "incident": { "kind": 0, "doer": 7, "target": 9, "day": 12 }, "doer": null } ], "via": null } }
  ],
  "action": { "hunt": { "hours": 3 } }
}
```

`tests/conformance/turn.json` and the other fixtures there round-trip in the protocol
tests. The second `tell` is a lie if the teller does not believe that fact's value is 9.

- **`acts`** are instant, up to `MAX_ACTS_PER_TURN`, applied in order. A turn with more,
  from a dead player, after the run has ended, or from a player busy in an episode of
  their own (a group follower excepted), applies nothing and fails `invalid-params`.
  Each act is validated against truth when applied; a failing act has no effect, yields
  a `Failure`, and does not stop the acts after it.
- **`action`** is exactly one time-consuming verb, or `wait`. If it fails, the failure is
  added to the next view and the **same controller is asked again at the same instant**
  (applied acts stay applied). A third consecutive refusal makes the player wait
  `rejected_turn_wait_minutes` (calibration), or, in a fight, lets habit take the choice.
  The rule is identical for every controller.
- **Followers.** Party and raid followers submit turns too and their acts apply first. A
  nonzero `wait` acknowledges the leader's group action without a separate episode; a
  zero-minute `wait` is `invalid-params` and any other action `not-allowed-here`. After
  `leave-party`, the same turn's action is validated as the player's own.
- **`via`** on `tell` and `propose` names the offer storylet that produced them
  ([STORYLETS.md](STORYLETS.md)). `apply` checks the offer exactly matches the sender's
  view and the submitted act, else `invalid-params`; success consumes its cooldown.
- **`tell`.** Without `value` it shares what the teller holds (a belief, or something
  their map shows); with a `value` it asserts it, a lie if it differs from what they hold,
  accepted only for fact kinds with `lie-allowed` (else `lie-not-allowed`). `cite_source`
  (default `true`) says whether the teller passes on where they had it. `incidents` are
  particular acts the teller holds (`self.incidents`), each named by its `kind`, `doer`,
  `target` and `day`; one the teller does not hold, or holds `withdrawn`, is
  `invalid-params`. An inner `doer` other than the held one says that person did it: a lie,
  accepted only for incident kinds with `lie-allowed` (else `lie-not-allowed`). A tell's
  false values and false doers together may not exceed eight. `incidents` is always
  written, empty when there are none; a `tell` with no `facts` and no `incidents` is an
  introduction. `tests/conformance/tell-incident.json` is the wire fixture.
- **Money.** A `pay` amount, each Col good and the aggregate Col of a bundle must not
  exceed `i32::MAX`; the aggregate is checked before mutation, so splitting a payment does
  not bypass it. Violations are `invalid-params`.
- **Orders.** An `exchange` whose window opens after it is agreed lets the giver give
  goods they do not yet hold; a graded gathered ingredient may be awaited and is met by
  the grade asked or better. What a shop sells is never awaited.
- **Stacks.** `use` names a remedy by `kind` and `grade`, and optionally someone here as
  `on`; stack entries have no item id, so their observation `item` is `null`. Equipment
  and guide references use `ItemId`. `equip` fills the piece's authored armor slot and
  replaces only that slot.
- **Private willingness.** `set-support-availability` and `set-romantic-preference`
  (`any`, `men`, `women`, `none`) are read by nobody else. A `marriage` proposal carries
  `exclusive`; a marriage names `first_spouse` and `second_spouse`, independent of gender.
  `reconcile` names the accusation `incident`; `forgive-incident` is a separate, one-sided
  judgment.
- **Raids.** `announce-raid` (`boss`, `at`, `window`) opens a meeting before others send
  `raid-signup` proposals to the organizer. Each applicant may request a given call once;
  a duplicate fails `invalid-params` and sends no message or wake.

The verb set (the `Action` and `Act` variants and proposal kinds) is the Rust enums in
`crates/protocol/src/turn.rs`, with content in [content-cardinal.md](content-cardinal.md);
the text client's `help` prints each with its description. What each verb refuses, and
with which `Failure`, is its resolver's contract in `crates/sim/src/verbs.rs` and the
modules it calls, and is pinned by their unit tests. Three families carry rules a
controller must know:

| Family | Rule |
|---|---|
| Counters (`open-counter` `house`/`stall`/`bar`, `post-menu`, `close-counter`, `keep-counter`, `order`) | One shape for food and drink. A counter serves only during its keeper's shift; `order` is refused whole (`target-unavailable`, `missing-items`, `insufficient-col`, `invalid-params`, `harmful-food`, and `consume`'s own refusals); the price passes to the keeper; of two diners for the last serving, the turn applied first has it. A bar also posts and sells rumours (`post-rumours`, `buy-rumour`). |
| Tavern (`keep-tavern`, `leave-tavern`, `tavern-credit`, `run-tab`, `tavern-guild`, `make-song`) | A house is kept by at most one person; `run-tab` opens an ordinary `pay` commitment to the keeper. Rules: [agents.md](agents.md), *Taverns*. |
| Meals (`propose` `meal`, `enter-cook-off`, `review`) | A `meal` is made only to someone at the same table, for a dish the proposer holds, and lapses without wronging anyone if either has left the table (`target-unavailable`). `enter-cook-off` and `review` have day, place and once-only limits, refused `not-allowed-here`. |

Refusals are reported for the whole act: nothing partial happens.

## 4. Input log and replay

Every `Turn` an external controller submits, including ones whose action was invalid,
is appended to `World::input_log` as `InputRecord { time, seq, player, attempt, turn }`.
The log is part of the saved world. A run directory stores it as `inputs.log` (length-
prefixed postcard frames) and loading refuses one that differs from the final
snapshot's log. Heuristic players are not logged; they are regenerated.

`World::replay` and `worldlab verify` mark the logged players external and feed the
turns back in order. If the simulation asks for a decision that does not match the next
frame (time, seq, player or attempt), replay stops with a **divergence error**: the
code, content or seed differ from the original run.

## 5. Fights that wait for a choice

A fight is resolved inside the episode that meets it. A player whose policy says
`fights: by-hand` is asked at each of their decisions in a fight; a heuristic player
with that policy fights by habit. How a fight stops, is asked about and resumes is in
[BATTLE.md](BATTLE.md) ("A fight played by hand"). What the protocol carries:

1. **The question** is an ordinary pending decision whose observation carries `battle`,
   a `BattleRequest`: `encounter`, `actor` (the player's own id in the fight), `tick`,
   `self` (exact gauges, statuses, hurt parts, morale, orders in force, any switch
   offered), `allies` and `enemies` (each as perceived), `intents` (blows they can see
   coming and how much they can read), `target_groups` and `options`. An option is a
   complete group of an ability with exact `sources` (actor-local ability instance,
   generation, clock, physical part, hand allocation) and a `target_group` index; equal
   target sets are shared and choices are never truncated. Another actor's private
   ability instance and incarnation are absent, a hidden stowed item cannot change a
   visible source, and a covered or unheard source has no public clock identity.
2. **The answer** is a `Turn` whose action is `battle-move { option, instance, target,
   aim }`. The instance must belong to the option; `target` (an actor id, or `null` for a
   self-only move) and optional `aim` must belong to its target list. There is no default
   source; a `null` or omitted aim is an ordinary uncalled move. While a fight waits,
   every act fails and every other action is refused (`not-allowed-here`); a choice that
   was not offered is `invalid-params` and the question stands. Outside a fight,
   `battle-move` is `not-allowed-here`. A third refusal lets habit take the choice.
3. **The log is unchanged.** Battle moves are logged turns, stamped with the time and
   sequence of the episode's end. The world never holds a half-run battle, so a snapshot
   taken mid-fight is an ordinary snapshot.

## 6. Failures

Resolvers and `apply` report structured `Failure`s (variants in
`crates/protocol/src/turn.rs`, kebab-case on the wire). A `TurnReport` lists each failed
act by index and the action's failure; the same failures appear in the next
observation's `failures`, where heuristic agents read them and replan. Failures are also
the most common trigger of belief correction: reaching for a smith who has died teaches
you that the smith has died. Non-obvious ones:

| Failure | Meaning |
|---|---|
| `route-barred` | the way is there and has not opened (`unknown-route`: the actor knows no such way) |
| `no-room` | nowhere left to keep the thing |
| `boss-fallen` | the boss has fallen and is not fought or raided again |
| `harmful-food` | the actor knows what they would hand on, serve, sell, store, cook with or eat in company harms whoever eats it |
| `lie-not-allowed` | an asserted value differs from the held one for a kind that does not allow lies |

## 7. Reflexes and policy

Some choices happen inside an episode, where no controller is consulted: when to drink
a potion, when a led group retreats, how many tavern conversations a player has and what
they let slip, whether to fight what they noticed first, where they sleep away from home,
and whether a fight waits. These **reflexes** are the same for every player and are
changed only by the act `set-policy`:

| `Policy` field | Values |
|---|---|
| `potion_below`, `retreat_below` | `Permille` of HP (retreat: any member of a led group) |
| `tavern_talk` | conversations wanted per session; above 4 is `invalid-params` |
| `share` | `open`, `guarded`, `secretive` |
| `fights` | `habit` (a fight never waits) or `by-hand` (§5) |
| `encounters` | `avoid-stronger`, `take-weaker`, `always-fight` (applies only when this side notices first; a party follows its leader's) |
| `lodging` | where they rest away from a home (`Lodging` in `a2-base`) |

Starting values come from calibration and the tuning block (`starting_tavern_talk`,
`default-potion-below`, `default-retreat-below`). Heuristic players re-derive thresholds,
tavern talk, share mode and lodging from their traits and circumstances and submit
`set-policy` when it differs; they leave `fights` and `encounters` as set.

`share` governs every conversation, for every controller: `open` allows eligible held
facts, `guarded` withholds secrecy of 300 or more even from friends, `secretive` allows
only reputation, and of people says only who has died. Held values are shared unchanged,
misinformation included; the resolver never fabricates a value, so lying needs an
explicit `tell` with a `value`. What two people who talk pass of the people they know
follows the same `share`.

This keeps "no protagonist exceptions" honest: the human has the same reflexes as
everyone else and controls them through the same verbs.

## 8. The text client (`worldlab play`)

```
worldlab play --as <PLAYER> [--json] [RUN OPTIONS]
```

`--as` names the external player by id or unique name. The run options are those of
`worldlab run` ([worldlab.md](worldlab.md)), including `--release` where the binary is
built without source authoring; with `-o` the session is saved as a run directory
(`inputs.log` included), so `verify` and `trace` work on it.

Whenever a decision is pending the client prints the observation, then reads one line: a
command, or a complete `Turn` as a JSON object. Inspection commands never advance the
clock: `look`, `status`, `mind`, `map`, `beliefs [fact-kind]`, `relationships`,
`messages`, `commitments`, `incidents`, `journal [days]`, `help`, `quit`.

- **For a person** (default) it prints words: health, fatigue, stress, proficiency,
  confidence, warmth and quoted chances are each the word the pack's scale has for the
  figure. Col, counts, levels, days, durability and every id a command takes stay
  numbers; people and places show their id beside the name. A nested protocol value is
  shown as the compact JSON a command takes back.
- **For a program** (`--json`) every observation, inspection, journal entry and
  `TurnReport` is pretty-printed JSON exactly as the protocol carries it (ids and
  thousandths). The prompt line is the same.

Every other command maps one-to-one to an act or action (`help` lists them; the argument
forms are in `crates/worldlab/src/client.rs`). Acts queue; an action, or a JSON `Turn`
(whose acts follow the queued ones), sends them as one `Turn` and prints the
`TurnReport`:

```
> reply 912 accept
> tell 23 location-exists 4
> hunt 3h
```

`incidents` reads only the player's held claims, in observation order. Each line gives
the incident kind, doer ID, target ID or `none`, day, source and status. A withdrawn
claim remains visible with its status. Select those fields with
`tell-incident <player> <kind> <doer> <target or none> <day>`; the command queues that
claim as held, without changing its doer. An action submits queued acts:

```
> incidents
> tell-incident 23 stole 7 9 12
> hunt 3h
```

`tell <player>` alone is an introduction. Locations, item kinds, quests, skills and fact
kinds are given by name or id, players by id (or name for someone in view); incident
kinds are given by pack name. A fight's choice is
`battle-move <option> <source> <target or self> [aim]`. `set-policy` thresholds are
thousandths (`400` is 40%). The session ends on `quit`, at end of input or at the day
cap, and prints the final world hash.

`experiments/external_replay.py --worldlab <binary> --output <new dir> [--seed 42]
[--player 17] [--content content] [--players 100] [--floors 5]
[--overlay <OVERLAY>]...` checks the external input path locally, with no model or
network. Pass the reference run's player and floor settings and repeat `--overlay` in
the same order so the saved witness has the same content fingerprint. It drives
`worldlab play --json` for one day: `look` must leave the
observation unchanged, four submitted `Turn`s must succeed, the four framed inputs must
match, `worldlab verify` must pass on the saved run, and `worldlab trace` over the same
window must reproduce the submitted turns. `report.json` beside the transcript records
the code and content fingerprints and the final hash.

## 9. Live deterministic sessions

`a2_runtime::GameSession` is the transport-free live controller boundary; its input,
plan and outcome types are in `crates/protocol/src/session.rs`. A session
settles each decision immediately from the latest admitted intention or standing
behavior, so a disconnected controller cannot stop other actors, and actors keep
independent opportunities. Hosting, pacing and persistence are outside it
([RELEASE-PRODUCER.md](RELEASE-PRODUCER.md), [architecture.md](architecture.md)).

**Time.** Hosts call `advance_through(SimInstant, work_budget)` with a permitted
simulation horizon. A work unit is an input, world event, world decision, encounter
admission, occurrence or decision. Yielding never consumes simulation time, and wall
clock or process outages grant no permission to advance. `SimInstant`
is the fine instant of [architecture.md](architecture.md#1-time); world calendars and
activity durations stay in integer minutes, and a retained encounter runs at the
calibrated `battle_tick_millis`.

Live observations carry exact `now: SimInstant`. Use it for deadlines; the displayed
`Clock` starts at day 0, 18:00 and omits subminute precision.

**Inputs.** A `NormalizedInput` records `at`, a strictly increasing ingress `order`, and
`after`, the session's cumulative causal work ordinal assigned by authoritative ingress
(clients never assign it; virtual scenarios may use `after: 0`, replays keep the
recorded values). At an exact opportunity cutoff an input ordered before settlement can
replace the intention and one admitted after cannot reopen it; client timestamps never
break the tie. Inputs also check nested plan expiries before they are recorded.

`SessionInput` carries game authority, never credentials: `take-control`,
`revoke-control`, `set-plan`, `act` (a `Turn` for an opportunity) and `pause`. Authority
generations increase on takeover and revocation, and every queued turn is rechecked at
execution. `InputOutcome.stage` is `scheduled`, `applied`, `rejected` or `superseded`;
`result` is `{"ok": null}` or `{"ok": TurnReport}` for success and `{"err": "reason"}`
for rejection (capitalized tags are rejected; postcard indices are unchanged). Resolver
failures stay in applied reports, and standing decisions and fallbacks are kept in the
session's decision log.

**Battle intentions.** An encounter opportunity binds its episode, index, generation,
actor and readiness clock (`clock`, `clock_generation`, `ready_tick`). Its opening is
the current session instant and its cutoff is the projected readiness instant.
`Battle::upcoming_choice` builds choices from current subjective knowledge without
executing future occurrences. A newly opened or immediately ready clock can still have
no positive response window.

Admission stores the canonical native intention in the runtime. At ordinary readiness,
the encounter reducer applies intervening boundaries and attempts that intention.
Only successful engine consumption produces `applied` and `immediate` evidence.
Changed legality produces `refused` with `combat-fallback` and doctrine takes the
choice. An invalidated clock or authority rejects the stale opportunity. Missing
intentions also use doctrine, preserving combat timing and independent world progress.

**Standing plans.** A `StandingPlan` has an expiry, permitted activity categories and
destinations, exact permitted instant acts, named commitments, a cumulative spending
limit, per-kind resource ceilings (kinds cannot repeat), a combat policy, a mode
(`live-intervention`, `authorized-autonomy` over the same subjective observation, or
`seek-safety` toward known safe places) and a positive wait or rest fallback. The
structural bounds on each list are checked when the plan is set. A plan cannot be
replaced once its actor is in committed combat, and a revocation never cancels a
launched attack.

Spending is bounded only where a precise resolver quote exists: shop purchases, purse
contributions and bounties, supported free instant acts, waits, lodging, travel, hunting,
exploration, foraging, stalking and boss or battle decisions. Anything else (bulk, estate
and food purchases) is rejected before mutation. Resource use and sales draw down the
same cumulative ceilings, live battles receive only the supplies still authorized, and
failed instant acts consume none. A plan guarantees no survival: observations and
autonomy stay subjective and affordability is checked at execution.

A group leader needs a member's current activity authorization before starting travel
or combat on that member's behalf; a boss attempt also needs their named raid-signup
commitment. World admission reads a snapshotted permission projection which restore
checks against the owning plans. Safe baseline behavior continues after authority or plan
expiry.

**Checkpoints.** A session checkpoint binds the world and all future causal state: fine
instant, causal ordinal, controls, generations, plans and ceilings, opportunities, future
inputs, queued intentions, encounter resource watermarks, pause state and retained input
and decision logs. `GameSession::digest` hashes that whole root; `World::hash` alone
cannot establish session replay identity. Its format is `SESSION_FORMAT` in
`crates/runtime/src/lib.rs`; other formats are rejected before world decoding.

Every retained encounter has a typed owner: a world episode or an agreed duel or
assault. Both use the same engine snapshots, subjective choices, ceilings and one-time
carryover settlement, and live player fights never install the global `Violence.pending`
pause. An active engine owns its participants' combat stress and crossing tests; world
events such as witnessing a death enter it as recorded, already-scaled boundaries at the
current causal instant, and publication cursors keep terminal settlement from applying
them twice. Owner bindings, pending boundaries and cursors are checkpointed, including
callbacks while a frame is being published. Post-combat grief uses the ordinary nerve
rules once the engine relinquishes ownership.

## 10. Lifecycle events

A `LifecycleEvent` links to its input by `normalized_order`, and its outcome is
`started`, `completed`, `interrupted`, `immediate` or `refused`. Completion carries
the originating actor's resolver evidence; it reveals no other participant's private
gains. The session retains a ring of 4,096 lifecycle events. Actor-scoped history
queries return at most 64 events and distinguish an unavailable history from a future
cursor.

## 11. One person's game (`worldlab game`)

`a2_runtime::play::Play` is the player contract: one person, an open decision, the choices
it offers, and time that moves only when one is taken. It runs on the lockstep of §1, so
the person is an ordinary external controller. Everything a choice does is a `Turn` that
the world validates; the layer has no rules, reads no world truth and consents for nobody.

| Call | What it does |
|---|---|
| `Play::new(world, person)` | Hands a living person to a player as the world made them. |
| `birth::makings(content)`, `Birth::sheet(content)` | What a character sheet can hold and what it costs, and a sheet of the player's own by name. It is held to the rules and the points of a dealt one; natures and earned traits cannot be chosen. `World::new_shared_given` starts a world with it. |
| `observe()` | Their `Observation` (§2). Costs no time and no randomness. |
| `news()` | What has reached them of the realm: how far the front has come, raids called for a time still ahead, bosses that drove companies back, and which of the people they knew are dead. Each says when they heard it, how sure they are and from whom. It reads only their own beliefs, so it can be late or wrong. |
| `decision()` | A `Decision`: its `revision`, why time stopped, and the `Offer`s open now. Asking changes nothing. |
| `take(revision, key)` | Takes an offer. A revision other than the open one is refused as `Stale`. |
| `choose(revision, intent)` | Sets an `Intent`, offered or not. |
| `advance(budget)` | Lets time pass to the next decision, or returns `Working` when the work budget runs out first. The size of the budget never shows in the outcome. |
| `save()`, `restore()`, `digest()` | Keeps, takes up and identifies a game at any point, including between two `advance` calls. |
| `ending()` | The person's death, or the world's end. A game that is over refuses every choice. |

**Intents.** `Do` is one turn. `Pursue` works toward a goal by the person's own methods,
within hours and a spending limit. `Follow` goes with the party's leader. A pursuit holds
its plan across interruptions and takes only routine acts unasked: trade, gear, remedies,
quests, invitations and answers to routine needs. Promises, quarrels, crimes, partings and
guild rule stay with the player. A purchase over the limit is left out of the turn.

**Why time stops** (`Stop`): the turn ended or was refused, the goal was reached, given up
or ran out of time or money, someone wants an answer, a new wound, failing nerve, a fight
fought by hand wants a move, the party is gone, or the game is over. An invitation to a
second party does not interrupt.

**Offers** are built from the `Observation` and the public pack. Danger is `Safe`,
`Believed` with its confidence and source, or `Unknown`; what the person does not know is
never hinted at. An offer says what plainly blocks it, such as its price. Anything else
the world refuses, and the `Step` carries the failure.

**The command.** `worldlab game` plays in words; `--makings` prints what a character sheet can hold
and `--sheet FILE` starts a new person from one
(`{"background":"high-schooler","age":17,"comfort-food":"ramen","traits":{"hardy":2}}`); `--json` writes one reply a line and
reads one request a line (`{"take":{"revision":0,"key":"hunt"}}`,
`{"choose":{"revision":0,"intent":…}}`, `"observe"`, `"news"`, `"history"`, `{"save":PATH}`,
`"quit"`). `--policy` lets built-in players use the same contract and reports survival,
decisions a day, stops, refusals, waits, and save and state sizes; with `-o` each game
leaves its choices and results as JSON lines and as text. `--check` replays every game from
its choices in small pieces through saves and fails when the digest differs.

### What each verb is reached by

Every act and action can be sent as `Do`. This is what is offered or done for the player
beyond that.

| Domain | Offered by name | Within a pursuit | Only as a written turn |
|---|---|---|---|
| Daily life | rest, inn, wait, treat own wounds, town healer | relax, fish, garden, medic care | picnic, treats, keepsakes, moments |
| Economy | buy, sell | trade, stocks, quests, craft, repair, commission, pay, menus, orders | counters, taverns, rumours, songs, stalls |
| Social life | accept or refuse any proposal, the openings the world shows | meet, tell, hang out | loans, dates, marriage, reconciliation and other proposals unless shown as an opening; accusations, crimes |
| Party and guild | invite, leave, follow, ask a raid's caller for a place | raid call and signup | founding, offices, policy, votes, orders, purse |
| Exploration | travel, explore | light, stow, forage, stalk | ask to turn back |
| Combat | hunt, the floor's boss, retreat share, moves by hand | gear, belt, skills | doctrine, formations, support |
| Knowledge | none | read, tell, write and copy guides | bought rumours |

Missing, rather than only unoffered: a name, a gender and a temperament of the player's own choosing
(a new person keeps those of the place they take). A rest taken in a labyrinth is a camp, and is offered as one.
