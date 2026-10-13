namespace Aincrad.Durability

structure RequestKey where
  realm : Nat
  principal : Nat
  request : Nat
  deriving DecidableEq, Repr

structure Request where
  key : RequestKey
  payload : Nat
  applied : Bool
  deriving DecidableEq, Repr

structure Output where
  position : Nat
  ordinal : Nat
  principal : Nat
  actor : Nat
  generation : Nat
  deriving DecidableEq, Repr

structure Durable where
  epoch : Nat
  position : Nat
  journal : List Nat
  requests : List Request
  outputs : List Output
  deriving DecidableEq, Repr

/-- Positions are counted from the checkpoint boundary, represented here by zero. -/
def Contiguous (s : Durable) : Prop := s.journal = List.range' 1 s.position

/-- One serialized authoritative transaction installs the journal, receipts and outbox together.
Storage isolation, WAL durability and response transport are assumptions of this boundary. -/
def commit (s : Durable) (epoch expected : Nat) (outputs : List Output) : Option Durable :=
  if epoch = s.epoch ∧ expected = s.position then
    some { s with
      position := s.position + 1
      journal := s.journal ++ [s.position + 1]
      outputs := s.outputs ++ outputs.map (fun o => { o with position := s.position + 1 }) }
  else none

theorem commit_fence (s t : Durable) (e p : Nat) (os : List Output)
    (h : commit s e p os = some t) : e = s.epoch ∧ p = s.position := by
  simp only [commit] at h
  split at h
  · assumption
  · contradiction

theorem commit_next (s t : Durable) (e p : Nat) (os : List Output)
    (h : commit s e p os = some t) : t.position = s.position + 1 := by
  simp only [commit] at h
  split at h
  · cases h; rfl
  · contradiction

