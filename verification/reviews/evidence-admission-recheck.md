# Review: evidence admission recheck

Scope: the seven reproduced admission defects in `evidence-adversarial.md`, and
the replacement register, review-certificate, mutation-subject, matrix and
dossier execution boundaries at `c5a4e5a8`, followed by dossier `/4` source
retention integrated from `63660312` in review merge `372df841`, and the
release-corpus subject fix `65386ea5` consumed in review merge `b8227fa9`. This is an
implementation review, not formal proof qualification or a production-engine
audit.

The later copy-boundary recheck consumes `9279d71f`, caller fix `9bfeef5e`, and
their caller context at `0e8465d6`. That follow-up reviews helper containment and archive/reproduction
write ordering only; it does not extend this review to the new mutation export
integration inherited through those commits.

A new bounded producer review consumes `f5ca3ff2` as `18fdd350`: retained
artifact authority, producer outcome checks, and certificate `/2` serialization
are under independent review. Dossier consumption and runtime qualification of
that new artifact format are excluded pending their owning integration.

The bounded admission review and additional copy-overlap check are complete.
No qualification approval certificate is created
by this review. Only this document and disposable probes under `.work/tmp` are
written. Synthetic certificates used by admission tests are confined to scratch.

## Findings

The follow-up closes the original producer findings R3–R5 at `3622303f` and
the original conform boundary reproductions R6 at `dfa70749`. The additional
unsupported-outcome finding R7 is independently closed at `86217e78`, with
initialization authority from `3e76494c`. Ordinary conform `/2` consumption is
rechecked at `5ce31d1e` with fixture migration `76384ccf`. R2 is closed by the independently
rechecked helper and caller preflights at `9279d71f` and `9bfeef5e`; R1 is closed
by the independently rechecked `65386ea5` fix. The original seven minimized defect
classes have direct replacement guards, including the materialized release
subject within E4. The additional `/4` overlap check concerns source preservation,
not a new evidence false pass.
This is not approval of a complete dossier, the production engine, formal proof
claims, or the separately planned mutation-certificate export integration.

### R7 · resolved · Unsupported outcomes could be relabelled as passing conformance

Originally P2 at `dfa70749`; both original reproductions independently reject
at `86217e78` after `3e76494c`, consumed as `9ae0573f` and `feb2816b`.
The original red evidence below remains unchanged.

- **Area:** Verification evidence
- **Where:** `verification/adapter/src/trace.rs:458`,
  `verification/adapter/src/mutation.rs:1560` at `dfa70749`.
- **Problem:** initialization/prefix structure and counts are validated, but
  observed unsupported outcomes are not required to remain nonpassing. This
  differs from actual `trace::judge`, which halts with `Unsupported` whenever
  either side reports unsupported behavior.
- **Evidence:** independent
  `reviewer_r6_unsupported_init_and_later_step_cannot_become_pass` executes the
  actual trace/driver/synthetic-counter modules. A zero-step case with
  `synthetic-counter.params/2` genuinely reports `Unsupported` with an observed
  `unsupported:schema-version` initialization. Changing only suite/case status
  to `pass` yields `Unsupported init relabeled Pass: accepted=true` from
  `actual_detector_report`, using the unchanged registered case.
  A second genuine run applies `add(n=1)` and then attempts
  `roll(bound=10,random=[])`; it reports `Unsupported` after one agreed step.
  Append the actual driver's typed unsupported second-step record to the
  claimed agreed prefix, set agreed steps to two and statuses to `pass`:
  `Unsupported later step added to claimed agreed prefix: accepted=true`.
  The refusal assertion exits 101. The nominal corpus, observed initialization
  and requested two-step count remain unchanged.
- **Recommendation:** reject unsupported outcomes as passing evidence at
  initialization and every claimed agreed transition. Keep genuine matched
  defined-refusal positives; unsupported feature/runtime results are not
  interchangeable with those modeled refusals.
- **Fix with:** `error-model`, `root-cause`, `test-audit`
- **Effort:** S

These are direct retained-report reader reproductions, not actual semantic
mutation execution or complete policy qualification. The new source lead was
already routed to the core owner; the later-transition reproduction demonstrates
why guarding only initialization is insufficient.

### R6 · resolved · Conform completion was not bound to nominal step boundaries

Originally P2 at `3622303f`; its original two reproductions independently
reject at `dfa70749`, consumed in this worktree as `40782ffa`. R7 was a distinct
outcome-consistency boundary, not a claim that the original nominal
step-count fix failed.

- **Area:** Verification evidence
- **Where:** `verification/adapter/src/mutation.rs:1470`,
  `verification/adapter/src/mutation.rs:1539`,
  `verification/adapter/src/mutation.rs:1589` at `3622303f`.
- **Problem:** the new census pins case identities but not the case's step
  count. A report can claim zero requested/agreed steps for a nominated case
  containing an input step and still be accepted. The zero-step pass branch
  also exempts initialization-prefix completeness even for valid applied
  initialization, where the real serializer retains one initialization record.
