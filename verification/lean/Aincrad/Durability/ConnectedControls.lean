import Aincrad.Durability.ConnectedLedger

namespace Aincrad.Durability.Connected

def key0 : Key := ⟨0,0,0⟩
def keyOther : Key := ⟨0,1,0⟩

def controlled : Store :=
  (commit (initial 0) 1 0 [.control 0 0 true]).get (by decide)

def insertedStore : Admission → Option Store
  | .inserted s => some s
  | .retry _ | .refused => none

def received : Store :=
  (insertedStore (receive controlled key0 11 0 1)).get (by decide)

def applied : Store :=
  (commit received 1 1 [.accept key0,.finish key0 .applied]).get (by decide)

def revoked : Store :=
  (commit applied 1 2 [.control 0 0 false]).get (by decide)

theorem positive_reachable : Reachable applied := by
  apply Reachable.commit received applied 1 1 [.accept key0,.finish key0 .applied]
  · apply Reachable.receive controlled received key0 11 0 1
    · exact Reachable.commit (initial 0) controlled 1 0 [.control 0 0 true] (Reachable.initial 0) rfl
    · rfl
  · rfl

theorem positive_applied_receipt :
    (applied.tables.requests key0).map (·.stage) = some (.terminal .applied (some 1)) := rfl

theorem positive_committed_application : applied.tables.effects = [key0] := rfl

theorem applied_retry_original : receive applied key0 11 0 1 =
    .retry ⟨11,0,1,.terminal .applied (some 1)⟩ := rfl

def otherControlled : Store :=
  (commit applied 1 2 [.control 1 1 true]).get (by decide)

theorem same_request_name_other_principal_admitted :
    ((insertedStore (receive otherControlled keyOther 12 1 1)).map
      (fun s => (s.tables.requests keyOther).map (·.stage))) = some (some .received) := rfl

theorem same_request_name_preserves_original_principal :
    ((insertedStore (receive otherControlled keyOther 12 1 1)).map
      (fun s => (s.tables.requests key0).map (·.stage))) =
      some (some (.terminal .applied (some 1))) := rfl

theorem other_realm_request_refused : receive controlled ⟨1,0,0⟩ 11 0 1 = .refused := rfl

theorem conflict_rejected_after_application : receive applied key0 12 0 1 = .refused := rfl

theorem second_application_rejected : commit applied 1 2 [.finish key0 .applied] = none := rfl

theorem partial_batch_not_committed : commit received 1 1
    [.accept key0,.finish key0 .applied,.finish key0 .applied] = none := rfl

theorem admitted_not_applied : received.tables.effects = [] ∧
    (received.tables.requests key0).map (·.stage) = some .received := ⟨rfl,rfl⟩

theorem positive_distinct_ordinals :
    ((numbered 0 2 [.receipt key0 ⟨11,0,1,.received⟩ ⟨11,0,1,.accepted 1⟩,
      .receipt key0 ⟨11,0,1,.accepted 1⟩ ⟨11,0,1,.terminal .applied (some 1)⟩]).map (·.id)) =
    [⟨0,2,0⟩,⟨0,2,1⟩] := rfl

theorem positive_recipient_cursor : (publish applied 0 0 0).length = 3 := rfl

theorem eligible_wrong_recipient_refused : publish applied 1 0 0 = [] := rfl

/-- The weakened reader removes only recipient filtering; its cursor stays identical. -/
def weakPublish (s : Store) (position ordinal : Nat) : List Event :=
  (outbox s).filter fun e => position < e.id.position || (position == e.id.position && ordinal < e.id.ordinal)

theorem wrong_recipient_mutation_exposed :
    (weakPublish applied 0 0).length = 3 ∧ publish applied 1 0 0 = [] := ⟨rfl,rfl⟩

theorem historical_reads_after_revoke : (publish revoked 0 0 0).length = 3 := rfl

theorem original_receipt_retry_after_revoke : receive revoked key0 11 0 1 =
    .retry ⟨11,0,1,.terminal .applied (some 1)⟩ := rfl

theorem current_observation_after_revoke_refused :
    readProjection revoked 0 ⟨⟨0,1,0⟩,.projection 0 ⟨0,1,true⟩⟩ = false := rfl

theorem positive_current_observation :
    readProjection applied 0 ⟨⟨0,1,0⟩,.projection 0 ⟨0,1,true⟩⟩ = true := rfl

theorem generation_change_invalidates_old_reference :
    readProjection controlled 0 ⟨⟨0,1,0⟩,.projection 0 ⟨0,0,true⟩⟩ = false := rfl

def recovery : RecoveryImage :=
  ⟨applied,1,applied.journal.drop 1,9,10,9,10,[],true⟩

theorem positive_recovery : recover recovery = some applied := rfl

theorem checkpoint_effect_corruption_refused :
    recover { recovery with checkpointEffects := [key0] } = none := rfl

theorem journal_gap_refused : recover { recovery with suffix := [] } = none := rfl

theorem release_rebinding_refused : recover { recovery with release := 12 } = none := rfl

theorem checkpoint_integrity_refused : recover { recovery with checkpointIntact := false } = none := rfl

theorem unknown_committed_candidate : AtomicStorage received applied applied .unknown := Or.inr rfl

theorem wrong_expected_position_refused : commit applied 1 1 [] = none := rfl

/-- Reusing zero for every ordinal creates duplicate identities even for distinct outputs. -/
def weakNumbered (realm : Realm) (position : Nat) (origins : List Origin) : List Event :=
  origins.map fun origin => ⟨⟨realm,position,0⟩,origin⟩

theorem duplicate_ordinal_mutation_exposed :
    ¬ ((weakNumbered 0 2 [.projection 0 ⟨0,1,true⟩,.projection 1 ⟨1,1,true⟩]).map (·.id)).Nodup := by
  decide

def weakApply (effects : List Key) (k : Key) : List Key := effects ++ [k]

theorem double_application_mutation_exposed :
    (weakApply (weakApply [] key0) key0).count key0 = 2 ∧
      commit applied 1 2 [.finish key0 .applied] = none := ⟨rfl,rfl⟩

end Aincrad.Durability.Connected
