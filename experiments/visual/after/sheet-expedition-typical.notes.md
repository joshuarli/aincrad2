# Raid on Illfang the Kobold Lord (`#world/x3262`): 1,906 px -> about 610 px (round 3)

The people version of the expedition sheet: the call, who answered, who went, who did not, and
the nerve story, in two columns.

## Cut as duplicate in round 3
- The lede's "Three answered", "got as far as East Hills", "came back without a fight": the roll,
  the "What happened" rows, the "Came home" tag and the "Fights none" fact already say each.
- The "Answered 3" and "Went 2, and came back" facts: the roll is those.
- The numbers beside the nerve gauges ("0 -> 0", "4 -> 4", "5 -> 22"): the gauges show them. Only
  what a gauge cannot show remains, "from 5" for the one that rose; the exact value is the gauge's
  tooltip.
- The "strain rose to nerve level 1" row: the gauge is that.
- Kaede Kimura's abandonment from the lede (the roll says it with where and when).
- Earlier cuts stay: the route chart, the second roster, "Takings", "Found", "Lost", "Led by".

## Merged
- The call, the muster and the abandonment -> "Who answered the call": three rows with the
  outcome as the trailing word.
- The plan ("no word of what the boss does") -> a clause of the lede. The five log lines -> three
  rows, the subject said once in the heading.

## Now only a link
- "The company: the second march ..., which never set out" (`r1`).

## Which colors carry which meaning
- Nerve gauges are nerve blue, filled to the end value (0, 4, 22 of 100); the empty track is the
  sunken tone.
- "went" green, "abandoned it" red (outcome). Players: player blue with tier dot (Daichi Yamada
  tier 3; Honoka Yamaguchi and Kaede Kimura tier 2). Illfang the Kobold Lord in the title: boss
  red; Town of Beginnings, East Hills and Tolbana: place green.

## Round 4
- Serif everywhere: these files use design.css's serif for every label, number, link, tag, tooltip and chart label (the figures take `.figure svg text`); nothing sans is left in the mock or its css. Tabular figures come from design.css.
- Form audit: the nerve of each person is a bounded fill, so it is a `.meter.nerve` (0, 4, 22 of 100). The meter carries its own tooltip now ("22 of 100"), so the wrapper span from round 3 is gone. "Out for" is a figure.
- Fallen: nobody has fallen in this run, so Kaede Kimura (who abandoned the raid) is a marked `data-gone` stand-in, in the roll and in the nerve rows, with a note above the sheet and "(stand-in)" in the tooltip. The fall day is made up.
- Tooltips drop "Alive"; ranks are "#51 of 100".
- CSS: no per-surface file.