- **Evidence:** independent
  `mutation::tests::reviewer_conform_zero_step_requires_initial_prefix_and_nominal_steps`
  copies a normal cached adapter into owned scratch and runs real `call` and
  `conform` for `zero`, synthetic-counter parameters `limit=5,start=0`, trace
  mode and `steps:[]`. A diagnostic fixture oracle returns the actual typed
  production initialization/validation replies; this is explicitly a
  same-implementation control, not an independent semantic proof. The real
  serialized report passes the current reader with zero requested/agreed steps
  and one prefix record. Replacing only that prefix with `[]` still passes
  `actual_detector_report`. Separately, change the canonical nominated input
  to one `add(n=1)` step, retaining the genuine original zero-step report:
  that report also passes. Both lines print `accepted=true`; the combined
  refusal assertion exits 101.
- **Recommendation:** bind command-specific completion to the nominated
  case's actual step count and witnessed initialization boundary, not only its
  identity. Handle intentionally refused initialization explicitly rather than
  using a blanket zero-step prefix exemption.
- **Fix with:** `root-cause`, `durable-state`, `test-audit`
- **Effort:** S

This is not a claim that every genuine empty-prefix zero-step report is invalid:
`trace.rs` deliberately returns `Pass` before appending a prefix when both sides
refuse initialization and there are no steps. The reproduced input instead
initializes a real state successfully. No complete mutation certificate or
dossier qualification pass is asserted by the direct-reader reproduction.

The `/2` follow-up uses actual current trace, driver and synthetic-counter
modules, not the older cached normal binary. The original applied zero-step
omitted prefix and genuine zero-step report against a one-step nomination both
reject. The genuine new one-step report passes. A matched zero-step defined
initialization refusal (`limit=0`) passes with observed refusal evidence and no
agreed prefix; a defined later refusal (`add(n=-1)`) also passes. A real model
startup closure yields `NotObserved` initialization and is refused by the
mutation reader. Missing/legacy schema, absent/unknown/extra-role initialization,
missing observed record, absent nullable note and duplicate note reject.
Explicit null note remains accepted. Self-consistent altered records with wrong
ID, kind, profile, domain or parameters reject even when their prefix is changed
to match. The five focused owner initialization/corpus/wire regressions pass.

The ordinary dossier conform consumer was a known separate migration dependency.
The preserved `reviewer_dependency_ordinary_reader_accepts_current_conform_wire`
has a nonempty actual one-step serializer control: the prior wire shape passes
the ordinary reader, while the real `/2` report returns
`unknown or unqualified report schema/kind`. Its readiness assertion exits 101
at the pre-migration reader. It was not reported as an unexpected new defect in
the core fix; the final bounded migration recheck follows.

### Final conform `/2` producer and consumer recheck

The exact core commits `3e76494c` and `86217e78`, ordinary consumer `5ce31d1e`
and fixture follow-up `76384ccf` are consumed in this review tree. These checks
use actual current trace, driver, wire2, synthetic-counter and shared prefix
authority modules, with copied unchanged private mutation/reproduction readers
exposed only in disposable scratch. No historical witness is executed again.

The original R6 prefix omission and nominal zero-versus-one-step mismatches
remain nonpassing. R7's genuine Unsupported initialization relabelled Pass and
actual Unsupported second transition appended to a claimed passing prefix now
both print `accepted=false`. Applied zero-step and one-step controls pass;
genuine defined initialization refusal (`limit=0`) and later refusal
(`add(n=-1)`) pass. A closed model without observed initialization remains
nonpassing. Mandatory/closed initialization, required-nullable note, wrong
record ID/kind/profile/domain/params and strict nominal step bindings remain
covered by the preserved independent checks.

Before these final fixes, an independent two-step applied report admitted all
13 replacements of its final retained transition: non-JSON, noncanonical,
wrong ID, kind, profile or domain, nonempty implementation, unchained pre-state,
null pre-state, applied null post-state, nonprojection post-state, Unsupported
and IntegrityFailure. The preserved pre-fix binary's refusal assertion fails.
The same 13 variants now reject in both `actual_detector_report` and the
ordinary dossier conformance reader, while the unchanged nonempty actual writer
report passes both. The ordinary reader also independently rejects a zero-step
Unsupported initialization relabelled Pass and preserves genuine initialization
and later defined-refusal reports. Its positive `/2` control returns
`(Pass, true)`; legacy schema-less evidence rejects.

Independent corpus-binding checks use genuinely executed `add(n=1)` and
`add(n=2)` cases, and `roll(bound=3)` with random supplies `[37]` and `[38]`.
Each report passes against its matching nomination and rejects the other
nomination, despite equal identities and step counts. The corresponding two
owner regressions and partial-failure retained-prefix regression pass. This
checks request/draw binding, not independent semantic truth.

