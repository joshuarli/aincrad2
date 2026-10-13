# R6 missing semantic mutants handoff

The runnable pairs in this lane are `dead-actor-new-action` and
`refusal-message-leak`. The first uses the world trace driver's `result`
divergence for a dead actor's voluntary Wait and an otherwise identical living
actor control. Its source patch removes the alive check from
`World::apply_turn`; `World::start_action` has no second alive check, so the
mutant can install an activity and schedule its wake. The second uses the
`paired-view-differs` information run: `refusal-with-another-purse` is the
hidden-state case and `refusal-with-own-purse` is the positive control in the
same full report. Its patch changes the actual `Propose` refusal result based
on the recipient's hidden wallet.

Three requirements remain unqualified because the current mutation runner
cannot execute their owning operation through a registered semantic detector:

- `repeated-extraction` is owned by `a2_sim::World::settle_boss_attempt` in
  `crates/sim/src/boss.rs`. The world trace driver's schema and action alphabet
  do not represent boss carryover or loot settlement; the battle driver does
  not call the world-side extraction path. `injury-identity-reuse` only tests
  allocation of battle injury IDs and is not an extraction mutation.
- `wrong-recipient` is owned by principal, actor, and generation filtering in
  the public `a2_server::Store::{receipt,events_since}` API and publication.
  Existing server drills exercise real receipts, but the current R6 mutation
  commands do not drive that API or its recipient-filtering detector. The old
  paired `proposal-to-another` case checks a social inbox view and does not
  exercise receipt recipient filtering.
- `stale-attestation-reuse` has no native production API to mutate. Release
  loading exposes release IDs and manifest digests, while the attestation
  operation exists only in the verification adapter's release model. The old
  `stale-manifest-attestation-accepted` patch is a harness mutation and does
  not demonstrate reuse of an attestation for a stale verification dossier.

R7 describes the dossier as an evidence manifest, not an authenticated
attestation. Stale-attestation reuse therefore belongs to a future
verification-model boundary, not a native engine semantic mutation. Registered
execution paths for boss settlement and server recipient filtering are also
needed before those operations can be represented as engine semantic mutants.
