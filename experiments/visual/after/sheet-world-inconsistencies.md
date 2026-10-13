# Visual and data inconsistencies in the world sheets

Sections up to "Found while applying round 4" were found on the first reference run
(run.VZ0BUY, 30 days, no deaths) and its before-captures; the dagger/tooltip collision and the
no-deaths limit below no longer apply (design.css fixed the first; the 90-day run has 16 deaths).
The last section is new, from run.MvPDp3 (90 days).

Captures in `runs/visual/before/` (1440 px wide). Locations are rough y offsets in the PNG.

## Across sheets
1. **Four sheet widths for one component.** Gear (Greataxe) is about 430 px wide, monster, boss,
   location, item and fact about 600 px, record and why about 760 px, both expeditions about
   1150 px. The same dialog changes width by kind, so prose measure runs from ~45 to ~150 characters.
2. **Header rule color varies by kind with no meaning a reader can learn:** none on monster, boss,
   location, item, gear; amber on the solo expedition, grey on the raid, green on record and fact,
   rust on why (all at y≈92).
3. **Link colors encode the kind of name.** Players carry blue or green dots (meaning undocumented;
   the same person changes dot color between sheets: Keita blue, Sachi green in why, y≈130),
   places get a green underline, creatures a red underline (boss guard, y≈228), items take rarity
   colors (green Golem Chiselstone on the monster sheet y≈880, purple Coat of Midnight on the boss
   y≈274, a blue *title* on Anneal Blade y≈67), glossary terms are brown, blue, teal or purple dotted
   (vitality teal, accuracy blue, guarding purple, slash brown). At least nine link treatments.
4. **Two underline styles:** solid hairline for references, dotted for glossary terms, and the
   facts-strip labels (LEVEL, COL, LAIR) are dotted too, so labels look like links.
5. **Facts strips come in three shapes:** small-caps labels over bold values (monster, boss, item,
   location), sans labels with left hairline dividers wrapping onto a second row (expeditions,
   "Lost" alone on row 2 at y≈248; boss "Reward / Clears" on row 2 at y≈253), and a label/value
   table directly under them restating more facts (expedition Fights/Cost/Takings/Found, y≈296–452).
6. **Section heads restate themselves.** "Met in Sun Quarry, Gale Cleft and 2 more places" then a
   row labelled "Met in" with the same places (monster y≈657–731); "It eats nothing" then "Eats:
   nothing" (y≈977–1027); "A one-handed sword that strikes for 32 and takes up to +8" then the same
   numbers in the facts (item y≈386).
