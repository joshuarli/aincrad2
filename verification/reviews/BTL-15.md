# BTL-15: independent statement review

Verdict: scoped-fragment; the full public obligation is not certified by these statements.

Contract: Extraction, severed-part loot and rewards consume eligible identities at most once.

`extract_at_most_once` establishes that immediately consuming the same carried injury twice through the same ledger yields nothing the second time. Eligibility is detached and gone, so crippled is not extraction. Counter advance and structural ID retention are useful supporting facts. The theorem contains no reward, loot item, actor namespace, epoch, concurrent claim or world transaction, and no trace-wide monotone ledger invariant.

The success premise is satisfiable: a detached gone injury with ID 0 is consumed from an empty ledger, producing ledger [0], and repeating with that result yields none. A crippled version is refused. Thus this is not an all-refusal proof. Eligibility is a concrete condition/detachment check, not an arbitrary input Boolean.

The cheapest counterexample discards the returned ledger, restores an empty one, and consumes the same injury again; the retained kernel control succeeds twice across that reset. Alternatively, issue reward/loot twice while updating the ledger once. The registered theorem still holds. IDs are allocated per fighter, so any world ledger must also state its actor/body/epoch namespace rather than treating an unqualified Nat as globally unique. The register explicitly limits resets to an epoch; that limit must narrow the public claim and be encoded in the identity/trace invariant.

The exact registered declarations below were checked in the elaborated environment as `Aincrad.Battle.*`. Their referenced definitions were inspected independently. Positive kernel controls and the shared fixture are retained in [SUMMARY-battle.md](SUMMARY-battle.md).

```lean
theorem extract_at_most_once (l l' : Ledger) (i : CarriedInjury)
    (h : extract l i = some l') : extract l' i = none

theorem crippled_is_not_extracted (l : Ledger) (i : CarriedInjury) (h : i.condition ≠ .gone) :
    extract l i = none

theorem allocateInjury_fresh (f : Fighter) :
    (allocateInjury f).1 = f.nextInjury ∧ (allocateInjury f).2.nextInjury = f.nextInjury + 1

theorem withInjury_keeps_identity (f : Fighter) (part id : Nat)
    (h : (f.part part).injury = some id) : withInjury f part = f
```
