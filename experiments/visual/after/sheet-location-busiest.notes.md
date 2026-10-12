# Town Watch Beat (`#world/l7`): 2,316 px -> about 790 px (round 3)

Claim: the outer passage of the Floor 1 labyrinth; who lives and hunts there and what happened
there, with a one-line picture of where it sits on the way to the boss.

## Cut as duplicate in round 3
- "Outings through it 88" as a fact: the figure's caption says it.
- "Hunters 63" as a fact: "and 58 more" is the same count (5 + 58); the hunts fact now reads
  "186, by 63 people".
- The figure's second label row (safe ground / labyrinth level 1 / labyrinth level 2 / boss
  room): place color and the kind label already say what each is.
- "level 2" on both creature rows: the kind label says "hunted at level 2" and the tooltips say
  "Level 2".
- The identical "alone 42.5% . in pairs 7.5%" on both creature rows: said once, in the heading.

## Cut earlier (unchanged)
- Nine-tenths of the description; "Here now 0"; the belief sentence and its one-bar chart; the
  chests list; count pills; the timeline rail; accent-colored "Day N" heads; two of the seven
  events.

## Merged
- Four creature rows (x1 and x2 of each) + the hourly meeting rate -> two icon rows under one
  heading carrying the rate and the alone/pairs split.
- The route chart, legend and caption -> one four-node line.

## Now only a link
- "and 58 more" hunters, "and 24 more things of weight". Each person, place and boss -> its
  sheet.

## Which colors carry which meaning
- Players: player blue with the tier dot of the old page (tier 3 blue for Noriko Watanabe, Sho
  Shimizu, Koharu Sato, Takumi Yamamoto, Kaito Ishikawa, Diavel, Nanami Ito, Daichi Yamada,
  Tatsuya Hashimoto; tier 2 green for Kota Mori, Hayato Yamada, Nishida). The tier is the rank
  by total experience.
- Places: place green; the boss and its chamber: boss red. The route draws Tolbana and Burrow
  Depths in place green, Illfang's Chamber in boss red, and this place in the rust accent.
- Creatures: creature color. The tooltip on Kota Mori is the open one.

## Round 4
- Serif everywhere: these files use design.css's serif for every label, number, link, tag, tooltip and chart label (the figures take `.figure svg text`); nothing sans is left in the mock or its css. Tabular figures come from design.css.
- Form audit: hunts, hunters and "77 of 100" are counts, so they stay figures; the route is a path of places (categories), drawn as nodes in their kind color, not a scale. The creature meeting split (alone 42.5%, in pairs 7.5%) is two shares of meetings, so it stays a sentence in the heading; two bars would claim it fills toward something. No form changed.
- Fallen: the run has no death (all 100 alive on day 30), so Takumi Yamamoto is drawn as a `data-gone` stand-in (muted, hollow tier dot, dagger), with a one-line note above the sheet and "(stand-in)" in the tooltip text; the fall day there is made up. The other tooltips drop "Alive": "#45 of 100 . level 3 . hunter".
- The route's place colors (place green, boss red, this place rust) are inline `style` on the SVG with design.css tokens; the shared drawing rules (`.figure svg`) come from design.css.
- CSS: no per-surface file.
