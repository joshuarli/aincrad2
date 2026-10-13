# Workflow evidence dispatch adversarial review

Subject: `a7bdfe496f5c392aab4782d39f75fc992626d3eb`, consumed unchanged as
`2df3a08a` on `lean-review-workflow`. This is an independent review record, not
an approval certificate or new mutation-detection evidence.

The review covers `workflow.rs`, `workflow_cli.rs`, evidence-class serialization,
the workflow README, and the Foundation/Battle exhaustive runners and downstream
report semantics. It applies the campaign's P6/P8 and R2/R6/R7/X2 requirements.
The existing nonpassing full profile, absent 50-pair execution report, and open
public coverage are not new findings.

## Admission findings under reproduction

1. The Foundation admission predicate checks 795 unique commands supplied by its
   own runner and one aggregate case count. It does not independently bind the
   finite domain's exact command identities or each shard's nonempty case count.
2. Battle bounded-exhaustive completion depends on generated file lengths and the
   number of loaded cases printed by conformance. The conformance count includes
   unsupported and incomplete cases; it is not a completed-case count.

Narrow actual-source admission probes are being prepared. No production build,
full/exhaustive execution, PostgreSQL drill, or mutation campaign was run for
this review. Synthetic admission probes cannot establish fresh mutation claims.
