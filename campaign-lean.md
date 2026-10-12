# Campaign: An Independent Lean Specification and Verification Layer for Aincrad

**Proposed repository path:** `docs/CAMPAIGN-LEAN-VERIFICATION.md`
**Prepared:** 2026-10-12
**Reference repository:** `joshuarli/aincrad2`
**Inspected reference commit:** `009888d12b01a50e85e03cd3ec9f7ff271c10ca9`
**Status:** Implementation campaign, not a verification result. No Lean proofs, engine tests, or performance gates were executed in preparing this document. All new commands, modules, schemas, and theorem names below are proposed deliverables unless explicitly identified as existing.
**Authority:** Preserve the approved game semantics. This campaign adds specifications and evidence; it does not authorize balance changes, a runtime rewrite, a port cutover, or public deployment.

> **Campaign objective:** Give Aincrad a small, independently executable mathematical specification of its most consequential rules, prove those rules internally coherent, and continuously test each implementation against that specification—without pretending that agreement on tests proves the implementation correct for every execution.

## Contents

1. Mandate and completion claim
2. Reference baseline and compatibility constraints
3. Architecture and repository layout
4. Semantic framework and evidence classes
5. Foundation: numbers, identities, randomness, and finite structures
6. World-state transitions
7. Time, scheduling, sessions, and durable execution
8. Battle anatomy, targeting, sources, and encounter consequences
9. Content, decoding, and release contracts
10. Agent information boundaries
11. Conformance, state-machine exploration, and mutation testing
12. Proof integrity and the trusted computing base
13. Implementation work packages and dependency order
14. Build gates and evidence production
15. Verification dossier and release binding
16. Change control, defect handling, and execution discipline
17. Required adversarial scenario matrix
18. Completion criteria and continuing operation
19. Initial execution brief
20. Sources

---

## 1. Mandate and completion claim

### 1.1 Scope

Implement an independent Lean 4 specification and verification layer covering every high- and very-high-value area identified for the engine:

| Area | Scope of the formal model | Required implementation evidence |
|---|---|---|
| **World-state transitions** | Ownership, money accounting, inventory transformations, lifecycle, membership, commitments, and battle/world settlement. | Primitive and composed-transition conformance; invalid-input checks; persistence and replay tests. |
| **Time and event scheduling** | World and battle orderings, cancellation, decision cutoffs, bounded advancement, encounter ownership, checkpoints, and the abstract durability protocol. | Per-boundary comparisons, work-budget partition tests, command retries, and real database crash/recovery drills. |
| **Battle anatomy and abilities** | Anatomy and survival, targeting and actual contact, capability requirements, source lifecycle, injuries, recovery, equipment, extraction, and decisive encounter events. | Generated anatomical cases, authored scenario regressions, exact event/carryover comparisons, and world integration tests. |
| **Content and release contracts** | Structural validation, semantic constraints, bounded decoding, cross-pack consistency, compatibility, and immutable release loading. | Independent release inspection, negative artifacts, source/artifact parity, exact subject binding, and compiler-free consumption. |
| **Agent information boundaries** | Authorized knowledge, observation projection, decision inputs, intentional disclosures, sensory limitations, controller parity, and recipient-scoped publication. | Paired hidden-state tests against actual projections and decision paths, dependency checks, and serialization/publication tests. |

Numbers, identities, deterministic randomness, trace semantics, and proof integrity are shared foundations, not optional extras.

The model should be broad enough to express the invariants of every in-scope transition family, but it is **not a second full game**. Do not reproduce every heuristic, utility score, narrative template, or battle calculation merely to increase formalized line count. Model a calculation exactly when its arithmetic or observable semantics are part of a registered contract; otherwise expose a narrow, reviewed boundary with its assumptions and coverage limits recorded.

### 1.2 The intended completion statement

At campaign completion, the project may say:

> For the registered contract set and specified semantic profiles, Lean checks the listed model theorems under the published axiom policy. The identified engine builds and release artifacts have passed the recorded conformance, adversarial, recovery, and negative-artifact suites. Remaining implementation, extraction, compilation, storage, and specification assumptions are listed explicitly.

It may **not** say “the game is formally verified,” “all Rust executions satisfy the theorems,” “the port is equivalent,” or “the release is secure” merely because this campaign is green.

A universal theorem connecting an actual implementation to the specification requires a genuine implementation-refinement proof. This campaign designs the relation and tests it; it does not silently count that proof as completed.

### 1.3 Non-goals

Lean will not enter the production simulation loop, receive privileged player commands, replace Cardinal, tune the game, determine narrative quality, prove that guilds will coordinate, or establish a particular boss clear rate. No FFI or generated Lean gameplay implementation is required. Browser and MCP transports remain separate clients of server authority when implemented; the campaign verifies their common semantic boundary rather than building those clients.

Kani or Verus findings may be retained as supplementary evidence about Rust. They neither replace the Lean work nor satisfy a Lean theorem obligation by themselves.

---

## 2. Reference baseline and compatibility constraints

### 2.1 What the inspected tree already provides

The inspected architecture has a deterministic Rust core, integer arithmetic, keyed randomness, explicit state ownership, and separate decision and mutation boundaries. World events are ordered by `(SimTime, seq)`. The battle timeline has its own `(tick, phase priority, source id, event id)` order. `GameSession` includes future-causal state beyond `World`; therefore equal world hashes alone are insufficient evidence of session replay equivalence. [R1, R2, R3]

The current release format is an immutable directory of **exactly nine regular files**: a manifest, a build-input recipe, an effective-calibration report, and six packs. The loader retains and decodes the bytes it verified, binds execution to an engine descriptor, and separates inspection from execution compatibility. [R4]

The local server already specifies durable command deduplication, owner-epoch fencing, an ordered committed journal, complete session checkpoints, and an outbox with **at-least-once delivery**. Its trusted local operator interface is not a public authentication or deployment system. [R5]

Agent code receives subjective views and is prohibited from depending on simulation truth. The actual battle view already has source-aware legal intents, anatomical choices, and restricted observation fields. The anatomical code already includes tissue-sensitive wounds, distinct destruction/detachment handling, survival recomputation, and cancellation of some unreleased source actions. These are existing implementation surfaces to specify and test, not features presumed absent. [R1, R6, R7]

The roadmap currently treats Rust as a pinned reference for a sibling implementation and prohibits tuning to manufacture parity or qualification success. Preserve that sequencing. Earlier battle-audit examples are valuable regression scenarios, but are **not a current defect register**; reproduce each before claiming it remains broken. [R8, R9]

### 2.2 Baseline capture is the first executable deliverable

Create a baseline record containing the exact repository commit; source identities; release IDs and retained artifact bytes; executable digests; target, toolchain, build profile, and features; format versions; selected test commands; and their actual results.

Record pre-existing failures individually as `baseline-failure`, with reproducer, owner, and affected claims. A previously documented pass is not a current pass. A skipped test, unavailable database, unexecuted suite, timeout, or unsupported adapter is not a successful result.

Do not edit calibration, game content, numeric limits, or timing rules merely to obtain a convenient model or a passing campaign gate. A genuine defect fix follows the repository's decision, regression, evaluation, and re-pinning process.

### 2.3 Identity and build constraints

The proof source identity is separate from the engine semantics identity. Merely modifying a proof should not require a new game-semantic profile. However, the existing engine identity includes root Cargo inputs and the numeric-envelope document. Adding a development tool or changing a manifest can therefore change that identity even without a gameplay change. Record and rebind such changes; do not promise identity stability or evade the identity mechanism. [R4]

No production causal crate may acquire a dependency on Lean, the verification tool, or a database/network library through this campaign. Preserve compiler-free Worldlab release consumption. Verification evidence lives outside the nine-file release directory unless a separately approved release-format revision changes that contract.

The repository documents local `make ci` rather than an existing hosted CI service. Add local gates first. A hosted workflow is a separate infrastructure change, not an assumed dependency. [R1]

---

## 3. Architecture and repository layout

### 3.1 Independent specification, real implementation adapters

```text
 Authored KDL ── Cardinal ── immutable release bytes
                               │                  │
                               │                  └── independent inspection / content model
                               ▼
                    Rust implementation under test
                    World / Battle / GameSession
                               │
              original inputs, pre/post state projections,
              ordered events, errors, RNG requests, checkpoints
                               │
                               ▼
                  versioned conformance adapter
                               │
                    shared verification wire protocol
                               │
                               ▼
                   executable Lean reference model
                     │                    │
              model theorems       independent expected traces
                     │                    │
                     └─────────┬──────────┘
                               ▼
                    comparison and evidence runner
                               │
                               ▼
                  verification dossier beside release
```

The arrows must not conceal a second implementation in the adapter. The adapter calls actual production functions, extracts the selected state, and encodes results. It must not independently decide whether a hit was legal, reconstruct a missing cancellation, “repair” an invariant, or derive the expected answer from the actual answer.

The Lean model does not import production transition logic. Generated field inventories and test data are allowed; generated copies of Rust decisions are not independent specifications.

### 3.2 Proposed layout

```text
verification/
  README.md
  lean/
    lean-toolchain
    lakefile.toml
    lake-manifest.json
    Aincrad.lean
    Aincrad/
      Foundation/       Integer, Fixed, Identity, Collections, Rng
      Semantics/        Profiles, Results, Traces, Refinement
      World/            State, Ownership, Economy, Lifecycle, Commitments
      Time/             WorldQueue, BattleQueue, Session, Progress
      Battle/           Anatomy, Survival, Targeting, Sources, Injury, Settlement
      Content/          Schema, Validation, Decode, CrossPack, Release
      Information/      Policy, Projection, Decisions, Disclosure, Publication
      Durability/       Journal, Fencing, Receipts, Outbox, Recovery
      Composition/      WorldBattle, SessionWorld, Restore, Safety
      Proofs/           proof implementations grouped by registered contract
      Oracle/           executable entry points; no game authority
      Audit/            theorem inventory and elaborated axiom checks
    Tests/              independent fixtures and finite enumerations
  contracts/
    contracts.json      obligations, theorem names, assumptions, owners, status
    transitions.json    mutation entry points and abstract-effect mappings
    surfaces.json       controller/publication field classification
    extraction.json     production-field -> spec-field mapping and omissions
    profiles/           exact approved semantic profiles
  protocol/
    SPEC.md             independent verification-only wire contract
    fixtures/           literal valid and invalid wire examples
  corpus/
    hand-authored/
    generated/          reproducible recipes; large outputs retained externally
    regressions/
    mutations/
  baselines/
    reference.json
    known-failures.json
  tools/
    run.py              build orchestration, comparison, shrinking, evidence
    audit_coverage.py
  evidence/README.md     storage and retention policy, not committed large runs

crates/verification/   proposed development-only `a2-verification` executable
                       production API adapters, exports, boundary test drivers

docs/CAMPAIGN-LEAN-VERIFICATION.md
docs/VERIFICATION-CONTRACTS.md
docs/VERIFICATION-TRUST.md
docs/VERIFICATION-OPERATIONS.md
```

Use one Lean package initially. Keep the semantic definitions and theorem statements reviewable separately from their proof implementations. Do not split into a package per subsystem until there is an actual dependency or distribution need.

The new Rust development tool needs an explicit repository decision and crate-boundary documentation. Use existing public APIs where possible. For internal transitions, prefer owner-crate test drivers or narrow read-only inspection hooks over making mutation internals public. Every hook must have a parity test showing that enabling inspection does not alter causal results.

### 3.3 Independent does not mean duplicated production authority

The verification protocol is a separate, versioned testing protocol. It is not a hand-maintained replacement for `a2-protocol`, a new player API, or a public schema-generation campaign. Its purpose is to state stable semantic inputs and outputs across implementations.

