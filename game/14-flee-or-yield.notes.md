# 14 Flee or yield

**Decides.** Whether to leave this fight, and how. Protocol: the same `battle-move` with the `flee`, `withdraw`, `disengage` or `surrender` option; `set-policy` (`retreat_below`, `potion_below`).

**Pattern.** The fight screen answers one narrower question. The accent box says what leaving is (a fight left is not a fight won; leaving an engagement is struck at). Four rows, one way each, with what it asks. On the right the person's own standing orders on the health gauge: leave below 30%, drink below 40%, read-only, because every act (so `set-policy` too) is refused while a fight waits.

**Cut.** The log and the moves (one step back). Any number for what leaving costs.

**Data.** Same request as 10 (flee, surrender, withdraw and disengage are options 8 to 11). Policy from `Policy:` in `worldlab play` (`drinks below 40% of health · leaves a fight below 30%`). Costs are what `docs/BATTLE.md` states: flight is a contest on fleet that falls with every pursuer and with level; leaving an engagement provokes opportunity reactions; surrender is `Surrendered` or `SurrenderRefused`.

**Protocol questions.** What leaving costs in col, XP, loot and the hunt that continues is not in the observation (only "turned back" in the history). Nor is the odds of flight. I did not invent them.

**Bet.** A threshold is a mark on the person's own health bar, not a setting.
