# Decisions

A running log. Each entry: what was decided, why, and what would make us revisit
it. Add new entries at the bottom; don't rewrite old ones, supersede them.

---

### D1 — Start from the agent model
Mechanisms are adopted on their merits. For any proposed mechanism, ask: what
problem does it solve, do we still have that problem, is this solution the best?
*Revisit:* never; individual mechanisms may be re-adopted on their merits.

### D2 — The MVP is "Floor 1, headless"
The first deliverable simulates Floor 1 of Aincrad from login day until the floor
boss is defeated (or nobody is left trying), with no renderer. It exists to prove
or kill the cognition thesis and to fix the verb set, fact schema and controller
protocol.
*Revisit:* if Floor 1 cannot produce varied biographies, the MVP grows inward
(deeper cognition), never outward (more floors).

### D3 — 100 players in the MVP
Scaling is deferred. 100 players is enough for social structure on one floor and keeps
every run small enough to read.
*Revisit:* the performance campaign in the roadmap raises the target to a thousand
players on one floor; budgets are written per agent so scale problems show up early.

### D4 — Episodes are atomic and resolve at completion
An activity (a hunt, a trip, an upgrade) is an episode with a duration. Its
outcome is computed once, when it ends, against world truth at that moment.
No pre-sampling, no mid-episode checkpoints. Every episode, `rest` and `wait`
included, is capped at 6 sim-hours so atomicity never looks wrong, and action
durations are truncated so they never run past the player's next obligation.
The one exception to atomicity is `wait`, which is woken early by a
counterparty's arrival, a message, or a commitment window opening.
*Revisit:* when something other than a fight must enter an episode in progress. A fight played
by hand is the one pause, and it replays the episode instead (D45).

### D5 — No floats; deterministic parallel calculations
All simulation numbers are integers or fixed-point (permille / scaled integers).
Curves are piecewise-linear tables. No transcendental functions. Native workers
may calculate independent candidates against the same frozen subjective view.
Results retain their input order and existing stable tie breaks. Causal mutation
and scheduler events retain their serial total order, so a later decision still
sees all earlier effects. Independent seed runs may also run concurrently.


### D6 — Permadeath for every player; the human is just a controller
There is no distinction between the human and a simulated player beyond who
chooses their actions. Saves are ironman: snapshots exist for crash recovery and
replay, never for undo. A run ends when the max floor is cleared or every player
is dead. In the MVP the max floor is 1. Experiments add a day cap (default 365);
hitting it is reported as "stalled", which is itself a result.
*Revisit:* never for the rules; UI affordances for the human are fine.

### D7 — External controllers are lockstep only
When an externally controlled player (the text client, scripted inputs) reaches a
decision point, the simulation blocks until it answers. Their actions are recorded in
the input log, so runs with external players replay exactly.
*Revisit:* a real-time ratio may be layered on for a future game client, but the
simulation itself stays lockstep.

### D8 — Content is KDL compiled by Cardinal; no custom syntax in the MVP
Content (places, monsters, items, verbs, goals, methods, considerations, fact
kinds) is structured data in KDL, compiled by the Cardinal compiler into a
validated, direct-indexed pack with a fingerprint. Logic that content needs
(resolvers, consideration inputs, selectors) is named Rust functions referenced
by ID. A real DSL syntax is designed only after we know what verbs need to
express.
*Revisit:* if data-only definitions hit real limits.

### D9 — WebGPU comes after the MVP
The MVP has no renderer; the observer is a later campaign (see the roadmap). The WASM
build and the CI hash check this entry first described are gone (D52, D53).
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
Simulated players run deterministic heuristic cognition. An LLM
agent playing as an external player is an input source like any other, and its actions
are inputs (the MCP server that offered this was removed, D53). Dialogue realization by
LLM may come later and must be non-authoritative.

### D15 — Guilds and PK are out of the MVP
In canon, guild creation unlocks on Floor 3, which is a convenient scope cut.
Parties, repeated parties and raid groups give us organization-precursor data
first. Betrayal arrives through broken commitments, unpaid debts and lies rather
than player-killing.
*Revisit:* when the roadmap reaches society.

### D16 — Monorepo with Rust-defined contracts
One repository: a Rust workspace (`crates/<name>` holding package `a2-<name>`, plus
`xtask`), content and docs. Every cross-boundary type is defined in `a2-protocol` as plain
Rust. Wire rules: externally tagged enums, kebab-case variants, snake_case fields, no
64-bit integers; every boundary has a version constant. `make` is porcelain over cargo and
`cargo xtask`, and no formatter is configured. Spec: `docs/STRUCTURE.md`.
(Superseded in part by D53: the pnpm workspace, the generated TypeScript and JSON Schema,
the browser worker and the TypeScript toolchain are removed and return with the observer.)

