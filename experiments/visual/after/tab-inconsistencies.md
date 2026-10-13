# Report bugs and disagreeing figures noticed while drawing tab-world and tab-floor-1 (30-day run)

Evidence is from `.work/vis/page-30d.html` (rendered with Chrome `--dump-dom`). Items 1 to 4 look like
real bugs; the rest are smaller or may be intended.

1. **People on the floors add up to more than the world.** Floor 1's map says "99 people in 10 places"
   (the `here` counts 50+10+7+7+10+0+1+6+3+5) and Floor 2's "31 people in 12 places": 130 people, in a
   run of 100 players (96 alive). A person cannot be on both floors. Either "here" is not "now" (the
   figure legend in the mock calls it "people there now") or one floor counts people who have been there.
2. **The same person takes a different tier colour on different surfaces.** Kaito Hashimoto (p51) is tier 3
   (with rank 5) in the Floor 1 tab and tier 2 on the front page and the Monument; 56 of the 100 people have
   two tiers across the page (for example p39 Takumi Yamazaki 3 and 2, p36 Sota Abe 0 and 1, p91 4 and 3).
   If tier is as-of-the-surface's-day that is a design choice, but then the name's colour is no longer one
   meaning everywhere.
3. **"1203 col" against "1,203 col".** The Worth noting row says "paid 1203 col for a Mesa Guard"; its own
   caption says "1,203 col". Every other figure on the page has thousands commas.
4. **Plural and count grammar:** "and 1 more places" on the Floor 1 tab; the map's label "1 deaths here".
5. **Two items called "Hoops and Hinges" with different ids** (g200 read on day 1, g263 sold on day 13): the
   same name linking to two sheets. Probably a book and a copy; the reader cannot tell.
6. **The front page and the stories disagree on what is one story.** The lead ("Kaito Inoue's charge against
   Kaito Hashimoto, and the loss that followed", days 11 to 18) and the first "Also told" row ("Kaito Inoue
   accused Kaito Hashimoto", days 11 to 12) are the same event in two chapters.
7. **Hunts do not add up to fights.** The places' "hunts" total 2,696 (floor 1) + 542 (floor 2) = 3,238;
   the Kept fights lane says "7 of 4,157" fights fought. The 919 gap may be fights outside places or duels,
   but nothing says so.
8. **The map draws closed gates to floors 3, 4 and 5 and none to floor 2**, which opened on day 18; floor 2
   is reachable only from the sidebar.
9. **Marks of different shape for the same event.** On the Floors lane Illfang's fall is a disc (linked to the
   battle) and Bullbous Bow's is a triangle linked to the boss sheet (`b2`), while the page's "Still to fall"
   links `b1`. Not wrong, but the two falls are not drawn alike and neither says which floor a boss guards.
10. **The Raids lane draws 168 "calls" as ticks** with a hover title "168 calls to a raid": a count with no
    use on a page that otherwise draws only what happened.
11. **Dead names that read alive:** the lead story's sentence ("Kaito Hashimoto told Kaito Inoue ...") has
    plain, unlinked, uncoloured names, including the dead Kaito Hashimoto. Every other place the name appears
    draws it muted with a dagger.
