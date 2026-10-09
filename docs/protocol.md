# Controllers and lockstep

Every player is driven by a **controller**. There are two kinds in world
state, and they share one interface:

```rust
pub enum Controller {          // part of World state (hashed)
    Heuristic,                 // agent::decide: deterministic cognition (agents.md)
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
constant in the crate (`26`); every observation carries it as `protocol`.

`SelfStatus.armor` contains five named optional equipment records: `head`,
`torso`, `arms`, `legs`, and `shield`. Empty slots are null. `Act::Equip { item }`
uses the item's authored armor slot and replaces only that slot; the other pieces
remain equipped. The battle engine applies each piece's actual body-part coverage.

Proposed and active item offers describe their kind, tempering, durability, author
and guide fact keys in `CommitmentStatus::offered_items`. A loan includes its named
item before custody transfers, so either controller can evaluate what the book
teaches against the recipient's own knowledge. Loan metadata follows the existing
commitment visibility rules.

No model-driven controller exists. Anything that can turn an `Observation`
into a `Turn` can drive a player.

## 1. Lockstep

- The scheduler processes events strictly in `(time, seq)` order on one thread.
- When an `External` player's wake comes up, the simulation **blocks** until that
  controller submits a valid `Turn`. Nothing else happens in the world meanwhile.
- Only one decision can ever be pending, so multiple external players need no
  coordination: they simply take turns in event order.
- There are no timeouts in the simulation; a harness may impose budgets.

## 2. Observation

What an external controller receives at each decision point. Native heuristic
agents borrow an `AgentView` of the same subjective fields; external controllers
receive an owned `Observation` for serialization.

**Views carry ids, not names.** References in observations and turns are bare typed
IDs, serialized as JSON numbers: `"location": 3`, `"kind": 5`, `"leader": 17`
and `"members": [17, 23]`. Protocol version 8 removes the single-field
`{ "id": ... }` wrappers and their Rust named-wrapper types. Presentation looks
names up (`World::player_name`, `content.<kind>[id].name` in the loaded pack).
Beliefs carry no text. The strings that remain are the player's own `self.name`,
the names of combatants in a fight request and descriptive text (quest, offer,
memory and journal descriptions).

The observation includes the player's inventory, skills, policy, persistent
mind, local perception, outcomes, beliefs, relationships, inbox, commitments,
offer opportunities and, while a fight waits, the fight (§4). Beliefs and
relationships are bounded; heuristic and external controllers receive the same
subjective decision state. The mind retains at most one recent shock,
identified by the player's own chronicle event and time, so career review can
cite an actual near-death or wealth loss. It reveals no other player's private
shocks. `self.knowledge_sales_this_week` counts the player's completed paid
fact/guide exchanges in the current calendar week (`floor(day / 7)`), once per
exchange regardless of the number of topics or books. The count resets with
the week and reveals no other player's sales.

`self.conditions` lists what the person is carrying for now, in the order it was
taken on: each a condition `kind`, the `grade` it is held at (1 to 5; always 1 for a
condition that has no grades) and `until`, the minute it runs out. `self.habits`
lists what has some hold on them, ascending by `kind`, each with its `level` (0 to
1000). Both are bare ids into the pack's `conditions` and `habits` tables.
`self.stress_shaken` is the person's own threshold: what they are carrying can move
it. Protocol version 9 adds these two lists.

`map` is the person's own map ([knowledge-and-social.md §1](knowledge-and-social.md#what-is-a-belief-and-what-is-not)):
`places`, the places they have stood in, ascending, and `ways`, every way they have seen
from an end, found or walked, each `{ from, to, minutes, open }` in the pack's order.
`open` is as they last saw it: a way that was barred may have opened since, and if they
have heard so it is a `route` belief beside the map. None of the map is a belief; a
place or a way they have only been told of is one. Protocol version 19 adds `map` and
removes `self.visited_locations`, which was the same list of places.

Each of `relationships` carries what the person knows of the other as a person in the
world: `seen`, where they were last seen or heard of and when (`{ at, time }`, or
`null`); `dead`, that they are known to be dead; and `occupation`, the career they are
held to follow (or `null`). Nothing of the kind is told of anyone the person has no
relationship with, and no belief says it. Protocol version 20 adds these three fields
with the removal of the fact kinds `player-location`, `player-alive` and
`player-occupation`.

The example is abridged: `self` also carries `injuries`, `stress`,
`stress_shaken`, `conditions` and `habits`, and the observation carries `mind`, `beliefs`, `relationships`,
`opportunities` and `battle`; `map.ways` is cut to one way. `a2_protocol::Observation` is the complete contract.

```json
{
  "protocol": 20,
  "run_end": null,
  "time": { "day": 6, "minute_of_day": 580 },
  "self": {
    "id": 17, "name": "Haru", "alive": true, "level": 7, "xp": 140, "xp_next": 1000,
    "hp": 312, "hp_max": 480, "fatigue": 410, "col": 655, "knowledge_sales_this_week": 2,
    "location": 3,
    "weapon": { "item": 3021, "kind": 5, "plus": 2, "durability": 61 },
    "skills": [ { "slot": 0, "skill": 0, "proficiency": 214 } ],
    "inventory": [ { "item": null, "kind": 12, "qty": 9, "plus": 0, "durability": 0 } ],
    "party": { "id": 44, "suspended": false,
               "leader": 17,
               "members": [ 17, 23, 61 ],
               "next_action": { "hunt": { "hours": 3 } } },
    "raid": null,
    "policy": { "potion_below": 450, "retreat_below": 250, "tavern_talk": 2, "share": "guarded", "fights": "habit", "encounters": "avoid-stronger" }
  },
  "last_outcome": {
    "action": { "hunt": { "hours": 3 } }, "minutes": 210, "encounters_won": 4,
    "damage_taken": 288, "potions_used": 1, "col": 74, "xp": 940, "loot": [],
    "learned": [ { "fact": { "kind": 0, "a": 4, "b": 0 }, "value": 1,
                   "confidence": 1000, "source": "observed", "learned": 8580, "last_confirmed": 8580, "hops": 0 } ],
    "events": [ "saved" ]
  },
  "map": { "places": [ 0, 2, 3 ], "ways": [ { "from": 3, "to": 4, "minutes": 40, "open": true } ] },
  "here": {
    "location": 3,
    "inn": null,
    "players": [ { "player": 23, "level": 6, "missing_parts": [], "party": 44, "raid": null,
                   "weapon": { "item": 4000, "kind": 5, "plus": 1, "durability": 61 } } ],
    "vendors": [], "quest_givers": [], "landmarks": [],
    "routes": [ { "to": 2, "minutes": 20 }, { "to": 4, "minutes": 40 } ]
  },
  "inbox": [
    { "id": 912, "from": 40, "time": 8640,
      "content": { "proposal": { "exchange": {
        "give": { "goods": [ { "col": { "amount": 90 } } ] },
        "want": { "goods": [ { "items": { "kind": 12, "qty": 9 } } ] },
        "at": 2, "window": { "start": 8640, "end": 8760 } } } },
      "via": null }
  ],
  "commitments": [],
  "failures": []
}
```

A belief's `source` is `"observed"`, `{ "told": { "source": 23 } }`
or `{ "guide": { "author": 23, "item": 3021 } }`. The player's chronicle is not
pushed every turn: the text client's `journal` command reads it on request.

`run_end` is the public terminal notification: `"floor-cleared"`, `"all-dead"`,
`"stalled"`, or `null` while the run continues. A player's death is separately
reported by `self.alive = false`; its local perception then has no current
players, vendors, quests or routes. A controller stops submitting turns after
its death or a terminal notification.

Own party and raid rosters list their members by id and include the leader's
committed `next_action`, when there is one. They never reveal another group's
plan. A party's `suspended` flag preserves membership during a raid while
ordinary party actions are suspended. Persistent goals expose their origin and
abandonment timers; intention steps retain bound actions and repetition
conditions so the same subjective state supports every controller. A repeat
step's `until` is a registered `a2_base::Condition`, serialized as its kebab-case
name; unknown condition names are rejected when decoding observations.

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

- `acts`: up to `MAX_ACTS_PER_TURN` (32) instant acts, applied **in order**. An
  oversized turn from an active player applies no acts and starts no action;
  its rejection updates only the player's failure feedback. Each act is validated
  against truth when it is applied; a failing act has no effect, produces a
  `Failure`, and does not stop the acts after it.
- `tell` without a `value` shares what the teller holds, a belief or something their
  map shows; with a `value` it asserts that value, which is a lie if it differs from
  what they hold. Lies are only accepted for fact kinds with `lie-allowed`. A `tell`
  with no `facts` is an introduction: nothing is asserted, the two have spoken, and
  each keeps of the other what they do. Every `tell` that succeeds also passes what
  the two know of the people both know
  ([knowledge-and-social.md §4](knowledge-and-social.md#news-of-people)).
- `propose` and `tell` may carry `via`: the offer storylet that produced them
  ([STORYLETS.md](STORYLETS.md)). It identifies the authored offer behind
  the message and consumes its cooldown after successful application. `apply`
  checks that the offer exactly matches the sender's view and submitted act,
  else `invalid-params`.
- `action`: exactly one time-consuming verb, or `wait`. If it fails
  validation, the failure is added to the view and the **same controller is
  asked again at the same instant** (acts already applied stay applied). After
  3 consecutive invalid actions the action becomes `wait(30 min)`. This rule is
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
message or wake. Raid formation follows accepted
sign-ups and actual attendance. `use` takes `kind: ItemKindId` and consumes one
stackable consumable; stack entries have no unique item id, so their observation
`item` is `null`. Equipment and guide references use `ItemId`.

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
   exactly), `allies` and `enemies` (each as perceived: id, name, kind, coarse
   health, out, distance, engaged, guarding, open, visibly hurt parts), `intents`
   (blows they can see coming, and how much of each they can read) and `options`
   (up to 48: an ability name, a target and the `aims` it may take).
2. **The answer** is a `Turn` whose action is `battle-move { option, aim }`: an
   index into `options`, and an aim from that option's `aims` (omitted or `null`
   when the blow cannot be aimed). While a fight waits, every act fails and every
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
no causal random state and is returned in ascending player ID order. Shared travel still requires the same
active episode. Membership alone does not make anyone visible.

Visible local players disclose only their current party and raid ids alongside
public equipment, level and any parts plainly gone. These memberships reveal no
distant players, other group rosters, or private intentions.

The observation includes the player's own map (the places stood in, in id order, and
the ways known) and their explored locations in id order (a place learned about is not
a place stood in; exploration records completed searches at their actual location). Local perception contains the visible inn's fee
and coverage duration, local vendors' buyback quotes for the player's inventory,
and repair and upgrade quotes for their weapons (upgrade quotes include the
required materials and the advertised success chance); these are absent when no
such service is visible and reveal no distant vendors or inventories. Accepted and
completed quests stay in `self.quests` away from their giver, with the known
location, required material and quantity, and reward. Active commitments summarize
only unique items explicitly offered in their proposal (kind, condition, public
author metadata); offered guides list fact keys, never unread fact values.

Everything an external player can learn about the world it learns the way any
player does: by being there, by being told, by reading. There is no way to ask
for truth.

## 6. The text client (`worldlab play`)

```
worldlab play --as <PLAYER> [--json] [--seed N] [--content DIR] [--players N] [--overlay FILE]
              [--battle-content DIR] [--battle-text DIR] [--day-cap DAYS] [-o RUN_DIR]
