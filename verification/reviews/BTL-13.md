# BTL-13: independent statement review

Verdict: scoped-fragment; the full public obligation is not certified by these statements.

Contract: Equipment use requires real mounts, grip, held/stowed state, source availability.

Successful draw implies an existing weapon definition, grip definition and enough working hands for some inventory index. The two-hand and crippled-mount controls establish useful successful/refused draw and drop behavior. The universal conclusion does not relate that index to the returned item or prove its final mount, slot, grip uniqueness, held/stowed state or source availability.

The success premise is satisfiable: two healthy hands can draw weapon 1, while a crippled off-hand prevents it. The returned success is computed by `drawEquipment`, and the positive inventory is admitted under the model's carried-gear checks. The existing crippled-mount witness emits one drop for the held weapon.

The cheapest weak draw returns success and the unchanged stowed inventory whenever the hand count is adequate. All conclusion predicates and the success/refusal witness survive, but the weapon never becomes held. A weak draw may also mount on a nonexistent hand slot after counting working hands. Add a return-state theorem binding the selected item to valid mounts and allocated grips. The observed carried-but-unusable stow on a gone belt is an explicit scope exception, not evidence that all stowed equipment has a usable mount.

The exact registered declarations below were checked in the elaborated environment as `Aincrad.Battle.*`. Their referenced definitions were inspected independently. Positive kernel controls and the shared fixture are retained in [SUMMARY-battle.md](SUMMARY-battle.md).

```lean
theorem draw_requires_hands (pk : Pack) (f : Fighter) (eq : Nat) (r : Fighter × List Ev)
    (h : drawEquipment pk f eq = some r) :
    ∃ e gr index, pk.equip? eq = some e ∧ pk.grip = some gr ∧ e.isWeapon = true ∧
      max e.hands 1 ≤ (drawHands pk f index gr).length

theorem two_handed_draw_needs_two_hands :
    (drawEquipment handsPack bothHands 1).isSome = true ∧
    (drawEquipment handsPack oneHand 1).isNone = true

theorem crippled_mount_drops_the_weapon :
    let f := { bothHands with parts := setAt bothHands.parts 1 { (bothHands.part 1) with cond := .crippled } }
    let r := dropGear handsPack f [1]
    (r.1.gear.map (·.lost)) = [true, false] ∧ r.2 = [Ev.dropped 1 0 0]
```
