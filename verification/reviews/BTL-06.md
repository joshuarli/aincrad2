# BTL-06: independent statement review

Verdict: scoped-fragment; the full public obligation is not certified by these statements.

Contract: Detached tissue no longer contributes physiology; stump trauma and dropped equipment apply once.

The wound theorem proves zero bleeding when every wound-bearing part is gone. The stump theorem excludes a gone immediate parent; it does not state the total trauma/physiology result. The equipment theorem emits no drop events when all gear is already lost. It does not state per-item preservation in a mixed lost/live inventory or an at-most-once event invariant across a fight.

Premises have nonempty witnesses. A live neck wound bleeds 5, and the same wound bleeds zero after losing the neck. Losing the torso of the two-weapon fixture makes both pieces lost, so the all-lost premise holds without an empty inventory. A separate blood-bearing neck stump has a sound parent, an open stump at the neck, no open child stump, and total stump bleed 5. Dropping the already lost hand weapon again emits nothing even with the other carried weapon still present.

The cheapest weak model doubles `stumpBleed` while keeping `openStump` and wound filtering unchanged. Every registered conclusion still holds. Alternatively, duplicate a prior lost item's drop when another live item drops; the all-lost theorem excludes that mixed case. Require per-identity drop/event preservation and a general total-stump/physiology invariant. The definitions' `liveWound` uses gone condition rather than detached flag, so any detached-implies-gone prerequisite also needs a reachable-state invariant.

The exact registered declarations below were checked in the elaborated environment as `Aincrad.Battle.*`. Their referenced definitions were inspected independently. Positive kernel controls and the shared fixture are retained in [SUMMARY-battle.md](SUMMARY-battle.md).

```lean
theorem woundBleed_zero_when_parts_gone (pk : Pack) (f : Fighter)
    (h : ∀ w ∈ f.wounds, f.cond w.part = .gone) : woundBleed pk f = 0

theorem openStump_topmost (pk : Pack) (f : Fighter) (p q : Nat) (h : openStump pk f p = true)
    (hq : pk.body.parent p = some q) : f.cond q ≠ .gone

theorem dropGear_skips_lost (pk : Pack) (f : Fighter) (below : List Nat)
    (h : ∀ g ∈ f.gear, g.lost = true) : (dropGear pk f below).2 = []

theorem detached_wound_does_not_bleed :
    let g := (setCondition bleedPack woundedNeck 1 .gone).1
    woundBleed bleedPack woundedNeck = 5 ∧ woundBleed bleedPack g = 0
```
