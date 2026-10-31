# Tolbana MVP campaign brief

Owner campaign, 2026-10-31. This is the charter for the `tolbana-mvp` lane. It is not the design; the
living design is `docs/TOLBANA-MVP.md`, which the lane writes after reconnaissance.

## Mission

Transform `aincrad2` from a primarily headless, simulation-driven game into the beginning of a genuinely
playable 2D JRPG.

Implement a complete, playable vertical slice of Tolbana on Floor 1, populated by 20 real simulated
players and connected to the existing authoritative game server.

This is not a prototype made from mock data. It is not a visual redesign of the existing `game/`
directory. It is not a new simulation written in TypeScript. It is the first real graphical client for
Aincrad.

A human must be able to launch a real local realm, enter Tolbana, move around a traditional 2D JRPG town,
watch autonomous simulated players moving through that town, interact with them and the town's existing
services, and observe world changes as the server progresses.

Every simulated inhabitant must be an actual `Player` in the existing simulation. Their goals, activities,
relationships, inventory, location, and consequential actions must come from the existing engine. The
browser represents the world. It does not invent an alternative world.

### Primary success criterion

When launched, it must read as an actual living JRPG town. The player can walk around; other characters are
physically present; some idle, some move, some are engaged in activities. The player can approach them and
interact with the environment. The world continues evolving without player input. Every decision, action,
entry, exit or interaction must correspond to actual simulation state. It must feel like playing a 2D JRPG,
not operating a simulation dashboard.

## Non-negotiable architectural invariants

- Exactly one authoritative world. The browser never resolves inventory, currency, combat, death,
  relationships, quests, trading, travel, agent decisions, knowledge or consequential interactions.
  Rendering code cannot mutate canonical state.
- Preserve deterministic simulation. No wall-clock reads, floats, unkeyed randomness or nondeterministic
  collections in deterministic simulation crates. Rendering may use floats and interpolation. Authoritative
  spatial coordinates and timing are deterministic. Frame rate never affects outcomes; reconnection never
  rerolls an event or changes another character's decision.
- Preserve subjective information. A player cannot see arbitrary global truth. Scene projections respect the
  same restrictions as observations: no hidden intentions, private inventories, unobserved events, unheard
  conversations, undiscovered locations, hidden knowledge, or future destinations. Ordinary visible physical
  presence may be projected from authoritative local state under an explicit perception policy.
- No second AI system. No independent TypeScript NPC behaviour engine, scripted patrols masquerading as
  simulation, LLMs, agent SDK controllers or MCP. A narrow spatial execution system may express existing
  decisions as movement.
- No competing combat engine. No new damage or combat mechanics in JavaScript. Future battles use `a2-battle`.
  Combat is outside this MVP except representing existing world state if a genuine encounter affects a
  character.
- One actor, one identity. A sprite is one actual simulation actor, stable identity. If the actor leaves,
  dies or becomes unobservable, its scene presence changes. No duplicates, no fake ambient townspeople.
  Static decoration is fine; fake living players are not.

## MVP scope

- One authoritative realm. Floor 1 content. Tolbana as the sole playable 2D location. Exactly 20 total player
  actors at initialization: one human-controlled seeded actor, nineteen initially heuristic-controlled.
  One configurable deterministic seed. Normal server advancement and persistence. No crowd separate from
  these 20. Use an existing seeded character and the server's control-claiming mechanism; do not admit a
  twenty-first character.
- Create one coherent pixel-art-style Tolbana map: town square; several traversable streets; The Bell tavern
  or an integrated accessible tavern area; a general market/vendor; a smithy; a visible inn/service area;
  at least one town entrance/exit; ambient scenery and detail; navigable paths and solid obstacles; places
  for characters to occupy while performing corresponding activities. Multiple subareas within the same
  Tolbana location are fine; do not create a premature multi-location architecture. Do not make the map a
  rectangular empty field with randomly placed sprites.
- Player interaction: WASD or arrow keys; click-to-move if practical; camera tracking; facing and walking
  animation; collision; approaching and inspecting simulated people; interacting with legitimate nearby
  world services; at least one genuine state-changing transaction through the server; visible outcome;
  clear feedback when an interaction is unavailable, stale or refused. Buying an actual item from Tolbana's
  general vendor must use the existing economy and command-resolution mechanics; money and inventory change
  on the server, then reflect in the browser.
