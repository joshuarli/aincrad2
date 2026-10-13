# Fresh review of legal-choice privacy

Reviewed on 2026-10-13 at `c6d075dcb28a3f1cae6f17d536d1dc5358892e60`
by the independent `review_choice` lane. This review approves the four rows in
`verification/contracts/choice-privacy.registry` as **dedicated model proofs**.
It does not establish complete native or serialized external legal-choice
noninterference, and does not close the full INF-06 or BTL-19 obligations.

## Independent reading boundary

Initial findings came from the plain INF-06/BTL-19 obligations and policy
assumptions, `Information/Choices.lean`, its sole project import
`Information/BattlePolicy.lean`, and their elaborated declarations. No Rust
source, corpus contents, previous review, or generator notes informed those
findings. After the findings stabilized, the contract assumptions and project
vision, roadmap, controller protocol and verification overview were checked for
scope consistency. No implementation or corpus conformance was evaluated.

The plain obligation covers membership, counts and target details; sensory
impairment must restrict knowledge without inventing it. Policy permits own
exact health, public rules and authorized perception. Presence, identities,
ordering, generation counters and precision are information channels too.
Species/threat retention on a detected blind target is an existing observed
policy assumption, not a policy decision proved by these rows.

## Approved statements

All names below are under `Aincrad.Information.Choices` in that module.

| Theorem | Approved fingerprint | What it establishes |
|---|---|---|
| `full_offer_noninterference` | `83639226c461fbda31c004557a0b630a75cd728078cec83849a86f60b2f35caa` | Equal requests give equal complete ordered modeled lists. |
| `offer_count_noninterference` | `29b98bf5785c7251bcbd4c6a6a7784805b2ecab44b01bc22591d3e92eef5e902` | List lengths agree as a consequence of full equality. |
| `authorized_self_health_can_change_offer` | `42371f7b122224b9cb28c6dc553d0d8c685c8a08fe3e563a2ad3585fa23689ad` | The permitted own-health input distinguishes a nonempty offer at 400 from an empty offer at 1000. |
| `hidden_health_leak_changes_offer` | `ae1dcdaa1aa4b79206bd86fe57acdfb5c5605cd3b9757df6b3c7c5ec167263b4` | A deliberately weakened hidden-health reader distinguishes worlds sharing the exact same request. |

The equivalence hypothesis is `left.request = right.request`, independently
defined from the output, and `offerOf` factors through that input. This is a
valid factorization theorem. It is not a proof that request construction obeys
an independently stated world-level authorization policy. In particular,
same-length or same-target requests are not its hypothesis.

Full equality retains source ability, instance, generation, clock, part, hands,
target mode, reach, restricted tag and self-health threshold; target presence,
identity and ordered anatomical IDs; list membership, multiplicity and order.
The modeled list is flat. Native grouping, shared target-group indices,
serialization and the rest of the external battle request are not represented
by `Choice`, so the word “complete” applies only to these modeled fields.

## Nonvacuous witnesses

An independent scratch module compiled 34 `example` proofs using ordinary
kernel-checked `decide` or definitional equality, without `native_decide` or
additional axioms. Its relevant witnesses were:

- `hiddenWorld 1000` and `hiddenWorld 400` are equivalent; both genuine offers
  contain one enemy choice for blind target 1. The weakened builder has counts
  1 and 0. Its counterexample therefore exercises membership and count, not
  two empty outputs.
- A second equivalent world simultaneously changes hidden health, a concealed
  gone part and the hidden source list. The worlds are distinct, while both
  genuine offers still contain one choice. Equivalence admits real hidden
  variation and is inhabited.
- Own health 400 produces exactly the self-only `healthGatedSource` choice;
  500 and 1000 produce none. This checks the strict threshold boundary and
  authorized variation, rather than treating every health difference as a leak.
- Two ready source instances produce two choices. Reversing their input order
  changes the complete list while preserving count. Renaming the blind target
  from 1 to 2 also preserves count while changing the offer.
- A visible restricted target with sound part 7, concealed wounded part 8,
  gone part 9 and wrong-tag crippled part 10 produces anatomical detail `[7]`.
  Unrestricted detail is `[7, 10]`. Making that target blind retains its
  actor-level choice and removes anatomical detail.
- Hearing at distance 1 detects a blind target, retains species/threat and
  removes health, life, posture, band, range, anatomy, clock and telegraph.
  Hidden changes to those removed fields satisfy `BattlePolicy.Equivalent`.
  The target remains offered even with reach 0 and a restricted tag because
  the projected range and anatomy are unknown.

These witnesses validate the dedicated statements' intended scope; they are
not exhaustive cases or production witnesses.

## Broader claims attempted and parked

