/-!
The bounded decoder of pack bodies, as an accounting machine over the calls a decoder makes.

The production decoder wraps every `serde` call of a postcard deserializer. This model
keeps only what the wrapper charges, and when:

* a call begins (`enter`) and returns (`leave`): the depth of active calls;
* a sequence, map, struct, tuple or fixed array presents its elements (`open_`, `close`);
* each element, map key or field is about to be built (`item`): one item charged against
  the container and against the total, *before* the element's own calls begin;
* a text or byte buffer is presented (`bytes n`): `n` string bytes charged before the
  destination string is allocated.

Sequence size hints do not exist in this model: the cost of a sequence is a function of
the elements actually presented. Options, newtypes and enum variants are calls that
contain a call: they cost depth only (`wrap_costs_depth_only`). That reading is what the
code does; the format document words it as charging them, which is recorded as an
observed clause of the profile.
-/

namespace Aincrad.Content.Decode

structure Limits where
  container : Nat
  total : Nat
  strings : Nat
  depth : Nat

/-- The finite limits used when decoding release pack bodies. -/
def releaseLimits : Limits := ⟨65536, 2000000, 67108864, 128⟩

inductive LimitKind where
  | containerItems | totalItems | stringBytes | depth
  deriving DecidableEq, Repr

inductive Ev where
  | enter | leave | open_ | close | item
  | bytes (n : Nat)
  deriving DecidableEq, Repr

/-- The budget and the position in the value being decoded. `counts` holds the items of
each open container, innermost first. -/
structure St where
  depth : Nat := 0
  total : Nat := 0
  strings : Nat := 0
  counts : List Nat := []
  deriving DecidableEq, Repr

/-- One charge. The container limit is tested before the total limit; an element outside
every container cannot be produced by a decoder and is refused. -/
def step (L : Limits) (s : St) : Ev → Except LimitKind St
  | .enter =>
    if s.depth ≥ L.depth then .error .depth else .ok { s with depth := s.depth + 1 }
  | .leave => .ok { s with depth := s.depth - 1 }
  | .open_ => .ok { s with counts := 0 :: s.counts }
  | .close => .ok { s with counts := s.counts.drop 1 }
  | .item =>
    match s.counts with
    | [] => .error .containerItems
    | c :: rest =>
      if c ≥ L.container then .error .containerItems
      else if s.total ≥ L.total then .error .totalItems
      else .ok { s with total := s.total + 1, counts := (c + 1) :: rest }
  | .bytes n =>
    if n > L.strings - s.strings then .error .stringBytes
    else .ok { s with strings := s.strings + n }

/-- A decode: the first failure is the result and nothing after it runs. -/
def run (L : Limits) : St → List Ev → Except LimitKind St
  | s, [] => .ok s
  | s, e :: es => step L s e >>= fun s' => run L s' es

def itemsOf (evs : List Ev) : Nat := (evs.filter (· == Ev.item)).length

def bytesOf : List Ev → Nat
  | [] => 0
  | .bytes n :: es => n + bytesOf es
  | _ :: es => bytesOf es

@[simp] theorem itemsOf_nil : itemsOf [] = 0 := rfl

theorem itemsOf_cons (e : Ev) (es : List Ev) :
    itemsOf (e :: es) = (if e = Ev.item then 1 else 0) + itemsOf es := by
  unfold itemsOf
  cases e <;> simp [List.filter_cons] <;> omega

theorem run_append (L : Limits) (s : St) (a b : List Ev) :
    run L s (a ++ b) = run L s a >>= fun s' => run L s' b := by
  induction a generalizing s with
  | nil => simp [run, bind, Except.bind]
  | cons e es ih =>
    simp only [List.cons_append, run]
    cases h : step L s e with
    | error _ => simp [bind, Except.bind]
    | ok s1 => simp [bind, Except.bind, ih]

/-! ### Charges are exact and bounded -/

theorem step_total (L : Limits) (s s' : St) (e : Ev) (h : step L s e = .ok s') :
    s'.total = s.total + (if e = Ev.item then 1 else 0) := by
  cases e with
  | enter => simp only [step] at h; split at h <;> simp at h; subst h; simp
  | leave => simp only [step] at h; cases h; simp
  | open_ => simp only [step] at h; cases h; simp
  | close => simp only [step] at h; cases h; simp
  | bytes n => simp only [step] at h; split at h <;> simp at h; subst h; simp
  | item =>
    simp only [step] at h
    split at h
    · simp at h
    · split at h
      · simp at h
      · split at h
        · simp at h
        · cases h; simp

