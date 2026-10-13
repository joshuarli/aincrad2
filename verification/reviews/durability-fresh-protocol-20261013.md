# Fresh durability statement review

Reviewer: `RV-protocol-fresh-20261013`. Subject: `984f2d77cd07aa6ca39dddf083f56fa33d04b0c8`.
This independent X12 review read the entire campaign, TIM-13/14/15 and INF-11 public
contract rows and `Aincrad.Durability.Protocol`. Findings were completed without reading
Rust, server drivers, storage schemas, drills, corpus, generators or earlier reviews.
No release candidate or actual PostgreSQL/server behavior was examined.

## Statement scope

TIM-13's `commit_fence`, `commit_next`, `commit_contiguous` and
`stale_writer_rejected` prove the abstract serialized transition admits matching epoch/
head, advances one position, preserves a contiguous incoming journal, and rejects the
old epoch after takeover. `Contiguous initial` and nonempty successful commits are
satisfiable. `AtomicStorage` is an assumed response/outcome relation, not a storage
algorithm; `unknown_atomic` and `acknowledged_committed` directly restate its alternatives.
No crash-recovery implementation theorem, width-bound proof or liveness theorem follows.
The current abstract fence/contiguity slice may stay passed with these explicit limits.

TIM-14's `admit_retry` and `admit_conflict` concern a matching first list record.
`admission_is_not_application` inserts an unapplied record into an empty list.
`application_once` proves only that the returned updated record cannot be applied again.
It does not quantify over a keyed durable store or committed trace, count effects, or
connect request admission/update to `commit`. Full TIM-14 remains inconclusive.

TIM-15's `publication_committed` proves `o ∈ s.outputs`, not that a successful committed
transition created `o`. `publication_recipient` filters by principal. Acknowledgement
changes only a separate delivered-pair list and preserves cursor reads by definition.
Recovery, receipt/outbox identity uniqueness and preservation are absent. Redelivery is
allowed but no delivery liveness is proved. Full TIM-15 remains inconclusive.

INF-11's active-grant predicate checks principal, actor and generation. Its lemmas prove
these comparisons and revocation refusal. They are disconnected from `publish` and any
actual observation projector or receipt lookup. Historical outputs remaining readable
after revocation is an explicit policy assumption; the model does not prove their
original authorized creation. Full INF-11 remains inconclusive. Excluded side channels
include wall-clock/CPU/cache/traffic behavior; storage/transport correctness is assumed.

## Findings and requested register corrections

`RP-D01` — Durable request application has no atomic state transition. `commit` preserves
`requests` verbatim. Two successful consecutive commits can leave the same stored request
unapplied, while `applyRequest` still succeeds on that record. This does not establish
an actual engine duplicate application: no application effect is represented. It shows
that the formal at-most-one-committed-effect obligation has not been expressed. Retain
TIM-14's existing gap. A completion requires a unique keyed request invariant, an atomic
commit/update/effect relation and induction over recovery/retry; uniqueness and atomic
storage alone do not supply that relation.

`RP-D02` — Duplicate outbox identity is reachable from `initial` by a single valid
commit with two outputs of ordinal zero. `commit` overwrites their position but preserves
their duplicate ordinal. The outbox invariant and creation constraints are missing;
`acknowledgement_preserves_client_history` does not discharge identity uniqueness or
recovery preservation. Retain TIM-15's existing gap and distinguish historical entries,
projection references, delivery attempts and current observations.

`RP-D03` — Publicly constructible `Durable` values can contain an output beyond the
committed head, and `publish` emits it. Its theorem named `publication_committed` only
establishes membership. This witness is outside the intended reachable-state invariant,
not a reachable counterexample to correctly modeled commits. No reachable-state theorem
currently excludes it. Rename/describe this proof as durable-list selection or state the
missing initialization/transition/recovery invariant before crediting committed origin.

`RP-D04` — `AtomicStorage` permits an acknowledged malformed candidate journal because
it does not require the candidate to be the result of `commit` or otherwise valid.
This is not circular proof of storage correctness; storage atomicity is explicitly
assumed. But acknowledgment/candidate equality cannot itself imply contiguous recovery.
Record the valid-candidate/successful-transition assumption wherever crash semantics or
committed history are claimed, and connect recovery to the actual committed state.

`RP-D05` — A stale generation fails `canObserve`, while principal-matched historical
output still publishes. Under the stated policy that is allowed history, not a leak.
It demonstrates that the observation and publication lemmas have separate domains.
Without a projector/reference-resolution relation, grant store/history and origin
authorization invariant they cannot establish full actor/generation noninterference.
Retain INF-11's explicit gap; a server drill alone would be implementation evidence,
not the missing model composition theorem.

`RP-D06` — The existing `wrong_recipient_counterexample` uses an output at `(0,0)`
and a cursor at `(0,0)`. Even the correct principal sees no output, and a deliberately
broken filter with no principal comparison still returns empty. That witness therefore
does not discriminate recipient isolation. The independent nonempty output at `(1,0)`
and matching-principal positive control below fix this review's test of the claim.
Replace the registered negative witness mapping with a cursor-eligible wrong-recipient
case and a matching-principal positive control before crediting recipient mutation detection.