- The 19 autonomous residents must exist in the authoritative world, retain their personalities and decision
  systems, be visible only when actually present and observable, have stable sprite identities, show
  movement consistent with actual activities, enter or leave appropriately, remain subject to ordinary world
  rules, and continue acting while the browser is closed. They need not remain continuously visible forever;
  genuine activity may take them elsewhere.

## Explicit exclusions

Do not implement unless required for an architectural seam: playable wilderness; the full Floor 1 overworld;
labyrinth traversal; floor boss combat; a new combat interaction system; PvP; multiplayer account creation or
public deployment; housing customization; a complete quest UI; complex dialogue generation; voice chat;
LLM-generated speech; MCP integrations; a 3D renderer; a full physics engine; a global minimap exposing
unexplored places; a control panel exposing every subsystem.

The next milestone will expand into wilderness, dungeon exploration and combat. Make integration possible;
do not implement it now.

## First deliverable: architectural reconnaissance

Before production code, create a concise implementation design at `docs/TOLBANA-MVP.md`, a living
implementation document. Inspect and determine:

- Population creation: how population size is configured; how authored cast entries count; initial world
  location; player ID allocation; initialization and scheduling; claiming one existing character; how the
  simulation starts advancing. Verify whether an unmodified release with `--players 20` is valid given the
  authored cast; do not assume it.
- Live server: trace `GameSession` -> `a2-server` -> bridge -> `a2-gateway` -> TypeScript client. Determine
  where a scene projection belongs and the smallest changes for actor-scoped graphical observations.
- Agent activity: trace `AgentView` -> decision -> `Turn` -> world action -> activity scheduling ->
  completion. Identify waiting/resting, shopping, smithing/work, social activity, travel, entry to town,
  exit from town and other relevant states. Do not invent action kinds.
- Command authority: profile ownership; authority generations; session opportunities; persisted receipts;
  invalid or expired actions; standing plans and autonomous fallback versus manual control.
- Persistence: which snapshot and checkpoint formats change if local spatial position becomes authoritative;
  distinguish persistent canonical spatial state from disposable rendering state.
- Browser technology: choose a practical 2D library. Default preference Phaser with TypeScript; PixiJS with a
  small navigation layer is acceptable. Do not build a renderer from first principles. Record the choice and
  rationale.

Reconnaissance is a prerequisite, not a reason to stop after planning.

## Retire the existing `game/`

The old browser prototype is no longer the product direction. Treat it as historical work. Remove `game/`
from the active product architecture; stop building against its scripted state and action system; avoid its
global `G` state, page router and captured data. Remove obsolete references in active documentation; remove
or replace obsolete browser build dependencies and test references. Preserve relevant history in Git and
docs. Identify scripts or tests that reference it before deleting. If deletion breaks unrelated tooling,
update consumers or replace the required functionality first. Create the new client under `client/`, not
`game/app/`. Preserve history-page tooling and unrelated systems. Update README and roadmap. Record a
superseding design decision in `docs/DECISIONS.md`; the current roadmap explicitly freezes the browser
prototype, so do not silently contradict it.

## Tolbana-specific deterministic release

The MVP must start reliably with exactly 20 actors and enough of them in Tolbana to demonstrate a living town.
The default content starts in Town of Beginnings and the authored cast may constrain small releases. Solve
this explicitly with a reproducible development scenario, profile or content overlay that:

1. Builds from normal Floor 1 content.
2. Contains exactly 20 player actors.
3. Initializes the desired actors in Tolbana.
4. Uses normal character generation, equipment and agent behaviour.
5. Preserves relevant world mechanics.
6. Produces a proper immutable release.
7. Runs on the real `a2-server`.
8. Supports normal checkpoint recovery.

Prefer a dedicated MVP authoring profile or variant release over changing the default canonical Floor 1
starting conditions. `make mvp-release` should produce a self-contained release: Floor 1 built, population
20, Tolbana as the initial location, appropriate cast handling, no dependency on mutable source at runtime.
Do not overwrite the main population configuration. If authoring facilities cannot express it cleanly, add
the smallest supported mechanism; do not fork the release loader; do not construct a world with arbitrary
test-only mutations after a checkpoint. An initialization adapter must be deterministic, validate invariants
and run before the first authoritative checkpoint.

