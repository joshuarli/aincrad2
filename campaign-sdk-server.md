# Campaign: local TypeScript SDK, realm gateway, and AincradBench

Status: complete. Preflight baseline: `2d6b25b2`, verified 2026-10-18.
Owner authorized execution and local commits on 2026-10-18. No pushes or paid model calls.

Build a trusted local interface to the existing persistent realm, a Bun TypeScript SDK,
and Harbor gameplay tasks. Preserve subjective character knowledge, ordinary game rules,
and deterministic replay. The gateway never owns a second simulation.

Deliver these capabilities:

1. Generated Rust-to-TypeScript protocol, validated fixtures, and a deterministic offline transport.
2. A local HTTP gateway over the existing durable server, with persistent controller profiles.
3. Raw SDK, bounded controller runner, correlated activity outcomes, and a live journey example.
4. Subjective knowledge, navigation, combat, survival, social, economy, crafting, and raid helpers.
5. Replayable fresh-character admission into an ongoing realm, with one lifetime character per profile.
6. Five Harbor tasks with reference solutions, negative controls, and deterministic offline grading.
7. Local operating instructions, recovery evidence, and final resource measurements.

## Charter

Execute this document in order of prerequisites. Decide routine details within the bounds below,
record material judgments here, and continue until every deliverable passes or all remaining work
is parked behind a named hard stop. A parked or unexecuted gate is never a pass.

Feature completeness and behavioral parity precede optimization. Through P2, record resource costs
without gating normal regressions. Fix an egregious regression immediately when a focused warm
check exceeds 120 seconds or costs more than three times its comparable baseline. Diagnose the
cause first. Do not weaken an assertion, reduce the scenario, or change game balance to pass.
Existing correctness, bounded-memory, and integrity invariants remain mandatory in every phase.

Use the campaign mechanics and lane contract in the `orchestrate` skill and its
`references/campaigns.md`. The parent integrates, reviews, and verifies. It writes no feature code
while implementation lanes run. Give each lane its owned files, prerequisites, named checks,
forbidden files, and stopping condition. Each lane reports behavioral changes and unverified risks.

Keep at least three lanes busy whenever three disjoint slices are ready. Otherwise run every
ready disjoint slice up to the machine ceiling. P0 allows two lanes, P1 four, P2 three, and P3 two.
Count ready work after each report. Resume or replace a stopped lane in the same turn.
Overlap integration and its verification with the next ready tranche. Run checks on disjoint
inputs in separate worktrees. Never launch concurrent Cargo builds into the same target directory.
If verification queues dominate, assign a loop-speed lane before widening implementation.

Reserve 8 GiB RAM per Rust build lane and 2 GiB per TypeScript or docs lane. Reserve 12 GiB for
the host and retain 20 GiB free disk. Start with at most two Rust builds and four total lanes.
After measuring peak RSS, increase the ceiling to the smaller of eight lanes, available agent
slots, and the RAM budget. Do not add width while swap usage grows or available RAM falls
below the reserve. Use at most four Cargo jobs per build initially. Harbor trials get 2 CPUs,
4 GiB RAM, and 10 GiB storage each. Run at most two trials concurrently until measured.

Before any working-state write, ensure `/.work/` is excluded through `.git/info/exclude`.
Use `.work/wt/sdk-server-<lane>` for lane worktrees and `.work/tmp/sdk-server/<lane>` for scratch.
Set `TMPDIR` there. Never use `/tmp` or system temporary directories. Keep this document as the
only campaign plan and handoff. Durable judgments belong here, not in a second ledger.

Do not format, push, publish packages, deploy, touch another repository, or change the pinned
Rust nightly. Commit only when the owner explicitly authorizes local commits in the execution grant.
This document cannot supply that authorization.
Use a dedicated `campaign/sdk-server` branch. Every commit uses Conventional Commits with a
lowercase imperative subject of at most 72 characters. Put the item ID and reasoning in the body.
If commits are forbidden, use disjoint patch handoffs and preserve unfinished work without
claiming the commit-dependent worktree closeout passed. Never discard unrelated changes.

For failures, run the narrow repro and test one hypothesis at a time. After two failed hypotheses,
bisect inputs or the path. After three attempts or 45 minutes, park the item with the cause,
observations, and next experiment. Continue independent items. The parent gives recurring technical
blockers a design lane that round. Hard stops are missing execution authority, a forbidden effect,
unavailable prerequisites for a required gate, or inability to check any behavior in a slice.
No implementation item waits for the owner to make an ordinary technical decision.

## Decisions

### Owner decisions, 2026-10-18

- All services run locally and all callers are trusted. Omit authentication and security work:
  no accounts, passwords, bearer tokens, invitation system, TLS, CORS/CSRF system, auth rate limits,
  penetration tests, or bespoke process sandbox. Caller-selected profile names are identities for
  gameplay bookkeeping and are not authenticated. This supersedes the draft's public-player service
  and the earlier invitation policy. Bind the local service to loopback as its deployment target.
- One lifetime character per controller profile per realm. Permanent death remains final.
  Changing profile names is not prevented. This is a local gameplay convention, not an account limit.
- Session, checkpoint, and wire formats may be versioned with explicit incompatibility errors.
  Preserve existing realm data and its original executable and release. Do not migrate or erase an
  existing realm without a separate operator instruction. New-format tests use disposable realms.
- AincradBench uses Harbor's standard task and runner format, as RuneBench does.
- Tokio is forbidden. Use the local `~/d/h12tiny`, `~/d/hyper-futures-lite`, and
  `~/d/h2-futures-lite` checkouts for the network edge. Do not modify those repositories.
- Build the infrastructure before spending on model evaluation. Paid model calls are permitted only
  at final verification and only within a separately explicit monetary cap. No cap has been supplied,
  so the current paid-call budget is zero. Do not make a paid call to discover pricing or connectivity.
  An essential earlier model smoke may use `opencode2 --standalone` with a verified free model only.
  Free-provider rate limits are a reason to minimize calls, not to switch to a paid model.

### Prescribed decisions

- Extend `RealmWriter`, `Store`, and `GameSession`. Add `crates/gateway` (`a2-gateway`) for HTTP,
  `packages/sdk` for TypeScript, and `benchmarks/aincrad` for Harbor tasks. Keep network dependencies
  outside causal crates. Existing worldlab diagnostic modes remain supported.
- Choose a bounded private writer RPC over a Unix-domain socket on macOS and Linux. The socket lives
  under the realm's `.work/` scratch directory for development. Gateway requests select a local
  profile. The writer resolves its durable actor and generation, checks the existing active grant,
  and returns committed data. These checks preserve control semantics, not hostile-client security.
  A second `GameSession` and a persisted observation cache are forbidden. Revisit the bridge only if
  measured writer read cost cannot meet P3 budgets after removing unnecessary reads.
- Keep profile ownership in the server store, unique on `(realm, profile)` and `(realm, actor)`.
  Preserve server-assigned authority generations. A profile can bootstrap by an explicit operator
  claim of an uncontrolled seeded character, or later join with a fresh entrant. Neither flow can
  replace an active controller. A profile that claimed an actor cannot subsequently create another.
- Use HTTP request/response and bounded event polling. Defer WebSockets and browser implementation.
  Raw SDK operations are `observe`, `opportunities`, `submitTurn`, `setStandingPlan`, `getReceipt`,
  and `events`. Every response envelope identifies protocol, release, actor, generation, and the
  committed position where meaningful. Positions and cursors remain opaque strings in TypeScript.