### D17 — Storylets are how authored content meets simulated history
Three kinds, declared explicitly: **offer** (social acts evaluated from a
player's own view; quests between players are real commitments), **observe**
(recognition written to a story log nothing in the simulation reads), and
**event** (Cardinal's authored interventions through game-layer actors only).
Matching is anchored and bounded, never a global query engine. No dependency on
existing storylet libraries; storylets are a Cardinal content category. MVP:
offer storylets replace the hand-written social-policy rules; observe storylets
implement the emergence detectors. Spec: `docs/STORYLETS.md`.
*Revisit:* a dedicated storylet syntax if KDL strains.

### D18 — No grind
Progress comes from few, dangerous, rewarding fights plus discovery, trade and
knowledge. Rules (same for every player): a level is 1000 XP and a won encounter
pays a share of it scaled by danger to the party (measured against the party's
highest level, nothing at 3+ levels below) and by a party-size factor, so
carries and safe group farming don't pay; ~1–2 substantial encounter groups per
hunting hour; hunting is tiring (~3 h a day); zones have finite spawn pools that
respawn slowly; every win drops something that matters; skill proficiency is
danger-scaled too; low combat variance so outcomes follow preparation and
knowledge (see D37); physically reaching a new location pays 200‰ of a level (learning of
it pays nothing); the human's travel and waiting are compressed. Floor 1
target: 4–6 fair solo fights per level, a frontliner at level ~10 around day
15–30 after 40–70 won fights, with the last stretch before the boss about gear,
knowledge and the raid rather than levels. *Revisit:* if biographies show careers stalling for lack of
progression, tune the curves — never add filler fights.


### D19 — Version the headless boundaries
The controller contract, the compiled content format and snapshots each carry a version
constant and an explicit magic/version header; breaking changes bump them (the current
values are in `docs/STRUCTURE.md`). Snapshot restore rejects a different content
fingerprint; replay is checked against recorded hashes (D51).
*Revisit:* at the next breaking type, pack or snapshot change.

### D20 — Explicit social work and terminal settlement
An organizer's `AnnounceRaid` creates the open sign-up and their attendance
obligation; recruitment adds duties to that commitment. `Use` consumes a
stackable consumable by item-kind ID. Commissions pay after an actual upgrade
attempt and return, regardless of upgrade success. Monetary `Pay` and individual
bundle `Col` amounts above `i32::MAX` are invalid. World termination voids all
future pending duties exactly once rather than leaving unreachable deadlines.
`PartyInvite` requires co-location; remote friends use an explicit `Meet`
with a location and window before forming a party. These contracts apply to
heuristic and external controllers alike.
*Revisit:* if gameplay needs new proposal terms, change the protocol and
resolver together rather than adding controller-specific rules.

Malformed turns rejected before instant acts preserve body, inventory,
commitments and scheduling effects, and record a bounded failure diagnostic
for the active player. Domain failures after instant acts preserve those acts.
Retry exhaustion
advances through a real waiting episode while preserving the last diagnostic
for the next observation. Party followers acknowledge the leader's action with
a nonzero `Wait`; other actions fail explicitly after their instant acts apply.

### D21 — MVP go/no-go needs evidence
Implementation alone does not establish the thesis. A verdict is recorded only after hard-gate
validation, a recorded emergence evaluation, deterministic scripted external replay and the
human 100-biography review. Sampled allocation accounting is not RSS measurement, and
generated biographies are not a human qualitative review. No passing verdict is asserted.
(The gates were reduced by D23, D24 and D26.)
*Revisit:* when those artifacts and reviews are complete; failed emergence or
qualitative gates call for deeper cognition before a renderer.

### D22 — The first baseline failed the gates
The 20 full runs of the first complete baseline all stalled, missed the speed and memory
gates, and three seeds failed the party-roster invariant (a pending-join defect since
fixed). It was not acceptance evidence. Superseded by the frozen-source evidence of D26.

### D23 — Scripted external replay verifies the controller boundary
Deterministic scripted external turns replay from their input log to the same hash. Paid
model trials and the LLM blind lineup are optional research and block nothing. (The MCP
server that carried model trials was removed, D53.)
*Revisit:* only if external model trials become an explicitly requested research objective.

### D24 — Defer automatic gossip to prioritize MVP acceptance
Authored `gossip-facts = 0` disables automatic tavern gossip and unsolicited ShareFacts
offers. Explicit Tell, paid information exchanges, guidebooks and direct perception remain
shared controller paths. The hidden-location three-hop emergence requirement is removed; its
detector remains optional analysis. The uncommitted disclosure layer is removed rather than
made a prerequisite. This scope decision asserts no passing MVP verdict.
(Superseded in part: the pack now authors `gossip-facts 2`, so tavern gossip and the share-a-discovery offer are on.)
*Revisit:* automatic gossip and disclosure tracking, if they are explicitly prioritized again.

### D25 — Gentler combat, repaired raid planning and an offline history
The owner authorized lower difficulty: ordinary enemies got roughly half their former attack
and four-fifths their HP and defense, and boss phase budgets were fitted to a prepared small
raid (superseded as mechanism by D37 and D46: every fight is a battle-engine fight).
Permanent death, surprise and rewards were unchanged. Fixes to raid planning (the
final-grace deadline, shared signup projection, recruiting from live announcements, failed
formation as an unmet plan prerequisite) and to knowledge-sale chronicle values landed.
`make run` writes the offline, curated HTML history, and `make test` runs the suite with
optimization, debug assertions and overflow checks.

### D26 — Smaller raids and a reduced emergence acceptance scope
The owner asked for both easier simulation balance and fewer required emergence criteria.
Raid formation and continued membership require two participants. Across 20 seeds,
town-stayers, broken-commitment refusals and recurring parties must each occur in at least
14, and normal simulation must clear the floor in at least 14 seeds by the cap (the MVP
README states these over ten seeds). Specialist smiths, information brokers and
death-caused career changes remain implemented and reported without required occurrence
rates (the stale-belief death detector is gone, D55). First-clear timing spread is
diagnostic. Determinism, external replay, speed, memory, chronicle, invariants and the
100-biography human review retain their requirements; paid services remain optional.
This supersedes the seven-pattern and ten-day-spread requirements of earlier entries.

Raid planning gained these rules: attendance results within the current plan are kept
within the existing eight commitment references and counted when proposing more work;
followers' advertised work is forecast; initial travel requires a held route and later steps
remain lazy; organizers need a held route to the boss before announcing; raid attendance
must refer to the actual signup, and a turn must not announce the same organizer's raid
twice. Invariant validation rejects overdue activities for living players, and individual
completion wakes are preserved for members outside a new raid (a partially formed raid once
stranded its prepared organizer in an old shared wait).

The frozen-source release batch cleared all 20 seeds in 13 to 53 days within the speed and
memory gates and passed native repeat and replay checks and the scripted external replay
with zero paid model calls. Enemy budgets mattered: in a paired 60-day comparison the
original budgets produced no clears and the chosen ones produced 20. The final go/no-go
waits on the human biography review; no qualitative pass is claimed.
*Revisit:* after human biography grading.

### D27 — Faster experiments, curated lives and editable content identity

Native independent seed runs and checks use bounded workers. Threads may also
evaluate frozen simulation inputs when measurements justify it; scheduler events
and causal mutations keep their deterministic total order. Small method-scoring
batches did not benefit from threading.

Biographies use authored templates and recorded storylet evidence, with at most
twelve curated beats and durable causal links. Raw chronicle evidence remains
available. Reports show cumulative-XP rankings and authored item rarity colors.

Content IDs are regenerated densely from source order; retained source
definitions and append-only enforcement are disabled, with legacy code preserved
in tests. Player names are composed from authored given/family pools and selected
without replacement by the seeded name stream. Runtime entity slots remain stable for history references, and
snapshots still require the exact original content fingerprint. Raid formation captures
each shared boss-pattern belief with its original sender before sharing mutates the
listeners' beliefs, so donor provenance is right.

### D28 — Remove pinned golden hashes and `make bless`

The committed `tests/golden/hashes.txt` and the `make bless` /
`cargo xtask determinism --bless` ceremony are removed. The pinned file moved
on every intended behavior change and on every content-pack fingerprint change
(the world hash embeds the fingerprint), so its failure meant "something changed",
not "something is nondeterministic".

`cargo xtask determinism` now checks self-consistency only: for each determinism
seed, native run 1 equals native run 2 (the `wasm32-wasip1` run this entry first
included was removed by D52). Hashes are
printed for information and nothing is stored, so a failure always indicates a
real determinism bug. Behavior drift is judged by `worldlab batch` over at
least 20 seeds and `worldlab compare`.
*Revisit:* if accidental behavior drift in supposedly behavior-preserving
refactors becomes a real problem. A possible replacement is comparing the
hashes of two git refs directly rather than storing them.

### D29 — Rich battle is part of the MVP

`docs/BATTLE.md` replaces the abstract combat resolver with a deterministic,
event-driven battle engine: anatomy, per-part armor, phased actions, a
perception-limited decision layer, and narration built on storylets. This
supersedes the "abstract combat" framing of D2 and D18 and the roadmap's old "tactical
combat for the human" item.
*Revisit:* if the engine's per-fight cost or authoring burden threatens the MVP.

### D30 — Three battle crates, independent of the world

`a2-battle` (engine), `a2-battle-text` (narration) and
`a2-battlelab` (native CLI). The first two depend only on `a2-base` and the existing
workspace dependencies `serde`, `postcard` and `blake3`, and never on `a2-sim`,
`a2-content` or `a2-cardinal`; `battlelab check` enforces this from `cargo metadata`.
The engine is developed, balanced and verified without the world simulation. Battle
packs and scenario packs are their own formats (`BATTLE_PACK_FORMAT`,
`SCENARIO_FORMAT`) with their own `ids.lock` inside the pack directory.
No external dependency is added.

### D31 — `ceil_div` in `a2-base`

`a2_base::fixed` rounds toward negative infinity everywhere. Durations are the one
place that needs a ceiling: a positive amount of work must never take zero time.
`ceil_div(a, b)` is added for non-negative `a` and positive `b`, and the battle
engine builds its single duration rule on it: `scaled(ticks, rate) =
ceil_div(ticks × 1000, rate)`. Nothing in the world simulation uses it.

### D32 — Battle expression vocabulary: three additions

Battle content composes a closed set of quantities, predicates and selectors
(BATTLE.md Appendix E). Three quantities are added to that set because doctrines
and conditional effects cannot be written without them: `threat-eta` (ticks until
the earliest hostile action the subject has seen coming lands), `of-actor(q)` (reads
the acting combatant inside an effect whose subject is the target) and
`proficiency` (with the weapon family in hand). Adding to the vocabulary remains an
engine change that needs an entry here.

### D33 — Battle expression vocabulary: `opening`, and a guess for unread blows

One predicate is added to the closed battle vocabulary: `opening(range)` holds when an
enemy within the range is open, helpless or recovering from its own action. Without
it a doctrine cannot say "strike when they have just missed", which is the whole
point of recovery being a punish window. `threat-eta` also changes meaning slightly:
a blow the watcher saw coming but could not time counts as landing `unread-eta` ticks
(an authored rule number) after it was first seen, so a novice who sees a raised
weapon still knows to cover up, only less precisely than a veteran who read the cut.

### D34 — Retreat and potion thresholds are quantities, not built-in behavior

Two more quantities join the battle vocabulary: `retreat-threshold` and
`potion-threshold`, the vitality shares a combatant means to leave or drink below.
A combatant brings its own (the world's `Policy`) or takes its doctrine's defaults.
The doctrine AI has no built-in retreat or potion behavior: a doctrine flees, yields
or drinks only where one of its ordered rules says so, so content decides whether a
fighter surrenders before it runs, covers up before either, or never leaves.

### D35 — Battle space: a front line that holds, and two more quantities

Party combat settles how the line of range bands behaves. Each side has a home end
(where it started relative to its enemies). A combatant advancing away from home is
stopped and engaged by the first enemy front-liner with room to hold it, so the rear
is protected exactly as long as someone stands in front with engagement capacity to
spare; nothing passes a line until it is saturated or gone. Turning away from an
enemy one is locked with gives that enemy its reaction unless the move is forced or
deliberately careful. Two quantities join the vocabulary for doctrines: `threat`
(how much a perceived combatant has hurt the one asking, in coarse steps) and
`distance` (bands between them). Species also gain `bulk`, a permille scale on the
body plan's part integrity, so one plan serves kinds of different sturdiness.

### D36 — A test layer over the battle rules pack

The engine supports spells; Floor 1 ships none. So that both stay true, a battle pack
can be compiled from layers: `content` is the rules pack the world uses, and
`tests/battle/content` is layered on top of it for scenarios, checks and the
determinism run. A layer may add entries and may not redefine any. Ids are dense in
layer order and tags are seeded from the layer below, so everything the rules pack
defines has the same id with or without the test layer. Each layer has its own
`ids.lock`. Spells, a caster, summons and fixtures for effects no ordinary content
uses yet live in the test layer; the base pack must lint clean on its own.

### D37 — Every encounter is a battle; the boss is the last exchange loop

The world resolves every encounter in the battle engine through one bridge
(`sim::bridge`): people, monsters and gear go in as a `Setup`, and what the fight
left on them comes back out of the `Outcome`. This supersedes the "abstract combat"
part of D2 and the "low combat variance" clause of D18 as mechanisms; their aims
stand (fights few, dangerous, decided by preparation and level, readable afterwards).
(The boss fight kept the old exchange loop until D46 moved it.) A level is the battle attribute `experience`; nothing
else about a person's attributes changes with level. Hit points remain the world's
measure between fights and move by the same share vitality moved in the fight.
People carry injuries, stress and what their weapon has taught them between fights.

### D38 — A kept fight is its setup

A run keeps a bounded number of fights, the most significant first (deaths, maimings,
raids, what people did to each other), and keeps each as the `Setup` that went in
plus the digest of the end state. Readers resolve it again for the Log and Trace.
The engine's determinism is what makes this a record and not a recipe: every
invariant check re-resolves each kept fight and compares the digest, and a snapshot
restores only beside the battle pack it was made with. A full Log per fight would
not fit the per-player memory budget; a setup does, many times over.

### D39 — The world pack names things; the battle pack says what they are in a fight

Monsters, weapons, armor and draughts are world content with prices, drops and
levels. What each is in a fight (a species with a body and a doctrine, a weapon with
power and reach, a draught as an ability) is battle content that declares which world
entry it mirrors. Cardinal's `check-bridge` requires exactly one counterpart for each,
and the `bridge` block in the battle pack carries every number the mapping needs. The
`strike` table, which held battle-log verbs in the world pack, is removed
(`PACK_FORMAT` 6): the narration pack owns words.

### D40 — Knowing is three predicates and one relation between facts

Knowledge reaches decisions through the view only, so the battle vocabulary gains
what a doctrine needs to act on it and nothing wider: the quantity `threat-read`
(how specifically the blow coming has been read), and the predicates
`believes(fact, value)` and `expects(tag)`. A briefing, a rumor and an observation
are the same `KnowledgeFact`; `believes` does not ask where it came from, which is
what lets a wrong briefing choose the wrong ability.

Facts may declare that they `contradict` another. Becoming sure of one by sight
discards the other when it was only told, and the `FactLearned` event records what
was overturned. Without this a doctrine had to order its rules so that observation
happened to win, and narration could not tell a discovery from a correction.

Pattern memory is per watcher and per opponent: the last eight techniques watched,
with counts. It raises the reading of a repeated technique through the same
thresholds that perception and signature knowledge use, so a habit is countered by
the ordinary pipeline and not by a counter-bonus. A feint is an ordinary ability
whose first cue is a skill's; it needs no rule of its own.

The world side is one fact kind, `monster-technique`, about a monster kind. A
fighter's surest reading of that kind's techniques replaces the belief they went in
with; it does not compound with it, because the fight started from that belief.

*Revisit:* if facts about individual techniques are wanted in the world (teaching
one skill's tell and not another's), the fact kind needs a second argument.

### D41 — Storylets read techniques, and a sharper reading can replace a plainer one

Four additions to the closed storylet vocabulary, each needed by a shape that could
not otherwise be told apart from its neighbor: patterns can require a tag on the
event's technique (`tagged=`), temporal lines can ask for the anchor's own technique
(`same-technique`), a role can be required to have known the look of that technique
(`knew`), and two qualifiers read what an event already records (`timed`,
`overturning`). An event's technique is the one it names or the one behind its
nearest cause.

`supersedes` is authored, not inferred. Recognizing a tell is also punishing a
telegraph; telling both is saying the same moment twice. A blanket rule (heaviest
reading of an anchor wins) was tried and rejected: two readings of one death can
both be worth telling, and only the author knows which pairs are the same story.

### D42 — Words are abilities, and they move only nerve, knowledge and intent

Speech acts are abilities with the `speech` intent, chosen by doctrine rules on the
speaker's own clock like a cut or a step; there is no second decision path and no
storylet kind that acts. What a word can do is closed to three things. Nerve: a rally
is a plain restore of morale within earshot. Knowledge: `warn` hands a listener the
speaker's reading of blows in flight, and `tell` hands them what the speaker is sure
of about the enemies still standing, as a briefing held less surely than the speaker
holds it. Intent: a taunt is a status whose bias narrows the hearer's hostile choices
to the speaker while they can be reached, and `order` lets a leader set the side's
focus, which allies weigh and do not obey blindly.

Two additions to the expression vocabulary make the rules writable from a view:
`watched-read`, because a mind could only ask about blows coming at itself, and
`leads`, because an order is only a leader's to give. Resolving a speech act does not
engage the speaker with whoever it was said to: words lock nobody together.

A warning tells the listener whether the blow is coming at them from truth, exactly
as their own reading of a cue would; it adds timing, not a new kind of sight. What is
told is never held as seen: hearsay does not overwrite an observation, and the
listener's own later watching is what makes it theirs.

*Revisit:* a call-out makes a listener who then watches the technique once nearly as
sure as a veteran, so in the world it would spread what fights teach much faster than
fighting does. No shipped doctrine uses it until that is wanted and calibrated.

### D43 — The body between fights is the world's, and three verbs see to it

What a fight leaves on a person is world state (`Wounding`), and what is done about it
is done with verbs every controller shares: `treat` (set what will not mend rightly
untended; its authored days then run from the setting), `rest-to-heal` (a rest that
also brings mending forward and settles the nerves) and `craft-prosthetic` (a smith
makes and fits a part for whoever is missing one, for what the patient can pay up to
the fee). A wound's healing profile is three authored facts: its days, whether it
needs treatment, and whether it is permanent. The numbers that tie world time to
battle wounds (how much longer untended, how much an hour abed is worth, when nerve
is shaken) live in the battle pack's `bridge` block with the rest of the mapping.

Treatment needs no skill and may be one's own. A healer's trade would be a second
smithing: a career, a skill slot and a market; nothing on Floor 1 asks for it yet,
and the verb's shape does not change when it comes.

A made part is an item with a maker, owned by its wearer, mirrored by a battle
`prosthetic` definition exactly as weapons and armor are mirrored by equipment.

*Revisit:* when a floor's monsters sever limbs often enough for a market in parts,
give them materials and a commission like upgrades have.

### D44 — What a fight meant is read, never written back

Story shapes found in kept fights become biography lines, and tellings recall what
the world knew of the people in a fight. Both happen where fights are read (the
analysis layer and the report), from the kept `Setup`, the chronicle as of the
fight's time, and the narration pack. Nothing is written into the simulation's
chronicle. Storylets and phrases are narration content; if recognizing one changed
world state, a copy edit would change the world hash.

A recalled fact is a `Citation`, and a telling is checked against its dossier by its
citations alone, so "never says what it was not given" is a property with a test and
not a habit of the phrasebook.

### D45 — A fight that waits is replayed with one more choice, never held half-run

An external controller plays a fight through the protocol by answering one decision
at a time. The world does not keep a suspended `Battle`: it tries the ending episode
on a copy, and if a fight in it needs a choice that has not been made, discards the
copy and asks. Each answer is appended to the episode's choices and the episode ends
again from its start, every fight resolved from its setup with the choices so far.

The alternative was to make the episode's encounter loop resumable and store a battle
snapshot in the world. That touches every action that meets things, puts a second
kind of in-flight state in snapshots, and gives replay a second kind of input. With
replay-on-a-copy the engine's determinism does the work: the world is always between
fights, mid-fight snapshots are ordinary ones, and the input log is still a list of
turns. The cost is a world copy and a re-resolution per human decision, which is
nothing at the pace humans decide.

The choice is the turn's action, `battle-move`. A turn has exactly one action and a
fight in progress has none other to give; the verb is authored as instant because it
takes no world time of its own. The observation's `BattleRequest` names everything
(abilities, statuses, parts) and is built from the `CombatView` alone, so a human
sees what a doctrine sees and nothing more.

*Revisit:* if worlds grow large enough that a copy per decision is felt, copy only
the group and what its fights can touch.

### D46 — The boss is a fight like any other, and the old loop is gone

The boss fight moved onto the battle engine, which completes D37. An attempt is
`World::attempt_boss` (`sim::boss`): it goes through the same `engage` path as every
encounter and is always kept as a fight that names its boss. The legacy module, its
record types, the world's separate list of boss records, `battles.bin`, the old
battle sheet and the tuning keys only that loop read (`combat-exchanges`, the
variance bounds, the surprise multiplier and its exchange count) are deleted.

What the world keeps for itself is small: what a group goes in believing, what the
boss still has left from earlier attempts, and what follows from how it ends. A
believed pattern becomes knowledge of the look of that pattern's techniques, so a
wrong belief costs what misreading a blow costs and nothing is added by rule. The
stale story is authored as techniques that begin like the real ones and land later.
Phases are a script the boss brings to the fight (a doctrine, a status and
reinforcements at each threshold), and the thresholds are the world's own.

A boss is bigger, not exempt. Its gauges carry a `scale`; the lint refuses a
`boss`-tagged species without the poise and shock gauges or with a technique that
takes control off itself. Reinforcements may be authored per so many raiders, so a
small raid meets the boss alone and a large one meets its guard.

The alternative kept was none: two resolvers meant two records, two sheets and two
sets of rules about wounds, draughts and flight. The cost is that the boss can no
longer be tuned in isolation from the world's raids; it is measured against a
reference company in a scenario and then judged by a world batch.

*Revisit:* when a second floor's boss is authored, check that nothing in
`sim::boss` knows which boss it is.

### D47 — Raids are called ahead, mustering binds, and a boss keeps its wounds

With a boss that takes real attempts, three world rules that the old first-try
clears never exercised had to become true.

A raid is called `raid-notice-minutes` ahead (two days shipped). It used to be
called one episode ahead, six hours, which is less time than word takes to go round
and people take to arrive; most meetings were attended by their organizer alone.

Having mustered is an obligation. While the raid's next move takes it toward its
boss room, a member weighs leaving against `obligation-base` on top of whatever the
boss is worth to them. Before, only someone who personally held the clear-boss goal
had any reason to stay, and raids shed everyone else on the road.

A failed attempt leaves the room open at once and the boss as it was left. It is
whole again only after `boss-reset-minutes` (a week shipped) with no further
attempt; a later failure starts the wait over. The room used to stay locked for an
hour and then hold a boss at full strength, which made every attempt the first.

In a 150-day batch over seeds 1 to 20, 19 worlds clear with these rules and a boss
that takes about two attempts; with the same boss and the old six-hour notice, 17.
Raid cohesion is still fragile in ways these do not touch: leaders drift to other
plans, and members hurt on the road turn back.

*Revisit:* if raids of more than a handful become usual, re-measure the reference
company the boss is tuned against.

### D48 — One content tree, organised by floor, feeding three packs

**Decision.** The world, battle and narration packs are compiled from one tree,
`content/`. Rules that belong to no floor live in `rules/{world,battle,text}/`, each
weapon type in `arsenal/<type>.kdl`, and everything of a floor under `floors/<n>/`,
with one bestiary file per creature family. A file is one pack's (`pack "battle"` on
its first line) or holds each pack's part of one thing in `world { }`, `battle { }`
and `text { }` blocks. `pack.kdl` names the packs and lists the floors that are built.

**Why.** The three packs had parallel directories, so a creature was a `monster` in
one, a `species` with its weapons in another and its name and verbs in a third, joined
only by matching strings. Ten floors of that is thirty places to keep in step. With
the parts side by side a bestiary entry reads as one thing, a floor is one directory,
and a floor can sit in the tree unbuilt while the MVP stays on the first.

**Cost.** Source order is ID order, so the move renumbered every content ID; nothing
stored depends on IDs across packs. A fighter's choices are now ordered by what is in
hand, then what the body has, then what anyone can do, so that a doctrine's "a basic
attack" means the weapon whatever order a pack defines techniques in.

**Revisit when.** A pack needs content from two trees at once.

### D49 — Large content arrives as checked cards, not as engine source

**Decision.** A content pack written outside the repository is a set of JSON content
cards (`a2-cardinal check-cards`, schema from `cards-schema`): design-level
descriptions of floors, zones, weapon types, techniques, statuses, body plans,
creatures, bosses, items, quests and vendors, with numbers on documented scales and
references by id. The request for one is generated from a template plus the live
inventory and schema (`pack-prompt`). Cards are imported into the tree's own format;
nothing at runtime reads one.

**Why.** The engine grammar is large and exact, and whoever writes ten floors of
creatures should be deciding what a creature is, not how an effect list is spelled. A
closed, checked format turns a pack's mistakes into a list that can be handed back.

**Revisit when.** Cards and the tree's own files drift far enough apart that an import
loses what an author meant.

### D50 — The MVP grows a life outside fighting, makers, homes, a character sheet and a cast

**Decision.** Food and drink, fishing, pastimes, habits, housing, a rebuilt materials
and crafting system, a point-bought character sheet and an authored canon cast join
the MVP as the world-enrichment campaign. At the time, it was the second planned
campaign and was not yet built; the scope lines it supersedes in VISION, the MVP
README and floor1.md are edited when its first milestone lands.

**Why.** People who differ only by six numbers, own nothing anyone made, live nowhere
and do nothing between fights but mend cannot have the lives the north star asks for.
A few primitives carry all of it: person stats changed by modifiers, timed conditions
that carry them, one recipe mechanism for everything made, bulk materials as fuel and
rare ones as keys whose drops depend on how the fight was fought, and named, scarce
places to live.

**Cost.** Principle 2's examples change. Nothing added may be a meter that kills, and
every piece must create demand for two things that already exist or be removed.

**Revisit when.** A milestone of the campaign fails its batch comparison twice.

### D51 — A run names its executable; replay is trusted by reproducing hashes

**Decision.** `a2-sim` has no build script. `meta.code` is the BLAKE3 digest of the
executable that wrote the run, computed from its own bytes when the run is saved.
Commands that regenerate state by replay (`trace`, `why --deep`, `player --at`) first
replay from the snapshot before the requested span to the next recorded state and
require its stored hash; `verify` and `audit-memory` replay to the final hash. The
build profile worldlab reports for speed evidence comes from a build script in
`a2-worldlab` that reads only its own output directory.

**Why.** The old identity hashed every Rust source, manifest and the lockfile of the
workspace into `a2-sim` at compile time. Any edit anywhere (a test in `xtask`, a
report template) rebuilt `a2-sim` and everything downstream: four crates for
`worldlab`, eight or nine for the workspace tests. And it guarded the wrong thing: a
comment edit refused a replay that would have been exact, while equal sources built
in two profiles or two tools were told apart only by accident. Determinism already
gives the real test, which is whether the replay arrives at the recorded hash.

**Cost.** `meta.code` no longer compares equal across tools or profiles built from
one source tree; evidence packages must be gathered with one executable, which is
what the acceptance tooling already requires of a batch. A trace pays for one
replayed day before it prints.

**Revisit when.** Runs need to be attributed to a source revision rather than to a
program; record the revision explicitly beside the digest then, at save time.

### D52 — WASI is gone; determinism is checked natively

**Decision.** `wasm32-wasip1`, wasmtime and `a2-runner` are removed. `cargo xtask
determinism` takes no flags: it builds `worldlab` and `battlelab` in release, runs
`worldlab run --seed N` and `battlelab digests --seed N` twice each in separate
processes for seeds 1, 2, 3, 42 and 1337, and requires identical output. (The browser
target this entry kept was removed too, D53.)

**Why.** The WASI runner existed to compare hashes across targets. It was the only
reason for a second executable, a second toolchain target, a tool outside the
toolchain, and three modes of one command, and the gate was already being run without
it. The determinism rules (no floats, fixed-width integers, ordered containers, keyed
streams) are lint-enforced and stay.

**Cost.** No gate compares a browser hash with a native one. The determinism run
compiles the content tree in each process, which puts Cardinal inside what must repeat.

**Revisit when.** The browser client runs worlds (see D53).

### D53 — Native tools only: the browser build, the MCP server and generated contracts are removed

**Decision.** For now the project is native Rust tools. Removed: the browser build
(`crates/wasm`, the `wasm32-unknown-unknown` target, `wasm-bindgen`, the `release-wasm`
profile), everything under `web/`, the MCP server (`crates/mcp`), the TypeScript
toolchain (pnpm, Deno, Oxlint, Vitest and their configuration), and contract generation
(`ts-rs`, the generated TypeScript and JSON Schemas, `cargo xtask codegen`, the
`typescript`, `schema` and `codegen` features of `a2-protocol` and `a2-base`, the
projection layout and the MCP tool inputs in `a2-protocol`). `a2-protocol` stays as plain
Rust types: the boundary between the simulation and its controllers, the heuristic
agents and the text client. `schemars` stays only in `a2-cardinal`, which prints the
JSON Schema of the content-card format. The target-gated `rayon` dependencies are
plain dependencies now. `serde`, `serde_json` and `postcard` stay. The report's
embedded script (`crates/worldlab/src/report/app.js`) stays and is no longer linted.

**Why.** Nothing consumed them during prototyping, and each was a build, a toolchain and
a set of gates to keep green: the browser target compiled eight crates on every check,
the contracts had to be regenerated and committed after every protocol edit, and the
TypeScript half of `make check` guarded packages that held no application.

**Cost.** There is no cross-language contract, so nothing keeps a second implementation
of the protocol honest. There is no external AI controller: external players are the
text client and scripted inputs. Nothing checks that the simulation compiles for the
browser, so a dependency or a platform-width assumption that breaks it will not be
noticed until the browser returns. The determinism rules (no floats, fixed-width
integers, ordered containers, keyed streams) are enforced by lints and stay; determinism
is two native runs agreeing.

**Revisit when.** The observer (the first phase after the MVP) is started: bring back the
browser build, the generated contracts and a native-versus-browser hash comparison
together, and decide then whether the MCP server comes with them.

### D54 — Three dependencies gone: clap, kdl and miette

**Decision.** `clap` is replaced by `lexopt` and a hand-written usage text in each of
`a2-cardinal`, `battlelab` and `worldlab`. The `kdl` crate is replaced by Cardinal's own
reader (`crates/cardinal/src/kdl.rs`), and `miette` by one-line errors: a small
`a2_cardinal::Error` in the library, `Box<dyn Error + Send + Sync>` in the tools. A
content error is `path:line: message`; a syntax error is `path:line:column: message`.
The three shipped packs compile byte-for-byte as they did before.

**Why.** `miette` is a mandatory dependency of the `kdl` crate, so it could only leave
the build together with it. Together with `clap` they put about sixty packages under
every tool and every test build, for rendered source snippets and generated help nobody
read: the errors people acted on were already one line of `path:line: message`, and
tests had to undo `miette`'s line wrapping to look at them. `cargo tree -p a2-worldlab`
lists 55 packages instead of 120.

**Cost.** The reader accepts a subset of KDL: no slashdash, block comments, raw or
multi-line strings, type annotations, floats, hex or underscored numbers, `#null` or
line continuations, and only the escapes `\"`, `\\`, `\n` and `\t`. Anything else is a
parse error that says so; content that wants more has to change the reader. Help text
is maintained by hand, so a new flag must be added to the `HELP` text beside its parser.
Errors no longer show the offending source line.

**Revisit when.** Content needs a KDL feature outside the subset, or the number of
commands makes hand-kept help drift: add the feature to the reader, or reconsider a
parser library then.

### D55 — No beta testers: everyone starts knowing the same

**Decision.** Ten of the hundred players are no longer "beta testers". The class is
gone from content (the beta pack, `beta-count`, `beta-trait`, the `player-is-beta`
fact kind, the observe storylet for a death traced to stale beta knowledge), from the
compiler and the compiled pack, from the simulation (the player flag, the spawn
path, the `Innate` belief source, `BeliefSource::Beta` on the wire), from the
analysis and the report, and from the design documents. Every player spawns with
the same traits distribution and the same knowledge: nothing beyond what any new
player knows. `PACK_FORMAT` is 9, `SAVE_FORMAT` 10 and `PROTOCOL_VERSION` 6.

**Why.** A class of player defined by privileged starting knowledge was a special case,
and the rules say there are none. Knowledge should come from what happens: a raid
should go in knowing what failed attempts taught and what people then told each other,
or what a liar said. What the beta testers knew was also hand-written: a pack of
beliefs, some of them deliberately false, so that the boss's last-phase weapon would
mislead the first raids. A rule that exists to cause a story is the wrong way round.
What stays is every code path that handles a wrong briefing, since a lie or a
mis-told fact can still produce one; the battle scenarios that fight the boss with a
true, a stale and no briefing are engine tests of what a wrong briefing does, and are
unchanged.

**Cost.** The world's first raids go in knowing nothing about the boss's phases. One
of three sources of misinformation is gone, and nothing replaces it: wrong beliefs now
come only from decay and hops, and from lies. The emergence check for a death traced
to stale beta knowledge is gone with it. Over seeds 1 to 60 in a 150-day batch the
floor was cleared in 55 worlds before and after, the median clear day stayed 22, and a
world made 1.9 attempts instead of 1.7; deaths did not change.

**Revisit when.** A reader of the history misses a source of confident wrong rumours,
or a cast member's sheet should carry something they know on day one: that is
authored per person, not a class of player.

### D56 — Things nothing read are gone

**Decision.** Content, compiled fields and code that no rule's outcome depended on are
deleted. In the world pack: a monster's `hp`, `attack` and `defense`; a boss phase's
`attack` and `targets`; the tuning keys `attack-per-level`, `defense-per-level`,
`proficiency-attack-divisor`, `fatigue-attack-multiplier`, `saved-hp-threshold` and
`potion-heal`; the drift rule `witnessed-party-death`; the relationship rules
`lie-detected`, `kept-commitment` and `broke-commitment`; the memory kinds no
relationship rule could create; the commitment kinds nothing looked up and every
commitment's `significance`. Elsewhere: `BeliefSource::Inferred`, four experiment
overlays that patched a monster that no longer exists or a field nothing read, and the
`external_claude_play` entry of `evaluation.json` (its text no longer mentions MCP).
The importer stops writing the monster and phase numbers and says in its notes that a
card's `world.attack` and `world.defense` are accepted and unused; the card format is
unchanged, and a card's `world.hp` still sizes a floor lord. `PACK_FORMAT` is 10 and
`PROTOCOL_VERSION` 7; `SAVE_FORMAT` stays 10, since a snapshot holds none of it.

**Why.** Each was authored, parsed, stored and in some cases shown in the history, and
changing it changed nothing about a run: fights belong to the battle pack. A number that
looks like a tuning knob and is not one sends the next person to the wrong file.

**Cost.** The history no longer shows a creature's health, attack and defense, which
were never what a fight used. Chronicle kinds that are never recorded (`level-milestone`,
`commitment-excused`, `upgrade-failure`, `trade`, `lie-detected`, `raid-no-show`,
`last-attack-bonus`, `missed-clear`, `relationship-band`) stay, because the metrics
list one `events.<kind>` value for each.

**Behaviour is unchanged.** Seeds 1 to 10 in a 150-day batch, before and after: all 4905
metric values outside time and size are equal, and only the world hashes differ. The
battle pack changed only in the hashes of the seven floor-1 source files that lost
their numbers; `battlelab check` prints the same measured numbers.

**Revisit when.** A creature's world side needs a number a rule reads: it is added with
its reader, not in advance.

### D57 — Borrow subjective state and isolate content tooling

**Decision.** Native decisions use a borrowed subjective view with private backing
state. Owned observations remain the controller and storage boundary. Packs are
shared immutable references; executable names are resolved and validated before
execution. Protocol version 8 uses direct typed IDs and typed repeated-step
conditions; snapshot format 11 records passive rejection counters and those
conditions. The derived runtime table is excluded from pack encoding.

Card schemas, prompts, checking and imports move from Cardinal to the `a2-cards`
binary, superseding the placement in D49 and D53. Bounded scoped native workers
replace Rayon, superseding its retention in D53. They preserve ordered results;
causal mutation stays serial. Serde and the battle engine remain unchanged.

Life perception retains deaths and refreshes held life claims without creating a
positive fact for every previously unknown living player. This changes acquired
knowledge and belief eviction pressure. Shared party waits finish as one cohort
when proposal delivery interrupts a member, preserving their completion ordering.

**Why.** Borrowing and indexing remove repeated copies and scans while preserving
the information agents can see. Separating card tooling and using standard-library
workers reduce the runtime build's dependency closure. Sparse life observations
reduce churn in bounded belief sets; measured batch outcomes judge the tradeoff.

**Cost.** Old protocol clients and snapshots are rejected; no migration or command
shim is supplied. Inline intention capacity increases resident player size. The
borrowed projection and its owned adapter require parity tests, and missing required
runtime names now fail at pack compilation or load.

**Revisit when.** Content needs larger cognition bounds, batch outcomes expose a
knowledge regression, or measured independent workloads outgrow the scoped workers.

### D58 — Isolated, opt-in allocation measurements

**Decision.** The owner approved an unsafe exception confined to
`a2-allocation-audit`. Its std-only `GlobalAlloc` implementation forwards all four
allocator methods unchanged to `System`; recording uses plain thread-local state,
never allocates or unwinds, and aborts on overflow or unexpected reentry. All
production simulation crates retain the unsafe prohibition. Worldlab and sim's
`allocation-audit` features are off by default; normal tool dependency graphs do
not contain the counter crate.

A measured seed owns one thread-local run scope. Native view, review, offers,
decision and battle engine scopes report gross and exclusive allocation traffic
and passive elapsed time. World initialization and sampled state accounting count;
content compilation, persistence, hashing, analysis and reports do not. Counters
and clocks never enter world state, agent information or hashes. Tests require
measured and ordinary runs to produce the same final hash and persistence to leave
allocation counts unchanged.

**Why.** Per-phase counts identify work that whole-process allocation counts hide.
Keeping the pointer-forwarding code in one small crate gives it an auditable
exception without weakening the simulation's rules or adding dependencies.

**Cost.** Counting and phase clocks add measurement overhead. Their times are
instrumented diagnostics, not evidence for the release speed gate. Requested
bytes describe traffic rather than live memory, and independent child-thread
allocations do not belong to a parent thread's run. Optional stack inspection
uses an external profiler; stack capture is not part of the allocator callback.

**Revisit when.** Runs perform independent internal work on child threads, or a
phase profile demonstrates that optional allocation stack sampling is needed.

### D59 — Organisations join the plan, and the built world grows to three longer floors

**Decision.** Guilds and organisations above the party are in the plan, superseding
D15. The built world grows from one floor to three, and every floor, the first
included, is to last weeks: floor length is a goal in its own right. Builds (slotted
weapon and support skills, a technique loadout, working build nodes, five kinds of
tempering), the raid as a campaign (a labyrinth with depth, a field boss, scouting,
a briefing, assigned tasks), relationship roles and local markets are planned with
them as one campaign. It was not yet built when this
decision was made.

It comes after the whole enrichment campaign (E0 to E9, on the first floor as it
stands) and after the owner has read the HTML history that campaign produces. That
review is a stopping point between the two. The campaign's first milestone is the
three longer floors; "ten floors" becomes the fourth campaign.

The plan's fourteen open questions are settled as it recommended: companies form
from the first day and a charter adds the hall, succession, officers and the emblem;
two hundred people from the first milestone; the run ends when the third floor
falls; `combat` goes in favour of weapon skills; four skill slots; no romance or
marriage; the Legend Braves and Nezha join the cast with no scam; a field boss on
every floor, the first included; the two quest graphs are `quest` entries; a raid's
organiser states its loot rule. Its pacing windows, restated gates and labyrinth
depth are starting points that its first milestone replaces with measurements.

**Why.** Enrichment deepens one life at a time; nothing collective can live in a
world that ends when two people of the eighth level beat the first boss on day 18 to
49 (median about 22). Parties, raids, commitments, beliefs with provenance, guides,
households and the battle engine's orders and spec nodes already carry most of what
organisations, raids and builds need, so the campaign is five primitives (the group,
the slot and loadout, the chart and briefing, the role, the town market) and
content on them. Length comes from the world having more to do before a boss can
fall (depth to map, a field boss at the door, made gear, checked intelligence, a
raid of a size the floor has to work to field), never from padding or grind.

**Cost.** A run is five to eight times as long, so the speed, memory, chronicle and
day-cap gates are restated, and state that grows with run length must be bounded.
Floors 2 and 3 are rewritten and recalibrated before they are listed. The single
`combat` skill and the raid plan agreed by rule are removed. Enrichment's later
milestones are judged on worlds of about three weeks: a gate that cannot be met for
want of time is recorded as such and measured again in this campaign's first
milestone. An organisation never decides anything (no group mind), and a role or a
position is recognised from what happened, never assigned. Crime, player-killing,
theft, marriage and a world-wide auction house stay out.

**Revisit when.** The owner's review of the enriched first floor changes the order;
the first milestone cannot make a floor longer without the front standing still
(its front-advance and stalled-world measures fail twice); or a hundred people prove
too few for two organisations and a raid on the third floor.

### D60 — The enrichment campaign is built on its plan's own recommendations

**Decision.** The enrichment campaign settled its thirteen open questions: hunger is
unpleasant and never fatal; a third skill slot
opens at level 6; the cast is fourteen sheets and their tied friends; Heathcliff is
left out; people under twenty do not drink; bulk materials are numbers the moment
they are picked up; one verb, `make`, with tempering and made parts as recipes under
it; Tailoring and Carpentry join and Mixing replaces Brewing; longing is a seventh
temperament axis; whoever holds a deed may let rooms; weather is one roll a day; and
what the first part of the card pack left unwritten (what people enjoy by
temperament, who holds drink, a body in a fight, lifestyle traits from what happened
to someone) is written in this repository as the milestones need it. The campaign
runs on the first floor and stops for the owner's review of the HTML history.

**Why.** The owner asked for the campaign to be carried through; each choice followed
its stated rules and was argued against its alternative.

**Cost.** A gate that needs months of a life cannot be met in a world that ends in
about three weeks. Such a gate is recorded as unmet for want of time and measured
again when floors last longer; no number is tuned to
force it.

**Revisit when.** A milestone's batch shows a recommendation was wrong, or the
owner's review reverses one.

### D61 — Five pieces of the enrichment plan are left out

**Decision.** Shopfront sales, letting rooms (player landlords), hosting and the
mantel, birthdays, and the proposal that asks a friend to stop drinking are not
built. This reverses the part of D60 that took player landlords.

**Why.** None had a gate, and the campaign's first rule deleted anything that ended
without two measured effects. Building them to delete them is waste.

**Cost.** A deed is only a home that needs no rent, and a shopfront is a feature
nothing reads until town markets give shops prices.

**Revisit when.** Town markets are built, or a review of lives finds homes with
nothing to do in them.

### D62 — The healing draught is replaced by an apothecary's shelf

**Decision.** The enrichment campaign gains an apothecary milestone: remedies that
differ in kind and not in size
(a quick and a slow draught, a bandage, an antidote, a tonic, a nerve draught; a
salve, a poultice and a sleeping draught outside a fight) and field tools (a smoke
pot, a net, a fire flask, a venom phial), all made by recipe and graded. Nobody
carries everything they own: a person has a pack of a few places for all that is not
worn, bulk included, keeps the rest in a home's store, and packs for a trip by how
dangerous they believe the place is, how long they will be out and who goes with
them; the belt is the part of the pack that can be reached in a fight. It is built
after the parallel milestones, on `make`, homes, the fight bridge and the fighting
styles.

**Why.** One draught drunk below a threshold is not a decision, and a stronger one
is the same non-decision with a bigger number. The fight rules already had six
other carried things that the world never did, and fights already leave bleeding,
poison and spent wind to treat.

**Cost.** One more milestone and its balance: every fighting style needs rules for
what it carries, and the first floor's fights are recalibrated with those things in
hand. The reflex "drink below a share of health" becomes one rule among several.
The limits on what a person holds (today a count of kinds and of unique things)
become one limit that binds, so hunting trips get shorter and someone without a
home loses what they cannot carry.

**Revisit when.** One belt is carried by most of the living, or a remedy is never
used in a ten-seed batch.



### D63 — Story shapes are patterns over typed chronicle events; offers stay in Rust

**Decision.** Recognition gets a language and cognition does not, yet. A campaign,
[STORY.md](STORY.md), sits after enrichment and the owner's review and before the
frontier. Its first milestone (S0) gives every chronicle kind a schema of named
roles and typed fields, checks every recorded event against it, and repairs what
the chronicle records as each event's cause; it comes before the browser game,
planned separately. Then observe storylets become patterns written in KDL and
compiled into a pack of their own, so that a pattern can change without changing a
world's fingerprint and the simulation never loads one: stages
over typed events, three causal words that are never aliases (`after`, `because`,
`directly-because`), keyed counts that latch, state read only through the events
that changed it, and a binding rule that makes every pattern bounded or refuses it.
The runtime is a crate of its own, `a2-story`, depending on `a2-base` alone; it
rebuilds matches from a chronicle and ships with `explain` and `why-not`. The six
detectors are migrated and their Rust and the observe-predicate registry deleted;
`low-risk-town-stayers` becomes an analysis metric that gates as before.

This supersedes, when built, the part of D8 that keeps all content logic in named
Rust functions and the part of D17 that makes an observe storylet the name of a
detector. D8 and D17 stand for offer storylets, methods, considerations and
selectors. D17's event storylets stay unbuilt.

The plan is a rewrite of a longer draft, cut after review. Not built, each with what
would bring it back (STORY.md, Open): offers in the language, a syntax and parser of
its own, live threads, story composition, the director boundary, event storylets,
visual and example-driven authoring, an incremental runtime, snapshot patterns and
reads of present truth, byte-exact parity with the old detectors, a cost model at
ten thousand players, and anything about a browser runtime.

**Why.** D8 and D17 both named their own revisit condition, and content-cardinal §9
named this one: recognition needs queries over the chronicle that a list of detector
names cannot express. Enrichment's last milestone wants eight story shapes and
epithets, the frontier eight more, and each is a new branch of one Rust function
today. The prerequisite is not syntax. No kind says what its actors or its number
mean, and an audit of the chronicle found that an event's reasons are by default
copied from its first actor's intention, which never names an event: the causal
graph is eight hand-made edges and nearly every chain ends after one link. Schemas
and causes pay outside the language, in biographies, the report and a journal.
Offers are left alone because they are cognition: their helpers are shared with
methods, considerations and selectors, and that is one decision for all of them.

**Cost.** S0 changes what every event records, so every world hash and saved run
changes, `SAVE_FORMAT` and `PACK_FORMAT` bump, and the event grows by a fact slot
and a second number. It must not change what anyone decides, and a ten-seed batch
holds it to that. `specialist-smith` changes meaning on purpose: it is recognised
when the fifth customer is served and no longer asks what the person's career is
when the run ends. `broken-commitment-refusal` does too: the audit found it in half
of all lives because a meeting nobody came to is recorded as two broken promises and
every remembered break is cited whether or not it decided the refusal; rewritten to
one side breaking and the other refusing for the first time since, it is rare, and
it leaves the required emergence checks for the diagnostic ones. Lifestyle traits and relationship roles have the shape of these
patterns and feed back into the world; that third kind is named and not built, and
the separate crate is what keeps it possible.

**Revisit when.** A wanted pattern needs a construct that was cut (it returns with
that pattern); S3's authors find the KDL unreadable (a syntax is designed from that
corpus); recognition time on the frontier's longer runs is measured as a problem
(the incremental runtime); or the decision to move cognition's logic into content is
taken, which reopens offers.
### D64 — The frontier is ten floors, in three stages; the "ten floors" campaign is absorbed

**Decision.** The frontier campaign builds ten longer floors,
not three, and "ten floors" is no longer a campaign of its own. This amends D59:
its three floors are the first of three stages inside the one campaign (floors 1 to
3, then 4 to 6, then 7 to 10), each rewritten, given its life, swept, judged and
listed in `pack.kdl` before the next is touched. Companies, builds, the raid and
guilds are built between the first stage and the second; relationship roles and
local markets between the second and the third.

The plan's fourteen decisions stand as taken. Ten floors reopen nine of them, and
the plan now carries a recommendation for each, which holds until the owner says
otherwise: a long first floor (cleared about day 40 to 60) and shorter later ones
(18 to 30 days for the second and third, 10 to 20 for the rest; a run of about two
hundred days, day cap 365), shorter only because the front arrives organised and
geared and never because a floor asks less; **three hundred** people; a fifth skill
slot at level 20 and a sixth at 32, and twelve named techniques a weapon type;
eight labyrinth levels on the first floor and six on each above; a company limited
to twelve and a guild to forty-eight, with the charter still earned on the third
floor; the war in the mist carried from the third floor to the ninth, and no third
quest graph; gates counted per player-day, with batches that stop at a chosen
floor. Pacing, population and staging are the owner's to confirm.

The content does not exist. Floors 2 to 10 have only the first pack's base, and
their life was asked for and never written. The request in
the enrichment request (since retired) is rewritten as the
request for the expansion: what the nine floors lack, what the first floor lacks of
the frontier's kinds, the shared additions (the apothecary's shelf, support skills,
technique libraries), and a rewrite of every floor's creatures and bosses in the
first pack's card kinds with ids kept.

