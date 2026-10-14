# Closing trace event representation review

Scope: `695b0607`, independently staged over `99b58621`. Approve this bounded
producer representation fix; no P1/P2 finding remains in this slice. The
mutation staging identity investigation is complete as a separate diagnostic;
its result does not qualify this event report fix. Actual mutant reruns are
outside this approval.

## The empty collection has a complete, nonempty representation

`trace::first_difference` now renders each side's complete event collection as
`Json::Arr` through the existing compact wire encoder (`trace.rs:221`). An empty
collection becomes `[]`, rather than the empty string produced by joining zero
elements. A nonempty collection retains every event in order inside array
brackets. This matches the event array already used in actual wire records
(`wire2.rs:250`). The element encoder and admitted wire grammar are unchanged.

Both sides receive the same enclosing-array operation. Equality, event order,
first-differing-field priority, fail status and stop-at-first-divergence behavior
remain unchanged. A model with no events versus production with an event still
produces `Status::Fail` and detector `divergence:events`. It now supplies a complete
empty-side value instead of an inadmissibly blank report field.

## Strict admission and the surrounding contracts are unchanged

The mutation consumer still rejects empty model/production strings, incomplete
fields, wrong case census, changed registered input/random bindings, wrong mode,
inconsistent completion and inconsistent case/aggregate statuses
(`mutation.rs:1647`). No empty-string exception or fallback was added. The new
regression generates a real synthetic-counter report, clears only the model's
events, and submits the generated fail report to that strict consumer; it is
not a hand-authored passing receipt.

The conformance schema remains `/2`, and `Divergence.model` and `.production`
remain string fields. Their event-field content changes from comma-separated
fragments to one complete JSON array. Existing consumers display, serialize or
check completeness of these strings; none found in the reviewed call graph
parses a comma-fragment convention. Shrinking still compares call/field/step,
and serializes both values as strings. The wire protocol, Native/Lean behavior,
registered generators and named failure policy are not changed.

Previously retained report bytes and their digests do not become current evidence
through this correction. Affected detector reports must be regenerated; no old
report migration or admission relaxation is provided. This is a report-value
representation change, not a claim of new native or model conformance.

## Verification and limits

The reviewer ran the new
`mutation::tests::conform_empty_event_divergence_is_a_complete_detector_record`
test and all ten `mutation::tests::conform_` tests; they pass. The artifact was
the writer's current normal test binary under the primary repository's
`.work/tmp/mutation-loop-target-build`, with the author's clean worktree at
`695b0607`. This is focused artifact reuse, not an independent rebuild or
compiled-source attestation. An initially located worktree-local artifact was
older and lacked the regression; its passing older controls are not credited
to this fix.

`git diff --check` passes for this review. No Cargo build, CLI run, Native/Lean
gate, full suite, PostgreSQL operation, performance measurement or actual
released-projectile, repeated-eye or duplicate-boss-surge-or-reward mutant
pipeline was invoked by the reviewer. All three encountered the empty-event
admission defect and require actual V5 reruns. Those reruns alone cannot close
mutation qualification: the known clean parent-width counterexample remains
a separate qualification blocker.