A future Aincrad3 adapter must bind its own executable and semantics identity. It must not impersonate the Rust descriptor to pass a comparison. Both adapters may claim conformance to the same approved **specification profile** while remaining distinct implementations.

---

## 4. Semantic framework and evidence classes

### 4.1 A result type that preserves failure semantics

Define total mathematical transition functions over explicit state, content, input, and randomness:

```text
step : Profile × Content × State × Input × RandomInput → StepResult

StepResult =
    Applied(nextState, orderedEvents)
  | Refused(nextState, refusalClass, orderedEvents)
  | Yielded(nextState, pendingWork)
  | Ended(nextState, endReason, orderedEvents)
  | IntegrityFailure(failureClass, diagnosticBoundary)
```

This is an interface sketch, not compiled Lean code. Each subsystem may use a smaller specialized result type, with a proved embedding into the shared trace model.

`Refused` deliberately permits a specified state change. A complete `Turn` must not be assumed atomic: a prior instant act, an attempt counter, or a documented charge may legitimately persist when a later action fails. Define atomicity at each actual commit/primitive boundary. Conversely, a failed atomic transfer may not debit only one party.

An integrity failure is not a game refusal, a successful wait, or a stalemate unless the approved reference contract explicitly says so. A Rust panic may follow speculative mutation; the model must not imply that continuing with that object is safe. The adapter records a fatal boundary and discards the affected speculative instance.

### 4.2 State predicates and meaningful preservation

Split `Valid` into named predicates: identity validity, owner uniqueness, money accounting, referential integrity, lifecycle consistency, queue validity, body validity, source validity, observation policy, and session ownership.

Prove initialization establishes each required predicate. Prove each transition constructor preserves the predicates it can affect, plus frame lemmas for untouched components. Then prove preservation across finite traces by induction.

A theorem must not be made trivial by defining `Valid(s)` to mean “the next step is valid,” rejecting every input, or taking the desired postcondition as a premise. Every important precondition needs a satisfiable witness. Every accepting validator needs positive examples as well as negative ones.

### 4.3 Stable boundaries and internal transitions

Define which invariants hold after every primitive transition and which hold only after a settlement batch. For example, removing a head may temporarily dirty cached capacities inside one engine call; the public stable boundary must have consistent capabilities, source invalidation, equipment, and survival.

Represent internal work explicitly where its ordering can affect outcomes. Do not label a mutation as invisible merely to make the comparison pass. Stuttering is allowed only for named steps that leave the relevant observation and future-causal abstraction unchanged.

### 4.4 The implementation relation

For a concrete implementation state `c`, model state `s`, projection `α`, input translation `β`, and trace normalization `N`, the eventual refinement target is:

```text
R(c, s) ∧ implementationStep(c, i) = (c', traceC)
  ⇒ ∃ s' traceS,
       modelStep*(s, β(i)) = (s', traceS)
       ∧ R(c', s')
       ∧ N(traceC) = traceS
```

`modelStep*` allows explicitly justified internal steps, not arbitrary hiding of differences. Define the analogous initial-state, refusal, termination, and checkpoint relations.

During this campaign, conformance tests evaluate instances of this relation. The universally quantified implementation implication remains **unproved** unless a later work item actually supplies a sound proof tied to implementation semantics.

### 4.5 Evidence must remain typed

| Evidence class | Meaning | Does not imply |
|---|---|---|
| `model-proof` | Lean proved the named theorem about the specified model and assumptions. | All implementation paths implement that model. |
| `instance-proof` | Lean checked a closed property of one exactly identified formal input. | The input was extracted correctly from production bytes unless that connection is also established. |
| `checker-run` | The identified executable checker accepted specific input bytes/terms. | Its execution is a kernel-checked instance proof. |
| `conformance` | The named implementation matched the model on the recorded cases. | Universal refinement or exhaustive full-width coverage. |
| `bounded-exhaustive` | Every case in an explicitly enumerated finite domain was checked. | Correctness outside that domain. |
| `recovery-drill` | A real storage/host scenario produced the required durable behavior. | Correctness of PostgreSQL, hardware, networks, or every crash schedule. |
| `mutation-detection` | Deliberately injected semantic errors were detected by the nominated check. | Detection of every possible implementation error. |

A contract record holds these results separately. There is no single `verified: true` field that collapses them.

---

## 5. Foundation: numbers, identities, randomness, and finite structures

### 5.1 Numerical model

Use mathematical `Int`/`Nat` to state arithmetic properties and explicit checked conversions to model machine ranges. Do not assume unbounded Lean integers reproduce Rust overflow behavior. Use bit-vector semantics only for operations that are intentionally modular, especially the RNG.

Preserve the reference's distinction between checked arithmetic, saturating `Score`, bounded constructors, and intentionally wrapping RNG operations. Preserve evaluation order, including overflow before a later clamp. The existing `mul_div` checks the `i64` product, whereas `mul_div_wide` uses the full `i128` product and checks the result; they are not interchangeable specifications. [R10, R11]

Read `docs/NUMERIC-ENVELOPE.md` in the implementation baseline pass and map its per-field failure policies into the registry. Never turn a storage maximum into a proof that a real autonomous run can reach it, or that all runs avoid it.

### 5.2 Foundation obligations

| ID | Obligation | Required edge cases |
|---|---|---|
| FND-01 | Checked integer operations return the mathematical result exactly when their declared domain/range permits it, otherwise the correct failure class. | Signed minima/maxima, overflow before clamp, division constraints. |
| FND-02 | Positive-divisor fixed-point helpers implement floor division, including negative dividends. | `floor(-1/1000) = -1`, not zero; narrow-product versus wide-product behavior. |
| FND-03 | Nonnegative ceiling division is exact and positive work has positive rounded duration. | Zero work, maximum unsigned input, no overflowing `a+b-1` construction. |
| FND-04 | Permille/signed constructors and decoders enforce their different clamp/reject contracts; `Score` has explicit saturation. | Boundary ±1, malformed wire values, score overflow. |
| FND-05 | Accepted curves have ordered points, safe interior products, correct interpolation, and endpoint clamping. | Extreme endpoints, two/eight points, duplicate x, descending segments. |
| FND-06 | Time conversion preserves its units and rejects impossible deadlines/fractions. | `u32` minute maximum, subminute 59,999/60,000, narrower calendar boundaries. |
| FND-07 | Identity allocation is fresh within its declared lifetime and does not silently wrap or reuse a live generation. | Last representable ID, retained tombstones, actor/source/part generations. |
| FND-08 | Ordered collections and bounded sequences preserve declared order and never silently truncate semantic elements. | Empty, exact capacity, capacity+1, duplicate keys, all overflow APIs. |
| FND-09 | RNG stepping and key construction match the declared bit-level algorithm and append-only tag contract. | Full-width seeds, rotations, wrapping multiplication, range rejection, draw order. |
| FND-10 | A transition's declared random-request sequence is reproducible and unrelated streams do not advance each other's state. | Trace on/off, additional draw in another purpose, stream-key alias regressions. |

For FND-09/10, distinguish **key uniqueness**, **stream-state separation**, and **statistical independence**. A finite hash/key mixer can collide; do not prove or promise universal collision freedom or independent random variables from different purpose labels. Any isolation theorem must use the actual explicit stream-state/key assumptions.

Bounded-range RNG rejection may consume multiple raw draws. A bounded oracle reports fuel exhaustion as inconclusive, not as a legal output or a proof of algorithmic nontermination. No distributional or fairness claim is required by this campaign.

### 5.3 Proof and test strategy

Prove helper equations and range lemmas first; reuse them everywhere else. Test the real helpers over full-width boundary vectors and exhaustive small-width analogues. Keep “all 8-bit analogues” distinct from “all 64-bit inputs.” Seed vectors must include zero, one, maximum unsigned values, and keys that exercise existing purpose/entity/counter widths.

The first vertical slice is a proved floor/ceiling specification plus a real Rust helper adapter, one correctly classified failure, and a mutation that replaces floor with truncation and is caught. This establishes the complete evidence path before the campaign grows.

## 6. World-state transitions

### 6.1 Model the state that carries the invariant

Use a compact world model containing actor lifecycle, physical placement, unique-item locations, fungible inventories, wallets and escrow, source/sink ledgers, group membership, commitments, episode ownership, and encounter-settlement identities. Keep histories needed for attribution and idempotency; do not retain arbitrary prose.

An item location is a sum type such as owned, equipped, grounded, stored, escrowed, consumed, or destroyed. “Equipped” is a location/relationship with a defined owner, not permission to count the item twice. A historical reference is not possession. Content IDs are scoped to their pack; runtime item and actor identities are scoped to the run.

For money, define the accounting boundary before stating conservation:

```text
initial money + authorized minted sources
    = money in all modeled holding locations + authorized sinks
```

Escrow and shared stores belong on the holdings side when they actually contain currency. A player-to-player transfer is not a source or sink. Changes that mint rewards, charge world fees, destroy currency, or settle losses use explicitly named rules. The audit must discover every currency-holding location and every mutation, not assume the wallet field is the whole economy.

### 6.2 World obligations

| ID | Obligation | Scope and important qualification |
|---|---|---|
| WLD-01 | Initialization establishes all registered world invariants for accepted content/setup. | Invalid initial inventories and ownership are rejected rather than repaired invisibly. |
| WLD-02 | Every live unique item has exactly its permitted location and consistent owner/equipment references. | Historical and tombstoned references do not count as a second location. |
| WLD-03 | Transfers preserve currency accounting, with authorized sources/sinks recorded exactly once. | Include escrow, shared funds, fees, refunds, and rewards actually present. |
| WLD-04 | Inventory transformations consume and produce precisely their declared quantities and unique identities. | Crafting, splitting/merging stacks, trade, loot, treatment, and destruction. |
| WLD-05 | Each atomic primitive either commits its complete specified effect or follows its exact failure contract. | Do not extend atomicity to an entire multi-act Turn without evidence. |
| WLD-06 | A terminally dead player cannot initiate a new voluntary action or be implicitly restored to life. | Already released effects, death settlement, inheritance, and history remain permissible. |
| WLD-07 | Physical location, episode participation, and active encounter ownership are mutually consistent. | Party and raid references may overlap only where the approved representation permits it. |
| WLD-08 | Commitments have valid transitions and one terminal settlement per identity. | Kept, broken, withdrawn, void, declined, and expired outcomes remain distinct. |
| WLD-09 | Membership and consent transitions respect capacity, authority, eligibility, and explicit agreement. | Forced gameplay effects are not confused with consent to cooperation. |
| WLD-10 | World/battle import and settlement preserve the selected body, equipment, injury, resource, and ownership relations. | No duplicate owners while a retained encounter temporarily holds the live body. |
| WLD-11 | Death, loot, reward, and encounter settlement are idempotent at their declared causal identity. | Reapplying a settlement is not permission to replay an unrelated ordinary action. |
| WLD-12 | Frame and composition lemmas preserve unrelated state and all in-scope world invariants across finite traces. | Include every inventoried in-scope effect constructor, not only sample verbs. |

### 6.3 Inventory every path that can break these guarantees

Populate `transitions.json` from source review: public commands, ordinary verbs, daily work, episode completion, condition expiration, violence, group changes, death handlers, combat settlement, restore, and direct internal helper calls. Each row records the implementation symbol, abstract transition/effect, touched invariant components, preconditions, expected failures, test driver, and coverage status.

Mechanical discovery should flag new enum variants, changed files/symbols, and unknown adapter cases, but it is not proof that every mutation was found. Review the inventory against all writes to protected fields and retain that audit as a named assumption. Never equate a source grep with a sound whole-program effect analysis.

### 6.4 Compositional closure, not an assumed “safe resolver”

