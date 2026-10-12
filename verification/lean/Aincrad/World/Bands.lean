import Aincrad.World.Effects

/-!
Membership (WLD-09): joining a band needs a living person who is in no band, a band
with room, and an open commitment that records the new duty; leaving settles exactly
that duty. Forced removal (a death) is not consent: it is a separate effect that
settles the duty as void.
-/

namespace Aincrad.World

/-- The position of `p`'s pending membership duty in a commitment's obligations. -/
def World.dutyIndex (w : World) (c p g : Nat) : Option Nat :=
  (w.obligations c).findIdx? fun o => o.who == p && o.duty == .membership g && o.status == .pending

/-- Admit `p` to an existing band under the open commitment `c`. Explicit agreement is
the caller's: this primitive only checks eligibility and capacity. -/
def World.joinBand (w : World) (p g c : Nat) : Option World :=
  if p < w.nPlayers ∧ w.alive p = true ∧ w.member p = none ∧ g < w.nGroups
      ∧ w.dissolved g = false ∧ w.roster g ≠ [] ∧ (w.roster g).length < w.rules.capacity
      ∧ c < w.nCommitments ∧ w.phase c = .open_ then
    some { w with
      roster := upd w.roster g (insertAsc p (w.roster g))
      member := upd w.member p (some g)
      memberPromise := upd w.memberPromise p (some c)
      obligations := upd w.obligations c (w.obligations c ++ [⟨p, .membership g, .pending⟩]) }
  else none

theorem getElem?_snoc {α : Type} (l : List α) (x y : α) (j : Nat) (h : (l ++ [x])[j]? = some y) :
    (j < l.length ∧ l[j]? = some y) ∨ (j = l.length ∧ y = x) := by
  by_cases hj : j < l.length
  · left
    rw [List.getElem?_append_left hj] at h
    exact ⟨hj, h⟩
  · right
    rw [List.getElem?_append_right (by omega)] at h
    have hj0 : j - l.length = 0 := by
      cases hk : j - l.length with
      | zero => rfl
      | succ n => rw [hk] at h; simp at h
    rw [hj0] at h
    simp at h
    exact ⟨by omega, h.symm⟩

