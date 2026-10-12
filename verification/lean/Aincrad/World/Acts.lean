import Aincrad.World.Trace

/-!
The turn layer: how the engine's instant acts and the wait that ends every turn use
the primitive effects. A turn is *not* atomic: each act commits or fails on its own
and an earlier act's effect persists when a later one fails. Atomicity is stated only
for the primitive (`World.apply`), which this layer uses and never bypasses.

Only acts whose rules the model states are here; the order of the guards follows the
order the engine tests them in, because the failure class names the first one that
fails.
-/

namespace Aincrad.World

inductive Failure where
  | invalidParams
  | insufficientCol
  | missingItems
  | notAtLocation
  | noRoom
  deriving DecidableEq, Repr

def Failure.id : Failure → String
  | .invalidParams => "invalid-params"
  | .insufficientCol => "insufficient-col"
  | .missingItems => "missing-items"
  | .notAtLocation => "not-at-location"
  | .noRoom => "no-room"

inductive Act where
  | givePurse (amount : Nat)
  | payFromPurse (to amount : Nat)
  | equip (item : Nat)
  | groupStow (items : List Nat)
  | groupTake (items : List Nat)
  | leaveGroup
  deriving Repr

structure Turn where
  actor : Nat
  acts : List Act
  /-- Minutes of the wait that ends the turn. -/
  wait : Nat

/-- Largest amount a purse act may name (a signed 32-bit amount). -/
def actLimit : Nat := 2147483647

/-- The chronicle receipts and the outcome of one act. -/
structure ActOut where
  world : World
  events : List String

/-- The items of a bundle, ascending and without repeats, or `none` when one is named
twice (the engine refuses a repeated unique item before it looks further). -/
def distinctItems : List Nat → Option (List Nat)
  | [] => some []
  | i :: is =>
    if i ∈ is then none else
      match distinctItems is with
      | some rest => some (insertAsc i rest)
      | none => none

/-- Move each item to `dst` in order; all or none (each move is itself atomic and the
guards were checked together first). -/
def World.moveAll (w : World) (items : List Nat) (dst : ItemOwner) (by_ : Nat) : Option World :=
  items.foldlM (fun w i => w.moveItem i dst by_) w

/-- Give to the band purse. -/
def World.actGivePurse (w : World) (p amount : Nat) : Except Failure ActOut :=
  match w.member p with
  | none => .error .invalidParams
  | some g =>
    if amount = 0 ∨ actLimit < amount then .error .invalidParams
    else if w.wallet p < amount then .error .insufficientCol
    else if purseLimit < w.purse g + amount then .error .invalidParams
    else
      match w.transfer (.wallet p) (.purse g) amount with
      | some w' => .ok ⟨w', ["purse-given"]⟩
      | none => .error .invalidParams

/-- The leader pays from the band purse to a living person. -/
def World.actPayFromPurse (w : World) (p to amount : Nat) : Except Failure ActOut :=
  match w.member p with
  | none => .error .invalidParams
  | some g =>
    if w.leader g ≠ some p then .error .invalidParams
    else if amount = 0 ∨ actLimit < amount ∨ ¬ (to < w.nPlayers ∧ w.alive to = true) then
      .error .invalidParams
    else if w.purse g < amount then .error .insufficientCol
    else if purseLimit < w.wallet to + amount then .error .invalidParams
    else
      match w.transfer (.purse g) (.wallet to) amount with
      | some w' => .ok ⟨w', ["purse-paid"]⟩
      | none => .error .invalidParams

/-- Wield or wear an item the actor owns. -/
def World.actEquip (w : World) (p item : Nat) : Except Failure ActOut :=
  if item < w.nItems ∧ w.owner item = .player p then
    if w.rules.isWeapon (w.kind item) = true then
      match w.equipWeapon p item with
      | some w' => .ok ⟨w', []⟩
      | none => .error .invalidParams
    else
      match w.rules.armorSlot (w.kind item) with
      | some s =>
        match w.equipArmor p s item with
        | some w' => .ok ⟨w', []⟩
        | none => .error .invalidParams
      | none => .error .invalidParams
  else .error .missingItems

