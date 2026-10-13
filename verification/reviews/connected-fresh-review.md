# Fresh independent connected durability statement review

Reviewed source: `b5cadd819e3a7f18326bd1f7c1b04fb35bc00a54`, branch
`lean-review-connected`, 2026-10-13. This review owns no model or register changes.

## Verdict

**The 71 named connected theorems have approved, explicitly scoped model statements.**
The connected model establishes noncircular invariants over its generated traces,
including validated commit origins, an effect ledger equal to committed applied
receipt identities, contiguous positions and globally unique outbox identities.
Its positive controls commit actual nonempty modeled effects. The finite index
restriction is real: realms, principals, actors and request names are `Fin 2`;
payload identities, authority generations, orders, positions and trace lengths
are unbounded naturals.

**The full public TIM-13, TIM-14, TIM-15 and INF-11 obligations remain inconclusive.**
These full statements have not been replaced by a two-index control profile.
This review approves the exact model slices below, not a universal Rust,
PostgreSQL, full GameSession, arbitrary-cardinality or byte-level recovery claim.
Full obligations stay visible while their approved slices can be recorded as
`model-proof: pass` with the stated applicability. Independent native drills,
conformance and mutation detection remain separate evidence classes.

## Independence and inputs

The reviewer read the complete public campaign contract, root working contract,
VISION and ROADMAP, the relevant live session/architecture contract, the complete
TIM-13 through TIM-15 and INF-11 register rows, `Durability.Protocol`, and all of
`Connected`, `ConnectedProofs`, `ConnectedEffects`, `ConnectedPublication`,
`ConnectedSources`, `ConnectedLedger` and `ConnectedControls` before forming
findings. No Rust source, corpus, generator, drill runner, native drill output,
earlier review, report or mutation runner was inspected or used. The coordinator's
native drill evidence is outside this review. No subagent was used.

The explicit theorem count is 71: 14 in ConnectedProofs, 7 in ConnectedEffects,
6 in ConnectedPublication, 6 in ConnectedSources, 9 in ConnectedLedger and 29 in
ConnectedControls. Generated equation, deriving and internal declarations are
not additional registered claims. The local axiom audit explicitly enumerates
these 71 names and follows their dependencies.

## Findings and trust boundaries

### CF-01: reachability invariants are constructive and satisfiable

`Reachable` admits only initialization, successful `receive`, successful `commit`
and takeover. It does not require its output to satisfy the safety conclusion.
`commit_candidate` exposes the successful preparation and fenced epoch/position;
the prepare induction establishes the effect, source and ledger invariants.
`Contiguous` describes the journal directly. `SourcesBound` describes immutable
receipt metadata and active emission grants directly. `LedgerBound` describes the
relationship between ledger extension and applied origins directly. These are
ordinary inductive invariants, not a predicate saying the next transition works.

The independent code below builds two active actor grants, receives and applies
a request, emits receipts and a second principal's projection, recovers, retries,
revokes and acknowledges. All important preconditions have inhabited controls.
Rejected and expired outcomes may terminalize received or accepted requests;
superseded requires an accepted order; applied additionally requires current
authority and absence from the ledger. A failed multi-operation preparation
returns no committed candidate, even when earlier speculative operations worked.
No claim of an atomic whole Rust Turn follows from this batch abstraction.

### CF-02: committed application identities are linked, but resolver effects are abstract

`reachable_applications_once` proves ledger uniqueness; by itself that is only
a list property. `reachable_ledger_bound` supplies the connecting equality to
`journal.flatMap Record.appliedKeys`. Consequently `committed_applications_once`
also bounds committed applied receipt identities, rather than relying on an
unconnected Boolean request flag. `atomic_committed_application_bound` connects
that result to a validated fenced candidate and the storage response relation.

There is no separately modeled gameplay transition, wallet, transfer, resolver
result or session state, and no effect-refinement relation to any of those.
An application is the abstract committed causal identity denoted by an applied
origin. The abstraction is acceptable for that slice; it cannot establish one
currency transfer, one resolver execution, or exactly-once delivery. Payload
numbers denote canonical payload identity under a collision-free abstraction,
not a theorem about hashing or decoding bytes.

The independent retry after recovery and repeated-finish control show that
at-most-once behavior survives this retained-state recovery and subsequent commit.
That fact remains conditional on a reachable retained store; returning the same
ledger does not prove reconstruction of a real causal session from a checkpoint.

