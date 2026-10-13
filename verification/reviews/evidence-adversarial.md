# Adversarial review of evidence admission

Reviewed 2026-10-13 against `3d59691c` plus dossier v2 `3270e565`
(locally cherry-picked as `6f11a0f5`). This includes the register hardening
`1edffb10` and review-reference hardening `afe6587b`, and the integrated matrix
command. Scope: adapter checks/registers, retained mutation evidence, matrix
admission, and dossier/policy/reproduction. This is a component review, not a
whole-repository audit or a completed campaign qualification.

Seven P2 findings remain. They concern local evidence admission and process
ownership; none asserts a production engine defect. The checks below call the
reviewed Rust functions, rather than infer behavior from their names or comments.
No production code, proof, schema, or existing test was edited.

## E1 — Duplicate evidence-status keys replace failure with pass

Cause: `verification/adapter/src/registers.rs:17` uses
`serde_json::from_str`; `Contract.status` at line 88 is a `BTreeMap`.
`deny_unknown_fields` does not reject duplicate keys inside that map. Evidence
status subsequently flows into requirements at `checks.rs:321` and line 344.

Control: a complete conformance-only contract with
`"status":{"conformance":"fail"}` loads as `Fail`. Change only that object to
`"status":{"conformance":"fail","conformance":"pass"}`: the same actual
loader returns `Conformance: Pass` instead of rejecting the document.

Focused assertion `adversarial_duplicate_status_map_overrides_failure` failed:
`duplicate map key converted failed conformance into {Conformance: Pass}`.
This is a parser error with direct evidence-class impact, not merely a duplicated
contract ID. Value-backed profile clauses share this reader.

Likelihood: plausible malformed or merged register input. Cost: ambiguous bytes
can erase a failed obligation. Reject duplicate object keys before typed loading,
including map and `Value` members; retain the single-key control.

## E2 — A model-proof pass needs no formal statement

Cause: `checks.rs:315` checks membership of each existing `formal` name; an empty
array is vacuously accepted. Lines 321–344 accept the declared proof status and
lines 349–352 require a reviewer, without requiring a named theorem.

Control: a complete one-obligation register with one mapped public transition,
a named canonical review, a registered `floorDiv_spec` theorem, and a model-proof
pass yields an aggregate contracts `Pass`. Delete only the theorem from
`formal`: the entire synthetic contracts gate remains `Pass`.

`adversarial_model_proof_pass_without_any_formal_statement` failed:
`entire contracts gate passed model-proof with no formal statement`.

Likelihood: plausible during register construction or theorem removal. Cost:
a claimed proof has no object for the theorem/closure audits to associate with
that contract. A passing model/instance class needs its nonempty, qualified formal
evidence; do not require unfinished contracts to invent a theorem merely to exist.

## E3 — A previous review approves a changed contract

Cause: `checks.rs:202` passes only contract ID, reviewer declaration, and a proof
status to review admission. Lines 232–241 read six opening lines and look for
pending markers; no reviewed statement or semantic-closure identity is compared.

Control: register statement `negative quotient floors`, formal name
`Aincrad.Semantics.floorDiv_spec`, review text
`approved the exact negative floor quotient statement`. The review requirement
passes. Change only the register statement to
`every quotient truncates toward zero`: `reviews/FND-01` still passes with the
same review bytes.

`adversarial_old_review_still_approves_changed_statement` failed:
`old review approved a changed contradictory contract`.

The prior explicit-reference fix correctly rejects a missing named review; this
finding is about subject freshness when the named document still exists.
Likelihood: routine contract/definition revisions. Cost: assurance silently
inherits approval of a different claim. Bind approval to the reviewed contract
and applicable formal/semantic closure, using the existing closure mechanism.
This test proves stale plain-language approval; it does not claim a changed Lean
closure bypasses the independent fingerprint audit.

## E4 — Mutation detection survives a changed execution subject

Cause: `evidence.rs:75` declares `DetectionRecord` without an engine, adapter,
oracle, corpus, or profile identity. `checks.rs:608` through line 627 compare
patch/expectation digests, class, detector and case IDs only. The writer at
`mutation.rs:577` cannot supply the omitted subject to this reader.