An independent test-only panicking transition driver and a model returning the
same actual integrity-failure shape exercise the real writer: it returns
`Fail`, exact note `matched step 1 integrity failure: unclassified`, one
retained transition, and no semantic divergences. The shared reader accepts
that diagnostic shape and rejects relabelling it Pass. The focused actual
initialization-panic writer control and both owner integrity-diagnostic
non-detection tests pass. The initial scratch model incorrectly retained clean
step events, producing a real event divergence; removing those events to match
the actual panic record made this a genuine matched-outcome control. That
scratch failure is not a production defect.

All six owner dossier conformance tests pass after `76384ccf`: genuine writer
reports, legacy refusal, typed initialization and chained/refused transitions,
case-prefix identities, four no-state Pass contradictions, and raw duplicate
fields. The earlier two handcrafted fixture positives fail on the stricter
authority before this fixture migration; no permissive fallback was added.
The existing raw JSON decoder already rejects duplicate fields, so no new
reader change or fresh duplicate-field finding is claimed.

Focused commands use the existing cached dependencies and compile only the
scratch test executable:

```sh
bash .work/tmp/compile-probe.sh .work/tmp/evidence-probe-final.rs .work/tmp/evidence-probe-final
.work/tmp/evidence-probe-final mutation::tests::reviewer_r6 --nocapture --test-threads=1
.work/tmp/evidence-probe-final mutation::tests::reviewer_prefix_authority_rejects_malformed_or_unchained_transition_records --exact --nocapture
.work/tmp/evidence-probe-final mutation::tests::reviewer_nominal_input_and_random_supply_are_not_substitutable --exact --nocapture
.work/tmp/evidence-probe-final mutation::tests::reviewer_ordinary_reader_preserves_actual_refusals_and_rejects_unsupported_pass --exact --nocapture
.work/tmp/evidence-probe-final mutation::tests::reviewer_current_ordinary_reader_rejects_legacy_and_accepts_conform_wire --exact --nocapture
.work/tmp/evidence-probe-final reviewer_writer::matched_transition_panic_is_diagnostic_fail_without_invented_divergence --exact --nocapture
.work/tmp/evidence-probe-final reproduce::tests::dossier_conformance --nocapture --test-threads=1
```

This closes only the enumerated report admission, writer-diagnostic and ordinary
consumer migration boundaries. No native information/privacy stub is invoked.
There is no actual mutation campaign, production/workspace build, external
oracle qualification, complete dossier/policy pass or historical witness rerun.

### R3 · resolved · Producer descriptors certified empty, incomplete and ambiguous reports

Originally P2 at `f5ca3ff2`; independently rechecked closed at `3622303f`.
The original evidence below is preserved; the follow-up resolution is recorded
after R5.

- **Area:** Verification evidence
- **Where:** `verification/adapter/src/mutation.rs:1359`,
  `verification/adapter/src/mutation.rs:1480`,
  `verification/adapter/src/mutation.rs:1944` at `f5ca3ff2`.
- **Problem:** both the fresh report reader and retained-artifact revalidation
  infer a successful clean run from an exit-zero report with no detector-bearing
  cases. Neither requires a nonempty executed case roster. The descriptor's
  verified bytes and digests consequently preserve an unexecuted baseline as
  if it established that the expected negative passed without mutation.
- **Evidence:** independent scratch test
  `mutation::tests::reviewer_producer_rejects_vacuous_or_incomplete_reports`
  invokes actual `run_report`, `retained_detector_run`, `retain_mutant_adapter`
  and `MutationEvidence::artifact_descriptor`. Tiny executable shell fixtures
  write the report selected by `--report`, emit a real stdout line, and exit
  zero for clean / one for mutant. The nonempty clean control is
  `{"cases":[{"id":"a","detector":null}]}`; mutant is
  `{"cases":[{"id":"a","detector":"result-mismatch"}]}`.
  Source patch/expectation paths and digests, executable bytes/modes, retained
  logs, expected/failing case `a` and `detected=true` are bound by the actual
  producer helpers. Changing only clean to `{"cases":[]}` still returns a
  descriptor: `clean={"cases":[]}: accepted=true`. The assertion requiring
  refusal exits 101. This is a producer-boundary reproduction, not a full fresh
  engine mutation or a dossier-admission reproduction. The successful fixture
  subprocess used for build-log retention represents no Rust build proof.
  The extended control supplies a two-case canonical nominated corpus (`a`,
  `b`) and complete compare report fields (`id`, `request`, `oracle`,
  `production`, `detector`, and top-level `oracle_exit`). Five negative forms
  remain accepted: empty clean; clean `a` marked `status:"not-executed"` without
  compare fields; clean only `a` with no execution fields; clean only `a` with
  duplicate `detector:"result-mismatch",detector:null`; and a mutant report
  naming only negative `a`, omitting surviving `b`. The aggregate refusal
  assertion reports five acceptances and exits 101. These fixtures are emitted
  by bounded shell processes, not represented as real engine comparison output.
- **Recommendation:** validate command-specific complete report shapes and the
  exact nominated executed roster before deriving either clean or mutant
  outcomes; reject empty, missing, ambiguous and unexecuted cases. Keep a
  nonempty full-shape control and these negative fixtures at the production
  reader and retained revalidation boundary.
