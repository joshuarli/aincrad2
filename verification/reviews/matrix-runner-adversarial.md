# Matrix runner adversarial review

This independent review examines the typed pair writer and contrast checker at
`d92e0bac6beef3a360dfb389ec874b896ca798a5`, and the foundation producer and its
16 input records at `faa1d55d32d4326a9b72ca06100d1b6662b69830`.
The relevant contracts are campaign R2, R7, R8 and X2.

The review is limited to `matrix.rs`, `matrix_runner.rs`,
`ops/foundation_matrix.rs`, their callers and focused validation. It does not
certify a release, approve formal claims, rerun the full scenario matrix or
mutations, or qualify PostgreSQL recovery or performance.

The pair writer records caller-supplied observations and hashes selected files.
It cannot establish that those files produced the observations. This documented
boundary is not itself a defect. The foundation runner executes an adapter-linked
development build; it is not the nominated release-profile worldlab executable.
Its arithmetic observations cannot qualify the private scheduler counters in A04
or the typed semantic collection invariants in A05.

Three defects were reproduced in these exact commits. No evidence status or
approval certificate is changed by this review. Fixes belong to the matrix and
foundation owners; the review does not edit their implementation or corpus.
The independent correction rechecks below close MR-01 at `28862ef4` and MR-02/03
at `782a99cc` within this review's development-build scope.

## Reproduced defects

### MR-01: compound input replacement can receive Pass

At `d92e0bac`, `matrix.rs::collect_input_differences` rejects mismatched object
keys and array lengths only when both values have the same container type.
Its final wildcard treats scalar/container and array/object replacements as
single leaf differences. The writer reuses this predicate before writing.

These complete input pairs all receive `Status::Pass` from `evaluate_pair` when
the supplied boundary expectations equal their observations:

| Case input | Control input | Declared contrast | Actual |
| --- | --- | --- | --- |
| `{"op":"noop"}` | `{"op":{"a":"1","b":"2"}}` | `op` | Pass |
| `{"op":[]}` | `{"op":{"a":"1","b":"2"}}` | `op` | Pass |
| `{"op":[null]}` | `{"op":[{"a":"1","b":"2"}]}` | `/op/0` | Pass |

The actual `write_pair_report` also accepts the first pair, hashes real executable
files, returns `Ok(PairReportBinding { ... })`, and writes a retained report. The
expected behavior is rejection before evidence creation: these are replacements
of compound values, not a change to one semantic leaf. The producer of expected
and observed answers is trusted here; making those answers equal is deliberate
to isolate the contrast predicate. This reproduces a pair-level false Pass, not
a completed release nomination or a full R8 row qualification.

Route: restrict a changed-leaf comparison to two scalar values. Any unequal
container must recurse with matching shape or fail, including mixed container
types. Keep regression cases for all three pairs and a normal nested array leaf.

### MR-02: foundation pair validation collapses container-shape changes

At `faa1d55d`, `foundation_matrix.rs::diff_leaves` counts unequal array lengths
and mixed scalar/container values as one difference at their parent. Its caller
promises exactly one non-identity JSON leaf. The array pair `["1"]` versus
`["2","3"]` produces only `$.op.args`, even though the container shape and its
existing element change. Expected: reject container-shape replacements, rather
than admit them as a minimally different leaf control. This is a producer
admission defect; the current runner does not itself promote it to recorded R8
evidence.

The first review also tried replacing the `mul-div` operation name with
`mul-div-wide` while preserving all arguments. Both canonical requests parsed
and `validate_pairs` returned `Ok(())`. That alone is not a demonstrated violation:
the operation discriminant is conceptually one scalar leaf, and the contract did
not specify a same-operation invariant. The initial fail expectation for that
probe was too strong. Any claim that a control must exercise the same domain
boundary requires a separately specified policy; it is not part of MR-02.

Route: fail on different object key sets, array lengths, or container types;
recurse into matching containers and count only changed scalar leaves. Preserve
the root `id` exception and rejection of duplicate case IDs.

### MR-03: selected adapter identity can be fabricated

At `faa1d55d`, `run` accepts the adapter's `identity` output without hashing the
selected executable or comparing its actual digest. `parse_identity` checks
only digest syntax and the presence of a string `engine.semantics_source_id`;
the empty string is accepted. The runner also has no oracle or input-byte binding
in its result type.

A scratch executable answers `identity` with this value and forwards `call`
unchanged to the real cached adapter:

```json
{"schema":"a2-verification-identity/1","executable_blake3":"0000000000000000000000000000000000000000000000000000000000000000","engine":{"semantics_source_id":""}}
```

Running the actual foundation producer with that selected executable, the real
Lean oracle, and the unchanged 16-record corpus returns `Ok` with 16 cases and
zero mismatch detectors. The returned executable digest is all zeroes, while
the selected file's independently computed BLAKE3 is
`a6ad057e5be0f33dece37c90667aa284fca31c4549c5c86b7c0007ae2066e8e9`.
Expected: reject the identity mismatch. This is a false identity in developmental
output, not evidence that a nominated worldlab executable was impersonated or
that the arithmetic results disagree.

