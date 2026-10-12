# Agil: player sheet, busiest (round 4; 2,773 px before, 1,620 px after)

## Round 4: serif everywhere, form follows data, the dead told by their name

- **Serif everywhere.** Every label, link, tag, tooltip, gauge number, chart label and tick is the
  serif (design.css supplies tabular figures); the sheet's own css has no sans-serif left.
- **Forms that did not fit their data, and what they became:**
  - Karma was a filling bar; it is signed (+894 of ±1000), so it is now design.css's `.scale` with
    a needle, with its signed figure.
  - Purse, fame and level are unbounded: they are figures (facts strip, Purse row) and lanes on
    the life chart, never gauges. The purse lane now takes the money color (`--col`).
  - A rank is text: the kind label reads "#72 of 100" (was "#72"); fame reads "#79 of 100".
  - Health, fatigue and stress stay `.meter` (bounded fills: 1120 of 1120, 0 of 1000, 0 of 100);
    the gauge tooltip now sits on the meter itself.
  - The pack's "10 of 12 places" stays text: only the listed quantities get a meter.
- **Alive and dead.** The "alive" tag is gone and the tooltips no longer say Alive ("#85 · level 3
  · angler"); no one on this sheet has died, so no name is marked `data-gone`.
- **Real tooltips again.** design.css now breaks tooltip lines, so item tooltips show their stats
  one per line (the mock no longer joins them with "·").
- **Padded icons.** The three 512 px icons (Clear Cress, Cloud Cress, Tolbana Iron Sword) take
  `.pad`.


Round 3 hunts duplication harder and puts the old page's colors back where they carry meaning.
Every word, number, path, icon and tooltip comes from the run (p0): chart paths from its charts,
item tooltips from the sheets of the very items Agil carries (g0, g100, k5g2 ...), gauge tooltips
from the page's own scale notes.

## Cut as duplicate (principle 7 and 4)

- **"In hale health and calm nerve; knows 53 people"**: the gauges beside it say it. The words
  hale, fresh and calm moved into the gauge labels' tooltips ("hale: 900 to 1000 of 1000; Agil
  stands at 1000.").
- **The lede's "level 3, scout"**: the facts strip owns level and trade. The lede keeps only the
  person ("A 27-year-old shopkeeper ... By the end, still selling what they knew").
- **The "married" tag**: the Day 14 life line and the spouse row say it. No tag remains ("alive" went in round 4: the name says it).
- **Section headings that restate their rows**: "Thirty days" (the axis says it), "Carries",
  "Who they are", "Body and nerve", "Work and table" (every row has its own label). A rule sets
  the groups apart instead. "Life" and "Closest" remain: their content does not name itself.
- **The chart's caption** ("The rust line is day 26 ...") and the lane values that restated other
  places: Level "1 → 3" (facts strip), Fame "24,194" (facts strip), Karma "+894" and Stress
  "0 of 100" (gauges). Lanes now show only what the chart adds: peak purse 5,657 col, peak fame
  67,083, peak stress 33. The day marked in rust is named on the axis ("26") and by the rust Day 26
  life line.
- **Item stats printed beside item names** ("59 / 60 · defense 6"): they are the tooltip's.
- **"Scout since day 23"** (facts strip says scout) and **"Became a scout"** (the Day 23 line
  now says only what began: selling what they knew).
- **The picky mark twice** (life line and Marks row): the life line keeps the event, the Marks row
  keeps the marks.
- **"All 53 people they know"** (the "and 50 others" line is that link).
- **The "knows best" row for Kaito Inoue**: he is a labelled name in the diagram.

## Merged

(As round 2: the marriage lines, broken words, gifts and aptitudes, belt, pack and purse; the
closest and knows-best lists are one list; home, nights, rent and the practice are one row.)

## Colors, and what each carries

- **Names**: players are blue with their **tier dot** (tier 0 gray to tier 4 violet, as the old
  page); places (Town of Beginnings, West Field, Tolbana) are green; items take their **rarity**
  (poor gray, common slate, uncommon green, rare blue): the greataxe is gray (poor), the cloak and
  the pack are common, Sweet Clover is rare. Household and band names stay ink (no kind color is
  defined).
- **Tooltips** of items carry a rarity-colored left edge (the open one, Sweet Clover, is rare blue).
- **Gauges** (design.css's `.meter`): health green (full), fatigue amber-brown (empty), stress violet
  (empty), karma a needle on the signed scale (+894 of ±1000), not a bar.
- **Life chart**: level in experience violet, karma green, stress violet, fame in the person's own
  tier color (Agil is tier 2, so green), purse in the money color. The
  single rust accent is the day-26 rule and its Day 26 life line.
- **Ties diagram**: names blue with tier dots at the nodes; lines blue for friendship and care,
  green for a room chosen together, gray dashed for trade, red for faith broken (the spouse's
  spoke); darker is closer. The legend names the colors in their own color.

## Now only a link

Everything they knew (76 facts) · Work and rankings · and 50 others they knew by sight.

## Proposed additions to design.css (in sheet-player.css)

- `.row { align-items: baseline }` (fix); `.head` and `.tags`; `.group` (a rule-set cluster of
  rows with no heading); `.row.dated` and `.row.person .said`; `.kv`; `.items`, `.chips`.
- `.gauges` and `.g-k`: label and number above a full-width `.meter`.
- `.lanes`, `.lane`, `.axis`: the five-lane chart, series colored `s-xp`, `s-karma`, `s-stress` and
  `t0` to `t4` (fame, by tier); `.ego` and `.legend`: the ties diagram, node dots by tier.
- A `.row.dated > :last-child { white-space: normal }` override: design.css's nowrap rule for a row's
  last child would keep a dated sentence on one line.