- **Fix with:** `durable-state`, `root-cause`, `test-audit`
- **Effort:** M

The adjacent independent identity probe passes: changing retained executable
bytes, executable mode or recorded byte length rejects the descriptor; restoring
each input restores the nonempty positive. The owner's three focused artifact
collision/ancestry and descriptor-role regressions also pass. No complete
certificate envelope or runtime consumer approval is inferred from those tests.

### R4 · resolved · Self-test descriptors credited signal-terminated runs

Originally P2 at `f5ca3ff2`; independently rechecked closed at `3622303f`.

- **Area:** Verification evidence
- **Where:** `verification/adapter/src/mutation.rs:996`,
  `verification/adapter/src/mutation.rs:1561` at `f5ca3ff2`.
- **Problem:** the retained self-test verdict requires a named `FAILED` line
  but equates any nonzero or absent process code with a completed test failure.
  It does not reject a signal-terminated process. The fresh self-test runner
  likewise returns `passed=false` after such a log, rather than distinguishing
  interruption from normal completion.
- **Evidence:** independent
  `mutation::tests::reviewer_producer_rejects_signaled_selftest` retains real
  clean stdout `running 1 test\ntest one_named_test ... ok\n`, exit zero. A
  bounded `/bin/sh` child prints
  `running 1 test\ntest one_named_test ... FAILED\n`, then executes
  `kill -TERM $$`. Its actual captured exit is `None`. Matching source
  expectation, named case and `detected=true` still yield a self-test descriptor:
  `selftest signal exit=None: accepted=true`. The refusal assertion exits 101.
  The same log with a normal completed exit 101 is an accepted positive control.
  No real Cargo test crash or complete mutation campaign is asserted here.
- **Recommendation:** require a normal completed Cargo test failure and its
  command-specific completion verdict; reject signal, cancellation and other
  infrastructure outcomes before crediting mutation detection.
- **Fix with:** `lifecycle-concurrency`, `error-model`, `root-cause`
- **Effort:** S

### R5 · resolved · Clean baseline retention wrote through rejected ancestor aliases

Originally P2 at `f5ca3ff2`; independently rechecked closed at `3622303f`.

- **Area:** Data
- **Where:** `verification/adapter/src/mutation.rs:1044`,
  `verification/adapter/src/mutation.rs:1660` at `f5ca3ff2`.
- **Problem:** clean executable retention still uses its older unchecked
  `create_dir_all`/`create_new` path before the new regular-beneath authority
  validation. An existing alias at `evidence/mutations` sends baseline bytes
  outside the selected evidence root. The later check rejects the descriptor
  but cannot undo that write.
- **Evidence:** actual
  `mutation::tests::reviewer_producer_baseline_refuses_symlink_before_write`
  retains a tiny executable shell through a real sibling evidence root and
  verifies exact bytes/digest. For a second owned evidence root, make only
  `mutations -> <owned outside directory>`. The actual caller sequence
  `retain_clean_baseline` then `retained_existing_artifact` returns an error,
  yet `<outside>/baselines/<actual binary BLAKE3>.a2-verification` exists:
  `baseline returned error=true, outside_baseline_exists=true`. The pre-write
  refusal assertion exits 101. Neither the source nor target is shared data.
- **Recommendation:** route the baseline role through the same ancestry-checked
  create-only retention authority as other producer artifacts, before any
  directory or file creation. Keep the positive control and refused alias
  source-preservation assertion.
- **Fix with:** `os-boundaries`, `root-cause`
- **Effort:** S

The new general `retained_artifact` helper passes an independent counterpart:
linked ancestors and parent traversal reject without outside writes; differing
collision bytes leave the original untouched; successful retention and refused
collisions leave no temporary file. This finding is specific to the older clean
baseline role, not a blanket claim that the new helper follows aliases.

#### Independent resolution of R3–R5 and archive `/2` recheck

The follow-up consumes `27ca5d94`, `3622303f`, the necessary archive context
`a66d6ff4`, and `d28ead7b`/`ebe2a3ce` in this review worktree. Original red
probe sources/binaries remain separate; the new scratch copies contain only
bounded private test exposures, required fixture-location adjustments and
independent tests.

All six original producer controls/refusal tests pass. Each of the five R3
negative forms is tested twice: the actual fresh `run_report` rejects, and
the actual retained `artifact_descriptor` rejects after the shell still emits
those same invalid report bytes into retained files. Nonempty complete reports
remain accepted. For R4, a real SIGTERM with exit `None` now rejects; a real
completed exit 101 with the full one-test Cargo summary passes.
Signal rejection also holds when the real signaled child prints a full final
FAILED summary before terminating, isolating exit-status refusal from the
missing-summary guard. R5 now uses a
clean executable beneath the selected evidence authority, as the production
caller does. Its real sibling control passes; an alias at `mutations` rejects
before creating even an outside baseline directory, and the clean source
bytes remain unchanged. Collision, exact byte-length/mode/hash and temporary
file controls remain passing. The cached normal CLI control is diagnostic only,
and is copied before execution to give the probe one stable physical subject;
the follow-up observed digest
`6e686d0cb3a9dedb75c38752d87f9ab1481e57f91c9db44e668f0a8a8e283931`.