Route: hash and validate the actual selected executable, compare the reported
identity against it, and reject malformed engine descriptors. Any later retained
conformance record also needs explicit identities for the oracle and exact input
bytes. The parsed input file is reopened by `call --file`, while the oracle receives
the earlier retained lines; this can admit a changed workload when distinct inputs
produce the same answers. That last race is established by source inspection,
not by the identity reproducer, and is not a separate reproduced finding here.

## Focused verification

All scratch and produced report files were under this review worktree's ignored
`.work/`. `matrix.rs` and `matrix_runner.rs` were copied exactly from `git show
d92e0bac:<path>`; the foundation producer came from `git show faa1d55d:<path>`.
Probe tests were added only to those disposable copies so they could exercise
private predicates and the actual writer without changing source modules.

The scratch crate used the real `wire.rs`, `wire2.rs`, profile, arithmetic and
foundation operation modules from the foundation worktree. Its pure-operation
registry retained the real arithmetic/foundation entries and omitted unrelated
domains. The oracle exchange function was unchanged. A mutation-registration
stub always errors, so no source-mutation writer qualification is claimed from
this scratch crate. Test-only release identities in the writer probe are explicit
fixtures; they do not stand in for an inspected production release.

Build and primary probe commands, run from the review worktree:

```sh
bash .work/tmp/compile-probe.sh .work/tmp/probe.rs .work/tmp/probe
.work/tmp/probe matrix::adversarial_review --nocapture
.work/tmp/probe foundation_matrix::adversarial_review --nocapture
```

The compile script runs `kache rustc --edition=2024 --test`, links with mold, and
reuses the matching cached serde, serde_json, blake3, a2-release, a2-base and
a2-battle libraries under the primary check worktree's
`verification/adapter/target/verif/build/<crate>/<id>/out/`. No engine build was
run. The matrix probe exits 101 with the two expected failure assertions: actual
pair Pass and actual writer success. Its three other probes pass. The foundation
probe initially exited 101 with array-shape and identity assertion failures and
the overly strong operation-name assertion described above;
the genuine 16-input run passes. These are successful defect reproductions, not
passing qualification commands. The writer reproduction requires a new report
destination; its `create_new` behavior correctly rejects replay onto the same
filename.

The genuine producer run used these explicit paths:

```text
adapter: /home/josh/d/aincrad2/.work/wt/check/verification/adapter/target/verif/a2-verification
oracle:  /home/josh/d/aincrad2/.work/wt/check/verification/lean/.lake/build/bin/oracle
inputs:  /home/josh/d/aincrad2/.work/wt/foundation-hardening/verification/corpus/matrix/foundation-inputs.jsonl
```

Every production result equalled the independent Lean result. The floor pair is
`-4`/`3`; the invalid divisor is `IntegrityFailure("divisor-not-positive")` with
control `0`; narrow multiplication gives `IntegrityFailure("product-overflow")`
with control `4611686018427387903`; wide multiplication gives
`9223372036854775807`/`4611686018427387903`; scaled duration gives
`IntegrityFailure("duration-overflow")`/`4294967295`; invalid subminute gives
`Refused("subminute-out-of-range")`/`(0,59999)`; FixedVec capacity gives
`Refused("too-long")`/length `8`. Both six-draw maximum-seed results agreed in
order and value. Expected answers came from the real independent oracle; none
were synthesized from adapter output, and no faulted or mutated observations
were invented.

Existing tests also passed, each selected by name with `.work/tmp/probe NAME
--nocapture`: captured release/nested contrast; native/artifact type separation;
symlinked executable rejection; multiple-field rejection before evidence creation;
nested JSON pointers; baseline and valid-control expectations; full-artifact
nomination rejection; typed complete unique pair records; immutable report subject;
bound report digest; duplicate/bad sealed reports; duplicate/missing inventory
rows; and both foundation ID/leaf-path unit tests. A mistaken initial filter
`pair_report_parser_rejects` selected zero tests; it supplies no evidence and was
replaced by the actual `pair_report_requires_typed_evidence_and_complete_unique_results`
test.

## Boundaries retained

The writer types keep boundary, native fault, artifact fault and source mutation
distinct. Source mutation requires a supplied variant observation, registered
patch/detector and a distinct executable digest; a native or artifact fault does
not become source-mutation evidence by renaming a field. The parser rejects
missing/extra fields, duplicate case identities and floating-point result values.
Malformed JSON Pointer escapes, noncanonical array indices, missing paths,
multiple changed scalar leaves and same-type container-shape changes are rejected
by the matrix predicate. Expected results for the case and control are checked
independently rather than one shared expected result.

`PinnedRelease::from_inspected` captures the inspected release ID and retained
manifest-byte digest. Closing nomination calls full `a2_release::inspect`, not
manifest-only parsing; missing or altered payloads reject. Capturing the identity
of an already inspected immutable buffer is intentional, rather than a stale
filesystem-handle defect.

