# BTL-04: independent statement review

Verdict: scoped-fragment; the full public obligation is not certified by these statements.

Contract: Wounds require compatible anatomy, material, tissue, mechanism, eligible organs.

`mem_candidates_iff` states real candidate compatibility: not a made part, existing wound definition, every tissue and part tag present, compatible channel and depth band. The vine/bone control demonstrates both rejection and successful candidacy. Structural loss is idempotent for an in-range live part on a correctly sized fighter. These statements are sound fragments, but they do not assert that every wound creation entry point enforces these predicates or that eligible organ selection reaches the chosen, still-existing organ.

All preconditions are satisfiable. The bone witness yields candidate 0 at channel 1 and depth 700, while the vine yields none. A sound three-part fighter satisfies the destruction theorem's length, index and live-part premises; repeating the loss gives no event or state change. The candidate iff does not take an externally supplied compatibility Boolean.

The cheapest weakened model leaves `candidates` and `setCondition` correct but changes a wound-creation path to append an incompatible fracture to a vine, or to append another destruction injury to an already gone organ. The registered helper theorems do not constrain that consumer. A wound-creation postcondition and organ-consumption identity invariant are needed for the public obligation. Keyed draws and precise/armor-mediated blows remain outside this fragment.

The exact registered declarations below were checked in the elaborated environment as `Aincrad.Battle.*`. Their referenced definitions were inspected independently. Positive kernel controls and the shared fixture are retained in [SUMMARY-battle.md](SUMMARY-battle.md).

```lean
theorem mem_candidates_iff (pk : Pack) (p : PartDef) (made : Bool) (ch : Nat) (depth : Int)
    (w : Nat) :
    w ∈ candidates pk p made ch depth ↔
      made = false ∧ ∃ d, pk.wounds[w]? = some d ∧
        (∀ t ∈ d.tissues, t ∈ p.tissues) ∧ (d.channels = [] ∨ ch ∈ d.channels) ∧
        d.depthMin ≤ depth ∧ depth ≤ d.depthMax ∧ (∀ t ∈ d.partTags, t ∈ p.tags)

theorem made_part_takes_no_wound (pk : Pack) (p : PartDef) (ch : Nat) (depth : Int) :
    candidates pk p true ch depth = []

theorem fracture_not_on_vine :
    candidates fracturePack vinePart false 1 700 = [] ∧
    candidates fracturePack bonePart false 1 700 = [0]

theorem setCondition_noop (pk : Pack) (f : Fighter) (part : Nat) (to : Cond)
    (h : ¬ ((f.cond part).rank < to.rank)) : setCondition pk f part to = (f, [])

theorem destroy_twice_is_once (pk : Pack) (f : Fighter) (part : Nat)
    (hlen : f.parts.length = pk.body.size) (hpart : part < pk.body.size)
    (hlive : f.cond part ≠ .gone) :
    let f1 := (setCondition pk f part .gone).1
    setCondition pk f1 part .gone = (f1, [])
```