- Retain receipt states `received`, `accepted`, `applied`, `rejected`, `superseded`, `expired`.
  A terminal receipt ends input processing. It does not prove a hunt, journey, or battle completed.
  Add typed actor-visible lifecycle events linking normalized input order, actor, opportunity,
  episode, and interruption or completion. Track command-to-episode associations at application.
  Group activity and actions that finish immediately need explicit cases. `completed()` returns
  evidence or a typed interruption, expiry, or unavailable-history result. It never fabricates success.
- Use a versioned compact NDJSON offline harness over `GameSession`, built as a worldlab subcommand.
  One request and one response envelope per line, maximum 8 MiB per frame, diagnostics on stderr.
  Advance only on explicit harness requests. This mode is diagnostic and cannot replace live pacing.
  Test split frames, multiple frames, UTF-8, truncated EOF, and explicit close. Never scrape `play`.
- Use Rust types and serde behavior as the SDK oracle. Generation covers protocol types plus server
  `Command`, `Intent`, `Receipt`, public events, and gateway envelopes. Generated declarations must
  have a deterministic regeneration check and runtime decoding. Do not hand-maintain a parallel
  game schema. Export generation metadata only through build/dev tooling.
- Retain all numeric wire representations. Current game protocol integers fit JavaScript's exact
  integer range, but reject fractions, overflow, and invalid fixed-capacity arrays. Preserve signed
  fact values, transparent IDs, defaults, missing versus null, externally tagged kebab-case variants,
  snake_case fields, custom result tags, and per-type unknown-field behavior. Do not coerce server
  position strings or content digests into numbers. Keep distinct ID types distinct in the SDK.
- Admission is a new authoritative input ordered by the writer. Append dense player IDs without
  renumbering existing actors. Extract an ordinary entrant constructor from seeded initialization
  without changing seeded output. Initialize at current world time using authored starting rules,
  with no retroactive history or catch-up income. Use the ordinary start location and starting map.
  Names come from unused nonretired, non-cast-reserved authored handles in deterministic order.
  No name editing or new identity choices are required. Key entrant draws by seed and assigned ID.
  Bound retained population at 1,000 and available eligible names, whichever is smaller; seeded
  populations above that cap remain readable but admit nobody. Dead slots count toward the cap.
  The cap is server admission policy recorded in normalized admission, never a content retuning.
- Commit admission, account-free profile assignment, initial grant, receipt, journal, and outbox in
  the same fenced transaction. On ambiguous commit acknowledgement, recover before retrying.
  Use `(realm, profile, enrollment_request_id)` and canonical payload equality for dedupe.
  Refused admission changes no actor-indexed state. All-dead or otherwise ended realms reject joins.
- Actor observations and helpers remain subjective because this is a game invariant. Local trust
  does not justify a map oracle, pack catalogue, true enemy HP, hidden boss moves, or a global
  chronicle in the SDK. Validation before an in-world action depends only on offered information.
  Test semantic noninterference with paired worlds, not network side channels or hostile callers.
- Bound queues and pages for correctness. Reuse the existing 64 KiB command limit, 64-event page,
  1,024 pending requests, and 4,096 pending publications from their Rust owners. Add a 64-request
  bridge queue, reject overflow as busy, a 5-second bridge deadline, and an 8 MiB response limit.
  Reuse these constants in generated metadata. Fail explicitly rather than truncating observations.
  Runtime queue work and DB waits must not happen under an HTTP connection lock.
- Gateway errors have typed categories: invalid input, missing profile, stale control, conflict,
  expired opportunity, incompatible version, busy, unavailable writer, and internal failure.
  Map malformed requests to 400, missing resources to 404, stale/conflicting state to 409,
  incompatible versions to 426, and temporary capacity or writer failure to 503. Receipts carry
  gameplay refusals. Preserve operator diagnostics separately. Do not classify errors by strings.
- Retries preserve the exact request ID and bytes after uncertain delivery. Retry only busy,
  unavailable, or transport failures, at most three attempts within 10 seconds, with abort support.
  A stale opportunity requires a fresh observation and new decision. Persist only client cursors,
  not arbitrary TS callbacks. Standing plans retain existing expiry and spending/resource rules.
- Shutdown stops ingress, cancels queued reads, resolves in-flight writes through receipts, closes
  owned sockets and child handles, and lets the existing writer drain. Use injected clocks for
  retry/cutoff tests. Failed startup and cancellation clean up only campaign-owned artifacts.

### Delegated decisions with bounds

- The protocol lane chooses the generator after testing the full serde fixture set against at most
  two maintained Rust-to-TS tools. Prefer a tool confined to dev dependencies. Tie-break on fewer
  changed runtime declarations, then smaller dependency tree. Reject tools that silently drop
  unsupported serde forms. If neither supports the contract, implement a fail-closed Rust AST
  exporter using existing parser tooling where possible. Never settle by changing wire behavior.
- The gateway lane chooses one maintained HTTP implementation. Compare standard library work with
  one established library. Do not handwrite an HTTP parser. Vet maintenance, license, transitive
  weight, and supported platforms. The parent alone updates shared manifests and lockfiles.
- Pin Bun, TypeScript, Harbor, and any benchmark Python tooling to exact supported versions in
  their normal package manifests. Verify Harbor schema and CLI against that version. Do not add
  provenance files or a second task manifest. Harbor is benchmark tooling, never a Rust dependency.
- Dependencies must keep causal runtime dependency closure unchanged. In P3, incremental protocol
  checks must be at most 10 seconds, leaf checks at most 30 seconds, SDK typecheck/tests at most
  10 seconds, and added release gateway binary at most 30 MiB. Added clean build CPU time must be
  at most 25% over the equivalent baseline server build. Measure actual binary/build deltas before
  keeping additions. Until P3 only the egregious loop rule and resource safety block feature work.
- The parent may split a lane along disjoint test or module files. Shared protocol/runtime/sim
  edits stay serialized under the engine workstream. Shared manifests, crate lists, format bumps,
  permanent decision docs, and this campaign document belong to the parent.

## Baseline and verification loop

The current checkout has protocol version 43, session format 2, and world save format 77.
There is no SDK, public gateway, account system, or fresh-character admission implementation.
`World::spawn` builds a fixed population and `GameSession::new` creates matching control vectors.
`RealmWriter::observe` and `opportunities` check fence and grant. Publications currently contain
receipts and projection references, not durable full observations or activity completions.
`worldlab play --json` mixes pretty JSON with diagnostic text. It is not a framed transport.

Preflight ran the commands below using the pinned nightly through `kache` and Linux `mold`.
The first invocation needed `/home/josh/.cargo/bin` added to `PATH`.
Export `RUSTC_WRAPPER=kache` and set `TMPDIR` to an existing `.work/tmp` directory in all examples.

| Check | Result and observed loop time |
| --- | --- |
| `cargo test --profile iteration-test -p a2-protocol shared_conformance_fixture_roundtrips -- --exact turn::tests::shared_conformance_fixture_roundtrips` | Pass, one test. Initial build 43.68 seconds wall, 231.34 seconds CPU; test under 0.01 seconds. |
| `cargo test --profile iteration-test -p a2-runtime --lib tests::read_hooks_are_parity_neutral_on_a_populated_session -- --exact` | Pass, one test. Initial invocation 221.90 seconds wall including build-lock waiting; warm invocation 0.41 seconds wall, 0.39 seconds CPU. Reads preserve checkpoint bytes and complete future execution digest. |
| Same protocol fixture, warm and uncontended | Pass, one test, 0.03 seconds wall. An earlier 38-second invocation waited for the runtime build lock and is excluded from warm timings. |
| `cargo test --profile iteration-test -p a2-runtime --lib tests::silent_external_controllers_do_not_stop_the_realm -- --exact` | Pass, one test, 0.36 seconds wall, 0.36 seconds CPU. Two silent controllers still reach the requested horizon. |