### CF-03: recovery accepts unchecked history and unchecked suffix operations

`recover` checks subject numbers, an asserted checkpoint integrity Boolean,
checkpoint bound, suffix positions, checkpoint applied-key prefix, suffix
emissions, and an equality between retained ledger and prefix plus suffix keys.
It then returns `image.stored` unchanged. It neither runs `prepare` on the supplied
suffix operations nor validates the retained journal nor constructs a restored
session. The checkpoint contains an effect list, not all future-causal fields.

Two kernel witnesses pin the boundary without weakening any model definition:

- `unchecked_suffix_operations_are_accepted` changes an accepted suffix record's
  operations to an invalid finish while retaining its emissions; recovery succeeds.
  `unchecked_suffix_record_is_not_validated` proves that record fails the model's
  own `RecordValidated` condition.
- `unchecked_retained_history_is_accepted` uses a head at position 1 and a retained
  record at position 7 with a fabricated projection, a full checkpoint and no effects.
  Recovery succeeds, but the stored history is not contiguous and is not reachable.

These are limitations of the recovery admission predicate, not counterexamples
to any theorem that explicitly assumes `Reachable image.stored`. Such premises
are satisfiable and meaningful, but importing their safety conclusions from an
untrusted recovered store would be circular reasoning outside the theorem.
`recovery_replays_effect_suffix` means the checked ledger equality; it does not
prove executing the suffix reconstructs the ledger, receipts, grants or session.
`recovery_retains_history` is a retention/frame theorem, not recovery validation.

The exact trust premise must therefore say: retained request/grant/ledger/journal
tables are a reachable committed semantic store; subject identities correspond
to the approved executable/release; `checkpointIntact` faithfully reflects
integrity checking; byte decoding, WAL and reconstruction meet their separate
contracts. The current register excludes production decoding and GameSession,
but must also expose this retained-store reachability premise instead of saying
recovery itself validates the stored history.

### CF-04: storage response uncertainty does not validate arbitrary candidates

`AtomicStorage` is only a relation selecting before or candidate according to the
reply. An acknowledged candidate is selected regardless of its contents. An
unknown response permits that same arbitrary candidate. The independent
`storage_relation_alone_accepts_arbitrary_candidate` witness uses the malformed
history above. This is an appropriate storage assumption, not a proof rule that
any candidate is safe. `atomic_reachable` requires both alternatives reachable;
`atomic_validated_commit` correctly derives candidate reachability from a real
modeled `commit`. Those stronger lemmas are approved. Treat the old acknowledged
and unknown selection lemmas as response semantics only.

### CF-05: historical principal scope and current authority are distinct

`Origin.receipt` derives recipient from the scoped request key and preserves
actor/generation/payload metadata through stage updates. `Origin.projection`
derives recipient and generation from an active grant at emission. Publication
reads committed origins and filters by principal and cursor. It intentionally
allows historical receipts and projection references after revocation.

`readProjection` instead checks active current authority for the actor,
principal and origin generation. That matches the register's distinction
between historical references and reading current actor state. The independent
control proves nonempty history after revoke alongside refused current access.
It also proves that another principal has its own eligible events; isolation is
not obtained by returning empty lists everywhere.

`readProjection` is an authority gate, not a commit-origin validator or subjective
projector. `current_authority_gate_does_not_check_commit_origin` supplies an
event at a nonexistent position/ordinal under a matching grant and proves the
gate allows it although it is absent from the outbox. A public composed reader
must obtain its references from a scoped committed source or add that provenance
precondition. `projection_current_authority` itself is correct as stated.
No credential authentication, refusal message content, observation contents,
traffic/timing side channel or general noninterference result is modeled here.

### CF-06: identity uniqueness is global within a reachable store; delivery may repeat

`numbered_ids_unique` assigns distinct ordinals within each record.
`reachable_contiguous` yields unique positions across records, and
`reachable_event_ids_unique` combines them with the realm field. Thus the global
result is stronger than the per-record ordinal control. Recovery retains it
under the reachable-store premise. Receipt stage changes can share a request
identity while retaining distinct outbox event identities.

