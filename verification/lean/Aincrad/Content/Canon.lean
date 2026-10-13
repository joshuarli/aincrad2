import Aincrad.Content.Json
import Std.Data.String

/-!
The canonical text of a release value is a unique representation.

Two values have the same text exactly when they are the same value up to the order of
object members (`norm`): the text determines the value and the value determines the text.
The encoder is the one in `Aincrad.Content.Json`; the reader's own identity digests are
taken over it.

The proof is by unambiguity with remainders: if the text of `a` followed by `r₁` equals
the text of `b` followed by `r₂`, and both remainders are at a delimiter (or the end),
then `a` and `b` have the same normal form and `r₁ = r₂`. Strings are delimited by their
closing quote, so escapes are decoded without ambiguity; integers are delimited by what
may follow them.
-/

namespace Aincrad.Content.Canon

open Json

/-- What may follow a number: the end, or a delimiter that is not part of a number. -/
def Term (r : List Char) : Prop :=
  r = [] ∨ r.head? = some ',' ∨ r.head? = some ']' ∨ r.head? = some '}'

/-! ### Escapes: the code of a character is injective and prefix-free -/

/-- How a character is written: one of nine shapes. -/
theorem escapeChar_cases (c : Char) :
    (c = '"' ∧ escapeChar c = ['\\', '"']) ∨
    (c = '\\' ∧ escapeChar c = ['\\', '\\']) ∨
    (c.toNat = 8 ∧ escapeChar c = ['\\', 'b']) ∨
    (c.toNat = 9 ∧ escapeChar c = ['\\', 't']) ∨
    (c.toNat = 10 ∧ escapeChar c = ['\\', 'n']) ∨
    (c.toNat = 12 ∧ escapeChar c = ['\\', 'f']) ∨
    (c.toNat = 13 ∧ escapeChar c = ['\\', 'r']) ∨
    (c.toNat < 32 ∧ c.toNat ≠ 8 ∧ c.toNat ≠ 9 ∧ c.toNat ≠ 10 ∧ c.toNat ≠ 12 ∧ c.toNat ≠ 13 ∧
      escapeChar c = ['\\', 'u', '0', '0', hexLower[c.toNat / 16]!, hexLower[c.toNat % 16]!]) ∨
    (c ≠ '"' ∧ c ≠ '\\' ∧ 32 ≤ c.toNat ∧ escapeChar c = [c]) := by
  by_cases h1 : c = '"'
  · exact Or.inl ⟨h1, by simp [escapeChar, h1]⟩
  by_cases h2 : c = '\\'
  · exact Or.inr (Or.inl ⟨h2, by simp [escapeChar, h2]⟩)
  by_cases h3 : c.toNat = 8
  · exact Or.inr (Or.inr (Or.inl ⟨h3, by simp [escapeChar, h1, h2, h3]⟩))
  by_cases h4 : c.toNat = 9
  · exact Or.inr (Or.inr (Or.inr (Or.inl ⟨h4, by simp [escapeChar, h1, h2, h4]⟩)))
  by_cases h5 : c.toNat = 10
  · exact Or.inr (Or.inr (Or.inr (Or.inr (Or.inl ⟨h5, by simp [escapeChar, h1, h2, h5]⟩))))
  by_cases h6 : c.toNat = 12
  · exact Or.inr (Or.inr (Or.inr (Or.inr (Or.inr (Or.inl ⟨h6, by simp [escapeChar, h1, h2, h6]⟩)))))
  by_cases h7 : c.toNat = 13
  · exact Or.inr (Or.inr (Or.inr (Or.inr (Or.inr (Or.inr (Or.inl ⟨h7, by simp [escapeChar, h1, h2, h7]⟩))))))
  by_cases h8 : c.toNat < 32
  · exact Or.inr (Or.inr (Or.inr (Or.inr (Or.inr (Or.inr (Or.inr (Or.inl
      ⟨h8, h3, h4, h5, h6, h7, by simp [escapeChar, h1, h2, h3, h4, h5, h6, h7, h8]⟩)))))))
  · exact Or.inr (Or.inr (Or.inr (Or.inr (Or.inr (Or.inr (Or.inr (Or.inr
      ⟨h1, h2, by omega, by simp [escapeChar, h1, h2, h3, h4, h5, h6, h7, h8]⟩)))))))

theorem hex_pair_injective : ∀ n, n < 32 → ∀ m, m < 32 →
    hexLower[n / 16]! = hexLower[m / 16]! → hexLower[n % 16]! = hexLower[m % 16]! → n = m := by
  decide

/-- A character's escape is injective and no escape is a prefix of another: the text
after an escape is recovered exactly. -/
theorem escapeChar_unique (c d : Char) (X Y : List Char)
    (h : escapeChar c ++ X = escapeChar d ++ Y) : c = d ∧ X = Y := by
  rcases escapeChar_cases c with ⟨hc, ec⟩ | ⟨hc, ec⟩ | ⟨hc, ec⟩ | ⟨hc, ec⟩ | ⟨hc, ec⟩ | ⟨hc, ec⟩ |
      ⟨hc, ec⟩ | ⟨hc, h1, h2, h3, h4, h5, ec⟩ | ⟨hc, hc2, hc3, ec⟩ <;>
  rcases escapeChar_cases d with ⟨hd, ed⟩ | ⟨hd, ed⟩ | ⟨hd, ed⟩ | ⟨hd, ed⟩ | ⟨hd, ed⟩ | ⟨hd, ed⟩ |
      ⟨hd, ed⟩ | ⟨hd, g1, g2, g3, g4, g5, ed⟩ | ⟨hd, hd2, hd3, ed⟩ <;>
  rw [ec, ed] at h <;> simp at h <;>
  first
  | exact h
  | exact ⟨by rw [hc, hd], h⟩
  | exact ⟨Char.toNat_inj.1 (by omega), h⟩
  | exact absurd h.1 ‹_›
  | exact absurd h.1.symm ‹_›
  | exact ⟨Char.toNat_inj.1 (hex_pair_injective _ hc _ hd h.1 h.2.1), h.2.2⟩

/-- No escape begins with a quote: a quote in the text is always the closing one. -/
theorem escapeChar_head_ne_quote (c : Char) (a : Char) (as : List Char)
    (h : escapeChar c = a :: as) : a ≠ '"' := by
  rcases escapeChar_cases c with ⟨hc, ec⟩ | ⟨hc, ec⟩ | ⟨hc, ec⟩ | ⟨hc, ec⟩ | ⟨hc, ec⟩ | ⟨hc, ec⟩ |
      ⟨hc, ec⟩ | ⟨hc, h1, h2, h3, h4, h5, ec⟩ | ⟨hc, hc2, hc3, ec⟩ <;> rw [ec] at h <;>
    (obtain ⟨rfl, -⟩ := List.cons.inj h; first | decide | exact hc)

