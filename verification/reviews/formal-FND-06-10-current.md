# Current formal review: FND-06 through FND-10

This review concerns the current public `reference-v1` statements in
`verification/contracts/found.json` and their registered Lean statements and semantic
definitions. It makes no claim about native implementation conformance, recorder
execution, performance, or completion of a proof-integrity gate. No source,
registered theorem, premise, profile, or status was changed for this review.

The review follows the statement-freezing and independence requirements of D123
and the campaign's R9/R10. Source reasoning used the current owned contracts,
`Aincrad.Semantics.Profile`, and the definitions in `Instant`, `Identity`,
`Collections`, `Rng`, `SmallWidth`, their relevant integer bounds, `floorDiv`, and
`Outcome`. The existing review files, native implementations, and evidence reports
were not consulted. An initial overbroad register read displayed some historical
fields and unowned entries; these were excluded from the reasoning below.

## Review coverage

Every registered statement is in scope, including concrete witnesses. The complete
owned lists contain 26 statements for FND-06, 19 for FND-07, 24 for FND-08, 45 for
FND-09, and 18 for FND-10: 132 occurrences, 130 distinct declarations. The duplicated
declarations are shared stream-key aliasing and state-separation results. All 132
occurrences were elaborated with `pp.all` from the coordinator's frozen read-only
artifact, whose Lean source and primary registry match the reviewed source. All
independent probes then passed with `lake env lean` against the same artifact.
The only failed probe attempt lacked a decidability instance for a concrete queue
predicate; unfolding the predicate fixed that scratch-only proof. No semantic
definition or theorem statement changed.

The probes check the signed-horizon counterexample, both tick failure classes,
successful counter runs and pre-bumps, accepted/refused sequence operations,
predicate-based retention and its universal membership property, a nonempty
sorted queue satisfying `SeqBelow`, the wide-tag conversion alias, fresh-request
neighbor independence, and held-store independence. The exact counterexamples
are retained below. Neither a whole-tree build nor a native check was run by this
review lane. Subject certificates await the exact exported review subjects.

## FND-06: whole claim not approved

The minute-addition theorems are universal at the stated `u32` bounds and distinguish
an integrity failure from saturation. The day projections reconstruct the original
clock. The constructor and conversion theorems explicitly require the input field
widths; the accepting and refusing constructor regions are inhabited. For example,
`0/59999` is accepted and `0/60000` is a stored, noncanonical instant refused by the
constructor. `checkedAddMillis_contract` covers all `RawFits` inputs, including
literals, and its two branches partition the nonnegative clock axis.

`canonical_order_agrees` is correctly limited to canonical instants. The literal
alias witness retains the distinction between the derived field order and the
millisecond axis. The tick-instant contract and failure-class theorem distinguish
whole-minute overflow from the final fine-clock overflow; the examples at the end
of the clock inhabit both failure classes. Their canonical-anchor premise is
explicit and satisfiable, but does not itself establish arbitrary raw-anchor
coverage.

The public horizon clause includes stored literals but leaves signed division
unspecified by saying "whole ticks". `horizonTick` chooses `Int.fdiv` through
`floorDiv`; its universal arithmetic theorem is restricted to canonical anchors
and horizons. That restriction hides a meaningful boundary of the full clause:
anchor `5/60001`, horizon `6/0`, and tick length `100` are both `RawFits`, the
horizon does not lexicographically precede the anchor, but their millisecond
difference is `-1`. Floor division gives `-1`, so the model refuses with
`tickHorizonOverflow`; truncation toward zero gives `0`, which fits `u32`.
The registered literal example with difference `-5535` refuses under either
rounding rule and cannot distinguish them.

This is an ambiguity in the public signed-rounding contract and a missing full
raw-domain statement, not a demonstrated native defect. The full claim needs an
explicit signed-rounding rule and review of the retained boundary. Adding a
canonical-horizon premise would exclude inputs the current contract expressly
allows and is not an acceptable resolution. Existing negative examples for clock
totality, stored canonicality, order agreement, axis injectivity, and tick-minute
fit remain relevant.