Define a closed algebra of primitive effects and prove every constructor's preservation/frame properties. Model how actual operations compose these effects. Any imported resolver whose result is accepted only on the assumption that it preserves ownership must remain a visible gap until its behavior is represented or the relevant postcondition is independently checked in the implementation test.

The model need not reproduce an entire crafting planner to prove a recipe's resource transformation. It does need to bind the recipe, actor, quantities, eligibility, costs, and result identity. Otherwise the theorem describes a transaction unrelated to the actual action.

---

## 7. Time, scheduling, sessions, and durable execution

### 7.1 Keep four layers separate

**World scheduler:** discrete minutes, sequence allocation, queue order, wakes, conditions, commitments, daily work, and group episode completion.

**Battle scheduler:** integer ticks, phase priority, source/event tie-breaks, reactions, release, interruption, recovery, and encounter ending.

**Session scheduler:** fine instants, normalized inputs, control generations, standing plans, opportunities, cutoffs, retained encounters, and budgeted advancement.

**Durability protocol:** receipt admission, committed positions, owner epochs, checkpoints, contiguous journal replay, and publication after commit. Model the protocol in Lean; exercise the actual server and database separately.

No single theorem saying “events are sorted” covers all four layers. Their composition is an explicit work package.

### 7.2 Scheduler and durability obligations

| ID | Obligation | Required interpretation |
|---|---|---|
| TIM-01 | The world queue pops the minimum currently eligible `(time, seq)` event with unique sequence allocation. | Freshness and overflow are explicit. |
| TIM-02 | The battle queue uses the exact approved phase/source/event ordering. | Insertion rules and same-tick semantics must be modeled; do not assume global key monotonicity without them. |
| TIM-03 | Committed simulation time and the permitted execution frontier never move backward. | Stale queued records must not rewind time. |
| TIM-04 | Stale generation-tagged work cannot perform the gameplay effect it was superseded from performing. | Removing the stale queue entry is not literally a no-op on the entire state. |
| TIM-05 | Every scheduled causal occurrence has at most one committed resolution per identity. | Scheduling a distinct later occurrence remains valid. |
| TIM-06 | Group episode completion, leader replacement, and interruption preserve episode/participant ownership and ordering. | Lowest-ID tie-breaks, nonjoining members, death during shared work. |
| TIM-07 | Positive-duration work and the existing decision guard prevent unbounded zero-time processing in the modeled loop, or produce the specified failure. | A guard failure is not evidence of normal gameplay progress. |
| TIM-08 | Fine-time cutoffs, input ordering, exclusive expiry, supersession, and authority-generation checks follow the approved session contract. | Client timestamps never replace authoritative order. |
| TIM-09 | Missing external input uses the live standing behavior without blocking unrelated actors. | The legacy laboratory lockstep mode is explicitly different. |
| TIM-10 | Splitting a permitted advancement into adequate work budgets preserves the normalized causal trace and final causal state. | Allow diagnostic yields; hold the admitted input schedule/horizon policy fixed. |
| TIM-11 | Checkpoint/restore retains every future-causal field and reproduces the suffix under the same ordered inputs. | World hash equality alone is insufficient; include plans, pending work, guards, and generations. |
| TIM-12 | Retained battle work interleaves with world events at the right instant and settles the correct owner exactly once. | Include boundary callbacks while encounter state is temporarily removed for stepping. |
| TIM-13 | Abstract journal/fence transitions allow only the current owner epoch and expected position to commit a contiguous authoritative history. | Storage atomicity and durability are explicit environmental assumptions. |
| TIM-14 | Request deduplication and receipt transitions produce at most one committed semantic application for one scoped request identity. | Same ID/different payload is a conflict; received is not applied. |
| TIM-15 | Only committed outputs are published; recovery preserves receipts/outbox identity and retries may redeliver the same event. | Delivery is at-least-once, not exactly-once network delivery. |

### 7.3 “Exactly once” must name its domain

Use “at most one committed effect for this request/settlement identity” for safety. Add eventual settlement only under stated assumptions: a finite workload, adequate advancement budget, resumed execution, available storage, and the relevant fairness/progress condition. Infinite crashes or permanent pauses cannot satisfy unconditional liveness.

A lost commit acknowledgement means **unknown commit outcome**, not rollback. The speculative in-memory session must be discarded and reconstructed from committed storage before another authoritative decision uses it. The server documentation already requires this distinction. [R5]

An outbox consumer can receive an event twice. The guarantee is stable event identity and no uncommitted publication; recipient deduplication is a separate operation with its own test.

### 7.4 Same-instant semantics are a design decision, not a proof shortcut

Create a small table specifying input admission, boundary application, battle phases, source invalidation, death settlement, and encounter-end checks at a shared instant. Record it as a semantic profile after comparing source and documentation.

Do not “prove” determinism by arbitrarily serializing simultaneous attacks in a way that removes legitimate mutual kills. Conversely, do not invent full simultaneity if the reference provides ordered phase semantics. Capture counterexamples and resolve disagreements through a decision record.

A scheduler proof concerns modeled ordering, not CPU scheduling. Host monotonic-clock pacing remains outside causal functions. Recovery must use the documented committed horizon and outage behavior rather than advancing the game over downtime. [R2, R5]

---

## 8. Battle anatomy, targeting, sources, and encounter consequences

### 8.1 State model

Represent a body as a finite attachment graph with stable part identities within the declared content/run scope; explicit material/tissue properties; conditions and injuries; capability contributions; survival clauses; mounted equipment; and instantiated action sources.

Prefer a parent forest for attachment where that matches the actual pack, and a separate dependency relation for capabilities. Do not use one generic graph for every relationship. Validate acyclicity where required. Shared organs, artificial components, and distributed creatures need explicit semantics rather than humanoid defaults.

An ability **definition** is not an ability **instance**. An instance binds definition, actor, source, source generation, and any real cooldown/resource-sharing policy. Regrowth or replacement cannot accidentally revive an old queued attack because an integer slot was reused.

### 8.2 Battle obligations

| ID | Obligation | Required scope |
|---|---|---|
| BTL-01 | Accepted anatomy has valid references, permitted attachment structure, and well-formed survival/capability rules. | Cycles, dangling parents, empty required groups, invalid mounts. |
| BTL-02 | Removal/destruction propagates through the required attachment subtree and recomputes affected survival dependencies. | A nonvital neck above a vital head; descendants with separate functions. |
| BTL-03 | Survival follows the declared creature rule, not a universal head/vital-tag shortcut. | Single head, redundant heads, construct core, distributed/headless body. |
| BTL-04 | Wounds require compatible anatomy, material, tissue, contact mechanism, and eligible remaining organs. | No bone fracture on a boneless vine or repeated destruction of the same eye instance. |
| BTL-05 | Local injuries alter only their declared capabilities and dependencies. | An eye loss does not automatically suppress unrelated casting. |
| BTL-06 | Detached tissue no longer contributes active owner physiology; stump trauma and dropped equipment are applied once. | No duplicated bleed from severed tissue plus stump. |
| BTL-07 | Restricted targeting selects an eligible specific part; preferred targeting retains its different weighted semantics. | Headless and multiheaded targets; target disappears during wind-up. |
| BTL-08 | Actual contact is distinct from intended target and any anatomical effect follows the relevant impact. | Shield/arm interception, graze, armor stop, contact without vitality loss. |
| BTL-09 | Every affected target satisfies its own spatial and selector contract at the specified validation instant. | Secondary sweep/row targets, movement during wind-up, explicit retarget/fizzle. |
| BTL-10 | Ability instances preserve source identity and the intended independence or sharing of clocks/resources. | Two heads with identical Bite definitions; shared breath resource when authored. |
| BTL-11 | Losing a required source/capability invalidates the affected unreleased action and future starts. | Tail severed during startup, crippled jaw, disarmed held weapon. |
| BTL-12 | Already released effects obey their authored autonomous/dependent lifecycle after source loss or death. | Flying projectile survives; sustained beam may not; cancellation refunds stay exact. |
| BTL-13 | Equipment use requires actual valid mounts, grip, held/stowed state, and source availability. | Two-handed draws with injured hands, dropped gear, prosthetics. |
| BTL-14 | Injury/treatment/body state survives battle-world-battle transitions without implicit healing or identity reassignment. | Fracture care versus bleeding control, reset versus explicit regeneration, exact pack binding. |
| BTL-15 | Extraction, severed-part loot, and regrowth rewards consume eligible physical/reward identities at most once. | Crippled is not extracted; bounded regrowth does not mint unlimited rewards. |
| BTL-16 | True boss defeat emits the appropriate decisive milestone once and applies the declared tide policy before the next affected decision. | Guards remain; negative tide; false death, phase change, multiple bosses. |
| BTL-17 | Reward, kill, phase-learning, and morale attribution follow the actual target, side, origin, and observation. | Friendly fire, guard final hit, delayed bleed, absent/dead killer, unwitnessed phase. |
| BTL-18 | Settlement terminates under its stated ranking/bounds and restores the stable body/source/equipment invariants. | Reaction caps, chained deaths, source cancellation, deterministic event order. |
| BTL-19 | Sensory impairment restricts combat observation and legal-choice presentation without fabricating knowledge. | Blindness, hearing, remembered positions, hidden source identity, unknown anatomy. |
| BTL-20 | Record/trace mode and the world/live/laboratory bridge do not alter the underlying selected combat semantics. | Compare causal events and carryover, not narrative wording. |

### 8.3 Formalize the named examples without hard-coding content into the engine model

**Skull Splitter.** State the generic restricted-target theorem. Instantiate it for the actual ability's reviewed content. A head-restricted move must not silently become a leg attack. An intercepting arm can be the actual contact if the impact record explains the interception. A disappearance policy must be explicit: cancel, strike empty space, or an authorized retarget. It cannot be chosen after seeing which answer passes a test.

**Decapitation and multiple heads.** Test one living head removed from a two-headed creature, then the last relevant survival head; compare local abilities, sensory inputs, and shared-body state after each. Use current survival-group semantics as the reference. More expressive future anatomy belongs in a new profile with new proof obligations, not an undocumented extension of an old theorem.

**Eyes.** The contract is organ/accounting correctness and declared functional consequences—not a universal percentage penalty. Distinguish an obscured eye, a damaged eye, and an absent eye. Reapplying an injury message cannot consume an already absent organ again. Cover propagation must prevent adding eye nodes from making them accidentally exempt from helmet/visor protection.

**Boss defeat.** Define the pivotal event's identity and beneficiaries, not a generic “large kill bonus.” For the previously requested Illfang policy, if approved for the active content profile, the party-relative tide becomes at least the authored Surging threshold, including from maximum opposing tide. Adding the threshold to a very negative value is not equivalent. Parameterize the theorem by the threshold and tide bounds; do not bake `75` into the general specification.

Bind each decisive event to the encounter, boss instance, relevant lifecycle generation, and milestone/reward class. Define tide orientation for each beneficiary side; neutral or third sides must not accidentally inherit the party's sign.

Keep ordinary guard psychology separate from the encounter advantage. A mindless or fanatical guard may keep fighting even when the party's tide surges. Boss death with guards alive does not itself require encounter termination. A defeated phase is not automatically a defeated boss.

### 8.4 Termination and regrowth

Prove a decreasing measure for a settlement pass over pending irreversible consequences, or use the precise bounded-failure contract where the reference intentionally bounds work. Do not claim termination of arbitrary authored reaction/regeneration systems merely because the graph is finite.

Regrowth is an explicit scheduled transition that introduces a new generation under a bounded creature rule. It does not reverse all history or make a terminally dead player alive. If the reference does not support a proposed regrowth feature, its desired contract remains `future-profile`, not a false claim of current coverage.

---

## 9. Content, decoding, and release contracts

