# tab-economy (round 3): 1,390 px -> 1,333 px (-4%)

**Bet:** an economy is a ledger that balances, so say the identity once and draw each row as its 30 days.

Baseline: `.work/vis/shots/30d/tab-economy.png`. Every figure and daily series is from the page: the col per day, and
the "by the day it ended on" series each ledger row already carries in its hover.

- **The lede sentence becomes four facts**: began 30,000, came in +1,121,041, went out for good -581,267, held now
  569,774 (7,400 in estates). They add up (30,000 + 1,121,041 - 581,267), so the chart's caption ("569,774 now")
  and the flow's caption are no longer needed.
- **The line** uses round ticks (0, 200,000, 400,000) rather than quarters of the maximum (142,443 ...), and the
  accent line of the front page (day 18, when the floor fell) so the two pages share a reference.
- **The flow is readable**: 7 sources and 10 sinks at 15 px minimum spacing, so no two labels touch (the real one
  has about 25 labels in 3 px steps). Small ones are gathered: "fortunes and quests 265" and "6 smaller 20,373"
  (stations 8,030, drink 5,814, goods 3,469, repairs 1,660, tempering 1,150, care 250). Both columns total
  1,151,041 and match the facts.
- **Ledger bars become 30-day lines.** A bar beside its own total says the total twice; each row now carries its
  own daily series (the data was only in a hover) in its rarity colour, and the name is the rarity word. The
  captions "pieces of work, by rarity" and its siblings are cut: the colour is the rarity. 15 rows, same figures.
- **Prices**: the caption is two clauses; amber is above the stock's average across towns and green below, the arrow
  stays (the colours were already in the real table).
- Colours: green in, amber out, ink for what began and what stays; rarity colours on the rows; accent only on day 18.
Cut: 4 sub-captions, the chart caption, the flow caption, the bars.
Proposal: `.spark` (120 x 20 line in a rarity colour, own scale) as a row component.

## Revised after the owner review: 1,333 px -> 1,379 px

The rarity rows (Crafted, Fish caught, Food and drink eaten, 8 rows) now draw their 30-day lines on one shared
scale, 0 to 668 a day (the busiest single day, common crafted work on day 1), stated once in a line above the
ledgers; the rows are 24 px tall. Beside the 400-a-day common lines the 8 uncommon and 26 rare ones are flat, which
is the honest relation between them. The "Sold for col" rows are kinds, not rarities: they share one scale among
themselves (0 to 116). Not combined into one chart: the totals differ by 1,500 times, so one overlaid chart would be
one line and a floor; separate rows on a shared scale keep each readable. Height +46 px (the scale line).

## Owner review (round 3, item 2)

Accepted with one change: the item tier breakdown graphs must be relative to one another (one shared scale), possibly combined into one chart.
