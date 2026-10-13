# INF-03 fresh statement review

Reviewed independently at `8e06a938` on 2026-10-13. Inputs were the campaign's public contract, `contracts/info.json`, and the relevant Lean definitions and statements. No production code, corpus, generator or earlier review was consulted before findings were established. INF-11 is excluded.

Verdict: the original universal public statement is retained correctly; the obligation remains inconclusive. It has no registered formal claim. Do not turn a permitted-static-knowledge example or a helper candidate change into universal decision noninterference.

`DecisionInputs` states the intended interface. `decision_of_inputs_unmoved` proves congruence for a decision already supplied as a function of exactly that interface. Its hypotheses are satisfiable, and `decision_can_depend_on_authorized_datum` rules out a constant-interface interpretation. It cannot establish that actual decisions, content reads, helpers, caches or globals obey the interface. Supplying a function over permitted inputs assumes that restriction by construction.

The register itself retains 27 unmapped content reads out of 30. The loaded-pack example changes controller memory before its later Turn comparison; this is not a same-view/same-memory hidden-content pair. The real-pack example has equal full Turns despite a helper change; this cannot establish the universal claim either. These are register assertions, not independently verified implementation evidence in this statement-only review.

The cheapest weakening is a decision receiving an additional hidden integer and returning it. Equal intended input records no longer imply equal results. The existing interface theorem cannot express that additional read, which is precisely why it is not accepted as a proof of INF-03.

No closure refresh or formal-evidence promotion for INF-03 is approved.