### 9.1 Three distinct validation layers

**Structural:** ranges, IDs, graph shape, cardinality, primitive variants, and codec boundaries.

**Semantic:** body/ability compatibility, source and target requirements, survival-group satisfiability, modifier dependency order, legal effect combinations, and cross-pack relationships.

**Release:** exact file roster, manifest canonicalization, digest/length binding, engine requirements, calibration provenance, and use of immutable verified bytes.

A self-consistent artifact can still be poor content, unbalanced, maliciously authored, or published by an untrusted party. Do not call structural admission production approval. [R4]

### 9.2 Release and content obligations

| ID | Obligation | Required scope |
|---|---|---|
| REL-01 | Structural acceptance implies the declared ranges, references, and graph invariants. | Every in-scope primitive variant and all accepted body shapes. |
| REL-02 | Semantic acceptance implies compatible source/target/effect/material/survival contracts. | Positive witnesses; reject impossible or inconsistent declarations. |
| REL-03 | Cross-pack acceptance preserves required mirrors, IDs, fingerprints, calibration stamps, and schema relationships. | Include all six packs' relevant links; no presentation-to-causality backdoor. |
| REL-04 | The abstract decoder charges actual elements, strings, and nesting before construction and respects shared budgets. | Zero-size elements, options/newtypes/variants, misleading length hints, multi-pack totals. |
| REL-05 | Decoding and manifest parsing reject wrong formats, duplicate/unknown fields, malformed integers, trailing bytes, and unsupported variants. | Duplicate keys after escape decoding and full signed/unsigned ranges. |
| REL-06 | The restricted canonical JSON encoder has a unique representation for accepted semantic values. | UTF-16 key order, exact integer domain, arrays ordered, no silent normalization. |
| REL-07 | The release loader enforces the exact role/file roster and length/digest bindings of retained payloads. | Missing/extra files, symlinks, swapped pack, changed manifest. |
| REL-08 | Verification, decoding, execution, and archival copy refer to the same retained bytes and validated pack set. | No re-open-and-replace gap inside the modeled loading sequence. |
| REL-09 | Execution requires exact approved engine/content/time compatibility; inspection is not execution approval. | Format equality alone, mismatched semantics ID, wrong executable where required. |
| REL-10 | Loading introduces no calibration changes, RNG consumption, scheduling, or hidden source fallback. | Compiler-free consumer, artifact relocation, absent authoring tree. |
| REL-11 | Supported encode/decode and snapshot relations preserve the selected canonical state and reject incompatible versions. | Do not invent migration of older saves or positional anatomy IDs. |
| REL-12 | Artifact-bound checker results and instance certificates identify their exact input, assumptions, coverage, and checker/proof identities. | Wrong release, omitted feature, stale schema, stale proof, missing evidence. |

### 9.3 Independence and the extraction problem

The first implementation may export a verification-only content representation from `LoadedRelease`. That produces useful tests, but its acceptance means:

> The Lean validator accepted the content representation produced by this identified exporter.

It does **not** yet mean Lean proved a property of the original pack bytes. A digest of the input file does not establish that the exporter represented it faithfully.

Close the practical gap in stages:

1. Maintain an exhaustive field-mapping registry. Classify every field as semantically modeled, structurally parsed but intentionally unmodeled, or unsupported. Unknown fields/variants fail closed for the requested coverage profile.
2. Implement an independent, version-specific reader for the frozen pack formats and their safety-relevant fields. It must traverse every encoded field, charge the real decode structure, and reject unsupported formats; it may preserve irrelevant payloads opaquely only where their framing is unambiguous and their lack of semantic effect is justified.
3. Compare the independent decoded projection with the Rust export for each accepted release and every negative fixture. A second call to the same Rust decoder is not an independent reader.
4. Prove soundness of the Lean validator over the formal decoded representation. Prove the selected Lean reader/codec relations where modeled, and retain parser, I/O, and digest implementation assumptions where not proved.

Do not expand this into a proof of the full KDL compiler. Cardinal's output is the input to the release verification layer. Compiler defects are found by independent artifact inspection and source/artifact conformance.

### 9.4 Generic theorems, checker runs, and concrete proofs

A theorem of the form `validate(c) = accept → WellFormed(c)` is a **generic validator theorem**. Executing the compiled validator on a release is a **checker run**. A closed theorem that proves acceptance of a concrete formal content term is an **instance proof**. Keep these three records separate.

Use explicit witnesses to make large instance proofs tractable: topological orders for graphs, reference-resolution tables, and per-definition range/compatibility certificates, assembled with proved composition lemmas. Reject a certificate that omits a definition. A resource-exhausted kernel check is incomplete, not a successful native substitute.

Kernel-checked instance proofs are mandatory for the campaign's designated showcase fixtures and high-impact static release obligations selected in the coverage profile. Other release-wide checks may remain identified checker-run evidence; the dossier must not promote them to instance proofs. Expanding per-artifact proof coverage later changes the coverage profile, not the meaning of earlier evidence.

### 9.5 Cryptography and filesystem scope

Treat BLAKE3 computation and collision resistance as named trust assumptions unless independently verified in a later campaign. Never prove mathematical equality of file contents merely from equal finite digests.

The filesystem model must state its trusted-parent and immutable-buffer assumptions. The current loader documents a trusted local parent-directory boundary; a Lean model does not retroactively make it safe against every adversarial filesystem race. [R4]

---

## 10. Agent information boundaries

### 10.1 Specify who is allowed to know what

Create `surfaces.json` covering native `AgentView`, external `Observation`, `CombatView`, legal-choice/anatomical-choice payloads, refusals, receipts, journals, causal references exposed to players, and recipient-specific publication. Diagnostic omniscient tools are a separate principal class.

Classify each field by one of: public rules, the actor's own state, authorized perception, remembered observation, sourced belief, explicitly shared information, intentional consequence disclosure, or privileged diagnostic truth. Include IDs, ordering, presence/absence, list lengths, generation counters, and precision—not only obvious health/stat fields.

Content deserves its own audit. A function can receive a subjective view yet leak truth by reading a globally available content pack containing hidden boss phases, secret identities, or recipe facts. A crate dependency boundary alone does not prove the values passed into the crate are authorized.

### 10.2 Noninterference without a tautology

Define `LowEquivalent(actor, w₁, w₂, policy)` from independently classified authorized state and history—not as “the current projector happened to return equal outputs.” Then prove:

```text
LowEquivalent(a, w₁, w₂, policy)
    → observe(policy, a, w₁) = observe(policy, a, w₂)
```

For decisions, include all actual inputs:

```text
same subjective view
∧ same permitted static knowledge
∧ same controller memory
∧ same explicit decision-randomness input
    → same decision result
```

For external humans or agents, the model does not control their private computation. It proves/checks the information the server exposes and the common validation semantics for their submitted commands. Do not assert that two humans choose the same action.

### 10.3 Information obligations

| ID | Obligation | Required scope |
|---|---|---|
| INF-01 | Every controller-visible field has a reviewed policy class, provenance, precision, and ordering rule. | New field/variant causes a coverage failure until classified. |
| INF-02 | Authorized-state equivalence implies equal observation in the formal projector. | Equivalence is defined independently of that projector. |
| INF-03 | Decision results depend only on permitted view/content/memory/randomness inputs. | Audit hidden reads through shared content, caches, helper functions, and globals. |
| INF-04 | Belief projection preserves belief rather than silently replacing it with hidden truth. | False gossip, wrong maps, false accusations, uncertain confidence. |
| INF-05 | Sensory loss reduces only the sensory channels/precision the policy removes. | Hearing and memory remain possible; exact visual anatomy does not survive blindness by accident. |
| INF-06 | Legal-choice presentation does not leak a hidden fact merely through membership, count, or target detail. | Distinguish observable candidate choices from authoritative execution validation. |
| INF-07 | Refusal/result messages disclose no more than the declared consequence policy permits. | Hidden trap/phase/target existence must not be revealed by a debug-style reason. |
| INF-08 | Learning and provenance reveal only witnessed, remembered, or communicated events at permitted precision. | Internal lie event IDs and learned-event pointers do not create omniscient journals. |
| INF-09 | Equal normalized authorized commands receive the same gameplay validation regardless of controller kind. | Intake timing and authority are held fixed; no human-only mechanics. |
| INF-10 | Observer instrumentation and presentation changes cannot mutate causal state or random streams. | Headless/full trace, journal prose, dashboard/inspector reads. |
| INF-11 | Publication and receipts remain scoped to the correct principal, actor, authority generation, and committed history. | Revoked grants, stale cursors, another principal's request identity. |
| INF-12 | Composed observation traces satisfy the declared disclosure policy across actions, restore, and control changes. | Explain every permitted divergence after an informative event. |

### 10.4 Outcomes may legitimately reveal information

A hidden trap can cause damage, after which the actor knows something new. A refused action may intentionally reveal that the attempted interaction is impossible. This campaign does not require equal outcomes in worlds with different hidden physical facts.

Model these as specific disclosure events with policy-controlled content. Prove observational equivalence while no authorized distinguishing event has occurred; after one occurs, update the authorized histories and compare against the new policy state. Do not declassify all hidden truth just because one action failed.

Real wall-clock timing, CPU-cache behavior, transport traffic analysis, and denial-of-service resistance are outside the initial noninterference claim. Semantic timing—decision opportunities, public event times, observable ordering, and message presence—is in scope. List the excluded side channels in every information-boundary report.

### 10.5 Required paired-world tests

Create paired valid states differing only in a nominated secret: unseen enemy health within one public health band, concealed anatomy, hidden cooldown, unknown phase, unheard conversation, false versus true underlying rumor, secret relationship, or undisclosed cause ID. Compare the actual serialized views, all legal-choice surfaces, and relevant deterministic native decisions.

Use positive controls: change an authorized visible fact and show that the pair no longer satisfies the policy relation and may produce a different view. Otherwise a projector that returns an empty object could pass every negative test.

## 11. Conformance, state-machine exploration, and mutation testing

### 11.1 Adapter contract

The Rust adapter must invoke the actual implementation under test. Its output includes the semantic profile, implementation identity, case identity, accepted content binding, pre-state projection, normalized input, result class, ordered events, post-state projection, and random-request information where relevant.

Use strict JSON Lines initially, with exact decimal strings for every potentially wide integer, explicit units, externally named variants, and deterministic field/sequence encoding. These are verification-wire rules; they need not change the existing game protocol. Reject unknown versions, fields, duplicate keys, extra records, malformed numbers, and oversized/deep payloads. Establish literal wire fixtures independently of both encoders.

The protocol must distinguish an unsupported model feature from an invalid game action. An unsupported feature cannot become a model refusal that happens to agree with the engine. A protocol failure, process crash, missing output, timeout, or exhausted exploration budget fails or marks the requested coverage incomplete.

State projections preserve every field needed for the current theorem and for the future behavior being compared. Record intentional omissions in `extraction.json`. A projection that drops source generations cannot substantiate a source-generation contract.

### 11.2 Two comparison modes

**Transition mode:** Start both sides from independently validated equivalent preconditions, apply one operation, and compare the complete selected result. This isolates boundary cases.

**Trace mode:** Initialize each side once, then advance both independently through the same input sequence. Never overwrite the model state with the latest production state after each step; that would hide accumulated divergence. Stop and retain the first mismatch.

A diagnostic may replay later with resynchronization to isolate a second issue, but it must be labeled diagnostic and cannot count as a passing trace.

For implementation serialization, compare canonical bytes against the implementation's own uninterrupted/restored run. For cross-language model comparison, compare the explicit semantic projection unless a shared wire/codec equality contract is being tested. Do not confuse equal semantic state with equal arbitrary in-memory layout.

### 11.3 Randomness and controllers

