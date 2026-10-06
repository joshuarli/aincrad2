**Status:** Proposed design

**Scope:** aincrad2 world simulation, storylets, story recognition, future dramaturgy

---

## 0. Summary

aincrad2 has reached the point its original content design explicitly anticipated: narrative recognition and social opportunities now require logic that cannot remain a growing list of named Rust predicates without making authorship expensive and the narrative model opaque.

The next storylet system should therefore be a real language.

This document proposes **Cardinal Story**, a small, typed, non-Turing-complete relational and temporal DSL compiled by Cardinal into a compact deterministic program executed by Rust. It replaces story-specific Rust predicates, selectors, detectors, and eventually offer builders with authored definitions while preserving the simulation's hard invariants:

- simulated players never gain access to objective truth through authored content;
- offers are evaluated only against the deciding player's subjective view;
- authored offers can produce only acts the player could submit through the ordinary controller protocol;
- observation recognizes history but never changes it;
- causality is recorded by the simulation and queried by the story system, never inferred or invented by prose;
- matching is anchored, indexed, bounded, deterministic, and suitable for 10,000 simulated players;
- no floating point, wall-clock behavior, unordered result iteration, or opaque model decision enters canonical simulation state;
- the runtime parses no source text: Cardinal type-checks and compiles Story source into the world content pack.

The core design is:

```text
.story source
    │
    ▼
Cardinal
    ├── parse
    ├── name/type resolution
    ├── capability / epistemic checking
    ├── boundedness checking
    ├── join + trigger planning
    ├── temporal compilation
    ├── cost analysis
    └── StoryIR emission
    │
    ▼
world content pack
    │
    ├───────────────────────────┐
    ▼                           ▼
subjective offer runtime        objective story runtime
AgentView + Content             Chronicle + recorded history + Content
    │                           │
    ▼                           ▼
Opportunity / Act               StoryMatch / StoryGraph / optional StoryThread
    │                           │
ordinary Turn validation        worldlab / biographies / future director
```

The language borrows the useful *ideas* of relational story sifting research—logic-variable consistency, causal bookkeeping, temporal staging, negative event constraints, partial matches, and clause-level debugging—but is designed specifically around aincrad2's existing data model, determinism rules, epistemic separation, and performance constraints. It is not a general logic-programming runtime.

The intended end state is simple to state:

> Adding a story such as “a hunter loses a partner, abandons the frontline, later becomes the smith who equips the party that kills the same class of monster” should require authored Story source and no story-specific Rust.

At the same time:

> That source must be unable to see facts its deciding actor does not know, mutate player state directly, fabricate causal links, perform an unbounded population cross-product, query historical state the simulation never recorded, or make execution nondeterministic.

---

# 1. Why this exists

## 1.1 The original boundary was correct

Cardinal deliberately began with KDL data plus named Rust functions. That was the right design while the language requirements were unknown. The current content corpus has now revealed them.

The existing storylet system has two distinct forms of authored logic:

1. **Offer storylets** define subjective social opportunities. KDL selects named Rust predicates, named Rust role selectors, and a named Rust `OfferKind`; Rust performs the semantic work and constructs the resulting `Act`.
2. **Observe storylets** define objective narrative recognition. KDL names one registered detector; the detector itself is bespoke Rust that walks the chronicle, causal chains, world state, propagation records, or aggregates.

This is compact for a dozen cases. It does not scale as an authoring model.

A new narrative concept currently tends to require some combination of:

- a new enum variant;
- a registry name;
- a match arm;
- a new candidate selector;
- a new data traversal;
- a new detector in `a2-analysis`;
- a bespoke test written against the implementation rather than against a reusable narrative language.

The content file states *that* a story exists while its actual semantics remain elsewhere.

That makes the KDL source a poor description of the story system and forces narrative iteration across the content/engine boundary.

## 1.2 The problem is not syntax

Replacing this:

```kdl
storylet "broken-commitment-refusal" {
    kind "observe"
    anchor "commitment-refused"
    require "broken-commitment-refusal"
}
```

with this:

```text
observe "broken-commitment-refusal" detector="broken-commitment-refusal"
```

would accomplish nothing.

The required change is semantic: the relationship between events, characters, beliefs, commitments, items, and time must itself become authorable.

The language must therefore expose typed, indexed relations and compile authored queries over those relations.

## 1.3 The simulation has an unusual advantage

Many story-recognition systems must infer narrative causality after the fact. aincrad2 already records compact reason references and can walk causal chains with `worldlab why`.

That is important.

A story rule should be able to distinguish:

```text
A happened before B
```

from:

```text
A was an actual recorded cause of B
```

and from:

```text
B directly cites A as a reason
```

without guessing from temporal proximity.

Cardinal Story treats those as three different operators.

## 1.4 Raw history is not storytelling

The simulation's job is to make events happen for coherent causal reasons. It should not manufacture desired plot outcomes.

The story system's job is different: identify structures in what happened, preserve the evidence, track promising unfinished structures when useful, and provide a good substrate for later presentation.

The separation remains:

```text
simulation   = what happens
story system = what shapes can truthfully be recognized in what happened
presentation = what a particular human is shown and how it is realized
```

Emergence alone does not imply narrative quality. Recognition alone does not imply presentation quality. Cardinal Story addresses recognition and authored opportunities; it does not turn the simulation into a plot generator.

---

# 2. Goals

Cardinal Story v1 must make the following possible without story-specific Rust.

### G1. Define derived subjective concepts

Examples:

- `trustworthy(actor, other)`
- `known_smith(actor, other)`
- `needs_upgrade(actor)`
- `missing_upgrade_material(actor)`
- `needs_escort(actor)`
- `known_boss(actor)`

These become Story queries over primitive view/content relations.

### G2. Define complete offer storylets

An authored offer can:

- determine whether the actor is eligible;
- enumerate bounded candidate roles;
- bind content, beliefs, items, facts, destinations, or quantities;
- perform checked integer calculations;
- construct one legal `propose`, `tell`, or `announce-raid` act;
- specify scoring metadata, cooldown, identity, and presentation key.

### G3. Define objective story recognition

An authored observation can recognize:

- ordered event sequences;
- explicit causal relations;
- direct reason relations;
- temporal windows;
- intervening-event exclusions;
- typed role consistency across events;
- repeated behavior and distinct-count thresholds;
- bounded groups such as recurring three-player party cores;
- recorded information propagation;
- completed story matches as inputs to higher-order stories.

### G4. Support historical semantics explicitly

The language must distinguish:

- immutable event payloads;
- current truth at recognition time;
- state reconstructed at a specific historical event;
- subjective state visible to an offer actor.

It must never silently substitute current truth for historical truth.

### G5. Make partial stories available without changing complete-match semantics

The same authored temporal structure may optionally produce live, bounded `StoryThread` state for a future director.

A completed recognition rule must not require keeping an unbounded pool of partial matches merely to recognize completed stories.

### G6. Make cost visible and enforceable

Cardinal must be able to explain:

- what event kind triggers an observation;
- what indexes it uses;
- what relation introduces each variable;
- the maximum candidate fanout for offers;
- aggregate key cardinality;
- partial-thread retention bounds;
- whether a query can become an unbounded cross-product.

Unsafe plans do not compile.

### G7. Improve debugging dramatically

An author must be able to ask not only “what matched?” but:

- why did this cast match?
- why did this proposed cast fail?
- which clause eliminated it?
- what was the nearest candidate?
- which event advanced or invalidated a thread?
- which subjective belief supported an offer?

### G8. Preserve exact reproducibility

Story execution is deterministic and replayable. The same pack, seed, input log, and code produce the same opportunities, matches, threads, and derived story graph.

---

# 3. Non-goals

Cardinal Story v1 is deliberately not the following.

## 3.1 Not a general-purpose scripting language

There are no arbitrary loops, recursion, mutable variables, file/network access, allocation APIs, user-defined objects, dynamic reflection, exceptions, coroutines, or host-language escape hatches.

## 3.2 Not arbitrary SQL or Datalog over the whole world

The relational model is an authoring abstraction, not permission to perform global scans or recursive queries.

Every runtime query must have a statically acceptable access path.

## 3.3 Not the simulation's decision engine

Goals, plans, consideration scoring, resolver behavior, combat, and physical truth remain simulation systems.

The story language may eventually absorb other content logic if evidence justifies it, but that is a separate decision.

## 3.4 Not a prose generator

Story source contains no canonical dialogue or biography prose beyond symbolic `present` keys. Text belongs to presentation/narration content.

## 3.5 Not a population analytics language

Metrics such as “the average boldness of all players who stayed within a low-risk region after day three is below the population mean” belong to `worldlab` analysis.

The Story language recognizes bounded narrative situations and identities. It is not a replacement for the analysis crate.

## 3.6 Not a drama manager

Observe rules do not change the simulation.

Future event storylets are discussed later, but they remain game-system interventions through explicit system actors, not hidden plot correction.

## 3.7 Not an LLM execution layer

No model evaluates Story source or decides whether a rule matched. Models may later help author source or realize presentation, but the canonical semantics are compiled and deterministic.

---

# 4. Hard invariants

These are language-level rules, not conventions.

## 4.1 Epistemic separation is statically enforced

An offer runs with:

```text
{ Content, View<actor> }
```

It does not have `Truth`, `Chronicle`, or `StoryGraph` capabilities.

An observe rule runs with:

```text
{ Content, Chronicle, limited Truth, StoryGraph(read) }
```

It does not have `View<actor>` unless a future explicitly subjective recognition feature is introduced.

An event storylet, when built, runs with:

```text
{ Content, Chronicle, Truth, SystemActions }
```

but cannot call player-state mutation primitives.

The compiler checks the full transitive query call graph. An offer cannot indirectly reach objective truth by calling a helper query that calls another helper query.

## 4.2 Offers emit protocol acts, not mutations

An offer may construct exactly one allowed `Act` value.

In v1 the allowed constructors are:

```text
propose(...)
tell(...)
announce_raid(...)
```

The engine automatically attaches the storylet's `via` identifier where applicable.

The resulting act still goes through ordinary `World::apply` validation against truth.

An authored opportunity can therefore be mistaken because the actor is mistaken. That is a feature.

## 4.3 Observe output is causally inert

`StoryMatch`, `StoryThread`, and the `StoryGraph` are derived data.

No heuristic agent, resolver, or world mutation can read them.

If they are deleted, they can be rebuilt deterministically from the matching content pack and run history.

## 4.4 Causality cannot be fabricated

Story source can query recorded causal relationships. It cannot create them.

`because A` means a recorded causal ancestor relationship exists.

`directly because A` means the target event directly records A as an event reason.

`after A` means chronology only.

These operators are never aliases.

## 4.5 Historical truth must be recorded to be queryable

A query such as:

```text
at refusal {
    relationship_band(a, b) == hostile
}
```

compiles only if `relationship_band` has a defined historical projection.

The compiler never implements historical reads by consulting the final world state.

## 4.6 Every runtime relation has deterministic order

Every relation and query result has a canonical order, ending in typed ID order when no stronger semantic key exists.

Every `first`, `take`, tie, and emitted result therefore has defined behavior.