Tolbana-only is a playable-client boundary, not a prohibition on the world simulating other Floor 1
locations. NPCs may leave through real actions and must then disappear. Do not secretly force agents to stay.
The controlled actor's MVP permissions keep ordinary exploratory input within Tolbana while respecting
in-flight activity and standing plans. If the actor legitimately leaves the playable region, present an
explicit out-of-scope state; do not fabricate a location or teleport them back.

## Fundamental abstraction: spatial scenes

Introduce a narrow, deterministic spatial representation of an existing world location. Do not transform the
simulation into a continuous-tick engine.

- Scene identity: each scene corresponds to an actual authoritative world location. For this MVP, Tolbana
  `LocationId` -> Tolbana scene definition. Never use a magic numeric location ID; resolve authored
  identities through the compiled content contract. A scene definition expresses associated location, map
  identity/version, dimensions, walkable/blocked geometry, navigational connectivity, spawn points, entrances
  and exits, service anchors, interaction points and a deterministic actor placement method.
- Geometry and navigation: grid-based nav, smooth rendering. Authoritative position may be integer tile
  coordinates and deterministic sub-tile units only if needed. Deterministic pathfinding: stable neighbour
  ordering, explicit tie-breaking, no hash-order decisions, no float costs, no wall-clock advancement,
  bounded search, defined behaviour for unreachable destinations and stale/blocked paths. A* or BFS.
- Static geometry blocks; dynamic actor collisions may be simplified (soft spacing or nonblocking overlap)
  while proximity still gates interaction. Document it. The rules are consistent for human and autonomous
  actors.
- Navigation does not create a second world. The simulation owns the character's current `LocationId`;
  spatial navigation is within it. Local movement must not perform world travel without the existing world
  travel contract. Walking to the gate is not travelling to another location. World travel must not wait on a
  browser animation.
- Spatial state and persistence: define exactly which spatial facts are canonical: current scene, current
  authoritative position, active movement destination/trajectory, movement start and completion instants,
  relevant movement generation/sequence, validated blocking state. Store only facts needed to reproduce
  consequential outcomes; no animation frames, camera or particles. Preferred model: deterministic movement
  segment with start, destination/path and authoritative time. At a simulation instant the position is
  derived without a per-frame loop. Support session serialization, checkpoint recovery, replay, deterministic
  hashing, expiring/superseding movement, death, departure/re-entry and multiple observers. Put canonical
  state in the appropriate simulation/session owner, not a disconnected gateway map. Justify the ownership
  boundary.

## Translate existing agent decisions into movement

The simulation decides what characters are doing; the spatial layer translates meaningful decisions into
movement and positioning.

- Semantic anchors: trading -> market/vendor; smithing -> smithy/workstation; tavern -> The Bell; inn/rest ->
  inn/rest area; social meeting -> shared accessible area when supported; travel out -> exit; arrival ->
  entrance/spawn; idle/wait -> valid position with optional idle animation. These are semantic mappings, not
  new goals; the action must actually exist. If no meaningful target, stand still. A stationary character is
  better than fabricated errands.
- Avoid invented causal history. If a purchase is instantaneous, accommodate that honestly. Distinguish
  authoritative world event, spatial representation and decorative animation.
- Movement scheduling: do not wake every agent every rendered frame. On action/activity/arrival/departure or
  meaningful transition, derive or schedule the spatial transition; the renderer interpolates. Prefer
  event-driven work.
- Correct interruptions: plan change, interruption, travel start, death, early completion, unobservability,
  scene transition. A stale path must not animate as authoritative movement after invalidation.
- Same rules for human and simulated actors. Input sources differ; navigation, geometry, timing and
  authoritative position semantics are shared where they affect gameplay. No LLM or external controller is
  needed to animate an NPC.

## Human movement protocol

Walking a few tiles must not require a world-level `Travel` action. Design a minimal authoritative local
movement interface, e.g. `MoveTo(destination)`. The server must verify ownership, life/eligibility, scene,
target bounds, traversability; resolve a deterministic path; apply using authoritative time; emit an updated
spatial projection; support supersession by a newer valid movement; preserve ordering and replay. Do not
expose arbitrary coordinates to bypass world rules.