7. **Count pills** sit on the right of section heads with numbers that repeat the heading ("63
   people hunted here" + "63", location y≈1012; "3 forms" + "3", boss y≈381).
8. **Double rules / empty spacer bands** between the facts strip and the first section (monster
   y≈575–604, boss y≈297–326, location y≈520–549, item y≈305–333): two hairlines with nothing
   between them.
9. **Dated lists use an accent-red "Day N" head on its own line with a timeline rail and hollow
   rings** (location y≈485–930, record, why, expedition log). Every date is the loudest thing on the
   sheet, so the accent no longer marks anything.
10. **Three caption styles:** italic serif (route and fact figure captions), sans grey (route
    legends), muted italic notes ("illfang is how the rules know it", boss y≈548).
11. **The "rules of the fight" dump uses a larger lede size per card** ("Part of a stone giant body."
    and every technique description, ~19 px) than the sheet's own lede, so engine trivia reads
    louder than the description (monster y≈1250 onward, gear y≈840 onward).
12. **Icons appear on some rows only:** the first of each creature pair in location (y≈645, 685)
    but not the ×2 rows; creature icons in the expedition log but no player icons; an icon on the
    monster and item titles but not on boss, gear or location.
13. **Captures end in a white band** below the page ground (location y≈1015–1100), so the
    stylesheet's ground does not cover the document.

## Per sheet
- **Monster (Chisel Golem).** Eight body-part blocks repeat "Part of a stone giant body." eight
  times (y≈1400–4000); "Col 2,800–3,900" has no explanation; "Holds: head, jaws" for a statue.
- **Boss (Illfang).** The lede says "nobody has fought it yet. It still stands" in plain body while
  doctrine names are links in three colors; "1 of its guard arrives" (singular "guard" for the
  sentinels); "it becomes lord wary" exposes an engine state name; "Engages 4 enemies at once" is
  buried at y≈5200.
- **Location (Town Watch Beat).** "between level 2 and level 2, most often near level 2; it is
  level 2, and 0 take it for less" (y≈813); a one-bar chart for it (y≈889); "Here now 0"; the
  legend names "a death" but the drawing has none (y≈305).
- **Expedition (solo).** The lede says "on level 3" while the route figure draws Illfang's Chamber
  on a "Boss room" band under "Labyrinth, level 2" (y≈131 vs y≈648); "where one of them had never
  stood" for a party of one; "saw to them, and were paid" (y≈980 in the second slice); the
  sparkline in the nerve table is a black wedge with no axis (y≈970); legend glyphs are colored
  but the route marks are green/red circles that match none of them.
- **Expedition (raid).** The route labels render at ~17 px against ~9 px on the solo route, because
  the drawing scales to its width (y≈560–675); "The call" lists 3 who came, "Who went" 2, the nerve
  table 3 (Kaede Kimura abandoned before leaving, y≈1444); the "Home" pill while it ended in
  Tolbana, not Town of Beginnings; "Company: The second march ..., which never set out" in amber
  on a sheet whose lede says it set out (y≈268).
- **Gear (Greataxe).** Weapons are listed twice: lower-case fight names (y≈456) and capitalized
  world names with icons and rarity colors (y≈4700); 25 vs 22 entries. Technique links use bold for
  named techniques and a gold chip for Whirlwind (y≈417), a third link style.
- **Item (Anneal Blade).** The title is blue (rarity) while every other title is ink.
- **Record.** No lede: the sheet opens on two bare rows (y≈138–178) in small sans, then a
  16-entry timeline where the subject's name and dot repeat on every line.
- **Fact.** The lede repeats the title as its first words ("The hidden warren window: first held
  by..."); the travel chart's name labels are ~9 px sans, below the type scale (y≈520–975), and
  the "Heard 36 of 88" label floats mid-height at y≈741.
- **Why.** Three reason blocks with left rules and pills (grey "recorded", amber "worked out
  again"); "What it rests on" in 11–12 px rows; the Reasons paragraph (y≈690–900) is one
  120-word machine-joined sentence with grey dots before unlinked names and blue before linked ones.

## Between the AFTER mocks (to reconcile)
- These world mocks put a row's date on the right as muted detail; the player mock
  (`sheet-player.css`, `.row.dated`) puts it on the left in a 9ch column. One should win in
  design.css.
- `.row { align-items: baseline; }` is proposed by both the player lane and here
  (`sheet-small-kinds.css`); the world mocks without a per-surface stylesheet still show the
  detail riding a few pixels high.

## Found while restoring icons and tooltips (round 2)
- **185 of the 1,870 icons in `content/icons` are 512 px squares with a wide empty margin** (the
  Chisel Golem, the Coat of Midnight, the Tolbana Iron Greataxe and Tolbana Iron Sword among
  them); the other 1,685 are 40-110 px and trimmed. Placed in the same 20 px or 40 px box, the
  padded ones read two to three times smaller (the Chisel Golem head icon at y~55 and the Coat of Midnight on
  the boss facts at y~274 in the before captures). Fix at build time by trimming them; the mocks work round it with
  `.ic.pad`.
- **Icons are not square** (a quarry lizard is 62x41, a ruin kobold sentinel 77x112) and the
  stylesheet gives `.ic` no `object-fit`, so they would stretch. The mocks add
  `object-fit: contain`.
- **Tooltips are multi-line in the page** (a weapon's tip is five or six lines) but the
  tooltip rule in design.css collapses newlines; `white-space: pre-line` fixes it.
- **A boss has no icon** (`content/icons` has none for Illfang) while its guard and reward do.
- **The glossary index "Places no one has been to" is the sheet behind every unvisited place's
  link** (`l60`, `l65`, `l67`, `l68`), so the Chisel Golem's four "Met in" links all open the
  same page, with no sign on the link that the place was never visited.
- **A raid company titled "which never set out" lists a raid that did set out** (company `r1`:
  "broke up without going in", yet its own "The march" row says the raid went as far as East
  Hills; expedition `x3262`: "set out ... came home"), so one march is told two ways.

## Found while restoring colors and gauges (round 3)
- **design.css has no creature color**, though the old page tinted creature names (`--k-creature`,
  magenta); a creature link is the only kind of name that would stay ink. The mocks propose
  `--c-creature` and `.ref[data-kind="monster"]`.
- **design.css has no color for knowledge** (`--k-lore`, green, on the old page's "who came to
  know it" figure); the fact mock proposes `--lore`.
- **`.meter::after` and `[data-tip]::after` both use the same pseudo-element**, so a gauge cannot
  carry its own tooltip (the fill would turn into the tooltip). The mocks wrap the gauge in a span
  that carries `data-tip`.
- **A tooltip's colored edge only exists for rarity** (`[data-tip][data-rarity]`); a player, place
  or boss tooltip has none, so only items show the old page's edge.
- **A person's tier is a rank by total experience** (`data-tier` on the old page's refs), not a
  stored label; the dot's meaning is explained nowhere on a sheet.
- **A pronoun mismatch**: the run tells Nanami Ito and Daichi Yamada as "they"; the old sheets
  mix "they" with plain names, and the round-2 mock said "she" by mistake.

## Found while applying round 4
- **A fallen person's tooltip cannot show.** `.ref[data-gone]::after` draws the dagger, and the
  tooltip draws on `::after` too; with equal specificity the later dagger rule wins, so an open or
  hovered tooltip on a fallen name collapses to a dark box holding only a red dagger (seen in a
  test page and left in the stand-in links on the raid and location mocks, which carry a
  `data-tip` with the fall day). Move the dagger (a `<sup>`, or a background mark) or the
  tooltip to another pseudo-element.
- **The head's icon gap depends on the icon.** `.head .ic.lg` keeps the 8 px right margin of
  `.ic`, while `.ic.lg.pad` sets its margin to cancel the padding, so a padded icon's text starts
  8 px closer than a trimmed icon's (the golem against the Anneal Blade).
- **A run with no death cannot exercise `data-gone`.** All 100 players are alive on day 30, so
  the mocks stand a fallen name in and say so.
- **Tooltips repeated "Alive"** for every player (100 of 100); dropped everywhere in the mocks.

## On the 90-day run (run.MvPDp3)
- **Three causes for one death.** Diavel's death sheet and tooltip say "not in a fight"; the why
  sheet for their friends says they "died in Urbus from Illfang the Kobold Lord"; the raid's
  own log says "Nobody was lost taking it", with the raid's "Lost: nobody" fact, and then
  "died in Urbus" at 21:53 as an "Afterwards" line. All true by their own definitions, none says
  the same thing.
- **A place's events hide most of its deaths.** Hornet Cave's tooltip says "3 died here" and the
  route marks three, but its "things of weight" list (8 of 204, two of a kind at the most) holds
  Lisbeth's fall and none of Takumi Yamazaki's or Honoka Matsumoto's.
- **"Walked away from the party, before it had hunted at all, and it came apart with them"** is
  told of a person who went alone (Honoka Matsumoto, solo trip `x6124`): a party of one.
- **A won fight with no row.** Takumi Yamazaki's trip counts "1 won . 1 lost" and 424 XP and 688
  col taken, but only the lost fight was kept; the sheet cannot say what was won.
- **`.ic.pad` moves the text.** Its footprint (40 px wide) is 12 px wider than a normal icon's, so
  in a list of weapons the padded Tolbana Iron Greataxe's name starts 12 px right of its
  neighbors'.
- **The fact "87 hold it at the end of the run"** against "94 came to hold it": seven people lost
  it, and 16 people died in all, but the sheet does not say whether the seven are dead.
- **Two sheets for one march.** The fifth march on Illfang (`r4`, "which took it") and the raid
  `x2578` each tell the same day-19 events (the call, the three, the last blow) in different
  words and different orders, and the raid's "Company" link and the company's "The march" link
  point at each other.

## On the 30-day reference run (battle e2823, Hornet Cave l16, expedition x2626, household h7)

1. **"Won" on the Hornet Cave sheet is not a count.** "Hunted here most" reads "Kibaou 4 hunts · 76 won", "Mio Tanaka 4 hunts · 76 won", "Ayaka Yamada 4 hunts · 76 won", then "3 hunts · 57 won" twice. Wins cannot exceed hunts, and 76 = 4 x 19, 57 = 3 x 19. `crates/analysis/src/places.rs` (hunters loop, ~line 118) sums `event.value` of each Hunt event per actor and `places.rs` in the report prints it as "won". The value is a per-hunt quantity (19 here), not a win. The mock cuts the column; the fix is to count wins or drop the figure.
2. **"What else happened here" lists an event from another place.** Hornet Cave's list holds "Koharu Takahashi broke their word to Kaito Yamada on a meeting at Town of Beginnings by day 27" (day 27). The event names Town of Beginnings; the sheet is Hornet Cave.
3. **"Akari Yamamoto fell back from the Storm Hornet at Hornet Cave"** is how the same sheet describes her death (listed in "Fell here" and killed day 19 by a Storm Hornet). "Fell back" reads as a retreat; the sentence means she fell.
4. **A creature acts after it fell.** Battle e2823, move 19: "Misaki Kimura hit the first windwasp's thorax ... The first windwasp fell." Move 20: "The first windwasp hit Misaki Kimura's right leg with a sting". The first windwasp's card (4 of 6 stings landed, 2 dealt) counts that strike, and the second windwasp, which fell at move 15, never acts again. A dead fighter should not take a turn.
5. **Dealt does not add up to the log.** Windwasp 2 of 3 "Dealt 9" while its four moves in the log (2, 5, 8, 12) deal 1 + 1 + 3 + 1 = 6; windwasp 3 of 3 "Dealt 17" against 4 + 3 + 0 + 3 + 3 = 13 in its moves. Windwasp 1 matches (2). Honoka Yamaguchi (20 + 21 + 67 = 108) and Misaki Kimura (13 + 44 + 41 = 98) match. Probably venom ticks that no log line names: if so the card should say so.
6. **A fallen creature has a half-full green vitality bar.** The three windwasps are shown at 76, 101 and 91 of 158 (amber and green bars) after the moves that killed them: they die by a destroyed thorax, not by running out of vitality, so the bar contradicts the dagger.
7. **Two solo expeditions in one fight.** The battle at Windcut Shelf says "Expedition: Honoka Yamaguchi alone · came home · Misaki Kimura alone · came home". Their tooltips are x2665 "Honoka Yamaguchi alone to South Pasture, 3 fights" and x2664 "Misaki Kimura alone to South Pasture, 5 fights": two people "alone" who fought side by side, and a fight at Windcut Shelf inside trips to South Pasture. Either the trips are not solo or the battle links the wrong ones. The link text also drops "to South Pasture".
8. **Expedition x2626's rows are out of order.** The sheet lists "Met Storm Hornet ×4 ... and lost", "Akari Yamamoto died in Hornet Cave", then "Met Storm Hornet ×3 ... and won: 302 HP lost, 624 XP, 1,530 col". The takings are those of the win, and a win cannot follow a death. The won fight also has no battle sheet or link; only the ×4 loss (e2777) does.
9. **A household's head count and its lists.** The Church Dormitory: "31 people have lived there", 21 living and "Stays that ended: 11" make 32 stays; Daiki Ikeda is in both lists (a person with two stays counts twice). The sentence says people; the fact counts stays.
10. **A rank mark on one row only.** In "Stays that ended" Hina Shimizu alone carries a gold "1" medal (rank #1 of 100); the Misaki Kimura medal in the battle sheet (#2, silver) is the same mark. No other row of either sheet shows rank in this form, and the rank is also in each tooltip.
11. **Repeated label "Level band".** Kicker ("hunted at levels 3–4"), fact label and value on the same location sheet say the same range three times (not a bug; recorded for the redesign).