## 4.7 Arithmetic is checked integer arithmetic

No floating point exists in the language or IR.

The standard numeric families are integers, fixed-point wrappers such as permille, and domain quantities such as col and minutes.

Overflow is a bug, never wraparound.

## 4.8 Matching is structurally bounded

A source program that cannot be given an acceptable static cost model is rejected.

Runtime “timeout and skip” is not a correctness mechanism.

---

# 5. Source organization

Cardinal continues to compile one content tree.

Story source uses the extension `.story` and is world-pack source. It may live beside the content it describes.

Recommended initial layout:

```text
content/
  rules/
    world/
      story-stdlib.story
      offers.story
      observations.story
      story-presentation.kdl
  floors/
    1/
      ...
    3/
      guild-stories.story
```

The filename is organizational only. All declaration identity is explicit.

Cardinal discovers `.story` files under the same built portions of the tree as KDL world content. Floors not selected by `pack.kdl` contribute neither their KDL nor Story source.

## 5.1 Pack integration

Cardinal compiles Story source into a `StoryProgram` embedded in the world pack.

The runtime never reads `.story` source.

Changing Story semantics changes world pack bytes and therefore the content fingerprint.

Breaking StoryIR layout changes `PACK_FORMAT`.

## 5.2 IDs

Offer and observe declarations retain a shared dense `StoryletId` category so existing protocol concepts such as `via: StoryletId` remain coherent.

IDs are assigned in deterministic source order under the same broad rules as other world content.

Queries and internal compiler symbols receive pack-local IDs not exposed through the controller protocol.

## 5.3 Overlays

A/B experiments must remain possible.

Cardinal accepts Story overlays in addition to KDL overlays.

Two operations are sufficient initially:

```text
patch offer smith_asks_material {
    weight 650
    cooldown 2d
}

replace observe recurring_party(...) {
    ... complete replacement body ...
}
```

`patch` changes only declared metadata fields; it does not perform structural AST surgery.

A logic experiment uses explicit `replace`, making the change obvious in review.

Overlay application is recorded in pack sources and participates in the fingerprint.

---

# 6. Surface language

The examples in this document are intended to be close to normative v1 syntax. Parser details may change during implementation only if the semantic model remains the same and this document is updated with the code.

A Story file consists of declarations:

```text
view query ...
history query ...
content query ...
observe query ...

offer ...
observe ...

patch ...
replace ...
```

There are no top-level imperative statements.

Comments use `//`.

Identifiers use lower snake case in examples. Content names containing spaces remain quoted strings or resolve through typed lookup functions.

## 6.1 Literals

```text
42
-7
true
false
"smith"
300permille
15m
2h
3d
2w
```

There are no float literals.

Durations compile to checked minutes.

## 6.2 Basic expressions

Supported scalar operators:

```text
+ - * /
== != < <= > >=
and or not
min max
checked_add checked_sub
saturating_sub
mul_permille
```

Domain wrappers prevent accidental unit mixing. `col + minutes` is a type error.

## 6.3 Option values

There is no untyped `null`.

Optional values have type `option<T>` and are handled with:

```text
if some x = expr { ... }
require expr is some
expr ?? fallback
```

The exact surface sugar is less important than preserving typed optionality in StoryIR.

---

# 7. Types

## 7.1 Scalar and domain types

At minimum:

```text
bool
int
u8
u16
u32
permille
score
col
quantity
minute
time
duration
```

## 7.2 Entity types

At minimum:

```text
player
location
item
item_kind
boss
monster
career
trait
skill
fact_kind
fact_key<T>
commitment
proposal
party
raid
storylet
```

These compile to existing typed IDs or compact structured values.

## 7.3 Event types

Every story-visible chronicle kind has a distinct event type:

```text
event<death>
event<commitment_broken>
event<commitment_refused>
event<career_change>
...
```

`event<any>` exists only where the compiler can still produce an indexed access path.

## 7.4 Story types

```text
story<pattern_name>
thread<pattern_name>
```

A completed story match exposes typed cast roles and evidence declared by the pattern.

## 7.5 Bounded collections

Collections are not arbitrary growable runtime lists.

StoryIR uses bounded forms such as:

```text
set<T, MAX>
group<T, MIN, MAX>
rows<T, MAX>
```

The compiler derives the bound whenever possible. If it cannot, the source must pass through an explicitly bounded operator or compilation fails.

---

# 8. Capabilities and the epistemic type system

The capability system is the most important safety property of the language.

## 8.1 Capability sets

### `Content`

Read-only authored definitions and tuning:

- locations;
- items;
- upgrades and recipes;
- careers;
- fact schemas;
- bosses;
- curves;
- relevant structural tuning.

### `View<actor>`

Exactly information present in the deciding actor's subjective decision state:

- own body/equipment/inventory;
- own mind, traits, goal and intention;
- local perceived players;
- own relationship edges and relationship memories;
- own beliefs and their confidence/source metadata;
- commitments visible to that actor;
- own party/raid state;
- known visited/explored state exposed in the ordinary observation.

It never reaches `World`.

### `Chronicle`

Immutable recorded events, reason edges, propagation records that are defined as history, and the typed event ABI.

### `Truth`

A deliberately small read-only objective projection used by observation rules. This is not “arbitrary access to `World`”. Every exposed truth relation is registered as part of the Story ABI and must justify why narrative recognition needs it.

### `StoryGraph`

Completed derived story matches and their typed role/evidence bindings.

This capability is never available to offers.

### `SystemActions`

Future event-storylet output constructors for game-layer actors only.

## 8.2 Query capability declarations

Queries declare the strongest domain they require:

```text
view query trustworthy(actor: player, other: player) -> bool { ... }

history query prior_break(...) -> event<commitment_broken> { ... }

content query next_upgrade(...) -> upgrade { ... }
```

Cardinal infers the actual capability set from referenced relations and rejects mismatches.

A `view query` that references `truth.player_location` is an error even if no current caller is an offer.

## 8.3 Transitive checking

If:

```text
view query a(...) { b(...) }
view query b(...) { c(...) }
history query c(...) { ... }
```

then `a` fails compilation. Capability laundering through helper functions is impossible.

## 8.4 Future subjective story interpretation

A later extension may introduce:

```text
memory query ...
```

operating on a particular actor's remembered events rather than the global chronicle.

That is intentionally not part of v1. Global story matches must never automatically become player beliefs.

---

# 9. The Story ABI

The language needs a stable semantic interface to the simulation. It must not know Rust field offsets, `actors[0]`, or overloaded meanings of `value`.

This interface is the **Story ABI**.

The ABI has three parts:

1. the View ABI;
2. the Content ABI;
3. the Chronicle/Narrative ABI.

## 9.1 Principle: primitives are boring

A native ABI relation should expose something that already exists, not encode a new narrative interpretation.

Good native primitives:

```text
relationship(actor, other)
belief(actor, fact_key)
inventory_entry(actor, ...)
event reason edges
upgrade recipe requirements
player current career
```

Bad native primitives:

```text
is_trustworthy
is_a_tragic_hero
needs_material
is_information_broker
betrayed_friend
```

The latter are Story queries.

## 9.2 View ABI: initial relation catalog

The exact names may shift, but v1 needs at least these semantic operations.

```text
self(actor) -> self_status
here(actor) -> location
present(actor) -> rows<perceived_player>
relationship(actor, other) -> option<relationship_status>
beliefs(actor) -> bounded indexed relation<belief_status>
belief(actor, fact_key<T>) -> option<belief<T>>
inventory(actor) -> bounded relation<inventory_entry>
commitments(actor) -> bounded relation<commitment_status>
intention(actor) -> option<intention_status>
intention_steps(actor) -> bounded relation<intention_step>
party(actor) -> option<party_status>
raid(actor) -> option<raid_status>
```

A belief retains at least:

```text
value
confidence
learned_time
source
hops if already represented subjectively
```

Fact constructors are generated from authored fact schemas. Instead of manually forming numeric `(kind, a, b)` tuples, Story source writes typed expressions such as:

```text
player_occupation(candidate)
player_alive(candidate)
location_exists(location)
zone_danger(location)
raid_organizer(boss)
```

The compiler knows the argument and value types from the world content.

## 9.3 Content ABI

Representative operations:

```text
item(kind)
location(id)
career(name)
boss(id)
active_bosses()
upgrades()
next_upgrade_for(kind, plus)
recipe_needs(upgrade)
item_sell_price(kind)
location_safe(location)
```

Content relations may scan authored tables because their cardinality is known exactly at compile time. Cardinal includes that cardinality in cost analysis.

## 9.4 Chronicle/Narrative ABI

The existing compact `ChronicleEvent` can remain physically compact. Story source, however, sees typed semantic fields.

Chronicle declarations gain schema metadata sufficient to name actor roles and overloaded fields.

Illustrative KDL:

```kdl
chronicle "commitment-broken" {
    actor-role "breaker"
    actor-role "counterparty" optional=#true
    reference-field "commitment" type="commitment"
    significance 900
    template "{p0} broke faith at {loc}: {reasons}."
}

chronicle "career-change" {
    actor-role "player"
    value-field "career" type="career"
    significance 500
    template "..."
}

chronicle "party-hunt" {
    actor-group "participants" min=1 max=6
    significance 300
    template "..."
}
```

Story source then sees:

```text
broken.breaker
broken.counterparty
broken.commitment
career_change.player
career_change.career
hunt.participants
```

not `actors[0]`, `actors[1]`, and `value`.

### ABI validation

Every emitter of a story-visible chronicle kind must have tests proving that emitted records satisfy the declared role cardinality and field type.

Eventually, all chronicle kinds should carry semantic schemas, even if no current story uses them.

## 9.5 Reason and causality relations

Built-in history relations:

```text
direct_cause(parent, child)
causal_ancestor(parent, child)
reason_event(child, parent, weight)
reason_belief(child, fact_key, weight)
```

`causal_ancestor` follows only recorded causal event references according to the same canonical rules as `worldlab why`.

## 9.6 Propagation history

Knowledge propagation is narrative history and must be queryable without reading final belief state.

V1 may expose the existing propagation ledger directly:

```text
propagation(
    learner,
    fact_key,
    value,
    confidence,
    source,
    hops,
    time
)
```

Longer term, story-relevant propagation fields should be reflected directly in the typed `fact_learned` event ABI so patterns need fewer cross-ledger joins.

## 9.7 Historical projections

Some objective state may be reconstructed at an event time from recorded transitions.

Each such projection is explicitly registered:

```text
career_at(player, event) -> option<career>
alive_at(player, event) -> bool
location_at(player, event) -> option<location>
relationship_band_at(player, other, event) -> option<band> // once band transitions are recorded
```

No generic `world_at(time)` API exists.

---

# 10. Queries

Queries are pure, typed, relational functions. They cannot mutate state or emit acts.

A query's result is a scalar, optional scalar, or bounded relation.

## 10.1 Example: trustworthy

```text
view query trustworthy(actor: player, other: player) -> bool {
    let edge = relationship(actor, other)
    return edge is none or edge.trust >= 0
}
```

## 10.2 Example: known occupation

