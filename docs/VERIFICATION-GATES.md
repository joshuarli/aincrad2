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

`Edit` is the default. `Change` adds declared contract sentinels. `Scenario` work requires
an explicit `--case ID`; path and component selections defer matching scenarios. No
scenario workload is a fallback. Progression qualification remains owner-run.
Changes to `experiments/acceptance.py` or its tests run the bounded standard-library
`unittest` suite through `experiments/acceptance`.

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

Runs are written under `.work/gates/runs/`. `run.json` schema version 5 records source and
content fingerprints, coverage gaps, the resolved comparison commit, Rust toolchain, selected
gates and reasons, exact test selectors, profile and features, fixture identity, case counts,
executable and Cargo graph hashes, command logs, host samples, memory scopes and the shortest
command.
Each command log is capped at 16 MiB. The runner retains at most 50 owned run directories.
It never writes run evidence into Git.
`gate status` can still list retained version-1, version-2, version-3 and version-4 summaries; they
remain unchanged and are not rewritten. The gate catalogue uses schema version 2.
Status marks a result `current` only when its stable source fingerprint exactly matches the
checkout. Any fingerprint difference is conservatively `stale`, including unrelated edits;
summaries without the source fields are `unknown`. JSON status adds the same applicability
label to each summary.

The source fingerprint is checked immediately before and after automatic execution. A
change between planning and execution records `INCOMPLETE` without launching checks. A
change during execution also invalidates the result.

Default output is at most eight lines: verdict and source identity, exact case counts and
phase durations, explicit timing and memory scopes, host attribution or its unavailable
reason, selected and omitted scope, and the evidence path. A failed case is reported before
the scope summary with its focused rerun command. `--json` prints the complete record.

The run summary samples the host before and after the gate run. Medium, large and
exclusive commands, plus direct manual commands, also receive process-tree samples.
The process observer takes an initial workload sample and then samples once per second.
RSS is a sampled sum of the command's process descendants. Shared pages can be counted
more than once. Process CPU in the tree is `ps` since-start percent. On Linux, interval
CPU attribution also compares aggregate host counters with counters for the command's
process group and reads host CPU-pressure deltas. Its workload-dominated, external-dominated,
mixed and no-pressure labels estimate which source dominated the interval; host-wide PSI
does not prove which process caused a stall, and short-lived processes between samples may
be missed. macOS leaves interval attribution unavailable.
A sample without a live workload root leaves workload process and RSS metrics unset. If
process-table sampling fails while a workload is active, the RSS scope is explicitly
unavailable, the metrics remain unset, and the error is retained.
Ordinary unit and source gates do not measure the deterministic state allocation bound,
allocation traffic or saved-run bytes; no gate measures a continuous whole-workload peak.
Linux reports host CPU, memory, swap and PSI readings when available. macOS reports
process-tree RSS and the system-wide free-memory percentage from `memory_pressure -Q`.
Unsupported readings stay explicit.

Run `worldlab/work-signals` only by naming that gate at Scenario tier. It runs one
100-player, one-day sample on shipped content with allocation and memory audits enabled.
The raw `worldlab bench` JSON, executable identity, content and battle pack fingerprints,
and final world hash are retained with the source and metric fields. The record includes
the existing owned-state bound and its per-player normalization, allocation traffic,
snapshot bytes and encoded chronicle bytes. Sampled RSS comes from the benchmark process
tree; Cargo preparation samples remain in the process records and are not mixed into that
work measurement. Instrumented elapsed time is diagnostic only; this gate produces no
speed result. It does not write a saved world directory, so saved-run bytes remain unmeasured.

Recorded command durations are local verification observations. They are not paired
performance results. Release-speed decisions still use the uninstrumented `worldlab batch`
gate described in [PERF](PERF.md). The catalogue does not change progression seed counts,
qualification evidence or the pending biography owner grade.