Two independent archive fixture-boundary tests pass using complete stdout/stderr
captured from bounded real shell children, normal clean exit zero and completed
named failure exit 101. A nonempty `/2` self-test certificate is accepted with
explicit separate source and evidence roots; swapped roots reject. Legacy
envelopes, extra/inapplicable binary roles, wrong variants, absent artifacts,
absent/null exits and absolute/dot/parent-traversing paths reject. A detection
sidecar contradicting its certificate rejects; restoring it restores the
positive. Successful fixture export retains the referenced logs and removes
only the restored owned stage. The mismatching-sidecar export refuses without
creating its destination, preserves the owned stage, and leaves the original
source digest unchanged. These are actual reader/export helper tests, not fresh
mutation execution or complete dossier qualification.

At the earlier archive recheck, the owner's existing positive fixture did not
pass the integrated reader: its abbreviated `test ... ok/FAILED` logs omitted the newly mandatory
`running 1 test` and final Cargo summary. The focused owner regression exits
101 at fixture construction with `self-test output must contain exactly one
running test`. The independent complete-log fixtures establish reader behavior
without weakening that core check or editing the owner's fixture.

The fixture migration is now independently rechecked at `5cdf2857`, consumed
with its `c5fe4b54` dependency. All four targeted owner tests pass: complete
typed self-test/two-root validation, strict `/2` envelope and complete process
status, successful restored-stage export, and missing/tampered/mode/alias
refusal. The envelope test's original null-exit negative still rejects.
The independent original signal probe also passes: real exit `None` rejects
both before a final summary and after printing a complete FAILED summary;
normal completed exit 101 remains accepted. Both independent archive root,
sidecar-agreement and source-preserving export tests remain passing. The
earlier red fixture/probe is retained as historical evidence. Only the cached
scratch test executable was compiled for this follow-up. Neither newly added
ignored native witness test was run: no witness preparation, actual mutation
execution, production build or runtime qualification is claimed. At that fixture
migration recheck, R6 remained open and unchanged.

The strict compare reader's verified scope is full shape, exact nonempty
nominated identity roster and process/outcome consistency. It does not independently
recompute the oracle answer or prove correspondence/equality of embedded reply
strings; this review does not turn that implementation reader into a semantic
proof or enable runtime mutation qualification.

The follow-up scratch compiler imports real compare/arithmetic modules and
copies the exact trace input decoder for case-census parsing. Native information
and privacy registry stubs satisfy unrelated compilation paths only; none of
the reported follow-up tests calls them. The normal cached adapter diagnostics
execute the retained whole binary, not those stubs.

Focused recheck commands:

```sh
bash .work/tmp/compile-probe.sh .work/tmp/evidence-probe-fixedproducer.rs .work/tmp/evidence-probe-fixedproducer
.work/tmp/evidence-probe-fixedproducer mutation::tests::reviewer_producer --nocapture --test-threads=1
.work/tmp/evidence-probe-fixedproducer reproduce::tests::reviewer_archive --nocapture --test-threads=1
.work/tmp/evidence-probe-fixedproducer mutation::tests::reviewer_conform_zero_step_requires_initial_prefix_and_nominal_steps --exact --nocapture
```

#### Producer controls and limits

`reviewer_producer_genuine_two_case_compare_control` first retains a normal
cached adapter in an owned scratch root, executes that retained binary's
`identity` command and compares its self-reported physical digest with the
retained bytes. It then runs real `compare` on two canonical `mul-div` requests,
with a bounded explicit oracle returning the independently known integer
answers 10 and 12. The real adapter report has two cases, zero oracle exit and
no detectors. That genuine complete report is accepted by the producer
descriptor fixture. The fixture's mutant report changes `a` to result 11 and
the expected mismatch; it is deliberately not represented as a real engine
mutation. The actual normal adapter bytes observed in this control have digest
`2d504984a6fc43ed9d99d88968775840a4a3bc1f7c850d74eef776f934ec3968`.
This cached binary is not a claimed build of the reviewed export implementation;
the export readers themselves are compiled from the actual reviewed modules.

The six independent producer probes comprise three passing controls
(genuine two-case compare/binary identity, artifact identity rejection and
collision preservation) and three failing refusal assertions (R3, R4, R5).
The three owner collision/descriptor-role tests and the focused actual
`sync_tree` changed-file/stale-file restoration regression also pass.
Fresh `check` restoration after a real patched build or a retention failure
was not run; the low-level restoration test establishes no such broader result.
Source inspection finds that `main` builds artifact descriptors from the actual
fresh returned `MutationEvidence` and checks the reread detection record's
outcome fields; no fabricated artifact fallback or automatic approval is added.
That source inspection is not a whole certificate-envelope execution test.

The exact producer probe invocation is:

