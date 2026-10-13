import Aincrad.Durability.ConnectedControls

open Aincrad.Durability.Connected

-- Deliberately false: distinct outputs may not reuse the same committed identity.
theorem repeated_ordinal_is_unique :
    ((weakNumbered 0 2 [.projection 0 ⟨0,1,true⟩,.projection 1 ⟨1,1,true⟩]).map (·.id)).Nodup := by decide