**Why.** The owner asked for it. The machinery of the three-floor plan is the
machinery of a ten-floor one; the second and later floors of canon were cleared in
days by a front that was organised by then, and three floors end before that can be
seen; and a world's backwaters, its middle and the people who settle exist only
when most floors are behind the front.

**Cost.** A run is some twenty times today's player-days, so a ten-seed batch to
the tenth floor is a quarter of an hour at best where one takes 35 seconds now;
daily work moves to sweeps and to batches that stop at a stage's last floor.
About 2,700 content cards are needed before the first milestone can be planned in
detail, fifteen card kinds are new to the checker and the importer, and most of
those kinds have no table in the world pack yet. Guilds, roles and markets are
judged properly only once the second stage is listed. Prices in the first pack
grow seventyfold over ten floors and have to be set again, stage by stage.

**Revisit when.** The owner's review of the enriched first floor changes the
order; the first stage cannot make later floors quicker than the first without
thinning them; time per player-day rises by half, which makes the long batch a
nightly one; or the front falls under 45 people before the seventh floor at three
hundred.

### D65 — Three floors before the story campaign; what the owner took at integration

**Decision.** After enrichment and the owner's review, the frontier's first milestone
(F0: floors 1 to 3, each longer, built on the content expansion) is built first, the
story campaign ([STORY.md](STORY.md)) second, and the rest of the frontier (F1 on)
after it. This amends the order in D63 and D64. The content expansion is imported
whole when it arrives; only the floors of the stage being built are listed in
`pack.kdl`.

