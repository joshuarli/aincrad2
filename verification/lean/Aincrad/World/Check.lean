import Aincrad.World.Acts

/-!
The decision procedure for validity. The named predicates quantify over unbounded
values where that is the natural statement; the oracle needs a computable verdict that
names the violated rule. Each predicate has a bounded mirror and a theorem that the two
agree, so the verdict is exactly `Valid`.
-/

namespace Aincrad.World

instance (w : World) (i : Nat) (o : ItemOwner) : Decidable (ItemAt w i o) := by
  cases o <;> simp only [ItemAt, Nowhere, NoCarry, NoStore, NoFurnish] <;> infer_instance

instance (w : World) : Decidable (ContainersOk w) := by
  unfold ContainersOk; infer_instance

instance (w : World) : Decidable (ItemsOk w) := by
  unfold ItemsOk; infer_instance

instance (w : World) : Decidable (MoneyOk w) := by
  unfold MoneyOk; infer_instance

def bountyLimit : Nat := 18446744073709551615

def WithinLimitsB (w : World) : Prop :=
  (∀ p, p < w.nPlayers → w.wallet p ≤ purseLimit)
  ∧ (∀ g, g < w.nGroups → w.dissolved g = false → w.purse g ≤ purseLimit)
  ∧ (∀ d, d < w.nDwellings → w.hearth d ≤ purseLimit)
  ∧ w.bounties ≤ bountyLimit

instance (w : World) : Decidable (WithinLimitsB w) := by unfold WithinLimitsB; infer_instance

theorem withinLimits_iff (w : World) : WithinLimits w ↔ WithinLimitsB w := by
  constructor
  · intro h
    refine ⟨?_, ?_, ?_, ?_⟩
    · intro p hp; exact h (.wallet p) hp
    · intro g hg hd; exact h (.purse g) ⟨hg, hd⟩
    · intro d hd; exact h (.hearth d) hd
    · exact h .bounty trivial
  · intro ⟨a, b, c, d⟩ h hr
    cases h with
    | wallet p => exact a p hr
    | purse g => exact b g hr.1 hr.2
    | hearth x => exact c x hr
    | bounty => exact d

def EquipOkB (w : World) : Prop :=
  ∀ p, p < w.nPlayers →
    (∀ i ∈ w.weapon p, w.owner i = .player p ∧ w.rules.isWeapon (w.kind i) = true ∧ i < w.nItems)
    ∧ ∀ s, s < w.rules.slots → ∀ i ∈ w.armor p s,
        w.owner i = .player p ∧ w.rules.armorSlot (w.kind i) = some s ∧ i < w.nItems

instance (w : World) : Decidable (EquipOkB w) := by
  unfold EquipOkB; infer_instance

theorem equipOk_iff (w : World) : EquipOk w ↔ EquipOkB w := by
  constructor
  · intro h p hp
    obtain ⟨a, b⟩ := h p hp
    exact ⟨fun i hi => a i hi, fun s hs i hi => b s hs i hi⟩
  · intro h p hp
    obtain ⟨a, b⟩ := h p hp
    exact ⟨fun i hi => a i hi, fun s hs i hi => b s hs i hi⟩

def EpisodesOkB (w : World) : Prop :=
  (∀ p, p < w.nPlayers → ∀ e ∈ w.episode p, w.alive p = true ∧ e.1 < w.nextEpisode)
  ∧ (∀ p, p < w.nPlayers → ∀ q, q < w.nPlayers →
      ∀ e ∈ w.episode p, ∀ f ∈ w.episode q, e.1 = f.1 → w.place p = w.place q)
  ∧ LocationsOk w

instance (w : World) : Decidable (EpisodesOkB w) := by
  unfold EpisodesOkB LocationsOk; infer_instance

theorem episodesOk_iff (w : World) : EpisodesOk w ↔ EpisodesOkB w := by
  constructor
  · intro ⟨a, b, l⟩
    exact ⟨fun p hp e he => a p hp e he, fun p hp q hq e he f hf => b p q hp hq e f he hf, l⟩
  · intro ⟨a, b, l⟩
    exact ⟨fun p hp e he => a p hp e he, fun p q hp hq e f he hf => b p hp q hq e he f hf, l⟩

