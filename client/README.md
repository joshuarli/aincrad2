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
override them with `?realm=…&profile=…`. The gateway target defaults to
`http://127.0.0.1:8787`; set `A2_GATEWAY_URL` before `make mvp-client` to proxy elsewhere.

To build the static files instead:

```sh
make mvp-client-build
```

`make mvp-scene` alone regenerates `client/public/scene/catalog.json` from
`target/mvp/current`. The file is a build artifact and is not committed.

## Controls

| Input | Action |
|---|---|
| Click a tile | Walk there by the deterministic server path |
| WASD / arrow keys | Step one tile in that direction |
| Mouse wheel | Zoom 1x, 2x or 3x, always integer scaling |

The avatar is the claimed actor. It moves only from the authoritative `SceneMotion` in the next
observation; the client interpolates the segment between its server endpoints and reconciles to
every newer snapshot. There is no local prediction, no client pathfinding, and a refused move is
shown from its receipt and changes nothing. The camera follows the interpolated position inside
the scene bounds.

## What it reads and writes

- `GET /v1/realms/:realm/profiles/:profile` for the active identity and release.
- `GET /v1/realms/:realm/profiles/:profile/observation` for the actor, scene and motion.
- `POST /v1/realms/:realm/profiles/:profile/commands` with `intent: { move: { scene, to } }`.
- `GET /v1/realms/:realm/profiles/:profile/commands/:request_id` polls the receipt.
- `scene/catalog.json`, exported by `a2-cardinal scene export` from the current release.

The client refuses to render when the catalog release differs from the realm release, when the
catalog is missing, when the scene has no digest, or when the actor's location has no compiled
scene. It never falls back to a captured map.

## Assets and limits

All tile, avatar and label art is drawn procedurally in `src/textures.ts`. There are no copied maps
or third-party sprite sheets. Phaser 3.90.0 is MIT licensed; see [assets/LICENSES.md](assets/LICENSES.md).

M3 renders the observer only. Other actors, interaction, dialogue, combat, vendors and inventory
arrive with later slices. The town is Tolbana only; a location without a compiled scene shows an
explicit out-of-scope message. The exits are labelled geometry, not a travel UI.
