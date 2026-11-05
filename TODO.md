Prefix: AINC
Next: 7

### AINC-6 · P3 · Migrate the parked Tolbana MVP client from Phaser 3 to Phaser 4

- **Area:** Dependencies
- **Where:** `client/package.json`, `client/package-lock.json`, `client/src/main.ts`, `client/src/town.ts`, `client/src/textures.ts`, `client/vite.config.ts`, `client/tsconfig.json`
- **Problem:** `client` is pinned to `phaser 3.90.0` (latest 3.x). Latest stable Phaser is 4.x (4.2.1 checked 2026-11-05); a test bump broke typecheck at `client/src/town.ts:327` because `map.createLayer(...)` returns a Phaser 4 layer union (including GPU tilemap layer) not assignable to `Phaser.Tilemaps.TilemapLayer | null`. The MVP is parked, so this is not breaking current work, but staying on Phaser 3 accumulates migration debt for `TownScene` (tilemap/camera/input/scale/pointer/keyboard/math/color types), game bootstrap in `main.ts`, and dynamic texture/graphics usage in `textures.ts`. Vite 8/TS 7 are already in use in the client.
- **Recommendation:** Bump `client` to latest Phaser 4.x; fix `createLayer` typing to the actual Phaser 4 return/base type without blind casts; audit/replace moved `Phaser.Types.*` and `Scale`/input event APIs; verify tilemap, camera centering/anchor/zoom, wheel/keyboard/pointer input, lighting (`Phaser.Display.Color`/math), and texture generation behavior; keep MVP behavior unchanged and changes narrow to compatibility. Verify with `cd client && npx tsc --noEmit && npm run build` plus manual/local smoke against the gateway.
- **Fix with:** none
- **Effort:** M

### AINC-3 · P4 · Gateway closes excess connections without a busy reply or a count while an overload reply is in flight

- **Area:** Concurrency
- **Where:** `crates/gateway/src/server.rs:120-128`
- **Problem:** At capacity (`connections.len() >= MAX_BRIDGE_REQUESTS`), only one `overloaded` reply task runs at a time. A connection accepted while it runs is dropped by the `continue`, so the client sees an immediate close rather than a 503, and the operator has no count of refusals. It does not hang. The gateway is a trusted-local operator tool, so more than 64 concurrent connections is unlikely.
- **Recommendation:** Answer each overloaded connection with the existing busy reply (bounded), and count refusals.
- **Fix with:** lifecycle-concurrency
- **Effort:** S
