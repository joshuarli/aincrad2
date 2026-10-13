# Greataxe (`#world/family-1`): 893 px -> 1023 px

Baseline: the real 30-day page (its content equals the accepted mock). Taller on purpose: all 22
weapons are on the sheet instead of 5 plus "and 17 more".

## Changed
- Techniques become a four-rung ladder (Journeyman to Master), pips for the rung, the technique
  and its effect under it; Whirlwind stays the rust accent. "and 6 more that need no proficiency"
  links to the weapon-type sheet.
- Weapons: all 22 in two equal columns, strongest first (the chase), each with a quiet bar on the
  family's own maximum (110) beside the number. Prices and rarity words go to the tooltip and the
  name color; the baseline's "buys for" details and "prize of" per row are cut. One muted line says
  Kingbreaker Axe is Asterius The Taurus King's prize.
- "Aptitude held by 9 of 100" gets a 100-dot unit chart.

## Cut
Prices per row, "by attack" ascending order (it opened on the worst weapon), the lede's "below".

## Colors
Names by rarity (poor grey, common slate, uncommon green, rare blue, epic purple), bosses red;
bars are muted ink, not a gauge: attack is unbounded, the track is only the family's maximum.

## Not drawable
"Who holds it": the sheet carries no holder names (only the count 9 of 100), so no names are faked.

## Bet
The rank ladder of proficiency is four rungs, so say it as four rungs; a family is a comparison,
so show all of it.

## Tokens proposed
`.ladder`, `.pips`, `.qbar` / `.qrows`, `.units`.

## Revised after review
The 100-dot aptitude chart is gone; the fact is the plain "9 of 100".

## Owner review (round 3, item 21)

Accepted with one change: drop the dot visualization.