def GroupsOkB (w : World) : Prop :=
  (∀ g, g < w.nGroups →
      (w.roster g).Pairwise (· < ·) ∧ (w.roster g).length ≤ w.rules.capacity
      ∧ (∀ q ∈ w.roster g, q < w.nPlayers ∧ w.alive q = true ∧ w.member q = some g)
      ∧ (w.dissolved g = true ↔ w.roster g = [])
      ∧ (w.leader g = none ↔ w.roster g = [])
      ∧ (∀ l ∈ w.leader g, l ∈ w.roster g)
      ∧ (w.dissolved g = true → w.purse g = 0 ∧ w.store g = []))
  ∧ (∀ p, p < w.nPlayers → ∀ g ∈ w.member p, g < w.nGroups ∧ p ∈ w.roster g)

instance (w : World) : Decidable (GroupsOkB w) := by
  unfold GroupsOkB; infer_instance

theorem groupsOk_iff (w : World) : GroupsOk w ↔ GroupsOkB w := by
  constructor
  · intro ⟨a, b⟩
    exact ⟨a, fun p hp g hg => b p hp g hg⟩
  · intro ⟨a, b⟩
    exact ⟨a, fun p hp g hg => b p hp g hg⟩

/-- The band a membership duty binds to, if the duty is a membership. -/
def Obligation.band (o : Obligation) : Option Nat :=
  match o.duty with
  | .membership g => some g
  | .other => none

/-- Who owes the pending membership duty held in slot `j` of commitment `c`, if any. -/
def World.pendingWho (w : World) (c j : Nat) : Option Nat :=
  match (w.obligations c)[j]? with
  | some o => if o.status = .pending ∧ o.band.isSome = true then some o.who else none
  | none => none

