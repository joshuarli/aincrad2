# Controllers, lockstep, and MCP

Every player is driven by a **controller**. There are two kinds in world
state, and they share one interface:

```rust
pub enum Controller {          // part of World state (hashed)
    Heuristic,                 // agent::decide — deterministic cognition (agents.md)
    External(SlotId),          // a human (text client, later the browser) or an AI agent over MCP
}

pub enum SlotBackend {         // lives in World::external, which is NOT serialized or hashed
    Live(Box<dyn ExternalSource>),   // MCP session, text client, browser UI
    Replay(InputLogReader),          // reads Turns back from inputs.log
}
```

Whether an external slot is live or replaying is a property of the harness,
not of the world, so a replayed run hashes identically to the original.

The simulation asks a controller for a `Turn` when the player reaches a
decision point, giving it an `AgentView`. That is the entire contract. There is
no human-only or AI-only verb, rule or information channel
([D6](../DECISIONS.md), [AGENTS.md](../../AGENTS.md) invariant 5).

## 1. Lockstep

- The scheduler processes events strictly in `(time, seq)` order on one thread.
- When an `External` player's wake comes up, the simulation **blocks** until that
  controller submits a valid `Turn`. Nothing else happens in the world meanwhile.
- Only one decision can ever be pending, so multiple external players need no
  coordination: they simply take turns in event order.
- There are no timeouts in the simulation. Harnesses may impose budgets (e.g.
  max tool calls) outside it.

## 2. Observation: the serialized `AgentView`

What an external controller receives at each decision point. The same structure
backs `AgentView` for heuristic agents; the JSON is a projection of it.