Investigate whether this is a scoped new session input, a typed scene-movement intent owned by `GameSession`,
or another minimal extension of the authoritative command path. No human-only hidden mutation endpoint. Use
Rust protocol types and the established protocol generation for TypeScript; do not hand-maintain a second
wire schema. Update versions, conformance tests and checkpoint formats when required.

Client may predict/interpolate for responsiveness but must reconcile with the accepted path. A rejected
movement cannot silently become real. Do not send a network command per display frame. Click-to-move may be
implemented first internally; keyboard uses the same mechanism. Control must feel immediate but optimistic
prediction is presentation only.

## Scene observation protocol

Do not expose the whole `World`. Introduce a dedicated scene projection scoped to the viewer's current
location and perceptual entitlement. Conceptually: protocol/scene schema version; realm identity; release
identity; authoritative session position and simulation instant; observer identity and authority generation;
scene identity; map identity/hash; observer spatial state; visible actor representations (stable ID,
permitted public identity fields, position/trajectory, visual state, visible equipment appearance if
legitimately observable, valid interaction affordances); visible interactables (type, stable ID, anchor,
presentation state); relevant scene changes/cursor. Design the smallest complete Rust type family.

- Subjective filtering: scene actors from legitimate local observation using existing perception and
  visibility rules. Do not expose all players because the renderer wants to draw them. Characters outside
  Tolbana are not visible in Tolbana. Different observers may differ. Keep the distinction intact.
- Stable identity: actor ID, not display name. No conflation, deterministic ordering.
- Appearance: deterministic from legitimate information; limited variants fine; same character looks the same
  after reconnect; no reroll; do not encode hidden traits into cosmetics.
- Snapshot consistency: coherent with an authoritative committed session position; do not combine stale
  observation with newer scene state as atomic. Preserve existing gateway observation/authority semantics.
- Incremental updates: initial snapshot plus incremental updates. Basic polling is acceptable for a local
  MVP if efficient; SSE/WebSocket adapter if justified. Do not add a large framework for fashion. Support
  cursor resumption/sequence tracking, duplicate suppression, out-of-order handling, missing-update recovery,
  full resync, release mismatch detection, connection loss/reconnect. The gateway event cursor is a starting
  point but currently publishes actor-scoped lifecycle/projection events, not a complete scene stream. Extend
  deliberately.

## Server integration

The existing server owns the authoritative session. No frontend dev server may secretly instantiate its own
Rust simulation. Expected path: browser -> local gateway -> writer bridge -> `a2-server` ->
`a2-runtime::GameSession` -> `a2-sim` + `a2-agent`.

A loopback-only trusted developer setup is acceptable; do not present it as production auth. A development
proxy may only forward or adapt; it must not own gameplay state.

- Identity/authorization: use the existing profile/actor authority model. A local developer profile controls
  one seeded actor. Two test profiles must control distinct actors. Read-only scene visibility must not grant
  command authority over another character.
- Commands: all consequential commands pass through existing receipts/ordering. Honor idempotency keys,
  authority generations, opportunity IDs, input ordering, deadlines/expiry, advancement, durable receipts,
  rejection/supersession. An accepted HTTP request is not a completed action; the UI distinguishes pending,
  applied and rejected.
- Live pacing: preserve server pacing; no acceleration/halt based on visibility, frame rate, animation length,
  polling frequency or tab count. No catch-up unless the documented pacing model authorizes it.
- Capacity: 20-person MVP; correctness first, but avoid O(all population) per client render frame; use
  location/presence indexes; stay structurally capable of more actors.

## Traditional JRPG frontend

- Top-down or slightly angled 2D JRPG. Cohesive pixel art. Camera follows. World fills most of the viewport.
  Minimal contextual UI. No ledger/terminal/MUD/admin dashboard. Closer to SNES-era RPG with modern rendering.
- Map: moderately sized tilemap with central plaza; streets; buildings with identifiable functions; tavern;
  smithy; market stalls; greenery; decorative objects; layered rooftops/foreground; entrances/passageways;
  walkable space. Original/properly licensed/procedurally authored assets; no copied maps or sprite sheets.
  Placeholders during infrastructure are fine, but acceptance needs a coherent environment, not debug
  rectangles. Document provenance and licenses.