Taken at the same time, each on its plan's recommendation:

- **The frontier's pacing, staging and population**, as the frontier plan
  recommended: floor 1 clears in 40 to 60 days, floors 2 and 3 in 18 to 30 each, floors
  4 to 10 in 10 to 20 each; three stages (1 to 3, 4 to 6, 7 to 10); 300 people, 400 if
  the front is under 45 when floor 7 opens.
- **A missed meeting is broken by whoever was elsewhere**, not by both parties, for
  every commitment that is a meeting. Counting both made half of each world an
  oathbreaker and put the same refusal in nearly every life.
- **A batch is three seeds**, and a required pattern must occur in two of them. Ten
  seeds of ten floors would take too long to be run at all.
- **Clippy is not a gate.** What only it enforced of the determinism invariant is a
  token ban, `make lint-banned`.
- **The memory gate is 128 KB a player**, raised from 64. A world keeps the whole of
  its run's commitments, messages and story matches, about 450 B a player a day, so
  any fixed number fails once runs are long enough.

**Revisit when.** F0 is planned in detail: the memory gate should then be two gates,
a cap on standing state a player and a rate of history a player a day, as the
chronicle already has; a 200-day run of ten floors does not fit a fixed cap.

### D66 — Enrichment closes without a stop; a world is two hundred people