theorem escapeChar_ne_nil (c : Char) : escapeChar c ≠ [] := by
  rcases escapeChar_cases c with ⟨hc, ec⟩ | ⟨hc, ec⟩ | ⟨hc, ec⟩ | ⟨hc, ec⟩ | ⟨hc, ec⟩ | ⟨hc, ec⟩ |
      ⟨hc, ec⟩ | ⟨hc, h1, h2, h3, h4, h5, ec⟩ | ⟨hc, hc2, hc3, ec⟩ <;> rw [ec] <;> simp

/-- The body of a string literal, followed by its closing quote and anything, determines
the string and the anything. -/
theorem escapedBody_unique : ∀ (cs ds : List Char) (r1 r2 : List Char),
    cs.flatMap escapeChar ++ '"' :: r1 = ds.flatMap escapeChar ++ '"' :: r2 → cs = ds ∧ r1 = r2 := by
  intro cs
  induction cs with
  | nil =>
    intro ds r1 r2 h
    cases ds with
    | nil => simp at h; simp [h]
    | cons d ds' =>
      simp only [List.flatMap_nil, List.nil_append, List.flatMap_cons] at h
      cases hd : escapeChar d with
      | nil => exact absurd hd (escapeChar_ne_nil d)
      | cons a as =>
        rw [hd] at h
        simp only [List.cons_append, List.cons.injEq] at h
        exact absurd h.1.symm (escapeChar_head_ne_quote d a as hd)
  | cons c cs' ih =>
    intro ds r1 r2 h
    cases ds with
    | nil =>
      simp only [List.flatMap_nil, List.nil_append, List.flatMap_cons] at h
      cases hc : escapeChar c with
      | nil => exact absurd hc (escapeChar_ne_nil c)
      | cons a as =>
        rw [hc] at h
        simp only [List.cons_append, List.cons.injEq] at h
        exact absurd h.1 (escapeChar_head_ne_quote c a as hc)
    | cons d ds' =>
      simp only [List.flatMap_cons, List.append_assoc] at h
      obtain ⟨hcd, hrest⟩ := escapeChar_unique c d _ _ h
      subst hcd
      obtain ⟨h1, h2⟩ := ih ds' r1 r2 hrest
      exact ⟨by rw [h1], h2⟩

/-- A string literal and what follows it determine both. -/
theorem encodeString_unique (s t : String) (r1 r2 : List Char)
    (h : encodeString s ++ r1 = encodeString t ++ r2) : s = t ∧ r1 = r2 := by
  unfold encodeString at h
  simp only [List.cons_append, List.append_assoc, List.singleton_append, List.cons.injEq,
    true_and] at h
  obtain ⟨h1, h2⟩ := escapedBody_unique s.toList t.toList r1 r2 h
  exact ⟨String.ext_iff.2 (by simpa using h1) |> fun x => by simpa using x, h2⟩

/-! ### Integers -/

def IsDigitHeadless (r : List Char) : Prop := ∀ c, r.head? = some c → ¬ c.isDigit

theorem term_not_digit (r : List Char) (h : Term r) : IsDigitHeadless r := by
  intro c hc
  rcases h with rfl | h | h | h <;> simp_all <;> (subst hc; decide)

/-- A run of digits followed by a non-digit is read back exactly. -/
theorem digits_unique : ∀ (ds es r1 r2 : List Char),
    (∀ c ∈ ds, c.isDigit) → (∀ c ∈ es, c.isDigit) → IsDigitHeadless r1 → IsDigitHeadless r2 →
    ds ++ r1 = es ++ r2 → ds = es ∧ r1 = r2 := by
  intro ds
  induction ds with
  | nil =>
    intro es r1 r2 hd he h1 h2 h
    cases es with
    | nil => simpa using h
    | cons e es' =>
      simp only [List.nil_append, List.cons_append] at h
      subst h
      exact absurd (he e (by simp)) (h1 e rfl)
  | cons d ds' ih =>
    intro es r1 r2 hd he h1 h2 h
    cases es with
    | nil =>
      simp only [List.nil_append, List.cons_append] at h
      subst h
      exact absurd (hd d (by simp)) (h2 d rfl)
    | cons e es' =>
      simp only [List.cons_append, List.cons.injEq] at h
      obtain ⟨rfl, h'⟩ := h
      obtain ⟨a, b⟩ := ih es' r1 r2 (fun c hc => hd c (by simp [hc])) (fun c hc => he c (by simp [hc])) h1 h2 h'
      exact ⟨by rw [a], b⟩

theorem repr_digits (n : Nat) : ∀ c ∈ (Nat.repr n).toList, c.isDigit := by
  intro c hc
  have : (Nat.repr n).toList = Nat.toDigits 10 n := by simp [Nat.repr]
  rw [this] at hc
  exact Nat.isDigit_of_mem_toDigits (by decide) (by decide) hc

theorem toDigitsCore_ne_nil (b : Nat) : ∀ (fuel n : Nat) (acc : List Char),
    (fuel ≠ 0 ∨ acc ≠ []) → Nat.toDigitsCore b fuel n acc ≠ [] := by
  intro fuel
  induction fuel with
  | zero => intro n acc h; rcases h with h | h; exact absurd rfl h; simpa [Nat.toDigitsCore] using h
  | succ k ih =>
    intro n acc _
    unfold Nat.toDigitsCore
    dsimp only
    by_cases hn : n / b = 0
    · simp [hn]
    · simp only [hn, if_false]
      exact ih _ _ (Or.inr (by simp))

theorem repr_ne_nil (n : Nat) : (Nat.repr n).toList ≠ [] := by
  have : (Nat.repr n).toList = Nat.toDigits 10 n := by simp [Nat.repr]
  rw [this]
  exact toDigitsCore_ne_nil 10 (n + 1) n [] (Or.inl (by omega))

theorem repr_toList_inj {a b : Nat} (h : (Nat.repr a).toList = (Nat.repr b).toList) : a = b := by
  exact Nat.repr_injective (String.ext h)

theorem encodeInt_ofNat (a : Nat) : encodeInt (Int.ofNat a) = (Nat.repr a).toList := by
  simp [encodeInt, toString, Int.repr]

theorem encodeInt_negSucc (a : Nat) : encodeInt (Int.negSucc a) = '-' :: (Nat.repr (a + 1)).toList := by
  simp [encodeInt, toString, Int.repr]