```text
view query known_career(actor: player, other: player) -> option<career> {
    if actor == other {
        return some self(actor).career
    }

    let held = belief(actor, player_occupation(other))
    require held is some
    require held.confidence >= tuning.assumption_confidence
    return some held.value
}
```

The actor's own career comes from their own subjective state. Another player's career comes from the actor's belief.

## 10.3 Example: known smith candidates

```text
view query known_smiths(actor: player) -> rows<player, 64> {
    from candidate in known_players(actor)
    where known_career(actor, candidate) == some career("smith")
    select candidate
}
```

`known_players` itself is authored:

```text
view query known_players(actor: player) -> rows<player, 128> {
    union
        select p.player from p in present(actor)
        select r.player from r in relationships(actor) where r.friend
    distinct
    where candidate != actor
    where not believed_dead(actor, candidate)
    order by candidate
}
```

The actual bound must be derived from `Observation` limits or a structural cap; the placeholder numbers above are illustrative.

## 10.4 Example: upgrade shortfall

```text
view query missing_upgrade_material(actor: player)
    -> option<record { material: item_kind, missing: quantity, upgrade: upgrade }> {

    require self(actor).weapon is some
    let weapon = self(actor).weapon.value

    require next_upgrade_for(weapon.kind, weapon.plus) is some
    let upgrade = next_upgrade_for(weapon.kind, weapon.plus).value

    from need in recipe_needs(upgrade)
    let held = sum entry.qty
        from entry in inventory(actor)
        where entry.kind == need.kind and entry.item is none

    let missing = saturating_sub(need.qty, held)
    where missing > 0
    order by need.source_order
    first

    return some { material: need.kind, missing, upgrade }
}
```

This replaces a story-specific Rust helper with explicit content logic.

## 10.5 Query composition

Queries may call queries of equal or weaker capability.

The query call graph must be acyclic in v1. Recursive relational rules are rejected.

This avoids both runtime fixpoint machinery and difficult static cost analysis.

---

# 11. Relational operators

The language needs enough relational power to express the observed corpus without becoming a general database language.

V1 includes:

```text
from x in relation(...)
where predicate
select expression
let name = expression
exists query
not exists query
distinct
order by ...
first
take N
count
count distinct
sum
min
max
union
```

Joins arise from shared typed variables and equality constraints.

There is no unrestricted `GROUP BY`; aggregate storylets have dedicated keyed-state semantics described later.

## 11.1 Range restriction

Every variable must be introduced from:

- a top-level parameter;
- an event field;
- a bounded relation reached from already-bound variables;
- an authored content table with known compile-time size;
- a story match reached from an indexed story relation.

A variable may not appear from nowhere in a predicate and cause an implicit full-domain search.

## 11.2 Negation

Negation is stratified and range-restricted.

Valid:

```text
not exists open_commitment(actor, counterparty, proposal_kind)
```

where all key variables are already bound.

Invalid:

```text
not exists player p where ...
```

if that requires scanning the full population without an anchored access path.

---

# 12. Offer declarations

An `offer` is a subjective query that produces a typed opportunity and one protocol act.

General shape:

```text
offer name(actor: player) {
    require ...

    let ...

    choose role: type
        from source_query(...)
        where ...

    emit ...

    weight 500
    cooldown 1d
    present name
}
```

## 12.1 Actor binding

`actor` is always precast to the deciding player. Offer source cannot replace or enumerate the actor.

## 12.2 Role choice

A `choose` declaration introduces a cast role.

```text
choose counterparty: player
    from nearby_players(actor)
    where trustworthy(actor, counterparty)
```

V1 preserves the existing structural limits:

- at most three chosen player roles in addition to actor;
- each role source is capped at 16 candidates after deterministic fair sampling when necessary;
- at most 64 complete opportunities per offer declaration;
- chosen player roles are distinct unless a future syntax explicitly allows aliasing.

### Sampling semantics

The source query is evaluated first into canonical order.

If it exceeds the role cap, the runtime fairly samples 16 candidates using the keyed Storylet RNG stream, then restores canonical ID order.

Role-local `where` clauses are tested *after* this cap. Rejected sampled candidates are not replaced. This preserves current semantics and makes the cost model simple.

If an author wants a condition applied before sampling, it belongs in the source query itself.

This distinction is visible in `cardinal story explain`.

## 12.3 Candidate RNG key

Sampling must not depend on unrelated random draws.

The logical key is:

```text
(seed, Storylet purpose, storylet_id, actor_id, simulation_time, role_name)
```

The implementation may encode the role name through a compiled stable site ID, but adding random work elsewhere must not shift a storylet's candidate sample.

During migration, exact compatibility with the current stream key takes precedence until differential tests are retired.

## 12.4 Emit

`emit` constructs an `Act` but performs no mutation.

Example:

```text
emit propose counterparty party_invite
```

Complex proposals use typed constructors:

```text
emit propose counterparty exchange {
    give col(payment)
    want items(material, qty)
    at self(actor).location
    window now .. now + 2d
}
```

All fields are type checked against `a2-protocol` semantics during compilation.

If a runtime expression needed to construct the act has no value, that candidate cast produces no opportunity.

## 12.5 Via and validation

Authors do not set `via`.

The runtime attaches the current `StoryletId` automatically.

When a controller submits an act with `via`, `apply` re-runs the corresponding offer against the sender's current view and confirms that the submitted act is one of its valid matches and not on cooldown.

This remains the anti-forgery boundary.

## 12.6 Cooldown

Offer cooldown starts only after the offered act is successfully applied, matching current behavior.

Default key:

```text
(storylet_id, all cast player role IDs in declaration order)
```

Future content may opt into an explicit key:

```text
cooldown 1d by (actor, counterparty, material)
```

but v1 migration uses the current cast-based key.

## 12.7 Scoring

The base `weight` remains authored metadata.

Existing consideration inputs may initially remain part of the offer scoring interface. A later campaign can decide whether the same expression language should replace method/consideration registry functions. Cardinal Story does not require that expansion to ship.

---

# 13. Observe declarations

An `observe` declaration recognizes an objective narrative pattern and produces `StoryMatch` records.

Two execution forms cover the current and expected corpus:

1. **sequence patterns**, matched around a final trigger event;
2. **keyed aggregate patterns**, updated incrementally by relevant events.

These are different compiler plans under one authoring language.

---

# 14. Sequence patterns

A sequence pattern is written in narrative order.

Example:

```text
observe broken_commitment_refusal(a: player, b: player) {
    first broken: commitment_broken {
        breaker: b
        counterparty: a
    }

    then refusal: commitment_refused {
        actor: a
        counterparty: b
    }
        because broken

    identity (a, b)
    evidence broken, refusal
    weight 800
    cooldown 1d
    present broken_commitment_refusal
}
```

## 14.1 Final-stage triggering

The source is written forward, but a complete pattern does not imply forward partial-state execution.

By default Cardinal compiles the last positive stage into the trigger.

For the example above:

```text
subscription: commitment_refused
on event:
    bind a, b from refusal
    traverse refusal's causal ancestors
    seek commitment_broken constrained by b, a
    emit match if found
```

No pool of unresolved broken promises is required merely to recognize completed refusals.

This is a central design rule:

> Complete recognition semantics and live partial-story tracking are separate concerns.

## 14.2 Temporal order

`first` / `then` imposes strict chronicle order.

Chronicle order is the deterministic tuple:

```text
(event.time, event.id)
```

Two events at the same simulation minute still have a defined order.

## 14.3 Causal operators

```text
because prior
```

requires `prior` to be a transitive recorded causal ancestor.

```text
directly because prior
```

requires a direct event reason edge.

```text
after prior
```

requires chronology only.

```text
within 14d of prior
```

adds a temporal bound but not causality.

Operators compose:

```text
then refusal ...
    because broken
    within 30d of broken
```

## 14.4 Negative event constraints

Intervening events are expressed directly:

```text
unless apology: apologized {
    actor: b
    target: a
}
    between broken and refusal
```

The final-trigger plan compiles this to an indexed anti-join over the interval.

If live partial tracking is enabled, the same negative stage can invalidate a thread while it is open.

## 14.5 Evidence

Every match declares or derives bounded evidence.

For simple sequences, stage events are the evidence.

```text
evidence broken, refusal
```

Evidence is ordered by chronicle order and deduplicated.

A pattern may include supporting events that are not cast roles, but evidence size must have a compile-time bound.

---

# 15. Historical state semantics

Temporal story languages frequently become subtly wrong by testing mutable properties against the final world state rather than the state at the moment of the relevant event.

Cardinal Story makes the distinction explicit.

## 15.1 Event payloads

Event payload fields are immutable and need no qualifier:

```text
refusal.actor
refusal.counterparty
broken.commitment
```

## 15.2 Current objective state

An observe rule must write `now` when consulting mutable objective truth:

```text
require now career(smith) == career("smith")
```

Bare `career(smith)` in an observe rule is rejected to prevent accidental temporal ambiguity.

## 15.3 Historical objective state

Historical projections use an event anchor:

```text
require at refusal career(a) == career("smith")
```

or:

```text
at refusal {
    require alive(a)
    require location(a) == refusal.location
}
```

This compiles only if those properties have registered historical projections.

## 15.4 Compile-time failure for unavailable history

Example:

```text
at refusal {
    require trust(a, b) < -200
}
```

If continuous trust history is not recorded, Cardinal reports:

```text
error: offers.story:42: historical projection `trust` is unavailable

`trust(a,b)` exists only in current relationship state.
Available historical relationship data:
  relationship_band_at(a,b,event)   // once band events are enabled

Cardinal will not substitute present-day trust for historical trust.
```

This is a feature, not a limitation to work around.

---

# 16. Keyed aggregate patterns

Some narrative recognitions are not event sequences. They recognize accumulation over time.

Examples:

- a smith has served at least five distinct players;
- a broker has sold information to at least five distinct buyers;
- the same three people have hunted together at least five times.

These compile to incremental keyed state rather than chronicle rescans.

## 16.1 Specialist smith

```text
observe specialist_smith(smith: player) {
    on service: one of upgrade, upgrade_success {
        smith: smith
        customer: customer
        where customer != smith
        where service.value > 0
    }

    accumulate customers = distinct customer
    accumulate events = evidence service reconstruct

    complete when count(customers) >= 5
    require now career(smith) == career("smith")

    identity (smith)
    weight 800
    cooldown 1d
    present specialist_smith
}
```

Conceptual runtime state:

```text
BTreeMap<PlayerId, DistinctSet<PlayerId>>
```

plus bounded evidence IDs.

No full-history scan is required after initial reconstruction.

## 16.2 Information broker

```text
observe information_broker(broker: player) {
    on sale: one of fact_sold, guide_sold {
        seller: broker
        buyer: customer
        where customer != broker
    }

    accumulate customers = distinct customer
    accumulate events = evidence sale reconstruct

    complete when count(customers) >= 5

    identity (broker)
    weight 800
    cooldown 1d
    present information_broker
}
```

## 16.3 Recurring party core

```text
observe recurring_party(core: group<player, 3, 3>) {
    on hunt: party_hunt {
        participants contains core
    }

    accumulate hunts = evidence distinct hunt reconstruct
    complete when count(hunts) >= 5

    identity unordered(core)
    weight 800
    cooldown 1d
    present recurring_party
}
```