**Decision.** The owner's review of the HTML history is no longer a stopping point
between enrichment and what follows. Enrichment closes when its tracks are connected,
with no tuning pass, and the frontier's three longer floors begin at once: floor 1 is
rebuilt longer there, so numbers tuned on it now would be tuned twice. Gates of the enrichment plan that a three-week world cannot reach (dependence,
feast days, a third of the living housed, rare things made in most worlds) are not
tuned for on floor 1; they are measured on the longer worlds of the three floors.

A world is two hundred people, not a hundred, from enrichment's close on. At a
hundred the rarer careers have nobody in them (no cook or tailor in three worlds of
three) and a floor is cleared in three to four weeks; at two hundred every career is
taken and worlds run 21 to 44 days, for about three times the run time.

**Why.** The floor-1 world has more to do in it than a hundred people and three weeks
can show. More people and more floors are the cure, and both are already the next
campaign; holding work for a review of a world too short to show its content would
judge the wrong thing.

**Revisit when.** Three floors of two hundred people take longer to run than a batch
can afford; the frontier plan's own figure was 300.

### D67 — What a person has walked is a map; what they know of people is on the relationship

**Decision.** Beliefs are kept for what can be wrong and matters when it is: a boss's
patterns, a hidden place, how dangerous a zone is, where a key falls, what a creature
does, where a trap is, what someone is said to be like. Three things stop being
beliefs:

