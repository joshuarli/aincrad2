# Tolbana MVP: results

Closeout of the playable Tolbana slice (M0-M8). [TOLBANA-MVP](TOLBANA-MVP.md) owns the living design,
[D223](DECISIONS.md#d223--the-tolbana-mvp-is-a-server-backed-2d-jrpg) records the direction, and
[TOLBANA-MVP-BRIEF](TOLBANA-MVP-BRIEF.md) owns the campaign. This page records what was built, what
it rests on, how to run it, what was verified and what remains.

## What was built

A real twenty-person Floor 1 realm in Tolbana, served by the existing durable writer and gateway,
with a server-backed 2D client in `client/`:

- One compiled 48x32 town scene (`tolbana-town`, revision 1) with an arrival spawn, six anchors and
  three route exits. Coordinates and tiles are compiled content, not a client map.
- Authoritative local movement: the client submits a target tile; the world owns the path, the
  250 ms segment, facing, collision and persistence; the client interpolates only the segment the
  next observation carries.
- The twenty authored residents, driven by the ordinary heuristic agent. Their activities walk them
  to the tavern, inn, smithy, kitchen, water bank, named vendor or dwelling under the same movement
  contract as the human.
- Actor-scoped observation: the claimed actor sees only the people local perception entitles them to,
  with stable appearance and the social acts the world supports.
- A claimable human actor (Kirito, actor 7). A second local profile claims another free resident;
  the closeout run claimed Agil (actor 0). `/join` refuses a twenty-first actor with the typed
  `capacity` refusal.
- Proximity interaction: inspect a resident, `tell` what you know, `confide` when the world allows
  it, with typed refusals and durable receipts.
- A real vendor: the general store's stock, quote, purse and larder come from the world; a buy is
  an ordinary `Act` through the command path, with pending and applied receipts and no local stock.
- Two browsers on one realm, cross-control refusal, replayed-observation rejection, disconnect and
  writer-restart recovery, and receipt reconciliation after a reload.
- A cohesive pixel-art town: deterministic ground, stone walls, ridge roofs, depth-sorted roofs,
  canopies and props, four-direction idle/walk avatars, a compact HUD, JRPG dialogue and shop
  windows, a contextual prompt, a day/night tint from the committed clock, and a camera that follows
  the actor at a JRPG scale and keeps them clear of an open window.
- The scripted `game/` prototype and its generators were removed; the history remains in D223 and
  [BROWSER-PROTOTYPE](BROWSER-PROTOTYPE.md).

## Architecture and reuse

The MVP did not fork the simulation. It used the existing core:

| Component | Use in the MVP |
|---|---|
| `crates/sim` (`World`) | Twenty players, location, activity, inventory, money, knowledge, relationships, scene presence and motion, snapshot and hash. |
| `crates/agent` | The heuristic decisions that drive the other eighteen residents; the same `Turn` contract as the human. |
| `crates/runtime` (`GameSession`) | Ordered normalized inputs, decision opportunities, authority generations, checkpoints, replay identity and the scene projection. |
| `crates/server` (`RealmWriter`) | PostgreSQL journal, receipts, fencing, recovery, profile claims and the admission ceiling. |
| `crates/gateway` | Loopback HTTP framing of profile, observation, command and receipt operations. |
| `crates/protocol` | The wire `Observation`, `Turn`, `Action`, `Act` and scene types; the TypeScript SDK types are generated from it. |
| `crates/cardinal` / `crates/release` | The ordinary Floor 1 release, the `mvp/tolbana.kdl` overlay and immutable release identity. |
| `packages/sdk` | Generated protocol types and the raw client the browser imports; not a second game engine. |
| `crates/worldlab` | Offline runs, summaries, fixed-seed replay, history rendering and the prose/report checks. |

The browser is presentation only. It owns no canonical position, no pathfinding, no NPC decision, no
stock, no price and no purchase result. It reads the actor-scoped observation, submits `Intent::Move`
or an `Act` through the gateway, and renders the next authoritative snapshot.

## Contracts and versions

The closeout release is
`373f8bfc2ff57d22134ac8eaed06cc9894782428abd4983c63d17bfffe44711e`.

| Contract | Version | What it added |
|---|---|---|
| Protocol | 49 | Actor-scoped scene status (self, perceived actors, facing, appearance, motion), scene reach, vendors and stock, social affordances with typed refusals, observation opportunities. |
| Session format | 5 | Normalized movement inputs, scene motion in the checkpoint, authority generations and decision slots. |
| Save format | 81 | Canonical local scene position, facing and motion in `World`, covered by the world snapshot and hash. |
| Writer bridge | 49 | Profile, join, observation, submit and receipt operations over the loopback socket; admission capped at the compiled population. |
| Scene | revision 1 | `tolbana-town`: 48x32 tiles, map digest `8310248fd8608b0e36d2cd49ddda06e6eccd1a2bedd516f0668e59ca65d68e7c`, one spawn, six anchors, three exits, reach 3. |
| Scene catalog | release-bound JSON | The compiled map, anchors, exits, items and vendors exported from the same release; a mismatched release is refused, not guessed. |

The 32 px tile size is the client's presentation unit. The scene's compiled tiles and the actor's
authoritative tile are the contract; the art never determines walkability.

## The retired prototype

`game/` was a local, scripted browser prototype over captured `worldlab` data. It proved the report
ledger's visual language and gave the design review a set of mocks, but it had no network path, no
canonical state, no multiplayer and no durability. D223 replaced it with `client/`.

At M8 its 590 files (about 53 MiB), its six generators and the `vis` special case were removed.
Nothing in the repository imports, builds, serves or tests it. [BROWSER-PROTOTYPE](BROWSER-PROTOTYPE.md)
keeps what it was and what it proved; D223 keeps the decision; [BACKLOG](BACKLOG.md#browser-prototype)
keeps the open questions it raised.

## Launch

From the repository root, with Docker, Node and the pinned Rust toolchain:

```sh
make mvp-release   # build the twenty-person release once
make mvp-setup     # initialize the realm, claim Kirito, start the writer and gateway
make mvp-dev       # start the writer and gateway if they are not running
make mvp-client    # export the scene catalog and serve Vite on 127.0.0.1:5173
make mvp-smoke     # prove the clean realm, a walk, a refusal and a writer restart
```

Open <http://127.0.0.1:5173>. `?realm=…&profile=…` selects another realm or profile; `?dev=1` or F2
shows the development readout. `make mvp-scene` regenerates the catalog; `make mvp-claim` claims an
existing resident for a profile; `make mvp-restart` restarts the writer through recovery;
`make mvp-two-client` drives two browsers; `make mvp-shots` captures the town, walk and NPC
presentation; `make mvp-purchase` applies a real vendor purchase and captures it after a refresh;
`make mvp-reset` retires only this realm.

## What gameplay is possible

- Walk anywhere the compiled scene is walkable, by click or WASD/arrows, at 1x, 2x or 3x integer zoom.
  The default is 2x, about 22 tiles across at 1440x900. Blocked, out-of-bounds and stale moves are
  refused by the world, not the client.
- See the other residents the observation entitles you to see, with their real positions, activity
  walks, facing and appearance. Names appear for yourself, the hovered resident and the opened
  resident; a gold ring marks the selection.
- Inspect a resident within the three-tile reach, read a short observation of their condition and
  acquaintance, and use `tell` or `confide` when the world offers them. Refusals are typed and
  durable.
- Walk to the general store or grocer and buy from the real stock with the real purse. The purchase
  is submitted as a turn, waits for the actor's next decision, and settles as an applied receipt;
  the client rereads the observation for the purse and larder. There is no local shop.
- Read the committed day/night tint, the place, your name, a compact health bar and one notification
  line. The development view adds level, col, tile and the numeric actor facts.
- Open the town in two browsers under two claimed residents: each sees the other move once, neither
  can control the other, and both survive a reload, a stale observation, a dropped connection and a
  writer restart.

Not in this slice: wilderness or dungeon travel, a combat UI, quests, free-form conversation, voice,
accounts or authentication, an incremental scene stream, or a second town. The exits are labelled
geometry, not a travel interface.

## Verification

Every command below was run on the closeout tree. The full `make ci` was not run: M8 changes the
client, the repository documentation and the removal of a non-built prototype, with no simulation
change; the gates below cover that surface. The one `make quick` failure is the known frozen
worldlab report baseline recorded in [BACKLOG](BACKLOG.md#confirmed-code-gaps), not a regression.

| Command | Result |
|---|---|
| `make check` | Pass: no floats in deterministic crates; no hash collections, wall clock, unkeyed randomness or free threads in deterministic crates. |
| `make quick` | 333 passed, 1 failed, 2 ignored: the known `report::tests::no_sheet_names_a_followed_item_kind_without_linking_it` seed-1 sheet baseline. |
| `make determinism` | Pass: every default seed and battle scenario reproduced its hashes. |
| `cargo test --profile iteration-test -p a2-runtime -p a2-server` | a2-runtime 40 passed; a2-server 20 + 4 passed; the PostgreSQL and live-recovery drills ignored as usual. |
| `tools/protocol-export/run.sh --check` | Pass: the generated SDK protocol matches the Rust protocol. |
| `bun test` in `packages/sdk` | 58 passed, 2 skipped, 0 failed across 60 tests. |
| `npm --prefix client run typecheck` | Pass. |
| `npm --prefix client run build` | Pass: 1,264.23 kB minified, 351.19 kB gzip. |
| `npm --prefix client run test:two-client` | Pass: Kirito and Agil, mutual presence and movement, cross-control refused 409 four times, reload, pending reconcile, stale replay, connection loss, writer restart, twenty actors before and after, and both clients visible together after B returned to the square. |
| `npm --prefix client run test:shots` | Pass: town, walk and NPC at 1280x720, 1440x900 and 1920x1080 with camera framing checks; 60.1 fps and a 23,411-byte observation at 1440x900. |
| `npm --prefix client run test:purchase` (resuming request `b76d4785-dfe4-45c7-ae25-1659c0e130bf`) | Pass: the submitted request applied as Antidote, 300 -> 260 col and 0 -> 1 held, durable receipt order 5 at position 15431, and both survived a refresh. |
| `worldlab run --seed 1 --release <release> --day-cap 30` twice | Identical final hash `fa8f154e02ef4424188f454ed066e02bcca82d595db93b666638c5d8df13d50f`. |
| `worldlab history` then `worldlab verify` on the second run | Verified the same hash; rendering the page did not alter the world. |

The replay transcript is `.work/mvp-evidence/m8-replay.txt`; the two runs wrote `.work/tmp/m8-replay-a`
and `.work/tmp/m8-replay-b`. The second rendered `history.html` (126 decisions replayed) before
`verify` confirmed it unchanged.

The purchase was submitted and settled in the first harness run; that run then failed its own
post-settlement stack assertion because it counted the carried blade instead of the larder. The
committed harness now counts the bought kind and, when the receipt is already applied, reads the
before state from the clean-realm `.work/mvp/smoke/observation.json`. The resume run verified the
applied receipt, the purse and the larder across the refresh.

Measured presentation at 1440x900 with twenty actors and two claimed residents: 60.1 fps and a
23,411-byte observation. The default camera is 2x (about 22 tiles across at 1440x900, 20 at
1280x720 and 30 at 1920x1080) and every zoom level is an integer. The production bundle is
1,264.23 kB minified and 351.19 kB gzip. The client uses Phaser 3.90.0 (MIT); all art is original
procedural Canvas work in `client/src/textures.ts`.

## Screenshots

The final set is committed under `docs/tolbana-mvp/`; the complete capture runs (every size, every
surface, plus the M1-M7 sets) are regenerated under `.work/mvp-evidence` by `make mvp-shots` and
`make mvp-two-client`. The shop and refresh sets come from the applied-purchase run; the two-client
and recovered sets come from the two-browser run.

| Surface | File |
|---|---|
| Populated town, 1280x720 | `docs/tolbana-mvp/m8-town-1280x720.png` |
| Populated town, 1440x900 | `docs/tolbana-mvp/m8-town-1440x900.png` |
| Populated town, 1920x1080 | `docs/tolbana-mvp/m8-town-1920x1080.png` |
| A walk | `docs/tolbana-mvp/m8-walk-1440x900.png` |
| An NPC interaction | `docs/tolbana-mvp/m8-npc-1440x900.png` |
| A shop purchase | `docs/tolbana-mvp/m8-shop-1440x900.png` |
| The two-client scene | `docs/tolbana-mvp/m8-two-client-a-1440x900.png` (Kirito's view) and `m8-two-client-b-1440x900.png` (Agil's view), both showing the two claimed actors together at the square |
| The recovered session | `docs/tolbana-mvp/m8-recovered-1440x900.png` (Agil at the East Hills gate after the writer restart) |

The earlier M1-M7 captures remain under the names recorded in [TOLBANA-MVP](TOLBANA-MVP.md); the M8
set is the final one for the closeout.

## Known limitations

- One town. Wilderness, dungeon traversal, floor-boss presentation and a combat UI are the next
  slice; the battle engine remains `a2-battle`.
- A purchase settles at the actor's next decision, which the live realm paces at one simulation
  minute per real minute. The shop shows the pending receipt honestly; the wait can be long.
- The scene is polled whole for twenty actors (about 23 kB with two claimed residents). An
  incremental scene stream waits for a measured need.
- The town is presentation geometry for one location. A location without a compiled scene shows an
  explicit out-of-scope view; the client never fabricates Tolbana.
- Dialogue offers the world's supported `tell` and `confide` acts, not free conversation. There is no
  LLM, voice, quest UI or account system.
- Local profiles are trusted loopback identities, not authentication. `/join` is capped, not open.
- The tint is presentation only; it invents no weather and reads no client clock.
- The existing cast can leave Tolbana for a hunt or Floor 1; the client shows real absence.

## Next slice

Wilderness and dungeon presentation on the same authoritative contracts: scene transitions through
the existing travel routes, more than one compiled scene, a battle presentation driven by
`a2-battle`, and the protocol/session bumps those need. The first measured questions are the scene
stream for more actors and the purchase/decision latency a player actually feels.