Use injected random inputs for small pure-transition tests only where a test boundary explicitly supports them. The proof is conditional on those inputs.

Also require seeded trace tests using the actual RNG implementation. The Lean side computes its own expected stream keys/draws; compare both requests and returned values. Do not feed the production RNG trace to the oracle and then claim the RNG was independently checked.

World traces with complex heuristic decisions may use a frozen normalized decision-input log to focus on resolver semantics. Such a test does not establish decision-policy conformance. INF-03 and controller-parity tests exercise actual native decision paths separately. Record which lane produced each result.

### 11.4 Exploration ladder

| Level | Purpose | Required report |
|---|---|---|
| Literal examples | Human-reviewable semantic anchors. | Exact input/output, expected classification, contract IDs. |
| Full-width boundaries | Actual numeric/identity limits. | Boundary matrix, named error or value, implementation result. |
| Small-state exhaustive | Discover interactions beyond individual examples. | Initial-state generator, domain bounds, transition alphabet, trace depth, explored count, completion status. |
| Property-generated sequences | Larger spaces and longer transitions. | Generator version, fixed seeds, constraints, case count, shrink path. |
| Authored battle/world scenarios | Ensure the abstraction connects to real content. | Release identity, scenario, seed/input log, compared boundaries. |
| Recovery/fault drills | Real durable behavior. | Exact fault point, committed position, receipts, outbox, restored state. |

Initial small-state profiles should cover at least two actors and two unique items; small wallet/quantity values including zero; queues of up to three events with tied times and stale/current generations; and bodies of up to four nodes with parent/subtree and redundant-survival cases. Use trace depths that exercise two successive transitions plus restore/retry, then expand to at least five where the state space is feasible.

These are starting coverage requirements, not proof cutoffs for the real game. Record the complete finite domain before calling a result exhaustive. Timeouts do not justify silently reducing it. A reviewed profile revision may split an expensive domain into named shards, each of which must finish before the combined result is complete.

Canonical deduplication in state exploration must preserve future-causal information. Do not merge states differing in sequence counters, generation history, RNG identity, consumed rewards, or pending plans merely because their current visible state is equal.

### 11.5 Mandatory coupling obligations

| ID | Obligation | Acceptance evidence |
|---|---|---|
| CMP-01 | Wire encoding and adapters preserve the registered semantic fields, units, identities, and result classes. | Literal fixtures, negative wire cases, extraction audit, boundary comparisons. |
| CMP-02 | Each in-scope implementation transition/variant is mapped to a model transition or explicitly blocks that coverage profile. | Exhaustive enum handling plus reviewed mutation inventory; no wildcard-success path. |
| CMP-03 | Continuous trace conformance detects the first mismatch without state resynchronization. | Deliberate delayed divergence and checkpoint corruption tests. |
| CMP-04 | Required semantic mutations are detected by their nominated contracts/tests. | Mutation report with expected detector; not merely a compiler error. |
| CMP-05 | Composition tests cover world/battle/session/restore information and ownership boundaries. | Adversarial scenario matrix and same-input trace comparisons. |
| CMP-06 | A dossier can be reproduced and cannot be reused for a different subject or weaker coverage claim. | Independent rerun; wrong-release/binary/spec/corpus/profile negative tests. |

CMP obligations are integration obligations. Do not invent a Lean theorem asserting that an unverified adapter is correct to satisfy them.

### 11.6 Mutation testing is required, not decorative

Retain semantic mutations that still compile and execute. Required classes include floor-to-truncation arithmetic; skipped overflow; swapped tie-break; ignored stale generation; double wallet credit; item duplicated across locations; lost pending input on restore; head-target fallback to torso; post-sever unreleased attack; repeated eye destruction; duplicate boss surge/reward; wrong recipient; hidden-health legal-choice leakage; acceptance of an extra release file; and reuse of a stale attestation.

A mutation “killed” by compilation failure does not demonstrate semantic detection. Each required mutation names the specific test or proof obligation expected to fail. A deliberately weakened theorem statement must fail the independently reviewed statement/coverage gate even when the weakened theorem has a valid Lean proof.

Retain a second, independent set of challenge fixtures not used to tune the adapter/model in the same change. When a challenge becomes a regression, replace it with another independently authored challenge. Do not optimize solely to a known corpus.

### 11.7 Mismatch artifacts and shrinking

On failure, retain the exact release, build identities, initial state or checkpoint, input prefix, random requests, first divergent field/event, and both results. Produce a smallest practical reproducer by removing irrelevant commands/entities while preserving validity, identities, ordering, and the failure.

Minimization is a tool, not permission to discard an unminimized failure. Keep the original case and link the reduced one. A shrinker that changes the semantic profile or drops a required precondition has produced a different case.

---

## 12. Proof integrity and the trusted computing base

### 12.1 Toolchain facts that shape the policy

Lean checks proofs against their actual elaborated statements and dependencies, not against the author's intended English claim. Its documentation recommends checking transitive axioms and rechecking saved declarations; it also distinguishes proof validity from the meaning of the theorem statement. [L1]

Native-evaluation tactics, including `native_decide` and documented `bv_decide` behavior, add compiler-dependent trust. A successful compiled computation is not the same evidence as a proof under only Lean's standard logical axioms. [L2]

Lake provides the package/build boundary and a checked-in manifest for dependency resolution. Pin the selected toolchain and transitive dependency revisions rather than using moving `latest`, `stable`, or branch references. [L3]

### 12.2 Required campaign policy

The production-assurance theorem set uses an allow-list of Lean's standard logical axioms: `propext`, `Classical.choice`, and `Quot.sound`, or a strict subset. Enumerate dependencies from the elaborated environment, not by grepping source for the word `sorry`.

Fail the proof gate on `sorryAx`, custom axioms, native-computation axioms, skipped kernel checking, missing registered theorems, or theorem types that do not match the reviewed statements. A theorem that imports an admitted result is admitted for this purpose even when its own proof body looks complete.

Do not ban all internal `unsafe` code mechanically: Lean's implementation/metaprogramming distinction is not identical to proof soundness. Instead isolate the build, audit the proof dependencies and execution configuration, reject proof-bypass mechanisms, and recheck exported declarations through the chosen checker pipeline.

Use ordinary proof terms, induction, rewriting, decidable small examples, and suitable proof-producing arithmetic automation. Large bit-vector/native experiments belong to an explicitly separate exploratory target until converted to the campaign's accepted proof policy. Do not weaken the axiom gate simply because a proof is slow.

No proof worker may change the theorem statement, key definitions, semantic profile, preconditions, or allow-list solely to make its assigned proof pass. Those changes require a separate semantic review.

### 12.3 Nonvacuity and semantic review

For every high-impact theorem retain a plain-language contract, exact formal statement, definitions it depends on, satisfiable positive witness, negative counterexample to a deliberately weakened model, and implementation mapping.

A theorem such as “no invalid attack resolves” needs a useful validity definition, at least one legal resolving attack, and examples where the guard distinguishes missing anatomy, lack of knowledge, interception, and a released effect. A theorem that all actions are rejected is not acceptable.

Inspect theorem statements after elaboration with fully qualified names and enough unfolded definitions to review their meaning. Fingerprint the statement **and its semantic dependency closure**; hashing a theorem's name or type with opaque referenced definitions is insufficient change detection.

### 12.4 Build and recheck isolation

Choose and pin a released Lean toolchain after checking its actual supported build, axiom-audit, and rechecking commands. Do not let the live online manual select a toolchain implicitly. The toolchain pin and a successful capability probe are P1 deliverables.

Clean assurance builds must not consume untrusted precompiled proof objects. Resolve approved dependency sources, then build in an isolated environment without production credentials or database access. Record relevant environment overrides and reject undeclared package overrides. Caches may accelerate local work; the release dossier needs a clean/rechecked proof path.

Use `lean4checker --fresh` or the pinned toolchain's supported equivalent for the registered theorem closure. Where the pinned distribution supports trusted-statement comparison and independent external checkers, qualify that path and use it for unreviewed/generated proof submissions. Treat it as additional assurance, not a replacement for reviewing the specification. A missing or failed requested recheck cannot be reported as passed. [L1]

### 12.5 Publish the trust inventory

| Component | What remains trusted or assumed | How the campaign reduces risk |
|---|---|---|
| Specification meaning | The formal rule expresses the approved game behavior. | Independent semantic review, witnesses, counterexamples, statement closure diffs. |
| Lean logic/kernel/checkers | Their accepted reasoning is sound. | Pinned builds, axiom policy, rechecking, qualified independent checker where available. |
| Oracle compilation/runtime | Compiled execution corresponds to the model. | Kernel-checked small instance anchors; compiler identity; differential oracle tests. |
| Rust/port compiler and runtime | The concrete executable behaves as its source intends. | Exact binary identity, cross-profile tests where claimed, real execution evidence. |
| Adapter and extraction | The compared projection faithfully describes real state/content. | Field inventory, direct production calls, independent reader, mutation tests. |
| Hashing and identity plumbing | Digest computation, collision assumptions, and subject association are correct. | Domain-separated identities, retained bytes, negative rebinding tests. |
| Storage and host | Transactions, durable storage, fencing enforcement, and external clocks meet their modeled assumptions. | Real fault drills; explicit failures and threat boundary. |
| Test/orchestration system | Cases, counters, filters, and comparison logic do what the report says. | Deterministic recipes, independent rerun, harness mutation tests, retained logs. |

A trust inventory is required for each released coverage profile. “No assumptions” is not an acceptable default.

---

## 13. Implementation work packages and dependency order

All packages below are **not started** in this campaign document. Completion requires actual retained evidence. Packages are sized by coherent contracts, not dates or promised throughput.

### P0 — Baseline, decisions, and coverage inventory

**Prerequisites:** None.
**Owners:** Integrator and engine/domain reviewer.

Read the pinned `VISION`, `ROADMAP`, `DECISIONS`, `STRUCTURE`, arithmetic envelope, release, battle, information, and operations contracts. Capture the baseline described in §2. Populate the first transition/surface/extraction inventories from actual symbols and formats. Reproduce earlier motivating regressions without assuming they still fail.

Write the decision adopting an independent verification-only protocol, development tool, strict proof policy, and separate evidence dossier. Identify any requested behavior that is not yet an approved reference rule. Mark it `future-profile` rather than modifying the baseline.

**Outputs:** Baseline record, known-failure register, source/format inventory, campaign ownership, decision record, initial `reference-v1` profile.
**Exit gate:** Every scoped area has an owner and concrete implementation entry points; baseline failures are reproducible or explicitly unexecuted; no numerical or game-content tuning occurred.

### P1 — Lean package, proof policy, and minimal wire bridge

**Prerequisites:** P0.
**Owners:** Proof infrastructure and adapter maintainers.

Create the Lean package, pin its actual tested toolchain/dependencies, implement the theorem/axiom inventory, and qualify clean build/recheck behavior. Add the development-only Rust tool and a minimal numeric request/response protocol. Record any resulting reference identity change.

Add negative integrity fixtures: direct and transitive `sorry`, custom axiom, missing theorem, changed statement, malformed wire record, and an unknown semantic profile. Keep these fixtures outside the accepted theorem closure and run them expecting failure.

**Outputs:** Buildable skeleton, minimal real Rust adapter, protocol version 1, proof audit, toolchain capability report.
**Exit gate:** One harmless theorem passes; each malicious/incomplete fixture is rejected for the intended reason; normal engine execution has no Lean dependency.

### P2 — Numeric and identity vertical slice

**Prerequisites:** P1.
**Owners:** Numeric domain reviewer and proof maintainer.

Complete FND-01 through FND-08 and the first direct Rust helper comparisons. State/check floor, ceiling, overflow, constructors, sequence capacities, curves, time conversion, and identity boundaries. Implement FND-09/10's bit-level model and request vectors; proofs that require additional work remain visible until completed, not replaced by a native assertion.