/-- Two slots of the commitment table name the same person's pending membership duty
only if they are the same slot. -/
def PairUnique (w : World) (c c' : Nat) : Prop :=
  ∀ j, j < (w.obligations c).length → ∀ j', j' < (w.obligations c').length →
    ∀ x ∈ w.pendingWho c j, ∀ y ∈ w.pendingWho c' j', x = y → c = c' ∧ j = j'

instance (w : World) (c c' : Nat) : Decidable (PairUnique w c c') := by
  unfold PairUnique; infer_instance

def CommitTerminalB (w : World) : Prop :=
  ∀ c, c < w.nCommitments → (w.phase c).isTerminal = true →
    ∀ o ∈ w.obligations c, o.status ≠ .pending

def CommitMemberB (w : World) : Prop :=
  ∀ p, p < w.nPlayers → ∀ g ∈ w.member p, w.memberPromise p ≠ none ∧ ∀ c ∈ w.memberPromise p,
    c < w.nCommitments ∧ w.phase c = .open_
      ∧ ∃ o ∈ w.obligations c, o.who = p ∧ o.duty = .membership g ∧ o.status = .pending

def CommitBackB (w : World) : Prop :=
  ∀ c, c < w.nCommitments → ∀ o ∈ w.obligations c, o.status = .pending →
    ∀ g ∈ o.band, w.member o.who = some g

def CommitUniqueB (w : World) : Prop :=
  ∀ c, c < w.nCommitments → ∀ c', c' < w.nCommitments → PairUnique w c c'

instance (w : World) : Decidable (CommitTerminalB w) := by unfold CommitTerminalB; infer_instance
instance (w : World) : Decidable (CommitMemberB w) := by unfold CommitMemberB; infer_instance
instance (w : World) : Decidable (CommitBackB w) := by unfold CommitBackB; infer_instance
instance (w : World) : Decidable (CommitUniqueB w) := by unfold CommitUniqueB; infer_instance

def CommitmentsOkB (w : World) : Prop :=
  CommitTerminalB w ∧ CommitMemberB w ∧ CommitBackB w ∧ CommitUniqueB w

instance (w : World) : Decidable (CommitmentsOkB w) := by
  unfold CommitmentsOkB; infer_instance

theorem commitmentsOk_iff (w : World) : CommitmentsOk w ↔ CommitmentsOkB w := by
  unfold CommitmentsOkB CommitTerminalB CommitMemberB CommitBackB CommitUniqueB
  constructor
  · intro ⟨a, b, c, d⟩
    refine ⟨a, ?_, ?_, ?_⟩
    · intro p hp g hg
      obtain ⟨c0, h0, h1, h2, h3⟩ := b p hp g hg
      refine ⟨by rw [h0]; simp, ?_⟩
      intro c hc
      rw [h0] at hc
      have : c = c0 := by simpa using hc.symm
      subst this
      exact ⟨h1, h2, h3⟩
    · intro c' hc o ho hp g hg
      cases hd : o.duty with
      | membership g' =>
        have : g = g' := by simp [Obligation.band, hd] at hg; omega
        subst this
        exact c c' hc o ho hp g hd
      | other => simp [Obligation.band, hd] at hg
    · intro c1 hc1 c2 hc2
      unfold PairUnique
      intro j1 hj1 j2 hj2 x hx y hy hxy
      unfold World.pendingWho at hx hy
      cases ho1 : (w.obligations c1)[j1]? with
      | none => rw [ho1] at hx; simp at hx
      | some o1 =>
        cases ho2 : (w.obligations c2)[j2]? with
        | none => rw [ho2] at hy; simp at hy
        | some o2 =>
          rw [ho1] at hx; rw [ho2] at hy
          by_cases p1 : o1.status = .pending ∧ o1.band.isSome = true
          · by_cases p2 : o2.status = .pending ∧ o2.band.isSome = true
            · simp [p1, p2] at hx hy
              subst hx; subst hy
              obtain ⟨g1, hg1⟩ : ∃ g, o1.duty = .membership g := by
                cases hd : o1.duty with
                | membership g => exact ⟨g, rfl⟩
                | other => simp [Obligation.band, hd] at p1
              obtain ⟨g2, hg2⟩ : ∃ g, o2.duty = .membership g := by
                cases hd : o2.duty with
                | membership g => exact ⟨g, rfl⟩
                | other => simp [Obligation.band, hd] at p2
              exact d c1 c2 j1 j2 o1 o2 hc1 hc2 ho1 ho2 p1.1 p2.1 g1 hg1 g2 hg2 hxy
            · simp [p2] at hy
          · simp [p1] at hx
  · intro ⟨a, b, c, d⟩
    refine ⟨a, ?_, ?_, ?_⟩
    · intro p hp g hg
      obtain ⟨hne, hall⟩ := b p hp g hg
      cases hm : w.memberPromise p with
      | none => exact absurd hm hne
      | some c0 =>
        have := hall c0 (by rw [hm]; simp)
        exact ⟨c0, rfl, this⟩
    · intro c' hc o ho hp g hd
      exact c c' hc o ho hp g (by simp [Obligation.band, hd])
    · intro c1 c2 j1 j2 o1 o2 hc1 hc2 ho1 ho2 p1 p2 g1 hg1 g2 hg2 hw
      have hj1 : j1 < (w.obligations c1).length := by
        by_cases h : j1 < (w.obligations c1).length
        · exact h
        · rw [List.getElem?_eq_none (by omega)] at ho1; cases ho1
      have hj2 : j2 < (w.obligations c2).length := by
        by_cases h : j2 < (w.obligations c2).length
        · exact h
        · rw [List.getElem?_eq_none (by omega)] at ho2; cases ho2
      have du := d c1 hc1 c2 hc2
      unfold PairUnique at du
      have b1 : o1.band.isSome = true := by simp [Obligation.band, hg1]
      have b2 : o2.band.isSome = true := by simp [Obligation.band, hg2]
      refine du j1 hj1 j2 hj2 o1.who ?_ o2.who ?_ hw
      · unfold World.pendingWho; rw [ho1]; simp [p1, b1]
      · unfold World.pendingWho; rw [ho2]; simp [p2, b2]

/-- Decidable form of the whole predicate. -/
def ValidB (w : World) : Prop :=
  ItemsOk w ∧ EquipOkB w ∧ MoneyOk w ∧ WithinLimitsB w ∧ GroupsOkB w ∧ CommitmentsOkB w
    ∧ EpisodesOkB w

instance (w : World) : Decidable (ValidB w) := by unfold ValidB; infer_instance

theorem valid_iff (w : World) : Valid w ↔ ValidB w := by
  unfold Valid Structural ValidB
  rw [equipOk_iff, withinLimits_iff, groupsOk_iff, commitmentsOk_iff, episodesOk_iff]
  constructor
  · intro ⟨m, a, b, c, d, e, f⟩; exact ⟨a, b, m, c, d, e, f⟩
  · intro ⟨a, b, m, c, d, e, f⟩; exact ⟨m, a, b, c, d, e, f⟩

/-- The first violated rule, by name, or `none` when every named predicate holds. -/
def World.violation (w : World) : Option String :=
  if ¬ ContainersOk w then
    if ¬ (∀ p, p < w.nPlayers → (w.carried p).Pairwise (· < ·)) then some "carried-order"
    else if ¬ (∀ p, p < w.nPlayers → (w.carried p).length ≤ w.rules.maxCarried) then some "carried-limit"
    else some "item-ownership"
  else if ¬ ItemsOk w then some "item-ownership"
  else if ¬ EquipOkB w then some "equipment"
  else if ¬ MoneyOk w then some "money-conservation"
  else if ¬ WithinLimitsB w then some "money-limits"
  else if ¬ GroupsOkB w then some "group-roster"
  else if ¬ CommitTerminalB w then some "terminal-commitment"
  else if ¬ CommitmentsOkB w then some "membership-commitment"
  else if ¬ EpisodesOkB w then
    if ¬ (∀ p, p < w.nPlayers → w.place p < w.nLocations) then some "player-body"
    else if ¬ (∀ g, g < w.nGroups → w.address g < w.nLocations) then some "group-bounds"
    else some "episode"
  else none

theorem violation_none_iff (w : World) : w.violation = none ↔ Valid w := by
  rw [valid_iff]
  unfold World.violation ValidB
  constructor
  · intro h
    by_cases h1 : ContainersOk w
    · rw [if_neg ((fun hn => hn h1))] at h
      by_cases h2 : ItemsOk w
      · rw [if_neg ((fun hn => hn h2))] at h
        by_cases h3 : EquipOkB w
        · rw [if_neg ((fun hn => hn h3))] at h
          by_cases h4 : MoneyOk w
          · rw [if_neg ((fun hn => hn h4))] at h
            by_cases h5 : WithinLimitsB w
            · rw [if_neg ((fun hn => hn h5))] at h
              by_cases h6 : GroupsOkB w
              · rw [if_neg ((fun hn => hn h6))] at h
                by_cases ht : CommitTerminalB w
                · rw [if_neg ((fun hn => hn ht))] at h
                  by_cases h7 : CommitmentsOkB w
                  · rw [if_neg ((fun hn => hn h7))] at h
                    by_cases h8 : EpisodesOkB w
                    · exact ⟨h2, h3, h4, h5, h6, h7, h8⟩
                    · rw [if_pos h8] at h
                      split at h <;> (try split at h) <;> cases h
                  · rw [if_pos h7] at h; cases h
                · rw [if_pos ht] at h; cases h
              · rw [if_pos h6] at h; cases h
            · rw [if_pos h5] at h; cases h
          · rw [if_pos h4] at h; cases h
        · rw [if_pos h3] at h; cases h
      · rw [if_pos h2] at h; cases h
    · rw [if_pos h1] at h
      split at h <;> (try split at h) <;> cases h
  · intro ⟨h2, h3, h4, h5, h6, h7, h8⟩
    have h1 : ContainersOk w := h2.1
    rw [if_neg ((fun hn => hn h1)), if_neg ((fun hn => hn h2)), if_neg ((fun hn => hn h3)),
      if_neg ((fun hn => hn h4)), if_neg ((fun hn => hn h5)), if_neg ((fun hn => hn h6)),
      if_neg ((fun hn => hn h7.1)), if_neg ((fun hn => hn h7)), if_neg ((fun hn => hn h8))]

end Aincrad.World
