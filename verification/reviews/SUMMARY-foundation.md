# Foundation review summary

Fresh X12 re-review, 2026-10-13, limited to corrected FND-02, 04, 06, 07, 08, 09 and 10. Independent verdicts were formed before reading the previous review files. Inputs were the campaign's X12/R1 foundation/R9 requirements, plain-language contracts, elaborated theorem statements, and their semantic definitions. No implementation, adapter, corpus or manifest influenced the verdicts.

| Contract | Current verdict | Remaining qualification |
|---|---|---|
| FND-01 | Previous says-the-contract; not re-reviewed | Previous wording finding remains outside this pass |
| FND-02 | says-the-contract at model level | Wrapper/runtime evidence not reviewed |
| FND-03 | Previous says-the-contract; not re-reviewed | Outside this pass |
| FND-04 | says-the-contract for observable behavior | Signed primitive-read prose is incorrect |
| FND-05 | Previous says-the-contract; not re-reviewed | Previous findings remain outside this pass |
| FND-06 | Scoped theorems say the contract; full raw horizon obligation partial | Negative sub-tick rounding is unspecified and unpinned |
| FND-07 | says-the-contract under lifetime/profile assumptions | Slots, restore and actual stale-event handlers remain external |
| FND-08 | says-the-contract for specified capacity/order behavior | Retain-selection theorem, restore and broader API coverage remain incomplete |
| FND-09 | says-the-contract under runtime-width assumptions | Arbitrary tag extensions lack a width-to-runtime link; full-width uniformity unproved |
| FND-10 | says-the-contract for supplied fresh-open requests | Actual request selection and recorder transparency unproved |

Priority findings:

1. Medium, FND-06: RawFits anchor (0,60001) and horizon (1,0) pass the lexicographic order guard but have fine difference -1ms. At 100ms/tick the current floor definition refuses tickHorizonOverflow, while truncation produces an accepted zero. The canonical theorem excludes this case and the four literal instances do not distinguish the rules. Specify signed rounding or keep arbitrary raw-literal horizon qualification partial. This is no counterexample to the canonical theorem and no production defect is asserted.
2. Medium, retained FND-08 weakness: retain_sublist accepts an always-empty retain. The inspected List.filter definition fixes selection, but the theorem states only order and no growth. Restore freshness, real queue removals and broad container API qualification remain outside the model.
3. Low, FND-09: AppendOnly uses Nat tags without a representability predicate. A fresh natural discriminant 2^64+1 aliases tag 1 after UInt64 conversion. The fixed tables and the declared runtime-width assumption exclude it; arbitrary extensions are not proved to satisfy that assumption. rotr32's reachable shift-by-32 expression also needs stronger primitive correspondence wording than “amounts below the width.”
4. Low, FND-04: Signed negatives are not uniformly rejected by primitive i16 reading; -1 is accepted and -1001 fits i16 before the semantic bound rejects it.
5. Retained cross-domain limits: fresh allocation assumes no slot shrink/reset and enabled overflow checks; actual stale-event handling is TIM-04. Fresh request reproducibility fixes a supplied list, not a transition's choice of it. Recorder transparency remains an assumption, with unresolved register wording about whether its trace run was executed.

Corrected previous findings: negative Permille acceptance; read/bump versus bump/use maximum behavior and u64 scheduler witness; remove-order specification; explicit SeqBelow plus normal/reinsert queue writers; duplicate-discriminant/name rejection; independent fresh-open alias replay; removal of the constructed trace theorem; shared-generator negative; horizon guard classes and tick failure classes. Revised execution-evidence descriptions were read as claims, not independently certified.

Verification: Lean 4.34.1 elaborated all 162 registered theorem references for the seven IDs against existing foundation artifacts. Twelve independent scratch examples compiled, including the raw-horizon, Signed and oversized-tag boundary witnesses. Reviewed local semantic source files were compared with the artifact worktree's sources and matched. These cached checks validate the examined statements and concrete examples; they are not a fresh assurance build, axiom/closure audit, implementation conformance run, mutation rerun, corpus qualification, performance measurement or complete campaign gate. No suites or formatters ran.
