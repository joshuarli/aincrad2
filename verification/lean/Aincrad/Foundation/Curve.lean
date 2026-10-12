import Aincrad.Foundation.Fixed

/-!
`a2_base::fixed::Curve`: 2 to 8 points with strictly ascending `x`, every interior
interpolation product checked at construction, endpoints clamped on evaluation.

Points are `i32` pairs; the coordinate width is a domain hypothesis of the evaluation
theorems because the production constructor takes `&[(i32, i32)]`.
-/

set_option linter.unusedVariables false

namespace Aincrad.Foundation

open Aincrad.Semantics

/-- The segment condition of `valid_points`, as a `Bool` so that validity is decidable:
a positive span and a rise whose product with `span - 1` fits `i64`. -/
def segsOk : List (Int × Int) → Bool
  | (x0, y0) :: (x1, y1) :: rest =>
    decide (0 < x1 - x0) && decide (FitsI64 ((y1 - y0) * (x1 - x0 - 1))) &&
      segsOk ((x1, y1) :: rest)
  | _ => true

/-- `Curve::valid_points`. -/
def curveValid (pts : List (Int × Int)) : Bool :=
  decide (2 ≤ pts.length) && decide (pts.length ≤ 8) && segsOk pts

/-- `Curve::new`: the points when valid, otherwise `None`. -/
def curveNew (pts : List (Int × Int)) : Option (List (Int × Int)) :=
  if curveValid pts then some pts else none

/-- The last point of a non-empty sequence. -/
def lastPoint : (Int × Int) → List (Int × Int) → (Int × Int)
  | p, [] => p
  | _, q :: qs => lastPoint q qs

/-- The interpolation loop of `Curve::eval` once the endpoint clamps have not fired.
`none` is a production panic: a `mul_div` precondition or the `i32` narrowing. -/
def evalSeg : List (Int × Int) → Int → Option Int
  | (x0, y0) :: (x1, y1) :: rest, x =>
    if x < x1 then
      match mulDiv (y1 - y0) (x - x0) (x1 - x0) with
      | .applied q => narrowI32 (y0 + q)
      | _ => none
    else evalSeg ((x1, y1) :: rest) x
  | [(_, y)], _ => some y
  | [], _ => none

/-- `Curve::eval`. -/
def curveEval (pts : List (Int × Int)) (x : Int) : Option Int :=
  match pts with
  | [] => none
  | p :: rest =>
    if x ≤ p.1 then some p.2
    else if (lastPoint p rest).1 ≤ x then some (lastPoint p rest).2
    else evalSeg pts x

theorem curveNew_eq_some_iff (pts out : List (Int × Int)) :
    curveNew pts = some out ↔ out = pts ∧ curveValid pts = true := by
  unfold curveNew
  by_cases h : curveValid pts = true
  · rw [if_pos h]
    constructor
    · intro h1; cases h1; exact ⟨rfl, h⟩
    · rintro ⟨rfl, _⟩; rfl
  · rw [if_neg h]
    constructor
    · intro h1; cases h1
    · rintro ⟨_, h2⟩; exact absurd h2 h

/-- Construction refuses fewer than two and more than eight points. -/
theorem curveNew_length (pts : List (Int × Int)) (h : (curveNew pts).isSome) :
    2 ≤ pts.length ∧ pts.length ≤ 8 := by
  unfold curveNew at h
  by_cases hv : curveValid pts = true
  · unfold curveValid at hv
    simp only [Bool.and_eq_true, decide_eq_true_eq] at hv
    exact ⟨hv.1.1, hv.1.2⟩
  · simp only [hv, ite_false, Bool.false_eq_true] at h; exact absurd h (by decide)

/-- An accepted sequence is strictly ascending, segment by segment. -/
theorem segsOk_ascending (x0 y0 x1 y1 : Int) (rest : List (Int × Int))
    (h : segsOk ((x0, y0) :: (x1, y1) :: rest) = true) :
    x0 < x1 ∧ FitsI64 ((y1 - y0) * (x1 - x0 - 1)) ∧ segsOk ((x1, y1) :: rest) = true := by
  unfold segsOk at h
  simp only [Bool.and_eq_true, decide_eq_true_eq] at h
  exact ⟨by omega, h.1.2, h.2⟩

