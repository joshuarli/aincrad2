import Aincrad.World.Economy

/-!
Commitment lifecycle (WLD-08). A commitment is a list of obligations, each pending
until one terminal settlement and unchanged after it; the commitment closes when none
is pending. Kept, broken, withdrawn and void are distinct terminal outcomes and
nothing here collapses them.
-/

namespace Aincrad.World

def Status.isTerminal : Status → Bool
  | .pending => false
  | _ => true

/-- Settle one obligation to `t`. Only a pending obligation changes: a second
settlement of the same identity changes nothing. -/
def Status.settle (s t : Status) : Status :=
  match s with
  | .pending => t
  | s => s

/-- Whether the settlement of `s` by `t` is the one that happened (the only one that
emits a receipt). -/
def Status.settles (s t : Status) : Bool :=
  match s with
  | .pending => t.isTerminal
  | _ => false

theorem settle_terminal (s t : Status) (h : s ≠ .pending) : s.settle t = s := by
  cases s <;> simp_all [Status.settle]

theorem settle_pending (t : Status) : Status.pending.settle t = t := rfl

/-- A second terminal settlement of the same obligation is refused: the outcome is
fixed by the first. -/
theorem settle_once (s t u : Status) (h : t ≠ .pending) :
    (s.settle t).settle u = s.settle t := by
  cases s <;> simp_all [Status.settle]

/-- The receipts one obligation emits over any sequence of settlement attempts. -/
def receipts : Status → List Status → Nat
  | _, [] => 0
  | s, t :: ts => (if s.settles t then 1 else 0) + receipts (s.settle t) ts

theorem receipts_terminal (s : Status) (h : s ≠ .pending) :
    ∀ ts : List Status, receipts s ts = 0 := by
  intro ts
  induction ts with
  | nil => rfl
  | cons t ts ih =>
    have hs : s.settles t = false := by cases s <;> simp_all [Status.settles]
    simp [receipts, hs, settle_terminal s t h, ih]

/-- At most one terminal settlement receipt per obligation identity, whatever the
sequence of attempts. -/
theorem receipts_le_one (s : Status) : ∀ ts : List Status, receipts s ts ≤ 1 := by
  intro ts
  by_cases hs : s = .pending
  · subst hs
    induction ts with
    | nil => simp [receipts]
    | cons t ts ih =>
      by_cases ht : t = .pending
      · subst ht; simp [receipts, Status.settles, Status.isTerminal, Status.settle]; exact ih
      · have : Status.pending.settle t = t := rfl
        have h0 := receipts_terminal t ht ts
        simp [receipts, this, h0]
        split <;> simp
  · rw [receipts_terminal s hs]; omega


/-! ### The commitment table -/

def settleAt (t : Status) (k : Nat) (os : List Obligation) : List Obligation :=
  os.mapIdx fun j o => if j = k then { o with status := o.status.settle t } else o