A party is already structurally small. The compiler can legally generate canonical three-member subsets of each hunt's participant group.

The subset operation is permitted because its maximum input cardinality is known and low. An equivalent operation over the full player population would be rejected.

## 16.4 Threshold crossing semantics

For a **monotonic** aggregate pattern, the natural completion point is the event that first makes its completion condition true. A later qualifying event does not create a new match unless the pattern explicitly declares repetition behavior. Observe cooldown and identity then control later milestones.

Not every current detector is monotonic. A pattern that contains an explicit `now` condition can become false later. `specialist_smith`, for example, currently depends on the player's career in the world state at the time recognition is requested. A player may cross the five-customer threshold as a Smith and later change career. Treating the threshold crossing as an irreversible story match would therefore change existing semantics.

Cardinal classifies such a rule as a **snapshot pattern**:

- its aggregate state is maintained incrementally;
- its current match set is a pure function of the current history prefix plus the explicitly requested `now` state;
- relevant truth-transition events invalidate/re-evaluate the snapshot result;
- it is not automatically latched into permanent StoryGraph history;
- it is not eligible for live partial-thread tracking unless the author explicitly defines a monotonic/latching interpretation.

This allows exact migration of `specialist_smith` while making the semantic issue visible. If the project later decides that “became a specialist smith” should be a permanent milestone recognized at threshold crossing, that is an authored narrative change, not a compiler accident.

## 16.5 Aggregate evidence and reconstruction

Recognition state should not retain an ever-growing vector of every supporting event merely because a debugging command may later want to print them. Aggregate plans therefore separate **sufficient recognition state** from **materialized evidence**.

`evidence ... reconstruct` means the live plan stores only what it needs to decide the pattern (for example, up to the threshold number of distinct customers plus counters/keys). The StoryMatch stores the canonical identity, completion event, and an evidence recipe. `worldlab stories`, biography analysis, or a debug command can materialize the full supporting event list later through the same indexed history relations.

Reconstruction must be deterministic and must return the same evidence set as retrospective evaluation. The migration harness compares the materialized evidence, not the size of the live cache.

A pattern may instead request bounded retained evidence explicitly when live presentation needs it, for example `evidence recent service max 8`. The bound is part of the pattern semantics.

For exact migration of current behavior, Cardinal must reproduce current candidate/match timing and materialized evidence before changing these policies.

---

# 17. Story identity, deduplication, and cooldown

Narrative identity is not always identical to event identity.

A pattern therefore declares an identity tuple:

```text
identity (a, b)
```

or:

```text
identity unordered(core)
```

This has three uses:

1. canonical story identity for deduplication;
2. optional live-thread coalescing;
3. default director novelty grouping.

It does **not** silently replace the observe cooldown key during migration.

## 17.1 Canonicalization

`unordered(group)` sorts by typed ID.

All identity tuples have a deterministic binary encoding.

## 17.2 Observe cooldown

Observe cooldown suppresses repeated emitted matches after a candidate is recognized.

Default migration key:

```text
(storylet_id, current actor/cast vector)
```

A future explicit syntax may refine it, but any behavior change must be judged as narrative behavior rather than hidden in the compiler migration.

---

# 18. Story Graph

Completed observation matches should not be written back into the authoritative world chronicle.

They form a separate deterministic **Story Graph**.

```text
Simulation Chronicle            Story Graph
--------------------            -----------
objective events  ───────────►  StoryMatch
reason edges                    match-to-event evidence edges
belief propagation              match-to-match composition edges
commitments                     StoryThread (derived, optional)
battles                         narrative identity / tags / spans
```

The graph is derived from the world history and StoryProgram.

Deleting it cannot alter a simulation outcome.

## 18.1 Persistent matches versus snapshot matches

A monotonic observation produces persistent `StoryMatch` records: once its recorded historical conditions are true, later history cannot make that past match false.

An observation that reads explicit `now` truth is a snapshot pattern (§16.4). Its result lives in a separately identified current-match view and may appear or disappear as objective state changes. It is still deterministic derived data, but it is not silently assigned the semantics of a permanent historical milestone.

This distinction prevents a common category error: “currently satisfies a role/state label” and “historically became that thing” are not the same story primitive.

## 18.2 StoryMatch

Conceptual shape:

```rust
StoryMatch {
    id: StoryMatchId,
    storylet: StoryletId,
    completed_at: SimTime,
    span_start: SimTime,
    span_end: SimTime,
    bindings: Vec<TypedBinding>,
    evidence: SmallVec<EventId>,
    parents: SmallVec<StoryMatchId>,
}
```

The concrete runtime representation should use dense IDs and pattern-specific compact binding layouts rather than dynamically typed heap objects.

## 18.3 Match IDs

`StoryMatchId` is assigned deterministically in completion order. Candidates completing on the same event are sorted by:

```text
(completion event, storylet ID, canonical identity, canonical binding tuple)
```

A rebuild from the same history produces identical IDs.

## 18.4 Persistence

The Story Graph is a cache/artifact, not authoritative world state.

A run may persist it in `story-log.bin` for fast inspection, but loading may always discard and rebuild it from:

```text
content fingerprint + chronicle + required recorded ledgers
```

A stale story log must never prevent a valid world snapshot from loading.

---

# 19. Pattern composition

A completed story can participate in a larger story.

Example:

```text
observe reciprocal_revenge(a: player, b: player) {
    first first_revenge: story revenge {
        avenger: a
        victim: b
    }

    then second_revenge: story revenge {
        avenger: b
        victim: a
    }
        after first_revenge

    require second_revenge.offense_event == first_revenge.payback_event

    identity unordered(a, b)
    evidence stories first_revenge, second_revenge
    present reciprocal_revenge
}
```

## 19.1 Strata

Story dependencies form a DAG.

Cardinal topologically sorts observation patterns by story dependency.

Recursive story definitions are rejected in v1.

This keeps evaluation deterministic and avoids a general fixpoint engine.

## 19.2 Evidence provenance

A higher-order match keeps parent StoryMatch IDs and can derive its raw event evidence as the stable union of parent evidence plus directly referenced events.

The distinction remains inspectable:

```text
this story is supported by story S14 and S21
S14 is supported by events #100, #121
S21 is supported by events #121, #188
```

---

# 20. Live StoryThreads

Completed matching is enough for biography generation. A future director benefits from recognizing unfinished stories.

Cardinal Story therefore defines optional **thread tracking** as a projection of a sequence pattern.

It does not change whether a completed pattern is true.

## 20.1 Example

```text
observe broken_commitment_refusal(a: player, b: player) {
    first broken: commitment_broken { ... }
    then refusal: commitment_refused { ... } because broken

    track partials {
        identity (a, b)
        expose after broken
        stale after 30d
        coalesce latest
    }

    ...
}
```

The complete pattern may still recognize a refusal caused by an older break if its semantic rules permit it. The director-facing open thread is merely considered stale after 30 days.

This cleanly separates:

- **truth of completed recognition**;
- **usefulness of an unresolved situation for live dramaturgy**.

## 20.2 Thread lifecycle

A thread is one of:

```text
open
completed
invalidated
stale
```

A tracked incoming event can:

- create a thread;
- advance a thread;
- fork a thread if the pattern explicitly allows alternatives;
- invalidate it through an `unless` condition;
- complete it;
- cause it to become stale by deadline.

## 20.3 Boundedness requirements

A tracked pattern must statically bound its live state.

Cardinal requires:

- an explicit `identity`;
- an explicit coalescing or per-identity instance limit;
- a stale/expiry policy unless the compiler can prove a fixed single state per finite identity;
- bounded evidence retention.

An unbounded “keep every partial instance forever” policy is not available.

## 20.4 Coalescing policies

V1 needs only:

```text
coalesce latest
coalesce earliest
instances max N
```

where `N` is a small compile-time integer.

More sophisticated thread heuristics can wait for evidence from real content.

---

# 21. The future director boundary

The director is outside the core Story language but StoryProgram is designed to feed it.

The director receives:

```text
new significant chronicle events
completed StoryMatches
StoryThread transitions
story identity/tags/weight
relevance relationships to the human
```

It may choose presentation channels such as:

- journal;
- town board;
- Monument of Life;
- music or UI emphasis;
- selecting which simulation-produced conversation to foreground;
- biography/chapter construction.

It may not create a player speech act, alter beliefs, or change world state merely because a story would be better if it did.

## 21.1 Ranking is not recognition

A pattern says:

```text
this is an instance of a broken-promise refusal
```

A ranking system says:

```text
this instance matters to this player right now
```

Those must remain separate.

Future ranking features may combine:

- authored weight;
- relevance to the human;
- recency;
- novelty relative to already surfaced stories;
- unresolved thread tension;
- rarity/unexpectedness measured from batch statistics;
- pacing/channel constraints.

The Story language should not hard-code one director policy into pattern semantics.

---

# 22. Event storylets: future semantics

The existing architecture reserves a third storylet kind: authored game-system events.

Cardinal Story should make room for them without implementing them in the first language migration.

Future shape:

```text
event storylet rare_field_boss {
    when ... objective bounded condition ...

    emit system.spawn_monster(...)

    cooldown 14d by floor
    authored_cause rare_field_boss
}
```

Rules:

1. event storylets use objective truth;
2. all effects are explicit typed `SystemAction` constructors;
3. there is no arbitrary `set` or direct mutation API;
4. every intervention records an authored causal event in the chronicle;
5. randomness uses a dedicated keyed Storylet stream;
6. event storylets cannot write player beliefs, relationships, goals, inventory, or careers directly;
7. an intervention must enter the world through a game-layer actor/mechanism that the simulation already models.

This preserves the difference between “Cardinal spawned a field boss” and “the narrative layer secretly made Haru hate Ren because the plot needed conflict.”

---

# 23. Native intrinsics

A real DSL still needs a tiny host function surface.

The rule is:

> An intrinsic may expose an existing mechanical calculation that is reusable across systems. It must not encode the meaning of one storylet.

Reasonable examples:

```text
topic_score(actor, belief)
route_reachable_under_view(actor, destination)
protocol proposal/act constructors
fixed-point arithmetic helpers
canonical subset enumeration for small bounded groups
```

Bad examples:

```text
needs_material(actor)
can_have_tragic_reunion(a,b)
is_specialist_smith(player)
```

## 23.1 Intrinsic review checklist

A new intrinsic is acceptable only if all are true:

- it is pure;
- it has a precise capability requirement;
- it is deterministic;
- its cost is known;
- it represents mechanics already owned by another system rather than narrative meaning;
- at least two plausible content definitions could reuse it;
- implementing it in Story source would either duplicate engine semantics or require unavailable low-level data.

The compiler owns one typed intrinsic registry. Story source never calls Rust by arbitrary string name.

---

# 24. Boundedness and cost model

This language lives or dies on refusing expressive but dangerous queries.

Cardinal produces a static plan and a cost summary for every query/storylet.

## 24.1 Offer cost model

Every `choose` source has a maximum source cardinality or an explicit structural cap.

Example explanation:

