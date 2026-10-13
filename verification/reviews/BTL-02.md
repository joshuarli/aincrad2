# BTL-02: independent statement review

Verdict: scoped-fragment; the full public obligation is not certified by these statements.

Contract: Removal propagates through the subtree and recomputes survival dependencies.

`setCondition_gone_subtree` establishes that every descendant is gone when a live, in-range part is lost on a correctly sized fighter. The closure and shuffled-order statements express ancestry and traversal order; the neck witness confirms that the torso remains sound. These are meaningful general subtree guarantees. None of the registered conclusions states that settlement recomputes the fighter's survival/life state or invalidates dependent sources.

All preconditions hold for the shared sound three-part fighter, part 1, descendant 2: list length equals body size, the root of the loss is live and in range, and `hangsFrom 1 2 = true`. The neck above a vital head is therefore not excluded by an impossible premise.

The cheapest weakened model performs the correct subtree mutation but leaves an active fighter alive after its ungrouped vital child is gone. Every registered subtree/order statement can remain true. The current `setCondition` refreshes capacities and gear; life checking is a separate settlement operation. The contract needs a registered composed postcondition showing survival settlement uses the updated conditions. No child-loss trigger behavior is certified here.

The exact registered declarations below were checked in the elaborated environment as `Aincrad.Battle.*`. Their referenced definitions were inspected independently. Positive kernel controls and the shared fixture are retained in [SUMMARY-battle.md](SUMMARY-battle.md).

```lean
theorem hangsFrom_mem_below (b : BodyDef) (p i : Nat) (h : b.hangsFrom p i = true) :
    i ∈ b.below p

theorem below_shuffled_order : shuffled.below 2 = [2, 3, 1]

theorem setCondition_gone_subtree (pk : Pack) (f : Fighter) (part : Nat)
    (hlen : f.parts.length = pk.body.size) (hpart : part < pk.body.size)
    (hlive : f.cond part ≠ .gone) (j : Nat) (hj : pk.body.hangsFrom part j = true) :
    ((setCondition pk f part .gone).1).cond j = .gone

theorem neck_loss_takes_the_head :
    let f := (setCondition (bodyPack neckBody (some 1)) (freshFighter 3) 1 .gone).1
    f.cond 2 = .gone ∧ f.cond 1 = .gone ∧ f.cond 0 = .sound
```
