# tab-floor-1 (90-day reference run, a cleared floor): before 16,969 px, now 954 px

Built from `runs/run.MvPDp3/history.html`. In that page a floor tab is the world as it stood when the
floor fell ("A history of 100 players as it stood when floor 1 fell, on day 19"), so this tab's map
and head-counts are as of day 19. Its tab-bar label is "Floor 1, cleared day 19".

**The claim:** Illfang the Kobold Lord fell on day 19. The title is the claim, with the boss in boss
red; "Floor 1" is the kind label, so the title does not repeat it.

## 1. Cut as duplicate (principles 4 and 7)

- **The boxed pull-quote and its "Read next".** It was the Honoka Yamaguchi story told twice, once in
  the box and once as a chapter. The rows under "The fall" tell it once.
- **The subtitle "as it stood when floor 1 fell, on day 19", the Overview and the Ending.** The title
  says it.
- **The timeline strip, the economy chart and the flow.** Same figures as the world tab, over a
  stretch of it; the world tab owns them.
- **The stories list, records, gazette, ledgers and everything else the world tab or its destinations
  own.**
- **The Alive lane and "Alive 100 of 100".** Nobody had died by the time floor 1 fell on the floor
  itself; Diavel is the first to fall, that night.
- **A heading over the places list.** Each row is a place, creatures and hunts.
- **The map's old caption and its figure-title "Floor 1".** Kind label and title say it.

## 2. Merged

- The boxed lead, the front-page item and the chapter's Day 19 lines are the four "The fall" rows.
- "Last blow", "Led by" and "Marches mustered" are the three facts the old box buried in one sentence.

## 3. Moved to their own destinations (side nav, serif)

Floor 1's children: **Places**, **Creatures**, **Expeditions**, **Raids**. Also in the nav: **Floor 2**,
**Floor 3**, **Floor 4**, and **The Monument** (where Diavel's row lives; the world tab links it).

## 4. How the template handles a cleared floor and an unfinished one

One template, four slots, filled by what the floor has done:

| Slot | Cleared floor (this mock, floors 1 to 3) | Unfinished floor (floor 4) |
|---|---|---|
| Kind label | "Floor N" | "Floor N" |
| Title, the claim | "{boss} fell on day D" (boss in red) | "Nobody has fought {boss}" if no march went in, else "{boss} still stands" |
| Facts (at most four) | Last blow, Led by, Marches mustered | The boss asks (level, raid size), Guarded by, Reward |
| Map | places and head-counts as of the fall; the boss room red | as of the day the run stopped, with a red square under each place for each death there |
| Story rows | "The fall": the call, the door, the prize, what it cost | "Toward the boss": the expeditions that got closest, each with its outcome tag |
| Places list | creatures and hunts per place | same |

The mock is floor 1. Floors 2 and 3 would add deaths on the floor to "The fall" (floor 2 lost 4 on its
own ground); floor 4's map would carry death squares (the page draws them as `tl-death` rects; the
mock does not move them, so its map shows none, which is right for floor 1).

## 5. What is on the page, from the run

- Facts: last blow Diavel (muted, hollow dot, dagger; hover open: "#98 · fell on day 19 · frontliner");
  led by Honoka Yamaguchi; five marches mustered on Illfang, one went in (the fifth).
- Map: the page's own layout at the fall: Town of Beginnings 35, West Field 9, Horunka 9, East Hills 12,
  Tolbana 26, Town Watch Beat 4, Burrow Depths 1, Illfang's Chamber 4 (100 in all, no deaths on this
  floor); the hover on Town Watch Beat is open and its head-count line is the map's, not the run's end.
- The fall: the call nine times and 3 answered at Tolbana; the new blade in phase 3 with Kirito at the
  end; Diavel took Coat of Midnight and nobody was lost taking it (the Coat's hover says it lies at
  Urbus where Diavel fell); that night Diavel bled out at Urbus, alone, on day 19.
- Places: West Field 3,311 hunts, East Hills 1,631, Horunka Forest 669, Burrow Depths 584, Town Watch
  Beat 418, from the place sheets; "and 5 more places".

## 6. Which color carries which meaning

| Color | Means | Where |
|---|---|---|
| Red name | a boss | Illfang the Kobold Lord (title) |
| Muted name, hollow dot, red dagger | a person who has died; hover gives the day they fell | Diavel |
| Blue-teal or violet name, tier dot | a person and their standing | Honoka Yamaguchi, Kirito |
| Green name | a place | Tolbana, Illfang's Chamber, Urbus, the hunts list |
| Plum name | a creature | every creature; Ruin Kobold Guard's hover is open |
| Violet name | an epic item | Coat of Midnight |
| Disc: pale, mid, deep green, red | safe ground, field, labyrinth, boss room | map and legend |
| Red dashed lines | gates closed until a boss falls | floor 3 to floor 5 stubs |

## 7. Form follows data

Hunts are unbounded counts, so they are figures, not bars; ring size grows with the square root of the
head-count and the count is printed; ground, kind and rarity are colors; nothing on this tab is bounded
or signed, so no `.meter` or `.scale`.

## Decisions applied

Serif everywhere; no "alive" or "dead" in any tooltip, tag or fact; tooltips colored by kind (three open:
a person, a place, a creature); icons from `content/icons` (512 px ones use `.ic.pad`).

## Proposed additions to design.css (tab-floor-1.css)

`nav.side .brand`, `.group`, `.sub`; `.row .when`, `.row .what`, `.row .name`; `.section.bare`; the map
classes (`--tint` by ground, ways, gates), `.legend`; `.pin`, `.pin.right`.

## Judgement calls to check

- The place sheets are run-wide, so the hunts on this tab count to day 90, not day 19; their tooltips drop
  the "N here" line for the same reason (the map's own counts are the day-19 ones).
- Living people's hovers (level, role) are as of day 90 for the same reason.
- "Floor 1 · cleared day 19": the mock does not add that label to the kind line, because the title
  already says day 19.
