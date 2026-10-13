# TIM-04 independent formal review

Reviewer: `formal-time-current`. Decision: approved for the complete current
claim within its stated Wake-only scheduler slice.

A processed Wake with a mismatched generation preserves the episode, queued
decisions, pending request and wake generation. Its transition still removes
the queued entry and sets the clock to the due time. This supports suppression
of the superseded effect without claiming the whole transition is a no-op.

The registered stale-Wake theorem was applied to an inhabited two-person
witness at time 10 with a stale Wake due at 11 and an existing episode. The
episode and pending request were retained while the queue emptied and time
became 11. The registered positive-wait theorem also has an inhabited witness
with minimum 1 and requested duration 1. A weakened handler omitting the
generation check incorrectly clears the stale witness's episode. The focused
Lean probes passed.

This approval establishes model scope only. Party/encounter renewal writers,
finite-width generation exhaustion, unmodeled tagged event resolvers, native
conformance and profile/release qualification remain outside the approval.

The [complete independent review](formal-time-current.md) records the elaborated
types, semantic definitions, witnesses, controls and all eight candidate
verdicts. The [current certificate](TIM-04.json) binds this approval to the exact
exported current subject.