```text
smith_asks_material

anchor:
  actor: fixed                                      1

bindings:
  shortfall: next_upgrade -> recipe_need            <= 8
  counterparty source: nearby_players(actor)        dynamic, sampled to 16
  counterparty filter: trustworthy                  O(1) indexed relationship lookup

maximum complete casts before global storylet cap: 16
storylet opportunity cap: 64
unbounded joins: none
```

## 24.2 Rejecting a cross-product

Source:

```text
choose a from all_players()
choose b from all_players()
```

Diagnostic:

```text
error[E241]: unbounded story query

`b` is introduced from an unbounded population domain after `a`.
At the target population of 10,000 players this plan admits 100,000,000 bindings.

Bind `b` through an indexed relation from one of:
  actor
  a
or introduce an explicit structurally bounded source.
```

There is no `allow_expensive=true` escape hatch.

## 24.3 Observe cost model

Sequence patterns are keyed by the final trigger event kind.

For each trigger Cardinal reports the candidate retrieval plan.

Example:

```text
broken_commitment_refusal

trigger:
  commitment_refused

on trigger:
  bind a,b                           O(1)
  traverse recorded causal ancestors bounded by event reason DAG
  filter kind=commitment_broken      indexed / chain local
  filter breaker=b, counterparty=a   O(1) fields

full chronicle scan: no
live partial state required: no
```

## 24.4 Aggregate state cost

Cardinal reports:

- key shape;
- maximum value size per key;
- event kinds that update it;
- worst-case key cardinality given declared entity domains;
- evidence retention.

If a keyed aggregate implies a dense pairwise table over all 10,000 players, it is rejected unless updates are sparse and storage is materialized only for observed keys with an explicit global bound.

## 24.5 Runtime budgets

The compiler's proof should be the primary defense. Runtime counters are secondary assertions used to catch compiler/runtime bugs.

A production run must not change semantic results because a wall-clock budget was exceeded.

---

# 25. Determinism rules

Cardinal Story follows the repository's existing determinism standard.

## 25.1 Ordering

All relation results have canonical order.

All joins define output ordering.

All aggregate maps use sorted structures or ID-indexed vectors.

All ties end in ascending canonical typed-ID order unless an authored stronger tie-break exists.

## 25.2 Randomness

Only operations whose semantics explicitly include fair sampling use RNG.

Random draws come from keyed in-house streams.

Observe recognition should normally use no randomness at all.

## 25.3 Arithmetic

No float tokens or float IR types.

Division uses existing fixed helpers and documented floor semantics.

## 25.4 Parallelism

Native implementations may evaluate independent story triggers or offer query branches in parallel against frozen input.

Results are collected and applied to derived state in deterministic canonical order.

The browser/WASM implementation can remain single-threaded and must agree on derived story output where that output is checked.

---

# 26. StoryIR

Source syntax must not leak into runtime architecture.

Cardinal lowers Story source to a compact typed IR.

Conceptual pack structures:

```text
StoryProgram
  version
  queries[]
  offers[]
  observations[]
  event_schemas[]
  relation_catalog_version
```

## 26.1 QueryPlan

Conceptual operations:

```text
Input
IndexLookup
BoundedScan
Filter
Project
Join
AntiJoin
Union
Distinct
Sort
Take
Aggregate
CallQuery
```

The runtime does not interpret source expressions or strings.

Names resolve to dense IDs.

## 26.2 Expressions

Scalar expressions compile to a small typed expression tape or compact AST.

Possible operations:

```text
LoadBinding
LoadField
Const
Eq / Lt / ...
And / Or / Not
CheckedAdd / CheckedSub / Mul
MulPermille
Min / Max
Option tests
IntrinsicCall
ConstructProtocolValue
```

There is no dynamic dispatch by authored string.

## 26.3 OfferPlan

Contains:

```text
storylet ID
actor preconditions
local bindings
role source plans
role post-filters
act construction expression
base weight / consideration references
cooldown metadata
presentation key
cost metadata in debug builds/tools
```

## 26.4 ObservePlan

One of:

```text
SequencePlan
AggregatePlan
StoryCompositionPlan
```

Each plan lists its trigger kinds so runtime dispatch is event-indexed.

## 26.5 Source maps

Cardinal retains source spans during compilation and can optionally include compact debug maps in development artifacts.

Runtime semantic behavior never depends on source paths, whitespace, or comments.

Compiler diagnostics should name original source locations.

---

# 27. Runtime architecture

## 27.1 Subjective runtime

Recommended module boundary:

```text
a2-sim::story::offer
  evaluate_offer(actor_view, storylet_id)
  evaluate_all_offers(actor_view)
  validate_via(actor_view, storylet_id, submitted_act)
```

It consumes borrowed `AgentView`, `Content`, and compiled StoryProgram.

It must not import or receive `World`.

## 27.2 Objective runtime

Recognition logic should move out of ad-hoc `a2-analysis::stories` detectors into a reusable Story runtime that can operate incrementally or rebuild from a run.

Possible placement:

```text
a2-analysis::story_runtime
```

initially, because observe output remains non-causal analysis.

When the live observer/director needs it during simulation, extract a small `a2-story` crate or similarly clean module shared by worldlab and the browser observer. Do not move objective story state into `a2-sim` merely for convenience if simulation logic cannot read it.

## 27.3 Rebuild

The objective runtime supports:

```text
StoryRuntime::rebuild(content, chronicle, propagation, projections)
```

and:

```text
StoryRuntime::push_event(event, ...)
```

The two paths must produce identical StoryGraph state.

A determinism/conformance test compares batch rebuild with event-by-event incremental execution.

---

# 28. Diagnostics and authoring tools

The language should be easier to debug than the Rust it replaces.

## 28.1 `cardinal story check`

Compiles Story source and reports language, type, capability, reference, boundedness, and cost errors without building the full pack when possible.

```text
cargo run -p a2-cardinal -- story-check content
```

Exact CLI spelling may follow existing command style.

## 28.2 `cardinal story explain`

```text
cardinal story-explain content broken_commitment_refusal
```

Example output:

```text
observe broken_commitment_refusal
capabilities: Chronicle, Content

trigger:
  commitment_refused

bindings:
  a <- refusal.actor
  b <- refusal.counterparty

candidate search for `broken`:
  domain: causal ancestors of refusal
  kind: commitment_broken
  constraints:
    breaker == b
    counterparty == a

identity: (a,b)
evidence: [broken, refusal]
cooldown: 1d

full chronicle scan: no
live partial state: none
```

## 28.3 `worldlab stories why-not`

This is a first-class requirement.

```text
worldlab stories <RUN> why-not broken_commitment_refusal \
  --bind a=Haru --bind b=Ren
```

Possible output:

```text
candidate completion:
  #1881 commitment-refused Haru -> Ren

clauses:
  ✓ refusal.actor == Haru
  ✓ refusal.counterparty == Ren
  ✗ no causal ancestor matched commitment_broken {
        breaker: Ren
        counterparty: Haru
    }

nearest rejected ancestor:
  #711 commitment-broken Ren -> Mei
  rejected: counterparty Mei != Haru
```

The implementation evaluates plan clauses independently with supplied partial bindings and reports the first or most informative failure.

## 28.4 `worldlab stories probe`

Allows inspecting all candidate bindings for one trigger event:

```text
worldlab stories <RUN> probe broken_commitment_refusal --event 1881
```

## 28.5 Thread trace

```text
worldlab stories <RUN> thread <id>
```

shows:

```text
opened by #8172
advanced by #9011
invalidated by #9100
```

with source clauses and bindings.

## 28.6 Cost inventory

`a2-cardinal inventory` should eventually include Story cost summaries so structural growth is reviewable in CI diffs.

---

# 29. Authoring workflow

A good story pattern should normally be discovered from histories rather than written first and then forcing the simulation to satisfy it.

Recommended loop:

1. run batches;
2. inspect biographies, chronicle, causal `why`, and surprising repeated structures;
3. describe the recurring structure as a Story pattern;
4. run the pattern across existing saved runs;
5. inspect true positives and false positives with `why-not`/`probe`;
6. refine the pattern;
7. only then decide whether the underlying simulation lacks a causal mechanism worth adding.

This preserves the project's principle:

> simulate causes, not desired outcomes.

Story patterns should follow emergence, not become a disguised checklist that the simulation is engineered to satisfy.

---

# 30. Future visual and example-driven authoring

The textual DSL should not be the only possible frontend forever.

The compiler should expose a serializable canonical AST so future authoring surfaces can generate the same program:

```text
text .story ─────────┐
                     │
visual pattern graph ├──► canonical Story AST ─► type/cost compiler ─► StoryIR
                     │
example-driven tool ─┘
```

## 30.1 Visual graph

Temporal stages, causal edges, negative intervals, and role unification are naturally graph-shaped.

The future observer UI could let an author select real events from a run and construct a pattern visually while showing the compiled textual form.

This is not a v1 deliverable.

## 30.2 Example-driven synthesis

A later tool could accept positive and negative event sequences and propose candidate Story queries.

Generated patterns are suggestions only. They must compile through the same capability and cost checker and be reviewed like handwritten source.

No generated program gets an execution privilege that authored source lacks.

---

# 31. Current offer corpus translated

The following translations are design targets. Exact identifier names may change, but every current semantic dependency must become explicit in Story source or a justified generic intrinsic before the old Rust implementation is removed.

Shared authored helpers are shown first.

## 31.1 Shared view library

```text
view query believed_dead(actor: player, other: player) -> bool {
    let held = belief(actor, player_alive(other))
    return held is some
        and held.confidence >= tuning.assumption_confidence
        and held.value == false
}

view query trustworthy(actor: player, other: player) -> bool {
    let edge = relationship(actor, other)
    return edge is none or edge.trust >= 0
}

view query loyal(actor: player) -> bool {
    return self(actor).trait("loyalty") >= tuning.offer_trait_threshold
}

view query bold(actor: player) -> bool {
    return self(actor).trait("boldness") >= tuning.offer_trait_threshold
}

view query known_career(actor: player, other: player) -> option<career> {
    if actor == other {
        return some self(actor).career
    }
    let held = belief(actor, player_occupation(other))
    require held is some
    require held.confidence >= tuning.assumption_confidence
    return some held.value
}

view query known_players(actor: player) -> rows<player, bounded> {
    union
        select p.player from p in present(actor)
        select r.player from r in relationships(actor) where r.friend
    distinct
    where candidate != actor
    where not believed_dead(actor, candidate)
    order by candidate
}

view query nearby_players(actor: player) -> rows<player, bounded> {
    from p in present(actor)
    where p.player != actor
    where not believed_dead(actor, p.player)
    select p.player
    distinct
    order by p.player
}

view query friends(actor: player) -> rows<player, bounded> {
    from r in relationships(actor)
    where r.friend
    where r.player != actor
    where not believed_dead(actor, r.player)
    select r.player
    distinct
    order by r.player
}

view query known_smiths(actor: player) -> rows<player, bounded> {
    from p in known_players(actor)
    where known_career(actor, p) == some career("smith")
    select p
}

view query known_buyers(actor: player) -> rows<player, bounded> {
    from p in known_players(actor)
    let career = known_career(actor, p)
    where career == some career("smith") or career == some career("merchant")
    select p
}
```

