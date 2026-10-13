# WLD-02 independent first review

X12 review at `02d2eda1`, using the plain contract and Lean statements/definitions only; no implementation or corpus inspection.

Contract: every live unique item has exactly its permitted location and consistent owner/equipment references; historical references are not another location.

Verdict: **matches the modeled unique-item obligation; full implementation qualification unestablished**. `ItemsOk` requires well-formed bounded containers and agreement between each item's owner and exactly the corresponding container. `EquipOk` requires existing equipment owned by its wearer with the declared kind/slot. `moveItem_itemsOk`, `moveItem_equipOk`, `carried_owner`, `location_unique`, `equipped_is_owned`, and the effect/frame theorems cover preservation and owner agreement.

`itemAt_unique` alone is weaker than literal owner uniqueness: its conclusion allows two different unlisted owners, including a location and destroyed. This is deliberate and sound when read with `w.owner i`: unlisted containers cannot identify a ground location, while the owner sum itself gives one value. It must not be advertised as `ItemAt w i o1 → ItemAt w i o2 → o1 = o2`.

Preconditions are satisfiable. The accepted witness has all three weapons carried and equipped by their respective owners. Additional kernel checks successfully move an item to another player, the band store, a ground location, destruction, and a dwelling in a valid world extended with one empty dwelling. This checks every owner variant, including the register's undriven furnishing slice. Historical owners are absent by design, which is consistent with their exclusion as locations; this review establishes no fidelity of that omission to implementation state.

Cheapest weakened model: attach item 0 to player 2 without detaching player 0. `weakMove_breaks_ownership` proves the initial `ItemsOk` and its failure afterward. This is a genuine violated invariant, unlike a negative that merely demonstrates rejection. Equipment references must also be cleared when an equipped item moves; the preservation theorem depends on `detach` doing that.

Limitations: the register names unprojected band loot obligations and undriven dwellings. The model has no history relation to prove historical references remain historical, and no theorem about unmodeled containers. These remain qualification gaps rather than evidence against the unique-item algebra itself.

Verification: elaborated the registered ownership statements and kernel-checked valid successful moves for all owner variants. No Rust or full clean proof replay was run.