Control: one required semantic mutation, pinned patch/expectation, detector
`result-mismatch`, expected and observed failing IDs `["a"]`, `detected=true`.
`checks::mutations` returns `Pass`. Add different engine bytes at
`crates/base/src/fixed.rs` and different detector workload bytes at
`verification/corpus/cases.jsonl`, preserving patch/expectation/record: it still
returns `Pass`.

`adversarial_detection_survives_changed_engine_and_corpus` failed:
`historical detector result passed after its execution subject changed`.

This test exercises admission of a structurally valid retained record; it does
not claim to have built or executed a new mutant. The defect is the reader's
inability to distinguish those two subjects. Current patch/expectation binding
fixes remain useful and should be retained.

Likelihood: expected across engine/corpus edits in this campaign. Cost: an old
mutant result is credited against code or cases it never ran. Bind baseline and
mutated implementation, oracle/checker, corpus/profile and completion to the
independently selected subject, invalidating affected historical records.

## E5 — Exact case membership does not bind evidence to a contract

Cause: dossier requirement admission at `dossier.rs:434` checks report capability
against class, with contract restrictions only for parity/direct executable
reports. Information report admission at `reproduce.rs:55` validates case IDs,
shape and statuses but ignores the typed `contracts` member. Policy at
`policy.rs:68` selects results by command alone.

Control: a valid v2 nomination with its mandatory commands plus an `adapter info`
command, one nominated case `view-equivalence`, and an information report that
explicitly lists `contracts:["INF-02"]`. Requiring `INF-02 conformance` validates,
and `report_status` returns `(Pass, true)`. Change only the requirement's contract
to `WLD-03`, the currency-accounting obligation: nomination still validates and
the identical report remains complete and passing.

`adversarial_information_cases_credit_unrelated_world_contract` failed:
`INF-02 observation equivalence report was nominated as WLD-03 currency accounting conformance`.

Likelihood: plausible incorrectly wired nomination. Cost: complete unrelated
cases can discharge a missing per-contract obligation. Exact ID census and the
new report-kind/class capability checks do not establish this relation. Require
independently justified contract-to-case/shard coverage and validate reported
membership against it. Conformance reports without contract fields need an
authoritative mapping from the retained case inventory.

This is a per-contract admission repro, not a fabricated complete passing
dossier. The unqualified mutation handler separately prevents current full
profile qualification; that restriction must not be used to waive this gap.

## E6 — Closing matrix subject is a pathname heuristic

Cause: `matrix.rs:1088` compares release path strings between the inventory and
pair report. Lines 1117–1129 call a subject closing when its absolute path has
neither `.work` nor `tmp`. Neither structure contains a release-tree digest,
release ID, or manifest digest; the check never compares them with an independent
closing nomination.

Focused actual `matrix::check` input: all fifty inventory rows retained; A01
given a complete report, registered patch/detector and unique unsafe/control IDs.
The inputs differ only in `a`: `-1` versus `1`, with divisor `1000`. Baseline
results are `-1` and `0`; the mutant changes only the unsafe result to `0` and
fires `result-mismatch`. The report names
`/does-not-exist/evidence-review-closing-release`; the test first verifies that
this path does not exist. A01 nevertheless returns `Pass`.

`adversarial_matrix_closing_subject_is_only_a_path_label` failed:
`closing row passed a nonexistent, unbound release subject`.

The report itself was digest-bound and its pair semantics were internally
consistent; the missing qualification is the release subject, not the control.
Likelihood: ordinary relocation or reuse of development records. Cost: an R8
row can claim the closing release without identifying its bytes. Conversely,
the prescribed closing archive under `.work/evidence/subject` is classified as
development by this heuristic. Use the independently nominated release identity
and explicit qualification, rather than more filename markers.

## E7 — Successful wrappers leave descendants running

Cause: `reproduce.rs:149` stops once the direct child exits. Process-group cleanup
exists only in the timeout/wait-error branch at line 175. Consequently the runner
can hash and admit output while its owned descendants still have open output
handles or continue consuming resources.

