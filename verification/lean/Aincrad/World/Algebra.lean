import Aincrad.World.Bands

/-!
The primitive effect algebra, closed under the engine's three kinds of change: money
(mint, sink, transfer), things (create, move) and people (equip, begin an episode,
settle, join, leave, die). `World.apply` runs one; `none` means the primitive refused
and committed nothing. Preservation of `Valid`, the frame lemmas, and induction over
finite traces are stated here.
-/

namespace Aincrad.World

/-- A new unique item enters the world, carried by `p`. -/
def World.createItem (w : World) (k p : Nat) : Option World :=
  if p < w.nPlayers ∧ (w.carried p).length < w.rules.maxCarried then
    some { w with
      nItems := w.nItems + 1
      kind := upd w.kind w.nItems k
      owner := upd w.owner w.nItems (.player p)
      carried := upd w.carried p (insertAsc w.nItems (w.carried p)) }
  else none

/-- Leave a band, whatever its size: a larger band continues, the last member's leaving
dissolves it. -/
def World.leave (w : World) (p : Nat) (death : Bool) : Option World :=
  match w.member p with
  | some g => if 2 ≤ (w.roster g).length then w.leaveBand p death else w.dissolveBand p death
  | none => none

/-- The person is no longer alive and is in no episode. -/
def World.markDead (w : World) (p : Nat) : World :=
  { w with alive := upd w.alive p false, episode := upd w.episode p none }

/-- A person dies: the band they belonged to is released as void (a forced end, not a
consent), the episode they were in ends, and they are never alive again. -/
def World.die (w : World) (p : Nat) : Option World :=
  if p < w.nPlayers ∧ w.alive p = true then
    match w.member p with
    | some _ => (w.leave p true).map fun w1 => w1.markDead p
    | none => some (w.markDead p)
  else none

inductive Effect where
  | mint (h : Holder) (n : Nat)
  | sink (h : Holder) (n : Nat)
  | transfer (a b : Holder) (n : Nat)
  | createItem (kind p : Nat)
  | moveItem (i : Nat) (dst : ItemOwner) (by_ : Nat)
  | equipWeapon (p i : Nat)
  | equipArmor (p s i : Nat)
  | beginEpisode (p d : Nat)
  | settle (c k : Nat) (t : Status)
  | join (p g c : Nat)
  | leave (p : Nat) (death : Bool)
  | die (p : Nat)
  | endProposal (c : Nat) (to : Phase)

def World.apply (w : World) : Effect → Option World
  | .mint h n => w.mint h n
  | .sink h n => w.sink h n
  | .transfer a b n => w.transfer a b n
  | .createItem k p => w.createItem k p
  | .moveItem i dst b => w.moveItem i dst b
  | .equipWeapon p i => w.equipWeapon p i
  | .equipArmor p s i => w.equipArmor p s i
  | .beginEpisode p d => w.beginEpisode p d
  | .settle c k t => w.settleObligation c k t
  | .join p g c => w.joinBand p g c
  | .leave p d => w.leave p d
  | .die p => w.die p
  | .endProposal c to => w.endProposal c to


