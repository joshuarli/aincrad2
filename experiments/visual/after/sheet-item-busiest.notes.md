# Anneal Blade (`#world/k35`): 913 px -> about 570 px (round 3)

Claim: a rare one-handed sword; the ladder says what its 32 attack is worth.

## Cut as duplicate in round 3
- The "Attack 32" fact: the ladder's highlighted row carries it (in the accent), so the number is
  said once.
- The rarity words beside the swords: the name color and tooltip edge carry rarity ("Rare
  weapon" stays once, in the kind label).
- The heading "What 32 is worth among the 14 one-handed swords": it restated the number and the
  count ("and 9 more").
- "Hands 1" (replaced by the aptitude fact, "31 of 100").
- Earlier cuts stay: the fight-rules table (damage 16 slash, reach, blocks 8, integrity 120), the
  heading that repeated the facts, "In a fight: anneal blade", the spacer rule.

## Merged
- "Rare weapon" + the type -> the kind label. Attack / per plus / max plus -> the ladder and two
  facts.

## Now only a link
- "How it cuts, by the rules of the fight"; "and 9 more" swords (`family-19`).

## Which colors carry which meaning
- Item names: rarity. The title and its ladder row are rare blue (as on the old page); the
  Recruit's Practice Blade is poor grey, the plain swords common slate; the open tooltip on the
  Sleeve Rivet Sword has a rare blue edge. The Nepent Ovule is rare blue too.
- Horunka: place green. 32: the one rust accent.

## Round 4
- Serif everywhere: these files use design.css's serif for every label, number, link, tag, tooltip and chart label (the figures take `.figure svg text`); nothing sans is left in the mock or its css. Tabular figures come from design.css.
- Form audit: the attack ladder is unbounded (20 to 102), so it stays a list of figures; "+5" and "+8" are figures. Prices are `--col` amber (100, 900, 270 col). No form changed.
- Head icon spacing: the sword's icon is not padded, so its text starts 8 px further right than the golem's (design.css `.ic` keeps its right margin inside `.head`); see the inconsistencies file.
- CSS: no per-surface file.