/-- Put owned items into the band store, at the band's address. -/
def World.actGroupStow (w : World) (p : Nat) (items : List Nat) : Except Failure ActOut :=
  match w.member p with
  | none => .error .invalidParams
  | some g =>
    if w.address g ≠ w.place p then .error .notAtLocation
    else if items = [] then .error .invalidParams
    else
      match distinctItems items with
      | none => .error .missingItems
      | some sorted =>
        if w.rules.maxStore < (w.store g).length + sorted.length then .error .noRoom
        else if ¬ (∀ i ∈ sorted, i < w.nItems ∧ w.owner i = .player p) then .error .missingItems
        else
          match w.moveAll sorted (.group g) p with
          | some w' => .ok ⟨w', sorted.map (fun _ => "item-transferred") ++ ["group-stored"]⟩
          | none => .error .noRoom

/-- Take stored items out of the band store, at the band's address. -/
def World.actGroupTake (w : World) (p : Nat) (items : List Nat) : Except Failure ActOut :=
  match w.member p with
  | none => .error .invalidParams
  | some g =>
    if w.address g ≠ w.place p then .error .notAtLocation
    else if items = [] then .error .invalidParams
    else
      match distinctItems items with
      | none => .error .missingItems
      | some sorted =>
        if ¬ (∀ i ∈ sorted, ∃ l ∈ w.store g, l.item = i) then .error .missingItems
        else if w.rules.maxCarried < (w.carried p).length + sorted.length then .error .noRoom
        else
          match w.moveAll sorted (.player p) p with
          | some w' => .ok ⟨w', sorted.map (fun _ => "item-transferred") ++ ["group-taken"]⟩
          | none => .error .noRoom

/-- Leave the band by choice: the duty is withdrawn, not voided. -/
def World.actLeave (w : World) (p : Nat) : Except Failure ActOut :=
  match w.member p with
  | none => .error .invalidParams
  | some g =>
    if (w.roster g).length = 1 ∧ purseLimit < w.wallet p + w.purse g then .error .invalidParams
    else
      match w.leave p false with
      | some w' =>
        let last := (w.roster g).length = 1
        let storedLots := if last then (w.store g).map (fun _ => "item-transferred") else []
        .ok ⟨w', ["commitment-withdrawn", "group-left"] ++ storedLots
          ++ (if last then ["group-dissolved"] else [])⟩
      | none => .error .invalidParams

/-- One act of `p`. `Except` carries the failure class. -/
def World.stepAct (w : World) (p : Nat) : Act → Except Failure ActOut
  | .givePurse amount => w.actGivePurse p amount
  | .payFromPurse to amount => w.actPayFromPurse p to amount
  | .equip item => w.actEquip p item
  | .groupStow items => w.actGroupStow p items
  | .groupTake items => w.actGroupTake p items
  | .leaveGroup => w.actLeave p

/-- What one act did, for the receipt list of the turn. -/
inductive ActResult where
  | done
  | failed (f : Failure)
  deriving DecidableEq

structure TurnOut where
  world : World
  /-- Each act's failure by position, none for the acts that were applied. -/
  failures : List (Nat × Failure)
  /-- The chronicle receipts, in order. -/
  events : List String
  /-- `none` when the wait started; the failure otherwise. -/
  action : Option Failure

/-- The wait that ends a turn: refused when a minute count is outside the verb's
bounds, otherwise an episode starts. -/
def World.startWait (w : World) (p minutes : Nat) : Except Failure World :=
  if minutes = 0 then .error .invalidParams
  else if min minutes w.rules.episodeCap < w.rules.waitMin
      ∨ w.rules.waitMax < min minutes w.rules.episodeCap then .error .invalidParams
  else
    match w.beginEpisode p (min minutes w.rules.episodeCap) with
    | some w' => .ok w'
    | none => .error .invalidParams

/-- Run the acts in order, each committing or failing alone. -/
def World.runActs (w : World) (p : Nat) : List Act → Nat → List (Nat × Failure) → List String →
    World × List (Nat × Failure) × List String
  | [], _, fs, evs => (w, fs.reverse, evs)
  | a :: as, i, fs, evs =>
    match w.stepAct p a with
    | .ok o => o.world.runActs p as (i + 1) fs (evs ++ o.events)
    | .error f => w.runActs p as (i + 1) ((i, f) :: fs) evs

