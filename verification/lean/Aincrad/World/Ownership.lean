import Aincrad.World.State

/-!
Item identity and owner uniqueness (WLD-02).

An item has one owner field and is listed by the container that owner names, and by
no other container. Equipment is a player field that may name only an item the player
owns. The effects at the end move an item as one primitive: it leaves its old
container and enters the new one together, or nothing changes.
-/

namespace Aincrad.World

/-- No player lists the item. -/
def NoCarry (w : World) (i : Nat) : Prop := ∀ q, q < w.nPlayers → i ∉ w.carried q
/-- No band store holds the item. -/
def NoStore (w : World) (i : Nat) : Prop :=
  ∀ g, g < w.nGroups → ∀ l ∈ w.store g, l.item ≠ i
/-- No dwelling furnishes the item. -/
def NoFurnish (w : World) (i : Nat) : Prop := ∀ d, d < w.nDwellings → i ∉ w.furnished d
/-- The item is in no container at all. -/
def Nowhere (w : World) (i : Nat) : Prop := NoCarry w i ∧ NoStore w i ∧ NoFurnish w i

/-- The container structure the owner field must agree with, for one item. -/
def ItemAt (w : World) (i : Nat) : ItemOwner → Prop
  | .player p =>
    p < w.nPlayers ∧ i ∈ w.carried p ∧ (∀ q, q < w.nPlayers → i ∈ w.carried q → q = p)
      ∧ NoStore w i ∧ NoFurnish w i
  | .group g =>
    g < w.nGroups ∧ (∃ l ∈ w.store g, l.item = i)
      ∧ (∀ h, h < w.nGroups → ∀ l ∈ w.store h, l.item = i → h = g)
      ∧ NoCarry w i ∧ NoFurnish w i
  | .dwelling d =>
    d < w.nDwellings ∧ i ∈ w.furnished d
      ∧ (∀ e, e < w.nDwellings → i ∈ w.furnished e → e = d)
      ∧ NoCarry w i ∧ NoStore w i
  | .location l => l < w.nLocations ∧ Nowhere w i
  | .destroyed => Nowhere w i

/-- Per-container well-formedness: carried lists strictly ascending and within the
carrying limit, store and furnishing lists duplicate-free, every listed item exists. -/
def ContainersOk (w : World) : Prop :=
  (∀ p, p < w.nPlayers →
      (w.carried p).Pairwise (· < ·) ∧ (w.carried p).length ≤ w.rules.maxCarried
        ∧ ∀ i ∈ w.carried p, i < w.nItems)
  ∧ (∀ g, g < w.nGroups →
      ((w.store g).map Lot.item).Nodup ∧ (w.store g).length ≤ w.rules.maxStore
        ∧ ∀ l ∈ w.store g, l.item < w.nItems)
  ∧ (∀ d, d < w.nDwellings → (w.furnished d).Nodup ∧ ∀ i ∈ w.furnished d, i < w.nItems)

/-- Every unique item has exactly its permitted location. -/
def ItemsOk (w : World) : Prop :=
  ContainersOk w ∧ ∀ i, i < w.nItems → ItemAt w i (w.owner i)

/-- Equipment names only what the wearer owns, and slots hold what fits them. -/
def EquipOk (w : World) : Prop :=
  ∀ p, p < w.nPlayers →
    (∀ i, w.weapon p = some i →
        w.owner i = .player p ∧ w.rules.isWeapon (w.kind i) = true ∧ i < w.nItems)
    ∧ (∀ s, s < w.rules.slots → ∀ i, w.armor p s = some i →
        w.owner i = .player p ∧ w.rules.armorSlot (w.kind i) = some s ∧ i < w.nItems)

/-- The same item is never a second location: if the owner field says player, the
only list holding it is that player's. -/
theorem location_unique (w : World) (h : ItemsOk w) (i : Nat) (hi : i < w.nItems)
    (p q : Nat) (hp : i ∈ w.carried p) (hq : i ∈ w.carried q)
    (hpn : p < w.nPlayers) (hqn : q < w.nPlayers) : p = q := by
  have hat := h.2 i hi
  cases ho : w.owner i with
  | player r =>
    rw [ho] at hat
    have h1 := hat.2.2.1 p hpn hp
    have h2 := hat.2.2.1 q hqn hq
    omega
  | group g =>
    rw [ho] at hat
    exact absurd hp (hat.2.2.2.1 p hpn)
  | dwelling d =>
    rw [ho] at hat
    exact absurd hp (hat.2.2.2.1 p hpn)
  | location l =>
    rw [ho] at hat
    exact absurd hp (hat.2.1 p hpn)
  | destroyed =>
    rw [ho] at hat
    exact absurd hp (hat.1 p hpn)

