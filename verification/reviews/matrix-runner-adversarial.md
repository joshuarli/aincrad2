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

Review status: in progress. Reproductions and final dispositions follow in the
next revision of this document; no evidence status or approval certificate is
changed by this review.
