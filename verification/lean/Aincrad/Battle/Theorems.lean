import Aincrad.Battle.Admit

/-!
Registered statements about the anatomy, survival, injury and equipment model.

Each statement is paired with a satisfiable witness (an instance proved by evaluation)
and, in `Weakened.lean`, with a deliberately weakened model that the statement
distinguishes.
-/

namespace Aincrad.Battle

/-! ### Anatomy fixtures used by the witnesses -/

/-- A part with no capacities, tags or slots: a building block for witnesses. -/
def blank : PartDef :=
  { capacities := [], integrity := 500, parent := none, severable := true, slots := [],
    survival := none, tags := [], tissues := [], vitalShare := 0, weight := 0 }

/-- torso(0) <- neck(1) <- head(2, vital tag 1) -/
def neckBody : BodyDef :=
  { parts := [{ blank with severable := false },
              { blank with parent := some 0 },
              { blank with parent := some 1, tags := [1] }],
    woundedAt := 400, crippledAt := 800, stumpBleed := 0, stumpTreat := none }

/-- torso(0) with two heads (1, 2), both vital and both in survival group 7 -/
def twoHeads : BodyDef :=
  { parts := [{ blank with severable := false },
              { blank with parent := some 0, tags := [1], survival := some 7 },
              { blank with parent := some 0, tags := [1], survival := some 7 }],
    woundedAt := 400, crippledAt := 800, stumpBleed := 0, stumpTreat := none }

/-- parent of 0 is 1 and parent of 1 is 0 -/
def cycleBody : BodyDef :=
  { parts := [{ blank with parent := some 1 }, { blank with parent := some 0 }],
    woundedAt := 400, crippledAt := 800, stumpBleed := 0, stumpTreat := none }

/-- 0 root, 1 child of 3, 2 child of 0, 3 child of 2: the discovery order of a loss at 2
is 2, 3, 1. -/
def shuffled : BodyDef :=
  { parts := [{ blank with severable := false },
              { blank with parent := some 3 },
              { blank with parent := some 0 },
              { blank with parent := some 2 }],
    woundedAt := 400, crippledAt := 800, stumpBleed := 0, stumpTreat := none }

def referenceBody : BodyDef :=
  { parts := [{ blank with slots := [0] }],
    woundedAt := 400, crippledAt := 800, stumpBleed := 0, stumpTreat := none }

def referencePack : Pack :=
  { tags := [], slots := ["main-hand", "off-hand"], capacities := [], channels := [], grip := none,
    limb := none, vital := none, capWounded := 700, capCrippled := 200, vitalityMax := 1000,
    bloodMax := none, bulk := 1000, downed := false, natural := [], body := referenceBody,
    wounds := [], prosthetics := [],
    equipment := [{ kind := .weapon 1, natural := false, slot := 0, integrity := 100 }] }

def referenceActor (id side : Nat) (equipment : List GearInit) : ActorInit :=
  { id := id, side := side, nextInjury := 0, vitality := none, equipment := equipment,
    injuries := [] }

def referenceMount : GearInit :=
  { def_ := 0, integrity := 100, part := some 0, slot := 0 }

def misplacedMount : GearInit :=
  { def_ := 0, integrity := 100, part := some 0, slot := 1 }

def referenceActors : List ActorInit :=
  [referenceActor 0 0 [referenceMount], referenceActor 1 1 []]

def misplacedMountActors : List ActorInit :=
  [referenceActor 0 0 [misplacedMount], referenceActor 1 1 []]

def danglingTagPack : Pack :=
  { referencePack with body :=
      { referenceBody with parts := [{ blank with tags := [0], slots := [0] }] } }

def danglingCapacityPack : Pack :=
  { referencePack with body :=
      { referenceBody with parts := [{ blank with capacities := [(0, 1)], slots := [0] }] } }

def danglingSlotPack : Pack :=
  { referencePack with slots := [], body :=
      { referenceBody with parts := [{ blank with slots := [0] }] } }

/-! ### BTL-01: accepted anatomy is a parent forest -/

/-- An accepted body names only parts of itself as parents. -/
theorem wellFormed_parents_in_range (b : BodyDef) (h : b.wellFormed = true) :
    b.parentsInRange = true := by
  unfold BodyDef.wellFormed BodyDef.firstFault at h
  unfold BodyDef.parentsInRange
  simp only [Option.isNone_iff_eq_none] at h
  split at h
  · simp at h
  · rename_i hne
    cases hp : b.parts.findSome? (fun d =>
        if d.parent.any (fun p => decide (b.size ≤ p)) then some BodyDef.Fault.danglingParent
        else if d.integrity ≤ 0 then some BodyDef.Fault.nonpositiveIntegrity else none) with
    | some f => simp [hp] at h
    | none =>
      simp only [List.findSome?_eq_none_iff] at hp
      simp only [List.all_eq_true]
      intro d hd
      have := hp d hd
      simp only [Option.all_eq_true]
      intro p hpd
      by_cases hc : b.size ≤ p
      · simp [hpd, hc] at this
      · exact decide_eq_true (Nat.lt_of_not_ge hc)

