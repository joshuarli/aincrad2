# BTL-10: independent statement review

Verdict: claim-overstated; the full public obligation is not certified by these statements.

Contract: Ability instances keep source identity and the intended sharing of clocks/resources.

The two occurrence theorems ignore a mismatched clock generation; the submit theorem refuses a nonzero controller generation after basic actor, known-instance and sight checks. They do not state source-instance uniqueness, two identical abilities on distinct source parts, intended clock binding/sharing, cooldown or resource independence. Controller generation and clock generation are different concepts in this model; the former is always zero.

Every premise can hold: the shared actor has a known instance and clock generation zero, so occurrence generation one is stale; both ready and resolve are unchanged. In a pending, sighted, non-ended state a otherwise valid actor/ability/target input succeeds with generation zero and is refused with generation one. No theorem assumes source availability or clock sharing as a conclusion disguised in a predicate.

The cheapest weak grant function collapses every identical Bite into one instance/clock. All stale-generation checks remain true. Another weak binding puts both heads on clock zero, coupling their recovery. Add statements over `grantKnown`, `boundClock`, clock updates and resource ownership, with two active same-definition sources and one lost. Rebinding must identify the source and epoch actually used by pending work; refusing caller-supplied nonzero generations alone does not establish that.

The exact registered declarations below were checked in the elaborated environment as `Aincrad.Battle.*`. Their referenced definitions were inspected independently. Positive kernel controls and the shared fixture are retained in [SUMMARY-battle.md](SUMMARY-battle.md).

```lean
theorem ready_with_a_stale_generation_is_ignored (fp : FightPack) (s : FS) (a c gen : Nat)
    (k : Clock) (hk : (s.fx? a).bind (·.clock? c) = some k) (f : Fighter) (hf : s.fs[a]? = some f)
    (hg : k.generation ≠ gen) : s.ready fp a c gen = s

theorem resolve_with_a_stale_generation_is_ignored (fp : FightPack) (s : FS) (a c gen : Nat)
    (k : Clock) (hk : (s.fx? a).bind (·.clock? c) = some k) (hg : k.generation ≠ gen) :
    s.resolveAction fp a c gen = .ok s

theorem nonzero_generation_is_stale (fp : FightPack) (s : FS) (i : Submit) (a c : Nat) (x : FX)
    (kn : Known) (hov : s.over = false) (hp : s.pending = some (a, c)) (ha : s.actorId a = i.actor)
    (hx : s.fx? a = some x) (hk : x.known[i.instance_]? = some kn)
    (hv : ((s.fs[a]?).any fun f => f.visual fp.pk) = true) (hg : i.generation ≠ 0) :
    s.submit fp i = .error "stale-source"
```
