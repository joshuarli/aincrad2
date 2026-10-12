# Illfang the Kobold Lord (`#world/b0`, run.MvPDp3): about 770 px

Rebuilt on the 90-day run: a floor boss that was killed. Illfang fell on day 19 to the fifth march
(raid `x2578`), after four marches broke up before going in.

## Real deaths shown
- **Diavel** (died day 19, #98): struck the last blow, then bled out in Urbus at 21:53, alone;
  22 mourned them by day 22 (death sheet `d4`). Shown as `data-gone` in the lede, the fifth-march
  row and the "After the fall" row; their Coat of Midnight lies in Urbus where they fell
  (item `g291`).

## Cut
- Twelve body-part tables, the Kobold Lord body plan, the Lord Axe doctrine, attributes, gauges,
  the Lord Tail weapon; doctrine names in the phases (Principle 2).
- Duplicates: "Floor 1" in the lede (the kind label says it), "1 attempt on it so far" (the five
  rows are the attempts), the phase list and its heading (the gauge carries thresholds and forms),
  the cause of death said twice (lede names only the last blow; the death is in "After the fall").

## Merged
- The five marches (`r0` to `r4`) -> five rows: caller, how many mustered, outcome and day; only
  the last says who went in.
- Lair, reward and guard -> the lede and the facts.

## Now only a link
- "How it fights, by the rules of the fight" (`kind-12`); each march and the raid; the death sheet
  and the coat.

## Colors
- Health gauge: green from the start, yellow below 50%, red below 25% (segments as wide as the
  share of strength each form lasts). Rust accent: "struck the last blow".
- Coat of Midnight: epic purple, tooltip edge purple (open). Places green, Illfang's Chamber a
  place; creature magenta; people player blue with tier dot; the fallen muted with hollow dot
  and dagger.

## Form audit
- The forms stay a segmented health gauge (a boss's strength is a bounded fill and the thresholds
  are positions on it). "Advised power 600" is unbounded: a figure. Callers' ranks live in their
  tooltips as "#98 of 100"; a fallen person's tooltip gives "fell day 19".
