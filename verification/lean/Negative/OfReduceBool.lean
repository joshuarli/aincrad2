/-! Rejected: `native_decide` trusts the compiler through `Lean.ofReduceBool`. -/
theorem viaNativeDecide : 2 ^ 20 % 7 = 4 := by native_decide
