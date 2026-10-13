# Review subject export adversarial review

Reviewed implementation `6690ba84` on frozen register baseline `2ddd85ad`.
The candidate was cherry-picked unchanged as `5382e122`. Scope is
`checks::review_subjects`, its report types, two new focused tests, and the
export documentation. No contract, registry, certificate, profile, proof,
production source, dependency, or CLI dispatch was changed by this review.

## Finding: the current complete export is blocked by REL-02

The frozen registers contain 88 contracts and 55 contracts declaring a
`model-proof` or `instance-proof` pass. REL-02 declares `instance-proof: pass`
and names `Aincrad.Content.Battle.bridgeBossFault_none`, but the strict
`verification/contracts/registry` does not register that theorem. The theorem
exists in `Aincrad/Content/Battle.lean`; existence alone does not supply the
reviewed registry fingerprint required by the validator.

`review_subjects` therefore reaches `review_subject` for REL-02 and returns
`REL-02 names unregistered theorem Aincrad.Content.Battle.bridgeBossFault_none`.
No report is returned. This conclusion follows the actual source path and
current register bytes; it is not a newly executed adapter result. A passing
proof gate over its registered declarations cannot resolve an unregistered
contract reference.

All other contract formal names are registered. Nineteen contracts that do
not declare a formal pass have nonempty formal arrays, and their names are
registered. Thus a valid noncandidate contract does not currently explain the
failure. The implementation intentionally validates formal bindings for every
contract before selecting records, so an unregistered noncandidate reference
would also refuse the whole export. That is consistent with the documented
fail-closed register contract; changing selection to omit such errors would
weaken it.

The parent contract/registry owner must resolve the REL-02 claim and its
reviewed binding. This review does not approve a fingerprint refresh, remove
a theorem from the claim, narrow the claim, or permit a partial report.

## Implementation conclusions

The exporter uses the exact `review_subject` function used by strict
certificate validation, the same strict theorem-registry loader, the same
profile-tree digest, and `load_contracts`. It does not duplicate the claim
digest algorithm. Every selected record contains the complete existing
`ReviewSubject`, the contract ID, and the nullable reviewer declaration.
Records are sorted by contract ID; both formal evidence classes are selected,
and a contract with both passes produces one record.

Malformed and duplicate JSON, duplicate IDs and evidence classes, empty
identity fields, unknown semantic profiles, missing or extraneous status
keys, empty contract files, domain/filename mismatches, absent input paths,
duplicate formal names, missing formal bindings, and a formal pass with no
formal statements all have refusing source paths. Directory-entry errors
are propagated instead of silently losing a record. Error results discard
the accumulated vector.

The function performs reads and hashes only. The report has no decision or
approval field, contains no certificate, and does not read review documents
or certificates. A nullable, pending, empty, or named reviewer declaration
is an exported fact rather than evidence of reviewer identity or approval.
The documentation correctly leaves proof execution, fresh kernel replay,
registry policy, independent review, and authentication outside this API.
An exported formal-pass candidate is not a passing full-profile claim.

## Filesystem and freshness bounds

Contract JSON leaves are checked with `symlink_metadata` and reject symlinks
and nonregular files. The shared profile-tree digest rejects symlinks and
special files in that tree, including its root. The registry loader reads
its path normally, so a registry symlink is followed. Ancestor components of
the supplied repository root remain trusted. The metadata checks and later
reads are separate operations.

This is appropriate for a trusted, frozen input tree whose paths and bytes
remain stable throughout the operation. It is not an atomic snapshot, an
adversarial path-confinement boundary, or a guarantee that all observed bytes
coexisted at one instant. The export documentation should state this stable
input assumption explicitly; the shared digest's local comment already
states that parents are trusted and stable. No openat-style redesign is
required for that bounded contract.

"Current" identifies the contract, profile tree, and registry bytes observed
by these reads. It does not prove that recorded registry fingerprints match
current source or current elaborated theorem closures. That requires the
separate source/proof gate and its freshness assumptions. Likewise, subject
equality establishes equality of the included identity inputs, not issuer
authenticity, proof of the Rust implementation, or independent approval of
an entire claim from review of one slice. Status, owner, priority, reviewer,
and history deliberately remain outside the shared claim digest.

## Verification and remaining integration

Read `AGENTS.md`, VISION, ROADMAP, the campaign's frozen-statement rule and
R10 register/gate contract, D123, the verification register schemas, the
validator and strict loaders, the profile digest, and the new tests and doc.
Applied the API, effects, single-source, OS-boundary, and error-model skills
within this export's scope.

A read-only `jaq` census found 88 contracts, 55 formal-pass candidates, 19
noncandidate contracts with formal references, and no formal-pass candidate
with an empty formal array. Comparing all formal names against the actual
three-column registry found exactly the missing REL-02 name above. The two
new tests cover sorting, model/instance selection, certificate subject
parity, input changes, nullable reviewer serialization, preserved review
files, and representative refusing inputs. Their synthetic registry does
not cover the real REL-02 mismatch.

No fresh Cargo test execution, Lean proof gate, Native qualification,
workspace-wide build, or full profile run was performed by this review.
The candidate's focused test artifact was inspected for the two new test
identities, and its originating `checks.rs` was compared unchanged with this
review tree; artifact inspection is not a new passing test run.

CLI `contracts subjects` dispatch and optional report writing are explicitly
planned, absent from this candidate, and owned by parent integration after
the matrix owner merge. Before calling the feature complete, run the two
export tests by name and a focused CLI control that checks the exact schema,
sorted complete subjects, stdout/report behavior, and nonzero exit without
a partial report for an invalid register. Re-run the actual frozen-root
export once the contract owner resolves REL-02. These checks require no
whole Native qualification or broad simulation run.
