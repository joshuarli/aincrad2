# TIM-07 independent formal review

Reviewer: `formal-time-current`. Decision: rejected for the complete current
claim.

The conditional queued-decision guard and positive-wait lemmas do not establish
whole-run progress. The positive minimum is not a scheduler validity invariant;
zero minimum/maximum/cap permits repeated nonzero requested waits at one instant
without incrementing the queued-decision guard.

The [complete independent review](formal-time-current.md) records the elaborated
types, definitions, inhabited witnesses and retained limitations/counterexamples.
The [current rejection certificate](TIM-07.json) binds this completed negative
review to the exact exported subject. This establishes no native conformance or
profile/release qualification.