/-- Inside a segment the interpolation product `rise * dx` fits `i64`: the checked
constructor product `rise * (span - 1)` bounds it, because `0 ≤ dx ≤ span - 1`. -/
theorem segment_product_fits (rise span dx : Int) (hdx : 0 ≤ dx) (hdx' : dx ≤ span - 1)
    (h : FitsI64 (rise * (span - 1))) : FitsI64 (rise * dx) := by
  unfold FitsI64 i64Min i64Max at *
  by_cases hr : 0 ≤ rise
  · have h1 : 0 ≤ rise * dx := Int.mul_nonneg hr hdx
    have h2 : rise * dx ≤ rise * (span - 1) := Int.mul_le_mul_of_nonneg_left hdx' hr
    omega
  · have h1 : rise * dx ≤ 0 := by
      have := Int.mul_nonneg (show 0 ≤ -rise by omega) hdx
      rw [Int.neg_mul] at this; omega
    have h2 : rise * (span - 1) ≤ rise * dx := by
      have := Int.mul_le_mul_of_nonneg_left hdx' (show 0 ≤ -rise by omega)
      simp only [Int.neg_mul] at this; omega
    omega

/-- Inside one segment the evaluation succeeds and lands between the two ordinates. -/
theorem segment_eval (x0 y0 x1 y1 x : Int) (hy0 : FitsI32 y0) (hy1 : FitsI32 y1)
    (hlt : x0 < x1) (hp : FitsI64 ((y1 - y0) * (x1 - x0 - 1))) (hx0 : x0 ≤ x) (hx1 : x < x1) :
    ∃ q, mulDiv (y1 - y0) (x - x0) (x1 - x0) = .applied q ∧ FitsI32 (y0 + q) ∧
      ((y0 ≤ y1 → y0 ≤ y0 + q ∧ y0 + q ≤ y1) ∧ (y1 ≤ y0 → y1 ≤ y0 + q ∧ y0 + q ≤ y0)) := by
  have hprod := segment_product_fits (y1 - y0) (x1 - x0) (x - x0) (by omega) (by omega) hp
  obtain ⟨b1, b2⟩ := floorDiv_fraction_between (y1 - y0) (x - x0) (x1 - x0) (by omega)
    (by omega) (by omega)
  refine ⟨floorDiv ((y1 - y0) * (x - x0)) (x1 - x0),
    mulDiv_applied_floor _ _ _ (by omega) hprod, ?_, ?_, ?_⟩
  · unfold FitsI32 i32Min i32Max at *
    by_cases h : y0 ≤ y1
    · have := b1 (by omega); omega
    · have := b2 (by omega); omega
  · intro h; have := b1 (by omega); omega
  · intro h
    by_cases h2 : y0 = y1
    · subst h2; have := b1 (by omega); omega
    · have := b2 (by omega); omega

/-- The interpolation loop is total on an accepted curve and stays inside any interval
that contains every ordinate. -/
theorem evalSeg_total (rest : List (Int × Int)) (x0 y0 x : Int)
    (hseg : segsOk ((x0, y0) :: rest) = true)
    (hfit : ∀ p ∈ (x0, y0) :: rest, FitsI32 p.2)
    (hlo : x0 ≤ x) (hx : x < (lastPoint (x0, y0) rest).1) (lo hi : Int)
    (hb : ∀ p ∈ (x0, y0) :: rest, lo ≤ p.2 ∧ p.2 ≤ hi) :
    ∃ v, evalSeg ((x0, y0) :: rest) x = some v ∧ FitsI32 v ∧ lo ≤ v ∧ v ≤ hi := by
  induction rest generalizing x0 y0 with
  | nil => simp [lastPoint] at hx; omega
  | cons q qs ih =>
    obtain ⟨x1, y1⟩ := q
    obtain ⟨hlt, hp, hrest⟩ := segsOk_ascending x0 y0 x1 y1 qs hseg
    have hy0 := hfit (x0, y0) (by simp)
    have hy1 := hfit (x1, y1) (by simp)
    unfold evalSeg
    by_cases h : x < x1
    · simp only [h, ite_true]
      obtain ⟨q, hq, hf, c1, c2⟩ := segment_eval x0 y0 x1 y1 x hy0 hy1 hlt hp hlo h
      have b0 := hb (x0, y0) (by simp)
      have b1 := hb (x1, y1) (by simp)
      simp only at b0 b1
      refine ⟨y0 + q, ?_, hf, ?_⟩
      · rw [hq]; simp [narrowI32, hf]
      · by_cases h2 : y0 ≤ y1
        · have := c1 h2; omega
        · have := c2 (by omega); omega
    · simp only [h, ite_false]
      have hlast : lastPoint (x0, y0) ((x1, y1) :: qs) = lastPoint (x1, y1) qs := rfl
      rw [hlast] at hx
      exact ih x1 y1 hrest (fun p hp => hfit p (List.mem_cons_of_mem _ hp))
        (by omega) hx (fun p hp => hb p (List.mem_cons_of_mem _ hp))

/-- The first point is the value at and below its abscissa; the last point is the value
at and above its own. Neither clamp reads an interior product. -/
theorem curveEval_clamps (p : Int × Int) (rest : List (Int × Int)) (x : Int) :
    (x ≤ p.1 → curveEval (p :: rest) x = some p.2) ∧
    ((lastPoint p rest).1 ≤ x → p.1 < x → curveEval (p :: rest) x = some (lastPoint p rest).2) := by
  constructor
  · intro h; unfold curveEval; simp [h]
  · intro h1 h2
    unfold curveEval
    have : ¬ x ≤ p.1 := by omega
    simp [this, h1]

/-- Evaluation of an accepted curve over `i32` ordinates is total (no `mul_div`
precondition or narrowing can fail) and stays inside every interval that contains
all ordinates, in particular inside `i32`. -/
theorem curveEval_total (pts : List (Int × Int)) (x lo hi : Int)
    (hv : curveValid pts = true) (hfit : ∀ p ∈ pts, FitsI32 p.2)
    (hb : ∀ p ∈ pts, lo ≤ p.2 ∧ p.2 ≤ hi) :
    ∃ v, curveEval pts x = some v ∧ lo ≤ v ∧ v ≤ hi := by
  match pts, hv, hfit, hb with
  | [], hv, _, _ => unfold curveValid at hv; simp at hv
  | p :: rest, hv, hfit, hb =>
    have hseg : segsOk (p :: rest) = true := by
      unfold curveValid at hv
      simp only [Bool.and_eq_true] at hv
      exact hv.2
    unfold curveEval
    by_cases h1 : x ≤ p.1
    · simp only [h1, ite_true]; exact ⟨p.2, rfl, hb p (by simp)⟩
    · simp only [h1, ite_false]
      by_cases h2 : (lastPoint p rest).1 ≤ x
      · simp only [h2, ite_true]
        have hmem : ∀ (q : Int × Int) (l : List (Int × Int)), lastPoint q l ∈ q :: l := by
          intro q l
          induction l generalizing q with
          | nil => simp [lastPoint]
          | cons r rs ih =>
            have := ih r
            show lastPoint r rs ∈ q :: r :: rs
            exact List.mem_cons_of_mem _ this
        exact ⟨(lastPoint p rest).2, rfl, hb _ (hmem p rest)⟩
      · simp only [h2, ite_false]
        obtain ⟨x0, y0⟩ := p
        obtain ⟨v, hv', hf, h3, h4⟩ := evalSeg_total rest x0 y0 x hseg hfit (by simp at h1; omega)
          (by simp at h2 ⊢; omega) lo hi hb
        exact ⟨v, hv', h3, h4⟩

/-- Positive witnesses: the smallest and the largest accepted sizes, and the examples
of the production tests. -/
theorem curve_accepts_two_points : curveValid [(0, 0), (1, 1)] = true := by decide

theorem curve_accepts_eight_points :
    curveValid [(0, 0), (1, 1), (2, 2), (3, 3), (4, 4), (5, 5), (6, 6), (7, 7)] = true := by decide

theorem curve_accepts_extreme_endpoints :
    curveValid [(i32Min, -2), (i32Max, i32Max)] = true ∧
    curveValid [(0, i32Min), (1, i32Max)] = true := by decide

theorem curve_example_values :
    curveEval [(-300, 1000), (0, 800), (200, 100), (400, 0)] (-1000) = some 1000 ∧
    curveEval [(-300, 1000), (0, 800), (200, 100), (400, 0)] 0 = some 800 ∧
    curveEval [(-300, 1000), (0, 800), (200, 100), (400, 0)] 100 = some 450 ∧
    curveEval [(-300, 1000), (0, 800), (200, 100), (400, 0)] 1000 = some 0 := by decide

/-- Negative witnesses of the constructor's refusals. -/
theorem curve_refuses_one_point : curveValid [(0, 0)] = false := by decide

theorem curve_refuses_nine_points :
    curveValid [(0, 0), (1, 1), (2, 2), (3, 3), (4, 4), (5, 5), (6, 6), (7, 7), (8, 8)] = false := by
  decide

theorem curve_refuses_duplicate_abscissa : curveValid [(0, 0), (0, 1)] = false := by decide

theorem curve_refuses_descending_abscissa : curveValid [(5, 0), (4, 1)] = false := by decide

theorem curve_refuses_overflowing_interior_product :
    curveValid [(i32Min, i32Min), (i32Max, i32Max)] = false ∧
    curveValid [(i32Min, -3), (i32Max, i32Max)] = false ∧
    curveValid [(i32Min, 2), (i32Max, i32Min)] = false := by decide

end Aincrad.Foundation