For trusted, nonconcurrently replaced parents, report creation rejects symlinked
executables and evidence directory components, uses exclusive `create_new`, writes
and syncs the file, and removes a partially written report after an ordinary write
error. Existing destination files are not overwritten. No adversarial-parent
confinement or crash-atomic publication is claimed: readers can reject partial
bytes by their bound digest, and the parent directories remain a trusted boundary.
Failure cleanup and directory fsync were reviewed by source inspection; no disk-full,
signal, concurrent rename or crash-injection experiment was run.

The review ran neither the full matrix, mutations, exhaustive recipe, PostgreSQL
drills, performance gates, full CI, nor release/worldlab parity. It grants no
model-proof, instance-proof, mutation-detection, recovery-drill, or nominated-build
credit. A04 remains unsupported; A05 remains a generic capacity observation with
the typed actor/wound/item/event invariants unsupported.

## Independent correction recheck

`28862ef4bd9fac91404f7e7def6034e2ddfb2c63` was consumed into exact disposable
matrix source copies in this worktree and compiled with the same cached-library
scratch command. MR-01 is corrected in that commit. All three original bad pairs
now return `Status::Fail`. Each actual writer invocation returns the one-field
contrast error while `.work/evidence` is still absent. These invocations used a
new scratch repository root, so an existing report's exclusive-creation error
cannot explain the rejection.

Both evaluator and actual writer accept the positive controls `/op/0/x` on a
nested scalar field and `/params/a~1b/c~0d` on escaped object keys. The resulting
file bytes match the returned bound digest. The tests remove their own isolated
scratch roots after verification.

Five independent probes and the owner's two new regressions passed, selected
with `--exact` so the similarly named foundation module was not included:

```sh
bash .work/tmp/compile-probe.sh .work/tmp/probe.rs .work/tmp/probe
.work/tmp/probe --exact matrix::adversarial_review::container_replacement_false_pass --nocapture
.work/tmp/probe --exact matrix::adversarial_review::inspect_all_container_replacements --nocapture
.work/tmp/probe --exact matrix::adversarial_review::actual_writer_rejects_all_container_replacements_before_write --nocapture
.work/tmp/probe --exact matrix::adversarial_review::independent_expected_values_and_controls_are_required --nocapture
.work/tmp/probe --exact matrix::adversarial_review::malformed_pointer_shape_duplicate_and_float_rejections --nocapture
.work/tmp/probe --exact matrix::tests::pair_contrast_rejects_structural_changes_but_accepts_scalar_leaf_changes --nocapture
.work/tmp/probe --exact matrix::runner::tests::writer_rejects_multi_field_and_structural_contrasts_without_creating_a_report --nocapture
```

An initial substring filter also selected the unchanged foundation probes and
therefore exited 101 for their original findings. The exact matrix-only reruns
above all exit 0. The foundation correction is independently rechecked below.

### Foundation identity, input and lifecycle correction

`782a99cc8afc56cacf26b14c5e0dba781ccc2510`, atop `faa1d55d`, was consumed into
an exact disposable producer source copy. Permanent module wiring was separately
identified at `2f1e9c0856db1301e54d72eeffd21666dbcd0343`; the review uses the same
scratch operation imports as before and does not rebuild that adapter workspace.
MR-02 and MR-03 are corrected in the reviewed scope.

The original empty-descriptor wrapper now rejects with `InvalidIdentity`. A
second real executable fixture returns the complete real engine descriptor but
replaces the executable digest with 64 zeroes. Its `call` branch would create a
forwarding marker before executing the real adapter. Actual `run` rejects with
`IdentityDigestMismatch`, and the marker remains absent, so rejection occurs
before any case execution. Its independently computed actual executable digest
is `73e8dc003ab6de4264bc7f5b83331d317a7a3010767b1f8faa21360bc1dbca68`.

Strict parsing rejects duplicate top-level schema and nested descriptor fields,
unknown outer and nested fields, empty or zero semantics identities, empty time
contracts, changed contract versions, unsorted features and duplicate features.
The descriptor is deliberately required to equal the current compiled reference
descriptor. This is a same-source development-build constraint, not release
nomination or cross-build parity.

The unequal array `["1"]` versus `["2","3"]`, scalar/object, array/object, and
nested null/object pairs all return `PairShapeChanged`, with paths `$.args` or
`$.args[0]`. A scalar operation-name contrast remains valid, as does one scalar
change inside a nested array. The test does not impose a same-operation invariant.

`run` captures canonical adapter, oracle and input file paths and hashes their
actual bytes, compares the adapter's reported digest to that captured digest,
rechecks the selected files during the run, and sends retained input bytes over
stdin. A direct actual adapter call was given the captured request for `-7 / 2`
after the selected scratch input file had been changed to `7 / 2`: it returned
`-4`, proving that the captured bytes drove that call. The associated snapshot
then rejected the altered file with `ChangedDuringRun { resource: "input file" }`.
This probes captured-byte execution plus snapshot rejection; it does not inject
a concurrent file swap into an entire `run` or claim confinement against mutable
parents. Canonicalization follows symlinks once, as the new file-snapshot comment
explicitly states.

