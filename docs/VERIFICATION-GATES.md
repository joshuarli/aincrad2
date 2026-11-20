# Tiered verification gates

Use the gate catalogue to choose a bounded correctness check for a change. The catalogue
is [`xtask/gates.json`](../xtask/gates.json). `cargo xtask gate` applies it.
The gates do not replace Make targets or the progression protocol. D255 delegates that
protocol to the campaign integrator: choosing an appropriate named check does not require
a new owner approval.

## Campaign verification pyramid

This applies usr's `bench-pyramid`, `test-pyramid` and `test-audit` practices at
`f622cda807c3f19830375ede371edd75140ca66a` to the existing runners. Their generic manual-only
Full convention is an explicit-selection boundary here: the owner has authorized the
campaign's necessary qualification under D255. Keep costs bounded and scope visible;
do not promote a diagnostic result to a qualification claim.

| Tier | Required evidence | Selection and continuation |
|---|---|---|
| Edit | Changed behavior's exact regression, relevant controls, deterministic invariants and runner accounting | `gate run --changed --tier edit`; repair the affected contract before expanding |
| Change | The affected component's contracts and declared boundary sentinels, plus its smallest real benchmark | `gate run --changed --tier change`; benchmark selection is separate and explicit |
| Scenario | A named substantial simulation or measurement, with frozen inputs and a predeclared effect and cost | An explicit `--case` or the campaign's named benchmark workload; incomplete evidence remains scoped to that claim |
| Full | The named comprehensive Rust/CI suite or progression/reliability qualification | `gate manual --case ID` or the documented progression command; run when earned and needed, without asking the owner again |

Tiers are cost ceilings, not a ladder every edit must climb. A rejected mechanism returns
to the next hypothesis; a missing environment leaves a named pending item while other
work continues. A failed known baseline remains red, with D255's explicit rule for
measured nonregressing partial progress. No tier or workload may silently relax a balance,
correctness or resource target.

## Plan and run a bounded check

Plan checks before running them:

```sh
cargo xtask gate plan --changed --tier edit --explain
cargo xtask gate plan --path crates/agent/src/agent.rs --tier edit
cargo xtask gate plan --component simulation --tier change --json
```

`--changed` selects staged, unstaged, untracked and ignored paths under catalogue-owned
source paths against `HEAD`. `--base REV` changes the comparison commit. The planner
also fingerprints every file under `content/`, including ignored content files. It does
not scan ignored build products or dependency trees. Explicit `--path` values select only
those paths.
`--component` uses a component name from the catalogue. Repeat one selector to add inputs.
Do not combine `--changed` with explicit selectors or `--case` with paths or components.
A case is a gate ID, not a Rust test name.

Run a plan or a named gate with the same selector:

```sh
cargo xtask gate run --changed --tier edit
cargo xtask gate run --case sim/scheduler-apply --tier change
cargo xtask gate plan --case worldlab/work-signals --tier scenario --explain
cargo xtask gate run --case worldlab/work-signals --tier scenario
cargo xtask gate status
```

The planner reports unknown paths as a coverage gap. The runner records that gap without
starting any check. It records work above the requested tier as deferred. It never raises
the tier to fit a broad change. A `Change` plan expands only declared cross-layer sentinels
and reports the sentinels it leaves unrun at lower tiers.

A selected gate's fixed cases do not cover a changed file's own tests, so a plan also runs the
unit tests of each changed `crates/<dir>/src/` or `xtask/src/` module it covers: `src/a/b.rs`
runs the package's tests filtered by `a::b::`, and `lib.rs`, `main.rs` and `src/bin/` run
`tests::`. Plans list these as `module tests`. A failed module test fails the run; a filter
that matches nothing is reported as `no module tests (not a pass)`. This supplemental
module discovery does not require an inline unit test in every source file: a named
catalogue boundary witness still supplies the required contract proof. A discovered
module test that is ignored or does not finish leaves the run incomplete, including
when another test in the module passes. `--case` runs gates only,
so reproduce a module failure with `--changed`, `--path` or the printed `cargo test` line.

