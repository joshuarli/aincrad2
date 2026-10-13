# WLD-02 fresh review

Verdict: pass for the declared unique-item ownership/equipment model. See [scope and verification](world-fresh-SUMMARY.md).

`ItemsOk` independently requires well-formed bounded containers and `ItemAt w i (w.owner i)` for every existing item. Player, group and dwelling owners each require exactly the corresponding container and forbid other containers. Location and destroyed owners are intentionally unlisted and are distinguished by the single owner field. `itemAt_unique` allows two unlisted descriptions, so it must not be quoted as strict owner equality on its own; the owner-indexed invariant supplies the actual distinction.

`EquipOk` requires existing owned items of the correct class/slot, and `equipped_is_owned` connects weapon equipment to carried ownership. `moveItem_itemsOk`/`moveItem_equipOk` preserve these predicates for all five destination variants, with out-of-range or full destinations refused. The item move frame preserves all fields outside owner/container/equipment state.

Independent witnesses show a real equipped item, a successful move, rejection of a second carried location and refusal to move an already-destroyed item. Removing the source-container deletion admits duplication; the validator rejects that weakening.

Assumptions: accepted content supplies meaningful item classes; historical owner references and pending loot claims are deliberately omitted, not certified. No claim about the Rust extraction or observed conformance is made. These omissions do not undermine the stated single current-location property within the declared model.
