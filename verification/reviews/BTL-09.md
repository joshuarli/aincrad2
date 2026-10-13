# BTL-09: independent statement review

Verdict: claim-overstated; the full public obligation is not certified by these statements.

Contract: Every affected target meets its own spatial/selector contract at validation.

The sole theorem establishes band distance at most reach for expanded targets of non-own-targeting abilities. It says nothing about side, selector, part eligibility or validation time; own-targeting area shapes are expressly outside its quantified guarantee. Expansion and delivery are different operations, and no registered statement relates each delivered effect to a fresh per-target validation.

The membership premise is satisfiable: target index 1 lies in the expansion of the shared single-target enemy action, at distance zero. As a scope counterexample, the kernel checks that `expand` can include an in-range same-side primary for an enemy ability even though `targetable` rejects it. This deliberately bypasses submit's filtering; it demonstrates that expansion membership plus reach is not selector legality, not that a submitted action can reach that state.

The cheapest weak expansion returns every fighter within reach, regardless of selector. Its reach theorem is true, but the public contract fails. A wind-up counterexample moves a secondary target out of reach or removes its restricted part after the start; checking only the primary/start cannot satisfy the contract. State a per-affected-target legality theorem at the relevant validation/resolution boundary, including secondary targets and the own-area cases.

The exact registered declarations below were checked in the elaborated environment as `Aincrad.Battle.*`. Their referenced definitions were inspected independently. Positive kernel controls and the shared fixture are retained in [SUMMARY-battle.md](SUMMARY-battle.md).

```lean
theorem expand_stays_within_reach (fp : FightPack) (s : FS) (a : Nat) (ab : AbilityDef)
    (primary : Option Nat) (t : Nat) (hab : ab.target ≠ .own) (h : t ∈ s.expand fp a ab primary) :
    bandDist (s.band a) (s.band t) ≤ ab.reach
```