`Edit` is the default. `Change` adds declared contract sentinels. `Scenario` work requires
an explicit `--case ID`; path and component selections defer matching scenarios. No
scenario workload is a fallback. Progression stages run through `worldlab batch` as
[TUNING](TUNING.md) describes; the catalogue does not run them.
Changes to `experiments/acceptance.py` or its tests run the bounded standard-library
`unittest` suite through `experiments/acceptance`. Changes to `experiments/bench.py` or
its tests select `experiments/bench`, another Edit suite with a 120-second ceiling.
Both suites require every discovered test to finish and pass without skips. The benchmark
suite uses disposable fixtures; selecting it never launches a balance scenario.
`make bench-edit` is the direct Python equivalent. Real workload selection, prerequisite
checks, cost ceilings and remaining measurement gaps are documented in
[PERF's benchmark pyramid](PERF.md#benchmark-pyramid-and-entrypoints).

## Broad operations run by name

Automatic plans never add manual-only gates, including through a dependency, so a small edit
cannot launch a broad run. Naming one runs it; nobody's permission is needed beyond the task's
own need. D255 supplies that standing authority for the active campaign. State a broad
run's expected cost and finite budget before starting it; do not add it as a default,
wildcard, hook, timeout recovery or a way to resolve an unrelated coverage gap.
Manual entries classify `make quick`, `make test`, `make ci`, `make determinism`, `make
probe`, `make exercise`, `make refs`, full battle checks, full-release checks, all-seed
batches, large worlds, long realms and the separate progression stages.

Run a direct Make adapter by gate ID:

```sh
cargo xtask gate manual --case manual/ci
```

The runner accepts no command override. Entries without one generic command (they need
explicit inputs) record `BLOCKED` and point to the owning docs; run those with the owning
command. A successful manual command is recorded as `MANUAL ONLY`. It does not certify
progression or another gate. Existing Make commands keep their current behavior.

Recorded command durations are local verification observations. They are not paired
performance results. Release-speed decisions still use the uninstrumented `worldlab batch`
gate described in [PERF](PERF.md). The catalogue does not change progression seed counts
or qualification evidence.

## Focused audit and proof

The 2026-11-20 audit covered campaign execution, the verification selector/executor, the
benchmark-output reader and shared resource lease. It did not judge every simulation
test or delete tests on coverage or runtime alone.

| Boundary | Disposition and failure protected | Focused proof |
|---|---|---|
| Native test selection and result accounting | Retain exact catalogue witnesses; fix module accounting so an ignored selected case cannot be hidden by a passing peer | `cargo test --locked -p xtask gate::execute::worldlab_bench_tests::module_tests_cannot_pass_with_ignored_or_unfinished_cases -- --exact` |
| Instrumented work-signal output | Retain identity/audit checks; fix zero completed work, wrong observed population/day and contradictory availability | `cargo test --locked -p xtask gate::execute::worldlab_bench_tests:: -- --test-threads=1` |
| Cross-worktree performance reservation | Fix sibling worktrees resolving the common Git directory but failing an unrelated ancestry check; retain mutual exclusion and release | `cargo test --locked -p xtask gate::resource::tests::performance_lease_excludes_a_second_owner_and_releases_on_drop -- --exact` |
| Benchmark path ownership | Add the driver and its tests to the catalogue; preserve the Edit ceiling and keep scenario execution explicit | `cargo test --locked -p xtask gate::catalog::tests::bench_paths_select_only_the_bounded_python_contract -- --exact` |
| Existing acceptance report boundary | Retain all 21 tests: their artifact identities, requested seed sets, missing evidence and threshold cases protect distinct report contracts | `python3 -B -m unittest discover -s experiments -p test_acceptance.py` |

Use the smallest corresponding check after changing these mechanisms. Fault-inject the
specific failure in a disposable checkout to prove the boundary notices it; do not turn
this into a whole-project mutation-score gate. Keep deterministic parser, state-machine,
math and credible regression tests. Consolidate a redundant test only after identifying
the stronger retained boundary proof.

Recorded proof for this audit: nine focused Rust tests passed with the pinned
`rustc 1.100.0-nightly (574ff7d98 2026-09-14)`. Validation used the actual `base` and
`xtask` sources in a disposable two-member workspace; removing unavailable workspace
members pruned the lockfile without changing any retained package version or checksum.
The first test build took 15.49 s; the final focused commands took 0.03–0.05 s each,
excluding compilation. Three controlled fault injections each failed their intended
assertion: restoring the sibling-worktree rejection, accepting ignored module tests,
and accepting zero completed decisions. The sources were restored and the focused
checks passed again. This verifies these boundaries; the complete Rust workspace and
native balance workloads were outside that validation scope.
The real `experiments/bench` gate also passed in that workspace: six Python test methods
started, completed and passed, with no skipped or unmatched cases (7.81 s including gate
overhead). Their child executables exercise the native output contract with fixtures;
this is driver evidence, not a native simulation benchmark. The lifecycle scenario proves
timeout/SIGTERM cleanup, inherited-lease retention after wrapper SIGKILL and release after
the owned worker stops, while an unrelated process survives. The other scenarios cover
selection/admission, frozen identities, terminal evidence and checkpoint/resume/retry
accounting. No new balance observation follows from those fixture outcomes.

The unchanged acceptance suite passed twice: 21 tests, no failures or skips, 0.303 s and
0.297 s of test execution (0.396 s and 0.368 s including interpreter startup). Three
disposable faults were detected by their intended assertions: admitting an exact memory
stop boundary, accepting a duplicate seed and dropping external-replay code identity.
No test deletion or consolidation had a stronger retained proof, so none was made. These
two runs observed no flake; they do not estimate a long-term flake rate. `acceptance.py`
is a legacy report producer whose exit status does not itself certify acceptance and
whose historical minimum population/horizon are not D246/D249's 10,000-person gate.
Read its JSON verdict and use the current campaign protocol for promotion.
