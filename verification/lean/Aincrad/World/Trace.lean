import Aincrad.World.Footprints

/-!
Finite traces (WLD-12): a trace is a list of primitive effects run in order. Each
step either commits or the whole trace is refused at that step with the state it had.
No named invariant can be broken by any trace (induction on the list), no trace
brings a dead person back, and the frame lemmas say which components a primitive
leaves alone.
-/

namespace Aincrad.World

/-- Fields that some effect in the sequence may write. This is a static union of the
primitive write sets; successful and refused executions cannot introduce writes. -/
def World.traceWrites : List Effect → EffectField → Bool
  | [], _ => false
  | e :: es, field => e.writesField field || World.traceWrites es field

/-- Run effects in order; a refused step stops the run and reports where. -/
def World.run (w : World) : List Effect → Option World
  | [] => some w
  | e :: es =>
    match w.apply e with
    | some w1 => w1.run es
    | none => none

/-- The prefix a run committed before one effect refused: the state the caller keeps. -/
def World.runPrefix (w : World) : List Effect → World
  | [] => w
  | e :: es =>
    match w.apply e with
    | some w1 => w1.runPrefix es
    | none => w

/-- A successful finite effect trace preserves every field absent from its write set. -/
theorem run_footprint (es : List Effect) (w w' : World)
    (h : w.run es = some w') :
    ∀ field, World.traceWrites es field = false → World.sameField w w' field := by
  induction es generalizing w w' with
  | nil =>
      intro field _
      simp only [World.run] at h
      cases h
      cases field <;> rfl
  | cons e es ih =>
      intro field hnot
      simp only [World.traceWrites, Bool.or_eq_false_iff] at hnot
      simp only [World.run] at h
      cases hs : w.apply e with
      | none => simp [hs] at h
      | some middle =>
          rw [hs] at h
          have hstep := apply_footprint w middle e hs
          have hfirst := hstep field hnot.1
          have htail := ih middle w' h field hnot.2
          exact sameField_trans field hfirst htail

/-- A refused finite trace keeps the original state after its committed prefix, whose
fields can change only if some attempted effect writes them. -/
theorem runPrefix_footprint (es : List Effect) (w : World) :
    ∀ field, World.traceWrites es field = false →
      World.sameField w (w.runPrefix es) field := by
  induction es generalizing w with
  | nil =>
      intro field _
      exact sameField_refl w field
  | cons e es ih =>
      intro field hnot
      simp only [World.traceWrites, Bool.or_eq_false_iff] at hnot
      simp only [World.runPrefix]
      cases hs : w.apply e with
      | none => exact sameField_refl w field
      | some middle =>
          have hstep := apply_footprint w middle e hs
          have hfirst := hstep field hnot.1
          have htail := ih middle field hnot.2
          exact sameField_trans field hfirst htail

theorem run_valid (es : List Effect) : ∀ (w w' : World), Valid w → w.run es = some w' → Valid w' := by
  induction es with
  | nil => intro w w' hv h; simp [World.run] at h; subst h; exact hv
  | cons e es ih =>
    intro w w' hv h
    unfold World.run at h
    cases hs : w.apply e with
    | none => rw [hs] at h; simp at h
    | some w1 =>
      rw [hs] at h
      exact ih w1 w' (apply_valid w w1 e hv hs) h

/-- Whatever prefix of a trace commits, the kept state is valid: a refusal in the
middle of a trace never leaves a broken world. -/
theorem runPrefix_valid (es : List Effect) : ∀ (w : World), Valid w → Valid (w.runPrefix es) := by
  induction es with
  | nil => intro w hv; exact hv
  | cons e es ih =>
    intro w hv
    unfold World.runPrefix
    cases hs : w.apply e with
    | none => exact hv
    | some w1 => exact ih w1 (apply_valid w w1 e hv hs)

theorem mint_alive (w w' : World) (h : Holder) (n : Nat) (hm : w.mint h n = some w') : w'.alive = w.alive := by
  unfold World.mint at hm
  split at hm
  · injection hm with hm; subst hm; exact set_alive w h _
  · simp at hm

theorem sink_alive (w w' : World) (h : Holder) (n : Nat) (hm : w.sink h n = some w') : w'.alive = w.alive := by
  unfold World.sink at hm
  split at hm
  · injection hm with hm; subst hm; exact set_alive w h _
  · simp at hm

theorem transfer_alive (w w' : World) (a b : Holder) (n : Nat) (hm : w.transfer a b n = some w') :
    w'.alive = w.alive := by
  unfold World.transfer at hm
  split at hm
  · injection hm with hm; subst hm
    rw [set_alive, set_alive]
  · simp at hm

theorem moveItem_alive (w w' : World) (i : Nat) (dst : ItemOwner) (b : Nat)
    (hm : w.moveItem i dst b = some w') : w'.alive = w.alive := by
  unfold World.moveItem at hm
  split at hm
  · injection hm with hm; subst hm
    exact ((detach_frame w i).trans (attach_frame (w.detach i) i dst b)).alive
  · simp at hm

theorem leave_alive (w w' : World) (p : Nat) (d : Bool) (hm : w.leave p d = some w') :
    w'.alive = w.alive := by
  unfold World.leave at hm
  split at hm
  · split at hm
    · unfold World.leaveBand at hm
      split at hm
      · split at hm
        · split at hm
          · injection hm with hm; subst hm; rfl
          · simp at hm
        · simp at hm
      · simp at hm
    · unfold World.dissolveBand at hm
      split at hm
      · split at hm
        · split at hm
          · split at hm
            · rename_i w1 htr
              injection hm with hm; subst hm
              exact (transfer_alive w w1 _ _ _ htr)
            · simp at hm
          · simp at hm
        · simp at hm
      · simp at hm
  · simp at hm

/-- Nothing in the algebra makes a dead person alive (WLD-06): there is no implicit
restoration. -/
theorem apply_alive (w w' : World) (e : Effect) (hm : w.apply e = some w') :
    ∀ q, w'.alive q = true → w.alive q = true := by
  intro q hq
  cases e with
  | mint h n => rw [mint_alive w w' h n hm] at hq; exact hq
  | sink h n => rw [sink_alive w w' h n hm] at hq; exact hq
  | transfer a b n => rw [transfer_alive w w' a b n hm] at hq; exact hq
  | moveItem i dst b => rw [moveItem_alive w w' i dst b hm] at hq; exact hq
  | leave p d => rw [leave_alive w w' p d hm] at hq; exact hq
  | createItem k p =>
    change w.createItem k p = some w' at hm
    unfold World.createItem at hm
    split at hm
    · injection hm with hm; subst hm; exact hq
    · simp at hm
  | equipWeapon p i =>
    change w.equipWeapon p i = some w' at hm
    unfold World.equipWeapon at hm
    split at hm
    · injection hm with hm; subst hm; exact hq
    · simp at hm
  | equipArmor p s i =>
    change w.equipArmor p s i = some w' at hm
    unfold World.equipArmor at hm
    split at hm
    · injection hm with hm; subst hm; exact hq
    · simp at hm
  | beginEpisode p d =>
    change w.beginEpisode p d = some w' at hm
    unfold World.beginEpisode at hm
    split at hm
    · injection hm with hm; subst hm; exact hq
    · simp at hm
  | settle c k t =>
    change w.settleObligation c k t = some w' at hm
    unfold World.settleObligation at hm
    split at hm
    · split at hm
      · simp at hm
      · split at hm
        · injection hm with hm; subst hm; exact hq
        · split at hm
          · simp at hm
          · injection hm with hm; subst hm; exact hq
    · simp at hm
  | endProposal c to =>
    change w.endProposal c to = some w' at hm
    unfold World.endProposal at hm
    split at hm
    · injection hm with hm; subst hm; exact hq
    · simp at hm
  | join p g c =>
    change w.joinBand p g c = some w' at hm
    unfold World.joinBand at hm
    split at hm
    · injection hm with hm; subst hm; exact hq
    · simp at hm
  | die p =>
    change w.die p = some w' at hm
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
          have f := leave_alive w w1 p true hl
          by_cases hqp : q = p
          · subst hqp; simp [World.markDead, upd_same] at hq
          · simp only [World.markDead, upd_other _ _ _ _ hqp] at hq
            rw [f] at hq; exact hq
      · injection hm with hm; subst hm
        by_cases hqp : q = p
        · subst hqp; simp [World.markDead, upd_same] at hq
        · simp only [World.markDead, upd_other _ _ _ _ hqp] at hq; exact hq
    · simp at hm

/-- A dead person stays dead across any committed trace. -/
theorem run_alive (es : List Effect) : ∀ (w w' : World) (q : Nat),
    w.run es = some w' → w'.alive q = true → w.alive q = true := by
  induction es with
  | nil => intro w w' q h hq; simp [World.run] at h; subst h; exact hq
  | cons e es ih =>
    intro w w' q h hq
    unfold World.run at h
    cases hs : w.apply e with
    | none => rw [hs] at h; simp at h
    | some w1 =>
      rw [hs] at h
      exact apply_alive w w1 e hs q (ih w1 w' q h hq)

end Aincrad.World
