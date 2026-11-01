# Tolbana client

The server-backed town view for the Tolbana MVP. It renders one compiled `SceneDef` from the
release the realm is running, and reads only the claimed actor's profile and observation from the
gateway. It owns no gameplay, no canonical position, no NPC AI and no purchases.

## Run

From the repository root, with the realm already set up:

```sh
make mvp-dev      # writer and gateway on 127.0.0.1:8787
make mvp-client   # export the current release's scene catalog and run Vite on 127.0.0.1:5173
```

Open <http://127.0.0.1:5173>. The realm and profile default to `tolbana-mvp` and `mvp-kirito`;
override them with `?realm=…&profile=…`. Add `?dev=1` (or press F2) for the development readout.
The gateway target defaults to `http://127.0.0.1:8787`; set `A2_GATEWAY_URL` before
`make mvp-client` to proxy elsewhere.

To build the static files instead:

```sh
make mvp-client-build
```

`make mvp-scene` alone regenerates `client/public/scene/catalog.json` from
`target/mvp/current`. The file is a build artifact and is not committed. `make mvp-shots` runs the
presentation harness in `tests/m8-shots.mjs` against a live realm; it does not buy. The applied-shop
run is `npm --prefix client run test:purchase`, which can wait for the actor's next decision.

## Controls

| Input | Action |
|---|---|
| Click a tile | Walk there by the deterministic server path |
| WASD / arrow keys | Step one tile in that direction |
| E or the prompt | Talk to the nearest resident, or open the nearest shop |
| Escape | Close the dialogue or shop window |
| Mouse wheel | Zoom 1x, 2x or 3x, always integer scaling; starts at 2x |
| F2 | Toggle the development readout and numeric inspection facts |

The avatar is the claimed actor. It moves only from the authoritative `SceneMotion` in the next
observation; the client interpolates the segment between its server endpoints and reconciles to
every newer snapshot. There is no local prediction, no client pathfinding, and a refused move is
shown from its receipt and changes nothing. The camera eases toward the interpolated position and
clamps to the scene bounds.

Names are shown for the player, the hovered resident and the opened resident. A gold ring marks the
hovered or selected resident. The dialogue window draws a portrait from the actor's appearance and
offers only the social acts the observation lists. The shop window lists the current stock, purse
and quote and keeps the receipt path of the server. An open window lifts the actor; when the bottom
of the map would leave them behind the window, the window moves to the top instead.

## Presentation

The town is drawn as a ground tilemap plus depth-sorted roofs, tree canopies, bushes, stalls and
signposts. Ground tiles choose deterministic variants from the scene coordinates. Avatars have four
facings, an idle pose and two walk poses; palettes come from the actor's authoritative appearance
variant and the weapon silhouette from the belt or back. A screen-space tint is interpolated from
`Observation.time.minute_of_day`; it is presentation only, with no client clock and no weather.
The HUD keeps place, actor name, a compact health bar and one notification line. Col, level, tile
and relationship numbers are development-only.

## What it reads and writes

- `GET /v1/realms/:realm/profiles/:profile` for the active identity and release.
- `GET /v1/realms/:realm/profiles/:profile/observation` for the actor, scene, time and motion.
- `POST /v1/realms/:realm/profiles/:profile/commands` with a move or act intent.
- `GET /v1/realms/:realm/profiles/:profile/commands/:request_id` polls the receipt.
- `scene/catalog.json`, exported by `a2-cardinal scene export` from the current release.

The client refuses to render when the catalog release differs from the realm release, when the
catalog is missing, when the scene has no digest, or when the actor's location has no compiled
scene. It never falls back to a captured map.

## Assets and limits

All tile, prop, avatar, portrait and label art is drawn procedurally in `src/textures.ts`. There
are no copied maps, third-party sprite sheets or font files. Phaser 3.90.0 is MIT licensed; see
[assets/LICENSES.md](assets/LICENSES.md).

The town is Tolbana only; a location without a compiled scene shows an explicit out-of-scope
message. The exits are labelled geometry, not a travel UI. Combat, account systems, voice and
free-form conversation are out of scope.
