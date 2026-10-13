# BTL-07: independent statement review

Verdict: scoped-fragment; the full public obligation is not certified by these statements.

Contract: Restricted targeting selects an eligible specific part; preferred targeting differs.

Selection implies `partReason = none`; explicit ineligible parts resolve to `ok none`; gone parts cannot be eligible; weighted candidates are eligible. The eligibility definition checks part existence, condition and restricting tag. It does not cover height, visibility, material or armor occlusion. The registered statements also do not require selection to succeed when a valid restricted part exists, or state the preferred-targeting distribution/behavior.

The kernel controls select specific head part 2, with its restricting tag, from the admitted shared body. After destroying that head, the same explicit selection resolves to `ok none`. There is also a positive weighted torso candidate. Thus the success/membership premises and the later ineligibility premise are independently satisfiable. These are computed selection/eligibility predicates, not caller-provided truth values.

A cheapest weakened selector always returns `none`: its success implication is vacuous, while the other helper statements remain true. A better distinguishing case is two eligible heads with an explicit requested part, followed by loss during startup, and a preferred attack on a headless target. Require existence/choice guarantees and the composed action lifecycle, retaining the distinction between cancellation before release and a later released blow that finds no part.

The exact registered declarations below were checked in the elaborated environment as `Aincrad.Battle.*`. Their referenced definitions were inspected independently. Positive kernel controls and the shared fixture are retained in [SUMMARY-battle.md](SUMMARY-battle.md).

```lean
theorem selectPart_is_eligible (fp : FightPack) (s : FS) (t : Nat) (ab : AbilityDef)
    (aim : Option Nat) (p : Nat) (h : selectPart fp s t ab aim = some p) :
    partReason fp s t ab p = none

theorem locate_ineligible_part_is_none (fp : FightPack) (s : FS) (t : Nat) (ab : Option AbilityDef)
    (p : Nat) (h : locateEligible fp s t ab p = false) : locate fp s t ab (some p) = .ok none

theorem gone_part_is_not_eligible (fp : FightPack) (s : FS) (t : Nat) (ab : Option AbilityDef)
    (p : Nat) (f : Fighter) (hf : s.fs[t]? = some f) (hg : f.cond p = .gone) :
    locateEligible fp s t ab p = false

theorem weighted_parts_are_eligible (fp : FightPack) (s : FS) (t : Nat) (ab : Option AbilityDef)
    (p : Nat) (h : p ∈ locateWeighted fp s t ab) : locateEligible fp s t ab p = true
```
