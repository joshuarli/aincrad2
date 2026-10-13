# WLD-01 fresh review

Verdict: corrected location slice accepted; full obligation unsupported. See [scope and verification](world-fresh-SUMMARY.md).

`init_valid` says `s.init = some w → Valid w`; `init_exact` says the same premise implies `w = s.build`; `init_rejects` rejects a build outside `Valid`. Acceptance is explicitly the independently decidable conjunction `ValidB`, connected to `Valid` by `valid_iff`, not the next step's validity. The seven predicates cover items, equipment, accounting, holder limits, groups, commitments and episodes; locations now belong to episodes and therefore initialization.

The independent two-person/one-item/one-band setup satisfies acceptance and `Valid`. Changing its start to the exact location bound, or changing the number of locations to zero, rejects it. Changing a player place or band address to the bound produces the corresponding named validator failure. These tests are nonvacuous and expose the omitted-location weakening. The correction does not weaken another hypothesis.

The complete campaign contract also names body, queue, source, observation and session invariants. These are absent here. `Rules` and counts are supplied mathematical data, not proofs of accepted production content or machine-width representability; empty populations can make location requirements vacuous. The theorem does not prove every accepted production setup is accepted by `Spec.init`, or that every production initial invariant is modeled. Keep the full claim unsupported.