These are loop diagnostics, not release performance claims. The runtime build exposed existing
unused-code warnings in guild politics and battle validation. No baseline test failure has yet
been established. Do not describe unrun suites as green.
Docker is available. Bun and Harbor are absent from the observed PATH. No test database or matching
compiled release was provisioned in preflight. PostgreSQL recovery, live demo, TypeScript, Harbor,
and release performance gates are unexecuted. P0 must provision only disposable campaign resources.

P0 first exposes exact checks before relying on a slow loop. Target at most 10 seconds for a warm
protocol fixture, 30 seconds for a selected runtime test, and 10 seconds for TS checks. Exclude
initial compilation from the warm target, but record it. Never use `make quick` as an item loop:
it compiles workspace tests and is broader than this work needs.

Use two verification speeds:

- Item: one new/changed behavior test by exact name and the touched crate's compiler check.
  TS uses `bun test <file> --test-name-pattern <behavior>` and `bun run --cwd packages/sdk typecheck`.
- Phase: the complete parity corpus for affected areas, the touched runtime/server integration
  scenarios, and generated drift checks. The parent runs them on the integrated revision.

The existing PG tests require `A2_SERVER_TEST_DATABASE` and `A2_SERVER_TEST_RELEASE`.
Use a dedicated disposable database and an immutable release built from the candidate tree.
Never point them at an owner's realm. Example focused recovery gate:

```sh
cargo test --profile iteration-test -p a2-server --test postgres \
  durable_dedupe_conflicts_receipts_outbox_replay_and_revoke -- --ignored --exact --test-threads=1
```

After each engine-format change, regenerate the candidate release rather than reusing one from
another engine identity. P2 runs affected protocol, runtime, server, and worldlab suites because
late admission changes persistence and actor-indexed state. At close, run `make check`, the full
SDK/parity/Harbor oracle corpus, and `make determinism` once: these cover causal dependency drift
and replay across the new admission path. No workspace-wide Rust suite or `make ci` by default.
Widen only for a concrete uncovered integration risk and state it first. Never edit CI workflows.

For final time-based performance gates run `perf-gate-ready` immediately before and with `-1`
immediately after each measurement. Discard runs overlapping load. A busy host never counts as
passing and blocks claiming completion: report `perf gate deferred: host busy`. Memory and binary
size checks always run. Use uninstrumented release builds only in P3. Gateway overhead compares
the same candidate release, seed, inputs, and completed work with and without the gateway.
Historical comparisons load each executable's matching release with identical pack fingerprints.
Alternate baseline/candidate five times, report CPU time,
minimum and spread, and median wall time. Check errors and replay digests in every run.

## Sequence and ownership

Sizes describe lane sessions: S is at most half a session, M one session, L two sessions delivered
as one coherent capability. When an L slice exceeds context, replace the lane with a concise handoff.
All acceptance test names below are required new behavior names unless explicitly marked existing.

### P0: establish the foundation, widest two lanes

| Item | Size and prerequisites | Owned files | Acceptance |
| --- | --- | --- | --- |
| G0: baseline, exact loops, disposable realm | M, implementation grant | Parent: manifests, lockfiles, crate lists, campaign log. Loop lane: `tools/sdk-server/`, dedicated scratch | Time the existing protocol fixture and runtime `read_hooks_are_parity_neutral_on_a_populated_session`, `silent_external_controllers_do_not_stop_the_realm`, and checkpoint tests. Provision disposable PG, build matching release, run the existing named dedupe/recovery test. Record exact selected test counts and warm times. |
| T0: executable parity corpus | M, none; merges after G0 manifest decisions | Protocol lane: new fixtures in `tests/conformance/`, protocol exporter tooling, `packages/sdk/tests/protocol/` | Rust and TS consume the same cases for every exported wire type/variant and boundary rule. Add behavior-to-test rows in this document, not a separate register. Verify an intentionally wrong enum tag, missing source instance, and overflow each fail. |

### P1: complete every feature and its parity tests, widest four lanes

Start E1, S1, and the independent portion of B1 after G0. T1 starts after T0.
As soon as the raw transport and E1 envelopes merge, resume C1. Engine work remains one lane
through E2 and E3. Do not let an HTTP integration gate delay independent task authoring.

| Item | Size and prerequisites | Owned files | Acceptance |
| --- | --- | --- | --- |
| T1: generated protocol and offline SDK | L, T0; harness integration needs E1 | Protocol lane: exporter tooling, `packages/sdk/src/raw/`, `src/transport/offline*`, protocol tests | `protocol_parity` passes Rust and TS corpus, regeneration has no diff, `offline_world_and_battle_replay` matches complete Rust digest/outcomes after multiple turns and a real offered battle move. |
| E1: writer bridge and framed harness | L, G0; consume T0 fixtures | Engine lane: `crates/server/`, `crates/runtime/`, `crates/worldlab/src/` and their focused tests | `committed_reads_survive_takeover` proves coherent observations/opportunities and fence/generation behavior. `framed_session_replays_battle` drives the harness through world decisions and battle, tests frame boundaries, restores checkpoint, and compares final complete digest. |
| S1: local profiles and HTTP gateway | L, G0; bridge integration after E1 | Service lane: `crates/gateway/`, gateway tests. Requests server/schema edits through engine lane | `two_profiles_restart_without_duplicate_effects` covers seeded claim, commands, receipts, event cursor resume, writer/gateway restart, and one disconnected controller while another progresses. No auth setup. |
| E2: correlated lifecycle outcomes | L, E1 | Engine lane: protocol lifecycle types, sim episode ownership/settlement hooks, runtime/server outbox and tests | `applied_is_not_completed`, `group_and_interrupted_episode_correlation`, and `completion_replays_after_crash` prove exact command linkage for success, refusal, interruption, death, immediate actions, group actions, and replay. |
| C1: live SDK and controller runner | L, T1 and S1; completion integration after E2 | Client lane: `packages/sdk/src/transport/http*`, `src/runner/`, runner tests, `examples/agent-journey.ts` | `resume_never_replays_stale_choice` and `live_journey_replays` cover same-byte retry, fresh observation per opportunity, abort, cutoff, duplicate delivery, standing-plan fallback, world action and battle. |
| H1: subjective domain helpers | L, T1; live example integration after C1 | Helper lane: `packages/sdk/src/bot/`, helper tests and scout/trader/raid/combat examples | Knowledge, navigation, combat, survival, social, economy, crafting, and raid each have one working flow, one refusal/interruption, a step bound, expiry/abort, and actor-visible completion evidence. `paired_hidden_worlds_are_indistinguishable` includes reconnect and pre-action feedback. |
| E3: deterministic late admission | L, E2 and S1 | Engine lane: entrant construction in sim, actor-indexed state, runtime inputs/checkpoints, server transactions/schema and tests | `late_join_is_exactly_once` advances three simulated days, admits a fresh profile, runs both controllers, then replays/restores the same digest. `admission_refusal_is_atomic` covers duplicate/conflicting requests, names/cap exhaustion, dead profile, ended realm, concurrent joins, and crash windows. Preserve seeded construction parity. |
| B1: Harbor task infrastructure and scenarios | L, G0 for task skeleton; executable integration needs C1, H1, E3 | Benchmark lane: `benchmarks/aincrad/` only; no engine edits | Five standard Harbor tasks have deterministic reference solutions and negative controls. Oracle and do-nothing trials grade correctly through real SDK calls. No model calls needed. |