- **Geography a person has walked** is their map: the places they have been and the
  routes they have taken, kept for good and never crowded out. A place or a route
  they have only been told of is still a belief, and becomes map when they walk it.
- **What a person knows of someone they know** (where they were last seen and when,
  whether they are alive, what they do) is kept on the relationship, bounded by how
  many people a person can know.
- **Prices** are remembered for what a person trades or wants. The rest is read off
  the board by whoever stands at the shop.

**Why.** Measured at the end of a world of two hundred, a person held about 140
beliefs: 28% where another player was last seen, 18% reputations, 17% shop prices,
12% whether someone was alive, 5% occupations, and 3% routes. In one world of three a
raid leader's route to the boss room was crowded out by such bookkeeping and the run
stalled to its day cap. The limit was raised from 128 to 256 to hold until this was
built.

**As built.** The map is two bits to a place and two to a way; a way seen barred is on it
as barred, and its opening while its owner is away reaches them as a `route` belief. What
the map shows can still be told, sold and written into a guide, and arrives as a belief.
News of people has no fact kinds left to travel in, so it passes whenever two people talk
(a Tell, a tavern pairing, becoming friends), whatever `gossip-facts` is, and lands on the
hearer's relationship with whoever it is of; of someone the hearer does not know it is
dropped. A Tell that asserts nothing became valid, as an introduction, so that someone
with a trade can still make it known. A shop's price is carried away by one rule: for a
kind the person carries, makes from, or is out to buy. With all three in place a living
person holds about 65 beliefs at the median where they held about 175, and the limit is
160 ([knowledge-and-social.md](knowledge-and-social.md#what-is-a-belief-and-what-is-not)).

What went with it: nobody can lie about where someone is or what they do, or be wrong
about either except by being out of date, and a person no longer knows where a stranger
was last seen. Knowing where a smith one knows was last seen no longer depends on that
one belief having survived a cap of forty, nor wears off in nine days, and with that
commissions to player smiths became common where they were rare: in nine worlds, 67
commissions a world where there were 4, and 20 temperings by a shop's smith where there
were 115. Raiders went to the first boss with weapons tempered less, and it fell about
ten days later: at day 33 at the median before and at day 45 after, counting the one
world of the nine in which it had not fallen by day 60. That balance between a shop's
smith and a player's is content's to set.

**Revisit when.** A story that depended on someone not knowing where a friend was, or
on a forgotten road, is wanted back.

### D68 — An accepted party invitation nobody attends lapses

**Decision.** If neither player joins the party before an accepted party invitation
expires, both presence obligations are void. If one player attends and the other is
elsewhere, only the absent player's obligation is broken.

**Why.** A shared absence gives neither player a betrayal to remember. A one-sided
absence still identifies who failed to attend, while the person who came kept their
word.

**As built.** The deadline handler applies the same attendance rule to meetings and
accepted party invitations. A regression test covers an invitation accepted while
both players are away from its meeting place.

### D69 — Chronicle schemas belong to the world event definition

**Decision.** A chronicle kind's named roles, typed fields and cause contract are
authored with that kind in the world pack. Cardinal compiles them into
`ChronicleKindDef`; `World::record` validates each event against them. The story
pack receives the same schemas when it compiles its observer patterns. Pattern
source remains in the story facet and does not change the world fingerprint.

**Why.** Event validation happens in the simulation at the point of recording, but
the simulation cannot depend on or load the story runtime. Putting the schema on the
world kind gives the recorder that contract without importing `a2-story`; keeping
patterns in their own facet preserves the independent authoring loop.

**Cost.** Schema edits change the world content fingerprint and invalidate saved
runs against the old event contract. The world pack format and snapshot format
change with the schema and chronicle payload slots.

### D70 — A storylet's words and its proof are authored with it

**Decision.** An observe storylet carries the line it puts in a life (`told`), the line
it puts in the world's history (`history`), whether a full-length batch must show it
(`required`), and a `fixture`: a hand-written chronicle with the events it must match
at and, for each near miss, the clause that must stop it. The story compiler runs every
fixture and refuses a tree storylet without one. No Rust names a storylet.

**Why.** Recognition moved to content, but its words, its weight in the acceptance
gate and its tests had stayed in Rust, keyed by storylet name, so adding a pattern
still meant editing the biography, the report, the batch evaluator and a test. Three
of those had already drifted from the pack.

**Cost.** A storylet's prose is plain text with tokens, not the richer templates the
biography uses elsewhere: several matches of one storylet in one life are separate
lines, with no counted form. `World.stories` is removed; the `storylet-offer` event is
the record of who used which offer.

### D71 — Nobody invites someone to a party on their way out

**Decision.** An optional party invitation is not offered in a turn whose action is
travel. Invitations made by a method, which proposes and then attends the answer, are
unchanged.

**Why.** Someone who invited and left in the same turn was still counted as present
while they walked. Whoever accepted was held waiting for that journey to end, was never
attached to the party, and at the deadline stood at the meeting place while the inviter
was recorded as breaking faith. In a 40-day world of 200 people (seed 2) that was 578
of 759 broken promises, 79% of them broken by the inviter, and it put a refusal over a
broken promise into 64 lives.

**Measured** on that world: party invitations broken fell from 578 to 89, and
`broken-commitment-refusal` from 59 matches in 64 lives to 12 in 18.

**Cost.** People invite less: invitations sent fell from 14,300 to 6,265, parties
formed from them from 2,599 to 1,423, and `recurring-party` matches from 43 to 21.
This is one seed; judge party formation with a batch. If it is too low, the
alternative is for an inviter to wait for answers before leaving.

### D72 — Six campaigns on three floors before the upper floors, judged lightly

**Decision.** Between the story campaign and the frontier's floors 4 to 6, six
campaigns are built on the three floors that exist: Seams (a behaviour-identical
refactor with a performance budget met inside it), Tempo, Nerve, Renown, Guilds and
Whimsy, each with its own plan.
While they run:

- the day cap is 180, the highest floor is 3, and the stall rule is off;
- a milestone's gate is `make ci`, `make exercise` showing the named things
  happening in two of three 180-day worlds inside the performance budget of
  [PERF.md](PERF.md), and the owner reading one history. Clear rates, clear windows,
  ten-seed batches, comparisons beyond noise and biography reviews are not gates;
- where a mechanism would not occur in 180 days at its intended numbers, it is eased
  in one overlay, `experiments/exercise.kdl`, which is the list of what is owed;
- the frontier's F0 exit gates are suspended, and owed again before floors 4 to 6.

It supersedes: the frontier's subcampaign B and milestones F1 and F4 (a band is a
guild of level nought, registered for fame and a fee and not founded with a
charter); the frontier's "there is no crime: nobody is robbed and nobody is killed
by a player"; the placing of fame, karma, killing and crime under *Society*; the single stress
threshold and "no random affliction table" of the battle plan; and the letter of the
frontier's rule that loyalty to a guild is not a number anywhere (a member's own
standing is one; a guild still has no mind).

