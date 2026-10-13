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
above all exit 0. Foundation corrections remain pending independent recheck.