- Characters: four-direction sprites or consistent directional system; walk/idle; facing; depth sorting;
  stable colours/appearance; selection indication; arrival/departure transitions. Reuse a sprite system with
  deterministic variants; 20 bespoke assets not required.
- Camera: smooth following; bounds; stable zoom; viewport resizing; 1280x720 and 1920x1080; crisp pixel
  scaling; no blur/jitter.
- Lighting/atmosphere: basic day/night from simulation time valuable if readily derived. Existing world time
  and weather where appropriate. Do not fabricate weather. Ambient animation may be presentational. Sound
  optional and must respect audio permissions.
- HUD: name, location, compact health/status, interaction prompt, small notification area. No permanent panel
  for goals/temperament/policy/metrics/inventory. Debug inspection behind a development-only toggle.
- Interactions: when near a character, show contextual interaction, e.g. `E - Talk to Sho`. Opening shows
  information and choices supported by actual observations and legal commands. Compact JRPG dialogue box.
  Do not fabricate promises, rumours, relationships or factual claims the character never made.

## Real interactions

- NPC interaction: click or approach a real visible player; show legitimate available information (display
  name if perceived; basic visible condition if available; relationship context known to the controlled
  character; existing messages/opportunities; available social actions). Only offer supported actions. If
  arbitrary talking is unavailable, provide a truthful inspection and an existing supported social action.
- Vendor: approach the existing general vendor; JRPG shop window; inventory/prices from the current server
  observation. Buying submits a real legal command, receives the server receipt, shows pending, applies only
  after confirmation, updates money/inventory, handles insufficient funds, stale/invalid quotes, survives
  reconnect. No fabricated stock or client-side purchase reducer.
- Tavern: The Bell visually recognizable; enter/approach its interactive area and inspect actual local
  tavern/service information. Integrate one legitimate tavern action if available. Do not manufacture
  conversation.
- Other anchors: smith and inn through existing mechanics if feasible. No bespoke crafting/equipment for the
  MVP. A real small vertical interaction beats ten fake buttons.
- Proximity validation: if an action requires approaching a person/service, the server validates local reach.
  Client proximity controls affordances only and cannot authorize. Keep the original action legality checks.
  Proximity is an additional scene constraint, not a substitute for authority.

## Autonomous player coexistence

Do not discard the standing-plan architecture. While the human walks, they control local movement; the
simulation continues to own stats, inventory, relationships, world actions, obligations, episodes, combat
doctrine and normal gameplay. Define how active local movement interacts with a scheduled activity: never
silently cancel ongoing work, never be simultaneously present in Tolbana and travelling elsewhere, never
teleport from a committed activity, never replace a world-level plan without explicit semantics. Allow local
movement only when compatible with the current activity; otherwise explain briefly. Closing the browser does
not stop the realm; authorized standing behaviour continues; the browser is never required to advance
autonomous agents. Reconnecting shows the actual current state, not a cached position.

## Two-client consistency

Run 20 actors; claim two different actors through two local profiles; open two browsers. Both observe the
same Tolbana scene subject to legitimate perceptual differences. A's movement appears to B and vice versa.
No duplication. Neither browser dictates the other's movement. One disconnect does not disturb the other;
reconnect reconstructs a valid scene. This proves a shared authoritative world.

## Synchronization and rendering

- Authoritative time: the server's actual `SimInstant` and documented pacing; never substitute the wall clock.
- Presentation time: derived from recent authoritative state; may interpolate positions, walk cycles, camera,
  lighting, decoration; may not extrapolate consequential world state indefinitely.
- Interpolation: render from server-provided trajectories/endpoints; do not send coordinates at 60 Hz.
- Reconciliation: accept server state; avoid oscillation; smooth small corrections, snap on large or invalid
  discrepancies; never hide a rejected consequential action.
- Stale state: track authoritative session position/order; do not apply old scene state over newer.
- Reconnection: restore identity, read authoritative actor state, fresh scene snapshot, discard incompatible
  cached trajectories, resume updates, restore camera, reconcile pending commands by receipt.
- Versioning: detect mismatched assets, geometry, protocol versions and release identities; fail explicitly.

## Local developer experience