theorem step_strings (L : Limits) (s s' : St) (e : Ev) (h : step L s e = .ok s') :
    s'.strings = s.strings + (match e with | .bytes n => n | _ => 0) := by
  cases e with
  | enter => simp only [step] at h; split at h <;> simp at h; subst h; simp
  | leave => simp only [step] at h; cases h; simp
  | open_ => simp only [step] at h; cases h; simp
  | close => simp only [step] at h; cases h; simp
  | bytes n => simp only [step] at h; split at h <;> simp at h; subst h; simp
  | item =>
    simp only [step] at h
    split at h
    · simp at h
    · split at h
      · simp at h
      · split at h
        · simp at h
        · cases h; simp

/-- A decode that is accepted charged exactly the items and string bytes it presented. -/
theorem run_exact (L : Limits) (evs : List Ev) (s s' : St) (h : run L s evs = .ok s') :
    s'.total = s.total + itemsOf evs ∧ s'.strings = s.strings + bytesOf evs := by
  induction evs generalizing s with
  | nil => simp [run] at h; subst h; simp [bytesOf]
  | cons e es ih =>
    simp only [run] at h
    cases hs : step L s e with
    | error _ => simp [hs, bind, Except.bind] at h
    | ok s1 =>
      simp [hs, bind, Except.bind] at h
      have := ih s1 h
      have ht := step_total L s s1 e hs
      have hb := step_strings L s s1 e hs
      rw [itemsOf_cons]
      cases e <;> simp_all [bytesOf] <;> omega


/-! ### Bounds hold for every accepted decode -/

/-- The limits are never exceeded by a state the machine reaches. -/
def Inv (L : Limits) (s : St) : Prop :=
  s.total ≤ L.total ∧ s.strings ≤ L.strings ∧ s.depth ≤ L.depth ∧ ∀ c ∈ s.counts, c ≤ L.container

theorem inv_initial (L : Limits) : Inv L {} := by
  simp [Inv]

theorem step_inv (L : Limits) (s s' : St) (e : Ev) (hi : Inv L s) (h : step L s e = .ok s') :
    Inv L s' := by
  obtain ⟨ht, hs, hd, hc⟩ := hi
  cases e with
  | enter =>
    simp only [step] at h; split at h
    · simp at h
    · cases h; refine ⟨ht, hs, ?_, hc⟩; simp only; omega
  | leave => simp only [step] at h; cases h; exact ⟨ht, hs, by simp only; omega, hc⟩
  | open_ =>
    simp only [step] at h; cases h
    refine ⟨ht, hs, hd, ?_⟩
    intro c hc'
    simp only [List.mem_cons] at hc'
    rcases hc' with rfl | hc'
    · exact Nat.zero_le _
    · exact hc c hc'
  | close =>
    simp only [step] at h; cases h
    exact ⟨ht, hs, hd, fun c hc' => hc c (List.mem_of_mem_drop hc')⟩
  | bytes n =>
    simp only [step] at h; split at h
    · simp at h
    · cases h; refine ⟨ht, ?_, hd, hc⟩; simp only; omega
  | item =>
    simp only [step] at h
    split at h
    · simp at h
    · rename_i c rest hcs
      split at h
      · simp at h
      · split at h
        · simp at h
        · rename_i h1 h2
          cases h
          refine ⟨by simp only; omega, hs, hd, ?_⟩
          intro x hx
          simp only [List.mem_cons] at hx
          rcases hx with rfl | hx
          · omega
          · exact hc x (by rw [hcs]; exact List.mem_cons_of_mem _ hx)

