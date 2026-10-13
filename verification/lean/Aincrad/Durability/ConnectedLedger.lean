import Aincrad.Durability.ConnectedSources

namespace Aincrad.Durability.Connected

def LedgerBound (before : List Key) (p : Prepared) : Prop :=
  p.tables.effects = before ++ p.emissions.filterMap Origin.appliedKey

theorem finish_ledger (before : List Key) (p next : Prepared) (k : Key) (r : Request) (outcome : Terminal)
    (valid : LedgerBound before p) (h : finish p k r outcome = some next) : LedgerBound before next := by
  cases order : pendingOrder r.stage with
  | none => simp [finish,order] at h
  | some n =>
    by_cases applied : outcome = .applied
    · by_cases blocked : n = none ∨ authorized p.tables k.principal r.actor r.generation = false ∨ k ∈ p.tables.effects
      · simp [finish,order,applied,blocked] at h
      · simp [finish,order,applied,blocked] at h
        cases h
        simpa [LedgerBound,emitReceipt,Origin.appliedKey,List.append_assoc] using congrArg (· ++ [k]) valid
    · by_cases blocked : outcome = .superseded ∧ n = none
      · simp [finish,order,applied,blocked] at h
      · simp [finish,order,applied,blocked] at h
        cases h
        cases outcome <;> simp_all [LedgerBound,emitReceipt,setRequest,List.filterMap_cons,List.filterMap_nil,Origin.appliedKey]

theorem execute_ledger (before : List Key) (realm : Realm) (p next : Prepared) (op : Operation)
    (valid : LedgerBound before p) (h : execute realm p op = some next) : LedgerBound before next := by
  cases op with
  | accept k =>
    by_cases scope : k.realm = realm
    · cases request : p.tables.requests k with
      | none => simp [execute,scope,request] at h
      | some r =>
        by_cases received : r.stage = .received
        · simp [execute,scope,request,received] at h
          cases h
          simpa [LedgerBound,emitReceipt,setRequest,List.filterMap_cons,List.filterMap_nil,Origin.appliedKey] using valid
        · simp [execute,scope,request,received] at h
    · simp [execute,scope] at h
  | finish k outcome =>
    by_cases scope : k.realm = realm
    · cases request : p.tables.requests k with
      | none => simp [execute,scope,request] at h
      | some r =>
        simp [execute,scope,request] at h
        exact finish_ledger before p next k r outcome valid h
    · simp [execute,scope] at h
  | control actor principal active =>
    simp [execute] at h
    cases h
    cases active <;> simpa [LedgerBound,List.filterMap_cons,List.filterMap_nil,Origin.appliedKey] using valid
  | project actor =>
    by_cases active : (p.tables.grants actor).active = true
    · simp [execute,active] at h
      cases h
      simpa [LedgerBound,List.filterMap_cons,List.filterMap_nil,Origin.appliedKey] using valid
    · simp [execute,active] at h

theorem prepare_ledger (before : List Key) (realm : Realm) (ops : List Operation) :
    ∀ p next, LedgerBound before p → prepare realm p ops = some next → LedgerBound before next := by
  induction ops with
  | nil => intro p next valid h; cases h; exact valid
  | cons op rest ih =>
    intro p next valid h
    cases step : execute realm p op with
    | none => simp [prepare,step] at h
    | some intermediate =>
      simp [prepare,step] at h
      exact ih intermediate next (execute_ledger before realm p intermediate op valid step) h

theorem reachable_ledger_bound (s : Store) (h : Reachable s) :
    s.tables.effects = s.journal.flatMap Record.appliedKeys := by
  induction h with
  | initial realm => rfl
  | receive s t k p a g _ inserted ih =>
    obtain ⟨_,_,_,journal,effects⟩ := receive_frame s t k p a g inserted
    rw [journal,effects]
    exact ih
  | commit s t e p ops _ committed ih =>
    obtain ⟨_,_,result,prepared,rfl⟩ := commit_candidate s t e p ops committed
    have ledger := prepare_ledger s.tables.effects s.realm ops ⟨s.tables,[]⟩ result (by simp [LedgerBound]) prepared
    simpa [LedgerBound,Record.appliedKeys,ih] using ledger
  | takeover s _ ih => exact ih

theorem committed_applications_once (s : Store) (reachable : Reachable s) (key : Key) :
    (s.journal.flatMap Record.appliedKeys).count key ≤ 1 := by
  rw [← reachable_ledger_bound s reachable]
  exact application_count_at_most_one s reachable key

theorem recovery_replays_effect_suffix (image : RecoveryImage) (s : Store)
    (recovered : recover image = some s) :
    s.tables.effects = image.checkpointEffects ++ image.suffix.flatMap Record.appliedKeys := by
  unfold recover at recovered
  split at recovered
  · rename_i accepted
    cases recovered
    exact accepted.2.2.2.2.2.2.2
  · contradiction

theorem atomic_validated_commit (before candidate actual : Store) (reply : Aincrad.Durability.Reply)
    (reachable : Reachable before) (epoch position : Nat) (ops : List Operation)
    (prepared : commit before epoch position ops = some candidate)
    (storage : AtomicStorage before candidate actual reply) : Reachable actual :=
  atomic_reachable before candidate actual reply reachable
    (Reachable.commit before candidate epoch position ops reachable prepared) storage

theorem atomic_committed_application_bound (before candidate actual : Store)
    (reply : Aincrad.Durability.Reply) (reachable : Reachable before)
    (epoch position : Nat) (ops : List Operation)
    (prepared : commit before epoch position ops = some candidate)
    (storage : AtomicStorage before candidate actual reply) (key : Key) :
    (actual.journal.flatMap Record.appliedKeys).count key ≤ 1 :=
  committed_applications_once actual
    (atomic_validated_commit before candidate actual reply reachable epoch position ops prepared storage) key

theorem atomic_publication_bound (before candidate actual : Store)
    (reply : Aincrad.Durability.Reply) (reachable : Reachable before)
    (epoch position : Nat) (ops : List Operation)
    (prepared : commit before epoch position ops = some candidate)
    (storage : AtomicStorage before candidate actual reply)
    (principal : Principal) (pos ord : Nat) (event : Event)
    (published : event ∈ publish actual principal pos ord) : CommittedOrigin actual event :=
  publication_has_commit_origin actual
    (atomic_validated_commit before candidate actual reply reachable epoch position ops prepared storage)
    principal pos ord event published

end Aincrad.Durability.Connected