**Why.** The owner asked for these systems before the world grows to ten floors, for
tight feedback loops with light gates, and for no requirement that a floor be
cleared. Floors calibrated against a front without guilds, nerve, names or fights
that turn would be calibrated twice. Measured on the day this was written, a world
of two hundred costs about a ninth of a second a simulated day, so a 180-day run is
cheap; and no world lives to day 180 with the stall rule on (three of three ended on
day 102 to 115, the front having died on the second floor), so the rule is lifted for
the campaigns' length.

**Cost.** For the length of these campaigns nothing verifies that a world can climb.
Balance drifts: the opening of a fight, stress and guild passives all move death
rates that were tuned without them, and that debt is paid when the next floors are
calibrated. `make run` is not the bare tree while the overlay is applied; the
history's footer names the profile.

**Taken with it:** every crossing of
an armed stress level is tested, and marks are permanent and deepen; a guild is
registered for fame and a fee, with no charter; killing is rare, for extreme
situations, ruinous and measured; evil is an innate trait, explicit and rare; crime
(theft, witnesses, bribery, accusation) joins Renown from *Society*; the game's
system marks blood and nothing else; the tide of a fight never touches a blow.
What each plan still lists as open is a recommendation until the owner takes it.

### D73 — The source is a source: depart from it where the world is more immersive

**Decision.** Sword Art Online's rules are where this world starts, not a
constraint on it. Where a rule of the source would make the simulation flatter,
less legible or less alive than an alternative, the alternative is taken, and the
plan that takes it says so in a line. No design is rejected only because the source
does it differently, and none is kept only because the source does it.

**Why.** The project's aim is a society worth reading, and the source's rules were
written for a story with one protagonist. Several of them close off exactly what a
simulation is good at: a system that marks every thief leaves witnesses, bribery
and accusation with nothing to decide.

**First uses.**

- **Theft is not marked by the system.** In the source any crime turns a cursor
  orange. Here the system marks only a blow struck at a person who did not agree to
  it. Theft, fraud and killing at one remove are known through whoever saw, which
  is what makes a witness worth paying ([RENOWN.md](RENOWN.md) §4).
- **A duel may be to the death**, by agreement, in public or in private, and marks
  nobody. The source's duels end at first strike or half strength. A lawful,
  visible end to a quarrel is worth more here: fame for the crowd that saw it,
  karma for a just cause, and fewer murders ([RENOWN.md](RENOWN.md) §5.1).
- **A guild is registered for fame and a fee**, not founded with a quest's charter
  ([GUILDS.md](GUILDS.md) §3.2).

Where the source and immersion agree, the source is followed and cited: there is
no guild war here, as there is none there.

**Cost.** Readers who know the source will find rules that differ. Each such rule
is named where it is made.



### D74 — Repair narration quality while finishing the structural refactor

**Decision.** Keep simulation behavior unchanged during Seams, and allow the
narration corrections needed to restore the existing quality gates. The owner
explicitly authorized changes to HTML on 2026-10-06 after the original tree's
summaries failed the unchanged coverage threshold. Pure panel rearrangement is
still checked separately against identical report bytes.

**Why.** The original two-seed world corpus covered 878 permille of significant
events against a 900-permille requirement. A diagnostic of twelve consecutive
seeds, 242 retained fights, covered 893 permille. Enlarging the sample did not
resolve the missing moments. Preserve the quality threshold and repair what the
summary leaves out. Correct stale test assumptions only where authored knowledge
filters or compressed report representations prove those assumptions wrong.

**Cost and verification.** Narrated words and report bytes may change; simulation
chronicles, retained battle state and controller decisions may not. Compare all
seven decoded reference worlds and preserve the battle scenario digests. The
corrected misinformation check compares learned knowledge with a true briefing
from identical bodies and resources, keeping its original bound and the observed
cost of learning during consecutive fights.


### D75 — Triple memory allowances while hardening native state

**Decision.** On 2026-10-07 the owner requested three times the belief capacity and
resident-state allowance as the simulation acquires more state. The shipped belief
base moves from 160 to 480, its structural ceiling from 256 to 768, and the state
gate from 128 to 384 KB per player, excluding chronicle backing. Exercise and
acceptance checks use the same strict gate.

**Invariants.** More room does not exempt state from its bounds: conditions, trait
grades and final combat stress still reconcile belief capacity when it changes,
including casualties. Active plans own their causal receipts. Native receipt
payloads and authored schemas must agree before execution.

### D76 — Hash tables for read-side lookup indexes

Use hashbrown 0.17.1 with its default hasher for private lookup indexes in analysis,
story recognition, narration and tools. Hash iteration cannot assign IDs, choose
causal outcomes, enter snapshots, or order observable text/evidence; explicitly
sort output boundaries. Causal crates retain the hash-collection token ban.
Dense ID maps use indexed vectors, small scratch sets use vectors, and sparse
read-many ordered indexes use sorted vectors. Keep scheduler/range trees and
public ordered serialization contracts.

The dependency uses only `default-hasher` and `inline-more`; foldhash is its sole
transitive dependency. No obsolete fxhash dependency existed. rustc-hash 2.1.3
was benchmarked outside the workspace on real report compaction and was not
selected: its small advantage over the default did not justify a second policy.
Fast hashing here processes local packs, typed recorded IDs and local tool input;
an untrusted request service must separately retain a collision-resistant strategy.

Coverage's tool API replaces its public phrase-key count map with `key_count` and
`distinct_keys`; teller counts use hashbrown with the existing total output sort.
Added Hash implementations do not change wire formats. No persistent state,
protocol/save/pack schema or transaction boundary changes.

*Revisit:* a measured hash lookup bottleneck, a new untrusted request boundary,
or a collection lifecycle that makes a simpler indexed representation possible.

### D77 — Dungeon solitude motivates recruiting a real company

Labyrinth scouting adds an authored subjective danger penalty based on credible,
perceived active companions: five levels alone, two with one companion, zero with
two or more. Field danger is unchanged. Scouting goals can use existing party
invitations to assemble company before shared travel and exploration. Hypothetical
company makes recruitment worth considering; actual entry requires actual company.
Invitation recipients and followers value progress toward their own active goals.
Distrust, refusal memory, obligations and other risk terms remain in force.

Shared travelers retain perception of companions only while membership, location
and the leader's full travel episode agree. The projection is shared by native
and external observations. No verb, protocol field or persistent player state is
added. The required caution curve and recruitment input require pack format 39;
old compiled packs must be rebuilt. Protocol and save formats are unchanged.

A seed-42 smoke with 200 adventurers through day 30 changes grouped dungeon
fights from 7 to 33, solo dungeon fights from 285 to 143, and dungeon combat
deaths from 2 to 0. Total combat deaths remain 19. A separate native process
reproduces the candidate hash exactly. This single seed does not judge campaign
balance or overall survival.

### D78 — Give new arrivals smaller enemy groups

Floor 1 roaming encounters and the old guardroom's fixed lair lose one creature,
with a minimum of one. Identical weighted table entries are merged, retaining
the same creature-selection probabilities. Fields now hold solitary enemies;
the four dungeon tiers hold one kobold with weight 85 and two with weight 15.
This gives new arrivals time to find company before facing larger groups.

A seed-42, 200-adventurer smoke through day 30 changes combat deaths from 19 to 3
with only this content change on top of dungeon company caution. This is a
single smoke, not a campaign balance judgment.

### D79 — Instant paid travel between unlocked floor hubs

A floor's first authored safe location is its only teleport hub. Unlocking a floor
opens instant travel between its hub and every other unlocked hub. Travel within
a floor and from other safe places keeps its ordinary routes and duration.
Native players and external controllers submit the same `Travel` action.