```sh
bash .work/tmp/compile-probe.sh .work/tmp/evidence-probe.rs .work/tmp/evidence-probe-producer
.work/tmp/evidence-probe-producer mutation::tests::reviewer_producer --nocapture --test-threads=1
```

Only the scratch test binary was compiled using existing matching dependencies.
The scoped documentation check completed with zero errors; its warnings name
disposable scratch references and historical code coordinates, plus the existing
presentation-alias context note. No schema credit/profile or runtime mutation
consumer was enabled, and R1/R2 remain closed within their earlier scopes.

### R2 · resolved · Archival copies wrote into their own source before rejecting overlap

Originally P2, reproduced at the helpers before `9279d71f` and at the archive
caller before `9bfeef5e`. Helper-only containment was insufficient. The original
source coordinates and failing observations below describe those earlier
revisions; the independently verified resolution follows them.

- **Area:** Data
- **Where:** `verification/adapter/src/dossier.rs:383`,
  `verification/adapter/src/dossier.rs:440`,
  `verification/adapter/src/dossier.rs:664`,
  `verification/adapter/src/dossier.rs:672`.
- **Problem:** both directory copiers create the destination and then enumerate
  the source without rejecting a destination beneath it. The new destination
  consequently becomes part of their next traversal. This changes the input
  they are supposed to retain. `create` rejects archives beneath the release,
  but has no corresponding preflight for nominated source/corpus inputs before
  creating the archive and dispatching these helpers. Trusted stable parents
  do not exclude modifications caused by the copier itself.
- **Evidence:** actual sibling copies of a tiny ordinary input and the exact
  approved-alias source fixture succeed with equal destination digests and
  unchanged source digests. Equal source/destination paths return an error
  without writes. For a valid alias snapshot `S`, change only the destination to
  `S/zz-copy`: `copy_source_snapshot` eventually returns
  `source snapshot contains an unapproved alias path`, but `S/zz-copy` and
  `S/zz-copy/zz-copy/crates/battle-text/src/templates/body.txt` already exist.
  The previously valid `source_snapshot_digest(S)` now returns that same alias
  error because the copier inserted aliases at new logical paths. For an
  ordinary `S` containing only `body.txt` with `tiny payload\n`, use descendant
  destination `S/` followed by 128 `d` characters. `copy_input` recurses until
  `Filename too long (os error 36)`, after creating repeated descendants and
  copying `body.txt` into them; the original ordinary source digest changes.
  Both pre-write-refusal assertions exit 101. The long component deliberately
  limits this probe to a few dozen tiny directories; no large tree was used.
- **Recommendation:** reject equal or descendant destination directories before
  any filesystem mutation, resolving the existing parent and source under the
  declared stable-parent policy. Preflight the archive/reproduction destination
  against all retained directory inputs before creating it, and retain the
  sibling, equal-path and descendant regressions at the owning boundary.
- **Fix with:** `os-boundaries`, `lifecycle-concurrency`
- **Effort:** S

The copy helper comments and verification operations/trust documentation require
new destinations and stable trusted parents; none declares a caller precondition
excluding descendants of retained input directories. The probes invoke real
helpers; no full dossier creation or disk-exhaustion experiment is claimed.
They ran against the code in review commit `2dcc3e0e`; scratch teardown removed
only these probes' owned fixtures after both passing and failing assertions.

The helpers at `9279d71f` resolve the physical source and existing destination
parent before writing. The original sibling/equal/descendant probes now pass,
and the owner tests additionally pass for alias parents, relative paths and
paths containing `..`. Descendant refusals leave no destination node and preserve
the source digest. The ordinary and source-snapshot modes share this guard.

Caller repro `recheck_create_refuses_contained_archive_before_creating_it` uses
actual `dossier::create` with a `/4` nomination that passes `validate_request`,
matching physical pins for all required inputs, and the genuine inspected frozen
release. Its extra `aa-source` input is a tiny approved-alias snapshot `S`.
With destination `S/zz-archive`, creation returns the helper's disjointness
error, but the archive and `inputs/release/release.json` already exist and
`source_snapshot_digest(S)` differs from its nominated value. The pre-write
refusal assertion exits 101. A sibling archive control copies the alias input
with equal retained identity and leaves the original source unchanged, then
hits the fixture's deliberately unfinished profile census. These probes test
archival ordering; their placeholder contract inputs do not qualify a profile,
and no command executes.

Before `9bfeef5e`, the cause remained explicit in the caller: `dossier::create` at
`verification/adapter/src/dossier.rs:821` checks only the release's containment,
creates the archive and `inputs` directory, and writes the release before
dispatching other inputs to the guarded copier at line 829. Likewise,
`reproduce` at `verification/adapter/src/reproduce.rs:473` creates the output
after a passing reader decision and before calling `copy_retained_inputs`,
without a destination-vs-original-dossier or retained-input preflight. An
overlapping destination can therefore mutate previously verified bytes before
the helper gets control. Reject that relationship at both callers before the
first directory creation; helper guards remain useful as the final boundary.

