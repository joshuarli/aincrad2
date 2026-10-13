# Working in aincrad2

Read `docs/VISION.md` and `docs/ROADMAP.md` before changing anything
non-trivial. The design docs are the spec; if code and docs disagree, fix one
of them in the same change and say which.

## Hard invariants (the simulation is worthless if any of these break)

1. **Determinism.** `code version + content fingerprint + seed + input log`
   must reproduce a run bit-for-bit. `make determinism` (part of `make ci`) checks
   this by running each case twice in separate native processes and requiring
   identical hashes.
   - No `f32`/`f64` anywhere in `crates/{base,content,protocol,model,agent,sim,runtime,analysis,battle,battle-text}`
     (`make lint-floats` bans the tokens outright). Use `Permille`, `Score`, and the integer helpers in
     `a2_base::fixed`.
   - No `HashMap`/`HashSet` in simulation state or causal iteration. `make lint-banned`
     refuses them in `base`, `content`, `protocol`, `model`, `agent`, `sim`, `runtime` and `battle`.
     Use `Vec` indexed by ID, `BTreeMap`, or sorted `Vec`. Read-side analysis,
     narration, story recognition and tools may use `hashbrown` for lookup-only
     indexes; explicitly sort any iteration that contributes observable output.
   - No wall clock, no `std::time`, no `thread_rng`, no `rand::SmallRng`.
     All randomness comes from `a2_sim::rng::stream(seed, RngTag, a, b)`;
     `RngTag` discriminants are append-only.
   - Native threads may evaluate independent work against frozen inputs. Apply
     causal mutations and scheduler events in their existing total order; collect
     parallel results in input order with explicit ties.
   - Integer division rounds via the helpers in `a2_base::fixed` (floor
     semantics), never ad hoc. Overflow checks are on in every profile; overflow
     is a bug, not wraparound.
   - Tie-breaks are explicit and end in ascending ID order.
2. **Agents cannot see the world.** Native decision code lives in `a2-agent`,
   receives a borrowed `AgentView` and returns a `Turn`. Its production
   dependency graph cannot reach `a2-sim`; `battlelab check` checks the graph,
   excluding dev-dependencies. `a2-model` cannot reach `a2-agent` or `a2-sim`.
   A file in `a2-agent` that imports `World` in normal library code therefore
   does not compile.
   External controllers receive an owned `a2_protocol::Observation` with the same
   subjective fields. It must not import `World` or call `truth()`. If you need
   information in a decision, it must come from a belief, a perception, or the
   agent's own state. Only resolvers and observation code read truth.
3. **Decision and mutation are separate.** `a2_agent::decide_view(&AgentView, &Content) -> Turn`;
   `a2_sim::World::apply(player, turn)` validates against truth and mutates.
4. **One verb, one definition.** A verb is defined once in content plus one
   resolver in `sim::verbs`. Heuristic agents and the human client both go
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
  chronicle template(s).
- Every new chronicle kind ships with a sentence in the telling pack
  (`content/rules/telling/`), a significance weight and a schema: its roles and typed
  fields, which its sentence names and `World::record` checks. The compiler refuses a
  kind with no sentence and a sentence that names what its kind does not record.
- Every new story pattern (`content/rules/story/`) ships with a `fixture` that expects a
  match and names what a near miss lacked; the story pack does not compile without one.
  Its words are its own `told` and `history` lines, so adding one touches no Rust.
- New per-agent state needs a size note in `docs/architecture.md`
  (memory budget table).
- Keep individual creature, item and floor values in content. Application-wide
  balance controls, multipliers and runtime policy defaults belong only in
  `crates/base/src/calibration.rs`; compilation stores their effective values in
  the packs. Do not add scattered gameplay tuning literals or runtime globals.
  Structural limits and unit conversions remain code contracts.
  Complete producer profiles use the Rust-owned `CalibrationProfile`; the
  checked-in baseline, example grid and parameter catalogue live in `calibration/`.
  Regenerate those artifacts when their owner changes. Runtime consumers use
  compiled pack values, never a mutable profile or the producer's defaults.
- Fights are resolved only by `a2-battle`, and only `a2_sim::bridge` knows both the
  world and the engine. Every world monster, weapon, armor and draught needs one
  battle counterpart (`mirrors-monster` / `mirrors-item`), written in the same file;
  `a2-cardinal check-bridge content content` enforces it. Tune fights with
  `battlelab sweep` on the `floor1-*` scenarios, then judge with a world batch.

## Content tree

`content/` feeds the world pack, the battle pack, the narration pack, the story pack, the codex pack and the telling pack. A file says
which pack its declarations are for in one of two ways:

- `pack "world"` (or `"battle"`, `"text"`, `"story"`) as its first line, when the whole file is one
  pack's. Everything under `rules/` is written this way.
- `world { }`, `battle { }` and `text { }` blocks, when a thing's world side, fighting
  side and words belong together. A bestiary entry holds the creature's `monster`
  (level, drops), its `species` with natural weapons and techniques, and its `term`s
  and `verbs`. Put a new creature in `floors/<n>/bestiary/<creature>.kdl`, a new
  weapon type in `arsenal/<type>.kdl`, and never split one thing across directories.
  Story declarations stay in their own `rules/story/` files because their source
  must not affect the world pack fingerprint.
- `pack "codex"` files (`floors/<n>/codex.kdl`) hold what is said of items, places and
  creatures and what each creature eats. They are files of their own for the same
  reason; nothing in the simulation reads them. An item is described nowhere else:
  the world pack refuses a `describe` on anything a person can hold. `a2-cardinal codex-gaps content` lists
  what is still unsaid.
