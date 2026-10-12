# Record, fact and why (`n99`, `f3x3x0`, `y671484`) side by side (round 3)

Three short kinds drawn with the same parts. On the page each opens alone at the sheet width.

## Record: Ayaka Yamada: bands
- Cut as duplicate: the lede that re-told both bands and the dues (the rows and facts say them);
  the "Bands" section with its formerly/member tags (the lede names both bands); the "Bands 2"
  fact; the day-10 and day-29 joining/leaving lines that restated the lede (the lede now owns
  day 29's leaving and joining; row 5 is only the withdrawn word).
- Merged: 16 timeline lines -> five rows; "Dues paid 228 col" is 2 + 136 + 90 added up here and
  "Promises kept 3" is the three "kept their word" lines.
- Link: "and 2 more lines: promises that lapsed on day 30".
- Colors: the title and every person are player blue with their tier dot (Ayaka Yamada, Yuki
  Watanabe, Jiro Abe tier 2); Town of Beginnings is place green; the band is ink.

## Fact: The hidden warren window
- Cut as duplicate: "Sold 31 times" + "For 4,087 col" -> one fact; "Aoi Sasaki to Argo" twice ->
  one row; the caption that restated the bars' labels and counts ("12 saw it themselves, 24 were
  told"), now "The first 36 of the 88 to hold it, by day".
- Link: "and 26 more" sales. The 36-row travel chart stays gone.
- Colors: the bars are lore green (knowledge): solid for those who saw it, light for those who
  were told; the day-4 rush of 20 told is the rust accent. Sellers and buyers are player blue with
  tier dots.

## Why: Sachi: commitment refused
- Cut as duplicate: "recorded" first reason ("Keita had asked Sachi..." was the lede); the
  "learned of the report that Keita kept word at West Field" event, which is the origin of the
  recorded reason and now sits inside it; the heading "What had happened by day 18" (the kind
  label says day 18); the two rows that repeated "an invitation to hunt together as a party" from
  the lede; the repeated subject "Sachi" at the start of each row.
- Merged: Keita's and Sora Yamamoto's two keeping lines -> one row.
- Colors: Sachi, Keita and Sora Yamamoto player blue with tier dots (Keita tier 3, Sachi and Sora
  tier 2); West Field place green. "worked out again" and "recorded" stay muted: they are labels,
  not outcomes.

## Round 4
- Serif everywhere: these files use design.css's serif for every label, number, link, tag, tooltip and chart label (the figures take `.figure svg text`); nothing sans is left in the mock or its css. Tabular figures come from design.css.
- Form audit: dues, sales and prices are unbounded amounts, so they are figures (and money amber), not bars. The fact's bars are counts per day for 36 people over three days, not a fill toward a total, so they stay a bar chart with its day axis; the doc's "one line, one axis" would draw three points, and the saw-it/told split would be lost. If the run's other 52 hearings were available the form should become a cumulative line over the 30 days. Ranks live in the tooltips as "#77 of 100".
- Money amber: "228 col", "2 col", "136 col", "29 col", "90 col", "4,087 col", "140 col", "88 col", "121 col", "111 col" are `--col`.
- Tooltips drop "Alive".
- CSS: only `.trio` remains in `sheet-small-kinds.css` (the board's layout); the lore green, creature and player colors are design.css tokens and inline `style` on the SVG.
