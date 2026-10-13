# BTL-11: independent statement review

Verdict: claim-overstated; the full public obligation is not certified by these statements.

Contract: Losing a required source/capability invalidates the unreleased action and future starts.

The only registered theorem is `released_action_survives_source_loss`. Its premise is that the action is already released, and its conclusion is that the loss step leaves the entire state unchanged. This is a useful release-preservation fragment of BTL-12. It does not state this obligation's two requirements: cancellation of an unreleased action and refusal of future starts after loss of source/capability.

All premises are satisfiable on a concrete startup clock holding the shared action with `released = true`; the source part is actually gone, and the step preserves the state. A paired kernel control sets the release flag false and checks the current definitions clear the pending action, while a ready occurrence for the lost anchor is ignored. These controls show the intended difference without changing the registered conclusion.

The cheapest weak `lostStep` is the identity function. It passes the registered released-action statement for all states and fails unreleased cancellation. Likewise, a `ready`/submit path that allows a lost tail or unusable weapon is unconstrained here. Register both negative-source postconditions, with a positive surviving source that can still start. Source/capability loss must be read from authored dependencies; the predicate must not simply assume that cancellation already happened.

The exact registered declarations below were checked in the elaborated environment as `Aincrad.Battle.*`. Their referenced definitions were inspected independently. Positive kernel controls and the shared fixture are retained in [SUMMARY-battle.md](SUMMARY-battle.md).

```lean
theorem released_action_survives_source_loss (fp : FightPack) (a : Nat) (s : FS) (c : Nat)
    (k : Clock) (act : Action) (hk : (s.fx? a).bind (·.clock? c) = some k)
    (hact : k.action = some act) (hr : act.released = true) : FS.lostStep fp a s c = s
```
