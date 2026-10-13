# Mio Nakamura (p58), round 3. Baseline: accepted after/ mock, 1,416 px. Now 1,551 px.

**Bet:** the person is told in forms that fit, not in words: the life is a spine, temperament is scales, ties are one ranked list.

What changed and why
- **Vitals strip + one state line** sit directly under the facts (the reader's first question), across the sheet, instead of in the right column.
- **Spine.** The five-lane chart is promoted to the sheet's full width, and the Life lines are drawn on it as bars on the same day axis (an events lane: a bar per span, a short post for one day, rust for Day 6). The sentences stay below; the chart and the sentences now share one axis.
- **Temperament as ten-step scales.** The glossary names ten bands per axis (five a side, "I Bold ... V Audacious"); Mio's six words are pips filled outward from the middle (Brave = Courage, high, II; Unhurried = Drive, low, III; Exploring = Curiosity, high, IV; Solitary = Sociability, low, III; Miserly = Grasping, high, V; Settled = Longing, low, II). The word still names the band; the tooltip gives the two poles. The seventh axis (Steadfastness) is not on the sheet, so it is not drawn (the page does not carry a value for it).
- **Traits.** Gifts, knacks and flaws are one row (green boons, red flaws and marks). A level of II is two small pips, not a numeral. Lifestyle is base name plus pips (Oathbreaker 2, Cultured 4, Gourmand 2, Rambler 3): the prefix words (Devoted, Practised, Seasoned) only restated the level and go to the tooltip.
- **Closest as one ranked list**, replacing the radial diagram, its legend and three rows: 12 people in three columns, each with three pips (the line's kind is the color, closeness is how many are filled; hollow gray is a loss). "Broke their word 3 / 7 times" and "kept a date, day 25" moved into the names' tooltips (the Life lines already say the breaking).
- Home, Tasted, Landed moved to the right column, Equipped/Belt/Pack/Comfort stay left, so the columns end level.

Cost: +135 px over the accepted mock. The spine (its events lane) and the 12-row ties list are new pictures; no words were added.
Colors: unchanged meanings (players blue with tier dots, places green, rarity, gifts green, flaws red); tie pips by kind; rust only on Day 6.
Tokens proposed: `.pips` (small steps, filled outward), `.events` lane on `.lanes`, `.tie` pips, `.vitals.wide`; no new color, size or spacing.
Not drawn: tooltips on the pips (they exist as `data-tip`).

## Owner review (round 3, item 37)

Rejected. The baseline stands: the accepted round-2 player mock (experiments/visual/after/sheet-player-busiest).
