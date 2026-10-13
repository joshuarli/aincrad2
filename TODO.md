# TODO

- History page, body-plan sheets (`sheet-body-*`): draw a wireframe outline of the body with the parts marked on it, where blows land, instead of only a list or strip. Owner asked for it as a later addition, not part of the current redesign build.
- Verification: `Aincrad.Battle.released_action_survives_source_loss` (`verification/lean/`, `verification/contracts/battle.json`) still states the old rule that a released action lands after its source leaves the fight. The engine now drops those actions. This machine has no Lean toolchain, so update the statement where Lean is available.

## Known report issues

Real, unfixed, found by `vis lint` or while drawing mocks from real runs. Delete a line when it is fixed.

- Report cannot show nerve on entering and leaving a raid: the raid sheet has only the end value, and its figures (18, 12, 10 of 100) disagree with the battle's end values (241 of 400, 68 of 100, 7 of 100). Needs the report to carry nerve at both ends (accepted raid mock draws before -> after).
- "Solitary" names two traits (the low end of Sociability, and a mark earned by breaking). Renaming one changes the content fingerprint: needs owner.
- `move-*`, `body-*`, `part-*` and `doctrine-*` sheets render the first creature that uses them (for example Crag Bull) under a title naming the move, part or doctrine; `weapon-1` and `family-1` tell the same subject twice.
- Item sheets g212: base Attack 30 and an empty gauge against a tooltip that says Attack 17 and durability 0 of 120; unverified.
- Nerius march 11: "8 mustered" but four named.
- p95: two different traits both named "Settled" (content).
- Fact rows read "the report that Ducker broken word" (sheet n17): `fact-deed` fills the pack's deed descriptions into a clause, and they mix noun phrases ("Broken word.") with clauses ("Saved a life"). Content wording of `describe` in `content/rules/world/renown.kdl`: needs owner.
- p106 (90d): "Carried" lists two copies of one book under one name and two links (`Horn At the Socket · Horn At the Socket`); nothing tells the copies apart. Needs a design decision (fold to "x2", or tell them apart).
- Creature kind sheets (kind-3, `repeated_phrase`) say "Part of a humanoid body." and "N% of blows that land" once for every part: one block per part by the fold's design. Needs a design decision.
- Labels name the dead as plain text, not as a dead mention: outing band label "Riku Shimizu alone" in e10061 (90d), "Dale's purse" and "Sho Mori's hand" figure captions (w209279, w2408764), the h2 of s2. These are built as plain words (`expedition_band`, figure labels).
- e14173 (90d): "100 of 90 nerve", a fighter's nerve above its maximum at the end. Battle or model: needs owner.
- A fact's "col fetched" and the knowledge board's most-sold fact give each fact of a bundled sale the whole sale's price (`analysis/src/knowledge.rs` `sold`): the price of one fact is not recorded. Needs owner (sim records a share per fact).
- Test `the_life_the_monument_and_the_sheet_name_the_one_cause_of_a_death` (a2-worldlab) fails on `main`: its test world no longer has a death with a nameable cause since the engine stopped dead actors acting. Needs a fixture that has one, or a different assertion: needs owner.