Service owns HTTP profile APIs; engine owns their durable schema and mutation. Protocol owns generated
output; engine owns new lifecycle/admission Rust types. The parent sequences these shared seams.
When four slots are full, prefer the engine critical path, protocol, service/client, then Harbor/helpers.
Unblocked helper and benchmark authoring replaces a waiting service lane immediately.

### P2: harden correctness and document the finished contracts, widest three lanes

Prerequisite: every P1 feature and parity row passes. Optimize nothing while a row is missing.

| Item | Size and prerequisites | Owned files | Acceptance |
| --- | --- | --- | --- |
| R1: crash and lifecycle matrix | M, P1 | Engine/service lanes retain their files, disjoint named test modules | Crash after commit before response, writer takeover, uncertain PG commit, generation replacement, pending admission, event retry, bridge saturation, shutdown, and explicit old-format rejection all preserve committed effects and replay. |
| R2: consumer parity and docs | M, P1 | Client lane: SDK README/API/examples; parent: `docs/OPERATIONS.md`, `docs/protocol.md`, `docs/STRUCTURE.md`, `docs/DECISIONS.md`, `docs/ROADMAP.md`, `AGENTS.md` | Every documented command runs on the disposable realm. Crate lists agree. Revise D53/D88 explicitly for the native client SDK generation; do not resurrect retired browser simulation or unrelated schemas. Document local trust, profile convention, fresh join versus claim, and format rejection. |
| R3: Harbor reproducibility | M, B1 | Benchmark lane | Each of five tasks passes oracle and rejects a task-specific plausible wrong strategy and do-nothing. Verifier replays the server-recorded inputs rather than trusting an agent-written result. Repeat deterministic transcripts twice with identical outcomes and rewards. |

### P3: measure, optimize, and perform final verification, widest two lanes

Prerequisite: P2 and every deliverable's feature/parity tests pass. This is the first phase for paid
model evaluation, dependency size tuning, HTTP batching/coalescing, package polish, or performance work.

| Item | Size and prerequisites | Owned files | Acceptance |
| --- | --- | --- | --- |
| O1: resource and loop budgets | M, P2 | Parent plus measurement lane, measured bottleneck files assigned exclusively | Run the comparison below and dependency/loop gates. Optimize only an attributed limiter, with parity unchanged. Record unmeasured or host-busy gates explicitly. |
| V1: final consumer/model verification | M, P2 | Benchmark/client lanes, no shared engine edits | Run clean-checkout local release, gateway, SDK demo, fresh join, replay, and all Harbor oracle/negative trials. A model run is optional unless the runner integration cannot be verified otherwise. Follow the cost policy below. |
| X1: close | S, O1 and V1 | Parent | No open P1/P2 correctness findings. Review the changed surface through ultrareview lenses, fix findings, retain active diagnostic consumers, remove obsolete temporary paths, verify integrated changes, and close worktrees through orchestrate lifecycle. |

## Acceptance details

### Protocol, observations, and helpers

Use existing `tests/conformance/turn.json`, `battle-move.json`, and other subject-area fixtures.
Generate a full observation from Rust. Add standing-plan, opportunity, receipt, lifecycle, and
admission fixtures. Cover every reachable exported variant, not just a type's happy path.
Golden fixtures are the expected Rust wire bytes, not outputs computed by the TS decoder itself.
Before changing engine formats, capture baseline seeded observations and outcomes for the same
scripted inputs. After entrant extraction, compare these decoded game values. Ignore only explicit
protocol-version fields and separately tested new lifecycle metadata. Old and new checkpoint digests
cannot match after a format bump. Within each engine version, checkpoint and replay digests must match.
Check serde defaults, absent/null fields, signed values, unknown tags/fields, capacity overflow,
protocol mismatch, and source/target/aim legality. Rust and TS must agree on normalized values and
rejection. A schema generator that merely compiles is insufficient.

Knowledge helpers retain `BeliefStatus`, evidence, confidence and retained confidence, source,
hops, learned and last-confirmed time. Unknown and contradicted beliefs stay distinct.
Navigation uses `map.ways` and known places. A believed route is an uncertain lead requiring an
explicit strategy decision. Combat uses only offered options, actual source instance/generation,
selected target group, and allowed aims. Never equate battle actor indices with `PlayerId`.
Survival uses current resources. Social and economic helpers tolerate refusal, missing people,
price changes, and interrupted work. A helper returns evidence and typed failure, with a default
maximum of 16 steps and caller-specified simulation expiry. Raw SDK calls remain available.

### Live gateway and persistence

Provide these local HTTP resources, selected by realm and a caller-supplied profile name:
`GET /v1/realms/:realm/profiles/:profile`, `/observation`, `/opportunities`, `/events`,
`POST .../commands`, `GET .../commands/:requestId`, and `POST .../join`.
Operator provisioning and seeded claims remain CLI operations. Profile selection provides no
protection against a trusted caller selecting another profile. State this plainly in the README.

Reads run at one committed writer position, with actor and generation in the envelope.
A failed transaction quarantines speculative state before any subsequent read.
Cursor delivery is at least once and deduplicated by event identity. Gateway polling must not
hold the publication backlog open. Keep the existing operator publisher/ack path functioning.
Do not acknowledge events merely because a client fetched a cursor page.

The full live scenario starts from an immutable candidate release and a disposable PG database,
claims two seeded actors, sends concurrent decisions, disconnects one controller, restarts gateway
and writer, and resumes cursors without duplicate game effects. A separate scenario admits a fresh
actor after three simulated days. Laboratory tests may advance horizons directly. The live demo
retains existing wall pacing and must exercise a real deadline using condition-based waits.

### Harbor format and cost policy

Use `benchmarks/aincrad/tasks/<scenario>/` with standard `task.toml`, `instruction.md`,
`environment/Dockerfile` or `environment/docker-compose.yaml`, `solution/solve.sh`, and `tests/test.sh`.
Use Harbor's Docker environment. Containerization is for reproducibility. Add no independent sandbox,
auth system, or hostile-code hardening. The main environment contains Bun, the installed SDK, and a
runnable local realm/gateway. Keep privileged grading code outside agent examples and SDK imports.
Harbor uploads verifier code after the agent phase. Grade game truth in the verifier only.

Five scenarios are required: discover an unknown route, disprove a false rumor, survive an incomplete
telegraph, honor a party/raid commitment across decisions, and resume after a forced disconnect.
Give each scenario a fixed seed/release, at most 64 commands, a stated simulation deadline, a
900-second agent limit, a 120-second verifier limit, and a 600-second build limit. Use deterministic
virtual horizons for reference and replay trials. A task must not accelerate the live realm's rules.
Separate scenario setup privileges from player actions and prove transcript equivalence to Rust replay.

