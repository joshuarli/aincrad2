# Tiered verification gates

Use the gate catalogue to choose a bounded correctness check for a change. The catalogue
is [`verification/gates.json`](../verification/gates.json). `cargo xtask gate` applies it.
The gates do not replace Make targets or progression owner procedures.

## Plan and run a bounded check

Plan checks before running them:

```sh
cargo xtask gate plan --changed --tier edit --explain
cargo xtask gate plan --path crates/agent/src/agent.rs --tier edit
cargo xtask gate plan --component simulation --tier change --json
```

`--changed` selects staged, unstaged and untracked paths against `HEAD`. `--base REV`
changes the comparison commit. The planner also fingerprints every file under `content/`,
including ignored content files. Explicit `--path` values select only those paths.
`--component` uses a component name from the catalogue. Repeat one selector to add inputs.
Do not combine `--changed` with explicit selectors or `--case` with paths or components.
A case is a gate ID, not a Rust test name.

Run a plan or a named gate with the same selector:

```sh
cargo xtask gate run --changed --tier edit
cargo xtask gate run --case sim/scheduler-apply --tier change
cargo xtask gate status
```

The planner reports unknown paths as a coverage gap. The runner records that gap without
starting any check. It records work above the requested tier as deferred. It never raises
the tier to fit a broad change. A `Change` plan expands only declared cross-layer sentinels
and reports the sentinels it leaves unrun at lower tiers.

`Edit` is the default. `Change` adds declared contract sentinels. `Scenario` runs only
catalogue entries explicitly assigned to that tier. No scenario workload is a fallback.
Progression qualification remains owner-run.

## Keep broad operations manual

Automatic plans reject manual-only gates, including gates reached through a dependency.
Manual entries classify `make quick`, `make test`, `make ci`, `make determinism`, `make
probe`, `make exercise`, `make refs`, full battle checks, full-release checks, all-seed
batches, large worlds, long realms and the separate progression stages.

Run a direct Make adapter only when you choose to invoke that owner operation:

```sh
cargo xtask gate manual --case manual/ci --owner-invoked
```

The runner accepts no command override. Owner-procedure entries without one generic
command record `BLOCKED` and point to the owning docs. A successful manual command is
recorded as `MANUAL ONLY`. It does not certify progression or another gate. Existing Make
commands keep their current behavior.

## Read the run record

Runs are written under `.work/gates/runs/`. `run.json` records source and content
fingerprints, the resolved comparison commit, Rust toolchain, selected gates and reasons,
exact test selectors, profile and features, fixture identity, case counts, executable and
Cargo graph hashes, command logs, host samples, memory scopes and the shortest command.
Each command log is capped at 16 MiB. The runner retains at most 50 owned run directories.
It never writes run evidence into Git.

The source fingerprint is checked immediately before and after automatic execution. A
change between planning and execution records `INCOMPLETE` without launching checks. A
change during execution also invalidates the result.

The run summary samples the host before and after the gate run. Medium, large and
exclusive commands, plus direct manual commands, also receive process-tree samples.
Commands longer than a second receive one-second-spaced frames during execution. RSS is
a sampled sum of the command's process descendants. Shared pages can be counted more
than once. Process CPU is `ps` since-start percent, not an interval measurement.
A sample without a live workload root leaves workload process and RSS metrics unset.
The runner does not measure the deterministic state allocation bound, allocation
traffic, whole-workload peak memory or saved-run bytes. Linux reports host CPU, memory,
swap and PSI readings when available. macOS reports process-tree RSS and the system-wide
free-memory percentage from `memory_pressure -Q`. Unsupported readings stay explicit.

Recorded command durations are local verification observations. They are not paired
performance results. Release-speed decisions still use the uninstrumented `worldlab batch`
gate described in [PERF](PERF.md). The catalogue does not change progression seed counts,
qualification evidence or the pending biography owner grade.
