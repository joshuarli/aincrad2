# Visual inconsistencies and jank in the BEFORE player, battle and group sheets

Locations are in the BEFORE captures (`runs/visual/before/*.png`, 1440 px wide; y is from
the top of the image in real pixels).

## Across all six sheets

1. **Kind is colored, outcomes are not.** Links take green, red, blue, purple, olive or ink
   depending on what they name (traits green, flaws red, statuses purple, techniques olive,
   items blue), and a colored dot precedes every person. Nothing is left to mark an outcome.
   Everywhere.
2. **Three label styles for the same job.** Small-caps letter-spaced labels in the facts
   strip (player, y ≈ 180), sentence-case gray bold labels in the tables (right column), and
   underlined dotted-term labels (Background, Gifts, Server rank). Player sheets, top and
   right column.
3. **Count badges** (gray pills "2", "3", "76", "1", "94") sit at the right of section
   headings and duplicate the number already in the heading ("76 facts of note... 76").
   Player sheets, every left-column section head.
4. **Section heads are sentences of different lengths and roles**: some state a claim
   ("Rose from level 1 to 3 over 30 days"), some are labels ("Nerve", "History"), some are
   whole paragraphs that wrap ("Carries a Recruit's Practice Greataxe and 1 piece of armor,
   with 3 kinds of thing on the belt and in the pack"). Player sheets; group sheets.
5. **Red is spent on dates.** Day labels ("Days 4–30", "Day 1") and timeline dots are rust
   red on player and group sheets, the same red used for flaws and harm. Player y ≈ 395–600;
   household and band, every entry.
6. **Ruled rows sit at different paddings.** Left-column dividers and right-column dividers
   do not line up across the gutter, and the left column has empty divider pairs between
   sections (player y ≈ 250, 650, 1230). Player sheets.

## Player sheets (Agil, Mio Hashimoto)

7. **The title is repeated in the lede.** "Agil: #72 scout, level 3..." directly under the
   title "Agil". Busiest y ≈ 130; typical y ≈ 130.
8. **The lede repeats the facts strip** (rank, level, trade) which sits right under it.
   Busiest y ≈ 130–200.
9. **Two rankings, one unlabeled.** The lede says "#72 scout" and the right column says "Server rank #72" (it follows total experience: Mio Hashimoto has more XP and ranks #63), while the Fame fact says "#79 of 100". Neither ranking is explained where it is shown. Busiest y ≈ 130, 200 and right column y ≈ 1040.
10. **The purse disagrees with itself.** The facts strip says 4,080 col; the life chart's purse line reads "4,186 on day 30" (Mio Hashimoto: 927 col against "1,132 on day 30"). Busiest y ≈ 200 and chart y ≈ 770; typical y ≈ 160 and y ≈ 640. The round-2 mocks show only the purse of the facts strip and the chart's peak.
11. **The band is not the link.** "Hearthward (history)": the band name is plain text and the
    word "history" in parentheses is the link, and for Agil no sheet exists for the band at all
    (Mio Hashimoto's band is a link). Busiest y ≈ 200; typical likewise.
12. **A section split across the column break.** The equipment heading "Carries a Recruit's
    Practice Greataxe..." is the last thing in the left column (busiest y ≈ 2690), while its
    box is the first thing in the right column (y ≈ 240), clipped at the top so the Weapon
    row's top edge is cut off.
13. **The "?" buttons.** Small circled question marks inside running prose, after sentences
    ("They were still married at the end. ?"), sometimes three in one paragraph; they read as
    typos and break the line rhythm. Busiest y ≈ 415–515; typical y ≈ 395.
14. **Six-series life chart with no scales.** Level, purse, housed, stress, karma and fame
    share one x axis but have no y scales; "Housed · 6 d" is a lone thick bar; stress and
    karma carry hollow and filled circles with no key; the stress series reads "0 of 100" but
    wiggles. Busiest y ≈ 735–935; typical y ≈ 640–830.
15. **Seven of the twelve ties-diagram names never render.** In the markup the `<text>` of seven of the twelve nodes sits inside its `<circle>`, which is invalid SVG, so only Koharu Yamaguchi, Daiki Ikeda, Kaito Inoue, Ren Mori and Shun Mori are labelled, while the heading names Koharu Yamaguchi, Shun Inoue and Dynamm (two of whom are unlabelled). The spouse's spoke is the red "harm" colour, and typical has four red spokes of the same weight as friends. Busiest y ≈ 1090–1360; typical y ≈ 1000–1240.
16. **Relationship labels wander.** "spouse" floats in the middle of its row, "friend" is
    right-aligned, Shun Inoue has no label at all. Busiest y ≈ 1480–1570.
17. **"Knows 53 people" and "50 others they knew by sight"** are the same set counted twice (3 named plus 50), in two places 600 px apart, with the 12 diagram names and the three "knows best" names drawn from yet other cuts of it. Busiest y ≈ 1040 (right) and y ≈ 1700 (left); typical 33 vs 30.
18. **"Alcohol tolerant" and "Dependent on alcohol".** One is a green/red split link in
    Habits, the other a red pill with a star glyph in its own section. Busiest y ≈ 1335 (right)
    and y ≈ 2575 (left).
19. **Three bar styles for three bodily states.** Health is a solid green bar, fatigue a
    beige track, stress a segmented beige track, and hidden karma a thin centered slider; all
    four are captioned with a link word ("hale", "fresh", "calm"). Busiest right column
    y ≈ 1110–1240.
20. **Empty slots printed.** Head, Arms, Legs, Shield "none" in small gray, below a weapon
    name in gray as if it were disabled. Busiest y ≈ 280–400; typical y ≈ 390–510.
21. **Odd pack phrasing**: "Pack 10 of 12 places" (busiest) vs "carrying 9, over the 8
    places it holds" (typical): the same fact in two grammars.
22. **Icon sizes and baselines vary** in Tasted and Gathered: food icons sit high, herb icons
    low, and some links are blue, some green, some gray (Pond Loach). Busiest right column
    y ≈ 2490–2650.
23. **Ranking rows mix ordinal styles and empty claims**: "44th of 49", "3rd of 17" with
    nothing else, "74th of 100 · The Lamp Room, shared with 1". Busiest right column
    y ≈ 1850–2150.
24. **Wrong-belief rows are unreadable numbers**: "what the tavern at Tolbana is known for:
    believed 498, though it is 470". Busiest y ≈ 1730–1830; typical y ≈ 1970–2090.
25. **Pills that look like achievements**: "A household at The Watch Stair Room" (green pill,
    star glyph, inside a tie row) and "Straight Seams read". Typical y ≈ 1435 and y ≈ 2380.

## Battle sheets (busiest, typical)

26. **The lede is said twice.** The bold display lede under the title is repeated word for
    word under "The fight". Busiest y ≈ 130 and y ≈ 1320; typical y ≈ 130 and y ≈ 1280.
27. **The lede's tail is garbled**: "in an expedition Honoka Yamaguchi's party of 3 · came home
    in Burrow Depths" (busiest) and "in an expedition Silica alone · came home in East Hills"
    (typical, where three people fought). y ≈ 190.
28. **The lede is display-weight bold serif across three lines** with icons and dots, heavier
    than the title above it. Both, y ≈ 120–200.
29. **Title "×1" and "and 1 more"**: "Honoka Yamaguchi, Sota Abe and 1 more vs Ruin Kobold
    Vanguard ×1". Both, y ≈ 68.
30. **Two names for one creature**: "Ruin Kobold Vanguard" in the title and card, "kobold
    vanguard" in all prose. Busiest throughout.
31. **"Hard battle" eyebrow on a fight called "all one way"**: the difficulty class and the telling disagree. Typical, eyebrow y ≈ 40 vs lede.
32. **"Alive" beside the beaten creature.** The Thornback Wasp ends with 14 of 80 vitality and is tagged Alive, correctly (the lede says it was let go), but the card sits beside "beat the thornback wasp" in the last line, so the sheet reads as two different outcomes. Typical y ≈ 245 and y ≈ 2390.
33. **Unlabelled double bars.** Each card has a green bar over a gray bar with no key. They are vitality and nerve (aria-labels only: "208 of 208 vitality left", "100 of 100 nerve"); the gray one shows the nerve it started with (60) as a different shade. Both, card tops y ≈ 275–290.
34. **Cards of unequal height in a two-column grid**: three stacked fighter cards on the left
    (to y ≈ 1260) against one creature card on the right (to y ≈ 770), leaving a 500 px hole.
    Busiest; typical likewise (y ≈ 980 vs 550).
35. **"Landed overhead chop (0/1)"**: a row called Landed that lists attacks that did not land.
    Busiest creature card y ≈ 370.
36. **Dealt / Kills / Taken** in red numbers with underlined labels; Hayato Yamada's card has
    no Dealt at all, so cards start at different heights. Typical y ≈ 1040.
37. **"0 XP +95 col"** in bold at the foot of every card, for a fight that earned no
    experience. Both.
38. **Effect chips on nearly every beat** (pain, footing, nerve, blood, momentum in red and
    green boxes, right-aligned in a ragged column), with "Tide Even → Party pressing" boxes
    appearing twice with the same text. The chips push beats to two or three times their prose
    height. Busiest y ≈ 1560–2950; typical y ≈ 1450–2470.
39. **Beat spacing is irregular**: one-line beats get 60 px, chip-heavy beats 120 px, and the
    italic first beat has its own style. Both, timeline.
40. **Status pairs that read as duplicates**: Sota Abe "heartened by Aoi Sasaki / exultant by
    Aoi Sasaki" vs others by different people; "hewn bone on the right hand" twice in the
    wounds list. Busiest y ≈ 790 and y ≈ 470–510.
41. **Item links in lowercase** ("tolbana iron sword", "practice greataxe") in cards, but
    title case in prose ("Tolbana Iron Sword"). Busiest y ≈ 500 vs y ≈ 2770.

## Group sheets (The Lamplighters' Hall, Long Road of the Mill)

42. **A 28-name wall** of dotted, inline-wrapped names with two rank badges (gold "1", gray
    "2") and some names in bold for no stated reason. Household y ≈ 250–430.
43. **Move-outs in no order**: days 0–1, 1–24, 1–24, 1–9, 1–26, 1–3, 1–29, ... Household
    y ≈ 510–1390.
44. **15 moved out but 41 − 28 = 13**: Kenta Yamaguchi and Misaki Kimura are listed both as
    moved out and as living here, with no line saying they came back. Household y ≈ 330 and
    y ≈ 700, 840.
45. **The same sentence twelve times**: "X named Y to have their place at the Lamplighters'
    Hall when they were gone." Household y ≈ 1470–2480.
46. **The facts strip is half empty**: Beds and Rent in a two-column grid with left rules,
    unlike every other sheet's facts. Household y ≈ 190–230.
47. **Band members joined with mixed punctuation**: "Sota Hashimoto · leader, Tatsuya
    Hashimoto". Band y ≈ 222.
48. **Band facts as an eight-row table** with full-width rules (founded, members, purse, dues,
    loot, store, ended "still together"), a different form from the household's facts strip.
    Band y ≈ 150–490.
49. **Promise bookkeeping drowns the band's story**: of sixteen history lines, six are
    promises made, kept, withdrawn or lapsed, and one says a member's promise "lapsed:
    nothing was left to keep or break". Band y ≈ 580–2010.
50. **Close button** is a circled ×, the only circular control on the sheet and the only
    one with its own border color. All sheets, top right.


## Added from the 90-day run (run.MvPDp3; before captures in runs/visual/before-90)

53. **A battle sheet that does not open.** `sheet-battle-typical` (#world/e5155, "Honoka Yamaguchi, Misaki Abe and 1 more vs Lapis Winder ×2") captures as a blank 913 px page, and the address
    renders no dialog; its template is present in the page, but nothing shows. Battle typical.
54. **A kill credited to a creature that did not strike the felling blow.** In the fatal fight (e5804), Storm Hornet 2 of 4 carries "last blow" and Kills 1, while the log's felling move
    (#2413, tick 937) is the fourth storm hornet's, and the card of Honoka Matsumoto says "downed by the fourth storm hornet". Battle busiest, hornet cards and the log's last row.
55. **Karma disagrees with itself.** Agil's stat table says Hidden karma +910; the life chart says +948 on day 71. Player (Agil), right column y ≈ 870 and chart y ≈ 760.
56. **A chart that stops for the dead, except one lane.** Agil's level, purse, stress and karma end at day 71, but the fame lane runs to day 90 ("Fame 22438 on day 90"). Player (Agil).
57. **Two lines run together.** Mio Nakamura's tie to Koharu Yamaguchi ends "Hard battle · Redstone Burrower · VictoryHard battle · Lesser Taurus Striker · Victory": no separator between the two
    battle links. Player (Mio Nakamura), left column y ≈ 1,140.
58. **Two ranks, neither explained.** Emiko Mori's lede says "#1 frontliner" (server rank) and her fame fact "#8 of 100"; the same pair as on the first run's sheets. Player (Emiko Mori), y ≈ 130 and y ≈ 160.
59. **A "Now at" slot that holds a verdict.** For someone who fell, the facts strip's Now-at reads "Died at South Mistwood" (and the lede says "died on day 71, killed by a Fog Bat"), then the life
    chapters say it a third time: three statements of one death. Player (Agil), y ≈ 130–215 and the last life line.
60. **Place tooltips count the dead in words the person tooltips avoid.** "1 died here" on Urbus, "3 died here" on Hornet Cave, while a person's own tooltip is now "fell day N". The mocks say "fell here".
