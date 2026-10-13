# World review corrections

The first independent reviews in `reviews/WLD-*.md` found a missing location invariant,
an incomplete transfer footprint, and commitments and membership claims larger than
the actual state and operation alphabet. The public obligations remain unchanged;
the register no longer reports a complete model proof for a reviewed partial slice.

The location defect is a MODEL correction. `LocationsOk` requires every indexed player
position and band address to be below `nLocations`; `EpisodesOk`, hence `Valid` and
`ValidB`, include it. `Spec.init` now rejects a nonexistent start instead of accepting
it. The same invariant survives every existing effect through the existing preservation
proofs. This matches the explicit player-body check in `World::validate_invariants`
and the address check in `World::validate_groups`. The regression was first run against
`Spec.init` and failed by kernel reduction before this change. Location failures now
use the driver's player-body and group-bounds classes. No production behavior changed.

`transfer_frame` retains its original equalities and additionally proves `TransferFrame`,
which names every field outside the four holder balances. This includes time, rules,
population counts, locations, membership, commitments and wake generations. Its
statement is strengthened; the old theorem could not supply the time equality used by
the regression. `transfer_trace_frame` composes this footprint over arbitrary successful
finite transfer traces. A deliberate time increment after a correct transfer still
satisfies `ValidB` but fails the strengthened frame. The model transfer implementation
is unchanged.

The two commitment examples are **observed reference boundaries**, not corrected engine
policy. `social.rs::terminal_obligation` checks only the duty status and sets `Closed`
whenever every duty is terminal, without an `Open` guard. `social.rs::reply` on refusal
sets every duty to `Void` directly, without consulting `terminal_obligation`. The Lean
operations have those same behaviors. `Phase.step` describes the intended negotiation
graph in `docs/knowledge-and-social.md`; it does not describe all raw helper writes.
`settle_phase_effect` and `endProposal_effect` now connect the exported operations to
their actual phase/status writes. The kernel-checked proposed-to-closed and met-to-void
examples remain in `ReviewRegressions`; WLD-08 is failing. Establishing reachability
from every accepted proposal constructor and proving all terminal writes are absorbing
remain concrete open requirements. Changing the engine to reject these raw states
would change policy outside the authorized safety fixes.

WLD-09 remains unsupported for authority and consent. `joinBand` receives no proposer,
recipient agreement, answer, offer or power credential. Its successful admission
witness proves capacity and membership coherence only. The public `Effect.join` still
has no agreement premise. Real `World::reply` validates membership and calls the
acceptance machinery, but that proposal/answer surface is absent from the world driver.
No claim that a successful primitive join constitutes consent is retained.

The extraction inventory previously labeled 62 absent fields as modeled, including
batch contents, hit points, boss state, party/raid rosters, stores and messages. They
remain inventoried as parsed-unmodeled with an explicit absent-projection boundary.
Only fields actually carried by `world/1` remain modeled. Aggregate parent fields have
their partial projection stated explicitly; a count or aggregate does not cover all
of a record's children. This correction reduces reported model coverage instead of
inventing model definitions for an audit to accept.

Remaining full-obligation boundaries include classified source/sink records and causal
identities (WLD-03), quantity/recipe transformations (WLD-04), all inventoried primitive
failure contracts (WLD-05), inheritance and released effects (WLD-06), encounters and
shared episodes (WLD-07), body import and settlement (WLD-10/11), and generic per-effect
and finite-trace footprint composition for the whole inventory (WLD-12). The existing
finite-trace `Valid` induction remains sound for its unchanged effect alphabet; it
does not establish those missing families. Fresh independent review is required for
the strengthened location and transfer definitions and their new fingerprints.

Verification: the named missing-location Rust test failed with `unclassified` before
the adapter classified the production body error, and then passed with `player-body`.
The existing named valid-world projection test also passed. The two committed location
validation requests returned `player-body` and `group-bounds` from both the actual Rust
driver and the exported Lean world validator; all twelve previous literal validation
results agreed unchanged. The affected World modules and World oracle module built.
The isolated World registry audit accepted 86 theorems in 14 modules with no axioms
outside the three allowed axioms. The fresh kernel replay of `World.ReviewRegressions`
passed. The register check passes its world contract and obligation requirements;
the overall command remains failing on other domains. WLD-06's unmapped death transition
is now explicitly unsupported for conformance instead of a spurious pass. No full
verification profile, release, determinism, engine suite or mutation
campaign was run, and no full public-obligation closure is claimed.
