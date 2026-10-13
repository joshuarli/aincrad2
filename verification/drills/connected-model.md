# Connected protocol scope

The original `Protocol` module is retained as the first isolated model slices. Its
per-request token theorem does not connect requests to commits, and its original
wrong-recipient control is cursor-ineligible. Neither is completion evidence for
the connected protocol or credited as recipient-filter mutation detection.

`Connected` models two realms, two principals, two actors and two request names.
Positions, generations, canonical payload identities, normalized orders and trace
lengths are unbounded naturals. A keyed request store admits `received`, allocates
an `accepted` order, then installs one terminal result. Applying a request appends
its identity to the causal ledger. The validated batch fold installs request and
grant changes together with the journal and publication origins; no invariant is
assumed as a transition input. Ingress and takeover have their own transitions.

Recipients are derived from the scoped request or active projection grant, and
ordinals are generated from the batch emission indices. Outbox history is derived
from committed journal origins. Trace induction proves contiguous validated
history, unique event identities, source bindings, and at most one application per
key in that committed history. The causal effect ledger is proved equal to the
journal's applied-request projection. A terminal receipt retry returns its original
record even after revocation; a changed payload conflicts. Historical publications
remain readable by their principal, while current projection resolution checks the
currently active principal, actor and generation.

Recovery checks the subject identities, the abstract checkpoint-integrity result,
checkpoint effect prefix, contiguous suffix positions, suffix emission identity
and reconstructed effect ledger. Receipts and outbox are retained transactionally;
they are not presented as production checkpoint fields. Recovery preserves their
identities, application count and commit origins. The model's records are semantic
commit history, not a claim about fields serialized in the Rust journal.

`AtomicStorage` explicitly assumes serialized atomic installation and durable
storage: acknowledged installs the whole candidate, rollback retains the old state,
and an unknown response permits either. Preservation is proved for both outcomes
when the old state and the validated candidate are reachable. PostgreSQL, WAL,
hardware, hash correctness, byte decoding, full GameSession state and gameplay
resolver behavior are not proved. An application here denotes one causal effect;
it does not prove a currency transfer or a particular Wait resolver correct.

Focused checks passed: the seven connected Lean modules build, the 71-theorem
`connected.registry` audit reports zero extra axioms, and `leanchecker --fresh`
replays the connected control closure. The three `Connected*.lean` fixtures in this
directory fail because their closed propositions are false. They remove recipient
filtering, reuse ordinals, and repeat application identity. Positive controls use
eligible committed outputs, successful application, and valid recovery; batch
failure, changed payload, wrong scope, stale authority and corrupt recovery controls
are also kernel checked. Fresh independent statement review remains owed.

The coordinator reports that the separate actual server drill runner passed its
13 cases at engine source `984f2d77`, including applied Wait retry and two future
controls. That is execution evidence for those identified executable bytes; it is
not Lean/Rust conformance or evidence for the eventual closing subject. This lane
does not relabel the nominated library reads as actual server execution.
