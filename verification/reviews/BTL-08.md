# BTL-08: independent statement review

Verdict: claim-overstated; the full public obligation is not certified by these statements.

Contract: Actual contact is distinct from intended target.

The sole conclusion characterizes an interceptor: distinct from attacker and target, same side as target, a current ward, and active life. Although the definition checks equal bands, that condition is absent from the registered conclusion and the docstring's description. Neither intent nor actual contact, hit location, damage recipient, graze or armor stop appears in the conclusion.

A positive nonvacuous ward exists in the shared three-actor fixture: actor index 2 protects index 1 through tick 10 and `interceptor warded 0 1 = some 2`; their bands match. This satisfies the theorem's success premise, rather than relying on a model that never intercepts.

The cheapest weak strike logs a valid interceptor but applies damage and attribution to the originally intended target. The registered theorem is unaffected. A second weak model ignores distance when choosing the protector yet meets every stated conclusion. Register a relationship between stored intended actor/part and actual contacted actor/part, with damage and credit using contact, and include graze/armor-stop outcomes. This finding concerns the statement's scope; the reviewed `FS.strike` definition already distinguishes the protector from the intended target for the modeled plain hit.

The exact registered declarations below were checked in the elaborated environment as `Aincrad.Battle.*`. Their referenced definitions were inspected independently. Positive kernel controls and the shared fixture are retained in [SUMMARY-battle.md](SUMMARY-battle.md).

```lean
theorem interceptor_is_a_ward_keeper (s : FS) (attacker target p : Nat)
    (h : interceptor s attacker target = some p) :
    p ≠ target ∧ p ≠ attacker ∧ s.sideOf p = s.sideOf target ∧
      ((s.fx? p).bind (·.protecting)).any (fun (w, u) => w = target && s.now < u) = true ∧
      s.life p = .active
```
