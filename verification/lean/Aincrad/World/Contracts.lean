import Aincrad.World.Init

/-!
The statements the contract register names, each with the proof that closes it. Every
one is about the model: none says the engine satisfies it (the conformance runs do
that, for the registered cases).
-/

namespace Aincrad.World

/-! ### WLD-02: one location -/

/-- The owner values that no container lists: lying at a place, or destroyed. -/
def ItemOwner.unlisted : ItemOwner → Prop
  | .location _ => True
  | .destroyed => True
  | _ => False

/-- An item has exactly one location. Two descriptions of where it is agree, except that
containers cannot tell lying at one place from lying at another, or from being destroyed:
those are told apart by the owner field alone. Everywhere else the containers decide. -/
theorem itemAt_unique (w : World) (i : Nat) (o1 o2 : ItemOwner)
    (h1 : ItemAt w i o1) (h2 : ItemAt w i o2) :
    o1 = o2 ∨ (o1.unlisted ∧ o2.unlisted) := by
  cases o1 <;> cases o2 <;>
    simp only [ItemAt, Nowhere, NoCarry, NoStore, NoFurnish, ItemOwner.unlisted] at h1 h2 ⊢ <;> first
    | (right; exact ⟨trivial, trivial⟩)
    | (left; congr 1; grind)
    | (left; rfl)
    | (exfalso; grind)

/-- Owner field, container and equipment agree: an equipped item is owned by its wearer. -/
theorem equipped_is_owned (w : World) (hv : Valid w) (p i : Nat) (hp : p < w.nPlayers)
    (h : w.weapon p = some i) : w.owner i = .player p ∧ i ∈ w.carried p := by
  have he := (hv.2.2.1 p hp).1 i h
  refine ⟨he.1, ?_⟩
  have hat := hv.2.1.2 i he.2.2
  rw [he.1] at hat
  exact hat.2.1

/-! ### WLD-03: money -/

/-- The accounting identity holds in every valid world. -/
theorem valid_money_identity (w : World) (hv : Valid w) :
    w.moneyInitial + w.moneySources = w.holdings + w.moneySinks := hv.1

/-- A mint is the only way value enters and is recorded exactly once: the minted counter
rises by the amount and nothing else counted changes. -/
theorem mint_counts_once (w w' : World) (h : Holder) (n : Nat) (hm : w.mint h n = some w') :
    w'.moneySources = w.moneySources + n ∧ w'.moneySinks = w.moneySinks
      ∧ w'.moneyInitial = w.moneyInitial := by
  unfold World.mint at hm
  split at hm
  · injection hm with hm; subst hm
    obtain ⟨f1, _, f3, _⟩ := set_frame w h (w.get h + n)
    exact ⟨rfl, f3, f1⟩
  · simp at hm

/-- A sink is the only way value leaves and is recorded exactly once. -/
theorem sink_counts_once (w w' : World) (h : Holder) (n : Nat) (hm : w.sink h n = some w') :
    w'.moneySinks = w.moneySinks + n ∧ w'.moneySources = w.moneySources
      ∧ w'.moneyInitial = w.moneyInitial := by
  unfold World.sink at hm
  split at hm
  · injection hm with hm; subst hm
    obtain ⟨f1, f2, _, _⟩ := set_frame w h (w.get h - n)
    exact ⟨rfl, f2, f1⟩
  · simp at hm

/-! ### WLD-04: things -/

/-- Creating a unique item adds exactly one, with the next identity, owned and carried
by the named person, and moves no other item. -/
theorem createItem_fresh (w w' : World) (k p : Nat) (h : w.createItem k p = some w') :
    w'.nItems = w.nItems + 1 ∧ w'.owner w.nItems = .player p ∧ w'.kind w.nItems = k
      ∧ (∀ j, j < w.nItems → w'.owner j = w.owner j ∧ w'.kind j = w.kind j) := by
  unfold World.createItem at h
  split at h
  · injection h with h; subst h
    refine ⟨rfl, by simp [upd_same], by simp [upd_same], ?_⟩
    intro j hj
    have hne : j ≠ w.nItems := by omega
    exact ⟨by simp [upd_other _ _ _ _ hne], by simp [upd_other _ _ _ _ hne]⟩
  · simp at h

/-- A destroyed item is gone for good: it is never moved again. -/
theorem destroyed_is_final (w : World) (i : Nat) (dst : ItemOwner) (b : Nat)
    (h : w.owner i = .destroyed) : w.moveItem i dst b = none := by
  unfold World.moveItem
  have : ¬ (i < w.nItems ∧ w.owner i ≠ .destroyed ∧ (w.detach i).hasRoom dst) :=
    fun hh => hh.2.1 h
  simp [this]