Write exactly one standard reward file, `/logs/verifier/reward.txt`, with 0 or 1 on all grading paths.
Missing data or replay mismatch produces 0 plus diagnostics. Put detailed game metrics in Harbor's
existing artifact area: deadlines missed, refusals, resources, knowledge evidence, survival, and goal
outcome. Do not create a competing result format or runner. Host jobs/artifacts live under `.work/`.
Document exact pinned-version `harbor run` commands with oracle and no-op agents, and a selected
single task. Never substitute a custom benchmark CLI when Harbor integration is difficult.

No evaluation-model calls occur during infrastructure, ordinary testing, task creation, or reference solutions.
Use deterministic TS strategies, recorded tool sessions, fake provider responses for process plumbing,
Harbor oracle, and no-op trials first. Confirm missing observations, wrong routes, and bad outcomes
produce failures; no paid LLM is needed to make those assertions.

An earlier live-model smoke is allowed only when a specific unresolved integration behavior cannot
be established by those checks. Record that reason first. Use `opencode2 --standalone`, explicitly
select a model currently advertised as free, and verify that selection before launch. Permit at most
two smoke sessions for the entire campaign, one task each, at most five minutes per session. A 429
ends the attempt. Never retry automatically, rotate providers, fall back to paid, or run a model sweep.

Wire OpenCode through Harbor's agent extension point, using a small adapter only if the pinned
Harbor version lacks one. The verified local CLI is `opencode2 run --standalone --model <provider/model>
--format json <message>`. Test process startup, tool-session capture, timeout, exit propagation,
and child cleanup using a deterministic substitute before any provider call. The adapter must
reject a missing explicit model, unexpected provider substitution, or an unverified free selection.
Keep OpenCode state under the task's `.work/` directory using its supported settings. Do not reuse
an owner's background session. Harbor remains the scheduler and verifier.

At final verification, keep paid calls disabled unless the owner has supplied an explicit currency
cap and model/provider choice. A missing cap parks only the optional paid evaluation, not deterministic
acceptance. If spending is authorized later, enforce the cap in the runner and record actual usage.
Do not claim autonomous-model success from an oracle solution. Report oracle, free-model, and paid
results separately. No external evaluation-provider calls were made during preflight.

### Final measurements

Compare the candidate writer driven directly against that same writer driven through the gateway,
on one matching 200-character release, seed, admitted transcript, and 10 simulated minutes,
with 1 and 16 local polling controllers. Check identical complete causal digests within this engine.
Measure completed reads/commands, errors, RSS, queue peaks,
writer CPU, gateway CPU, request latency, release binary bytes, and incremental build cost.
A candidate warm read p95 must stay below 250 ms on an idle host, writer CPU overhead below 20%,
gateway RSS below 256 MiB, and all queues within declared bounds. The benchmark driver must not
saturate first. Use at least 200 successful reads per latency sample. Include reconnect/backlog work.
For historical build and binary deltas, build baseline `2d6b25b2` in a campaign-owned worktree during
P3 and compare equivalent server targets. Each engine loads its own matching release. Check seeded
behavior with the decoded parity corpus, never compare digests across changed formats.
Memory measurements always run. For the world's existing memory budgets, use the focused census
checks in `docs/PERF.md`; do not launch its long exercise batch without an identified uncovered risk.
If final time gates remain busy, park completion with the required deferred message.

## Execution boundary

This preflight edits only this draft. It starts no service campaign and authorizes no commits,
model spending, deployment, package publication, database mutation, or changes to sibling references.
An explicit later implementation launch may authorize local branches, lane worktrees, implementation,
local Conventional Commits, disposable PG/Harbor resources, and verification described here.
Apply any narrower owner instruction first. Pushing remains forbidden.

The owner has accepted these planned contract changes: local caller-selected profiles replacing
accounts; a generated TS consumer surface; actor-visible lifecycle events; replayable admission;
and version bumps with explicit rejection of older formats. Surface the actual symbols, format
versions, schema constraints, and transaction boundaries in the final report. This plan does not
permit deleting or migrating existing initialized realms. Archive requirements in existing recovery
contracts stay in force. No public network service, TLS setup, DNS, firewall change, or public release.

## Non-goals

No authentication or security project. No browser client, WebSocket transport, MCP requirement,
public enrollment, arbitrary character customization, post-death replacement, public deployment,
LLM simulated residents, world/battle retuning, pack catalogue, alternate authoritative loop,
CI edits, performance work before completeness, or paid evaluation before final verification.
No new campaign plan file, provenance register, task-generation framework, or custom benchmark runner.

## Reference and verified code map

Read the root `AGENTS.md`, [vision](docs/VISION.md), [roadmap](docs/ROADMAP.md),
[decisions](docs/DECISIONS.md), [architecture](docs/architecture.md), [protocol](docs/protocol.md),
[agents](docs/agents.md), [knowledge](docs/knowledge-and-social.md), [operations](docs/OPERATIONS.md),
[structure](docs/STRUCTURE.md), and [battle](docs/BATTLE.md) before changing their owning components.
Release behavior is in [format](docs/RELEASE-FORMAT.md), [producer](docs/RELEASE-PRODUCER.md),
and [worldlab release operation](docs/RELEASE-WORLDLAB.md). Resource budgets are in [performance](docs/PERF.md).

| Existing owner | Relevant behavior |
| --- | --- |
| `crates/protocol/src/{lib,turn,observation,session}.rs` | Protocol 43, serde contract, battle offers, subjective beliefs, standing plans and opportunities |
| `crates/base/src/ids.rs` | Transparent content/runtime IDs and their widths |
| `crates/runtime/src/lib.rs` and `src/tests.rs` | Session format 2, independent opportunities, normalized inputs, checkpoints, cutoff and revocation tests |
| `crates/server/src/lib.rs`, `schema.sql`, `src/main.rs` | Fenced writer, committed reads, durable dedupe/receipts, projection references, local operator CLI |
| `crates/server/tests/{postgres,live_recovery,pg_client}.rs` | Ignored tests requiring explicit disposable PG and matching release |
| `crates/sim/src/world.rs`, `state.rs`, `observation.rs` | Save format 77, seeded spawn, actor-indexed state and subjective projection |
| `crates/worldlab/src/main.rs`, `session_host.rs` | Diagnostic unframed play, deterministic session scenarios and replay |
| `tests/conformance/` | Existing Rust wire corpus; extend rather than replace |

