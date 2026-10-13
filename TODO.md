# TODO

- History page, body-plan sheets (`sheet-body-*`): draw a wireframe outline of the body with the parts marked on it, where blows land, instead of only a list or strip. Owner asked for it as a later addition, not part of the current redesign build.
- Verification: `Aincrad.Battle.released_action_survives_source_loss` (`verification/lean/`, `verification/contracts/battle.json`) still states the old rule that a released action lands after its source leaves the fight. The engine now drops those actions. This machine has no Lean toolchain, so update the statement where Lean is available.

## Known report issues

Real, unfixed, found by `vis lint` or while drawing mocks from real runs. Delete a line when it is fixed.

- Report cannot show nerve on entering and leaving a raid: the raid sheet has only the end value, and its figures (18, 12, 10 of 100) disagree with the battle's end values (241 of 400, 68 of 100, 7 of 100). Needs the report to carry nerve at both ends (accepted raid mock draws before -> after).
- "Solitary" names two traits (the low end of Sociability, and a mark earned by breaking). Renaming one changes the content fingerprint: needs owner.
- Plain history sentences (`event_words` in `crates/sim/src/observation.rs`, `history::sentence`) print numbers without thousands separators while the page groups them. Simulation text: needs owner.
- `move-*`, `body-*`, `part-*` and `doctrine-*` sheets render the first creature that uses them (for example Crag Bull) under a title naming the move, part or doctrine; `weapon-1` and `family-1` tell the same subject twice.
- Item sheets g212: base Attack 30 and an empty gauge against a tooltip that says Attack 17 and durability 0 of 120; unverified.
- Nerius march 11: "8 mustered" but four named.
- p95: two different traits both named "Settled" (content).

