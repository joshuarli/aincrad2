# 43 Waiting: the decision is not due, and the realm moves

**Decides.** Nothing now; it shows when the next decision opens and what happens if it is not answered. Protocol: the person's current `action` (an hour of hunting) is running; a queued intention (`set-plan` or `act` with `not_before`) begins at its end; with none, the standing plan acts, and its fallback is a wait or rest (protocol section 9).

**Pattern.** The reference screen's shell, with the rust block saying when the next decision opens, then the phases of the stretch laid on one line (walked, hunting, yours to answer or the policy's) with a needle for now. Under it, how time passes and the policy, side by side, and what waits for the person.

**The lockstep and wall-pace boundary.** In the text client (`worldlab play`) the world stops until a Turn arrives. The live realm never stops (`serve` paces one real millisecond to one simulation millisecond, `docs/OPERATIONS.md`), so the screen says: one minute of the realm is one minute of yours, closing the page changes nothing, nobody stops for you, and an answer can be queued early.

**Colors that carry meaning.** The hunting phase takes battle's kind color, the finished walk the rule color, the answer to come muted; rust only on the one block.

**Cut.** The hunt's result (it is not known until 19:10), the fight, the place's town lists, a countdown number that would need a script.

**Data.** `printf 'travel 1\nhunt 1h\nlook\nquit\n' | target/debug/worldlab play --as 58 --seed 1 --players 100 --floors 5 --day-cap 9`: travel took 10 minutes (18:00 to 18:10, +80 XP), an hour of hunting then runs to 19:10 (`hunt` accepts 1 hour; 2 and 4 are `invalid-params`). The policy is the Observation's day-0 policy line. 18:40, "now", is a design choice standing for the live clock.

**Bet.** Waiting is told as a stretch of realm time with the person's own place on it, so the boundary between a lockstep game and a persistent one is visible instead of explained.

**Questions.** (1) The Observation carries `policy` (reflexes) but not the `StandingPlan` (expiry, permitted activities, spending limit, mode) the client needs to say what will really happen at 19:10; "waits where you stand" is the protocol's stated fallback, not a read plan. (2) The client needs the end instant of the running activity; `self` carries the activity, which should be confirmed to be enough.