/-- A carried or equipped item is owned by that player. -/
theorem carried_owner (w : World) (h : ItemsOk w) (p i : Nat) (hp : p < w.nPlayers)
    (hi : i ∈ w.carried p) : w.owner i = .player p := by
  have hlt : i < w.nItems := (h.1.1 p hp).2.2 i hi
  have hat := h.2 i hlt
  cases ho : w.owner i with
  | player r =>
    rw [ho] at hat
    have := hat.2.2.1 p hp hi
    rw [this]
  | group g => rw [ho] at hat; exact absurd hi (hat.2.2.2.1 p hp)
  | dwelling d => rw [ho] at hat; exact absurd hi (hat.2.2.2.1 p hp)
  | location l => rw [ho] at hat; exact absurd hi (hat.2.1 p hp)
  | destroyed => rw [ho] at hat; exact absurd hi (hat.1 p hp)


/-! ### Moving an item -/

theorem mem_insertAsc (a x : Nat) : ∀ l : List Nat, x ∈ insertAsc a l ↔ x = a ∨ x ∈ l := by
  intro l
  induction l with
  | nil => simp [insertAsc]
  | cons y ys ih =>
    by_cases h1 : a < y
    · simp [insertAsc, h1]
    · by_cases h2 : a = y
      · subst h2; simp [insertAsc]
      · simp only [insertAsc, h1, h2, ite_false, List.mem_cons, ih]
        grind

theorem pairwise_insertAsc (a : Nat) : ∀ l : List Nat,
    l.Pairwise (· < ·) → (insertAsc a l).Pairwise (· < ·) := by
  intro l
  induction l with
  | nil => intro _; simp [insertAsc]
  | cons y ys ih =>
    intro h
    have hh := List.pairwise_cons.mp h
    by_cases h1 : a < y
    · have : insertAsc a (y :: ys) = a :: y :: ys := by simp [insertAsc, h1]
      rw [this, List.pairwise_cons]
      refine ⟨?_, h⟩
      intro z hz
      rw [List.mem_cons] at hz
      rcases hz with hz | hz
      · omega
      · have := hh.1 z hz; omega
    · by_cases h2 : a = y
      · have : insertAsc a (y :: ys) = y :: ys := by simp [insertAsc, h1, h2]
        rw [this]; exact h
      · have : insertAsc a (y :: ys) = y :: insertAsc a ys := by simp [insertAsc, h1, h2]
        rw [this, List.pairwise_cons]
        refine ⟨?_, ih hh.2⟩
        intro z hz
        rw [mem_insertAsc] at hz
        rcases hz with hz | hz
        · omega
        · exact hh.1 z hz

