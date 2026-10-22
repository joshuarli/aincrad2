# Verification source review

Historical scoped review. Current qualification and development priorities are in
[verification status](VERIFICATION-STATUS.md); the results below remain tied to their
recorded subjects.

Scope: campaign changes since `9427d2f6`, including their production hooks and safety fixes. Checks run: fresh-clone `make verification-check` passed; focused negative, retention, ownership and phase-fence controls passed; frozen native `make ci` failed. Not covered: unrelated upstream presentation changes, universal implementation refinement, publisher authentication or final executable qualification.

## Summary

The verification workspace remains separate from production and keeps missing evidence nonpassing. Independent review closed raw-replay proof admission, altered-copy rebinding, recycled group authority, lost-wait ownership, discarded cleanup errors and post-failure execution. Those source approvals do not establish complete model coverage or qualify a release. Frozen executable, recovery and resource checks remain separate closing obligations.

The later closing fixes through `16782369` have independent scoped reviews:
[executing-image hashing](../verification/reviews/executing-image-hash-review.md),
[drill reporting](../verification/reviews/closing-drill-report-review.md),
[workflow prerequisites](../verification/reviews/closing-workflow-runtime-review.md)
and [mutation build inputs](../verification/reviews/mutation-embedded-inputs-review.md).
These cover the observed deleted-path hashing, obsolete diagnostic scope,
discarded failure transcript and incomplete test fixture, without weakening
admission. Actual V3 smoke, drills and normal focused tests remain separate
from these source approvals.

[Recipe and information report review](../verification/reviews/closing-recipe-info-review.md)
also approves the corrections through `04af5de6`: the recipe expectations now
match the unchanged ordered decoder refusals, and the producer supplies its
required report fields without weakening admission. Its legacy malformed/empty
scenario-register limitation remains outside that approval. The
[mutation clone subject note](../verification/reviews/mutation-clone-build-subject.md)
keeps the reduced-workspace detector identity distinct from normal Native
identity; successful named detection is not Native qualification.

[Event divergence review](../verification/reviews/closing-trace-events-review.md)
approves the correction integrated at `9364c9d9`. Event detail strings now
contain complete JSON arrays, including `[]`, rather than comma fragments;
the report schema and strict admission checks are unchanged. The generated
regression and ten conformance controls passed independently. Actual affected
mutant reports must still be regenerated, and clean-prerequisite failures
remain nonpassing.

## Findings

No confirmed P1 or P2 finding remains in the reviewed campaign source. Unmet coverage and qualification obligations remain explicit in [the verification report](../verification/REPORT.md); they are not promoted to passing results by this review.

## Strengths to keep

- Separate proof, conformance, exhaustive, mutation and recovery evidence classes; require every nominated obligation.
- Couple fresh proof rebuilding, statement/axiom auditing and kernel replay to the same retained inputs.
- Reserve group identity independently of the actual member, transfer pending ownership before errors, and keep cleanup failure terminal through shutdown.
- Treat retained reports as unsigned local evidence, not authenticated attestations or universal Rust proofs.
