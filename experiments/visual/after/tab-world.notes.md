# tab-world (round 3): 1,243 px (accepted mock) -> 1,139 px (-8%)

**Bet:** the front page's 30-day axis is the page's spine; every dated row is a position on it.

Baseline: `after/tab-world.png`. Data: the 30-day page, as before.

- **Day strips instead of "Day 17".** Each dated row leads with a 56 px hairline of the same 30 days the picture
  above draws and a mark at its day: a lore-green diamond for a find, a red dagger for a loss, an ink dot for a
  story. The reader sees where in the month it happened and that the row is the same kind of mark as the one in
  the lanes. The number stays beneath it ("day 23").
- **Two columns under the story**: Worth noting on the left; Also told and Lost stacked on the right. The place
  is a muted second line (it was a right-hand column), so the width goes to the sentence. This is the whole
  height saving.
- **Worth noting by significance, not date.** The two rows that were superlatives lead and carry a tag ("largest",
  "first"; they were captions before the last round, and a tag is the right form for a rank): the 1,203 col
  Mesa Guard, then the first Standing Bookcase, then the two recipe readings, then the 108 col sale. The page
  carries no significance field; the five rows and their order are mine and need one in the data.
- **Lost as a quiet memorial**: no rules between rows, the name alone (muted, hollow dot, dagger) with one muted
  line ("fell to ... in ..."), the day on the strip. Mourners stay in the name's tooltip.
- Kept: the accepted timeline (floors, raids with their rings and diamonds, kept fights and daggers, notable,
  col), the lead story, the three facts. The open tooltip moved to "Still to fall" so it lands in empty space.
- Colours: place green for places, boss red, creature magenta, rarity for items, tier dots for people; the one
  accent is still the dotted day-18 line.

Cut: the right-hand place column; "Day N" as a bare word; the rules between Lost rows.
Proposal: `.mini` (56 px day strip with a mark and a day label) as a component for every dated row; `.memorial`
(no row rules).

## Owner review (round 3, item 5)

Accepted as drawn.