theorem run_inv (L : Limits) (evs : List Ev) (s s' : St) (hi : Inv L s)
    (h : run L s evs = .ok s') : Inv L s' := by
  induction evs generalizing s with
  | nil => simp [run] at h; subst h; exact hi
  | cons e es ih =>
    simp only [run] at h
    cases hs : step L s e with
    | error _ => simp [hs, bind, Except.bind] at h
    | ok s1 =>
      simp [hs, bind, Except.bind] at h
      exact ih s1 (step_inv L s s1 e hi hs) h

/-- An accepted decode of a whole value stayed inside every limit. -/
theorem accepted_within_limits (L : Limits) (evs : List Ev) (s : St) (h : run L {} evs = .ok s) :
    s.total ≤ L.total ∧ s.strings ≤ L.strings ∧ s.depth ≤ L.depth ∧ (∀ c ∈ s.counts, c ≤ L.container) :=
  run_inv L evs {} s (inv_initial L) h

/-- The first failure ends the decode: later events are never run. -/
theorem run_failure_is_final (L : Limits) (s : St) (a b : List Ev) (k : LimitKind)
    (h : run L s a = .error k) : run L s (a ++ b) = .error k := by
  rw [run_append, h]; rfl

/-! ### Elements are charged by their number, not their size -/

/-- Presenting `n` elements of no encoded size, inside a sequence call. -/
def zeroElems (n : Nat) : List Ev := (List.replicate n [Ev.item, Ev.enter, Ev.leave]).flatten

def zeroSeq (n : Nat) : List Ev := [Ev.enter, Ev.open_] ++ zeroElems n ++ [Ev.close, Ev.leave]

theorem itemsOf_zeroElems (n : Nat) : itemsOf (zeroElems n) = n := by
  induction n with
  | zero => rfl
  | succ n ih =>
    simp only [zeroElems, List.replicate_succ, List.flatten_cons] at ih ⊢
    unfold itemsOf at ih ⊢
    simp

theorem bytesOf_append (a b : List Ev) : bytesOf (a ++ b) = bytesOf a + bytesOf b := by
  induction a with
  | nil => simp [bytesOf]
  | cons e es ih => cases e <;> simp [bytesOf, ih] <;> omega

theorem bytesOf_zeroElems (n : Nat) : bytesOf (zeroElems n) = 0 := by
  induction n with
  | zero => rfl
  | succ n ih =>
    simp only [zeroElems, List.replicate_succ, List.flatten_cons] at ih ⊢
    simp [bytesOf, ih]


theorem zeroElems_succ (k : Nat) :
    zeroElems (k + 1) = Ev.item :: Ev.enter :: Ev.leave :: zeroElems k := by
  simp [zeroElems, List.replicate_succ]

theorem step_item_container (L : Limits) (d t x c : Nat) (r : List Nat) (h : L.container ≤ c) :
    step L ⟨d, t, x, c :: r⟩ .item = .error .containerItems := by
  simp [step, h]

theorem step_item_total (L : Limits) (d t x c : Nat) (r : List Nat) (h1 : c < L.container)
    (h2 : L.total ≤ t) : step L ⟨d, t, x, c :: r⟩ .item = .error .totalItems := by
  simp [step, show ¬ (L.container ≤ c) by omega, h2]

theorem step_item_ok (L : Limits) (d t x c : Nat) (r : List Nat) (h1 : c < L.container)
    (h2 : t < L.total) : step L ⟨d, t, x, c :: r⟩ .item = .ok ⟨d, t + 1, x, (c + 1) :: r⟩ := by
  simp [step, show ¬ (L.container ≤ c) by omega, show ¬ (L.total ≤ t) by omega]

theorem step_enter_ok (L : Limits) (d t x : Nat) (cs : List Nat) (h : d < L.depth) :
    step L ⟨d, t, x, cs⟩ .enter = .ok ⟨d + 1, t, x, cs⟩ := by
  simp [step, show ¬ (L.depth ≤ d) by omega]

theorem step_leave (L : Limits) (d t x : Nat) (cs : List Nat) :
    step L ⟨d + 1, t, x, cs⟩ .leave = .ok ⟨d, t, x, cs⟩ := by
  simp [step]

/-- Running `k` zero-size elements inside a container that already holds `c` items and
a decode that has charged `t` in total: all are admitted exactly when both limits
allow `k` more, and otherwise the first refused element names the limit it met. -/
theorem zeroElems_run (L : Limits) (d x : Nat) (r : List Nat) (hd : d < L.depth) (k : Nat) :
    ∀ (c t : Nat), c ≤ L.container → t ≤ L.total →
      run L ⟨d, t, x, c :: r⟩ (zeroElems k) =
        if c + k ≤ L.container ∧ t + k ≤ L.total then .ok ⟨d, t + k, x, (c + k) :: r⟩
        else .error (if L.container - c ≤ L.total - t then .containerItems else .totalItems) := by
  induction k with
  | zero =>
    intro c t hc ht
    simp [zeroElems, run, hc, ht]
  | succ k ih =>
    intro c t hc ht
    rw [zeroElems_succ]
    by_cases h1 : L.container ≤ c
    · have hn : ¬ (c + (k + 1) ≤ L.container ∧ t + (k + 1) ≤ L.total) := by omega
      have hk : L.container - c ≤ L.total - t := by omega
      rw [if_neg hn, if_pos hk]
      simp [run, step_item_container L d t x c r h1, bind, Except.bind]
    · by_cases h2 : L.total ≤ t
      · have hn : ¬ (c + (k + 1) ≤ L.container ∧ t + (k + 1) ≤ L.total) := by omega
        have hk : ¬ (L.container - c ≤ L.total - t) := by omega
        rw [if_neg hn, if_neg hk]
        simp [run, step_item_total L d t x c r (by omega) h2, bind, Except.bind]
      · have hk := ih (c + 1) (t + 1) (by omega) (by omega)
        simp only [run, step_item_ok L d t x c r (by omega) (by omega), step_enter_ok L d (t + 1) x _ hd,
          step_leave, bind, Except.bind]
        rw [hk]
        have e1 : c + 1 + k = c + (k + 1) := by omega
        have e2 : t + 1 + k = t + (k + 1) := by omega
        have e3 : L.container - (c + 1) ≤ L.total - (t + 1) ↔ L.container - c ≤ L.total - t := by omega
        simp only [e1, e2, e3]

/-- A sequence of `n` zero-size elements decoded after `t` items were already charged
(by earlier packs sharing the budget), with room for two calls of depth. -/
theorem zeroSeq_run_from (L : Limits) (hd : 2 ≤ L.depth) (n t x : Nat) (ht : t ≤ L.total) :
    run L ⟨0, t, x, []⟩ (zeroSeq n) =
      if n ≤ L.container ∧ t + n ≤ L.total then .ok ⟨0, t + n, x, []⟩
      else .error (if L.container ≤ L.total - t then .containerItems else .totalItems) := by
  have hr := zeroElems_run L 1 x [] (by omega) n 0 t (Nat.zero_le _) ht
  have hs : run L ⟨0, t, x, []⟩ (zeroSeq n) =
      run L ⟨1, t, x, [0]⟩ (zeroElems n ++ [Ev.close, Ev.leave]) := by
    simp [zeroSeq, run, step, show ¬ (L.depth ≤ 0) by omega, bind, Except.bind]
  rw [hs, run_append, hr]
  by_cases h : n ≤ L.container ∧ t + n ≤ L.total
  · simp [h, run, step, bind, Except.bind]
  · simp [h, bind, Except.bind]

theorem zeroSeq_run (L : Limits) (hd : 2 ≤ L.depth) (n : Nat) :
    run L {} (zeroSeq n) =
      if n ≤ L.container ∧ n ≤ L.total then .ok { total := n }
      else .error (if L.container ≤ L.total then .containerItems else .totalItems) := by
  have := zeroSeq_run_from L hd n 0 0 (Nat.zero_le _)
  simpa using this

/-- A claimed or actual element count above the container limit is refused whatever
the elements weigh: they weigh nothing here. -/
theorem zero_size_sequence_refused (L : Limits) (hd : 2 ≤ L.depth) (n : Nat)
    (hn : L.container < n) (hle : L.container ≤ L.total) :
    run L {} (zeroSeq n) = .error .containerItems := by
  rw [zeroSeq_run L hd]
  have : ¬ (n ≤ L.container ∧ n ≤ L.total) := by omega
  simp [this, hle]

theorem zero_size_sequence_total_refused (L : Limits) (hd : 2 ≤ L.depth) (n : Nat)
    (hn : L.total < n) (hlt : L.total < L.container) :
    run L {} (zeroSeq n) = .error .totalItems := by
  rw [zeroSeq_run L hd]
  have h1 : ¬ (n ≤ L.container ∧ n ≤ L.total) := by omega
  have h2 : ¬ (L.container ≤ L.total) := by omega
  simp [h1, h2]

/-- Accepted zero-size sequences cost nothing in string bytes and exactly `n` items. -/
theorem zero_size_sequence_accounting (L : Limits) (hd : 2 ≤ L.depth) (n : Nat)
    (hc : n ≤ L.container) (ht : n ≤ L.total) :
    run L {} (zeroSeq n) = .ok { total := n } ∧ bytesOf (zeroSeq n) = 0 := by
  refine ⟨by rw [zeroSeq_run L hd]; simp [hc, ht], ?_⟩
  simp [zeroSeq, bytesOf_append, bytesOf_zeroElems, bytesOf]


/-! ### Hints, wrappers and shared budgets -/

/-- A sequence presented to the decoder. The claimed length (`hint`) is the producer's
word and is not an input of the accounting. -/
def seqEvents (_hint : Nat) (elems : List (List Ev)) : List Ev :=
  [Ev.enter, Ev.open_] ++ (elems.map fun e => Ev.item :: e).flatten ++ [Ev.close, Ev.leave]

theorem seqEvents_hint_irrelevant (h₁ h₂ : Nat) (es : List (List Ev)) :
    seqEvents h₁ es = seqEvents h₂ es := rfl

/-- `k` nested option, newtype or variant calls around nothing. -/
def nest : Nat → List Ev → List Ev
  | 0, e => e
  | k + 1, e => Ev.enter :: (nest k e ++ [Ev.leave])

theorem itemsOf_append (a b : List Ev) : itemsOf (a ++ b) = itemsOf a + itemsOf b := by
  simp [itemsOf, List.filter_append]

theorem itemsOf_nest (k : Nat) (e : List Ev) : itemsOf (nest k e) = itemsOf e := by
  induction k with
  | zero => rfl
  | succ k ih =>
    rw [nest, itemsOf_cons, itemsOf_append, ih]
    simp [itemsOf]

/-- Wrapping a value in options, newtypes or variants charges no item and no string
byte: it costs depth, one call each, and nothing else. -/
theorem wrap_costs_depth_only (L : Limits) (k : Nat) (d t x : Nat) (cs : List Nat)
    (hd : d ≤ L.depth) :
    run L ⟨d, t, x, cs⟩ (nest k []) =
      if d + k ≤ L.depth then .ok ⟨d, t, x, cs⟩ else .error .depth := by
  induction k generalizing d with
  | zero => simp [nest, run, hd]
  | succ k ih =>
    by_cases h : d < L.depth
    · simp only [nest, run, step_enter_ok L d t x cs h, bind, Except.bind]
      rw [run_append, ih (d + 1) (by omega)]
      by_cases h' : d + 1 + k ≤ L.depth
      · have : d + (k + 1) ≤ L.depth := by omega
        simp [h', this, run, step, bind, Except.bind]
      · have : ¬ d + (k + 1) ≤ L.depth := by omega
        simp [h', this, bind, Except.bind]
    · have : ¬ d + (k + 1) ≤ L.depth := by omega
      simp [nest, run, step, show L.depth ≤ d by omega, this, bind, Except.bind]

/-- Depth 128 is allowed, 129 is refused. -/
theorem depth_128_allowed_129_refused :
    run releaseLimits {} (nest 128 []) = .ok {} ∧
    run releaseLimits {} (nest 129 []) = .error .depth := by
  have h := wrap_costs_depth_only releaseLimits
  constructor
  · simpa [releaseLimits] using h 128 0 0 0 [] (by decide)
  · simpa [releaseLimits] using h 129 0 0 0 [] (by decide)

theorem itemsOf_flatten (ps : List (List Ev)) : itemsOf ps.flatten = (ps.map itemsOf).sum := by
  induction ps with
  | nil => rfl
  | cons p ps ih => simp [List.flatten_cons, itemsOf_append, ih]

/-- `k` nested enum variants around a unit variant. A variant is the enum call, a
transient identifier call inside it, then its payload: a newtype variant's payload is the
next value; a unit variant has none. -/
def variantNest : Nat → List Ev
  | 0 => [Ev.enter, Ev.enter, Ev.leave, Ev.leave]
  | k + 1 => Ev.enter :: Ev.enter :: Ev.leave :: (variantNest k ++ [Ev.leave])

/-- Enum variants cost one more transient level than a wrapper: a chain of `k` newtype
variants ending in a unit variant is accepted exactly when `k + 2` calls fit. At the
loader's limit of 128 that is 126 accepted and 127 refused (the wrapper chain of
`wrap_costs_depth_only` is 128 and 129). -/
theorem variant_chain_depth (L : Limits) (k d t x : Nat) (cs : List Nat) (hd : d ≤ L.depth) :
    run L ⟨d, t, x, cs⟩ (variantNest k) =
      if d + k + 2 ≤ L.depth then .ok ⟨d, t, x, cs⟩ else .error .depth := by
  induction k generalizing d with
  | zero =>
    by_cases h : d + 2 ≤ L.depth
    · simp [variantNest, run, step, show ¬ (L.depth ≤ d) by omega, show ¬ (L.depth ≤ d + 1) by omega,
        bind, Except.bind, h]
    · by_cases h1 : L.depth ≤ d
      · simp [variantNest, run, step, h1, bind, Except.bind, h]
      · simp [variantNest, run, step, h1, show L.depth ≤ d + 1 by omega, bind, Except.bind, h]
  | succ k ih =>
    by_cases h : d + (k + 1) + 2 ≤ L.depth
    · have h1 : ¬ (L.depth ≤ d) := by omega
      have h2 : ¬ (L.depth ≤ d + 1) := by omega
      have := ih (d + 1) (by omega)
      simp only [variantNest, run, step, h1, h2, if_false, bind, Except.bind, Nat.add_sub_cancel]
      rw [run_append, this]
      simp [show d + 1 + k + 2 ≤ L.depth by omega, run, step, h, bind, Except.bind, Nat.add_sub_cancel]
    · by_cases h1 : L.depth ≤ d
      · simp [variantNest, run, step, h1, bind, Except.bind, h]
      · by_cases h2 : L.depth ≤ d + 1
        · simp [variantNest, run, step, h1, h2, bind, Except.bind, h]
        · have := ih (d + 1) (by omega)
          simp only [variantNest, run, step, h1, h2, if_false, bind, Except.bind, Nat.add_sub_cancel]
          rw [run_append, this]
          have : ¬ d + 1 + k + 2 ≤ L.depth := by omega
          simp [this, h, bind, Except.bind]

theorem variant_chain_126_allowed_127_refused :
    run releaseLimits {} (variantNest 126) = .ok {} ∧
    run releaseLimits {} (variantNest 127) = .error .depth := by
  have h := variant_chain_depth releaseLimits
  constructor
  · simpa [releaseLimits] using h 126 0 0 0 [] (by decide)
  · simpa [releaseLimits] using h 127 0 0 0 [] (by decide)

/-- Several packs decoded against one budget: their streams run in order from the state
the previous pack left, so the totals add up and the limit binds the sum. -/
def runAll (L : Limits) (packs : List (List Ev)) : Except LimitKind St :=
  run L {} packs.flatten

theorem shared_budget_sum_bounded (L : Limits) (packs : List (List Ev)) (s : St)
    (h : runAll L packs = .ok s) : (packs.map itemsOf).sum ≤ L.total := by
  have e := run_exact L packs.flatten {} s h
  have b := accepted_within_limits L packs.flatten s h
  rw [itemsOf_flatten] at e
  simp only at e
  omega

/-- Two packs that each fit alone and do not fit together: the budget is shared. -/
theorem shared_budget_is_shared :
    let L : Limits := ⟨10, 3, 100, 8⟩
    run L {} (zeroSeq 2) = .ok { total := 2 } ∧
    runAll L [zeroSeq 2, zeroSeq 2] = .error .totalItems := by
  intro L
  have first : run L {} (zeroSeq 2) = .ok { total := 2 } := by
    rw [zeroSeq_run L (by decide)]; simp [L]
  refine ⟨first, ?_⟩
  unfold runAll
  simp only [List.flatten_cons, List.flatten_nil, List.append_nil]
  rw [run_append, first]
  simp only [bind, Except.bind]
  rw [show ({ total := 2 } : St) = ⟨0, 2, 0, []⟩ from rfl,
    zeroSeq_run_from L (by decide) 2 2 0 (by decide)]
  simp [L]

end Aincrad.Content.Decode
