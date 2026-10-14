# Mutation embedded-input staging review

Scope: the net `mutation.rs` and `reproduce.rs` changes from `458678e8` through
`6e3551cd`, plus the existing-fixture correction in `d99a50cd`.
This reviews the seven newly required adapter compile inputs and
the restored single-target build helper, not the pending workflow/prerequisite
fixes, PostgreSQL operations, actual CLI qualification or the full profile.

## Decision

The staging correction and fixture follow-up are scoped-approved, with no
remaining P1/P2 finding. The earlier direct-smoke
compiler failures name exactly the seven missing `include_bytes!` inputs that
this change supplies. The existing test fixture/expectation regression found in
the first pass is closed below.

## Closed P2: the existing staging control omitted mandatory inputs

Where at `6e3551cd`: `verification/adapter/src/mutation.rs:3683`, `:3719`, `:3730`,
`:3740`.

`syncing_engine_tree_includes_test_fixtures_and_preserves_links` creates no audit
sources or Lean project configuration files, then requires `sync_engine_tree`
to succeed. It also expects the entire Lean directory to remain absent. Those
assumptions are wrong under the corrected compile-input contract. The author's
existing normal-Cargo test artifact reproduces the failure: `read
verification/lean/Aincrad/Audit/Main.lean: No such file or directory`, before
the fixture/link/cache assertions. The new embedded-roster test passes in that
same artifact.

`d99a50cd` adds the exact embedded bytes to that fixture and replaces its obsolete
whole-directory assertion with byte-for-byte checks for all seven required files,
plus omitted `.lake` caches and unrelated Lean sources. Its original fixture,
link and Rust target-cache assertions remain. Both staging tests pass in the
author's updated normal-Cargo artifact, independently rerun by this reviewer.

## Cleared

- `engine_build_inputs()` derives the source paths from `AUDIT_SOURCES` and
  `LEAN_PROJECT_FILES`. It is crate-private and supplies four fixed Audit sources
  and three fixed Lake/toolchain files. No second production roster is added.
- `sync_engine_tree` copies those exact files through `sync_file`. Source `.lake`
  contents and unembedded Lean modules are not traversed or copied. Missing
  source bytes fail with the named read error; no default or build fallback is
  added. The focused filesystem test checks the roster, copied bytes and both
  omission cases.
- Proof validation and its test setup now reuse `LEAN_PROJECT_FILES`. Embedded
  bytes, accepted configuration and existing failure diagnostics are unchanged.
  No axiom, registry, retained-runtime, gate, case-evidence or report-admission
  rule changes.
- The restored `adapter_build_args` is the original single implementation and
  retains `--locked --profile verif --manifest-path ... --bin a2-verification`.
  Its net behavior matches the reviewed baseline.

The reviewer reused the author's normal-Cargo test artifacts before and after
the fixture correction under
`mutation-loop-target/.work/tmp/mutation-loop-target-build`, whose relevant
production source differs from root `6e3551cd` only in the build-helper comment
location; the test follow-up is exactly the reviewed `d99a50cd` diff.
Only the two named staging tests were run; no compiler, native gate, mutation
pipeline, proof pipeline or closing qualification was invoked. Source inspection
and focused artifact reuse do not attest compiled-source provenance. No dependency,
public API or persisted evidence format is changed.
`git diff --check` passes for this review document.
