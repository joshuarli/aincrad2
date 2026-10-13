# Against Windwasp ×3: battle sheet, round 3 (before: accepted after/ mock 2,384 px; after 2,510 px)

**Bet:** the fight can be read at a glance before it is read line by line: one chart of who hit how hard, and who held the tide.

## What changed against the accepted mock

- **Added: "the fight in 22 moves"** under the cards. One column per move, numbered as the log numbers them: the party's blows rise above the line (blue), the windwasps' fall below it (rose), a miss is a hollow dot, a † marks a windwasp falling (moves 15, 19, 22). Round breaks are dashed. It shows what the 22 lines say in prose: the party landed six big blows (13, 20, 44, 21, 41, 67) and the windwasps sixteen small ones (0 to 4). Damage is drawn at true scale, so their stings are slivers; that is the story, not a rendering fault.
- **Added: the tide**, a step area under the same columns (enemies with it below the line, the party above, even on it) from the five "the tide turned..." captions. Those captions (moves 2, 5, 10, 14, 15) are **cut from the log**, which now has no sub-lines. Assumption: the tide is even before move 2, the first change.
- **Move numbers** in the log are colored by side (party blue, windwasp rose), so a column of the chart finds its line. The line wording, the `+`/`−` disclosure and the one open calculation (move 22, with the neutral-mobility wording) are unchanged.
- Cards, gear icons, foe cards and facts are as accepted.

## Colors

Party = `--c-player`, windwasps = `--c-creature` (the name colors), tide fills are those two blended into the surface, daggers `--bad`, the accent stays on the last blow.

## Not drawn, and why

A vitality-over-rounds chart per fighter: the log carries only damage of struck blows (Honoka Yamaguchi's sum to 11 while he ended 30 down), and the rest of the loss, the venom, has no per-move figure. Only final vitality is on the sheet. It needs the report to carry the vitality after each move.

## Cost

The chart adds about 230 px and the removed tide captions give back about 100: net +126 px. The sheet stays under two screens and the log is whole.

## Token proposals

`.log .n.us` / `.n.them` (a move number in its side's color); the damage-and-tide figure uses only `.figure svg`, `--c-player`, `--c-creature` and a `color-mix` of them with `--surface`.

## Owner review (round 3, item 8)

Accepted as drawn.
