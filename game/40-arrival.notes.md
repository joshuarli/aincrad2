# 40 Arrival: the seat you are dealt

**Decides.** Whether to take the seat. Nothing is built: the person is dealt, and the screen is the history page's player sheet read forward from day 0, then the premise, then one answer. Protocol: no turn is submitted; "Take the seat" is `take-control` for the person's grant (`SessionInput`, protocol section 9), after which the first Observation is the Place (01).

**Pattern.** A calm sheet with no rail, because there is no life yet to show gauges for. Who you were outside, gifts, aptitudes, the flaw and the temperament, each a row with the page's own tooltips; then what you carry and the three friends you start with; then the one rust block, which is the premise and what taking the seat means, with the only ink button.

**Colors that carry meaning.** Gifts and aptitudes green, the flaw red (the player sheet's good/bad), item rarity, tier dots, the purse in col. The rust rule marks the one thing that needs the person.

**Cut.** Level, health gauges, the map, the town (the Place owns them); beliefs and relationships beyond the three friends; the temperament pips (the Observation gives seven words, the history page six axes with different poles: see the question below).

**Data.** Mio Nakamura (player 58, seed 1) at day 0 18:00: `printf 'look\nquit\n' | target/debug/worldlab play --as 58 --seed 1 --players 100 --floors 5 --day-cap 9` (Outside, Background, Gifts, Flaws, Aptitudes, Knacks, Keeping, Temperament, Belt, Known people). Trait tooltips are the texts of the history page's player sheet for the same character (`experiments/visual/after/sheet-player-busiest.html`). The premise is the first paragraph of `docs/VISION.md`.

**Bet.** A person should be shown the death game's one sentence before they are shown a single gift, and the sentence should be the pack's own, not a splash page.

**Questions.** "Not this life" assumes a person may decline a dealt seat; the protocol has no such act (a grant is bound to a principal). Temperament: the Observation names seven axes (Reliable, Avaricious, Present) where the history page shows six with other pole names (Miserly, Settled); one set should win.
