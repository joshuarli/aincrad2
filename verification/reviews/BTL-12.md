# BTL-12: independent statement review

Verdict: scoped-fragment; the full public obligation is not certified by these statements.

Contract: Released effects follow their authored lifecycle after source loss or death.

The theorem preserves one work slot containing a projectile through any list of `invalidStep` calls. It establishes a useful local property independent of the source's life. It does not prove that the projectile remains scheduled, reaches delivery once, or retires after impact, nor that a sustained effect is invalidated according to its authored dependency. It also does not describe status-owned work or fight-end retirement.

The delivery premise is satisfiable with ability 0 authored as a projectile and a real work slot. With the source actor dead, the kernel checks projectile work is retained by `cancelInvalidWork`, while the same work authored as sustained is retired. The latter is a review control, not part of the registered theorem. Work is not assumed valid to obtain the projectile preservation result.

The cheapest weak invalidation does nothing for every delivery kind. It preserves projectiles exactly as stated but keeps a beam alive after its source dies. A different weak scheduler discards every projectile's impact occurrence while retaining its work slot; the theorem still passes. Require lifecycle statements on scheduling, delivery and retirement, including source loss before/after release and sustained termination. Claims must name the release boundary and the authored policy.

The exact registered declarations below were checked in the elaborated environment as `Aincrad.Battle.*`. Their referenced definitions were inspected independently. Positive kernel controls and the shared fixture are retained in [SUMMARY-battle.md](SUMMARY-battle.md).

```lean
theorem cancelInvalidWork_keeps_projectiles (fp : FightPack) (i : Nat) (w : Work) (travel : Nat)
    (hd : (fp.ability? w.action.ability).map (fun (d : AbilityDef) => d.delivery) =
      some (Delivery.projectile travel)) :
    ∀ (l : List Nat) (s : FS), s.work[i]? = some (some w) →
      (l.foldl (FS.invalidStep fp) s).work[i]? = some (some w)
```
