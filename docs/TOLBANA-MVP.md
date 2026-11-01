# Tolbana MVP: a server-backed 2D JRPG

Living implementation design for the `tolbana-mvp` lane. [The campaign brief](TOLBANA-MVP-BRIEF.md)
owns the goal and the acceptance matrix; this page owns how the code meets it and what is actually
built. [D223](DECISIONS.md#d223--the-tolbana-mvp-is-a-server-backed-2d-jrpg) records the direction.

Status, 2026-10-31: M0 through M8 complete. The 20-person Tolbana realm boots
on the real writer and gateway, claims Kirito as actor 7, lets a second local profile claim another
resident, recovers from a checkpoint, and serves one compiled 48x32 town scene. The Phaser client
walks that scene against the authoritative tile from a release-bound catalog, draws the real people
the observer can perceive with four-direction sprites, inspects a neighbour in a JRPG dialogue
window, holds a supported conversation through the command path, and buys from the general vendor
with pending, applied and refused receipts. Every first appearance takes a distinct walkable tile
near the gate; the world refuses a scene-gated act from outside its three-tile reach when the turn
settles. Two browsers on one realm see each other move, cannot control the other actor, survive a
stale observation, a dropped connection and a writer restart, and reconcile a move saved across a
reload by its receipt. The town is a cohesive pixel-art square with depth-sorted roofs, trees and
props, a compact HUD, contextual prompts and a day/night tint taken from the authoritative clock.
The camera follows the actor at a JRPG scale and keeps them in view above an open dialogue or shop
window. M8 removed the scripted prototype and qualified the nine campaign scenarios; the evidence
is in [TOLBANA-MVP-RESULTS](TOLBANA-MVP-RESULTS.md).

## 1. What the repository already provides

The authoritative core is unchanged and is not forked for the client:

| Piece | What it owns |
|---|---|
| `crates/sim` | `World`: one seeded, hashed, snapshotted state. Players, location, activity, inventory, money, knowledge, relationships, scheduler. |
| `crates/agent` | Heuristic decisions over a subjective `AgentView`; the same `Turn` contract as external controllers. |
| `crates/runtime` | `GameSession`: ordered normalized inputs, authority generations, decision opportunities, checkpoints, replay identity. |
| `crates/server` | `RealmWriter`: durable PostgreSQL journal, receipts, fencing, recovery. `a2-server` hosts one writer. |
| `crates/gateway` | Loopback HTTP transport over the writer bridge. Actor-scoped observations and commands only. |
| `crates/protocol` | Rust wire types (`Observation`, `Turn`, `Action`, `Act`, session inputs). TypeScript is generated from them. |
| `crates/release` / `crates/cardinal` | Immutable six-pack releases and the producer. |
| `packages/sdk` | Generated wire types, raw controller client, offline session host. Not a game engine. |

Relevant current facts:

- `World::spawn` creates exactly `content.population.count` players at `population.start`. The
  authored cast takes the first places; `--players N` truncates to N and fails above the generated
  unique names. A plain `--players 20` is valid, but it yields the first twenty present cast and no
  generated slots because `population.cast` is on and `cast_extended_from` is 200.
- Every player starts at `Body.location` = `population.start`; there is no finer position. Movement
  between locations is `Action::Travel`, an episode with a route, encounters and arrival.
- Local observation is `World::observe`. `here.players` is the attended company, not everyone at a
  location: it is bounded by the `local-attention-strangers` curve (32 at every population) and
  includes required people (friends, party, raid, open commitments, unread senders) first.
- `Observation` carries no scene position and no map geometry. `here` carries vendors, quest
  givers, routes, the inn, and daily-life services for the current `LocationId`.
- The gateway's committed response carries `release`, `actor`, `generation`, `position`, `now`
  (`SimInstant`), the observation and its opportunities. It has no global world view.
- The active client is `client/`, not the removed `game/` prototype. The client renders the
  compiled scene for the observation's location, the observer's own actor and the other actors that
  observation entitles them to see.

## 2. The MVP composition

The MVP is an ordinary Floor 1 release, not a second content tree:

- `mvp/tolbana.kdl` is the only source overlay. It patches `population` to `count 20`,
  `friend-count 0` and `start "Tolbana"`. `friend-count 0` is what makes twenty authored people a
  valid pack at that frozen count; there are no generated friend groups because there are no
  generated slots. The rest of Floor 1 is untouched.
- `make mvp-release` freezes all packs with `a2-cardinal release build content --players 20
  --floors 1 --overlay mvp/tolbana.kdl`. The artifact is `target/mvp/releases/<release-id>`;
  `target/mvp/current` names the release that setup and development use. A built release is never
  replaced in place, so an initialized realm keeps the exact artifact it points at.
- The twenty actors are the first twenty present cast. At this revision that is Agil, Argo, Asuna,
  Coper, Diavel, Lind, Kibaou, Kirito, Klein, Dale, Harry One, Dynamm, Kunimittz, Issin, Lisbeth,
  Nishida, Sachi, Keita, Tetsuo and Sasamaru. Kirito is the claimable seeded actor; his numeric slot
  is resolved from the compiled release, not written into the client.
- Default seed is 1. The development realm is `tolbana-mvp`, its database is the isolated
  `aincrad-tolbana-mvp` PostgreSQL project on `127.0.0.1:55433`, and the gateway listens on
  `127.0.0.1:8787`.
- The human claims an existing actor with the existing durable profile claim (`claim PROFILE ACTOR`
  through the writer, or the equivalent bridge profile operation later). A second local profile also
  claims an existing resident of Tolbana; it never admits a new body. `/join` keeps its admission
  meaning, but admission is capped at the compiled population: a realm whose pack declares twenty
  people refuses the twenty-first with the typed `capacity` refusal. Admission uses the world's own
  candidate, not a test-only mutation and not a client fixture.

`make mvp-setup` initializes the realm, building the release if none exists; `make mvp-dev` starts
the server and gateway; `make mvp-client` exports the scene catalog and starts the client;
`make mvp-smoke` proves the clean realm; `make mvp-claim` claims an existing actor for a profile;
`make mvp-restart` stops and restarts the writer through the supported recovery path;
`make mvp-two-client` drives two browsers against the running realm; `make mvp-shots` captures the
presentation surfaces at the three viewports; `make mvp-purchase` applies a real vendor purchase and
captures it after a refresh; `make mvp-reset` retires only this realm.

The implemented M1 path is:

```sh
make mvp-release
make mvp-setup
make mvp-roster
make mvp-smoke
```

M1 evidence: `a2-cardinal release verify` accepts release
`1296944c…5fd793` with 20 players, one floor and the `mvp/tolbana.kdl` overlay; `a2-server roster`
shows twenty actors in Tolbana, actor 7 (Kirito) external and nineteen heuristic, several already on
their first real activity; the gateway returns a 17 KB actor-scoped observation at protocol 46;
`mvp-smoke` stops and restarts the writer after a checkpoint and recovers at the same release,
population and claim. Artifacts are under `.work/mvp/smoke/`.

M2 evidence: the M2 release embeds scene `tolbana-town` from
`content/floors/1/tolbana-scene.kdl`. The scene is 48x32, has one arrival spawn, six anchors
(`The Bell`, `The Bell Rooms`, `Smithy`, `General Store`, `Grocer`, `Market Cookshop`) and three
route exits (Horunka, East Hills, Town Watch Beat). `a2-server scene` independently revalidates the
digest, targets and BFS reachability from the release the realm is running; `make mvp-smoke` compares
that map digest against `a2-cardinal scene export`. `make mvp-client` builds the Phaser client and
the catalog at 1280x720, 1440x900 and 1920x1080. Screenshots are under `.work/mvp/m2-*.png`.

M3 evidence: the M3 release `2e79bc6f…c879227c` adds authoritative movement at protocol 47, session
format 5 and save format 80. `crates/sim/src/scene_tests.rs` covers pacing, supersession, blocked and
out-of-bounds refusal, death and travel interruption, departure and re-entry at the gate used, a
mid-walk snapshot restoring the same segment and hash, and a tampered presence failing invariants;
`crates/runtime/src/movement_tests.rs` covers the ordered input path, a rejected move as a durable
receipt outcome, supersession in commit order, a mid-walk checkpoint restoring the same digest and
observation, repeated replay equality, two readers agreeing, death, and a move before and after the
control claim. `make mvp-setup` binds Kirito at the first committed instant; `make mvp-smoke` then
walks the actor, checks that two readers agree on the tile, checks that a blocked tile is a rejected
receipt with a reason, and checks that the tile survives a checkpoint and writer restart. Screenshots
at 1280x720, 1440x900 and 1920x1080 are under `.work/mvp-evidence/m3-walk-*.png`.

M4 evidence: the M4 release `d0a7cb9f…c2676f` adds protocol 48, session format 5 and save format 81
with actor-scoped scene actors and their stable appearance. A heuristic actor's real activity walks them, under the same 250 ms segment,
paced and validated path as a human move, to the venue the action names: tavern and inn anchors,
the smithy, the town kitchen or brewhouse, a water bank for a water pastime, a named vendor's stall,
and a dwelling for a tenancy. An activity with no venue leaves them standing; completion,
interruption, travel and death clear the segment they owned. `crates/sim/src/scene_tests.rs` covers
the derived walks, completion and interruption, departure and re-entry, death, perception and stable
appearance; `crates/runtime/src/movement_tests.rs` proves that observing every step does not change
the digest. `make mvp-smoke` asserts the cursor, ordered unique actors, the local-perception subset,
and the authored sprite variant range. Screenshots at 1280x720, 1440x900 and 1920x1080 are under
`.work/mvp-evidence/m4-town-*.png`.

M5 evidence: the M5 release `4749265…4e8d71` adds protocol 49 with named perceived actors, the
supported `tell` and `confide` affordances, the three-tile scene reach and `too-far`. First
appearance now assigns the nearest free tile to the spawn, searched in rings with the starting point
chosen by actor id; a re-entry by a gate keeps the exact exit tile and a standing actor never moves.
`crates/sim/src/scene_tests.rs` (21 passed) covers twenty distinct first tiles within three of the
gate, the same tiles after a snapshot restore, a stall and a dwelling refused across the square, a
person refused and a target that moves before the turn settles, and a scene listing only the social
acts the world supports with the reason it refuses the rest. `crates/runtime/src/movement_tests.rs`
submits a purchase in reach, walks the buyer away before the cutoff, and receives an applied receipt
whose act failure is `too-far`. `make mvp-smoke` asserts unique first tiles, actor names, reach, a
supported social act and the general vendor. In the live realm an Antidote purchase took the purse
from 300 to 260 col and the pantry from none to one only after its applied receipt, and a `tell`
applied and moved Harry One's tie from no record to affinity 10 and familiarity 10. The full a2-sim
suite is 1,336 passed; `make quick` is 333 passed with only the known report baseline failure; the
client bundle is 1,245.21 kB minified and 342.68 kB gzip.
Screenshots at 1280x720, 1440x900 and 1920x1080 are under `.work/mvp-evidence/m5-town-*.png`,
`m5-inspect-*.png` and `m5-buy-*.png`, with the pending purchase and applied social receipt beside
them.

M6 evidence: the M6 release `373f8bfc…4711e` (protocol 49, session format 5, save format 81) runs
two local profiles on one realm. `mvp-kirito` controls Kirito (actor 7); `mvp-guest` claims another
free one of the twenty canonical residents (the closeout run claimed Agil, actor 0). The realm holds
exactly twenty actors before and after the run, two external and eighteen heuristic; `/join` is
refused with `capacity` once the compiled population is present. The two-client harness drives two
headless Chrome contexts through the real Vite client and gateway (`make mvp-two-client`, or
`npm --prefix client run test:two-client`). Each browser sees the other actor exactly once in the
same scene; each walks to a neighbouring tile and the other sees the same authoritative tile; moving
or acting for the other controlled actor is refused `409 stale-control` from both profiles. A reload
keeps the identity, the release and the real tile. A three-tile walk submitted before the client read
its receipt is saved under its request id, survives a reload, reconciles through that receipt and
completes at `(25, 26)`. With every observation in a 1.5 s window replayed from an older envelope,
the view never moved backwards (it ended at identity
position 233); removing the route let the next real observation advance it. Dropping the observation
connection showed the connection error while the last authoritative snapshot stayed drawn; the same
snapshot advanced on reconnect. Restarting the writer through `scripts/mvp/realm.sh restart`
recovered the same profile at the same tile `(25, 26)`, and the other browser saw one presence.
`crates/server/src/bridge.rs` caps admission at the compiled population and refuses a command whose
actor differs from the claimed profile actor; `crates/runtime/src/tolbana_tests.rs` proves the
twenty-person pack refuses a twenty-first; the ignored server drill proves that refusal leaves the
world digest, position and twenty-actor roster unchanged, and `crates/runtime/src/movement_tests.rs`
proves two controlled actors in one scene see each other move and each is projected once.
`make mvp-smoke` passes on the clean twenty-actor realm before the second claim; `realm.sh roster`
lists both external profiles and eighteen heuristic actors. Screenshots at 1280x720, 1440x900 and
1920x1080 are under `.work/mvp-evidence/m6-two-client-a-*.png`, `m6-two-client-b-*.png` and
`m6-recovered-*.png`.

M7 evidence: the client now renders the town as one place rather than a flat tile sheet. Ground
tiles carry deterministic stone, grass and water variants; buildings have ridge-and-eave roofs,
stone walls with windows and doors, and every vendor anchor has a market stall while the other
anchors carry signposts. Roofs, tree canopies, bushes and signs are separate depth-sorted objects,
so an avatar walking behind them is drawn behind them while an avatar in front stays in front.
Avatars have four facings, an idle pose and two walk poses, with stable palettes from the
authoritative appearance variant and the weapon silhouette on the belt or back. Names appear only
for the player, the hovered resident and the selected resident; a gold ring marks the selection.
The camera eases toward the actor, follows at 2x by default, and clamps to the scene bounds at integer
zoom; an open window lifts the actor and moves itself to the top when the bottom edge would cover
them. The HUD keeps the place, the actor's name, a compact health bar and the notification line; the
full inspection facts and col/level/tile readouts are development-only (`?dev=1` or F2).

`client/tests/m8-shots.mjs` captures the town, walk and NPC interaction at 1280x720, 1440x900 and
1920x1080 and checks the camera framing at each size; `client/tests/purchase.mjs` captures an applied
shop purchase and the refreshed session, and `client/tests/two-client.mjs` captures two clients and a
recovered session. At 1440x900 with twenty actors and two claimed residents the client held 60.1 fps,
the observation was 23,411 bytes, and the production bundle is 1,264.23 kB minified (351.19 kB gzip).
The dialogue window draws an original portrait from the actor's appearance, a short observation of
their condition and acquaintance, and the world's offered social acts; the shop window lists the stock, purse and quote
and keeps the same receipt path as M5. The tint is a screen-space shade interpolated from
`Observation.time.minute_of_day`; there is no invented weather and no client clock. Every tile,
prop, avatar and window frame is drawn procedurally in `src/textures.ts`; there are no copied maps,
sprite sheets or font files.

## 3. Ownership boundary

One authoritative world, one owner per fact:

| Fact | Owner | Persisted? | Client sees? |
|---|---|---|---|
| Current `LocationId` | `World::Player.body.location` | yes, hashed | yes, as `self.location` |
| Scene geometry, tile walkability, anchors | compiled content (`SceneDef`) | yes, content fingerprint | yes, as the scene map |
| Current local tile position, facing, motion segment | `World` per player | yes, hashed | yes, in the observer's scene |
| Movement intent, authority generation, ordering | `GameSession` input log | yes, session checkpoint | receipt + next scene |
| Committed position, receipt, durable generation | `a2-server` | yes, PostgreSQL | gateway envelope |
| Camera, zoom, walk cycle, interpolation, particles, HUD | client | no | presentation only |

The scene projection is a pure function of the committed `World`, the observer and the session
instant. It is not a second state store. There is no gateway-side map. The browser never applies
gameplay to canonical state; it renders and submits inputs.

`LocationId` is always resolved through the compiled pack. A scene names its location by content
identity; no numeric location literal appears in client code or in the scene definition. The client
learns its `location` and the scene id from the observation.

## 4. Spatial state

### Authored scene

M2 adds one compiled content entity:

```text
SceneDef {
  id, location, revision,
  width, height,
  tiles, map_digest,        // row-major tile codes and the digest over them
  spawns,                   // named points, each tile + facing
  anchors,                  // typed service points, by content id
  exits                     // points on the scene boundary, by LocationId
}
```

- A scene is authored in KDL under `content/floors/1/` and compiled by Cardinal. IDs are dense; the
  scene's `location` must resolve; every anchor must name an existing vendor, quest giver, tavern,
  inn, dwelling or route; every exit must name an existing location and an existing edge.
- The map identity is the scene's content ID plus a digest over dimensions and tile rows, and it is
  covered by the content fingerprint. The client refuses a scene whose `map` digest or `revision`
  differs from the catalog it loaded. No magic numeric location or map version exists.
- Geometry is grid-based. Tiles are semantic (`floor`, `grass`, `wall`, `water`, `roof`, `door`,
  `gate`, `stall`, `workstation`, `table`, `bed`, `tree`); the client maps a tile code to an atlas
  cell. Tiles never carry gameplay numbers.
- Static geometry blocks. Dynamic actor collision is soft: actors may overlap for spacing, and
  proximity is what gates an interaction. The rule is the same for the human and for simulated
  people.

The M2 scene is `content/floors/1/tolbana-scene.kdl`. Its row strings use `.` floor, `,` grass, `#`
wall, `=` roof, `+` door, `G` gate, `~` water, `s` stall, `w` workstation, `t` table, `b` bed and
`T` tree. Cardinal rejects an unknown character, a wrong row length, an out-of-bounds point, a
blocked spawn or anchor, a duplicate target name, a route that does not leave the scene's location,
a tavern or inn that does not exist, a smith whose vendor is not a smith, a digest that does not
match the tiles, and any spawn, anchor or exit the first spawn cannot reach.

### Navigation

Server-side pathfinding is deterministic:

- Four-neighbour movement in fixed order (north, east, south, west), integer step cost 1.
- Breadth-first search over walkable tiles, bounded by `width * height`; no floats, no hash-order
  iteration, no wall-clock timers.
- Equal-cost ties break by lower `y`, then lower `x` at each expansion, and the reconstructed path
  keeps that order. The same scene and endpoints always produce the same path.
- An unreachable or blocked destination is refused; a stale path is never animated as authoritative.
- If a new valid movement replaces an old one, the old path is no longer used, and its arrival
  instant is not authoritative.

### Motion

Canonical spatial state per player:

```text
ScenePresence { scene, at: TilePoint, facing, motion: Option<SceneMotion>, motion_gen: u32 }
SceneMotion { path: Vec<TilePoint>, started: SimInstant, arrival: SimInstant, generation: u32 }
```

- `a2_base` owns `TilePoint`, `Facing` and `SceneMotion`. Compiled content, world state and the
  controller contract use one definition; the wire does not mirror a second.
- `at` is the last settled tile. While `motion` is present, `path[0] == at` and the position at an
  instant is derived by walking the path with integer millisecond arithmetic; there is no per-frame
  server loop and no event per tile. The arrival instant is captured when the walk is accepted.
- The server paces one tile at 250 ms (`SCENE_STEP_MILLIS`). A walk that arrives is settled into
  `at` and its motion is dropped; a walk still under way keeps its whole segment, so a checkpoint
  resumes the exact path and remaining time.
- `generation` is monotonic per actor through `motion_gen`, including after a walk arrives. A
  superseded walk is dropped from the tile reached at the new command's instant; the old arrival is
  never authoritative.
- Death, world travel (`place_player`), departure from the scene or a world activity that owns the
  body stops the walk at the tile reached. A player is never in Tolbana and travelling elsewhere at
  once.
- `SAVE_FORMAT` is 81 and `SESSION_FORMAT` is 5. `World::hash`, `GameSession::digest`, checkpoint
  recovery and replay include the presence and its motion. Presentation caches (interpolation state,
  camera, particles) are not serialized and never hashed.

## 5. Scene observation

`Observation.scene` is an optional projection:

```text
SceneStatus {
  scene, location, revision, map_digest, cursor, reach,
  self_actor: SceneActor,
  actors: [SceneActor],
}
SceneActor { actor, name, position, facing, motion: Option<SceneMotion>, appearance: SceneAppearance, social: [SceneSocial] }
SceneAppearance { variant, weapon: Option<u8> }
SceneSocial { kind: tell|confide, available, refusal: Option<Failure>, tell: Option<Assertion> }
```

- `actors` is the complete visible set at `cursor`, in ascending actor id. It is drawn from
  `attended_players`: the observer, spouse, party, raid, friends, open commitments, unread mail and
  the authored stranger quota. It is not a world dump, never includes the observer, and two
  observers may legitimately see different sets.
- `position` is the authoritative tile and `motion` the remaining segment at `cursor`. `cursor` is
  the exact instant the projection was read at; a client interpolates from it and replaces its whole
  actor set on every newer snapshot. `appearance` is derived only from actor id, gender, age band and
  the weapon kind on the belt; no trait, belief or intention is read.
- `name` is the handle the observer may read beside a perceived actor. Condition and relationship
  context stay in the ordinary subjective fields (`here.players`, `relationships`) and are joined by
  actor id in the client; the scene projection adds no relationship data of its own.
- `reach` is the Chebyshev distance within which the world accepts a scene-gated act (three tiles).
  `social` lists the supported acts with that actor and the world's own refusal when one is not
  available: `tell` carries the first fact the observer holds that the world would accept, and
  `confide` follows the same trust, cooldown and passive-activity rules as the resolver. The list is
  an answer, not an offer: the client submits through the ordinary turn path and shows the receipt.
- First appearance for an actor with no canonical position assigns the nearest free walkable tile
  to the spawn, searched in rings from the spawn with the starting point chosen by actor id, and
  stores it on the presence. Re-entry by a gate keeps the exact exit tile; a standing actor never
  moves. The client's sub-tile fan is only a readability aid for the rare shared tile.
- Scene-gated acts (vendor trade, telling and confiding) are checked against the actor's canonical
  tile when the turn is applied, on top of world location legality, for every controller in an
  interactive release profile. A queued turn is checked at settlement, so a client that walks away
  after submitting is refused with `too-far`; a client calling from across the square never buys or
  talks.
- A full snapshot per poll is cheap for twenty actors. The cursor makes a stale or replayed poll
  detectable; a client whose scene or cursor moves backwards discards its cached trajectories and
  rebuilds from the next full snapshot.
- The projection is absent when the observer is dead, on the road, or standing where no scene is
  compiled. It names the scene id, location, revision and map digest so the client can refuse a
  catalog that does not match.
- A scene snapshot is coherent with one committed session position. The gateway envelope's
  `position` and `now` are the revision; a newer snapshot replaces an older one. For twenty actors a
  full snapshot per poll is cheap; incremental scene events are added only when measurement shows
  the snapshot cost matters. Actor-scoped lifecycle events and the outbox cursor remain the
  resumption mechanism.
- Reconnect reads the profile and a fresh observation, compares release and map digest, discards the
  cached trajectory, restores the camera from the authoritative position, and reconciles pending
  receipts by request id. A duplicate or out-of-order response is discarded by the envelope's `now`
  and committed position before it can replace the view; a replayed scene never moves an avatar or
  the clock backwards. A lost connection keeps the last authoritative snapshot on screen and reports
  a clear connection error until a fresh observation arrives; it never draws a fixture town or a
  fabricated actor.

`worldlab` observations use the world minute as their instant. Live gateway observations use the
session's exact `now: SimInstant`; the scene projection takes that instant explicitly, so a
sub-minute arrival is not rounded to the next world minute.

## 6. Movement protocol

Local walking is not world `Travel`. It is an ordered, authorized, durable movement intent:

- The server command gains `Intent::Move { scene, to }`. It travels through the existing
  `/commands` route, `Idempotency-Key`, durable `command_requests`, `normalized_order`, receipt and
  authority generation. There is no separate hidden endpoint and no client-assigned order.
- `a2_server` maps the intent to a new `SessionInput::MoveTo { actor, generation, scene, to }`.
  `GameSession` validates authority and generation, then calls `World::move_to`.
- `World::move_to` validates that the actor is alive, stands in that scene, is compatible with the
  current activity (none, wait, rest, a seated tavern/relax episode, or another stationary activity
  that permits walking), that the target is in bounds and walkable, and resolves the deterministic
  path. It then replaces any previous motion and updates the presence. It does not start an episode,
  cost world money or advance the clock; the actor's current wait or rest remains the world activity.
- A human may move only while the world activity is compatible. A hunt, travel, fight, make, repair,
  treatment or any other consequential episode refuses movement with `not-allowed-here`; the client
  explains it. The server never silently cancels work.
- A newer valid move supersedes an older one. The earlier receipt already says `applied`; its
  arrival stops being authoritative. A rejected move is an `InputOutcome` with stage `Rejected` and
  a reason, and becomes a rejected durable receipt; it leaves the previous motion intact. The client
  sends no local position at all: it waits for the accepted segment, interpolates the server-provided
  endpoints, and reconciles to every newer snapshot. Prediction never authorizes and never becomes a
  position.
- Walking onto a gate tile does not change `LocationId`. The three town exits are catalog geometry
  and labelled roads, not travel commands; using a gate submits the existing `Travel` action, and
  the world decides when travel starts and where it ends. M3 moves only inside Tolbana's scene.
- Simulated actors have the same `ScenePresence` and `SceneMotion` state. M3 leaves their spatial
  realisation at the authored arrival tile; M4 writes it from the activity resolver at an activity
  transition, not from a controller and not from a second AI. A character with no meaningful anchor
  stands still.

M3 implements this path and bumped `PROTOCOL_VERSION` to 47, `SESSION_FORMAT` to 5, `SAVE_FORMAT`
to 80, the generated SDK types and the conformance fixtures together. M4 extended the same payload
with the perceived actors, their appearance and the projection cursor at protocol 48 and save format
81.

## 7. Agent activity to scene presence

The mapping is a presentation realisation, never a new goal:

| World state | Scene realisation |
|---|---|
| `Wait`, idle, `Rest` | stand at the last position; idle loop |
| `RestToHeal` | the inn anchor where the town has one; idle loop |
| `HangOut`, `KeepCounter` at a bar | the tavern anchor; idle loop |
| `Relax` | the tavern for a tavern or house-event pastime, the nearest water bank for a water pastime |
| Vendor trade, `Buy`/`Sell`/`NpcService` | the stall anchor the act's own vendor names |
| `Make` at a forge, `Repair` | the smithy anchor |
| `Make` at a kitchen or still | the tavern anchor; such work is the town house's |
| `Fishery`, `Forage`, `Stalk` outside town | not in the Tolbana scene |
| `Travel` | absent from the scene while on the road; entry/exit at the gate anchor |
| `Hunt`, `Explore`, `FightBoss` elsewhere | absent |
| Death | presence removed; no ghost |
| Departure and re-entry | one stable actor id, one presence, transition at the gate |

If an activity has no authored anchor, the actor stands where they are. A stationary character is
honest; a fabricated errand is not. The scene receives no random walk, no patrol schedule and no
scripted dialogue. Movement becomes visible only for a real activity or a real human move.

## 8. Transactions and proximity

M5 adds proximity as an additional check, not a replacement for authority:

- In an interactive release profile, every actor's vendor trade, tavern keeping or ordering,
  dwelling rent, quest acceptance, and any act that names a person beside them is legal only when
  the actor's authoritative scene position is within three tiles of that anchor or person, in the
  same scene, at the command's committed instant. The rule is a property of the pack, not of the
  controller: `mvp/tolbana.kdl` sets `release-profile { interactive-scene #true }`, the balance
  packs leave it off, and a pack without it keeps the fingerprint and behaviour it had before the
  flag existed. Simulated and external controllers obey the same predicate in `World::apply`.
- The same flag decides whether a world keeps scene state at all. Without it no presence is
  created at birth or on arrival, no venue walk is realised, no walk is settled on the clock and
  no scene is projected, so a balance run pays nothing for the scene layer.
- The client shows the affordance from its current scene, but the server revalidates when the turn
  settles. A moved actor, a target that walked away, a departed actor or an out-of-range request is
  refused with `too-far`; the UI distinguishes pending, applied and rejected.
- A submitted move is remembered under the profile with its request id until the receipt is
  terminal. A reload or reconnect reconciles that receipt instead of submitting again; a receipt the
  realm does not hold is forgotten rather than invented as a position.
- Buying from Tolbana's general vendor uses the existing `Act::Buy` and `buy_*` resolvers, the
  existing wallet and inventory. The browser has no purchase reducer and no local stock. Before it
  submits, it compares the current observation's quote with the one the button was drawn from; if
  the price moved it refreshes the list instead of buying. After the applied receipt it rereads the
  observation and reports the purse and pantry it finds there.
- One pending purchase per profile is remembered in local storage by request id, so a reload
  reconciles the same receipt rather than submitting a second purchase. The idempotency key still
  makes a duplicate the server's own refusal.
- The general vendor `tolbana-general`, the smith `tolbana-smith`, the grocer, and The Bell are
  existing content. The scene anchors point at them by id; the client does not invent a shop.

## 9. Client

`client/` is a new Vite + TypeScript + Phaser 3 application. It reuses none of the retired
prototype's `G` state, router, captured data or action scripts.

- **Library: Phaser 3.90.0.** It provides the tilemap renderer, tile collision, four-direction
  sprites, camera follow, input, scene lifecycle and pixel-art scaling this MVP needs, under MIT.
  PixiJS would require a separate tilemap, camera, input and navigation layer for no gain; Phaser 4
  is a new major with churn we do not need for one town. Phaser floats are presentation only.
- Vite serves the client and proxies `/v1` to the gateway. The proxy only forwards; it owns no state.
- The client imports the generated protocol types from `@aincrad/sdk/protocol` and uses a small
  fetch transport for the gateway. It does not bundle the SDK's offline/Bun host and does not
  hand-maintain a second wire schema.
- A static catalog generated from the same release by `a2-cardinal scene export` supplies the scene
  map, anchor labels and route names. `make mvp-client` regenerates it under
  `client/public/scene/catalog.json`; the file is a release-bound build artifact, not committed. The
  client refuses a catalog whose release id differs from the realm's.
- M4 renders the compiled scene for the observation's location, the observer's own actor and the
  other actors that observation entitles them to see. It keeps one sprite per actor id, sorts by
  depth, interpolates each authoritative segment, and destroys actors that leave the set. Actors
  whose authoritative tiles agree are fanned within that tile for legibility; the tile stays the
  position and the fan decides nothing. There is no global map, no world dump, no scripted patrol
  and no local behaviour decision. The M5 dialogue and M7 shop windows both draw from the current
  observation and submit the selected act through the ordinary command path; they never write a
  position, a price or an inventory count themselves.
- M7 renders the scene as two layers: a ground tilemap of deterministic stone, grass and water
  variants, then depth-sorted roofs, tree canopies, bushes, stalls and signposts. An object's depth
  is its bottom edge, so an avatar behind a tree or roof is occluded and an avatar in front draws
  over it. Vendor anchors carry market stalls; the other anchors carry signposts. The map is still
  one compiled scene and the client invents no collision.
- Movement is submitted as a target tile (`Intent::Move`) and rendered only from the authoritative
  `SceneMotion` the next observation carries. The client interpolates between the segment's server
  endpoints, reconciles to every newer snapshot and has no local prediction: a rejected move never
  becomes a position. Sprites have north, south, east and west facings with an idle pose and two
  walk poses; the camera eases toward the interpolated position and clamps to the scene bounds at
  integer zoom. The default is 2x, about 22 tiles across at 1440x900.
- The HUD is a compact plaque with place, actor name, health bar and one notification line. A
  contextual bottom prompt shows the nearest talk or shop target and opens it on E, a click or the
  prompt itself. Dialogue and shop share a JRPG window, at the bottom unless the actor is low enough
  that the map edge would put them behind it; then the window moves to the top and the camera lifts
  the actor. Selection shows a gold ring and one name; other resident names stay hidden until hover
  or selection.
- The day/night shade is interpolated from the committed `Observation.time.minute_of_day` in a
  screen-space overlay. It is presentation only, has no client clock and invents no weather.
- A poll replaces the whole snapshot only when its `now` is newer, or equal with a committed
  position at least as high; a replayed or out-of-order envelope is dropped whole. The move record
  under `tolbana.move.<profile>` survives reload and is reconciled through `GET /commands/<id>`
  before the client asks for a fresh observation. A failed poll shows the connection error, keeps
  the last authoritative scene and clears the error on the next successful observation.
- Normal play shows no col, level, tile, clock or relationship numbers. `?dev=1` or F2 adds the
  development readout and the numeric actor facts; the same build is otherwise the ordinary game.
- Every tile, roof, tree, prop, avatar and window frame is original and drawn procedurally in
  `src/textures.ts`; no copied maps or sprite sheets are bundled. Phaser and the operating-system
  fonts are recorded in `client/assets/LICENSES.md`.

## 10. Persistence and replay

- Canonical scene state lives in `World`, so it is covered by `World::snapshot`, `World::hash`,
  `SAVE_FORMAT` and the server's journal. `GameSession::checkpoint` covers motion in progress,
  pending movement inputs and authority generations; `SESSION_FORMAT` bumps.
- Recovery loads the checkpoint and replays the journal. A movement accepted before a crash and
  committed in the journal is restored exactly; an input acknowledged but not committed is
  reconciled by its receipt, not invented.
- Replay treats movement inputs like any other normalized input. A recorded scene projection at a
  matching position must match; observation never changes the world.
- A player who dies or leaves the scene during a movement segment has the segment cleared by the
  same resolver that changes life or location. A snapshot cannot restore motion for a dead or
  absent actor; invariant validation rejects it.

## 11. Answers to the brief's open questions

| | Answer |
|---|---|
| A | `World` owns canonical scene presence and motion; `GameSession` owns ordered movement inputs and generations; the gateway only transports. The state is snapshotted and hashed with the world. |
| B | The activity resolver writes a motion to the activity's authored anchor at the transition. Activities without an anchor leave the actor still. No new goal, no patrol. |
| C | Human local movement is allowed only when the current world activity is stationary and compatible; otherwise `not-allowed-here`. It never cancels work. A newer valid move supersedes an older one. |
| D | `LocationId` changes only through `Action::Travel` and `place_player`. Scene geometry is inside one location. A gate interactable submits travel; it does not teleport. |
| E | Actor-scoped `SceneStatus`: M3 carries the observer's own actor, and M4 adds the actors `attended_players` already entitles them to see under the same perception rules; no world dump. |
| F | Scene geometry is compiled content with a content id and digest; server and client compare the release and map digest. |
| G | Anchors name compiled content IDs (`VendorId`, `QuestId`, `DwellingId`, route/location ids), never visual labels. |
| H | If the controlled actor's `LocationId` has no scene, the client shows an explicit out-of-scope view and no avatar. It never fabricates Tolbana. |
| I | Interaction submissions revalidate scene, position, range, actor and quote at the committed instant; a moved or stale target is refused with a typed failure. |
| J | Reconnect uses the profile, generation, committed position, release id, scene digest, fresh observation and receipt reconciliation; cached trajectories are discarded. |

## 12. Acceptance tests

The campaign's nine scenarios were re-run on the M8 closeout tree. Evidence is in
[TOLBANA-MVP-RESULTS](TOLBANA-MVP-RESULTS.md); the known `make quick` report-sheet failure is the
frozen baseline recorded in [BACKLOG](BACKLOG.md#confirmed-code-gaps).

| Scenario | Check | Result |
|---|---|---|
| Fresh realm and twenty actors | `make mvp-reset`, `make mvp-setup`, `make mvp-smoke`; `crates/runtime/src/tolbana_tests.rs`; `a2-server roster`; `crates/server/tests/postgres.rs` admission drill. | Pass: twenty real actors, all Tolbana; Kirito 7 external and nineteen heuristic; a twenty-first `/join` is refused `capacity` and leaves the count and digest unchanged. |
| Walking and collision | `make mvp-smoke` walks the claimed actor, checks two readers and a blocked tile; `crates/sim/src/scene_tests.rs`; `crates/runtime/src/movement_tests.rs`. | Pass: the applied move reaches its tile, the blocked tile is a rejected receipt with a reason, the tile survives a restart, and the segment is checkpointed and replayed. |
| A real agent decision becomes a visible transition | `crates/sim/src/scene_tests.rs` activity-to-anchor walks; `crates/runtime/src/movement_tests.rs` observation/invariance; live client renders the observation's `SceneMotion`. | Pass: heuristic activities derive a paced walk to the authored venue, completion and interruption clear it, and the client interpolates the same segment under the same reach and depth rules. |
| An NPC interaction | `client/tests/m8-shots.mjs`; `crates/sim/src/scene_tests.rs` social affordances; `crates/runtime/src/movement_tests.rs`. | Pass: the client walks beside a resident, opens the dialogue window, and shows the condition, acquaintance and the world's offered `tell`/`confide`; out-of-reach and unavailable acts are typed refusals. |
| A vendor purchase persists across refresh | `client/tests/purchase.mjs`; `make mvp-smoke` vendor check; `crates/runtime/src/movement_tests.rs` too-far buy; M5 live Antidote evidence. | Pass: request `b76d4785-dfe4-45c7-ae25-1659c0e130bf` bought Antidote for 40 col, took the purse from 300 to 260 and the larder from 0 to 1, and both survived a refresh with the durable receipt applied at order 5, position 15431; no local stock or purse exists. |
| Two clients | `client/tests/two-client.mjs` at two browser contexts; `assertCanonical`; cross-control requests; admission drill. | Pass: Kirito and Agil, twenty actors before and after, each sees the other once and move, neither controls the other, the canonical count stays twenty, and both appear together in the square after recovery. |
| Disconnect and server restart recovery | `client/tests/two-client.mjs`: route abort, stale replay, pending reconcile, `scripts/mvp/realm.sh restart`. | Pass: the last snapshot stays drawn with a connection error, the view never regresses on replayed observations, a saved move reconciles by receipt, and restart recovers the same actor and tile. |
| Fixed-seed replay with rendering off | Two `worldlab run --seed 1 --release 373f8bfc… --day-cap 30` runs; `worldlab history` on the second; `worldlab verify`. | Pass: both runs print `fa8f154e…`; rendering the history page replays decisions without changing the world, and `verify` confirms the same hash. |
| The visual capture set | `client/tests/m8-shots.mjs`, `client/tests/purchase.mjs` and `client/tests/two-client.mjs` at 1280x720, 1440x900 and 1920x1080. | Pass: populated town, walk, NPC interaction, applied shop purchase, two-client scene and recovered session, with camera framing checked at each size. |

## 13. Known limitations and deferred work

- The MVP is one town. Wilderness, dungeon traversal, floor-boss presentation and a combat UI are
  later; the battle engine remains `a2-battle`.
- There is no voice, LLM, quest UI or account system. Local profiles are trusted loopback identities,
  not authentication.
- Scene snapshots are polled whole for twenty actors. An incremental scene stream is deferred until
  measured.
- The removed `game/` prototype is not built, served or extended; [BROWSER-PROTOTYPE](BROWSER-PROTOTYPE.md)
  keeps its history.
- The existing cast are strong characters; they may leave Tolbana to hunt or clear Floor 1. The
  client shows real absence, not a fake crowd.
- M8 draws the real actors the observer can perceive with four facings, idle and walk poses, stable
  palettes and one name at a time. The default camera is 2x and follows the actor; an open dialogue
  or shop window lifts the actor and moves itself to the top when the map edge would otherwise put
  them behind it. The dialogue window describes condition and acquaintance but does not offer free
  conversation, fabricated dialogue or a generic chat API. The exits are labelled geometry, not a
  travel UI. A buy settles at the actor's next decision, which the live realm paces at one simulation
  minute per real minute, so the shop can show a pending receipt for a while. The production bundle
  includes Phaser and is about 1.3 MB minified; splitting it waits until the scene stream exists.

## 14. Milestones

| | Slice | Status |
|---|---|---|
| M0 | this design, D223, roadmap, library choice, acceptance skeleton | done 2026-10-31 |
| M1 | 20-person Tolbana release, real server and gateway, roster, claim, recovery, `mvp-*` commands | done 2026-10-31 |
| M2 | authored scene, deterministic geometry, Phaser map, camera and controls | done 2026-10-31 |
| M3 | authoritative movement, persistence, interpolation, reconciliation | done 2026-10-31 |
| M4 | living inhabitants from real activities | done 2026-10-31 |
| M5 | proximity, NPC inspection, vendor purchase | done 2026-10-31 |
| M6 | two clients, reconnect, resilience | done 2026-10-31 |
| M7 | JRPG presentation polish | done 2026-10-31 |
| M8 | retire `game/`, qualify end to end | done 2026-10-31 |