/-- The text of an integer: a minus sign for the negative, then the digits. -/
theorem encodeInt_unique (n m : Int) (r1 r2 : List Char) (h1 : Term r1) (h2 : Term r2)
    (h : encodeInt n ++ r1 = encodeInt m ++ r2) : n = m ∧ r1 = r2 := by
  have t1 := term_not_digit r1 h1
  have t2 := term_not_digit r2 h2
  cases n with
  | ofNat a =>
    cases m with
    | ofNat b =>
      rw [encodeInt_ofNat, encodeInt_ofNat] at h
      obtain ⟨e, r⟩ := digits_unique _ _ r1 r2 (repr_digits a) (repr_digits b) t1 t2 h
      exact ⟨by rw [repr_toList_inj e], r⟩
    | negSucc b =>
      rw [encodeInt_ofNat, encodeInt_negSucc] at h
      obtain ⟨c, cs, hc⟩ := List.exists_cons_of_ne_nil (repr_ne_nil a)
      rw [hc] at h
      simp only [List.cons_append, List.cons.injEq] at h
      have hd := repr_digits a c (by rw [hc]; simp)
      rw [h.1] at hd
      simp at hd
  | negSucc a =>
    cases m with
    | ofNat b =>
      rw [encodeInt_ofNat, encodeInt_negSucc] at h
      obtain ⟨c, cs, hc⟩ := List.exists_cons_of_ne_nil (repr_ne_nil b)
      rw [hc] at h
      simp only [List.cons_append, List.cons.injEq] at h
      have hd := repr_digits b c (by rw [hc]; simp)
      rw [← h.1] at hd
      simp at hd
    | negSucc b =>
      rw [encodeInt_negSucc, encodeInt_negSucc] at h
      simp only [List.cons_append, List.cons.injEq, true_and] at h
      obtain ⟨e, r⟩ := digits_unique _ _ r1 r2 (repr_digits (a + 1)) (repr_digits (b + 1)) t1 t2 h
      have := repr_toList_inj e
      exact ⟨by rw [show a = b by omega], r⟩


/-! ### The key order is a strict total order on code-unit sequences -/

theorem unitsLt_irrefl : ∀ a : List Nat, unitsLt a a = false
  | [] => rfl
  | x :: xs => by simp [unitsLt, unitsLt_irrefl xs]

theorem unitsLt_trans : ∀ a b c : List Nat, unitsLt a b = true → unitsLt b c = true →
    unitsLt a c = true
  | [], [], _, h, _ => by simp [unitsLt] at h
  | [], _ :: _, [], _, h => by simp [unitsLt] at h
  | [], _ :: _, _ :: _, _, _ => rfl
  | _ :: _, [], _, h, _ => by simp [unitsLt] at h
  | _ :: _, _ :: _, [], _, h => by simp [unitsLt] at h
  | x :: xs, y :: ys, z :: zs, h1, h2 => by
    simp only [unitsLt] at h1 h2 ⊢
    by_cases hxy : x < y
    · by_cases hyz : y < z
      · simp [show x < z by omega]
      · by_cases hzy : z < y
        · simp [hyz, hzy] at h2
        · have : y = z := by omega
          subst this
          simp [hxy]
    · by_cases hyx : y < x
      · simp [hxy, hyx] at h1
      · have : x = y := by omega
        subst this
        by_cases hxz : x < z
        · simp [hxz]
        · by_cases hzx : z < x
          · simp [hxz, hzx] at h2
          · have : x = z := by omega
            subst this
            have h1' : unitsLt xs ys = true := by simpa using h1
            have h2' : unitsLt ys zs = true := by simpa using h2
            simpa using unitsLt_trans xs ys zs h1' h2'


theorem unitsLt_trichotomy : ∀ a b : List Nat, unitsLt a b = true ∨ a = b ∨ unitsLt b a = true
  | [], [] => Or.inr (Or.inl rfl)
  | [], _ :: _ => Or.inl rfl
  | _ :: _, [] => Or.inr (Or.inr rfl)
  | x :: xs, y :: ys => by
    simp only [unitsLt]
    by_cases hxy : x < y
    · simp [hxy]
    · by_cases hyx : y < x
      · simp [hyx, show ¬ x < y from hxy]
      · have : x = y := by omega
        subst this
        rcases unitsLt_trichotomy xs ys with h | h | h
        · simp [h]
        · simp [h]
        · simp [h]

theorem keyLt_trans (a b c : String) (h1 : keyLt a b = true) (h2 : keyLt b c = true) :
    keyLt a c = true := unitsLt_trans _ _ _ h1 h2

/-- Member order: the first key is not above the second. Total and transitive. -/
def keyLe (p q : String × α) : Bool := !keyLt q.1 p.1

theorem keyLe_total (p q : String × α) : (keyLe p q || keyLe q p) = true := by
  unfold keyLe
  cases h : keyLt q.1 p.1
  · simp
  · cases h' : keyLt p.1 q.1
    · simp
    · have := keyLt_trans _ _ _ h' h
      have h0 : keyLt p.1 p.1 = false := unitsLt_irrefl _
      rw [h0] at this
      cases this

