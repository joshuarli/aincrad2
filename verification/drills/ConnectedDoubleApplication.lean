import Aincrad.Durability.ConnectedControls

open Aincrad.Durability.Connected

-- Deliberately false: a ledger without the durable application fence repeats an effect.
theorem repeated_effect_is_once : (weakApply (weakApply [] key0) key0).count key0 ≤ 1 := by decide