/-- An accepted body is a forest: from every part the walk up the parents reaches a root
in fewer steps than the body has parts, so no part is its own ancestor. -/
theorem wellFormed_walks_reach_a_root (b : BodyDef) (h : b.wellFormed = true) (i : Nat)
    (hi : i < b.size) : (b.ancestors i).length < b.size := by
  unfold BodyDef.wellFormed BodyDef.firstFault at h
  simp only [Option.isNone_iff_eq_none] at h
  split at h
  · simp at h
  · cases hp : b.parts.findSome? (fun d =>
        if d.parent.any (fun p => decide (b.size ≤ p)) then some BodyDef.Fault.danglingParent
        else if d.integrity ≤ 0 then some BodyDef.Fault.nonpositiveIntegrity else none) with
    | some f => simp [hp] at h
    | none =>
      simp only [hp] at h
      have hac : b.acyclic = true := by
        by_cases ha : b.acyclic = true
        · exact ha
        · simp [ha] at h
      unfold BodyDef.acyclic at hac
      simp only [Bool.not_eq_true', List.any_eq_false] at hac
      have := hac i (List.mem_range.mpr hi)
      unfold BodyDef.cyclicFrom at this
      simp at this
      exact this

/-- Witness: a two-part cycle is refused as a cyclic attachment. -/
theorem cycle_is_refused : cycleBody.firstFault = some .cyclicAttachment := by decide

/-- Witness: the fixtures with parents in a forest are accepted. -/
theorem forest_is_accepted : neckBody.wellFormed = true ∧ twoHeads.wellFormed = true ∧
    shuffled.wellFormed = true := by decide

/-- Any admitted pack has passed the modeled body-local validation gate. -/
theorem admit_requires_body_fault_clear (pk : Pack) (actors : List ActorInit)
    (h : admit pk actors = none) : pk.bodyFault = none := by
  cases hf : pk.bodyFault with
  | none => rfl
  | some f => simp [admit, hf] at h

/-- Positive and negative reference witnesses use tag, capacity and slot IDs that are
checked against their corresponding tables before a fight is admitted. -/
theorem body_table_references_are_checked :
    Pack.bodyReferencesValid referencePack = true ∧
    admit referencePack referenceActors = none ∧
    admit referencePack misplacedMountActors = some .invalidMount ∧
    Pack.bodyFault danglingTagPack = some .invalidTagReference ∧
    admit danglingTagPack referenceActors = some (.body .invalidTagReference) ∧
    Pack.bodyFault danglingCapacityPack = some .invalidCapacityReference ∧
    admit danglingCapacityPack referenceActors = some (.body .invalidCapacityReference) ∧
    Pack.bodyFault danglingSlotPack = some .invalidSlotReference ∧
    admit danglingSlotPack referenceActors = some (.body .invalidSlotReference) := by decide

/-! ### BTL-02: loss propagates through the subtree -/

private theorem mem_foldl_append {α : Type} (l : List α) (f : List Nat → α → List Nat)
    (acc : List Nat) (x : Nat) (hmono : ∀ a y, x ∈ a → x ∈ f a y) :
    x ∈ acc → x ∈ l.foldl f acc := by
  induction l generalizing acc with
  | nil => simp
  | cons y ys ih => intro h; exact ih _ (hmono acc y h)

theorem mem_belowPass_of_mem (b : BodyDef) (acc : List Nat) (x : Nat) (h : x ∈ acc) :
    x ∈ b.belowPass acc := by
  unfold BodyDef.belowPass
  apply mem_foldl_append
  · intro a y hx
    by_cases hc : (!a.contains y && (b.parent y).any a.contains) = true
    · simp only [hc, if_true]; exact List.mem_append_left _ hx
    · simp only [hc]; exact hx
  · exact h

/-- A part whose parent is already in the set is in the set after one pass. -/
theorem mem_belowPass_of_parent (b : BodyDef) (acc : List Nat) (c q : Nat)
    (hp : b.parent c = some q) (hq : q ∈ acc) : c ∈ b.belowPass acc := by
  have hc : c < b.size := by
    unfold BodyDef.parent BodyDef.part? at hp
    cases hg : b.parts[c]? with
    | none => simp [hg] at hp
    | some _ => exact (List.getElem?_eq_some_iff.mp hg).1
  unfold BodyDef.belowPass
  have key : ∀ (l : List Nat) (a : List Nat), q ∈ a → c ∈ l →
      c ∈ l.foldl (fun acc c => if !acc.contains c && ((b.parent c).any acc.contains)
        then acc ++ [c] else acc) a := by
    intro l
    induction l with
    | nil => intro a _ h; simp at h
    | cons y ys ih =>
      intro a hqa hcl
      simp only [List.foldl_cons]
      have hmono : ∀ a', q ∈ a' → q ∈ (if !a'.contains y && ((b.parent y).any a'.contains)
          then a' ++ [y] else a') := by
        intro a' h
        by_cases hh : (!a'.contains y && (b.parent y).any a'.contains) = true
        · simp only [hh, if_true]; exact List.mem_append_left _ h
        · simp only [hh]; exact h
      rcases List.mem_cons.mp hcl with hy | hy
      · subst hy
        have hin : c ∈ (if !a.contains c && ((b.parent c).any a.contains) then a ++ [c] else a) := by
          by_cases hh : (!a.contains c && (b.parent c).any a.contains) = true
          · simp only [hh, if_true]; exact List.mem_append_right _ (List.mem_singleton_self c)
          · simp only [hh]
            by_cases hca : a.contains c = true
            · exact List.contains_iff_mem.mp hca
            · exfalso; apply hh
              simp only [Bool.and_eq_true, Bool.not_eq_true']
              refine ⟨by simpa using hca, ?_⟩
              simp [hp, List.contains_iff_mem, hqa]
        exact mem_foldl_append ys _ _ c (by
          intro a' y' hx
          by_cases hh : (!a'.contains y' && (b.parent y').any a'.contains) = true
          · simp only [hh, if_true]; exact List.mem_append_left _ hx
          · simp only [hh]; exact hx) hin
      · exact ih _ (hmono a hqa) hy
  exact key _ _ hq (List.mem_range.mpr hc)

theorem hangsK_self (b : BodyDef) (p k : Nat) : b.hangsK p k p = true := by
  cases k <;> simp [BodyDef.hangsK]

/-- Everything that hangs below `p` within `k` steps is in the set after `k` passes. -/
theorem mem_belowIter_of_hangsK (b : BodyDef) (p : Nat) :
    ∀ (k i : Nat), b.hangsK p k i = true → i ∈ b.belowIter k p := by
  intro k
  induction k with
  | zero =>
    intro i h
    simp only [BodyDef.hangsK, decide_eq_true_eq] at h
    subst h
    simp [BodyDef.belowIter]
  | succ k ih =>
    intro i h
    have hrange : b.belowIter (k + 1) p = b.belowPass (b.belowIter k p) := by
      simp [BodyDef.belowIter, List.range_succ, List.foldl_append]
    rw [hrange]
    simp only [BodyDef.hangsK, Bool.or_eq_true, decide_eq_true_eq, Option.any_eq_true] at h
    rcases h with h | ⟨q, hq, hk⟩
    · subst h
      exact mem_belowPass_of_mem b _ _ (ih i (hangsK_self b i k))
    · exact mem_belowPass_of_parent b _ i q hq (ih q hk)

/-- Everything that hangs from a part is in the set the engine forces gone with it. -/
theorem hangsFrom_mem_below (b : BodyDef) (p i : Nat) (h : b.hangsFrom p i = true) :
    i ∈ b.below p :=
  mem_belowIter_of_hangsK b p b.size i h

/-- Witness: the engine's discovery order of the loss at 2 in the shuffled body. -/
theorem below_shuffled_order : shuffled.below 2 = [2, 3, 1] := by decide

/-! #### The loss of a part takes its subtree with it -/

theorem part_eq_getElem (f : Fighter) (j : Nat) (hl : j < f.parts.length) :
    f.part j = f.parts[j] := by
  simp [Fighter.part, List.getD_eq_getElem?_getD, hl]

theorem cond_modPart (f : Fighter) (i j : Nat) (g : PartState → PartState) :
    (modPart f i g).cond j =
      if j = i ∧ i < f.parts.length then (g (f.part i)).cond else f.cond j := by
  unfold Fighter.cond modPart setAt
  by_cases hji : j = i
  · subst hji
    by_cases hl : j < f.parts.length
    · simp [Fighter.part, List.getD_eq_getElem?_getD, List.getElem?_set, hl]
    · simp [Fighter.part, List.getD_eq_getElem?_getD, List.getElem?_set, hl]
  · have : ¬ (i = j) := fun h => hji h.symm
    simp [Fighter.part, List.getD_eq_getElem?_getD, List.getElem?_set, hji, this]

theorem recordAnatomy_parts (pk : Pack) (f : Fighter) : (recordAnatomy pk f).1.parts = f.parts := by
  unfold recordAnatomy
  by_cases h : f.anatomy = some (summarize pk f) <;> simp [h]

theorem refresh_parts (pk : Pack) (f : Fighter) : (refresh pk f).1.parts = f.parts := by
  unfold refresh
  exact recordAnatomy_parts _ _

theorem dropGear_parts (pk : Pack) (f : Fighter) (below : List Nat) :
    (dropGear pk f below).1.parts = f.parts := by
  unfold dropGear; rfl

theorem length_modPart (f : Fighter) (i : Nat) (g : PartState → PartState) :
    (modPart f i g).parts.length = f.parts.length := by
  unfold modPart setAt; simp

/-- Every member of the set a loss forces gone is a part of the body. -/
theorem below_lt (b : BodyDef) (p : Nat) (hp : p < b.size) : ∀ x ∈ b.below p, x < b.size := by
  have pass : ∀ (acc : List Nat), (∀ x ∈ acc, x < b.size) → ∀ x ∈ b.belowPass acc, x < b.size := by
    intro acc hacc
    unfold BodyDef.belowPass
    have key : ∀ (l : List Nat) (a : List Nat), (∀ x ∈ l, x < b.size) → (∀ x ∈ a, x < b.size) →
        ∀ x ∈ l.foldl (fun acc c => if !acc.contains c && ((b.parent c).any acc.contains)
          then acc ++ [c] else acc) a, x < b.size := by
      intro l
      induction l with
      | nil => intro a _ ha x hx; exact ha x hx
      | cons y ys ih =>
        intro a hl ha
        simp only [List.foldl_cons]
        apply ih _ (fun x hx => hl x (List.mem_cons_of_mem _ hx))
        intro x hx
        by_cases hh : (!a.contains y && (b.parent y).any a.contains) = true
        · simp only [hh, if_true, List.mem_append, List.mem_singleton] at hx
          rcases hx with hx | hx
          · exact ha x hx
          · subst hx; exact hl x (List.mem_cons_self ..)
        · simp only [hh] at hx; exact ha x hx
    exact key _ _ (fun x hx => List.mem_range.mp hx) hacc
  have iter : ∀ k, ∀ x ∈ b.belowIter k p, x < b.size := by
    intro k
    induction k with
    | zero =>
      intro x hx
      simp [BodyDef.belowIter] at hx
      omega
    | succ k ih =>
      intro x hx
      have hrange : b.belowIter (k + 1) p = b.belowPass (b.belowIter k p) := by
        simp [BodyDef.belowIter, List.range_succ, List.foldl_append]
      rw [hrange] at hx
      exact pass _ ih x hx
  exact iter b.size

/-- Once gone, a part stays gone through every later step. -/
theorem goneFold_keep (d : Bool) (c : Nat) (l : List Nat) :
    ∀ (g : Fighter) (es : List Ev), g.cond c = .gone →
      ((l.foldl (goneStep d) (g, es)).1).cond c = .gone := by
  induction l with
  | nil => intro g es h; simpa using h
  | cons z zs ih =>
    intro g es h
    simp only [List.foldl_cons]
    apply ih
    rw [cond_modPart]
    by_cases hc : c = z ∧ z < g.parts.length
    · simp [hc]
    · simp [hc, h]

/-- Setting a list of parts gone leaves each of them gone, in any order and with repeats. -/
theorem goneFold_sets (d : Bool) (l : List Nat) :
    ∀ (g : Fighter) (es : List Ev), (∀ c ∈ l, c < g.parts.length) → ∀ c ∈ l,
      ((l.foldl (goneStep d) (g, es)).1).cond c = .gone := by
  induction l with
  | nil => intro g es _ c hc; simp at hc
  | cons y ys ih =>
    intro g es hl c hc
    simp only [List.foldl_cons]
    rcases List.mem_cons.mp hc with h | h
    · subst h
      apply goneFold_keep
      rw [cond_modPart]
      simp [hl c (List.mem_cons_self ..)]
    · apply ih
      · intro x hx
        rw [length_modPart]
        exact hl x (List.mem_cons_of_mem _ hx)
      · exact h

theorem belowPass_prefix (b : BodyDef) (acc : List Nat) : ∃ ex, b.belowPass acc = acc ++ ex := by
  unfold BodyDef.belowPass
  have key : ∀ (l : List Nat) (a : List Nat), ∃ ex, l.foldl (fun acc c =>
      if !acc.contains c && ((b.parent c).any acc.contains) then acc ++ [c] else acc) a = a ++ ex := by
    intro l
    induction l with
    | nil => intro a; exact ⟨[], by simp⟩
    | cons y ys ih =>
      intro a
      simp only [List.foldl_cons]
      by_cases hh : (!a.contains y && (b.parent y).any a.contains) = true
      · simp only [hh, ite_true]
        obtain ⟨ex, h⟩ := ih (a ++ [y])
        exact ⟨[y] ++ ex, by rw [h]; simp⟩
      · simp only [hh]
        exact ih a
  exact key _ _

/-- The set a loss forces gone starts with the lost part. -/
theorem below_head (b : BodyDef) (p : Nat) : ∃ rest, b.below p = p :: rest := by
  have iter : ∀ k, ∃ rest, b.belowIter k p = p :: rest := by
    intro k
    induction k with
    | zero => exact ⟨[], by simp [BodyDef.belowIter]⟩
    | succ k ih =>
      obtain ⟨rest, h⟩ := ih
      have hrange : b.belowIter (k + 1) p = b.belowPass (b.belowIter k p) := by
        simp [BodyDef.belowIter, List.range_succ, List.foldl_append]
      rw [hrange, h]
      obtain ⟨ex, hx⟩ := belowPass_prefix b (p :: rest)
      exact ⟨rest ++ ex, by rw [hx]; simp⟩
  exact iter b.size

theorem setCondition_parts (pk : Pack) (f : Fighter) (part : Nat)
    (hrank : (f.cond part).rank < Cond.gone.rank) :
    ((setCondition pk f part .gone).1).parts =
      (forceGone pk (modPart (withInjury f part) part fun p => { p with cond := .gone }) part
        (pk.body.below part)).1.parts := by
  unfold setCondition
  have : (!decide ((f.cond part).rank < Cond.gone.rank)) = false := by simp [hrank]
  simp only [this]
  simp [dropGear_parts, refresh_parts]

theorem length_withInjury (f : Fighter) (part : Nat) :
    (withInjury f part).parts.length = f.parts.length := by
  unfold withInjury
  by_cases h : (f.part part).injury.isNone = true
  · simp only [h, ite_true]; exact length_modPart _ _ _
  · simp only [h]; rfl

/-- BTL-02. Losing a part forces everything that hangs from it gone in the same pass,
whatever its own condition was. -/
theorem setCondition_gone_subtree (pk : Pack) (f : Fighter) (part : Nat)
    (hlen : f.parts.length = pk.body.size) (hpart : part < pk.body.size)
    (hlive : f.cond part ≠ .gone) (j : Nat) (hj : pk.body.hangsFrom part j = true) :
    ((setCondition pk f part .gone).1).cond j = .gone := by
  have hbelow : j ∈ pk.body.below part := hangsFrom_mem_below pk.body part j hj
  have hrank : (f.cond part).rank < Cond.gone.rank := by
    cases hc : f.cond part <;> simp_all [Cond.rank]
  have hparts := setCondition_parts pk f part hrank
  have hcond : ((setCondition pk f part .gone).1).cond j =
      ((forceGone pk (modPart (withInjury f part) part fun p => { p with cond := .gone }) part
        (pk.body.below part)).1).cond j := by
    unfold Fighter.cond Fighter.part
    rw [hparts]
  rw [hcond]
  obtain ⟨f2, hf2⟩ : ∃ f2, f2 = modPart (withInjury f part) part fun p => { p with cond := .gone } :=
    ⟨_, rfl⟩
  rw [← hf2]
  have hlen2 : f2.parts.length = pk.body.size := by
    rw [hf2, length_modPart, length_withInjury, hlen]
  have hg2 : f2.cond part = .gone := by
    have hlt : part < (withInjury f part).parts.length := by
      rw [length_withInjury, hlen]; exact hpart
    rw [hf2, cond_modPart]
    simp [hlt]
  obtain ⟨rest, hrest⟩ := below_head pk.body part
  have hfold : ∀ (c : Nat), c ∈ pk.body.below part → c ≠ part →
      ((forceGone pk f2 part (pk.body.below part)).1).cond c = .gone := by
    intro c hc hne
    unfold forceGone
    simp only
    have hcrest : c ∈ (pk.body.below part).drop 1 := by
      rw [hrest] at hc ⊢
      simp only [List.drop_succ_cons, List.drop_zero]
      rcases List.mem_cons.mp hc with h | h
      · exact absurd h hne
      · exact h
    have := goneFold_sets (f2.part part).detached ((pk.body.below part).drop 1) f2 []
      (by
        intro x hx
        rw [hlen2]
        exact below_lt pk.body part hpart x (List.mem_of_mem_drop hx)) c hcrest
    exact this
  by_cases hjp : j = part
  · subst hjp
    unfold forceGone
    simp only
    exact goneFold_keep _ j _ f2 [] hg2
  · exact hfold j hbelow hjp

/-- A pack with just the body: enough for the structural rules. -/
def bodyPack (b : BodyDef) (vital : Option Nat) : Pack :=
  { tags := [], slots := [], capacities := [], channels := [], grip := none, limb := none,
    vital := vital, capWounded := 700, capCrippled := 200, vitalityMax := 1000, bloodMax := none,
    bulk := 1000, downed := false, natural := [], body := b, wounds := [], prosthetics := [],
    equipment := [] }

/-- A fresh fighter of a body with `n` sound parts and no gear. -/
def freshFighter (n : Nat) : Fighter :=
  { id := 1, side := 1, life := .active, nextInjury := 0, parts := List.replicate n default,
    wounds := [], gear := [], vitality := 1000, blood := none, hands := 0, capacities := [],
    anatomy := none }

/-- Witness (A20): losing the nonvital neck over the vital head leaves the head gone, and
the torso below it is untouched. -/
theorem neck_loss_takes_the_head :
    let f := (setCondition (bodyPack neckBody (some 1)) (freshFighter 3) 1 .gone).1
    f.cond 2 = .gone ∧ f.cond 1 = .gone ∧ f.cond 0 = .sound := by decide

/-! ### BTL-03: survival follows the creature's declared rule -/

/-- A part with a survival group is judged by its group alone. -/
theorem partLost_grouped (b : BodyDef) (v : Option Nat) (c : Conds) (i g : Nat) (d : PartDef)
    (hd : b.part? i = some d) (hg : d.survival = some g) :
    partLost b v c i = !((List.range b.size).any fun j =>
        ((b.part? j).any fun e => e.survival = some g) && c.at j != .gone) := by
  simp [partLost, hd, hg]

/-- `observed`: the vital tag of a grouped part is never consulted. A grouped part that
is gone and carries the vital tag still defers to its group. -/
theorem grouped_part_ignores_vital_tag (b : BodyDef) (v : Option Nat) (c : Conds) (i g : Nat)
    (d : PartDef) (hd : b.part? i = some d) (hg : d.survival = some g) :
    partLost b v c i = partLost b none c i := by
  simp [partLost, hd, hg]

/-- A group with a member standing contributes no loss, whatever else the members are. -/
theorem partLost_group_member_standing (b : BodyDef) (v : Option Nat) (c : Conds) (i g j : Nat)
    (d : PartDef) (hd : b.part? i = some d) (hg : d.survival = some g)
    (hj : j < b.size) (e : PartDef) (he : b.part? j = some e) (hge : e.survival = some g)
    (hstand : c.at j ≠ .gone) : partLost b v c i = false := by
  rw [partLost_grouped b v c i g d hd hg]
  have : ((List.range b.size).any fun j =>
      ((b.part? j).any fun e => e.survival = some g) && c.at j != .gone) = true := by
    simp only [List.any_eq_true, List.mem_range, Bool.and_eq_true, bne_iff_ne, ne_eq]
    exact ⟨j, hj, by simp [he, hge], hstand⟩
  simp [this]

/-- A part with no group and no vital tag never ends the body. -/
theorem partLost_ordinary (b : BodyDef) (v : Option Nat) (c : Conds) (i : Nat) (d : PartDef)
    (hd : b.part? i = some d) (hs : d.survival = none) (hv : v.any (fun t => d.tags.contains t) = false) :
    partLost b v c i = false := by
  simp only [partLost, hd, hs, hv]
  rfl

/-- A body stays lost when more parts are lost. -/
theorem survivalLost_mono (b : BodyDef) (v : Option Nat) (c c' : Conds)
    (h : ∀ i, c.at i = .gone → c'.at i = .gone) :
    survivalLost b v c = true → survivalLost b v c' = true := by
  intro hl
  unfold survivalLost at *
  simp only [List.any_eq_true, List.mem_range] at *
  obtain ⟨i, hi, hp⟩ := hl
  refine ⟨i, hi, ?_⟩
  unfold partLost at *
  cases hd : b.part? i with
  | none => simp [hd] at hp
  | some d =>
    simp only [hd] at hp ⊢
    cases hs : d.survival with
    | none =>
      simp only [hs] at hp ⊢
      simp only [Bool.and_eq_true, decide_eq_true_eq] at hp ⊢
      exact ⟨hp.1, h i hp.2⟩
    | some g =>
      simp only [hs] at hp ⊢
      simp only [Bool.not_eq_true', List.any_eq_false, List.mem_range, Bool.and_eq_true,
        bne_iff_ne, ne_eq, not_and] at hp ⊢
      intro j hj hjg hne
      have := hp j hj hjg
      by_cases hgone : c.at j = .gone
      · exact absurd (h j hgone) hne
      · exact absurd hgone (this)

/-- Witnesses (A20): one of two redundant heads gone is survivable, both is not; a
construct with no vital part is never lost by what it loses. -/
theorem two_heads_witness :
    let alive := [Cond.sound, .gone, .sound]
    let dead := [Cond.sound, .gone, .gone]
    survivalLost twoHeads (some 1) alive = false ∧ survivalLost twoHeads (some 1) dead = true := by
  decide

theorem construct_witness :
    survivalLost neckBody none [.gone, .gone, .gone] = false := by decide

/-! ### BTL-04: wounds need compatible anatomy; a loss is consumed once -/

/-- A wound kind is a candidate for a blow exactly when the part is not a made one and the
wound's tissues, channel, depth band and part tags all accept the blow and the part. -/
theorem mem_candidates_iff (pk : Pack) (p : PartDef) (made : Bool) (ch : Nat) (depth : Int)
    (w : Nat) :
    w ∈ candidates pk p made ch depth ↔
      made = false ∧ ∃ d, pk.wounds[w]? = some d ∧
        (∀ t ∈ d.tissues, t ∈ p.tissues) ∧ (d.channels = [] ∨ ch ∈ d.channels) ∧
        d.depthMin ≤ depth ∧ depth ≤ d.depthMax ∧ (∀ t ∈ d.partTags, t ∈ p.tags) := by
  unfold candidates
  by_cases hm : made = true
  · simp [hm]
  · have hm' : made = false := by simpa using hm
    simp only [hm', List.mem_filter, List.mem_range, Bool.false_eq_true, if_false, true_and]
    constructor
    · rintro ⟨hw, hc⟩
      cases hg : pk.wounds[w]? with
      | none => simp [hg] at hc
      | some d =>
        simp only [hg, Bool.and_eq_true, decide_eq_true_eq, List.all_eq_true,
          Bool.or_eq_true, List.isEmpty_iff, List.contains_iff_mem] at hc
        obtain ⟨⟨⟨⟨h1, h2⟩, h3⟩, h4⟩, h5⟩ := hc
        exact ⟨d, rfl, h1, h2, h3, h4, h5⟩
    · rintro ⟨d, hg, h1, h2, h3, h4, h5⟩
      have hw : w < pk.wounds.length := by
        have := (List.getElem?_eq_some_iff.mp hg).1
        exact this
      refine ⟨hw, ?_⟩
      simp only [hg, Bool.and_eq_true, decide_eq_true_eq, List.all_eq_true,
        Bool.or_eq_true, List.isEmpty_iff, List.contains_iff_mem]
      exact ⟨⟨⟨⟨h1, h2⟩, h3⟩, h4⟩, h5⟩

/-- A bone fracture: bone tissue, blunt channel, a deep blow, cripples. -/
def fractureWound : WoundDef :=
  { bleed := 0, channels := [1], clots := 0, cripples := true, destroys := false,
    depthMax := 1000, depthMin := 300, impairs := [], partTags := [], penalty := 0,
    permanent := false, severity := 2, tissues := [6], treatTags := [], weight := 1 }

def fracturePack : Pack := { bodyPack neckBody none with wounds := [fractureWound] }

def vinePart : PartDef := { blank with tissues := [7] }

def bonePart : PartDef := { blank with tissues := [0, 6] }

/-- A made part takes no wound. -/
theorem made_part_takes_no_wound (pk : Pack) (p : PartDef) (ch : Nat) (depth : Int) :
    candidates pk p true ch depth = [] := by
  simp [candidates]

/-- Witness (A22): a bone fracture is not a candidate on a vine, and is on a bone limb. -/
theorem fracture_not_on_vine :
    candidates fracturePack vinePart false 1 700 = [] ∧
    candidates fracturePack bonePart false 1 700 = [0] := by decide

/-- A step that is not downward does nothing: the same fighter, no event, no new identity. -/
theorem setCondition_noop (pk : Pack) (f : Fighter) (part : Nat) (to : Cond)
    (h : ¬ ((f.cond part).rank < to.rank)) : setCondition pk f part to = (f, []) := by
  unfold setCondition
  simp [h]

/-- Applying a loss to a part that is already gone logs nothing and changes nothing: one
eye cannot be destroyed twice. -/
theorem destroy_twice_is_once (pk : Pack) (f : Fighter) (part : Nat)
    (hlen : f.parts.length = pk.body.size) (hpart : part < pk.body.size)
    (hlive : f.cond part ≠ .gone) :
    let f1 := (setCondition pk f part .gone).1
    setCondition pk f1 part .gone = (f1, []) := by
  intro f1
  apply setCondition_noop
  have hg : f1.cond part = .gone := by
    apply setCondition_gone_subtree pk f part hlen hpart hlive part
    have : ∀ k, pk.body.hangsK part k part = true := fun k => by cases k <;> simp [BodyDef.hangsK]
    exact this _
  rw [hg]; simp [Cond.rank]

/-! ### BTL-05: a local injury alters only what it declares -/

/-- A wound that names the capacities it impairs leaves every other capacity's penalty at
zero. -/
theorem woundPenalty_zero_off_declared (pk : Pack) (f : Fighter) (i cap : Nat)
    (h : ∀ w ∈ f.wounds, ∀ d, pk.wounds[w.wound]? = some d → d.impairs ≠ [] ∧ cap ∉ d.impairs) :
    woundPenalty pk f i cap = 0 := by
  unfold woundPenalty
  have gen : ∀ (l : List WoundState) (a : Int), a = 0 →
      (∀ w ∈ l, ∀ d, pk.wounds[w.wound]? = some d → d.impairs ≠ [] ∧ cap ∉ d.impairs) →
      l.foldl (penaltyStep pk f i cap) a = 0 := by
    intro l
    induction l with
    | nil => intro a ha _; simpa using ha
    | cons w ws ih =>
      intro a ha hl
      simp only [List.foldl_cons]
      apply ih
      · unfold penaltyStep
        cases hg : pk.wounds[w.wound]? with
        | none => simpa using ha
        | some d =>
          have hd := hl w (List.mem_cons_self ..) d hg
          have h1 : d.impairs.isEmpty = false := by
            cases hh : d.impairs.isEmpty with
            | false => rfl
            | true => exact absurd (List.isEmpty_iff.mp hh) hd.1
          have h2 : d.impairs.contains cap = false := by
            cases hh : d.impairs.contains cap with
            | false => rfl
            | true => exact absurd (List.contains_iff_mem.mp hh) hd.2
          simp only [hg, h1, h2, Bool.or_self, Bool.and_false]
          simpa using ha
      · intro x hx; exact hl x (List.mem_cons_of_mem _ hx)
  rw [gen f.wounds 0 rfl h]
  decide

/-! ### BTL-06: detached tissue stops contributing; a loss is felt once -/

/-- A wound on a part that is gone does not bleed. -/
theorem woundBleed_zero_when_parts_gone (pk : Pack) (f : Fighter)
    (h : ∀ w ∈ f.wounds, f.cond w.part = .gone) : woundBleed pk f = 0 := by
  unfold woundBleed
  have gen : ∀ (l : List WoundState) (a : Int), a = 0 → (∀ w ∈ l, f.cond w.part = .gone) →
      l.foldl (fun acc w =>
        match pk.wounds[w.wound]? with
        | none => acc
        | some d =>
          if liveWound pk f w && !bleedingControlled pk w d && 0 < d.bleed &&
              (d.clots = 0 || w.bled < d.clots) then acc + d.bleed else acc) a = 0 := by
    intro l
    induction l with
    | nil => intro a ha _; simpa using ha
    | cons w ws ih =>
      intro a ha hl
      simp only [List.foldl_cons]
      apply ih
      · cases hg : pk.wounds[w.wound]? with
        | none => simpa [hg] using ha
        | some d =>
          have hw := hl w (List.mem_cons_self ..)
          have : liveWound pk f w = false := by simp [liveWound, hw]
          simp [hg, this, ha]
      · intro x hx; exact hl x (List.mem_cons_of_mem _ hx)
  exact gen _ 0 rfl h

/-- A stump is the topmost lost part: nothing above it is gone. -/
theorem openStump_topmost (pk : Pack) (f : Fighter) (p q : Nat) (h : openStump pk f p = true)
    (hq : pk.body.parent p = some q) : f.cond q ≠ .gone := by
  unfold openStump at h
  simp only [Bool.and_eq_true, Bool.not_eq_true'] at h
  have := h.2
  simp [hq] at this
  exact this

/-- Equipment already dropped is not dropped again. -/
theorem dropGear_skips_lost (pk : Pack) (f : Fighter) (below : List Nat)
    (h : ∀ g ∈ f.gear, g.lost = true) : (dropGear pk f below).2 = [] := by
  unfold dropGear
  have gen : ∀ (l : List (Gear × Nat)) (gs : List Gear) (evs : List Ev),
      (∀ x ∈ l, x.1.lost = true) → evs = [] →
      (l.foldl (fun (st : List Gear × List Ev) (gi : Gear × Nat) =>
        let (gs, evs) := st
        let (g, _) := gi
        match g.part with
        | none => (gs ++ [g], evs)
        | some m =>
          if g.lost || !below.contains m then (gs ++ [g], evs)
          else
            match pk.equip? g.def_ with
            | none => (gs ++ [g], evs)
            | some e =>
              let heldWeapon := e.isWeapon && !e.natural
              let cannotGrip := (f.eff pk m).rank ≥ 2
              if f.cond m = .gone || (heldWeapon && cannotGrip) then
                (gs ++ [{ g with lost := true, dropped := true }],
                 if e.natural then evs else evs ++ [Ev.dropped f.id g.def_ g.slot])
              else (gs ++ [g], evs)) (gs, evs)).2 = [] := by
    intro l
    induction l with
    | nil => intro gs evs _ he; simpa using he
    | cons x xs ih =>
      intro gs evs hl he
      simp only [List.foldl_cons]
      apply ih
      · intro y hy; exact hl y (List.mem_cons_of_mem _ hy)
      · have hx := hl x (List.mem_cons_self ..)
        cases hp : x.1.part <;> simp [hp, hx, he]
  exact gen _ [] [] (by
    intro x hx
    have := List.of_mem_zip hx
    exact h x.1 this.1) rfl

/-- A wound that bleeds five per upkeep, on any tissue. -/
def bleedingWound : WoundDef :=
  { bleed := 5, channels := [], clots := 0, cripples := false, destroys := false,
    depthMax := 1000, depthMin := 0, impairs := [], partTags := [], penalty := 0,
    permanent := false, severity := 1, tissues := [], treatTags := [], weight := 1 }

def bleedPack : Pack := { bodyPack neckBody none with wounds := [bleedingWound] }

/-- A fighter with that wound on its neck. -/
def woundedNeck : Fighter :=
  { freshFighter 3 with wounds := [{ id := 0, part := 1, wound := 0, severity := 1, care := 0,
                                     treated := false, bled := 0 }] }

/-- Witness (A27): a wound stops bleeding the moment its part is gone, and it did bleed
before. -/
theorem detached_wound_does_not_bleed :
    let g := (setCondition bleedPack woundedNeck 1 .gone).1
    woundBleed bleedPack woundedNeck = 5 ∧ woundBleed bleedPack g = 0 := by decide

/-! ### BTL-13: equipment use needs real mounts and hands -/

/-- A draw succeeds only for a weapon definition, with a grip capacity, and with as many
working hands as the weapon needs. -/
theorem draw_requires_hands (pk : Pack) (f : Fighter) (eq : Nat) (r : Fighter × List Ev)
    (h : drawEquipment pk f eq = some r) :
    ∃ e gr index, pk.equip? eq = some e ∧ pk.grip = some gr ∧ e.isWeapon = true ∧
      max e.hands 1 ≤ (drawHands pk f index gr).length := by
  unfold drawEquipment at h
  split at h
  · rename_i index hlive
    split at h
    · rename_i e gr he hgr
      by_cases hc : (e.isWeapon && decide (max e.hands 1 ≤ (drawHands pk f index gr).length)) = true
      · simp only [Bool.and_eq_true, decide_eq_true_eq] at hc
        exact ⟨e, gr, index, he, hgr, hc.1, hc.2⟩
      · simp [hc] at h
    · simp at h
  · simp at h

/-- torso(0, belt) with a hand on each side (1: main-hand, 2: off-hand) -/
def handsBody : BodyDef :=
  { parts := [{ blank with severable := false, slots := [2] },
              { blank with parent := some 0, capacities := [(0, 1000)], slots := [0] },
              { blank with parent := some 0, capacities := [(0, 1000)], slots := [1] }],
    woundedAt := 400, crippledAt := 800, stumpBleed := 0, stumpTreat := none }

/-- One-handed weapon 0 and two-handed weapon 1, both for the main-hand slot. -/
def handsPack : Pack :=
  { bodyPack handsBody none with
    slots := ["main-hand", "off-hand", "belt"], capacities := ["grip"], grip := some 0,
    equipment := [{ kind := .weapon 1, natural := false, slot := 0, integrity := 100 },
                  { kind := .weapon 2, natural := false, slot := 0, integrity := 100 }] }

/-- Weapon 0 in the left hand, weapon 1 stowed on the belt. -/
def handsActor : ActorInit :=
  { id := 1, side := 1, nextInjury := 0, vitality := none,
    equipment := [{ def_ := 0, integrity := 100, part := some 1, slot := 0 },
                  { def_ := 1, integrity := 100, part := some 0, slot := 2 }],
    injuries := [] }

def bothHands : Fighter := enterFighter handsPack handsActor

/-- The same fighter with its off hand crippled. -/
def oneHand : Fighter :=
  { bothHands with parts := setAt bothHands.parts 2 { (bothHands.part 2) with cond := .crippled } }

/-- Witness (A25): the two-handed weapon is drawn with two working hands and not with one. -/
theorem two_handed_draw_needs_two_hands :
    (drawEquipment handsPack bothHands 1).isSome = true ∧
    (drawEquipment handsPack oneHand 1).isNone = true := by decide

/-- Witness (BTL-13): a held weapon whose mount is crippled is dropped, once. -/
theorem crippled_mount_drops_the_weapon :
    let f := { bothHands with parts := setAt bothHands.parts 1 { (bothHands.part 1) with cond := .crippled } }
    let r := dropGear handsPack f [1]
    (r.1.gear.map (·.lost)) = [true, false] ∧ r.2 = [Ev.dropped 1 0 0] := by decide

/-! ### A21: the loss of an organ is consumed once and declares what it takes -/

/-- torso(0), head(1, tag head), two eyes below the head (2, 3; tag eye; vision). -/
def eyeBody : BodyDef :=
  { parts := [{ blank with severable := false },
              { blank with parent := some 0, tags := [0] },
              { blank with parent := some 1, tags := [1], capacities := [(1, 500)] },
              { blank with parent := some 1, tags := [1], capacities := [(1, 500)] }],
    woundedAt := 400, crippledAt := 800, stumpBleed := 0, stumpTreat := none }

def eyePack : Pack :=
  { bodyPack eyeBody none with
    tags := ["head", "eye"], capacities := ["grip", "vision"], grip := some 0 }

def eyeActor : ActorInit :=
  { id := 1, side := 1, nextInjury := 0, vitality := none, equipment := [], injuries := [] }

def sighted : Fighter := enterFighter eyePack eyeActor

/-- Witness (A21, BTL-04, BTL-05): the first eye lost leaves sight, the second takes it,
a third loss of the same eye logs nothing, and the grip capacity is never touched. -/
theorem eye_loss_witness :
    let one := (setCondition eyePack sighted 2 .gone).1
    let two := (setCondition eyePack one 3 .gone).1
    let again := setCondition eyePack two 3 .gone
    sighted.anatomy = some { liveHeads := 1, workingHeads := 1, liveEyes := 2, workingEyes := 2,
                             sight := true } ∧
    one.anatomy = some { liveHeads := 1, workingHeads := 1, liveEyes := 1, workingEyes := 1,
                         sight := true } ∧
    two.anatomy = some { liveHeads := 1, workingHeads := 1, liveEyes := 0, workingEyes := 0,
                         sight := false } ∧
    again.2 = [] ∧ two.capacities.getD 0 0 = sighted.capacities.getD 0 0 := by decide

/-! ### BTL-14: what a body carries out is what it is built from next -/

/-- The identity of every carried injury was allocated by the fighter and is below the
counter it carries out. -/
theorem carryover_ids_below_next (pk : Pack) (f : Fighter)
    (hw : ∀ w ∈ f.wounds, w.id < f.nextInjury)
    (hp : ∀ i id, (f.part i).injury = some id → id < f.nextInjury) :
    ∀ x ∈ (carryover pk f).injuries, x.id < f.nextInjury := by
  intro x hx
  unfold carryover at hx
  simp only [mem_sortInjuries, List.mem_append, List.mem_filterMap,
    List.mem_range] at hx
  rcases hx with (⟨w, hw', hwx⟩ | ⟨i, _, hix⟩) | ⟨i, _, hix⟩
  · cases hg : pk.wounds[w.wound]? with
    | none => simp [hg] at hwx
    | some d =>
      simp only [hg, Option.map_some, Option.some.injEq] at hwx
      subst hwx
      exact hw w hw'
  · cases hs : (f.part i).injury with
    | none => simp [hs] at hix
    | some id =>
      simp only [hs] at hix
      split at hix
      · simp only [Option.some.injEq] at hix
        subst hix
        exact hp i id hs
      · simp at hix
  · cases hs : (f.part i).injury with
    | none => simp [hs] at hix
    | some id =>
      simp only [hs] at hix
      split at hix
      · simp only [Option.some.injEq] at hix
        subst hix
        exact hp i id hs
      · simp at hix

/-- A fighter that lost an arm that carried an old wound. -/
def maimed : Fighter :=
  let f := enterFighter handsPack handsActor
  let f := { f with wounds := [{ id := 0, part := 1, wound := 0, severity := 1, care := 5,
                                   treated := false, bled := 3 }], nextInjury := 1 }
  { (setCondition handsPack f 1 .gone).1 with vitality := 700 }

/-- A wound the old arm carried. -/
def oldWound : WoundDef :=
  { bleed := 5, channels := [], clots := 0, cripples := false, destroys := false,
    depthMax := 1000, depthMin := 0, impairs := [], partTags := [], penalty := 0,
    permanent := false, severity := 1, tissues := [], treatTags := [], weight := 1 }

def maimedPack : Pack := { handsPack with wounds := [oldWound] }

/-- Witness (A27, BTL-14): entering the next fight from what `maimed` carried out gives
back the same conditions, the same identities and the same counter: nothing heals and
nothing is renumbered. -/
theorem carryover_roundtrip_witness :
    let g := enterFighter maimedPack (reenter maimedPack maimed)
    g.conds = maimed.conds ∧ g.nextInjury = maimed.nextInjury ∧
    g.parts.map (·.injury) = maimed.parts.map (·.injury) ∧
    g.parts.map (·.detached) = maimed.parts.map (·.detached) ∧ g.vitality = maimed.vitality ∧
    g.wounds = maimed.wounds := by
  decide +kernel

/-! ### BTL-15: an identity is consumed at most once -/

/-- The identities already consumed. -/
structure Ledger where
  consumed : List Nat
  deriving DecidableEq, Repr

/-- An injury yields a severed part only when the part is detached and gone. -/
def CarriedInjury.eligible (i : CarriedInjury) : Bool := i.detached && i.condition = .gone

/-- Consumes an injury identity, once. -/
def extract (l : Ledger) (i : CarriedInjury) : Option Ledger :=
  if i.eligible && !(l.consumed.contains i.id) then some { consumed := i.id :: l.consumed }
  else none

/-- The same identity yields nothing the second time. -/
theorem extract_at_most_once (l l' : Ledger) (i : CarriedInjury)
    (h : extract l i = some l') : extract l' i = none := by
  unfold extract at h ⊢
  by_cases hc : (i.eligible && !(l.consumed.contains i.id)) = true
  · simp only [hc, ite_true, Option.some.injEq] at h
    subst h
    simp
  · simp only [hc, Bool.false_eq_true, ite_false] at h
    cases h

/-- A part that is only crippled, or still attached, is not extracted. -/
theorem crippled_is_not_extracted (l : Ledger) (i : CarriedInjury) (h : i.condition ≠ .gone) :
    extract l i = none := by
  unfold extract CarriedInjury.eligible
  simp [h]

/-- The counter hands out each identity once: allocating never returns an identity that is
already below the counter. -/
theorem allocateInjury_fresh (f : Fighter) :
    (allocateInjury f).1 = f.nextInjury ∧ (allocateInjury f).2.nextInjury = f.nextInjury + 1 :=
  ⟨rfl, rfl⟩

/-- A part that already has an injury identity keeps it: structural change does not
reassign. -/
theorem withInjury_keeps_identity (f : Fighter) (part id : Nat)
    (h : (f.part part).injury = some id) : withInjury f part = f := by
  unfold withInjury
  simp [h]

/-! ### BTL-18 (anatomical): settlement leaves no living body whose survival rule is broken -/

theorem recordAnatomy_life (pk : Pack) (f : Fighter) : (recordAnatomy pk f).1.life = f.life := by
  unfold recordAnatomy
  by_cases ha : f.anatomy = some (summarize pk f)
  · simp only [ha, ite_true]
  · simp only [ha, ite_false]

theorem die_dead (pk : Pack) (f : Fighter) (h : f.life ≠ .dead) : (die pk f).1.life = .dead := by
  unfold die
  simp only [h, ite_false]
  rw [recordAnatomy_life]

theorem die_conds (pk : Pack) (f : Fighter) : (die pk f).1.conds = f.conds := by
  unfold die
  by_cases h : f.life = .dead
  · simp only [h, ite_true]
  · simp only [h, ite_false]
    unfold Fighter.conds
    rw [recordAnatomy_parts]

theorem down_conds (f : Fighter) : (down f).1.conds = f.conds := rfl

theorem refresh_conds (pk : Pack) (f : Fighter) : (refresh pk f).1.conds = f.conds := by
  unfold Fighter.conds; rw [refresh_parts]

/-- BTL-18 (anatomical). After one fighter's settle step, a fighter that is still on has not
lost its survival rule: either it was found lost and died, or it was not lost and its
parts are unchanged. -/
theorem settleOne_settled (pk : Pack) (f : Fighter) :
    (settleOne pk f).1.life.present = true →
      survivalLost pk.body pk.vital (settleOne pk f).1.conds = false := by
  intro hp
  unfold settleOne at hp ⊢
  by_cases h0 : f.life.present = true
  · have hnd : f.life ≠ .dead := by
      intro hd; rw [hd] at h0; simp [Life.present] at h0
    simp only [h0, Bool.not_true, Bool.false_eq_true, ite_false] at hp ⊢
    by_cases h1 : (survivalLost pk.body pk.vital f.conds || decide (f.blood = some 0)) = true
    · simp only [h1, ite_true] at hp ⊢
      have := die_dead pk f hnd
      simp [this, Life.present] at hp
    · simp only [Bool.not_eq_true] at h1
      have hs : survivalLost pk.body pk.vital f.conds = false := by
        cases hh : survivalLost pk.body pk.vital f.conds with
        | false => rfl
        | true => simp [hh] at h1
      simp only [h1, ite_false, Bool.false_eq_true] at hp ⊢
      by_cases h2 : (f.life = .active && decide (f.vitality = 0)) = true
      · simp only [h2, ite_true] at hp ⊢
        by_cases hd : pk.downed = true
        · simp only [hd, ite_true] at hp ⊢
          rw [down_conds]; exact hs
        · simp only [hd, ite_false, Bool.false_eq_true] at hp ⊢
          have := die_dead pk f hnd
          simp [this, Life.present] at hp
      · simp only [h2, ite_false, Bool.false_eq_true] at hp ⊢
        show survivalLost pk.body pk.vital (refresh pk f).1.conds = false
        rw [refresh_conds]; exact hs
  · simp only [h0, Bool.not_false, ite_true] at hp ⊢
    simp at hp

end Aincrad.Battle