Acknowledgement validates outbox membership and principal and appends a delivered
identity. It does not delete history or alter cursor results; repeated
acknowledgements can append the same identity without duplicating the outbox.
Pending delivery excludes acknowledged identities. The independent controls
check both pending suppression and cursor redelivery of an acknowledged event.
The model has no gateway recovery/checkpoint or delivery fairness theorem, so it
does not prove eventual at-least-once delivery or durable delivery-ack restoration.
The register's phrase 'redelivery is allowed' is supported.

## Proposed register decisions (no register was edited)

Keep the public statement of each row unchanged. Record the approved slice and
full-obligation decision separately; do not collapse evidence classes.

| ID | Full public model obligation | Approved connected model slice | Required explicit remaining gap |
|---|---|---|---|
| TIM-13 | inconclusive | pass: fenced validated transactions, contiguous reachable traces, explicit before/candidate uncertainty in the two-index model | arbitrary index cardinalities, numeric exhaustion, trustworthy recovered retained state, storage/implementation refinement |
| TIM-14 | inconclusive | pass: each scoped key occurs at most once in reachable ledger and committed applied-origin history; retry/conflict and retained-state recovery preserve that abstraction | independent resolver-effect relation, complete causal session recovery, arbitrary index cardinalities; no successful transfer dedup claim |
| TIM-15 | inconclusive | pass: publication has validated committed origin, unique identities, principal filtering; reachable retained-store recovery and acknowledgement preserve history; redelivery allowed | recover does not validate/reconstruct retained history or execute suffix; delivery-ack recovery and delivery liveness unproved |
| INF-11 | inconclusive | pass: generated recipients and immutable receipt actor/generation metadata; historical principal reads remain scoped; current read checks matching active grant | supplied reference provenance must be trusted/composed; observation/refusal contents, authentication and full composed information trace unproved |

The model's finite cardinality is part of every slice's applicability predicate,
not permission to revise the public obligation into a bounded probe. The original
Protocol arithmetic/fencing snippets remain generic Nat slices; their existence
does not generalize the connected identity, origin or trace theorems.

## Per-theorem scope approval

All names below have namespace `Aincrad.Durability.Connected`. `P` approves the
exact statement as a scoped model theorem. `R` adds its explicit reachability
or preserved-invariant hypothesis. `T` approves a trust/response/retention slice,
not validation or reconstruction. `C` approves a closed control only, not a
universal rule or implementation mutation detection. Every row retains Fin 2
indices. The qualification in the final column is part of the approval.

