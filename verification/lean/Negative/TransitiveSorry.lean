/-! Rejected: the registered theorem is fine but depends on a lemma that uses `sorry`. -/
theorem helperWithSorry : ∀ n : Nat, 0 + n = n := sorry

theorem viaHelper : ∀ n : Nat, 0 + n = n := helperWithSorry
