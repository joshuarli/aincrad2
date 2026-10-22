# Aincrad2: cost-aware verification and performance qualification before progression

Implement this end to end in `joshuarli/aincrad2`. This is a **developer-iteration, regression, memory, and measurement campaign**, not a change to simulation/gameplay content, a progression-tuning campaign, a rewrite of the test framework, or a new CI/PR workflow. Continue unattended through implementation, focused verification, documentation, and a concise completion report. Do not start expensive simulations merely because this prompt mentions them. Respect `AGENTS.md` and owning documentation.

Reference review: `main` at `dc600e65fd52c46746a319885695f28bffb302a9` on 2026-10-22. Inspect the current checkout: do not reset to that revision. Preserve unrelated work, existing run data, and owner decisions. Repo is private; it was read through GitHub. The developer host may be macOS or Linux; implement portable basic operation with host-specific measurement capabilities honestly detected and reported.

## Current checkpoint

The backlog owns progression-readiness evidence. This campaign adds bounded selection,
exact test accounting, deterministic work and memory signals, process cleanup, and concise
records. `--changed` also discovers ignored files beneath automatic catalogue paths. A
planner test covers that path, and the source fingerprint includes the file contents.

The previous passing Change records are stale for the current checkout. The first
Change attempt on the current edits found an uncovered `experiments/acceptance.py` path
and started no cases. The catalogue now routes the acceptance helper and its tests to
the bounded `experiments/acceptance` suite. A fresh plan for that path is Ready and
selects that gate.

The first complete changed-file Change run after that fix passed 27 declared cases
with 45 of 45 test executions passing across `analysis/story-report`, `docs/quality`,
`experiments/acceptance`, `static/determinism-bans`, `tooling/gate-planner` and
`tooling/process-supervision`. It omitted all 16 manual gates, deferred nothing and
left no Change sentinels unrun. Preparation took 60,509 ms and checks 9,150 ms; these
are verification durations, not paired performance results.

The process-supervision gate now includes a fixed-duration child observed by the host
sampler. `cargo check --tests -p xtask --bin xtask` passes. The current Edit plan has no
coverage gaps. Xcode access is approved; `cargo xtask gate plan` now compiles and runs.

The explicitly selected `worldlab/work-signals` run passed one seed-42, 100-player,
one-day sample on shipped content. It produced these deterministic work and sampled-memory
signals:

| Signal | Result | Scope |
|---|---:|---|
| Owned state | 8,662,198 B total; 86,622 B/player | Instrumented state bound |
| Allocation traffic | 191,808,850 B | One run |
| Snapshot | 1,523,354 B | Encoded snapshot |
| Chronicle | 1,480 B/player-day | Encoded chronicle |
| RSS | Recorded per run | Sampled benchmark process tree; not a continuous peak |

The run records source, executable, content and battle identities, final world hash, seed,
population and day cap. Whole-workload peak and saved-run directory bytes remain unmeasured.
The recorded elapsed time is diagnostic only.

`perf-gate-ready` failed before and after the first Scenario sample because an OrbStack VM kept the
18-core host busy. **Perf gate deferred: host busy.** Do not use timing from that window.
macOS reports workload CPU-pressure attribution as unavailable. The Linux workload-versus-
host estimate uses host-wide pressure and does not prove causation. No paired timing
comparator, predeclared threshold, or immutable baseline/candidate pair exists yet; memory
pressure cause is not distinguished. Acceptance C remains open. The timed gate has not
been rerun during this work, at the user's request.

