# BTL-16: independent statement review

Verdict: claim-overstated; the full public obligation is not certified by these statements.

Contract: True boss defeat emits the decisive milestone once and applies the tide rule before the next affected decision.

The registered statements bound a tide update, suppress third-side tide movement, make dying an already dead fighter a no-op, and test five numeric shifts. None states that true defeat causes a decisive milestone, that false death/phase change does not, that it occurs exactly once over reachable traces, or that tide is updated before the next affected decision.

Every precondition is possible: the shared bounded tide starts at zero; its decisive actor dies once and emits one milestone with tide 75; a repeat is unchanged. A three-side control satisfies the third-side premise. These kernel controls exercise a positive milestone rather than only the already-dead path. The numeric registered witnesses include an opposing large tide, but remain concrete examples rather than the event/decision ordering property.

The cheapest weakened `fDie` still marks the actor dead and is idempotent but omits the milestone and tide call. Independently correct `moveTide` and `tideShift` preserve all registered statements. Another weak path queues the correct tide update after the next ready decision. Add a composed defeat theorem and trace ordering/uniqueness invariant, with guards alive, two decisive actors, zero-start/false death and phase-only transitions. No production ordering or boss-reset behavior was independently inspected.

The exact registered declarations below were checked in the elaborated environment as `Aincrad.Battle.*`. Their referenced definitions were inspected independently. Positive kernel controls and the shared fixture are retained in [SUMMARY-battle.md](SUMMARY-battle.md).

```lean
theorem moveTide_bounded (fp : FightPack) (s : FS) (shift : Int)
    (hb : 0 ≤ fp.tideBound) (h : -fp.tideBound ≤ s.tide ∧ s.tide ≤ fp.tideBound) :
    -fp.tideBound ≤ (s.moveTide fp shift).tide ∧ (s.moveTide fp shift).tide ≤ fp.tideBound

theorem third_side_fall_moves_no_tide (fp : FightPack) (s : FS) (a : Nat)
    (h : 2 ≤ s.sideIndex (s.sideOf a)) : s.decisiveFall fp a = s

theorem fDie_dead_is_noop (fp : FightPack) (s : FS) (a : Nat) (f : Fighter) (x : FX)
    (hf : s.fs[a]? = some f) (hx : s.fx? a = some x) (hd : f.life = .dead) : s.fDie fp a = s

theorem tide_rule_witnesses :
    tideShift 25 75 100 0 1 = 75 ∧        -- from level: to surging
    tideShift 25 75 100 75 1 = 25 ∧       -- one more step, to the bound
    tideShift 25 75 100 100 1 = 0 ∧       -- at the bound: nothing
    tideShift 25 75 100 (-75) (-1) = -150 ∧  -- from the opposing maximum: across, to surging
    tideShift 25 75 1000 (-1000) 1 = 1075
```