Resolution at `9bfeef5e`: `create` preflights the archive destination against the
release and every nominated input before its first `create_dir`.
`copy_retained_inputs` preflights its complete input root before creating the
output root. `reproduce` preflights against the whole original dossier before
opening its manifest. Parity preflights both retained source relationships
before creating output or invoking the executable. These callers use the same
physical containment authority as both recursive copiers.

The original actual-`create` negative now passes with `archive=false`,
`retained_release=false`, and `source_changed=false`. Independent controls also
pass for equal paths, source-alias parents, relative paths, paths containing
`..`, an ordinary retained directory and the retained release itself: errors
leave no new output or release files and preserve each original identity.
The release-overlap fixture uses a real frozen release copied into owned scratch,
so even a failing guard would not touch the shared release. The sibling control
still reaches its expected later profile-census error after a correct copy and
preserves the source.

Independent retained-input copying rejects a destination beneath the overall
input root or its typed source snapshot without creating it; a sibling copy
preserves the original and copied alias identities. Independent reproduction
rejects overlap with the original dossier and an original input before even
attempting to read an absent manifest; the sibling control reaches the expected
manifest-read error and writes nothing. This proves the preflight order without
inventing a qualifying dossier.

Independent parity checks load a genuine compiler-produced release and reject
destinations inside either source relationship without output. Its executable
input is deliberately a directory fixture, so no real engine executes. A sibling
with a wrong executable pin reaches the expected pin error and writes nothing.
All four focused owner caller regressions also pass. These observations close
R2's source-preservation failure without claiming full reproduction or parity.

```sh
.work/tmp/evidence-probe-copy recheck_copy_sibling_and_equal_path_controls \
  --exact --nocapture
.work/tmp/evidence-probe-copy recheck_snapshot_descendant_is_refused_before_any_source_write \
  --exact --nocapture
.work/tmp/evidence-probe-copy recheck_ordinary_descendant_is_refused_before_any_source_write \
  --exact --nocapture
.work/tmp/evidence-probe-copy-callers recheck_create_sibling_archive_preserves_original_input_control \
  --exact --nocapture
.work/tmp/evidence-probe-copy-callers recheck_create_refuses_contained_archive_before_creating_it \
  --exact --nocapture
.work/tmp/evidence-probe-callers-final recheck_create_all_retained_sources_before_any_output \
  --exact --nocapture
.work/tmp/evidence-probe-callers-final recheck_retained_inputs_parent_guard_before_creating_output \
  --exact --nocapture
.work/tmp/evidence-probe-callers-final recheck_reproduction_root_guard_precedes_manifest_read_or_output \
  --exact --nocapture
.work/tmp/evidence-probe-callers-final recheck_parity_preflights_both_sources_without_engine_execution \
  --exact --nocapture
```

### R1 · resolved · Release-corpus mutation credit omitted the executed release

Originally P2, reproduced against `c5a4e5a8`. The source coordinates and failing
results below refer to that pre-fix revision.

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

Resolution at `65386ea5`: mutation detection records now require schema `/3`;
release-corpus has its own strict `ReleaseCorpus` subject variant and explicit
`DetectionWorkload`. `expected_detection` at `mutation.rs:401` rejects a missing
release workload or one attached to an unrelated command. The selected
`release/shipped` is fully inspected and its complete tree digest is pinned at
`mutation.rs:529`. Admission recomputes that digest from the selected evidence
store. `wrong_recipes` at `mutation.rs:1307` uses the canonical selected root,
overrides ambient `A2_EVIDENCE_ROOT`, removes `A2_CARDINAL`, and rechecks the
release after child execution. No absent release can trigger an implicit rebuild
and receive historical credit through this path.

The same admission probe was adapted only to supply the required explicit
workload and construct its `/3` specimen after copying and inspecting the
selected release. Its final rejection assertion now passes. A current valid
release yields `Pass`; the original corrupt payload yields
`Fail ["invalid shipped release: content.pack length 30, expected 500008"]`.
Source, recipe and oracle edits all yield `Fail`; restoring each restores
`Pass`. A second genuine release, materialized by the existing content compiler
with seven players and one floor, passes `a2_release::inspect` but invalidates
the old record specifically on `release_blake3`. Selecting it in a different
evidence store, while copying identical old records and baseline bytes, also
yields `Fail`.

Additional controls reject schema `/2`, a schema `/3` generic `oracle-compared`
subject without a release role, and a release digest replaced by the adapter's
digest. The nonempty child probe emits one named detector result and confirms
the selected canonical evidence root and absence of `A2_CARDINAL` even when the
outer process supplies wrong ambient paths. Selecting a different valid release
with the original pinned digest is rejected before this command runs. These
are real admission and subprocess-boundary probes; they do not claim a fresh
production mutant execution.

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
- E4: physical engine-source, recipe, oracle and materialized-release edits
  invalidate current semantic records, and older unbound records are rejected.
  The complete release workload has its own role; its identity is not inferred
  from a source or recipe digest.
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