**Outputs:** Foundation definitions/theorems, full-width vectors, small-domain explorer, first evidence report and shrinkable mismatch.
**Exit gate:** The floor-to-truncation and overflow-policy mutations are detected; all required foundation proofs pass the axiom gate; actual helper failures retain their classes.

### P3 — Full conformance protocol and semantic boundary tooling

**Prerequisites:** P2.
**Owners:** Adapter maintainer, with review from each domain owner.

Implement transition and continuous-trace modes; strict protocol parsing; profiles; state extraction; ordered events; explicit RNG requests; unsupported-feature handling; comparison; shrinking; and deterministic corpus recipes. Add the effect/mutation inventory checks and static projection-field coverage checks.

**Outputs:** CMP-01/02/03 tooling, extraction/transition/surface registries, literal wire corpus, result-status schema.
**Exit gate:** A delayed divergence is found without resynchronization, an omitted field fails coverage, and an unsupported variant cannot pass as a refusal. The tool calls production logic rather than a duplicated Rust model.

### P4 — World-state invariant model

**Prerequisites:** P3.
**Owners:** World/economy reviewer and proof maintainer.

Implement WLD-01 through WLD-09 plus primitive frame/composition lemmas for WLD-12. Cover every inventoried currency/item holder and in-scope transition constructor. Add ownership, transaction, commitment, membership, death, and invalid-input exploration. Draft WLD-10/11 interfaces for integration with the battle packages.

**Outputs:** World effect algebra, initialization proofs, lifecycle/conservation proofs, implementation comparisons.
**Exit gate:** Double-credit, duplicate-item, partial-transfer, dead-actor-new-action, and double-commitment-settlement mutations are detected. No unmodeled currency mutation is silently excluded.

### P5 — World, battle, and session scheduler models

**Prerequisites:** P4.
**Owners:** Scheduler/runtime reviewer and proof maintainer.

Implement TIM-01 through TIM-12. Resolve shared-instant semantics explicitly. Model the legacy laboratory path and live standing behavior separately. Add budget partitioning, generation overflow, stale wakes, leader death, missing controllers, and checkpoint suffix tests. Ensure all future-causal session fields are classified.

**Outputs:** Queue/session transition definitions, safety/progress theorems with assumptions, same-instant profile table, restore/budget corpus.
**Exit gate:** Tie-break, stale-generation, dropped-plan-on-restore, and guard-reset-by-yield mutations are detected. A zero-work-budget or intentionally blocked laboratory run is never falsely certified as making progress.

### P6 — Anatomy, survival, injury, and equipment model

**Prerequisites:** P3 and foundation proofs.
**Owners:** Battle anatomy reviewer and proof maintainer.

Implement BTL-01 through BTL-06, BTL-13 through BTL-15, and the anatomical portion of BTL-18. Use current structures as the baseline while keeping approved future shapes separately versioned. Cover subtree loss, redundant survival, organ inventory, tissue compatibility, persistent injuries, care dimensions, prosthetics, and extraction.

**Outputs:** Body/survival/injury definitions, content witnesses, positive and negative anatomy corpus, carryover interface.
**Exit gate:** Nonvital-parent/vital-child, repeated-eye-destruction, tissue-mismatch, detached-bleed, and repeated-extraction errors are detected. Restore cannot reassign a stored injury to a different part.

### P7 — Targeting, source lifecycle, and decisive encounter model

**Prerequisites:** P5 and P6.
**Owners:** Battle execution reviewer and proof maintainer.

Implement BTL-07 through BTL-12 and BTL-16 through BTL-18. Prove the intended-target/actual-contact separation, source/generation rules, release boundary, spatial eligibility, boss milestone semantics, attribution, and stable settlement. Add the headless/two-headed/source-loss showcase and boss-with-guards cases.

**Outputs:** Target/impact and source models; decisive event model; authored-content instances; complete battle trace comparisons.
**Exit gate:** Wrong-part fallback, source-loss startup, released-projectile overcancellation, duplicate boss surge, and guard-kill boss-credit mutations are detected. Same-tick cases match the approved profile, not an invented ordering.

### P8 — Information policy and subjective projections

**Prerequisites:** P7.
**Owners:** Information-policy reviewer and proof maintainer.

Implement INF-01 through INF-10, BTL-19, and policy interfaces for INF-11/12. Build independent authorized-history equivalence, disclosure transitions, field-level surface coverage, content-access audits, positive controls, and actual paired-world tests.

**Outputs:** Reviewed information policy, projection/decision theorems, secret mutation corpus, actual serialization and legal-choice comparisons.
**Exit gate:** Hidden-health, unknown-phase, concealed-source, false-belief-truth-replacement, and refusal-message leaks are detected. An empty projector cannot pass positive controls.

### P9 — Content and release specification

**Prerequisites:** P7.
**Owners:** Content/release reviewer and proof maintainer.

Implement REL-01 through REL-12, staged independent artifact reading, strict negative parsing, cross-pack checks, and generic validator proofs. Identify the static obligations requiring per-artifact instance proofs and provide certificate construction/checking for them. Exercise all six packs' in-scope fields and reference links.

**Outputs:** Content/read/validation models, independent release projection, invalid artifact corpus, generic proofs, designated closed instance proofs.
**Exit gate:** Extra-file, wrong-pack, oversized zero-size container, trailing-bytes, wrong-engine, stale-schema, and exporter-omission cases are detected. The report distinguishes exported-term validation, independent byte inspection, checker execution, and instance proof.

### P10 — Durability, receipts, fencing, and publication

**Prerequisites:** P5, P8, and P9's subject-binding interfaces.
**Owners:** Server/storage reviewer and proof maintainer.

Implement TIM-13 through TIM-15 and INF-11. Define abstract transactions, commit acknowledgement uncertainty, takeover, replay, deduplication, and outbox delivery. Exercise the actual database-backed server at each important failure boundary. Keep database assumptions and public-security exclusions explicit.

**Outputs:** Durability protocol proofs, real crash/retry/fence drills, recipient isolation tests, recovery evidence.
**Exit gate:** A stale writer cannot commit; an uncertain commit is reconciled rather than assumed rolled back; duplicate delivery is handled by identity; a wrong principal cannot inspect another's receipt/publication. Missing database configuration fails the required drill rather than skipping it.

### P11 — Cross-subsystem composition and adversarial integration

**Prerequisites:** P4 through P10.
**Owners:** Integrator and independent cross-domain reviewer.

Complete WLD-10 through WLD-12, BTL-20, INF-12, and CMP-04/05. Prove the selected model compositions and run the entire §17 matrix. Include native trauma/condition/death callbacks around retained encounters, irreversible body loss across restore, and private causes in public receipts.

**Outputs:** Model composition theorems, full scenario/mutation matrix, matched continuous traces, minimized defects.
**Exit gate:** Every mandatory scenario has actual evidence, every registered in-scope effect has closure, and no component-level proof is presented as a composition proof without the connecting lemmas.

### P12 — Release-bound evidence production and local verification policy

**Prerequisites:** P9 through P11.
**Owners:** Integrator and verification operations maintainer.

Implement the dossier in §15, deterministic evidence manifests, exact subject-binding validation, local policy evaluation, reproducibility, and comparison of two implementation builds against the same profile. Keep verification artifacts outside release directories and proof dependencies outside production execution.

**Outputs:** Dossier writer/reader, subject verification command, coverage-policy evaluator, preserved reproduction recipe.
**Exit gate:** Wrong release, executable, adapter, spec, corpus, toolchain, feature set, or incomplete required evidence prevents a passing policy result. An unsigned dossier is never described as authenticated publisher approval.

### P13 — Campaign closure and operating handoff

**Prerequisites:** P12.
**Owners:** Integrator, independent reviewer, and project owner.

Perform a clean proof recheck, complete scoped conformance run, designated full repository integration gate, required real recovery drills, negative dossier tests, and an independent reproduction from retained inputs. Benchmark the verification loop and confirm no production causal dependency or behavior was added unintentionally.

Resolve or explicitly report all baseline failures. A failure outside this campaign can be retained as a separate repository issue, but any required campaign claim that depends on it remains blocked. Publish the scope/assumption matrix and maintenance instructions.

**Outputs:** Campaign completion report, reproducible dossier for a nominated reference release/build, current debt register, named maintainers.
**Exit gate:** §18 is satisfied. No future-profile item, implementation-refinement conjecture, missing test, or unsupported field is relabeled complete to close the campaign.

### 13.1 Dependency waves

```text
P0 → P1 → P2 → P3
                 ├── P4 world → P5 schedulers ──┐
                 └── P6 anatomy ───────────────┴→ P7 combat
                                                  ├── P8 information
                                                  └── P9 release
                         P5 + P8 + P9 → P10 durability
                         P4 through P10 → P11 composition → P12 dossier → P13 closure
```

These are completion dependencies. Interface exploration may begin earlier, but a package cannot pass its exit gate before its prerequisites. Within a wave, workers own disjoint Lean modules and test corpora. Shared types, profiles, protocol, dependency manifests, engine identity inputs, and composition lemmas have one integrator. Do not merge incompatible local meanings of `Dead`, `Released`, `PartId`, `Committed`, or `Visible`.

## 14. Build gates and evidence production

### 14.1 Proposed local commands

The following names are interface requirements to implement, not commands available in the inspected tree:

```sh
# Compile/recheck the registered theorem set and audit proof dependencies.
make verification-check

# Fast, deterministic vertical slices and selected regression corpus.
make verification-smoke

# Complete coverage-profile proof, conformance, negative, and mutation suites.
make verification-full PROFILE=reference-v1

# Bind completed evidence to one retained release and nominated executable.
make verification-release \
  RELEASE=/absolute/path/to/release \
  ENGINE=/absolute/path/to/archived/worldlab \
  PROFILE=reference-v1 \
  EVIDENCE=/new/output/directory

# Replay a failure or independently reproduce a dossier.
make verification-case CASE=verification/corpus/regressions/case.json
make verification-reproduce EVIDENCE=/path/to/evidence
```

The `ENGINE` argument must not become permission to label a library test process as that executable. The driver either invokes the nominated executable through a supported adapter boundary or records the actual adapter-linked engine binary separately and supplies parity evidence. Real server recovery uses the actual server executable and its binding.

Add `verification-check` and a stable smoke subset to the local integration gate only after they are reliable and their dependency policy is approved. Full conformance, exhaustive exploration, mutation, and database drills are explicitly requested qualification gates; they do not run silently on every small proof edit. Use the repository's existing focused-test workflow during development. [R1, R5]

### 14.2 Gate levels

| Gate | Required work | Passing means |
|---|---|---|
| G0: edit | Affected Lean modules, local axiom audit, focused implementation tests. | This change's immediate obligations were checked. |
| G1: integrate | Registered proofs, protocol/coverage checks, deterministic smoke corpus, changed-domain tests. | The integrated verification layer is internally consistent at this scope. |
| G2: qualify profile | All profile obligations, complete nominated finite domains, fixed-seed generated traces, mandatory mutations, §17 scenarios. | The nominated coverage profile has its required evidence. |
| G3: qualify subject | G2 plus exact release inspection, actual build identity, source/artifact checks, restore/recovery drills where claimed. | This identified subject satisfies the local verification evidence policy. |
| G4: reproduce | Clean proof recheck and independent rerun from retained bytes/recipes. | The dossier's claims are reproducible by another environment with the stated capabilities. |

Proof checking, checker execution, and implementation testing remain separate records even when one command runs them all.

### 14.3 Failure and status behavior

