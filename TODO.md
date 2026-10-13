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

## Web client prototype (game/)

Gaps the prototype hit against the protocol, each a contract question for the owner:

- `Observation.mind` is empty for an external controller, so a person cannot read their own plan; the Mind screen shows a native twin's plan with a note. The standing plan is not in the observation either.
- A `battle` request carries no log; the fight screen composes its log from changes between requests.
- A by-hand fight has no deadline in the observation, and `set-policy` is refused while one waits.
- `relationships[].dead` carries no day or cause; after death a person gets no final observation.
- The history page spoils the world: the prototype opens its link only after death (owner to confirm).
- Prototype data covers only the Town of Beginnings, West Field and East Hills (levels 1 to 3, one starter policy); more floors need more captures (`scripts/visual/game_capture.py`).
- The +2 temper (50 col and 4 bone) was quoted but never tried; "hide units" per take is a guess; Steeped Draught lands all at once instead of over hours.
- Foe health in a fight is shown only as bands, as the protocol carries it. Design idea (needs owner and a contract change): earn the numbers. Bands by default; exact or estimated foe vitality only when something reveals it (a perception skill, a bestiary book, or fighting the same creature repeatedly: "you have learned the frenzy boar has about 90 vitality"). It keeps the information game and gives knowledge a reason to exist. Option rejected for now: expose foe vitality to every controller (it changes what simulated players decide on and the world hash).
- Game art: banner concept art for each place (a wide header image per place: the Town of Beginnings' fountain square at dusk, West Field's hedges and the mere, East Hills...), plus time-of-day and weather variants. The prototype's place headers carry a banner slot (a tinted placeholder band) so the art can drop in without a layout change.
- Game, after the history-page redesign parity build lands: refresh the game's copy of the report styles (`python3 scripts/visual/game_assets.py`, which copies `crates/worldlab/src/report/style/*.css` into `game/report-style/`) and rebuild the You screen as the accepted player sheet (`experiments/visual/after/sheet-player-busiest`: Life lines, the five-lane chart, ties, gauges, belongings, traits) in its self view; the rest of the screens adopt the new components and layouts the same way. Until then the You screen is the interim instrument version.