/-- A committed move puts the item where it was sent and moves no other item. -/
theorem moveItem_effect (w w' : World) (i : Nat) (dst : ItemOwner) (b : Nat)
    (h : w.moveItem i dst b = some w') :
    w'.owner i = dst ∧ ∀ j, j ≠ i → w'.owner j = w.owner j := by
  unfold World.moveItem at h
  split at h
  · injection h with h; subst h
    obtain ⟨c1, c2, c3, c4, c5, c6, c7⟩ := detach_counts w i
    rw [attach_owner, c6]
    exact ⟨by simp [upd_same], fun j hj => by simp [upd_other _ _ _ _ hj]⟩
  · simp at h

/-! ### WLD-05: primitives commit or refuse; a turn is not atomic -/

/-- A failed act changes nothing and the turn goes on from the same world. -/
theorem failed_act_changes_nothing (w : World) (p i : Nat) (a : Act) (as : List Act)
    (fs : List (Nat × Failure)) (evs : List String) (f : Failure)
    (h : w.stepAct p a = .error f) :
    w.runActs p (a :: as) i fs evs = w.runActs p as (i + 1) ((i, f) :: fs) evs := by
  simp only [World.runActs, h]

/-- A committed act persists when a later act of the same turn fails. -/
theorem committed_act_persists (w : World) (p i : Nat) (a : Act) (as : List Act)
    (fs : List (Nat × Failure)) (evs : List String) (o : ActOut)
    (h : w.stepAct p a = .ok o) :
    w.runActs p (a :: as) i fs evs = o.world.runActs p as (i + 1) fs (evs ++ o.events) := by
  simp only [World.runActs, h]

/-! ### WLD-06: the dead -/

/-- A dead actor's turn is refused whole: nothing runs and nothing changes. -/
theorem dead_turn_refused (w : World) (t : Turn) (h : w.alive t.actor = false) :
    (w.applyTurn t).world = w ∧ (w.applyTurn t).failures = [] ∧ (w.applyTurn t).events = []
      ∧ (w.applyTurn t).action = some .invalidParams := by
  unfold World.applyTurn
  have : ¬ (t.actor < w.nPlayers ∧ w.alive t.actor = true) := fun hh => by
    have := hh.2; rw [h] at this; cases this
  simp [this]

/-- A busy actor's turn is refused whole as well: the acts of a second turn never run
beside the unfinished first. -/
theorem busy_turn_refused (w : World) (t : Turn) (e : Nat × Nat) (h : w.episode t.actor = some e) :
    (w.applyTurn t).world = w ∧ (w.applyTurn t).failures = []
      ∧ (w.applyTurn t).action = some .invalidParams := by
  unfold World.applyTurn
  by_cases h1 : t.actor < w.nPlayers ∧ w.alive t.actor = true
  · have h2 : w.rules.maxActs < t.acts.length ∨ w.episode t.actor ≠ none :=
      Or.inr (by rw [h]; simp)
    simp [h1, h2]
  · simp [h1]

/-- Death releases the band as a forced end, not a consent, and the person stays dead. -/
theorem die_effect (w w' : World) (p : Nat) (h : w.die p = some w') :
    w'.member p = none ∧ w'.alive p = false ∧ w'.episode p = none := by
  unfold World.die at h
  split at h
  · split at h
    · cases hl : w.leave p true with
      | none => rw [hl] at h; simp at h
      | some w1 =>
        rw [hl] at h
        simp only [Option.map_some, Option.some.injEq] at h
        subst h
        have hm := leave_member w w1 p true hl
        exact ⟨by simpa [World.markDead] using hm, by simp [World.markDead, upd_same],
          by simp [World.markDead, upd_same]⟩
    · rename_i hmem
      injection h with h; subst h
      exact ⟨by simpa [World.markDead] using hmem, by simp [World.markDead, upd_same],
        by simp [World.markDead, upd_same]⟩
  · simp at h

/-! ### WLD-07: episodes and place -/

/-- Everyone in an episode is alive. -/
theorem episode_requires_life (w : World) (hv : Valid w) (p : Nat) (hp : p < w.nPlayers)
    (e : Nat × Nat) (h : w.episode p = some e) : w.alive p = true :=
  (hv.2.2.2.2.2.2.1 p hp e h).1

/-- Two people in one episode are in one place. -/
theorem shared_episode_shares_place (w : World) (hv : Valid w) (p q : Nat) (hp : p < w.nPlayers)
    (hq : q < w.nPlayers) (e f : Nat × Nat) (hpe : w.episode p = some e) (hqf : w.episode q = some f)
    (h : e.1 = f.1) : w.place p = w.place q :=
  hv.2.2.2.2.2.2.2 p q hp hq e f hpe hqf h

/-! ### WLD-08: commitments -/

/-- A settlement of an obligation that already ended is the identity (and emits no
receipt): the first terminal outcome stands. -/
theorem settle_terminal_is_identity (w : World) (c k : Nat) (t : Status) (o : Obligation)
    (hc : c < w.nCommitments) (hk : k < (w.obligations c).length) (ht : t ≠ .pending)
    (ho : (w.obligations c)[k]? = some o) (hs : o.status ≠ .pending) :
    w.settleObligation c k t = some w := by
  have hk' : (w.obligations c)[k] = o := by
    have := List.getElem?_eq_getElem hk
    rw [ho] at this; injection this with this; exact this.symm
  unfold World.settleObligation
  simp [hc, hk, ht, hk', hs]

/-! ### WLD-09: membership -/

/-- Joining is refused for someone already in a band: consent never moves a member. -/
theorem join_refused_for_member (w : World) (p g c b : Nat) (h : w.member p = some b) :
    w.joinBand p g c = none := by
  unfold World.joinBand
  have : ¬ (p < w.nPlayers ∧ w.alive p = true ∧ w.member p = none ∧ g < w.nGroups
      ∧ w.dissolved g = false ∧ w.roster g ≠ [] ∧ (w.roster g).length < w.rules.capacity
      ∧ c < w.nCommitments ∧ w.phase c = .open_) := fun hh => by
    have := hh.2.2.1; rw [h] at this; cases this
  simp [this]

/-- Joining is refused for the dead. -/
theorem join_refused_for_dead (w : World) (p g c : Nat) (h : w.alive p = false) :
    w.joinBand p g c = none := by
  unfold World.joinBand
  have : ¬ (p < w.nPlayers ∧ w.alive p = true ∧ w.member p = none ∧ g < w.nGroups
      ∧ w.dissolved g = false ∧ w.roster g ≠ [] ∧ (w.roster g).length < w.rules.capacity
      ∧ c < w.nCommitments ∧ w.phase c = .open_) := fun hh => by
    have := hh.2.1; rw [h] at this; cases this
  simp [this]

/-- Joining is refused for a full band. -/
theorem join_refused_when_full (w : World) (p g c : Nat) (h : w.rules.capacity ≤ (w.roster g).length) :
    w.joinBand p g c = none := by
  unfold World.joinBand
  have : ¬ (p < w.nPlayers ∧ w.alive p = true ∧ w.member p = none ∧ g < w.nGroups
      ∧ w.dissolved g = false ∧ w.roster g ≠ [] ∧ (w.roster g).length < w.rules.capacity
      ∧ c < w.nCommitments ∧ w.phase c = .open_) := fun hh => by
    have := hh.2.2.2.2.2.2.1; omega
  simp [this]

/-- Leaving by choice withdraws the duty; a forced end voids it. The two are distinct. -/
theorem leave_status (w w' : World) (p : Nat) (death : Bool) (g c k : Nat)
    (hg : w.member p = some g) (hc : w.memberPromise p = some c) (hk : w.dutyIndex c p g = some k)
    (h : w.leaveBand p death = some w') :
    (w'.obligations c)[k]? = some ⟨p, .membership g, if death then .void else .withdrawn⟩ := by
  unfold World.leaveBand at h
  rw [hg, hc] at h
  simp only [hk] at h
  split at h
  · injection h with h; subst h
    obtain ⟨hkl, hw, hd, hs⟩ := dutyIndex_spec w c p g k hk
    simp only [World.releaseDuty, upd_same, settleAt]
    rw [List.getElem?_mapIdx, List.getElem?_eq_getElem hkl]
    simp [hw, hd, hs, Status.settle]
  · simp at h

/-! ### WLD-12: composition over traces -/

/-- A trace of two parts is the second run on the result of the first. -/
theorem run_append (es fs : List Effect) : ∀ w : World,
    w.run (es ++ fs) = (w.run es).bind (fun w1 => w1.run fs) := by
  induction es with
  | nil => intro w; simp [World.run]
  | cons e es ih =>
    intro w
    simp only [List.cons_append, World.run]
    cases w.apply e with
    | none => rfl
    | some w1 => exact ih w1

/-- A transfer touches money alone: every other component is as it was. -/
theorem transfer_frame (w w' : World) (a b : Holder) (n : Nat) (h : w.transfer a b n = some w') :
    w'.carried = w.carried ∧ w'.store = w.store ∧ w'.furnished = w.furnished ∧ w'.owner = w.owner
      ∧ w'.weapon = w.weapon ∧ w'.armor = w.armor ∧ w'.alive = w.alive ∧ w'.nItems = w.nItems := by
  unfold World.transfer at h
  split at h
  · injection h with h; subst h
    obtain ⟨_, _, _, _, _, _, g7, g8, g9, g10, g11, _, g13, g14, _, g16, _⟩ :=
      set_frame (w.set a (w.get a - n)) b ((w.set a (w.get a - n)).get b + n)
    obtain ⟨_, _, _, _, _, _, f7, f8, f9, f10, f11, _, f13, f14, _, f16, _⟩ :=
      set_frame w a (w.get a - n)
    exact ⟨by rw [g8, f8], by rw [g9, f9], by rw [g10, f10], by rw [g7, f7], by rw [g13, f13],
      by rw [g14, f14], by rw [g16, f16], by rw [g11, f11]⟩
  · simp at h

/-- Moving an item touches nothing but the containers, the owner field and equipment: no
money, membership, commitment or episode changes. -/
theorem moveItem_frame (w w' : World) (i : Nat) (dst : ItemOwner) (b : Nat)
    (h : w.moveItem i dst b = some w') : Frame w w' := by
  unfold World.moveItem at h
  split at h
  · injection h with h; subst h
    exact (detach_frame w i).trans (attach_frame _ i dst b)
  · simp at h

end Aincrad.World
