# Decisions

The log of choices that still bind, each as decision, reason and consequence. Ids are cited from code
and other documents and never change. An entry that a later one replaced is kept as one line saying
so. Format versions and gate sizes live in code (`PACK_FORMAT`, `SAVE_FORMAT`, `PROTOCOL_VERSION`,
`BATTLE_PACK_FORMAT`, `SCENARIO_FORMAT`, `MEMORY_GATE_BYTES_PER_PLAYER`), not here.

---

### D1 — Start from the agent model
Mechanisms are adopted on their merits: what problem does it solve, do we still have it, is this the best
solution. *Revisit:* never; a mechanism may be re-adopted on its merits.

### D2 — The MVP is "Floor 1, headless"
The first deliverable simulated Floor 1 with no renderer, to prove or kill the cognition thesis and fix the
verb set, fact schema and controller protocol. If Floor 1 could not produce varied biographies the MVP would
grow inward (deeper cognition), never outward (more floors). Ten floors are now built (`content/pack.kdl`);
see D59, D64 and D65.

### D3 — 100 players in the MVP
Superseded by D66 (a world is 200 people; `count` in `content/rules/world/population.kdl`).

### D4 — Episodes are atomic and resolve at completion
An activity is an episode with a duration. Its outcome is computed once, when it ends, against truth at that
moment: no pre-sampling, no mid-episode checkpoints. Every episode, `rest` and `wait` included, is capped at
`max-episode-minutes` (360), and durations are truncated so they never run past the player's next obligation.
`wait` alone is woken early (a counterparty's arrival, a message, a commitment window). A fight played by hand
replays the episode instead of pausing it (D45).

### D5 — No floats; deterministic parallel calculations
Simulation numbers are integers or fixed-point (permille, scaled integers); curves are piecewise-linear
tables; no transcendental functions. Native workers may evaluate independent candidates against one frozen
view, with results in input order and the existing tie-breaks. Causal mutation and scheduler events keep their
serial total order. Independent seed runs may run concurrently.

### D6 — Permadeath for every player; the human is just a controller
No rule distinguishes the human from a simulated player. Saves are ironman: snapshots serve crash recovery and
replay, never undo. A run ends when the top floor falls or everyone is dead; a day cap (default 365) ends it as
"stalled", which is itself a result.

### D7 — External controllers are lockstep only
The simulation blocks at an external player's decision point. Their turns go in the input log, so runs with
external players replay exactly. A real-time ratio may be layered on a game client, never the simulation.
(Live sessions with pacing are host concerns; see D86.)

### D8 — Content is KDL compiled by Cardinal; no custom syntax
Content is structured data in KDL, compiled into a validated, direct-indexed pack with a fingerprint. Logic
content needs (resolvers, consideration inputs, selectors) is named Rust functions referenced by id. Observe
storylets moved into content patterns (D63); offers, methods, considerations and selectors still follow this.
*Revisit:* if data-only definitions hit real limits.

### D9 — WebGPU comes after the MVP
No renderer exists; the observer is a later campaign. The WASM build and hash check it first described are
gone (D52, D53).

### D10 — Four storage tiers
0. Input log + seed + content fingerprint + code version (always). 1. Daily snapshots (always). 2. Chronicle:
significant structured events with compact reason codes, bounded per agent; the only tier the game reads.
3. Full decision traces, regenerated on demand by replaying between snapshots (worldlab only, needs the
matching binary).

### D11 — Keyed, in-house RNG streams
Draws come from streams keyed by `(seed, purpose, entity, episode)` using a small in-house generator, not
`rand`. Adding a draw in one system does not shift draws elsewhere, so A/B runs stay comparable and crate
upgrades are safe.

### D12 — Fidelity never depends on observation
Coarse versus detailed resolution may depend only on simulation state, never on a camera or inspector.

### D13 — LLMs are inputs, never the heuristic agents' brains
Simulated players run deterministic heuristics. An LLM playing as an external player is an input source whose
actions are logged. The MCP server that offered this was removed (D53). Dialogue realisation by an LLM, if it
comes, is non-authoritative.

### D15 — Guilds and PK are out of the MVP
Superseded by D59 (organisations are in) and D72 (guild, crime and killing rules).

### D16 — Monorepo with Rust-defined contracts
One Rust workspace (`crates/<name>` is package `a2-<name>`, plus `xtask`), content and docs. Every
cross-boundary type is plain Rust in `a2-protocol`: externally tagged enums, kebab-case variants, snake_case
fields, no 64-bit integers, a version constant per boundary. `make` is porcelain over cargo and `cargo xtask`;
no formatter. D53 removed the TypeScript workspace and generated contracts. Spec: `docs/STRUCTURE.md`.

### D17 — Storylets are how authored content meets simulated history
Three kinds: **offer** (social acts from a player's own view; quests between players are real commitments),
**observe** (recognition into a story log nothing in the simulation reads) and **event** (authored
interventions through game-layer actors; never built). Matching is anchored and bounded, never a global
query engine. Offers replaced the hand-written social-policy rules. D63 moved observe storylets into the story
pack. Spec: `docs/STORYLETS.md`.

### D18 — No grind
Progress comes from few, dangerous, rewarding fights plus discovery, trade and knowledge, under the same
rules for every player: a won encounter pays a fixed share of a level (`encounter-xp`) scaled by danger to
the party and by party size, so carries and safe group farming do not pay; hunting is tiring; zones have
finite, slowly respawning spawn pools; every win drops something that matters; skill proficiency is
danger-scaled; reaching a new place pays (`discovery-xp`), hearing of it pays nothing. Level cost is
`xp-first-level` grown by `xp-growth` per level. Fight variance is low so outcomes follow preparation and
knowledge (the mechanism is D37). *Revisit:* if careers stall for lack of progression, tune the curves, never
add filler fights.

### D19 — Version the headless boundaries
The controller contract, compiled content and snapshots each carry a version constant and a header; breaking
changes bump them. Snapshot restore rejects a different content fingerprint; replay is checked against
recorded hashes (D51).

### D20 — Explicit social work and terminal settlement
Contracts for heuristic and external controllers alike:
- `AnnounceRaid` creates the open sign-up and the organiser's attendance obligation; recruitment adds duties
  to it. `PartyInvite` needs co-location; remote friends use `Meet` with a place and window first.
- `Use` consumes a stackable consumable by item-kind id. Commissions pay after an actual upgrade attempt and
  return, whatever its success. A `Pay` or bundle `Col` amount above `i32::MAX` is invalid.
- World termination voids all pending duties exactly once.
- A malformed turn rejected before instant acts preserves body, inventory, commitments and scheduling, and
  records a bounded failure diagnostic; a domain failure after instant acts keeps those acts. Retry
  exhaustion advances through a real waiting episode and carries the last diagnostic into the next
  observation. Party followers acknowledge the leader's action with a nonzero `Wait`.

New proposal terms change protocol and resolver together, never a controller-specific rule.

### D21 — MVP go/no-go needs evidence
Superseded by D23, D24, D26 and D65. Implementation alone never established the thesis; the gates that remain
are the Makefile targets.

### D22 — The first baseline failed the gates
Superseded by D26. (The first 20-run baseline stalled and missed speed and memory gates.)

### D23 — Scripted external replay verifies the controller boundary
Deterministic scripted external turns replay from their input log to the same hash. Paid model trials are
optional research and block nothing.

### D24 — Defer automatic gossip
Originally `gossip-facts 0` disabled automatic tavern gossip and unsolicited fact-sharing. Superseded in part:
the shipped pack authors `gossip-facts 2`, so both are on. Explicit Tell, paid exchanges and guidebooks were
always shared controller paths. The hidden-location three-hop emergence requirement stays removed; its detector
is optional analysis.

### D25 — Gentler combat, repaired raid planning
The owner lowered difficulty and fitted boss budgets to a prepared small raid. As a mechanism this is
superseded by D37 and D46 (every fight is a battle-engine fight); permanent death, surprise and rewards were
unchanged. `make test` runs optimised, with debug assertions and overflow checks.

### D26 — Smaller raids and reduced emergence acceptance
Raid formation and continued membership need two participants. Specialist smiths, information brokers and
death-caused career changes are reported, not required. Determinism, external replay, speed, memory,
chronicle and invariant gates and the human biography review stay. The seed counts originally attached
(20 seeds, 14 of them) are replaced by D65 (three seeds, a pattern in two).

Raid planning rules that still hold: attendance results within a plan stay inside the eight commitment
references and count when proposing more work; followers' advertised work is forecast; initial travel needs a
held route and later steps stay lazy; an organiser needs a held route to the boss before announcing; raid
attendance must refer to the actual signup, and a turn may not announce the same organiser's raid twice.
Invariant validation rejects overdue activities for living players, and individual completion wakes are
preserved for members outside a new raid.

### D27 — Faster experiments, curated lives, editable content identity
Independent seed runs and checks use bounded native workers. Biographies use authored templates and recorded
storylet evidence with at most twelve curated beats and durable causal links. Content ids are regenerated
densely from source order (D48), and player names are composed from authored given/family pools by the seeded
name stream. Runtime slots stay stable for history; snapshots still require the exact content fingerprint.
Raid formation captures each shared boss-pattern belief with its original sender before sharing mutates the
listeners' beliefs, so provenance is right.

### D28 — Remove pinned golden hashes and `make bless`
The committed hash file and the bless ceremony are gone: it moved on every intended change and every content
fingerprint change, so a failure meant "something changed", not "something is nondeterministic".
`cargo xtask determinism` checks self-consistency only (D52); nothing is stored. Behaviour drift is judged by
`worldlab batch` (default three seeds) and `worldlab compare`. *Revisit:* if drift in supposedly
behaviour-preserving refactors becomes a problem; compare the hashes of two git refs rather than storing them.

### D29 — Rich battle is part of the MVP
`docs/BATTLE.md` replaced the abstract combat resolver with a deterministic, event-driven battle engine:
anatomy, per-part armour, phased actions, a perception-limited decision layer and narration. It supersedes the
"abstract combat" framing of D2 and D18.

### D30 — Battle crates independent of the world
`a2-battle` (engine), `a2-battle-text` (narration) and `a2-battlelab` (CLI). The engine depends only on
`a2-base`, `serde`, `postcard` and `blake3`; `a2-battle-text` adds `a2-battle`, `hashbrown` and `minijinja`.
Neither reaches `a2-sim`, `a2-content` or `a2-cardinal`, which `battlelab check` verifies from `cargo metadata`.
The engine is developed, balanced and verified without the world. Battle packs and scenario packs have their
own formats (`BATTLE_PACK_FORMAT`, `SCENARIO_FORMAT`).

### D31 — `ceil_div` in `a2-base`
`a2_base::fixed` floors everywhere. Durations alone need a ceiling, since positive work must never take zero
time: `ceil_div(a, b)` for non-negative `a` and positive `b`, under the engine's one duration rule
`scaled(ticks, rate) = ceil_div(ticks * 1000, rate)`.

### D32 — Battle expression vocabulary: three additions
Battle content composes a closed set of quantities, predicates and selectors (BATTLE.md Appendix E). Added
because doctrines and conditional effects cannot be written without them: `threat-eta`, `of-actor(q)` and
`proficiency`. Extending the vocabulary stays an engine change that needs an entry here.

### D33 — `opening`, and a guess for unread blows
Predicate `opening(range)` holds when an enemy in range is open, helpless or recovering, so a doctrine can
punish a miss. `threat-eta` counts a blow the watcher saw coming but could not time as landing `unread-eta`
ticks after it was first seen: a novice still covers up, less precisely than a veteran.

### D34 — Retreat and potion thresholds are quantities
`retreat-threshold` and `potion-threshold` are vitality shares a combatant brings (the world's `Policy`) or takes
from its doctrine. The doctrine AI has no built-in retreat or potion behaviour: it flees, yields or drinks only
where an ordered rule says so.

### D35 — Battle space: a front line that holds
Each side has a home end. A combatant advancing away from home is stopped and engaged by the first enemy
front-liner with room to hold it, so the rear is protected while someone stands in front with engagement
capacity to spare. Turning away from an enemy one is locked with gives it its reaction unless the move is
forced or careful. Doctrines gain `threat` (how much a perceived combatant has hurt the asker) and `distance`;
species gain `bulk`, a permille scale on part integrity.

### D36 — A test layer over the battle rules pack
The engine supports spells; Floor 1 ships none. A battle pack compiles from layers: `content` is the pack the
world uses, `tests/battle/content` sits on top for scenarios, checks and the determinism run. A layer may add
entries, never redefine; ids are dense in layer order and tags are seeded from the layer below, so rules-pack
ids are identical with or without the test layer. Each layer has its own `ids.lock`. The base pack must lint
clean alone.

### D37 — Every encounter is a battle
The world resolves every encounter in the battle engine through `sim::bridge`: people, monsters and gear go in
as a `Setup`, what the fight left on them comes back from the `Outcome`. Level is the battle attribute
`experience`; nothing else about a person's attributes changes with level. Hit points remain the world's measure
between fights and move by the share vitality moved in the fight. Injuries, stress and what a weapon has taught
carry between fights. The boss moved onto the engine in D46.

### D38 — A kept fight is its setup
A run keeps a bounded number of fights, most significant first, each as its `Setup` plus the digest of the end
state; readers resolve it again for the Log and Trace. Engine determinism makes this a record, not a recipe:
invariant checks re-resolve each kept fight and compare digests, and a snapshot restores only beside the
battle pack it was made with. A full Log per fight would not fit the per-player memory budget.

### D39 — The world pack names things; the battle pack says what they are in a fight
Monsters, weapons, armour and draughts are world content (prices, drops, levels). Each has one battle
counterpart that declares what it mirrors (`mirrors-monster`, `mirrors-item`); `a2-cardinal check-bridge`
requires exactly one, and the battle pack's `bridge` block carries every number the mapping needs. The
narration pack owns words; the world pack holds no battle-log verbs.

### D40 — Knowing is three predicates and one relation between facts
Knowledge reaches decisions through the view only. The battle vocabulary gains quantity `threat-read` and
predicates `believes(fact, value)` and `expects(tag)`. A briefing, a rumour and an observation are the same
`KnowledgeFact`; `believes` does not ask the source, which is how a wrong briefing picks the wrong ability.
Facts may `contradict` another: becoming sure of one by sight discards the other when it was only told, and
`FactLearned` records what was overturned. Pattern memory is per watcher and opponent (the last eight
techniques watched, with counts) and raises the reading of a repeated technique through the ordinary
thresholds, so no counter-bonus exists. A feint is an ordinary ability whose first cue is a skill's. The world
side is one fact kind, `monster-technique`; a fighter's surest reading replaces the belief they went in with.
*Revisit:* if per-technique facts are wanted in the world, the kind needs a second argument.

### D41 — Storylets read techniques; a sharper reading can replace a plainer one
The closed storylet vocabulary gains `tagged=`, `same-technique`, `knew` and the qualifiers `timed` and
`overturning`. `supersedes` is authored, not inferred: telling both a tell recognised and a telegraph punished
says one moment twice, but two readings of one death can both be worth telling and only the author knows which
pairs are one story. A blanket "heaviest reading wins" rule was tried and rejected.

### D42 — Words are abilities and move only nerve, knowledge and intent
Speech acts are abilities with the `speech` intent, chosen by doctrine rules on the speaker's own clock; there
is no second decision path. Nerve: a rally restores morale within earshot. Knowledge: `warn` hands a listener
the speaker's reading of blows in flight, `tell` hands over what the speaker is sure of about the enemies, held
less surely than the speaker holds it. Intent: a taunt narrows the hearer's hostile choices to the speaker,
`order` lets a leader set the side's focus, which allies weigh and do not obey blindly. Added: `watched-read`
and `leads`. Words engage nobody. A warning adds timing, not sight; hearsay never overwrites an observation.
*Revisit:* a call-out lets a listener who then watches a technique once become nearly as sure as a veteran, so
no shipped doctrine uses it until that is calibrated.

### D43 — The body between fights is the world's; three verbs see to it
What a fight leaves on a person is world state (`Wounding`), handled by verbs every controller shares:
`treat`, `rest-to-heal` and `craft-prosthetic`. A wound's healing profile is its days, whether it needs
treatment and whether it is permanent; the numbers tying world time to battle wounds live in the battle pack's
`bridge` block. Treatment needs no skill and may be one's own; a healer's trade would be a second smithing
(career, skill slot, market) and nothing asks for it yet. A made part is an item with a maker, mirrored by a
battle `prosthetic` definition.

### D44 — What a fight meant is read, never written back
Story shapes found in kept fights become biography lines and tellings, both in the analysis layer and report,
from the kept `Setup`, the chronicle as of the fight and the narration pack. Nothing is written into the
simulation's chronicle: storylets and phrases are narration content, and if recognising one changed world
state a copy edit would change the world hash. A recalled fact is a `Citation`, and a telling is checked
against its dossier by citations alone.

### D45 — A fight that waits is replayed with one more choice, never held half-run
An external controller plays a fight by answering one decision at a time. The world keeps no suspended
`Battle`: it tries the ending episode on a copy, and if a fight needs a choice not yet made, discards the copy
and asks. Each answer is appended to the episode's choices and the episode ends again from its start. The
alternative, a resumable encounter loop with a stored battle snapshot, touches every action that meets things,
adds a second kind of in-flight state to snapshots and a second kind of replay input. Cost: a world copy and
re-resolution per human decision. The choice is the turn's action `battle-move` (instant; a fight in progress
offers no other), and the observation's `BattleRequest` is built from the `CombatView` alone, so a human sees
what a doctrine sees. *Revisit:* if the copy is felt at scale, copy only the group and what its fights touch.

### D46 — The boss is a fight like any other
The boss runs through `World::attempt_boss` (`sim::boss`) and the same `engage` path as every encounter, always
kept as a fight naming its boss. The legacy exchange loop, its records, `battles.bin`, the old sheet and the
tuning keys only it read are deleted. The world keeps only what a group goes in believing, what the boss has
left from earlier attempts and what follows from the end. A believed pattern becomes knowledge of the look of
its techniques, so a wrong belief costs what misreading a blow costs; the stale story is authored as
techniques that begin like the real ones and land later. Phases are a script the boss brings (doctrine, status,
reinforcements at each threshold). A boss is bigger, not exempt: gauges carry a `scale`, and the lint refuses a
`boss`-tagged species without poise and shock gauges or with a technique that takes control off itself.
Reinforcements may be authored per so many raiders. Cost: the boss is tuned against a reference company in a
scenario, then judged by a world batch. *Revisit:* check that nothing in `sim::boss` knows which boss it is.

### D47 — Raids are called ahead, mustering binds, a boss keeps its wounds
- A raid is called `raid-notice-minutes` ahead (twelve hours as shipped), so word can go round and people can
  arrive; one episode of notice left most meetings attended by the organiser alone.
- Having mustered is an obligation: while the raid's next move heads for the boss room, a member weighs leaving
  against `obligation-base` on top of what the boss is worth to them.
- A failed attempt leaves the room open and the boss as left, whole only after `boss-reset-minutes` (a week)
  with no further attempt.

Raid cohesion remains fragile: leaders drift to other plans and members hurt on the road turn back.
*Revisit:* re-measure the reference company if large raids become usual.

### D48 — One content tree, organised by floor, feeding the packs
The world, battle and narration packs (and later the story, codex and telling packs) compile from one tree,
`content/`. Rules belonging to no floor live in `rules/<pack>/`, each weapon type in `arsenal/<type>.kdl`,
everything of a floor under `floors/<n>/` with one bestiary file per creature family. A file is one pack's
(`pack "battle"` first line) or holds each pack's part of one thing in `world { }`, `battle { }` and
`text { }` blocks; `pack.kdl` lists the floors built. Reason: parallel directories made a creature three
strings in three places. Cost: source order is ID order, so a move renumbers ids, and nothing stored depends on
ids across packs. A fighter's choices are ordered by what is in hand, then the body, then anyone, so "a basic
attack" means the weapon whatever order a pack defines techniques in. *Revisit:* if a pack needs content from
two trees at once.

### D49 — Large content arrives as checked cards
A pack written outside the repository is a set of JSON content cards: design-level descriptions with numbers
on documented scales and references by id, checked against a schema and imported into the tree's own format.
The request for one is generated from a template plus the live inventory and schema. Nothing at runtime reads
a card. Reason: the engine grammar is large and exact; authors should decide what a creature is, not how an
effect list is spelled, and a closed format turns mistakes into a list that can be handed back. The tooling is
`a2-cards` (D57). *Revisit:* if cards and tree files drift far enough that import loses intent.

### D50 — The MVP grows a life outside fighting
Food and drink, fishing, pastimes, habits, housing, a rebuilt crafting system, a point-bought character sheet
and an authored cast joined the MVP. People who differ by six numbers, own nothing made, and live nowhere
cannot have the lives the north star asks for. A few primitives carry it: stats changed by modifiers, timed
conditions, one recipe mechanism for everything made, bulk materials as fuel and rare ones as keys, named
scarce places to live. Rule: nothing added may be a meter that kills, and every piece must create demand for
two existing things or be removed.

### D51 — A run names its executable; replay is trusted by reproducing hashes
`a2-sim` has no build script. `meta.code` is the BLAKE3 digest of the executable that wrote the run. Commands
that regenerate state by replay (`trace`, `why --deep`, `player --at`) replay from the snapshot before the span
to the next recorded state and require its stored hash; `verify` and `audit-memory` replay to the final hash.
Reason: hashing every source file into `a2-sim` rebuilt everything downstream on any edit, refused exact
replays after a comment edit, and told equal sources apart by accident; determinism already gives the real test.
Cost: `meta.code` is not comparable across tools or profiles, so evidence must be gathered with one executable.
*Revisit:* attribute runs to a source revision explicitly at save time if needed.

### D52 — WASI is gone; determinism is checked natively
`wasm32-wasip1`, wasmtime and `a2-runner` are removed. `cargo xtask determinism` builds `worldlab` and
`battlelab` in release and runs `worldlab run --seed N` and `battlelab digests --seed N` twice in separate
processes for seeds 1, 2, 3, 42 and 1337, requiring identical output. The determinism rules (no floats,
fixed-width integers, ordered containers, keyed streams) stay lint-enforced. Cost: no gate compares a browser
hash with a native one, and Cardinal's compile is inside what must repeat.

### D53 — Native tools only
Removed: the browser build (`crates/wasm`, `wasm-bindgen`, `web/`), the MCP server, the TypeScript toolchain and
contract generation (`ts-rs`, generated TypeScript and JSON Schema, `cargo xtask codegen`). `a2-protocol` stays
plain Rust types: the boundary between simulation and controllers, heuristic agents and the text client.
No JSON Schema is generated: `schemars` is gone, and with it the calibration profile schema and the card schema. Validation lives in Rust (the profile checks in `Calibrator::validate`, the card checks in `a2-cards`); the card format the pack prompt shows is `docs/content/card-format.md`, kept by hand and tested against the card types.
Reason: nothing consumed them and each cost a build, a toolchain and gates. Cost: no cross-language contract
keeps a second protocol implementation honest, no external AI controller exists (external players are the text
client and scripted inputs), and nothing checks the simulation compiles for a browser.
*Revisit:* when the observer starts, bring back the browser build, generated contracts and a native-versus-browser
hash comparison together, and decide then whether an MCP server returns.

Revision, 2026-10-18: `packages/sdk` is a Bun TypeScript client of the native realm server.
`tools/protocol-export` generates its declarations and runtime validators from Rust wire types.
Shared Rust fixtures and deterministic session replay check the client contract. Generation stays
in development tooling. The browser simulation, WASM build and MCP server remain retired.

### D54 — Three dependencies gone: clap, kdl, miette
`clap` is replaced by `lexopt` and hand-written usage text in each tool; the `kdl` crate by Cardinal's own
reader (`crates/cardinal/src/kdl.rs`); `miette` by one-line errors (`path:line: message`, syntax errors
`path:line:column: message`). About sixty fewer packages under every build, for source snippets nobody read.
Cost: the reader accepts a KDL subset (no slashdash, block comments, raw or multi-line strings, type
annotations, floats, hex or underscored numbers, `#null` or continuations; escapes `\"`, `\\`, `\n`, `\t`);
anything else is a parse error. Help text is maintained by hand beside each parser.

### D55 — No beta testers: everyone starts knowing the same
The privileged-knowledge class of player (beta pack, `beta-count`, `player-is-beta`, `BeliefSource::Beta`, the
stale-beta-death detector) is removed. Every player spawns with the same trait distribution and knowledge. A
class defined by privileged, partly hand-written false beliefs was a special case built to cause a story;
knowledge should come from what happens. Every path handling a wrong briefing stays, as do the engine
scenarios fighting the boss with a true, a stale and no briefing. Cost: first raids go in knowing nothing about
the boss's phases, and wrong beliefs now come only from decay, hops and lies. *Revisit:* if confident wrong
rumours are missed, author them per person, not as a class of player.

### D56 — Things nothing read are gone
Content, compiled fields and code that no rule's outcome depended on were deleted (a monster's world
`hp`/`attack`/`defense`, boss phase `attack`/`targets`, dead tuning keys, unreferenced relationship and
commitment kinds, `BeliefSource::Inferred`). Reason: a number that looks like a tuning knob and is not sends
the next person to the wrong file; fights belong to the battle pack. Chronicle kinds never recorded stay,
because metrics list one `events.<kind>` value per kind. Behaviour was unchanged (all metrics outside time and
size equal over seeds 1 to 10). *Revisit:* a creature's world side gets a number when a rule reads it, not in
advance.

### D57 — Borrow subjective state; isolate content tooling
Native decisions use a borrowed subjective view over private backing state; owned `Observation`s remain the
controller and storage boundary and need parity tests with the borrowed projection. Packs are shared immutable
references, and missing required runtime names fail at pack compilation or load. Card schemas, prompts,
checking and import moved from Cardinal to the `a2-cards` binary (revising D49, D53). Bounded scoped native
workers replaced Rayon (revising D53), preserving result order; causal mutation stays serial. Life perception
retains deaths and refreshes held life claims without creating a positive fact for every unknown living
player. Cost: old clients and snapshots are rejected without a shim.

### D58 — Isolated, opt-in allocation measurements
The owner approved one unsafe exception, confined to `a2-allocation-audit`: a std-only `GlobalAlloc` that
forwards unchanged to `System`, recording through thread-local state and never allocating or unwinding. All
other crates forbid unsafe (workspace lint). Worldlab and sim `allocation-audit` features are off by default.
Counters and clocks never enter world state, agent information or hashes; tests require measured and ordinary
runs to hash the same. Times are diagnostics, not release speed evidence; requested bytes measure traffic, not
live memory.

### D59 — Organisations join the plan; the built world grows longer
Guilds and organisations above the party are in (superseding D15). Floor length is a goal in its own right,
earned by depth to map, a field boss, made gear, checked intelligence and a raid of a size the floor has to
work to field, never by padding or grind. Rules that bind: an organisation never decides (no group mind); a role or
position is recognised from what happened, never assigned. Cost: runs are several times longer, so state that
grows with run length must be bounded and gates are restated.

### D60 — Enrichment settled its open questions on its plan's recommendations
Bulk materials are numbers once picked up, and one verb, `make`, covers crafting, with tempering and made
parts as recipes. Gates that need months of a life cannot be met in a world of three weeks: record them as
unmet for want of time, and never tune a number to force one.

### D61 — Five pieces of the enrichment plan are left out
Shopfront sales, player landlords and letting rooms, hosting and the mantel, birthdays, and the proposal to ask a
friend to stop drinking are not built. None had a gate, and the campaign's first rule deletes anything that ends
without two measured effects. *Revisit:* when town markets exist or a review finds homes with nothing to do.

### D62 — The healing draught is replaced by an apothecary's shelf
Remedies differ in kind, not size (quick and slow draughts, bandage, antidote, tonic, nerve draught, salve,
poultice, sleeping draught) with field tools (smoke pot, net, fire flask, venom phial), all made by recipe and
graded. A person has a pack of a few places for everything not worn and packs for a trip by believed danger,
duration and company; the belt is the part reachable in a fight. Reason: "drink below a threshold" is not a
decision, and a stronger draught is the same non-decision with a bigger number. Cost: every fighting style needs
carrying rules, one limit on what a person holds binds, and hunting trips are shorter.

### D63 — Story shapes are patterns over typed chronicle events; offers stay in Rust
Recognition has a language; cognition does not. Every chronicle kind has a schema of named roles and typed
fields, every recorded event is checked against it, and the recorded cause of each event is repaired (by default
an event's reasons were copied from its first actor's intention, which never names an event). Observe storylets
are patterns in KDL compiled into a pack of their own, so a pattern can change without changing a world's
fingerprint and the simulation never loads one. Patterns are stages over typed events with three causal words
that are never aliases (`after`, `because`, `directly-because`), keyed counts that latch, state read only
through the events that changed it, and a binding rule that makes every pattern bounded or refuses it. The
runtime is `a2-story`, depending on `a2-base` alone; it rebuilds matches from a chronicle and ships `explain`
and `why-not`. This supersedes the part of D8 that keeps all content logic in named Rust functions and the part
of D17 that makes an observe storylet the name of a detector; both stand for offers, methods, considerations
and selectors. Offers are left in Rust because their helpers are shared with cognition, which is one decision for
all of it. Not built: offers in the language, a separate syntax, live threads, story composition, a director
boundary, event storylets, an incremental runtime, snapshot patterns. *Revisit:* when a wanted pattern needs a
construct that was cut, recognition time is measured as a problem, or cognition's logic moves into content.

### D64 — The frontier is ten floors, in three stages
The frontier builds ten longer floors in three stages (1 to 3, 4 to 6, 7 to 10), each rewritten, given life,
swept, judged and listed in `pack.kdl` before the next. This amends D59, which stopped at three. Floors are
shorter later only because the front arrives organised and geared, never because a floor asks less. Floors 1 to
10 are listed in `content/pack.kdl` today; pacing and population are content and tuning. Cost: runs
cost many times more player-days, so daily work uses sweeps and batches that stop at a stage's last floor, and
prices must be set again stage by stage.

### D65 — Order of work and gates after enrichment
The frontier's first stage is built first, then the story campaign, then the rest. The batch is three seeds, and
a required pattern must occur in two of them (ten seeds of ten floors take too long to run). A missed meeting
is broken by whoever was elsewhere, not by both parties (counting both made half of each world oathbreakers).
The fleet does not use Clippy; what only it enforced of determinism is the token ban `make lint-banned`. The memory
gate is per player and was raised for run length (D75); a fixed cap cannot fit unbounded history, so it
should become a cap on standing state plus a rate of history per day. Floors 1 to 3 order amended by D72.

### D66 — Enrichment closes without a stop; a world is two hundred people
The owner's review of the HTML history is no longer a stopping point. Enrichment gates a three-week world
cannot reach (dependence, feast days, a third of the living housed, rare things made in most worlds) are not
tuned on floor 1 but measured on longer worlds. A world is two hundred people (`population.kdl`): at a hundred
the rarer careers have nobody in them. *Revisit:* if long worlds of two hundred take longer than a batch can
afford.

### D67 — What a person has walked is a map; what they know of people is on the relationship
Beliefs are kept for what can be wrong and matters when it is. Three things stopped being beliefs:
- **Geography walked** is the person's map (two bits a place, two a way, kept for good). A place or route only
  told of stays a belief until walked. A way seen barred is on the map as barred, and its opening reaches the
  owner as a `route` belief.
- **What a person knows of someone they know** (last seen where and when, alive, occupation) is kept on the
  relationship, bounded by `relationship-limit`. News of people passes whenever two people talk, whatever
  `gossip-facts` is, and is dropped when the hearer does not know the subject. A Tell that asserts nothing is
  valid, as an introduction.
- **Prices** are remembered for what a person trades, makes from, carries or is out to buy; the rest is read
  off the board.

Reason: in a world of two hundred 28% of beliefs were where someone was last seen, 18% reputations and 17%
prices, and a raid leader's route to the boss was crowded out so the run stalled. Consequence: nobody can lie
about where someone is or what they do, and a stranger's whereabouts are unknown. Commissions to player smiths
became common where they were rare, which slowed the first boss's fall by about ten days; the balance between
shop and player smiths is content's to set. Detail: `docs/knowledge-and-social.md`.

### D68 — An accepted party invitation nobody attends lapses
If neither player joins before an accepted invitation expires, both presence obligations are void; if one
attends and the other is elsewhere, only the absent player's is broken. A shared absence gives neither a
betrayal to remember; a one-sided one still names who failed. The deadline handler applies the same rule to
meetings and accepted invitations.

### D69 — Chronicle schemas belong to the world event definition
A chronicle kind's roles, typed fields and cause contract are authored with the kind in the world pack,
compiled into `ChronicleKindDef`, and checked by `World::record`. The story pack receives the same schemas when
it compiles patterns. The simulation must validate at the point of recording but cannot depend on `a2-story`;
patterns stay in their own facet, so pattern edits never change the world fingerprint. Schema edits do.

### D70 — A storylet's words and its proof are authored with it
An observe storylet carries `told` (its line in a life), `history` (its line in the world), `required` (whether
a full batch must show it) and a `fixture`: a hand-written chronicle with the events it must match at and, per
near miss, the clause that must stop it. The story compiler runs every fixture and refuses a tree storylet
without one. No Rust names a storylet. Cost: prose is plain text with tokens, several matches in one life are
separate lines, and the `storylet-offer` event is the record of who used which offer.

### D71 — Nobody invites someone to a party on their way out
An optional party invitation is not offered in a turn whose action is travel; invitations made by a method,
which proposes and then attends the answer, are unchanged. An inviter who left in the same turn was still
counted as present, the acceptor waited in vain, and the inviter was recorded as breaking faith (79% of broken
promises in a measured world). Cost: people invite less, so judge party formation with a batch; the alternative
is for an inviter to wait for answers before leaving.

### D72 — Six campaigns on the built floors before the upper floors, judged lightly
Seams (behaviour-identical refactor within a performance budget), Tempo, Nerve, Renown, Guilds and Whimsy were
built on the floors that existed, each with its own plan. While they ran: the highest floor was 3, the day cap
180, a milestone's gate was `make ci`, `make exercise` (named things happening in two of three 180-day worlds
inside the budget of `docs/PERF.md`) and the owner reading one history; clear rates, ten-seed batches and
biography reviews were not gates. Mechanisms that would not occur in 180 days at intended numbers are eased in
one overlay, `experiments/exercise.kdl`, which is the list of what is owed. It supersedes: a band is a guild of
level nought (registered for fame and a fee, no charter); there is no "no crime" rule (theft, witnesses,
bribery and accusation are in Renown); the single stress threshold and "no random affliction table" of the
battle plan; and "loyalty is a number nowhere" (a member's standing is one; a guild still has no mind). Taken
with it: every crossing of an armed stress level is tested and marks are permanent and deepen; killing is rare,
ruinous and measured; evil is an innate, explicit, rare trait; the system marks blood and nothing else; the
tide of a fight never touches a blow. Cost: balance drifts and is repaid when later floors are calibrated;
`make run` is not the bare tree while the overlay applies.

### D73 — The source is a source: depart from it where the world is more immersive
Sword Art Online's rules are where this world starts, not a constraint. Where a rule would make the simulation
flatter or less legible than an alternative, the alternative is taken and the plan that takes it says so; none
is rejected only because the source differs, or kept only because it agrees. First uses: theft is not marked by
the system (only a blow struck at someone who did not agree is), so witnesses and bribery have something to
decide (`docs/RENOWN.md`); a duel may be to the death by agreement and marks nobody (`docs/RENOWN.md`); a guild
is registered for fame and a fee, not founded by a quest (`docs/GUILDS.md`). Where the source and immersion
agree it is followed (there is no guild war here, as there is none there).

### D74 — Repair narration quality while finishing the structural refactor
Simulation behaviour stays unchanged during Seams, but narration corrections needed to restore the coverage
gate are allowed (the owner authorised HTML changes on 2026-10-06 after summaries failed the 900-permille
significant-event coverage threshold). Narrated words and report bytes may change; chronicles, retained battle
state and controller decisions may not. Pure panel rearrangement is checked against identical report bytes.

### D75 — Triple memory allowances while hardening native state
At the owner's request belief capacity and resident state tripled: `belief-limit` 480 (structural ceiling 768)
and a 384 KB per-player state gate, excluding chronicle backing. More room does not exempt state from its
bounds: conditions, trait grades and final combat stress reconcile belief capacity when it changes, active
plans own their causal receipts, and native receipt payloads must agree with authored schemas before execution.

### D76 — Hash tables for read-side lookup indexes
`hashbrown` (default hasher) is allowed for private lookup indexes in analysis, story recognition, narration and
tools. Hash iteration may never assign ids, choose causal outcomes, enter snapshots or order observable output;
sort at output boundaries. Causal crates keep the token ban. Dense id maps use indexed vectors, small scratch
sets vectors, sparse read-many ordered indexes sorted vectors. Fast hashing assumes local packs and recorded
ids; an untrusted request service must use a collision-resistant hasher. *Revisit:* a measured lookup
bottleneck, an untrusted request boundary.

### D77 — Dungeon solitude motivates recruiting a real company
Labyrinth scouting adds an authored subjective danger penalty for the credible, perceived active companions
present (five levels alone, two with one, none with two or more); field danger is unchanged. Scouting goals may
use ordinary party invitations to assemble company before shared travel. Imagined company makes recruitment
worth considering; entry requires actual company. Shared travellers keep perception of companions only while
membership, location and the leader's full travel episode agree, and native and external observations share the
projection. No verb, protocol field or player state was added. Distrust, refusal memory and obligations stay in
force.

### D78 — New arrivals face smaller enemy groups
Floor 1 roaming encounters and the old guardroom lair lose one creature (minimum one); identical weighted table
entries are merged without changing selection probabilities. Fields hold solitary enemies; dungeon tiers hold
one kobold (weight 85) or two (weight 15). This gives newcomers time to find company before larger groups.

### D79 — Instant paid travel between unlocked floor hubs
A floor's first authored safe location is its only teleport hub. Unlocking a floor opens instant travel between
its hub and every other unlocked hub for a fee (`gate-fee`, per living traveller); travel within a floor
keeps its ordinary routes. Native and external controllers submit the same `Travel` action. A group is refused
before any payment if a member cannot pay. Money is accounted through the service sink, and the outcome and
observer trace include the fee. Perception exposes minutes and fee, and native routing uses only perceived,
mapped or believed ways and prefers fewer fares among equally fast routes. Hub pairs are reserved for generated
gates: an authored route between the same pair is rejected rather than bypassing the fare.

### D80 — Write all hundred floors now, from one castle document down
Floors 11 to 100, and descriptions for every item on floors 1 to 10, are written ahead of the roadmap's order,
top-down: `docs/CASTLE.md`, then a brief per floor, then its ecology, then its cards. A written floor stays in
the tree unbuilt; listing it in `pack.kdl` still needs its battle sweeps and a world batch. Two consequences,
built as the codex pack (`docs/content-cardinal.md`): new prose stays out of the world fingerprint (item
descriptions and creature habits live in a pack the simulation never reads, and the world pack refuses a
`describe` on anything a person can hold); ecology is checked for closure, not simulated, and a field enters the
world pack only when a rule reads it. Reason: floors written a stage at a time came out as one script with the
nouns changed. Cost: numbers written before markets, roles and the level ladder settle will be written twice.

### D81 — Marriage, intimacy and fidelity
Gender, courtship, marriage, consensual private intimacy and infidelity, then reconciliation, separation,
widowhood and remarriage (`docs/RELATIONSHIPS.md`). One man and one woman, at most one active spouse each;
romantic and intimate interaction needs both people at least 18 by their sheet ages. The same proposals, replies
and resolvers serve every controller; acceptance protects monogamy atomically. Intimacy is non-graphic and
needs consent to that encounter. Private affairs are not taught to an absent spouse by omniscient receipts;
discovery and accusation follow sourced beliefs, including false claims. Gender grants no work or battle
advantage, and marriage no automatic power bonus.

### D82 — Lossless history compression
`miniz_oxide` (pinned `=0.8.8`, allocation support only, no SIMD or std features) compresses history archives
losslessly; the codec keeps every record and its order. Reason: the longest exercise's propagation, chronicle
and tuning archives were far smaller compressed and reconstructed exactly. Constraints: account compressed
backing, metadata, spare capacity and codec scratch; verify exact reconstruction and corruption rejection;
keep the memory, storage and CPU budgets; a container or save-layout change needs its own format update.

### D83 — The world eats what its cooks make
Food has three tiers: raw, food that keeps, and a meal cooked to be eaten at once. A cooked meal belongs to a
sitting at a table and is lost with it; what travels is the fed condition and food that keeps. Plain fare
needs no slotted craft. The carry invariant is validated in every world and property-tested. No shop stocks a
dish (Cardinal refuses a table where anything but a cook's making hands one out; a `genuine` favourite in a
chest is the one exception). Raw hazards are a table keyed by item (`Content.hazards`), each ingredient's
judgement is `docs/ingredient-judgement.tsv`, and what a person knows of a look-alike is a belief
(`ingredient-harm`) learned by being made ill; `World::refuse_harmful_food` stops any ordinary act delivering
food the actor knows harms. A dish may soothe a passing nerve response (`soothes`); a meal is remembered for
what was true when cooked (at most three a person); a home recipe passes between family by an ordinary lesson;
a feast day holds a cook-off judged on the cooking bout. Rejected: masking the double as its twin in the pantry
observation, provenance on every serving, learning a partner's dish by watching, an entry fee and purse.
Reason: shop meals at a few col made cooking pointless and a carried meal made the table nothing. The working
decision log is `docs/COOKING-OVERHAUL.md`.

### D84 — Goose cutover precedes world qualification and rebalancing
Sequencing superseded by [D192](#d192--resume-aincrad2-and-pause-the-goose-port).

Owner decision, 2026-10-10: finish Rust portability verification and the release-artifact baseline, then
complete the source-guided reimplementation in the sibling Aincrad3 repository before resuming world
qualification and intentional balance changes. Rust stays a committed, pinned reference during the port.
Software defects may be repaired with evidence; calibration and content are not tuned to make parity or
qualification pass, and existing gates remain. Reason: do not balance a moving target. Revised in sequencing
by D86; it is not a claim that the port or qualification gates passed.

### D85 — Remove the boss clear-rate qualification check
The port-cutover prerequisite is superseded by [D192](#d192--resume-aincrad2-and-pause-the-goose-port); the removed check stays removed.

Owner decision, 2026-10-10: the `boss-clears` outcome-rate check and its acceptance bounds are gone; a
prescribed success band is not the criterion for validating the boss implementation. Authored boss scenarios,
roster integrity, structural limits, invariants, determinism and replay checks remain. World qualification stays
deferred until port cutover. *Revisit:* if a qualification campaign proposes a boss outcome metric with a
defined workload and interpretation.

### D86 — Release calibration, deterministic sessions and durable realm execution
Owner decision, 2026-10-10. Complete calibration profiles are identified compiler inputs, never runtime
retuning. A transport-free `a2-runtime` owns future causal inputs, control generations and standing plans
alongside the simulation; `a2-server` owns host pacing, PostgreSQL durability, fencing and publication after
commit. No transport, database or wall clock enters causal runtime code. Silent controllers cannot pause a live
realm, and retained encounters recover without replaying the episode per choice. Browser and MCP clients are
future clients of server authority; the laboratory lockstep path stays separate. Aincrad3 may start stable
foundation work against its pinned reference while this proceeds, re-pinning live scheduler and persistence
contracts only after verified recovery and parity evidence. Engineering verification does not authorise a
public deployment; product qualification and operational approval remain separate. Contracts:
`docs/RELEASE-FORMAT.md`, `docs/RELEASE-PRODUCER.md`, `docs/RELEASE-WORLDLAB.md`.

### D87 — A synchronous PostgreSQL client of our own
Owner decision, 2026-10-10. `a2-server` no longer uses the `postgres` crate: it wraps `tokio-postgres`, which
depends on tokio and tokio-util even without its runtime feature, so no feature selection keeps an async runtime
out of the tree. `a2_server::pg` is a small blocking client on a std `TcpStream`. It builds frontend messages
with the sans-io `postgres-protocol` crate, the one dependency added, and decodes backend messages itself. It
authenticates by trust only (a password in the URL is ignored; the local development URL carries none), binds
and returns bigint, integer, boolean, text-family and bytea values in binary with NULL through `Option`, runs
statement batches and transactions that roll back on drop, and reports each server error with its SQLSTATE. It
does not support TLS, password or other authentication, COPY, LISTEN/NOTIFY, arrays or other value types, query
cancellation, Unix sockets or async use; each is refused with an error. `battlelab check` refuses tokio in
`a2-runtime` and `a2-server`. *Revisit:* if the database leaves a trusted local host, which requires TLS and
password authentication, or the server needs concurrent database work.

### D88 — Schemars and generated schemas are gone
Owner decision, 2026-10-10. The `schemars` dependency and every generated JSON Schema (the calibration profile
schema, the card schema, `cards-schema`) are removed; D53 records the earlier removal of generated contracts.
Validation lives in Rust (`Calibrator::validate`, the checks in `a2-cards`), and the card format the pack prompt
shows is `docs/content/card-format.md`, kept by hand and tested against the card types. Reason: nothing consumed
the schemas and each cost a build step. *Revisit:* if a second implementation of a contract appears.

Revision, 2026-10-18: the native server now has a TypeScript consumer. Its SDK uses generated
declarations and runtime validators, revising D53 and D88 for the game wire contract only.
The exporter does not generate JSON Schema or restore calibration and card schemas.

### D89 — The report hides nothing: no dropdowns
Owner decision, 2026-10-10. The history report has no `<details>`, collapsed sections or click-to-expand
controls on any page, sheet or fight; a test (`report/tests/no_dropdowns.rs`) fails on one. A page that runs long
is summarised: repeated rows become a count in a sentence, near-identical lines merge, rows that add nothing go.
Reason: hidden text is unread text, and the reader should judge the whole telling. Cost: the page is larger, which
is tracked as a size budget rather than answered by hiding.

### D90 — The report is desktop-only: styled for 1200 px and wider
Owner decision, 2026-10-10. The report carries no mobile layout and no narrow-screen media queries. The page is styled
for viewports of 1200 px and wider; below that nothing changes and nothing is said (the earlier minimum-width notice is gone). Reason: the report
is a reading instrument for a wide screen, and a second layout doubled the surface to keep readable. Print styling and colour
scheme queries are unaffected. The earlier "no horizontal scroll at 390 px" gate is dropped.

### D91 — A blow's damage is quoted in its battle sentence
Owner decision, 2026-10-10. A battle log sentence for a blow says its damage in words ("for 55 slash damage");
the pills beside it may repeat the figure but do not replace it. The rest of the gauge arithmetic stays in the
pills and calculation sheets. Reason: a log read as prose should not need a table to say how hard a blow landed.
Rule 15 of `docs/STORY-STYLE.md` carries the wording rule.

### D92 — A belief remembers the event that taught it
Deep-simulation campaign, 2026-10-12. `Belief` gains `learned_event: Option<EventId>`: the `fact-learned` event of
a tracked kind, otherwise the first event its delivery was given, nothing for plain perception. It is saved state
(`SAVE_FORMAT` 71, 188 B per belief from 180) and, like `origin`, never projected to a controller. So that a thing
heard in a Tell has an event its hearer knows of, the `conversation` is now recorded before the tellings and is
`caused`: it names each `lie` told in it, and what the hearer learns names the conversation, never the lie (a
lie is known only to its teller, and a hearer's journal shows the events their own records cite). One Tell holds
at most eight false assertions, the direct-cause limit; more is `invalid-params`. Reason: a decision that rests on
a belief could not say where the belief came from, so a lie and the harm it did were two unconnected records.
*Revisit:* if sales, guild orders, quest teachings or muster briefings should give their deliveries an event too;
today an untracked belief from one of them names none.

### D93 — A plan's adoption cites where its assumptions were learned
Deep-simulation campaign, 2026-10-12. `intention-change` cites, beside the goal's adoption, the `learned_event`
(D92) of each belief the adopted plan assumes: at most four, five causes in all. The edges are on the adoption
event and are not in the plan's reasons, which every step would repeat; a step reaches them through the adoption
it already cites. `Turn` still carries no reasons and decision code supplies nothing: the simulation reads the
planner's own beliefs when it records the adoption. Reason: a plan said which goal it served and not what it took
to be true, so a lie and the journey made on it were unconnected. Cost: more `because` chains for observer
patterns, which is intended.

### D94 — An act cites what its weighed memories were of, and a refusal the three heaviest beliefs
Deep-simulation campaign, 2026-10-12. A `Memory {about, slot}` reason recorded on a `caused` kind also records
`Event(memory.event)`, read at record time (`World::record_weighed`): thefts, bribe answers, breaches of a
marriage, duel challenges and refusals, as goal changes already did. A refusal now cites every memory of the
asker it weighed, not only one that decided the answer. `commitment-refused` also cites the `learned_event` (D92)
of the three heaviest beliefs about the asker among its terms, by magnitude, ties by fact order; "the three
heaviest" is the definition of the edge set (`docs/STORY.md` §3.2), chosen so that four memories, three learnings
and the refuser's plan are exactly the eight direct causes a record keeps. The cap is not raised and nothing is
dropped: a lighter belief stays a reason and was never a cause. Reason: a slot is overwritten, so a reason that
names one could not be read later. *Revisit:* if another answer (a duel's, a bribe's) should cite its beliefs.

### D95 — A wrong belief used cites its learning
Deep-simulation campaign, 2026-10-12. `wrong-belief-use` becomes `caused` (the native schema and
`content/rules/world/chronicle.kdl`) and cites the `learned_event` (D92) of the belief that was used, when its
user still holds it at the value they used. `misinformation-harm` already cited the use, so a lie, its hearing,
its use and the harm are one chain of recorded causes. Both kinds remain truth diagnostics that no journal or
outcome shows. The world pack's fingerprint moves with the schema; no format constant does.

### D96 — Belief use is read from the view and the turn, for every controller
Deep-simulation campaign, 2026-10-12. The beliefs a turn rested on (`DecisionBeliefUse`, at most four) were
collected inside the native decision and never for an external controller, so an external person's wrong belief
was never recorded as used and their injuries counted as of unknown attribution. The reading is now
`a2_agent::belief_uses_view(view, content, turn)`: a function of the view and the action taken, called by the
native decision and by `World::submit_external`. "The plan weighed this danger" is no longer a flag the decision
passes down but a question of the view: the action is what the held plan does next. Native results change only
where an action taken for another reason is also the plan's next step. No protocol type changes; `Turn` still
carries no reasons (decision 5 of the campaign).

### D97 — Causes are read both ways, within bounds, and an edge's role is derived
Deep-simulation campaign, 2026-10-12. `a2_analysis::history::Causes` gains `effects` (a forward index built the
first time it is asked for), `walk` (a breadth-first walk under a limit of links and of events that returns the
events and whether it was complete) and `direct_edges` (each direct cause with its role). The role (`plan`,
`promise`, `learned`, `recorded`) is `a2_content::runtime::CauseRole`, read by `Content::cause_role` from the two
kinds and from whether the edge runs through a promise; nothing is stored and `ReasonRef` is unchanged.
`worldlab why` takes `--roles`, `--effects`, `--max-hops` and `--max-nodes` and prints `causes: complete` or
`causes: truncated at N` (and the same for `effects`). The unbounded `chain` stays, and story recognition keeps
its own limit of eight. Reason: the closure of a late event is large, and a reader could not tell a chain that
ended from one that was cut.

### D98 — Incidents: a particular act as one person holds it
Deep-simulation campaign, 2026-10-12. A deed belief is a count with no victim, day or place, so nobody could
hold "this one failed to turn up for me on day 12". `a2_protocol::Incident` is that record: kind, doer, target,
day, place, source (`took-part`, `saw`, `told`, `read`, `board`), an `EvidenceStatus` reused from beliefs,
confidence, hops, learned and a status (`held`, `contested`, `withdrawn`). A person's incidents are a store of
their own (`Player.incidents`, `a2_model::incident::IncidentStore`) beside beliefs and beside `AffairBelief`,
which is its model and is not migrated. The event at which the holder learned one is kept beside it and is not
projected. Same kind, doer, target and day is one incident; a new root supports, a repeated root does not.
State grows by 48 B inline and at most `incident-limit` × 184 B a person; `SAVE_FORMAT` is 73. *Why a new store
and not a fact kind:* a fact key is (kind, a, b) with one value, and an act needs four keys and a source of its
own. *Revisit:* whether `AffairBelief` should become an incident kind.

### D99 — The `incident` content family, hung on chronicle kinds as deeds are
Deep-simulation campaign, 2026-10-12. The world pack declares incident kinds (`incident "<name>" { deed; weight;
cap }`, dense IDs in `ids.lock`) and a chronicle kind names the kind it records with the roles that did it and
had it done to them (`incident "<kind>" doer="<role>" target="<role>"`, compiled to
`ChronicleConsequence::Incident`). `tuning` gains `incident-limit`, uncalibrated so that an overlay can set it;
zero stores nothing anywhere and is the capability's switch. `PACK_FORMAT` is 75. Ten kinds ship (`stole`,
`broke-word`, `kept-word`, `abandoned`, `saved`, `treated`, `attacked`, `killed`, `misled`, `refused-help`).
`falsely-accused` does not: `posting-fell` names the accused and the answerer and not the accusers, and no
chronicle kind is added or reshaped to carry an act one already records. *Revisit:* give `posting-fell` an
`accusers` group role, or let a line take its doer from the deed being taught, when that incident is wanted.

### D100 — An incident goes to whoever is taught the event's deed or given its memory
Deep-simulation campaign, 2026-10-12. Incidents are not handed out when the event is recorded but where its
deed is taught (`witness_deed`, the crime resolver's `teach_crime`, the recogniser of stolen goods) and where
its relationship memory is given (a promise kept or broken, a rescue, an abandonment, a treatment, a friend
killed, a telling found false, a commission or escort refused), to exactly those people, through one function
(`World::witness_incidents`). Reason: who knows a private act is settled only after the event exists (a theft's
witnesses are entered in the ledger after it is recorded), and the deed's witness computation and the
`event_known` gates are then reused, not copied. Consequences: `refused-help` is held only for the two
proposals that ask for help, though every refusal leaves a memory; a refuser who is not known enough to be
taught the `refused-help` deed does not hold their own refusal; a liar does not hold `misled` of themselves.
Storing an incident writes no event and no deed belief.

### D101 — Incidents on the person's own state in both views
Deep-simulation campaign, 2026-10-12. `SelfStatus` gains `incidents` (`Observation.me.incidents`), and
`SelfView.incidents` borrows the store's slice in place for a native decision. `PROTOCOL_VERSION` is 39;
`tests/conformance/incidents.json` is the wire fixture. No decision reads them yet. The word "incident" was
already used on the wire for the event of an affair accusation (`forgive-incident`, `Reconcile.incident`,
`AffairBelief.incident`); those keep their names and are event IDs, not incidents in this sense.


### D102 — `Tell` carries incidents, and a false doer is a lie
Deep-simulation campaign, 2026-10-12. `Act::Tell` gains `incidents: Vec<IncidentAssertion>` beside `facts`
(`IncidentAssertion {incident: IncidentRef {kind, doer, target, day}, doer: Option<PlayerId>}`); the field is
always written. One verb, one definition: there is no second verb, and every controller says an incident the
same way. The teller must hold it and not hold it withdrawn. The hearer has it as told by that person, one hop
further, at `World::told_confidence`, the reckoning `tell_fact_with_cause` now also calls, so a fact and an
incident from one mouth are equally sure. An inner `doer` other than the held one is a lie: allowed only for an
incident kind with `lie-allowed` (a new field of the `incident` family, false when absent, which needs a `deed`), recorded
as a `lie` the liar alone knows of and the conversation cites, with the liar as the false incident's only root.
The lie-allowed kinds are `stole`, `attacked` and `killed`: exactly those whose deed is in `accusation-deeds`,
the acts a person can already be falsely charged with. False values and false doers in one Tell share the
eight-cause limit; a ninth is `invalid-params`. `PROTOCOL_VERSION` is 40, `PACK_FORMAT` 76;
`tests/conformance/tell-incident.json` is the wire fixture. The native agent tells no incident by `Tell` and never
names another doer. *Revisit:* a `cite_source` for incidents, which facts have and incidents do not.

### D103 — Incidents pass in tavern talk, under a switch of their own
Deep-simulation campaign, 2026-10-12. `tuning` gains `gossip-incidents` (1 as shipped; uncalibrated so that an
overlay can set it; `PACK_FORMAT` 77): how many incidents each side of a tavern conversation passes to the other,
chosen by the topic rule facts use (`TopicScorer::score_incident`: the news of the kind's deed, the age of the
act, the speaker's stake in its doer or target) from what the speaker held before the session began. They are
said after the facts have gone both ways, so that no incident can move the confidence a fact is heard at. A
share policy, the secrecy cutoff and a bribe for silence withhold an incident whenever they would withhold its
deed; a withdrawn incident is never passed on. Zero is the switch for incidents in talk and leaves every other
behaviour of a run identical; `withhold-gossip 1` and `incident-limit 0` stop them too.
`experiments/deep-sim/off.kdl` sets it and `no-incident-talk.kdl` sets it alone. *Revisit:* the bound of one,
which was chosen for the chronicle's size and not measured against any outcome.

### D104 — `incident-learned`: hearing of an act is recorded as a claim
Deep-simulation campaign, 2026-10-12. A new `caused` chronicle kind, `incident-learned` (roles `holder`, `teller`,
`doer`, optional `target`; fields `incident`, typed by the new chronicle domain `incident`, and `hops`;
significance 100; `PACK_FORMAT` 78). It is written by `World::hear_incident`, the one place word of an incident
arrives, when the hearer comes to hold an incident they did not hold or a new root supports one they held, and
it cites the conversation. It is not written for a repeated word, a dropped arrival or word of what the holder
took part in or saw, so a run writes one per incident per hearer and a few more. `Content::cause_role` reads an
edge from it as `learned`. `event_known` gives it to the holder alone. The telling pack's sentence says who
holds it and who said so; a kind that records a claim (`ChronicleName::claim_speakers`) may not have those roles
left `unsaid` or `pending`, which Cardinal checks. An incident's day is not in the event: the two number slots
hold the kind and the hops, and the store holds the day. *Not done, against the plan's wording:* a withdrawal
writes no `incident-learned`; the overturning or the admission is its record, as an act seen is its own.

### D105 — What a holder saw overturns what they were told, and the first-hand teller is blamed
Deep-simulation campaign, 2026-10-12. An incident held on someone's word is marked `withdrawn` when its holder
took part in or saw the same act with another doer, whichever came first; the teller at one hop is blamed
through the misinformed path a false fact takes (`World::blame_misinformer`: the `misinformed` event, here
naming the deed of the person falsely named with an actual value of zero, the memory, the `misled` incident and
the lost reliance). *Assumed:* "the same act" is the same kind, day and target for a `lie-allowed` kind with a
target. An incident does not identify its act beyond those four fields, and for the common kinds two doers on one
day to one person are usually two acts (two promises kept to the same person), so only the kinds whose doer can
be falsified are ever in question. *Cost:* two people who really did attack or rob the same person on the same
day read as one act to someone who saw one and is told of the other, and the honest teller is blamed.
*Revisit:* if a gang attack makes that common in a batch; a place or an hour on the key would narrow it.

### D106 — `posting-fell` names its accusers; `falsely-accused`; withdrawal on an overturned posting or an admission
Deep-simulation campaign, 2026-10-12. Route one of D99: `posting-fell` gains an `accusers` group role, an
incident line may take a group as its doer where its target is one required person (each member is a doer),
and the eleventh kind `falsely-accused` (deed `false-accuser`, weight 800, not lie-allowed) is held by whoever
is taught that deed when a posting falls. `event_known` still gives `posting-fell` to the accused and the
answerer only: an accuser named in it was not necessarily there. When a posting falls, those in the town mark
as `withdrawn` the incidents they have on an accuser's word of the accused doing the deed that accuser charged;
`admit-fabrication` does the same for its listener and is now also accepted when the listener holds such an
incident from the speaker and no fact (no protocol change: the act still names the deed's fact).
`PACK_FORMAT` 79; `ids.lock` regenerated (`refused-help` moves from 9 to 10).

### D107 — `broke-word` has a cap of its own
Deep-simulation campaign, 2026-10-12. Without one, `broke-word` filled about two thirds of every store (6,316 of
9,428 incidents in a 20-day exercise world), mostly as onlookers' copies, since everyone standing by is taught
the `broken-word` deed. It is capped at 16 a person, an authoring call and not a measured optimum; within the
cap the store's own order applies, so a letdown of the holder or of a friend is the last to go. *Revisit:* with
impressions built, whether an onlooker should hold another's broken promise at all.

### D108 — That a told thing was found wrong is known to the finder alone
Deep-simulation campaign, 2026-10-12. `misinformed` names its teller as an actor, and an event was "known" to
every actor it names. A teller on an episode whose events are gathered from its start (a hunt, a journey, a boss
fight) therefore read `misinformed` in that episode's outcome, and in their journal, when the hearer later saw
for themself that the word was false: they learned what the hearer had found without anything telling them.
Reproduced by `blindness_tests::that_a_hearer_later_saw_a_told_incident_to_be_false_is_unknown_to_its_teller_mid_episode`
(a teller on the road, the hearer correcting by own sight in one world and not in the other). `event_known` and
`event_witness_allowed` now hold `misinformed` to its first actor, the learner, as they hold `incident-learned`
to its holder. A rest or a wait never showed it: their outcomes list only what completion itself records.

### D109 — Impressions are a world-pack family read by one pure function, and the pack does not compile unless each reads as its fixture says
Deep-simulation campaign, 2026-10-12. `earn` recognition, for people, is built as the `impression` family
(`content/rules/world/impressions.kdl`, dense IDs in `ids.lock`, `PACK_FORMAT` 80): `says`, `about` (`doer` or
`target`), one `count` (incident kinds; `target`, `source`, `at-least`, `within-days`, `min-confidence`, `roots`
in its block), at most one `then`, `requires` (one step), `unless` (a count over held incidents, optionally
`after`), `weighs "<hook>" <weight>`, and a `fixture`. The settled spelling puts a count's bounds inside its own
block, because `then` and `unless` are counts with bounds of their own. `a2_model::impression::Reading::read` is
the evaluator: (the pack's impressions, one person's incidents, who they are and whom they count a friend, today,
the bound) to impressions in (subject, impression) order, each with up to four supporting incidents.
*Settled where the campaign's design left it open:* `then` and `after` order incidents by when the holder came
by them (`learned`), not by the day the act is said to have happened, since an impression is the order the
holder's reading formed in (heard ill, then saw it); `within-days` is the age of the act. `roots` counts the
different people the counted incidents go back to, an incident's first root and every root that supports it.
Nobody holds an impression of themself. Past `impression-limit` the impressions whose newest support is oldest go
first. A fixture `miss` is checked two ways: the case must not make the impression, and must make it once the
named clause is taken out of the way, in the impression and in the one it requires. *Why:* a near miss that fails
for some other reason proves nothing about the clause it names.

### D110 — `a2-cardinal` depends on `a2-model`
Deep-simulation campaign, 2026-10-12. Cardinal runs impression fixtures with the model's evaluator at compile
time, a normal dependency edge `a2-cardinal` -> `a2-model` (`docs/STRUCTURE.md` §3). `a2-model` reaches only
`base`, `content` and `protocol`, so the compiler still builds without the simulation, and the dependency-graph
check forbids nothing on this edge. The alternative kept in reserve (Cardinal only requiring that fixtures exist,
and a test running them over the shipped tree) was not needed. *Why:* a compiler that could not run the fixtures
would let a pack ship whose impressions the world reads otherwise than their author showed.

### D111 — Impressions are saved state, read again when incidents, friends or the day change
Deep-simulation campaign, 2026-10-12. `Player.impressions` holds what the person's incidents add up to as last
read, 24 B inline and 88 B an impression (two ids and four 20 B incident keys; `impression-limit` 16, so at most
1,408 B a person). `SAVE_FORMAT` is 74. `World::read_impressions` re-reads the whole of one person's incidents
(a store holds at most 64, so a whole reading is cheaper than keeping per-subject bookkeeping right) wherever an
incident of theirs is taken in, made surer, let go or withdrawn, when they make a friend, and for everyone at
`day_start`, the minute the day number changes. *Why the world's day start and not each person's own daily
review:* the windows are in days, and a person who has not yet woken would otherwise hold an impression the day
has already lapsed, so the kept state would differ from a fresh reading for hours. `World::validate_invariants`
requires kept and fresh to be equal, which makes it an invariant of every restored save and every test that
checks one. Reading sets no trust, affinity, goal or membership and writes no event.

### D112 — A controller sees its own impressions; `ReasonRef::Impression`
Deep-simulation campaign, 2026-10-12. `SelfStatus.impressions` (owned) and `SelfView.impressions` (borrowed in
place) show a person their own impressions, each with `impression`, `about` and four `support` slots of
incident keys. `ReasonRef` gains `Impression {impression, about}`, a term and never a cause. `PROTOCOL_VERSION`
is 41; the chronicle storage codec is version 2 (one more reason reference, appended). The telling pack gains
`reason-impression` ("they held {other} to be {impression}", a required template) and `want-impression`;
Cardinal refuses either unless it opens on the holder holding the other to be so, so no wording can tell an
impression as the subject's doing. The impression's own words are its `says` in the world pack.

### D113 — Three hooks read an impression, and each records it as a term with the learning of what it rests on
Deep-simulation campaign, 2026-10-12. The closed list: `reply` (a term in `proposal_score` when the sender is the
subject), `approach` (the sum of the approach weights of the impressions held of a person: `can_propose` refuses
when it is negative and the proposer's trust does not make it up, `trustworthy` reads trust plus it, and the
smith and seller keys add it), and a role's `require "impression:<name>"` on an offer storylet, with the selector
`impression-subject` and the offer kind `warn-friend`. `warn-a-friend` (weight 600, cooldown a week) tells every
friend standing by who is not the subject the incidents behind `borne-out`; choosing a friend not taken to hold
them waits for what a person holds of another's knowledge. `PACK_FORMAT` is 81.
*Recording.* A refusal's terms include `ReasonRef::Impression`; `commitment-proposed` names the approach
impressions the proposer holds of the recipient beside its plan's reasons; a `storylet-offer` whose roles asked
for an impression names it at weight 1000. *Causes, within the bound of eight:* a refusal's three learnings are
now reckoned over beliefs about the asker and the incidents behind impressions of them together (an incident at
its impression's weight; a belief before an incident of equal weight), so nothing was added to a refusal's
count. A proposal or an offer cites up to three of those incidents' learning events, taken only as far as the
causes already among its plan's reasons and the plan's own adoption leave room. *With `impression-limit 0`*
none is held, so no term is added, no gate closes, no key moves and the offer has no candidate.
*Why `can_propose` gates only on a negative term:* with no impression held every proposer must behave exactly
as before, and distrust alone never closed that gate.

### D114 — Impressions are measured in a batch and shown by `worldlab player`; `let-me-down` is a fortnight, not a month
Deep-simulation campaign, 2026-10-12. A batch reads `impressions.holders_permille.<impression>` (of the living,
the share, in permille, who hold it of anyone) and `impressions.named_by_events.<impression>` (events whose
reasons name it, once per event), and `worldlab player` prints each impression held with the incidents it rests
on. Both only read a run: no saved state, no format. *Rule adopted:* an impression held by most of the living,
or by none of them in three seeds, is rewritten or removed, not tuned around. `let-me-down` counted two failures
within thirty days and held for 448 to 519 permille of the living across seeds 1, 2 and 42, past half in one;
it counts them within fourteen days now and holds for 301 to 365. Only its `count` window moved: its `unless`
(two promises kept within thirty days since) and its weights are as they were. *Off with:* `impression-limit 0`
makes both metrics zero. *Reversed by* `within-days 30` on that count (and the lapse test and fixture days that
follow it); no saved state is affected beyond the pack's content fingerprint.

### D115 — A raid's visible roster weighs on answering the call and on keeping a name on it
Deep-simulation campaign, 2026-10-12. Musters failed for want of signers while eligible people sat unsigned.
The input `raid-roster-seen` counts the signers a person's own view shows for a call they know of: the pending
attendances other than their own and the caller's on a call they have signed to, or else the people seen
standing with the caller in a party or guild who meet the boss's level ask and are in no raid (nothing when the
caller is not in sight). A signer out of sight is not counted, so the count never moves with truth. The
consideration `raid-roster-gathered` (curve `raid-roster-gathered`, in `tuning.kdl`, zero at none) shapes it on
`join-raid`, and the same curve is added to the keep score of a held sign-up. The funnel row `roster-weighed`
counts, per boss, the weighings where it added anything, passed where it decided the choice. The telling pack
requires every consideration to be said for and against a choice, so `reason-raid-roster-gathered` is worded
both ways. `SAVE_FORMAT` 75, `PACK_FORMAT` 82 at the time (D121); no per-person state is added. *Off with:*
`withhold-roster 1` makes the input zero for both choices (`experiments/deep-sim/no-roster.kdl`); nothing else
moves. *Reversed by* removing the consideration, curve and input.

### D116 — A relationship keeps what the holder presumes of the other and how that other has answered
Deep-simulation campaign, 2026-10-12. Two stores sit on each `Relationship` and are shown on
`RelationshipStatus` to every controller (`PROTOCOL_VERSION` 42 at the time). *Presumed:* a ring of at most
`presumed-limit` (4 shipped) entries, each a fact with the value the holder last knew the other to have it, or
an act by kind, doer, target and day, and when. It has four writers and no other: the holder told them; they
told the holder; both were direct witnesses of one event and the other was among the people the holder
attended to there; both were present at the earlier pooled muster. The same key replaces its entry; over the
limit the oldest goes, ties by key; of what was said and heard in the same minute, what the other said stands.
Nothing is presumed of someone the holder has no relationship with, and nothing corrects a presumption but what
the holder later sees or hears. *Answers:* per class of proposal, saturating `u16` counts of accepted, refused
and left unanswered as the proposer saw them, counted at the reply or when the window closes on none, and only
for a living proposer with a tie. `Proposal::class` is a closed match over every proposal into five classes
(commercial, practical, social, information, command), so a new proposal cannot be left unclassed. *Memory:* a
relationship goes from 72 B to 128 B (30 B of counts inline, the ring header), an entry is 24 B, so up to 6,144 B
of entries and 3,584 B of growth on 64 relationships: about 9.7 KB a person at the bounds. *Off with:*
`presumed-limit 0` keeps no ring (the counts are always kept and have no switch; what reads them is D118).
*Reversed by* deleting the two fields and the writers in `crates/sim/src/minds.rs`.

### D117 — A person leaves out of what they say and sell what the other is presumed to hold
Deep-simulation campaign, 2026-10-12. Tellings, tavern conversation topics, the sale of a fact and the
`warn-a-friend` warning drop, for each listener, the facts the speaker presumes that listener already holds at
the value the speaker holds them at, and the acts presumed held; a seller does not propose to a buyer taken to
hold the fact; a friend taken to hold every incident of a warning is not offered it. Only the speaker's own
`presumed` entry is read, never the listener's beliefs: a listener who forgot, disbelieved or was corrected is
still passed over until the speaker sees or hears otherwise. *Side effect, accepted:* what is left out is not
told, so a listener presumed to hold a fact is not reinforced by hearing it again; corroboration by repeat now
reaches only those not presumed to hold the thing. *Off with:* `presumed-limit 0`, which leaves every one of
these the decision made before the store existed (held by tests of each). No new state or format. *Reversed by*
removing the filter in each of the four places.

### D118 — A person expects an answer from another by class, and does not ask who is expected to refuse
Deep-simulation campaign, 2026-10-12. With `n` answers on record in a class, `a` of them accepted (unanswered
counts in `n` and not in `a`), the expected answer is `floor((1000 a + 500 k) / (n + k))` per mille, `k` being
`answer-prior` (2); with none there is no expectation, no gate and no term. `approach-floor` (200) is the
expectation under which `can_propose` refuses; above it the keys that rank whom to turn to (`best_smith`,
`material_seller`, the band's first recruit, `party-candidates`) add `expect-weight` (200) per mille of the
distance from 500, rounded down, negative below an even chance. A proposal records the expectation as the
optional `expected-answer` number on `commitment-proposed` (its sentence in the telling pack leaves it unsaid)
and, where a switch is on and an expectation held, as the term
`ReasonRef::ExpectedAnswer {of, class}` weighing what it added: a term, not a cause. The forecast is recorded
whatever the switches say, so `worldlab health` reads it against the outcome in `forecast.<class>.<band>.*`
(proposals, accepted, and in a seed's rows refused and unanswered; bands of 200 per mille, `none` where there
was none). `PROTOCOL_VERSION` 43, `PACK_FORMAT` 84 at the time (D121). *Off with:* `expect-weight 0` and
`approach-floor 0` together (`no-expected-answer.kdl`). *Known limit:* counts do not decay and the pause after a
remembered refusal is unchanged. A person refused four times in a class with no acceptance expects 166 and is
not asked there again, and since they are not asked nothing can raise it: only a proposal put to them anyway
does. This is left, not tuned around, because the experiment reads what it does to the society first.
*Reversed by* dropping the term, the gate and the field.

### D119 — A raid's briefing is a telling someone can miss; `Raid.prepared` is gone
Deep-simulation campaign, 2026-10-12. Muster told every raider's `boss-pattern` beliefs to all of them and froze
the surest per phase as `Raid.prepared`, which every fighter of the raid, and of a party by its members' pooled
beliefs, went in knowing. That made a briefing no one could miss and no one could be misled by. Now `Raid` holds
no plan (`SAVE_FORMAT` 77): each fighter goes in with the briefed knowledge of the `boss-pattern` beliefs they
hold themselves, in a raid and in a party alike. At the muster place, within the window, a native leader tells
each raider present the patterns they hold that they do not presume the raider holds, and a raider tells the
leader what the leader did not tell them, each an ordinary `Tell` (so D116 and D117 apply and the funnel row
`muster-briefing` counts tellings). Whoever is not there has not heard it. A fight that proves a belief wrong
lays the harm to that belief and to whoever told it. The `boss-surprise` record reads the surest belief among the
members at the attempt, and the raid story's plan is recomputed from the members' current beliefs, since none
is frozen. *Off with:* `pooled-muster-briefing 1` restores the earlier muster and the pooled preparation
(`no-briefing.kdl`, a comparison of telling against pooling); `withhold-muster-briefing 1` still leaves the
muster without any telling, in either. This revises the muster of D47 and the pooling at formation recorded in D27. Cost:
a raid that forms late or apart goes in knowing less, which is what the briefing is for. *Reversed by* the
pooled switch for behaviour; restoring the field for the saved shape.

### D120 — `worldlab packet` writes reading packets from a saved run
Deep-simulation campaign, 2026-10-12. For events a rule chooses (`refusals-naming-impression`,
`refusals-naming-answer`, `warnings-told`; each ordered by notability, ties by ascending event ID), `worldlab
packet RUN --rule R -o DIR` writes one plain-text file per item that a reader who has not seen the simulation can
answer from: the rule, seed and content fingerprint; the event; its recorded reasons with the learning event
behind each cited belief and each impression's supporting acts; its causes with their roles; what each person
involved held at that minute (the run is replayed as `player --at` does); that day's other events; and the next
seven days of those persons' events, twelve at most. `--other` writes the counterpart beside each, `--lives` the
dull case. Files are `<rule>-<rank>-event-<ID>.txt`, `<item>.other.txt` and `life-<ID>.txt`, `DIR` must be
absent or empty, and the same run and arguments give the same bytes. It reads and writes no simulation state and
carries no format number: a reader of a packet should expect its layout to change with the command.
`refusals-naming-answer` fails saying it is unavailable, because the expected answer is recorded on a proposal
and not on a refusal. *Reversed by* deleting `crates/worldlab/src/packet.rs` and its arm.

### D121 — Formats after the campaign's state changes, and its switches stay uncalibrated
Deep-simulation campaign, 2026-10-12. Since D113: `SAVE_FORMAT` 74 to 77 (the roster switch, the
relationship's ring and counts, `Raid` without `prepared`), `PACK_FORMAT` 81 to 85 (each new tuning field, the
roster consideration and curve, the expected answer's term, the pooled-briefing switch) and `PROTOCOL_VERSION`
41 to 43 (`presumed` and `answers` on `RelationshipStatus`, then `ReasonRef::ExpectedAnswer`). As ever, a save,
pack or controller of an earlier number is refused, not migrated. The switches the campaign added (`incident-limit`,
`gossip-incidents`, `impression-limit`, `presumed-limit`, `answer-prior`, `approach-floor`, `expect-weight`,
`withhold-roster`, `pooled-muster-briefing`, beside the older `withhold-*`) are plain `tuning` fields that are not
in the calibration profile, against the rule that application-wide controls live there: they are experiment
switches and structural bounds, not balance, and the experiments read what each does before any is given a
value to defend. *Reversed by* moving the ones that stay into `crates/base/src/calibration.rs` and the
checked-in baseline when the experiments end, and deleting those that do not.

### D122 — The verification layer lives in its own workspace, so the engine identity does not move
Retired by D205: the Lean verification workspace is deleted.

### D123 — Lean policy: core only, two gates
Retired by D205: the Lean verification workspace is deleted.

### D124 — The adapter drives the public surface; read-only hooks arrive once
Retired by D205: the Lean verification workspace is deleted.

### D125 — Where the code and the documents disagree, the specification states the code and marks it `observed`
Retired by D205: the Lean verification workspace is deleted.

### D126 — Engine defects found by the verification are fixed only when they are safety defects
Retired by D205: the Lean verification workspace is deleted.

### D127 — Registers are sharded per domain and evidence lives outside the tree
Retired by D205: the Lean verification workspace is deleted.

### D128 — A combatant that has fallen lands nothing, and only the living retreat
Owner, 2026-10-13. A blow released on a tick still landed after an earlier blow of that tick killed, downed or
removed its source, so a dead creature hit after its `Died` event and a trade of lethal blows killed both. A
combatant that leaves the fight now drops every action still in startup, released or not; the first lethal blow
to resolve wins and a launched projectile, already away, still lands. A fight that ends a group's expedition by
killing its leader no longer records `retreated` for the dead: the retreat names the living and is not recorded
when none remain, so a death is told once, as a death. This changes event order and world hashes of every run with
such a fight, and reverses the reading that a released blow survives its source. *Reversed by* an owner decision
that simultaneous lethal blows trade.

### D129 — Review subjects bind complete claims without granting approval
Retired by D205: the Lean verification workspace is deleted.

### D130 — Complete selection and executed pairs stay separate from qualification
Retired by D205: the Lean verification workspace is deleted.

### D131 — Proof admission requires the same retained build, audit and kernel subject
Retired by D205: the Lean verification workspace is deleted.

### D132 — Cleanup authority ends before exclusive invocation shutdown
Retired by D205: the Lean verification workspace is deleted.

### D133 — One ladder sets the levels and money of floors 1 to 100
Ascent content campaign, 2026-10-16. `a2_content::ladder` is the one source of what a floor's creatures are
worth and what its shops and rooms ask, and [LADDER.md](LADDER.md) prints it (a test fails when they differ).
Floors 1 to 10 are the shipped tree's own levels and inn beds; floor 10 is the anchor. After it the least
level rises 1.2 a floor to level 88 on floor 75, then 0.48 a floor to 100 on floor 100, and nothing is above
105, which keeps `xp_to_next` inside `u32`. An inn bed (1,718 Col on floor 10) is the unit every price follows,
growing 1.05 a floor to 138,694 on floor 100; kill pay, shop weapons and armor, the shelf, trophy sales and
rents are floor 10's ranges scaled by it. Floor 100's kill pay is 1.54 million, 0.04% of a `u32` wallet. The
tree, not the old `bounds` table of `crates/cards` or the scale of the pack prompt, is the reference: floor 10's
least kill pay is 5 times that table's. Floors 1 to 9 get levels and a bed price only, because the tree priced them
by hand. This adds the module and no format change. *Reversed by* an owner decision to pace money or levels
differently; the rates are the constants of `ladder.rs`.

### D134 — The money a floor writes is `u32`, and a pack refuses money past a transaction
Ascent content campaign, 2026-10-16. Floor 10 already prices armor at 50,660 Col, beside the `u16` ceiling of 65,535, and the
ladder of D133 takes a bed to 138,694 and a kill to 1.5 million by floor
100. Monster `col_min` and `col_max`, item `buy_price` and `sell_price`, vendor stock `price`, location `inn_price`, dish and book `price` and town
`bathhouse_fee` are `u32`, and `PACK_FORMAT` is 86. `Content::validate_integrity` refuses any of them above `i32::MAX`, the width
of a recorded transaction, so a price that loads can be recorded; sites that multiplied a price by a count in `u32` are checked or
`i64`. Fees the floors do not scale (`kitchen_fee`, station, pastime and medicine fees, cask hire, material `worth`) stay `u16`; dwelling rents and
prices were `u32` already. Postcard writes a `u16` and a `u32` below 65,536 as the same bytes, so the world pack of floors 1 to 10 is
byte for byte the same apart from its format number, and `RELEASE_FORMAT`, `SAVE_FORMAT` and `RUN_FORMAT` do not change: a release or run
of an older pack is refused by the pack's version, as before. This changes the content schema and the release's world payload. *Reversed
by* an owner decision to cap a floor's money at `u16`, which would end the ladder at floor 10.

### D135 — Local SDK commands and episode outcomes share the authoritative session
SDK/server campaign, 2026-10-18. A loopback gateway forwards bounded requests to the
durable writer over a private Unix socket. Caller-selected profiles have no
authentication; durable profile ownership, authority generations and subjective
observations retain the game's existing rules. Rust serde types generate the Bun
SDK's declarations and runtime validators. Offline controllers use an explicit-
advance framed `GameSession` host and replay its full archive rather than parsing the
text client. Applied receipts expose the normalized input order. Typed lifecycle
events link that order to exact simulation transitions and actor-visible completion
evidence; receipt application alone cannot establish activity completion. Lifecycle
state changes protocol 43 to 44, session format 2 to 3 and save format 77 to 78.
Existing initialized realms retain their original executable and release; no
automatic migration is provided. *Reversed by* an owner-selected transport or
migration contract that preserves authority, subjective knowledge and deterministic
replay.

### D136 — A local profile admits one ordinary lifetime character
SDK/server campaign, 2026-10-18. Fresh enrollment is an ordered session input that
appends a dense actor ID and uses the ordinary entrant constructor at current world
time. Keyed draws retain the seed and assigned ID; existing actors keep their IDs and
seeded behavior. Names come from unused eligible authored handles, excluding retired
and cast-reserved names. Server admission stops at the smaller of 1,000 retained
characters and that name pool, counting dead actors. An initialized larger seeded
realm remains readable. A profile already bound through admission or an operator
claim cannot replace its character after death. Assignment, generation-1 authority,
receipt, journal and outbox share a fenced transaction; same-key retries recover the
original receipt. Refusal changes no actor-indexed state. No credentials, invitation
system or name editing is introduced. *Reversed by* an owner-selected population or
lifetime policy recorded in authoritative inputs and preserving deterministic replay.

### D137 — A live decision reads one committed observation and opportunity set
SDK/server campaign, 2026-10-18. Sequential observation and opportunity requests can
span successive paced commits and prevent a controller from finding a matching pair.
Protocol 45 requires the observation payload to include its offered opportunities under
one fenced writer identity. The SDK runner consumes that payload; separate opportunity
reads remain available to raw callers. A run requires a caller-selected simulation
expiry, with optional wall-clock cancellation. Session format 3 and save format 78 are
unchanged by the read contract. *Reversed by* an atomic decision-read contract that
preserves subjective views and lets a controller act while the realm advances.

### D138 — Asynchronous battle controllers submit advance intentions
SDK/server campaign, 2026-10-18. The owner selected advance intentions because an
exact-ready battle request has no positive HTTP response window. A controller chooses
from its current subjective view before its scheduled readiness. The intention binds
the encounter, actor and readiness clock; ordinary combat execution revalidates that
binding and current legality after applying intervening boundaries. Only actual engine
consumption can produce an applied receipt. Missing or invalid intentions use doctrine,
and a rejected intention reports refusal rather than claiming the selected move ran.
Other combat and world work retain their timing. No encounter pause or future-state
projection is introduced. Protocol 46 requires readiness clock bindings and exact
simulation `now` in an atomic observation; the display clock cannot establish a
deadline. Session format 4 owns canonical queued intentions, and save format 79 removes
the superseded world-level queue. Older formats are explicitly incompatible, with
initialized realms and their matching artifacts preserved. *Reversed by* an
owner-selected combat timing contract with
 deterministic replay and explicit treatment of world events during encounter pauses.

### D139 — Harvest origins and battle terrain stay typed by domain
The ascent card contract names forage, game and garden origins directly. Forage references a field, game references a compiled game animal, and garden has no id because the crop defines its yield. A boss phase's soft ground maps to `a2_battle::tempo::Ground`, separate from the world's zone `Ground`. *Reversed by* an owner-selected source or terrain contract that preserves those reference checks and the world/battle boundary.

### D140 — Price the reusable binding below a steel weapon
Ascent content campaign, 2026-10-20. The Brown sells imported flax cloth as a
reusable Binding Roll used with the existing bind-wound action. Price the roll
at 180,000 Col: below the floor's steel weapon stock, but dear enough to reflect
cloth carried up to the Brown. Its resale value is one quarter of the purchase
price. *Reversed by* a book-backed trade price or a change to the binding's
material and trade route.

### D141 — Keep Floor 81's fifth ordinary creature in the volume check
Ascent content campaign, 2026-10-20. The detailed Stacks book and authored cards
include the Wall Guillemot as Floor 81's fifth ordinary creature. Keep that
content and set Floor 81's volume to five creatures, which yields 24 moves. The
Islands stratum holds twenty-eight ordinary creatures across floors 81 to 90.
*Reversed by* an owner decision that changes the Floor 81 roster or the authored
cards.

### D142 — Keep Floor 93's noncombat residents out of the monster count
Ascent content campaign, 2026-10-20. Floor 93's Ride Giant, Bay Hound and Brook
Otter do not begin fights, so the ordinary monster-card count is zero. The book
classifies them as noncombat game species, but does not supply harvest outputs;
the current game source requires stalkable animals with a meat ingredient and a
stalking work-bout. Keep their descriptions in the book and do not invent harvest
records. The three separate harvested species remain the Bank Hare, Pine Roe and
Belt Grouse. *Reversed by* an owner-approved representation for non-harvestable
game species or a change to the book-backed roster.

### D143 — Give Floor 94's grafted tree a dedicated body plan
Ascent content campaign, 2026-10-20. Graftwick has one stock, one collar and
nine named grafted limbs, a shape the existing `plant` plan cannot express. Add a
floor-scoped `scion-tree` body plan and allow floor bestiary parts to define one;
the Crown stratum's no-new-plan rule has this one exception. *Reversed by* a
book-backed change to the tree's grafted structure.

### D144 — Catalog Floor 93's noncombat game species
Ascent content campaign, 2026-10-20. Reverse D142's unrepresented classification:
Ride Giant, Bay Hound and Brook Otter receive `game-species` cards, with zero
ordinary monster cards and no invented harvest records. The cards preserve their
species identities without adding combat or stalking behavior. The Bank Hare,
Pine Roe and Belt Grouse remain the floor's three harvestable game records.

### D145 — Keep Floor 88's utility tools out of battle
Ascent content campaign, 2026-10-20. The Eye Veil and Eye-Ring Probe are tools
for the world, not combat items with timed statuses. Add a `utility-tool` card
that imports each as an ordinary tool item with its recipe and shop stock, with
no battle item or game action. Floors whose books name combat field tools keep
using `field-tool` cards.

### D146 — Model poisonous non-edible look-alikes
Ascent content campaign, 2026-10-20. A look-alike has either a cooked dish
counterpart or a poisonous outcome with no edible cooked form. A poisonous
outcome is refused by any food or drink recipe that accepts the ingredient
directly or through its food group. Floor 87's Slope Cap uses this outcome and
harms when eaten; the current recipe does not accept it. Replace the optional
harm and cooked-dish fields with the outcome enum and required harm condition.
Bump `PACK_FORMAT` to 87 because the serialized world-pack layout changed; old
packs remain rejected and must be rebuilt from KDL. *Reversed by* a book-backed
change that gives Slope Cap an edible cooked form.

### D147 — Keep explicitly quiet labyrinth levels encounter-free
Ascent content campaign, 2026-10-20. Floor 87's Pegged Wall, Seven Ladders and
Crust Flight have no combat encounters in the book. A field or labyrinth place
with no encounter table and zero encounter, spawn and respawn values is a quiet
location; the importer writes these values when its card has no encounters.
This extends the same explicit quiet-place rule already used by country cards.
*Reversed by* a book-backed encounter roster for those levels.

### D148 — Represent location-bound common garden plots
Ascent content campaign, 2026-10-20. Floor 87 grows crops in guano boxes on the
Shelf and figs trained along the hamlet windows. These plots belong neither to a
dwelling nor to a rented town allotment. Add `PlotHolder::Commons` and the
`commons #true` plot form; anyone at that location may sow it without rent. Keep
town allotments rent-bearing and dwelling gardens private. Bump `PACK_FORMAT` as
part of the existing pending pack-format change. *Reversed by* a book-backed
change to who holds these plots or how they are used.

### D149 — Record thorough cooking as a preparation step
Ascent content campaign, 2026-10-20. Floor 88's ingredient judgements require
wild game and fish to be cooked through, and its recipes name that step. Add
`Preparation::CookThrough` and `cook-through` to hazard and recipe-step KDL so a
recipe can explicitly meet that requirement. Bump `PACK_FORMAT` to 88 because
the serialized preparation enum changed; old packs remain rejected and must be
rebuilt from KDL. *Reversed by* a book-backed change that no longer distinguishes
thorough cooking from ordinary cooking.

### D150 — Link garden strays to their crop's look-alike
Ascent content campaign, 2026-10-20. Floor 88's Fringe Aconite grows as a stray
among Frost Potatoes in the Wool Camp beds; it is poisonous raw and its cooked
dish remains poisonous. Allow a garden crop to have a no-rule `find` record at
its plot's location, and allow garden-origin look-alikes carried by a crop's
`stray` field. The record describes the pair for identification and harm; the
crop still yields only through gardening. *Reversed by* a book-backed change to
the crop or its poisonous stray.

### D151 — Name broken ground in world content
Ascent content campaign, 2026-10-20. Floors 89 and 90 describe split pavement
and thin flags over galleries as broken ground. Add `broken` to the world's
ground enum and frontier card validation. Bump `PACK_FORMAT` to 89 because the
serialized world-ground enum changed; old packs remain rejected and must be
rebuilt from KDL. *Reversed by* a book-backed change to those surfaces.

### D152 — Let errands request named material items
Ascent content campaign, 2026-10-20. Floor 89 trades grit and whetstones as
individual goods with no bulk-stock equivalent. Accept any item of kind
`material` in an errand requirement; a `MaterialDef` remains necessary only for
bulk stock. Runtime delivery already works with item quantities, so this changes
only compiler validation. *Reversed by* a book-backed change to these goods or
the settlement's trade.

### D153 — Match Floor 88 armor cards to the book
Ascent content campaign, 2026-10-20. Lipside's felt coat and bone-hoop shield
are shop armor, alongside the mittens and boots. Accept torso and shield on
plain frontier armor cards and request all four slots on Floor 88. The battle
importer already maps both slots to equipment. *Reversed by* a book-backed
change to the shop's armor.

### D154 — Name a direct boss-reward source
Ascent content campaign, 2026-10-20. Floor 92's Store Hall Key is awarded by the
Larder Hob, but is not a body-part harvest. Add `boss-reward` as an origin for an
item directly named in a boss's reward field; such a key is guaranteed and has
no harvest condition. Append the serialized `Origin` variant and bump
`PACK_FORMAT` to 90; old packs remain rejected and must be rebuilt from KDL.
*Reversed by* a book-backed change to Hamblin's reward.

### D155 — Follow Floor 97's book for card counts
Ascent content campaign, 2026-10-20. The Tomb-Warden's Court names five shop
weapons, no trophy weapon or armor, and an inn without rent or lease offers.
Set Floor 97's frontier request to five weapons and zero trophies or dwellings;
the generic creature-scaled count would contradict those entries. *Reversed by*
a book-backed change to its shop or lodging.

### D156 — Source Floor 97's stockfish from Stockfish Sound
Ascent content campaign, 2026-10-20. Floor 97 named stockfish from Haulout on
83, but Haulout's book neither sells nor buys stockfish. Reuse Floor 58's
`Hung Stockfish` item and its existing food judgement; the 39-floor route agrees
with the authored product and avoids a duplicate world item. *Reversed by* a
book-backed trade change on either floor.

### D157 — Distinguish Floor 97's dust veil
Ascent content campaign, 2026-10-20. The Floor 97 cutters' dust veil shared the
world item name `Dust Veil` with Floor 5. Call the shop tool `Cutters' Dust
Veil`, preserving the book's item while keeping world names unique. *Reversed
by* a book-backed rename on either floor.

### D158 — Name slick ground in world content
Ascent content campaign, 2026-10-20. Floors 97 and 99 describe slippery
surfaces; `loose-footing` describes unstable ground and loses that distinction.
Append `slick` to the world's ground enum and frontier card validation. Bump
`PACK_FORMAT` to 91 because the serialized enum changed; old packs remain
rejected and must be rebuilt from KDL. *Reversed by* a book-backed change to
those surfaces.

### D159 — Name nuts as a food group
Ascent content campaign, 2026-10-20. Floor 98's Walk Walnut is authored as a
nut, not a fruit. Append `nut` to the serialized food-group enum and the life
and frontier card checks; it is not a dish savour. Bump `PACK_FORMAT` to 92
because the serialized enum changed; old packs remain rejected and must be
rebuilt from KDL. *Reversed by* a book-backed change to the walnut's identity.

### D160 — Give chests counted material rewards
Ascent content campaign, 2026-10-20. Floor 99's Feather Box yields Roof
Pheasant Feather ×2, and the field is an authored chest location. Add distinct,
positive-quantity material rewards to `ChestDef`, deliver them through ordinary
inventory handling, and accept chests in open field zones. Keep books, keys,
gear and money in their existing reward fields. Bump `PACK_FORMAT` to 93 for
the serialized `ChestDef` change; old packs must be rebuilt from KDL. *Reversed
by* a book-backed change to the chest's reward or location.

### D161 — Allow material fishing bait
Ascent content campaign, 2026-10-20. Floor 99 uses Roof Pheasant Feather as
fishing bait. Allow a catch to name either a bait-group ingredient or a material;
the existing fishing resolver consumes one held item per baited attempt. This
changes authoring validation, not the serialized pack shape. *Reversed by* a
book-backed change to the bait or catch.

### D162 — Stock preserved food named by a floor book
Ascent content campaign, 2026-10-20. Floor 92's Still-Room sells preserves as
goods, while the general food rule rejects every dish in vendor stock. Permit a
shop to stock non-genuine food that keeps; cooked meals remain made for a
sitting, and only genuine favourites may be found in chests. This narrows D83's
shop-stock prohibition without changing the serialized pack shape. *Reversed
by* a book-backed change to preserved-food trade.

### D163 — Allow one encounter group in a sparse habitat
Ascent content campaign, 2026-10-20. Floors 96 and 97 have book-authored places
where one species is the only combat encounter. Allow one to four encounter
groups in a country zone or labyrinth level; an empty place remains quiet only
with zero encounter rate. This changes card validation, not the serialized pack
shape. *Reversed by* a book-backed change that adds another encounter group to
those places.

### D164 — Allow dim ground in a boss phase
Ascent content campaign, 2026-10-20. The Floor 97 boss puts down its lamp and dims the arena.
Accept `dim` alongside `soft` in the battle phase parser, matching the battle engine and
frontier card format. The phase clears its ground when a later phase omits it.

### D165 — Require line bouts only for catchable named fish
Ascent content campaign, 2026-10-20. A line bout is required for a named fish only when at
least one water catch table can yield it. A named fish that appears only as lore or as a
water's unattainable marker has no fishing action to resolve and needs no battle work profile.
This narrows release linkage, not the serialized pack shape.

### D166 — Add wood as a public armor class
Ascent content campaign, 2026-10-21. Floor 91's Ash Board Shield is wood. Add `wood` to the
frontier armor-card class enum and accept it for plain armor. This changes card authoring
validation, not the compiled pack format. *Reversed by* a book-backed change to the shield.

### D167 — Record noncombat material sources
Ascent content campaign, 2026-10-21. Floors 83 to 86, 90, 92, 94, 96, 98 and 99 name floor
materials gathered from fields, gardens, game animals or shops instead of combat drops. Add a
`material-source` frontier card with closed `shop`, `forage`, `game` and `garden` origins. The
checker validates each source on that floor or below and leaves combat drops on creature cards.
This changes card authoring validation, not the compiled pack format. *Reversed by* book-backed
changes that remove these noncombat material sources.

### D168 — Record trade material sources
Ascent content campaign, 2026-10-21. Floors 92 and 94 name flax canvas from Ruhtara on 79 and
goose down from Byre End on 91, but these wholesale goods are not retail stock. Add `trade` to
`material-source` origins and validate the named supplier against compiled vendors. The card remains
validation metadata and does not change the compiled pack format. *Reversed by* book-backed changes
that remove either trade flow.

### D169 — Record boss-part material sources
Ascent content campaign, 2026-10-21. Floor 90's Ridge Worm Belt and Clay Wright Comb-Spur are
bulk materials from broken boss parts, separate from the named key rewards. Add `boss-part` to
`material-source` origins so those materials have a source without treating a boss as an ordinary
creature drop. The card remains validation metadata and does not change the compiled pack format.
*Reversed by* book-backed changes that remove either material or its part harvest.

### D170 — Match remedies to their booked treatment
Ascent content campaign, 2026-10-21. Floor 88's book calls for wet felt to treat glare-blindness
and for several different remedies sold under the same broad item kinds. Allow book-backed remedy
cards to share a kind and let bandages or antidotes treat any harmful status the battle model
recognizes. Keep each remedy's effect fields and ladder scale constrained by its kind. This changes
card validation, not the compiled pack format. *Reversed by* a book-backed change to these remedies.

### D171 — Allow named floor materials as creature drops
Ascent content campaign, 2026-10-21. Floor 89's Sandstone Grub leaves named Grub-Cast Grit, which is
an ordinary material item on the floor but is not a bulk-stock definition. Accept any material item
available on the creature's floor as its drop, while retaining the three-kind limit, rarity-based
chance and quantity rules. This changes card validation, not the compiled pack format. *Reversed by*
a book-backed change to the drop or its material kind.

### D172 — Exclude a fresh floor's boss room from its ground-card count
Ascent content campaign, 2026-10-21. The frontier request counts grounds for authored country zones,
excluding the existing boss room on a fresh floor. Apply that same exclusion when checking ground
coverage; keep requiring a ground card for a boss room that is rewritten from an existing arsenal
floor. This changes card validation, not the serialized pack shape. *Reversed by* a book-backed
change that adds boss-room ground cards to fresh-floor requests.

### D173 — Mark interaction-triggered creatures
Ascent content campaign, 2026-10-21. Floor 87's Nest Swiftlets surround a hand reaching for a nest
and leave when it is withdrawn; they do not wander into fights. Add optional `behavior.trigger =
"interaction"` metadata so the card check can require a local interaction zone without a random
encounter or a second invented move. This changes the public card format, not the compiled pack
shape. *Reversed by* a book-backed change that makes the swiftlets ordinary wandering encounters.

### D174 — Give the Roof Centipede its own hind-hook body plan
Ascent content campaign, 2026-10-21. Floor 87's Roof Centipede hangs by its last pair of hooks, which
can be broken for its key; the shared insect plan has no hind legs. Add a centipede plan with
severable hindlegs and use it for that boss. This adds a battle body plan and changes the compiled
battle content. *Reversed by* a book-backed change to the hook harvest or the centipede's body.

### D175 — Count only Floor 87's new card content
Ascent content campaign, 2026-10-21. Floor 87 already keeps its game species and shop weapons and
armor in hand-authored KDL, so frontier cards must not duplicate those ids. The book gives thirteen
ordinary and boss actions plus two false-story look-alikes; ask for fifteen moves and five on
the Roof Centipede. This changes Floor 87's card counts, not the compiled pack shape. *Reversed
by* a book-backed change to its hand-authored gear, game species, or boss actions.

### D176 — Keep Floor 90's two Clay Wright phases
Ascent content campaign, 2026-10-21. Floor 90's book gives the Clay Wright two phases, the Roll and
the Wetting. Keep both phases and accept two phases for this floor's floor boss. Other floor bosses
still need three phases. This changes card validation, not the public card format or compiled pack.
*Reversed by* a book-backed third phase for the Clay Wright.

### D177 — Let Floor 90's tower share the Last Ridge id
Ascent content campaign, 2026-10-21. The Last Ridge is both a country place and the tower's first
level. Let the first level share that id with the country zone and count the shared place as the
single labyrinth entrance. This changes card validation, not the public card format or compiled
pack. *Reversed by* a book-backed separate tower entrance.

### D178 — Keep all five Home Ground encounters on Floor 91
Ascent content campaign, 2026-10-21. Floor 91's Home Ground covers the Ploughland, Byre Yard,
Kitchen Yard, Fold and Barn. Keep its five book-named encounter groups in one zone card and allow
five groups there. Other country zones still allow at most four. This changes card validation, not
the public card format or compiled pack. *Reversed by* separate, book-backed zone cards for the
Home Ground's five places.

### D179 — Keep the Floor 91 Windlass Room quiet
Ascent content campaign, 2026-10-21. The Windlass Room is a hidden cell beside the Sluice, while the
book places the Sluice Crocodile at the bridge and says it does not range around the moat. Keep the
room's encounter table empty. The approach remains inside the crocodile's reach. This changes floor
content, not the public card format. *Reversed by* a book-backed encounter inside the room.

### D180 — Keep Floor 92's false stories out of boss phases
Ascent content campaign, 2026-10-21. The Hollow Knock and The Garlic are wrong readings of real
phase moves, not attacks the bosses use. Give each a separate look-alike move sharing its true move's
first cue, keep those aliases out of the phases, and count one authored move for each ordinary
species and four for each boss. This changes floor card content and scale checks, not the compiled
pack. *Reversed by* a book-backed change to either false story.

### D181 — Model the Still-Room Apron as outer torso armor
Ascent content campaign, 2026-10-21. Floor 92's waxed apron is worn over its quilted torso coat,
covers only part of the torso, and is still cloth. Add an `outer-torso` card slot that remains torso
armor in the world, imports on battle layer 2, and permits the apron book's 450 coverage and
one-lower protection. This changes the public card format, not the compiled pack schema.
*Reversed by* a book-backed change to the apron or its layering.

### D182 — Harvest Hamblin's belt key from its torso
Ascent content campaign, 2026-10-21. The book says breaking Hamblin's key ring yields the
Store Hall Key. Record a torso breakable on the boss and retain the key as its boss reward. This
changes floor cards and battle content, not the public card format. *Reversed by* a book-backed
change to the key ring harvest.

### D183 — Give Floor 96's ice-coated bear a dedicated body plan
Ascent content campaign, 2026-10-21. The Straw Bear's ice coat is a breakable key source, but the
shared quadruped plan has no outer coat. Add a floor-scoped `straw-bear` plan with a severable
`ice-coat` part and use it for that boss. This adds a battle body plan and changes compiled battle
content. *Reversed by* a book-backed change to the coat or its harvest.

### D184 — Gate Floor 98's shortcut through the Tiger Gate
Ascent content campaign, 2026-10-21. The Keeper's Gallery reaches the Winch Loft through the Tiger
Gate, while the Long Hundred is beyond the tower. Connect the Gallery to the third level and make
Longpace open that shortcut after its defeat. This adds optional `barred_by` metadata to a
country connection; an unbarred connection stays open. *Reversed by* a book-backed change to the route.

### D185 — Give Floor 98's breakable parts their own body plans
Ascent content campaign, 2026-10-21. The Cage Leopard and Gallery Tiger have distinct book-named
claw and paw harvests, and the Lamp Handler, Basket Cobra and Coated Ape each carry a different
breakable tool or body part. Add four floor-specific plans: one cat plan shared by both cats, and
one each for the handler, cobra and ape. This adds battle content without changing the public pack
format. *Reversed by* a book-backed change to these harvests.

### D186 — Allow recipes to use ingredients from lower floors
Ascent content campaign, 2026-10-21. A recipe may use an ingredient named on its own floor or any
lower floor, as well as an unplaced staple. This lets Floor 98 use the Lemon Pane Honey it receives
from Floor 95. This changes card validation, not the serialized pack format. *Reversed by* a
book-backed change to the recipe sources.

### D187 — Keep the Key Room as Floor 98's second hidden place
Ascent content campaign, 2026-10-21. The book names both the Drop Vault and the Key Room as hidden
places. Add the Key Room as a quiet hidden country place behind the rack in the Key Yard, with a
ground card and a hidden route. This corrects floor content without changing a schema. *Reversed by*
a book-backed change to the hidden-room count or its location.

### D188 — Recognize compiled labyrinth locations as level rewrites
Ascent content campaign, 2026-10-21. Some legacy level cards reuse the id of a compiled labyrinth
location even when that place is absent from the arsenal pack's zone cards. Treat a same-floor
`LocationKind::Labyrinth` location with the matching id as a rewrite. This fixes card validation
without changing the card contract. *Reversed by* a change to the legacy labyrinth locations.

### D189 — Match the Weathering Ground to the Roof Tortoise
Ascent content campaign, 2026-10-21. The book places the level-100 Roof Tortoise in the Weathering
Ground on floor 99. Set that zone's level band to 99–100 so the imported encounter stays within it.
This corrects floor content without changing a schema. *Reversed by* a book-backed change to the
tortoise's level or habitat.

### D190 — Rebuild battle packs for the BossPhase layout
Ascent content campaign, 2026-10-21. `BossPhase` now stores a species-specific reinforcement list
and optional battle ground, replacing the prior reinforcement-count fields and adding serialized
data. Format 17 packs cannot be decoded as the new layout, so rebuild them using battle pack format
18. The format constant remains code-owned. *Reversed by* a new compatible `BossPhase` layout.

### D191 — Mark poisonous look-alikes as non-food ingredients
Ascent content campaign, 2026-10-21. An ingredient may omit its food group only when it is the
poisonous double of a countryside find; an ordinary ingredient still requires a group. This keeps
poisonous look-alikes out of every `AnyOf` food recipe without misclassifying them as bait or spice.
The ingredient layout changes, so `PACK_FORMAT` is 94 and format 93 packs must be rebuilt from KDL.
The format constant remains code-owned. *Reversed by* a content model that represents non-food
look-alikes without an ingredient group.

### D192 — Resume aincrad2 and pause the Goose port

Owner decision, 2026-10-21. Continue development in aincrad2 while aincrad3 is paused
for Goose development. The immediate task is [incident inspection and sharing in the
text client](https://github.com/joshuarli/aincrad2/blob/5d808356/docs/DEEP-SIMULATION.md); the original deep-simulation implementation is complete.
Lean qualification remains paused and incomplete (retired by D205), and neither
finishing it nor completing the port is a prerequisite for this client follow-up.
This replaces the port-first sequencing in D84–D85 without changing simulation rules,
qualification criteria or the meaning of retained evidence. Later balancing and broader
qualification work need their own scope and current evidence. A resumed port must select
an explicit reference revision; it does not inherit qualification from this cleanup.

### D193 — Store propagation history in compressed chunks
Readiness work, 2026-10-22. `World.propagation` changes from `Vec<PropagationRecord>` to
`PropagationHistory`, sealing 4,096-record chunks with compression so the retained learning
history can fit the existing resident-state budget. Serialization remains the original flat
record sequence, preserving snapshot and `propagation.bin` postcard bytes. The Rust field type
is a public API change; the state budget continues to count its pending and compressed backing.
*Reversed by* a bounded representation that meets the same budget while keeping sequence bytes.

### D194 — Compress saved chronicle payloads
Readiness work, 2026-10-22. `A2CH` version 4 compresses the complete lossless chronicle payload
with Zstandard to meet the existing encoded-history budget. Readers retain support for DEFLATE
version 3 and uncompressed version 2; compressed decoding rejects output above 512 MiB and
trailing bytes. *Reversed by* a lossless codec that meets the same budget and retains bounded
decoding.

### D195 — Page the terminal commitment history
Readiness work, 2026-10-22. `CommitmentHistory.commitments` changes from `Vec<Commitment>` to
`CommitmentStore`, sealing complete terminal pages while preserving dense IDs, ordered reads and
the flat postcard sequence bytes. This public Rust field type change reduces retained commitment
memory without dropping history. *Reversed by* a representation that meets the same bound while
preserving the sequence bytes.

### D196 — Accept the diagnostic biographies and stop the speed campaign
Owner decision, 2026-10-24. The owner gives the human acceptance for the current 100-life
diagnostic biography packet (ten 90-day seeds, code identity
`3484c694db2e049be9bc270a8746588d19d6df18e89cae7d21183c95df5b98a1`, content
fingerprint `bf7a6a0b2dc50b8de6f25232bf8e822acee1fddec30b387b2d95e1ad7569f885`).
The delegated AI median of 6/12 stands as a historical input, not the acceptance. Speed work on
this workload stops: the measured cost model shows no single invariant-preserving structural
change credibly closing the 4.36× release-speed gap, and the parallel-decision shapes either cap
near 1.6× while keeping behavior (parallel decisions with serial remake) or change behavior and
invalidate this acceptance (simultaneous turns, shards). The acceptance binds this packet's
identities; a freeze regenerates runs and must re-establish the binding before reusing the
reading. *Reversed by* an owner re-grade on a new packet. The stop on speed work is reversed by D206.

### D197 — Name the Islands' lords and re-conceive four of them
Content campaign, 2026-10-24. The ten lords of floors 81 to 90 carry a coined name and an epithet,
as those of floors 21 to 40 do, the coined word taken from each floor's own trade: Hanklay,
Nestrasp, Hauldrum, Beadrow, Ringhouse, Grikevein, Hushline, Feltwake, Gritharrow and Pugroll.
Floors 82, 84, 85 and 87 also change what the lord is, from a single large animal in a round room to
the hatch of a communal mound (a swarm), the standing rows of beetles in the Loft (a swarm), a crab
wearing a tortoise's dome (a turtle) and a spider on one line (a spider). Keys, rewards, tempering
keys, recipes and books named for the old bodies are renamed with them. Every body plan used already
existed; the `centipede` plan of D174 has no creature left. *Reversed by* restoring the earlier
lords from the commit before this change.

### D198 — Name the remaining lords, re-conceive eight, and give three strata errands with stakes
Content campaign, 2026-10-24. The lords of floors 71 to 80 and 91 to 99 carry a coined name and an
epithet, as those of floors 21 to 40 do. Floors 62, 63, 68, 70, 76, 77, 79 and 80 also change what
the lord is: a live lead pipe that knocks, the roof pigeons as one body, the Cleft's gas pooled on a
stage, a cat holding the Reeve's rod, a tarn skin grown across a floor, the tower tree itself, a
midge hatch that follows the raid's lamps, and three bulls that fight in turn. Floors 11 to 20, 31
to 40 and 41 to 50 gain two errands each whose asker, reason and reward come from the floor's own
country. No errand rewards a tempering key. None of this changes floors 1 to 10 or the shipped
pack's content fingerprint. The new fights have not been exercised. *Reversed by* restoring the
earlier lords and quest files from the commit before this change.

### D199 — Post a raid call at its meeting place
Progression qualification, 2026-10-24. A raid call was known only to its organizer and to the few
people the organizer told, so 79% of sign-up candidacies refused on `unknown-meeting` and a
three-floor, 200-person, 60-day run stalled before the muster in seven of eight screen seeds. The
call is now posted where it musters: observing that place while the call is open teaches
`raid-meeting` and `raid-meeting-location` first-hand, as a quest on a board is learned. Nothing
else changes: calling, telling, sign-up gates, level asks and notice length are as they were. On the
eight screen seeds (3 to 10) the baseline cleared all three floors in one and the candidate in all
eight, with no gate marker worse and four better. This changes run hashes, so the freeze packet and
the acceptance in D196, which bind code identity, no longer describe this tree. The reading
(`read_raid_board`) follows `expedition_home` on arrival, so what is learned is no line in the outing
just ended. *Reversed by* removing `read_raid_board` and its call in the arrival path.

### D200 — A raider waits out the leader's cooking
Progression qualification, 2026-10-25; class: coordination. Formed raids came apart at the muster
town: on sixteen seeds (500 people, 5 floors, 60 days) floor 2 mustered 279 companies and opened the
boss's door 16 times, and the commonest reason a follower left was that the leader, hungry, cooked a
meal first and the follower's own plan outweighed staying. A raider now counts the leader's cooking
at a kitchen or campfire, with the leader in the same place, as preparation for the raid, as resting
for a visibly hurt leader already was; a stronger private plan still wins. No number changes. The
effect was not separable from D201 at the bar set (alone it cleared floor 5 in 5 of 16 seeds against
2, floors cleared by day 60 +0.31 per seed, interval 0 to 1), and the pair is judged under D201.
*Reversed by* removing the cooking branch of `raid_preparation_value`.

### D201 — Any formed raid's leader holds to it
Progression qualification, 2026-10-25; class: coordination. The leader of a raid of a guild cohort
already scored its formed-raid method with a resolve bonus; the leader of every other formed raid
scored it like any method and often walked off to hunt, shop or heal, taking the company's reason to
stay with them (on diagnostic seeds the leader's journey was a hop toward the boss room in 4 of the 323
follower exits that followed a group journey). The leader of any formed raid now gets the pack's
`obligation-base` as resolve for it while the boss stands, the leader is level for it and a route to
its room is known; a guild leader keeps the larger of the two. No new number. With D200, on sixteen
seeds (3 to 18) against a control at the same code otherwise, floor 5 was cleared in 60 days in 8
against 2 (D201 alone: 2 against 2), floors 2 to 4 fell 2.5, 2.5 and 8 days earlier at the median
against the control before the expedition-log fix (paired intervals excluding zero), and no run
failed an invariant. D201 alone first exposed a defect in the expedition log, fixed separately. Of 93 gate marker rows one was
newly missed (death rate per fight alone against in a group, day 14, which the control missed at
day 7 and did not read at day 14) and one newly met; misses fell from 32 to 30. This changes run
hashes. *Reversed by* restoring the guild-only form of `raid_resolve`.

### D202 — Ask a smaller company of the later floor bosses
Progression qualification, 2026-10-25; class: difficulty, by the owner's direction to make the game
a little easier as the floors rise. The floor bosses of floors 3, 4 and 5 asked a raid of at least
three (`raid-min-size 3`) like floors 1 and 2; they now ask two. Boss vitality, damage, levels asked,
experience and encounter rates are untouched. First attempts already win on 52 of 63 floors, so the
strength of the lords was not what slowed the climb; assembling a company was. On sixteen seeds
(3 to 18, 500 people, 5 floors, 60 days) against the tree with D200 and D201, asking two from floor
3 cleared floor 5 in 11 against 8 (asking two only from floor 4: 6 against 8), floors 3, 4 and 5
fell 1, 3 and 2 days earlier at the median (paired intervals touch zero), and median deaths rose from
56 to 59.5 of 500, about three of them on floors 4 and 5. The floors 11 to 100 generator still asks three
of every lord (`LORD_RAID_SIZE`), so the ease stops at floor 5 in the shipped pack. This changes run
hashes and the content fingerprint. *Reversed by* restoring `raid-min-size 3` in
`content/floors/3/boss.kdl`, `4` and `5`.

### D203 — Ask a company of two of the floor 2 lord as well
Progression qualification, 2026-10-25; class: difficulty, the next step of the owner's direction in
D202. Floor 2's lord, Asterius, now asks two (`raid-min-size 2`) like the lords of floors 3 to 5;
only Illfang on floor 1 still asks three. Nothing else changes. Floor 2 is the longest floor (about
18 days; its muster-to-door step was the largest block in the progression decomposition). On sixteen
seeds (3 to 18, 500 people, 5 floors, 60 days) against D202 alone, floor 5 was cleared in 60 days in
14 against 11 (D202 alone against the tree before it: 11 against 8); floors 2, 3 and 4 fell 2, 2.5 and
3 days earlier at the median (paired intervals for floors 2 and 4 exclude zero); median deaths rose
from 59.5 to 61.5 of 500, floor 2 deaths fell. This changes run hashes and the content fingerprint.
*Reversed by* restoring `raid-min-size 3` in `content/floors/2/boss.kdl`.

### D204 — Record no learning event for a deed tally a person watches
Scaling to 10,000 players, 2026-10-26; class: mechanical. On a 500-person, five-floor, 60-day run the
chronicle held 8.6 million events, 7.3 million of them `fact-learned`, and 97 percent of those were
`Deed` and `GuildDeed` facts read first-hand: 590,000 distinct (learner, fact) pairs, 13 to 19 events
each, one for every movement of a reputation tally someone watched. The chronicle is held in memory
for the whole run, so it was the 1.9 GiB the simulation grew by. A first-hand observation
(`Source::Observed`) of a `Deed` or `GuildDeed` fact now updates the belief and the propagation
record as before and records no separate `fact-learned` event; the belief's `learned_event` stays at
the deed it was watched at, which is where an accusation or a refusal should cite. An accusation
finds its evidence in that field instead of scanning the chronicle backwards for the learner's last
learning. Told, registry and every other fact are unchanged. On the same seed and 10 days the inputs
and propagation are byte-identical and every metric but event counts, timings and state bytes is
equal; over 60 days the chronicle falls from 8.6M to 1.5M events (45 to 14 MB), the simulation's
resident peak from 2.14 to 0.61 GiB, a `--metrics-only` worker's from 7.47 to 1.78 GiB and a full batch
worker's (with replay) from 11.78 to 3.35 GiB. The history page no longer says "learned of the report
that X kept word" for what a person saw for themselves; it still says it for what they were told. This
changes run hashes and what the chronicle holds. *Reversed by* removing the `seen_tally` condition in
`learn_belief_with_causes` and restoring the chronicle scan in `crime_evidence`.

### D205 — Build the playable slice before qualifying at scale
Owner decision, 2026-10-25. The next milestone is a person playing a 200-person realm on floors 1 to 3 of the
shipped pack, from the Town of Beginnings to a floor boss or their death, with the history page telling that
life among the simulated ones ([ROADMAP](roadmap.md) at the time). Three floors with 200 people
already clear in 20 of 20 seeds. Progression at 500 and 1,000 people, scaling to 10,000 players and 100 floors,
the release-speed budget, owner-graded biography packets, memory-audit certificates and freeze packets no longer
gate the roadmap; each is taken up when a person playing, or a later step, needs it. The Lean verification
workspace is deleted (Aincrad3 owns the successor package; D122 to D127 and D129 to D132 are retired) and the
gate catalogue moves to `xtask/gates.json`. A measurement is recorded in its commit body, not in a doc; a doc
changes when the contract or current state it owns changes. Reason: in a month of about 4,200 commits, the last
two weeks added six times as many lines to docs, experiments and verification as to the crates, every balance experiment needed twenty multi-GiB runs, and
nothing anyone could play pulled the work forward. This replaces the sequencing of D196 and D192; D196's stop on
speed work stands. *Reversed by* an owner decision to qualify a larger world first. Its milestone is
replaced by D206; the Lean retirement, the gate catalogue's move and the rule on records stand.

### D206 — Make the simulation fast and freeze the clients
Owner decision, 2026-10-25. The owner is content with the playable slice as it stands and wants the simulation
itself made much faster and leaner: first so the balance loop turns over in minutes, then step by step toward
10,000 players over 100 floors ([ROADMAP](roadmap.md#campaign-10000-person-balance)). This replaces D205's milestone and
reverses D196's stop on speed work. The browser client in `game/`, the SDK in `packages/sdk/` and the history page
(`crates/worldlab/src/report/`, `experiments/visual/`) are frozen until 10,000 players over 100 floors are worked
out: they change only to keep the workspace building and their existing tests passing. A speedup that changes run
hashes is allowed when, on paired seeds, the balance metrics stay within the spread between seeds, as D204 did;
each is recorded as its own decision. Reason: a stage B seed takes 113 s to screen and 290 s to confirm, and a
worker's memory limits how many run at once, so each balance question costs tens of minutes, and the 10,000-player,
100-floor target is out of reach at today's per-player cost. *Reversed by* an owner decision to resume client work.
Its freeze of the browser client as the product direction is superseded by [D223](#d223--the-tolbana-mvp-is-a-server-backed-2d-jrpg);
its speed priority and the history-page freeze stand.

### D207 — Clear Aincrad at canon's pace
Owner decision, 2026-10-26. With 10,000 players over 100 floors the last floor falls about two years and a month
after the start (day 760 ± 30), staying true to Sword Art Online. Floor 1 takes about a week rather than canon's
month, floor 2 about a week, floors 3 to 28 three to five days each (canon averaged about four through floor 28,
with a few hundred high-level players clearing as fast as they could), and later floors slow to about nine days
on average. Canon ended at floor 75 in the same time; a hundred floors in it is what the larger front's firepower
buys. The pace is a property of the 10,000-player world, not of the smaller stages, whose own targets stand.
The death band, the size of the front and the time budget in [ROADMAP](roadmap.md#final-acceptance-10000-players-100-floors)
are proposals made with this decision. *Reversed by* an owner decision on the pace. **Superseded by
[D257](#d257--climb-at-canons-pace-and-die-as-canon-did)** on 2026-12-24.


### D208 — Witnesses of one act presume it of each other as one audience
Speed, 2026-10-26; class: mechanical, at lower fidelity under D206. Each direct witness of an act took the others
it knew to hold it only where it was attending to them, which rebuilt that witness's whole attention (its friends,
commitments, inbox and a draw of strangers) once per witness per act: 5.7 percent of a 500-person run's simulation.
The witnesses are already one audience, gathered at the act's place, so each now presumes it of every other witness
it has a relationship with. Presumptions decide only what is left out of a telling. Seed 3 (500 people, five floors,
60 days): 930.1 G to 864.0 G instructions. On seeds 3 to 10 against the tree before it, floors 1 to 5 fell 0, -1.5,
0, 2 and 2.5 days later at the paired median (seed spread 1 to 3.5 days), all eight cleared floor 5, and deaths moved
by a paired median of 5.5 (spread 9). This changes run hashes. *Reversed by* restoring the attention check in
`presume_from_witnessing`.

### D209 — A person sees the leisure only of those they know
Speed, 2026-10-26; class: mechanical. The leisure part of an observation listed everyone at the place who was at a
pastime or keeping to themselves, so every view in a crowded town walked the crowd: in a 10,000-person world, part
of the 15 percent the local view took. `at_leisure` and `withdrawn` now list only those the observer has a
relationship with. The native controller reads them only of people it holds warm, which needs a relationship, so
its decisions and every run hash are unchanged; an external controller sees fewer strangers. 10,000 people, three
floors, three days: 1,009.6 G to 937.2 G instructions. *Reversed by* walking the place's people again in
`observe_leisure_here`.

### D210 — Do not spend a decision on what the world will refuse or defer
Speed, 2026-10-26; class: mechanical, at lower fidelity under D206. Of 450,000 decision attempts in a 500-person,
five-floor, 60-day run, 14 percent were refused by the world and retried up to three times. Two causes. A mourner
offered a wake again after the world had refused it (nobody else there grieved the same person): 8.6 percent of all
attempts; a refused `NotAllowedHere` now keeps the offer out of the next choice. A person waiting to join a party was
woken by every proposal sent to them, and then offered any action, all but `Wait` refused until the party's episode
ended: 11 percent of attempts were theirs; a message no longer interrupts that wait, and is read when the party
starts. Replies to a joiner therefore come up to one episode (at most six hours) later. Twenty fresh seeds (361 to
380, 500 people, five floors, 60 days) against the tree before: 14.90 T to 14.08 T instructions (-5.5 percent);
paired medians of clear days 0 to -1 on floors 1 to 5 (intervals within +-3), deaths -4 (-10 to 3); floor 5 cleared
in 17 of 20 against 15. This changes run hashes. *Reversed by* removing the `waiting_to_join` test in
`send_proposal_message` and the `NotAllowedHere` test in the wake offer of `leisure::candidates`.

### D211 — Screen a long run with a window of its chronicle
Scaling, 2026-10-26; class: mechanical, at lower fidelity under D206. At 10,000 people the chronicle is the memory:
4,000 people at day 20 held 3.6 million events, about 0.9 GB of a 2.4 GB peak, growing a million events a day, which is
about 90 GB for 760 days, and 78 percent of events are named by nothing in the world's state. `batch --screen
--chronicle-window DAYS` (`DAYS` at least 8, the week the guilds' reckoning reads back) retires events older than
`DAYS` to twice `DAYS` days, every `DAYS` days: those of a kind that happens more than once in forty days for each
person are counted by kind and dropped, unless the world's state still names them (found by walking the world for the
`EventId`s it holds), and every other kind is kept. A retired id is not read as another: indexing it panics. Such a run
cannot be saved, replayed or told: the snapshot refuses, the story pass is skipped, and its metrics are the short set of
`measure_retired`. Two readers that asked the whole history for what state already held were changed to ask the state
(`violence`: the event a belief was learned in is `learned_event`). A 500-person, five-floor, 60-day seed with a window of
8 days makes the same decisions, clears and deaths (decision count 345,497, floors cleared on days 8, 19, 28, 36 and 49,
52 deaths, every `events.*` count) and peaks at 0.42 GiB against 0.81. Determinism seeds' hashes are unchanged. *Reversed
by* omitting the flag, which is the default.

### D212 — Keep a week of the halls' services apart, and let a window be two days
Scaling, 2026-10-26; class: mechanical. D211's window could not be shorter than 8 days because the guilds' weekly reckoning
scanned the last week of the chronicle for what the halls served. The world now keeps those events (rests, reading, making,
mending, treating, fine meals: place, kind, value, actors) in a log of their own, one week long, noted as they are recorded and
rebuilt from the chronicle on restore, so the reckoning reads that and the chronicle needs hold only a day (the day's reading of
what happened to people). A window may now be 2 days. A kind is retired only if it happens more than once in a hundred days for
each person (it was forty), and never if the simulation searches the whole chronicle for its latest (`fidelity-breached`,
`room-found`, `penance-done`, `attacked-player`, `pushed-on`). A windowed run no longer records the propagation history, which
only analysis reads. Whole-chronicle runs are unchanged: 16 seeds of 500 people over 60 days make the same 8,949 metrics as
before, and the determinism seeds' hashes are the same. With a window of 2 days, 16 seeds of 500 people over 60 days and 8 seeds
of 1,000 people with 10 floors over 120 days make the same 510 and 534 compared metrics as whole-chronicle runs. 4,000 people
over 40 days peak at 1.19 GiB against 2.69 whole and 1.51 with 8 days, in 164 s against 195 s. *Reversed by* reading the
chronicle in `weekly_guild_standing` again and restoring the 8-day minimum.

### D213 — Judge stage B at 90 days
Balance, 2026-10-26; class: pacing, decided for the owner under D206. Five floors take what they take with 500 people:
floors 1 to 4 clear on medians of about days 7, 19, 29 and 39 and floor 5 on about day 56, and D207 judges the ascent's pace
only at 10,000 players. Stage B exists to qualify mechanisms, so it now asks 18 of 20 fresh seeds to clear floor 5 within 90
days instead of 60; the content, the asks and the difficulty are unchanged and the run still ends at the clear. Frozen at
`31f3572b`, fresh seeds 381 to 400 and 401 to 420 cleared floor 5 in 20 of 20 each (latest day 75); the same seeds at 60 days
pass 17 and 12 of 20. A change that only lengthens the horizon proves nothing about pacing, so it is not a lever for later
stages: floor 10 is still asked in 120 days with 1,000 people. *Reversed by* restoring 60 days in [TUNING](TUNING.md).

### D214 — Cut the cost of people away from the front, not the cores
Scaling, 2026-10-26; class: fidelity, decided for the owner under D206. A player-day costs 2.6 ms of CPU over the first 20 days at 10,000 people and 3.6 ms over 60 (10 floors, seed 3), against the 0.45 ms the final acceptance needs for a seed's ascent in under an hour. Decisions on frozen views across cores are at most 2× on half the work, change what a person sees within a minute and widen the determinism surface; with the layers of SCALING step 4a (about a fifth) they still stop at about 2.5×. They are not built. The path that can reach the target is a coarser resolution for people nothing is happening near (the crafting, leisure and waiting majority of 10,000), designed so a person's day is resolved whole when nothing reaches them and woken exactly when something does. It is screened on eight paired seeds against clear days, deaths and careers before it is kept, and it changes run hashes, so it is its own decision when built. *Reversed by* choosing parallel decisions or a lower target. After D214 the cost fell to 2.3 ms a player-day at 10,000 people by removing scans that grew with the run, and a census of every decision over 60 days found those that carry no act and no unread message are half the decisions but 26 percent of the time, so a layer that only skips them reaches 1.35x; the coarse layer must also resolve decisions that act, or decisions must become about 3.4 times cheaper, before it can reach the target.

### D215 — The owner takes the coarse layer and delegates fidelity to scaling
Owner decision, 2026-10-27. The owner confirms D214: people away from the front are resolved coarsely, and decisions that act are inside that layer's scope, not only quiet ones. The observation a controller receives may change shape when that is what makes a view cheap; a change to it still changes `PROTOCOL_VERSION` and the SDK's types only to keep the build passing. Scaling is the owner's first concern, so choices of this kind (a coarser rule, a view built differently, a balance shift within the seed spread) are made by whoever works the campaign, recorded as their own decisions and screened as D206 requires, without waiting for the owner. *Reversed by* an owner decision to take fidelity choices back.

### D216 — A theft is seen by a company drawn from the crowd, and luck by the lucky one's company
Scaling, 2026-10-27; class: fidelity, under D215. A theft asked every person present whether they noticed it, each
with their own notice and perception stats, and a stroke of luck taught everyone present: both cost the crowd, and at
10,000 people they were 4.9 and 2.7 percent of a 30-day profile, rising with the population. A theft is now seen by at
most 32 eyes, drawn by a keyed shuffle from everyone settled where it happens, the thief's odds against each scaled by
that sample as they were by the whole crowd; luck is seen by the company the lucky person attends to, as a local deed
is. The expected witnesses of a theft are unchanged (0.124 a theft over a 500-person seed under both rules), but the
old draw added the thief's karma lean as a share of the whole range, so in a crowd of hundreds a thief of ill repute
was seen by several percent of everyone: the old rule drew 63 witnesses where its odds expected 28. On eight paired
500-person seeds over 90 days, clear days, deaths and career changes stay within the seed spread; thieves are caught
less (median 78 to 50 caught-stealing events) and accused less (37 to 22), the share the crowd's size had added.
At 10,000 people (10 floors, 60 days, seed 3) that share was most of crime: the old rule recorded 143,632
caught-stealing events for 20,496 thefts, seven witnesses a theft, against 3,788 for 17,055; 1,048 marks against 231;
and 1,328 deaths against 991, so a quarter of the deaths in a 10,000-person run came from the crowd's size, not from
anything a 500-person stage tunes. The run takes 983 s of CPU against 1,083 and peaks at 2.95 GB against 4.48.
*Reversed by* asking the whole crowd again.

### D217 — The coarse layer settles a town's day together, not one person's
Scaling, 2026-10-27; class: fidelity, under D215. Three shapes were weighed against the target (1.64 ms a player-day
to 0.45, about 3.6x). Long turns, a person committing a day of episodes that the world still resolves one by one,
save only the decision side: at 1,000 people view, review, offers and decision are about half the time and apply,
events and fights the rest, so they stop near 2x. Cheaper exact decisions are worth about 2.5 percent a cut. Only a
day settled whole, with no per-episode resolvers, can reach the target. Whom it can settle was measured on the
decisions of seed 3 (2,000 people over 10 floors for 30 days; 500 over 5 for 60): those behind the front are 73 and 64
percent of decision time, those also in no party or raid 52 and 45, but those also holding no accepted or active
commitment only 26 and 3, since meals and party invitations are everywhere. A person settled alone when nothing
reaches them is therefore too few to pay, and at 500 people too few for a screen to see. The coarse layer settles
the people of one town behind the front together for a day: their work, food and rest by rates measured from full
runs, and the meals, parties and promises among them by rule, with the deeds and ties those leave. Anyone at full
detail who reaches one of them, a floor at or above the front, a party or raid, or a Clear Boss goal brings that
person back to full detail. External controllers are never settled coarsely. It is screened on eight paired seeds
before it is kept and changes run hashes. Its first form is kept: one person at a time, given a full decision every
`settle-full-every` minutes (480) and otherwise passed by a wait credited with their career's measured day, or a
night's rest (`crates/sim/src/settling.rs`). It holds the screen and saves a third at 10,000 people (1.21 to 0.83
ms a player-day, seed 3, 20 days); at 720 minutes floors 2 and 4 cleared later beyond the spread. Then the
front floor too, for careers authored `at-the-front` (all but hunter, scout, broker and frontliner): at 10,000
people 0.83 to 0.68 ms a player-day, since the front floor holds most of the population for a month; sixteen
paired 500-person seeds hold deaths, clear days and careers. Its second form, in the accelerated profile alone (2026-12-22): a floor behind the front lives one day in four in
full, together, and is settled for the others, with company and mail no longer keeping anyone back, while wounds,
promises falling due, a way up, raids and boss goals still do. It halves a grown world's time and shifts levels,
money and promises, so production does not take it ([PERF](PERF.md#town-days-2026-12-22)). Its third form (2026-12-22) keeps, by rule, a promise that asks only for being there, with the ordinary act and its ties when both are
([PERF](PERF.md#promises-kept-by-rule-2026-12-22)): 0.46 of the reference over the checkpoint library. *Reversed by* a census showing a smaller unit pays, or by the
screen.

### D218 — Put the battle expansion ahead of the speed work
Owner decision, 2026-10-30. The owner makes the battle expansion (campaign) the first
priority: ranged combat and ammunition, dual roles, a richness audit of every move, and variants and dungeon mechanics.
The speed work of D206 is paused, not dropped: its figures (a 500-person, five-floor, 60-day seed screens in about
a minute of CPU under 1 GiB; a player-day costs about 1.6 ms at 10,000 people) become budgets each slice is measured
against and may not exceed beyond the spread between seeds. The freeze of `game/`, `packages/sdk/` and the history
page stands. The owner took the campaign's recommendations on its open questions: missile weapons reach the far band;
a miss in the slam family costs the user damage on the striking part and a short off-balance window; fletching is
not a new skill; variants begin on floor 2 with Alpha and Chief only; a surviving variant is not yet the same
individual next time. *Reversed by* an owner decision to resume the speed work first.

### D219 — A raid call is made from the town where it musters

Coordination, 2026-10-31; class: mechanical fix. D199 posts a call at its meeting place, but a caller could
announce from another floor and advertise a meeting they could not attend. The agent and the world now require
the caller to stand in the muster town; external controllers receive the same `NotAllowedHere` refusal, so the
rule is shared. Stage B seeds 449 to 468 stayed at 20 of 20 clears, latest day 59 and deaths 46 to 81 against
the board-fix gate's day 67 and 48 to 82. Stage C seeds 441 to 448: seeds 446 to 448 cleared floor 9 by days
97 to 105 against none before, calls fell from 441 to 966 a seed to 227 to 292, and deaths held at 474 to 512.
The stage C tuple change was tested and is not enough to clear: 1,000 people over 150 days, and 1,500 people
over 120 or 150 days, still stopped before floor 10, though 1,500 people put 20 to 26 people on the floor.
*Reversed by* a paired screen showing the rule costs more musters than it saves.

### D220 — Stage C asks 1,500 people and judges floor 10 on that front

Balance, 2026-10-31; class: stage definition. Stage C asked floor 10 in 120 days with 1,000 people. That
population cannot field the level-11 front floor 10 asks for: on fresh seeds 441 to 448 it cleared floor 9 in
none and floor 8 in five, and after [D219](#d219--a-raid-call-is-made-from-the-town-where-it-musters) three
seeds cleared floor 9 by days 97 to 105 without reaching floor 10. At 1,500 people over 120 days, seeds 446 to
448 put 20 to 26 people on floor 10. That is the smallest tested population that reaches the floor, so Stage C
is 1,500 people, ten floors and 120 days, and the floor-10 boss and its asks are unchanged. It passes as Stage
B does: at least 18 of 20 fresh seeds clear floor 10 in 120 days with a viable surviving front. The next
reading is the floor-10 chain — calls, signups, muster, room, attempt and the boss result — on a saved
1,500-person seed. No difficulty change is made until that reading shows attempts happening and losing.
*Reversed by* an owner decision to judge floor 10 at a smaller population, or a floor-10 reading that shows
the wall is something other than the boss.

### D221 — Remember every boss that has fallen

Knowledge, 2026-10-31; class: mechanical fix. [D220](#d220--stage-c-asks-1500-people-and-judges-floor-10-on-that-front)
put Stage C at 1,500 people, and the saved seed 446 reached floor 10 on day 107 with 23 people there, 20 at
its ask and 19 knowing the way, and made no call on it: `boss-desired` for White-Coil General was never
evaluated and the floor stood for 13 days. The `boss-fallen` fact held 16 beliefs a person, one fewer than
the 17 bosses ten floors put down, so a fall was always evicted, no one could hold every fall, and
the standing-boss planner settled on a fallen boss; the world refused 1,503 calls on the seed as `boss-fallen`.
The cap is now 256, enough for every boss ten floors and a hundred floors put down. Seed 446 cleared floor
10 on day 118 with 20 boss attempts and 19 boss clears against 18 and 17. On fresh seeds 454 to 461 the
paired screen cleared floor 10 in 1 of 8 against 0 of 8 (seed 456, day 103), called the floor's field boss in
5 of 8 against 0, and mustered and attempted it in 4. The 20-seed gate on fresh seeds 462 to 481 cleared
floor 10 in 1 of 20 (Wilson 95 percent 1 to 24 percent) and floor 9 in 15. Stage B on fresh seeds 491 to
498 was unchanged (8 of 8, the same clear days and deaths). Calls now reach the floor; what remains is the
muster of three level-11 clear-boss signers and the walk through the labyrinth inside the days floor 9
leaves. *Reversed by* a paired screen showing the wider memory costs more than it pays, or a cap that binds
again when a stage adds more bosses than it holds.

### D222 — A raid call stays local to the place it is posted

Balance, 2026-10-31; class: rejected lever. [D220](#d220--stage-c-asks-1500-people-and-judges-floor-10-on-that-front)
left floor 10 short of its muster, so the next lever tested was knowledge: when a call was announced, every
living person in a safe place on the boss's floor learned its meeting and place at confidence 1000 as
`Observed`. On paired fresh seeds 490 to 509 it changed nothing: floor 10 cleared in 0 of 20 against 1,
floor 9 in 11 against 14, deaths 689 against 678 (difference 3, interval −11 to 16). The eight-seed screen
that first showed a clear (seed 488, day 113) was noise. The funnel on those seeds says why: on seed 490
`boss-signup-candidate` passes 2,353 of 210,881 evaluations and `boss-signup` 22 of 26, so people who know
the call do sign; the shortfall is attendance — 24 to 42 calls a seed with about one signer each, and on
seed 504 `boss-muster` fails `too-few-signed` in 30 of 36. A floor holding 12 to 18 people at the end of a
run cannot muster three present signers however the call is heard. The broadcast is reverted; a call is
known where it is posted and through telling. *Reversed by* a paired screen in which wider knowledge raises
musters instead of splitting them.
### D223 — The Tolbana MVP is a server-backed 2D JRPG
Product direction, 2026-10-31; class: frontend supersession. The scripted browser prototype in `game/`
is retired as a product direction. It plays captured data, invents no world and cannot prove a living
realm. The active graphical client is a new `client/` application: Phaser 3.90 with TypeScript and Vite,
rendering actor-scoped scene projections and submitting commands to the existing gateway, writer,
`GameSession` and `World`. Phaser supplies the tilemap, camera, input and pixel-art rendering this one
town needs under MIT; PixiJS would need a separate navigation, camera and input layer, and Phaser 4 is a
new major the MVP does not need. The browser owns presentation only: no gameplay, no local AI, no
combat, no purchases, no canonical position. The server owns location, local tile position, motion,
activity and every consequential result. The old `game/` files, its generators and [BROWSER-PROTOTYPE]
(BROWSER-PROTOTYPE.md) stay in the tree as history and are removed at M8; no new feature or visual work
goes into them. The `packages/sdk/` and history-page freeze in D206 stands except that the SDK's generated protocol
types are regenerated when Rust scene or movement types change; the history page itself stays frozen.
D206's speed priority and D218's battle priority stand: the MVP lane changes no balance rule and no
default content, only the dedicated `mvp/tolbana.kdl` overlay and new scene/movement contracts. Reason:
a persistent shared world needs a client that shows the actual world, and the campaign needs one vertical
Tolbana slice before wilderness or dungeon presentation. *Reversed by* an owner decision to return to a
captured or non-graphical client as the product direction.

### D224 — Park the MVP and pause Stage C

Sequencing, 2026-11-01; class: priority. The Tolbana MVP is complete and playable
([TOLBANA-MVP](https://github.com/joshuarli/aincrad2/blob/5d808356/docs/SCENES.md), [TOLBANA-MVP-RESULTS](https://github.com/joshuarli/aincrad2/blob/5d808356/docs/TOLBANA-MVP-RESULTS.md)) and stays the product
direction of [D223](#d223--the-tolbana-mvp-is-a-server-backed-2d-jrpg); no further MVP slice is taken
now, so wilderness, dungeon and battle presentation wait and the realm runs on demand. Stage C is
paused rather than tuned again: its paired 20-seed gate on fresh seeds 490 to 509 cleared floor 10 in 0
of 20 against the 18 the stage asks, and the wall is structural — 12 to 18 people stand on floor 10 at
the end of a run and none of the level-11 ones is free, so musters fail on attendance however the call
is heard ([D222](#d222--a-raid-call-stays-local-to-the-place-it-is-posted)). The active work is
[D206](#d206--make-the-simulation-fast-and-freeze-the-clients): the per-player-day cost toward 0.45 ms
and the climb to 10,000 people over 100 floors. Reason: the MVP proved the world is playable, and every
remaining product milestone is gated on runs that are still too expensive to screen at the target scale.
*Reversed by* an owner call on a Stage C lever (climb speed, floor asks or a stage definition), or by a
decision to take the next MVP slice before the speed work.

### D225 — Divide each minute by company behind a barrier

Owner decision, 2026-11-01; class: fidelity. This reverses
[D214](#d214--cut-the-cost-of-people-away-from-the-front-not-the-cores)'s rejection of parallel
decisions, for a new barrier run mode only; the serial run stays the exact reference. Within a
minute each company (a formed party or raid, otherwise one person) decides and applies against the
minute-start state, and every effect on anyone outside it waits for the minute boundary, so the
result does not depend on which worker ran whom and the hash is the same on any worker count. Places
are shared: their finite resources are claimed and settled at the boundary in keyed order. D214's 2×
bound held for decisions alone; the barrier also parallelises apply and episode ends. Measured on a
serial seed-69 run, 10,000 people, 100 floors, 20 days, timing each company's work by minute
(`worldlab barrier-plan`): company work is 93.0 percent of the simulation, and packed each minute
onto workers the predicted speedup is 4.82× on 8 workers and 6.25× on 18, before the merge's own
cost. A place partition stops near 1.6× because one field carries about a third of the work. Inside a
company, 32 percent of recorded events name someone outside it and become a minute late. The plan
and its gates are [CAMPAIGN-STREAMING-WORLD](SCALING.md). *Reversed by* the
campaign's behaviour screen failing, or an owner decision to keep effects between people immediate.

### D226 — Close the streaming-world campaign on the serial path

Owner decision, 2026-11-03; class: scope. The streamed history is accepted. The campaign's
memory budget is 32 GiB for the simulation and render peaks together, which supersedes the
roadmap's 8 GiB for runs of this size; the 80 percent host rule still applies. The serial
10,000-person, 100-floor, 90-day run fits it: `world --no-history` took 1,296.3 s at a 4.24 GiB
peak and `history` 331.5 s at 23.80 GiB, 28.0 GiB together, for a 28.8 MB page holding floors
1-9. A rerun repeats final hash `c3737c39ec76a201`. The 10-minute target is missed by 2.2×.
The barrier run mode of [D225](#d225--divide-each-minute-by-company-behind-a-barrier) is parked
by its own reversal condition, because its behaviour screen failed. On 8 paired seeds (2,000
people, 10 floors, 20 days), kept commitments fall about 70 percent: cross-company proposals
mostly never land. Deaths and floor clears fall with them. It also misses its speed gate. Four
workers match the serial run (24.5 s against 24.0 s on 2k/10/20) because the serial merge and
delivery alone cost more than half a serial run. The mode stayed in the code, off by default, until the single-player scope
removed it on 2026-12-20. *Reversed by* a design that lands
proposals between companies and merges in parallel, screened again against both gates.

### D227 — Trade memory for simulation speed

Owner decision, 2026-11-03; class: scope. The serial simulation must get faster, and memory may be spent
to buy it. A run sizes what it keeps for speed from the host: one run's simulation may peak at up to
three quarters of the host's physical memory (36 GiB on this 48 GiB host), where it was 8 GiB
([ROADMAP](roadmap.md#final-acceptance-10000-players-100-floors)). Caches and indexes read that bound
when the run starts and stay inside it. What they hold never changes what the run does, so the final hash
is the same on any host. The simulation and its render are separate processes, so each has the bound
alone. This supersedes the summed 32 GiB of
[D226](#d226--close-the-streaming-world-campaign-on-the-serial-path). The 80 percent host rule still
counts everything else running, and the 500-person balance loop keeps its 1 GiB a worker so screens still
run many seeds at once. A memory-for-speed change must leave the final hash unchanged and be timed
against the build before it. Pace and balance work are deferred until the simulation is many times faster. *Reversed by* an
owner decision, or by a screen that needs more seeds at once than the larger peak allows.


### D228 — Tune the world at 10,000 people now

Owner decision, 2026-11-03; class: priority. Balance work resumes ahead of further speed work, and the
pace of [D207](#d207--clear-aincrad-at-canons-pace) is tuned at the population it is judged at. A
10,000-person world over 100 floors simulates about 11 s a day on one core under 4 GiB (seed 69, 189
days in 2,080 s), so two years is about two hours, and over ten built floors about 7 s a day with the same
floor days (seed 69 floors 1 to 9 fell on days 9, 18, 27, 37, 48, 56, 64, 82 and 106 against 9, 19, 28,
38, 51, 58, 78, 86 and 114 over a hundred). A finished long run of an untuned world measures a world about
to change, and the remaining speed lever (D217's town-day settlement) changes behaviour, so it waits for a
tuned world. The screen is eight seeds of 10,000 people over ten floors for 60 days, all at once: 8.8
minutes and a 27 GiB peak, where a seed's end-of-run metrics add about 2 GiB to its 3 GiB of simulation;
a 120-day screen at four seeds confirms the later floors. Stage C's 1,500-person front was too small to
gather at floor 10 ([D224](#d224--park-the-mvp-and-pause-stage-c)); at 10,000 people the front is not.
This reverses D224's pause and D227's deferral of pace; D227's memory bound stands. *Reversed by* an owner
decision, or by a tuned world whose screens no longer fit the host.

### D229 — A raid call carries the caller's way to the boss room

Balance, 2026-11-03; class: knowledge. At 10,000 people a floor's room was found within about two days
of the floor opening, yet on floor 3 of seed 601 only 2, 13 and 74 people held a way to it on days 20,
22 and 24, and calls failed for want of a second signer: hearers who held the clear-boss goal chose to
scout the room themselves (about 4,200 against 2,500 for joining). A call told the meeting, the room's
existence and the ways into the meeting place, but not the way on to the room. It now also tells the
caller's shortest held route from where they stand to the room. On seeds 601 to 608 (10,000 people,
ten floors, 60 days) the median fall days of floors 1 to 6 move from 8, 18.5, 25.5, 37, 47 and 53.5 to
6, 13.5, 20.5, 29, 40 and 46, every seed faster on floor 6 (by 3 to 10 days), floor 7 falls in 7 of
8, and deaths by day 60 go from a median of 934 to 1,128. Rejected beside it: letting a joinable call
silence scouting (every floor slower, floor 6 in 1 of 8), and letting a caller value any fitting
recruit (no change). *Reversed by* a paired screen in which the call's route makes the climb slower or
deadlier per floor.

### D230 — A place in a raid is kept as firmly as the wish for its boss to fall

Balance, 2026-11-04; class: coordination. After D229 floor 5's calls mustered (24 by day 38 on seed 601)
but no company reached the room: of eleven signers to one call three mustered, and the rest had left on
errands worth more than the promise. A sign-up was kept at the strength of any promise (about 1,700 to
2,600) while the boss-defeat goal it serves weighs 1,800 and its rival plans 3,800 to 4,200. Keeping a
raid sign-up now also counts the priority of the person's boss-defeat goal. On seeds 601 to 608 (10,000
people, ten floors, 60 days), paired against D229, the median fall day moves by −2, −3, −5, −6 and −5
days on floors 3 to 7, floor 7 falls in 8 of 8 (by day 50 to 58), and deaths by day 60 go from a median of
1,111 to 1,236. *Reversed by* a paired screen in which raids are kept less or the climb is deadlier per
floor.

### D231 — A kill pays by its creature's level as a level costs

Balance, 2026-11-04; class: pacing. A kill paid a flat `encounter-xp` (times the level-difference share and
the party factor) while each level cost `xp-growth` more than the last, so equal-level fights per level
grew from 5 at level 1 to about 71 at level 20 and about a million at level 88, where the ladder
([LADDER](LADDER.md)) puts floor 75. A kill now pays its creature's level cost over the first level's,
`encounter-xp × xp_to_next(level) / xp-first-level`, so a level takes the same number of equal-level
fights at any height and level-one kills pay as before. On seeds 601 to 608 (10,000 people, ten floors,
60 days), paired against D230, floors 1 to 6 move by 0 to +1 day, floor 7 by −2, floor 8 falls in 1 of 8
against 0, and deaths by day 60 fall from a median of 1,236 to 1,144. The ten-floor screen barely
exercises it (living levels stay under 10); its purpose is the hundred-floor ladder. *Reversed by* a
paired screen at 25 floors or more in which the climb is slower or deadlier per floor than under flat XP.

### D232 — A kill below one's level still teaches something

Balance, 2026-11-04; class: pacing. With D231 in place, two thirds of seed 601's fights (about 49,500 of
74,000 by day 60) were against a creature one or more levels beneath the fighter, and such a kill paid no
experience (`xp-danger -1 0`), so the safe hunting that most people do never brought them to the next
boss's level ask. A kill one level beneath now pays half and two levels beneath a fifth; three or more
still pay nothing. On seeds 601 to 608 (10,000 people, ten floors, 60 days), paired against D231, every
floor falls sooner (−1 to −4 days, floor 7 by −4), floor 8 falls in 2 of 8 against 1, the highest living
level at day 60 goes from 9 to 11, and deaths fall from a median of 1,144 to 1,055. *Reversed by* a paired
screen in which safe farming beneath one's level crowds out the front.

### D233 — A scout for a boss looks on its floor

Balance, 2026-11-04; class: knowledge. `scout-boss-room` travelled to the generic frontier, the nearest known
place with something left to learn, which for most of the front was ground on the floors below. On floor 7
of seed 601 (D232), 510 decisions over days 41 to 43 chose to scout the way to the boss and none of them
reached the Wyrm Labyrinth; 150 people stood at the level ask and none held a way to the room until day 45.
The method now travels to a new selector, `boss-frontier`: the same choice of ground still to learn, among
places on the floor of the boss the person means to see fall. With none, the method does not bind and
another plan is chosen. On seeds 601 to 608 (10,000 people, ten floors, 60 days), paired against D232,
floors 6 and 7 fall 3 days sooner, floor 8 falls in 8 of 8 against 2 (median day 53.5), and deaths by
day 60 go from a median of 1,055 to 1,090. *Reversed by* a paired screen in which scouts confined to the
boss's floor find its room later.

### D234 — A raid gives six hours' notice

Balance, 2026-11-04; class: pacing. Calls failed for days before one mustered; `raid-notice-minutes` is
halved from 720 to 360, so a call gathers six hours after it is made and not twelve. On seeds 601 to 608
(10,000 people, ten floors, 60 days), paired against D233, every floor falls 1 to 2 days sooner, floor 9
falls in 1 of 8 against 0, and deaths by day 60 go from a median of 1,090 to 1,113. Changes run hashes.
*Reversed by* a paired screen in which shorter notice lowers attendance enough to slow the climb.

### D235 — Unknown ground is judged from what is held of its floor

Balance, 2026-11-04; class: knowledge. An unknown wild place was judged from the mildest wild danger the
person held anywhere, so a level-2 broker holding floor 1 weighed a floor-4 chapel as a floor-1 field,
took the gates up and died to its creatures. On seed 601 (D234) to day 42, 630 people died: 167 exploring
the frontier and 177 to the fight an alarm wire brought, most of them people well below the floor they
had walked into. The baseline is now the mildest danger held of the highest floor up to the place's own
that the person holds any of, a level more for each floor past the one above that: the next floor up is
taken to be like the mildest ground known, and further floors a level harder each. A stricter first form,
the worst held danger beneath the floor, cut deaths to a median of 488 and delayed floor 8 by 5 days.
On seeds 601 to 608 (10,000 people, ten floors, 60 days), screened together with D236 and paired against
D234, deaths by day 60 go from a median of 1,113 to 419 and every floor from 2 falls later, by 2 days
at floor 2, 4 at floor 4 and 5 at floor 8 (days 56 to 59 against 47 to 54): the front had found its boss
rooms by walking into labyrinths it had no reason to think safe, and now waits for company or levels.
*Reversed by* a paired screen in which another baseline keeps the deaths and the old pace.

### D236 — An unprovoked attack is the day's one crime

Balance, 2026-11-04; class: violence. An evil person short of col attacked any weaker person in the wild,
as often as one was in sight; a theft is once a day and an attack was not. On seed 601 (D234), one killer
of level 4, robbed in turn and so never out of want, killed 46 people on the floor-1 fields in twelve
days, 12 of them on one day, and 178 of the 630 deaths to day 42 were killings. An attack for an evil
nature now counts as the attacker's crime for the day, and natively an evil person attacks only when they
have not yet tried one that day; defence, a bounty and vengeance are unchanged. Screened with D235 on
seeds 601 to 608, killings by day 60 go from a median of 81 to 53 against D235's stricter form alone.
*Reversed by* a paired screen in which killers held to one a day turn to something that kills more.

### D237 — A scout for a boss goes into its labyrinth first

Balance, 2026-11-04; class: knowledge. With D235, front scouts no longer walked into labyrinths they had
no reason to think safe, and the way to each boss was found late: on seed 603 the floor-3 room stayed
unknown to everyone until day 18, four days after the floor opened, while a scout for its boss explored a
grove, a road and a spider cave of the floor nearest first. `boss-frontier` now takes the floor's
labyrinth ground before its other ground, and `gather-boss-scouts` travels to it as `scout-boss-room`
does, not to the general frontier. On seeds 601 to 608 (10,000 people, ten floors, 60 days), paired
against D236, floors 2 and 4 to 8 fall 2 days sooner (floor 8 on days 51 to 58) and deaths by day 60 go
from a median of 419 to 434. *Reversed by* a paired screen in which scouts sent to the labyrinth first
find the boss rooms later.

### D238 — A place is as dangerous as the worst it commonly sends

Balance, 2026-11-04; class: knowledge. A place's `zone-danger` was the mean level of what lives there, packs
not counted, so Bridge Grove, the floor-8 hub every way out of Frieven crosses, read as an ordinary level-8
field while a third of its meetings are packs of three or four giant Branch Apes; the Branch Ape caused 1,221
of the 3,470 deaths on eight seeds by day 60. The truth is now the danger of the worst meetings that make up a
tenth of a place's table, each reckoned as a fight reckons it, the monster's level plus one for a pack beyond
`encounter-group-danger-after` up to `encounter-group-danger-cap`. Fights are unchanged: people now hold a place
to be as hard as the fights it sends. On seeds 601 to 608 (10,000 people, ten floors, 60 days), paired against
D237, deaths by day 60 go from a median of 434 to 213, Branch Ape deaths from 1,221 to 343 and Bridge Grove's
from 120 to 146 a seed to 13 to 56; floors fall later, floors 2 to 7 on days 17, 24, 30, 37.5, 45 and 56
against 13, 18.5, 25.5, 33.5, 38.5 and 48.5, and floor 8 does not fall by day 60. That is about 30 deaths a
floor, under the 40 the ascent allows, at a pace behind canon's. *Reversed by* a paired screen in which another
reading of a place's danger keeps the deaths at a pace nearer canon's.

### D239 — A leader keeps their company's time

Balance, 2026-11-04; class: social. Only one fight in eight was fought in company, though a pair dies at a fifth
of the rate of someone alone. A party was left as soon as its leader turned to their own day: on seed 603 over
six days, of 12,590 followers who left because their own plan outweighed staying, the leader was making
something at a station in 3,409 cases, waiting, resting, relaxing or at the tavern in about 3,800, and hunting in
821. Someone who leads a company now takes from daily life only the timed things a company waits for, a meal
cooked at a kitchen or a campfire and wounds seen to, with everything in passing as before; making, leisure,
evenings out, stalls and the rest wait until they lead nobody. On seeds 601 to 608 (10,000 people, ten floors,
60 days), paired against D238, the share of fights fought in company goes from 119 to 233 per mille, floors fall
within a day of D238 (floor 7 on one fewer seed by day 60), and deaths by day 60 go from a median of 213 to
246, the rise in killings (349 to 407 over the eight seeds) and boss fights (73 to 93) while deaths in fights with
creatures stay at about 1,330. *Reversed by* a paired screen in which leaders kept to their company climb slower
or lose more.

### D240 — A company counts for those in it as a pack counts against them

Balance, 2026-11-04; class: knowledge. A fight reckons a pack beyond two as a level stronger, and a person in
company dies far less often than one alone at the same gap (0.4 against 3 deaths a thousand fights at their own
level, D239), but a person weighed ground as if alone wherever they stood; a labyrinth only took off the
caution of being there alone. Risk now takes a level off for a company beyond `encounter-group-danger-after`,
the person included, up to `encounter-group-danger-cap`, counting the companions actually seen alongside, as
the labyrinth's caution does. On seeds 601 to 608 (10,000 people, ten floors, 60 days), paired against D239,
floors 3 to 7 fall 2 to 5 days sooner (floor 7 on day 52.5 against 57.5), floor 8 falls on 3 of 8 seeds against
none, and deaths by day 60 go from a median of 246 to 283, about 38 a floor against 35. *Reversed by* a paired
screen in which companies that trust their numbers lose more than they gain.

### D241 — Whether to slip past weighs the pack and the company

Balance, 2026-11-04; class: violence. A group that sees creatures first may slip past them, and
`avoid-stronger` declined a creature whose level was above the leader's; four giant apes of level 8 were not
stronger than a person of level 8, and Bridge Grove's apes killed 666 people on eight seeds by day 60 (D240).
The meeting is now judged as the fight reckons it, the pack counted as D238 counts it in a place's danger and the
company as D240 counts it in a person's risk. On seeds 601 to 608 (10,000 people, ten floors, 60 days), paired
against D240, deaths by day 60 go from a median of 283 to 253 and Bridge Grove's from 666 to 445, meetings
slipped past from 3,108 to 3,740, floors 1 to 6 fall within a day and floor 7 one to two days later (day 54.5
against 52.5), and floor 8 falls on 1 of 8 seeds by day 60 against 3. *Reversed by* a paired screen in which
slipping past packs costs more days than it saves lives.

### D242 — An invitation to hunt together serves the wish to rise a level

Balance, 2026-11-05; class: social. A party invitation was worth only the recipient's sociability, so three in
five were refused (19,069 of 31,997 over four days of seed 603, D241) by people whose own plan was to hunt
alone, though company dies at an eighth of the rate alone does and with D240 trains on harder ground. An
invitation to hunt together is now worth the recipient's sociability plus half the priority of their wish to rise
a level. On seeds 601 to 608 (10,000 people, ten floors, 60 days), paired against D241, floors 3 to 7 fall up to
2 days sooner (floor 7 on day 51.5 against 54.5), floor 8 falls on 5 of 8 seeds by day 60 against 1, the share
of fights fought in company goes from 238 to 244 per mille, killings from 386 to 334, and deaths by day 60 hold
at a median of 251 against 253. *Reversed by* a paired screen in which parties joined to train cost more lives
or days than they save.

### D243 — Bed rest mends twice as fast

Balance, 2026-11-05; class: pacing. With D241 a floor's wait was mostly front-liners kept to bed by mending wounds
of severity 2, and each hour of bed rest took three hours off a wound (`convalesce mending=180`), so a gash of six
days benched someone for a day and a half and a sprain from a pit for nearly two. Battles stay as hard: letting the
wounded fight (deaths 434 to 1,213) or making a sprain a light wound (253 to 707) was rejected. Bed rest now takes
six hours off for each hour (`mending=360`); a wound keeps its person to bed as before, for half as long. On seeds
601 to 608 (10,000 people, ten floors, 60 days), paired against D242, floors 2 to 6 fall on days 12.5, 17, 22, 28
and 35 against 15, 21, 27.5, 35.5 and 41.5, floor 8 falls on all eight seeds by day 60 (day 48 against 59.5) and
floor 9 on seven; deaths by day 60 go from a median of 251 to 391, about 43 a floor cleared against 33, close to
the 40 the ascent allows. *Reversed by* a paired screen in which slower mending gives the D207 pace with fewer dead.

### D244 — An agreed duel settles the quarrel behind it

Balance, 2026-11-05; class: violence. A vain person challenges a disliked equal to a public duel whenever no duel
of theirs is pending, and nothing about the duel changed the dislike, so the same pair fought about 5,000 duels in
60 days, 80 a day. Each kept the duel as a promise and each win was worth a share of the loser's name, so one
person's count of duels won reached 42,929,718 and a holder's name weight overflowed (seeds 601 to 604, 120 days,
D243). Fighting out an agreed duel now applies `duel-fought` to both (affinity 300, respect 150): whoever has
fought it out with someone thinks better of them, and a challenge needs dislike. *Reversed by* a world in which
rivals who have dueled should keep dueling.

### D245 — Bridge Grove's apes come one to three at a time

Balance, 2026-11-05; class: content. Bridge Grove is the hub every way out of Frieven crosses, and its Branch Apes
came two to four at a time, giants of the floor's own level; with D244 floor 8 killed 925 on eight seeds by day 60,
703 of them on Bridge Grove, two to four times any other floor. Its packs are now one to three at the same weights,
so whoever must cross the hub meets apes a party can take; Canopy Road keeps the packs of two to four. A wider form
that also shrank Canopy Road and the Quarry Golem was mixed. On seeds 601 to 608 (10,000 people, ten floors,
60 days), paired against D244, deaths by day 60 go from a median of 370 to 327, Bridge Grove's from 703 to 369 and
floor 8's from 925 to 604, every floor falls on the same day, and floor 10 falls on 1 of 8 seeds against none.
*Reversed by* a floor 8 that is hard where it should be and not where everyone must pass.

### D246 — Tune up to a hundred floors in steps

Owner decision, 2026-11-05. Balancing ten floors and then running a hundred at once hides what only shows at
scale: twenty floors showed a steady 18 deaths a day from the people behind the front, and runs past day 100 found
two overflows. The world is tuned at 10, 20, 35, 50, 75 and 100 floors in turn, each step's gate met before the
next (ROADMAP, "Now: tune at 10,000 people"), with the ten-floor screen rerun for each change. Tuning ends when a
single seed of 10,000 people over a hundred floors clears the last on day 760 ± 30 with about 4,000 dead (D207), or
when what remains is an owner decision: D207's pace, the death budget, or easier battles. *Reversed by* an owner
decision.
The per-edit ten-floor screen is superseded by D254, and the stop for routine owner decisions by
D255. The stage sequence remains binding; its days are those of
[D257](#d257--climb-at-canons-pace-and-die-as-canon-did).

### D247 — A clearly better weapon is bought in passing

Balance, 2026-11-05; class: agents. A weapon was bought only as a plan for rising a level or seeing a boss fall, so
explorers and those hunting for col never bought one: of the 255 people who died on seed 601 between days 50 and
66 (D245), 156 carried no weapon but the Recruit's Practice one they started with (attack 20) while the towns sold
swords of 54 to 78 to people holding about 3,900 col each. Like a missing piece of armor, a weapon of the person's
own kind whose attack beats the best they own by `weapon-type-margin` (a quarter) is now bought in passing from the
shop where they stand, within what the purse allows beside living costs and the chosen episode, and taken up as an
owned weapon is. Nobody leading a company or in a raid buys one, since at a muster that purchase left the raid's
next step unpaid and the caller left their own raid, so on one seed floor 2's field boss never fell. Plans to buy
a weapon for exploring or for hunting were tried first and barely changed anything. On seeds 601 to 608 (10,000
people, ten floors, 60 days), paired against D245 with the wake fix, deaths by day 60 go from a median of 346 to
273 and from days 40 to 60 from 1,828 to 1,399, every floor falls up to two days sooner, floor 9 on all eight seeds
against six, and gear spending rises a seventh. *Reversed by* a paired screen in which buying gear in passing
costs the climb more than it saves.

### D248 — A vain person does not call out the same rival again while their last duel is fresh

Balance, 2026-11-05; class: violence. D244's settling of a quarrel scales by how readily the loser warms to anyone,
and at twenty floors a vain challenger who kept losing stayed at a dislike of -18 and called the same rival out
1,672 times by day 106, so one guild's count of duels won reached 42,942,382 and a holder's view of it overflowed
(seeds 601 and 603, 150 days, D247). A vain person now does not challenge someone they have dueled while that duel
is among their agreements and its window ended less than a day ago. Over 150 days at twenty floors the two seeds
fought 18 and 26 duels, the largest fame was about 1.2 million, and nothing overflowed. *Reversed by* rivals who
should duel more often than this allows.

### D249 — Deaths are a floor, not a ceiling

Owner decision, 2026-11-06. Aincrad is meant to be hard: about 4,000 dead by the last floor (D207) is the least the
world should kill, not a figure to tune survival down to, and a world with fewer living people also runs faster. The
tuning gates hold pace; deaths count only against a world that kills fewer than D207's 4,000 pro rata, and no change
is kept because it saves lives. *Reversed by* an owner decision.
[D257](#d257--climb-at-canons-pace-and-die-as-canon-did) gives the deaths a shape in time and keeps this minimum: canon had lost 3,000 to 4,000 by day 732.

### D250 — A front qualifier holds the boss goal through ten failures

Balance, 2026-11-07; class: agents. At twenty floors the few people who met a boss's level ask dropped Clear Boss
after three failed musters or blocked waits and went levelling, so floors 11 to 20 took two to four times D207's
pace. `clear-boss` now abandons after ten failures. On seeds 601, 603, 605 to 608 (10,000 people, 20 floors, 100
days) every seed cleared floors 10 to 15 4.5 to 9.7 days sooner (mean 56.5 to 49.8) and the highest floor rose
from 17.2 to 18.0; twenty failures were no better. *Reversed by* a paired screen in which qualifiers held on a
boss they cannot gather for cost the climb more than they bring.

### D251 — Someone ready for a boss weighs joining a call they can reach

Balance, 2026-11-07; class: agents. On seed 603's floor 16, 4,267 of 7,187 weighings of the boss goal by people at
its ask went to levelling or gear while 34 calls gathered one muster. A person at the boss's level ask now gives
joining a reachable call 600 more (`ready-for-a-call`). Over twelve seeds floors 10 to 15 fall at 47.9 against
50.0 and floors 15 to 20 at 82.3 against 85.0, the highest floor 18.5 against 18.1. *Reversed by* a front that
answers calls without the weight.

### D252 — A kill pays 300 experience

Balance, 2026-11-08; class: progression. Floor 20 asks level 23 and on seed 603 on day 98 two people met it, so
the front waited on levels. `encounter-xp` goes from 250 to 300. Over twelve seeds floors 15 to 20 fall 3.3 days
sooner (79.0 against 82.3), floors 10 to 15 at 46.8 against 47.9, the highest floor 18.6 both, and 1,164 die
against 1,096, which D249 does not count against it. *Reversed by* a pace past D207's on the lower floors.

### D253 — Make one seed faster while tuning continues

Owner decision, 2026-11-08; class: priority. A seed of 10,000 people over twenty floors takes about 31 minutes
for 100 days on one core (about 19 s a day), so every twenty-floor check costs at least half an hour however
many workers run, and the 35-, 50- and 100-floor steps cost more. Speed work inside one seed resumes beside the
tuning rather than after it, partly reversing D228's order: a speedup that keeps every run hash lands on its
measurement; one that changes hashes follows D206 and is recorded as its own decision. *Reversed by* an owner
decision.

### D254 — Run targeted experiments in parallel

Owner steering, 2026-11-12; class: campaign execution. The owner asks for substantially faster progress
and more targeted rapid experiments. Reopen the campaign after its winddown. The present 35-floor
failure is the front stalling around floors 22 to 26, so give independent workers bounded causal
questions at that stage instead of serially completing broad screens for one lever at a time.

One integrator freezes a champion, dispatches isolated hypothesis worktrees, and allocates one shared
CPU/RAM budget. Run exposure checks and two-seed, one- or two-day diagnostics first; extend to ten days
only to observe the next transition. Four paired seeds screen implemented mechanisms that work;
eight screen finalists. Integrate at most two supported mechanisms per round, then confirm the frozen
winner on four reserved disjoint seeds and the relevant earlier-stage regression gates. The queue in
[`experiments/rapid-tuning.json`](https://github.com/joshuarli/aincrad2/blob/5d808356/experiments/rapid-tuning.json) names the first wave; TUNING owns the experimental method and ROADMAP
the current allocation and stage gates. A short probe earns a decision within a 30-to-60-minute wave,
not a new historical paragraph. Two inconclusive probes retire or replace a hypothesis.

Use paired effects and a predeclared useful change, not the raw spread between different seeds. A
late-stage fix must improve its late-stage transition and downstream progress while meeting earlier
regression bounds; it need not make every earlier floor or secondary metric better. Preserve stalls,
missing executions and failed clears in their declared accounting. This supersedes D246's ten-floor
screen on every experimental edit: its progression gates still bind integrated candidates, and the
final 18-of-20 reliability check remains separate from exploratory selection. A confirmed improvement
may become the champion before the active stage is fully solved; only advancing to the next scale
requires its complete stage gate. No game target is waived.

Replace the fixed old-checkpoint changed-hash test with executable/content identity and evidence that
the intended mechanism ran. Restoring an old checkpoint does not install new goals or methods;
`time-from --tuning` replaces only tuning and curves, and `time-from` supplies neither explicit invariant
checks nor mortality metrics. Treat it as a preliminary timing/progression probe until a validated
continuation supplies those checks, or use fresh `batch --screen`. Preserve compatible saved state,
compact plans, candidate patches, metrics, failures and verdicts; reuse a control only when its complete
input identity matches. Do not discard the only reproduction of a rejected result.

D207's pace, D249's mortality minimum, ordinary rules, subjective views, determinism, content validation
and the host resource bounds stand. Artificial state edits locate causes but do not qualify a shipped
mechanism. The rejected global alert/gate combination remains rejected for missing D249. D253's speed
lane remains active beside tuning, prioritizing reduced wall time per informative experiment; no new
generic scheduler is required. Stop only campaign-owned jobs when the shared allocation is exhausted.
*Reversed by* an owner decision; an exhausted experimental wave alone does not end the campaign.

### D255 — Delegate the balance campaign to cloud agents

Owner instruction, 2026-11-20; class: campaign execution. Cloud agents must hillclimb the stated
balance goals unattended, with full autonomy over campaign decisions and direct commits. One
integrator chooses hypotheses, gameplay and implementation changes within the existing contracts,
experiment order, finite resource budgets, independent agent review, rejection, promotion and the
next action. Accepted changes may be committed and pushed directly. The demand-side raid utility
investigation and other evidence-supported mechanisms do not wait for owner scope or review.
This supersedes earlier campaign-specific owner checkpoints, mandatory use of the old host's
closeout tool and the requirement to finish every unrelated P2 before balance work can continue.

D207's curve and day 760 ± 30, D246's staged scale gates, D249's mortality minimum, the fresh
18-of-20 reliability test, ordinary game rules, subjective information and determinism remain the
goals. Agents may change how they reach them, not redefine success. An aggregate score cannot hide
a failed guardrail. Selection evidence never becomes confirmation merely because a worker stops.
Confirm a frozen improvement on disjoint seeds and the relevant earlier-stage regressions before
promoting it; a better champion need not solve the whole active stage. Preserve the previous
accepted reference and long-lived anchor so repeated small changes cannot hide cumulative drift.

D254's targeted diagnostics, 2/4/8-seed screens, four fresh holdouts, earlier-stage checks, D246
stages, final reliability and the required integration tests are standing-authorized when their
prerequisites and declared budgets hold. Full remains an explicit named workload, never a fallback
from a small edit; generic skills' repeated-manual-permission wording does not require another
owner request here. Apply `usr`'s bench-pyramid, test-pyramid and test-audit through the repository's
existing entrypoints: bounded selection, preflight, truthful completion accounting, independent
oracles and targeted fault injection. A global mutation-score campaign is not a balance objective.

An existing absolute performance failure remains red, with its budget and repair obligation intact.
A useful local improvement can land with applicable correctness and paired nonregression against
the accepted baseline; it cannot add a regression or claim full qualification. On a busy shared
host, use valid paired CPU/scaling ratios or deterministic counters for claims they establish;
keep unsupported absolute latency claims pending and continue other work. Size CPU/RAM admission
from the effective host and cgroup allocation, and disk from the selected workload; the 64-GiB Mac's
limits and saved paths are historical evidence, not cloud prerequisites.

Each experiment has a finite timeout and resource reservation. A 60-minute wave ends in a decision
and durable checkpoint, not campaign winddown. Preserve identities, every requested outcome,
rejected mechanisms and the next concrete command before changing the accepted state. Interrupted
or incomplete jobs never promote a candidate; a new invocation resumes validated completed work.
Rejected arms remain rejected, but new evidence may justify a different predeclared mechanism
without asking the owner. Exhaustion, unavailable hardware or one blocked metric parks only the
affected work while useful local work continues. Stop when the goals are met, the owner stops the
campaign, or every remaining useful action needs unavailable access/capacity; record the exact
gap and resumption command. Checkpointing does not itself relaunch a terminated cloud agent.
*Reversed by* a later owner instruction; this decision changes execution authority, not balance targets.

### D256 — Whoever explores keeps a traveller's watch

Balance, 2026-12-23; class: mortality. A fight opens by how a person came to it: hunting adds to their watch, travelling
leaves it, and anything else counts as `Occupied` and takes from it. Exploring had no line of its own, so someone looking
over ground they had never seen was as easily surprised there as a forager. In a 10,000-person world 172 of the 181 people
who died at levels 11 to 13 between days 40 and 60 were exploring, on ground at their level or below, and nobody crossed
that band. Exploring now opens a fight as travelling does. On six fresh worlds (reference, 1,000 people, seeds 711 to 716,
days 40 to 80) 44 floors fall against 29, ahead in all six, 7,601 levels are gained against 6,785 and 698 die against 808;
in the 10,000-person world (seed 3, accelerated, days 60 to 100) six floors fall against two. Floors are about 5.5 days
apart, inside D207's pace. No more people become ready for the next boss than before
([the question](../experiments/front/README.md#6-do-those-behind-the-front-die-because-someone-exploring-is-caught-unready)).
*Reversed by* a pace past D207's, or deaths under D249's minimum.

**Judged again under D257,** 2026-12-24: kept. Its reason is a cause and not a pace, that whoever looks over new ground is on guard. The 5.5 days a floor it was
measured at are near canon's 4.5 between floors 5 and 25, though on floors 12 to 19 and not where canon had them, and the front that falls too fast does so before
day 20, where the change was not measured. Its effect on the opening is still to be read. *Reversed by* an opening that no honest cause slows while it stands.

### D257 — Climb at canon's pace, and die as canon did

Owner decision, 2026-12-24; supersedes D207 and every target drawn from it. Staying true to Sword Art Online comes before clearing the castle in 760 days. The
median natural world of 10,000 people clears floor 1 on day 23 to 35, floor 5 on 48 to 65, floor 25 on 125 to 170, floor 40 on 300 to 390, floor 50 on 390 to 480,
floor 75 on 680 to 780 and floor 100 on 980 to 1,100. Day 0 is 2022-11-06. The bands to floor 75 stand around what the books say
([CANON.md](CANON.md), `experiments/canon/`); the last is a continuation the books never tell. Provisional, and bands for a median: single worlds may
run faster or slower.

The dying has a shape too. Canon loses about 2,000 of 10,000 in the first month and 1,000 to 2,000 in the two years after it: the opening is the worst of it and people learn
to live. Proposed beside the owner's bands: 150 to 250 in 1,000 dead by day 30, and 300 to 450 by day 732. D249 stands as the least a world may kill.

None of it is imposed. No deadline for a floor, no waiting, no difficulty that reads the calendar, no death to meet a quota: what is wrong is mended in what
people know, dare, can do and learn.

**Canon is also a story** (owner, 2026-12-24): it need not fit a smooth curve, and special events with a start and an end, or tweaks, may carry what a general rule should
not be bent to. So one exception to the calendar: an event that belongs to the game world, is written in content with its first and last day, comes from the game system's own
actors ([VISION](VISION.md) 12), and can be seen, told of and answered by the people in it. A tweak that is only a tweak is called one, with its reason, and can be switched off.
Outcomes stay unwritten: no clear on a date, no named death. Worlds are judged with events and without, so that an event never hides a broken rule.

The success asked for is not lowered: 18 of 20 fresh worlds, those that never clear kept in the count.
*Reversed by* an owner decision.

## D258 — An opening that has to be learned

Canon's first floor took a month and killed a fifth of those in it. Here it fell on day 3, and on days 1 to 4 a thousand people fought 2,354 times and won every one. Both came
of the same fault: nothing about the opening had to be learned. Three things now do, and none of them knows a date
([the trials](../experiments/opening/README.md)).

**The way up a labyrinth is found, and finding it is a skill.** Every storey's way on is hidden and asks for a searching skill that rises by floor. How good the best searchers are depends on
the hours they have put in and hardly on how many they are, so the opening lasts as long in a small world as in a large one. A labyrinth somebody has walked without finding its way on
goes on drawing them back; it used to count as learned.

**Practice slows as skill rises, and luck opens nothing that is shut.** An hour's searching was rounded up to a whole point, so the best learned as fast as beginners.
And karma gave everyone a chance in a thousand or so at a way far beyond them, which hundreds of people searching by the hour turn into a certainty within a week.

**Whoever is new to fighting fights like it.** They enter a fight six points of experience short and make them up by using the weapon they hold. Nothing else in the first month needed to be made more
dangerous: the same creatures kill beginners and not those who have fought.

What this trades away: a labyrinth's stair is no longer in plain sight, which BALANCE used to promise, and floor 1 no longer wounds rather than kills.
What each floor above 6 asks is drawn as a curve and has been played in no world. What it costs to run has not been compared with the engine before it.
*Reversed by* a world in which floors fall late because nobody can find the way, while people strong enough to clear them stand waiting.

## D259 — Blood lost in a fight comes back with rest

After day 30 the risk rose as people learned, where canon's fell. The cause was a fault and not a balance. Blood is carried from fight to fight since 2026-10-09, and nothing in the
world ever made it again: no night's sleep, no healer, no month in bed. Whoever fought for a living emptied, so experience killed. By day 150 three in five climbers above
level 25 had under half their blood, and the fatal fights of that time, fought again with all of it, killed 3 in 100 and not 53
([trials](../experiments/opening/README.md#question-9-what-does-the-climb-look-like-when-rest-makes-blood-again)).

**Rest makes blood again,** all of it in four nights, sooner for whoever recovers sooner.

**Losing somebody teaches.** Whoever knows a person who has died no longer goes lightly into a labyrinth alone: it looks two levels worse to them. Nothing forbids it, and the bold still go.

**Knowing how to search is worth more than an hour's luck.** Each point a searcher stands over what a hidden way asks counts three times what it did, and those who search together lend each other a
twentieth of their skill. A scout well able to find a way was finding it in one hour of eighteen, and the higher the floor the longer they walked past it.

**The creatures of floors 8 to 10 do not know more than those above them.** Their combat experience ran on up the common scale to 41 while floors 11 to 100 have 11 to 20, a wall exactly where people grow into the
front. It stays at floor 7's 25.

What this trades away: findings about the front made between 2026-10-09 and this decision, D256's among them, were made where fighting used people up for good. Those that were kept
stand until something reads them again; those that were dropped may be worth asking once more.
In two fresh worlds of 1,000 people 167 die between days 30 and 120 where 550 did, the same 32 floors fall, and 397 people are ready for the next boss on day 120 where 143 were. Between days 110 and 120 one
in 1,250 dies a day where one in 220 did. Making people weigh their own wounds before they go was tried beside it and dropped: it helped the world it was made in and not the fresh ones.
*Reversed by* a world in which the first month kills fewer than canon's, or in which floors wait for people to get out of bed.

## D260 — A feast may open a hunt that closes by itself

Canon is a story, and some of what happens in it happens because a day has come. The owner asked for a way to have special events with a first and a last day (2026-12-24).

**A feast day may open a hunt.** For as many days as it says, open country fills faster and holds more, and a creature beaten there is worth more experience. Labyrinths and lords are as ever.

**It leaves nothing behind that has to be put back.** Whether a hunt is on is read from the day and the pack, never kept, so nothing in a save says so and none can be left open by a fault. What it drew into the fields stays until it is hunted.

**It changes what the world offers and never what anybody does.** Nobody is sent, told or scheduled; people find the fields as they find them.

No shipped feast opens one yet: what a hunt does to a climb is to be measured in worlds with and without it first, and a world whose pace needs one to keep canon's bands has not kept them.
*Reversed by* an event that this shape cannot hold, such as one that belongs to a place or a person and not to a day.

## D261 — A lord is a fight for a company on every floor

The lords of floors 11 to 100 were written with the combat experience of a beginner (12 to 20 points, where a person of their level has 45 to 400) and one healthy climber beat them alone, every time. Canon's front is slowed by its bosses: raids of up to 48, and floors 25, 50 and 75 beyond their floor's measure.

**A lord above floor 10 has the experience of a person of his level, and three times the staying power his card gives him.** His force and the sturdiness of his body start at twice what the card says on floor 11 and grow by a fifth of it with every floor, up to eight times. Companies break a lord long before they bleed him out, so it is his body that decides how many are needed. The lords of floors 25, 50 and 75 have twice the force and body of their place in the row and twelve times the staying power.
**He asks six people below floor 25 and twelve from there on**, in place of three. That is still far under canon's raids; more may come, and nobody is told how many to be.

Nothing else is stronger: other creatures, lords of open country and floors 1 to 10 are as they were. The techniques of each lord are his own, so the same measure makes some deadly to six people and some not. A company that is turned back still learns only that the next must stand a level higher.

Measured in two worlds of 1,000 people to day 170 ([questions 26 and 27](../experiments/opening/README.md#question-26-is-a-floors-lord-anything-to-fear-above-floor-10)): 44 floors fall where 53 did, 14 of 24 lords kill somebody or turn a company back, 179 people die from day 120 to 170 where 243 did, and 249 are ready for the next lord where 170 were. Asking twelve of every lord was tried and dropped, because a small world seldom has twelve people of the level in one place.
What it does to a world of 10,000 is not measured yet. Floor 25 fell there on day 168 with harmless lords, two days before canon's band closes.
This changes run hashes and the content fingerprint. *Reversed by* a world of 10,000 people that stalls below a lord, or in which lords kill climbers faster than people grow up to them.
