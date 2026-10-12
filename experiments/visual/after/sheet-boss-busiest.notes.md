# Illfang the Kobold Lord (`#world/b0`): 6,065 px -> about 610 px (round 3)

Claim: the boss that clears the floor still stands. The attempts on it (company sheets `r0`,
`r1`, `r2` and the solo expedition `x2353`) were never connected to the boss on the old sheet.

## Cut as duplicate in round 3
- The lede's "Three marches were called against it and none reached it": the list below is the
  three marches.
- "Floor 1" in the lede ("clears Floor 1"): the kind label says "Floor 1 boss".
- The three phase rows ("from the start / below 50% / below 25%") and the heading "Its three
  forms": one health gauge now carries thresholds and forms, so neither is stated twice.
- The open tooltip on the third march, which restated its row ("broke up without going in").
- "reached the chamber" for Nanami Ito stays once, in its row.

## Cut earlier (unchanged)
- Twelve body-part tables, the Kobold Lord body plan, doctrine rules and intents, Illfang's
  attributes, part integrity, gauges, the Lord Tail weapon (Principle 2); doctrine names in the
  phases; the count pill.

## Merged
- Lair and "clears the floor" -> the lede. The three phase sentences -> the gauge.
- The run's attempts on it -> "Who came for it": four dated rows with who called each march.

## Now only a link
- "How it fights, by the rules of the fight" (`kind-12`). Each march and expedition -> its sheet.

## Which colors carry which meaning
- The gauge is health: green (from the start), yellow (below 50%), red (below 25%), segments as
  wide as the share of its strength each form lasts.
- Coat of Midnight: epic purple. Illfang's Chamber: place green. Ruin Kobold Sentinel: creature
  color. The callers: player blue with their tier dot (tier 3 blue, tier 2 green).
- Rust accent: "Nobody has fought it, and it still stands", the one moment.
- Illfang has no icon in `content/icons` (the old sheet showed none).

## Round 4
- Serif everywhere: these files use design.css's serif for every label, number, link, tag, tooltip and chart label (the figures take `.figure svg text`); nothing sans is left in the mock or its css. Tabular figures come from design.css.
- Form audit: the three forms stay a segmented health gauge: a boss's strength is a bounded fill, and the thresholds (50%, 25%) are positions on it. "Advised power 600" is unbounded, so it is a figure, not a bar. The callers' ranks are in their tooltips as "#9 of 100" text.
- Tooltips drop "Alive" (a living caller is the default; a fallen one would be a `data-gone` link) and give the rank as "#65 of 100".
- CSS: no per-surface file; `.phases` and everything else come from design.css.
