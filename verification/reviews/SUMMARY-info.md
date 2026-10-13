# Information domain re-review summary (X12 lane rr-info)

Second review of the information statements after the owning lane's correction (`1e8e91e6`). Read from the plain contracts, the elaborated statements (`lake env lean` on scratch files importing `Aincrad`), the Lean sources, `surfaces.json`, the generator and the Rust types. No Lean, register, adapter or crate file was changed. Scratch proofs and mutants live in `.work/tmp/rr-info` (not committed).

| Contract | Old verdict | New verdict | Remaining findings |
|---|---|---|---|
| INF-01 | weaker-than-the-contract | honest-not-applicable (model proof); checker-run evidence confirmed | 5 (2 medium) |
| INF-02 | circular | says-the-contract | 6 (3 medium) |
| INF-03 | vacuous | claim-overstated (model proof honestly `not-applicable`; evidence/status overstated) | 4 (3 medium) |
| INF-04 | circular | weaker-than-the-contract | 4 (3 medium) |
| INF-13 | weaker-than-the-contract | weaker-than-the-contract | 6 (1 high, 3 medium) |

Checks run: `info-table check` passes; an independent python regeneration of all 1775 rows matches Table.lean with 0 mismatches and the class/precision counts match a `jaq` group-by; `info-coverage` passes (274 types, 0 gaps) and fails with two gaps after a field and a variant are added in a scratch copy; scratch proof `LowEquivalent <-> observe equal` (the statement is the exact kernel); scratch mutants `shapeLeak`, `relLeak`, `countAtPresence` are refuted, `applyClaimLeaky` is not.

## Three most serious remaining concerns

1. **INF-13: a claim step that reads the truth passes every registered theorem.** `truth_changes_leave_claims` covers only truth events. `applyClaimLeaky` (a telling that corrects the hearer's incident from the true doer) satisfies it and `told_is_held_as_a_claim`, yet two worlds differing only in the true doer give different held incidents (`leaky_reveals_truth`). The independence of `told`/`presumes` from truth, which is the contract's point, is not stated; the correct statement is one line and true of the real step. Impressions and the presumed ring are stand-ins (production has authored impression clauses, a presumed limit and two-sided writes).
2. **Policy trust sits in `authorizes` and in 39 leak-flagged fields.** INF-02 is the exact kernel of the projector, so it cannot detect a wrong policy; the policy is checked only by 14 nominated cases and a 256-case small state over 1775 fields. The 39 non-privileged fields marked LEAK-CANDIDATE are classed authorized and so are "shown by policy" in the model (R9 forbids classing a visible leak as authorized). Row order is not modeled (`ordering` is inert and `none` on collection fields), so F06/F13 order and density leaks are outside "rows included".
3. **INF-03 is carried by 3 of 30 content reads, with a recorded violation, and the register's evidence list overstates it.** The model-proof is correctly dropped, but `evidence` lists `checker-run` with no checker (status `not-applicable`), `conformance` is `pass` although one of its cases is an `observed-divergence` (untaught recipes, F04), and 27 reads have no paired case. INF-04 has the matching weakness: truth-independence is a frame property because the model has no belief update and omits the `items[..].author` source read.