No optimization was selected. The 103.7-second Change preparation observation is one
local run under host load, not a stable ranking or a reason to alter build profiles. Measure
repeated clean and warm preparation separately before choosing a build change. Then use a
ready host for paired release or iteration samples with unchanged workload pins. Keep the
existing progression budgets and sequence unchanged. Release speed still fails the
existing budget. The P3 prose checks pass on the saved diagnostic world; the standalone
scripted replay passes on the iteration build but still needs a witness matching the
frozen release batch. The current biography review and its required owner grade remain open in
[BACKLOG](docs/BACKLOG.md#storytelling-and-release-readiness). Visual acceptance is out
of scope. No progression seeds were run.

## Invariants and hard prohibitions

1. **Full is owner-invoked only.** Neither the automatic planner nor a fallback, dependency expansion, timer, Git hook, agent convention, or budget escalation may invoke `make ci`, `make test`, `make determinism`, `FULL=1 make battle-check`, `make exercise`, `make probe`, `make refs`, all-seed `worldlab batch`, full-release verification, 8-/20-seed progression qualification, or equivalent broad work. Manual commands retain their meaning. This list is not exhaustive: gate expensive operations by declared workload classes, not just literal command strings. No PR workflow is expected or should be added.
2. **Qualification seeds are sacred.** The progression sequence in `docs/ROADMAP.md` and `docs/TUNING.md` is three paired pilot seeds, eight-seed candidate screen, then **twenty fresh confirmation seeds after freezing** the candidate, with the shipped pack, no easing overlay, stall rule, survival/skill guardrails, and honest failures. The driver must never select, run, preview, cache-reuse, tune on, or spend the future confirmation set automatically. Small synthetic/test seeds are not qualification evidence. Do not make qualification less stringent to accelerate it.
3. **Simulation identity is a contract.** Code, pack fingerprint, seed and input log determine causal outcomes. Keep keyed RNG, integer/fixed-point arithmetic, subjective `AgentView`, ordered `Turn` application, snapshot/input-log replay and deterministic serialization. Performance-only rewrites must demonstrate identical relevant outputs and hashes on their declared witnesses; intentional gameplay changes are classified as such, compared separately, and never waved through a performance result. Instruments must never read world truth to influence decisions.
4. **No silent missing work.** Missing selector, incomplete fixture, absent required binary, unsupported host metric, unmatched test ID, timeout, skipped mandatory test or invalid baseline cannot become PASS. Explicitly classify BLOCKED, INCOMPLETE, DEFERRED or INCONCLUSIVE as appropriate; distinguish correctness failure, performance regression, semantic change and invalid measurement.
5. **Minimality.** Keep Cargo, `make`, existing `cargo xtask`, `worldlab`, `battlelab`, release producer and their shared code. No Buck2, Bazel, new benchmark service, daemon, DB, arbitrary dependency manager, cloud telemetry, new JS UI, or new general-purpose orchestrator. Implement a compact gate planner/runner in `xtask` (with small supporting files where sensible), plus adapters around existing operations. The new tool must replace redundancy rather than duplicate current owner logic. Keep all manually invoked broad tests available.
6. **Avoid global disruption.** No `cargo clean`, `make clean`, destructive removal of `runs/`/`batches/`, global store invalidation, overwriting the user's reference runs, changing pinned baselines automatically, or running a host-wide profiler by default. Worktree products and temporary outputs are isolated. Retain ordinary no-rustfmt/clippy gate conventions and existing determinism bans.

## 0. Inspect and measure the existing loop first

Read these owners before changes:

- `AGENTS.md`, `docs/ROADMAP.md`, `docs/BACKLOG.md`, `docs/DECISIONS.md`, `docs/OPERATIONS.md`, `docs/STRUCTURE.md`, `docs/architecture.md`, `docs/TUNING.md`, `docs/BALANCE.md`, `docs/BALANCE-MARKERS.md`, `docs/INSTRUMENTATION.md`, `docs/PERF.md`, `docs/worldlab.md`, `docs/VERIFICATION-STATUS.md`.
- `Makefile`, `Cargo.toml`, `.cargo/`, `rust-toolchain.toml`, `tools/slow-tests.txt`, `xtask/src/{main,ci}.rs`, `scripts/sample-run.sh`, `scripts/visual/vis`, `crates/allocation-audit`, `crates/worldlab/src/{main,exercise,matrix,progression_health,report,storage}.rs`, `crates/battlelab/src/{bench,measure,check}.rs` and existing tested simulation/agent/battle/runtime modules.
- `experiments/exercise-profile.kdl`, `experiments/exercise-counters.kdl`, `experiments/visual/baseline.json`, `experiments/README.md`, `experiments/tuning-campaign.json`, `calibration/`, and `benchmarks/aincrad` (the Harbor evaluation is a different benchmark purpose; do not conflate it with simulator perf).

The existing `make quick` **compiles all workspace tests first**, then runs a subset excluding heavy crates/tests. Its all-feature feature unification prevents repeated recompiles; arbitrary `-p` or feature selection can trade a short test for minutes of extra compilation. The first task is to measure selected cold/warm build+test commands (within a bounded subset), not replace that with a design assumption. Use the smallest product selection that actually improves time under the current toolchain and cache. Reuse compiled harnesses; do not `cargo test --no-run --workspace` in every edit loop.

The existing `make run` is audit-instrumented and phase-sampled; `worldlab bench` appends rows without gating; `battlelab bench` has its own recorder comparison; `make exercise` applies a strict three-seed 180-day **authored** profile and six budgets; `worldlab batch` has full replay/behavior gates; `cargo xtask ci` orchestrates comprehensive tests/determinism/battle. These distinct semantics must be preserved. A worldlab timing made with `allocation-audit` is **diagnostic**, not release-speed evidence. Most of the current test tooling is sound; the missing layer is selection, comparison, resource accounting, and terse reporting.

Deliver a short baseline inventory with actual target invocation, prepared binary profile, fixture cost, sample timing and memory scope for a small representative set. Do not benchmark the full simulation as part of inventory creation.

## 1. One authoritative gate catalogue, with **cost and impact** separately modeled

Add a small reviewable manifest under a conventional repository path, backed by simple validated structs in `xtask`. Each gate has a stable ID, owner/contract, source-path match and dependent-contract triggers, runtime adapter, exact selector, requested tier ceiling, prerequisite products/fixtures, expected runtime/memory/resource class, oracle, metric fields, budgets/baseline policy, output retention and manual-only status. Do not duplicate individual Rust test IDs when a family filter or harness discovery can provide them. Avoid a sprawling second source of simulation constants; refer to the owner configuration.

Two distinct graphs are required:

- **Build graph:** the actual Cargo dependencies and inputs needed for correct compilation, including content/assets/feature flags.
- **Verification graph:** what is useful and sufficient to investigate a change *now*. Nearly everything depends on `a2-sim`, but that does **not** imply every world, integration suite and progression seed belongs in the edit loop.

Discover source edits including staged, unstaged, untracked and relevant external content/fixtures. Accept explicit paths/components and a base revision range. If binary/pack inputs can change outside Git, include content digest/build identity and report non-reproducible dependencies rather than pretending a Git SHA covers them. Recompute selection if the input snapshot changes; a result qualifies the exact source and product hashes it ran.

Example catalogue families (verify exact test filters/CLI options in current checkout before committing them):

- `static/determinism-bans`: scoped `lint-floats` / `lint-banned`, especially deterministic crates.
- `base/math-rng`: numeric envelope, keyed RNG, duration/fixed-point boundaries.
- **Content compilation:** cardinal diagnostics, compiled-pack fingerprint, schema/lock and representative typed content.
- `battle/resolve`: scenario-level invariants, one seeded replay and measured recorder cost.
- `agent/view-decision`: subjective observation, belief/goal decision cases, `AgentView` nonleakage, deterministic decisions.
- `sim/scheduler-apply`: event ordering, turn validation, conservation, memory and scheduling work counters.
- `runtime/replay`: input log, saved checkpoint, session equivalence, format identities.
- `worldlab/storage`: serialization/digest/invariant/snapshot I/O and on-disk bytes.
- `analysis/story-report`: recognition, narration, biographies, cold/warm report rendering and memory.
- `server/gateway`: bounded local bridge/SQL/protocol tests using disposable owned resources where feasible.
- `progression/markers`: pure marker/gate logic, first-shortfall instrumentation and a strictly nonqualifying small smoke.
- `progression/long`: scenario/qualification class **manual-only**.

For a change to a high-fanout source (scheduler, RNG, serialization, content core), select a **bounded cross-layer sentinel set**: a unit/negative test, one replay/hash witness, one saved-format/verifier witness if applicable, and a relevant counter/memory check. Record downstream unrun scope. For a changed test/fixture, include that case explicitly. For an unrecognized changed path, return a coverage gap requiring policy addition or an explicit scoped override; do not choose full verification.

Implement `cargo xtask gate plan` with machine-readable output and a human explanation per selected check. Tests must prove deterministic selection, transitive ownership, missing selector rejection, new/renamed path handling, and that no automatic plan includes manual-only gates even by alias/dependency. Use existing Makefile only as a thin optional front end, not a second policy owner.

## 2. Ruthlessly tiered, **non-escalating** execution

Use these scopes, not an automatic ladder. Their precise budgets are initial *targets to calibrate*, not promises about the current host:

- **Edit**: exact changed regression(s), direct owner tests and cheap counter/contract checks; aim for seconds, with an explicit capped setup/runtime budget. No 3-seed or heavy world initialization unless a specific tiny fixture is the test itself.
- **Change**: affected contract family + bounded cross-layer sentinels, one small fixed-world shape if relevant, sampled memory growth and selected performance check only if the build/host setup is available; aim for minutes, but report actual costs. This is the normal coherent-change handoff.
- **Scenario**: an explicitly selected named workload, e.g. a 200-player synthetic/short horizon, focused battle suite, one saved-world replay, content freeze, or selected report render; may be slow. Never enter Scenario merely because a diff is broad.
- **Manual qualification**: existing `make test`, `make ci`, `make determinism`, `make probe`, `make exercise`, full release/replay/battle suites, 3/8/20 progression trials, large-world 1000-player/10-floor/180-day scenarios, visual owner review and long-running realm tests. Only user-requested or explicitly owner-invoked commands, outside automated plan and prerequisites. Distinguish three-seed diagnostic, eight-seed screen, and twenty fresh holdout qualification in both UI and records.

Names like `make quick`, `make test`, `make ci` are **not** automatic fallbacks. Keep them as manual developer commands. Implement a direct/manual-only entry with clear human consent and a hard plan-time rejection of manual targets for automated runs; do not allow environment variables or nested targets to bypass selection by accident. Do not change progression semantics, seed counts, pack/config requirements or make optional screens appear to certify a gate.

Time limits apply to process groups with cleanup. Gate prerequisites count toward wall time and the report; do not silently begin a multi-minute all-workspace compile because the selected test name is small. When a necessary build exceeds the budget, return a truthful `INCOMPLETE` with the smallest resumable step. Limit reruns and retain a diagnostic record of unexecuted checks.

Use the existing `iteration`, `iteration-test`, and `release` profiles. The `release` profile with uninstrumented worldlab remains the speed authority; iteration is useful for fast **relative** feedback but must never satisfy release-speed gates. Keep identical feature/profile fingerprints across baseline and candidate; avoid cache thrashing between `-p`, `--workspace`, and feature selections. Measure build preparation separately from test execution. No global shared Cargo target dir across worktrees; share only artifacts/caches already approved by the repository.

## 3. One small structured event/result protocol

Let Cargo/libtest, existing xtask, battlelab, worldlab, and thin shell/Python adapters retain their own execution. Add a minimal common result record (JSONL events plus a final summary is fine) containing:

- schema version, gate ID, exact source snapshot, host, toolchain, executable hash, binary profile/features, content/battle/story/overlay/calibration/release fingerprints and fixture identity when applicable;
- exact command, expected/started/completed case counts, individual statuses, seed/actor/scenario selection, duration split into preparation/execute/teardown, skip/deferred reasons;
- correctness oracle and identity/hash/metric comparison result;
- measurement kind/unit/scope, raw sample location, baseline identity, summary estimate and uncertainty, threshold, resource/host-validity evidence;
- reproducible shortest command, log/artifact paths and overall verdict.

Do not parse rendered human tables when an existing JSON report exists: `exercise.json`, `evaluation.json`, `health.json`, `matrix.json`, `meta.json`, allocation/phase records. Adapt them; do not alter core data semantics to simplify tooling. For ordinary Rust tests, capture exact libtest outcomes with a robust adapter, accounting for ignored/filtered/zero-run tests. A zero-match selector is failure. Avoid a new test framework or wrapper per crate.

Do not treat a cached result as current after relevant source/content/profile/identity changes. Never automatically bless new baselines. Keep raw per-test and per-sample evidence outside git in an owned, bounded, immutable run directory with digest and retention policy; terse terminal output links to it. Publish no user-specific paths in reproducibility artifacts that leave the host. Large world output directories retain their existing immutable run semantics; do not rewrite, prune, or recycle them as cache entries without explicit authorization.

## 4. Paired performance, deterministic work metrics and host-state validity

Distinguish **three kinds** of performance evidence:

1. **Deterministic work/growth controls:** decisions, scheduled/pop events, state bytes/actor, allocation requests/bytes per decision or fight, row/lookup counters, encoded chronicle bytes per player-day, per-day invariants, output artifact sizes, replay/checkpoint counts, report bytes. Appropriate for Edit/Change where instrumentation is cheap. These counters are not elapsed-time speed claims.
2. **Uninstrumented timing/memory comparisons:** release/release or iteration/iteration of same profile, same input, same worker setting. Paired interleaved AB/BA or randomized balanced order, bounded warmups and sampling, raw pairs retained. Keep CPU and wall measurements, not just minimum/best-of; do not silently transplant published hardware references to a different machine. Ensure correctness/semantic-workload comparability before declaring a speedup.
3. **Profiling:** existing `allocation-audit`, `profile-phases.txt`, `scripts/sample-run.sh`, `battlelab bench`, platform `sample`/`perf` and optional memory-audit. Use to explain a confirmed regression, not as a speed gate. Phase clocks contain instrumentation overhead and can legitimately change measured run hashes only through permitted observer data (world causal identity must remain fixed).

Record **before, during and after** the sample window: host arch/OS, CPU count/topology and available effective CPU set, process/job concurrency, host and process CPU utilization, frequency/thermal readings if available, load/runqueue/pressure, memory available/swap, I/O pressure, and cgroup throttling/OOM events on Linux where cgroup v2 is available. On macOS use available process CPU, memory footprint/RSS and host pressure observations; label unsupported counters. Maintain a low-overhead shared observer, not a new monitoring process per microscopic operation. Host preflight and postflight alone are insufficient for a long sample.

Reserve mutually exclusive benchmark resources across agents/worktrees through a bounded, crash-safe lock/lease or existing workspace coordination, with explicit owned resource cleanup. Ordinary tests and compilation should run under sensible slot/memory quotas; expensive timing cases run serially (not parallel seeds), with a declared A2_WORKERS value. Never change the simulation's internal scheduling semantics to satisfy an external benchmark.

Classify contamination **causally**. External agent/host contention invalidates a timing comparison; memory pressure or throttling created by the candidate itself is relevant performance failure and must not be thrown out as noise. Mark host-invalid samples, preserving raw data; bounded retries with a predeclared limit, never sample until green. Busy host -> `DEFERRED` after bounded wait, not a fabricated PASS or an hour-long spin. Do not divide measured time by load average to 'correct' it.

Use confidence intervals/paired differences and thresholds defined before viewing results. Outcomes: within budget, regression, inconclusive. Use a practical absolute floor as well as relative threshold for tiny timings, and a historical accepted anchor alongside nearby A/B baseline to prevent gradual drift. For expensive runs with insufficient pairs, state `OBSERVATIONAL` rather than claim a precise p95. Hard existing budgets (e.g. state allocation under 393,216 B/player and encoded chronicle under 2,048 B/player-day) remain authoritative and distinct from new statistical regression warnings.

**Memory scopes must be explicit:** (a) deterministic owned-state allocation bound, sampled at specified checkpoints; (b) allocation traffic, per phase; (c) process peak RSS/footprint; (d) whole-workload process-tree/cgroup peak, with anonymous/file-cache accounting where possible; (e) saved-run and chronicle bytes. `ru_maxrss` of children is *maximum of a child*, not the sum/peak of all concurrent children. For Linux whole workloads use an isolated cgroup v2 where permitted; for macOS use a scoped process-tree sampler with stated limitations. Missing peak accounting -> `UNMEASURED`, not zero. The audit feature must not be used to claim uninstrumented speed.

## 5. Concrete regression cases across the actual architecture

Register a *small initial set*, measured and demonstrably actionable, and expand by mechanism. Start with the cases below, referring to owning API/test fixtures rather than inventing another source of game truth.

- **Toolchain/build overhead:** time and peak memory to compile the smallest Rust harness/binary plus incremental rebuild after a one-file edit; Cargo build graph/cache hits where available. Detect when `make quick`'s all-workspace precompile is dominating development, while keeping necessary all-feature consistency. Do not optimize by silently omitting relevant crate features.
- **`base` / content:** keyed RNG/fixed-point correctness and throughput counters, content/cardinal compile/validation, pack fingerprint and release-producer size/time. Compare identical content source and pack flags.
- **Agent cognition:** small deterministic view/decision fixture, subjective knowledge and safety tests, number of considered candidates and `ns_per_direct_decision`, allocation requests/bytes per decision, scaling with population/contacts. No new truth access, observer dependence or weakened decision contracts.
- **Simulation scheduler/resolve:** event/turn ordering, invariants, replay, `simulation_micros` (uninstrumented), `day100_ns_per_decision` where day 100 is actually reached, population scaling (small fixed sizes then 200/1000 explicit scenarios). A truncated world lacking the measurement must be `NOT_APPLICABLE`, not a zero-time pass. Preserve identical hashes for performance-only changes.
- **Battle:** `battlelab` selected scenario and seeded digest; recorder `full` versus others via existing `battlelab bench` (its best-of result is descriptive, not statistical proof); serious measurement uses independent pairs. Track per-fight CPU/time/allocations and output event counts; distinguish combat design changes from perf changes.
- **Persistence/runtime:** snapshot/digest encode/decode, final verification, replay from checkpoints, payload size, cold load, inputs/session reproducibility. Run a short release-backed session for controller changes when selected; do not launch PostgreSQL for pure model edits.
- **Worldlab and analysis:** saved-run metrics and `health`/`stuck` read paths, story recognition and chronicle decoding, `prose` without rendering, cold versus warm `history`/`motive` and cache footprints, output size. Separate simulation, serialization, observation, decision replay, HTML render, and saved artifact I/O. Small owned fixtures for Edit; current substantial reference runs only at explicit Scenario/Manual tier. Preserve the existing 8 GB cold-render budget and the 1.1× baseline policy where applicable rather than inventing fresh defaults.
- **Server/gateway:** deterministic local input and snapshot behavior, committed publication/event paging, disposable local PostgreSQL where explicitly relevant. No network service for ordinary offline edits. Measurement reports separate DB and app process metrics.
- **Progression diagnostics:** known first-shortfall/gate-tally cases, metrics reader coverage, balance-marker parser and static budget tests. A small seeded truncated smoke can test execution and output identity, **never** qualify a progression fraction. Larger paired/screen/confirmation trials remain outside automatic gates.

Preserve the existing exercise profile's **exact six measures and budget semantics** (`experiments/exercise-profile.kdl`): `simulation_micros`, `wall_micros`, `day100_ns_per_decision`, `kept_fight_ns`, `directory_bytes`, `state_bytes_per_player`. Their author-measured references and stop lines belong there, not in the new catalogue. Likewise `worldlab batch` release-speed and replay gates keep their accepted definitions. Do not convert older reference values into globally applicable promises.

## 6. Progression qualification is a **separate statistical protocol**

Do not combine performance validity with balance success or confuse either with qualitative acceptance. Establish these distinct layers in reporting:

- **Executable correctness:** invariants, exact replay, snapshot/pack identities, deterministic output, successful complete requested runs. Failure invalidates balance readings.
- **Performance/memory qualification:** already-defined hard budgets + valid host-scoped comparisons; a simulation may be correct and still too expensive.
- **Balance/progression:** valid, unchanged shipped pack/no easing overlay and the stalled-world causal chain; three paired seeds pilot, eight screen candidate, freeze candidate, twenty fresh confirmation seeds. Preserve requested denominator, censored non-clears, survival and rank guardrails, 3-floor 200-player prerequisite, then 500-player Floor 5 at 60 days and 1,000-player Floor 10 at 120 days with the existing 18/20 rule. Failures and missing runs cannot be dropped to improve results.
- **Human qualitative readiness:** biography owner grade and narrative coherence, plus the current memory/encoded-chronicle failures recorded in `docs/BACKLOG.md`. This prequalification readiness is currently open; do not mark progression ready merely because this infrastructure campaign passes.

Prevent contamination of holdout seeds: keep confirmation sets sealed from tuning; never use them to choose candidates, re-run until success, or optimize low-level code with privileged knowledge of their outcomes. Paired baseline/candidate comparisons for balance need matching seed identities and appropriate statistics, but **timing** comparisons should not run two simulation worlds concurrently (contention). For causal invariants, a performance-only rewrite must match hashes; for deliberate content/behavior changes, label changed work and compare outcomes without claiming exact-semantic parity. Ablations and calibration grids remain deliberate experiments, not automatic regression cases.

## 7. Extremely concise, actionable reporting

Default stdout/stderr final output should be at most approximately 8 concise lines. One summary from structured artifacts, not LLM-written verdicts. Example **format only, not observed measurements**:

```text
GATE INCOMPLETE · agent/mind · source 01234567+dirty · 6/7 cases · 31s
Correctness  5 pass · 1 fail (belief::no_truth_leak) · 0 skip
Work         decisions 44,120→44,120 · same hash
Speed        94.3→100.2 ns/decision (+6.3%, inconclusive; budget +5%)
Memory       owned 80→81 KiB/player PASS · peak RSS not measured
Host         valid timing window · workers=1 · no external CPU contention
Unrun        1 relevant scenario (manual); progression 3/8/20 NOT RUN
Next         cargo xtask gate run --case agent/mind --tier edit
```

Report the **highest-priority actionable problem first**: correctness failure beats performance; broken fidelity beats speed; missing required work beats green; host-invalid timing produces `DEFERRED` not `PASS`. Include gate selection explanation via `plan --explain`; on failure show one minimal reproducer or focus test. Full details/artifacts/raw samples are available by stable run ID. Report actual test counts, profiles, seeds, memory definitions and units, not false precision. Do not bury one failing invariant under dozens of passing summaries.

A separate `cargo xtask gate status` may show the last evidence for each family, with source applicability and `STALE` after relevant changes. Do not show a historical wide run as current global success. No dashboards, tracking server, websites, historical DB, cloud upload or PR status machinery.

## 8. Agent-facing workflow and developer ergonomics

Proposed interface (implement exact spelling that best fits the current xtask CLI; document it and retain existing Make targets):

```sh
cargo xtask gate plan --changed --tier edit --explain
cargo xtask gate run --changed --tier edit
cargo xtask gate run --changed --tier change
cargo xtask gate plan --case sim/scheduler --tier change
cargo xtask gate run --case battle/resolve --tier edit
cargo xtask gate status
```

A targeted agent loop is: edit -> plan -> smallest gate -> diagnose failure -> fix -> rerun failed exact case and required paired controls -> on coherent completion run the affected Change scope -> concise handoff with unresolved/manual scope. Do not auto-upgrade to Scenario/Full. Allow an agent to select a documented scenario only when the task requires that scenario; never auto-select qualification. When a time/host budget is exhausted, park measurement as incomplete with a reproducible command, preserving already completed correctness evidence.

Keep planned invocations shell-safe (argv arrays, no eval of manifest strings), bound output size, detect stale plans and cancelled child processes, and test that one agent cannot corrupt another agent's immutable samples. Session/worktree concurrency follows present repository rules and source pins. Build artifacts/fixtures share only when identities and ownership are safe. All background processes/timed-out children must be reaped; host reservation released on process death.

## 9. Performance optimization campaign after instrumentation is trustworthy

After the catalogue, runner, oracles, host telemetry, and baselines are validated, profile and fix the highest-cost *shared mechanism*, not whichever case happens to look largest. Prioritize:

1. Unnecessary recompilation/build-profile churn and repeated pack preparation in edit loops.
2. Agent view/decision allocation and population-dependent work, without any changed subjective information boundary.
3. Scheduler and resolver work/temporary state, keeping exact event order and causal hashes.
4. Battle recorder and event-copy overhead shared by full and headless execution.
5. Snapshot/chronicle growth, compression, replay and saved-world verification **without weakening per-day invariants or changing serialized causal semantics**.
6. Analysis/history rendering and cold cache memory, preserving byte output where the change is intended to be performance-only.

Use measured phase shares, deterministic counters and a before/after matched case to justify each optimization. A speedup is rejected if it makes a required fidelity or memory gate fail. Do not introduce blanket parallel simulation, unkeyed randomness, HashMap/HashSet in causal state, skipped validations, semantic sampling, unbounded caches, GPU work or background asynchronous evaluation as an optimization shortcut. Preserve the documented rejected optimizations in `docs/PERF.md`; reopen one only with new discriminating evidence. Avoid synthetic compiler benchmarks being used to prove game simulation speed.

## 10. Implementation gates (unattended and bounded)

**A. Catalogue/selection.** Implement manifest, deterministic planner, source/fixture identity, manual-only barrier and exact-case matching. Negative tests try to select `make ci`, `make exercise`, multi-seed qualification or manual targets through transitive prerequisites and must fail before starting a process. Confirm a touched one-test Rust source plans a narrow gate; a scheduler change plans a bounded cross-layer set; an unknown content file reports an uncovered path.

**B. Correctness runner/report.** Execute selected Rust, determinism-negative, battle, content and small simulation checks through existing tools. Record complete counts and a terse verdict. Timeouts/reap, missing IDs, zero runs, cache/worktree drift and mock failures get tests. Do not run comprehensive tests as part of implementing the framework.

**C. Work and resource signals.** Attach existing allocation/phase counters, performance cases, controlled memory and host telemetry; validate sample and comparison classification on synthetic fixed-duration and interference fixtures. Ensure no instrumentation-to-speed confusion. Prove baseline immutability, source/product pins, and host contention versus candidate-induced pressure classification.

**D. Representative integration.** Demonstrate actual Edit/Change selections for one cognition test, one battle case, one simulation/snapshot case, one report/chronicle case and one content/CLI test; show why selection is neither too broad nor silently incomplete. Exercise a short owned world **only if** its selected gate requires it. All larger progression cases remain unrun, including the three-seed diagnostic.

**E. First optimization.** Identify a measured shared overhead and remove it with exact matching outputs/hashes on affected fixtures plus a valid A/B perf+memory comparison. If no stable measurement or justified candidate is found, do not invent a speedup; leave a functioning framework and a ranked evidence-backed backlog.

**F. Documentation and closeout.** Update `AGENTS.md`, `docs/OPERATIONS.md`, `docs/PERF.md`, `docs/TUNING.md` only where the behavior/ownership requires it, and a short catalogue guide. Keep `ROADMAP`'s readiness and qualification policy unchanged. Preserve all manual Make targets. No PR/CI workflow, unsolicited full suite or changing budgets to green. Commit reviewed, coherent changes according to the repo's owner instructions. Finish with the compact gate summary, the source snapshot, selected/omitted scopes, measured improvement if supported, and reproduction instructions.

## Minimum acceptance assertions

- A routine focused source edit can complete without building the full workspace or simulating a large world, **when** its true dependency/test requirements allow that; measured build+verification cost is reported.
- A broad shared-engine edit selects a justified bounded sentinel set and reports what was intentionally unrun, rather than executing all descendants.
- All manual-only gates are unreachable from automatic selection, fallback, dependency expansion, and normal agent workflows. Even `make quick` is selected only by explicit policy, not blindly per edit.
- Every selected test ID runs and is counted; failed or missing required work cannot be hidden by a green summary.
- Performance/memory comparisons identify their measurement scope, executable/pack/profiles, sample validity and host state. External contention and candidate-generated resource pressure are distinct.
- The existing 384-KiB/player, chronicle-per-player-day, exercise budgets, determinism/replay, and progression 3/8/20 gates are unchanged; no relaxation through profiling or shorter tests.
- Retained baseline and candidate artifacts are immutable and cannot change across the measured pair. Old results become stale when their dependencies change.
- Source, unit, battle, simulation, rendering, and progression layers have discoverable owners; report output is short and actionable.
- No new broad, automated acceptance path; no Buck2 or parallel test framework. The owner can still manually invoke the existing full workflows at will.

The overriding success criterion is **fast, trustworthy agent iteration**: the smallest relevant test/performance/memory evidence for the change, with honest gaps and almost no ceremony. Save expensive simulation budgets for actual progression questions.