- `pack "telling"` files (`rules/telling/`) hold the words the world is told in: a
  `sentence` for each chronicle kind, and the named `template`s that life stories,
  chapters and offers are built from. The simulation may say them (a journal entry, an
  offer's description) but nothing decides on them and nothing hashes them, so rewording
  never changes a world's fingerprint and a saved run can be told again with
  `worldlab history RUN --telling content`. The world pack holds no sentence and no template.

Source order is ID order: files are read by path, declarations in file order. The
world, battle and text packs have root locks (`ids.lock`, `battle.ids.lock`,
`text.ids.lock`); commit all three. Story pattern indices are part of the fingerprinted
story pack and are saved with it. `pack.kdl` lists the floors that are built; a floor not listed may
sit in the tree unbuilt. Test fixtures that need one pack alone take it with
`a2_cardinal::export_facet`.

Large packs arrive as content cards (`content/cards/`, checked by
`a2-cards check-cards`); the request for one is printed by
`a2-cards pack-prompt --world content --battle content --template
docs/content/pack-prompt.template.md --examples tests/cards/sample`.

## Contracts (docs/STRUCTURE.md)

Protocol types live in `crates/protocol` as plain Rust and are the only boundary
between the simulation and its controllers; the wire rules and every version
constant are in `docs/STRUCTURE.md`. Bump the constant (`PROTOCOL_VERSION`,
`PACK_FORMAT`, ...) on any change that makes an old file misread. There is no
generated TypeScript or JSON Schema (see D53 in `docs/DECISIONS.md`).

## Commands

`make help` lists everything. There is no CI service: `make ci` (`check`, `test`,
`determinism` and the battle suites) is the gate a change must pass; `make quick`
(about two minutes) is the cheap subset of `make test` for the commonest breakage.
Determinism stores no pinned hashes, so intentional behavior changes need no
acknowledgement step; judge them with `worldlab batch` and `worldlab compare`
(see Testing). Clippy is not a gate: a change that compiles and passes `make ci` is
done, and nobody is asked to run clippy or clear its warnings. There is no formatter anywhere: do not add rustfmt config,
`cargo fmt` or format targets.

## Testing

During implementation, verify changed behavior with focused tests and reuse existing
artifacts. Run workspace-wide tests or `make ci` only for an explicit request for
that wider run or a specific integration risk left uncovered by focused checks;
state the reason first. Generic verification checklists use targeted repository
equivalents. The complete gate remains required before claiming full gate success.

- `make test` runs unit + property tests (money conservation, item ownership
  uniqueness, commitment lifecycle validity, no player in two places). Run one test
  as `docs/OPERATIONS.md` ("Development loop") says: a `-p` selection rebuilds
  every dependency.
- `cargo xtask determinism` (`make determinism`) fails only on real nondeterminism:
  no hash is stored.
- Behavior changes are judged with `worldlab batch` over three seeds (its default)
  and `worldlab compare`, not from a pinned hash. One seed is enough to smoke-test
  a merge; it judges nothing.

## Layout

```
crates/base       a2-base: IDs, fixed-point, time, keyed RNG
crates/allocation-audit a2-allocation-audit: opt-in native allocation and phase counters
crates/content    a2-content: compiled pack types, load, fingerprint
crates/release    a2-release: verified immutable six-pack artifacts and build identities
crates/protocol   a2-protocol: the controller contract
crates/model      a2-model: shared state, subjective views, pure reckonings
crates/agent      a2-agent: deterministic decisions over model views
crates/sim        a2-sim: world, scheduler, resolvers, bridge
crates/runtime    a2-runtime: deterministic sessions, plans, timed inputs and checkpoints
crates/server     a2-server: wall pacing, fenced PostgreSQL durability and committed publication
crates/analysis   a2-analysis: chronicle queries, bios, metrics
crates/story      a2-story: bounded recognition over typed chronicle events
crates/battle     a2-battle: battle engine, pack types, doctrine AI
crates/battle-text a2-battle-text: battle narration, beats, prose
crates/battlelab  battlelab CLI: scenarios, sweeps, checks, bench
crates/cardinal   a2-cardinal: KDL → pack compiler, content ID locks
crates/cards      a2-cards: content-card checking, schemas, prompts and imports
crates/worldlab   worldlab CLI
xtask/            determinism, lint-floats, lint-banned, ci
calibration/      baseline calibration profile, an example grid and the parameter catalogue
tools/            build-time engine identity source, release acceptance script, slow-tests.txt (tests `make quick` skips)
scripts/          refs.sh (reference runs), sample-run.sh (profiler wrapper of `make run`), visual/ (history-page harness)
content/          one tree for every pack (KDL); see "Content tree" below
  pack.kdl        the packs' name and the floors they are built from
  rules/          world/, battle/, text/, story/, codex/, telling/: shared rules per pack and authored observer patterns
  arsenal/        one file per weapon type: techniques, tells, the plain weapon, its words
  floors/<n>/     everything of a floor: world.kdl, items.kdl, boss.kdl, bestiary/<creature>.kdl
  apothecary/ cast/ garden/ larder/ whimsy/   floor-independent definitions
  icons/          <slug>.webp static pictures of items and creatures
  cards/          content-card packs as received (JSON); not compiled
tests/battle      battle scenarios and a test-only rules layer (KDL)
tests/cards       a small card pack the card checker's tests and the pack prompt use
tests/conformance protocol wire fixtures the protocol tests round-trip
docs/             design (the root README.md indexes it)
experiments/      content overlays + batch configs for A/B runs
```