/-- Commitments and the membership duties tied to them. -/
def CommitmentsOk (w : World) : Prop :=
  (∀ c, c < w.nCommitments → (w.phase c).isTerminal = true → ∀ o ∈ w.obligations c, o.status ≠ .pending)
  ∧ (∀ p, p < w.nPlayers → ∀ g, w.member p = some g →
      ∃ c, w.memberPromise p = some c ∧ c < w.nCommitments ∧ w.phase c = .open_
        ∧ ∃ o ∈ w.obligations c, o.who = p ∧ o.duty = .membership g ∧ o.status = .pending)
  ∧ (∀ c, c < w.nCommitments → ∀ o ∈ w.obligations c, o.status = .pending →
      ∀ g, o.duty = .membership g → w.member o.who = some g)
  ∧ (∀ (c c' j j' : Nat) (o o' : Obligation), c < w.nCommitments → c' < w.nCommitments →
      (w.obligations c)[j]? = some o → (w.obligations c')[j']? = some o' →
      o.status = .pending → o'.status = .pending →
      (∀ g, o.duty = .membership g → ∀ g', o'.duty = .membership g' → o.who = o'.who → c = c' ∧ j = j'))

/-- The obligation is a live membership duty: settling it on its own would leave a
member with no standing commitment, so only leaving a band may settle it. -/
def World.liveMembership (w : World) (o : Obligation) : Bool :=
  match o.duty with
  | .membership g => w.member o.who == some g
  | .other => false

/-- Settle one obligation of one commitment. A settlement of an obligation that is
no longer pending is the identity (and emits nothing); a membership duty of a current
member is refused here. The commitment closes when none of its obligations is pending. -/
def World.settleObligation (w : World) (c k : Nat) (t : Status) : Option World :=
  if c < w.nCommitments ∧ k < (w.obligations c).length ∧ t ≠ .pending then
    match (w.obligations c)[k]? with
    | none => none
    | some o =>
      if o.status ≠ .pending then some w
      else if w.liveMembership o = true then none
      else
        let os := settleAt t k (w.obligations c)
        some { w with
          obligations := upd w.obligations c os
          phase := upd w.phase c (if os.all (fun o => o.status != .pending) then .closed else w.phase c) }
  else none


theorem mem_settleAt (t : Status) (k : Nat) (os : List Obligation) (o : Obligation)
    (h : o ∈ settleAt t k os) :
    ∃ (j : Nat) (hj : j < os.length),
      o = (if j = k then { os[j] with status := os[j].status.settle t } else os[j]) := by
  unfold settleAt at h
  obtain ⟨j, hj, e⟩ := List.mem_mapIdx.mp h
  exact ⟨j, hj, e.symm⟩

theorem length_settleAt (t : Status) (k : Nat) (os : List Obligation) :
    (settleAt t k os).length = os.length := by
  simp [settleAt]

theorem getElem?_settleAt_pending (t : Status) (ht : t ≠ .pending) (k j : Nat) (os : List Obligation)
    (o : Obligation) (h : (settleAt t k os)[j]? = some o) (hp : o.status = .pending) :
    os[j]? = some o := by
  unfold settleAt at h
  rw [List.getElem?_mapIdx] at h
  cases hos : os[j]? with
  | none => rw [hos] at h; simp at h
  | some o0 =>
    rw [hos] at h
    simp only [Option.map_some, Option.some.injEq] at h
    by_cases hjk : j = k
    · simp only [hjk, ite_true] at h
      subst h
      dsimp only at hp
      cases hs : o0.status <;> simp_all [Status.settle]
    · simp only [hjk, ite_false] at h
      rw [h]

/-- An obligation other than the settled slot survives settlement unchanged. -/
theorem mem_settleAt_of_ne (t : Status) (k : Nat) (os : List Obligation) (j : Nat) (hj : j < os.length)
    (hjk : j ≠ k) : os[j] ∈ settleAt t k os := by
  unfold settleAt
  refine List.mem_mapIdx.mpr ⟨j, hj, ?_⟩
  simp [hjk]

theorem settleObligation_ok (w w' : World) (c k : Nat) (t : Status) (hv : CommitmentsOk w)
    (h : w.settleObligation c k t = some w') : CommitmentsOk w' := by
  unfold World.settleObligation at h
  split at h
  · rename_i hg
    obtain ⟨hc, hk, ht⟩ := hg
    split at h
    · simp at h
    · rename_i o ho
      split at h
      · rename_i hs
        injection h with h; subst h; exact hv
      · rename_i hs
        split at h
        · simp at h
        · rename_i hl
          injection h with h
          subst h
          have hs' : o.status = .pending := by simpa using hs
          have hlive : w.liveMembership o = false := by simpa using hl
          obtain ⟨v1, v2, v3, v4⟩ := hv
          have hko : (w.obligations c)[k] = o := by
            have := List.getElem?_eq_getElem hk
            rw [this] at ho; injection ho
          refine ⟨?_, ?_, ?_, ?_⟩
          · intro c' hc' hph o' ho'
            by_cases hcc : c' = c
            · subst hcc
              simp only [upd_same] at hph ho'
              obtain ⟨j, hj, e⟩ := mem_settleAt t k _ o' ho'
              by_cases hall : (settleAt t k (w.obligations c')).all (fun o => o.status != .pending) = true
              · rw [List.all_eq_true] at hall
                have := hall o' ho'
                simpa using this
              · simp only [hall, ite_false] at hph
                have h0 := v1 c' hc' hph
                by_cases hjk : j = k
                · subst hjk
                  simp only [ite_true] at e
                  subst e
                  have hne := h0 _ (List.getElem_mem hj)
                  simp [Status.settle, hne]
                · simp only [hjk, ite_false] at e
                  subst e
                  exact h0 _ (List.getElem_mem hj)
            · simp only [upd_other _ _ _ _ hcc] at hph ho'
              exact v1 c' hc' hph o' ho'
          · intro p hp g hmg
            obtain ⟨c0, hpc, hc0, hph0, o0, ho0, hw0, hd0, hs0⟩ := v2 p hp g hmg
            have hnotk : ∀ (hj : c0 = c), ∃ j, ∃ hj' : j < (w.obligations c0).length, j ≠ k ∧ (w.obligations c0)[j] = o0 := by
              intro hj
              subst hj
              obtain ⟨j, hj', e⟩ := List.getElem_of_mem ho0
              refine ⟨j, hj', ?_, e⟩
              intro hjk; subst hjk
              rw [hko] at e; subst e
              have : w.liveMembership o = true := by simp [World.liveMembership, hd0, hw0]; exact hmg
              rw [hlive] at this; cases this
            refine ⟨c0, hpc, hc0, ?_, ?_⟩
            · by_cases hcc : c0 = c
              · obtain ⟨j, hj', hjk, e⟩ := hnotk hcc
                subst hcc
                simp only [upd_same]
                have hmem : o0 ∈ settleAt t k (w.obligations c0) := by
                  rw [← e]; exact mem_settleAt_of_ne t k _ j hj' hjk
                have : ¬ ((settleAt t k (w.obligations c0)).all (fun o => o.status != .pending) = true) := by
                  rw [List.all_eq_true]
                  intro hall
                  have := hall o0 hmem
                  simp [hs0] at this
                simp only [this, ite_false]; exact hph0
              · simp only [upd_other _ _ _ _ hcc]; exact hph0
            · by_cases hcc : c0 = c
              · obtain ⟨j, hj', hjk, e⟩ := hnotk hcc
                subst hcc
                simp only [upd_same]
                refine ⟨o0, ?_, hw0, hd0, hs0⟩
                rw [← e]; exact mem_settleAt_of_ne t k _ j hj' hjk
              · simp only [upd_other _ _ _ _ hcc]; exact ⟨o0, ho0, hw0, hd0, hs0⟩
          · intro c' hc' o' ho' hp' g hdg
            by_cases hcc : c' = c
            · subst hcc
              simp only [upd_same] at ho'
              obtain ⟨j, hj, e⟩ := mem_settleAt t k _ o' ho'
              by_cases hjk : j = k
              · subst hjk
                simp only [ite_true] at e
                subst e
                dsimp only at hp' hdg
                have hh : (w.obligations c')[j].status = .pending := by
                  refine Classical.byContradiction fun hn => ?_
                  simp [Status.settle, settle_terminal _ _ hn] at hp'
                  exact hn hp'
                simp [Status.settle, hh] at hp'
                exact absurd hp' ht
              · simp only [hjk, ite_false] at e
                subst e
                exact v3 c' hc' _ (List.getElem_mem hj) hp' g hdg
            · simp only [upd_other _ _ _ _ hcc] at ho'
              exact v3 c' hc' o' ho' hp' g hdg
          · intro c1 c2 j1 j2 o1 o2 hc1 hc2 h1 h2 p1 p2 g1 d1 g2 d2 hw
            have pick : ∀ (cx jx : Nat) (ox : Obligation),
                (upd w.obligations c (settleAt t k (w.obligations c)) cx)[jx]? = some ox →
                ox.status = .pending → (w.obligations cx)[jx]? = some ox := by
              intro cx jx ox hx px
              by_cases hcx : cx = c
              · subst hcx
                simp only [upd_same] at hx
                exact getElem?_settleAt_pending t ht k jx _ ox hx px
              · simp only [upd_other _ _ _ _ hcx] at hx
                exact hx
            exact v4 c1 c2 j1 j2 o1 o2 hc1 hc2 (pick c1 j1 o1 h1 p1) (pick c2 j2 o2 h2 p2) p1 p2 g1 d1 g2 d2 hw
  · simp at h


/-! ### Phases -/

/-- The allowed phase moves of one commitment: a proposal is accepted, declined or
lapses; an accepted commitment closes when none of its duties is pending. -/
def Phase.step : Phase → Phase → Prop
  | .proposed, .open_ => True
  | .proposed, .refused => True
  | .proposed, .expired => True
  | .open_, .closed => True
  | _, _ => False

/-- A terminal phase is final. -/
theorem terminal_absorbing (p q : Phase) (h : p.isTerminal = true) : ¬ p.step q := by
  cases p <;> simp_all [Phase.isTerminal, Phase.step]

/-- Declined, expired and closed are three distinct terminal phases. -/
theorem terminal_phases_distinct :
    Phase.refused ≠ Phase.expired ∧ Phase.expired ≠ Phase.closed ∧ Phase.refused ≠ Phase.closed := by
  decide

/-- Refuse or let lapse a proposal: the commitment ends and its duties are void. -/
def World.endProposal (w : World) (c : Nat) (to : Phase) : Option World :=
  if c < w.nCommitments ∧ w.phase c = .proposed ∧ (to = .refused ∨ to = .expired) then
    some { w with
      phase := upd w.phase c to
      obligations := upd w.obligations c ((w.obligations c).map fun o => { o with status := .void }) }
  else none

theorem endProposal_commitments (w w' : World) (c : Nat) (to : Phase) (hv : CommitmentsOk w)
    (hm : w.endProposal c to = some w') : CommitmentsOk w' := by
  unfold World.endProposal at hm
  split at hm
  · rename_i hg
    obtain ⟨hc, hph, hto⟩ := hg
    injection hm with hm; subst hm
    obtain ⟨v1, v2, v3, v4⟩ := hv
    have hterm : to.isTerminal = true := by rcases hto with h | h <;> subst h <;> rfl
    refine ⟨?_, ?_, ?_, ?_⟩
    · intro c' hc' hp o' ho'
      by_cases hcc : c' = c
      · subst hcc
        simp only [upd_same] at ho'
        obtain ⟨o0, _, e⟩ := List.mem_map.mp ho'
        subst e; simp
      · simp only [upd_other _ _ _ _ hcc] at hp ho'
        exact v1 c' hc' hp o' ho'
    · intro q hq g hmg
      obtain ⟨c0, h0, h1, h2, o0, ho0, hw0, hd0, hs0⟩ := v2 q hq g hmg
      have hcc : c0 ≠ c := by
        intro e; subst e; rw [hph] at h2; cases h2
      refine ⟨c0, h0, h1, ?_, o0, ?_, hw0, hd0, hs0⟩
      · simp only [upd_other _ _ _ _ hcc]; exact h2
      · simp only [upd_other _ _ _ _ hcc]; exact ho0
    · intro c' hc' o' ho' hp g hd
      by_cases hcc : c' = c
      · subst hcc
        simp only [upd_same] at ho'
        obtain ⟨o0, _, e⟩ := List.mem_map.mp ho'
        subst e; simp at hp
      · simp only [upd_other _ _ _ _ hcc] at ho'
        exact v3 c' hc' o' ho' hp g hd
    · intro c1 c2 j1 j2 o1 o2 hc1 hc2 h1 h2 p1 p2 g1 d1 g2 d2 hw
      have back : ∀ (cx jx : Nat) (ox : Obligation),
          (upd w.obligations c ((w.obligations c).map fun o => { o with status := .void }) cx)[jx]? = some ox →
          ox.status = .pending → (w.obligations cx)[jx]? = some ox := by
        intro cx jx ox hx px
        by_cases hcx : cx = c
        · subst hcx
          simp only [upd_same] at hx
          rw [List.getElem?_map] at hx
          cases hh : (w.obligations cx)[jx]? with
          | none => rw [hh] at hx; simp at hx
          | some o0 => rw [hh] at hx; simp at hx; subst hx; simp at px
        · simp only [upd_other _ _ _ _ hcx] at hx; exact hx
      exact v4 c1 c2 j1 j2 o1 o2 hc1 hc2 (back c1 j1 o1 h1 p1) (back c2 j2 o2 h2 p2) p1 p2 g1 d1 g2 d2 hw
  · simp at hm

end Aincrad.World
