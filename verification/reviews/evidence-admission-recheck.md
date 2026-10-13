# Review: evidence admission recheck

Scope: the seven reproduced admission defects in `evidence-adversarial.md`, and
the replacement register, review-certificate, mutation-subject, matrix and
dossier execution boundaries at `c5a4e5a8`, followed by dossier `/4` source
retention integrated from `63660312` in review merge `372df841`. This is an
implementation review, not formal proof qualification or a production-engine
audit.

The review is in progress. No qualification approval certificate is created by
this review. Only this document and disposable probes under `.work/tmp` are
written. Synthetic certificates used by admission tests are confined to scratch.

## Findings

Follow-up: release-corpus binding fix `65386ea5` is under independent recheck.
Its `/3` detection records have a separate `release-corpus` subject variant and
an explicit selected workload. The following R1 reproduction describes the
pre-fix commits; its final verdict will be updated after the same admission
probe and alternate-valid-release controls run against the fix.

Verdict at the reviewed commits: fix R1 before release-corpus mutation credit is
called current. The original seven minimized defect classes have direct
replacement guards; the materialized release remains an uncovered execution
subject within E4. No additional `/4` snapshot admission defect was confirmed.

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

## Checks cleared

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

The original findings recheck as follows:

- E1: plain and escape-equivalent duplicate evidence-status keys are rejected;
  nested profile values also pass the duplicate-aware boundary.
- E2: a passing model-proof control has a registered nonempty theorem; deleting
  it makes the evidence class and aggregate nonpassing.
- E3: changed statement, profile tree, registry fingerprint, or any other
  reviewed claim field invalidates the old certificate. Missing certificates
  remain `NotRun`; a document alone cannot mint approval.
- E4: physical engine-source and recipe edits invalidate current semantic
  records, and older unbound records are rejected. R1 retains the narrower
  materialized-release omission; a source digest alone does not describe the
  complete detector workload.
- E5: identical information bytes cannot credit a different contract. The
  nominated case-contract map, reported contract census and policy entries are
  checked separately; omitted or unknown mappings are rejected.
- E6: ordinary boundary, source mutation, native fault and artifact fault pairs
  have distinct admission rules. A real inspected release positive control
  passes; nonexistent and tampered artifacts remain nonpassing, including
  artifacts placed under `.work`. Old unbound formats are rejected.
- E7: successful, failed and timed-out wrappers stop their owned descendants.
  The separate workflow owner cleanup regression also passed before the `/4`
  constructor migration.

The `/4` source-retention regressions pass: ordinary inputs reject links;
typed source snapshots preserve only the exact alias and literal target;
outside target ancestors, normalized-but-different literals, nested target
links and unrelated alias paths are rejected. Census and reproduction retain
the distinction; old input objects without `retention` are rejected.

Independent
`recheck_typed_snapshot_executes_from_retained_alias_and_detects_write` copies
that literal alias and checks equal source snapshot identities, then executes
a retained real shell reading the copied target. Its passing execution mints
the explicitly bound case entry. A second execution writes through the copied
alias: its status becomes `Fail` with `retained inputs changed during execution`
and its case evidence is empty. The original target still contains its original
bytes. This exercises actual retention and execution, not just a symlink parser.

The standalone mutation-certificate envelope reader added alongside `/4` passes
its focused strict-subject regression. It remains unwired: `validate_request`
still rejects `MutationDetection` capability, and the ordinary report reader
does not admit that format. These decoder tests establish no full dossier
mutation qualification.

## Execution and limits

Probes import the current status, profiles, registers, evidence, matrix, checks,
dossier, policy, reproduction and wire modules. Workflow was included for the
initial group-owner test. It was excluded after `/4` because its missing
`Input.retention` constructor migration was a known separate owner fix; no
workspace compile success is claimed. The mutation module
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

Initial focused actual-module runs covered two duplicate-status tests, the
nonempty-formal control, two review-certificate tests, ten dossier tests, nine
reproduction tests, thirteen matrix tests and the workflow child-owner test.
After `/4`, its two snapshot regressions and ten reproduction regressions
passed, along with the independent claim, artifact and alias-execution controls.
The document check completed with zero errors; warnings concerned disposable
probe references, code references containing line suffixes, and the existing
presentation alias context.

The R1 rejection assertion deliberately fails on the reviewed implementation.
No production build, workspace suite, live PostgreSQL, performance measurement,
formal proof audit, complete dossier creation, second-environment replay or
fresh full mutation execution ran. Trusted stable parents and trusted recipes
remain the documented boundary; this review asserts no hostile-program sandbox
or concurrent ancestor-substitution guarantee.