/-- A whole turn. A dead or busy actor, or a turn of too many acts, is refused as a
whole before any act runs and nothing changes. -/
def World.applyTurn (w : World) (t : Turn) : TurnOut :=
  if ¬ (t.actor < w.nPlayers ∧ w.alive t.actor = true) then
    ⟨w, [], [], some .invalidParams⟩
  else if w.rules.maxActs < t.acts.length ∨ w.episode t.actor ≠ none then
    ⟨w, [], [], some .invalidParams⟩
  else
    let (w1, fs, evs) := w.runActs t.actor t.acts 0 [] []
    match w1.startWait t.actor t.wait with
    | .ok w2 => ⟨w2, fs, evs, none⟩
    | .error f => ⟨w1, fs, evs, some f⟩


theorem moveAll_valid (items : List Nat) : ∀ (w w' : World) (dst : ItemOwner) (b : Nat),
    Valid w → w.moveAll items dst b = some w' → Valid w' := by
  induction items with
  | nil => intro w w' dst b hv h; simp [World.moveAll, List.foldlM] at h; subst h; exact hv
  | cons i is ih =>
    intro w w' dst b hv h
    unfold World.moveAll at h
    simp only [List.foldlM] at h
    cases hs : w.moveItem i dst b with
    | none => rw [hs] at h; simp at h
    | some w1 =>
      rw [hs] at h
      exact ih w1 w' dst b (moveItem_valid w w1 i dst b hv hs) h

theorem actGivePurse_valid (w : World) (p amount : Nat) (o : ActOut) (hv : Valid w)
    (h : w.actGivePurse p amount = .ok o) : Valid o.world := by
  unfold World.actGivePurse at h
  split at h
  · simp at h
  · rename_i g _
    split at h
    · simp at h
    · split at h
      · simp at h
      · split at h
        · simp at h
        · cases ht : w.transfer (.wallet p) (.purse g) amount with
          | none => rw [ht] at h; simp at h
          | some w' =>
            rw [ht] at h; simp at h; subst h
            exact transfer_valid w w' _ _ _ hv ht

theorem actPayFromPurse_valid (w : World) (p to amount : Nat) (o : ActOut) (hv : Valid w)
    (h : w.actPayFromPurse p to amount = .ok o) : Valid o.world := by
  unfold World.actPayFromPurse at h
  split at h
  · simp at h
  · rename_i g _
    split at h
    · simp at h
    · split at h
      · simp at h
      · split at h
        · simp at h
        · split at h
          · simp at h
          · cases ht : w.transfer (.purse g) (.wallet to) amount with
            | none => rw [ht] at h; simp at h
            | some w' =>
              rw [ht] at h; simp at h; subst h
              exact transfer_valid w w' _ _ _ hv ht

theorem actEquip_valid (w : World) (p item : Nat) (o : ActOut) (hv : Valid w)
    (h : w.actEquip p item = .ok o) : Valid o.world := by
  unfold World.actEquip at h
  split at h
  · split at h
    · cases ht : w.equipWeapon p item with
      | none => rw [ht] at h; simp at h
      | some w' =>
        rw [ht] at h; simp at h; subst h
        exact equipWeapon_valid w w' p item hv ht
    · split at h
      · rename_i s _
        cases ht : w.equipArmor p s item with
        | none => rw [ht] at h; simp at h
        | some w' =>
          rw [ht] at h; simp at h; subst h
          exact equipArmor_valid w w' p s item hv ht
      · simp at h
  · simp at h

theorem actGroupStow_valid (w : World) (p : Nat) (items : List Nat) (o : ActOut) (hv : Valid w)
    (h : w.actGroupStow p items = .ok o) : Valid o.world := by
  unfold World.actGroupStow at h
  split at h
  · simp at h
  · rename_i g _
    split at h
    · simp at h
    · split at h
      · simp at h
      · split at h
        · simp at h
        · rename_i sorted _
          split at h
          · simp at h
          · split at h
            · simp at h
            · cases ht : w.moveAll sorted (.group g) p with
              | none => rw [ht] at h; simp at h
              | some w' =>
                rw [ht] at h; simp at h; subst h
                exact moveAll_valid sorted w w' _ _ hv ht

theorem actGroupTake_valid (w : World) (p : Nat) (items : List Nat) (o : ActOut) (hv : Valid w)
    (h : w.actGroupTake p items = .ok o) : Valid o.world := by
  unfold World.actGroupTake at h
  split at h
  · simp at h
  · rename_i g _
    split at h
    · simp at h
    · split at h
      · simp at h
      · split at h
        · simp at h
        · rename_i sorted _
          split at h
          · simp at h
          · split at h
            · simp at h
            · cases ht : w.moveAll sorted (.player p) p with
              | none => rw [ht] at h; simp at h
              | some w' =>
                rw [ht] at h; simp at h; subst h
                exact moveAll_valid sorted w w' _ _ hv ht

theorem actLeave_valid (w : World) (p : Nat) (o : ActOut) (hv : Valid w)
    (h : w.actLeave p = .ok o) : Valid o.world := by
  unfold World.actLeave at h
  split at h
  · simp at h
  · rename_i g _
    split at h
    · simp at h
    · cases ht : w.leave p false with
      | none => rw [ht] at h; simp at h
      | some w' =>
        rw [ht] at h; simp at h; subst h
        exact leave_valid w w' p false hv ht

/-- Every act the model states preserves every named invariant. -/
theorem stepAct_valid (w : World) (p : Nat) (a : Act) (o : ActOut) (hv : Valid w)
    (h : w.stepAct p a = .ok o) : Valid o.world := by
  cases a with
  | givePurse amount => exact actGivePurse_valid w p amount o hv h
  | payFromPurse to amount => exact actPayFromPurse_valid w p to amount o hv h
  | equip item => exact actEquip_valid w p item o hv h
  | groupStow items => exact actGroupStow_valid w p items o hv h
  | groupTake items => exact actGroupTake_valid w p items o hv h
  | leaveGroup => exact actLeave_valid w p o hv h

theorem runActs_valid (as : List Act) : ∀ (w : World) (p i : Nat) (fs : List (Nat × Failure))
    (evs : List String), Valid w → Valid (w.runActs p as i fs evs).1 := by
  induction as with
  | nil => intro w p i fs evs hv; exact hv
  | cons a as ih =>
    intro w p i fs evs hv
    unfold World.runActs
    cases hs : w.stepAct p a with
    | ok o => exact ih o.world p (i + 1) fs (evs ++ o.events) (stepAct_valid w p a o hv hs)
    | error f => exact ih w p (i + 1) ((i, f) :: fs) evs hv

theorem startWait_valid (w w' : World) (p m : Nat) (hv : Valid w) (h : w.startWait p m = .ok w') :
    Valid w' := by
  unfold World.startWait at h
  split at h
  · simp at h
  · split at h
    · simp at h
    · cases ht : w.beginEpisode p (min m w.rules.episodeCap) with
      | none => rw [ht] at h; simp at h
      | some w1 =>
        rw [ht] at h; simp at h; subst h
        exact beginEpisode_valid w w1 p _ hv ht

/-- A whole turn leaves a valid world, though it is not atomic: whichever acts
committed before one failed stay committed. -/
theorem applyTurn_valid (w : World) (t : Turn) (hv : Valid w) : Valid (w.applyTurn t).world := by
  unfold World.applyTurn
  split
  · exact hv
  · split
    · exact hv
    · rename_i h1 h2
      have h3 := runActs_valid t.acts w t.actor 0 [] [] hv
      generalize hr : w.runActs t.actor t.acts 0 [] [] = r at h3 ⊢
      obtain ⟨w1, fs, evs⟩ := r
      simp only
      cases hw : w1.startWait t.actor t.wait with
      | error f => simp only [hw]; exact h3
      | ok w2 => simp only [hw]; exact startWait_valid w1 w2 t.actor t.wait h3 hw

end Aincrad.World