Control: retain `/bin/sh`, explicitly supply `PATH=/bin:/usr/bin`, run
`sleep 120 & echo $! > child.pid; wait` with a 40 ms timeout. Actual runner returns
`Inconclusive`; Linux `/proc/<pid>/stat` confirms the descendant is absent or a
nonrunning zombie. `adversarial_timeout_actually_kills_descendant` passed.

Change only the wrapper's terminal operation from `wait` to `exit 0`, with a
one-second timeout: actual runner returns completed `Pass`, and `kill -0` confirms
the child remains alive. The test explicitly kills that exact PID before its
assertion, so it leaves no running child.

`adversarial_runner_leaves_successful_wrapper_descendant_alive` failed:
`completed recipe wrapper leaked descendant <pid>`.

Likelihood: a trusted wrapper starts background work and exits early. Cost:
unfinished output or resource ownership survives a claimed completed command.
Finalize or reject surviving descendants on every owner exit before admitting
the report. This is not a hostile-program sandbox claim; escaping the owned
process group was not tested.

## Checks cleared and limits

The new v2 control `adversarial_v2_closed_report_membership_controls` passed:
a complete requirements report is admitted, while changing only its schema,
adding one duplicate ID, adding one unknown field, changing one ID, or leaving
a passing aggregate above a failed case is rejected. Raw kernel-exit evidence
cannot be relabelled conformance, exhaustive, mutation, or recovery evidence;
schema-1 requests are rejected. These directly exercise the v2 admission roots.

Matrix parsing requires an unsafe/control pair, one changed input field,
baseline agreement for each, the registered detector on the unsafe mutant,
unchanged control output and a successful mutant-build record. Its pair reader
uses duplicate-aware objects, including nested results. These mechanisms were
read; no new observation contradicted them. The matrix release gap above is
separate from those controls.

No race repro was established. Review and matrix paths do metadata-check then
open, but the documented trusted, stable-parent assumption excludes concurrent
untrusted ancestor substitution. No vulnerability is claimed outside that
boundary. A kernel replay of prebuilt objects is still not a clean source rebuild;
the trust document already retains that separate requirement. No closing subject,
live server drill, complete dossier creation, independent second-environment
reproduction, full mutation execution, native production build or full suite was
run here.

## Focused execution and reproduction

Disposable probes live only in this review worktree's `.work/tmp`, as assigned.
`register-probe.rs` imports the actual status/profile/register modules. The
`evidence-probe.rs` imports the actual evidence, mutation, matrix, checks,
dossier, policy, reproduce and wire modules. Empty operation/coverage registry
stubs satisfy unrelated compile dependencies; none of the reported paths calls
those stubs. Production Rust libraries were linked from existing integration
artifacts; they were not rebuilt. The standalone parser probe also compiled only
Serde dependencies in its disposable workspace. No repository dependency changed.

Builds used `kache`, two Cargo jobs, and primary `.work/tmp` as `TMPDIR`. The
scratch compiler passes both existing `.rmeta` and `.rlib` for split-metadata
artifacts. No formatter was run. The exact focused invocations were:

```sh
cargo test --offline --manifest-path .work/tmp/Cargo.toml --test register-probe \
  adversarial_duplicate_status_map_overrides_failure -- --nocapture
bash .work/tmp/compile-probe.sh .work/tmp/evidence-probe.rs .work/tmp/evidence-probe
.work/tmp/evidence-probe adversarial_ --nocapture --test-threads=1
```

The assertions intentionally expect rejection, so the defective cases exit 101.
The first probe failed its duplicate-key assertion. The evidence probe established
six further failing assertions; its v2 and timeout controls passed. Source paths,
minimal input changes, actual outcomes and the assertion names above are retained
here because scratch is disposable. The required regressions belong with their
implementation owners when the findings are fixed.

Review method: the explicitly requested
[`blast-radius` skill](/home/josh/.agents/skills/blast-radius/SKILL.md), with the
bounded test audit, root-cause, OS-boundary, lifecycle and error-model guidance.
Every P2 above reaches the actual-function execution rung; none claims a running
production qualification. Findings were sent to the coordinator as they were
confirmed so implementation fixes can proceed independently.
