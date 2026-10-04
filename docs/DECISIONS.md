# Decisions

A running log. Each entry: what was decided, why, and what would make us revisit
it. Add new entries at the bottom; don't rewrite old ones, supersede them.

---

### D1 — Cleanroom, not a refactor
The old `aincrad` codebase is research material. Nothing is ported by default.
For any old mechanism, ask: what problem did it solve, do we still have that
problem, is the old solution still best?
*Revisit:* never; individual mechanisms may be re-adopted on their merits.

### D2 — The MVP is "Floor 1, headless"
The first deliverable simulates Floor 1 of Aincrad from login day until the floor
boss is defeated (or nobody is left trying), with no renderer. It exists to prove
or kill the cognition thesis and to fix the verb set, fact schema and controller
protocol.
*Revisit:* if Floor 1 cannot produce varied biographies, the MVP grows inward
(deeper cognition), never outward (more floors).

### D3 — 100 players in the MVP
Scaling is deferred. 100 players with ~10 beta testers is enough for social
structure on one floor and keeps every run small enough to read.
*Revisit:* Phase 2 raises the target to ~1,000; performance budgets are still
written per-agent so scale problems show up early.

### D4 — Episodes are atomic and resolve at completion
An activity (a hunt, a trip, an upgrade) is an episode with a duration. Its
outcome is computed once, when it ends, against world truth at that moment.
No pre-sampling, no mid-episode checkpoints. Every episode, `rest` and `wait`
included, is capped at 6 sim-hours so atomicity never looks wrong, and action
durations are truncated so they never run past the player's next obligation.
The one exception to atomicity is `wait`, which is woken early by a
counterparty's arrival, a message, or a commitment window opening.
*Revisit:* when the tactical layer (Phase 3) needs to enter an in-progress episode.

### D5 — No floats in the simulation; single-threaded
All simulation numbers are integers or fixed-point (permille / scaled integers).
Curves are piecewise-linear tables. No transcendental functions. The simulation is
single-threaded; WASM threads would need SharedArrayBuffer and cross-origin
isolation, and an event-driven scheduler at this scale doesn't need parallelism.
*Revisit:* deterministic parallelism may be added later as a native-only
optimization if profiling demands it.

### D6 — Permadeath for every player; the human is just a controller
There is no distinction between the human and a simulated player beyond who
chooses their actions. Saves are ironman: snapshots exist for crash recovery and
replay, never for undo. A run ends when the max floor is cleared or every player
is dead. In the MVP the max floor is 1. Experiments add a day cap (default 365);
hitting it is reported as "stalled", which is itself a result.
*Revisit:* never for the rules; UI affordances for the human are fine.

### D7 — External controllers are lockstep only
When an externally controlled player (human or MCP agent) reaches a decision
point, the simulation blocks until it answers. Their actions are recorded in the
input log, so runs with external players replay exactly.
*Revisit:* a real-time ratio may be layered on for the browser game, but the
simulation itself stays lockstep.

### D8 — Content is KDL compiled by Cardinal; no custom syntax in the MVP
Content (places, monsters, items, verbs, goals, methods, considerations, fact
kinds) is structured data in KDL, compiled by the Cardinal compiler into a
validated, direct-indexed pack with a fingerprint. Logic that content needs
(resolvers, consideration inputs, selectors) is named Rust functions referenced
by ID. A real DSL syntax is designed only after we know what verbs need to
express.
*Revisit:* Phase 4, if data-only definitions hit real limits.

### D9 — WebGPU comes after the MVP
The MVP builds for WASM and checks native/WASM hash equality in CI, but has no
renderer. The WebGPU observer is the first post-MVP phase.
*Revisit:* no.

### D10 — Four storage tiers
0. Input log + seed + content fingerprint + code version (always).
1. Snapshots, daily (always).
2. Chronicle: significant structured events with compact reason codes, bounded
   per agent (always; the game reads only this).
3. Full decision traces, generated on demand by replaying between snapshots
   (worldlab only; requires the matching binary).
*Revisit:* if Tier 2 grows beyond budget.

### D11 — Keyed, in-house RNG streams
Random draws come from streams keyed by `(seed, purpose, entity, episode)` using a
small in-house generator, not the `rand` crate's unspecified algorithms. Adding a
draw in one system does not shift draws elsewhere, which keeps A/B experiments
comparable (common random numbers) and survives crate upgrades.

### D12 — Fidelity never depends on observation
Choosing coarse vs. detailed resolution may depend only on simulation state (for
example, the human avatar's location), never on a camera or inspector.

### D13 — LLMs are inputs, never the heuristic agents' brains
Simulated players run deterministic heuristic cognition. LLM agents may play as
external players over MCP; their actions are inputs. Dialogue realization by LLM
may come later and must be non-authoritative.

### D14 — SAO IP lives only in content
Names, places and flavor are content-pack data. The engine contains no SAO names.

### D15 — Guilds and PK are out of the MVP
In canon, guild creation unlocks on Floor 3, which is a convenient scope cut.
Parties, repeated parties and raid groups give us organization-precursor data
first. Betrayal arrives through broken commitments, unpaid debts and lies rather
than player-killing.
*Revisit:* Phase 2.
