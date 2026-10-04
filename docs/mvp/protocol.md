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
([D6](../DECISIONS.md), [CLAUDE.md](../../CLAUDE.md) invariant 5).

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

```json
{
  "time": { "day": 6, "clock": "09:40" },
  "self": {
    "id": 17, "name": "Haru", "level": 7, "xp": 812, "xp_next": 1960,
    "hp": 312, "hp_max": 480, "fatigue": 410, "col": 655,
    "location": "horunka-forest",
    "weapon": { "item": 3021, "kind": "small-sword", "plus": 2, "durability": 61 },
    "armor": { "item": 3022, "kind": "leather-coat" },
    "skills": [ { "skill": "combat", "proficiency": 214 }, { "skill": "searching", "proficiency": 133 } ],
    "inventory": [ ["boar-hide", 9], ["wolf-fang", 3], ["healing-potion", 1] ],
    "party": { "id": 44, "leader": 17, "members": [17, 23, 61] }
  },
  "last_outcome": {
    "verb": "hunt", "minutes": 210,
    "kills": [ ["little-nepent", 11], ["dire-wolf", 3] ],
    "damage_taken": 288, "potions_used": 1,
    "loot": [ ["wolf-fang", 2] ], "col": 74, "xp": 410,
    "learned": [ { "fact": "location-exists", "args": ["hidden-hollow"], "value": true } ],
    "events": [ "Taro (61) fell to 6% HP and survived." ]
  },
  "here": {
    "players": [ { "id": 23, "name": "Mei", "level": 6, "weapon": "small-sword", "plus": 1 } ],
    "vendors": [], "quest_givers": [], "landmarks": [],
    "routes": [ { "to": "horunka", "minutes": 20 }, { "to": "hidden-hollow", "minutes": 40 } ]
  },
  "inbox": [
    { "id": 912, "from": 40, "kind": "proposal",
      "proposal": { "kind": "exchange", "give": [["col", 90]], "want": [["boar-hide", 9]],
                    "where": "horunka", "window": ["d6 18:00", "d6 20:00"] } }
  ],
  "commitments": [],
  "failures": []
}
```

Beliefs, relationships and the player's own chronicle are large, so they are
fetched on demand rather than pushed every turn (see the MCP tools below).

## 3. The `Turn`

```json
{
  "acts": [
    { "reply": { "proposal": 912, "accept": true } },
    { "tell": { "to": 23, "facts": [ { "fact": "location-exists", "args": ["hidden-hollow"] } ] } },
    { "tell": { "to": 40, "facts": [ { "fact": "zone-danger", "args": ["hidden-hollow"], "value": 9 } ] } }
  ],
  "action": { "hunt": { "hours": 3 } }
}
```

- `acts`: zero or more instant acts, applied **in order**. Each act is validated
  against truth when it is applied; a failing act has no effect, produces a
  `Failure`, and does not stop the acts after it.
- `tell` without a `value` shares the teller's own belief; with a `value` it
  asserts that value, which is a lie if it differs from the teller's belief.
  Lies are only accepted for fact kinds with `lie-allowed`.
- `action`: exactly one time-consuming verb, or `wait`. If it fails
  validation, the failure is added to the view and the **same controller is
  asked again at the same instant** (acts already applied stay applied). After
  3 consecutive invalid actions the action becomes `wait(30 min)`. This rule is
  identical for heuristic and external controllers: a heuristic agent sees the
  failure, marks its plan step failed and replans, so it does not loop, and the
  cap guarantees termination either way.
- Party members submit turns too. While in a party (or raid), a member's
  `action` is ignored — the leader's action drives the group — but the member's
  acts apply, including `leave-party`.

Verb names, parameter schemas and descriptions are generated from content
([content-cardinal.md §3](content-cardinal.md#3-the-verb-set-mvp)).

## 4. Input log and replay

Every `Turn` an external controller submits (including ones whose action was
invalid) is appended to `inputs.log` as a postcard frame
`(time, seq, player, attempt, Turn)`. Replaying a run sets the slot's backend to
`Replay`, which returns logged turns in order. If the simulation asks for a
decision that does not match the next frame (different time, seq, player or
attempt), replay stops with a **divergence error** pointing at the frame —
which means the code, content or seed differ from the original run.

Heuristic players are not logged; they are regenerated.

## 5. The MCP server (`aincrad2-mcp`)

Runs a world in-process and exposes one or more external player slots.

```
aincrad2-mcp --content content/floor1 --seed 42 --external 17 --run runs/mcp-42
```

Each MCP session binds to one slot. Tools:

| Tool | Returns |
|---|---|
| `status` | the current observation (§2) |
| `beliefs(kind?, about?, min_confidence?)` | own beliefs: key, value, confidence, source, age |
| `relationships(player?)` | own edges: dimensions and memories, in words |
| `commitments` | own commitments and their states |
| `journal(days?)` | own chronicle entries — the player's biography so far |
| `verbs` | every verb with description and parameter schema |
| `act(turn)` | applies the turn; **blocks** while the world advances to this player's next decision point; returns the new observation (§2), or `Rejected` |

`act` doing "apply and advance" in one call keeps tool use simple for LLMs: one
call is one decision. Everything an MCP agent can learn about the world it
learns the way any player does — by being there, by being told, by reading.
There is no tool that reveals truth.

### Things this server is for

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
> tell 23 location-exists hidden-hollow
> hunt 3h
```

Its existence in the MVP proves the "no protagonist exceptions" rule before any
UI exists. In Phase 1 the browser client replaces it with the same protocol.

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
}
```

- Heuristic players derive their `Policy` from traits at each daily review.
- External players start with a default policy and change it with the act
  `set-policy`. In tavern sessions their shares follow `share` (Open: share the
  top topics; Guarded: withhold facts of secrecy ≥ 300; Secretive: share only
  deaths and reputations). The resolver **never lies on behalf of an external
  player**: lying is only ever an explicit `tell` with a `value`.

This keeps "no protagonist exceptions" honest: the human has the same
reflexes as everyone else, and controls them through the same verb set.
