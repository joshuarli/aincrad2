# Review: evidence admission recheck

Scope: the seven reproduced admission defects in `evidence-adversarial.md`, and
the replacement register, review-certificate, mutation-subject, matrix and
dossier execution boundaries at `c5a4e5a8`. This is an implementation review,
not formal proof qualification or a production-engine audit. Dossier `/4`
source retention remains outside this initial review because it has not landed.

The review is in progress. No qualification approval certificate is created by
this review. Only this document and disposable probes under `.work/tmp` are
written. Synthetic certificates used by admission tests are confined to scratch.

## Findings

### R1 · P2 · Release-corpus mutation credit omits the executed release

- **Area:** Data
- **Where:** `verification/adapter/src/mutation.rs:574`,
  `verification/adapter/src/mutation.rs:406`,
  `verification/adapter/src/main.rs:634`,
  `verification/adapter/src/ops/release.rs:196`,
  `verification/adapter/src/checks.rs:860`.
- **Problem:** the new execution subject hashes release recipes but omits the
  materialized release they consume. `release-corpus` executes against
  `A2_EVIDENCE_ROOT/release/shipped`, defaulting to `.work/evidence/release/shipped`.
  This tree is outside both `source_subject` and `corpus_digest`. An old detection
  consequently still passes admission after that release changes.
- **Evidence:** actual `checks::mutations` with one required semantic specimen,
  the checked-in `extra-release-file-accepted` patch/expectation, a physically
  retained adapter whose real `identity` command succeeds, and a fully inspected
  frozen release returns `Pass`. Changing only `crates/base/src/lib.rs` returns
  `Fail`; restoring it and changing only `recipes.jsonl` returns `Fail`. Restoring
  both returns `Pass`. Overwriting only the materialized release's `content.pack`
  with `corrupted materialized release` makes `a2_release::inspect` fail, but
  `checks::mutations` still returns `Pass` with empty details. The final assertion
  in `recheck_mutation_admission_retains_release_corpus_after_subject_changes`
  fails with `left: Pass, right: Pass`, exit 101. The independent
  `recheck_release_corpus_key_omits_materialized_subject` probe also observes an
  altered release digest with equal engine, adapter-source and corpus keys; a
  recipe edit changes the corpus key, so this is not a constant-key test.
- **Recommendation:** resolve and pin the actual base release before execution,
  include its inspected artifact identity in the release-corpus detection
  subject, and recompute the same binding at admission. Preserve the source,
  recipe, oracle, profile, baseline and launcher bindings already present.
- **Fix with:** `durable-state`, `single-source-of-truth`
- **Effort:** S

This is a retained-record admission reproduction, not a claim that a fresh
mutation was built or run. The positive record is an explicit synthetic
admission specimen; its real adapter and release dependencies are inspected.
The cached adapter came from
`/home/josh/d/aincrad2/.work/wt/harness/verification/adapter/target/verif/a2-verification`;
the frozen release came from
`/home/josh/d/aincrad2/.work/evidence/mutation-runner-extra-release-pinned/release/shipped`.
Neither source was modified.

## Checks cleared so far

The current actual-module regressions for duplicate status keys, escaped
duplicates, empty formal-proof bindings, stale statement/profile/registry review
certificates, per-case contract maps, strict report completion, matrix subject
and full-artifact refusal, and descendant cleanup pass. No original plain
Markdown review is promoted without a matching certificate.

Independent `recheck_review_claim_rejects_every_reviewed_field_change` first
establishes an aggregate passing one-contract gate with a nonempty registered
theorem and a matching scratch review certificate. Changing statement, area,
dependencies, symbols, assumptions, witnesses, negatives, cases, gaps or formal
theorems while keeping the certificate makes its review nonpassing. Removing
the certificate yields `NotRun`.

Independent `recheck_full_artifact_matrix_control_and_wrong_subject` establishes
a passing A01 ordinary boundary pair using the actual production `mul_div`
results `-1` and `0` for inputs `a=-1` and `a=1`, divisor `1000`, and the fully
inspected real release. Moving only the nomination to a nonexistent artifact or
altering `content.pack` makes A01 nonpassing. The old evidence schema is rejected.
Other matrix rows remain open; this positive A01 control is not a matrix
qualification.

## Execution and limits

Probes import the current status, profiles, registers, evidence, matrix, checks,
dossier, policy, reproduction, workflow and wire modules. The mutation module
is a scratch byte copy with a private corpus-key probe exposed and one relative
fixture path adjusted; its admission and subject implementations are unchanged.
Empty operation/coverage registry stubs satisfy unrelated compile dependencies;
the reported checks do not call those stubs. Existing split metadata/library
artifacts under the check worktree supply Rust dependencies. Only the scratch
test executable is compiled, through `kache`, with local scratch as `TMPDIR`.

Focused invocations:

```sh
bash .work/tmp/compile-probe.sh .work/tmp/evidence-probe.rs .work/tmp/evidence-probe
.work/tmp/evidence-probe recheck_ --nocapture --test-threads=1
```

The R1 rejection assertion deliberately fails on the reviewed implementation.
No production build, workspace suite, live PostgreSQL, performance measurement,
formal proof audit, complete dossier creation, second-environment replay or
fresh full mutation execution ran. Trusted stable parents and trusted recipes
remain the documented boundary; this review asserts no hostile-program sandbox
or concurrent ancestor-substitution guarantee.
