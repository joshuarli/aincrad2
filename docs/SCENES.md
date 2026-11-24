# Tolbana scene contracts

The playable Tolbana slice is complete and parked. [D223](DECISIONS.md#d223--the-tolbana-mvp-is-a-server-backed-2d-jrpg) records its direction; [the results](TOLBANA-MVP-RESULTS.md) record qualification. The development realm and client use `make mvp-setup`, `make mvp-dev` and `make mvp-client`.

The earlier captures were named `.work/mvp/m2-*.png`, `.work/mvp-evidence/m3-walk-*.png`, `m4-town-*.png`, `m5-town-*.png`, `m5-inspect-*.png`, `m5-buy-*.png`, `m6-two-client-a-*.png`, `m6-two-client-b-*.png` and `m6-recovered-*.png`. These disposable paths are historical, not required inputs.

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