The target shape is below. It follows the wire rules
([STRUCTURE.md §4](../STRUCTURE.md#4-the-contracts)): externally tagged enums,
kebab-case variants, snake_case fields, numeric IDs, no 64-bit integers.
**In observations every entity reference is an `{ "id", "name" }` pair** so
humans and LLMs can read it; in turns, references are bare IDs. The Rust type
(`a2_protocol::Observation`) is versioned independently of the compiled pack.
Protocol version 2 adds the player's inventory, skills, policy, persistent mind,
local perception, outcomes, beliefs, relationships, inbox, commitments and
offer opportunities. References in observations carry typed IDs and names;
commands continue to use bare typed IDs. The mind retains at most one recent
shock, identified by the player's own chronicle event and time, so career review
can cite an actual near-death or wealth loss. It reveals no other player's private
shocks. `self.knowledge_sales_this_week` counts the player's completed paid
fact/guide exchanges in the current calendar week (`floor(day / 7)`), once per
exchange regardless of the number of topics or books. The count resets with
the week and reveals no other player's sales.

```json
{
  "protocol": 2,
  "run_end": null,
  "time": { "day": 6, "minute_of_day": 580 },
  "self": {
    "id": 17, "name": "Haru", "alive": true, "level": 7, "xp": 140, "xp_next": 1000,
    "hp": 312, "hp_max": 480, "fatigue": 410, "col": 655, "knowledge_sales_this_week": 2,
    "location": { "id": 3, "name": "Horunka Forest" },
    "visited_locations": [ { "id": 3, "name": "Horunka Forest" } ],
    "explored_locations": [],
    "weapon": { "item": 3021, "kind": { "id": 5, "name": "Small Sword" }, "plus": 2, "durability": 61 },
    "armor": { "item": 3022, "kind": { "id": 9, "name": "Leather Coat" }, "plus": 0, "durability": 80 },
    "skills": [ { "slot": 0, "skill": { "id": 0, "name": "Combat" }, "proficiency": 214 } ],
    "inventory": [ { "item": null, "kind": { "id": 12, "name": "Boar Hide" }, "qty": 9, "plus": 0, "durability": 0 } ],
    "quests": [],
    "party": { "id": 44, "suspended": false,
               "leader": { "id": 17, "name": "Haru" },
               "members": [ { "id": 17, "name": "Haru" }, { "id": 23, "name": "Mei" }, { "id": 61, "name": "Taro" } ],
               "next_action": { "hunt": { "hours": 3 } } },
    "raid": null,
    "policy": { "potion_below": 450, "retreat_below": 250, "tavern_talk": 2, "share": "guarded", "fights": "habit" }
  },
  "last_outcome": {
    "action": { "hunt": { "hours": 3 } }, "minutes": 210, "encounters_won": 4,
    "damage_taken": 288, "potions_used": 1, "col": 74, "xp": 940,
    "loot": [ { "item": null, "kind": { "id": 13, "name": "Wolf Fang" }, "qty": 2, "plus": 0, "durability": 0 } ],
    "learned": [ { "fact": { "kind": 0, "a": 4, "b": 0 }, "text": "Hidden Hollow exists", "value": 1,
                   "confidence": 1000, "source": "observed", "learned": 8580, "last_confirmed": 8580, "hops": 0 } ],
    "events": [ "saved" ]
  },
  "here": {
    "location": { "id": 3, "name": "Horunka Forest" },
    "inn": null,
    "players": [ { "player": { "id": 23, "name": "Mei" }, "level": 6, "party": 44, "raid": null,
                   "weapon": { "item": 4000, "kind": { "id": 5, "name": "Small Sword" }, "plus": 1, "durability": 61 } } ],
    "vendors": [], "quest_givers": [], "landmarks": [],
    "routes": [ { "to": { "id": 2, "name": "Horunka" }, "minutes": 20 },
                { "to": { "id": 4, "name": "Hidden Hollow" }, "minutes": 40 } ]
  },
  "inbox": [
    { "id": 912, "from": { "id": 40, "name": "Ren" }, "time": 8640,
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

Version 2 includes bounded beliefs and relationships in each observation so the
heuristic and external controller receive the same subjective decision state.
The MCP tools also filter these records on demand. The player's chronicle is
fetched on demand rather than pushed every turn (see the MCP tools below).
The example above illustrates the local-perception portion; the generated
observation schema is the complete wire contract.

`run_end` is the public terminal notification: `"floor-cleared"`, `"all-dead"`,
`"stalled"`, or `null` while the run continues. A player's death is separately
reported by `self.alive = false`; its local perception then has no current
players, vendors, quests or routes. A controller stops submitting turns after
its death or a terminal notification.

Own party and raid rosters include named members and the leader's committed
`next_action`, when there is one. They never reveal another group's plan.
A party's `suspended` flag preserves membership during a raid while ordinary
party actions are suspended. Persistent goals expose their origin and
abandonment timers; intention steps retain bound actions and repetition
conditions so the same subjective state supports every controller.

From M5 the observation also lists `opportunities`: the offer storylets that
match *this player's* view right now, each with its cast and the act it would
submit (e.g. "ask Taro to escort you to Tolbana for 100 col"). Heuristic agents
choose among exactly the same matches; for external players they are
suggestions they can submit, edit or ignore.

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
it). The second `tell` is a lie if Haru doesn't believe the Hollow's danger is 9.

- `acts`: up to `MAX_ACTS_PER_TURN` (32) instant acts, applied **in order**. An
  oversized turn from an active player applies no acts and starts no action;
  its rejection updates only the player's failure feedback. Each act is validated
  against truth when it is applied; a failing act has no effect, produces a
  `Failure`, and does not stop the acts after it.
- `tell` without a `value` shares the teller's own belief; with a `value` it
  asserts that value, which is a lie if it differs from the teller's belief.
  Lies are only accepted for fact kinds with `lie-allowed`.
- `propose` and `tell` may carry `via`: the offer storylet that produced them
  ([STORYLETS.md](../STORYLETS.md)). It identifies the authored offer behind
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

Monetary Pay amounts, individual Col goods and aggregate Col in each proposal
bundle must not exceed `i32::MAX`. Aggregate validation runs before mutation;
splitting an excessive payment into smaller entries does not bypass the limit.

Verb names, parameter schemas and descriptions are generated from content
([content-cardinal.md §3](content-cardinal.md#3-the-verb-set-mvp)).

Version 2 also adds the instant `announce-raid` act with `boss`, `at` and
`window` fields. It establishes a meeting before other players send
`raid-signup` proposals to the organizer. An announcement is a player action;
raid formation follows accepted sign-ups and actual attendance.

The `use` act in version 2 takes `kind: ItemKindId` and consumes one stackable
consumable. Stack entries have no unique item ID; their observation `item`
field is `null`. Equipment and guide references continue to use `ItemId`.

## 4. Input log and replay

Every `Turn` an external controller submits (including ones whose action was
invalid) is appended to `inputs.log` as a postcard frame
`(time, seq, player, attempt, Turn)`. Replaying a run sets the slot's backend to
`Replay`, which returns logged turns in order. If the simulation asks for a
decision that does not match the next frame (different time, seq, player or
attempt), replay stops with a **divergence error** pointing at the frame —
which means the code, content or seed differ from the original run.

Heuristic players are not logged; they are regenerated.

### Fights that wait for a choice

A fight is resolved inside the episode that meets it, and for anyone who leaves
fighting to habit that is all there is to say. For a player who decides for
themself it has to stop and ask. The design, in four statements:

1. **The question is an ordinary pending decision.** When an episode that meets
   things is about to end and someone living in the group decides for themself,
   the episode is first tried on a copy of the world. If a fight in it reaches one
   of that player's decisions with no choice to play, the copy is thrown away,
   nothing has happened, and the world stops with the usual pending decision for
   that player plus `pending_battle`: which fight, who they are in it, and the
   exact `CombatView` the engine built for the decision. The observation carries it
   as `battle`, a `BattleRequest`: the player's own state exactly, everyone else as
   they perceive them, the blows they can see coming, and up to 48 `options` by
   ability name and target.
2. **The answer is a `Turn`.** Its action is `battle-move { option, aim }`: an index
   into `options`, and an aim from that option's `aims` when the blow can be aimed.
   While a fight waits no act is taken and no other action is accepted
   (`not-allowed-here`); a choice that was not offered is `invalid-params` and the
   question stands. Outside a fight `battle-move` is refused. A third refusal lets
   habit take the choice, as a third refusal elsewhere lets time pass.
3. **Choices are replayed, not resumed.** Each accepted choice is appended to the
   world's `battle_inputs` for that episode and the episode ends again from its
   start: every fight in it is resolved from its `Setup` with the choices made so
   far, until one needs another or the episode completes. Then the choices are
   dropped, except that a kept fight stores its own. The engine is deterministic,
   so this is the same fight each time; it means a world never holds a half-run
   battle, a snapshot taken mid-fight is an ordinary snapshot, and the input log
   needs no new frame type.
4. **Past the decider, there is one path.** The engine is given a `Deciders` that
   answers with habit for some combatants and with the stored choices for others.
   It validates, begins and resolves every intent the same way and never learns
   which kind it was given (`the_engine_never_names_a_kind_of_controller`).

The input log is unchanged: battle moves are turns, logged with the time and
sequence of the episode's end, and replay matches them like any others.

## 5. The MCP server (`a2-mcp`)

Runs a world in-process and exposes one external player slot per stdio session.

```
a2-mcp --content content/floor1 --seed 42 --external 17 --run runs/mcp-42
```

The stdio server supports the MCP `2025-11-25` initialization lifecycle,
with one JSON-RPC message per line and diagnostics on stderr. Clients send
`protocolVersion`, `capabilities` and `clientInfo` when initializing.
Tool input schemas are generated from Rust and committed alongside the
observation schema. Enum variants without parameters use JSON strings;
variants with parameters use objects with one variant-name key. Malformed messages and unknown methods produce JSON-RPC
errors; malformed tool arguments are rejected before turn submission.
Typed turns that fail simulation validation retain failure feedback in the
next observation. See the
[MCP lifecycle specification](https://modelcontextprotocol.io/specification/2025-11-25/basic/lifecycle).

Visible local players disclose only their current party and raid IDs alongside
public equipment and level. These memberships reveal no distant players,
other group rosters, or private intentions.

The observation includes the player's own visited and explored locations in
ID order. Travel history distinguishes visited places from locations merely
learned about; exploration history records completed searches at their actual
location, separately from arrival.
Local perception also contains the visible inn's fee and coverage duration,
local vendors' buyback quotes for the player's inventory, and repair/upgrade
quotes for their weapons. Upgrade quotes include required materials and the
advertised success chance. These quotes are absent when no corresponding
local service is visible; they reveal no distant vendors or other inventories.
Accepted/completed quests stay in `self.quests` away from their giver, retaining
the known location, required material and quantity, and reward. Active commitments
summarize only unique items explicitly offered in their proposal: item kind,
condition and public author metadata. Offered guides list fact keys, never
unread fact values.

Each MCP session binds to one slot. Tools:

| Tool | Returns |
|---|---|
| `status` | the current observation (§2) |
| `beliefs(kind?, about?, min_confidence?)` | own beliefs: key, value, confidence, source, age |
| `relationships(player?)` | own edges: dimensions and memories |
| `commitments` | own commitments and their states |
| `journal(days?)` | own chronicle entries — the player's biography so far |
| `verbs` | every verb with description, duration/fatigue bounds and parameter schema |
| `act(turn)` | applies the turn; **blocks** while the world advances to this player's next decision point; returns the new observation (§2), including any failures |

`act` doing "apply and advance" in one call keeps tool use simple for LLMs: one
call is one decision. Everything an MCP agent can learn about the world it
learns the way any player does — by being there, by being told, by reading.
There is no tool that reveals truth. The server writes the compiled pack,
initial and final snapshots, a framed input log including rejected turns,
chronicle, propagation and story matches, and compiled-code/content fingerprints into
`--run`. The directory must be new; missing parent directories are created.
`worldlab verify <directory>` checks the saved replay.

### Things this server is for

These model-driven trials are optional research. MVP verification uses
deterministic scripted external turns and exact input-log replay; it does not
require a paid model or an MCP life trial.

1. **API validation.** If a capable model cannot play a coherent life with
   these tools, the verb set or the observation is wrong. Transcripts show which
   information or verbs it kept looking for.
2. **Comparison.** Insert 1–5 LLM players into a 100-player seed and compare
   outcomes and biographies against heuristic players with similar traits
   (blind lineup in [worldlab.md](worldlab.md#8-evaluation)).
3. **Benchmark mode (later).** Runebench-style tasks scored from the final
   world: survive the clear; be on the clearing raid; finish with the most col;
   own a +5 weapon; become a known smith (≥ N players believe you are one).
   Scores reported as a percentile against heuristic players.

## 6. The text client (`worldlab play`)

```
worldlab play --as 17 --seed 42
```

A REPL over the same protocol: prints the observation in readable form and
accepts commands that map one-to-one to acts and actions:

```
> look
> beliefs location-exists
> reply 912 accept
> tell 23 location-exists "Hidden Hollow"
> hunt 3h
```

Its existence in the MVP proves the "no protagonist exceptions" rule before any
UI exists. In Phase 1 the browser client replaces it with the same protocol.

Run the local external replay verification with a binary built from the source
being verified and the corresponding content directory:

```sh
python3 experiments/external_replay.py --worldlab target/release/worldlab \
  --content content/floor1 --output runs/external-replay-final
```

The output directory must be new. The script copies the binary into it, reads
the player's observations through `worldlab play`, checks that `look` leaves
the observation unchanged, and submits four shared `Turn` objects. The first
turn reapplies the player's observed policy and waits; subsequent turns alternate
travel along a visible route with waiting. It accepts only successful turn
reports, checks that the clock advanced, and quits at a pending external
decision. It then checks the four framed inputs, runs the copied binary's
`verify` command against the saved checkpoint, and checks that its replay trace
contains the exact submitted turns and successful results. `report.json` records the exact
code/content fingerprints and matching final hash; `transcript.jsonl`, stderr,
the copied binary, replay trace, and the run files preserve the evidence. No model or network
calls are involved.

This finite checkpoint verifies the external input-log replay requirement.
It does not claim a completed life, a floor clear, or qualitative controller
evaluation. The separate resolver/replay regression checks the death boundary
where same-minute survivor decisions must remain pending.

## 7. Failures fed back to controllers

Resolvers and `apply` report structured failures (`TargetUnavailable`,
`NotAtLocation`, `InsufficientCol`, `PartyFull`, `BossEngaged`,
`UnknownRoute`, `WeaponBroken`, …). Heuristic agents receive them in
`AgentView.failures` and replan; external controllers receive them in the
observation. Failures are also the most common trigger for belief correction:
trying to reach a smith who has died teaches you that the smith has died.

## 8. Reflexes and policy

Some choices happen *inside* an episode, where no controller is consulted:
when to drink a potion, when a party leader calls a retreat, which tavern
conversations a player has, and what they let slip in them. These are
**reflexes**, and they work the same for every player:

```rust
pub struct Policy {
    pub potion_below: Permille,     // HP fraction at which to drink
    pub retreat_below: Permille,    // HP fraction (any member) at which a led group retreats
    pub tavern_talk: u8,            // conversations wanted per session (0–4)
    pub share: ShareMode,           // Open | Guarded | Secretive
    pub fights: FightMode,          // Habit (a fight never waits) | ByHand (each choice is asked for)
}
```

- Heuristic players derive their `Policy` from traits at each daily review.
- External players start with a default policy and change it with the act
  `set-policy`. Tavern sharing follows the same `share` rules for every
  controller: Open allows eligible held facts; Guarded withholds secrecy ≥ 300
  even from friends; Secretive allows only deaths (`player-alive = 0`) and
  reputation. Held values are shared unchanged, including misinformation. The
  resolver never fabricates a value: lying requires an explicit `tell` with a
  supplied `value`.
- Before the gossip topic budget, local perception suppresses positive survival
  and current-location reports about visibly present non-traveling players.
  Remote reports, traveling-player reports and deaths remain eligible.

This keeps "no protagonist exceptions" honest: the human has the same
reflexes as everyone else, and controls them through the same verb set.
