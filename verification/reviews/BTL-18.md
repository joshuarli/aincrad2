# BTL-18: independent statement review

Verdict: claim-overstated; the full public obligation is not certified by these statements.

Contract: Settlement terminates under its ranking/bounds and restores body/source/equipment invariants.

`settleOne_settled` states only that a fighter still present after one anatomy step has no declared survival loss. It does not state vitality/blood, capacity, equipment, source or queue invariants, fixed-point attainment or a decreasing rank. `occ_tie_is_insertion_order` describes the comparator for equal tick/phase/source; it proves no queue ordering, reaction cap or termination property.

The remaining-present antecedent is satisfiable: the shared healthy fighter remains active after settlement and its survival rule is intact. The comparator equal-key premises hold for two work occurrences differing only in sequence. These avoid dead-everybody/vacuous postcondition witnesses. The anatomical and fight settle functions execute a fixed number of passes; the pump can return budget/stall errors. Finite evaluation or unsupported-on-fuel-exhaustion is not a proof that all supported settlements successfully close.

The cheapest weak settle kills every fighter, satisfying the surviving-body implication, while the independent comparator theorem remains true. Another weak settle repairs only survival and leaves a startup action on a lost source or duplicated dropped gear. Require a ranking/bound theorem whose completion result establishes actual domain invariants, plus supported reaction/chained-death controls. A “settled” predicate defined merely as the output of settlement, or a bound that counts fuel while allowing arbitrary failure, would be circular or weaker than the contract.

The exact registered declarations below were checked in the elaborated environment as `Aincrad.Battle.*`. Their referenced definitions were inspected independently. Positive kernel controls and the shared fixture are retained in [SUMMARY-battle.md](SUMMARY-battle.md).

```lean
theorem settleOne_settled (pk : Pack) (f : Fighter) :
    (settleOne pk f).1.life.present = true →
      survivalLost pk.body pk.vital (settleOne pk f).1.conds = false

theorem occ_tie_is_insertion_order (a b : Occ) (ht : a.tick = b.tick) (hp : a.phase = b.phase)
    (hs : a.source = b.source) : a.lt b = decide (a.seq < b.seq)
```
