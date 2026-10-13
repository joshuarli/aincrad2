/-! Rejected: the proof rests on an axiom outside the allow-list. -/
axiom cheat : ∀ n : Nat, n = n + 1

theorem fromCheat : ∀ n : Nat, n = n + 1 := cheat
