import Aincrad.Durability.ConnectedProofs

namespace Aincrad.Durability.Connected

theorem finish_effects (p next : Prepared) (k : Key) (r : Request) (outcome : Terminal)
    (h : finish p k r outcome = some next) :
    next.tables.effects = p.tables.effects ∨
      (k ∉ p.tables.effects ∧ next.tables.effects = p.tables.effects ++ [k]) := by
  cases order : pendingOrder r.stage with
  | none => simp [finish,order] at h
  | some n =>
    by_cases applied : outcome = .applied
    · by_cases blocked : n = none ∨ authorized p.tables k.principal r.actor r.generation = false ∨ k ∈ p.tables.effects
      · simp [finish,order,applied,blocked] at h
      · simp [finish,order,applied,blocked] at h
        cases h
        exact Or.inr ⟨fun member => blocked (Or.inr (Or.inr member)),rfl⟩
    · by_cases blocked : outcome = .superseded ∧ n = none
      · simp [finish,order,applied,blocked] at h
      · simp [finish,order,applied,blocked] at h
        cases h
        exact Or.inl rfl

theorem finish_nodup (p next : Prepared) (k : Key) (r : Request) (outcome : Terminal)
    (valid : p.tables.effects.Nodup) (h : finish p k r outcome = some next) :
    next.tables.effects.Nodup := by
  cases finish_effects p next k r outcome h with
  | inl same => rw [same]; exact valid
  | inr added =>
    rw [added.2]
    apply List.nodup_append.mpr
    refine ⟨valid,by simp,?_⟩
    intro a member b singleton
    simp only [List.mem_singleton] at singleton
    subst b
    intro equal
    subst a
    exact added.1 member

theorem execute_nodup (realm : Realm) (p next : Prepared) (op : Operation)
    (valid : p.tables.effects.Nodup) (h : execute realm p op = some next) :
    next.tables.effects.Nodup := by
  cases op with
  | accept k =>
    by_cases scope : k.realm = realm
    · cases request : p.tables.requests k with
      | none => simp [execute,scope,request] at h
      | some r =>
        by_cases received : r.stage = .received
        · simp [execute,scope,request,received] at h
          cases h; exact valid
        · simp [execute,scope,request,received] at h
    · simp [execute,scope] at h
  | finish k outcome =>
    by_cases scope : k.realm = realm
    · cases request : p.tables.requests k with
      | none => simp [execute,scope,request] at h
      | some r =>
        simp [execute,scope,request] at h
        exact finish_nodup p next k r outcome valid h
    · simp [execute,scope] at h
  | control actor principal active =>
    simp [execute] at h
    cases h; exact valid
  | project actor =>
    by_cases active : (p.tables.grants actor).active = true
    · simp [execute,active] at h
      cases h; exact valid
    · simp [execute,active] at h

theorem prepare_nodup (realm : Realm) (ops : List Operation) :
    ∀ p next, p.tables.effects.Nodup → prepare realm p ops = some next → next.tables.effects.Nodup := by
  induction ops with
  | nil => intro p next valid h; cases h; exact valid
  | cons op rest ih =>
    intro p next valid h
    cases step : execute realm p op with
    | none => simp [prepare,step] at h
    | some intermediate =>
      simp [prepare,step] at h
      exact ih intermediate next (execute_nodup realm p intermediate op valid step) h

theorem reachable_applications_once (s : Store) (h : Reachable s) : s.tables.effects.Nodup := by
  induction h with
  | initial realm => simp [initial]
  | receive s t k p a g _ inserted ih =>
    rw [(receive_frame s t k p a g inserted).2.2.2.2]
    exact ih
  | commit s t e p ops _ committed ih =>
    obtain ⟨_,_,result,prepared,rfl⟩ := commit_candidate s t e p ops committed
    exact prepare_nodup s.realm ops ⟨s.tables,[]⟩ result ih prepared
  | takeover s _ ih => exact ih

theorem application_count_at_most_one (s : Store) (reachable : Reachable s) (key : Key) :
    s.tables.effects.count key ≤ 1 :=
  List.nodup_iff_count.mp (reachable_applications_once s reachable) key

theorem recovered_application_count (image : RecoveryImage) (s : Store)
    (reachable : Reachable image.stored) (recovered : recover image = some s) (key : Key) :
    s.tables.effects.count key ≤ 1 := by
  rw [(recovery_retains_history image s recovered).1]
  exact application_count_at_most_one image.stored reachable key

end Aincrad.Durability.Connected
