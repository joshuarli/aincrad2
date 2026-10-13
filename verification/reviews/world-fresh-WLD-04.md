# WLD-04 fresh review

Verdict: unique-item transformation slice accepted; full obligation unsupported. See [scope and verification](world-fresh-SUMMARY.md).

`createItem_fresh` establishes exactly one new dense item identity, its supplied kind/owner and unchanged prior item kind/owner fields. The guard checks player range and capacity. `moveItem_effect` establishes destination owner and unchanged other item owners. `destroyed_is_final` forbids subsequent movement of a destroyed identity.

A valid, populated fixture supports successful item movement; a nonempty mixed trace successfully creates an item, starts an episode and kills its recipient while preserving modeled invariants. Destruction followed by movement is refused. Keeping an item in both carried lists is rejected. Removing the destroyed-owner guard would allow the forbidden resurrection; this is an independent semantic control, not a proof of the mutation harness.

This model has no quantity-bearing stacks, crafting recipe inputs, bulk stock, treatment supplies, severed parts, trade bundles with prices or loot allocation identities. New kinds and runtime IDs are unbounded mathematical naturals rather than accepted-content or finite-width proofs. The exact declared quantities/identities of every inventory transformation are therefore unsupported. Neither generic preservation nor these creation/move equations establishes the missing transformations.
