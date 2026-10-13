import Aincrad.World.Lifecycle

/-!
The effect algebra (WLD-05, WLD-12). Every state change is one of the primitive
effects below; each is a function `World → Option World` that either commits its whole
effect or returns `none`, which means the caller's state is unchanged. The aggregate
`Valid` is split into named predicates; every effect preserves each of them, and a
frame lemma says what it leaves alone. Induction over finite traces follows.
-/

namespace Aincrad.World

/-- Everything but the money identity: structural invariants a single holder update
cannot disturb. -/
def Structural (w : World) : Prop :=
  ItemsOk w ∧ EquipOk w ∧ WithinLimits w ∧ GroupsOk w ∧ CommitmentsOk w ∧ EpisodesOk w

/-- The named invariants, each stated and proved on its own. -/
def Valid (w : World) : Prop := MoneyOk w ∧ Structural w

theorem get_set (w : World) (h : Holder) (v : Nat) (h' : Holder) :
    (w.set h v).get h' = if h' = h then v else w.get h' := by
  cases h <;> cases h' <;> simp [World.set, World.get, upd]

theorem inRange_set (w : World) (h : Holder) (v : Nat) (h' : Holder) :
    h'.inRange (w.set h v) ↔ h'.inRange w := by
  cases h <;> cases h' <;> simp [World.set, Holder.inRange]

/-- Setting one holder's value (within its limit) keeps every structural predicate. -/
theorem set_structural (w : World) (h : Holder) (v : Nat) (hv : Structural w) (hr : h.inRange w)
    (hl : v ≤ h.limit) : Structural (w.set h v) := by
  obtain ⟨v1, v2, v4, v5, v6, v7⟩ := hv
  refine ⟨?_, ?_, ?_, ?_, ?_, ?_⟩
  · cases h <;> exact v1
  · cases h <;> exact v2
  · intro h' hr'
    rw [inRange_set] at hr'
    rw [get_set]
    split
    · rename_i e; subst e; exact hl
    · exact v4 h' hr'
  · cases h with
    | purse g0 =>
      obtain ⟨a, b⟩ := v5
      refine ⟨?_, b⟩
      intro g hg
      obtain ⟨c1, c2, c3, c4, c5, c6, c7⟩ := a g hg
      refine ⟨c1, c2, c3, c4, c5, c6, ?_⟩
      intro hd
      by_cases hgg : g = g0
      · subst hgg
        simp only [Holder.inRange] at hr
        have := hr.2
        have hd' : w.dissolved g = true := hd
        rw [this] at hd'; cases hd'
      · simp only [World.set, upd_other _ _ _ _ hgg]; exact c7 hd
    | wallet p => exact v5
    | hearth d => exact v5
    | bounty => exact v5
  · cases h <;> exact v6
  · cases h <;> exact v7

theorem mint_valid (w w' : World) (h : Holder) (n : Nat) (hv : Valid w)
    (hm : w.mint h n = some w') : Valid w' := by
  have hmoney := mint_moneyOk w w' h n hv.1 hm
  unfold World.mint at hm
  split at hm
  · rename_i g
    injection hm with hm; subst hm
    exact ⟨hmoney, set_structural w h (w.get h + n) hv.2 g.1 g.2⟩
  · simp at hm

theorem sink_valid (w w' : World) (h : Holder) (n : Nat) (hv : Valid w)
    (hm : w.sink h n = some w') : Valid w' := by
  have hmoney := sink_moneyOk w w' h n hv.1 hm
  unfold World.sink at hm
  split at hm
  · rename_i g
    injection hm with hm; subst hm
    have hl : w.get h - n ≤ h.limit := Nat.le_trans (Nat.sub_le _ _) (hv.2.2.2.1 h g.1)
    exact ⟨hmoney, set_structural w h (w.get h - n) hv.2 g.1 hl⟩
  · simp at hm

theorem transfer_valid (w w' : World) (a b : Holder) (n : Nat) (hv : Valid w)
    (hm : w.transfer a b n = some w') : Valid w' := by
  have hc := transfer_conserves w w' a b n hv.1 hm
  unfold World.transfer at hm
  split at hm
  · rename_i g
    obtain ⟨ha, hb, hn, hlim⟩ := g
    injection hm with hm; subst hm
    have hl : w.get a - n ≤ a.limit := Nat.le_trans (Nat.sub_le _ _) (hv.2.2.2.1 a ha)
    have s1 := set_structural w a (w.get a - n) hv.2 ha hl
    have hb' : b.inRange (w.set a (w.get a - n)) := (inRange_set _ _ _ _).mpr hb
    exact ⟨hc.1, set_structural _ b _ s1 hb' (by
      have := hlim; omega)⟩
  · simp at hm



/-! ### Moving an item -/

/-- Fields an item move never writes. -/
structure Frame (w w' : World) : Prop where
  rules : w'.rules = w.rules
  nPlayers : w'.nPlayers = w.nPlayers
  nGroups : w'.nGroups = w.nGroups
  nItems : w'.nItems = w.nItems
  nLocations : w'.nLocations = w.nLocations
  nDwellings : w'.nDwellings = w.nDwellings
  nCommitments : w'.nCommitments = w.nCommitments
  time : w'.time = w.time
  nextEpisode : w'.nextEpisode = w.nextEpisode
  alive : w'.alive = w.alive
  wallet : w'.wallet = w.wallet
  place : w'.place = w.place
  member : w'.member = w.member
  memberPromise : w'.memberPromise = w.memberPromise
  episode : w'.episode = w.episode
  wakeGen : w'.wakeGen = w.wakeGen
  purse : w'.purse = w.purse
  roster : w'.roster = w.roster
  leader : w'.leader = w.leader
  address : w'.address = w.address
  dissolved : w'.dissolved = w.dissolved
  kind : w'.kind = w.kind
  hearth : w'.hearth = w.hearth
  phase : w'.phase = w.phase
  obligations : w'.obligations = w.obligations
  moneyInitial : w'.moneyInitial = w.moneyInitial
  moneySources : w'.moneySources = w.moneySources
  moneySinks : w'.moneySinks = w.moneySinks
  bounties : w'.bounties = w.bounties

theorem Frame.refl (w : World) : Frame w w := ⟨rfl, rfl, rfl, rfl, rfl, rfl, rfl, rfl, rfl, rfl, rfl,
  rfl, rfl, rfl, rfl, rfl, rfl, rfl, rfl, rfl, rfl, rfl, rfl, rfl, rfl, rfl, rfl, rfl, rfl⟩

theorem Frame.trans {a b c : World} (h1 : Frame a b) (h2 : Frame b c) : Frame a c :=
  ⟨by rw [h2.rules, h1.rules], by rw [h2.nPlayers, h1.nPlayers], by rw [h2.nGroups, h1.nGroups],
   by rw [h2.nItems, h1.nItems], by rw [h2.nLocations, h1.nLocations],
   by rw [h2.nDwellings, h1.nDwellings], by rw [h2.nCommitments, h1.nCommitments],
   by rw [h2.time, h1.time], by rw [h2.nextEpisode, h1.nextEpisode], by rw [h2.alive, h1.alive],
   by rw [h2.wallet, h1.wallet], by rw [h2.place, h1.place], by rw [h2.member, h1.member],
   by rw [h2.memberPromise, h1.memberPromise], by rw [h2.episode, h1.episode],
   by rw [h2.wakeGen, h1.wakeGen], by rw [h2.purse, h1.purse], by rw [h2.roster, h1.roster],
   by rw [h2.leader, h1.leader], by rw [h2.address, h1.address], by rw [h2.dissolved, h1.dissolved],
   by rw [h2.kind, h1.kind], by rw [h2.hearth, h1.hearth], by rw [h2.phase, h1.phase],
   by rw [h2.obligations, h1.obligations], by rw [h2.moneyInitial, h1.moneyInitial],
   by rw [h2.moneySources, h1.moneySources], by rw [h2.moneySinks, h1.moneySinks],
   by rw [h2.bounties, h1.bounties]⟩

theorem detach_frame (w : World) (i : Nat) : Frame w (w.detach i) := by
  cases ho : w.owner i with
  | player q => rw [detach_player w i q ho]; exact ⟨rfl, rfl, rfl, rfl, rfl, rfl, rfl, rfl, rfl, rfl, rfl, rfl, rfl, rfl, rfl, rfl, rfl, rfl, rfl, rfl, rfl, rfl, rfl, rfl, rfl, rfl, rfl, rfl, rfl⟩
  | group g => rw [detach_group w i g ho]; exact ⟨rfl, rfl, rfl, rfl, rfl, rfl, rfl, rfl, rfl, rfl, rfl, rfl, rfl, rfl, rfl, rfl, rfl, rfl, rfl, rfl, rfl, rfl, rfl, rfl, rfl, rfl, rfl, rfl, rfl⟩
  | dwelling d => rw [detach_dwelling w i d ho]; exact ⟨rfl, rfl, rfl, rfl, rfl, rfl, rfl, rfl, rfl, rfl, rfl, rfl, rfl, rfl, rfl, rfl, rfl, rfl, rfl, rfl, rfl, rfl, rfl, rfl, rfl, rfl, rfl, rfl, rfl⟩
  | location l => rw [detach_location w i l ho]; exact Frame.refl w
  | destroyed => rw [detach_destroyed w i ho]; exact Frame.refl w


theorem detach_store_nil (w : World) (i g : Nat) (h : w.store g = []) : (w.detach i).store g = [] := by
  cases ho : w.owner i with
  | player q => rw [detach_player w i q ho]; exact h
  | group h' =>
    rw [detach_group w i h' ho]
    by_cases hg : g = h'
    · subst hg; simp [upd_same, h]
    · simp only [upd_other _ _ _ _ hg]; exact h
  | dwelling d => rw [detach_dwelling w i d ho]; exact h
  | location l => rw [detach_location w i l ho]; exact h
  | destroyed => rw [detach_destroyed w i ho]; exact h

theorem attach_store_ne (w : World) (i g : Nat) (dst : ItemOwner) (b : Nat) (hd : w.dissolved g = true)
    (hr : w.hasRoom dst) : (w.attach i dst b).store g = w.store g := by
  cases dst with
  | player p => rw [attach_player]
  | group h' =>
    rw [attach_group]
    simp only [World.hasRoom] at hr
    have hne : g ≠ h' := by intro e; subst e; rw [hd] at hr; exact absurd hr.2.2 (by simp)
    simp only [upd_other _ _ _ _ hne]
  | dwelling d => rw [attach_dwelling]
  | location l => rw [attach_location]
  | destroyed => rw [attach_destroyed]

theorem attach_frame (w : World) (i : Nat) (dst : ItemOwner) (b : Nat) : Frame w (w.attach i dst b) := by
  cases dst <;> exact ⟨rfl, rfl, rfl, rfl, rfl, rfl, rfl, rfl, rfl, rfl, rfl, rfl, rfl, rfl, rfl, rfl, rfl, rfl, rfl, rfl, rfl, rfl, rfl, rfl, rfl, rfl, rfl, rfl, rfl⟩

theorem Frame.money {w w' : World} (f : Frame w w') (h : MoneyOk w) : MoneyOk w' := by
  unfold MoneyOk World.holdings at *
  rw [f.moneyInitial, f.moneySources, f.moneySinks, f.nPlayers, f.nGroups, f.nDwellings, f.wallet,
    f.purse, f.hearth, f.bounties]
  exact h

theorem Frame.inRange {w w' : World} (f : Frame w w') (h : Holder) : h.inRange w' ↔ h.inRange w := by
  cases h <;> simp [Holder.inRange, f.nPlayers, f.nGroups, f.nDwellings, f.dissolved]

theorem Frame.get {w w' : World} (f : Frame w w') (h : Holder) : w'.get h = w.get h := by
  cases h <;> simp [World.get, f.wallet, f.purse, f.hearth, f.bounties]

theorem Frame.limits {w w' : World} (f : Frame w w') (h : WithinLimits w) : WithinLimits w' := by
  intro k hk
  rw [f.inRange] at hk
  rw [f.get]
  exact h k hk

theorem Frame.commitments {w w' : World} (f : Frame w w') (h : CommitmentsOk w) : CommitmentsOk w' := by
  unfold CommitmentsOk at *
  rw [f.nCommitments, f.nPlayers, f.phase, f.obligations, f.member, f.memberPromise]
  exact h

theorem Frame.episodes {w w' : World} (f : Frame w w') (h : EpisodesOk w) : EpisodesOk w' := by
  unfold EpisodesOk LocationsOk at *
  rw [f.nPlayers, f.episode, f.alive, f.nextEpisode, f.place, f.nGroups, f.address, f.nLocations]
  exact h

/-- Moving an item preserves every named invariant. -/
theorem moveItem_valid (w w' : World) (i : Nat) (dst : ItemOwner) (b : Nat) (hv : Valid w)
    (hm : w.moveItem i dst b = some w') : Valid w' := by
  have hitems := moveItem_itemsOk w w' i dst b hv.2.1 hm
  have hequip := moveItem_equipOk w w' i dst b hv.2.2.1 hm
  unfold World.moveItem at hm
  split at hm
  · rename_i hg
    injection hm with hm; subst hm
    have f : Frame w ((w.detach i).attach i dst b) :=
      (detach_frame w i).trans (attach_frame _ i dst b)
    refine ⟨f.money hv.1, hitems, hequip, f.limits hv.2.2.2.1, ?_, f.commitments hv.2.2.2.2.2.1,
      f.episodes hv.2.2.2.2.2.2⟩
    -- bands: roster facts are framed; a dissolved band's store stays empty
    obtain ⟨hg1, hg2⟩ := hv.2.2.2.2.1
    obtain ⟨_, _, hr⟩ := hg
    refine ⟨?_, ?_⟩
    · intro g hg
      have hgg : g < w.nGroups := by rw [f.nGroups] at hg; exact hg
      obtain ⟨c1, c2, c3, c4, c5, c6, c7⟩ := hg1 g hgg
      refine ⟨?_, ?_, ?_, ?_, ?_, ?_, ?_⟩
      · rw [f.roster]; exact c1
      · rw [f.roster, f.rules]; exact c2
      · rw [f.roster, f.nPlayers, f.alive, f.member]; exact c3
      · rw [f.dissolved, f.roster]; exact c4
      · rw [f.leader, f.roster]; exact c5
      · rw [f.leader, f.roster]; exact c6
      · intro hd
        rw [f.dissolved] at hd
        obtain ⟨d1, d2⟩ := c7 hd
        refine ⟨by rw [f.purse]; exact d1, ?_⟩
        have hdw : (w.detach i).dissolved g = true := by
          rw [(detach_frame w i).dissolved]; exact hd
        rw [attach_store_ne _ i g dst b hdw hr]
        exact detach_store_nil w i g d2
    · intro p hp g hmg
      rw [f.nPlayers] at hp
      rw [f.member] at hmg
      obtain ⟨a, b⟩ := hg2 p hp g hmg
      exact ⟨by rw [f.nGroups]; exact a, by rw [f.roster]; exact b⟩
  · simp at hm


/-! ### Equipment, episodes and settlement -/

/-- Wield a weapon the player owns. The piece stays carried; only the equipment field
changes. -/
def World.equipWeapon (w : World) (p i : Nat) : Option World :=
  if p < w.nPlayers ∧ i < w.nItems ∧ w.owner i = .player p ∧ w.rules.isWeapon (w.kind i) = true then
    some { w with weapon := upd w.weapon p (some i) }
  else none

/-- Wear armor the player owns in the slot it fits. -/
def World.equipArmor (w : World) (p s i : Nat) : Option World :=
  if p < w.nPlayers ∧ s < w.rules.slots ∧ i < w.nItems ∧ w.owner i = .player p
      ∧ w.rules.armorSlot (w.kind i) = some s then
    some { w with armor := upd w.armor p (upd (w.armor p) s (some i)) }
  else none

theorem equipWeapon_valid (w w' : World) (p i : Nat) (hv : Valid w)
    (hm : w.equipWeapon p i = some w') : Valid w' := by
  unfold World.equipWeapon at hm
  split at hm
  · rename_i g
    injection hm with hm; subst hm
    obtain ⟨m, v1, v2, v3, v4, v5, v6⟩ := hv
    refine ⟨m, v1, ?_, v3, v4, v5, v6⟩
    intro q hq
    obtain ⟨e1, e2⟩ := v2 q hq
    refine ⟨?_, e2⟩
    intro k hk
    by_cases hqp : q = p
    · subst hqp
      simp only [upd_same, Option.some.injEq] at hk
      subst hk
      exact ⟨g.2.2.1, g.2.2.2, g.2.1⟩
    · simp only [upd_other _ _ _ _ hqp] at hk
      exact e1 k hk
  · simp at hm

theorem equipArmor_valid (w w' : World) (p s i : Nat) (hv : Valid w)
    (hm : w.equipArmor p s i = some w') : Valid w' := by
  unfold World.equipArmor at hm
  split at hm
  · rename_i g
    injection hm with hm; subst hm
    obtain ⟨m, v1, v2, v3, v4, v5, v6⟩ := hv
    refine ⟨m, v1, ?_, v3, v4, v5, v6⟩
    intro q hq
    obtain ⟨e1, e2⟩ := v2 q hq
    refine ⟨e1, ?_⟩
    intro t ht k hk
    by_cases hqp : q = p
    · subst hqp
      simp only [upd_same] at hk
      by_cases hts : t = s
      · subst hts
        simp only [upd_same, Option.some.injEq] at hk
        subst hk
        exact ⟨g.2.2.2.1, g.2.2.2.2, g.2.2.1⟩
      · simp only [upd_other _ _ _ _ hts] at hk
        exact e2 t ht k hk
    · simp only [upd_other _ _ _ _ hqp] at hk
      exact e2 t ht k hk
  · simp at hm

theorem beginEpisode_valid (w w' : World) (p d : Nat) (hv : Valid w)
    (hm : w.beginEpisode p d = some w') : Valid w' := by
  have he := beginEpisode_ok w w' p d hv.2.2.2.2.2.2 hm
  unfold World.beginEpisode at hm
  split at hm
  · injection hm with hm; subst hm
    obtain ⟨m, v1, v2, v3, v4, v5, v6⟩ := hv
    exact ⟨m, v1, v2, v3, v4, v5, he⟩
  · simp at hm

theorem settleObligation_valid (w w' : World) (c k : Nat) (t : Status) (hv : Valid w)
    (hm : w.settleObligation c k t = some w') : Valid w' := by
  have hc := settleObligation_ok w w' c k t hv.2.2.2.2.2.1 hm
  unfold World.settleObligation at hm
  split at hm
  · split at hm
    · simp at hm
    · split at hm
      · injection hm with hm; subst hm; exact hv
      · split at hm
        · simp at hm
        · injection hm with hm; subst hm
          obtain ⟨m, v1, v2, v3, v4, v5, v6⟩ := hv
          exact ⟨m, v1, v2, v3, v4, hc, v6⟩
  · simp at hm

end Aincrad.World