At the earlier `/4` snapshot recheck, the standalone mutation-certificate envelope reader passes
its focused strict-subject regression. It was then unwired: `validate_request`
still rejects `MutationDetection` capability, and the ordinary report reader
does not admit that format. These decoder tests establish no full dossier
mutation qualification.

## Read-only historical harness IPC witness

The separately completed witness at
`/home/josh/d/aincrad2/.work/evidence/dossier-harness-ipc-1c3c0076` was inspected
read-only. `reviewer_readonly_completed_harness_witness` invokes no retained
executable, witness preparation, mutation runner or reproduction command. It
reads existing files and uses the actual source/artifact/certificate readers.

Its physical source pin is
`1c3c00764485bdd781d44aed354ae00957ab6a09`, before the current conform `/2`
change, not current main. Observed identities:

| Role | BLAKE3 |
|---|---|
| Frozen source snapshot | `d2e3ea721a7916c65dbfb807f0d215e0435ad95b25983234c7fdf8126e8f17c5` |
| Frozen engine inputs | `495efa023d1c8dd4d50bfd60a1428178e9d4aedb328ea1970dc8291e87b88f8e` |
| Frozen adapter source | `ed8c579684e59eecd2dfe470aaceaac0e6e2573d3370bbabe7378744a3b6b8d2` |
| Actual retained launcher bytes | `db885694f921dd5b596fa856474d4c6063c42f92fc2aacc837885f82facbf11d` |
| Actual returned `/2` capsule | `a702352a7cfdb70a757e3a0d32ec7ef34e4d2f971c960b2f48e0c667f66c950e` |

The capsule contains exactly `harness-mutation`, class `harness`, closed
`self-test` artifacts, and no semantic clean/mutant executable roles. Independently
derived expectation fields from the frozen source and launcher match its subject,
patch/expectation hashes, detector and expected/failing named test. Source refs
resolve beneath `inputs/mutation-root`; all retained stream refs resolve beneath
`run/mutation-evidence`. The actual common certificate reader returns `(Pass,
true)` for this bounded fixture-level capability, after checking sidecar agreement,
reference lengths/modes/hashes and complete raw logs.

The actual clean log names
`trace_tests::an_unsupported_side_never_agrees_with_a_refusal ... ok` and has
normal exit zero. The actual mutant log names the same test `... FAILED`, has
normal exit 101 and records the assertion disagreement `left: Fail`,
`right: Unsupported`, followed by the one-test failure summary. This substantiates
the named harness detector, not a made-up semantic mutant result. Retained stderr
shows both test binaries ran; the mutant reports test failure, not build failure.
`run/mutation-root` is absent after the completed export, and the existing CLI
receipt states exit zero with successful cleanup. Rehashing the original frozen
source before and after this inspection matches its preparation pin unchanged.

This inspection makes no claim that the frozen source is current main, that
semantic mutation export is qualified, or that a complete dossier/profile has
passed policy. The witness explicitly records `policy_qualified:false` and
`scope:harness-mutation-only`. No file under the witness root was changed and
neither ignored native witness test was rerun.

The conform and read-only witness checks use a scratch compiler importing the
actual current trace/driver/synthetic-counter modules and copied actual private
mutation/archive readers with only disposable test exposures. No native
information/privacy stub is called by these reported checks.

```sh
bash .work/tmp/compile-probe.sh .work/tmp/evidence-probe-r6.rs .work/tmp/evidence-probe-r6
.work/tmp/evidence-probe-r6 mutation::tests::reviewer_r6 --nocapture --test-threads=1
.work/tmp/evidence-probe-r6 reproduce::tests::reviewer_readonly_completed_harness_witness --exact --nocapture
```

## Execution and limits

Probes import the current status, profiles, registers, evidence, matrix, checks,
dossier, policy, reproduction and wire modules. Workflow was included for the
initial group-owner test. It was excluded after `/4` because its missing
`Input.retention` constructor migration was a known separate owner fix; no
workspace compile success is claimed. The follow-up merge includes that owner
constructor fix, but no workspace build was added to this review. The mutation module
is a scratch byte copy with private corpus-key and command-boundary probes exposed and one relative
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

The R1 rejection assertion failed on the pre-fix implementation and passes on
`65386ea5`. The follow-up also passed the six focused owner regressions for
inspected release workload selection, before/after execution identity, absent
workloads, per-expectation workload typing, non-release batch isolation and old
unbound detection records. Its scratch compiler links the matching cached
Cardinal library to materialize the second valid release; no Rust production
build is needed for that operation. The exact independent follow-up command is:

```sh
A2_EVIDENCE_ROOT=/does-not-exist/ambient-release \
A2_CARDINAL=/does-not-exist/ambient-builder \
.work/tmp/evidence-probe-fixed \
  recheck_mutation_admission_retains_release_corpus_after_subject_changes \
  --exact --nocapture
```

No production build, workspace suite, live PostgreSQL, performance measurement,
formal proof audit, complete dossier creation, second-environment replay or
fresh full mutation execution ran. Trusted stable parents and trusted recipes
remain the documented boundary; this review asserts no hostile-program sandbox
or concurrent ancestor-substitution guarantee.
