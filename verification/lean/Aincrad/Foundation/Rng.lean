/-!
The keyed random streams of `a2_base::rng` at bit level, with Lean's wrapping `UInt64`
and `UInt32` as the model of Rust's `wrapping_*` operations.

What is claimed, and what is not. Three different things are easy to confuse:

* **Key uniqueness**: distinct stream coordinates give distinct keys. Provable only one
  coordinate at a time (the others fixed), because the key is a 64-bit combination of
  four 64-bit coordinates: two different coordinate tuples do collide, and this module
  constructs one.
* **Stream-state separation**: distinct keys give distinct initial generator states, so
  a stream's whole sequence is determined by its key and by nothing else.
* **Statistical independence**: not claimed, not provable here, and not part of the
  contract.
-/

set_option linter.unusedVariables false

namespace Aincrad.Foundation

/-! ### SplitMix64 and the stream key -/

def golden : UInt64 := 0x9E3779B97F4A7C15
def smMul1 : UInt64 := 0xBF58476D1CE4E5B9
def smMul2 : UInt64 := 0x94D049BB133111EB

def splitmix64 (x : UInt64) : UInt64 :=
  let z := x + golden
  let z := (z ^^^ (z >>> 30)) * smMul1
  let z := (z ^^^ (z >>> 27)) * smMul2
  z ^^^ (z >>> 31)

/-- `u64::rotate_left(k)` for `0 < k < 64`. -/
def rotl64 (x : UInt64) (k : UInt64) : UInt64 := (x <<< k) ||| (x >>> (64 - k))

/-- `stream_key`: `seed ^ sm(tag) ^ rotl(sm(a), 17) ^ rotl(sm(b), 41)`. -/
def streamKey (seed tag a b : UInt64) : UInt64 :=
  seed ^^^ splitmix64 tag ^^^ rotl64 (splitmix64 a) 17 ^^^ rotl64 (splitmix64 b) 41

/-! ### PCG32 (XSH-RR 64/32) -/

structure Pcg32 where
  state : UInt64
  inc : UInt64
  deriving Repr, DecidableEq

def pcgMult : UInt64 := 6364136223846793005

/-- `u32::rotate_right(r)` for `0 <= r < 32`. -/
def rotr32 (x : UInt32) (r : UInt32) : UInt32 := (x >>> r) ||| (x <<< (32 - r))

/-- The output permutation of the state *before* the step. -/
def pcgOutput (old : UInt64) : UInt32 :=
  rotr32 (((old >>> 18) ^^^ old) >>> 27).toUInt32 (old >>> 59).toUInt32

def Pcg32.step (r : Pcg32) : Pcg32 := { r with state := r.state * pcgMult + r.inc }

/-- `next_u32`: the output of the old state, then the state advance. -/
def Pcg32.next (r : Pcg32) : UInt32 × Pcg32 := (pcgOutput r.state, r.step)

/-- `Pcg32::new(init_state, init_seq)`, the reference `pcg32_srandom_r`. -/
def Pcg32.new (initState initSeq : UInt64) : Pcg32 :=
  let r0 : Pcg32 := ⟨0, (initSeq <<< 1) ||| 1⟩
  let r1 := r0.step
  let r2 : Pcg32 := { r1 with state := r1.state + initState }
  r2.step

/-- `stream(seed, tag, a, b)`. -/
def stream (seed tag a b : UInt64) : Pcg32 :=
  let key := streamKey seed tag a b
  Pcg32.new key (splitmix64 key)

/-- The first `n` outputs. -/
def Pcg32.take : Nat → Pcg32 → List UInt32
  | 0, _ => []
  | n + 1, r => (r.next).1 :: Pcg32.take n (r.next).2

/-- The generator after `n` steps. The step is applied outermost: the kernel does not
handle the other shape of this recursion (the argument changing under the recursive
call) efficiently. -/
def Pcg32.advance : Nat → Pcg32 → Pcg32
  | 0, r => r
  | n + 1, r => (Pcg32.advance n r).step

theorem Pcg32.advance_step (k : Nat) (r : Pcg32) :
    Pcg32.advance k r.step = (Pcg32.advance k r).step := by
  induction k with
  | zero => rfl
  | succ k ih => rw [Pcg32.advance, Pcg32.advance, ih]

/-! ### Reference vectors (cross-checked against the production unit tests) -/

theorem splitmix64_zero : splitmix64 0 = 0xe220a8397b1dcdaf := by decide

theorem pcg32_reference_vector :
    (Pcg32.new 42 54).take 6 =
      [0xa15c02b7, 0x7b47f409, 0xba1d3330, 0x83d2f293, 0xbfa4784b, 0xcbed606e] := by decide

theorem pcg32_reference_increment : (Pcg32.new 42 54).inc = 109 := by decide

/-! ### Bijectivity of the building blocks -/

/-- Multiplication by an odd constant is invertible modulo `2^64`, witnessed by an
explicit inverse. -/
theorem mul_injective_of_inverse (m minv : UInt64) (h : m * minv = 1) (a b : UInt64)
    (hab : a * m = b * m) : a = b := by
  have h1 : a * m * minv = b * m * minv := by rw [hab]
  rw [UInt64.mul_assoc, UInt64.mul_assoc, h, UInt64.mul_one, UInt64.mul_one] at h1
  exact h1

theorem smMul1_inverse : smMul1 * 10871156337175269513 = 1 := by decide
theorem smMul2_inverse : smMul2 * 3573116690164977347 = 1 := by decide
theorem pcgMult_inverse : pcgMult * 13877824140714322085 = 1 := by decide

theorem add_right_injective (a b c : UInt64) (h : a + c = b + c) : a = b := by
  have := congrArg (· - c) h
  simpa using this

theorem add_left_injective (a b c : UInt64) (h : c + a = c + b) : a = b := by
  have := congrArg (c - ·) h
  have h2 := congrArg (fun z => z - c) h
  simpa [UInt64.add_comm] using h2