Easy to start with a documented set of project commands, suggested: `make mvp-release`, `make mvp-setup`,
`make mvp-dev`, `make mvp-smoke`, `make mvp-reset` (names consistent with repo conventions). Startup:
install deps; build release; initialize isolated realm; start PostgreSQL-backed server; start gateway; start
2D client; open URL; enter Tolbana as an authorized existing character. Reproducible. Document PostgreSQL
prerequisites and configuration examples. Development-only databases/paths; do not overwrite existing player
data or realm checkpoints; do not silently reset on restart. Explicit reset may remove the dedicated MVP realm
only. No fake fallback: if the server is unavailable, show a connection error; do not load a static town or
fixture to appear connected. Fixtures may exist for isolated UI tests only.

## Mandatory acceptance matrix

- Content/initialization: release has intended Floor 1 content; Tolbana resolves to the correct compiled
  location; exactly 20 player actors; correct initial population; legitimate simulated actors; one actor
  claimed without creating another; reproducible from seed and release; enough initial Tolbana presence.
- Spatial geometry: walkable/blocked tiles, boundaries, unreachable targets, valid entrance points, service
  anchors, deterministic pathfinding, equal-cost tie-breaking, identical paths after restore, invalid
  destination rejection, map/version mismatch.
- Spatial state: movement start/progress/arrival; new movement supersedes old; interrupted movement; scene
  departure/arrival; death during movement; incompatible activity; checkpoint during movement; recovery
  during movement; repeated replay same final state.
- NPC integration: real agent begins an activity; scene behaviour derived; actor ID matches simulation; activity
  completion updates scene; departure removes/transitions; re-entry is one representation; inactive browsers
  do not change decisions; rendering never calls the agent decision engine.
- Command security: unowned actor; stale authority; invalid opportunity; expired command; duplicate
  idempotency key; conflicting retry; invalid movement destination; wrong scene; out-of-range interaction;
  invisible actor; departed actor; dead actor; stale vendor quote; insufficient funds; duplicate purchase.
  None may create unauthorized changes.
- Subjective information: visible local, nonlocal, unknown, hidden intention, remembered-absent, recently
  departed. Assert only entitled information. The frontend cannot retrieve another actor's private
  observation through a scene shortcut.
- Determinism: fixed engine/release/seed/normalized input log -> equivalent final state and projections at
  matching positions, continuous and checkpoint/replay. Passive observation must not perturb RNG/outcomes;
  rendering on/off must not alter the world; genuine spatial commands appear in normalized input history.
- Persistence: server stop/recovery; browser refresh; disconnect/reconnect; two browsers; repeated snapshot
  reads; accepted command before browser sees result; duplicate delivery; out-of-order responses; schema
  mismatch.
- Visual/interaction (Playwright or equivalent): initial load; map; player sprite; NPC sprites; keyboard
  movement; obstacle collision; camera; NPC selection; vendor; real purchase; currency/inventory update;
  refresh/reconnect; two-client sync; server-unavailable. Screenshots at 1280x720, 1440x900, 1920x1080,
  inspected for visual defects.
- Performance: client FPS with 20 actors; main-thread time; average/max scene payload; update rate; idle and
  movement network traffic; scene projection CPU; movement resolution CPU; server memory overhead; extra
  simulation events. Target 60 FPS on a typical desktop; 60 FPS is not a server requirement. Network and
  simulation work must not scale with render frames.
- Existing gates: `make check`, `make quick`, `make determinism`; full tests/CI for affected crates; protocol
  export/conformance/SDK tests if types change; compiler/release tests if content/release changes; simulation
  and balance qualification if world/agent behaviour changes. Record existing baseline failures separately.

## Milestones

- M0 establish the contract: architecture inventory; `docs/TOLBANA-MVP.md`; scope; protocol gaps; spatial
  ownership; renderer choice; acceptance test skeleton; roadmap/decision update. Exit: concrete architecture
  connecting server to scene, canonical vs presentation state identified. Continue, do not stop at planning.
- M1 boot a real 20-person Tolbana realm: deterministic MVP release; exactly 20 actors; Tolbana start; real
  PostgreSQL realm; local gateway; controlled seeded actor; repeatable startup tooling. Exit: normal session
  with 20 actual characters, agent decisions, developer can inspect through gateway. No browser fixtures.
- M2 Tolbana map: tilemap; walkability; anchors; deterministic map identity/hash; shared authoritative
  geometry; 2D client rendering; camera and basic controls. Exit: coherent JRPG town, geometry independently
  validated by the server.
