# Working in aincrad2

Read `docs/VISION.md` and `docs/mvp/README.md` before changing anything
non-trivial. The design docs are the spec; if code and docs disagree, fix one
of them in the same change and say which.

## Hard invariants (the simulation is worthless if any of these break)

1. **Determinism.** `code version + content fingerprint + seed + input log`
   must reproduce a run bit-for-bit. CI checks this natively, with separate
   processes; the browser build must keep compiling from the same sources and
   keeps the rules below, but no gate compares its hashes with native ones.
   - No `f32`/`f64` anywhere in `crates/{base,content,protocol,sim,analysis,battle,battle-text}`
     (`#![deny(clippy::float_arithmetic)]` plus `make lint-floats`, which bans
     the tokens outright). Use `Permille`, `Score`, and the integer helpers in
     `a2_base::fixed`.
   - No `HashMap`/`HashSet` in simulation state or in any iteration that affects
     results (`clippy.toml` `disallowed-types`). Use `Vec` indexed by ID,
     `BTreeMap`, or sorted `SmallVec`.
   - No wall clock, no `std::time`, no `thread_rng`, no `rand::SmallRng`.
     All randomness comes from `a2_sim::rng::stream(seed, RngTag, a, b)`;
     `RngTag` discriminants are append-only.
   - Native threads may evaluate independent work against frozen inputs. Apply
     causal mutations and scheduler events in their existing total order; collect
     parallel results in input order with explicit ties. The browser build uses
     the serial calculation, which must produce the same result.
   - Integer division rounds via the helpers in `a2_base::fixed` (floor
     semantics), never ad hoc. Overflow checks are on in every profile; overflow
     is a bug, not wraparound.
   - Tie-breaks are explicit and end in ascending ID order.
2. **Agents cannot see the world.** Decision code receives `AgentView` and
   returns a `Turn`. It must not import `World` or call `truth()`. If you need
   information in a decision, it must come from a belief, a perception, or the
   agent's own state. Only resolvers and observation code read truth.
3. **Decision and mutation are separate.** `decide(&AgentView) -> Turn`;
   `world.apply(player, turn)` validates against truth and mutates.
4. **One verb, one definition.** A verb is defined once in content plus one
   resolver in `sim::verbs`. Heuristic agents, the human client and MCP all go
   through the same `Turn`/`Act` types. Never add a code path that only one
   controller kind can use.
5. **No protagonist exceptions.** The human is a `Controller::External`. No rule
   checks whether a player is human.
6. **Content IDs are dense within one pack.** Cardinal regenerates
   `content/ids.lock` (and the battle and narration locks beside it) from
   deterministic source order; commit them. Authored
   definitions may be deleted without tombstones. IDs can change across packs,
   so never load histories or snapshots with a different content fingerprint.
   The legacy append-only enforcement remains disabled outside its tests.

## Conventions

- Typed newtype IDs for everything persistent (`PlayerId(u32)`, `LocationId(u16)`…).
  No string identity at runtime.
- Runtime players and items retain their `Vec` slots after death or destruction
  so history can reference them within a run. This does not require retaining
  removed authored content definitions.
- Every new verb ships with: content definition, resolver, resolver unit tests,
  chronicle template(s), and an entry in the MCP tool schema test.
- Every new chronicle kind ships with a text template and a significance weight.
- New per-agent state needs a size note in `docs/mvp/architecture.md`
  (memory budget table).
- Prefer data in content over constants in code. A tuning number in Rust is a
  bug unless it is a structural limit.
- Fights are resolved only by `a2-battle`, and only `a2_sim::bridge` knows both the
  world and the engine. Every world monster, weapon, armor and draught needs one
  battle counterpart (`mirrors-monster` / `mirrors-item`), written in the same file;
  `a2-cardinal check-bridge content content` enforces it. Tune fights with
  `battlelab sweep` on the `floor1-*` scenarios, then judge with a world batch.

## Content tree

`content/` feeds the world pack, the battle pack and the narration pack. A file says
which pack its declarations are for in one of two ways:

- `pack "world"` (or `"battle"`, `"text"`) as its first line, when the whole file is one
  pack's. Everything under `rules/` is written this way.
- `world { }`, `battle { }` and `text { }` blocks, when a thing's world side, fighting
  side and words belong together. A bestiary entry holds the creature's `monster`
  (level, drops), its `species` with natural weapons and techniques, and its `term`s
  and `verbs`. Put a new creature in `floors/<n>/bestiary/<creature>.kdl`, a new
  weapon type in `arsenal/<type>.kdl`, and never split one thing across directories.