Both broader items received three distinct concrete proof attempts in
`.work/tmp/ChoiceBroaderFailures.lean`, outside accepted library globs. Each
attempt failed with Lean's `Tactic decide proved that the proposition ... is
false`; the independent witness module proved the corresponding inequality
or nonempty result. No obligation, equivalence hypothesis, production code or
public Lean definition was weakened to obtain approval.

**End-to-end hidden-health request construction: three failed approaches.**

1. Membership: update `hiddenHealthRequest.sources` to `[]` below health 500
   and `[hiddenSource]` otherwise. Hidden health 400 versus 1000 produces counts
   0 versus 1. A genuine `legalOffer` can leak if its producer reads hidden truth.
2. Record identity: keep one source and target, but set that source's
   `generation` to hidden health. Counts remain equal at 400 and 1000 while
   complete records differ. Count equality cannot rescue record privacy.
3. Ordering: use `[hiddenSource, secondSource]` at health 1000 and the reverse
   at 400, where `secondSource` has instance 8 and generation 3. Counts and
   membership agree while ordered offers differ. Set-level privacy cannot
   rescue ordered-list privacy.

These examples do not contradict the approved theorem: their requests differ.
They expose exactly the producer obligation that its hypothesis leaves open.
That obligation remains parked, requiring an independent policy equivalence
over actual battle worlds and a request-construction correspondence proof or
appropriately scoped implementation evidence.

**Sensory and authorization completeness: three failed approaches.**

1. Blindness alone cannot make arbitrary `Perceived` records safe: change only
   `blindTarget.alive` from `none` to `some false`. Both records are blind, yet
   `canTarget` excludes the latter and the offer becomes empty. The projector
   does not emit that incoherent record; `Request` does not enforce this fact.
2. Restricted visible targeting cannot be claimed to reject unknown anatomy:
   set `parts := none` on the visible restricted witness. The actor choice
   remains present with empty anatomical detail, because `canTarget` permits
   that case. A reachable-input invariant or an explicit policy choice is
   needed before claiming stronger anatomical knowledge or validation safety.
3. Removing visual fields cannot by itself ensure unchanged detection: with
   tremor enabled, all other senses disabled and distance 0, an alive target
   is offered and an otherwise identical dead target is not. The imported
   policy intentionally uses life in detection. `Equivalent` explicitly
   requires equal detection, so the broad claim needs a declared detection
   disclosure policy and cannot be obtained by dropping that hypothesis.

These are model boundaries, not demonstrated native defects. No sensory
memory or remembered-position representation is present in `Choices`; the
BTL-19 memory clause remains uncovered by these rows.

## Exact remaining assumptions and exclusions

1. The producer supplies the complete permitted request without hidden reads,
   including source readiness and availability, identity, generations, clocks,
   hands, target membership, detail, multiplicity and ordering. Equality of
   requests is supplied, not derived from authorized-state equivalence.
2. Perceived targets obey the projector's coherence and provenance invariants.
   The types admit blind life data, visible unknown anatomy and duplicated
   part IDs; the latter produces duplicated anatomical output `[7, 7]`.
   No dense-ID, uniqueness, realizability or own-source authorization invariant
   is proved by the four rows.
3. The actual permission policy accepts detected species/threat and the
   detection distinctions used by `BattlePolicy`. These statements preserve
   that policy assumption rather than resolve its recorded policy question.
4. All native readiness predicates, source selectors, modes, target ordering,
   group sharing and serialized external fields correspond to this model.
   The modeled readiness gate checks only optional own-health thresholds;
   the fields copied into a source record do not constitute readiness proofs.
5. Refusals, authoritative submission, resulting actions and subsequent
   observations are outside these four statements. Timing, allocation, packet
   size beyond modeled fields, caches, logging, diagnostics, race behavior and
   resource exhaustion are excluded side channels. Composed traces and
   controller-kind parity remain separate obligations.

## Verification and earlier closures

Matching source and pinned-toolchain files were compared before copying only
the `Choices`, `BattlePolicy` and audit build closure into this worktree's own
`.lake`; no mutable shared artifact symlink was used. With `TMPDIR` under this
worktree's `.work/tmp`, these focused checks passed from `verification/lean`:

```sh
lake build Aincrad.Information.Choices audit
lake env .lake/build/bin/audit --registry ../contracts/choice-privacy.registry --closure-of Aincrad.Information.Choices --print
lake env .lake/build/bin/audit --registry ../contracts/choice-privacy.registry --closure-of Aincrad.Information.Choices
lake env leanchecker --fresh Aincrad.Information.Choices
```

All four printed fingerprints match the approved values. Their actual
transitive axiom set is `[propext]`; no sorry, evaluation axiom or additional
axiom was found. Fresh kernel replay exited 0. The witness module exited 0;
the six intentionally false broader attempts exited 1 as expected.

The seven previously registered `BattlePolicy` statements were audited
individually using their existing rows and printed fingerprints. Every digest
matches the main registry; no earlier closure changed and no earlier
fingerprint replacement is approved by this review. Their modules lie within
the freshly replayed `Choices` closure. No model or registry edits were made.

Rust checks, native fixtures, serialized external requests, corpora, mutation
runs, workspace-wide builds, full CI and performance gates were not run. This
documentation-only review adds no dependency or production behavior change.
