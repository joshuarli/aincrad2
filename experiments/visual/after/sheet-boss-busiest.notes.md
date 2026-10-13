# Illfang the Kobold Lord (`#world/b0`, 30-day run): 732 px -> 657 px

Baseline is the real page (the 30-day world: three marches, days 5, 7 and 18; the five-march
mock was the 90-day world). Everything is drawn from the 30-day page.

## Changed
- The three march rows become one day strip: a lane per march on the run's 30-day axis, a ring
  where it mustered, a green diamond where it went in, the rust dotted line at the day Illfang
  fell. The 13-day gap between the second and third march is now visible, which no row said.
- Each lane carries only caller, how many mustered and outcome; who went in with Asuna is one
  muted line under her lane (Kaito Hashimoto is told dead by the name alone).
- Phases stay as the one gauge picture; wording cut ("from the start", "who came against it").
- "After the fall" is gone: the coat is already the "Last blow wins" fact, and its tooltip
  (item g282) says it is Asuna's now.

## Cut / merged / added
- Cut: section "After the fall", "march" words repeated per row, "called by".
- Merged: three rows -> one strip; added: day axis and the fell line.

## Colors
Ring red = boss (a muster for the boss), diamond green = went in, rust = the day it fell
(the one accent besides "struck the last blow"), health gauge green/yellow/red, names by kind and tier.

## Bet
Marches are events on a calendar, so draw them on the calendar the front page already uses.

## Tokens proposed
`.strip` (day-axis lanes: `.lane`, `.dot`, `.txt`, `.fell`, `.axis`) in `mechanics.css`; it takes `--max` for other axes.

## Owner review (round 3, item 10)

Accepted as drawn.