/-- `x ^ (x >> k)` is its own inverse up to the stated shifts, for the three shifts of
SplitMix64. -/
theorem xorshift30_inverse (x : UInt64) :
    (x ^^^ (x >>> 30)) ^^^ ((x ^^^ (x >>> 30)) >>> 30) ^^^ ((x ^^^ (x >>> 30)) >>> 60) = x := by
  apply UInt64.eq_of_toBitVec_eq
  simp only [UInt64.toBitVec_xor, UInt64.toBitVec_shiftRight]
  have h30 : (30 : UInt64).toBitVec % 64 = 30 := by decide
  have h60 : (60 : UInt64).toBitVec % 64 = 60 := by decide
  rw [h30, h60]
  apply BitVec.eq_of_getLsbD_eq
  intro i hi
  simp [BitVec.getLsbD_xor, BitVec.getLsbD_ushiftRight]
  have e1 : 30 + (30 + i) = 60 + i := by omega
  have e2 : x.toBitVec.getLsbD (30 + (60 + i)) = false := BitVec.getLsbD_of_ge _ _ (by omega)
  rw [e1, e2]
  cases x.toBitVec.getLsbD i <;> cases x.toBitVec.getLsbD (60 + i) <;> simp

theorem xorshift27_inverse (x : UInt64) :
    (x ^^^ (x >>> 27)) ^^^ ((x ^^^ (x >>> 27)) >>> 27) ^^^ ((x ^^^ (x >>> 27)) >>> 54) = x := by
  apply UInt64.eq_of_toBitVec_eq
  simp only [UInt64.toBitVec_xor, UInt64.toBitVec_shiftRight]
  have h30 : (27 : UInt64).toBitVec % 64 = 27 := by decide
  have h60 : (54 : UInt64).toBitVec % 64 = 54 := by decide
  rw [h30, h60]
  apply BitVec.eq_of_getLsbD_eq
  intro i hi
  simp [BitVec.getLsbD_xor, BitVec.getLsbD_ushiftRight]
  have e1 : 27 + (27 + i) = 54 + i := by omega
  have e2 : x.toBitVec.getLsbD (27 + (54 + i)) = false := BitVec.getLsbD_of_ge _ _ (by omega)
  rw [e1, e2]
  cases x.toBitVec.getLsbD i <;> cases x.toBitVec.getLsbD (54 + i) <;> simp

theorem xorshift31_inverse (x : UInt64) :
    (x ^^^ (x >>> 31)) ^^^ ((x ^^^ (x >>> 31)) >>> 31) ^^^ ((x ^^^ (x >>> 31)) >>> 62) = x := by
  apply UInt64.eq_of_toBitVec_eq
  simp only [UInt64.toBitVec_xor, UInt64.toBitVec_shiftRight]
  have h30 : (31 : UInt64).toBitVec % 64 = 31 := by decide
  have h60 : (62 : UInt64).toBitVec % 64 = 62 := by decide
  rw [h30, h60]
  apply BitVec.eq_of_getLsbD_eq
  intro i hi
  simp [BitVec.getLsbD_xor, BitVec.getLsbD_ushiftRight]
  have e1 : 31 + (31 + i) = 62 + i := by omega
  have e2 : x.toBitVec.getLsbD (31 + (62 + i)) = false := BitVec.getLsbD_of_ge _ _ (by omega)
  rw [e1, e2]
  cases x.toBitVec.getLsbD i <;> cases x.toBitVec.getLsbD (62 + i) <;> simp

theorem xorshift30_injective (x y : UInt64) (h : x ^^^ (x >>> 30) = y ^^^ (y >>> 30)) : x = y := by
  rw [← xorshift30_inverse x, ← xorshift30_inverse y, h]

theorem xorshift27_injective (x y : UInt64) (h : x ^^^ (x >>> 27) = y ^^^ (y >>> 27)) : x = y := by
  rw [← xorshift27_inverse x, ← xorshift27_inverse y, h]

theorem xorshift31_injective (x y : UInt64) (h : x ^^^ (x >>> 31) = y ^^^ (y >>> 31)) : x = y := by
  rw [← xorshift31_inverse x, ← xorshift31_inverse y, h]

/-- SplitMix64's finalizer is a bijection of `u64`: distinct inputs give distinct
outputs. -/
theorem splitmix64_injective (x y : UInt64) (h : splitmix64 x = splitmix64 y) : x = y := by
  unfold splitmix64 at h
  simp only at h
  have h3 := xorshift31_injective _ _ h
  have h2 := mul_injective_of_inverse smMul2 3573116690164977347 smMul2_inverse _ _ h3
  have h2' := xorshift27_injective _ _ h2
  have h1 := mul_injective_of_inverse smMul1 10871156337175269513 smMul1_inverse _ _ h2'
  have h1' := xorshift30_injective _ _ h1
  exact add_right_injective _ _ _ h1'

