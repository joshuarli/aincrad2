# Round 3: report bugs and disagreeing figures (tab lane)

Evidence is from `.work/vis/page-30d.html` (Chrome `--dump-dom`) and the captured shots.

1. **Floor 2's map legend overlaps the "Redstone Gully" label** in the real capture (`tab-floor-2.png`).
2. **Floor 2 draws five gate labels for three gates**: "floor 1" twice (Illfang's Chamber to Urbus, Town of
   Beginnings to Urbus) and "floor 3" twice (Taurus Throne to Zumfut, Urbus to Zumfut).
3. **"Marches mustered: 1, one went in" on the Floor 2 tab** reads as a raid on the boss still standing; the one march
   was on Bullbous Bow (day 23). The boss sheet has no "who came for it".
4. **The Floor 2 hunts table hides the road to the boss.** Throne Approach, Horned Gallery and Lapis Labyrinth (6, 11
   and 19 hunts) are in "and 4 more places".
5. **The Registry's "N weeks" repeats its sparkline** (the line sits on the baseline in the weeks the name was not
   posted: Shun Inoue 12,12,5,2 and "2 weeks").
6. **The thefts list is ordered by worth, not day**, under a "Day N" column (day 1, 2, 4, 3, 5), and its legend
   ("Answered", "Open", "Stands") does not match the tags it shows ("Got away", "Seen"). "Thefts 23" is the heading
   badge and the first fact.
7. **Hunting-party sentences name people in plain text** (no tier dot, no link), unlike every other surface.
8. **Tier of one person differs by surface** (56 of 100 people, e.g. Kaito Hashimoto 3 on the Floor 1 tab, 2 on the
   front page); the colour of the name is not one meaning page-wide.
9. **The karma chart changed between two renders of the same page** that I dumped an hour apart: ten bins
   4, 7, 12, 28, 49 in the first and 2, 0, 6, 6, 86 in the second. The rest of the page text was identical. Possibly a
   concurrent code change; unverified.
10. **Duplicate-looking ids**: each floor panel repeats sections (Registry, Economy blocks) with their own
    day-bounded figures (Economy prices "18, 17, 18" on a floor panel against the world's five weeks), so a
    destination's number depends on which panel it is read in; nothing says so.
11. Still open from the last round: the floors' "people here" counts total 130 against 100 people.
