# BTL-05: independent statement review

Verdict: scoped-fragment; the full public obligation is not certified by these statements.

Contract: Local injuries alter only declared capabilities and dependencies.

The universal theorem says the penalty is zero for a capacity outside every wound's explicit nonempty impairment list. It does not show that aggregate capacities, dependencies or ability availability are unchanged. The eye fixture preserves grip capacity 0, but that capacity is zero in the fixture; it does not test a functioning unrelated capability such as casting.

The quantified wound premise is not vacuous: the retained witness has one bleeding wound whose definition impairs capacity 1 with penalty 500. The kernel checks penalty 500 on capacity 1 and zero on capacity 0. A stronger review control adds casting 1000 on the torso, destroys both eyes, and checks casting remains 1000 while sight is lost. That control is an independent witness, not a newly registered theorem.

A cheap weakened refresh zeroes casting whenever sight disappears, while leaving `woundPenalty` and the original eye fixture untouched. It satisfies the registered conclusions. Add a general locality/dependency theorem on observable capacities and a nonzero unaffected-capability witness. Empty impairment lists mean unrestricted penalties in these definitions; do not silently reinterpret them as affecting nothing.

The exact registered declarations below were checked in the elaborated environment as `Aincrad.Battle.*`. Their referenced definitions were inspected independently. Positive kernel controls and the shared fixture are retained in [SUMMARY-battle.md](SUMMARY-battle.md).

```lean
theorem woundPenalty_zero_off_declared (pk : Pack) (f : Fighter) (i cap : Nat)
    (h : ∀ w ∈ f.wounds, ∀ d, pk.wounds[w.wound]? = some d → d.impairs ≠ [] ∧ cap ∉ d.impairs) :
    woundPenalty pk f i cap = 0

theorem eye_loss_witness :
    let one := (setCondition eyePack sighted 2 .gone).1
    let two := (setCondition eyePack one 3 .gone).1
    let again := setCondition eyePack two 3 .gone
    sighted.anatomy = some { liveHeads := 1, workingHeads := 1, liveEyes := 2, workingEyes := 2,
                             sight := true } ∧
    one.anatomy = some { liveHeads := 1, workingHeads := 1, liveEyes := 1, workingEyes := 1,
                         sight := true } ∧
    two.anatomy = some { liveHeads := 1, workingHeads := 1, liveEyes := 0, workingEyes := 0,
                         sight := false } ∧
    again.2 = [] ∧ two.capacities.getD 0 0 = sighted.capacities.getD 0 0
```
