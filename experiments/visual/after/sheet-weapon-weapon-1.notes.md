# Two-handed axe (`#world/weapon-1`): 3835 px -> 876 px

Baseline: the real page. It is the same subject as Greataxe (`family-1`): same 22 weapons, same
techniques, and it links to `family-1` as "Family in a fight". See the inconsistencies file.

## Changed
- One job: the twelve techniques as one line each, in two groups (opened by proficiency, open to
  any wielder). Each line: name and effect, weapon damage as a quiet bar, stamina (amber, the gauge
  color), startup and recovery as a tick bar (ink startup, rule-color recovery) with the numbers.
- The 22-name weapon list, aptitude fact, "Family in a fight" are one link to Greataxe.

## Cut
Tells (cue lists with specificity), Standing, Timing words, Needs "(460 of 1000)", accuracy
modifiers, disclosure-style folds. Rank per technique is kept as the muted word at the right.

## Colors
Stamina amber; the one accent is the Haft Catch active segment; names are ink (techniques are not
entities with a kind color).

## Bet
A rules sheet reads as a comparison of figures on shared scales, not as twelve cards.

## Tokens proposed
`.tech` rows, `.ticks` bars, `.qbar`.

## Revised after review
Added the exhaustive weapons list: every weapon with its icon, rarity-colored name, quiet attack bar and attack, rarest first (epic, rare, uncommon); the 10 common or poor ones are one plain line, "and 10 common or poor". The "all 22 weapons" link text became "The family: aptitude and proficiency".

## Owner review (round 3, item 45)

Accepted with one change: also keep the exhaustive weapons list (colorful, a favorite). Idea: order by rarity and hide the common ones.
