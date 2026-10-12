/-!
Small-width exhaustive analogue of Lemire's bounded draw.

The 32-bit uniformity of `range` (every output of `lo..hi` is reached by the same
number of accepted raw draws) is not proved in general here. The same construction at
width `W` is checked exhaustively for every span, which is the algebra the production
code shares: accepted raw values `x` with `(x * span) mod 2^W >= 2^W mod span`, output
`x * span / 2^W`.
-/

namespace Aincrad.Foundation

/-- The number of raw `W`-bit draws that are accepted and map to output `r`. -/
def lemireCount (W span r : Nat) : Nat :=
  ((List.range (2 ^ W)).filter fun x =>
    decide (2 ^ W % span ≤ x * span % 2 ^ W) && decide (x * span / 2 ^ W = r)).length

/-- At width 6, for every span `1..63` every output is reached by exactly
`(2^6 - 2^6 mod span) / span` accepted draws: the accepted draws are equally spread. -/
theorem lemire_uniform_width_6 :
    ∀ span ∈ List.range' 1 63, ∀ r ∈ List.range span,
      lemireCount 6 span r = (2 ^ 6 - 2 ^ 6 % span) / span := by decide +kernel

/-- The rejection count of the same width is exactly `2^W mod span`: the number of raw
values whose low product falls below the threshold. -/
theorem lemire_rejects_width_6 :
    ∀ span ∈ List.range' 1 63,
      ((List.range (2 ^ 6)).filter fun x => decide (x * span % 2 ^ 6 < 2 ^ 6 % span)).length
        = 2 ^ 6 % span := by decide +kernel

end Aincrad.Foundation
