import Aincrad.Durability.Protocol

open Aincrad.Durability

-- Deliberately false: checking position alone does not reject a superseded owner.
theorem weak_fence_is_safe : weakCommit (takeover initial) 0 = false := by decide