The unchanged 16-record corpus again returns exact production/oracle agreement,
with the real adapter digest matched and A04/A05 unsupported scope preserved.
The independently compared identities for this actual run were:

| Subject | BLAKE3 or compiled source identity |
| --- | --- |
| Selected adapter file | `0b2899c8179cdc52f2568b3d361ee29c055e50b15cb17bd27a7f2ec65277e964` |
| Selected Lean oracle file | `36d26c0e633d6e9192492882e90677d4d79335964dd4d60d4d30b00981eb0987` |
| Selected input file bytes | `bf81b493872989c8693dd76f765f42944b3e47f00dfbd647160fad5e8e9a92a8` |
| Adapter and scratch-linked reference semantics source | `c4c8824ba7f9d8cf848e356c9fce4c4854b3715a75cb365bbf5cf262a6d57d13` |

The result type still returns adapter identity and cases, rather than oracle and
input digest fields. Its local snapshots establish in-run stability; they are
not a retained dossier binding. These explicit review identities must not be
mistaken for an R7 dossier or release nomination. The reference source identity
was compared against the current compiled `EngineDescriptor`; this recheck did
not independently recompute the complete causal-source closure from disk.

The new `call_adapter` owns its direct process in `ChildGuard` and scopes the
stdin writer and stdout/stderr readers. Narrow real-process probes confirmed:

- A child that closes stdin and exits successfully produces `InputDelivery` for
  a 1 MiB input; incomplete delivery cannot become an agreeing result.
- A child that closes stdin and exits 7 retains exit code 7 and its exact stderr;
  the write failure does not mask the child's primary failure.
- Dropping an unreaped `ChildGuard` terminates and reaps its directly owned sleep
  child; the Linux `/proc/<pid>` entry is absent when drop returns.

These probes use scratch executables and real pipes. No wait-system-call failure,
thread-spawn failure, worker panic, external process cancellation, descendant
process tree or hung-oracle experiment was injected. The public runner has no
cancellation handle or deadline, and this review does not claim one. Best-effort
kill/reap cleanup on error was also checked by source inspection.

Commands, all exiting 0 with six independent and nine owner tests:

```sh
bash .work/tmp/compile-probe.sh .work/tmp/probe.rs .work/tmp/probe
.work/tmp/probe foundation_matrix::adversarial_recheck --nocapture
.work/tmp/probe foundation_matrix::tests --nocapture
```

The compile script's matching release library for this recheck is the cached
`a2-release/72febf0ea7883506/out` build. Two earlier cached libraries had different
compiled source descriptors: `fd705f409b5718fa` gave `c16fe810...`, and
`e3d8880421ef8a65` gave `b4690fbd...`. Real16 correctly failed the current-descriptor
check with those libraries. Printing both actual descriptors identified the cache
mismatch; selecting the matching library resolved it without weakening the check
or rebuilding the engine. The original adapter/Lean comparison is unchanged.

## Independent exhaustive shell-runner review

This followup reviewed `a76e2f47aa068db7c5d4f6e521270d9dd5ed7901`, including
`corpus/foundation/run-exhaustive.sh`, `corpus/battle/recipe/exhaustive.sh` and
`adapter/tests/exhaustive_runners.rs`. Those files are unchanged at integrated
Lean-worktree revision `8afd5f4847073d72de4d0b5045ea259140779fb8`. The review is
read-only outside this document and isolated primary `.work/tmp` scratch. It does
not repeat the workflow parser or archive-containment review.

### ER-01: invalid foundation worker counts produce empty success

The foundation script sets `JOBS` from its positional argument, creates the
evidence directory and truncates `exhaustive.log`, then uses the unvalidated count
as its worker-spawn loop condition. With selected executable/regular oracle paths:

| Supplied jobs | Adapter calls | Exit | Standard output | Standard error |
| --- | --- | --- | --- | --- |
| `0` | none | 0 | `shards run: 0` | empty |
| `-1` | none | 0 | `shards run: 0` | empty |
| `nonsense` | none | 0 | `shards run: 0` | `sh: nonsense: out of range` |

Each probe also seeded a prior `exhaustive.log` containing `prior retained
failure`; the script replaced it with an empty file. Thus the invalid count can
both report empty success and erase the previous log before any shard executes.
The zero/negative loop never starts a worker; the malformed numeric condition
fails inside `while`, where `set -e` does not make it a terminal failure. Expected:
reject invalid or nonpositive counts before writing selected evidence. This is a
shell exit-status defect independent of any stronger downstream summary parser.

Route: validate a positive worker count before any output writes. This review
does not infer an immutable-output policy for ordinary legitimate reruns; the
concrete preservation issue here is an invalid invocation truncating prior data.

### ER-02: parent-only interruption leaves an adapter subprocess alive

