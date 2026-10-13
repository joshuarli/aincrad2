# BTL-17: independent statement review

Verdict: claim-overstated; the full public obligation is not certified by these statements.

Contract: Reward, kill, phase-learning and morale attribution follow actual target, side, origin and observation.

The sole theorem says a killer on the fallen side leaves the entire state unchanged under `creditKill`. It does not specify an enemy kill's actual recipient, assists, final-hit reward, delayed wound/stump origin, phase observers or morale. The public reward/knowledge/morale obligation is therefore much wider than the statement.

The equal-side premise is satisfiable with actor index 2 and fallen side 1 in the shared fixture; the kernel checks no credit. A positive opposite-side kill increments the killer's tally. Both are computed states, not an externally supplied “correct attribution” predicate.

A concrete model discrepancy is kernel checked: give the fallen actor index 1 attacker history [0,2] and last attacker 0, with sides [0,1,1]. `fDie fp 1` increments index 2's assists although index 2 is on the fallen side. `creditKill` checks the killer's side but increments every other attacker, without a side filter; its comment describes same-killer-side assists. This is a state-level counterexample to the model's described assist rule, not a demonstrated admitted input trace or a Rust defect. It is not rejected by the registered theorem.

The cheapest additional weak model simply awards no opposite-side kills: the same-side theorem still holds. Register exact recipient/side/origin postconditions, phase observation conditions and reward/morale links, with a nonzero positive control for each. Friendly damage in an attacker history must not become enemy-felled assist credit.

The exact registered declarations below were checked in the elaborated environment as `Aincrad.Battle.*`. Their referenced definitions were inspected independently. Positive kernel controls and the shared fixture are retained in [SUMMARY-battle.md](SUMMARY-battle.md).

```lean
theorem friendly_fall_credits_no_kill (s : FS) (killer fallenSide : Nat) (att : List Nat)
    (h : s.sideOf killer = fallenSide) : s.creditKill killer fallenSide att = s
```