The gate fee is authored as 5 Col per living traveler. A group is refused before
any payment if a member cannot afford their fare; paid arrivals use the scheduler's
existing order at the current time. Money is accounted through the service sink,
and the travel outcome and observer trace include the fee. Perception exposes
the minutes and fee; native routing uses only perceived, mapped or believed ways,
tracks total fares and prefers fewer fares among equally fast routes.
Hub pairs are reserved for generated gates: authored routes connecting the same
pair are rejected instead of providing a parallel route that bypasses the fare.
Observer capture enabled after payment records only subsequent money changes,
even when an instant arrival shares the payment's timestamp.

Protocol 23 adds the required route fee. World pack 42 replaces `gate-minutes`
with `gate-fee` and compiles zero-minute gates. The world content fingerprint
changes; previous packs need rebuilding and histories need rerunning. No new
player state, chronicle kind, save layout or run layout is introduced.

### D80 — Write all hundred floors now, from one castle document down

**Decision.** The content of floors 11 to 100, and descriptions for every item on
floors 1 to 10, are written ahead of the roadmap's order. Where this plan and
[ROADMAP.md](ROADMAP.md) disagree about when content is written, this plan holds.
Content is written top-down: [CASTLE.md](CASTLE.md) first, then a brief for each
floor, then its ecology, then its cards, each from the layer above.

A written floor still sits in the tree unbuilt. Listing it in `pack.kdl` needs its
battle sweeps and a world batch as before; that is what makes a floor playable and
is unchanged.

Two things follow, built for items, places and creatures as the codex pack
([content-cardinal.md](content-cardinal.md) §1):

- **New prose stays out of the world fingerprint.** Item descriptions and what is
  said of a creature's habits go in a pack the simulation never reads, as story
  declarations do. The descriptions the world pack carried for items (keys,
  ingredients, fish, dishes, drinks, remedies, tools, furnishings and books) have been
  moved there, and the world pack no longer accepts one: pack format 43. Card
  importers no longer write them; an item's words come from its floor's book. The
  `describe` of what is not an item (a dwelling, a water, a town, a trait) stays in
  the world pack.
- **Ecology is checked, not simulated.** What a creature eats, where it lives and
  which part a material is cut from are written down and checked for closure. A
  field enters the world pack only when a rule reads it.

**Why.** Ten floors written a stage at a time came out as one script with the nouns
changed and had to be rewritten. A hundred need their coherence decided before the
first card, and that work does not depend on any system still to be built.

**Cost.** Cards carry numbers, and numbers written before markets, roles and the
level ladder past floor 10 are settled will be written twice. CASTLE.md §12 holds
the ladder open for that reason.

**Revisit when.** The first stratum above floor 10 is swept and its numbers have
moved far enough to show what the rest should have been written as.

### D81 — Marriage, intimacy and fidelity in wave three

**Decision.** At the owner's request, [RELATIONSHIPS.md](RELATIONSHIPS.md) joins
wave three. Add authored/generated gender, courtship, marriage, consensual private
intimacy and infidelity, followed by reconciliation, separation, widowhood and
remarriage. Marriage is between one man and one woman, with at most one active
spouse per person. Romantic and intimate interactions require both people to be
at least 18, using their existing character-sheet ages.

**Why.** Existing friendship, household membership and work promises do not
represent a spouse, an exclusive vow or its breach. Those choices should create
consequences in care, home, Nerve, reputation and guild loyalties.

**Constraints.** Use the same proposals, replies and resolvers for every controller.
Acceptance protects monogamy atomically. Intimacy is non-graphic and needs consent
to that encounter; withdrawal interrupts it. Private affairs are not taught to an
absent spouse by omniscient receipts. Discovery and accusation follow sourced
beliefs, including the possibility of a false claim. Gender grants no work or
battle advantage, and marriage grants no automatic power bonus.

**Order and cost.** This is a plan, implemented after canonical balance and wave
two. Identity, protocol and persistent-state additions will need explicit version
changes and measured memory costs when built. Full CI retains the owner's order:
after balance and waves two and three are complete.

### D82 — Lossless history compression

**Decision.** The owner approved `miniz_oxide` on 2026-10-08 for lossless history
compression. Pin version 0.8.8 with allocation support and without optional SIMD
or standard-library features. The codec must retain every record and its order.

**Why.** The protected longest exercise's distinct propagation, chronicle and
tuning archives total 444 MB before snapshots. A read-only compression trial
reconstructed them exactly from 108 MB of compressed blocks. Plain compact
propagation storage reduces backing allocations but still needs native memory
and CPU assessment.

**Constraints.** Account compressed backing, metadata, spare capacity and codec
scratch space. Verify exact reconstruction and corruption rejection. Keep the
existing memory, storage and CPU budgets. An archive container or save-layout
change needs its own format update and rejection of incompatible histories.
Dependency approval does not establish a compressed candidate's acceptance;
the dependency declaration itself changes no history format or simulation rule.

### D83 — The world eats what its cooks make (cooking overhaul)

**Decision.** Food has three tiers (raw, food that keeps, a meal cooked to be eaten at once). A
cooked meal belongs to a sitting at a table and is lost with it; what travels is the fed condition
and food that keeps. Plain fare needs no slotted craft and teaches nothing unslotted. Shops will
sell raw ingredients only. The decisions made along the way are in the decision log of
[COOKING-OVERHAUL.md](COOKING-OVERHAUL.md) (rows P1-P13 and C1a.1 onward).

**Why.** Shop meals at a few col made cooking pointless, and a meal carried round the world
made the table nothing. Binding a serving to a checkable sitting keeps the rule an invariant and
not a habit.

**Constraints.** The carry invariant is validated in every world and property-tested.
`PACK_FORMAT` 52; content fingerprints changed.

**Closing the sources (C1b).** No shop stocks a dish and Cardinal refuses a table in which anything but a
cook's making hands one out (a `genuine` favourite in a chest is the one exception). Raw hazards moved
into a table keyed by item (`Content.hazards`, so a fish carries one like an ingredient) with a chance
of its own, and a dish or drink that needs a step of preparation (soak, boil, dress) names it; the
judgement of every ingredient is `docs/ingredient-judgement.tsv`. What a person knows of a look-alike
double is a belief (`ingredient-harm`), learned by being made ill and carried in talk, and one rule
(`World::refuse_harmful_food`) says no ordinary act delivers food the actor knows harms. `PACK_FORMAT` 53.
Rejected: masking the double as its twin in the pantry observation and translating every act back;
a per-person list of known doubles beside the beliefs.

**Extensions of the table (C5.7, C5.8, C5.12, C5.13).** Four extensions that need no restaurant.
A dish may *soothe* a passing nerve response (`soothes "<mark>" eases=N`, the side table
`Content.soothing`): eaten at a town's table by someone holding the mark, it ends the response and
eases, and a person carrying a mark eats or cooks that dish first. A meal is *remembered* for what
was true when it was cooked (someone loved at the table; the first meal after a boss's fall; a
cook-off won), at most three a person, and eaten again for it in mourning, in a raid or at the next
cook-off. A *home recipe* passes between family (spouse or courtship partner) by an ordinary lesson
to a pupil who need not cook, who may then cook it unslotted, and each hand-down is caused by the
last, so the chronicle keeps the line. A feast day holds a *cook-off* in every town, judged on the
cooking bout, and its entrants' spare servings feed the town's table. `PACK_FORMAT` 55,
`PROTOCOL_VERSION` 28, `SAVE_FORMAT` 48. Rejected: provenance on every serving (the lot system's
bounds); learning a partner's dish by watching (a second way to teach beside lessons); an entry fee
and purse (col held between entry and judging outside every wallet). The design notes are rows
C5.7, C5.8, C5.12 and C5.13 of the decision log of [COOKING-OVERHAUL.md](COOKING-OVERHAUL.md).


### D84 — Goose cutover precedes world qualification and rebalancing

**Decision (owner, 2026-10-10).** Finish Rust portability verification and the
release-artifact M1, then complete the source-guided reimplementation in sibling
[Aincrad3](../../aincrad3/README.md) before resuming world qualification and intentional
balance changes. Rust remains a committed, pinned executable reference during the
port. Software defects may be repaired with evidence; calibration and content are
not tuned to make parity or qualification pass. Existing qualification gates remain.

**Why.** Avoid balancing a moving Rust target while replacing its implementation.
The release artifact supplies a stable content boundary; Goose cutover selects the
primary implementation against which later tuning is measured. CI reproducibility
checks do not constitute the roadmap's world qualification.

**Revisit.** If measured port evidence requires an owner decision to change the
implementation or sequence. The M0 report retains its limitations; this sequencing
decision is not a claim that the full port or its acceptance gates already passed.


### D85 — Remove the boss clear-rate qualification check

**Decision (owner, 2026-10-10).** Remove the `boss-clears` outcome-rate check and
its unused acceptance bounds. The owner does not consider that rate gate useful.
Keep the remaining CI suites and thresholds, authored boss scenarios, roster integrity,
structural limits, invariants, determinism and replay checks.

**Why.** A prescribed success-rate band is not the selected criterion for validating
the boss implementation during the Goose port. This changes the qualification
contract, not gameplay content, calibration or combat rules. The roadmap's world
qualification remains deferred until port cutover.

**Revisit.** If a future explicit qualification campaign proposes a useful boss
outcome metric with its workload and interpretation defined.


### D86 — Release calibration, deterministic sessions and durable realm execution

**Decision (owner, 2026-10-10).** M1 is approved; implement release/runtime M2–M5
in Aincrad2. Complete calibration profiles are identified compiler inputs, never
runtime retuning. A transport-free `a2-runtime` owns future causal inputs, control
generations and standing plans alongside the simulation. `a2-server` owns host
pacing, PostgreSQL durability, fencing and publication after commit. The owner
approved the PostgreSQL client dependency. Existing workspace `schemars` describes
the Rust-owned calibration profile in `a2-base`; it does not add a dynamic policy
registry to mechanics.

**Why.** Immutable releases must support repeatable experiments and persistent
execution without a source tree. Silent controllers cannot pause a live realm,
and retained encounters must recover without replaying the episode per choice.
No transport, database or wall clock enters causal runtime code. Browser and MCP
are future clients of server authority; legacy laboratory lockstep remains separate.

**Port sequencing.** Aincrad3 starts stable foundation work against its pinned
reference while M2–M5 proceed. Live scheduler and persistence contracts are re-pinned
only after verified recovery and parity evidence. This revises D84's campaign pause
without authorizing rebalancing or claiming world qualification.

**Acceptance.** Implementation and engineering verification do not authorize a
public deployment. Product qualification and operational approval remain separate.
