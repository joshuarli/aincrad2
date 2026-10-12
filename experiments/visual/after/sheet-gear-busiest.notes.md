# Greataxe (`#world/family-1`): 5,128 px -> about 790 px (round 3)

Claim: every axe of the family shares one proficiency, and the techniques open as it grows; the
ladder shows what the axes strike for.

## Cut as duplicate in round 3
- The lede's "twenty-two" and "from the plain hew to the ultimate Whirlwind, which needs a
  master": the Weapons fact and the technique ladder (Whirlwind, Master) already say them. The
  lede now says how the proficiency works, which nothing else does (the old "Learning" line).
- The "Attack 20 to 110" fact: the ladder's first and last rows are 20 and 110.
- The "Techniques 12" fact: five rows plus "and 7 more".
- The rarity words (poor, common, epic) beside the weapons: the name color and tooltip edge carry
  rarity.
- "Told as", "Family in a fight", the second weapons list (25 fight names vs 22 world names).

## Cut earlier (unchanged)
- Every technique's card: damage percentages, accuracy, ticks, costs, standing, tells (Principle
  2). The numbers of proficiency (280/460/680/880/900 of 1000); the gold chip on Whirlwind.

## Merged
- The techniques list and the skill/ultimate sections -> one ladder; two weapons lists -> one
  ladder by attack; "Weapon type" + aptitude -> kind label + fact.

## Now only a link
- "and 7 more techniques", "and 17 more". Each weapon -> its sheet.

## Which colors carry which meaning
- Weapon names: rarity (poor grey, common slate, rare blue, epic purple); the open tooltip on the
  Queen's Keel Axe has an epic purple edge. Whirlwind is the single rust accent.
- No gauge: the sheet has no state to measure.

## Round 4
- Serif everywhere: these files use design.css's serif for every label, number, link, tag, tooltip and chart label (the figures take `.figure svg text`); nothing sans is left in the mock or its css. Tabular figures come from design.css.
- Form audit: attack values and prices are unbounded, so the ladder is a list of figures, not bars; techniques' ranks (Journeyman to Master) are categories, kept as words; "9 of 100" is a count of players. Money: the two prices are `--col` amber. No form changed.
- CSS: no per-surface file.