### Known boss

```text
view query known_boss(actor: player) -> option<boss> {
    from b in active_bosses()
    let held = belief(actor, location_exists(b.location))
    where held is some
    where held.confidence >= tuning.assumption_confidence
    where held.value == true
    order by b.id
    first
    return some b
}
```

### Desired destination

```text
view query desired_destination(actor: player) -> option<location> {
    from step in remaining_intention_steps(actor)
    where step.action is travel
    order by step.index
    first
    return some step.action.to
}
```

### Needs escort

```text
view query needs_escort(actor: player) -> bool {
    require party(actor) is none
    require desired_destination(actor) is some
    let destination = desired_destination(actor).value
    let danger = belief(actor, zone_danger(destination))
    return danger is some
        and danger.confidence >= tuning.assumption_confidence
        and danger.value > self(actor).level
}
```

### Missing material and upgrade readiness

Use the query in §10.4 plus:

```text
view query needs_upgrade(actor: player) -> bool {
    require self(actor).weapon is some
    let w = self(actor).weapon.value
    return next_upgrade_for(w.kind, w.plus) is some
}

view query has_all_upgrade_materials(actor: player, upgrade: upgrade) -> bool {
    return every need in recipe_needs(upgrade) {
        held_quantity(actor, need.kind) >= need.qty
    }
}
```

The surface `every` form is optional sugar; it must compile to bounded recipe-row checks, not a general loop.

### Valuable beliefs

```text
view query valuable_beliefs(actor: player) -> rows<belief, bounded> {
    from held in beliefs(actor)
    where held.confidence >= tuning.assumption_confidence
    where fact_schema(held.key).price > 0
    order by fact_schema(held.key).news desc,
             held.key.kind,
             held.key.args
    select held
}
```

### Open same-kind proposal

```text
view query already_offered(
    actor: player,
    to: player,
    kind: proposal_kind
) -> bool {
    return exists c in commitments(actor)
        where c.proposer == actor
          and c.recipient == to
          and c.state in { proposed, accepted, active }
          and c.proposal.kind == kind
}
```

This preserves the current discriminant-based duplicate suppression.

## 31.2 `invite_hunting_party`

```text
offer invite_hunting_party(actor: player) {
    require needs_party(actor)

    choose counterparty: player
        from nearby_players(actor)
        where trustworthy(actor, counterparty)
        where willing_to_party(actor, counterparty)

    require not already_offered(actor, counterparty, party_invite)

    emit propose counterparty party_invite

    weight 500
    cooldown 1d
    present invite_hunting_party
}
```

`willing_to_party` must be migrated from its current general agent helper into either Story source or a justified reusable cognition intrinsic before this offer becomes fully story-defined.

## 31.3 `share_useful_discovery`

```text
offer share_useful_discovery(actor: player) {
    require tuning.gossip_facts > 0

    let shareable = beliefs(actor)
        where confidence >= tuning.assumption_confidence
        where fact_schema(key).news > 0
        order by topic_score(actor, this) desc,
                 key.kind,
                 key.args
        take tuning.gossip_facts

    require count(shareable) > 0

    choose counterparty: player
        from friends(actor)

    emit tell counterparty shareable.keys as_held

    weight 500
    cooldown 1d
    present share_useful_discovery
}
```

`topic_score` is a plausible intrinsic because it is an existing reusable cognition calculation, not a story-specific predicate.

## 31.4 `broker_offers_fact`

```text
offer broker_offers_fact(actor: player) {
    require known_career(actor, actor) in {
        some career("broker"),
        some career("scout")
    }

    choose counterparty: player
        from known_buyers(actor)

    let held = valuable_beliefs(actor)
        where not previously_sold_fact_to(actor, counterparty, this.key)
        first

    require held is some

    let price = fact_schema(held.key).price

    emit propose counterparty exchange {
        give fact(held.key)
        want col(price)
        at self(actor).location
        window now .. now + 1d
    }

    weight 500
    cooldown 1d
    present broker_offers_fact
}
```

`previously_sold_fact_to` is a view query over kept commitments visible to the actor.

## 31.5 `hunter_sells_material`

```text
offer hunter_sells_material(actor: player) {
    let stack = inventory(actor)
        where item is none
        where qty > 0
        where item_def(kind).kind == material
        order by source_order
        first

    require stack is some

    choose counterparty: player
        from known_smiths(actor)
        where trustworthy(actor, counterparty)

    let qty = stack.qty
    let base = item_sell_price(stack.kind) * qty
    let amount = mul_permille(base, 800permille)

    require not already_offered(actor, counterparty, exchange)

    emit propose counterparty exchange {
        give items(stack.kind, qty)
        want col(amount)
        at self(actor).location
        window now .. now + 1d
    }

    weight 500
    cooldown 1d
    present hunter_sells_material
}
```

## 31.6 `smith_asks_material`

```text
offer smith_asks_material(actor: player) {
    require known_career(actor, actor) == some career("smith")

    let need = missing_upgrade_material(actor)
    require need is some

    choose counterparty: player
        from nearby_players(actor)
        where trustworthy(actor, counterparty)

    let qty = min(3, need.missing)
    let base = item_sell_price(need.material) * qty
    let amount = base

    require self(actor).col >= amount
    require not already_offered(actor, counterparty, exchange)

    emit propose counterparty exchange {
        give col(amount)
        want items(need.material, qty)
        at self(actor).location
        window now .. now + 2d
    }

    weight 500
    cooldown 1d
    present smith_asks_material
}
```

## 31.7 `meet_friend`

```text
offer meet_friend(actor: player) {
    require loyal(actor)

    choose counterparty: player
        from friends(actor)

    require not already_offered(actor, counterparty, meet)

    emit propose counterparty meet {
        at self(actor).location
        window now .. now + 1d
    }

    weight 500
    cooldown 1d
    present meet_friend
}
```

## 31.8 `ask_safe_escort`

```text
offer ask_safe_escort(actor: player) {
    require needs_escort(actor)
    let destination = desired_destination(actor).value

    choose counterparty: player
        from nearby_players(actor)
        where trustworthy(actor, counterparty)

    let payment = 100col
    require self(actor).col >= payment
    require not already_offered(actor, counterparty, escort)

    emit propose counterparty escort {
        to destination
        payment col(payment)
        window now .. now + 1d
    }

    weight 500
    cooldown 1d
    present ask_safe_escort
}
```

## 31.9 `commission_upgrade`

```text
offer commission_upgrade(actor: player) {
    require self(actor).weapon is some
    let weapon = self(actor).weapon.value

    require next_upgrade_for(weapon.kind, weapon.plus) is some
    let upgrade = next_upgrade_for(weapon.kind, weapon.plus).value

    require has_all_upgrade_materials(actor, upgrade)

    choose counterparty: player
        from known_smiths(actor)
        where trustworthy(actor, counterparty)

    let materials = bundle {
        for each need in recipe_needs(upgrade): items(need.kind, need.qty)
    }

    let base = sum need.qty * item_sell_price(need.kind)
        from need in recipe_needs(upgrade)

    require self(actor).col >= base
    require not already_offered(actor, counterparty, commission)

    emit propose counterparty commission {
        item weapon.item
        plus upgrade.plus
        materials materials
        payment col(base)
        at self(actor).location
        window now .. now + 2d
    }

    weight 500
    cooldown 1d
    present commission_upgrade
}
```

The `bundle` comprehension is bounded by authored recipe size and compiles to a fixed/small protocol-value constructor, not a general runtime loop.

## 31.10 `join_announced_raid`

```text
offer join_announced_raid(actor: player) {
    require known_career(actor, actor) == some career("frontliner")
    require known_boss(actor) is some
    let boss = known_boss(actor).value

    let organizer_belief = belief(actor, raid_organizer(boss))
    require organizer_belief is some
    require organizer_belief.confidence >= tuning.assumption_confidence
    let organizer = player(organizer_belief.value)

    choose counterparty: player
        from one(organizer)
        where organizer in known_players(actor)
        where trustworthy(actor, organizer)

    require not already_offered(actor, counterparty, raid_signup)

    emit propose counterparty raid_signup { boss boss }

    weight 500
    cooldown 1d
    present join_announced_raid
}
```

## 31.11 `make_new_friend`

```text
offer make_new_friend(actor: player) {
    require loyal(actor)

    choose counterparty: player
        from nearby_players(actor)
        where trustworthy(actor, counterparty)

    require not already_offered(actor, counterparty, friend)

    emit propose counterparty friend

    weight 500
    cooldown 1d
    present make_new_friend
}
```

## 31.12 `frontliner_organizes_raid`

```text
offer frontliner_organizes_raid(actor: player) {
    require known_career(actor, actor) == some career("frontliner")
    require location_safe(self(actor).location)
    require known_boss(actor) is some
    let boss = known_boss(actor).value

    require can_announce_raid(actor, boss)
    require not exists active_raid_signup_commitment(actor, boss)

    emit announce_raid {
        boss boss
        at self(actor).location
        window (now + 2d) .. (now + 2d + tuning.raid_grace_minutes)
    }

    weight 500
    cooldown 1d
    present frontliner_organizes_raid
}
```

`can_announce_raid` is currently intertwined with the agent deliberation model. The migration task is to decompose it into Story-visible subjective relations where possible. Any residual native intrinsic must pass the intrinsic review rule in §23 rather than preserving a story-specific function by convenience.

---

# 32. Current observe corpus translated

## 32.1 `specialist_smith`

Target semantics matching current behavior:

```text
observe specialist_smith(smith: player) {
    on service: one of upgrade_success, upgrade {
        smith: smith
        customer: customer
        where service.value > 0
        where customer != smith
    }

    accumulate customers = distinct customer
    accumulate events = evidence service reconstruct

    complete when count(customers) >= 5
    require now career(smith) == career("smith")

    identity (smith)
    weight 800
    cooldown 1d
    present specialist_smith
}
```

Differential migration tests determine the exact event-kind/anchor details needed to preserve existing output before any semantic cleanup.

## 32.2 `information_broker`

```text
observe information_broker(broker: player) {
    on sale: one of fact_sold, guide_sold {
        seller: broker
        buyer: customer
        where customer != broker
    }

    accumulate customers = distinct customer
    accumulate events = evidence sale reconstruct

    complete when count(customers) >= 5

    identity (broker)
    weight 800
    cooldown 1d
    present information_broker
}
```

## 32.3 `recurring_party`

```text
observe recurring_party(core: group<player, 3, 3>) {
    on hunt: party_hunt {
        participants contains core
    }

    accumulate hunts = evidence distinct hunt reconstruct
    complete when count(hunts) >= 5

    identity unordered(core)
    weight 800
    cooldown 1d
    present recurring_party
}
```

The runtime enumerates canonical 3-subsets from each actual party-hunt participant group; it never infers a party core from mere co-location.

## 32.4 `broken_commitment_refusal`

The typed Chronicle ABI should make the old actor-slot fallback unnecessary by naming the wronged party explicitly. During migration, the compatibility adapter must reproduce the current semantics from actor and commitment records.

