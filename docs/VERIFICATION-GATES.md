# Tiered verification gates

Use the gate catalogue to choose a bounded correctness check for a change. The catalogue
is [`xtask/gates.json`](../xtask/gates.json). `cargo xtask gate` applies it.
The gates do not replace Make targets or progression owner procedures.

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
that matches nothing is reported as `no module tests (not a pass)`. `--case` runs gates only,
so reproduce a module failure with `--changed`, `--path` or the printed `cargo test` line.

`Edit` is the default. `Change` adds declared contract sentinels. `Scenario` work requires
an explicit `--case ID`; path and component selections defer matching scenarios. No
scenario workload is a fallback. Progression stages run through `worldlab batch` as
[TUNING](TUNING.md) describes; the catalogue does not run them.
Changes to `experiments/acceptance.py` or its tests run the bounded standard-library
`unittest` suite through `experiments/acceptance`.

## Broad operations run by name

Automatic plans never add manual-only gates, including through a dependency, so a small edit
cannot launch a broad run. Naming one runs it; nobody's permission is needed beyond the task's
own need. State a broad run's expected cost before starting it.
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