## FND-07: scoped mathematical claim approved

`allocCounter_applied`, its failure equivalence, and
`allocCounter_never_issues_maximum` describe shape A exactly: issue `n`, advance to
`n+1`, fail past the maximum. `allocRun_issues_consecutive` and `idsFrom_nodup`
establish fresh consecutive allocations within a counter lifetime; exhaustion
does not return a smaller identity. The generic maximum and counter are `Int`,
so a runtime interpretation uses the explicit nonnegative representable domain
of its counter. This is justified by the contract's counter widths, rather than
by an invented restriction excluding a valid allocation.

The shape B equations issue the bumped value and the strictly-increasing theorem
compares two consecutive successful allocations. The maximum-issued theorem and
`scheduler_sequence_last_values` show that shape B really does issue the `u64`
maximum, followed by failure. The length allocator accepts `len <= maxValue`
without suppressing the maximum. Its no-reissue interpretation remains
conditional on the contract's explicit nonshrinking-slot assumption; this review
does not turn that assumption into a world-state invariant proof.

The validated-body cast theorem uses `1 <= len <= 64` and `0 <= i < len`, an
inhabited domain such as `len=1, i=0`. The cast is the identity there; the `256`
alias counterexample correctly rules out unrestricted injectivity. Generation
arithmetic is distinct from handler rejection, which the public statement
explicitly assigns elsewhere. The remaining boundary witnesses and both bump
kinds were reviewed; concrete witnesses are not presented as universal results.

## FND-08: registration does not prove the whole claim

Push at capacity returns the rejected value; successful push gives exact append
and the capacity bound. Conversion and decoding statements retain the whole
accepted input, and `tryFromVec_boundary` returns the complete refused list.
Insertion states exact prefix, suffix and inserted element. Removal identifies
the removed element and original remaining sequence, preserves relative order,
and closes the gap. These are universal statements over `List` and capacity,
not proofs confined to the concrete 0/48-capacity witnesses. Their success and
failure regions are inhabited by small ordinary lists.

The ordered-queue statements maintain strict lexicographic key order. Fresh-key
length and the actual recursive `qInsert` definition support insertion without
overwriting an old key. `SeqBelow` is explicit; the empty queue satisfies it,
and a queue with a prior sequence satisfies the scheduling writer premise.
The two writer statements preserve their respective queue invariants. These
results are conditional on the counter transition and restore boundary named
by the public assumptions; a mathematical `seq+1` does not independently prove
a checked machine-width increment. The decode-budget statements cover the
two named item limits and their admitting/refusing branches.

The retention registration proves only
`List.Sublist (retain keep l) l` and a nonincreasing length. Both conclusions
also hold for a weakened implementation returning `[]` for every input and
predicate, including `keep = true` on a nonempty list. Thus these conclusions
alone do not establish the selection needed for "never silently truncate".
The present semantic definition is the correct `List.filter keep`, and direct
universal reasoning gives membership exactly when the element was present and
the predicate accepts it. This supports the definition, but that selection
property is not a registered statement of this obligation. A scratch proof is
not a replacement for complete registered claim coverage.

The retained counterexample distinguishes prescribed removal from silent loss:
on `[1,2,3]` with `keep = true`, the real definition returns `[1,2,3]`, whereas
`[]` satisfies the registered retention conclusions. This does not allege that
the current definition drops elements. Full registration approval is withheld
until the no-silent-selection-loss property is included and reviewed without
narrowing the predicate or input domain. Destructor accounting and native packed
storage are not established by this list model.

## FND-09: whole claim not approved

The bit-level definitions explicitly construct SplitMix64, rotations 17/41,
PCG32 seeding/output, one-draw roll, and Lemire rejection. The registered
injectivity results range over all `UInt64` values, with the other coordinates
fixed as the public contract requires. On the finite type, injection implies
bijection; this does not imply joint tuple injectivity. The seed/tag collision
is retained. State separation concerns the entire generator `(state, inc)`,
not merely its state field or disjoint future output sequences.