```

`--as` names the external player by id or unique name; the other flags are the run
options ([worldlab.md §2](worldlab.md#2-commands)). With `-o` the session is saved
as a run directory (`inputs.log` included), so `verify` and `trace` work on it.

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
  last seen and on what day, and that they are dead. `tell <player>` alone is an
  introduction. A nested
  protocol value (a proposal, an action, an opening's act) is shown in its compact
  JSON, which is what a command takes back. A `TurnReport` reads `Done.` or names
  each act and action that did not happen.
- **For a program** (`--json`): every observation, inspection, journal and
  `TurnReport` as pretty-printed JSON exactly as the protocol carries it (ids, not
  names; thousandths, not words). The prompt line is the same in both forms.

Commands take what the protocol takes in either form: `set-policy` thresholds are
thousandths (`400` is 40%).

Every other command maps one-to-one to an act or an action (`help` lists them with
their descriptions; the argument forms are in `crates/worldlab/src/client.rs`).
Acts queue; an action sends the queued acts and itself as one `Turn` and prints the
`TurnReport` (`act_failures`, `action_failure` under `--json`):

```
> reply 912 accept
> tell 23 location-exists 4
> hunt 3h
```

Locations, item kinds, quests, skills and fact kinds are given by name or id;
players by id (or by name for someone in view). A fight's choice is `battle-move
<option> [aim]` (also `move`). The session ends on `quit`, at end of input or at
the day cap, and prints the final world hash.

### External replay check

`experiments/external_replay.py` verifies the external input path locally, with no
model or network calls. Run it with a worldlab binary built from the source being
verified:

```sh
python3 experiments/external_replay.py --worldlab target/release/worldlab \
  --content content --output runs/external-replay-final