theorem length_insertAsc (a : Nat) : ∀ l : List Nat, a ∉ l → (insertAsc a l).length = l.length + 1 := by
  intro l
  induction l with
  | nil => intro _; simp [insertAsc]
  | cons y ys ih =>
    intro h
    have h' : a ≠ y ∧ a ∉ ys := by simpa [not_or] using h
    by_cases h1 : a < y
    · simp [insertAsc, h1]
    · have : insertAsc a (y :: ys) = y :: insertAsc a ys := by simp [insertAsc, h1, h'.1]
      rw [this]; simp [ih h'.2]

/-- Take an item out of the container its owner field names, and out of the owner's
equipment. -/
def World.detach (w : World) (i : Nat) : World :=
  match w.owner i with
  | .player q =>
    { w with
      carried := upd w.carried q ((w.carried q).filter (· ≠ i))
      weapon := upd w.weapon q (if w.weapon q = some i then none else w.weapon q)
      armor := upd w.armor q (fun s => if w.armor q s = some i then none else w.armor q s) }
  | .group h => { w with store := upd w.store h ((w.store h).filter (fun l => l.item ≠ i)) }
  | .dwelling d => { w with furnished := upd w.furnished d ((w.furnished d).filter (· ≠ i)) }
  | .location _ => w
  | .destroyed => w

/-- Put an item into the container of its new owner and set the owner field. `by_` is
who is recorded as having stored it when the new owner is a band. -/
def World.attach (w : World) (i : Nat) (dst : ItemOwner) (by_ : Nat) : World :=
  let w' : World :=
    match dst with
    | .player p => { w with carried := upd w.carried p (insertAsc i (w.carried p)) }
    | .group g => { w with store := upd w.store g (w.store g ++ [⟨by_, i⟩]) }
    | .dwelling d => { w with furnished := upd w.furnished d (w.furnished d ++ [i]) }
    | .location _ => w
    | .destroyed => w
  { w' with owner := upd w.owner i dst }

/-- The destination exists and has room. Checked against the world after the item has
left its old container. -/
def World.hasRoom (w : World) : ItemOwner → Prop
  | .player p => p < w.nPlayers ∧ (w.carried p).length < w.rules.maxCarried
  | .group g => g < w.nGroups ∧ (w.store g).length < w.rules.maxStore ∧ w.dissolved g = false
  | .dwelling d => d < w.nDwellings
  | .location l => l < w.nLocations
  | .destroyed => True

instance (w : World) (o : ItemOwner) : Decidable (w.hasRoom o) := by
  cases o <;> simp only [World.hasRoom] <;> infer_instance

/-- The one primitive that moves an item: it is atomic, a refusal changes nothing, and
a destroyed item never moves again. -/
def World.moveItem (w : World) (i : Nat) (dst : ItemOwner) (by_ : Nat) : Option World :=
  if i < w.nItems ∧ w.owner i ≠ .destroyed ∧ (w.detach i).hasRoom dst then
    some ((w.detach i).attach i dst by_)
  else none

/-- Containers, counts and the other items' owners are untouched by `detach`/`attach`
except for the one item and its lists. -/
theorem detach_counts (w : World) (i : Nat) :
    (w.detach i).nPlayers = w.nPlayers ∧ (w.detach i).nGroups = w.nGroups
    ∧ (w.detach i).nDwellings = w.nDwellings ∧ (w.detach i).nLocations = w.nLocations
    ∧ (w.detach i).nItems = w.nItems ∧ (w.detach i).owner = w.owner
    ∧ (w.detach i).rules = w.rules := by
  unfold World.detach; cases w.owner i <;> simp

theorem attach_counts (w : World) (i : Nat) (dst : ItemOwner) (b : Nat) :
    (w.attach i dst b).nPlayers = w.nPlayers ∧ (w.attach i dst b).nGroups = w.nGroups
    ∧ (w.attach i dst b).nDwellings = w.nDwellings ∧ (w.attach i dst b).nLocations = w.nLocations
    ∧ (w.attach i dst b).nItems = w.nItems ∧ (w.attach i dst b).rules = w.rules := by
  unfold World.attach; cases dst <;> simp


/-- What two worlds must share for one item to be located the same way in both: the
population counts, and the lists' answers about that item. -/
structure SameFor (w1 w2 : World) (j : Nat) : Prop where
  nP : w2.nPlayers = w1.nPlayers
  nG : w2.nGroups = w1.nGroups
  nD : w2.nDwellings = w1.nDwellings
  nL : w2.nLocations = w1.nLocations
  carry : ∀ q, q < w1.nPlayers → (j ∈ w2.carried q ↔ j ∈ w1.carried q)
  stored : ∀ g, g < w1.nGroups → ((∃ l ∈ w2.store g, l.item = j) ↔ (∃ l ∈ w1.store g, l.item = j))
  furn : ∀ d, d < w1.nDwellings → (j ∈ w2.furnished d ↔ j ∈ w1.furnished d)

theorem itemAt_congr (w1 w2 : World) (j : Nat) (h : SameFor w1 w2 j) (o : ItemOwner) :
    ItemAt w1 j o ↔ ItemAt w2 j o := by
  obtain ⟨nP, nG, nD, nL, hc, hs, hf⟩ := h
  cases o <;> simp only [ItemAt, Nowhere, NoCarry, NoStore, NoFurnish, nP, nG, nD, nL] <;> grind


theorem detach_player (w : World) (i q : Nat) (h : w.owner i = .player q) :
    w.detach i =
      { w with
        carried := upd w.carried q ((w.carried q).filter (· ≠ i))
        weapon := upd w.weapon q (if w.weapon q = some i then none else w.weapon q)
        armor := upd w.armor q (fun s => if w.armor q s = some i then none else w.armor q s) } := by
  unfold World.detach; rw [h]

theorem detach_group (w : World) (i g : Nat) (h : w.owner i = .group g) :
    w.detach i = { w with store := upd w.store g ((w.store g).filter (fun l => l.item ≠ i)) } := by
  unfold World.detach; rw [h]

theorem detach_dwelling (w : World) (i d : Nat) (h : w.owner i = .dwelling d) :
    w.detach i = { w with furnished := upd w.furnished d ((w.furnished d).filter (· ≠ i)) } := by
  unfold World.detach; rw [h]

theorem detach_location (w : World) (i l : Nat) (h : w.owner i = .location l) : w.detach i = w := by
  unfold World.detach; rw [h]

theorem detach_destroyed (w : World) (i : Nat) (h : w.owner i = .destroyed) : w.detach i = w := by
  unfold World.detach; rw [h]

theorem detach_containers (w : World) (i : Nat) (h : ContainersOk w) :
    ContainersOk (w.detach i) := by
  obtain ⟨hc, hs, hf⟩ := h
  cases ho : w.owner i with
  | player q =>
    rw [detach_player w i q ho]
    simp only [ContainersOk]
    refine ⟨?_, ?_, ?_⟩
    · intro p hp
      by_cases hq : p = q
      · subst hq
        simp only [upd_same]
        obtain ⟨a, b, c⟩ := hc p hp
        refine ⟨a.filter _, ?_, ?_⟩
        · exact Nat.le_trans (List.length_filter_le _ _) b
        · intro k hk; exact c k (List.mem_filter.mp hk).1
      · rw [upd_other _ _ _ _ hq]; exact hc p hp
    · exact hs
    · exact hf
  | group g =>
    rw [detach_group w i g ho]
    simp only [ContainersOk]
    refine ⟨hc, ?_, hf⟩
    intro h' hh
    by_cases hq : h' = g
    · subst hq
      simp only [upd_same]
      obtain ⟨a, b, c⟩ := hs h' hh
      refine ⟨?_, Nat.le_trans (List.length_filter_le _ _) b, ?_⟩
      · exact (List.Nodup.sublist ((List.filter_sublist).map _) a)
      · intro l hl; exact c l (List.mem_filter.mp hl).1
    · rw [upd_other _ _ _ _ hq]; exact hs h' hh
  | dwelling d =>
    rw [detach_dwelling w i d ho]
    simp only [ContainersOk]
    refine ⟨hc, hs, ?_⟩
    intro e he
    by_cases hq : e = d
    · subst hq
      simp only [upd_same]
      obtain ⟨a, c⟩ := hf e he
      exact ⟨List.Nodup.sublist List.filter_sublist a, fun k hk => c k (List.mem_filter.mp hk).1⟩
    · rw [upd_other _ _ _ _ hq]; exact hf e he
  | location l => rw [detach_location w i l ho]; exact ⟨hc, hs, hf⟩
  | destroyed => rw [detach_destroyed w i ho]; exact ⟨hc, hs, hf⟩


theorem detach_same (w : World) (i j : Nat) (hj : j ≠ i) : SameFor w (w.detach i) j := by
  cases ho : w.owner i with
  | player q =>
    rw [detach_player w i q ho]
    refine ⟨rfl, rfl, rfl, rfl, ?_, ?_, ?_⟩
    · intro p hp
      by_cases hq : p = q
      · subst hq; simp [upd_same]; grind
      · simp [upd_other _ _ _ _ hq]
    · intro g hg; exact Iff.rfl
    · intro d hd; exact Iff.rfl
  | group g =>
    rw [detach_group w i g ho]
    refine ⟨rfl, rfl, rfl, rfl, ?_, ?_, ?_⟩
    · intro p hp; exact Iff.rfl
    · intro h' hh
      by_cases hq : h' = g
      · subst hq; simp [upd_same]; grind
      · simp [upd_other _ _ _ _ hq]
    · intro d hd; exact Iff.rfl
  | dwelling d =>
    rw [detach_dwelling w i d ho]
    refine ⟨rfl, rfl, rfl, rfl, ?_, ?_, ?_⟩
    · intro p hp; exact Iff.rfl
    · intro g hg; exact Iff.rfl
    · intro e he
      by_cases hq : e = d
      · subst hq; simp [upd_same]; grind
      · simp [upd_other _ _ _ _ hq]
  | location l =>
    rw [detach_location w i l ho]; exact ⟨rfl, rfl, rfl, rfl, fun _ _ => Iff.rfl, fun _ _ => Iff.rfl, fun _ _ => Iff.rfl⟩
  | destroyed =>
    rw [detach_destroyed w i ho]; exact ⟨rfl, rfl, rfl, rfl, fun _ _ => Iff.rfl, fun _ _ => Iff.rfl, fun _ _ => Iff.rfl⟩

theorem detach_nowhere (w : World) (i : Nat) (hv : ItemsOk w) (hi : i < w.nItems) :
    Nowhere (w.detach i) i := by
  have hat := hv.2 i hi
  cases ho : w.owner i with
  | player q =>
    rw [ho] at hat
    rw [detach_player w i q ho]
    obtain ⟨hq, hmem, huniq, hns, hnf⟩ := hat
    refine ⟨?_, hns, hnf⟩
    intro p hp
    by_cases hpq : p = q
    · subst hpq; simp [upd_same]
    · simp only [upd_other _ _ _ _ hpq]
      intro hmem'
      exact hpq (huniq p hp hmem')
  | group g =>
    rw [ho] at hat
    rw [detach_group w i g ho]
    obtain ⟨hg, ⟨l0, hl0, hl0i⟩, huniq, hnc, hnf⟩ := hat
    refine ⟨hnc, ?_, hnf⟩
    intro h' hh l hl hli
    by_cases hq : h' = g
    · subst hq
      simp only [upd_same, List.mem_filter] at hl
      have := hl.2
      simp [hli] at this
    · simp only [upd_other _ _ _ _ hq] at hl
      exact hq (huniq h' hh l hl hli)
  | dwelling d =>
    rw [ho] at hat
    rw [detach_dwelling w i d ho]
    obtain ⟨hd, hmem, huniq, hnc, hns⟩ := hat
    refine ⟨hnc, hns, ?_⟩
    intro e he hmem'
    by_cases hq : e = d
    · subst hq
      simp only [upd_same, List.mem_filter] at hmem'
      simp at hmem'
    · simp only [upd_other _ _ _ _ hq] at hmem'
      exact hq (huniq e he hmem')
  | location l => rw [ho] at hat; rw [detach_location w i l ho]; exact hat.2
  | destroyed => rw [ho] at hat; rw [detach_destroyed w i ho]; exact hat


theorem attach_player (w : World) (i p b : Nat) :
    w.attach i (.player p) b =
      { w with carried := upd w.carried p (insertAsc i (w.carried p))
               owner := upd w.owner i (.player p) } := rfl

theorem attach_group (w : World) (i g b : Nat) :
    w.attach i (.group g) b =
      { w with store := upd w.store g (w.store g ++ [⟨b, i⟩])
               owner := upd w.owner i (.group g) } := rfl

theorem attach_dwelling (w : World) (i d b : Nat) :
    w.attach i (.dwelling d) b =
      { w with furnished := upd w.furnished d (w.furnished d ++ [i])
               owner := upd w.owner i (.dwelling d) } := rfl

theorem attach_location (w : World) (i l b : Nat) :
    w.attach i (.location l) b = { w with owner := upd w.owner i (.location l) } := rfl

theorem attach_destroyed (w : World) (i b : Nat) :
    w.attach i .destroyed b = { w with owner := upd w.owner i .destroyed } := rfl

theorem attach_same (w : World) (i j : Nat) (hj : j ≠ i) (dst : ItemOwner) (b : Nat) :
    SameFor w (w.attach i dst b) j := by
  cases dst with
  | player p =>
    rw [attach_player]
    refine ⟨rfl, rfl, rfl, rfl, ?_, fun _ _ => Iff.rfl, fun _ _ => Iff.rfl⟩
    intro q hq
    by_cases h : q = p
    · subst h; simp [upd_same, mem_insertAsc, hj]
    · simp [upd_other _ _ _ _ h]
  | group g =>
    rw [attach_group]
    refine ⟨rfl, rfl, rfl, rfl, fun _ _ => Iff.rfl, ?_, fun _ _ => Iff.rfl⟩
    intro h' hh
    by_cases h : h' = g
    · subst h; simp [upd_same]; grind
    · simp [upd_other _ _ _ _ h]
  | dwelling d =>
    rw [attach_dwelling]
    refine ⟨rfl, rfl, rfl, rfl, fun _ _ => Iff.rfl, fun _ _ => Iff.rfl, ?_⟩
    intro e he
    by_cases h : e = d
    · subst h; simp [upd_same]; grind
    · simp [upd_other _ _ _ _ h]
  | location l =>
    rw [attach_location]; exact ⟨rfl, rfl, rfl, rfl, fun _ _ => Iff.rfl, fun _ _ => Iff.rfl, fun _ _ => Iff.rfl⟩
  | destroyed =>
    rw [attach_destroyed]; exact ⟨rfl, rfl, rfl, rfl, fun _ _ => Iff.rfl, fun _ _ => Iff.rfl, fun _ _ => Iff.rfl⟩

theorem attach_containers (w : World) (i : Nat) (dst : ItemOwner) (b : Nat)
    (h : ContainersOk w) (hi : i < w.nItems) (hn : Nowhere w i) (hr : w.hasRoom dst) :
    ContainersOk (w.attach i dst b) := by
  obtain ⟨hc, hs, hf⟩ := h
  cases dst with
  | player p =>
    rw [attach_player]
    simp only [World.hasRoom] at hr
    simp only [ContainersOk]
    refine ⟨?_, hs, hf⟩
    intro q hq
    by_cases h : q = p
    · subst h
      simp only [upd_same]
      obtain ⟨a, bnd, c⟩ := hc q hq
      have hnot : i ∉ w.carried q := hn.1 q hq
      refine ⟨pairwise_insertAsc i _ a, ?_, ?_⟩
      · rw [length_insertAsc i _ hnot]; omega
      · intro k hk
        rcases (mem_insertAsc i k _).mp hk with h1 | h1
        · omega
        · exact c k h1
    · simp only [upd_other _ _ _ _ h]; exact hc q hq
  | group g =>
    rw [attach_group]
    simp only [World.hasRoom] at hr
    simp only [ContainersOk]
    refine ⟨hc, ?_, hf⟩
    intro h' hh
    by_cases h : h' = g
    · subst h
      simp only [upd_same]
      obtain ⟨a, bnd, c⟩ := hs h' hh
      refine ⟨?_, ?_, ?_⟩
      · rw [List.map_append, List.nodup_append]
        refine ⟨a, by simp, ?_⟩
        intro x hx y hy
        simp at hy
        subst hy
        obtain ⟨l, hl, rfl⟩ := List.mem_map.mp hx
        exact fun heq => hn.2.1 h' hh l hl heq
      · simp; omega
      · intro l hl
        rcases List.mem_append.mp hl with h1 | h1
        · exact c l h1
        · simp at h1; subst h1; exact hi
    · simp only [upd_other _ _ _ _ h]; exact hs h' hh
  | dwelling d =>
    rw [attach_dwelling]
    simp only [World.hasRoom] at hr
    simp only [ContainersOk]
    refine ⟨hc, hs, ?_⟩
    intro e he
    by_cases h : e = d
    · subst h
      simp only [upd_same]
      obtain ⟨a, c⟩ := hf e he
      refine ⟨?_, ?_⟩
      · rw [List.nodup_append]
        refine ⟨a, by simp, ?_⟩
        intro x hx y hy
        simp at hy
        subst hy
        exact fun heq => hn.2.2 e he (heq ▸ hx)
      · intro k hk
        rcases List.mem_append.mp hk with h1 | h1
        · exact c k h1
        · simp at h1; subst h1; exact hi
    · simp only [upd_other _ _ _ _ h]; exact hf e he
  | location l => rw [attach_location]; exact ⟨hc, hs, hf⟩
  | destroyed => rw [attach_destroyed]; exact ⟨hc, hs, hf⟩

theorem attach_here (w : World) (i : Nat) (dst : ItemOwner) (b : Nat)
    (hn : Nowhere w i) (hr : w.hasRoom dst) :
    ItemAt (w.attach i dst b) i dst := by
  obtain ⟨hnc, hns, hnf⟩ := hn
  cases dst with
  | player p =>
    rw [attach_player]
    simp only [World.hasRoom] at hr
    simp only [ItemAt]
    refine ⟨hr.1, ?_, ?_, ?_, ?_⟩
    · simp [upd_same, mem_insertAsc]
    · intro q hq hmem
      by_cases h : q = p
      · exact h
      · simp only [upd_other _ _ _ _ h] at hmem; exact absurd hmem (hnc q hq)
    · exact hns
    · exact hnf
  | group g =>
    rw [attach_group]
    simp only [World.hasRoom] at hr
    simp only [ItemAt]
    refine ⟨hr.1, ?_, ?_, hnc, hnf⟩
    · refine ⟨⟨b, i⟩, ?_, rfl⟩
      simp [upd_same]
    · intro h' hh l hl hli
      by_cases h : h' = g
      · exact h
      · simp only [upd_other _ _ _ _ h] at hl; exact absurd hli (hns h' hh l hl)
  | dwelling d =>
    rw [attach_dwelling]
    simp only [World.hasRoom] at hr
    simp only [ItemAt]
    refine ⟨hr, ?_, ?_, hnc, hns⟩
    · simp [upd_same]
    · intro e he hmem
      by_cases h : e = d
      · exact h
      · simp only [upd_other _ _ _ _ h] at hmem; exact absurd hmem (hnf e he)
  | location l =>
    rw [attach_location]; simp only [World.hasRoom] at hr
    exact ⟨hr, hnc, hns, hnf⟩
  | destroyed =>
    rw [attach_destroyed]; exact ⟨hnc, hns, hnf⟩


theorem attach_owner (w : World) (i : Nat) (dst : ItemOwner) (b : Nat) :
    (w.attach i dst b).owner = upd w.owner i dst := by
  cases dst <;> rfl

/-- Moving an item keeps every item exactly where its owner field says (WLD-02), for
every pair of source and destination variants. -/
theorem moveItem_itemsOk (w w' : World) (i : Nat) (dst : ItemOwner) (b : Nat)
    (hv : ItemsOk w) (h : w.moveItem i dst b = some w') : ItemsOk w' := by
  unfold World.moveItem at h
  split at h
  · rename_i hg
    obtain ⟨hi, hd, hr⟩ := hg
    injection h with h
    subst h
    have hdc := detach_containers w i hv.1
    have hnw := detach_nowhere w i hv hi
    obtain ⟨c1, c2, c3, c4, c5, c6, c7⟩ := detach_counts w i
    refine ⟨attach_containers _ i dst b hdc (by rw [c5]; exact hi) hnw hr, ?_⟩
    intro j hj
    obtain ⟨a1, a2, a3, a4, a5, a6⟩ := attach_counts (w.detach i) i dst b
    have hjn : j < w.nItems := by rw [a5, c5] at hj; exact hj
    rw [attach_owner, c6]
    by_cases hji : j = i
    · subst hji
      simp only [upd_same]
      exact attach_here _ j dst b hnw hr
    · simp only [upd_other _ _ _ _ hji]
      have h1 := hv.2 j hjn
      have h2 := (itemAt_congr w (w.detach i) j (detach_same w i j hji) (w.owner j)).mp h1
      exact (itemAt_congr _ _ j (attach_same (w.detach i) i j hji dst b) (w.owner j)).mp h2
  · simp at h


theorem attach_fields (w : World) (i : Nat) (dst : ItemOwner) (b : Nat) :
    (w.attach i dst b).weapon = w.weapon ∧ (w.attach i dst b).armor = w.armor
    ∧ (w.attach i dst b).kind = w.kind ∧ (w.attach i dst b).alive = w.alive := by
  cases dst <;> exact ⟨rfl, rfl, rfl, rfl⟩

theorem detach_fields (w : World) (i : Nat) :
    (w.detach i).kind = w.kind ∧ (w.detach i).alive = w.alive := by
  cases ho : w.owner i with
  | player q => rw [detach_player w i q ho]; exact ⟨rfl, rfl⟩
  | group g => rw [detach_group w i g ho]; exact ⟨rfl, rfl⟩
  | dwelling d => rw [detach_dwelling w i d ho]; exact ⟨rfl, rfl⟩
  | location l => rw [detach_location w i l ho]; exact ⟨rfl, rfl⟩
  | destroyed => rw [detach_destroyed w i ho]; exact ⟨rfl, rfl⟩

/-- Moving an item leaves equipment naming only what its wearer owns. -/
theorem moveItem_equipOk (w w' : World) (i : Nat) (dst : ItemOwner) (b : Nat)
    (he : EquipOk w) (h : w.moveItem i dst b = some w') : EquipOk w' := by
  unfold World.moveItem at h
  split at h
  · rename_i hg
    injection h with h
    subst h
    obtain ⟨c1, c2, c3, c4, c5, c6, c7⟩ := detach_counts w i
    obtain ⟨a1, a2, a3, a4, a5, a6⟩ := attach_counts (w.detach i) i dst b
    obtain ⟨f1, f2, f3, f4⟩ := attach_fields (w.detach i) i dst b
    obtain ⟨g1, g2⟩ := detach_fields w i
    intro p hp
    rw [a1, c1] at hp
    have hep := he p hp
    rw [attach_owner, c6, f3, g1, a6, c7]
    rw [f1, f2]
    simp only [a5, c5]
    cases ho : w.owner i with
    | player q =>
      rw [detach_player w i q ho]
      refine ⟨?_, ?_⟩
      · intro k hk
        by_cases hq : p = q
        · subst hq
          simp only [upd_same] at hk
          by_cases h1 : w.weapon p = some i
          · simp [h1] at hk
          · simp only [h1, ite_false] at hk
            have hk' := (hep.1 k hk)
            have hki : k ≠ i := fun e => h1 (e ▸ hk)
            simp only [upd_other _ _ _ _ hki]
            exact hk'
        · simp only [upd_other _ _ _ _ hq] at hk
          have hk' := hep.1 k hk
          have hki : k ≠ i := by
            intro e; subst e; rw [hk'.1] at ho; injection ho with ho; exact hq ho
          simp only [upd_other _ _ _ _ hki]
          exact hk'
      · intro s hs k hk
        by_cases hq : p = q
        · subst hq
          simp only [upd_same] at hk
          by_cases h1 : w.armor p s = some i
          · simp [h1] at hk
          · simp only [h1, ite_false] at hk
            have hk' := hep.2 s hs k hk
            have hki : k ≠ i := fun e => h1 (e ▸ hk)
            simp only [upd_other _ _ _ _ hki]
            exact hk'
        · simp only [upd_other _ _ _ _ hq] at hk
          have hk' := hep.2 s hs k hk
          have hki : k ≠ i := by
            intro e; subst e; rw [hk'.1] at ho; injection ho with ho; exact hq ho
          simp only [upd_other _ _ _ _ hki]
          exact hk'
    | group g =>
      rw [detach_group w i g ho]
      refine ⟨?_, ?_⟩
      · intro k hk
        have hk' := hep.1 k hk
        have hki : k ≠ i := by intro e; subst e; rw [hk'.1] at ho; cases ho
        simp only [upd_other _ _ _ _ hki]; exact hk'
      · intro s hs k hk
        have hk' := hep.2 s hs k hk
        have hki : k ≠ i := by intro e; subst e; rw [hk'.1] at ho; cases ho
        simp only [upd_other _ _ _ _ hki]; exact hk'
    | dwelling d =>
      rw [detach_dwelling w i d ho]
      refine ⟨?_, ?_⟩
      · intro k hk
        have hk' := hep.1 k hk
        have hki : k ≠ i := by intro e; subst e; rw [hk'.1] at ho; cases ho
        simp only [upd_other _ _ _ _ hki]; exact hk'
      · intro s hs k hk
        have hk' := hep.2 s hs k hk
        have hki : k ≠ i := by intro e; subst e; rw [hk'.1] at ho; cases ho
        simp only [upd_other _ _ _ _ hki]; exact hk'
    | location l =>
      rw [detach_location w i l ho]
      refine ⟨?_, ?_⟩
      · intro k hk
        have hk' := hep.1 k hk
        have hki : k ≠ i := by intro e; subst e; rw [hk'.1] at ho; cases ho
        simp only [upd_other _ _ _ _ hki]; exact hk'
      · intro s hs k hk
        have hk' := hep.2 s hs k hk
        have hki : k ≠ i := by intro e; subst e; rw [hk'.1] at ho; cases ho
        simp only [upd_other _ _ _ _ hki]; exact hk'
    | destroyed =>
      rw [detach_destroyed w i ho]
      refine ⟨?_, ?_⟩
      · intro k hk
        have hk' := hep.1 k hk
        have hki : k ≠ i := by intro e; subst e; rw [hk'.1] at ho; cases ho
        simp only [upd_other _ _ _ _ hki]; exact hk'
      · intro s hs k hk
        have hk' := hep.2 s hs k hk
        have hki : k ≠ i := by intro e; subst e; rw [hk'.1] at ho; cases ho
        simp only [upd_other _ _ _ _ hki]; exact hk'
  · simp at h

end Aincrad.World