The runnable reference for protocol and game parity is this Rust implementation and its existing
fixtures. rs-sdk supplies only the distinction between command acknowledgement and verified effects,
not game semantics or knowledge access. See its [README](https://github.com/MaxBittker/rs-sdk/blob/main/sdk/README.md)
and [API](https://github.com/MaxBittker/rs-sdk/blob/main/sdk/API.md).
[RuneBench](https://github.com/MaxBittker/runebench) uses Harbor.
Use the official [Harbor task documentation](https://github.com/harbor-framework/harbor/blob/main/docs/content/docs/tasks/index.mdx)
and [example task](https://github.com/harbor-framework/harbor/blob/main/examples/tasks/hello-world/task.toml).
The inspected example uses schema 1.4. Confirm the pinned runner version rather than assuming main
matches an installed package. Borrow its task format, not RuneBench's XP scoring or MCP dependency.

## Decision log

Append one line for each material delegated choice, including reason and a condition that reverses it.
2026-10-18: protocol tooling uses a dev-only fail-closed `syn` AST exporter. Both reviewed derive-based
tools require causal source annotations and cannot directly represent the custom outcome codec.
Revisit only if an independently checked replacement preserves every fixture with a smaller surface.
2026-10-18: HTTP edge uses local h12tiny 0.3.0 and its futures-lite Hyper/H2 forks, per owner instruction.
Enable HTTP/1 only. Relative sibling dependencies preserve the owner's workspace layout; linked
campaign worktrees use sibling symlinks under `.work/wt/`. Final size/build gates still apply.
2026-10-18: evaluation calls remain disabled; installed Harbor 0.24.0 locally under `.work/tools/harbor`.
2026-10-18: `make aincradbench-setup` is the owner-requested clean-checkout entry point.
Checked-in tooling provisions pinned tools, matching executables and releases, fixtures, and standard
Harbor task copies under `.work/`. Privileged grading tools enter through Harbor's verifier upload.
No required setup artifact may exist only in `.work/`. Verify regeneration before closeout.
2026-10-18: lifecycle work may change protocol 43 to 44, session format 2 to 3, and world save
format 77 to 78. Exact simulation transitions supply completion evidence. Receipts expose the
normalized input order for command correlation. Older initialized realms retain their original
executable and release. Revisit only with a separately authorized migration.

## Campaign log

2026-10-18: owner approved advance battle intentions for asynchronous controllers.
Offer choices from current subjective knowledge before readiness, then revalidate at
the ordinary combat occurrence; missing or invalid intentions use doctrine. Preserve
combat timing. The prior exact-ready request had no positive HTTP response window.
Engine, SDK and paced live verification of this contract remain open.

Integrated behavior checks (a lane pass remains distinct from parent verification):

| Behavior | Focused check | Latest evidence |
| --- | --- | --- |
| Pre-format observations and normalized outcomes retain Rust wire values | `pre_bump_seeded_wire_corpus_roundtrips_through_rust_types` | Parent pass, one protocol test |
| Helpers use Rust observations and retain hidden-world noninterference | `rust_full_and_paired_observations_keep_helper_decisions_inside_the_visible_view` | Parent pass in 37-test SDK batch |
| HTTP duplicates reach serde before JSON normalization | `two_profiles_restart_without_duplicate_effects` | Regression integrated; updated real PG run pending |
| Applied input and later completion retain one causal order through checkpoint restore | `completion_replays_after_crash_with_partial_act_refusal` | Engine lane pass; durable PG completion/recovery still pending |
| Group completion keeps its episode and participant correlation | `applied_is_not_completed_and_group_episode_completion_stays_correlated` | Engine lane pass |
| Interruptions and death use simulation transitions without tracing | `interrupted_activity_emits_a_causal_transition_without_tuning_capture`, `death_ends_the_current_activity_with_distinct_evidence` | Engine lane pass |
| Historical lifecycle cursors fail explicitly after retention | `lifecycle_history_is_actor_scoped_bounded_and_reports_unavailable_cursors` | Engine lane pass |
| Admitted activity can outlive its request deadline while the runner stops at its own deadline | Raw completion and runner expiry tests | Parent SDK pass at `458a0a48` |
| Fresh admission is replayable and preserves seeded construction | Focused sim/runtime admission checks | Engine lane pass; 200-actor three-day PG advance blocked pending profiling |
| Observation and opportunities describe one committed position | Protocol-45 runner and real PG committed reads | Parent SDK pass; engine PG lane pass |
| One exporter binary selects each invoking worktree | `one_exporter_binary_reads_and_writes_each_invocation_root` | Parent exporter regression pass |
| Build-script identity follows the invoking Cargo workspace | `invocation_manifest_directory_selects_source_identity` | Service lane pass; actual build-script entry invoked under two roots |

Append one line per phase with passed commands, failed/parked gates, and remaining deliverables.
2026-10-18: execution launched on `campaign/sdk-server` from `d692a51b`; baseline and protocol lanes
use `.work/wt/sdk-server-baseline` and `.work/wt/sdk-server-protocol`, respectively. Integration tree
is `/home/josh/d/aincrad2`. Each lane has its corresponding `campaign/sdk-server-<lane>` branch.
2026-10-18: latest Bun release is 1.4.3. Installed its GitHub musl build at
`.work/tools/bun/bun-linux-x64-musl/bun` because the host uses musl. No system install was changed.
2026-10-18: engine and service independent slices started in `.work/wt/sdk-server-engine` and
`.work/wt/sdk-server-service`, on corresponding `campaign/sdk-server-<lane>` branches. The already
passing protocol/runtime baseline permits implementation while G0's disposable PG build completes.
2026-10-18: G0 passed six exact protocol/runtime checks, a matching iteration server/cardinal build,
and the existing durable dedupe/recovery PG test (warm 1.36 seconds). The reusable fixture uses shared
`.work/tmp/sdk-server/baseline`; its container is `sdk-server-baseline` on loopback port 32769.
2026-10-18: integrated bridge/profile seam passed two frame/wire tests and the new real PG
`committed_reads_survive_takeover` test (0.33 seconds warm). Fixture relocation exposed its stored
release path; that disposable metadata was corrected before the passing run. Review added fencing
for all bridge operations, shared strict ingress, and replay of receipt IDs across control changes.
2026-10-18: generated protocol validators passed six Bun tests with 72 assertions and TypeScript
checking. Full observation, import alias, HTTP, and lifecycle parity remain open. Verification tree
is `.work/wt/sdk-server-verify`, detached at each checked revision, with its own scratch target.
2026-10-18: gateway uses local h12tiny and futures-lite sources; the normal dependency graph contains
no Tokio. Its five focused unit tests passed in the lane. Real TCP-to-writer restart tests are next.
2026-10-18: integrated gateway unit tests passed (5 tests). The lane's real PostgreSQL/TCP test
passed with two profiles, gateway SIGTERM/restart, identical terminal receipt retries, and one durable
request row. This test uses a rejected action. Successful effects, writer restart, disconnected
controller progress, and cursor recovery remain open S1/R1 coverage.
2026-10-18: integrated raw SDK, HTTP transport, and bounded runner passed 21 Bun tests with 118
assertions and TypeScript checking. Import resolution now distinguishes runtime opportunities from
storylet opportunities. HTTP deadline enforcement, Rust consumers of new bridge fixtures, full
observation parity, offline transport, lifecycle outcomes, and admission remain open.
2026-10-18: Harbor 0.24.0 and its development environment are pinned in the benchmark's normal
Python manifests. The former gateway lane now owns subjective helpers while the benchmark lane
authors real session fixtures. No evaluation-provider calls have been made.
2026-10-18: parent verification passed the integrated real gateway restart test (2.85 seconds),
`bridge_submission_is_idempotent_across_control_generation` (0.39 seconds), and
`committed_reads_survive_takeover` (0.43 seconds). Initial compilation took 110 and 56 seconds
for the two integration-test targets. These are build-loop observations, not final performance gates.
2026-10-18: subjective helpers and scout, trader, raid, and combat examples are integrated.
Nine focused helper tests passed with 46 assertions; SDK typechecking passed. True paired-world
projections and correlated completion evidence remain pending engine support. The helper lane
returns to successful-effect, writer restart, and cursor recovery coverage for S1/R1.
2026-10-18: integrated the bounded socket shutdown fix and framed offline session host. The lane's
framed test applies a world action and an offered battle move, then verifies its archive replay.
The HTTP deadline fix passed nine focused tests and SDK typechecking on the integrated tree.
2026-10-18: live successful-action verification exposed a 30-minute first opportunity cutoff.
The writer stayed healthy while the test waited in real time. Move disposable laboratory setup
close to that cutoff before starting normal paced serving; preserve the live deadline and 1:1 clock.
Bridge dispatch fairness and response writes blocking the writer remain open R1 findings.
2026-10-18: the detached `.work/wt/sdk-server-engine-baseline` captures protocol 43, session 2,
save 77 fixtures at `f583899a` before lifecycle format changes. The parent owns its integration
and removal alongside the other campaign worktrees.

2026-10-18: integrated bounded bridge dispatch and reply workers, pre-format Rust
observation/session/paired-world fixtures, the offline SDK adapter, and the checked-in
Harbor setup target. The lane's expanded real PG/TCP test applies a command, restarts
both gateway and writer, resumes its event cursor, and verifies one normalized input
order. Independent actor action progress remains under strengthening. Parent SDK
verification passed 37 tests with 196 assertions and TypeScript checking at `31b21e2a`.
Lifecycle formats, fresh admission, exhaustive wire variants, full setup regeneration,
real Harbor oracle/negative trials and final resource gates remain open. No provider
calls have been made.
2026-10-18: lifecycle implementation integrated at `9bb6697d`: protocol 44, session 3,
save 78, typed actor-visible transitions, receipt normalized order and durable outbox
publication. The bridge version now follows the game protocol so incompatible
gateway/writer pairs cannot relabel observations. Parent review removed a tracing
side effect and added typed-first duplicate-field validation at both ingress paths.
SDK completion integration, late admission and the final integrated PG matrix remain
open. All old initialized realm data and matching artifacts are preserved.

2026-10-18: integrated fresh admission, gateway and SDK `join`, correlated SDK completion,
and a runner deadline that returns the still-pending request ID. Parent verification
at `458a0a48` passed 50 focused SDK tests (2,867 assertions), TypeScript checking,
and 11 fake-CLI OpenCode adapter tests. No provider calls have occurred. Rust enum
witnesses now cover 505 variants; final integrated Rust exporter verification remains open.
2026-10-18: release identity investigation found a reused build-script executable
retaining a compile-time workspace path. Build scripts now select Cargo's invocation
manifest directory at runtime; the actual entrypoint regression passed in the service
lane. Matching final executables and releases are being regenerated. The 200-character
late-admission PG test stalls inside its first one-hour advance with the durable head
still at position zero; the engine lane is profiling that work before changing it.
2026-10-18: Harbor graders now require replayed applied outcomes and committed task
evidence. The authored Jagged Worm encounter at seed 6103 supplies the incomplete
telegraph fixture; invalid source and target choices fail its focused grader tests.
Full setup bring-up, real Harbor trials, current PG recovery matrix, live SDK verification
and P3 measurements remain unexecuted gates. Shared Rust build concurrency is capped
at two with two jobs each while available RAM and swap are monitored.

2026-10-18: first complete `make aincradbench-setup` passed with export-only stdout
and evaluated executable/task paths. Real Harbor trials exposed missing Compose, musl
C++ runtime, strategy-module staging and string-action guards; fixes are checked in or
in their owning lanes. No oracle reward has passed yet. Obsolete slow trials are
recorded as incomplete, never candidate passes. The shared PG fixture now listens on
32770; engine DDL drills use `aincrad`, service tests use isolated `aincradbench`.
2026-10-18: real PG admission checks passed six-write rollback/quarantine, capacity,
name exhaustion, dead lifetime profile, ended realm, concurrent duplicate enrollment
and lost COMMIT acknowledgement recovery in the engine lane. The DB lifecycle
checkpoint/recovery test passed in the service lane. Full 200-character three-day
controller execution and batch replay remain pending the current native build.
2026-10-18: profiling isolated repeated whole-pack fingerprints, then repeated encounter
state decoding. Native immutable-pack bindings and exact-frame read caches retain
full validation, snapshot parity and allocation accounting; 9 encounter and 26 census
checks passed in the engine lane. No final performance gate has run.
2026-10-18: the live SDK test reproduced starvation before any POST: the 100 ms writer
pacing advanced between separate observation and opportunity reads. Protocol 45 now
requires opportunities in the committed observation payload, and the runner consumes
that list. Session 3 and save 78 are unchanged. Parent SDK verification at `24e92ad1`
passed 54 tests (2,878 assertions) and TypeScript checking. Protocol-45 native artifacts,
live reruns, Harbor rewards and final gates remain pending. Earlier protocol-44 offline
world/battle archives passed Rust replay; they do not substitute for the final rerun.
2026-10-18: protocol-45 setup regeneration passed. Parent exporter checks passed four
Rust tests with one intentionally ignored fixture-refresh test. The SDK lane's final
offline world and battle tests passed with 36 assertions and Rust archive replay.
All four offline Harbor oracle tasks reached the verifier but failed final checkpoint
restoration. Archive inspection found completed fights inserted before earlier
expedition departures; a minimal simulation regression reproduces the ordering defect.
The engine fix and matching artifact regeneration are pending. These oracle failures
do not establish task success or a model result; provider calls remain zero.
2026-10-18: integrated chronological expedition insertion and retained verified reads
for settled encounters until their removal. The engine lane passed 11 expedition and
9 encounter tests. Parent protocol-45 worldlab verification passed all five framed
session tests, including decoded pre-bump observation/outcome parity and world/battle
archive replay. Parent verification of the future-cutoff runner regression passed
7 tests with 45 assertions and SDK typechecking. Harbor's overridden image command
required an entrypoint supervisor for forced-disconnect startup; syntax checks passed,
and the actual Harbor rerun remains pending. Advance intentions require protocol 46
and session format 4; implementation and final matching artifacts remain open.
2026-10-18: advance intentions integrated at `6085b83c`: protocol 46, session 4,
save 79. The runtime is the sole queued-intention owner; actual native consumption
supplies applied or typed combat-fallback refusal. The atomic observation now includes
exact simulation time, avoiding the displayed clock's 18:00 origin and lost milliseconds.
The engine lane passed all 27 runtime, 10 encounter, 11 expedition, 26 memory/census,
6 bridge tests and the pure current-knowledge projection regression. Parent reviewed
the reducer/ownership change; final SDK regeneration, matching native artifacts,
real PG replay/admission, paced HTTP and Harbor verification remain open.
2026-10-18: exact-time SDK consumers integrated at `c236b970`. Parent verification
passed 57 focused SDK tests with 2,904 assertions and typechecking, including the
18:00 display-clock offset and subminute expiry boundaries. The safe-town two-profile
paced gateway scenario passed in the service lane against its matching protocol-45
tuple, including real Wait1 completion and both writer/gateway restarts; the protocol-46
rerun remains open. The first false-rumor Harbor oracle passed. Other task policies and
all final repeated oracle/negative results remain open. Investigation found offline
startup draining world work after applying control, contrary to explicit advancement;
the SDK lane is reproducing/fixing it. The full 200-character three-day PG scenario
reached its horizon but failed checkpoint restoration on an overdue Travel continuation;
the engine lane is isolating that defect without changing the scenario or assertions.

2026-10-18: offline startup now stops at its applied control input and preserves the
first decision window. Parent verification passed startup/world archive replay and
the migrated defensive-choice grader's two positive/negative tests. The protocol-46
paced two-profile scenario passed in the service lane, including real completion and
writer/gateway restart. Historical group completion now filters participants by the
actual episode ID; parent verified the replacement-work regression and existing
party/raid wake regression. The full 200-character run then reached three days but
failed recovery because original actors lack a fame calendar day. Investigation
isolated encounter clock movement bypassing the normal calendar seal; its fix and
full recovery rerun remain open.
2026-10-18: the fresh adversarial review found accepted command polling could exceed
the runner's own expiry. The integrated fix retains the pending request ID and stops
at expiry. Parent typechecking and 58 focused SDK tests passed with 2,910 assertions.
Real Rust-backed seven-domain actions and paired hidden-state reconnects passed in
the SDK lane; stronger observable effect assertions and final matching-tuple reruns
remain open. O1 now has an isolated ordinary writer, identical admitted commands,
cursor backlog reads, bounded queue metrics and interleaved cases; only compilation
has passed. No final performance measurement, repeated Harbor matrix, clean-clone
setup verification, or model evaluation has been claimed.

2026-10-18: P1/P2 correctness gates passed. The final calendar fix passed its retained
encounter regression and checkpoint restore. The full 200-character, three-day
admission/controller scenario passed twice with identical every-batch replay and
checkpoint digest. All 22 PostgreSQL fault/recovery tests, 27 runtime tests and 19
server-library tests passed against matching protocol-46/session-4/save-79 artifacts.
The paced future-cutoff battle test passed through HTTP, native consumption and the
correlated Immediate event. Parent verification passed the three bridge saturation,
slow-reader and shutdown tests, plus eight Rust-backed helper/reconnect tests with
74 assertions. Knowledge proves clean Tell application and subjective reconnect
parity; the other helper flows additionally assert visible state changes.
2026-10-18: all 30 standard Harbor trials completed without runner exceptions:

| Scenario | Oracle, twice | Wrong strategy, twice | No-op, twice |
| --- | --- | --- | --- |
| Unknown route | 1 / 1 | 0 / 0 | 0 / 0 |
| False rumor | 1 / 1 | 0 / 0 | 0 / 0 |
| Incomplete telegraph | 1 / 1 | 0 / 0 | 0 / 0 |
| Party commitment | 1 / 1 | 0 / 0 | 0 / 0 |
| Forced disconnect | 1 / 1 | 0 / 0 | 0 / 0 |

Reference policies now retain pending defensive receipts, observe replacement
opportunities at bounded work boundaries and drain due work before closing a
successful archive. Grader goals and authored content were unchanged. The live
verifier now reads postcard results through `Store::receipt`. Its broad fault-record
error also covers the wrong strategy's deliberately changed retry key.
2026-10-18: `make aincradbench-setup` passed in a separate clone with no initial
`.work/`, including tool downloads, independent PostgreSQL setup and all task stages.
The checked-in two-profile demo passed after correcting relative Unix-socket parent
handling and BusyBox timeout options. Both profiles had clean Applied receipts;
a fresh actor joined and retried with one identity; checkpoint/takeover digests
matched. The SDK runner reported pending Travel at its documented expiry.
2026-10-18: P3 passed. The normal causal runtime dependency closure matches baseline
`2d6b25b2`, and all three Rust lockfiles exclude Tokio. Final adversarial review found
no remaining P1/P2 issue. No provider or model evaluation calls occurred. No push occurred.

The final release load comparison used the matching `f65d74b2` release, seed 17,
all 200 characters, and ten simulated minutes. Five interleaved samples per path and
polling width passed all 20 cases. Each case completed 208 observations, 32 resumed
event pages, and all 16 admitted Wait1 commands. Every case produced digest
`6e295d2339f04e99fbbb43eeefce96d22116297493de830975da27759a70ed1e`.
The scout now admits only its selected controllers when checking command completion.
Exact replay established that an earlier cohort's interruption was an intentional
NPC party invitation, covered by the existing proposal-interruption tests.

| Release measurement | Direct writer | Gateway path | Gate |
| --- | --- | --- | --- |
| One poller, median read p95, range | 11.471 ms, 11.224–13.030 | 11.407 ms, 11.290–13.982 | Below 250 ms |
| Sixteen pollers, median read p95, range | 63.540 ms, 60.467–64.448 | 62.307 ms, 60.492–69.494 | Below 250 ms |
| One poller, median writer CPU, range | 100 ms, 90–120 | 100 ms, 90–110 | Below 20% added writer CPU |
| Sixteen pollers, median writer CPU, range | 70 ms, 60–70 | 70 ms, 70–80 | Below 20% added writer CPU |
| Peak writer RSS | 56,564 KiB | 56,584 KiB | Existing focused memory/census checks passed |
| Peak gateway RSS | — | 6,216 KiB | Below 256 MiB |
| Peak pending requests / active sockets / reply dispatch | 16 / 16 / 1 | 16 / 16 / 1 | At most 64 / 133 / 70 |

CPU counters have 10 ms resolution. Writer CPU medians matched at both widths.
Minimum-of-five writer overhead estimates were 0% and 16.7%; the latter difference
was within the observed 20 ms combined spread. Gateway CPU was separately measured
at a median 70 ms per case. These results do not claim a total-process CPU reduction.
The driver used at most 6.9% of one core, with 32 cores available and 48 request slots
free at peak concurrency. Low CPU utilization and the bridge's 10 ms idle accept
polling indicate that fresh-connection waiting limits this workload.

Two uncached release builds per side alternated baseline and candidate, using empty
target directories, `KACHE_DISABLED=1`, the kache wrapper, and two Cargo jobs.
Both sides built only `a2-server --bin a2-server` with the unchanged release profile.
Baseline CPU samples were 389.76 and 417.92 seconds; candidate samples were 413.41
and 419.06 seconds. Minimum CPU cost increased 6.1%, below the 25% limit and within
the baseline's observed spread. Maximum compiler-child RSS was 2,049,940 KiB.
Server executable sizes were 147,754,176 and 157,951,000 bytes, including debug information.
The packaged gateway is 7,281,200 bytes, below 30 MiB. `make gateway-release` reproduces
that artifact by removing gateway DWARF while retaining its symbol table and causal identity.

Five guarded source-edit leaf checks took 0.28–0.35 seconds. Protocol checks took
0.28–0.30 seconds. SDK typechecking plus 58 focused tests and 2,910 assertions took
0.17–0.24 seconds. Every reported time gate had successful readiness checks before
and immediately after measurement. Earlier timings overlapping campaign builds were discarded.
Full workspace CI and optional model trials were not run. The real Harbor matrix,
clean setup/demo, admission, recovery, and focused engine/SDK tests passed as recorded above.

All registered campaign worktrees were removed after integration and artifact checks.
The old baseline's capture helpers were removed only after their author confirmed
that their outputs matched the three committed goldens and had no remaining consumers.
The independent clean-checkout fixture and matching native artifacts remain disposable
under `.work/`; setup recreates them. The two preexisting owner worktrees under
`.claude/worktrees/` remain unchanged. The closeout helper cannot exempt those paths
because its allowances require `.work/`. Campaign cleanup was checked manually,
and its marker was canceled without moving or deleting owner worktrees.

## For the owner afterwards

- Read the SDK quickstart, local operator instructions, actual contract/version changes, and final evidence.
- Review local campaign commits on `campaign/sdk-server`; no sibling repository is re-pinned automatically.
- Read separate statuses for the live demo, fresh admission, Harbor oracle tasks, model trials, and performance.
- Cherry-pick only after the focused integrated checks pass. Review is not an acceptance gate for the executor.