theorem commit_contiguous (s t : Durable) (e p : Nat) (os : List Output)
    (valid : Contiguous s) (h : commit s e p os = some t) : Contiguous t := by
  simp only [commit] at h
  split at h
  · cases h
    unfold Contiguous at *
    rw [valid]
    simpa [Nat.add_comm] using (List.range'_append_1 (s := 1) (m := s.position) (n := 1))
  · contradiction

def takeover (s : Durable) : Durable := { s with epoch := s.epoch + 1 }

theorem stale_writer_rejected (s : Durable) (os : List Output) :
    commit (takeover s) s.epoch s.position os = none := by
  simp [commit, takeover]

/-- The payload denotes canonical bytes, assuming collision-free payload identity in this model. -/
inductive Admission where
  | inserted (requests : List Request)
  | retry (original : Request)
  | conflict
  deriving DecidableEq, Repr

def admit (rs : List Request) (key : RequestKey) (payload : Nat) : Admission :=
  match rs.find? (fun r => r.key == key) with
  | none => .inserted (rs ++ [⟨key, payload, false⟩])
  | some r => if r.payload = payload then .retry r else .conflict

theorem admit_retry (r : Request) (rest : List Request) :
    admit (r :: rest) r.key r.payload = .retry r := by
  simp [admit]

theorem admit_conflict (r : Request) (rest : List Request) (p : Nat)
    (h : r.payload ≠ p) : admit (r :: rest) r.key p = .conflict := by
  simp [admit, h]

/-- A committed application changes a previously unapplied durable request once. -/
def applyRequest (r : Request) : Option Request :=
  if r.applied then none else some { r with applied := true }

theorem application_once (r t : Request) (h : applyRequest r = some t) :
    applyRequest t = none := by
  simp only [applyRequest] at h
  split at h
  · contradiction
  · cases h; rfl

theorem admission_is_not_application (k : RequestKey) (p : Nat) :
    admit [] k p = .inserted [⟨k, p, false⟩] := rfl

inductive Reply where
  | acknowledged
  | rolledBack
  | unknown
  deriving DecidableEq, Repr

/-- A lost response permits either atomic durable outcome. It never establishes rollback. -/
def AtomicStorage (before candidate actual : Durable) (reply : Reply) : Prop :=
  match reply with
  | .acknowledged => actual = candidate
  | .rolledBack => actual = before
  | .unknown => actual = before ∨ actual = candidate

theorem acknowledged_committed (b c a : Durable) (h : AtomicStorage b c a .acknowledged) :
    a = c := h

theorem unknown_atomic (b c a : Durable) (h : AtomicStorage b c a .unknown) :
    a = b ∨ a = c := h

theorem unknown_can_commit (b c : Durable) : AtomicStorage b c c .unknown := Or.inr rfl

/-- Publication reads durable outbox entries. Delivery acknowledgement does not remove history. -/
def publish (s : Durable) (principal : Nat) (position ordinal : Nat) : List Output :=
  s.outputs.filter fun o => o.principal == principal &&
    (position < o.position || (position == o.position && ordinal < o.ordinal))

theorem publication_committed (s : Durable) (p pos ord : Nat) (o : Output)
    (h : o ∈ publish s p pos ord) : o ∈ s.outputs := (List.mem_filter.mp h).1

theorem publication_recipient (s : Durable) (p pos ord : Nat) (o : Output)
    (h : o ∈ publish s p pos ord) : o.principal = p := by
  have hb := (List.mem_filter.mp h).2
  simp only [Bool.and_eq_true, beq_iff_eq] at hb
  exact hb.1

structure Gateway where
  durable : Durable
  delivered : List (Nat × Nat)
  deriving DecidableEq, Repr

def acknowledge (g : Gateway) (o : Output) : Gateway :=
  { g with delivered := g.delivered ++ [(o.position, o.ordinal)] }

def clientCursor (g : Gateway) (p pos ord : Nat) : List Output :=
  publish g.durable p pos ord

theorem acknowledgement_preserves_client_history (g : Gateway) (o : Output) (p pos ord : Nat) :
    clientCursor (acknowledge g o) p pos ord = clientCursor g p pos ord := rfl

structure Grant where
  principal : Nat
  actor : Nat
  generation : Nat
  active : Bool
  deriving DecidableEq, Repr

/-- A projection reference remains historical after revocation; reading current state requires
a currently active matching grant. Cursor reads alone do not grant observation authority. -/
def canObserve (g : Grant) (p actor gen : Nat) : Bool :=
  g.active && g.principal == p && g.actor == actor && g.generation == gen

theorem revoked_cannot_observe (g : Grant) (p a n : Nat) :
    canObserve { g with active := false } p a n = false := rfl

theorem observation_generation (g : Grant) (p a n : Nat)
    (h : canObserve g p a n = true) : g.generation = n := by
  simp only [canObserve, Bool.and_eq_true, beq_iff_eq] at h
  exact h.2

theorem observation_principal_actor (g : Grant) (p a n : Nat)
    (h : canObserve g p a n = true) : g.principal = p ∧ g.actor = a := by
  simp only [canObserve, Bool.and_eq_true, beq_iff_eq] at h
  exact ⟨h.1.1.2, h.1.2⟩

def initial : Durable := ⟨1, 0, [], [], []⟩
def witnessOutput : Output := ⟨0, 0, 7, 2, 3⟩

theorem positive_commit : commit initial 1 0 [witnessOutput] =
    some ⟨1, 1, [1], [], [⟨1, 0, 7, 2, 3⟩]⟩ := rfl

theorem positive_application : applyRequest ⟨⟨1, 7, 9⟩, 11, false⟩ =
    some ⟨⟨1, 7, 9⟩, 11, true⟩ := rfl

theorem positive_scoped_identity : admit [⟨⟨1, 7, 9⟩, 11, false⟩] ⟨1, 8, 9⟩ 12 =
    .inserted [⟨⟨1, 7, 9⟩, 11, false⟩, ⟨⟨1, 8, 9⟩, 12, false⟩] := rfl

theorem conflict_control : admit [⟨⟨1, 7, 9⟩, 11, false⟩] ⟨1, 7, 9⟩ 12 =
    .conflict := rfl

theorem positive_observation : canObserve ⟨7, 2, 3, true⟩ 7 2 3 = true := rfl

/-- Removing epoch comparison lets a fenced owner commit: this is the weakened rule. -/
def weakCommit (s : Durable) (expected : Nat) : Bool := expected == s.position

theorem weak_fence_counterexample : weakCommit (takeover initial) 0 = true ∧
    commit (takeover initial) 1 0 [] = none := by decide

theorem unknown_not_rollback : ¬ (∀ b c a, AtomicStorage b c a .unknown → a = b) := by
  intro h
  have bad := h initial { initial with position := 1 } { initial with position := 1 } (Or.inr rfl)
  have := congrArg Durable.position bad
  contradiction

theorem wrong_recipient_counterexample : publish
    { initial with outputs := [witnessOutput] } 8 0 0 = [] := rfl

theorem stale_generation_counterexample : canObserve ⟨7, 2, 4, true⟩ 7 2 3 = false := rfl

end Aincrad.Durability