```text
observe broken_commitment_refusal(a: player, b: player) {
    first broken: commitment_broken {
        breaker: b
        counterparty: a
    }

    then refusal: commitment_refused {
        actor: a
        counterparty: b
    }
        because broken

    evidence broken, refusal
    identity (a, b)
    weight 800
    cooldown 1d
    present broken_commitment_refusal
}
```

Current behavior requires the earlier break to be strictly earlier than the refusal and to lie in the refusal's recorded causal chain.

## 32.5 `death_caused_career_change`

```text
observe death_caused_career_change(player: player) {
    first loss: death {
        victim: dead_player
    }

    then change: career_change {
        player: player
    }
        because loss

    evidence loss, change
    identity (player, loss)
    weight 800
    cooldown 1d
    present death_caused_career_change
}
```

The current detector does not require the deceased player to have a particular relationship to the career-changing player; causality itself is the proof that the death mattered. The DSL should preserve that exact distinction.

## 32.6 `hidden_location_three_hops`

Migration form using the propagation ledger:

```text
observe hidden_location_three_hops(player: player, location: location) {
    on learned: propagation {
        learner: player
        key: location_exists(location)
        value: true
        hops: hops
        where hops >= 3
        where location_def(location).hidden
    }

    find evidence_event: fact_learned {
        learner: player
    }
        at learned.time
        where reason_belief(evidence_event, learned.key)
        latest

    evidence evidence_event
    identity (player, location)
    weight 800
    cooldown 1d
    present hidden_location_three_hops
}
```

Longer term, `fact_learned` should expose source/hops strongly enough that the separate propagation join disappears.

## 32.7 `low_risk_town_stayers` moves out of Story

The current detector asks a population-level statistical question:

- survived beyond day three;
- never appeared outside safe towns and the lowest field after day three;
- group size at least five;
- group mean boldness below population mean.

This is useful as an emergence/evaluation metric but is not a bounded narrative situation with a stable cast identity.

It should move to an explicit `worldlab` analysis metric/check and remain in MVP evaluation if desired.

This boundary is intentional. Cardinal Story must not become arbitrary population SQL because every evaluation statistic is called a “story.”

---

# 33. Migration plan

The language should replace the current implementation through differential, behavior-preserving steps.

## Phase 0 — Specification and conformance fixtures

Before runtime replacement:

- land this design document;
- define Story source fixtures for basic typing, capability errors, boundedness failures, sequence matching, aggregates, causality, historical projection errors, and deterministic ordering;
- define expected normalized AST/IR snapshots where useful;
- add a small language conformance corpus under `tests/story/`.

**Exit:** syntax and core semantics are testable independently of the current storylet corpus.

## Phase 1 — Parser, type system, Story ABI, and inert StoryIR

Build:

- tokenizer/parser;
- typed AST;
- name resolution against content definitions;
- fact constructors from fact schemas;
- capability checker;
- relation catalog;
- basic query planner;
- static cost diagnostics;
- StoryProgram serialization in the world pack.

Do not execute StoryIR in simulation yet.

Add semantic Chronicle ABI metadata for the events required by current observe detectors.

**Gate:** building the world pack with Story source is deterministic; no simulation behavior changes.

## Phase 2 — Observe migration

Implement objective Story runtime and rewrite:

- specialist smith;
- information broker;
- recurring party;
- broken commitment refusal;
- death-caused career change;
- hidden-location-three-hops.

Move low-risk town stayers to explicit analysis.

Run old and new detectors side by side across a substantial corpus of saved/batch runs.

For every pattern compare:

```text
pattern ID/name
cast
completion event/time
evidence IDs
cooldown-suppressed match set
```

**Exit:** exact agreement for all migrated recognitions, or every intentional difference is separately documented and judged. Then delete `OBSERVE_PREDICATES` and bespoke detector branches.

## Phase 3 — Offer query migration, Rust act builders retained

Move current:

- `VIEW_PREDICATES` semantics;
- `VIEW_SELECTORS` semantics;
- derived helper logic such as known career, known boss, upgrade shortfall;

into Story queries.

Keep `OfferKind` and Rust `build()` temporarily.

The Story runtime produces the same cast candidates and passes them to the old builder.

Differential test old versus new over randomized observations and large crowds.

Required equality:

```text
ordered opportunity set
cast
storylet ID
constructed Act
sampling behavior
cooldown availability
```

**Exit:** candidate/query semantics no longer depend on story-specific predicate/selector registry names.

## Phase 4 — Typed act construction

Implement protocol constructors in StoryIR and translate every current offer body.

Run old and new builders side by side.

**Exit:** byte-/value-equivalent opportunities for a wide fixture/property corpus; delete `OfferKind`, story-specific `build()` branches, `VIEW_PREDICATES`, and `VIEW_SELECTORS`.

At this point a genuinely new offer storylet requires no Rust unless it needs a new protocol act or a justified generic intrinsic.

## Phase 5 — Story Graph and live thread projection

Add:

- StoryMatch IDs;
- StoryGraph persistence/rebuild;
- optional `track partials`;
- thread diagnostics;
- story composition.

This phase changes what the analysis/observer can understand but must not alter simulation behavior.

**Gate:** turning story observation on/off produces identical world hashes.

## Phase 6 — Director integration

Feed StoryGraph/Thread output to the future observer/JRPG dramaturgy layer.

Presentation ranking, relevance, novelty, and pacing are designed and tested there.

This is explicitly outside the language migration gate.

---

# 34. Testing strategy

## 34.1 Compiler tests

Every semantic rule gets positive and negative fixtures:

- unknown names;
- wrong entity types;
- unit mismatch;
- capability violation;
- indirect capability violation through query calls;
- recursion cycle;
- unbound variable;
- unbounded scan;
- unbounded join;
- invalid historical projection;
- ambiguous event role;
- invalid act construction;
- excessive group/subset bound;
- invalid thread retention.

## 34.2 Runtime unit tests

Cover each IR operator independently.

Sequence tests include:

- chronology only;
- direct cause;
- transitive cause;
- same-minute event ordering;
- negative event between stages;
- multiple possible prior events;
- deterministic tie selection;
- no false match from unrelated causal branch.

Aggregate tests include:

- distinct-count behavior;
- duplicate event suppression;
- bounded evidence;
- threshold crossing;
- deterministic group canonicalization.

## 34.3 Capability property tests

Generate Story ASTs and prove that plans accepted under `View` never contain a `Truth`, `Chronicle`, or `StoryGraph` relation ID.

This is worth testing at the compiled IR level as well as at the source checker.

## 34.4 Differential migration tests

Old/new dual execution is mandatory until each subsystem is deleted.

One or two hand-written fixtures are not enough. Use:

- unit observations;
- randomized valid observations;
- crowd observations with 100, 1,000, and 100,000 visible/known candidates where allowed by fixture structure;
- multi-seed world batches;
- saved runs containing causal social histories;
- current MVP emergence evaluation runs.

## 34.5 Determinism

Extend `cargo xtask determinism` or a companion test so that two independent native runs compare:

- world hash;
- offer opportunity snapshots at sampled decisions where feasible;
- objective StoryGraph hash after run completion.

When browser runtime returns, native and WASM StoryGraph hashes should agree as part of observer determinism checks.

## 34.6 Incremental vs rebuild conformance

For every objective Story runtime test:

```text
push events one by one
```

must equal:

```text
rebuild from completed history
```

including matches, thread states, evidence, and IDs.

---

# 35. Performance targets

Exact budgets should be measured against the simulation after the first compiler/runtime spike, but the design target is strict.

## 35.1 Offers

The new offer runtime should be no worse asymptotically than the current system:

- one actor view;
- bounded local/known candidate neighborhoods;
- max 16 sampled candidates per role source;
- max 64 completed opportunities per storylet;
- indexed belief and relationship lookups;
- no population scan.

The Story language migration is not permission to regress the performance campaign.

## 35.2 Observation

Normal chronicle events should dispatch only to the observation plans that name their event kind as a trigger/update.

There must be no “run every story pattern over all history after every event” mode in the live runtime.

## 35.3 Threads

Thread count and memory must be observable metrics.

A future 10,000-player run must be able to answer:

```text
story.active_threads
story.matches
story.transition_checks
story.aggregate_keys
story.bytes
```

in batch metrics/profiling.

---

# 36. Rejected alternatives

## 36.1 Keep adding Rust predicates and wrap them in nicer syntax

Rejected because it does not move narrative semantics into content. It preserves the current scaling problem behind a prettier parser.

## 36.2 Embed Lua/Rhai/JavaScript/Python

Rejected because a general scripting language makes epistemic capability checking, static cost analysis, boundedness proof, deterministic iteration, cross-target behavior, and semantic diagnostics substantially harder.

The needed domain is much smaller than a general programming language.

## 36.3 Embed general Datalog

Rejected for runtime use.

The relational model and logic-variable style are useful intellectual tools, but unrestricted Datalog introduces recursive fixpoints and makes the cost model too permissive for a simulation targeting thousands of agents.

Cardinal Story adopts relational semantics while compiling only a restricted, range-restricted, stratified subset with explicit host indexes and bounds.

## 36.4 Retrospective scan-only story recognition

Rejected as the final architecture because the future director needs live story state and because repeated full scans are unnecessary.

Retrospective *semantics* remain important for exact matching and rebuild; execution is trigger-indexed/incremental.

## 36.5 Make every completed pattern use forward partial matching

Rejected because it can create unbounded partial-match pools and is unnecessary for many current patterns.

Complete matching defaults to final-event triggering with backward/indexed joins. Partial tracking is opt-in and separately bounded.

## 36.6 Write StoryMatches into the world chronicle

Rejected because narrative interpretation is not objective world causality.

The Story Graph is a separate deterministic derived layer.

## 36.7 Let StoryGraph matches feed heuristic cognition directly

Rejected because a global observer's interpretation is not a simulated player's knowledge.

If character-level story interpretation is later desired, it must operate over that character's own memories and produce subjective state through an explicit cognitive mechanism.

## 36.8 Turn worldlab metrics into Story patterns

Rejected because statistical evaluation and narrative recognition are different jobs with different cost shapes and output semantics.

---

# 37. Recommended decision updates if accepted

This design should result in explicit repository decisions rather than silently superseding old assumptions.

Suggested updates:

### D8 revision — KDL remains data; Cardinal Story owns bounded narrative logic

KDL remains the main structured-data format. Cardinal Story is introduced because the previously documented revisit condition has been met: narrative recognition and offer semantics now require relational and temporal logic beyond named functions.

### D17 revision — Storylets compile from Cardinal Story

Offer and observe storylets remain the bridge between authored content and simulated history, with the same epistemic powers. Their semantics are now compiled from Story source rather than encoded by named story-specific Rust callbacks.

### New decision — Story Graph is derived and causally inert

Objective story matches and partial threads are a deterministic projection of world history. They may be persisted as a cache/artifact but are not authoritative simulation state and cannot be read by agents or resolvers.

---

# 38. Success criteria

The Story language campaign is successful when all of the following are true.

## Authoring