The foundation parent trap kills and waits for worker shell PIDs, but the worker
shell may be waiting for a generator or adapter process. A one-worker synthetic
adapter reports readiness through a FIFO and then blocks on another FIFO. After
readiness, the review sends TERM only to the top-level runner PID. The runner
returns exit 143, while the adapter PID remains alive. The isolated process group
is then explicitly terminated by the probe; a later process check confirms that
no running adapter was left behind.

Expected: interruption ends all work owned by the runner, including the current
adapter/generator subprocess. Route: give the worker's active child an explicit
cleanup owner, or otherwise terminate and reap the owned subtree when the parent
is interrupted. This is separate from failure-result propagation.

The existing `foundation_runner_stops_owned_workers_on_signal` test signals the
entire process group. That external group kill ends adapters whether or not the
parent cleanup trap owns them, and its PID assertions only cover worker shells.
Retain it as a process-group interruption check, but add a parent-only signal
control that observes the real active child. The independent probe supplies that
missing distinction without running any real exhaustive recipes.

### Passing independent controls and role limits

The foundation adapter was replaced by a narrow synthetic producer that emits
the literal successful `compare: 1 cases, 0 mismatches, oracle exit 0` summary
before exiting 23 on one worker's first shard and the other worker's second shard.
Only three synthetic shards execute: both failures and the independent worker's
one successful control. The parent returns 1, retains both failing request files
and raw logs, retains the one successful summary row, and prints no success-count
line. A valid-looking summary cannot hide these real producer exit failures.

The battle adapter emits `conform: pass (1 cases, mode trace)` and then exits 23
on the first shard. The script preserves exit 23 and the failing cases/raw output,
and never generates the next shard. Both scripts also reject a generator that
emits one partial request record and exits 9: the partial file remains and the
adapter is not called. Empty selected adapter/oracle/evidence environment values,
and missing selected adapter/oracle paths, reject with exit 2 before any evidence
directory or adapter call. The passing selection controls confirm the selected
oracle path is forwarded, the selected adapter is called, the selected evidence
directory receives the files, and the default adapter is untouched. They do not
claim that the synthetic oracle was executed or that the fake request was a real
conformance instance.

An initial generator-failure fixture had an incorrect base-file argument match,
so it failed before shard generation and selected no partial file. The fixture
was corrected to recognize the actual `base.json` path. The generator-rejection
test then passed; this was a review-fixture correction, not a script defect.

Exact script copies and added probes live in disposable primary scratch. The
standalone test crate contains the original synthetic fixture helpers plus the
independent probes, with its script paths pointed at the exact copied files.
Compilation uses only Rust's standard library through `kache`; no adapter or
production engine build occurs:

```sh
PATH=/home/josh/.cargo/bin:/home/josh/.local/bin:$PATH TMPDIR=/home/josh/d/aincrad2/.work/tmp CARGO_MANIFEST_DIR=/home/josh/d/aincrad2/verification/adapter kache rustc --edition=2024 --test .work/tmp/review-exhaustive-matrix.rs -C link-arg=-fuse-ld=mold -o .work/tmp/review-exhaustive-matrix
.work/tmp/review-exhaustive-matrix --exact review_invalid_worker_counts_are_not_success --nocapture
.work/tmp/review-exhaustive-matrix --exact review_term_to_parent_does_not_leave_adapter_child --nocapture
.work/tmp/review-exhaustive-matrix --exact review_two_workers_fail_after_summary_and_control --nocapture
.work/tmp/review-exhaustive-matrix --exact review_battle_producer_failure_after_valid_summary_is_failure --nocapture
.work/tmp/review-exhaustive-matrix --exact review_generator_failure_is_retained_and_not_compared --nocapture
.work/tmp/review-exhaustive-matrix --exact review_empty_or_missing_selected_inputs_reject_before_outputs --nocapture
```

The first two fail their intended invariants with exit 101, reproducing ER-01 and
ER-02; the last four pass. No actual 795-shard foundation run, battle exhaustive
run, mutation, PostgreSQL drill, performance measurement or full CI was performed.
ER-01/02 remain open at the reviewed commits; the review changes no evidence
statuses and grants no qualification credit.

### Independent ER-01/02 correction recheck

`ba662e80e34fb96f66c422273eee356e261eb904` (integrated as `b4272527`) was
consumed into the exact disposable foundation script copy used by the original
probes. ER-01 and ER-02 are resolved at that correction within the script's
explicit ownership scope. The earlier failing observations remain above.

The original `0`, `-1` and `nonsense` job probes now exit 2, print only `jobs must
be a canonical positive integer` on stderr, call no producer and preserve the
prior log's exact `prior retained failure\n` bytes. Added empty, leading-zero
`01`, fractional `1.0`, and unrepresentably large decimal counts behave the same.
This rejection occurs before evidence writes, so it cannot erase a prior result.

The original parent-only TERM probe now returns exit 143 with the blocking direct
adapter PID no longer alive. Unlike the original owner test, this probe does not
send a group signal until after it observes the parent return and child liveness;
the cleanup group is already absent in the successful case. Thus external
process-group termination cannot explain the child's disappearance.

