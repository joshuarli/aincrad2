# Nanami Ito alone to Illfang's Chamber (`#world/x2353`): 3,008 px -> about 760 px (round 3)

Claim: they went alone, reached the boss's chamber within the hour, paced between it and Town
Watch Beat for the rest of the trip with their nerve rising, and ran. The raid pattern is
`sheet-expedition-typical`.

## Cut as duplicate in round 3
- Lede clauses that restated the figure, the strip and the rows: "while her nerve rose" (the
  figure), "ran from a single Ruin Kobold Guard on the way out" (the "Fled" tag and the "ran"
  row), "nearly two days" (the 45 h 8 min fact).
- The "Fights 2 won, 1 fled" fact (the won/won/ran rows) and "Nerve 0 to 100" (the figure).
- Per-fight XP and col in the rows: the Takings fact is their sum (plus the 120 col from the
  strangers); the battle sheets own the detail.
- Dates on every row: the figure's axis and markers carry the time.
- "went alone" (the title says alone); the caption's "45 hours" and "from none to 5".
- "Cost 11 remedies" now lives only in the strip.
- Pronouns: the run says "they", so the sheet does too (round 2 said "she").

## Cut earlier (unchanged)
- The route chart and legend; "Who went" as a list of one; the nerve table; "Went / Came back /
  Lost / Led by / Found"; 22 of 31 log lines; the amber header rule.

## Merged
- Set out + out for -> kind label and one fact. Fights/Cost/Takings -> the strip.
- Day 20's three flight lines + the location's "afraid of dark places" record -> the lede.

## Now only a link
- "The whole log, 31 lines". Each fight, person and place -> its sheet.

## Which colors carry which meaning
- The line and its dots are nerve blue (the gauge color for nerve); the one rust dot is the last
  rise, twelve minutes before the flight.
- Marker labels: creatures in creature color, people in player blue, "Guard" in the accent.
- "won" is green and "ran" red (outcome); "Fled" is a red tag (outcome); "came back" is green.
- Names: player blue with tier dot (Nanami Ito tier 3, Diavel tier 3, Asuna tier 2), places place
  green, creatures creature color.
- The dots are recorded rises at their true times; the straight lines are interpolation.

## Round 4
- Serif everywhere: these files use design.css's serif for every label, number, link, tag, tooltip and chart label (the figures take `.figure svg text`); nothing sans is left in the mock or its css. Tabular figures come from design.css.
- Form audit: nerve is a bounded fill, but here it is shown as a time series (one line, one axis, one dot per recorded rise), which is the form for a path over time; the end value would be one meter on the raid sheet. "Takings" and "Cost" are unbounded figures. No form changed.
- Money and experience: "513 col" and "120 col" are `--col` amber, "1,191 XP" is `--xp` violet, both inline with design.css tokens.
- Tooltips drop "Alive" and give the rank as "#13 of 100"; the nerve line and dots are `--nerve` blue, the markers' labels are creature magenta and player blue by inline `style`.
- CSS: no per-surface file.