theorem keyLe_trans (p q r : String × α) (h1 : keyLe p q = true) (h2 : keyLe q r = true) :
    keyLe p r = true := by
  unfold keyLe at *
  simp only [Bool.not_eq_true'] at h1 h2 ⊢
  cases hrp : keyLt r.1 p.1
  · rfl
  · exfalso
    rcases unitsLt_trichotomy (utf16 q.1) (utf16 p.1) with h | h | h
    · have h' : keyLt q.1 p.1 = true := h
      rw [h'] at h1; cases h1
    · have hqp : keyLt r.1 q.1 = true := by
        have : keyLt r.1 p.1 = keyLt r.1 q.1 := by
          unfold keyLt; rw [h]
        rw [← this]; exact hrp
      rw [hqp] at h2; cases h2
    · have h' : keyLt p.1 q.1 = true := h
      have := keyLt_trans _ _ _ hrp h'
      rw [this] at h2; cases h2

theorem sortByKey_idempotent (kvs : List (String × α)) : sortByKey (sortByKey kvs) = sortByKey kvs := by
  unfold sortByKey
  apply List.mergeSort_of_pairwise
  exact List.pairwise_mergeSort (fun a b c => keyLe_trans a b c) (fun a b => keyLe_total a b) kvs


/-! ### The encoder, element by element -/

/-- The text of a value that has one. -/
def textOf (v : JV) : List Char := (encode v).getD []

/-- A member with its value's text. -/
def memText (p : String × JV) : String × List Char := (p.1, textOf p.2)

theorem encodeElems_inv : ∀ (xs : List JV) (ps : List (List Char)), encodeElems xs = some ps →
    ps = xs.map textOf ∧ ∀ x ∈ xs, (encode x).isSome = true
  | [], ps, h => by simp [encodeElems] at h; subst h; simp
  | x :: xs, ps, h => by
    unfold encodeElems at h
    cases hx : encode x with
    | none => simp [hx] at h
    | some a =>
      cases hr : encodeElems xs with
      | none => simp [hx, hr] at h
      | some r =>
        simp [hx, hr] at h
        subst h
        obtain ⟨e, all⟩ := encodeElems_inv xs r hr
        refine ⟨by simp [textOf, hx, e], ?_⟩
        intro y hy
        rcases List.mem_cons.1 hy with rfl | hy
        · simp [hx]
        · exact all y hy

theorem encodeElems_of_all : ∀ (xs : List JV), (∀ x ∈ xs, (encode x).isSome = true) →
    encodeElems xs = some (xs.map textOf)
  | [], _ => by simp [encodeElems]
  | x :: xs, h => by
    unfold encodeElems
    obtain ⟨a, ha⟩ := Option.isSome_iff_exists.1 (h x (by simp))
    rw [ha, encodeElems_of_all xs (fun y hy => h y (by simp [hy]))]
    simp [textOf, ha]

theorem encodeMembers_inv : ∀ (ms : List (String × JV)) (kvs : List (String × List Char)),
    encodeMembers ms = some kvs → kvs = ms.map memText ∧ ∀ p ∈ ms, (encode p.2).isSome = true
  | [], kvs, h => by simp [encodeMembers] at h; subst h; simp
  | (k, v) :: ms, kvs, h => by
    unfold encodeMembers at h
    cases hx : encode v with
    | none => simp [hx] at h
    | some a =>
      cases hr : encodeMembers ms with
      | none => simp [hx, hr] at h
      | some r =>
        simp [hx, hr] at h
        subst h
        obtain ⟨e, all⟩ := encodeMembers_inv ms r hr
        refine ⟨by simp [memText, textOf, hx, e], ?_⟩
        intro y hy
        rcases List.mem_cons.1 hy with rfl | hy
        · simp [hx]
        · exact all y hy

theorem encodeMembers_of_all : ∀ (ms : List (String × JV)), (∀ p ∈ ms, (encode p.2).isSome = true) →
    encodeMembers ms = some (ms.map memText)
  | [], _ => by simp [encodeMembers]
  | (k, v) :: ms, h => by
    unfold encodeMembers
    obtain ⟨a, ha⟩ := Option.isSome_iff_exists.1 (h (k, v) (by simp))
    rw [ha, encodeMembers_of_all ms (fun y hy => h y (by simp [hy]))]
    simp [memText, textOf, ha]


/-! ### Normal form: object members in key order, at every depth -/

mutual
def norm : JV → JV
  | .null => .null
  | .bool b => .bool b
  | .int n => .int n
  | .str s => .str s
  | .arr xs => .arr (normAll xs)
  | .obj ms => .obj (sortByKey (normMembers ms))

def normAll : List JV → List JV
  | [] => []
  | v :: vs => norm v :: normAll vs

def normMembers : List (String × JV) → List (String × JV)
  | [] => []
  | (k, v) :: rest => (k, norm v) :: normMembers rest
end

theorem sortByKey_map_memText (ms : List (String × JV)) :
    (sortByKey ms).map memText = sortByKey (ms.map memText) := by
  unfold sortByKey
  apply List.map_mergeSort
  intro a _ b _
  rfl

/-- Sorting members before or after their values are written is the same. -/
theorem encodeMembers_sortByKey (ms : List (String × JV)) :
    encodeMembers (sortByKey ms) = (encodeMembers ms).map sortByKey := by
  by_cases hall : ∀ p ∈ ms, (encode p.2).isSome = true
  · have hs : ∀ p ∈ sortByKey ms, (encode p.2).isSome = true := by
      intro p hp
      exact hall p (by unfold sortByKey at hp; simpa using hp)
    rw [encodeMembers_of_all _ hs, encodeMembers_of_all _ hall, Option.map_some, sortByKey_map_memText]
  · have hn : encodeMembers ms = none := by
      cases h : encodeMembers ms with
      | none => rfl
      | some kvs => exact absurd (encodeMembers_inv ms kvs h).2 hall
    rw [hn, Option.map_none]
    cases h : encodeMembers (sortByKey ms) with
    | none => rfl
    | some kvs =>
      exfalso
      apply hall
      intro p hp
      exact (encodeMembers_inv _ kvs h).2 p (by unfold sortByKey; simpa using hp)

mutual
theorem encode_norm : ∀ v : JV, encode (norm v) = encode v
  | .null => rfl
  | .bool _ => rfl
  | .int _ => rfl
  | .str _ => rfl
  | .arr xs => by
    simp only [norm, encode]
    rw [encodeElems_norm xs]
  | .obj ms => by
    simp only [norm, encode]
    rw [encodeMembers_sortByKey, encodeMembers_norm ms]
    cases encodeMembers ms with
    | none => rfl
    | some kvs => simp [sortByKey_idempotent]

theorem encodeElems_norm : ∀ xs : List JV, encodeElems (normAll xs) = encodeElems xs
  | [] => rfl
  | x :: xs => by
    simp only [normAll, encodeElems]
    rw [encode_norm x, encodeElems_norm xs]

theorem encodeMembers_norm : ∀ ms : List (String × JV), encodeMembers (normMembers ms) = encodeMembers ms
  | [] => rfl
  | (k, v) :: ms => by
    simp only [normMembers, encodeMembers]
    rw [encode_norm v, encodeMembers_norm ms]
end


/-! ### Unambiguity with remainders -/

/-- How the text of a value begins. -/
def HeadClass : JV → Char → Prop
  | .null, c => c = 'n'
  | .bool true, c => c = 't'
  | .bool false, c => c = 'f'
  | .int _, c => c = '-' ∨ c.isDigit = true
  | .str _, c => c = '"'
  | .arr _, c => c = '['
  | .obj _, c => c = '{'

theorem encode_head (v : JV) (t : List Char) (h : encode v = some t) :
    ∃ c cs, t = c :: cs ∧ HeadClass v c := by
  cases v with
  | null => simp [encode] at h; subst h; exact ⟨_, _, rfl, rfl⟩
  | bool b => cases b <;> (simp [encode] at h; subst h; exact ⟨_, _, rfl, rfl⟩)
  | int n =>
    unfold encode at h
    split at h
    · cases h
      cases n with
      | ofNat a =>
        obtain ⟨c, cs, hc⟩ := List.exists_cons_of_ne_nil (repr_ne_nil a)
        refine ⟨c, cs, by rw [encodeInt_ofNat, hc], Or.inr ?_⟩
        exact repr_digits a c (by rw [hc]; simp)
      | negSucc a => exact ⟨_, _, by rw [encodeInt_negSucc], Or.inl rfl⟩
    · simp at h
  | str s => simp [encode] at h; subst h; unfold encodeString; exact ⟨_, _, rfl, rfl⟩
  | arr xs =>
    simp only [encode, Option.map_eq_some_iff] at h
    obtain ⟨_, _, rfl⟩ := h
    exact ⟨_, _, rfl, rfl⟩
  | obj ms =>
    simp only [encode, Option.map_eq_some_iff] at h
    obtain ⟨_, _, rfl⟩ := h
    exact ⟨_, _, rfl, rfl⟩

theorem encode_head_not_close (v : JV) (t : List Char) (h : encode v = some t) :
    ∃ c cs, t = c :: cs ∧ c ≠ ']' ∧ c ≠ '}' ∧ c ≠ ',' := by
  obtain ⟨c, cs, rfl, hc⟩ := encode_head v t h
  refine ⟨c, cs, rfl, ?_⟩
  cases v with
  | null => simp [HeadClass] at hc; subst hc; decide
  | bool b => cases b <;> (simp [HeadClass] at hc; subst hc; decide)
  | int _ =>
    simp only [HeadClass] at hc
    rcases hc with rfl | hd
    · decide
    · refine ⟨?_, ?_, ?_⟩ <;> (intro h; subst h; simp at hd)
  | str _ => simp [HeadClass] at hc; subst hc; decide
  | arr _ => simp [HeadClass] at hc; subst hc; decide
  | obj _ => simp [HeadClass] at hc; subst hc; decide

theorem encode_isSome_eq (v : JV) (h : (encode v).isSome = true) : encode v = some (textOf v) := by
  obtain ⟨a, ha⟩ := Option.isSome_iff_exists.1 h
  simp [textOf, ha]

theorem joinComma_nil : joinComma [] = [] := rfl

theorem joinComma_single (p : List Char) : joinComma [p] = p := rfl

theorem joinComma_cons_cons (p q : List Char) (rest : List (List Char)) :
    joinComma (p :: q :: rest) = p ++ ',' :: joinComma (q :: rest) := rfl

theorem term_close (r : List Char) : Term (']' :: r) := Or.inr (Or.inr (Or.inl rfl))
theorem term_comma (r : List Char) : Term (',' :: r) := Or.inr (Or.inl rfl)
theorem term_brace (r : List Char) : Term ('}' :: r) := Or.inr (Or.inr (Or.inr rfl))


/-- The unambiguity of one value's text, as it is used for the parts of a container. -/
def Unamb (x : JV) : Prop :=
  ∀ (b : JV) (t1 t2 r1 r2 : List Char), encode x = some t1 → encode b = some t2 → Term r1 →
    Term r2 → t1 ++ r1 = t2 ++ r2 → norm x = norm b ∧ r1 = r2

/-- Array elements: the comma-separated texts of `xs` and `ys`, each closed by `]` and a
remainder, are equal only for the same elements and the same remainder. -/
theorem elems_unamb : ∀ (xs : List JV), (∀ x ∈ xs, Unamb x) →
    ∀ (ys : List JV) (r1 r2 : List Char), (∀ x ∈ xs, (encode x).isSome = true) →
      (∀ y ∈ ys, (encode y).isSome = true) →
      joinComma (xs.map textOf) ++ ']' :: r1 = joinComma (ys.map textOf) ++ ']' :: r2 →
      normAll xs = normAll ys ∧ r1 = r2
  | [], _, ys, r1, r2, _, hy, h => by
    simp only [List.map, joinComma_nil, List.nil_append] at h
    cases ys with
    | nil => simp only [List.map, joinComma_nil, List.nil_append] at h; simp at h; simp [normAll, h]
    | cons y ys' =>
      exfalso
      obtain ⟨c, cs, hc, h1, _, _⟩ := encode_head_not_close y (textOf y)
        (encode_isSome_eq y (hy y (by simp)))
      cases ys' with
      | nil =>
        simp only [List.map, joinComma_single] at h
        rw [hc] at h
        simp at h
        exact h1 h.1.symm
      | cons y2 ys2 =>
        simp only [List.map, joinComma_cons_cons] at h
        rw [hc] at h
        simp at h
        exact h1 h.1.symm
  | x :: xs', hx, ys, r1, r2, hxs, hys, h => by
    have hxe := encode_isSome_eq x (hxs x (by simp))
    obtain ⟨c, cs, hc, hnc, _, _⟩ := encode_head_not_close x (textOf x) hxe
    cases ys with
    | nil =>
      exfalso
      cases xs' with
      | nil =>
        simp only [List.map, joinComma_single, joinComma_nil, List.nil_append] at h
        rw [hc] at h
        simp at h
        exact hnc h.1
      | cons x2 xs2 =>
        simp only [List.map, joinComma_cons_cons, joinComma_nil, List.nil_append] at h
        rw [hc] at h
        simp at h
        exact hnc h.1
    | cons y ys' =>
      have hye := encode_isSome_eq y (hys y (by simp))
      have hxall : ∀ z ∈ xs', Unamb z := fun z hz => hx z (by simp [hz])
      have hxsall : ∀ z ∈ xs', (encode z).isSome = true := fun z hz => hxs z (by simp [hz])
      have hysall : ∀ z ∈ ys', (encode z).isSome = true := fun z hz => hys z (by simp [hz])
      cases xs' with
      | nil =>
        cases ys' with
        | nil =>
          simp only [List.map, joinComma_single] at h
          obtain ⟨hn, hr⟩ := hx x (by simp) y (textOf x) (textOf y) (']' :: r1) (']' :: r2) hxe hye
            (term_close _) (term_close _) (by simpa using h)
          simp only [List.cons.injEq, true_and] at hr
          exact ⟨by simp [normAll, hn], hr⟩
        | cons y2 ys2 =>
          exfalso
          simp only [List.map, joinComma_single, joinComma_cons_cons] at h
          obtain ⟨_, hr⟩ := hx x (by simp) y (textOf x) (textOf y) (']' :: r1)
            (',' :: (joinComma (textOf y2 :: ys2.map textOf) ++ ']' :: r2)) hxe hye (term_close _)
            (term_comma _) (by simpa using h)
          simp at hr
      | cons x2 xs2 =>
        cases ys' with
        | nil =>
          exfalso
          simp only [List.map, joinComma_single, joinComma_cons_cons] at h
          obtain ⟨_, hr⟩ := hx x (by simp) y (textOf x) (textOf y)
            (',' :: (joinComma (textOf x2 :: xs2.map textOf) ++ ']' :: r1)) (']' :: r2) hxe hye
            (term_comma _) (term_close _) (by simpa using h)
          simp at hr
        | cons y2 ys2 =>
          simp only [List.map, joinComma_cons_cons] at h
          obtain ⟨hn, hr⟩ := hx x (by simp) y (textOf x) (textOf y)
            (',' :: (joinComma (textOf x2 :: xs2.map textOf) ++ ']' :: r1))
            (',' :: (joinComma (textOf y2 :: ys2.map textOf) ++ ']' :: r2)) hxe hye
            (term_comma _) (term_comma _) (by simpa using h)
          simp only [List.cons.injEq, true_and] at hr
          have := elems_unamb (x2 :: xs2) hxall (y2 :: ys2) r1 r2 hxsall hysall
            (by simpa [List.map] using hr)
          have e := this.1
          simp only [normAll] at e ⊢
          exact ⟨by rw [hn, e], this.2⟩


theorem renderPair_head (kv : String × List Char) : ∃ cs, renderPair kv = '"' :: cs := by
  unfold renderPair encodeString
  exact ⟨_, rfl⟩

/-- One member: key and value are read back, and what follows. -/
theorem pair_unamb (p q : String × JV) (hp : Unamb p.2) (hpe : (encode p.2).isSome = true)
    (hqe : (encode q.2).isSome = true) (R1 R2 : List Char) (t1 : Term R1) (t2 : Term R2)
    (h : renderPair (memText p) ++ R1 = renderPair (memText q) ++ R2) :
    p.1 = q.1 ∧ norm p.2 = norm q.2 ∧ R1 = R2 := by
  unfold renderPair memText at h
  simp only [List.append_assoc, List.cons_append] at h
  obtain ⟨hk, h'⟩ := encodeString_unique p.1 q.1 _ _ (by simpa using h)
  simp only [List.cons.injEq, true_and, List.append_assoc] at h'
  obtain ⟨hn, hr⟩ := hp q.2 (textOf p.2) (textOf q.2) R1 R2 (encode_isSome_eq _ hpe)
    (encode_isSome_eq _ hqe) t1 t2 h'
  exact ⟨hk, hn, hr⟩

/-- Object members, in the order given. -/
theorem members_unamb : ∀ (xs : List (String × JV)), (∀ p ∈ xs, Unamb p.2) →
    ∀ (ys : List (String × JV)) (r1 r2 : List Char), (∀ p ∈ xs, (encode p.2).isSome = true) →
      (∀ q ∈ ys, (encode q.2).isSome = true) →
      joinComma (xs.map fun p => renderPair (memText p)) ++ '}' :: r1 =
        joinComma (ys.map fun p => renderPair (memText p)) ++ '}' :: r2 →
      normMembers xs = normMembers ys ∧ r1 = r2
  | [], _, ys, r1, r2, _, hy, h => by
    simp only [List.map, joinComma_nil, List.nil_append] at h
    cases ys with
    | nil => simp only [List.map, joinComma_nil, List.nil_append] at h; simp at h; simp [normMembers, h]
    | cons q ys' =>
      exfalso
      obtain ⟨cs, hcs⟩ := renderPair_head (memText q)
      cases ys' with
      | nil =>
        simp only [List.map, joinComma_single] at h
        rw [hcs] at h
        simp at h
      | cons q2 ys2 =>
        simp only [List.map, joinComma_cons_cons] at h
        rw [hcs] at h
        simp at h
  | p :: xs', hx, ys, r1, r2, hxs, hys, h => by
    cases ys with
    | nil =>
      exfalso
      obtain ⟨cs, hcs⟩ := renderPair_head (memText p)
      cases xs' with
      | nil =>
        simp only [List.map, joinComma_single, joinComma_nil, List.nil_append] at h
        rw [hcs] at h
        simp at h
      | cons x2 xs2 =>
        simp only [List.map, joinComma_cons_cons, joinComma_nil, List.nil_append] at h
        rw [hcs] at h
        simp at h
    | cons q ys' =>
      have hpe := hxs p (by simp)
      have hqe := hys q (by simp)
      have hxall : ∀ z ∈ xs', Unamb z.2 := fun z hz => hx z (by simp [hz])
      have hxsall : ∀ z ∈ xs', (encode z.2).isSome = true := fun z hz => hxs z (by simp [hz])
      have hysall : ∀ z ∈ ys', (encode z.2).isSome = true := fun z hz => hys z (by simp [hz])
      cases xs' with
      | nil =>
        cases ys' with
        | nil =>
          simp only [List.map, joinComma_single] at h
          obtain ⟨hk, hn, hr⟩ := pair_unamb p q (hx p (by simp)) hpe hqe ('}' :: r1) ('}' :: r2)
            (term_brace _) (term_brace _) h
          simp only [List.cons.injEq, true_and] at hr
          obtain ⟨k, v⟩ := p
          obtain ⟨k', v'⟩ := q
          simp only at hk hn
          exact ⟨by simp [normMembers, hk, hn], hr⟩
        | cons y2 ys2 =>
          exfalso
          simp only [List.map, joinComma_single, joinComma_cons_cons] at h
          obtain ⟨_, _, hr⟩ := pair_unamb p q (hx p (by simp)) hpe hqe ('}' :: r1)
            (',' :: (joinComma (renderPair (memText y2) :: ys2.map fun p => renderPair (memText p)) ++ '}' :: r2))
            (term_brace _) (term_comma _) (by simpa using h)
          simp at hr
      | cons x2 xs2 =>
        cases ys' with
        | nil =>
          exfalso
          simp only [List.map, joinComma_single, joinComma_cons_cons] at h
          obtain ⟨_, _, hr⟩ := pair_unamb p q (hx p (by simp)) hpe hqe
            (',' :: (joinComma (renderPair (memText x2) :: xs2.map fun p => renderPair (memText p)) ++ '}' :: r1))
            ('}' :: r2) (term_comma _) (term_brace _) (by simpa using h)
          simp at hr
        | cons y2 ys2 =>
          simp only [List.map, joinComma_cons_cons] at h
          obtain ⟨hk, hn, hr⟩ := pair_unamb p q (hx p (by simp)) hpe hqe
            (',' :: (joinComma (renderPair (memText x2) :: xs2.map fun p => renderPair (memText p)) ++ '}' :: r1))
            (',' :: (joinComma (renderPair (memText y2) :: ys2.map fun p => renderPair (memText p)) ++ '}' :: r2))
            (term_comma _) (term_comma _) (by simpa using h)
          simp only [List.cons.injEq, true_and] at hr
          have := members_unamb (x2 :: xs2) hxall (y2 :: ys2) r1 r2 hxsall hysall
            (by simpa [List.map] using hr)
          obtain ⟨k, v⟩ := p
          obtain ⟨k', v'⟩ := q
          simp only at hk hn
          have e := this.1
          simp only [normMembers] at e ⊢
          exact ⟨by rw [hk, hn, e], this.2⟩


theorem encode_arr_text (xs : List JV) (t : List Char) (h : encode (.arr xs) = some t) :
    t = '[' :: (joinComma (xs.map textOf) ++ [']']) ∧ ∀ x ∈ xs, (encode x).isSome = true := by
  simp only [encode, Option.map_eq_some_iff] at h
  obtain ⟨ps, hps, rfl⟩ := h
  obtain ⟨e, all⟩ := encodeElems_inv xs ps hps
  exact ⟨by rw [e], all⟩

theorem encode_obj_text (ms : List (String × JV)) (t : List Char) (h : encode (.obj ms) = some t) :
    t = '{' :: (joinComma ((sortByKey ms).map fun p => renderPair (memText p)) ++ ['}']) ∧
      ∀ p ∈ ms, (encode p.2).isSome = true := by
  simp only [encode, Option.map_eq_some_iff] at h
  obtain ⟨kvs, hkvs, rfl⟩ := h
  obtain ⟨e, all⟩ := encodeMembers_inv ms kvs hkvs
  refine ⟨?_, all⟩
  rw [e, ← sortByKey_map_memText, List.map_map]
  rfl

theorem normMembers_eq_map (l : List (String × JV)) :
    normMembers l = l.map fun p => (p.1, norm p.2) := by
  induction l with
  | nil => rfl
  | cons p rest ih => obtain ⟨k, v⟩ := p; simp [normMembers, ih]

theorem normMembers_sortByKey (l : List (String × JV)) :
    normMembers (sortByKey l) = sortByKey (normMembers l) := by
  rw [normMembers_eq_map, normMembers_eq_map]
  unfold sortByKey
  apply List.map_mergeSort
  intro a _ b _
  rfl

theorem encode_lit (v : JV) (t : List Char) (word : List Char)
    (h : encode v = some t) (hv : (v = .null ∧ word = ['n', 'u', 'l', 'l']) ∨
      (v = .bool true ∧ word = ['t', 'r', 'u', 'e']) ∨ (v = .bool false ∧ word = ['f', 'a', 'l', 's', 'e'])) :
    t = word := by
  rcases hv with ⟨rfl, rfl⟩ | ⟨rfl, rfl⟩ | ⟨rfl, rfl⟩ <;> simp [encode] at h <;> exact h.symm

/-- Every value's text is read back, for every remainder at a delimiter. -/
theorem unamb_of_size : ∀ (n : Nat) (a : JV), sizeOf a ≤ n → Unamb a := by
  intro n
  induction n with
  | zero =>
    intro a h
    exfalso
    cases a <;> simp at h
  | succ n ih =>
    intro a hsz b t1 t2 r1 r2 h1 h2 hr1 hr2 h
    obtain ⟨c1, cs1, e1, k1⟩ := encode_head a t1 h1
    obtain ⟨c2, cs2, e2, k2⟩ := encode_head b t2 h2
    have hc : c1 = c2 := by
      rw [e1, e2] at h
      simp only [List.cons_append, List.cons.injEq] at h
      exact h.1
    subst hc
    rcases a with _ | ⟨_ | _⟩ | n' | s' | xs | ms <;>
    rcases b with _ | ⟨_ | _⟩ | m' | s'' | ys | ns <;> simp only [HeadClass] at k1 k2 <;>
      first
      | (exfalso; clear h h1 h2 e1 e2 hsz hr1 hr2 ih; rcases k1 with k1 | k1 <;> (try rcases k2 with k2 | k2) <;> simp_all; done)
      | (exfalso; clear h h1 h2 e1 e2 hsz hr1 hr2 ih; simp_all; done)
      | skip
    · -- null, null
      have a1 := encode_lit _ _ ['n', 'u', 'l', 'l'] h1 (Or.inl ⟨rfl, rfl⟩)
      have a2 := encode_lit _ _ ['n', 'u', 'l', 'l'] h2 (Or.inl ⟨rfl, rfl⟩)
      subst a1; subst a2
      exact ⟨rfl, List.append_cancel_left h⟩
    · -- false, false
      have a1 := encode_lit _ _ ['f', 'a', 'l', 's', 'e'] h1 (Or.inr (Or.inr ⟨rfl, rfl⟩))
      have a2 := encode_lit _ _ ['f', 'a', 'l', 's', 'e'] h2 (Or.inr (Or.inr ⟨rfl, rfl⟩))
      subst a1; subst a2
      exact ⟨rfl, List.append_cancel_left h⟩
    · -- true, true
      have a1 := encode_lit _ _ ['t', 'r', 'u', 'e'] h1 (Or.inr (Or.inl ⟨rfl, rfl⟩))
      have a2 := encode_lit _ _ ['t', 'r', 'u', 'e'] h2 (Or.inr (Or.inl ⟨rfl, rfl⟩))
      subst a1; subst a2
      exact ⟨rfl, List.append_cancel_left h⟩
    · -- int, int
      have a1 : t1 = encodeInt n' := by
        unfold encode at h1; split at h1
        · exact (Option.some.inj h1).symm
        · simp at h1
      have a2 : t2 = encodeInt m' := by
        unfold encode at h2; split at h2
        · exact (Option.some.inj h2).symm
        · simp at h2
      subst a1; subst a2
      obtain ⟨hn, hr⟩ := encodeInt_unique n' m' r1 r2 hr1 hr2 h
      exact ⟨by rw [hn], hr⟩
    · -- string, string
      have a1 : t1 = encodeString s' := by simpa [encode] using h1.symm
      have a2 : t2 = encodeString s'' := by simpa [encode] using h2.symm
      subst a1; subst a2
      obtain ⟨hs, hr⟩ := encodeString_unique s' s'' r1 r2 h
      exact ⟨by rw [hs], hr⟩
    · -- array, array
      obtain ⟨a1, all1⟩ := encode_arr_text xs t1 h1
      obtain ⟨a2, all2⟩ := encode_arr_text ys t2 h2
      subst a1; subst a2
      have hsub : ∀ x ∈ xs, Unamb x := by
        intro x hx
        apply ih
        have := List.sizeOf_lt_of_mem hx
        simp at hsz
        omega
      simp only [List.cons_append, List.cons.injEq, true_and, List.append_assoc, List.singleton_append] at h
      obtain ⟨hn, hr⟩ := elems_unamb xs hsub ys r1 r2 all1 all2 h
      exact ⟨by simp only [norm]; rw [hn], hr⟩
    · -- object, object
      obtain ⟨a1, all1⟩ := encode_obj_text ms t1 h1
      obtain ⟨a2, all2⟩ := encode_obj_text ns t2 h2
      subst a1; subst a2
      have hsub : ∀ p ∈ sortByKey ms, Unamb p.2 := by
        intro p hp
        apply ih
        have hp' : p ∈ ms := by unfold sortByKey at hp; simpa using hp
        have h1 := List.sizeOf_lt_of_mem hp'
        have h2 : sizeOf p.2 < sizeOf p := by obtain ⟨k, v⟩ := p; simp; omega
        simp at hsz
        omega
      have all1' : ∀ p ∈ sortByKey ms, (encode p.2).isSome = true := fun p hp =>
        all1 p (by unfold sortByKey at hp; simpa using hp)
      have all2' : ∀ p ∈ sortByKey ns, (encode p.2).isSome = true := fun p hp =>
        all2 p (by unfold sortByKey at hp; simpa using hp)
      simp only [List.cons_append, List.cons.injEq, true_and, List.append_assoc, List.singleton_append] at h
      obtain ⟨hn, hr⟩ := members_unamb (sortByKey ms) hsub (sortByKey ns) r1 r2 all1' all2' h
      refine ⟨?_, hr⟩
      simp only [norm]
      rw [← normMembers_sortByKey, ← normMembers_sortByKey, hn]


/-! ### The key order: UTF-16 code units, a strict total order on strings -/

theorem unitsOf_ne_nil (c : Char) : unitsOf c ≠ [] := by
  unfold unitsOf; dsimp only; split <;> simp

theorem char_not_surrogate (c : Char) : c.toNat < 0xD800 ∨ 0xDFFF < c.toNat := by
  have h := c.valid
  unfold UInt32.isValidChar at h
  unfold Nat.isValidChar at h
  show c.val.toNat < 0xD800 ∨ 0xDFFF < c.val.toNat
  rcases h with h | ⟨h, _⟩
  · exact Or.inl h
  · exact Or.inr h

theorem char_lt_max (c : Char) : c.toNat < 0x110000 := by
  have h := c.valid
  unfold UInt32.isValidChar at h
  unfold Nat.isValidChar at h
  show c.val.toNat < 0x110000
  omega

theorem unitsOf_prefix_free (c d : Char) (X Y : List Nat) (h : unitsOf c ++ X = unitsOf d ++ Y) :
    c = d ∧ X = Y := by
  have hc := char_not_surrogate c
  have hd := char_not_surrogate d
  have mc := char_lt_max c
  have md := char_lt_max d
  unfold unitsOf at h
  by_cases h1 : c.toNat < 0x10000 <;> by_cases h2 : d.toNat < 0x10000 <;> simp [h1, h2] at h
  · exact ⟨Char.toNat_inj.1 h.1, h.2⟩
  · omega
  · omega
  · obtain ⟨e1, e2, e3⟩ := h
    refine ⟨Char.toNat_inj.1 (by omega), e3⟩

theorem utf16_flatMap_inj : ∀ (cs ds : List Char), cs.flatMap unitsOf = ds.flatMap unitsOf → cs = ds
  | [], [], _ => rfl
  | [], d :: ds, h => by
    simp only [List.flatMap_nil, List.flatMap_cons] at h
    exact absurd h.symm (by
      intro h'; exact unitsOf_ne_nil d (List.append_eq_nil_iff.1 h').1)
  | c :: cs, [], h => by
    simp only [List.flatMap_nil, List.flatMap_cons] at h
    exact absurd h (by
      intro h'; exact unitsOf_ne_nil c (List.append_eq_nil_iff.1 h').1)
  | c :: cs, d :: ds, h => by
    simp only [List.flatMap_cons] at h
    obtain ⟨hcd, hrest⟩ := unitsOf_prefix_free c d _ _ h
    subst hcd
    rw [utf16_flatMap_inj cs ds hrest]