A cheap generator-start control was also added. The synthetic generator records
its PID, sends TERM immediately to its owning worker, then attempts to block on a
FIFO. The top-level run exits 1, reports worker status 143, leaves no live direct
generator and never calls the adapter. This exercises cleanup during generator
startup. It does not establish that the signal landed in the exact instruction
window between background launch and PID capture; the new launch-state handling
for that window was separately inspected in source.

The owner's fix gives each worker an active-producer PID, defers a signal received
while launching until that PID is captured, and kills/waits for the active direct
producer in its EXIT trap. The comment explicitly excludes deeper descendants.
The independent liveness probes cover direct generators and adapters, not a
production adapter's oracle subprocess tree or crash/power-loss cleanup.

The four unchanged controls still pass: two workers failing after valid summaries
with one independently successful shard retained; battle summary followed by
nonzero exit; partial generator output followed by failure; and empty/missing
explicit selection inputs rejecting before output creation. The battle script was
unchanged for this recheck; its separate raw-output retention work is not required
to close ER-01/02.

The same standalone standard-library scratch compile command was used, followed
by one bounded run selecting only the independent probes:

```sh
.work/tmp/review-exhaustive-matrix review_ --nocapture --test-threads=1
```

Result: seven tests passed, exit 0. Only three synthetic foundation shards run in
the failure/control probe; no real exhaustive case generator or engine operation
is executed. No production build, actual exhaustive recipes, mutation, PostgreSQL
drill, performance gate or full CI was run, and no qualification credit is granted.

## Independent A42 executable-producer review

The followup reviews `47881ce3074bf24095131bcf52a40616dd2b7e79`, which adds
`adapter/src/matrix_server.rs`. The scope is its selected-file binding, native
JSON response admission, independent current-owner control, pair publication and
child ownership. The module was read completely, together with the real server
CLI writer/health surface. All seven original producer tests pass in an exact
disposable module copy using cached libraries. Those tests use a synthetic shell
server and an inspected fixture release; they do not execute PostgreSQL or the
actual Rust server, and they do not qualify A42.

The scratch build uses cached `a2-release/72febf0ea7883506`,
`a2-cardinal/e1c0aec230bd87fe` and `a2-server/4ec682d9dc3f974f` in addition to the
earlier review dependencies. The first selected Cardinal cache was linked against
a different nominal release-crate instance and failed compilation; choosing its
matching cached instance corrected the scratch dependency graph without an engine
build. No tracked module declaration was needed: wiring exists only in scratch.

Four independent boundary findings follow. The review grants no A42 evidence
status, production-server correctness claim or closing-release nomination.

### A42-01: a contradictory current-writer reply becomes passing evidence

The actual native writer CLI emits either `{"ok":true}` or an error object for
an `advance` result. The producer's `WriterOk` deserialization reads only `ok` and
ignores an accompanying error. A synthetic selected executable that otherwise
follows the existing positive fixture changes its current-owner reply to
`{"ok":true,"error":"advance rejected"}`. Actual `produce_a42_pair_with`
returns `Ok(PairReportBinding)`, and the written report receives `Status::Pass`
from the existing matrix pair evaluator. The ignored contradiction is absent
from its normalized observation.

Expected: reject a response that simultaneously claims success and error. Route:
parse the native writer result as one explicit success/error alternative with the
recognized field set, preserving the native CLI's actual contract. This is an
accepted-executable input-boundary defect. It does not show that the actual Rust
server emits contradictory JSON. Health fields outside the bounded fencing
projection are intentionally omitted; their mere omission is not this finding.

### A42-02: substring fencing detection accepts a negated result