theorem rotl_17_47 (x : UInt64) : rotl64 (rotl64 x 17) 47 = x := by
  unfold rotl64
  apply UInt64.eq_of_toBitVec_eq
  simp only [UInt64.toBitVec_or, UInt64.toBitVec_shiftLeft, UInt64.toBitVec_shiftRight]
  have h1 : (17 : UInt64).toBitVec % 64 = 17 := by decide
  have h2 : (47 : UInt64).toBitVec % 64 = 47 := by decide
  have h3 : ((64 : UInt64) - 17).toBitVec % 64 = 47 := by decide
  have h4 : ((64 : UInt64) - 47).toBitVec % 64 = 17 := by decide
  simp only [h1, h2, h3, h4]
  apply BitVec.eq_of_getLsbD_eq
  intro i hi
  simp [BitVec.getLsbD_or, BitVec.getLsbD_shiftLeft, BitVec.getLsbD_ushiftRight]
  have hg : x.toBitVec.getLsbD (47 + (17 + i)) = false := BitVec.getLsbD_of_ge _ _ (by omega)
  by_cases h : i < 47
  · have h' : 17 + i < 64 := by omega
    simp [h, h', hg]
  · have h1 : i - 47 < 17 := by omega
    have h2 : 47 + (i - 47) = i := by omega
    have h3 : ¬ (17 + i < 64) := by omega
    simp [h, h1, h2, h3, hg, hi]

theorem rotl_41_23 (x : UInt64) : rotl64 (rotl64 x 41) 23 = x := by
  unfold rotl64
  apply UInt64.eq_of_toBitVec_eq
  simp only [UInt64.toBitVec_or, UInt64.toBitVec_shiftLeft, UInt64.toBitVec_shiftRight]
  have h1 : (41 : UInt64).toBitVec % 64 = 41 := by decide
  have h2 : (23 : UInt64).toBitVec % 64 = 23 := by decide
  have h3 : ((64 : UInt64) - 41).toBitVec % 64 = 23 := by decide
  have h4 : ((64 : UInt64) - 23).toBitVec % 64 = 41 := by decide
  simp only [h1, h2, h3, h4]
  apply BitVec.eq_of_getLsbD_eq
  intro i hi
  simp [BitVec.getLsbD_or, BitVec.getLsbD_shiftLeft, BitVec.getLsbD_ushiftRight]
  have hg : x.toBitVec.getLsbD (23 + (41 + i)) = false := BitVec.getLsbD_of_ge _ _ (by omega)
  by_cases h : i < 23
  · have h' : 41 + i < 64 := by omega
    simp [h, h', hg]
  · have h1 : i - 23 < 41 := by omega
    have h2 : 23 + (i - 23) = i := by omega
    have h3 : ¬ (41 + i < 64) := by omega
    simp [h, h1, h2, h3, hg, hi]

theorem rotl_17_injective (x y : UInt64) (h : rotl64 x 17 = rotl64 y 17) : x = y := by
  rw [← rotl_17_47 x, ← rotl_17_47 y, h]

theorem rotl_41_injective (x y : UInt64) (h : rotl64 x 41 = rotl64 y 41) : x = y := by
  rw [← rotl_41_23 x, ← rotl_41_23 y, h]

/-! ### Key uniqueness: one coordinate at a time (FND-09) -/

theorem streamKey_seed_injective (s1 s2 tag a b : UInt64)
    (h : streamKey s1 tag a b = streamKey s2 tag a b) : s1 = s2 := by
  unfold streamKey at h
  have h1 := (UInt64.xor_left_inj _).mp h
  have h2 := (UInt64.xor_left_inj _).mp h1
  exact (UInt64.xor_left_inj _).mp h2

theorem streamKey_tag_injective (seed t1 t2 a b : UInt64)
    (h : streamKey seed t1 a b = streamKey seed t2 a b) : t1 = t2 := by
  unfold streamKey at h
  have h1 := (UInt64.xor_left_inj _).mp h
  have h2 := (UInt64.xor_left_inj _).mp h1
  have h3 := (UInt64.xor_right_inj _).mp h2
  exact splitmix64_injective _ _ h3

theorem streamKey_a_injective (seed tag a1 a2 b : UInt64)
    (h : streamKey seed tag a1 b = streamKey seed tag a2 b) : a1 = a2 := by
  unfold streamKey at h
  have h1 := (UInt64.xor_left_inj _).mp h
  have h2 := (UInt64.xor_right_inj _).mp h1
  exact splitmix64_injective _ _ (rotl_17_injective _ _ h2)

theorem streamKey_b_injective (seed tag a b1 b2 : UInt64)
    (h : streamKey seed tag a b1 = streamKey seed tag a b2) : b1 = b2 := by
  unfold streamKey at h
  have h1 := (UInt64.xor_right_inj _).mp h
  exact splitmix64_injective _ _ (rotl_41_injective _ _ h1)

/-- Two different seed and tag pairs can name one key: the seed absorbs the difference of
the tag hashes. Key uniqueness across several coordinates is therefore false. -/
theorem streamKey_seed_tag_alias (seed tag tag' a b : UInt64) :
    streamKey seed tag a b = streamKey (seed ^^^ splitmix64 tag ^^^ splitmix64 tag') tag' a b := by
  unfold streamKey
  have : seed ^^^ splitmix64 tag ^^^ splitmix64 tag' ^^^ splitmix64 tag' = seed ^^^ splitmix64 tag := by
    rw [UInt64.xor_assoc _ (splitmix64 tag') (splitmix64 tag'), UInt64.xor_self, UInt64.xor_zero]
  rw [this]

/-- A concrete instance with the real tags `spawn = 1` and `traits = 2`. -/
theorem streamKey_alias_witness :
    streamKey 0 1 7 9 = streamKey (splitmix64 1 ^^^ splitmix64 2) 2 7 9 ∧
    splitmix64 1 ^^^ splitmix64 2 ≠ 0 ∧ (1 : UInt64) ≠ 2 := by decide

/-! ### Stream-state separation -/

/-- The increment of the reference seeding: `(init_seq << 1) | 1`, always odd. -/
def incOf (initSeq : UInt64) : UInt64 := (initSeq <<< 1) ||| 1

theorem new_fields (initState initSeq : UInt64) :
    Pcg32.new initState initSeq =
      ⟨(incOf initSeq + initState) * pcgMult + incOf initSeq, incOf initSeq⟩ := by
  unfold Pcg32.new Pcg32.step incOf
  simp only
  rw [UInt64.zero_mul, UInt64.zero_add]

theorem incOf_odd (s : UInt64) : incOf s &&& 1 = 1 := by
  unfold incOf
  apply UInt64.eq_of_toBitVec_eq
  simp only [UInt64.toBitVec_and, UInt64.toBitVec_or]
  apply BitVec.eq_of_getLsbD_eq
  intro i hi
  simp [BitVec.getLsbD_and, BitVec.getLsbD_or]
  rcases Nat.eq_zero_or_pos i with h | h
  · subst h; simp
  · simp [Nat.pos_iff_ne_zero.mp h]

/-- Equal seeded generators have equal keys: distinct keys never start in the same
state. Together with `streamKey_*_injective` this is the whole separation claim; it is
not a claim about the overlap of long sequences. -/
theorem seed_injective_in_state (i1 i2 s : UInt64)
    (h : Pcg32.new i1 s = Pcg32.new i2 s) : i1 = i2 := by
  rw [new_fields, new_fields] at h
  have hs : (incOf s + i1) * pcgMult + incOf s = (incOf s + i2) * pcgMult + incOf s :=
    congrArg Pcg32.state h
  have h1 := add_right_injective _ _ _ hs
  have h2 := mul_injective_of_inverse pcgMult 13877824140714322085 pcgMult_inverse _ _ h1
  exact add_left_injective _ _ _ h2

theorem stream_state_separation (k1 k2 : UInt64)
    (h : Pcg32.new k1 (splitmix64 k1) = Pcg32.new k2 (splitmix64 k2)) : k1 = k2 := by
  rw [new_fields, new_fields] at h
  have hi : incOf (splitmix64 k1) = incOf (splitmix64 k2) := congrArg Pcg32.inc h
  have hs := congrArg Pcg32.state h
  simp only at hs
  rw [hi] at hs
  have h1 := add_right_injective _ _ _ hs
  have h2 := mul_injective_of_inverse pcgMult 13877824140714322085 pcgMult_inverse _ _ h1
  exact add_left_injective _ _ _ h2

/-! ### `roll` -/

/-- `roll(p)`: one draw, true when `floor(x * 1000 / 2^32) < p`. -/
def Pcg32.roll (r : Pcg32) (p : UInt64) : Bool × Pcg32 :=
  let (x, r') := r.next
  (decide (((x.toUInt64 * 1000) >>> 32) < p), r')

theorem roll_scaled_below_1000 (x : UInt32) : ((x.toUInt64 * 1000) >>> 32).toNat < 1000 := by
  have hx := UInt32.toNat_lt x
  have hm : (x.toUInt64 * 1000).toNat = x.toNat * 1000 := by
    rw [UInt64.toNat_mul, UInt32.toNat_toUInt64]
    have : (1000 : UInt64).toNat = 1000 := by decide
    rw [this]
    apply Nat.mod_eq_of_lt
    omega
  rw [UInt64.toNat_shiftRight, hm]
  have : (32 : UInt64).toNat % 64 = 32 := by decide
  rw [this, Nat.shiftRight_eq_div_pow]
  omega

/-- Probability zero never fires and probability one always does, on every draw. -/
theorem roll_zero_never (r : Pcg32) : (r.roll 0).1 = false := by
  unfold Pcg32.roll
  simp

theorem roll_one_always (r : Pcg32) : (r.roll 1000).1 = true := by
  unfold Pcg32.roll
  simp only [decide_eq_true_eq]
  rw [UInt64.lt_iff_toNat_lt]
  have := roll_scaled_below_1000 (r.next).1
  have h : (1000 : UInt64).toNat = 1000 := by decide
  rw [h]; exact this

/-- A roll always consumes exactly one draw. -/
theorem roll_advances_once (r : Pcg32) (p : UInt64) : (r.roll p).2 = r.step := rfl

/-! ### `range` and `range_with_fraction` (Lemire with rejection) -/

inductive RangeResult where
  /-- An accepted draw: the value, the fractional position, the generator after it. -/
  | drawn (value fraction : UInt32) (rng : Pcg32)
  /-- The fuel bound ran out while every draw so far was rejected. This is not a value
  and never a legal output; it says only that the bounded exploration was too short. -/
  | inconclusive
  /-- `lo >= hi`: the production assertion `empty range`, an integrity failure. -/
  | emptyRange

/-- `span.wrapping_neg() % span`, the number of low products that are rejected. -/
def rejectThreshold (span : UInt32) : UInt32 := (0 - span) % span

def rangeLoop (span threshold lo : UInt32) : Nat → Pcg32 → RangeResult
  | 0, _ => .inconclusive
  | fuel + 1, r =>
    let m := r.next.1.toUInt64 * span.toUInt64
    if threshold ≤ m.toUInt32 then .drawn (lo + (m >>> 32).toUInt32) m.toUInt32 r.next.2
    else rangeLoop span threshold lo fuel r.next.2

/-- `range_with_fraction(lo, hi)` with at most `fuel` raw draws. -/
def rangeFuel (fuel : Nat) (r : Pcg32) (lo hi : UInt32) : RangeResult :=
  if lo < hi then rangeLoop (hi - lo) (rejectThreshold (hi - lo)) lo fuel r else .emptyRange

theorem rejectThreshold_toNat (span : UInt32) (h : 0 < span.toNat) :
    (rejectThreshold span).toNat = 2 ^ 32 % span.toNat := by
  have hs := UInt32.toNat_lt span
  have h0 : ((0 : UInt32) - span).toNat = 2 ^ 32 - span.toNat := by
    rw [UInt32.toNat_sub]
    have : (0 : UInt32).toNat = 0 := by decide
    rw [this]
    have e : (2 : Nat) ^ 32 - span.toNat + 0 = 2 ^ 32 - span.toNat := by omega
    rw [e]
    apply Nat.mod_eq_of_lt
    omega
  unfold rejectThreshold
  rw [UInt32.toNat_mod, h0]
  calc (2 ^ 32 - span.toNat) % span.toNat
      = (2 ^ 32 - span.toNat + span.toNat) % span.toNat := (Nat.add_mod_right _ _).symm
    _ = 2 ^ 32 % span.toNat := by rw [Nat.sub_add_cancel (by omega)]

/-- A power-of-two span has no rejection region: the first draw is always accepted. -/
theorem rejectThreshold_zero_of_dvd (span : UInt32) (h : 0 < span.toNat)
    (hd : span.toNat ∣ 2 ^ 32) : rejectThreshold span = 0 := by
  apply UInt32.toNat_inj.mp
  rw [rejectThreshold_toNat span h]
  have : (0 : UInt32).toNat = 0 := by decide
  rw [this]
  exact Nat.mod_eq_zero_of_dvd hd

theorem draw_product_toNat (x span : UInt32) :
    (x.toUInt64 * span.toUInt64).toNat = x.toNat * span.toNat := by
  have hx := UInt32.toNat_lt x
  have hs := UInt32.toNat_lt span
  rw [UInt64.toNat_mul, UInt32.toNat_toUInt64, UInt32.toNat_toUInt64]
  apply Nat.mod_eq_of_lt
  have : x.toNat * span.toNat < 2 ^ 32 * 2 ^ 32 := Nat.mul_lt_mul'' hx hs
  omega

theorem draw_high_toNat (x span : UInt32) (hs : 0 < span.toNat) :
    ((x.toUInt64 * span.toUInt64) >>> 32).toUInt32.toNat = x.toNat * span.toNat / 2 ^ 32 ∧
    x.toNat * span.toNat / 2 ^ 32 < span.toNat := by
  have hx := UInt32.toNat_lt x
  have hsl := UInt32.toNat_lt span
  have hp := draw_product_toNat x span
  have hlt : x.toNat * span.toNat / 2 ^ 32 < span.toNat := by
    rw [Nat.div_lt_iff_lt_mul (by omega)]
    have : x.toNat * span.toNat < 2 ^ 32 * span.toNat := Nat.mul_lt_mul_of_pos_right hx hs
    omega
  refine ⟨?_, hlt⟩
  rw [UInt64.toNat_toUInt32, UInt64.toNat_shiftRight, hp]
  have : (32 : UInt64).toNat % 64 = 32 := by decide
  rw [this, Nat.shiftRight_eq_div_pow]
  apply Nat.mod_eq_of_lt
  omega

theorem draw_low_toNat (x span : UInt32) :
    (x.toUInt64 * span.toUInt64).toUInt32.toNat = x.toNat * span.toNat % 2 ^ 32 := by
  rw [UInt64.toNat_toUInt32, draw_product_toNat]

theorem draw_value_toNat (lo x span : UInt32) (hspan : 0 < span.toNat)
    (hlo : lo.toNat + span.toNat < 2 ^ 32) :
    (lo + ((x.toUInt64 * span.toUInt64) >>> 32).toUInt32).toNat
      = lo.toNat + x.toNat * span.toNat / 2 ^ 32 ∧
    x.toNat * span.toNat / 2 ^ 32 < span.toNat := by
  obtain ⟨hh, hl⟩ := draw_high_toNat x span hspan
  refine ⟨?_, hl⟩
  rw [UInt32.toNat_add, hh]
  apply Nat.mod_eq_of_lt
  omega

/-- Every accepted draw is in `lo..lo+span`, has a fraction at or above the rejection
threshold, and consumed between one and `fuel` raw draws. -/
theorem rangeLoop_drawn (span threshold lo : UInt32) (hspan : 0 < span.toNat)
    (hlo : lo.toNat + span.toNat < 2 ^ 32) (fuel : Nat) (r : Pcg32) (v f : UInt32) (r' : Pcg32)
    (h : rangeLoop span threshold lo fuel r = .drawn v f r') :
    lo.toNat ≤ v.toNat ∧ v.toNat < lo.toNat + span.toNat ∧ threshold ≤ f ∧
      ∃ k, 1 ≤ k ∧ k ≤ fuel ∧ r' = Pcg32.advance k r := by
  induction fuel generalizing r with
  | zero => simp [rangeLoop] at h
  | succ fuel ih =>
    unfold rangeLoop at h
    dsimp only at h
    by_cases hacc : threshold ≤ (r.next.1.toUInt64 * span.toUInt64).toUInt32
    · rw [if_pos hacc] at h
      injection h with hv hf hr
      obtain ⟨e1, e2⟩ := draw_value_toNat lo r.next.1 span hspan hlo
      subst hv hf hr
      refine ⟨?_, ?_, hacc, 1, Nat.le_refl _, Nat.succ_le_succ (Nat.zero_le _), rfl⟩
      · rw [e1]; exact Nat.le_add_right _ _
      · rw [e1]; exact Nat.add_lt_add_left e2 _
    · rw [if_neg hacc] at h
      obtain ⟨a, b, c, k, hk1, hk2, hk3⟩ := ih r.next.2 h
      refine ⟨a, b, c, k + 1, Nat.succ_le_succ (Nat.zero_le _), Nat.succ_le_succ hk2, ?_⟩
      rw [hk3]
      show Pcg32.advance k r.step = (Pcg32.advance k r).step
      exact Pcg32.advance_step k r

/-- More fuel never changes an answer already reached. -/
theorem rangeLoop_fuel_monotone (span threshold lo : UInt32) (fuel : Nat) (r : Pcg32)
    (v f : UInt32) (r' : Pcg32) (h : rangeLoop span threshold lo fuel r = .drawn v f r') :
    rangeLoop span threshold lo (fuel + 1) r = .drawn v f r' := by
  induction fuel generalizing r with
  | zero => simp [rangeLoop] at h
  | succ fuel ih =>
    unfold rangeLoop at h ⊢
    dsimp only at h ⊢
    by_cases hacc : threshold ≤ (r.next.1.toUInt64 * span.toUInt64).toUInt32
    · rw [if_pos hacc] at h ⊢; exact h
    · rw [if_neg hacc] at h ⊢; exact ih _ h

/-- The bounded draw is a value of `lo..hi` or it is `inconclusive`: there is no third
way for the fuel bound to leak into a result. -/
theorem rangeFuel_bounds (fuel : Nat) (r : Pcg32) (lo hi : UInt32) (h : lo < hi)
    (v f : UInt32) (r' : Pcg32) (hd : rangeFuel fuel r lo hi = .drawn v f r') :
    lo.toNat ≤ v.toNat ∧ v.toNat < hi.toNat := by
  unfold rangeFuel at hd
  rw [if_pos h] at hd
  have hlt := UInt32.lt_iff_toNat_lt.mp h
  have hspan : (hi - lo).toNat = hi.toNat - lo.toNat := by
    rw [UInt32.toNat_sub]
    have := UInt32.toNat_lt hi
    have e : 2 ^ 32 - lo.toNat + hi.toNat = (hi.toNat - lo.toNat) + 2 ^ 32 := by omega
    rw [e, Nat.add_mod_right]
    apply Nat.mod_eq_of_lt
    omega
  have hhi := UInt32.toNat_lt hi
  obtain ⟨a, b, _⟩ := rangeLoop_drawn (hi - lo) _ lo (by omega) (by omega) fuel r v f r' hd
  omega

theorem rangeFuel_empty (fuel : Nat) (r : Pcg32) (lo hi : UInt32) (h : ¬ lo < hi) :
    rangeFuel fuel r lo hi = .emptyRange := by
  unfold rangeFuel; simp [h]

/-- The value and fraction of an accepted draw, for stating concrete vectors. -/
def RangeResult.pair : RangeResult → Option (UInt32 × UInt32)
  | .drawn v f _ => some (v, f)
  | _ => none

theorem rejectThreshold_witnesses :
    rejectThreshold 1 = 0 ∧ rejectThreshold 2 = 0 ∧ rejectThreshold 1024 = 0 ∧
    rejectThreshold 2147483648 = 0 ∧ rejectThreshold 3 = 1 ∧
    rejectThreshold 3000000000 = 1294967296 := by decide

/-- A rejecting stream: the first draw of `stream(2, 1, 0, 0)` lies in the rejection
region of a span of three billion, so a one-draw budget is `inconclusive` and two raw
draws are needed. Rejection is real and the number of raw draws is not constant. -/
theorem range_rejection_witness :
    (rangeFuel 1 (stream 2 1 0 0) 0 3000000000).pair = none ∧
    (rangeFuel 2 (stream 2 1 0 0) 0 3000000000).pair = some (1828696128, 3918170112) ∧
    (rangeFuel 0 (stream 2 1 0 0) 0 3000000000).pair = none := by decide

/-- An inconclusive result is not a value. -/
theorem inconclusive_has_no_value : RangeResult.pair .inconclusive = none := rfl

/-! ### The tag tables (append-only contract) -/

/-- The world tag table as pinned by the production test: name and discriminant. -/
def worldTags : List (String × Nat) :=
  [("spawn", 1), ("traits", 2), ("names", 3), ("encounter", 4), ("combat", 5), ("drop", 6),
   ("upgrade", 7), ("gossip", 8), ("boss", 9), ("last-attack", 10), ("storylet", 11),
   ("battle-seed", 12), ("character", 13), ("fishing", 14), ("making", 15), ("chest", 16),
   ("weather", 17), ("fare", 18), ("market", 19), ("infection", 20), ("forage", 21),
   ("trap", 22), ("room", 23), ("chance", 24), ("fortune", 25), ("moment", 26),
   ("group-names", 27), ("break", 28), ("local-attention", 29), ("crime", 30),
   ("gender", 31), ("stalking", 32), ("garden", 33)]

/-- The battle tag table as declared (not pinned by any test): its discriminants are the
declaration order starting at one. -/
def battleTags : List (String × Nat) :=
  [("aim", 1), ("margin-perturbation", 2), ("wound-variant", 3), ("status-proc", 4),
   ("doctrine-tie", 5), ("script-spawn", 6), ("coverage", 7), ("opening-notice", 8),
   ("nerve-test", 9)]

def battleSpace : Nat := 0xBA771E00

/-- A key space the battle engine uses: `BATTLE_SPACE | tag`. -/
def battleTagValue (tag : Nat) : Nat := Nat.lor battleSpace tag

/-- The raw tag drawn by the effect application, in neither enum: "hit". -/
def rawHitTag : Nat := 0x686974

/-- A table is append-only relative to an earlier one when the earlier table is a prefix
of it (every earlier name keeps its discriminant and position) and the new table still
assigns each purpose its own discriminant and each discriminant its own name: a prefix
alone would admit an appended entry that reuses a number, two purposes on one stream. -/
def AppendOnly (old new : List (String × Nat)) : Prop :=
  old.IsPrefix new ∧ (new.map (·.2)).Nodup ∧ (new.map (·.1)).Nodup

instance (old new : List (String × Nat)) : Decidable (AppendOnly old new) := by
  unfold AppendOnly; infer_instance

theorem appendOnly_refl (t : List (String × Nat)) (hv : (t.map (·.2)).Nodup)
    (hn : (t.map (·.1)).Nodup) : AppendOnly t t := ⟨List.prefix_refl t, hv, hn⟩

theorem appendOnly_extend (old extra : List (String × Nat))
    (hv : ((old ++ extra).map (·.2)).Nodup) (hn : ((old ++ extra).map (·.1)).Nodup) :
    AppendOnly old (old ++ extra) := ⟨List.prefix_append old extra, hv, hn⟩

/-- An append-only change keeps every earlier entry at its position, hence every earlier
stream key. -/
theorem appendOnly_preserves (old new : List (String × Nat)) (h : AppendOnly old new)
    (i : Nat) (hi : i < old.length) : new[i]? = old[i]? := by
  obtain ⟨t, rfl⟩ := h.1
  rw [List.getElem?_append_left hi]

/-- A renumbering (here: the first two entries exchanged) is not append-only, so the
contract does detect the change the production test exists to catch. -/
theorem renumbering_is_not_append_only :
    ¬ AppendOnly worldTags
      (("traits", 2) :: ("spawn", 1) :: worldTags.drop 2) := by decide

/-- Dropping an entry is not append-only either. -/
theorem deletion_is_not_append_only :
    ¬ AppendOnly worldTags (worldTags.drop 1) := by decide

/-- A genuine extension is accepted; one that reuses an existing discriminant or name is
refused although it keeps every earlier entry. -/
theorem appendOnly_accepts_a_fresh_tag :
    AppendOnly worldTags (worldTags ++ [("new-purpose", 34)]) := by decide

theorem duplicate_discriminant_is_not_append_only :
    ¬ AppendOnly worldTags (worldTags ++ [("duplicate", 3)]) ∧
    ¬ AppendOnly worldTags (worldTags ++ [("spawn", 34)]) := by decide

theorem changed_entry_is_not_append_only :
    ¬ AppendOnly worldTags (("spawn", 2) :: worldTags.drop 1) := by decide

theorem worldTags_dense_from_one : (worldTags.map (·.2)) = List.range' 1 33 := by decide

theorem battleTags_dense_from_one : (battleTags.map (·.2)) = List.range' 1 9 := by decide

theorem worldTags_values_distinct : (worldTags.map (·.2)).Nodup := by decide

theorem worldTags_names_distinct : (worldTags.map (·.1)).Nodup := by decide

/-- The three key spaces are disjoint by value: a world tag, a battle tag with its space
prefix and the raw tag can never be the same `tag` argument. -/
theorem tag_value_spaces_disjoint :
    (∀ w ∈ worldTags.map (·.2), ∀ b ∈ battleTags.map (·.2), w ≠ battleTagValue b) ∧
    (∀ w ∈ worldTags.map (·.2), w ≠ rawHitTag) ∧
    (∀ b ∈ battleTags.map (·.2), battleTagValue b ≠ rawHitTag) ∧
    ((battleTags.map (·.2)).map battleTagValue).Nodup := by decide

/-- "hit" in ASCII. -/
theorem rawHitTag_is_ascii_hit : rawHitTag = 0x68 * 65536 + 0x69 * 256 + 0x74 := by decide

/-! ### Random requests are keyed, not shared (FND-10) -/

/-- A call site that keeps one generator per key and draws from it in order (a held
`Pcg32`). This is not what two separate `stream(...)` calls do: each call returns a fresh
generator, see `openStream` below. -/
abbrev Store := List (UInt64 × Pcg32)

def Pcg32.fresh (key : UInt64) : Pcg32 := Pcg32.new key (splitmix64 key)

def Store.lookup (m : Store) (key : UInt64) : Pcg32 :=
  match m.find? (fun e => e.1 == key) with
  | some e => e.2
  | none => Pcg32.fresh key

def Store.set (m : Store) (key : UInt64) (r : Pcg32) : Store :=
  (key, r) :: m.filter (fun e => e.1 != key)

/-- One request: a raw draw from the stream of `key`. -/
def Store.draw (m : Store) (key : UInt64) : UInt32 × Store :=
  let (x, r) := (m.lookup key).next
  (x, m.set key r)

/-- A request sequence: the values drawn, in order, and the store afterwards. -/
def Store.drawAll (m : Store) : List UInt64 → List UInt32 × Store
  | [] => ([], m)
  | k :: ks =>
    let (x, m') := m.draw k
    let (xs, m'') := m'.drawAll ks
    (x :: xs, m'')

theorem Store.lookup_set_same (m : Store) (key : UInt64) (r : Pcg32) :
    (m.set key r).lookup key = r := by
  unfold Store.set Store.lookup
  simp

theorem Store.find_filter (m : Store) (key key' : UInt64) (h : key' ≠ key) :
    (m.filter (fun e => e.1 != key)).find? (fun e => e.1 == key') =
      m.find? (fun e => e.1 == key') := by
  induction m with
  | nil => rfl
  | cons e es ih =>
    by_cases hq : e.1 = key
    · have h1 : (e.1 != key) = false := by simp [hq]
      have h2 : (e.1 == key') = false := by
        rw [hq]; simp; exact fun hh => h hh.symm
      simp [List.filter_cons, h1, List.find?_cons, h2, ih]
    · have h1 : (e.1 != key) = true := by simpa using hq
      simp [List.filter_cons, h1, List.find?_cons, ih]

theorem Store.lookup_set_other (m : Store) (key key' : UInt64) (r : Pcg32) (h : key' ≠ key) :
    (m.set key r).lookup key' = m.lookup key' := by
  unfold Store.set Store.lookup
  have hne : (key == key') = false := by
    simp; exact fun hh => h hh.symm
  simp only [List.find?_cons, hne, Store.find_filter m key key' h]

/-- Drawing on one key leaves every other key's stream exactly as it was. -/
theorem Store.draw_leaves_other_streams (m : Store) (k k' : UInt64) (h : k' ≠ k) :
    (m.draw k).2.lookup k' = m.lookup k' := by
  unfold Store.draw
  exact Store.lookup_set_other m k k' _ h

/-- A store whose every stream is its pristine stream advanced by the count of draws it
has had. -/
def Store.Counts (m : Store) (c : UInt64 → Nat) : Prop :=
  ∀ k, m.lookup k = Pcg32.advance (c k) (Pcg32.fresh k)

theorem Store.counts_empty : Store.Counts [] (fun _ => 0) := by
  intro k; rfl

theorem Store.counts_draw (m : Store) (c : UInt64 → Nat) (k : UInt64) (h : m.Counts c) :
    (m.draw k).2.Counts (fun k' => if k' = k then c k + 1 else c k') := by
  intro k'
  by_cases hk : k' = k
  · subst hk
    unfold Store.draw
    simp only [Store.lookup_set_same, if_true]
    rw [h k']
    rfl
  · simp only [hk, if_false]
    rw [Store.draw_leaves_other_streams m k k' hk, h k']

/-- The value returned by a request is the next output of that key's pristine stream
advanced by the number of earlier requests on the same key, and by nothing else. -/
theorem Store.draw_value (m : Store) (c : UInt64 → Nat) (k : UInt64) (h : m.Counts c) :
    (m.draw k).1 = (Pcg32.advance (c k) (Pcg32.fresh k)).next.1 := by
  unfold Store.draw
  simp only
  rw [h k]

/-- After any request sequence from an empty store, a key's stream is its pristine
stream advanced by the number of requests on that key. Requests on other keys, their
number and their order, do not appear. -/
theorem Store.drawAll_counts (ks : List UInt64) (m : Store) (c : UInt64 → Nat)
    (h : m.Counts c) :
    (m.drawAll ks).2.Counts (fun k => c k + ks.count k) := by
  induction ks generalizing m c with
  | nil => simpa [Store.drawAll] using h
  | cons k0 ks ih =>
    unfold Store.drawAll
    simp only
    have h1 := Store.counts_draw m c k0 h
    have h2 := ih (m.draw k0).2 _ h1
    intro k'
    rw [h2 k']
    congr 1
    show (if k' = k0 then c k0 + 1 else c k') + ks.count k' = c k' + (k0 :: ks).count k'
    by_cases hk : k' = k0
    · subst hk; rw [List.count_cons]; simp
      omega
    · have : (k0 == k') = false := by simp; exact fun hh => hk hh.symm
      rw [List.count_cons]; simp [hk, this]

theorem Store.drawAll_independent (ks : List UInt64) (k : UInt64) :
    (Store.drawAll [] ks).2.lookup k = Pcg32.advance (ks.count k) (Pcg32.fresh k) := by
  have := Store.drawAll_counts ks [] _ Store.counts_empty k
  simpa using this

/-- A request sequence with every other key's requests removed leaves the stream of
`k` in the same state: unrelated requests neither advance nor reorder it. -/
theorem Store.removing_other_requests_changes_nothing (ks : List UInt64) (k : UInt64) :
    (Store.drawAll [] ks).2.lookup k =
      (Store.drawAll [] (ks.filter (fun x => x == k))).2.lookup k := by
  rw [Store.drawAll_independent, Store.drawAll_independent]
  congr 1
  have hc : ∀ l : List UInt64, (l.filter (fun x => x == k)).count k = l.count k := by
    intro l
    induction l with
    | nil => rfl
    | cons x xs ih =>
      by_cases hx : x = k
      · subst hx
        rw [List.filter_cons_of_pos (by simp), List.count_cons, List.count_cons, ih]
      · have h1 : (x == k) = false := by simpa using hx
        have h2 : (k == x) = false := by simp; exact fun hh => hx hh.symm
        rw [List.filter_cons_of_neg (by simp [h1]), List.count_cons, h1, ih]
        simp [h2]
  exact (hc ks).symm

/-! ### Opening a stream is pure: equal keys replay -/

/-- `stream(seed, tag, a, b)` returns a fresh generator every call; nothing is stored. -/
def openStream (seed tag a b : UInt64) : Pcg32 := stream seed tag a b

theorem openStream_eq_fresh (seed tag a b : UInt64) :
    openStream seed tag a b = Pcg32.fresh (streamKey seed tag a b) := rfl

/-- Two opens whose derived keys are equal replay the same draws from position zero:
they do not advance each other. -/
theorem equal_keys_replay (seed tag a b seed' tag' a' b' : UInt64)
    (h : streamKey seed tag a b = streamKey seed' tag' a' b') (n : Nat) :
    (openStream seed tag a b).take n = (openStream seed' tag' a' b').take n := by
  rw [openStream_eq_fresh, openStream_eq_fresh, h]

/-- Only one generator value passed between two sites advances: the second draw of a held
generator differs from the first draw of a fresh open of the same key. -/
theorem held_generator_advances :
    (Pcg32.fresh 77).next.2.next.1 ≠ (Pcg32.fresh 77).next.1 := by decide

/-- A request names `(tag, a, b)`; its reply is the first `n` draws of the stream opened
under the transition's seed. -/
def Request := UInt64 × UInt64 × UInt64

def reply (seed : UInt64) (n : Nat) (r : UInt64 × UInt64 × UInt64) : List UInt32 :=
  (openStream seed r.1 r.2.1 r.2.2).take n

def replies (seed : UInt64) (n : Nat) (rs : List (UInt64 × UInt64 × UInt64)) : List (List UInt32) :=
  rs.map (reply seed n)

/-- The replies of a request sequence are a function of the seed and the requests
(purpose and counters): equal inputs give equal replies. -/
theorem replies_reproducible (seed seed' : UInt64) (n : Nat)
    (rs rs' : List (UInt64 × UInt64 × UInt64)) (hs : seed = seed') (hr : rs = rs') :
    replies seed n rs = replies seed' n rs' := by
  subst hs; subst hr; rfl

/-- Each reply depends on its own request and the seed only: adding, removing or
reordering other requests changes nothing about it. -/
theorem reply_independent_of_other_requests (seed : UInt64) (n : Nat)
    (before after : List (UInt64 × UInt64 × UInt64)) (r : UInt64 × UInt64 × UInt64) :
    (replies seed n (before ++ r :: after))[before.length]? = some (reply seed n r) := by
  unfold replies
  simp

theorem replies_of_a_permutation (seed : UInt64) (n : Nat)
    (rs rs' : List (UInt64 × UInt64 × UInt64)) (h : rs.Perm rs') :
    (replies seed n rs).Perm (replies seed n rs') := h.map _

end Aincrad.Foundation
