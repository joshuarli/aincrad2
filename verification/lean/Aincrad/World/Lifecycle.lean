import Aincrad.World.Commitments

/-!
Lifecycle: who may start an action (WLD-06), how episodes relate to where people are
(WLD-07), and the band roster consistency membership rests on (WLD-09). Nothing here
revives a dead player; a death releases the band membership it held.
-/

namespace Aincrad.World

/-- A band's roster is ascending, within capacity, made of living members who name the
band, led by one of them, and dissolved exactly when empty; a dissolved band holds no
money and no goods. -/
def GroupsOk (w : World) : Prop :=
  (∀ g, g < w.nGroups →
      (w.roster g).Pairwise (· < ·) ∧ (w.roster g).length ≤ w.rules.capacity
      ∧ (∀ q ∈ w.roster g, q < w.nPlayers ∧ w.alive q = true ∧ w.member q = some g)
      ∧ (w.dissolved g = true ↔ w.roster g = [])
      ∧ (w.leader g = none ↔ w.roster g = [])
      ∧ (∀ l, w.leader g = some l → l ∈ w.roster g)
      ∧ (w.dissolved g = true → w.purse g = 0 ∧ w.store g = []))
  ∧ (∀ p, p < w.nPlayers → ∀ g, w.member p = some g → g < w.nGroups ∧ p ∈ w.roster g)

/-- Player positions and band addresses refer to existing content locations. -/
def LocationsOk (w : World) : Prop :=
  (∀ p, p < w.nPlayers → w.place p < w.nLocations)
  ∧ (∀ g, g < w.nGroups → w.address g < w.nLocations)

/-- A person in an episode is alive and the episode identity was issued; two people
share an episode only where they are in the same place. -/
def EpisodesOk (w : World) : Prop :=
  (∀ p, p < w.nPlayers → ∀ e, w.episode p = some e → w.alive p = true ∧ e.1 < w.nextEpisode)
  ∧ (∀ p q, p < w.nPlayers → q < w.nPlayers → ∀ e f, w.episode p = some e → w.episode q = some f →
      e.1 = f.1 → w.place p = w.place q)
  ∧ LocationsOk w

/-- A person may begin a new voluntary action only while alive and free. -/
def World.canStart (w : World) (p : Nat) : Prop :=
  p < w.nPlayers ∧ w.alive p = true ∧ w.episode p = none

instance (w : World) (p : Nat) : Decidable (w.canStart p) := by
  unfold World.canStart; infer_instance

/-- Begin an episode of `d` minutes. The one primitive through which any voluntary action
starts: it refuses a dead or busy actor without changing anything. -/
def World.beginEpisode (w : World) (p d : Nat) : Option World :=
  if w.canStart p then
    some { w with
      episode := upd w.episode p (some (w.nextEpisode, w.time + d))
      nextEpisode := w.nextEpisode + 1
      wakeGen := upd w.wakeGen p (w.wakeGen p + 1) }
  else none

theorem dead_cannot_start (w : World) (p d : Nat) (h : w.alive p = false) :
    w.beginEpisode p d = none := by
  unfold World.beginEpisode
  have : ¬ w.canStart p := fun hc => by have := hc.2.1; rw [h] at this; cases this
  simp [this]

theorem busy_cannot_start (w : World) (p d : Nat) (e : Nat × Nat) (h : w.episode p = some e) :
    w.beginEpisode p d = none := by
  unfold World.beginEpisode
  have : ¬ w.canStart p := fun hc => by have := hc.2.2; rw [h] at this; cases this
  simp [this]

theorem beginEpisode_ok (w w' : World) (p d : Nat) (hv : EpisodesOk w)
    (h : w.beginEpisode p d = some w') : EpisodesOk w' := by
  unfold World.beginEpisode at h
  split at h
  · rename_i hc
    injection h with h; subst h
    obtain ⟨v1, v2, vl⟩ := hv
    refine ⟨?_, ?_, vl⟩
    · intro q hq e he
      by_cases hqp : q = p
      · subst hqp
        simp only [upd_same, Option.some.injEq] at he
        subst he
        exact ⟨hc.2.1, Nat.lt_succ_self _⟩
      · simp only [upd_other _ _ _ _ hqp] at he
        have := v1 q hq e he
        exact ⟨this.1, Nat.lt_succ_of_lt this.2⟩
    · intro q r hq hr e f he hf hef
      by_cases hqp : q = p
      · subst hqp
        simp only [upd_same, Option.some.injEq] at he
        subst he
        by_cases hrq : r = q
        · subst hrq; rfl
        · simp only [upd_other _ _ _ _ hrq] at hf
          have := (v1 r hr f hf).2
          simp only at hef
          omega
      · simp only [upd_other _ _ _ _ hqp] at he
        by_cases hrp : r = p
        · subst hrp
          simp only [upd_same, Option.some.injEq] at hf
          subst hf
          have := (v1 q hq e he).2
          simp only at hef
          omega
        · simp only [upd_other _ _ _ _ hrp] at hf
          exact v2 q r hq hr e f he hf hef
  · simp at h

end Aincrad.World