The stale-writer error is accepted whenever its lowercase text contains
`fenced`. Replacing the existing fixture's error with `writer is not fenced; a
different error occurred`, while preserving its nonzero exit and unchanged head,
still returns `Ok(PairReportBinding)` and a pair-level Pass. The producer rewrites
this error into the stronger normalized `"advance":"fenced"` observation.

Expected: the rejected action must name the required fencing result, rather than
merely contain a token that can be negated or quoted. The native Rust boundary
currently uses the literal `writer fenced or committed position changed`; compare
against the recognized native result or an explicit typed category. This review
does not infer a defect in `RealmWriter::advance` or in its actual fencing checks.

Known-field duplicate controls pass: duplicate `ok`, `error`, readiness `epoch`
and health `position` fields are rejected by the typed deserializers. Thus these
findings concern ignored contradictions and loose error classification, not a
claim that duplicate known fields are silently accepted.

### A42-03: late identity rejection leaves a passing report

The pair writer publishes the final report before the producer's final identity
checks. A watcher waits for that exact new report path to appear, then appends a
comment to the selected scratch executable. Actual production returns
`Err(Contract("release or selected executable changed while the pair report was
written"))`, so the identity guard detects the alteration. Nevertheless the
complete pair file remains and its pair-level evaluator returns Pass.

Expected: a producer that promises no evidence on failed identity checks must not
leave its newly created passing report when that check rejects. Route: retain
ownership of the new report until final validation succeeds, or remove that owned
new report on the error path; preserve unrelated preexisting evidence. The probe
tests publication/error cleanup, not a completed matrix row or release dossier.
The selected file changed after the report path appeared; this was an actual
filesystem observation, not an injected source-code callback.

### A42-04: a descendant holding a pipe defeats the cleanup deadline

The public executable-path validation accepts a regular executable shell wrapper.
A selected wrapper starts `/bin/sleep 600` in the background, leaving stdout
inherited, and exits 0 itself. Actual `SupervisedChild::wait_for_exit` reaches an
output-drain timeout and calls `finish_error`. `terminate` waits up to its 30-second
drain deadline, drops the output receiver, and then calls unbounded `JoinHandle::join`
on readers still blocked in pipe reads. A separately supervised inner test remains
pending beyond a 33-second outer bound. The outer probe then kills its isolated
process group, including the test harness and sleep descendant. A process check
confirmed that the descendant was gone; the orphaned test scratch directory was
removed after checking it contained only the owned wrapper.

Expected: cleanup's reader joins must be bounded by an effective pipe/child
ownership policy. Route: either make the executable boundary explicitly require
the known native server with no descendant processes, or supervise descendants
and pipe closure so accepted executables cannot outlive cleanup. The actual Rust
writer CLI was inspected: it does not spawn child processes. Therefore this is a
gap in the accepted executable/cleanup boundary, not evidence of an actual native
server leak. The module did not explicitly exclude wrappers or state a
no-descendant assumption at its input constructor.

### Verification and retained limits

The exact source module was copied into the existing cached-library scratch crate.
Independent probes were added only to that copy. A scratch-only helper exposes
the existing strict pair reader/evaluator so the written A42 reports can be
checked directly; it changes no production or adapter contract. Original tests
for stale contradiction, failed initialization, failed current control, missing
readiness, command timeout and loopback/password rejection all passed. The positive
fixture confirms both the old-owner command and a separate current-owner `advance
1` command are sent, with the latter requiring its own success response and head
position 1. No unexecuted-control defect was demonstrated.

Commands from the review worktree:

```sh
bash .work/tmp/compile-probe.sh .work/tmp/probe.rs .work/tmp/probe
.work/tmp/probe matrix_server::tests --nocapture
.work/tmp/probe matrix_server::tests::review_ --nocapture --test-threads=1
.work/tmp/probe --exact matrix_server::tests::review_descendant_pipe_cleanup_is_bounded --nocapture
```

The first original-test run selected seven tests and passed. The four initial
independent probes passed the duplicate-field control and failed their three
intended rejection/cleanup assertions, reproducing A42-01/02/03. The descendant
probe separately failed its intended cleanup bound after the inner process group
was forcibly cleaned. The ignored inner test is only launched by that bounded
outer supervisor and must not be invoked alone. The probe is a timeout/ownership
check, not a performance gate.

Before/after release inspection and real selected-file hashes, explicit current
control execution and typed pair evidence remain useful guards. They do not prove
an arbitrary supplied executable implements the server or that its protocol
observations are truthful. The producer uses a manually stated fencing oracle,
not Lean conformance, and intentionally exposes no full runtime-build attestation.
No real PostgreSQL database, server binary, recovery drill, production build, full
matrix, exhaustive recipes, mutation, performance gate or full CI was run. All
matrix rows remain unqualified; these synthetic counterexamples are review
evidence, not observations of the production realm.

### Independent A42-01/02/03/04 correction recheck

`11c093cbd8fb73db7c77fb5d1417323520c55d87`, atop `47881ce3`, was consumed into
an exact disposable module copy. All four original counterexamples are resolved
in that correction. Their earlier failing observations remain above.

The independently modified current-owner reply containing both `ok:true` and
`error` now returns `Protocol { action: "current-writer advance", ... }`, with no
retained pair. The negated `writer is not fenced; a different error occurred`
reply now returns a contract failure naming the unexpected rejection, with no
retained pair. The duplicate known-field controls still reject.

For the late-identity probe, the watcher now observes the report at the new
private staging location rather than the retained path; it then changes the
actual selected scratch executable. The producer returns the final staged-subject
contract error, the retained passing file is absent, and the exclusive stage
directory is removed. This is an independent filesystem watcher rather than the
owner's internal after-report test callback. The original retained-path trigger
is no longer the appropriate prevalidation boundary because publication now
occurs only after the stage and selected subjects are validated. The existing
report-preservation test also passes: atomic hard-link publication cannot replace
a preexisting retained file.

The original inherited-pipe wrapper is rerun under an outer supervisor. Each
spawned CLI now receives its own process group, so the outer probe separately
captures that group for mandatory fallback cleanup if needed. Actual termination
returns before the three-second outer bound, and the sleep descendant is already
nonrunning before any fallback signal. The output readers finish and cleanup
returns the original output-drain timeout, rather than hanging during joins.
The ignored inner test is launched only by this bounded owner.

A first stronger check used `kill -0` as a liveness predicate and briefly reported
the descendant present after termination. Direct inspection on the subsequent
narrow probe identified Linux state `Z`: a terminated orphan waiting for system
reaping, not an executing descendant holding a pipe. The probe therefore checks
the actual process state before owner fallback rather than treating zombie
presence as continued execution. The producer reaps its directly owned child;
this review does not claim it can immediately reap arbitrary orphan grandchildren.
Descendants that deliberately detach into a different process group are now an
explicitly documented supervision assumption, and Linux/macOS are the declared
supported targets.

The same cached-library scratch compilation was used. These runs all exit 0:

```sh
.work/tmp/probe matrix_server::tests::review_ --nocapture --test-threads=1
.work/tmp/probe --exact matrix_server::tests::review_descendant_pipe_cleanup_is_bounded --nocapture
.work/tmp/probe matrix_server::tests --skip matrix_server::tests::review_ --nocapture
```

Result: five independent checks pass, the isolated inner helper is ignored in
ordinary selection, and all twelve owner tests pass, retaining the original
seven-test scope. No temporary tracked module declaration was added. Successful
`init` means only that the selected server accepted the inspected release's engine
requirement; the correction still does not attest a complete runtime descriptor
or nominate a release. No real PostgreSQL drill, production build, full CI or
performance gate was run, and this review changes no matrix-row status.

## Independent A42 request-boundary review

The request wrapper at `46e5293b584152914864e43243cfea3169e919a2` was read in
full with its README contract, the corrected producer, and the actual
`a2_server::pg::Config::parse` implementation. The main dispatch wiring at
`96afca76b308cdc7764d4846d1cdef93209c0c34` was then inspected: it requires explicit
`--file` and `--root`, delegates to this wrapper, prints only the actual report
path/BLAKE3 binding on success, and maps errors to failure. The integrated wrapper
and producer sources are unchanged from the exact reviewed commits.

No new defect was reproduced. Four original wrapper tests and three independent
boundary probes pass. The independent loader checks reject an escaped duplicate
`database_url` key, a caller-specified `adapter_executable`, nested unknown data,
each missing required field, and an extra trailing JSON record before server
dispatch. A valid request padded to exactly 65,536 bytes is accepted by the
loader; the same request at 65,537 bytes rejects with `request_file` error. Existing
wrong-schema, relative release/server path, uninspectable-release and raw-password
constructor tests also prove refusal before the selected fake server's marker
is written.

A complete wrapper invocation uses a self-contained synthetic server whose state
paths are confined to the test scratch directory; it needs no ambient fake-server
environment and opens no database connection. The returned report is compared
against actual file bytes: its driver digest equals this running probe process's
`current_exe` digest, its server digest equals the selected executable bytes, and
its release ID and manifest digest equal the inspected retained artifact. The
current-owner control reaches its own committed head position 1. This confirms
the wrapper delegates the running driver, rather than accepting a substitute
driver from the request. The probe process is a development test executable, not
a nominated production adapter or server.

The invocation was run with dummy ambient `PGHOST=remote.invalid`,
`PGDATABASE=do-not-use` and `PGPASSWORD=synthetic`. The actual spawned CLI child's
environment marker reports all three absent, consistent with the producer's
`env_clear` policy. The actual cached PostgreSQL URL parser accepts the supported
`postgresql://` scheme and bracketed IPv4 loopback spelling with parsed host
`127.0.0.1`, and percent-decoded user/database/application names. Constructor
checks reject localhost shorthand, `127.1`, an encoded host spelling, IPv6
loopback, several hosts, unsupported host/database/options query parameters, and
literal password syntax, including an empty password.

An encoded colon in `tester%3Asecret` is decoded as part of the username by the
actual parser; it does not create a hidden password field. An omitted database
name yields `None`, meaning PostgreSQL's user-named default rather than ambient
`PGDATABASE`. The dedicated database's disposability remains an explicit caller
promise; the constructor proves loopback scope, not that the database is safe
to discard. No network or real database was used to test these parser boundaries.

Exact cached-module commands from the review worktree:

```sh
bash .work/tmp/compile-probe.sh .work/tmp/probe.rs .work/tmp/probe
.work/tmp/probe matrix_server_cli::tests --nocapture
PGHOST=remote.invalid PGDATABASE=do-not-use PGPASSWORD=synthetic .work/tmp/probe matrix_server_cli::tests::review_ --nocapture --test-threads=1
.work/tmp/probe matrix_server::tests --skip matrix_server::tests::review_ --nocapture
```

The initial owner wrapper selection contained four passing tests; the independent
selection contained three passing tests. After integration wiring landed, the
twelve focused producer tests still passed against the unchanged corrected
module. Main-command dispatch was inspected, not executed through a newly built
full binary; no production build or full adapter test suite was run. The scratch
module declaration is untracked and no tracked wiring was edited by this review.

The result remains developmental evidence for a manually specified boundary.
Successful native `init` would show only acceptance of the inspected release's
engine requirement, not complete runtime-build attestation. This review does not
qualify any of the 50 matrix rows, establish Lean conformance, nominate a closing
release, or exercise PostgreSQL recovery, full CI or performance gates.