Use process exit `0` only when every requirement requested by the command/profile passed. Use nonzero results for semantic mismatch, invalid evidence, incomplete execution, unsupported features, and missing required infrastructure. Distinguish usage errors from test failures in diagnostics.

A report may contain `pass`, `fail`, `not-run`, `inconclusive`, `unsupported`, or justified `not-applicable` at the individual check level. `not-applicable` requires a profile-level reason; it cannot remove a feature present in the subject. The aggregate profile result is not passing while a required check is anything other than `pass`.

A known baseline failure may be displayed distinctly so it is not misattributed to a proof change. It must still block any requested claim that relies on that behavior. “No new failures” is a different result from “all required checks passed.”

### 14.4 Performance and reproducibility

Measure cold proof build, warm affected-module build, axiom audit, recheck, oracle startup, cases per second, peak memory, corpus storage, and full-profile work. Set numerical budgets from the first measured implementation and record them in the profile. These budgets constrain engineering cost; they do not change game semantics or permit omitted obligations.

Parallelize independent seeds/cases and proof modules where the tools permit. Order results deterministically by case identity. Never let worker completion order become oracle input order. Store seeds, generators, solver/tool versions where used, and precise exploration limits.

Avoid committing massive generated traces. Commit generators and minimized regressions; retain immutable complete evidence externally with integrity hashes and a documented retention location. A reproduction recipe that fetches a moving branch is not reproducible.

---

## 15. Verification dossier and release binding

### 15.1 Layout and role

A dossier is a separate directory or archive, not an extra payload inside the existing release:

```text
candidate.a2/                         existing nine-file release, unchanged
candidate.verification/
  verification.json                  canonical evidence manifest
  contracts.json                     exact evaluated obligation inventory
  proof-report.json                  theorem types, axioms, proof/recheck results
  conformance-report.json            cases, bounds, comparisons, failures
  content-report.json                reader/checker/instance-proof distinctions
  recovery-report.json               actual host/storage drills, when required
  mutation-report.json
  trust.json                         assumptions and exclusions
  reproduce.json                     commands, identities, inputs, environment
  files.json                         complete evidence-file lengths/digests
  cases/                             retained/minimized cases and trace prefixes
  logs/                              raw checker and test logs
```

Large retained releases and executables may live in a content-addressed archive rather than being duplicated in every dossier. The dossier must resolve them by immutable identity and verify the recovered bytes. It cannot depend on an unversioned local path.

This is initially an **evidence manifest**, not a cryptographically authenticated publisher attestation. A future signing policy can sign its canonical digest with independently managed trust roots. A signature would authenticate who made the claim, not turn tests into proofs.

### 15.2 Required manifest fields

| Field group | Required content and validation |
|---|---|
| Format | Closed `verification_format` and protocol versions; reject unsupported values and duplicate/unknown fields. |
| Subject: release | Release ID, exact manifest digest, payload identities, calibration binding, and complete engine requirement. |
| Subject: execution | Actual executable digest(s), target, toolchain, build profile, features, linked engine identity, and any nominated-build parity evidence. |
| Specification | Spec source closure digest, reviewed semantic-definition/statement closure digest, contract-set digest, and profile ID/digest. |
| Proof environment | Lean toolchain pin, dependency manifest/source digests, checker identities, axiom policy, requested and completed rechecks. |
| Adapter/extraction | Adapter source and binary digests, wire version, extraction-map digest, independent reader identity, and omitted/unsupported surfaces. |
| Workload | Corpus and generator digests, seeds, input logs, finite domains, trace depths, actual counts, filters, and resource limits. |
| Results | Per-contract evidence classes and statuses; summary derived mechanically from those records. |
| Assumptions | Trust inventory, environment assumptions, disclosure policy, unsupported/future-profile features, known failures. |
| Reproduction | Immutable input references, exact commands, relevant environment configuration, and actual exit results. |
| Evidence integrity | Closed roster of evidence files with lengths/digests; canonical core digest for the dossier itself. |

Record creation time and host diagnostics as provenance, not as proof of freshness or authority. Staleness is determined by exact subject/spec/profile/corpus bindings, not a calendar timestamp.

### 15.3 Identity rules

Changing the release, actual executable, relevant features, semantic definitions, theorem statements, axiom policy, adapter, extraction map, content-reader schema, or required corpus invalidates reuse of the affected evidence. A coverage-profile change must be explicit, reviewed, and visible in the dossier.

A proof refactor that preserves definitions/statements still requires rechecking the changed proof closure. It may reuse unaffected implementation test evidence only under a documented dependency rule and unchanged executable/adapter/profile/corpus bindings. Never reuse by filename similarity or commit ancestry alone.

A different implementation can use the same contract/profile identity but has a different execution subject. Its conformance result is independent; the Rust engine descriptor is not overwritten to match it.

### 15.4 Local assurance policy

Implement a pure policy evaluator that asks whether a dossier contains the required evidence for the exact nominated subject and profile. It validates the manifest, evidence roster, identities, coverage completeness, status, and trust-policy match.

The policy evaluator does not execute Lean in the live game loop or change `LoadedRelease`. It belongs to development/qualification tooling. Existing runtime compatibility and integrity checks remain mandatory.

A test-generated field called `pass` is not itself trustworthy evidence. The dossier records checker outputs, theorem/axiom audits, and reproducible workload results; the policy evaluator checks their association and integrity. Authentication of a remotely supplied dossier remains outside the initial trusted-local workflow.

---

## 16. Change control, defect handling, and execution discipline

### 16.1 The contract register

Every obligation in §§5–11 must have a machine-readable entry with:

```text
id
priority and owning area
plain-language contract
formal statement names and semantic definition dependencies
reference profile and implementation symbols
assumptions and applicability predicate
positive witnesses and negative examples
required evidence classes
proof status, checker-run status, conformance status, mutation status
case IDs and actual evidence references
implementation/extraction coverage and known gaps
owner, independent reviewer, and change history
```

Keep IDs stable. Replace or supersede a contract with a traceable new version rather than silently reusing its ID for a different theorem. “Future profile” is not “passed for reference-v1.”

### 16.2 Handling disagreement

When Lean and the engine disagree, classify the finding before changing either:

| Finding | Required response |
|---|---|
| Adapter/extraction defect | Fix the adapter; invalidate its affected historical evidence; rerun both positive and negative cases. |
| Incorrect model | Correct the specification through semantic review; show why the reference behavior is the intended rule. |
| Actual implementation defect | Add a minimal regression, obtain semantic review, fix without unauthorized tuning, run targeted/effect-level evaluation, then re-pin. |
| Ambiguous approved behavior | Record competing traces, choose and document one rule, and version the profile before resolving the proof. |
| Unsupported abstraction | Expand the model/adapter or narrow the requested claim explicitly; do not normalize away the difference. |
| Harness or oracle defect | Invalidate the affected evidence range and qualify the corrected tool. |
| Expected baseline failure | Preserve it visibly; block dependent claims until repaired or formally removed from a newly approved scope. |

Neither Rust output nor Lean output automatically wins a semantic dispute. The authoritative target is the reviewed game contract. The mathematical model supplies precision; executable behavior supplies reality; domain review decides intended meaning.

### 16.3 Pull-request acceptance

A semantic change includes the rule decision, model/statement changes, proofs, implementation changes where needed, adapter/extraction updates, positive and negative cases, and affected evidence. A proof-only change demonstrates unchanged semantic definitions/statements and passes proof integrity checks.

A content change triggers semantic validation and the applicable release scenarios. A public/subjective field change triggers information classification and paired-world tests. A future-causal state field triggers checkpoint/restore and extraction reviews. A new mutation path triggers world-invariant inventory review. A format change triggers independent-reader and wrong-version tests.

Do not require unrelated full-world reruns for every lemma refactor. Do require the complete affected profile and repository integration gate before claiming campaign closure or subject qualification.

### 16.4 Roles and review independence

The integrator owns shared interfaces and scope. A domain reviewer owns the meaning of each rule. A proof maintainer owns its Lean derivation. An adapter maintainer owns the concrete connection. A qualification reviewer verifies the evidence and trust statements.

One person may fill several roles, but a high-impact theorem statement and its implementation mapping need review independent of the proof author. AI workers are subject to the same separation: they may propose a changed statement, but cannot silently weaken it to finish an assignment.

Avoid concurrent edits to source-identity inputs, protocol, profiles, or shared foundational definitions. Assign those merges to one integrator and rerun downstream gates after integration, not only in isolated worktrees.

### 16.5 No proof by policy evasion

Reject changes that remove a hard case from the generator, sort away semantic event order, shrink widths, add an impossibly strong hypothesis, classify a visible leak as authorized merely to pass, change a panic to a refusal, or disable a failing assertion without a separately approved semantic decision.

Keep a visible verification-debt register. Debt may be valid engineering prioritization; it is never evidence of completion.

---

## 17. Required adversarial scenario matrix

Each row is a mandatory scenario family with explicit concrete instances at implementation time. Pair it with a minimally different valid control where applicable. `Proof + tests` means a model theorem and separate implementation evidence, not a claim that the test is the proof.