theorem utf16_injective (a b : String) (h : utf16 a = utf16 b) : a = b :=
  String.ext (utf16_flatMap_inj _ _ h)

theorem keyLt_irrefl (a : String) : keyLt a a = false := unitsLt_irrefl _

theorem keyLt_trichotomy (a b : String) : keyLt a b = true ∨ a = b ∨ keyLt b a = true := by
  rcases unitsLt_trichotomy (utf16 a) (utf16 b) with h | h | h
  · exact Or.inl h
  · exact Or.inr (Or.inl (utf16_injective a b h))
  · exact Or.inr (Or.inr h)

/-- A supplementary-plane character sorts below U+E000 under UTF-16 code units, where
by code point it sorts above: the order is not the code-point or the UTF-8 order. -/
theorem key_order_is_utf16 :
    keyLt (String.singleton (Char.ofNat 0x10000)) (String.singleton (Char.ofNat 0xE000)) = true ∧
      keyLt (String.singleton (Char.ofNat 0xE000)) (String.singleton (Char.ofNat 0x10000)) = false := by
  decide

/-! ### Members in any order -/

theorem inj_of_nodup_map {f : α → β} : ∀ {l : List α}, (l.map f).Nodup → ∀ {a b}, a ∈ l → b ∈ l →
    f a = f b → a = b
  | [], _, _, _, ha, _, _ => by simp at ha
  | x :: xs, hnd, a, b, ha, hb, hab => by
    rw [List.map_cons, List.nodup_cons] at hnd
    rcases List.mem_cons.1 ha with rfl | ha'
    · rcases List.mem_cons.1 hb with rfl | hb'
      · rfl
      · exact absurd (hab ▸ List.mem_map_of_mem hb') hnd.1
    · rcases List.mem_cons.1 hb with rfl | hb'
      · exact absurd (hab ▸ List.mem_map_of_mem ha') hnd.1
      · exact inj_of_nodup_map hnd.2 ha' hb' hab

theorem keyLe_antisymm (a b : String × α) (h1 : keyLe a b = true) (h2 : keyLe b a = true) :
    a.1 = b.1 := by
  unfold keyLe at h1 h2
  simp only [Bool.not_eq_true'] at h1 h2
  rcases keyLt_trichotomy a.1 b.1 with h | h | h
  · rw [h] at h2; cases h2
  · exact h
  · rw [h] at h1; cases h1

/-- With distinct keys, the members of an object in any order sort to one list. -/
theorem sortByKey_perm_unique (ms ns : List (String × α)) (hperm : ms.Perm ns)
    (hnd : (ms.map (·.1)).Nodup) : sortByKey ms = sortByKey ns := by
  unfold sortByKey
  have p1 : (ms.mergeSort fun a b => !keyLt b.1 a.1).Perm ms := List.mergeSort_perm _ _
  have p2 : (ns.mergeSort fun a b => !keyLt b.1 a.1).Perm ns := List.mergeSort_perm _ _
  apply List.Perm.eq_of_pairwise (le := fun a b => keyLe a b = true)
  · intro a b ha hb hab hba
    have ha' : a ∈ ms := p1.mem_iff.1 ha
    have hb' : b ∈ ms := hperm.mem_iff.2 (p2.mem_iff.1 hb)
    exact inj_of_nodup_map hnd ha' hb' (keyLe_antisymm a b hab hba)
  · exact List.pairwise_mergeSort (fun a b c => keyLe_trans a b c) (fun a b => keyLe_total a b) ms
  · exact List.pairwise_mergeSort (fun a b c => keyLe_trans a b c) (fun a b => keyLe_total a b) ns
  · exact p1.trans (hperm.trans p2.symm)


/-! ### The unique-representation theorems -/

/-- The integer domain of the encoder is exactly ±(2^53 − 1); inside it the text is the
decimal numeral. -/
theorem encode_int_domain (n : Int) :
    (encode (.int n)).isSome = true ↔ -safeMax ≤ n ∧ n ≤ safeMax := by
  unfold encode
  by_cases h : -safeMax ≤ n ∧ n ≤ safeMax <;> simp [h]

theorem encode_int_text (n : Int) (h : -safeMax ≤ n ∧ n ≤ safeMax) :
    encode (.int n) = some (toString n).toList := by
  unfold encode
  simp [h, encodeInt]

/-- The text of a value determines its normal form: two values with the same text are
the same value up to the order of object members. -/
theorem encode_determines_value (a b : JV) (t : List Char) (h1 : encode a = some t)
    (h2 : encode b = some t) : norm a = norm b :=
  (unamb_of_size _ a (Nat.le_refl _) b t t [] [] h1 h2 (Or.inl rfl) (Or.inl rfl) rfl).1

/-- Unique representation: for a value that can be written, two values have one text
exactly when they have one normal form. -/
theorem encode_eq_iff_norm_eq (a b : JV) (ha : (encode a).isSome = true) :
    encode a = encode b ↔ norm a = norm b := by
  constructor
  · intro h
    obtain ⟨t, ht⟩ := Option.isSome_iff_exists.1 ha
    exact encode_determines_value a b t ht (by rw [← h, ht])
  · intro h
    rw [← encode_norm a, ← encode_norm b, h]

/-- Members in another order give the same text when the keys are distinct. -/
theorem encode_member_order_invariant (ms ns : List (String × JV)) (hperm : ms.Perm ns)
    (hnd : (ms.map (·.1)).Nodup) : encode (.obj ms) = encode (.obj ns) := by
  rw [← encode_norm (.obj ms), ← encode_norm (.obj ns)]
  simp only [norm]
  congr 2
  apply sortByKey_perm_unique
  · rw [normMembers_eq_map, normMembers_eq_map]
    exact hperm.map _
  · rw [normMembers_eq_map, List.map_map]
    simpa [Function.comp_def] using hnd

end Aincrad.Content.Canon
