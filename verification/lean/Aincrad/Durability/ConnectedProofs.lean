import Aincrad.Durability.Connected

namespace Aincrad.Durability.Connected

theorem commit_candidate (s t : Store) (epoch position : Nat) (ops : List Operation)
    (h : commit s epoch position ops = some t) :
    epoch = s.epoch ∧ position = s.position ∧ ∃ result,
      prepare s.realm ⟨s.tables, []⟩ ops = some result ∧
      t = { s with
        position := s.position + 1
        tables := result.tables
        journal := s.journal ++ [⟨s.position + 1, s.epoch, s.tables, ops, result⟩] } := by
  by_cases he : epoch = s.epoch
  · by_cases hp : position = s.position
    · cases hr : prepare s.realm ⟨s.tables, []⟩ ops with
      | none => simp [commit, he, hp, hr] at h
      | some result =>
        simp [commit, he, hp, hr] at h
        exact ⟨he, hp, result, rfl, h.symm⟩
    · simp [commit, he, hp] at h
  · simp [commit, he] at h

theorem receive_frame (s t : Store) (k : Key) (p : Nat) (a : Actor) (g : Nat)
    (h : receive s k p a g = .inserted t) :
    t.realm = s.realm ∧ t.epoch = s.epoch ∧ t.position = s.position ∧
      t.journal = s.journal ∧ t.tables.effects = s.tables.effects := by
  unfold receive at h
  split at h
  · contradiction
  · split at h
    · split at h <;> contradiction
    · split at h
      · cases h; exact ⟨rfl,rfl,rfl,rfl,rfl⟩
      · contradiction

theorem commit_journal_validated (s t : Store) (e p : Nat) (ops : List Operation)
    (valid : JournalValidated s) (h : commit s e p ops = some t) : JournalValidated t := by
  obtain ⟨_,_,result,prepared,rfl⟩ := commit_candidate s t e p ops h
  intro record member
  simp only [List.mem_append, List.mem_singleton] at member
  cases member with
  | inl old => exact valid record old
  | inr new => subst record; exact prepared

theorem commit_contiguous (s t : Store) (e p : Nat) (ops : List Operation)
    (valid : Contiguous s) (h : commit s e p ops = some t) : Contiguous t := by
  obtain ⟨_,_,result,_,rfl⟩ := commit_candidate s t e p ops h
  unfold Contiguous at *
  simp only [List.map_append, List.map_cons, List.map_nil]
  rw [valid]
  simpa [Nat.add_comm] using (List.range'_append_1 (s := 1) (m := s.position) (n := 1))

theorem reachable_journal (s : Store) (h : Reachable s) : JournalValidated s := by
  induction h with
  | initial realm => simp [JournalValidated, initial]
  | receive s t k p a g _ inserted ih =>
    obtain ⟨realm,_,_,journal,_⟩ := receive_frame s t k p a g inserted
    intro r hr
    rw [journal] at hr
    rw [realm]
    exact ih r hr
  | commit s t e p ops _ committed ih => exact commit_journal_validated s t e p ops ih committed
  | takeover s _ ih => exact ih

theorem reachable_contiguous (s : Store) (h : Reachable s) : Contiguous s := by
  induction h with
  | initial realm => rfl
  | receive s t k p a g _ inserted ih =>
    obtain ⟨_,_,position,journal,_⟩ := receive_frame s t k p a g inserted
    unfold Contiguous at *
    rw [journal,position]
    exact ih
  | commit s t e p ops _ committed ih => exact commit_contiguous s t e p ops ih committed
  | takeover s _ ih => exact ih

theorem publication_has_commit_origin (s : Store) (reachable : Reachable s)
    (p : Principal) (position ordinal : Nat) (event : Event)
    (member : event ∈ publish s p position ordinal) : CommittedOrigin s event := by
  have stored := (List.mem_filter.mp member).1
  obtain ⟨record,recordMem,eventMem⟩ := List.mem_flatMap.mp stored
  exact ⟨record,recordMem,reachable_journal s reachable record recordMem,eventMem⟩

theorem publication_recipient (s : Store) (p : Principal) (pos ord : Nat) (e : Event)
    (h : e ∈ publish s p pos ord) : e.origin.recipient = p := by
  have filter := (List.mem_filter.mp h).2
  simp only [Bool.and_eq_true, beq_iff_eq] at filter
  exact filter.1

theorem numbered_ids_unique (realm : Realm) (position : Nat) (origins : List Origin) :
    ((numbered realm position origins).map (·.id)).Nodup := by
  apply List.nodup_iff_eq_of_getElem_eq.mpr
  intro i j hi hj same
  simp only [numbered,List.length_map,List.length_ofFn] at hi hj
  have ordinal := congrArg EventId.ordinal same
  simpa [numbered] using ordinal

theorem stale_writer_refused (s : Store) (ops : List Operation) :
    commit (takeover s) s.epoch s.position ops = none := by
  simp [commit,takeover]

theorem atomic_reachable (before candidate actual : Store) (reply : Aincrad.Durability.Reply)
    (hb : Reachable before) (hc : Reachable candidate)
    (storage : AtomicStorage before candidate actual reply) : Reachable actual := by
  cases reply with
  | acknowledged => subst actual; exact hc
  | rolledBack => subst actual; exact hb
  | unknown => cases storage with
    | inl h => subst actual; exact hb
    | inr h => subst actual; exact hc

theorem recovery_retains_history (image : RecoveryImage) (restored : Store)
    (h : recover image = some restored) :
    restored = image.stored ∧ outbox restored = outbox image.stored ∧
      restored.tables.requests = image.stored.tables.requests := by
  unfold recover at h
  split at h
  · cases h; exact ⟨rfl,rfl,rfl⟩
  · contradiction

theorem wrong_recovery_build_refused (image : RecoveryImage)
    (wrong : image.build ≠ image.requiredBuild) : recover image = none := by
  simp [recover,wrong]

theorem revoked_projection_refused (s : Store) (p : Principal) (a : Actor) (g : Grant)
    (revoked : (s.tables.grants a).active = false) :
    readProjection s p ⟨⟨s.realm,1,0⟩,.projection a g⟩ = false := by
  simp [readProjection,authorized,revoked]

end Aincrad.Durability.Connected