| Theorem | Approval | Scope |
|---|---|---|
| commit_candidate | P | successful candidate implies epoch/position match, prepare success and complete append |
| receive_frame | P | inserted ingress preserves realm, epoch, position, journal and ledger |
| commit_journal_validated | R | preserves independently defined local preparation validation |
| commit_contiguous | R | preserves contiguous position predicate |
| reachable_journal | R | generated trace has validated records |
| reachable_contiguous | R | generated trace has complete ordered positions |
| publication_has_commit_origin | R | publication membership has a validated retained record |
| publication_recipient | P | publication filter returns only requested principal |
| numbered_ids_unique | P | per-record ordinals are unique |
| stale_writer_refused | P | incremented owner epoch rejects old epoch |
| atomic_reachable | T | both alternative stores must already be reachable |
| recovery_retains_history | T | returned retained store, outbox and requests are unchanged |
| wrong_recovery_build_refused | P | differing abstract build identifiers fail recovery |
| revoked_projection_refused | P | inactive current actor grant refuses current observation |
| finish_effects | P | unchanged ledger or fresh single-key extension |
| finish_nodup | R | preserves ledger uniqueness |
| execute_nodup | R | each operation preserves ledger uniqueness |
| prepare_nodup | R | complete operation fold preserves ledger uniqueness |
| reachable_applications_once | R | ledger unique along generated traces |
| application_count_at_most_one | R | count in ledger, not independently modeled resolver execution |
| recovered_application_count | T | count retained from assumed reachable stored state |
| numbered_position | P | all numbered events carry chosen record position |
| reachable_event_ids_unique | R | global outbox identities unique along generated traces |
| recovery_retains_unique_ids | T | retains uniqueness from assumed reachable stored state |
| projection_current_authority | P | current principal/actor/generation authorization; no source-membership check |
| acknowledgement_preserves_cursor | P | successful ack leaves all principal cursor views unchanged |
| recovered_publication_origin | T | origin retained from assumed reachable stored state |
| finish_sources | R | immutable receipt metadata and active emitted grant bound |
| execute_sources | R | preserves source-bound emission predicate |
| prepare_sources | R | complete fold preserves source binding |
| committed_record_sources | R | validated local record has source-bound emissions |
| publication_bound_to_source | R | published metadata bound to generated origin |
| emission_projection_authority | P | direct project uses pre-operation active actor grant |
| finish_ledger | R | fresh extension exactly matches applied origin extension |
| execute_ledger | R | each operation preserves ledger-origin equality |
| prepare_ledger | R | fold preserves ledger-origin equality |
| reachable_ledger_bound | R | retained ledger equals all committed applied keys |
| committed_applications_once | R | committed applied-origin count at most one |
| recovery_replays_effect_suffix | T | checked prefix/suffix ledger equality, not execution of replay |
| atomic_validated_commit | T | validated candidate plus atomic storage yields reachable actual |
| atomic_committed_application_bound | T | validated candidate plus atomic storage bounds committed origins |
| atomic_publication_bound | T | validated candidate plus atomic storage preserves origin |
| positive_reachable | C | inhabited control with successful modeled application |
| positive_applied_receipt | C | applied receipt stage and accepted order |
| positive_committed_application | C | nonempty single-key ledger |
| applied_retry_original | C | original applied receipt on matching retry |
| same_request_name_other_principal_admitted | C | second principal has distinct scoped key |
| same_request_name_preserves_original_principal | C | second principal insertion frames first request |
| other_realm_request_refused | C | wrong realm insertion refused |
| conflict_rejected_after_application | C | changed payload refuses matching applied key |
| second_application_rejected | C | terminal request cannot finish twice |
| partial_batch_not_committed | C | failed fold exposes no committed partial candidate |
| admitted_not_applied | C | received stage has empty ledger |
| positive_distinct_ordinals | C | acceptance/application emissions have distinct event IDs |
| positive_recipient_cursor | C | three eligible events, nonempty publication |
| eligible_wrong_recipient_refused | C | eligible history excluded for different principal |
| wrong_recipient_mutation_exposed | C | weakened filter exposes eligible private events |
| historical_reads_after_revoke | C | principal history remains available |
| original_receipt_retry_after_revoke | C | terminal original receipt independent of current grant |
| current_observation_after_revoke_refused | C | inactive grant refuses current access |
| positive_current_observation | C | matching active grant allows current access |
| generation_change_invalidates_old_reference | C | generation mismatch refuses current access |
| positive_recovery | C | inhabited retained-store checkpoint/suffix admission |
| checkpoint_effect_corruption_refused | C | mismatched effect prefix refused |
| journal_gap_refused | C | required suffix absent is refused |
| release_rebinding_refused | C | changed abstract release identity refused |
| checkpoint_integrity_refused | C | false supplied integrity result refused |
| unknown_committed_candidate | C | unknown response permits complete committed candidate |
| wrong_expected_position_refused | C | stale expected position refused |
| duplicate_ordinal_mutation_exposed | C | weakened numbering duplicates identities |
| double_application_mutation_exposed | C | unguarded ledger append duplicates a key; real finish refuses |

## Verification and reproducible independent witnesses

Targeted `lake build Aincrad.Durability.ConnectedControls` succeeded from this
worktree's initially absent `.lake` directory. It builds Protocol and the seven
connected modules only. The existing unused-simp warnings do not alter the result.
`lake env leanchecker --fresh Aincrad.Durability.ConnectedControls` exited 0.
The standalone witness module below elaborated successfully and reported:
`fresh local axiom audit: 71 connected theorems; 32 independent witnesses; only the three allowed axioms`.
`leanchecker --fresh ConnectedFreshWitness` exited 0. The retained Markdown source
also compared byte-for-byte equal to the elaborated standalone source.
The approved allow-list is exactly `propext`, `Classical.choice`, `Quot.sound`;
there is no sorry, custom axiom, `native_decide`, `Lean.ofReduceBool` or pseudo-proof.

The witness file lives outside the accepted library/import registry. Its exact
source is retained below; it can be materialized as
`.work/tmp/ConnectedFreshWitness.lean` and elaborated with:

```sh
cd verification/lean
TMPDIR="$PWD/../../.work/tmp" lake build Aincrad.Durability.ConnectedControls
TMPDIR="$PWD/../../.work/tmp" lake env lean --root="$PWD/../../.work/tmp" \
  -o "$PWD/../../.work/tmp/ConnectedFreshWitness.olean" \
  "$PWD/../../.work/tmp/ConnectedFreshWitness.lean"
LEAN_PATH="$PWD/../../.work/tmp:$PWD/.lake/build/lib/lean:/home/josh/.local/lib/lean4/v4.34.1/lib/lean" \
  leanchecker --fresh ConnectedFreshWitness
```

