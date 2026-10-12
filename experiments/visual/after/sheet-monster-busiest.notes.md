# Chisel Golem (`#world/m66`): 6,016 px -> about 620 px (round 3)

Claim: what it is and how it fights, in its own words; where it lives and what it leaves, with
their pictures. Everything about the engine's body, actions and armor is one link away.

## Cut as duplicate in round 3
- "uncommon material" beside the Golem Chiselstone: the green name and the green tooltip edge
  already say uncommon.
- "levels 6-7" in the places heading: the place tooltip says it ("Dangerous ground / Levels 6-7 /
  0 here").
- Nothing else is said twice: level, col, engages and eats appear once, in the strip.

## Cut earlier (unchanged)
- The eight body-part tables, body plan, attributes, gauges, natural weapons, both actions with
  ticks and tells (Principle 2). Half the 160-word description (Principle 1).

## Merged
- "Met in 4 places" fact + "Met in" section + "none visited" -> one section; Sun Quarry and Gale
  Cleft say who lives with the golem.
- "Drops 1 kind" fact + drops section -> one row (icon, name, "x10 . 26%"); the item's own
  description is its tooltip.

## Now only a link
- "How it fights, by the rules of the fight" (`kind-75`). Each place -> the unvisited-places
  index.

## Which colors carry which meaning
- Item name: rarity (Golem Chiselstone is uncommon green); its tooltip has a green edge.
- Place names: place green. Creature names: the creature color (proposed, see below), as the old
  page drew them. Level 7: the one rust accent.
- No bar or chart on this sheet; the creature has no state to gauge.

## Round 4
- Serif everywhere: these files use design.css's serif for every label, number, link, tag, tooltip and chart label (the figures take `.figure svg text`); nothing sans is left in the mock or its css. Tabular figures come from design.css.
- Form audit: Level, Col and "Engages 3 at once" are unbounded or plain figures, so they stay figures; there is no bar. Nothing here is a bounded fill. No form changed.
- Money amber: the Col range 2,800-3,900 is `--col`. Tooltips on the places and creatures take their kind's edge from design.css (place green, creature magenta, item rarity), no wrapper or local rule needed.
- CSS: no per-surface file is left; the mock links only design.css (the proposals I made in round 3 are now there: `--c-creature`, `.ic.pad`, `.head`, `.row` baseline).
