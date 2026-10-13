# WLD-08 fresh review

Verdict: fail for the full model contract; retain both actual-operation counterexamples. See [scope and verification](world-fresh-SUMMARY.md).

`Status.settle` absorbs terminal statuses; `settle_once` and `receipts_le_one` correctly prove a scalar law for arbitrary attempt sequences. `Phase.step` distinguishes acceptance/refusal/expiry/closure and makes terminal phases absorbing. These are satisfiable, but neither law constrains every table mutation.

The independent `proposed` fixture satisfies `Valid`; it adds one pending `Duty.other` obligation to an otherwise ordinary populated world. `settleObligation 1 0 .met` succeeds and closes that proposed commitment. `Phase.proposed.step .closed` is false. Thus `settleObligation_ok` preserving `CommitmentsOk` does not establish allowed phase transitions.

The independent `metProposal` fixture also satisfies `Valid`, with a met duty while still proposed. `endProposal 1 .refused` succeeds and writes void over met. This directly contradicts preservation of the first terminal outcome, even though its phase edge is allowed. As a positive contrast, `settleObligation` on the already-closed/met fixture is the identity.

No receipt identity/history lives in `World`; `receipts` counts a scalar simulation, not emitted chronicle entries. Membership-only projections and unproved caller reachability do not discharge an unrestricted obligation about the exported model helpers. These are model counterexamples; production reachability and approved gameplay policy were not read or changed. Keep the failing public contract visible and the truthful helper-effect statements separate.
