# WLD-06 independent first review

X12 review at `02d2eda1`, from the plain contract and formal definitions only.

Contract: terminally dead players cannot start voluntary actions or be restored implicitly; released effects, settlement, inheritance, and history remain possible.

Verdict: **partial; modeled entry-point and no-revival rules match**. `dead_cannot_start` makes `beginEpisode` refuse a dead player. `dead_turn_refused` proves a dead actor's entire turn retains the same world and emits no acts/events. `die_effect` clears membership and episode and sets life false. `apply_alive` and `run_alive` prove no effect or committed finite effect trace turns false life into true life. These results are independent of `Valid`, except for the separate death-preservation theorem.

Raw `stepAct` and actorless effects do not uniformly check aliveness; the no-voluntary-action conclusion relies on entering through `applyTurn`/`beginEpisode`. This is a real API boundary, not a theorem that every primitive touching a dead person's holdings must refuse. The latter would incorrectly prohibit settlement.

Positive preconditions are satisfiable. The registered dead witness is syntactically a bind yielding `none`, which alone could also mean death failed. Review independently checked `die 0` succeeds and returns `alive 0 = false`, then checked death followed by episode start refuses. Successful money/item operations demonstrate the model has not disabled all after-death state changes.

Cheapest weakened model removes the life guard from `beginEpisode`: `weakBegin_breaks_episodes` shows a new episode for a dead player violates episode validity. A weakened revival effect would directly violate `apply_alive`; no such constructor exists in this algebra.

Released projectiles, inheritance, historical state, and world/battle settlement are absent from `World`/`Effect`. The register admits those gaps and routes restoration elsewhere. Their continuing behavior cannot be inferred from a theorem over this closed alphabet. Full public closure remains open.

Verification: elaborated death/start statements, sampled preservation axioms (only the allowed standard axioms), and kernel-checked successful death followed by refusal. No released-effect, inheritance, restore, or implementation checks were run.