theorem joinBand_valid (w w' : World) (p g c : Nat) (hv : Valid w)
    (hm : w.joinBand p g c = some w') : Valid w' := by
  unfold World.joinBand at hm
  split at hm
  · rename_i hg
    obtain ⟨hp, hal, hmem, hgn, hdis, hne, hcap, hc, hph⟩ := hg
    injection hm with hm; subst hm
    obtain ⟨m, v1, v2, v3, v4, v5, v6⟩ := hv
    obtain ⟨g1, g2⟩ := v4
    obtain ⟨c1, c2, c3, c4⟩ := v5
    have hnot : p ∉ w.roster g := by
      intro hin
      have h3 := ((g1 g hgn).2.2.1 p hin).2.2
      rw [hmem] at h3; cases h3
    refine ⟨m, v1, v2, v3, ?_, ?_, v6⟩
    · refine ⟨?_, ?_⟩
      · intro g' hg'
        by_cases hgg : g' = g
        · subst hgg
          obtain ⟨a1, a2, a3, a4, a5, a6, a7⟩ := g1 g' hg'
          simp only [upd_same]
          refine ⟨pairwise_insertAsc p _ a1, ?_, ?_, ?_, ?_, ?_, ?_⟩
          · rw [length_insertAsc p _ hnot]; omega
          · intro q hq
            rcases (mem_insertAsc p q _).mp hq with e | e
            · subst e
              refine ⟨hp, hal, ?_⟩
              simp [upd_same]
            · have := a3 q e
              refine ⟨this.1, this.2.1, ?_⟩
              have hqp : q ≠ p := fun e' => hnot (e' ▸ e)
              simp only [upd_other _ _ _ _ hqp]; exact this.2.2
          · constructor
            · intro hd; rw [hdis] at hd; cases hd
            · intro hr
              have : p ∈ insertAsc p (w.roster g') := (mem_insertAsc p p _).mpr (Or.inl rfl)
              rw [hr] at this; cases this
          · constructor
            · intro hl
              have := a5.mp hl
              exact absurd this hne
            · intro hr
              have : p ∈ insertAsc p (w.roster g') := (mem_insertAsc p p _).mpr (Or.inl rfl)
              rw [hr] at this; cases this
          · intro l hl
            exact (mem_insertAsc p l _).mpr (Or.inr (a6 l hl))
          · intro hd; rw [hdis] at hd; cases hd
        · obtain ⟨a1, a2, a3, a4, a5, a6, a7⟩ := g1 g' hg'
          simp only [upd_other _ _ _ _ hgg]
          refine ⟨a1, a2, ?_, a4, a5, a6, a7⟩
          intro q hq
          have := a3 q hq
          refine ⟨this.1, this.2.1, ?_⟩
          have hqp : q ≠ p := by
            intro e; subst e
            have := this.2.2; rw [hmem] at this; cases this
          simp only [upd_other _ _ _ _ hqp]; exact this.2.2
      · intro q hq g' hmg
        by_cases hqp : q = p
        · subst hqp
          simp only [upd_same, Option.some.injEq] at hmg
          subst hmg
          refine ⟨hgn, ?_⟩
          simp [upd_same, mem_insertAsc]
        · simp only [upd_other _ _ _ _ hqp] at hmg
          obtain ⟨a, b⟩ := g2 q hq g' hmg
          refine ⟨a, ?_⟩
          by_cases hgg : g' = g
          · subst hgg; simp only [upd_same]; exact (mem_insertAsc p q _).mpr (Or.inr b)
          · simp only [upd_other _ _ _ _ hgg]; exact b
    · refine ⟨?_, ?_, ?_, ?_⟩
      · intro c' hc' hcl o' ho'
        by_cases hcc : c' = c
        · subst hcc; rw [hph] at hcl; simp [Phase.isTerminal] at hcl
        · simp only [upd_other _ _ _ _ hcc] at ho'; exact c1 c' hc' hcl o' ho'
      · intro q hq g' hmg
        by_cases hqp : q = p
        · subst hqp
          simp only [upd_same, Option.some.injEq] at hmg
          subst hmg
          refine ⟨c, ?_, hc, ?_, ⟨q, .membership g, .pending⟩, ?_, rfl, rfl, rfl⟩
          · simp [upd_same]
          · simp only [upd_same]; exact hph
          · simp [upd_same]
        · simp only [upd_other _ _ _ _ hqp] at hmg
          obtain ⟨c0, h0, h1, h2, o0, ho0, hw0, hd0, hs0⟩ := c2 q hq g' hmg
          refine ⟨c0, by simp only [upd_other _ _ _ _ hqp]; exact h0, h1, ?_, o0, ?_, hw0, hd0, hs0⟩
          · by_cases hcc : c0 = c
            · subst hcc; simp only [upd_same]; exact h2
            · simp only [upd_other _ _ _ _ hcc]; exact h2
          · by_cases hcc : c0 = c
            · subst hcc; simp only [upd_same]; exact List.mem_append_left _ ho0
            · simp only [upd_other _ _ _ _ hcc]; exact ho0
      · intro c' hc' o' ho' hp' g' hd'
        by_cases hcc : c' = c
        · subst hcc
          simp only [upd_same] at ho'
          rcases List.mem_append.mp ho' with h1 | h1
          · have := c3 c' hc' o' h1 hp' g' hd'
            have hqp : o'.who ≠ p := by
              intro e; rw [e, hmem] at this; cases this
            simp only [upd_other _ _ _ _ hqp]; exact this
          · simp at h1; subst h1
            simp only at hd'
            injection hd' with hd'; subst hd'
            simp [upd_same]
        · simp only [upd_other _ _ _ _ hcc] at ho'
          have := c3 c' hc' o' ho' hp' g' hd'
          have hqp : o'.who ≠ p := by
            intro e; rw [e, hmem] at this; cases this
          simp only [upd_other _ _ _ _ hqp]; exact this
      · intro c1 c2 j1 j2 o1 o2 hc1 hc2 h1 h2 p1 p2 g1' d1 g2' d2 hw
        -- positions in the new table: untouched ones are old, the new duty sits at the end of `c`
        have old : ∀ (cx jx : Nat) (ox : Obligation),
            (upd w.obligations c (w.obligations c ++ [⟨p, .membership g, .pending⟩]) cx)[jx]? = some ox →
            ((w.obligations cx)[jx]? = some ox) ∨ (cx = c ∧ jx = (w.obligations c).length ∧ ox = ⟨p, .membership g, .pending⟩) := by
          intro cx jx ox hx
          by_cases hcx : cx = c
          · subst hcx
            simp only [upd_same] at hx
            rcases getElem?_snoc _ _ _ _ hx with ⟨_, e⟩ | ⟨e1, e2⟩
            · exact Or.inl e
            · exact Or.inr ⟨rfl, e1, e2⟩
          · simp only [upd_other _ _ _ _ hcx] at hx; exact Or.inl hx
        have inGetElem : ∀ (cx jx : Nat) (ox : Obligation), (w.obligations cx)[jx]? = some ox →
            ox ∈ w.obligations cx := fun cx jx ox h => List.mem_of_getElem? h
        rcases old c1 j1 o1 h1 with a | ⟨ac, aj, ao⟩ <;> rcases old c2 j2 o2 h2 with b | ⟨bc, bj, bo⟩
        · exact c4 c1 c2 j1 j2 o1 o2 hc1 hc2 a b p1 p2 g1' d1 g2' d2 hw
        · subst bo; subst bc
          have := c3 c1 hc1 o1 (inGetElem _ _ _ a) p1 g1' d1
          rw [hw] at this; rw [hmem] at this; cases this
        · subst ao; subst ac
          have := c3 c2 hc2 o2 (inGetElem _ _ _ b) p2 g2' d2
          rw [← hw] at this; rw [hmem] at this; cases this
        · exact ⟨by rw [ac, bc], by rw [aj, bj]⟩
  · simp at hm


/-- Release a member's standing duty: they stop being a member and the duty settles. -/
def World.releaseDuty (w : World) (p c k : Nat) (st : Status) : World :=
  { w with
    member := upd w.member p none
    memberPromise := upd w.memberPromise p none
    obligations := upd w.obligations c (settleAt st k (w.obligations c))
    phase := upd w.phase c
      (if (settleAt st k (w.obligations c)).all (fun o => o.status != .pending) then .closed
        else w.phase c) }

theorem releaseDuty_commitments (w : World) (p g c k : Nat) (st : Status) (o : Obligation)
    (hv : CommitmentsOk w) (hc : c < w.nCommitments) (hk : (w.obligations c)[k]? = some o)
    (ho : o.who = p ∧ o.duty = .membership g ∧ o.status = .pending) (hmem : w.member p = some g)
    (hst : st ≠ .pending) : CommitmentsOk (w.releaseDuty p c k st) := by
  obtain ⟨v1, v2, v3, v4⟩ := hv
  obtain ⟨hwho, hduty, hpend⟩ := ho
  refine ⟨?_, ?_, ?_, ?_⟩
  · intro c' hc' hph o' ho'
    by_cases hcc : c' = c
    · subst hcc
      simp only [World.releaseDuty, upd_same] at hph ho'
      obtain ⟨j, hj, e⟩ := mem_settleAt st k _ o' ho'
      by_cases hall : (settleAt st k (w.obligations c')).all (fun o => o.status != .pending) = true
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
    · simp only [World.releaseDuty, upd_other _ _ _ _ hcc] at hph ho'
      exact v1 c' hc' hph o' ho'
  · intro q hq g' hmg
    by_cases hqp : q = p
    · subst hqp
      simp [World.releaseDuty, upd_same] at hmg
    · simp only [World.releaseDuty, upd_other _ _ _ _ hqp] at hmg
      obtain ⟨c0, h0, h1, h2, o0, ho0, hw0, hd0, hs0⟩ := v2 q hq g' hmg
      have hnotk : ∀ (hj : c0 = c), ∃ j, ∃ hj' : j < (w.obligations c0).length, j ≠ k ∧ (w.obligations c0)[j] = o0 := by
        intro hj
        subst hj
        obtain ⟨j, hj', e⟩ := List.getElem_of_mem ho0
        refine ⟨j, hj', ?_, e⟩
        intro hjk; subst hjk
        have : (w.obligations c0)[j]? = some o0 := by rw [← e]; exact List.getElem?_eq_getElem hj'
        rw [hk] at this; injection this with this; subst this
        exact hqp (hw0.symm.trans hwho)
      refine ⟨c0, by simp only [World.releaseDuty, upd_other _ _ _ _ hqp]; exact h0, h1, ?_, ?_⟩
      · by_cases hcc : c0 = c
        · obtain ⟨j, hj', hjk, e⟩ := hnotk hcc
          subst hcc
          simp only [World.releaseDuty, upd_same]
          have hmem' : o0 ∈ settleAt st k (w.obligations c0) := by
            rw [← e]; exact mem_settleAt_of_ne st k _ j hj' hjk
          have : ¬ ((settleAt st k (w.obligations c0)).all (fun o => o.status != .pending) = true) := by
            rw [List.all_eq_true]
            intro hall
            have := hall o0 hmem'
            simp [hs0] at this
          simp only [this, ite_false]; exact h2
        · simp only [World.releaseDuty, upd_other _ _ _ _ hcc]; exact h2
      · by_cases hcc : c0 = c
        · obtain ⟨j, hj', hjk, e⟩ := hnotk hcc
          subst hcc
          simp only [World.releaseDuty, upd_same]
          refine ⟨o0, ?_, hw0, hd0, hs0⟩
          rw [← e]; exact mem_settleAt_of_ne st k _ j hj' hjk
        · simp only [World.releaseDuty, upd_other _ _ _ _ hcc]; exact ⟨o0, ho0, hw0, hd0, hs0⟩
  · intro c' hc' o' ho' hp' g' hdg
    have back : ∀ (cx jx : Nat) (ox : Obligation),
        (upd w.obligations c (settleAt st k (w.obligations c)) cx)[jx]? = some ox →
        ox.status = .pending → (w.obligations cx)[jx]? = some ox := by
      intro cx jx ox hx px
      by_cases hcx : cx = c
      · subst hcx
        simp only [upd_same] at hx
        exact getElem?_settleAt_pending st hst k jx _ ox hx px
      · simp only [upd_other _ _ _ _ hcx] at hx; exact hx
    obtain ⟨j', hj', e'⟩ := List.getElem_of_mem ho'
    have hnew : (upd w.obligations c (settleAt st k (w.obligations c)) c')[j']? = some o' := by
      simp only [World.releaseDuty] at hj' e' ⊢
      rw [← e']; exact List.getElem?_eq_getElem hj'
    have hold := back c' j' o' hnew hp'
    by_cases hwp : o'.who = p
    · -- uniqueness: o' is the settled duty, which is no longer pending
      exfalso
      have := v4 c c' k j' o o' hc (by
        simp only [World.releaseDuty] at hc'
        exact hc') hk hold hpend hp' g hduty g' hdg (by rw [hwho, hwp])
      obtain ⟨ec, ej⟩ := this
      subst ec; subst ej
      -- the new entry at the settled slot carries the terminal status
      have h1 : (upd w.obligations c (settleAt st k (w.obligations c)) c)[k]? = some o' := hnew
      simp only [upd_same] at h1
      unfold settleAt at h1
      rw [List.getElem?_mapIdx, hk] at h1
      simp only [Option.map_some, Option.some.injEq, ite_true] at h1
      subst h1
      simp [hpend, Status.settle] at hp'
      exact hst hp'
    · simp only [World.releaseDuty, upd_other _ _ _ _ hwp]
      have hmem : o' ∈ w.obligations c' := List.mem_of_getElem? hold
      exact v3 c' hc' o' hmem hp' g' hdg
  · intro c1 c2 j1 j2 o1 o2 hc1 hc2 h1 h2 p1 p2 g1 d1 g2 d2 hw
    have back : ∀ (cx jx : Nat) (ox : Obligation),
        (upd w.obligations c (settleAt st k (w.obligations c)) cx)[jx]? = some ox →
        ox.status = .pending → (w.obligations cx)[jx]? = some ox := by
      intro cx jx ox hx px
      by_cases hcx : cx = c
      · subst hcx
        simp only [upd_same] at hx
        exact getElem?_settleAt_pending st hst k jx _ ox hx px
      · simp only [upd_other _ _ _ _ hcx] at hx; exact hx
    exact v4 c1 c2 j1 j2 o1 o2 hc1 hc2 (back c1 j1 o1 h1 p1) (back c2 j2 o2 h2 p2) p1 p2 g1 d1 g2 d2 hw


theorem dutyIndex_spec (w : World) (c p g k : Nat) (h : w.dutyIndex c p g = some k) :
    ∃ hk : k < (w.obligations c).length,
      (w.obligations c)[k].who = p ∧ (w.obligations c)[k].duty = .membership g
        ∧ (w.obligations c)[k].status = .pending := by
  unfold World.dutyIndex at h
  rw [List.findIdx?_eq_some_iff_getElem] at h
  obtain ⟨hk, hp, _⟩ := h
  refine ⟨hk, ?_⟩
  simp only [Bool.and_eq_true, beq_iff_eq] at hp
  exact ⟨hp.1.1, hp.1.2, hp.2⟩

/-- A member leaves a band that keeps at least one other member. Leaving settles the
membership duty (withdrawn, or void on a death) and hands leadership to the lowest
remaining member. -/
def World.leaveBand (w : World) (p : Nat) (death : Bool) : Option World :=
  match w.member p, w.memberPromise p with
  | some g, some c =>
    match w.dutyIndex c p g with
    | some k =>
      if p < w.nPlayers ∧ g < w.nGroups ∧ c < w.nCommitments ∧ 2 ≤ (w.roster g).length
          ∧ p ∈ w.roster g then
        let rel := w.releaseDuty p c k (if death then .void else .withdrawn)
        let ros := (w.roster g).erase p
        some { rel with
          roster := upd w.roster g ros
          leader := upd w.leader g (if w.leader g = some p then ros.head? else w.leader g) }
      else none
    | none => none
  | _, _ => none

theorem leaveBand_valid (w w' : World) (p : Nat) (death : Bool) (hv : Valid w)
    (hm : w.leaveBand p death = some w') : Valid w' := by
  unfold World.leaveBand at hm
  split at hm
  · rename_i g c hmem hprom
    split at hm
    · rename_i k hk
      split at hm
      · rename_i hg
        obtain ⟨hp, hgn, hc, hlen, hin⟩ := hg
        injection hm with hm; subst hm
        obtain ⟨hkl, hw, hd, hs⟩ := dutyIndex_spec w c p g k hk
        have hst : (if death then Status.void else Status.withdrawn) ≠ .pending := by
          cases death <;> simp
        have hcom := releaseDuty_commitments w p g c k (if death then .void else .withdrawn)
          (w.obligations c)[k] hv.2.2.2.2.2.1 hc (List.getElem?_eq_getElem hkl) ⟨hw, hd, hs⟩ hmem hst
        obtain ⟨m, v1, v2, v3, v4, v5, v6⟩ := hv
        obtain ⟨g1, g2⟩ := v4
        refine ⟨m, v1, v2, v3, ?_, hcom, v6⟩
        have hdis : w.dissolved g = false := by
          refine Classical.byContradiction fun hn => ?_
          have : w.dissolved g = true := by simpa using hn
          have := (g1 g hgn).2.2.2.1.mp this
          rw [this] at hin; cases hin
        refine ⟨?_, ?_⟩
        · intro g' hg'
          obtain ⟨a1, a2, a3, a4, a5, a6, a7⟩ := g1 g' hg'
          by_cases hgg : g' = g
          · subst hgg
            simp only [World.releaseDuty, upd_same]
            have hlen' : ((w.roster g').erase p).length = (w.roster g').length - 1 :=
              List.length_erase_of_mem hin
            have hne : (w.roster g').erase p ≠ [] := by
              intro e; rw [e] at hlen'; simp at hlen'; omega
            refine ⟨a1.sublist List.erase_sublist, ?_, ?_, ?_, ?_, ?_, ?_⟩
            · omega
            · intro q hq
              have nd : (w.roster g').Nodup := a1.imp Nat.ne_of_lt
              have hq2 := (List.Nodup.mem_erase_iff nd).mp hq
              have hqp : q ≠ p := hq2.1
              have hq' : q ∈ w.roster g' := hq2.2
              have := a3 q hq'
              refine ⟨this.1, this.2.1, ?_⟩
              simp only [upd_other _ _ _ _ hqp]; exact this.2.2
            · constructor
              · intro hd'; rw [hdis] at hd'; cases hd'
              · intro hr; exact absurd hr hne
            · constructor
              · intro hl
                by_cases hlp : w.leader g' = some p
                · simp only [hlp, ite_true] at hl
                  have := List.head?_eq_none_iff.mp hl
                  exact absurd this hne
                · simp only [hlp, ite_false] at hl
                  have := a5.mp hl
                  rw [this] at hin; cases hin
              · intro hr; exact absurd hr hne
            · intro l hl
              by_cases hlp : w.leader g' = some p
              · simp only [hlp, ite_true] at hl
                exact List.mem_of_mem_head? hl
              · simp only [hlp, ite_false] at hl
                have hl' := a6 l hl
                have hlq : l ≠ p := by
                  intro e; subst e; exact hlp hl
                exact (List.mem_erase_of_ne hlq).mpr hl'
            · intro hd'; rw [hdis] at hd'; cases hd'
          · simp only [World.releaseDuty, upd_other _ _ _ _ hgg]
            refine ⟨a1, a2, ?_, a4, a5, a6, a7⟩
            intro q hq
            have := a3 q hq
            refine ⟨this.1, this.2.1, ?_⟩
            have hqp : q ≠ p := by
              intro e; subst e
              have h3 := (g1 g hgn).2.2.1 q hin
              have h4 := this.2.2
              rw [h3.2.2] at h4; injection h4 with h4; exact hgg h4.symm
            simp only [upd_other _ _ _ _ hqp]; exact this.2.2
        · intro q hq g' hmg
          by_cases hqp : q = p
          · subst hqp
            simp [World.releaseDuty, upd_same] at hmg
          · simp only [World.releaseDuty, upd_other _ _ _ _ hqp] at hmg
            obtain ⟨a, b⟩ := g2 q hq g' hmg
            refine ⟨a, ?_⟩
            by_cases hgg : g' = g
            · subst hgg
              simp only [World.releaseDuty, upd_same]
              exact (List.mem_erase_of_ne hqp).mpr b
            · simp only [World.releaseDuty, upd_other _ _ _ _ hgg]; exact b
      · simp at hm
    · simp at hm
  · simp at hm


/-- The last member leaves: the band dissolves, the purse goes to the leaver and every
stored piece is left lying at the band's address. `w` has already had the purse paid
out. -/
def World.finishDissolve (w : World) (p g c k : Nat) (st : Status) : World :=
  { w.releaseDuty p c k st with
    roster := upd w.roster g []
    leader := upd w.leader g none
    dissolved := upd w.dissolved g true
    store := upd w.store g []
    owner := fun j => if j ∈ (w.store g).map Lot.item then .location (w.address g) else w.owner j }

/-- The last member of a band leaves: the purse is paid to them, then the band is
finished. -/
def World.dissolveBand (w : World) (p : Nat) (death : Bool) : Option World :=
  match w.member p, w.memberPromise p with
  | some g, some c =>
    match w.dutyIndex c p g with
    | some k =>
      if p < w.nPlayers ∧ g < w.nGroups ∧ c < w.nCommitments ∧ w.roster g = [p]
          ∧ w.address g < w.nLocations then
        match w.transfer (.purse g) (.wallet p) (w.purse g) with
        | some w1 => some (w1.finishDissolve p g c k (if death then .void else .withdrawn))
        | none => none
      else none
    | none => none
  | _, _ => none

theorem owner_of_stored (w : World) (hv : ItemsOk w) (g j : Nat) (hj : j ∈ (w.store g).map Lot.item)
    (hg : g < w.nGroups) : w.owner j = .group g ∧ j < w.nItems := by
  obtain ⟨l, hl, e⟩ := List.mem_map.mp hj
  subst e
  have hlt := (hv.1.2.1 g hg).2.2 l hl
  have hat := hv.2 l.item hlt
  refine ⟨?_, hlt⟩
  cases ho : w.owner l.item with
  | player q => rw [ho] at hat; exact absurd rfl (hat.2.2.2.1 g hg l hl)
  | group h =>
    rw [ho] at hat
    have := hat.2.2.1 g hg l hl rfl
    rw [this]
  | dwelling d => rw [ho] at hat; exact absurd rfl (hat.2.2.2.2 g hg l hl)
  | location x => rw [ho] at hat; exact absurd rfl (hat.2.2.1 g hg l hl)
  | destroyed => rw [ho] at hat; exact absurd rfl (hat.2.1 g hg l hl)


theorem finishDissolve_valid (w : World) (p g c k : Nat) (st : Status) (o : Obligation)
    (hv : Valid w) (hg : g < w.nGroups) (hc : c < w.nCommitments)
    (hmem : w.member p = some g) (hros : w.roster g = [p])
    (hk : (w.obligations c)[k]? = some o)
    (ho : o.who = p ∧ o.duty = .membership g ∧ o.status = .pending)
    (hpurse : w.purse g = 0) (hadd : w.address g < w.nLocations) (hst : st ≠ .pending) :
    Valid (w.finishDissolve p g c k st) := by
  have hcom := releaseDuty_commitments w p g c k st o hv.2.2.2.2.2.1 hc hk ho hmem hst
  obtain ⟨m, v1, v2, v3, v4, v5, v6⟩ := hv
  have hitems := v1
  have hequip := v2
  obtain ⟨g1, g2⟩ := v4
  have mem_owner : ∀ j, j ∈ (w.store g).map Lot.item → w.owner j = .group g ∧ j < w.nItems :=
    fun j hj => owner_of_stored w v1 g j hj hg
  refine ⟨m, ?_, ?_, ?_, ?_, hcom, v6⟩
  · -- items
    obtain ⟨hc1, hit⟩ := v1
    refine ⟨?_, ?_⟩
    · obtain ⟨c1, c2, c3⟩ := hc1
      refine ⟨c1, ?_, c3⟩
      intro h hh
      by_cases hgh : h = g
      · subst hgh
        simp only [World.finishDissolve, upd_same]
        exact ⟨List.nodup_nil, Nat.zero_le _, fun l hl => by simp at hl⟩
      · simp only [World.finishDissolve, World.releaseDuty, upd_other _ _ _ _ hgh]
        exact c2 h hh
    · intro j hj
      by_cases hs : j ∈ (w.store g).map Lot.item
      · obtain ⟨hown, _⟩ := mem_owner j hs
        have hat := hit j hj
        rw [hown] at hat
        obtain ⟨_, _, huniq, hnc, hnf⟩ := hat
        simp only [World.finishDissolve, hs, ite_true]
        refine ⟨hadd, hnc, ?_, hnf⟩
        intro h hh l hl hli
        by_cases hgh : h = g
        · subst hgh
          simp only [World.finishDissolve, World.releaseDuty, upd_same] at hl
          simp at hl
        · simp only [World.finishDissolve, World.releaseDuty, upd_other _ _ _ _ hgh] at hl
          exact hgh (huniq h hh l hl hli)
      · have hat := hit j hj
        simp only [World.finishDissolve, hs, ite_false]
        have hsame : SameFor w (w.finishDissolve p g c k st) j := by
          refine ⟨rfl, rfl, rfl, rfl, ?_, ?_, ?_⟩
          · intro q hq; exact Iff.rfl
          · intro h hh
            by_cases hgh : h = g
            · subst hgh
              simp only [World.finishDissolve, World.releaseDuty, upd_same]
              constructor
              · rintro ⟨l, hl, _⟩; simp at hl
              · rintro ⟨l, hl, e⟩
                exact absurd (List.mem_map.mpr ⟨l, hl, e⟩) hs
            · simp only [World.finishDissolve, World.releaseDuty, upd_other _ _ _ _ hgh]
          · intro d hd; exact Iff.rfl
        exact (itemAt_congr w _ j hsame (w.owner j)).mp hat
  · -- equipment names players' items only, and moved items belonged to the band
    intro q hq
    obtain ⟨e1, e2⟩ := v2 q hq
    have keep : ∀ k', w.owner k' = .player q → ¬ k' ∈ (w.store g).map Lot.item := by
      intro k' hk' hs
      have := (mem_owner k' hs).1
      rw [hk'] at this; cases this
    refine ⟨?_, ?_⟩
    · intro k' hk'
      have h1 := e1 k' hk'
      have : ¬ k' ∈ (w.store g).map Lot.item := keep k' h1.1
      simp only [World.finishDissolve, this, ite_false]
      exact h1
    · intro s hs k' hk'
      have h1 := e2 s hs k' hk'
      have : ¬ k' ∈ (w.store g).map Lot.item := keep k' h1.1
      simp only [World.finishDissolve, this, ite_false]
      exact h1
  · -- limits: only a band that just dissolved leaves the range
    intro h hr
    have hr' : h.inRange w := by
      cases h with
      | wallet q => exact hr
      | purse g' =>
        simp only [Holder.inRange, World.finishDissolve, World.releaseDuty] at hr ⊢
        refine ⟨hr.1, ?_⟩
        by_cases hgg : g' = g
        · subst hgg; simp [upd_same] at hr
        · simpa [upd_other _ _ _ _ hgg] using hr.2
      | hearth d => exact hr
      | bounty => trivial
    exact v3 h hr'
  · -- bands
    refine ⟨?_, ?_⟩
    · intro g' hg'
      obtain ⟨a1, a2, a3, a4, a5, a6, a7⟩ := g1 g' hg'
      by_cases hgg : g' = g
      · subst hgg
        refine ⟨?_, ?_, ?_, ?_, ?_, ?_, ?_⟩
        · simp [World.finishDissolve, upd_same]
        · simp [World.finishDissolve, upd_same]
        · intro q hq; simp [World.finishDissolve, upd_same] at hq
        · simp [World.finishDissolve, upd_same]
        · simp [World.finishDissolve, upd_same]
        · intro l hl; simp [World.finishDissolve, upd_same] at hl
        · intro _
          refine ⟨?_, ?_⟩
          · simpa [World.finishDissolve, World.releaseDuty] using hpurse
          · simp [World.finishDissolve, upd_same]
      · simp only [World.finishDissolve, World.releaseDuty, upd_other _ _ _ _ hgg]
        refine ⟨a1, a2, ?_, a4, a5, a6, a7⟩
        intro q hq
        have := a3 q hq
        have hqp : q ≠ p := by
          intro e; subst e
          have h3 := (g1 g hg).2.2.1 q (by rw [hros]; simp)
          have h4 := this.2.2
          rw [h3.2.2] at h4; injection h4 with h4; exact hgg h4.symm
        refine ⟨this.1, this.2.1, ?_⟩
        simp only [upd_other _ _ _ _ hqp]; exact this.2.2
    · intro q hq g' hmg
      by_cases hqp : q = p
      · subst hqp
        simp [World.finishDissolve, World.releaseDuty, upd_same] at hmg
      · simp only [World.finishDissolve, World.releaseDuty, upd_other _ _ _ _ hqp] at hmg
        obtain ⟨a, b⟩ := g2 q hq g' hmg
        refine ⟨a, ?_⟩
        by_cases hgg : g' = g
        · subst hgg
          rw [hros] at b
          simp at b
          exact absurd b hqp
        · simp only [World.finishDissolve, World.releaseDuty, upd_other _ _ _ _ hgg]; exact b

theorem dissolveBand_valid (w w' : World) (p : Nat) (death : Bool) (hv : Valid w)
    (hm : w.dissolveBand p death = some w') : Valid w' := by
  unfold World.dissolveBand at hm
  split at hm
  · rename_i g c hmem hprom
    split at hm
    · rename_i k hk
      split at hm
      · rename_i hg
        obtain ⟨hp, hgn, hc, hros, hadd⟩ := hg
        split at hm
        · rename_i w1 htr
          injection hm with hm; subst hm
          have hv1 := transfer_valid w w1 (.purse g) (.wallet p) (w.purse g) hv htr
          obtain ⟨hkl, hw, hd, hs⟩ := dutyIndex_spec w c p g k hk
          have fr : w1.member = w.member ∧ w1.roster = w.roster ∧ w1.obligations = w.obligations
              ∧ w1.address = w.address ∧ w1.nLocations = w.nLocations ∧ w1.nGroups = w.nGroups
              ∧ w1.nCommitments = w.nCommitments ∧ w1.purse g = 0 := by
            unfold World.transfer at htr
            split at htr
            · injection htr with htr; subst htr
              refine ⟨rfl, rfl, rfl, rfl, rfl, rfl, rfl, ?_⟩
              simp [World.set, World.get, upd]
            · simp at htr
          obtain ⟨f1, f2, f3, f4, f5, f6, f7, f8⟩ := fr
          have hst : (if death then Status.void else Status.withdrawn) ≠ .pending := by
            cases death <;> simp
          refine finishDissolve_valid w1 p g c k _ (w.obligations c)[k] hv1 (by rw [f6]; exact hgn)
            (by rw [f7]; exact hc) (by rw [f1]; exact hmem) (by rw [f2]; exact hros)
            (by rw [f3]; exact List.getElem?_eq_getElem hkl) ⟨hw, hd, hs⟩ f8
            (by rw [f4, f5]; exact hadd) hst
        · simp at hm
      · simp at hm
    · simp at hm
  · simp at hm

end Aincrad.World
