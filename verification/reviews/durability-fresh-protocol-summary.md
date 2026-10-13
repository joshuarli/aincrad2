# Durability fresh-review summary

Reviewer `RV-protocol-fresh-20261013` independently reviewed
`984f2d77cd07aa6ca39dddf083f56fa33d04b0c8`; findings and retained kernel challenges are in
[the detailed review](durability-fresh-protocol-20261013.md). Rust, storage schemas, drivers,
drills, corpus, generators and prior reviews were not inspected.

TIM-13 proves the abstract matching epoch/head and contiguous-journal transition under
serialized storage assumptions. TIM-14 remains a per-record applied-token proof, with no
atomic keyed-store/effect relation. TIM-15 proves list selection and cursor preservation,
with no recovery/identity invariant. INF-11 proves independent grant comparisons, with
no connection to historical-output origin or current observation projection. Preserve
full TIM-14/15/INF-11 inconclusive statuses and state these exact scopes.

Fresh witnesses show unchanged request records after two commits, reachable duplicate
outbox identities, publishable ahead-of-head entries in unconstrained states, and
unconstrained acknowledged storage candidates. The latter two show missing invariants,
not actual production counterexamples. Historical reads after revocation remain allowed
by the explicit policy; actor/generation authorization for current state is a separate
obligation.

The existing wrong-recipient witness is cursor-ineligible and still passes if principal
filtering is removed; replace its register mapping with the retained eligible-output
negative and matching-principal positive control.

Targeted Lean build, nine challenge/control elaborations and fresh kernel replay passed;
axioms are absent or only `propext`. No Rust build, server/storage drill, corpus/suite run
or full verification gate was run. No register, fingerprint or accepted model was edited.