Source order is ID order: files are read by path, declarations in file order. Each
pack has its own lock at the root (`ids.lock`, `battle.ids.lock`, `text.ids.lock`);
commit all three. `pack.kdl` lists the floors that are built; a floor not listed may
sit in the tree unbuilt. Test fixtures that need one pack alone take it with
`a2_cardinal::export_facet`.

Large packs arrive as content cards (`content/cards/`, checked by
`a2-cardinal check-cards`); the request for one is generated by
`a2-cardinal pack-prompt` into `docs/content/PACK-PROMPT.md`.

## Contracts (docs/STRUCTURE.md)

7. **Rust defines every cross-boundary type.** Protocol types live in
   `crates/protocol`; TypeScript and JSON Schema are generated with
   `make codegen` and committed. Never hand-edit `generated/` or `schemas/`.
   Externally tagged enums, kebab-case variants, snake_case fields, no 64-bit
   integers. Bump `PROTOCOL_VERSION` / `PROJECTION_VERSION` / `PACK_FORMAT` on
   breaking changes.

## TypeScript / web tooling

- Deno is the TS task layer (`deno task lint|typecheck|test|check`);
  `make lint|typecheck|test` delegates to it. Deno owns no dependencies.
- pnpm is the sole npm dependency + lockfile authority (`pnpm-lock.yaml`
  committed, `packageManager` pinned). Never add another package manager or
  lockfile; never run npm/yarn/bun install commands.
- Lint is Oxlint type-aware (`.oxlintrc.json`); typecheck is TypeScript 7
  (`tsconfig.base.json`, full strict incl. `erasableSyntaxOnly`). Tests are
  Vitest for TS logic. There is no formatter anywhere — do not add
  rustfmt/Biome/Prettier/ESLint config, `cargo fmt`, or format targets.
- No frontend framework exists yet (observer arrives Phase 1); when it does,
  the stack is Solid 2 via Start mode in `@solidjs/vite-plugin` + Vite 8, and
  Effect 4 at I/O boundaries. Do not introduce React, SolidStart, Jest,
  ESLint, or CommonJS.

## Commands

`make help` lists everything. Before pushing: `make check test determinism`.
After changing `crates/protocol`: `make codegen`. Determinism stores no pinned
hashes, so intentional behavior changes need no acknowledgement step; judge
them with `worldlab batch` and `worldlab compare` (see Testing).

## Testing

- `cargo test` runs unit + property tests (money conservation, item ownership
  uniqueness, commitment lifecycle validity, no player in two places).
- `cargo xtask determinism` runs each determinism seed, and each battle scenario
  marked for it, twice in separate native processes and requires identical
  hashes. No hash is stored, so a failure always means real nondeterminism.
- Behavior changes are judged with `worldlab batch` over ≥20 seeds and
  `worldlab compare`, not from one run and not from a pinned hash.

## Layout

```
crates/base       a2-base: IDs, fixed-point, time, keyed RNG           (wasm-ok)
crates/content    a2-content: compiled pack types, load, fingerprint    (wasm-ok)
crates/protocol   a2-protocol: the cross-language contract              (wasm-ok)
crates/sim        a2-sim: world, scheduler, agents, verbs, storylets    (wasm-ok)
crates/analysis   a2-analysis: chronicle queries, bios, metrics         (wasm-ok)
crates/battle     a2-battle: battle engine, pack types, doctrine AI      (wasm-ok)
crates/battle-text a2-battle-text: battle narration, beats, prose       (wasm-ok)
crates/battlelab  battlelab CLI: scenarios, sweeps, checks, bench       (native)
crates/cardinal   a2-cardinal: KDL → pack compiler, ids.lock            (native)
crates/worldlab   worldlab CLI                                          (native)
crates/mcp        MCP server over the controller protocol               (native)
crates/wasm       wasm-bindgen entry points for the browser             (wasm32)
xtask/            codegen, determinism
web/packages/     @aincrad2/protocol (generated), @aincrad2/engine, …
content/          one tree for all three packs (KDL); see "Content tree" below
  pack.kdl        the packs' name and the floors they are built from
  rules/          world/, battle/, text/: what belongs to no floor and no weapon
  arsenal/        one file per weapon type: techniques, tells, the plain weapon, its words
  floors/<n>/     everything of a floor: world.kdl, items.kdl, boss.kdl, bestiary/<creature>.kdl
  cards/          content-card packs as received (JSON); not compiled
tests/battle      battle scenarios and a test-only rules layer (KDL)
tests/cards       a small card pack the card checker's tests and the pack prompt use
docs/             design
experiments/      content overlays + batch configs for A/B runs
```
