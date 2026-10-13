# TODO

- History page, body-plan sheets (`sheet-body-*`): draw a wireframe outline of the body with the parts marked on it, where blows land, instead of only a list or strip. Owner asked for it as a later addition, not part of the current redesign build.
- Verification: `Aincrad.Battle.released_action_survives_source_loss` (`verification/lean/`, `verification/contracts/battle.json`) still states the old rule that a released action lands after its source leaves the fight. The engine now drops those actions. This machine has no Lean toolchain, so update the statement where Lean is available.