The toolchain in the example is the pinned 4.34.1 installation. No production,
adapter, database, native drill, profile suite, full proof suite, performance gate
or release qualification was run. No full shared registry audit is claimed.

### Independent Lean witness source

The following block is the exact source used for the independent controls and
counterexamples; its named theorems are outside the accepted proof registry.

```lean
import Aincrad.Durability.ConnectedControls
import Lean

open Aincrad.Durability.Connected

namespace ConnectedFresh

def key : Key := ⟨0, 0, 1⟩
def secondKey : Key := ⟨0, 1, 1⟩
def enabled : Store :=
  (commit (initial 0) 1 0 [.control 0 0 true, .control 1 1 true]).get (by decide)
def admitted : Store :=
  match receive enabled key 23 0 1 with
  | .inserted s => s
  | _ => initial 0
def done : Store :=
  (commit admitted 1 1 [.accept key, .finish key .applied, .project 1]).get (by decide)
def revoked : Store :=
  (commit done 1 2 [.control 0 0 false]).get (by decide)
def image : RecoveryImage := ⟨done, 1, done.journal.drop 1, 17, 29, 17, 29, [], true⟩

theorem enabled_reachable : Reachable enabled :=
  Reachable.commit (initial 0) enabled 1 0 [.control 0 0 true, .control 1 1 true]
    (Reachable.initial 0) rfl
theorem admitted_reachable : Reachable admitted :=
  Reachable.receive enabled admitted key 23 0 1 enabled_reachable rfl
theorem done_reachable : Reachable done :=
  Reachable.commit admitted done 1 1 [.accept key, .finish key .applied, .project 1]
    admitted_reachable rfl
theorem nonempty_committed_effect : done.tables.effects = [key] := rfl
theorem nonempty_receipt : (done.tables.requests key).map (·.stage) =
    some (.terminal .applied (some 1)) := rfl
theorem admission_not_effect : admitted.tables.effects = [] := rfl
theorem other_principal_is_not_original : receive done secondKey 23 1 1 =
    .inserted { done with tables := setRequest done.tables secondKey ⟨23, 1, 1, .received⟩ } := rfl
theorem conflict_is_refused : receive done key 24 0 1 = .refused := rfl
theorem wrong_epoch_refused : commit (takeover admitted) 1 1 [.accept key] = none := rfl
theorem failed_batch_is_atomic :
    commit admitted 1 1 [.accept key, .finish key .applied, .finish key .applied] = none := rfl
theorem positive_checkpoint_suffix : recover image = some done := rfl
theorem retry_after_recovery_keeps_receipt :
    (recover image).map (fun s => receive s key 23 0 1) =
      some (.retry ⟨23, 0, 1, .terminal .applied (some 1)⟩) := rfl
theorem effect_after_recovery_cannot_repeat :
    (recover image).bind (fun s => commit s 1 2 [.finish key .applied]) = none := rfl
theorem history_is_nonempty_after_revoke : (publish revoked 0 0 0).length = 3 := rfl
theorem current_read_refused_after_revoke :
    readProjection revoked 0 ⟨⟨0, 1, 0⟩, .projection 0 ⟨0, 1, true⟩⟩ = false := rfl
theorem other_principal_has_own_events : (publish done 1 0 0).length = 2 := rfl
theorem outbox_has_unique_ids : ((outbox done).map (·.id)).Nodup :=
  reachable_event_ids_unique done done_reachable
def firstEvent : Event := (outbox done)[0]'(by decide)
def gateway : Gateway := ⟨done, []⟩
def acked : Gateway :=
  (acknowledge gateway 0 firstEvent).get (by decide)
theorem acknowledgement_keeps_cursor : cursor acked 0 0 0 = cursor gateway 0 0 0 := rfl
theorem acknowledged_event_stops_pending_delivery :
    (pending acked 0).length + 1 = (pending gateway 0).length := rfl
theorem cursor_can_redeliver_acknowledged_event : firstEvent ∈ cursor acked 0 0 0 := by decide

def weakFence (s : Store) (position : Nat) : Bool := position == s.position
theorem weakened_fence_admits_old_writer : weakFence (takeover admitted) 1 = true ∧
    commit (takeover admitted) 1 1 [] = none := ⟨rfl, rfl⟩
def weakRecipients (s : Store) : List Event := outbox s
theorem weakened_recipient_exposes_other_principal :
    (weakRecipients done).length = 5 ∧ (publish done 0 0 0).length = 3 := ⟨rfl, rfl⟩
def weakApplication (effects : List Key) (k : Key) : List Key := effects ++ [k]
theorem weakened_application_duplicates_effect :
    (weakApplication (weakApplication [] key) key).count key = 2 := rfl
def weakIds : List EventId := [⟨0, 2, 0⟩, ⟨0, 2, 0⟩]
theorem weakened_ordinals_are_not_unique : ¬ weakIds.Nodup := by decide
theorem unknown_does_not_mean_rollback : AtomicStorage admitted done done .unknown ∧
    done.position ≠ admitted.position := ⟨Or.inr rfl, by decide⟩

def corruptSuffix : List Record :=
  (done.journal.drop 1).map fun r => { r with operations := [.finish key .applied] }
theorem unchecked_suffix_operations_are_accepted :
    recover { image with suffix := corruptSuffix } = some done := rfl
theorem unchecked_suffix_record_is_not_validated :
    ¬ RecordValidated 0 ((corruptSuffix)[0]'(by decide)) := by
  intro h
  change none = some _ at h
  contradiction

def forgedRecord : Record :=
  ⟨7, 99, (initial 0).tables, [], ⟨(initial 0).tables, [.projection 0 ⟨0, 1, true⟩]⟩⟩
def forgedStore : Store := { initial 0 with position := 1, journal := [forgedRecord] }
def forgedImage : RecoveryImage := ⟨forgedStore, 1, [], 17, 29, 17, 29, [], true⟩
theorem unchecked_retained_history_is_accepted : recover forgedImage = some forgedStore := rfl
theorem unchecked_retained_history_is_not_contiguous : ¬ Contiguous forgedStore := by
  simp [Contiguous, forgedStore, forgedRecord]
theorem unchecked_retained_history_is_not_reachable : ¬ Reachable forgedStore := by
  intro h
  exact unchecked_retained_history_is_not_contiguous (reachable_contiguous _ h)
theorem storage_relation_alone_accepts_arbitrary_candidate :
    AtomicStorage (initial 0) forgedStore forgedStore .acknowledged ∧
    AtomicStorage (initial 0) forgedStore forgedStore .unknown := ⟨rfl, Or.inr rfl⟩

def forgedCurrent : Event := ⟨⟨0, 1000, 999⟩, .projection 0 ⟨0, 1, true⟩⟩
theorem current_authority_gate_does_not_check_commit_origin :
    readProjection done 0 forgedCurrent = true ∧ forgedCurrent ∉ outbox done := by decide

end ConnectedFresh

run_cmd do
  let env ← Lean.getEnv
  let allowed := #[`propext, `Classical.choice, `Quot.sound]
  let reviewedNames := #[
    `Aincrad.Durability.Connected.finish_ledger,
    `Aincrad.Durability.Connected.execute_ledger,
    `Aincrad.Durability.Connected.prepare_ledger,
    `Aincrad.Durability.Connected.reachable_ledger_bound,
    `Aincrad.Durability.Connected.committed_applications_once,
    `Aincrad.Durability.Connected.recovery_replays_effect_suffix,
    `Aincrad.Durability.Connected.atomic_validated_commit,
    `Aincrad.Durability.Connected.atomic_committed_application_bound,
    `Aincrad.Durability.Connected.atomic_publication_bound,
    `Aincrad.Durability.Connected.positive_reachable,
    `Aincrad.Durability.Connected.positive_applied_receipt,
    `Aincrad.Durability.Connected.positive_committed_application,
    `Aincrad.Durability.Connected.applied_retry_original,
    `Aincrad.Durability.Connected.same_request_name_other_principal_admitted,
    `Aincrad.Durability.Connected.same_request_name_preserves_original_principal,
    `Aincrad.Durability.Connected.other_realm_request_refused,
    `Aincrad.Durability.Connected.conflict_rejected_after_application,
    `Aincrad.Durability.Connected.second_application_rejected,
    `Aincrad.Durability.Connected.partial_batch_not_committed,
    `Aincrad.Durability.Connected.admitted_not_applied,
    `Aincrad.Durability.Connected.positive_distinct_ordinals,
    `Aincrad.Durability.Connected.positive_recipient_cursor,
    `Aincrad.Durability.Connected.eligible_wrong_recipient_refused,
    `Aincrad.Durability.Connected.wrong_recipient_mutation_exposed,
    `Aincrad.Durability.Connected.historical_reads_after_revoke,
    `Aincrad.Durability.Connected.original_receipt_retry_after_revoke,
    `Aincrad.Durability.Connected.current_observation_after_revoke_refused,
    `Aincrad.Durability.Connected.positive_current_observation,
    `Aincrad.Durability.Connected.generation_change_invalidates_old_reference,
    `Aincrad.Durability.Connected.positive_recovery,
    `Aincrad.Durability.Connected.checkpoint_effect_corruption_refused,
    `Aincrad.Durability.Connected.journal_gap_refused,
    `Aincrad.Durability.Connected.release_rebinding_refused,
    `Aincrad.Durability.Connected.checkpoint_integrity_refused,
    `Aincrad.Durability.Connected.unknown_committed_candidate,
    `Aincrad.Durability.Connected.wrong_expected_position_refused,
    `Aincrad.Durability.Connected.duplicate_ordinal_mutation_exposed,
    `Aincrad.Durability.Connected.double_application_mutation_exposed,
    `Aincrad.Durability.Connected.finish_effects,
    `Aincrad.Durability.Connected.finish_nodup,
    `Aincrad.Durability.Connected.execute_nodup,
    `Aincrad.Durability.Connected.prepare_nodup,
    `Aincrad.Durability.Connected.reachable_applications_once,
    `Aincrad.Durability.Connected.application_count_at_most_one,
    `Aincrad.Durability.Connected.recovered_application_count,
    `Aincrad.Durability.Connected.commit_candidate,
    `Aincrad.Durability.Connected.receive_frame,
    `Aincrad.Durability.Connected.commit_journal_validated,
    `Aincrad.Durability.Connected.commit_contiguous,
    `Aincrad.Durability.Connected.reachable_journal,
    `Aincrad.Durability.Connected.reachable_contiguous,
    `Aincrad.Durability.Connected.publication_has_commit_origin,
    `Aincrad.Durability.Connected.publication_recipient,
    `Aincrad.Durability.Connected.numbered_ids_unique,
    `Aincrad.Durability.Connected.stale_writer_refused,
    `Aincrad.Durability.Connected.atomic_reachable,
    `Aincrad.Durability.Connected.recovery_retains_history,
    `Aincrad.Durability.Connected.wrong_recovery_build_refused,
    `Aincrad.Durability.Connected.revoked_projection_refused,
    `Aincrad.Durability.Connected.finish_sources,
    `Aincrad.Durability.Connected.execute_sources,
    `Aincrad.Durability.Connected.prepare_sources,
    `Aincrad.Durability.Connected.committed_record_sources,
    `Aincrad.Durability.Connected.publication_bound_to_source,
    `Aincrad.Durability.Connected.emission_projection_authority,
    `Aincrad.Durability.Connected.numbered_position,
    `Aincrad.Durability.Connected.reachable_event_ids_unique,
    `Aincrad.Durability.Connected.recovery_retains_unique_ids,
    `Aincrad.Durability.Connected.projection_current_authority,
    `Aincrad.Durability.Connected.acknowledgement_preserves_cursor,
    `Aincrad.Durability.Connected.recovered_publication_origin]
  let mut reviewed : Nat := 0
  let mut witnesses : Nat := 0
  for (name, info) in env.constants.toList do
    if info.isTheorem && (reviewedNames.contains name ||
        name.getPrefix == `ConnectedFresh) then
      let axioms ← Lean.collectAxioms name
      for axiomName in axioms do
        unless allowed.contains axiomName do
          throwError "unexpected axiom {axiomName} in {name}"
      if name.toString.startsWith "Aincrad.Durability.Connected." then
        reviewed := reviewed + 1
      else
        witnesses := witnesses + 1
  unless reviewed == 71 do
    throwError "expected 71 reviewed theorems, found {reviewed}"
  Lean.logInfo m!"fresh local axiom audit: {reviewed} connected theorems; {witnesses} independent witnesses; only the three allowed axioms"
```
