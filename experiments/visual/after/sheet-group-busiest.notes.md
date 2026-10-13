# The Church Dormitory: household sheet (30-day run, #world/h7; before 1,057 px, after 607 px)

## Cut and merged

- **Per-row level, trade and rank** ("smith · level 5 · #42 of 100") are cut; they are the name's tooltip (the report already writes "#42 · level 5 · smith" there). "Living here" becomes a wrapped run of names (the first five, "and 16 more") instead of nine rows.
- **"Stays that ended"** keeps its rows because the days of the stay are the content ("days 4–25"); it shows five rows and "and 6 more" (the doc's list rule) instead of nine and "2 more". The gold "1" medal on one row (Hina Shimizu, #1) is cut: no other row has a rank mark and the tooltip says it.
- **Facts**: "Stays that ended · 11" repeated the list (9 + 2 more) and is cut; "Most at once · 22" (the lede's "never more than 22 at once") replaces it, so the lede keeps "31 lived here, 21 live here now" and the facts keep Rent and the peak.
- **"Named heirs"** (five rows and "14 more namings") is cut entirely (owner decision).

## Colors

Names by tier dot; Rent in col amber.

## Proposals

`.names` (a wrapped run of people, in `sheet-group.css`): a list of people whose detail is all in tooltips. Also `.col-n`, `.xp-n` (amber and violet figures) there.
