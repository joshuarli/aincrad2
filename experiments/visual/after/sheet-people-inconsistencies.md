# Inconsistencies and bugs seen on the player sheets (30-day run)

Evidence is the rendered sheet of the 30-day reference run (`#world/p58` Mio Nakamura, `#world/p63` Emiko Mori) and the stored
glossary text. The first group look like report bugs for a bug lane; the second are figures that disagree or read wrongly.

## Probable bugs

1. **A gift listed twice.** Mio's Gifts row reads "Steady hands I" twice, once a link (`trait-36`) and once an unlinked `span.quiet`
   (`Steady hands`, between "Field sense I" and "Sword Aptitude II"). The glossary says "Holding at level I leaves this permanent mark",
   so the gift and an earned mark share one name and the row prints both.
2. **Wounds on a part that is already lost.** Mio: "the left eye lost · bruise in the left eye". Emiko: "the left hand lost · cut in the left
   hand" and "the right hand lost · cut in the right hand". The second mention of the part is an unlinked `span.quiet` repeat. Also Emiko:
   "the head lost" on a living person.
3. **A label that opens nothing.** The footer of both sheets reads "Everything they knew (N facts) · Work and rankings"; "Work and rankings"
   is a `span.more.quiet` (`data-of="n58"`) with no link, drawn like a link's neighbor.
4. **"Knows best" is said by three people.** Mio: Koharu Tanaka and Sho Abe are each "friend, knows best", and a separate row says
   "Knows best Ducker". Emiko: Mio Hashimoto is "friend, knows best", and "Knows best Haruto Yamazaki and Ducker" follows. A superlative
   cannot hold for three people at once, and the rows order and the bold names in the diagram (Koharu, Sho Abe, Yuto Ito) differ from them.
5. **Dangling adjectives in the lede.** "...before Aincrad took it away, miserly and exploring." (Mio) and "...the assumption that broke
   it, longing and brave." (Emiko): the traits, set after a comma, read as describing Aincrad or the assumption.
6. **Two Life rows for one fact.** Emiko, Days 8-30: "Gave way 11 times; the worst, under the dark in Town Watch Beat, left its mark: holds
   grudges" and "Reached nerve level IV: they broke 11 times. It left its mark: short tempered and picky". Same days, same count of 11.
   Mio's "Days 15-29: they broke three times and held three times" and "Days 24-29: Broke three times; the worst..." also overlap.
7. **Six Life lines.** Emiko's sheet has six dated lines; the design allows at most five.

## Figures and words that disagree

8. **Two ranks, one unlabeled.** The kind label says "#52 of 100" (Mio) and "#5 of 100" (Emiko); the Fame fact says "#32 of 100" and
   "#62 of 100". Every mention's tooltip repeats the first ("#52 · level 4 · smith"). Nothing says what the first ranks (it follows level
   and experience: Diavel #4, Emiko #5, Sota Sato, level 2, #96).
9. **Pack capacity phrased two ways.** Mio: "carrying 9, over the 8 places it holds" (it is over, and says so in words); Emiko:
   "8 of 8 places". The same measure should read the same ("9 of 8 places").
10. **A friend whose line is harm.** Mio's diagram draws Sho Abe as a heavy red line and the row says "friend, knows best", with seven broken
    words; Koharu Tanaka is a heavy blue line and three broken words. Each tie has one line kind, but the sheet says both.
11. **Home counts have no unit.** "Lived at The Church Dormitory and The Carters' Yard: 10 at home, 9 in a bunk" (Mio) and "3 at home,
    2 in an inn room, 6 in a bunk" (Emiko) do not say nights or days, and add to 19 and 11 of 30 days.
12. **One word, two traits.** Mio's Temperament "Solitary" is the low end of Sociability (`trait-30`); Emiko's Lifestyle "Solitary I" is a
    different trait (`trait-13`, a mark earned by breaking). Emiko's Temperament says "Reserved" for the same axis.
13. **Marks are Lifestyle traits.** The glossary files "Short tempered", "Picky" and "Holds grudges" under Lifestyle (`data-eyebrow="Lifestyle"`),
    yet the sheet lists them in a separate Marks row away from the Lifestyle row, and again in the Life lines.
14. **"Key" is a creature's rib.** "Keys: 1 key taken · rarest: Storm Hornet Wing Rib" names a "Rare key" (the glossary eyebrow) that is also in the
    pack; "rarest" of one is meaningless.
15. **A cook who is a smith.** Mio's Skills row lists combat, smithing, searching, yet the sheet shows "Cooking 38 pieces made". Plain
    fare needs no craft (agents.md), but nothing on the sheet says so.
16. **"things" and "pieces".** Life: "9 things made"; Work: "9 pieces made".
17. **Boss-kill hairline unexplained.** The chart has a gray vertical hairline at about day 18 (the day Illfang fell, per Emiko's Life line);
    the chart gives no label for it.