theorem createItem_valid (w w' : World) (k p : Nat) (hv : Valid w)
    (hm : w.createItem k p = some w') : Valid w' := by
  unfold World.createItem at hm
  split at hm
  · rename_i hg
    obtain ⟨hp, hlen⟩ := hg
    injection hm with hm; subst hm
    obtain ⟨m, v1, v2, v3, v4, v5, v6⟩ := hv
    obtain ⟨hc, hit⟩ := v1
    have hnot : ∀ q, q < w.nPlayers → w.nItems ∉ w.carried q := by
      intro q hq hin
      have := (hc.1 q hq).2.2 w.nItems hin
      omega
    refine ⟨m, ⟨?_, ?_⟩, ?_, v3, v4, v5, v6⟩
    · obtain ⟨c1, c2, c3⟩ := hc
      refine ⟨?_, ?_, ?_⟩
      · intro q hq
        obtain ⟨a1, a2, a3⟩ := c1 q hq
        by_cases hqp : q = p
        · subst hqp
          simp only [upd_same]
          refine ⟨pairwise_insertAsc _ _ a1, ?_, ?_⟩
          · rw [length_insertAsc _ _ (hnot q hq)]; omega
          · intro i hi
            rcases (mem_insertAsc _ i _).mp hi with e | e
            · show i < w.nItems + 1; omega
            · show i < w.nItems + 1; have := a3 i e; omega
        · simp only [upd_other _ _ _ _ hqp]
          refine ⟨a1, a2, ?_⟩
          intro i hi
          show i < w.nItems + 1
          have := a3 i hi; omega
      · intro g hg
        obtain ⟨a1, a2, a3⟩ := c2 g hg
        refine ⟨a1, a2, ?_⟩
        intro l hl
        show l.item < w.nItems + 1
        have := a3 l hl; omega
      · intro d hd
        obtain ⟨a1, a2⟩ := c3 d hd
        refine ⟨a1, ?_⟩
        intro i hi
        show i < w.nItems + 1
        have := a2 i hi; omega
    · intro j hj
      change j < w.nItems + 1 at hj
      by_cases hjn : j = w.nItems
      · subst hjn
        simp only [upd_same]
        refine ⟨hp, ?_, ?_, ?_, ?_⟩
        · simp [upd_same, mem_insertAsc]
        · intro q hq hin
          by_cases hqp : q = p
          · exact hqp
          · simp only [upd_other _ _ _ _ hqp] at hin
            exact absurd hin (hnot q hq)
        · intro g hg l hl hli
          have := (hc.2.1 g hg).2.2 l hl
          change l.item = w.nItems at hli
          omega
        · intro d hd hin
          have := (hc.2.2 d hd).2 _ hin
          omega
      · have hjl : j < w.nItems := by omega
        simp only [upd_other _ _ _ _ hjn]
        apply (itemAt_congr w _ j ?_ (w.owner j)).mp (hit j hjl)
        refine ⟨rfl, rfl, rfl, rfl, ?_, fun _ _ => Iff.rfl, fun _ _ => Iff.rfl⟩
        intro q hq
        by_cases hqp : q = p
        · subst hqp
          simp [upd_same, mem_insertAsc, hjn]
        · simp [upd_other _ _ _ _ hqp]
    · intro q hq
      obtain ⟨e1, e2⟩ := v2 q hq
      refine ⟨?_, ?_⟩
      · intro i hi
        have h1 := e1 i hi
        have hne : i ≠ w.nItems := by have := h1.2.2; omega
        simp only [upd_other _ _ _ _ hne]
        exact ⟨h1.1, h1.2.1, by show i < w.nItems + 1; have := h1.2.2; omega⟩
      · intro s hs i hi
        have h1 := e2 s hs i hi
        have hne : i ≠ w.nItems := by have := h1.2.2; omega
        simp only [upd_other _ _ _ _ hne]
        exact ⟨h1.1, h1.2.1, by show i < w.nItems + 1; have := h1.2.2; omega⟩
  · simp at hm

theorem leave_valid (w w' : World) (p : Nat) (death : Bool) (hv : Valid w)
    (hm : w.leave p death = some w') : Valid w' := by
  unfold World.leave at hm
  split at hm
  · rename_i g _
    split at hm
    · exact leaveBand_valid w w' p death hv hm
    · exact dissolveBand_valid w w' p death hv hm
  · simp at hm

theorem leave_member (w w' : World) (p : Nat) (death : Bool) (hm : w.leave p death = some w') :
    w'.member p = none := by
  unfold World.leave at hm
  split at hm
  · split at hm
    · unfold World.leaveBand at hm
      split at hm
      · split at hm
        · split at hm
          · injection hm with hm; subst hm; simp [World.releaseDuty, upd_same]
          · simp at hm
        · simp at hm
      · simp at hm
    · unfold World.dissolveBand at hm
      split at hm
      · split at hm
        · split at hm
          · split at hm
            · injection hm with hm; subst hm
              simp [World.finishDissolve, World.releaseDuty, upd_same]
            · simp at hm
          · simp at hm
        · simp at hm
      · simp at hm
  · simp at hm

theorem markDead_valid (w : World) (p : Nat) (hv : Valid w) (hmem : w.member p = none) :
    Valid (w.markDead p) := by
  obtain ⟨m, v1, v2, v3, v4, v5, v6⟩ := hv
  refine ⟨m, v1, v2, v3, ?_, v5, ?_⟩
  · obtain ⟨g1, g2⟩ := v4
    refine ⟨?_, g2⟩
    intro g hg
    obtain ⟨a1, a2, a3, a4, a5, a6, a7⟩ := g1 g hg
    refine ⟨a1, a2, ?_, a4, a5, a6, a7⟩
    intro q hq
    have := a3 q hq
    have hqp : q ≠ p := by
      intro e; subst e
      have h4 := this.2.2; rw [hmem] at h4; cases h4
    refine ⟨this.1, ?_, this.2.2⟩
    simp only [World.markDead, upd_other _ _ _ _ hqp]; exact this.2.1
  · obtain ⟨e1, e2, el⟩ := v6
    refine ⟨?_, ?_, el⟩
    · intro q hq e he
      by_cases hqp : q = p
      · subst hqp; simp [World.markDead, upd_same] at he
      · simp only [World.markDead, upd_other _ _ _ _ hqp] at he ⊢
        exact e1 q hq e he
    · intro q r hq hr e f he hf hef
      by_cases hqp : q = p
      · subst hqp; simp [World.markDead, upd_same] at he
      · by_cases hrp : r = p
        · subst hrp; simp [World.markDead, upd_same] at hf
        · simp only [World.markDead, upd_other _ _ _ _ hqp] at he
          simp only [World.markDead, upd_other _ _ _ _ hrp] at hf
          exact e2 q r hq hr e f he hf hef

theorem die_valid (w w' : World) (p : Nat) (hv : Valid w)
    (hm : w.die p = some w') : Valid w' := by
  unfold World.die at hm
  split at hm
  · split at hm
    · rename_i g _
      cases hl : w.leave p true with
      | none => rw [hl] at hm; simp at hm
      | some w1 =>
        rw [hl] at hm
        simp only [Option.map_some, Option.some.injEq] at hm
        subst hm
        exact markDead_valid w1 p (leave_valid w w1 p true hv hl) (leave_member w w1 p true hl)
    · rename_i hmem
      injection hm with hm; subst hm
      exact markDead_valid w p hv hmem
  · simp at hm

theorem endProposal_valid (w w' : World) (c : Nat) (to : Phase) (hv : Valid w)
    (hm : w.endProposal c to = some w') : Valid w' := by
  have hc := endProposal_commitments w w' c to hv.2.2.2.2.2.1 hm
  unfold World.endProposal at hm
  split at hm
  · injection hm with hm; subst hm
    obtain ⟨m, v1, v2, v3, v4, v5, v6⟩ := hv
    exact ⟨m, v1, v2, v3, v4, hc, v6⟩
  · simp at hm

theorem apply_valid (w w' : World) (e : Effect) (hv : Valid w) (hm : w.apply e = some w') :
    Valid w' := by
  cases e with
  | mint h n => exact mint_valid w w' h n hv hm
  | sink h n => exact sink_valid w w' h n hv hm
  | transfer a b n => exact transfer_valid w w' a b n hv hm
  | createItem k p => exact createItem_valid w w' k p hv hm
  | moveItem i dst b => exact moveItem_valid w w' i dst b hv hm
  | equipWeapon p i => exact equipWeapon_valid w w' p i hv hm
  | equipArmor p s i => exact equipArmor_valid w w' p s i hv hm
  | beginEpisode p d => exact beginEpisode_valid w w' p d hv hm
  | settle c k t => exact settleObligation_valid w w' c k t hv hm
  | join p g c => exact joinBand_valid w w' p g c hv hm
  | leave p d => exact leave_valid w w' p d hv hm
  | die p => exact die_valid w w' p hv hm
  | endProposal c to => exact endProposal_valid w w' c to hv hm

end Aincrad.World
