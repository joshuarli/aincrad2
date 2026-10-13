# BTL-03: independent statement review

Verdict: scoped-fragment; the full public obligation is not certified by these statements.

Contract: Survival follows the declared creature rule, not a head/vital-tag shortcut.

The grouped rule is accurately stated under the reference-v1 observed early return: any member still present prevents group loss, and the vital tag on a grouped member is ignored. The ordinary nonvital case and monotonicity are universal; redundant-head and no-vital-tag construct witnesses distinguish several useful shortcuts. The conclusions do not cover the whole life-state rule: vitality, blood, downing and subsequent death are separate definitions. Nor is the ungrouped vital-part rule itself a registered universal conclusion.

The grouped premises have a concrete witness at parts 1 and 2 of `twoHeads`, both in group 7, with part 2 sound. The ordinary witness can use the root of `neckBody` with no vital tag. Monotonicity's hypothesis is satisfiable by identical all-gone condition lists; it does not assume the desired survival result. Kernel anchors check one head lost survives, both lost fail, and a no-vital-tag construct does not fail merely because every part is gone.

A cheap weakened rule honors the two-head fixture and grouped rule but ignores an ungrouped vital core on a headless body. It remains monotone and satisfies the ordinary nonvital and construct statements. Add an arbitrary ungrouped vital loss theorem and a non-head vital-core positive control before claiming the full declared creature rule. The observed grouped-vital behavior must remain explicit.

The exact registered declarations below were checked in the elaborated environment as `Aincrad.Battle.*`. Their referenced definitions were inspected independently. Positive kernel controls and the shared fixture are retained in [SUMMARY-battle.md](SUMMARY-battle.md).

```lean
theorem partLost_grouped (b : BodyDef) (v : Option Nat) (c : Conds) (i g : Nat) (d : PartDef)
    (hd : b.part? i = some d) (hg : d.survival = some g) :
    partLost b v c i = !((List.range b.size).any fun j =>
        ((b.part? j).any fun e => e.survival = some g) && c.at j != .gone)

theorem grouped_part_ignores_vital_tag (b : BodyDef) (v : Option Nat) (c : Conds) (i g : Nat)
    (d : PartDef) (hd : b.part? i = some d) (hg : d.survival = some g) :
    partLost b v c i = partLost b none c i

theorem partLost_group_member_standing (b : BodyDef) (v : Option Nat) (c : Conds) (i g j : Nat)
    (d : PartDef) (hd : b.part? i = some d) (hg : d.survival = some g)
    (hj : j < b.size) (e : PartDef) (he : b.part? j = some e) (hge : e.survival = some g)
    (hstand : c.at j ≠ .gone) : partLost b v c i = false

theorem partLost_ordinary (b : BodyDef) (v : Option Nat) (c : Conds) (i : Nat) (d : PartDef)
    (hd : b.part? i = some d) (hs : d.survival = none) (hv : v.any (fun t => d.tags.contains t) = false) :
    partLost b v c i = false

theorem survivalLost_mono (b : BodyDef) (v : Option Nat) (c c' : Conds)
    (h : ∀ i, c.at i = .gone → c'.at i = .gone) :
    survivalLost b v c = true → survivalLost b v c' = true

theorem two_heads_witness :
    let alive := [Cond.sound, .gone, .sound]
    let dead := [Cond.sound, .gone, .gone]
    survivalLost twoHeads (some 1) alive = false ∧ survivalLost twoHeads (some 1) dead = true

theorem construct_witness :
    survivalLost neckBody none [.gone, .gone, .gone] = false
```