- M3 authoritative player movement: spatial position; pathfinding; movement command; server validation;
  persistence; replay; interpolation; reconciliation; avatar movement. Exit: human walks, server authoritative
  over game-relevant position, two clients agree.
- M4 living inhabitants: scene presence; real identities; deterministic sprites; activity-to-anchor mapping;
  NPC trajectories; entry/departure; stable appearance; updates. Exit: real agents visible, presence and
  transitions match the world, no fake AI.
- M5 real interactions: proximity selection; NPC inspection; at least one supported social interaction;
  vendor; real purchase; inventory/money; receipts; error states. Exit: walk up to a real entity, perform a
  consequential server-backed interaction, see the authoritative result.
- M6 multiplayer observation and resilience: two-profile demo; scene sync; reconnection; stale-update
  protection; event/receipt reconciliation; checkpoint recovery; connection errors. Exit: two clients coexist
  consistently; world continues without browsers.
- M7 JRPG presentation polish: cohesive pixel art; sprite variants; walk/idle; layering; camera smoothing;
  dialogue/shop windows; prompts; minimal HUD; optional weather/time; no debug UI in normal play. Exit: a
  genuine small 2D JRPG, not `game/`, a terminal or a config UI.
- M8 retire legacy client and qualify: old `game/` retired/removed from active product; integration points
  cleaned; docs updated; end-to-end tests; determinism; performance; screenshots; final report. Exit: new
  client is the sole active graphical direction and MVP runs end to end.

## Engineering tradeoffs

- Real behaviour over decoration. If agents stand still because the simulation gives no new activity, accept
  it and document the gap; no random walking.
- Simplicity over a general engine. One town. Avoid universal ECS, custom graphics engine, complex physics,
  distributed interest management, premature prediction, visual scripting, plugins, dozens of maps.
- Consequential position must be authoritative. If within three tiles of a vendor permits a purchase, the
  server knows whether the condition was satisfied.
- No expensive canonical ticking. Time-indexed trajectories; actors work without browsers.
- Preserve the agent model. Extend with a narrow spatial realisation layer; isolate and justify any cognition
  change and measure it.
- Keep server and presentation separable. The server runs headlessly without Phaser/browser/network.
- Prefer honest incompleteness. Inaccessible dungeon entrance, no fake button, no invented conversation, no
  ghost NPC. A small real world beats a large staged one.

## Questions to resolve in code

A. Where canonical local spatial state lives, consistent with `GameSession`, `World`, snapshots and replay;
document why.
B. How an AI world action becomes a spatial trajectory, derived from activity and transition events; document
fallbacks for activities without venue anchors.
C. How manual movement interacts with the current activity; implement a coherent permission/interruption
rule.
D. How world-level travel and scene movement connect; the world owns `LocationId` changes, the scene owns local
geometry; make the boundary explicit.
E. How the client receives other actors without breaking subjective perception; actor-scoped projections, not
a world dump.
F. What makes scene geometry authoritative; server and client agree on the traversable map and version.
G. How interactables tie to the content pack; stable references and compiled identity, not visual labels.
H. What happens when the server runs but the player is outside Tolbana; truthful out-of-scope view, no fake
avatar.
I. What happens if an NPC moves while a player opens an interaction; revalidate on submission and return a
meaningful failure.
J. What guarantees reconnect consistency: snapshot position, release identity, scene version, event ordering,
receipt reconciliation.

## Required documentation

- `docs/TOLBANA-MVP.md`: architecture; data ownership; spatial state; navigation; observation protocol;
  command protocol; agent activity mapping; synchronization; replay/checkpoint implications; scope; testing;
  known limitations.
- Roadmap: record replacing the scripted prototype with a server-backed 2D JRPG; relationship to the
  simulation scaling campaign.
- `docs/DECISIONS.md`: superseding frontend architecture decision.
- Developer setup: exact commands for the local 20-person realm and browser.
- `client/README.md`: development commands; controls; required backend; architecture; asset licensing;
  debugging; tests; limitations.
- `docs/TOLBANA-MVP-RESULTS.md`: actual results, measured performance, tests, screenshots, bugs, remaining
  work.

## Final acceptance demonstration

1. Fresh realm; open browser; enter Tolbana; map rendered; controlled sprite visible; present simulated
   players visible; world advancing; exactly 20 canonical players.
