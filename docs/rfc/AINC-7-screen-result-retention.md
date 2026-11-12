# AINC-7: Retain completed screen measurements

Status: draft

## Summary

Give `batch --screen` a small durable record of its request and each completed seed.
Keep its existing metrics-only output contract and make partial completion explicit.
The first change should retain evidence; automatic continuation can follow separately.

## Motivation

`batch` creates the output directory, runs the screen with `output: None`, and writes
aggregate metrics only after `batch_release_kernel` succeeds
([main.rs](../../crates/worldlab/src/main.rs)). All seed jobs are collected before a
seed error propagates. A completed measurement therefore survives neither a later seed
error nor interruption before the kernel returns. Screen mode has no saved runs from
which to recover it. A failure after aggregate writing starts is different: complete
`metrics.json` may already exist even if CSV writing fails.

This matters for the active campaign's expensive multi-seed screens. It is a retention
gap, not an existing promise of incremental output or resume. The path was traced in
source; failure injection was not run during this review.

## Design

Before starting workers, write a versioned request containing the ordered seed list,
resolved run options, release/pack and executable identities, and the identity of any
external experiment sidecar. Record every requested slot. A changed input must produce
a different request identity; a path alone is insufficient.

Each worker publishes a compact seed record after measurement and invariant validation,
before its result waits for the rest of the batch. Write a temporary file in the same
directory and atomically rename it. Give each seed its own file so workers need not
rewrite a shared aggregate. Reuse the identity, status and file-publication conventions
in [release_experiments.rs](../../crates/worldlab/src/release_experiments.rs), while
keeping the existing batch command and its source-content support.

Records distinguish completed valid measurements, invalid simulation state and execution
failures. A requested slot without a terminal record remains unfinished after a process
stops. Retain error details and the original requested denominator. A partial screen
must not look like a smaller successful batch, and an execution failure still returns a
nonzero status.

Generate `metrics.json` and `metrics.csv` deterministically in requested seed order.
Preserve their existing complete-batch shapes. Publish a separate completeness verdict;
do not expose partial rows under those filenames without teaching readers to require
that verdict. Recovery must validate a seed record against the request before using it.
This change does not make missing metrics zero or authorize reusing a different build.

Verification should finish one seed, fail another, and confirm that the first row remains
readable with the failed and unfinished slots intact. Terminate between completed jobs
and during publication; a reader must see either a complete record or no record. Check
mismatched identities and confirm that a successful batch produces the same semantic
aggregate rows as before. Power-loss durability needs an explicit flush policy and a
separate check if it becomes part of the contract.

## Alternatives considered

- Run one seed per output directory and assemble verified rows externally. This bounds
  immediate loss but leaves request accounting and identity checks to every coordinator.
- Save full runs with `--metrics-only`. This retains checkpoints but carries the large
  disk cost that screen mode deliberately avoids.
- Move every screen to `experiment run`. That runner already retains requested slots,
  but replacing the active source-build workflow is a broader change than this gap needs.

## Open questions

Should the first implementation automatically resume an interrupted screen or only retain
records for explicit recovery? Prefer retention plus explicit recovery first: existing
output directories currently fail closed, and silently skipping work would change that
contract. Add resume only with request verification and a documented retry policy.

Is process interruption the required durability boundary, or must completed records also
survive host power loss? Prefer stating process interruption as the first contract; use
file and directory flushes if the stronger guarantee is required, and measure their cost.

## Decision

Pending. No output-format or execution behavior changes in this review.
