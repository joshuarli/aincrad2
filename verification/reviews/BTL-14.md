# BTL-14: independent statement review

Verdict: scoped-fragment; the full public obligation is not certified by these statements.

Contract: Injury/treatment/body state survives battle-world-battle without implicit healing or identity reassignment.

The identity theorem propagates preexisting bounds on wound/structural IDs into carryover. The allocation theorem advances a counter, and `withInjury` retains an existing structural ID. Round-trip preservation is one concrete maimed fighter, not a universal battle-world-battle or treatment theorem. World writeback/healing is absent, and the carryover structure does not carry every physiological field.

Preconditions are satisfiable with actual injury content: `maimed` has wound ID 0, a structural ID below its next counter, and a nonempty carryover. The kernel checks all wound IDs and all stored part IDs are below the counter; off-list parts have no ID by definition. Reentry preserves this fixture's conditions, wound care/bleeding counters, structural IDs and next counter. This does not assume the desired round trip as an input predicate.

The cheapest weak reentry resets care or restores a crippled part on any actor other than the one fixed witness; all registered conclusions survive. A weak world writeback discards treatment while leaving battle-to-battle reentry untouched. ID bounds alone also do not imply uniqueness. State preservation over arbitrary admitted/reachable carryover, with treatments distinguishing bleeding control from structural repair, and compose through the world boundary. Name any deliberately excluded fields or treatment transitions.

The exact registered declarations below were checked in the elaborated environment as `Aincrad.Battle.*`. Their referenced definitions were inspected independently. Positive kernel controls and the shared fixture are retained in [SUMMARY-battle.md](SUMMARY-battle.md).

```lean
theorem carryover_ids_below_next (pk : Pack) (f : Fighter)
    (hw : ∀ w ∈ f.wounds, w.id < f.nextInjury)
    (hp : ∀ i id, (f.part i).injury = some id → id < f.nextInjury) :
    ∀ x ∈ (carryover pk f).injuries, x.id < f.nextInjury

theorem carryover_roundtrip_witness :
    let g := enterFighter maimedPack (reenter maimedPack maimed)
    g.conds = maimed.conds ∧ g.nextInjury = maimed.nextInjury ∧
    g.parts.map (·.injury) = maimed.parts.map (·.injury) ∧
    g.parts.map (·.detached) = maimed.parts.map (·.detached) ∧ g.vitality = maimed.vitality ∧
    g.wounds = maimed.wounds

theorem allocateInjury_fresh (f : Fighter) :
    (allocateInjury f).1 = f.nextInjury ∧ (allocateInjury f).2.nextInjury = f.nextInjury + 1

theorem withInjury_keeps_identity (f : Fighter) (part id : Nat)
    (h : (f.part part).injury = some id) : withInjury f part = f
```
