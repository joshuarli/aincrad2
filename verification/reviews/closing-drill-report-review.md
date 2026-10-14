# Closing drill report review

Scope: `804bf3a2`, `d5da6c13` and `950013bf`, inspected at `16782369`.
This is an independent source review of the shared wrong-build scope, the
snapshot-retention unit fixture and seal-failure transcript presentation.
Approve these scoped changes; no P1/P2 finding remains in this slice.

## Strict admission remains intact

`drill_scope::WRONG_BUILD_SCOPE` has one production definition used by the actual
server driver and dossier reader. It describes the durable executable-identity
mismatch separately from the trailing-byte executable check. The reader now
accepts the actual producer's exact scope and rejects the stale scope; it does
not accept an arbitrary string or silently translate older records.

At `dossier.rs:114` and `:121`, the header plus all thirteen exact distinct cases
remain mandatory. The altered-executable record is independently required, must
declare its actual copied-server host and exact limited scope, and must carry a
valid digest. `seal_drills` still checks that digest against the retained server
bytes plus one trailing zero byte (`dossier.rs:187`). The actual driver invokes
that altered executable, requires rejection for runtime-build mismatch, checks
the original bytes are unchanged, then publishes the separate case
(`drivers/server.rs:438`). The wrong-build scope cannot replace that execution.

The diagnostic roster still marks alternate implementation semantics and the
separate subjective readers `not-run`. `drill_report_status` rejects omitted or
promoted diagnostics. Imported records remain nonfresh: the public import/seal
entry passes `fresh_execution = false`, so imported passing rows alone cannot
produce a fresh recovery pass. Neither these records nor their hashes authenticate
an external publisher or prove alternate engine semantics.

The focused source tests cover the current scope in array and line formats,
missing altered-executable rows, semantic relabeling, stale scope, wrong subjects,
unknown fields, duplicate identities and promoted diagnostics. Those tests were
read, not rerun by this reviewer.

## Retained failure report cannot grant drill credit

After owned child cleanup and a successful exit, `run_drill_driver` attempts the
same strict seal. A seal error now returns a report with `Status::Fail`, zero
cases, the original error and the captured stdout/stderr (`workflow.rs:512`).
It does not synthesize cases from the unsealed transcript or promote exit zero
to a pass. The strings remain owned by the report while the local scratch files
are cleaned; the workflow CLI serializes the report and maps its fail status to
a nonzero exit (`workflow_cli.rs:249`, `:98`; `status.rs:63`).

Container/scratch cleanup errors append to the report reason and force failure
without discarding those captured strings (`workflow.rs:399`). The reserved
child-group owner, first-wait-error transfer, invocation guard and sticky cleanup
failure behavior are unchanged. Outer invocation shutdown still overrides a
successful operation result with failure. The malformed zero-exit harness test
checks empty cases, exact stdout/stderr, fail status and successful shutdown;
it is a harness test, not a PostgreSQL drill or native qualification.

## Snapshot fixture correction is test-only

`d5da6c13` changes only the existing test body (`dossier.rs:1345`). It supplies
every nominated ordinary input and the release fixture with their actual byte
pins, retaining the separately typed source snapshot and approved alias. The
ordinary-retention alias refusal remains. Copied snapshot drift now also rejects
a further copy before the destination is created. The production exact-roster,
source pin and copied pin checks at `dossier.rs:240` are not relaxed. These unit
bytes do not establish release validity, executable identity or qualification.

Verification: source and caller/test inspection; `git diff --check` passes.
The worktree was rebased onto `16782369` with the prior review files preserved.
No focused test, compiler, suite, native gate, PostgreSQL run, full gate or
performance measurement was invoked for this review. The parent's normal V3
focused checks and actual PostgreSQL drill remain required; this source approval
does not claim they passed or close nomination/full-profile qualification.