The register already accurately marks full TIM-14/15/INF-11 inconclusive. No status needs
to be raised. Add the above assumptions and witness mappings when credited. No contract
register, model, fingerprint or registry was edited by this reviewer.

## Retained independent challenges and controls

This complete source was compiled outside the accepted model/registry. No production
source or challenge corpus influenced it.

```lean
import Aincrad.Durability.Protocol

namespace FreshDurabilityReviewer
open Aincrad.Durability

def request : Request := ⟨⟨1, 7, 9⟩, 11, false⟩
def stored : Durable := { initial with requests := [request] }
def committed1 : Durable := { stored with position := 1, journal := [1] }
def committed2 : Durable := { stored with position := 2, journal := [1, 2] }

theorem two_commits_leave_same_request_applicable :
    commit stored 1 0 [] = some committed1 ∧
    commit committed1 1 1 [] = some committed2 ∧
    committed1.requests = [request] ∧ committed2.requests = [request] ∧
    applyRequest request = some { request with applied := true } := by
  decide

theorem duplicate_output_identity_is_reachable :
    commit initial 1 0 [witnessOutput, witnessOutput] =
      some ⟨1, 1, [1], [], [⟨1, 0, 7, 2, 3⟩, ⟨1, 0, 7, 2, 3⟩]⟩ := by
  decide

theorem output_beyond_head_is_publishable :
    let o : Output := ⟨1, 0, 7, 2, 3⟩
    publish { initial with outputs := [o] } 7 0 0 = [o] := by
  decide

theorem grant_is_not_connected_to_publication :
    let o : Output := ⟨1, 0, 7, 2, 3⟩
    canObserve ⟨7, 2, 4, true⟩ 7 2 3 = false ∧
    publish ⟨1, 1, [1], [], [o]⟩ 7 0 0 = [o] := by
  decide

theorem storage_candidate_is_unconstrained :
    AtomicStorage initial { initial with position := 2, journal := [2] }
      { initial with position := 2, journal := [2] } .acknowledged ∧
    ¬ Contiguous { initial with position := 2, journal := [2] } := by
  simp [AtomicStorage, Contiguous, initial, List.range']

theorem valid_two_commit_control :
    Contiguous committed1 ∧ Contiguous committed2 ∧
    commit (takeover committed1) 1 1 [] = none := by
  simp [Contiguous, committed1, committed2, stored, initial, List.range', commit, takeover]

theorem retry_and_conflict_control :
    admit [request] request.key request.payload = .retry request ∧
    admit [request] request.key 12 = .conflict ∧
    applyRequest { request with applied := true } = none := by
  decide

theorem cursor_and_recipient_control :
    let o : Output := ⟨1, 0, 7, 2, 3⟩
    publish ⟨1, 1, [1], [], [o]⟩ 8 0 0 = [] ∧
    publish ⟨1, 1, [1], [], [o]⟩ 7 1 0 = [] ∧
    canObserve ⟨7, 2, 3, true⟩ 7 2 3 = true := by
  decide

theorem old_recipient_fixture_is_cursor_vacuous :
    publish { initial with outputs := [witnessOutput] } 7 0 0 = [] ∧
    ([witnessOutput].filter (fun o => 0 < o.position || (0 == o.position && 0 < o.ordinal))) = [] := by
  decide

#print axioms two_commits_leave_same_request_applicable
#print axioms duplicate_output_identity_is_reachable
#print axioms output_beyond_head_is_publishable
#print axioms grant_is_not_connected_to_publication
#print axioms storage_candidate_is_unconstrained
#print axioms valid_two_commit_control
#print axioms retry_and_conflict_control
#print axioms cursor_and_recipient_control
#print axioms old_recipient_fixture_is_cursor_vacuous
end FreshDurabilityReviewer
```

Verification: the targeted build including `Aincrad.Durability.Protocol` passed.
`lake env lean --root=../../.work/tmp -o ../../.work/tmp/DurabilityFreshChallenges.olean
../../.work/tmp/DurabilityFreshChallenges.lean` passed, and all nine theorem axiom
reports contained no axioms or only `propext`. Fresh replay with
`LEAN_PATH=<worktree>/.work/tmp:$LEAN_PATH leanchecker --fresh DurabilityFreshChallenges`
inside `lake env` exited 0. Meaningful controls establish contiguous journals, old-writer
rejection, retry/conflict distinction, consumed-record rejection, strict cursor cutoff,
wrong-principal exclusion and an active matching grant.

No Rust build, storage/server drill, corpus/suite run, performance measurement, nominated
release check or full gate was run. Lean/core/kernel/toolchain soundness, specification
meaning, canonical payload identity, storage transaction isolation/WAL durability,
transport uncertainty, adapter/compiler fidelity and runtime counter limits remain
external assumptions. No production or accepted-model contract changed.
