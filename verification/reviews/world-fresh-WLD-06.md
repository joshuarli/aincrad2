# WLD-06 fresh review

Verdict: dead/busy-start and no-revival slice accepted; full obligation unsupported. See [scope and verification](world-fresh-SUMMARY.md).

`dead_cannot_start`/`busy_cannot_start` refuse `beginEpisode`. `dead_turn_refused` rejects a complete turn before acts run. `die_effect` removes membership, marks the actor dead and clears the episode. `apply_alive` and `run_alive` establish that none of the thirteen `Effect` constructors can restore life, over arbitrary finite successful traces.

The independent valid fixture can start an episode for a living free actor. A dead actor's entire turn returns its prior world. A successful mixed trace creates an item, begins an episode and kills the actor, while the prefix theorem preserves validity. Thus the no-revival proof is not obtained by rejecting all actions. A model omitting the aliveness guard could create an episode for a dead actor and violate `EpisodesOk`.

Direct item/money/equipment helper calls do not all test aliveness; they are primitive effects, not a proof that every one is a voluntary public action. The public modeled turn provides the voluntary guard. Released projectiles, death inheritance/loot/settlement/history, restore and the production caller graph are outside this algebra. No identity-based death idempotence or restore-preservation claim is added. Full WLD-06 remains unsupported.