- A new observe story involving existing event/data primitives requires no Rust.
- A new offer using existing protocol acts and mechanical intrinsics requires no Rust.
- The semantic definition of every migrated storylet is readable in one Story source location.
- An author can debug a failed candidate with clause-level output.

## Safety

- Cardinal statically proves offer code has no objective-world capability.
- Observation output has no path into simulation decision/mutation code.
- Unbounded joins and thread pools are rejected at compile time.
- Historical queries cannot read unrecorded state.

## Behavior

- Migrated current offers are equivalent before intentional tuning changes.
- Migrated current observe detectors agree before intentional narrative changes.
- Simulation hashes remain unchanged through pure observe migration.
- Offer migration changes hashes only if the resulting opportunity/act behavior intentionally changes; parity is the default requirement.

## Performance

- Offer matching retains current structural bounds.
- Observe runtime dispatch is event-indexed.
- 10,000-player target architecture does not require full pattern/history scans per event.
- Story runtime memory and transition counts are measurable.

## Narrative leverage

After migration, the project can author multi-event causal patterns, temporal exclusions, repeated social structures, and higher-order story composition without extending the engine for each new narrative concept.

---

# 39. Prior work and research references

This design is self-contained and does not depend on any external engine. Several research results are nevertheless useful because they document failure modes and authoring problems directly relevant to this architecture.

## [R1] James Ryan — *Curating Simulated Storyworlds* (2018)

PhD dissertation, University of California, Santa Cruz.

https://escholarship.org/uc/item/1340j5h2

Useful ideas:

- raw simulation traces should not be mistaken for finished narrative artifacts;
- emergent narrative benefits from a distinct curation layer;
- explicit causal bookkeeping makes later narrative recognition substantially more tractable.

## [R2] Max Kreminski, Melanie Dickinson, Noah Wardrip-Fruin — *Felt: A Simple Story Sifter* (ICIDS 2019)

PDF:

https://mkremins.github.io/publications/Felt_SimpleStorySifter.pdf

Particularly relevant lessons:

- procedural pattern definitions tied directly to simulation data structures become verbose and difficult for authors;
- an early ad-hoc library of retrieval functions became hard to extend and debug, motivating a true declarative query representation;
- query clauses can support unusually good debugging, including a `whyNot`-style explanation of which constraints prevented a candidate match.

The transition documented there is close to the transition this document proposes: move narrative meaning out of a growing programmer-written retrieval-function surface and into a constrained declarative language.

## [R3] Max Kreminski, Melanie Dickinson, Michael Mateas — *Winnow: A Domain-Specific Language for Incremental Story Sifting* (AIIDE 2021)

PDF:

https://mkremins.github.io/publications/Winnow_AIIDE2021.pdf

Useful ideas:

- completed retrospective matching and prospective/partial narrative understanding are different needs;
- temporal staging clarifies *when* mutable conditions must hold;
- incoming events can start, advance, invalidate, or complete partial story structures;
- naive pools of partial matches can become expensive, so pool management and application-specific bounds matter.

The paper's prototype benchmark also provides a useful warning: checking 1,000 partial matches per event in the browser prototype averaged roughly 912 ms. Cardinal Story therefore adopts the semantics of partial recognition without adopting an architecture that linearly checks every live partial against every event.

## [R4] Max Kreminski, Noah Wardrip-Fruin, Michael Mateas — *Authoring for Story Sifters* (2022)

PDF:

https://mkremins.github.io/publications/AuthoringSifters_TAP.pdf

Useful ideas:

- a chronicler/adaptation layer should expose enough semantic information for expressive patterns without flooding the sifter with narratively irrelevant low-level events;
- simulations intended for curation should preserve causal relationships explicitly;
- event metadata designed together with the simulation can greatly improve authoring leverage;
- simulation authoring and recognition authoring should remain sufficiently separate that the simulation is not reduced to producing only outcomes the existing pattern library expects.

These directly motivate the Story ABI and the rule that Story patterns follow simulated causes rather than dictate them.

## [R5] Max Kreminski, Noah Wardrip-Fruin, Michael Mateas — *Toward Example-Driven Program Synthesis of Story Sifting Patterns* (INT @ AIIDE 2020)

PDF:

https://mkremins.github.io/publications/Synthesifter_INT2020.pdf

Useful as a future authoring direction: positive and negative example histories can be used to propose candidate relational patterns. Cardinal Story's canonical typed AST is intentionally designed so a future tool can synthesize candidate source without creating a second execution language.

## [R6] Max Kreminski, Melanie Dickinson, Noah Wardrip-Fruin, Michael Mateas — *Select the Unexpected: A Statistical Heuristic for Story Sifting* (ICIDS 2022)

PDF:

https://mkremins.github.io/publications/StU_ICIDS2022.pdf

Useful for the future director rather than the Story matcher itself: once many valid story matches exist, statistical unexpectedness can be one signal for selecting which instances are likely to be interesting. Recognition and ranking should remain separate so such heuristics can evolve without changing what a pattern means.

---

# Appendix A. Proposed compact grammar sketch

This is not intended as the parser implementation; it fixes the broad language shape.

```ebnf
file            = { declaration } ;

declaration     = query_decl
                | offer_decl
                | observe_decl
                | patch_decl
                | replace_decl ;

query_decl      = capability, "query", ident, "(", [ params ], ")",
                  [ "->", type ], block ;

capability      = "view" | "history" | "content" | "observe" ;

params          = param, { ",", param } ;
param           = ident, ":", type ;

offer_decl      = "offer", ident, "(", params, ")", offer_block ;
observe_decl    = "observe", ident, "(", [ params ], ")", observe_block ;

block           = "{", { statement }, "}" ;

statement       = let_stmt
                | require_stmt
                | from_stmt
                | return_stmt
                | if_stmt ;

let_stmt        = "let", ident, "=", expression ;
require_stmt    = "require", expression ;
return_stmt     = "return", expression ;

from_stmt       = "from", ident, "in", expression,
                  { "where", expression },
                  [ "order", "by", order_terms ],
                  [ "distinct" ],
                  [ "first" | "take", integer ],
                  [ "select", expression ] ;

offer_block     = "{",
                  { offer_stmt },
                  emit_stmt,
                  story_meta,
                  "}" ;

offer_stmt      = statement | choose_stmt ;

choose_stmt     = "choose", ident, ":", type,
                  "from", expression,
                  { "where", expression } ;

emit_stmt       = "emit", act_constructor ;

observe_block   = "{",
                  ( sequence_body | aggregate_body | composition_body ),
                  story_meta,
                  "}" ;

sequence_body   = stage_decl, { stage_decl | unless_decl },
                  [ track_decl ],
                  [ evidence_decl ],
                  [ identity_decl ] ;

stage_decl      = ( "first" | "then" ), ident, ":", event_pattern,
                  { temporal_or_causal_constraint } ;

unless_decl     = "unless", ident, ":", event_pattern,
                  "between", ident, "and", ident ;

aggregate_body  = on_decl,
                  { accumulate_decl },
                  "complete", "when", expression,
                  { require_stmt },
                  [ identity_decl ] ;

track_decl      = "track", "partials", "{", { track_option }, "}" ;

story_meta      = { weight_decl
                  | cooldown_decl
                  | present_decl
                  | tag_decl } ;
```

The implementation should avoid adding syntax until at least one real content example requires it.

---

# Appendix B. Compiler diagnostics that should exist

## Capability leak

```text
error[E101]: `offer broker_offers_fact` cannot read objective history
  --> content/rules/world/offers.story:81:17

81 |     from e in chronicle.fact_sold(...)
   |               ^^^^^^^^^

`offer` executes with capabilities {Content, View<actor>}.
`Chronicle` is not available, directly or through called queries.

Use the actor's beliefs, memories, relationships, or commitments instead.
```

## Historical ambiguity

```text
error[E317]: mutable objective state requires a time qualifier
  --> observations.story:44:13

44 |     require career(a) == smith
   |             ^^^^^^^^^

In an observe rule, write one of:
  now career(a)
  at <event> career(a)
```

## Missing historical projection

```text
error[E318]: no historical projection for `trust`

`trust(a,b)` exists only in current relationship state.
Cardinal will not evaluate final-state trust as though it held at `refusal`.
```

## Unbounded relation

```text
error[E241]: unbounded story query

`candidate` is introduced from all players with no bounded relation to an
already-bound value.

Story queries must be anchored through indexed/bounded relations.
```

## Recursive query

```text
error[E205]: recursive Story query cycle

known_partner -> trusted_partner -> known_partner

Recursive rules are not supported in Story v1.
```

## Partial thread without bound

```text
error[E411]: live thread state has no retention bound

pattern `long_grudge` may create multiple partial instances for identity (a,b)
and declares neither coalescing nor `instances max N`.
```

---

# Appendix C. Implementation notes that are intentionally non-semantic

These are recommendations, not language law.

1. A hand-written lexer/parser is consistent with the repository's current dependency discipline and the language is small enough to justify one. The implementation should prefer excellent source spans and one-line diagnostics over parser abstraction.
2. The AST should be a clean library data structure independent of the parser so future visual/example-driven frontends can construct it directly.
3. Query planning should use the existing knowledge of sorted vectors, dense IDs, binary search, and small bounded collections rather than importing a database runtime.
4. StoryIR should prefer direct-indexed arrays and small op enums to dynamic boxed expressions.
5. `BTreeMap` is acceptable for sparse derived objective story state where deterministic iteration matters; dense entity-keyed state should prefer vectors when memory permits.
6. Objective Story runtime should initially live outside authoritative sim state. If the future browser observer needs live updates, share the derived runtime as a library rather than making it readable by agents.
7. The compiler and runtime should expose enough instrumentation to measure relation hits, transition checks, aggregate keys, and thread bytes before optimizing speculative hot paths.

---

# Appendix D. The design in one page

```text
AUTHORED SOURCE

  view query missing_upgrade_material(...)
  view query known_smiths(...)

  offer commission_upgrade(actor) {
      ... subjective query ...
      emit propose ...
  }

  observe broken_commitment_refusal(a,b) {
      first broken: commitment_broken {...}
      then refusal: commitment_refused {...} because broken
  }

                         │
                         ▼
CARDINAL

  parser
  typed AST
  content/fact/event name resolution
  capability checker
  historical-state checker
  range/boundedness checker
  join + trigger planner
  deterministic cost analysis
  protocol constructor checker

                         │
                         ▼
STORY IR IN WORLD PACK

       ┌─────────────────┴─────────────────┐
       │                                   │
       ▼                                   ▼
OFFER RUNTIME                         STORY RUNTIME

AgentView only                         Chronicle/history
Content                                limited Truth
                                      StoryGraph
bounded candidate roles                final-event subscriptions
fair keyed sampling                    indexed causal joins
max 64 opportunities                   keyed aggregates
       │                                optional bounded partial threads
       ▼                                   │
Opportunity { Act }                       ▼
       │                               StoryMatch / StoryThread
       ▼                                   │
ordinary controller/apply                  ▼
world mutation or failure               worldlab / observer / director

NO PATH FROM OBJECTIVE STORY OUTPUT BACK INTO AGENT DECISION OR WORLD MUTATION.
```

That separation is the design.
