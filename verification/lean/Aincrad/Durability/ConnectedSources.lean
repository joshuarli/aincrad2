import Aincrad.Durability.ConnectedPublication

namespace Aincrad.Durability.Connected

def Origin.bound : Origin → Bool
  | .receipt _ before after => before.payload == after.payload &&
      before.actor == after.actor && before.generation == after.generation
  | .projection _ grant => grant.active

def SourcesBound (p : Prepared) : Prop := p.emissions.all Origin.bound = true

theorem finish_sources (p next : Prepared) (k : Key) (r : Request) (outcome : Terminal)
    (valid : SourcesBound p) (h : finish p k r outcome = some next) : SourcesBound next := by
  cases order : pendingOrder r.stage with
  | none => simp [finish,order] at h
  | some n =>
    by_cases applied : outcome = .applied
    · by_cases blocked : n = none ∨ authorized p.tables k.principal r.actor r.generation = false ∨ k ∈ p.tables.effects
      · simp [finish,order,applied,blocked] at h
      · simp [finish,order,applied,blocked] at h
        cases h
        simpa [SourcesBound,emitReceipt,Origin.bound] using valid
    · by_cases blocked : outcome = .superseded ∧ n = none
      · simp [finish,order,applied,blocked] at h
      · simp [finish,order,applied,blocked] at h
        cases h
        simpa [SourcesBound,emitReceipt,Origin.bound] using valid

theorem execute_sources (realm : Realm) (p next : Prepared) (op : Operation)
    (valid : SourcesBound p) (h : execute realm p op = some next) : SourcesBound next := by
  cases op with
  | accept k =>
    by_cases scope : k.realm = realm
    · cases request : p.tables.requests k with
      | none => simp [execute,scope,request] at h
      | some r =>
        by_cases received : r.stage = .received
        · simp [execute,scope,request,received] at h
          cases h
          simpa [SourcesBound,emitReceipt,Origin.bound] using valid
        · simp [execute,scope,request,received] at h
    · simp [execute,scope] at h
  | finish k outcome =>
    by_cases scope : k.realm = realm
    · cases request : p.tables.requests k with
      | none => simp [execute,scope,request] at h
      | some r =>
        simp [execute,scope,request] at h
        exact finish_sources p next k r outcome valid h
    · simp [execute,scope] at h
  | control actor principal active =>
    simp [execute] at h
    cases h
    cases active <;> simpa [SourcesBound,Origin.bound] using valid
  | project actor =>
    by_cases active : (p.tables.grants actor).active = true
    · simp [execute,active] at h
      cases h
      simpa [SourcesBound,Origin.bound,active] using valid
    · simp [execute,active] at h

theorem prepare_sources (realm : Realm) (ops : List Operation) :
    ∀ p next, SourcesBound p → prepare realm p ops = some next → SourcesBound next := by
  induction ops with
  | nil => intro p next valid h; cases h; exact valid
  | cons op rest ih =>
    intro p next valid h
    cases step : execute realm p op with
    | none => simp [prepare,step] at h
    | some intermediate =>
      simp [prepare,step] at h
      exact ih intermediate next (execute_sources realm p intermediate op valid step) h

theorem committed_record_sources (realm : Realm) (r : Record)
    (valid : RecordValidated realm r) : SourcesBound r.result :=
  prepare_sources realm r.operations ⟨r.before,[]⟩ r.result (by rfl) valid

theorem publication_bound_to_source (s : Store) (reachable : Reachable s)
    (p : Principal) (pos ord : Nat) (event : Event) (h : event ∈ publish s p pos ord) :
    event.origin.bound = true := by
  obtain ⟨r,_,validated,member⟩ := publication_has_commit_origin s reachable p pos ord event h
  obtain ⟨i,rfl⟩ := List.mem_ofFn.mp member
  have all := committed_record_sources s.realm r validated
  exact List.all_eq_true.mp all _ (List.getElem_mem i.isLt)

theorem emission_projection_authority (realm : Realm) (p next : Prepared) (actor : Actor)
    (h : execute realm p (.project actor) = some next) :
    (p.tables.grants actor).active = true ∧
      next.emissions = p.emissions ++ [.projection actor (p.tables.grants actor)] := by
  by_cases active : (p.tables.grants actor).active = true
  · simp [execute,active] at h
    cases h
    exact ⟨active,rfl⟩
  · simp [execute,active] at h

end Aincrad.Durability.Connected