| Case | Scenario | Required result | Contracts |
|---|---|---|---|
| A01 | Negative fixed-point quotient. | Correct floor rather than truncation; exact error behavior for invalid divisor. | FND-01/02 |
| A02 | Product overflows before a later clamp or division would fit. | Narrow helper fails; wide helper follows its own exact contract. | FND-01/02 |
| A03 | Maximum unsigned duration/seed and invalid subminute fraction. | Correct rounding/RNG bits; invalid time refused or fails as specified. | FND-03/06/09 |
| A04 | Sequence/generation reaches its final representable value. | No silent wrap to a previously valid identity. | FND-07, TIM-04 |
| A05 | Exact-capacity and capacity+1 semantic sequences. | No dropped actor, wound candidate, item, or event. | FND-08, CMP-01 |
| A06 | Transfer retry and same request ID with different payload. | One committed transfer; conflicting payload rejected. | WLD-03/05, TIM-14 |
| A07 | Item simultaneously equipped, traded, and dropped through an interrupted action. | One valid owner/location at stable boundaries. | WLD-02/04/07 |
| A08 | Player dies with a queued new action and a previously released projectile. | New action cannot start; projectile obeys release policy. | WLD-06, BTL-11/12 |
| A09 | Shared episode leader dies; some party members did not join the raid. | Correct successor/order and no stranded or duplicated episode. | WLD-07, TIM-06 |
| A10 | Commitment expires while another action is being started. | Exact cutoff/leave-by behavior and one terminal settlement. | WLD-08, TIM-08 |
| A11 | Stale wake/condition event after renewal and after restore. | Superseded effect does not recur. | TIM-04/11 |
| A12 | Same-tick mutual lethal attacks, interruption, and end-of-fight check. | Matches the approved phase/release/death profile. | TIM-02, BTL-12/18 |
| A13 | Identical normalized input log under several positive work-budget partitions. | Same normalized causal trace and complete session state. | TIM-10/11 |
| A14 | Silent controller in live session and pending controller in laboratory mode. | Live world continues; laboratory contract remains distinct. | TIM-09 |
| A15 | Control takeover/revocation exactly at a decision cutoff. | Correct generation and authoritative order; no late replacement. | TIM-08, INF-09/11 |
| A16 | World event arrives while retained battle state is temporarily held by its stepper. | One owner; boundary input applied at a valid instant. | WLD-10, TIM-12 |
| A17 | Skull Splitter against headless target, then two-headed target. | No invented head; specific eligible head binding. | BTL-07 |
| A18 | Restricted head attack intercepted by an arm/shield. | Intent remains head-directed; actual impact and local effects identify the interception. | BTL-08 |
| A19 | Target head disappears between startup and resolution. | Explicit cancel/empty/authorized-retarget policy, never arbitrary body fallback. | BTL-07/11 |
| A20 | Nonvital neck removal takes a vital child head; one of two redundant heads remains. | Subtree and creature-specific survival are correct in both cases. | BTL-02/03 |
| A21 | Repeated eye-loss application and loss of all visual organs. | No duplicate organ consumption; declared sight loss with remaining senses intact. | BTL-04/05/19 |
| A22 | Bone injury on vine; flesh injury on artificial part. | Only compatible injury mechanisms apply. | BTL-04/13 |
| A23 | Two identical Bite definitions on independent heads; one head lost. | Correct source instance remains, lost source cannot act. | BTL-10/11 |
| A24 | Tail severed during startup, after projectile release, and during sustained effect. | Three lifecycle outcomes follow explicit dependencies. | BTL-11/12 |
| A25 | Two-handed phase weapon draw with insufficient functional grip. | Real equipment state and valid fallback/refusal, not a phantom weapon. | BTL-13 |
| A26 | Area attack includes a distant secondary target in the same row. | Per-target range/selector validation. | BTL-09 |
| A27 | Severed part with old wounds; later healing/treatment and a new battle. | No detached-tissue bleed; preserved impairment; care semantics intact. | BTL-06/14 |
| A28 | Regrown/replaced part reuses a slot while an old action and reward are pending. | Fresh generation; no stale action or duplicate extraction reward. | FND-07, BTL-10/15 |
| A29 | Boss dies at maximum opposing tide with guards alive. | Reviewed decisive tide transition before next relevant decision; fight not ended merely by boss death. | BTL-16 |
| A30 | False death, phase transition, delayed bleed death, two bosses, or killer already dead. | Correct milestone identity, attribution, and exactly one eligible settlement. | BTL-16/17, WLD-11 |
| A31 | Friendly kill or guard killing blow near boss death. | No accidental enemy-felled credit or boss last-hit reward. | BTL-17 |
| A32 | Boss phase is never entered or never observed. | No fabricated player knowledge of that phase. | BTL-17, INF-08 |
| A33 | Same subjective history but different hidden health/cooldown/anatomy. | Same policy-allowed view, choices, and eligible native decision inputs. | INF-02/03/06 |
| A34 | A wrong rumor has a different underlying truth in the paired world. | Belief stays the same until an authorized disclosure changes it. | INF-04/12 |
| A35 | Hidden cause/lie event ID appears in a refusal, journal, or receipt. | Not disclosed unless explicitly authorized by policy. | INF-07/08/11 |
| A36 | Blind actor, audible opponent, remembered position, concealed source clock. | Correct remaining perception without restored visual precision or identity. | INF-05/06, BTL-19 |
| A37 | Rendering/tracing enabled versus disabled; human/native labels swapped with equal normalized commands. | Causal equivalence at the registered scope. | INF-09/10, BTL-20 |
| A38 | Unknown JSON field, escaped duplicate key, trailing pack bytes, or huge zero-size sequence. | Bounded, typed rejection; no silent truncation/default. | REL-04/05 |
| A39 | Missing/extra release file, symlink, swapped pack, wrong fingerprint/engine. | Loader rejects for the correct reason. | REL-03/07/09 |
| A40 | Input release changes after verification; source tree is absent or moved. | Retained verified bytes are authoritative; no hidden recompile/fallback. | REL-08/10 |
| A41 | Crash before commit, after durable commit before acknowledgement, and after publish before acknowledgement. | Rollback/unknown/delivery-repeat distinctions are correct. | TIM-13/14/15 |
| A42 | Old writer attempts a commit after a new owner epoch is installed. | Fence rejects stale authority. | TIM-13 |
| A43 | Checkpoint/journal gap, corruption, wrong executable, or missing release. | Recovery fails closed, with no empty-world fallback. | TIM-11/13, REL-09/11 |
| A44 | Grant revoked before outbox/read; another principal probes request identity. | Recipient and generation isolation. | INF-11, TIM-15 |
| A45 | Dossier copied to a different release/build/spec/corpus, or required result is missing. | No passing local assurance decision. | REL-12, CMP-06 |
| A46 | Valid-looking proof imports an admitted result or changes a critical hypothesis. | Axiom or independent statement gate rejects it. | §12 proof integrity |

For profiles without a future mechanic such as regeneration, keep the relevant extension case in a separate future-profile corpus and test that reference-v1 rejects unsupported declarations. Do not count a hypothetical engine behavior as exercised. The reference profile must still exercise source-generation freshness through an actually supported replacement/rebinding path, or clearly report that limit.

---

## 18. Completion criteria and continuing operation

### 18.1 Model completion

All applicable registered foundation, world, timing, battle, release, and information obligations have reviewed formal statements and accepted proofs under the campaign's axiom policy. Initialization, preservation, failure behavior, frame conditions, and the required compositions are covered—not only helper arithmetic.

Each safety-critical precondition has a reviewed origin and a satisfiable witness where appropriate. Environmental liveness assumptions, disclosure permissions, bounded-failure semantics, and future-profile features are explicit. No admitted theorem is transitively required by the accepted set.

### 18.2 Implementation-connection completion

Every inventoried in-scope transition and controller surface is classified and mapped. Actual production functions are exercised through reviewed adapters. Continuous traces, full-width boundaries, designated completed finite domains, negative artifacts, and all applicable §17 cases have retained results.

Every mandatory semantic mutation is detected by its intended gate. Restore tests include the full session's future-causal state. The real database drills run successfully for any dossier claiming durable-host coverage. Independent content inspection and extraction omissions are reported accurately.

This is conformance completion, not universal implementation-refinement completion.

### 18.3 Artifact and operational completion

One nominated reference release and its actual executable build have a complete reproducible dossier outside the release directory. Dossier rebinding/omission tests fail as intended. Production execution remains independent of Lean and the verification tool. The existing runtime release/engine checks remain intact.

A second environment can reproduce the claimed proof checks and implementation evidence using the retained bytes, pins, profiles, and recipes. The complete integration gate is actually run before claiming it passed. Open failures and exclusions are visible in the completion report.

### 18.4 Success measures

Report contract coverage by domain, actual accepted theorem count, nonstandard axiom count, mapped versus unmapped transitions/surfaces/fields, tested versus unsupported variants, completed exhaustive domains, mandatory mutation-detection coverage, recovery-drill results, reproduction success, verification-loop resource cost, and defects/ambiguities resolved.

Never use proof lines, total generated cases, or a single coverage percentage as the primary success metric. A million trivial cases do not compensate for missing the one source-loss or authority-revocation transition that matters.

Track assurance separately from balance and product quality. Worldlab remains responsible for empirical evaluation of cooperation, survivability, economy, and stories. A proved conservation rule does not imply a good economy; a proved scheduler does not imply a fun pacing policy.

### 18.5 After the campaign

New mechanics extend the closed semantic vocabulary and the applicable coverage profile. New content reuses generic theorems and supplies new validation evidence. Ports add independent adapters and execution subjects. Proof refactors recheck their closure without silently changing semantics.

Prioritize any later universal refinement effort by concrete risk: a small arithmetic module, decoder, source lifecycle, or ownership primitive is a more credible target than an undifferentiated “prove the whole game” project. Such work can strengthen individual rows from conformance to implementation proof without rewriting the campaign's evidence vocabulary.

---

## 19. Initial execution brief

Start at the nominated reference commit, not whatever `main` happens to contain when a worker begins. Read the binding design contracts and record the actual baseline. Do not repair or retune gameplay while constructing the first adapter.

Implement P0 and P1, then finish the P2 vertical slice: exact negative floor division; a checked-overflow case; the actual Rust helper call; a Lean model theorem under the standard-axiom policy; a wire fixture; a deliberate semantic mutation; and a retained evidence record. This slice must work before parallelizing the larger domains.

Each implementation handoff must report the package and contract IDs; files changed; statement/definition changes; actual commands and exit results; proof axioms/recheck status; implementation cases and mutations exercised; first remaining gap; and any changed source/artifact identities. Do not substitute a design narrative for executed results.

When blocked, preserve the counterexample, incomplete theorem, or unsupported boundary and continue only on independent packages. Do not ask another worker to assume the blocked property, replace it with an axiom, or remove its tests. An honest red obligation is useful engineering information.

**Final campaign standard:** the formal model states what the world is allowed to do; proofs establish coherence of those stated rules; independent conformance checks continually test whether the actual world obeys them; and the dossier says exactly where each assurance stops.

---

## 20. Sources

Repository facts above were checked through the connected repository at commit `009888d12b01a50e85e03cd3ec9f7ff271c10ca9`. These references support the baseline, not a claim that the repository's documented tests were rerun. Additional source discovery is deliberately part of P0.

### Repository references

- **[R1]** `AGENTS.md`, especially hard invariants, controller boundary, content/identity rules, and local testing policy.
- **[R2]** `docs/architecture.md`, §§1–3: world scheduler, live sessions, causal checkpoint state, ownership, and state layout.
- **[R3]** `docs/BATTLE.md`, §§2–4: pure engine boundary, battle ordering, anatomy, impact pipeline, and source clocks.
- **[R4]** `docs/RELEASE-FORMAT.md`: nine-file artifact, identity inputs, immutable-byte loading, bounded decoding, cross-pack validation, and trust boundaries.
- **[R5]** `docs/OPERATIONS.md`: local server, scoped deduplication, durability/fencing, uncertain commit outcomes, recovery, at-least-once outbox, and tests.
- **[R6]** `crates/battle/src/perception.rs`, inspected lines 1–160: subjective view and source-aware/anatomical legal choices.
- **[R7]** `crates/battle/src/anatomy.rs`, inspected lines 1–210: wound compatibility, subtree loss, survival recomputation, equipment consequences, and unreleased-action cancellation.
- **[R8]** `docs/ROADMAP.md`, inspected lines 1–70: pinned-reference/port sequencing, no tuning to force parity, and qualification status.
- **[R9]** `docs/battle/STATUS.md`: dated test reports and current open findings; historical audit findings must be rechecked.
- **[R10]** `docs/PORTABILITY.md`: arithmetic, RNG, collection capacity, parsing, and format contracts.
- **[R11]** `crates/base/src/fixed.rs`, inspected lines 1–200: checked floor/ceiling helpers, wide division, bounded values, saturating scores, and curve validation.
- **[R12]** `crates/battle/src/lib.rs`: actual battle module boundaries and public API types.

Pinned repository root:

```text
https://github.com/joshuarli/aincrad2/tree/009888d12b01a50e85e03cd3ec9f7ff271c10ca9
```

### Lean primary references

These official pages were consulted on 2026-10-12. The `latest` documentation is a research reference, not the campaign's toolchain pin; P1 must pin and qualify the exact installed toolchain and checker capabilities.

- **[L1]** Lean Language Reference, “Validating a Lean Proof”: statements versus proofs, transitive axiom inspection, rechecking, and trusted-statement comparison.
- **[L2]** Lean Language Reference, “Tactic Reference”: proof-producing tactics and native-evaluation trust distinctions, including `native_decide` and `bv_decide`.
- **[L3]** Lean Language Reference, “Lake”: package layout, manifests, builds, and dependency/toolchain management.

```text
[L1] https://lean-lang.org/doc/reference/latest/ValidatingProofs/
[L2] https://lean-lang.org/doc/reference/latest/Tactic-Proofs/Tactic-Reference
[L3] https://lean-lang.org/doc/reference/latest/Build-Tools-and-Distribution/Lake/
```

### Historical motivation

The supplied “Audit Battle System Refinements” discussion motivates the Skull Splitter, decisive-boss tide, head/eye anatomy, source invalidation, and persistence scenarios. It is not used as evidence that any particular defect still exists at the inspected reference commit. Current implementation behavior must be reproduced and classified during P0.