```

The output directory must be new (`--seed`, default 42, and `--player`, default 17,
choose the session). The script drives `worldlab play --json` with the copied binary: it
checks that `look` leaves the observation unchanged, submits four shared `Turn`
objects (the first reapplies the observed policy and waits, the rest alternate
travel with waiting), accepts only successful reports, and quits at a pending
decision. It then checks the four framed inputs, runs `worldlab verify` on the
saved run, and checks that `worldlab trace` over the same window reproduces the
submitted turns with successful results. `report.json` records the code and content
fingerprints and the final hash; the transcript, stderr, binary, trace and run
files keep the evidence.

This finite checkpoint verifies the external input-log replay. It does not
claim a completed life, a floor clear, or qualitative controller evaluation.
The resolver and replay tests separately cover the death boundary, where
same-minute survivor decisions must remain pending.

## 7. Failures fed back to controllers

Resolvers and `apply` report structured failures: `TargetUnavailable`,
`NotAtLocation`, `NotAllowedHere`, `UnknownRoute`, `InsufficientCol`,
`MissingItems`, `MissingSkill`, `WeaponBroken`, `PartyFull`, `BossEngaged`,
`LieNotAllowed` and `InvalidParams`. Heuristic agents receive them in
`Observation.failures` and replan; external controllers receive them in the
observation. Failures are also the most common trigger for belief correction:
trying to reach a smith who has died teaches you that the smith has died.

## 8. Reflexes and policy

Some choices happen *inside* an episode, where no controller is consulted:
when to drink a potion, when a party leader calls a retreat, which tavern
conversations a player has, what they let slip in them, and whether a fight
waits for them. These are **reflexes**, and they work the same for every
player:

```rust
pub struct Policy {
    pub potion_below: Permille,     // HP fraction at which to drink
    pub retreat_below: Permille,    // HP fraction (any member) at which a led group retreats
    pub tavern_talk: u8,            // conversations wanted per session (0–4)
    pub share: ShareMode,           // Open | Guarded | Secretive
    pub encounters: EncounterPolicy, // AvoidStronger | TakeWeaker | AlwaysFight
    pub fights: FightMode,          // Habit (a fight never waits) | ByHand (each choice is asked for)
}
```

- Heuristic players derive their `Policy` from traits at each daily review.
- External players start with a default policy (`tavern_talk` 1, `share`
  open, `fights` habit, thresholds from the tuning block) and change it with
  the act `set-policy`. A `tavern_talk` above 4 is `invalid-params`. Tavern
  sharing follows the same `share` rules for every controller: Open allows
  eligible held facts; Guarded withholds secrecy ≥ 300 even from friends;
  Secretive allows only reputation, and of people says only who has died. Held values
  are shared unchanged, including misinformation. The resolver never
  fabricates a value: lying requires an explicit `tell` with a supplied `value`.
- What two people who talk pass each other of the people they know follows the same
  `share`: everything, or for Secretive only deaths.

This keeps "no protagonist exceptions" honest: the human has the same
reflexes as everyone else, and controls them through the same verb set.

Encounter policy is a shared reflex, updated through `set-policy` and returned
in `SelfStatus.policy`. With the drop, the party follows its leader’s policy:
`avoid-stronger` declines stronger creatures, `take-weaker` declines equal or
stronger ones, and `always-fight` enters. The default is `avoid-stronger`.

## Social/psychological contract (version 27)

Beliefs project `EvidenceStatus` and `retained_confidence`. Known lineage and observation time survive Tell, guides and paid information; `cite_source` defaults true on an assertion and can be set false. Auditor lineage is excluded. Relationships project four reliability domains and aggregate kept/broken counts. Nerve state projects bounded loss-specific records and support availability. Acute response recovery is chronicled as `nerve-recovered`.

`SetRomanticPreference` and `SetSupportAvailability` configure private willingness. Marriage proposals carry `exclusive`. Marriage roles are `first_spouse` and `second_spouse`, independent of gender. Reconciliation names an accusation `incident`; agreeing to it supplies contact, while `ForgiveIncident` is a separate unilateral judgment. The client commands are `romantic-preference any|men|women|none`, `support-availability available|unavailable`, and `forgive-incident EVENT`.

Protocol 27, pack 52 and snapshot 47 explicitly reject older incompatible data. There is no migration that fabricates observations, support history or consent. Existing run files retain format 15 but must carry their matching packs, executable and snapshots.
