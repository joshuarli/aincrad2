# Controllers and lockstep

Every player is driven by a **controller**. There are two kinds in world
state, and they share one interface:

```rust
pub enum Controller {          // part of World state (hashed)
    Heuristic,                 // a2_agent::decide_view: deterministic cognition (agents.md)
    External(u16),             // a human at the text client, or scripted inputs; the number is a slot
}
```

`World::setup_external(player, slot)` turns a living player into an external
one. The turns an external controller submits are appended to
`World::input_log` (§4). The log is part of the saved world, so a replayed run
hashes identically to the original.

The simulation asks a controller for a `Turn` when the player reaches a
decision point, giving it an `Observation`. That is the entire contract. There is
no human-only or AI-only verb, rule or information channel
([D6](DECISIONS.md), [AGENTS.md](../AGENTS.md) invariant 5).

The contract is the plain Rust types of `crates/protocol` (`a2-protocol`): `Turn`,
`Act`, `Action`, `Failure`, `TurnReport`, `Observation`, with `serde` derives for
JSON and postcard. The wire rules and the table of formats are in
[STRUCTURE.md §4](STRUCTURE.md#4-the-contracts). `PROTOCOL_VERSION` is a
constant in the crate (`38`), bumped on any breaking change; every observation
carries it as `protocol`. Nothing is migrated across versions.

No model-driven controller exists. Anything that can turn an `Observation`
into a `Turn` can drive a player.

## 1. Lockstep

- The scheduler processes events strictly in `(time, seq)` order on one thread.
- When an `External` player's wake comes up, the world stops with that decision
  pending until the controller submits a `Turn`. Nothing else happens in the world
  meanwhile.
- Only one decision can ever be pending, so multiple external players need no
  coordination: they simply take turns in event order.
- There are no timeouts in the simulation; a harness may impose budgets.

## 2. Observation

What an external controller receives at each decision point. Native heuristic
agents borrow an `AgentView` of the same subjective fields; external controllers
receive an owned `Observation` for serialization.

**Views carry ids, not names.** References in observations and turns are bare typed
IDs, serialized as JSON numbers: `"location": 3`, `"kind": 5`, `"leader": 17`
and `"members": [17, 23]`. Presentation looks names up (`World::player_name`,
`content.<kind>[id].name` in the loaded pack). Beliefs carry no text. The strings
that remain are the player's own `self.name`, the names of combatants in a fight
request and descriptive text (quest, offer, memory and journal descriptions).

The observation holds `self` (the player's own state), `mind`, `here` (local
perception, §5), `last_outcome`, `map`, `beliefs`, `relationships`, `inbox`,
`commitments`, `opportunities`, `failures` and, while a fight waits, `battle` (§4).
Beliefs and relationships are bounded; heuristic and external controllers receive
the same subjective decision state.

- **`self`** carries body, purse, equipment, skills, inventory, quests, party and raid,
  policy (§8), and the person's own domains: injuries, stress, conditions and habits,
  nerve, sheet, making, larder, pack and belt, home, leisure, medicine, whimsy (journal,
  ways of life, known moments, keepsakes), romance, band or guild, crime mark, fame rung
  and the local Registry board when one is posted here. `self.armor` has five named
  optional equipment records, `head`, `torso`, `arms`, `legs` and `shield`; empty slots
  are null. `self.knowledge_sales_this_week` counts the player's completed paid
  fact/guide exchanges in the current calendar week (`floor(day / 7)`), once per
  exchange regardless of the number of topics or books.
- **`self.registry.reviews`** lists the reviews standing on the notice board where the
  person stands, one a keeper, ascending by `keeper`: the `critic` who posted it, the
  `stars` (1 to 5) and the `day`. A town's board shows them even when no name is registered
  there; they come down when they have stood the patronage rules' `review-stands` days.
  **`self.larder.last_counter`** is the last meal the person had at a counter while it may
  still be reviewed: `keeper`, the dish `kind`, its `grade` and the `day`. Both are absent
  from an older observation (`tests/conformance/patronage.json`).
- **`self.making.apprenticeships`** lists the apprenticeships the person is in, as master
  or as apprentice (at most one of each): the agreement that opened it (`term`), `master`,
  `apprentice`, `skill`, the `fee` a lesson costs, `began`, `ends`, the `lessons` given and
  the day of the last (`last_lesson_day`). Nobody else's terms are shown
  ([knowledge-and-social.md](knowledge-and-social.md#lessons-and-apprenticeships)).
- **`self.conditions`** lists what the person is carrying for now, in the order it was
  taken on: each a condition `kind`, the `grade` it is held at (1 to 5; always 1 for a
  condition that has no grades) and `until`, the minute it runs out. **`self.habits`**
  lists what has some hold on them, ascending by `kind`, each with its `level` (0 to
  1000). Both are bare ids into the pack's `conditions` and `habits` tables.
- **`self.making.plots`** lists the garden plots the person may work, ascending by
  `plot`: their home's garden and their guild halls' (wherever they stand), every plot a
  crop of theirs stands in, and the town allotments where they stand. Each has its place
  `at`, its `area` in beds, its `soil`, the `rent` an allotment asks for one crop (0 for a
  garden of their own) and the `crop` standing in it, if any: `crop`, `owner`, `sown`,
  `ready` (the minute it is ripe), `tended` (the minute it was last seen to) and `care`
  (permille). Someone else's crop in a plot they may use is shown and cannot be worked.
  `self.stress_shaken` is the person's own threshold: what they are carrying can move it.
- **`self.nerve`** gives the owner their level, highest and armed levels, tests and
  marks, timers (poor sleep by day, `no_rest_until` by minute, collapse, wandering,
  light), whether they will be confided in (`support_available`), and their bounded
  loss-specific records. Another person's nerve shows only as an appearance band (§5).
- **`self.larder`** is the pantry (ascending by kind, then grade), the dishes of the last
  meals (latest first), what has been drunk since midnight, and `remembered`: at most
  three meals the person remembers, newest first, each `{dish, memory, event, recalled}`.
  `memory` is `{"with-loved": {"loved": id}}` (cooked with someone loved at the table),
  `{"after-boss": {"boss": id}}` (the first meal cooked after a boss they fought fell) or
  `{"cook-off-won": {"feast": id}}` (the dish that won a feast's cook-off);
  `event` is the chronicle event that told it and `recalled` whether it has been eaten
  again for what it remembers (fixture `tests/conformance/larder-status.json`).
- **`self.making`** is stocks, parts, known recipes (ascending), what stands until it is
  ready, and `handed_down`: the home recipes family taught the person, in the order
  taught, each `{recipe, from, event, hands, cooked}`; such a recipe may be cooked
  without its craft slotted (the `make` resolver and the model's `can_follow` agree on it).
- **`mind`** holds traits, career, goals with their origin and abandonment timers, and
  the intention with its bound steps, so the same subjective state supports every
  controller. A repeat step's `until` is a registered `a2_base::Condition`, serialized
  as its kebab-case name; unknown condition names are rejected when decoding. The mind
  retains at most one recent shock, identified by the player's own chronicle event and
  time, so career review can cite an actual near-death or wealth loss.
- **`map`** is the person's own map
  ([knowledge-and-social.md §1](knowledge-and-social.md#what-is-a-belief-and-what-is-not)):
  `places`, the places they have stood in, ascending, and `ways`, every way they have
  seen from an end, found or walked, each `{ from, to, minutes, open }` in the pack's
  order. `open` is as they last saw it: a way that was barred may have opened since, and
  if they have heard so it is a `route` belief beside the map. None of the map is a
  belief; a place or a way they have only been told of is one.
- **`beliefs`** each carry the fact, value, confidence, `retained_confidence`, source,
  times and hops, and an `EvidenceStatus`: known origin and observation time, the
  latest receipt and up to four earlier ones, up to four supporting roots, and a
  repetition count. Known lineage and observation time survive Tell, guides and paid
  information. A belief's `source` is `"observed"`, `{ "registry": { "location": 4 } }`,
  `{ "told": { "source": 23 } }` or `{ "guide": { "author": 23, "item": 3021 } }`.
  Lineage known only to auditors is never projected.
- **`relationships`** each carry affinity, trust, respect, familiarity, friendship,
  vivid memories, four reliability domains (information, craft, care, promise), counts
  of routine promises kept and broken, and the number of fights fought on the same
  side. They also carry what the person knows of the other as a person in the world:
  `seen`, where they were last seen or heard of and when (`{ at, time }`, or `null`);
  `dead`, that they are known to be dead; and `occupation`, the career they are held
  to follow (or `null`). Nothing of the kind is told of anyone the person has no
  relationship with, and no belief says it.
- **`commitments`** describe proposed and active item offers in `offered_items` (kind,
  tempering, durability, author and guide fact keys). A loan includes its named item
  before custody transfers, so either controller can judge what a book teaches against
  the recipient's own knowledge. Offered guides list fact keys, never unread values.

The example is abridged: `self` also carries the domains listed above, the observation
carries `mind`, `beliefs`, `relationships`, `opportunities` and `battle`, `here` also
carries `crime` and `life`, and `map.ways` is cut to one way. `a2_protocol::Observation`
is the complete contract.

```json
{
  "protocol": 38,
  "run_end": null,
  "time": { "day": 6, "minute_of_day": 580 },
  "self": {
    "id": 17, "name": "Haru", "alive": true, "level": 7, "xp": 140, "xp_next": 1000,
    "hp": 312, "hp_max": 480, "fatigue": 410, "col": 655, "knowledge_sales_this_week": 2,
    "location": 3,
    "weapon": { "item": 3021, "kind": 5, "plus": 2, "durability": 61, "grade": 0 },
    "skills": [ { "slot": 0, "skill": 0, "proficiency": 214 } ],
    "inventory": [ { "item": null, "kind": 12, "qty": 9, "plus": 0, "durability": 0, "grade": 0 } ],
    "party": { "id": 44, "suspended": false,
               "leader": 17,
               "members": [ 17, 23, 61 ],
               "next_action": { "hunt": { "hours": 3 } } },
    "raid": null,
    "policy": { "potion_below": 450, "retreat_below": 250, "tavern_talk": 2, "share": "guarded",
                "fights": "habit", "encounters": "avoid-stronger", "lodging": "bunk" }
  },
  "last_outcome": {
    "action": { "hunt": { "hours": 3 } }, "minutes": 210, "encounters_won": 4,
    "damage_taken": 288, "remedies_used": 1, "col": 74, "xp": 940, "loot": [], "learned": [],
    "events": [ "saved" ]
  },
  "map": { "places": [ 0, 2, 3 ], "ways": [ { "from": 3, "to": 4, "minutes": 40, "open": true } ] },
  "here": {
    "location": 3,
    "inn": null,
    "players": [ { "player": 23, "level": 6, "missing_parts": [], "party": 44, "raid": null,
                   "weapon": { "item": 4000, "kind": 5, "plus": 1, "durability": 61, "grade": 0 } } ],
    "vendors": [], "quest_givers": [], "landmarks": [],
    "routes": [ { "to": 2, "minutes": 20, "fee": 0 }, { "to": 4, "minutes": 40, "fee": 0 } ],
    "barred": []
  },
  "inbox": [
    { "id": 912, "from": 40, "time": 8640,
      "content": { "proposal": { "exchange": {
        "give": { "goods": [ { "col": { "amount": 90 } } ] },
        "want": { "goods": [ { "items": { "kind": 12, "qty": 9 } } ] },
        "at": 2, "window": { "start": 8640, "end": 8760 } } } },
      "via": null, "appeal": 0 }
  ],
  "commitments": [],
  "failures": []
}
```

The player's chronicle is not pushed every turn: the text client's `journal` command
reads it on request.

`run_end` is the public terminal notification: `"floor-cleared"` (the highest built
floor's boss has fallen), `"all-dead"`, `"stalled"`, or `null` while the run continues.
A player's death is separately reported by `self.alive = false`; its local perception
then has no current players, vendors, quests, landmarks or routes. A controller stops
submitting turns after its death or a terminal notification.

`self.counter` is the counter the person keeps, if any: where it stands, its kind and
posted menu, the places left in the shift under way (none when they are not keeping it),
what it has served and taken since it opened, and at a bar the rumours posted for sale. It
is absent from observations that predate counters.

`self.larder.signature` is the dish the person's own cooking is called by, once diners they
served at a counter or a table have praised one enough (`signature-praise` servings of at least
`signature-grade` that did them no harm, more than any other of theirs); absent before that and
in observations that predate it. Who else's dish carries their name is a belief
(`signature-dish`, the cook as its argument and the dish as its value), learned by being served
it by its cook or told it.

`self.larder.houses` lists the counters the person has been served at, ascending by keeper, at
most four: the `keeper`, the `visits` (servings ordered there), the `last_day` of one, and
whether they `left` it after a meal there made them ill. When full, the least visited counter
not left (then the one longest unvisited) makes room. A diner served at one keeper's counter
the pack's `regular-visits` times is that house's regular: both remember it, and the keeper
comes to hold a `home-dish` belief about them (the dish of the pack nearest the food of home on
their sheet, where the pack cooks one). The fixture is `tests/conformance/larder.json`.

Own party and raid rosters list their members by id and include the leader's
committed `next_action`, when there is one. They never reveal another group's
plan. A party's `suspended` flag preserves membership during a raid while
ordinary party actions are suspended.

`opportunities` lists the offer storylets that match *this player's* view right
now, each with its cast and the act it would submit (for example, ask Taro to
escort you to Tolbana for 100 col). The simulation computes them for a living
player while the run continues. Heuristic agents choose among exactly the same
matches; for external players they are suggestions they can submit, edit or
ignore.

## 3. The `Turn`

```json
{
  "acts": [
    { "reply": { "message": 912, "accept": true } },
    { "tell": { "to": 23, "facts": [ { "fact": { "kind": 0, "a": 4, "b": 0 }, "value": null } ], "via": null } },
    { "tell": { "to": 40, "facts": [ { "fact": { "kind": 2, "a": 4, "b": 0 }, "value": 9 } ], "via": null } }
  ],
  "action": { "hunt": { "hours": 3 } }
}
```

This is exactly what `a2_protocol::Turn` serializes to (a wire-format test pins
it, and `tests/conformance/*.json` fixtures round-trip). The second `tell` is a
lie if Haru doesn't believe the Hollow's danger is 9.

- `acts`: up to `MAX_ACTS_PER_TURN` (32) instant acts, applied **in order**. A turn
  with more acts, or from a player busy in an episode of their own, applies nothing
  and fails with `invalid-params`. Each act is validated against truth when it is
  applied; a failing act has no effect, produces a `Failure`, and does not stop the
  acts after it.
- `tell` without a `value` shares what the teller holds, a belief or something their
  map shows; with a `value` it asserts that value, which is a lie if it differs from
  what they hold. Lies are only accepted for fact kinds with `lie-allowed`. Each
  assertion's `cite_source` (default `true`) says whether the teller passes on where
  they had it. A `tell` with no `facts` is an introduction: nothing is asserted, the
  two have spoken, and each keeps of the other what they do. Every `tell` that
  succeeds also passes what the two know of the people both know
  ([knowledge-and-social.md §4](knowledge-and-social.md#news-of-people)).
- `propose` with a `meal` proposal (`{ "meal": { "dish": 412, "at": 3, "window": { … } } }`,
  `tests/conformance/meal.json`) asks the recipient to the proposer's table at `at` to one
  serving of `dish`, a cooked dish the proposer holds there. It is made only to someone at
  the same table and is refused (`not-allowed-here`) for a dish the proposer knows harms,
  food that keeps (`invalid-params`) or one not held (`missing-items`). It can be agreed to
  only while both are still at that table and the serving is still held; otherwise the reply
  fails `target-unavailable` and the offer lapses at the end of its window, wronging nobody.
  Agreed, the serving passes to the guest and is eaten there at once, and both are warmed by
  it. A guild hall's table needs no proposal: its mess serves members a member's pot there.
- `enter-cook-off {kind, grade}` presents a cooked serving the player holds at the cook-off
  of the town where they stand, on a feast day that holds one, before it is judged, once a
  day; the dish's recipe is put to the cooking bout with the player's own skill, and the
  serving stays theirs for the feast. Off a feast day, out of town, after the judging or a
  second time it fails `not-allowed-here`; without the serving, `missing-items`.
  Agreed, the serving passes to the guest and is eaten there at once: the host remembers having
  fed the guest (`hosted-meal`) and the guest, the warmer of the two, having been fed
  (`hosted-me`); a meal the host owed the guest is told as `meal-returned` instead of
  `hosted-meal`. A guild hall's table needs no proposal: its mess serves members a member's pot there.
- `propose` and `tell` may carry `via`: the offer storylet that produced them
  ([STORYLETS.md](STORYLETS.md)). It identifies the authored offer behind
  the message and consumes its cooldown after successful application. `apply`
  checks that the offer exactly matches the sender's view and submitted act,
  else `invalid-params`.
- `action`: exactly one time-consuming verb, or `wait`. If it fails
  validation, the failure is added to the view and the **same controller is
  asked again at the same instant** (acts already applied stay applied). After
  3 consecutive invalid actions the player waits 30 minutes. This rule is
  identical for heuristic and external controllers: a heuristic agent sees the
  failure, marks its plan step failed and replans, so it does not loop, and the
  cap guarantees termination either way.
- Party and raid followers submit turns too. Their acts apply first. A
  nonzero `wait` acknowledges the leader's group action without scheduling a
  separate episode; any other action returns `not-allowed-here`. Zero-minute
  `wait` is invalid. After `leave-party` releases membership, the same turn's
  action is validated normally as the player's own episode.

The verb set (the `Action` and `Act` variants, and the proposal kinds) is in
[content-cardinal.md §3](content-cardinal.md#3-the-verb-set-mvp); the text client's
`help` prints each verb with its description. `Action::BattleMove` (§4) is the one
action that exists only while a fight waits.

Monetary Pay amounts, individual Col goods and aggregate Col in each proposal
bundle must not exceed `i32::MAX`. Aggregate validation runs before mutation;
splitting an excessive payment into smaller entries does not bypass the limit.

`announce-raid` (`boss`, `at`, `window`) establishes a meeting before other players
send `raid-signup` proposals to the organizer. Each applicant can request a
particular call once, including when the organizer refuses it; a later call
allows a new request. Duplicate requests fail with `invalid-params` and send no
message or wake. Raid formation follows accepted sign-ups and actual attendance.
`use` names a remedy by `kind` and `grade` and may name someone here as `on`;
stack entries have no unique item id, so their observation `item` is `null`.
Equipment and guide references use `ItemId`. `equip` puts a piece of armor in its
authored slot and replaces only that slot.

Counters (a house, a street stall, or a town's bar) are one shared shape for food and drink.
`open-counter` (`kind`: `house`, `stall` or `bar`; `menu`: lines of an item `kind` and a
`price`) opens one where the actor stands, in place of any they kept: a house in their own
home there when it has a kitchen and a shopfront, a stall in a town for the pack's daily
pitch, a bar in a town for someone with mixing slotted. Lines are cooked dishes (at a house
or stall; a stall's no dearer than the pack's cap) and drinks (at a bar, or at a house whose
keeper mixes); the menu is kept ascending by kind, at most the pack's lines, and nothing the
keeper knows harms may be on it (`harmful-food`). `post-menu` replaces the menu and prices,
`close-counter` closes it. The action `keep-counter` (`hours`, 1 to 6) is the keeper's shift:
only while it runs, at the counter's place, does the counter serve, and its places are the
pack's diners an hour for each hour kept. `order` (`keeper`, `kind`, `grade`) buys one
serving there and eats or drinks it at once: it is refused whole (`target-unavailable` when
the counter is not being kept or its shift is full, `missing-items` when the keeper has no
serving of that kind and grade, `insufficient-col`, `invalid-params` off the menu or above a
stall's grade, `harmful-food` when the keeper knows it harms, and the refusals of `consume`).
The price passes from diner to keeper. Two diners for the last serving: whichever's turn is
applied first has it. A drink on the menu of a counter that pours (a bar, or a house whose
keeper mixes) that the keeper holds none of at the grade asked, and that is mixed to order (a
drink of the mixing craft made at once at a kitchen without a cask), is mixed in the order
from the keeper's makings: checked as `make` checks it with the counter as the station (no
fee), it must come out at the grade asked (`missing-items` otherwise, or without the makings;
`missing-skill`; `not-allowed-here` for a keeper too drunk to work), and it takes the places
of the shift its minutes do (`target-unavailable` when fewer are left). An order at a bar is a
word with the bartender: once a day the two talk, a regular may let slip to the keeper something
they keep to themself, and the keeper tells the drinker something they hold that their share
policy allows and they do not sell (knowledge-and-social.md §4).

A bar also sells rumours. `post-rumours` (`rumours`: lines of a `fact` key and a `price`)
sets the rumours the bar the actor keeps sells, where they stand: at most the pack's
`rumour-lines`, one line a fact, each a fact they hold (a belief at the pack's assumption
confidence or more, or their map) of a kind with a price, at a price of at least one col, and
nothing they were paid to keep quiet about (`invalid-params` otherwise, or at a counter that is
not a bar); an empty list clears them. `buy-rumour` (`keeper`, `fact`) buys one at the bar
being kept where the buyer stands: the price passes to the keeper and the buyer is told the
fact as any telling is told, so its value is learned only now; it takes a place of the shift.
Refused whole: `target-unavailable` when the bar is not being kept, its shift is full, the fact
is not posted or the keeper no longer holds it, `insufficient-col`, `not-at-location`.
`make-song` (`subject`, `deed`) makes a song, in a safe town whose tavern holds sessions, of a
deed of `subject`'s the actor holds at the pack's assumption confidence or more: refused with
`not-allowed-here` elsewhere, and `invalid-params` for their own deed, one that weighs less than
the pack's `song-weight`, one the town already sings of that person, or a second song within
the pack's `song-days`. Every session of the town's tavern sings it: everyone there but the
subject is told the deed. A counter closes when its keeper travels from it, dies, loses the home
a house stands in, or cannot pay a stall's next day.

`review` (`keeper`) posts on the notice board of the town where the actor stands a rating
of that keeper's counter, by the last meal the actor had there: its stars are the meal's
grade. It is refused `not-allowed-here` outside a town or to someone with a crime mark, and
`invalid-params` when the actor has had no meal at that counter within the pack's
`review-days`. A meal is reviewed once; a later review of the same house on that board
replaces the one standing. Those present learn the keeper's `well-reviewed` or
`ill-reviewed` deed when the stars praise or pan the house, and those who read the board
later learn it at their daily review.

A soup kitchen is the guild work `soup-kitchen` (`build-work`, as any other work): where a
guild keeps one lit, its daily meal also lays places for those outside the guild who are in
want (holding less than the pack's `alms-below` col), poorest first,
as many as the work's places; on a cold day it lays them for whoever comes in.

An `exchange` whose window opens after it is agreed is an order: its giver may give goods
they do not yet hold. A graded gathered ingredient (a fish, a forage or countryside find,
game, garden produce) may be awaited this way as well as made goods, and is met by the
grade asked or a better one, the lowest such the giver holds. What a shop sells is never
awaited.

Private willingness is set by acts and read by nobody else: `set-support-availability`
says whether the person will be confided in (refusing is no betrayal), and
`set-romantic-preference` (`any`, `men`, `women`, `none`) whom they would court. A
`marriage` proposal carries `exclusive`; a marriage names its spouses `first_spouse`
and `second_spouse`, independent of gender. A `reconcile` proposal names the
accusation `incident` it is about, and agreeing to it supplies contact;
`forgive-incident` is a separate, one-sided judgment.

A town's tavern ([agents.md](agents.md), *Taverns*) shows to anyone in the town as
`here.life.tavern`: its `keeper`, the `guild` it belongs to (none is neutral ground), the
weekly `rent` asked of a keeper, its `standing` (per mille), its `rooms` and how many are
still to be let tonight (`rooms_free`), the `events` of today's sessions (`slot`,
`pastime`), what this person may run up on the tab here now (`credit`) and whether the
house turns them away (`barred`). A keeper sees the house they keep as `self.keeps`: town,
since when, rent and the day it is paid to, two weeks of `takings`, the `short_weeks`
behind them, whom they let run a tab (`credit`) and the regular crowd with their
evenings. `keep-tavern` takes on the house of the town the actor stands in when nobody
keeps it, paying the first week's rent (`target-unavailable` if it is kept,
`invalid-params` for someone who keeps one already); `leave-tavern` gives it up.
`tavern-credit` (`patrons`) sets whom the keeper lets run a tab (no duplicates, not the
keeper, the living, at most `tab-patrons`). `run-tab` (`amount`), in the town while its
keeper is there, has the keeper stand the actor up to their `credit`: col passes at once
and the actor holds an open `pay` commitment to the keeper, `at` the town, whose window
opens the next morning and closes after `tab-days`; it settles and breaks as any `pay`
does (`not-allowed-here` without credit or with a tab open, `invalid-params` beyond it,
`target-unavailable` when the keeper is away or cannot stand it). `tavern-guild` (`guild`) gives the
house to the guild the keeper belongs to (`invalid-params` for a keeper in no guild of
level 1 or more, or when the house is already so); with `false` it makes the house neutral
ground. A guild's house refuses `hang-out` (`not-allowed-here`) to a member of a guild at
feud with it.

## 4. Input log and replay

Every `Turn` an external controller submits (including ones whose action was
invalid) is appended to `World::input_log` as
`InputRecord { time, seq, player, attempt, turn }`. The log is part of the
saved world. A run directory stores it as `inputs.log`, a sequence of
length-prefixed postcard frames; loading a run refuses an `inputs.log` that
differs from the final snapshot's log.

Replaying a run (`World::replay`, `worldlab verify`) marks the players named in
the log as external and feeds the logged turns back in order. If the simulation
asks for a decision that does not match the next frame (different time, seq,
player or attempt), replay stops with a **divergence error** naming the frame,
which means the code, content or seed differ from the original run.

Heuristic players are not logged; they are regenerated.

### Fights that wait for a choice

A fight is resolved inside the episode that meets it; for anyone who leaves
fighting to habit that is all there is to say. A player whose policy says
`fights: by-hand` is asked at each of their decisions in a fight. How the fight
stops, is asked about and resumes is in
[BATTLE.md, "A fight played by hand"](BATTLE.md#a-fight-played-by-hand). What the
protocol carries:

1. **The question** is an ordinary pending decision. The player's observation
   carries `battle`, a `BattleRequest`: `encounter`, `actor` (their own id in the
   fight), `tick`, `self` (their gauges, statuses, hurt parts, morale and band,
   exactly, with any orders in force and a switch offered to them), `allies` and `enemies` (each as perceived: id, name, kind, coarse
   health, out, distance, engaged, guarding, open, visibly hurt parts and the postures they can see), `intents`
   (blows they can see coming, and how much of each they can read) and `options`
   (complete groups of an ability, exact `sources`, and a `u32` `target_group`
   into the request's shared `target_groups`; each target has individual part
   choices and `aims`). Sources contain a `u32` actor-local
   ability instance, generation, clock, physical part and actual hand allocation.
   An intent's optional `detail` contains the observed clock, physical part and
   grip count. Another actor's private ability instance and incarnation are absent;
   a hidden stowed item cannot change that actor's visible source description.
   The outer intent `clock` is optional too: a covered or unheard emitting source
   has no public clock identity. Exact internal tracking is never projected.
   Equal target sets are shared; choices are never truncated at 48 or 65,536.
2. **The answer** is a `Turn` whose action is `battle-move { option, instance, target, aim }`.
   `option` and `instance` are `u32`; the selected actor `target` is `u16` or
   `null` for a self-only move. The instance must belong to that option, and the
   target and optional aim must belong to its target list. There is no default
   source. An omitted or `null` aim selects an ordinary uncalled move. While a fight waits, every act fails and every
   other action is refused (`not-allowed-here`); a choice that was not offered is
   `invalid-params` and the question stands. Outside a fight `battle-move` is
   `not-allowed-here`. A third refusal lets habit take the choice.
3. **The log is unchanged.** Battle moves are turns, logged with the time and
   sequence of the episode's end. The world never holds a half-run battle, so a
   snapshot taken mid-fight is an ordinary snapshot.

Only an external controller is asked; a heuristic player whose policy says `by-hand`
fights by habit.

## 5. What the observation shows

Native and external controllers share local attention. Physically visible living
companions in active groups, friends, current commitment and obligation peers,
and unread-message senders remain in view. Other visible people are sampled up
to the authored `local-attention-strangers` capacity (currently 32). The sample
uses a keyed observer/day draw, repeats for unchanged visible company, consumes
no causal random state and is returned in ascending player ID order. Shared travel
still requires the same active episode. Membership alone does not make anyone visible.

A visible person shows only what can be seen: level, age, gender, equipped weapon,
parts plainly gone, the state of their wounds, their party, raid and band or guild
ids with any guild rank, a spouse, a crime mark, how their nerve looks (a band, and
whether they have asked to turn back). None of it reveals distant players, other
group rosters or private intentions.

On a feast day that holds a cook-off, `here.life.leisure.cook_off` shows the town's cook-off
while it is open: the minute it is judged (`judged_at`), how many have entered and whether the
player has; it is absent elsewhere and after the judging.

Local perception contains the visible inn's fee and coverage duration, local
vendors' stock, buyback quotes for the player's inventory, and repair and upgrade
quotes for their weapons (upgrade quotes include the recipe and the advertised
success chance); the routes out of here with their minutes and fees, and the ways
that can be seen and are barred (with the boss that bars them, if one does); the
crime board; and daily life here (weather, waters, bulk prices, beds and dwellings,
stations, pastimes, who tends the hurt, the game of the place that is in season with
the head left of each, `life.game: [{game, head}]`, absent from an older observation, and the counters being kept here, each with its
keeper, kind, the servings on its menu the keeper has with their grade, count and price,
`mixed` marking a drink the keeper does not stock and would mix to order, quoted at the grade
it would come out at and as many as their makings make at it, the places left in the shift,
and at a bar the `rumours` it sells, each a fact key and a price; both absent from an older
observation; and `life.songs`, the songs of the town's tavern, oldest first, each its `subject`,
`deed`, `maker` and the day it was `made`, absent from an older observation). These are absent when no such service is
visible and reveal no distant vendors or inventories. A person with a crime mark sees
a town's services closed to them. Accepted and completed quests stay in `self.quests`
away from their giver, with the known location, required material and quantity, and
reward. `self.explored_locations` lists, in id order, the places where the person
completed a search.

Everything an external player can learn about the world it learns the way any
player does: by being there, by being told, by reading. There is no way to ask
for truth.

## 6. The text client (`worldlab play`)

```
worldlab play --as <PLAYER> [--json] [RUN OPTIONS]
```

`--as` names the external player by id or unique name; the run options are those of
`worldlab run` ([worldlab.md §2](worldlab.md#2-commands)). With `-o` the session is
saved as a run directory (`inputs.log` included), so `verify` and `trace` work on it.

A REPL over the same protocol. Whenever a decision is pending it prints the
observation, then reads one line: a command, or a complete `Turn` as a JSON
object. Inspection commands never advance the clock:

```
look                      the observation
status | mind             self, or the mind
map                       places stood in and ways known, with any barred when last seen
beliefs [fact-kind]       held beliefs, optionally of one kind
relationships | messages | commitments
journal [days]            chronicle events the player took part in, with rendered text
help                      the verbs, with their descriptions
quit
```

The client prints in one of two forms; the protocol is the same under both, and a
controller always receives integers.

- **For a person** (the default): the observation in words. Health, fatigue,
  stress, skill proficiency, a habit's hold, a belief's confidence and age, warmth,
  trust and respect, and a quoted chance of success are each the word the pack's
  scale has for the figure ([worldlab.md §9](worldlab.md#words-before-numbers));
  conditions show their title, grade, time left and authored line. Col, counts,
  levels, experience, days, hours, durability and every id a command takes stay
  numbers, and people and places are named with their id beside them. A policy's
  thresholds and what has no scale yet (a trait, familiarity, a goal's progress) are
  percentages. `look` counts the map and the beliefs held; `map` and `beliefs` list them.
  A known person's line ends with what is known of them: their trade, where they were
  last seen and on what day, and that they are dead. A nested protocol value (a
  proposal, an action, an opening's act) is shown in its compact JSON, which is what a
  command takes back. A `TurnReport` reads `Done.` or names each act and action that
  did not happen.
- **For a program** (`--json`): every observation, inspection, journal and
  `TurnReport` as pretty-printed JSON exactly as the protocol carries it (ids, not
  names; thousandths, not words). The prompt line is the same in both forms.

Commands take what the protocol takes in either form: `set-policy` thresholds are
thousandths (`400` is 40%).

Every other command maps one-to-one to an act or an action (`help` lists them with
their descriptions; the argument forms are in `crates/worldlab/src/client.rs`).
Acts queue; an action, or a JSON `Turn` (whose acts follow the queued ones), sends
them as one `Turn` and prints the `TurnReport` (`act_failures`, `action_failure`
under `--json`):

```
> reply 912 accept
> tell 23 location-exists 4
> hunt 3h
```

`tell <player>` alone is an introduction. Locations, item kinds, quests, skills and
fact kinds are given by name or id; players by id (or by name for someone in view). A
fight's choice is `battle-move <option> <source> <target or self> [aim]` (also `move`). Private settings are
`support-availability available|unavailable`, `romantic-preference any|men|women|none`
and `forgive-incident EVENT`. The session ends on `quit`, at end of input or at the day
cap, and prints the final world hash.

### External replay check

`experiments/external_replay.py` verifies the external input path locally, with no
model or network calls. Run it with a worldlab binary built from the source being
verified:

```sh
python3 experiments/external_replay.py --worldlab target/release/worldlab \
  --content content --output runs/external-replay
```

The output directory must be new (`--seed`, default 42, and `--player`, default 17,
choose the session). The script drives `worldlab play --json` with a copy of the
binary for one day: it checks that `look` leaves the observation unchanged, submits
four `Turn` objects (the first reapplies the observed policy and waits, the rest
alternate travel with waiting), accepts only successful reports, and quits at a
pending decision. It then checks the four framed inputs, runs `worldlab verify` on
the saved run, and checks that `worldlab trace` over the same window reproduces the
submitted turns with successful results. `report.json` records the code and content
fingerprints and the final hash; the transcript, stderr, binary, trace and run files
sit beside it.

## 7. Failures fed back to controllers

Resolvers and `apply` report structured failures (`a2_protocol::Failure`):
`target-unavailable`, `not-at-location`, `not-allowed-here`, `unknown-route`,
`route-barred` (the way is there and has not opened), `insufficient-col`,
`missing-items`, `missing-skill`, `weapon-broken`, `party-full`, `boss-engaged`,
`boss-fallen`, `no-room` (nowhere left to keep the thing), `lie-not-allowed`,
`harmful-food` (the actor knows what they would hand on, serve, sell, store, cook with or
eat in company harms whoever eats it) and `invalid-params`. A `TurnReport` lists each failed act by index and the action's
failure; the same failures appear in the next observation's `failures`, where
heuristic agents read them and replan. Failures are also the most common trigger for
belief correction: trying to reach a smith who has died teaches you that the smith
has died.

## 8. Reflexes and policy

Some choices happen *inside* an episode, where no controller is consulted:
when to drink a potion, when a party leader calls a retreat, which tavern
conversations a player has, what they let slip in them, whether to fight what they
saw first, where they sleep away from home, and whether a fight waits for them.
These are **reflexes**, and they work the same for every player:

```rust
pub struct Policy {
    pub potion_below: Permille,      // HP fraction at which to drink
    pub retreat_below: Permille,     // HP fraction (any member) at which a led group retreats
    pub tavern_talk: u8,             // conversations wanted per session (0–4)
    pub share: ShareMode,            // Open | Guarded | Secretive
    pub fights: FightMode,           // Habit (a fight never waits) | ByHand (each choice is asked for)
    pub encounters: EncounterPolicy, // AvoidStronger | TakeWeaker | AlwaysFight
    pub lodging: Lodging,            // Rough | Bunk | Room: where they rest away from a home
}
```

- Every player starts with the same policy: thresholds from the tuning block
  (`default-potion-below`, `default-retreat-below`), `tavern_talk` 1, `share` open,
  `fights` habit, `encounters` avoid-stronger and `lodging` bunk. It changes only
  through the act `set-policy`; a `tavern_talk` above 4 is `invalid-params`.
- Heuristic players derive thresholds, tavern talk, share mode and lodging from their
  traits and circumstances at each decision and submit `set-policy` when it differs.
  They leave `fights` and `encounters` as set.
- Tavern sharing follows the same `share` rules for every controller: Open allows
  eligible held facts; Guarded withholds secrecy ≥ 300 even from friends; Secretive
  allows only reputation, and of people says only who has died. Held values are shared
  unchanged, including misinformation. The resolver never fabricates a value: lying
  requires an explicit `tell` with a supplied `value`.
- What two people who talk pass each other of the people they know follows the same
  `share`: everything, or for Secretive only deaths.
- The encounter policy applies only when a side notices its opponent first, and a
  party follows its leader's: `avoid-stronger` declines a creature whose level is
  above the leader's, `take-weaker` one whose level is equal or above, and
  `always-fight` enters. Members whose own policy was overridden remember it.

This keeps "no protagonist exceptions" honest: the human has the same
reflexes as everyone else, and controls them through the same verb set.

## Live deterministic sessions

The transport-free `a2-runtime::GameSession` is the live controller boundary.
`World::advance_until_external` remains a legacy laboratory mode: it stops the
whole world for one answer. Live sessions settle each decision immediately from
the latest admitted intention or standing behavior, so a disconnected controller
cannot stop other actors. Multiple actors retain independent opportunities.

Hosts call `advance_through(SimInstant, work_budget)` with a permitted simulation
horizon. One work unit is an input, world event, world decision, encounter
admission, encounter occurrence, or encounter decision. Yielding never consumes
simulation time. `SimInstant` encodes `{minute: u32, subminute_millis: u16}`;
fractions must be below 60,000 and addition rejects overflow. Native input
admission checks both input instants and nested plan expiries before recording
the input or consuming its order. World calendars and activity durations remain
integer minutes. A retained encounter uses the explicit
world `battle_tick_millis` value, initially 1,000 milliseconds. Hosts own pacing:
wall-clock changes and process outages supply no permission to advance.

A `NormalizedInput` records `at`, strictly increasing ingress `order`, and
`after`, the session's cumulative causal work ordinal assigned by authoritative
ingress. Clients do not assign that ordinal. It retains the relative position of
an input admitted after earlier events at the same instant. Virtual scenarios
can assign future inputs with `after: 0`; replaying live input logs preserves
their recorded ordinals. At an exact opportunity cutoff, an input assigned before
its settlement can replace the intention. An input admitted after settlement
cannot reopen it. Client timestamps do not resolve cutoff ties.

`SessionInput` contains game authority, never credentials: take control, revoke
control, replace a standing plan, submit a `Turn` for an opportunity, or pause the
realm. Authority generations increase on takeover and revocation. Every queued
turn is checked again at execution. `InputOutcome.stage` distinguishes scheduled
intentions, applied inputs, rejected inputs, and superseded intentions. Applied
turn reports retain ordinary resolver failures. Standing decisions and fallback
reports are retained in the session's decision log as well.
`InputOutcome.result` uses the external JSON tags `{"ok": null}` or
`{"ok": TurnReport}` for success and `{"err": "reason"}` for rejection. Capitalized
tags are rejected. Its Rust `Result` API and postcard variant indices remain unchanged.

A standing plan has an expiry, activity categories, destination scope, exact
permitted instant acts, named commitments, cumulative spending and per-item
resource ceilings, combat policy, mode, and a positive wait/rest fallback.
The modes are live intervention, authorized native autonomy over the same
subjective observation, and seek safety using known places. At most five
activity categories, 64 destinations, 32 instant acts, 32 commitments, and 64
resource ceilings are permitted. Resource kinds cannot repeat. A plan cannot be
replaced after its actor enters committed combat; a control revocation never
cancels a launched attack.

Bounded spending currently supports ordinary shop purchases, personal purse
contributions and bounties, supported free instant acts, waits, lodging, travel,
hunting, exploration, foraging, stalking, and boss/battle decisions. The quote
uses the resolver's prices. Bulk, estate and food purchases, and other operations
without a precise spending quote are rejected explicitly before mutation.
Instant resource use and sales consume per-kind ceilings; live battles receive
only the remaining authorized supplies, and carryover consumption advances the
same cumulative ceilings. Failed instant acts consume no resource allowance.
Plans grant no survival guarantee: observations and native autonomy stay
subjective, while affordability and other world rules are checked on execution.

A group leader needs an external member's current activity authorization before
starting new travel or combat on that member's behalf. A boss attempt additionally
requires the member's named raid-signup commitment. World admission reads a
snapshotted permission projection; session restore checks it against the owning
plans. Safe baseline behavior continues after authority or plan expiry.

Session checkpoints bind the world and all future causal state: fine instant,
causal ordinal, controls, authority generations, plans and cumulative ceilings,
opportunities, future normalized inputs, queued intentions, encounter resource
watermarks, pause state, and retained input/decision logs. `GameSession::digest`
hashes this complete root. `World::hash` alone cannot establish session replay
identity. Diagnostic resident-memory accounting includes collection capacity and
nested command/plan buffers, with the world and immutable packs counted
separately.

Session checkpoint format is `2`. Older session checkpoints are rejected before
world decoding. The format includes the typed owner of each retained encounter:
a world episode or an agreed duel/assault. Both use the same engine snapshots,
subjective choices, resource ceilings, and one-time carryover settlement. Player
fights in live sessions never install the legacy global `Violence.pending` pause.
An active engine owns its participants' combat stress and crossing tests. World
events such as witnessing a death enter that engine as recorded, already-scaled
stress boundaries at the current causal instant. Incremental publication cursors
prevent terminal settlement from applying those changes twice. Owner bindings,
pending boundaries, and publication cursors are checkpointed, including callbacks
while an encounter frame is being published. Post-combat grief uses the ordinary
world nerve rules after the engine relinquishes ownership.
Seek-safety behavior uses the native agent's subjective route search, choosing the
first step toward a known safe place even when recovery requires several hops.
