# The Church Dormitory: household sheet, busiest (90-day run; before: `before-90/sheet-group-busiest`, #world/h7, 3,008 px; after 1,034 px)

Who lives there, who left, who named whom. Everything is from run.MvPDp3 (h7 and the player sheets for roles, ranks and tiers). Serif only; "#N of 100"
for ranks; no alive or dead words.

## Real deaths this sheet shows

- **Aoi Tanaka** (fell day 61) and **Hayato Yamada** (fell day 54) are stays that ended in a fall: dead names (hollow dot, dagger) in the stays list.
  The open tooltip is Aoi Tanaka's, "#92 · fell day 61 · merchant".
- **Hina Shimizu** (fell day 57) is a dead name among the heirs; Aoi Tanaka again in the first pair.

## Cut as duplicate

- The "Beds 24" fact: the lede already says never more than 24 at once. The strip keeps Rent and the number of stays that ended.
- The run's separate "Living here" sentence wall and the 24-line timeline "X moved out, and came back on day N" (nine latest ends shown; the rest is
  "and 16 more"); twelve "named ... to have their place at the Church Dormitory when they were gone" lines (the heading says it once; pairs are merged:
  Aoi Tanaka and Kenta Ishikawa named each other; Hina Kimura and Kaito Yamada both named Argo).
- Roles and levels are shown once in the row (tooltips also give them).

## Colors

Players blue with tier dots (Hina Ishikawa tier 0 gray ... Jiro Inoue tier 3 blue); the place (Town of Beginnings) green; the household is ink.

## Now only a link

The other 16 stays that ended; the other 24 namings.

## Proposed fix for design.css (in sheet-group.css)

A fallen name's dagger and its tooltip share `::after` and the dagger rule comes later, so a tooltip on a fallen name shows only a dagger. While open,
the mock lets the tooltip take the pseudo-element back (`.ref[data-gone][data-tip].open::after`).
