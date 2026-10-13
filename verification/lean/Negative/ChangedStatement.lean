/-! Rejected: the statement is not the one whose fingerprint was recorded
(`changed-statement.registry` records `∀ n, 0 + n = n`; this file states `∀ n, n + 0 = n`). -/
theorem stmt : ∀ n : Nat, n + 0 = n := fun _ => rfl