2. Walk with keyboard; obstacles; tavern; market; smooth camera; no walls/bounds violations; server position
   agrees.
3. Let the simulation run; observe genuine NPC activity/position/presence changes; demonstrate at least one
   actual decision becoming a visible transition; trace to the real event/activity; no fabricated schedule.
4. Approach a simulated player; interaction identity matches a real actor; information/actions from subjective
   observation; perform a supported interaction; show the outcome.
5. Approach a vendor; read stock/prices; buy through the command architecture; confirmed receipt; authoritative
   wallet/inventory changed; refresh persists.
6. Second browser with another authorized actor; both observe; movement visible each way; no duplication; no
   unauthorized movement.
7. Close one browser; simulation continues; reconnect restores actual scene/position; stop/restart server via
   supported recovery; reconnect; state coherent.
8. Fixed-seed scenario with recorded normalized input; repeat or restore from checkpoint; same outcome and
   spatial state; repeat with rendering disabled; observation introduced no changes.
9. Capture 1280x720, 1440x900, 1920x1080: populated overview, movement, NPC interaction, vendor interaction,
   two-client scene, recovered session; inspect for layout, camera, clipping, blur, density.

## Definition of done

Gameplay: human moves in 2D; meaningful spatial structure; real entities; at least one genuine end-to-end
transaction. Simulation: exactly 20 real actors; 19 autonomous initially; sprite presence/activity from real
state; no frontend AI; server advances without browser. Authority: one canonical owner; server validates
consequential position/proximity; established receipts/ordering; no hidden truth leaks. Determinism: replays
agree; checkpoints recover; rendering does not change outcomes; versions tested. Product: feels like a
traditional 2D JRPG; world fills screen; physical navigation; minimal UI; old `game/` retired. Engineering:
reproducible startup; two-client consistency; tests run; screenshots; docs; final report with actual evidence;
maintainable code.

## Working method and final report

Inspect the repo and git status; establish the baseline; read architecture/invariants; create the design doc;
implement one vertical milestone at a time; add tests at major boundaries; run tests; fix regressions; make
reviewable commits; complete the end-to-end demo; produce the evidence report. Do not ask for routine approval
per milestone. Make sensible decisions. Never substitute mocks because integration is difficult; never skip
server-side work and call the frontend complete; never claim planned work as finished. Extend existing
mechanisms cleanly. If a tool/dependency is unavailable, document the exact blocker and complete independent
work. Avoid unrelated refactors. Preserve deterministic architecture. Prefer small typed explicit contracts.

Final report: what was implemented; main architectural decisions; reused engine/server components; new
protocol/spatial contracts; retired `game/` components; how to launch; what gameplay is possible; tests and
results; performance; screenshots; known limitations; next slice (wilderness, dungeon, battle presentation);
actual commit identifiers. Do not report intended functionality as completed.

## Product standard

The standard is whether it feels like the beginning of a believable world. A person heading to the smithy
actually exists; their movement relates to the simulation. A bought sword is owned. Leaving the browser lets
the world continue. Returning shows what happened, not a recreated approximation. Approaching another player
means meeting a persistent simulated life, not a scripted dialogue object. Aincrad's differentiator is that
its JRPG world is real within its simulation rules. Build the smallest complete graphical experience that
proves it. Build a living Tolbana.

## Status

Lane branch `tolbana-mvp`, worktree `.work/wt/tolbana-mvp`, based on `98d0af882` (2026-10-31).

- **Current slice:** M3, authoritative movement and persistence.
- **Landed:** M0, M1 and M2. `docs/TOLBANA-MVP.md`, D223, the dedicated release, the isolated realm,
  `make mvp-*`, `a2-server roster`, the compiled Tolbana scene, `a2-server scene`, the release-bound
  scene catalog, the Phaser town view and checkpoint recovery.
- **Needs environment:** PostgreSQL for the real realm (verify locally; document exact prerequisites if
  absent), Node/npm for the client, Playwright for browser tests.
- **Lane rules:** write only in this worktree; commit every milestone with Conventional Commits; do not
  push, merge, force-delete or run formatters; do not spawn further agents; run the narrowest check for each
  slice and the repository gates at milestone boundaries.
- **Next:** M3, authoritative movement through the scene with checkpoint and replay coverage.

