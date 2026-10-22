# Verification workspace

This development workspace pairs Lean models with a Rust adapter for selected
production boundaries, fixtures and review records. It stays outside the
production simulation loop. Qualification is paused and incomplete; see
[verification status](../docs/VERIFICATION-STATUS.md) for its relationship to
aincrad3 and [REPORT.md](REPORT.md) for dated results at their recorded subjects.

## Running checks

Run from the repository root with the pinned Rust and Lean toolchains
available. The pins are in [rust-toolchain.toml](../rust-toolchain.toml) and
[lean/lean-toolchain](lean/lean-toolchain); the adapter is a separate Cargo
workspace with its own lockfile.

`make verification-check` builds the model, audits statements and axioms,
runs reader guards and replays the registered kernel closure.
`make verification-negative` checks proof and wire rejection fixtures.
`make verification-smoke` exercises a bounded Rust/Lean slice, including a
mutation. These development checks are separate from `make ci`.

Use `make help` and the [Makefile](../Makefile) for the remaining targets.
The CLI's commands and flags are in
[`adapter/src/main.rs`](adapter/src/main.rs). Choose checks for the boundary
being changed; a documentation edit does not require a complete profile run.

## Qualification workflows

`make verification-full PROFILE=reference-v1` runs the registered profile
and retains failures. It checks existing mutation records rather than
rerunning every mutation. The current gaps keep the profile nonpassing.
The runner and its exact component scope live in
[`workflow.rs`](adapter/src/workflow.rs); its settlement and session-restore
checks are checker evidence without a Lean conformance claim.

`make verification-drills` builds the server and matching release, runs
recovery drills against disposable PostgreSQL 18 on loopback, and attempts to
remove its owned container and scratch directory on normal success or error.
Cleanup failure remains a failed run. This differs from the manual
[matrix A42 producer](../docs/VERIFICATION-MATRIX.md#actual-server-pair).

For immutable release nominations and independent reproduction, follow
[verification operations](../docs/VERIFICATION-OPERATIONS.md).
[Contracts](../docs/VERIFICATION-CONTRACTS.md) own evidence classes and
admission rules; [trust boundaries](../docs/VERIFICATION-TRUST.md) own their
assumptions. Missing, unsupported or stale evidence grants no qualification.

## Inputs and records

[`registers.rs`](adapter/src/registers.rs) owns the contract, transition,
extraction, surface and profile formats. Their inputs are beside this file;
[protocol/SPEC.md](protocol/SPEC.md) owns the adapter wire.
[`checks.rs`](adapter/src/checks.rs) owns review-document and certificate
admission. Review Markdown paths and their paired JSON certificates are
load-bearing; preserve them when reorganizing docs.

The [debt register](baselines/debt-register.md), reports and reviews preserve
open boundaries and source-scoped observations. Build caches and raw logs
under `.work/` are disposable; missing artifacts must be recreated from
committed inputs before claiming fresh evidence.
