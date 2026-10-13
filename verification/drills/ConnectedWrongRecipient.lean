import Aincrad.Durability.ConnectedControls

open Aincrad.Durability.Connected

-- Deliberately false: removing recipient filtering exposes eligible committed events.
theorem unscoped_reader_is_private : weakPublish applied 0 0 = [] := by decide