Range acceptance is conditional on valid `lo < hi`; zero fuel is explicitly
inconclusive, and the recursive definition cannot produce an empty-range result
after that check. Accepted outputs satisfy the half-open bounds and consume
between one and the supplied fuel raw draws. Threshold premises such as a
positive span and `lo + span < 2^32` follow from the valid `UInt32` endpoints;
they do not remove a valid high endpoint. The width-six uniformity and rejection
results are finite instances, not universal width-32 uniformity or termination
proofs. Neither uniformity nor statistical independence is added to the claim.

`AppendOnly` requires prefix preservation and separate uniqueness of the `Nat`
names and values. Its positive extension and duplicate/renumber/delete negatives
are real. The fixed tables have distinct values and the declared fixed key
spaces are disjoint. However, the arbitrary table domain does not enforce the
`UInt64` width at the stream boundary. Appending `("wide-purpose", 2^64+1)`
to `worldTags` satisfies `AppendOnly`: the mathematical discriminant is fresh.
Conversion to `UInt64` makes it `1`, so with equal seed and the other coordinates
it aliases the existing `spawn` purpose's key. Giving each purpose its own
runtime discriminant is consequently not guaranteed over the modeled table
domain. The public assumptions name the runtime `u64` boundary; they do not
exclude such tables or add a width-admission premise to `AppendOnly`.

The whole claim therefore remains unapproved. A fixed-table witness, or a
separate unregistered admission result, cannot replace the current arbitrary
append-only-table claim. Retain this counterexample and resolve the domain
explicitly through a fresh review rather than silently adding a premise.

## FND-10: scoped mathematical claim approved

`openStream_eq_fresh` and `equal_keys_replay` concern any output-prefix length:
opening an equal derived key gives the same prefix from position zero.
`reply_independent_of_other_requests` identifies an individual supplied request
inside arbitrary surrounding lists. `replies_of_a_permutation` expresses
permutation of the corresponding replies, not equality of differently ordered
output lists. Equality of input requests in `replies_reproducible` is an
inhabited deterministic-input premise; the surrounding independence theorem
provides the substantive exclusion of unrelated requests.

The held-store results are separate. Lookup/set lemmas, per-key noninterference,
and count preservation give a key's pristine generator advanced by exactly its
own count. The `Counts` premise is inhabited by the empty store with zero counts
and preserved by each draw. Removing other keys preserves the held key's final
state. Repeated equal-key fresh opens replay; repeated held-key draws advance.
The concrete key-77 output inequality witnesses that distinction without
claiming that every pair of consecutive outputs differs.

The seed/tag alias and state-separation results were reviewed as shared
dependencies, not mistaken for joint tuple uniqueness. The public contract
explicitly assumes fresh opening at call sites and excludes recorder behavior
from the theorem claim. Under those named boundaries, the complete registered
mathematical claim is approved. Real-transition request selection and
recorder/instrumentation transparency remain outside this approval.

## Subject binding

The approved FND-07 and FND-10 verdicts are now bound in `FND-07.json` and
`FND-10.json` under reviewer `formal-foundation-state-current`. Their subjects
were copied exactly from the coordinator-supplied
`a2-verification-review-subjects/1` export; none of the subject digests were
reconstructed. The exported formal lists match all 19 and 18 declarations
respectively reviewed above, and the profile remains `reference-v1`.
The public semantic claims are unchanged; reviewer assignment is metadata.
Exact exported-subject equality was checked with `jaq`. No approval certificate
is issued here for FND-06, FND-08, or FND-09, and the FND-08 verdict remains about
the original reviewed registration pending a fresh review of any new statements.

The completed negative reviews are now bound by explicit `rejected` decisions
in `FND-06.json` and `FND-09.json`, under the same
`formal-foundation-state-current` reviewer. Their subject objects were copied
exactly from the coordinator's current export and compare equal to the earlier
exported subjects; all 26 and 45 formal declarations respectively still match
the original review. These decisions retain the signed raw-horizon rounding
and runtime tag-width findings above. They are completed rejections, not
unperformed reviews or approvals, and the validator should continue to fail
these whole claims. The new FND-08 registration is outside these rejection
records and receives its own separate fresh review.
