# Reader 3: an independent read of run r3 (200 people, 60 days, seed 3) at the ref20 program

Brief: read as the owner would, knowing only the house style (`docs/STORY-STYLE.md`) and sections 1, 4 and 7.3 of the
campaign document. No implementation notes, lane reports, checkpoints or work queue were read. Source: `runs/ref20/worldlab
prose runs/ref20/r3 --telling content --story content --dump` (11,162 library files plus 21 world surfaces; the world tab
has 8 chapters), `worldlab sample` for 54 lives, and the same dump of r1 and r5 for the fronts and deaths. I wrote my
first-pass notes before opening `reader-2.md` (and I did not open `reader-1.md`; I use its verdict counts as given in
the brief). Part 2 compares with reader 2.

Counting convention (as reader 2): a count is a line count from a grep of the dump. `world` is the all-floors tab set,
`floors` the three per-floor tab sets (they repeat the world items, so do not add them), `library` the sheets. Every
quote is verbatim from the dump; the dump drops link text, so a `(?)` link shows as `()` or nothing, and chips print as
`[label]`. Questions per item: **H** what happened, **N** the named thing, **F** a felt moment and the recorded event
behind it, **W** why, **C** what to cut, **E** what I expected and did not find; then a verdict (keep reading / skim /
stop). Items were chosen to avoid the ones reader 2 wrote up where I could (reader 2 read Mei Suzuki, Ayaka Kimura, Dale,
Mito, Noriko Sasaki, Sasha, Kaede Yamamoto, Shun Takahashi, Kaede Ikeda, Riku Suzuki, and the deaths of Emiko Ito, Sota
Suzuki, Shun/Hayato, Mito, Koharu Mori); the chapters of Emiko, Sota, Mito and Shun/Hayato I read again because they are
the page's spine.

# Part 1

## 0. The page itself

- `ls -l`: r1 `history.html` 9,282,490 bytes, **r3 16,963,868**, r5 16,950,429. The campaign target is at most 8.5 MB and
  2,500 sheets; r3 holds **11,128 sheets** (`<template data-sheet`). Unmet by double.
- Where the bloat is (r3, bytes): sheets 12.6 MB of 16.96 MB. 200 player sheets 3.06 MB (15 KB each, 6.6 KB of text); 3,742
  "Why" sheets 3.01 MB (417 of them under 200 bytes of text, e.g. `A widening journal made Argo rambler, at level 3.` /
  `Argo was out to explore the frontier. recorded`); 1,284 "Way of life" sheets 0.84 MB; 9 "Fatal battle" sheets 0.80 MB
  (89 KB each); 3 "World guide" 0.64 MB; 129 creature sheets 0.41 MB. The main page is 1.97 MB, of which **1.54 MB is 65 inline
  SVGs**; its 72,000 characters of prose are under 4% of it. In the dump, one 164 KB fight sheet (`e9683`) is about 94%
  engine arithmetic lines (`stat ...`, `margin ...`, `#1251 tick 266 ...`; 10 KB is prose).
- **Dropdowns: the owner banned them; they are everywhere.** r3 has **7,771 `<details>` elements, 978 open, 6,793 closed**
  (r1 4,864/732 open, r5 7,859/973 open). Closed: 1,810 `details.more.rests` ("What it rests on" lists), 692
  `details.more` (each chapter hides its tail: `eight other things recorded in that scene`, `ten other things recorded in
  that scene`, `74 more bands`, `13 more lines of this story`), and 2,087 plain `<summary>` rows on fight sheets where
  each blow's sentence is the summary and the arithmetic sits in a closed `div.calc`. Player sheets: about 13
  `<details>` per sheet, **only the story one is open**; relationships, knowledge, kit, character, standing, work, living,
  lifeline and noted are closed (2,312 of 2,512 closed across the 200 player sheets). A reader opening a person sees one section and
  nine headings. A sheet does **not** show everything at once.
- The dump shows the folded text as ordinary text, so every dump-based gate (including the prose gate) reads text the
  reader cannot see without clicking.

## 1. Item by item

### 1.1 Surfaces (6)

- **Front page (r3).** H: four bosses fell (two solo), a widow-and-accusation story, the Hina Sato story, then three
  affair lines and four 20-col thefts (15 items in all). N: Illfang, Asterius, Nephila Regina, Bullbous Bow, Kingbreaker Axe, Sasha, Hayato
  Hayashi. F: none on the boss lines; "Kaede Abe was unfaithful to Ayaka Yamaguchi, with Daichi Sato." is flat. W: only
  "Mito had sounded the call four times in the month before. 3 answered at Tolbana." C: the second block of five lines
  under `The people it was about:` (two thefts, a divorce, a scarred hand, an affair; none is a person's story), and the
  mirrored pair `Kaede Abe was unfaithful to Ayaka Yamaguchi, with Daichi Sato.` / `Ayaka Yamaguchi was unfaithful to Kaede
  Abe, with Daichi Sato.` (same affair, two lines, three lines apart), plus the two chips after every boss line.
  E: Mito dying on the line that says Mito "brought down" the lord; the 14 dead; the widower who lost Hina Sato (it is a
  chapter, not here). Better than reader 2's page: the Sasha line is a real juxtaposition ("accused Sota Suzuki ... and lost
  Sota Suzuki the next day ... Sasha married Hayato Hayashi on day 51."). Verdict: **skim**.
- **Overview.** H: "200 players began ... Floor 1 fell with Illfang the Kobold Lord on day 21 and floor 2 fell with
  Asterius The Taurus King on day 50; 14 died on the way, and 186 were alive at the end. Floor 3 still stood, with Nerius
  The Evil Treant behind its door." N: both bosses, both days, floor 3's boss. F: none. W: none. C: nothing. E: one
  person. Accurate and short. Verdict: **skim**.
- **Records.** H: 3 headings, 3 lines: `Nobody died for 15 days. Then Emiko Ito did, on day 16, in Illfang's Chamber.` /
  `13 others followed; each has a row on the Monument.` / `Nanami Sasaki charted a new corner of the floating castle:
  Hidden Hollow.` N: Emiko Ito, Hidden Hollow. F: the contrast, both halves recorded. W: n/a. C: the two chips on the
  Emiko line. E: records (the 44-hunt pair, 18,240 col from one kill, the shortest marriage): the title promises
  superlatives, the page has three lines. Verdict: **skim**.
- **Monument.** H: 14 rows, grouped by place ("Illfang's Chamber took three of them, the first on day 16 and the last on
  day 21."), each with killer, minute, spouse and mourner count; small crowds name their mourners ("Daiki Yoshida, Sakura
  Takahashi and Ren Kobayashi mourned them"). N: killer, place, spouse. F: the counts (87 for Shun Takahashi, 4 for Kenta
  Ito). W: n/a. C: the tail `died day 16` on each row after `Day 16 |`. E: who the dead were. Verdict: **keep reading**.
- **Gazette (days 54 to 60 only).** H: ordinary talk of seven days. N: Hoops and Hinges, Sleepy Pear Preserve. F: day 59
  `Daiki Matsumoto and Akari Yamazaki married, after a date together.` then day 60 `Daiki Matsumoto was unfaithful to
  Akari Yamazaki, with Kuradeel.` is the best pair on the page and nothing joins them. W: none. C: `made a pact for West
  Wind of the River Bend with Asuna` (a pact of what?), `Lisbeth left The Redstone Smithy and Diavel and Lind stayed on.`,
  `turned down their friend ... offer of a date` (5). E: that a gazette of a 60-day run shows its last week. Verdict: **skim**.
- **Notable events.** H: first-of-a-kind entries: a water found, a poor batch, a strongbox, a drunk promise, the dearest
  fact. N: The Amber Pool, Moonroot Black Pool, Hollow Amber, Hoops and Hinges. F: `Asuna stood over their friend Mito,
  and for a while said nothing.` (backed). W: none. C: `Hoops and Hinges lost` twice in one section; the days run out of
  order inside groups (`Day 1`, `Day 51`, `Day 18`); `Dynamm, drunk, gave Issin their word on a lesson in making Sardines
  on Toast, for 0 col` as a notable event (two of them). E: the shape of the run. Verdict: **skim**.

### 1.2 Deaths (5; sheet, and chapter where one exists)

- **Hina Sato (sheet `d40`, chapter "Daiki Yoshida's charge against Hina Sato, and the loss that followed").** H: widowed
  14 days after the wedding, six days after Daiki accused Hina of an affair with Sakura Takahashi; Sakura inherited the bunk and
  mourned Hina. N: Windwasp, South Pasture, The Trough Loft. F: backed: `Daiki Yoshida, Sakura Takahashi and Ren Kobayashi
  mourned Hina Sato.` and the sheet's epitaph `Married Daiki Yoshida in Town of Beginnings on day 7, after a date. Daiki
  Yoshida had already named them heir, on day 1. They broke the vow with Sakura Takahashi on day 13.` W: none for why she
  was alone in South Pasture, except the sheet's `chose to look for where tempering materials are found because the money
  kept them at the work and they liked working alone.` C: the death is told three times inside the chapter (`lost Hina Sato
  six days later at South Pasture` / `Day 21: Hina Sato was killed by a Windwasp in South Pasture.` / `lost Hina Sato 14 days
  after they married, and was widowed.`) and 16 times on 6 surfaces. E: the callback said aloud (the lover got the bed;
  the widower did not remarry: `Daiki Yoshida had not married again by day 60.` is the page's best sentence). Verdict:
  **keep reading**.
- **Mio Takahashi (sheet `d188`).** H: married Keiko Shimizu on day 48, broke the vow with Jiro Kobayashi on day 51, died alone
  exploring on day 52. N: the epitaph is the story: `Married Keiko Shimizu in Town of Beginnings on day 48, after a date.
  They had already named Keiko Shimizu their heir, on day 12. They broke the vow with Jiro Kobayashi on day 51.` F: none.
  W: `chose to explore the frontier because they were curious, they liked company and taking up searching would cost them
  little.` C: seven score rows (`day 52, 06:30 | explore | explore the frontier | explore ground they already hunted 2932 | −180`
  three times). E: that the widow was left the bed after the vow was broken. Verdict: **skim**.
- **Coper (sheet `d4`, fight `e12766`).** H: smith gathering materials, killed by a Dark Elf Skirmisher at Elf Frontier on day 59.
  N: the epitaph `Paused in Dessel at “A hat on a fence post”. A lost hat has been placed on a fence post at exactly head height.
  Every passer-by greets it before noticing.` is a small wonder as an obituary; it is delight, but it is also not about the
  death. F: none. W: `because the money kept them at the work, they liked working alone and they were skilled at smithing`.
  C: `They are not recorded running out of anything in the half day before.` (as a line in 9 of 14 sheets). E: how a man
  who dealt 201 and took 31 died (see 1.6). Verdict: **skim**.
- **Yuki Tanaka (sheet `d164`).** H: killed by a dart trap at Horned Gallery on day 35, 56 mourners. N: dart trap, Horned
  Gallery. F: the crowd. W: `chose to look for new ground to train on because they were bold and they were ambitious,
  though they did not long for the world outside.` C: the 3-row ledger and the 4-row score table, `Beliefs acted on: how dangerous West Field
  is: believed level 1 · true` (West Field is not where they died). E: anything about the person: 56 mourners and none
  described. Verdict: **stop**.
- **Mei Ikeda (sheet `d191`).** H: killed by a Greyback Wolf at Rootway on day 53, alone. N: Greyback Wolf, Rootway. F: none.
  W: `chose to hunt and sell the loot because they liked company, they wanted the gain and they felt at home here.` C:
  `The 1 course they weighed, as they were scored` (a table of one row), `Told so far: day 60, at the end of the run.`
  E: that Ren Hayashi, who "mourned three people, Mei Ikeda the closest" (Ren's life), had had a proposal refused by Mei Ikeda
  on day 39 (Mei's life). The two lives hold the story and neither is linked. Verdict: **stop**.

### 1.3 Chapters (6)

- **Sasha's charge against Sota Suzuki, and the loss that followed.** H: Sasha accused Sota of an affair with Ren Sasaki on
  day 17, Sota died the next day in Illfang's Chamber, and Sasha married Hayato Hayashi on day 51. N: all four people, the chamber,
  day numbers. F: the juxtaposition itself, plus `Day 17: "It is not true," Sota Suzuki told Sasha, of Ren Sasaki.` W: the
  line labelled `Why Sasha and Sota Suzuki had been married since day 12.` is a fact, not a why. C: that "Why" line. E: that
  Sota went into the boss room the day after being accused (Sota's own death chapter never says so); how Sasha felt. Verdict:
  **keep reading**.
- **Daiki Yoshida's charge against Hina Sato, and the loss that followed.** As above for the chapter. N: Windwasp, The Trough
  Loft. F: widowed. W: `Why Daiki Yoshida and Hina Sato had been married since day 7.` (again a fact). C: the third retelling
  of the death. E: nothing else. Verdict: **keep reading**.
- **Kaede Yamamoto's march on Nephila Regina.** H: Kaede called eight times, one answered (Kaede), went in alone, took Regina
  Fang Blade, came out with a ruined knee, stress 31 of 100. N: blade, cave, injury. F: `Cost Kaede Yamamoto's stress rose to
  31 of 100 at Queen Spider Cave, from the fight itself.` (a number, not a feeling). W: `had sounded the call eight times in
  the month before. 1 answered at Dessel.` (good; but "1 answered" is Kaede herself). C: `nobody among them knew how
  Nephila Regina fights in phase 2` for a solo; and the order: `Kaede Yamamoto took Regina Fang Blade.` comes before
  `Kaede Yamamoto brought down Nephila Regina at Queen Spider Cave alone.` E: how a person who called eight times and was
  answered by no one felt. Verdict: **skim**.
- **Mito's march on Illfang the Kobold Lord.** H: Mito called the tenth march; three went in; Asuna struck the last blow; Mito
  died; Shigeru Hayashi ran and was first on floor 2. N: Coat of Midnight, phase 3. F: `Shigeru Hayashi ran before the end.`
  W: the long "Why" is Mito's trait list. C: the title line `Mito brought down Illfang the Kobold Lord at Illfang's
  Chamber on day 21.` contradicted two lines below by `Mito, who had led the march, did not live to see it.`; `Mito's
  stress rose to 18 of 100 ... from the fight itself.` for a dead man; `Asuna took Coat of Midnight.` before `Asuna struck the
  last blow`. E: that the leader died on the page's first event. Verdict: **skim**.
- **Kaede Yamamoto and the goods taken from Griselda.** H: Kaede took 20 col on day 1 and two people saw. N: Griselda, 20
  col. F: none. W: `Why Kaede Yamamoto is light-fingered and lifts things when the hand can go unseen, for the having of
  them.` (true to the record, still flat). C: the chapter. E: any consequence; the same person later brought down a boss
  alone, and the page does not know it is the same person. Verdict: **stop**.
- **The death of Sota Suzuki.** H: Sota led a march of three that turned back; Diavel and Lind ran; 76 mourned, 72 kept wakes.
  N: Sasha, Illfang. F: `Sota Suzuki put heart back into Diavel at Illfang's Chamber.` (hidden under "ten other things").
  W: `chose to go on with the raid they had joined because they were bold, they were ambitious and they longed for the world
  outside.` (the same trait line on 4 of 6 chapters). C: `Diavel turned down their friend Lind's offer of a place in the raid
  on Illfang the Kobold Lord.` (Lind is in the raid), `Daichi Yamaguchi joined Hearthward of the North Wall.` E: the accusation
  of the day before. Verdict: **skim**.

### 1.4 Ten lives (from `worldlab sample`; five from the bottom half by length, five from the top half; chosen with a seeded draw)

- **Akari Ito (198, bottom half).** H: let down by a friend on day 26; broke their word twice. N: Noriko Sasaki, Kaede Nakamura.
  F: `Broke twice under betrayal; it left its marks: picky and short tempered.` (no event named). W: none. C: nothing; it
  is five lines. E: what the word was. Verdict: **stop**.
- **Hayato Hayashi (137, bottom).** H: married Sasha on day 51, mourned Shun Takahashi. N: Sasha. F: `Their nerve eased there, with
  someone to confide in.` W: none. C: the out-of-order dates (`Day 51`, `Day 22`, `Day 41`). E: that the marriage came 33 days after Sasha's widowing. Verdict: **skim**.
- **Mei Ikeda (191, bottom, died).** H: refused Ren Hayashi, lost nerve three times, killed at Rootway. N: Greyback Wolf. F:
  none. W: none. C: `Day 53 · Lost a fight they had the upper hand in, in Rootway.` right after the line that says they
  were killed (the death told twice). E: the person. Verdict: **skim**.
- **Yuto Kimura (189, bottom).** H: mourned Sota Suzuki, lost nerve five times, let down by Shigeru Abe six times. N: no thing.
  F: marks only. W: none. C: all of it. E: what Shigeru Abe did six times (the tie says: broke their word over a meeting at East
  Hills). Verdict: **stop**.
- **Saburo Kato (127, bottom).** H: refused Dynamm, broke their word twice to Daichi Sato, mourned two. N: people only. F: `Around then
  their nerve eased, with singing.` (the one lovely clause). W: none. C: the unlabelled promises. E: what the singing was.
  Verdict: **stop**.
- **Koharu Mori (116, top, died day 54).** H: broke their word to three, missed the Illfang kill, killed by a Glassweb Spider.
  N: Spider Glade. F: none. W: none. C: `Lost two fights they had the upper hand in.` E: the person; the death sheet has her
  scouting, having missed the raid. Verdict: **skim**.
- **Daichi Yamada (95, top, died day 27).** H: lost most of what they had and then their home on day 22, killed by a Storm
  Hornet on day 27. N: Hornet Cave. F: `Lost most of what they had, and then their home.` (a real turn, and nowhere does the page say what
  was lost). W: none. C: `Lost a fight they had the upper hand in, in Hornet Cave.`
  after the death line. E: what was lost. Verdict: **skim**.
- **Mio Yamaguchi (94, top).** H: lost nerve 16 times, took to caffeine after Daichi Yamada died, `Shared intimacy with Yuna
  Yamamoto and Takumi Takahashi, bound by a marriage vow.` N: Yuna Yamamoto. F: the caffeine line is the best detail in
  the sample. W: none. C: the vow clause (who is bound to whom?). E: nothing. Verdict: **skim**.
- **Akari Yamazaki (47, top).** H: married Daiki Matsumoto on day 59, Daiki broke the vow with Kuradeel the next day, they were
  still married at the end. N: both. F: `Around then their nerve eased, with inspiration.` W: none. C: the nerve clauses.
  E: what they did about it. Verdict: **keep reading**.
- **Ren Hayashi (52, top).** H: turned down Rin Inoue's proposals, mourned Mei Ikeda, shared intimacy with two, found "A bridge
  of joined fingers" on day 50. N: the wonder, quoted with its two sentences. F: the wonder; the mourning. W: none. C:
  `Turned down proposals from Rin Inoue, every one of whom had broken their word to them first` ("every one of whom": one
  man). E: nothing. Verdict: **keep reading**.

### 1.5 Five outings and companies (plus the raid list)

- **Taro Abe's 14th march on Asterius (outing `x11627`).** H: 9 h 45 min, four went, four came back, 36,000 col, 2,168 XP. N:
  Asterius, Taurus Throne. F: none. W: `It went with no word of what the boss does.` C: the five-line route key printed on every outing.
  E: the 13 marches that never set out before it. Verdict: **skim**.
- **Lisbeth's ninth march (outing `x10955`).** H: five mustered, three walked away at Taran, it "set out from Taran and came
  home, having got as far as Hornet Cave"; `Went 5 people / Came back 5 of 5` against `Sho Nakamura abandoned the raid at
  Taran.` x3. N: Taran. F: none. W: `after 10 calls that mustered nobody` (raid sheet). C: the whole outing; E: a true account.
  Verdict: **stop** (it contradicts itself).
- **Sota Suzuki's march (outing `x4389`).** H: 17 h 9 min, three went, two came back, one run from, one died. N: Sota Suzuki. F:
  none. W: none. C: `It went with no word of what the boss does.` E: Sasha. Verdict: **skim**.
- **Ren Yamada and Noriko Watanabe (company `c870571`).** H: hunted 44 times, won 41, steadied each other 16 and 28 times, named
  each other heir. N: Frenzy Boar, West Field. F: the heirs. W: none. C: the sheet repeats the list line and adds only a
  `Where` row. E: that they are the only pair that lasted to day 60 and what they became. Verdict: **skim**.
- **Haruto Shimizu and Hina Yamaguchi (company `c1272249`).** H: 11 hunts, 10 won, Hina Yamaguchi left on day 50. N: Horned Gallery. F: none.
  W: none. C: `its sheet`. E: why Hina Yamaguchi left. Verdict: **stop**.
- **Raid companies.** `Ten marches were mustered on Illfang the Kobold Lord, from day 4 to day 21; seven never set out. The
  tenth march, Mito's, took it.` H/N: counts and a name. F: the count is the feeling. W: implicit. C: nothing. E: who called
  the failed ones. Verdict: **keep reading**.

### 1.6 Five battle logs (prose only)

- **Boss: Diavel, Kibaou, Taro Abe, Ren Kato against the Taurus King (`e11009`).** H: a one-sided kill; four blows narrated and
  a 20-blow summary. N: `Kibaou's Slant finished the Taurus King for a precise 94 slash damage, with nothing left to stop the blow.`
  Figures inline on all four blows. F: `That was the blow that ended the Taurus King, and it was Kibaou's. Everyone in the room knew
  what the last blow was worth.` and `Diavel had gone into the fight beside Kibaou, whom Diavel counted a friend.` W: n/a.
  C: `kept at the Taurus King for 20 blows without being touched, and two of the blows drew blood` (touched, but two drew
  blood). E: the 94: the same blow's engine line says `damage force 119 → 119 delivered`. Verdict: **keep reading**.
- **Hill wolf: Harry One, Dynamm, Kunimittz (`e5234`).** H: three narrated blows (22, 21, 15 slash/pierce) of a wolf that
  "took" 100. N: the blows. F: `Dynamm cut down the hill wolf for a precise 15 slash damage; it saw the cut coming and could
  do nothing.` W: n/a. C: `That was the first blood of the fight, the hill wolf's, on the point of Kunimittz's Recruit's
  Practice Spear.` (whose blood?). E: the other 42 points. Verdict: **skim**.
- **Daichi Yamada against three storm hornets (`e6857`).** H: Daichi killed one hornet, the other two killed Daichi. N: Storm Hornet. F: none.
  W: n/a. C: all five narrated blows open `Daichi Yamada's low cut at the leg` and three of them land on the head
  (`caught the first storm hornet across the head`, `came in high and laid the first storm hornet's scalp open`), with
  `16 pierce damage` twice. E: the stings: the log shows `sting (29/29)` and never narrates the blow that killed him; the
  line is `Two storm hornets cut at Daichi Yamada through 18 blows, two drawing blood, and nothing came back.` Verdict:
  **stop**.
- **Thornback wasp: Lind, Emiko Watanabe, Aoi Sasaki (`e3053`).** H: they win. N: the second eye. F: `Emiko Watanabe pointed out the
  thornback wasp: that one, all of you.` / `"I know these," Emiko Watanabe called, and said what to watch for.` W: n/a.
  C: `Lind carried a Recruit's Practice Sabre that Kuradeel had made what it was.`; `timed like all the others`;
  `Emiko Watanabe had turned the fight` in a fight headed "A one-sided fight". E: a damage figure on `crushed the thornback
  wasp's second eye, a precise blow`. Verdict: **skim**.
- **Coper against the dark elf skirmisher (`e12766`).** H: Coper dealt 201 (riposte 9/9) and took 31; the sheet says Coper died.
  N: left arm. F: `Coper had left the dark elf skirmisher short a limb and with a reason. The reason turned out to be enough.`
  W: n/a. C: `A grind:` over a death. E: how a man who took 31 died (the log shows `faint bleeding ... x11`; the prose says only
  `Coper died.`). Verdict: **skim**.

Battle-log judgement. Inline damage is there and good (104 headline sentences across 21 sheets carry one: `for a precise 51
slash damage`). The prose is not cookie-cutter by sentence stem alone, but the *tails* are: of the 104 damage sentences,
69 say `for a precise`, 19 say `a deep cut`, 5 `a deep cut that left it reeling with pain and off balance`, 5 `left it on the
ground`; one actor's stem opens every blow of a fight (`Daichi Yamada's low cut at the leg`, 5 of 5). It is not verbose in
prose (4 to 8 narrated blows per fight) but it is *incomplete*: the sentences tell the winner's blows and summarise the loser's
in a count, so a death is stated and not shown (Coper, Daichi Yamada, Mei Ikeda); and the narrated total does not cover the
damage taken (58 of 100 for the hill wolf). The sheets' bulk is arithmetic behind closed summaries.

### 1.7 Ten ties (player-sheet "Closest to")

- **Jiro Inoue to Emiko Ito.** `mourned | friend · outlived: they died day 16 / They ran and left Emiko Ito on the ground, day
  16.` Concrete, shame, backed. Verdict: **keep reading**.
- **Lind to Sota Suzuki.** `mourned | outlived: they died day 18 / They ran and left Sota Suzuki on the ground, day 18.` Same template,
  same strength; the third copy of one sentence across Diavel, Lind, Jiro. Verdict: **keep reading**.
- **Godfree to Mito.** `They mourned Mito, day 21.` Flat. Verdict: **skim**.
- **Ren Hayashi to Shun Takahashi.** `mourned | friend ... On day 7, Shun Takahashi broke their word to them over a place in a
  party, and broke it again three times.` The "mourned" is the label and the sentence is betrayal; "a place in a party" is a
  vague referent. Verdict: **skim**.
- **Klein to Sakura Yoshida.** `They broke their word to Sakura Yoshida twice, against once kept; the first break, on day 46, was
  over a lesson in making Sardines on Toast, at Town of Beginnings.` Bookkeeping. Verdict: **stop**.
- **Dynamm to Issin.** `spouse / Married on day 34.` True; nothing else. Verdict: **skim**.
- **Jiro Mori to Nishida.** `spouse / Married on day 15.` The company sheet holds the story (11 hunts, 11 won, `They kept a date`)
  and the tie omits it. Verdict: **skim**.
- **Mio Yamaguchi to Yuna Yamamoto.** `They shared a private hour with Yuna Yamamoto, day 38.` The life says "bound by a marriage
  vow". Which is it? Verdict: **stop**.
- **Yuto Kimura to Shigeru Abe.** `friend / On day 22, they broke their word to Shigeru Abe over a meeting at East Hills, and broke it
  again three times.  [A household at The Commons Gallery House]  [Hard battle · Windwasp ×2 · Victory]` Two chips with no
  sentence about them. Verdict: **stop**.
- **Akari Ito to Noriko Sasaki.** `On day 58, they broke their word to Noriko Sasaki over a lesson in making Sardines on Toast, at
  Town of Beginnings, and broke it again once.` Verdict: **stop**.

### 1.8 Verdict counts (48 items)

| Verdict | Count |
|---|---|
| keep reading | 10 |
| skim | 25 |
| stop | 13 |

By group (keep/skim/stop): surfaces 1/5/0, deaths 1/2/2, chapters 2/3/1, lives 2/5/3, outings and companies 1/3/2, battles
1/3/1, ties 2/4/4.

### 1.9 The retell test (section 7.3): ten random lives, three sentences each, from the page alone

Concrete means the retelling names a thing or an event, not only people and a mood. Target 8 of 10.

1. Akari Ito, a 23-year-old student, was let down by a friend, Noriko Sasaki, on day 26. Later they broke their word to Kaede Nakamura
   and Noriko Sasaki and broke twice under betrayal. That is all the page holds. **Not concrete** (no thing).
2. Hayato Hayashi, a 45-year-old gamer, was let down by Keita on day 22, mourned Shun Takahashi, and on day 51 married Sasha, which
   steadied him. **Concrete.**
3. Mei Ikeda, a teacher, refused Ren Hayashi's proposal on day 39, lost their nerve three times after betrayal, and was killed by a
   Greyback Wolf in Rootway on day 53. **Concrete.**
4. Yuto Kimura mourned Sota Suzuki, lost their nerve five times, and was let down by Shigeru Abe, who broke faith with them six times.
   **Not concrete** (what faith?).
5. Saburo Kato refused Dynamm, who had broken their word, broke their own word to Daichi Sato twice, and mourned Yuki Tanaka and Koharu Mori.
   **Not concrete.**
6. Koharu Mori, a 62-year-old cook turned frontliner, broke their word to three people, missed the clear of Illfang, and was killed by a
   Glassweb Spider in Spider Glade on day 54. **Concrete.**
7. Daichi Yamada lost most of what they had and then their home on day 22 and was killed by a Storm Hornet in Hornet Cave on day 27.
   **Concrete** (the turn is named, the loss is not).
8. Mio Yamaguchi lost their nerve 16 times, took to caffeine after Daichi Yamada died, and is bound by a marriage vow to someone.
   **Concrete** (the caffeine).
9. Akari Yamazaki married Daiki Matsumoto in Urbus on day 59; Daiki broke the vow with Kuradeel on day 60; they were still married at
   the end. **Concrete.**
10. Ren Hayashi turned down Rin Inoue, mourned Mei Ikeda, shared intimacy with Yui Matsumoto and Rin Inoue and found "A bridge of joined
    fingers" on day 50. **Concrete.**

**Score: 7 of 10 concrete** (reader 2: 7 of 10). Unmet by one. The three empty lives are all in the bottom half; each is a
mood count plus the names of people who broke their word, with no thing. The quiet lives fall to a single line (`Ren Yamazaki:
Day 18 · Mourned Sota Suzuki.`; `Kenta Yamazaki: Day 29 · Came to depend on caffeine in the weeks after Kenta Ito died.`), which
is the campaign's design (a quiet life is two sentences) and is honest, but 26 of the 54 sampled lives have under 500 characters
and read as a list of other people's events.

### 1.10 The gate table (`worldlab prose runs/ref20/r3`), copied unchanged

```
summary
lives with a told story                                                                                                                           PASS     world 200 of 200  (target all)
dated life lines, as the lives are built, that say a quantity in a word where a figure belongs (several, many, dozens, hundreds, thousands)       PASS     world 0.0% (1/1004)  (target under 25.0%)
dated life lines that carry any count, a figure or an exact word such as twice                                                                    WATCH    world 43.5% (437/1004)  (target watch)
lives sharing their commonest line                                                                                                                PASS     world 2.0% ("the water was their trade: # fish landed and the best of them §")  (target under 20.0%)
ended outings told without a verdict                                                                                                              PASS     world 0  (target 0)
outings told twice in one life                                                                                                                    PASS     world 0  (target 0)
tie rows cut off with 'and N more'                                                                                                                PASS     world 0.0% (0/598)  (target 0)
modal tie sentence skeleton, share of told tie rows                                                                                               PASS     world 11.8% (71/598)  (target under 15.0%)
crowded words shown as if they told people apart (fame)                                                                                           PASS     world 0  (target 0)
known grammar defects in told sentences                                                                                                           FAIL     world 1  (target 0)  [fixed by P0.2]
known grammar defects in chronicle sentences                                                                                                      FAIL     world 669  (target 0)  [fixed by P0.2]
distinct sentence shapes per 100 life lines that tell no event with something at stake                                                            PASS     world 90  (target at least 66)
told sentences with no evidence                                                                                                                   FAIL     world 15  (target 0)  [fixed by P0.7]
storylets matching in over a tenth of lives                                                                                                       PASS     world 0  (target 0)
chronicle kinds a storylet reads                                                                                                                  PASS     world 119 of 343  (target at least 100)
largest share of told outings with one verdict                                                                                                    PASS     world 30.2% good-day (29/96)  (target at most 60.0%)
largest share of told outings with one beat                                                                                                       PASS     world 35.4% Cost (34/96)  (target at most 40.0%)
events in the top 3% by notability with stakes of 500 or more, told to each person they name                                                      FAIL     world 17.2% (1960/11394)  (target at least 95.0%)  [fixed by P0.6, P3]
weddings told in the life or a tie of either spouse                                                                                               PASS     world 33 of 33  (target all)
told lives with no line resting on an event that put something at stake and more than two sentences (padded)                                      PASS     world 0 of 200  (target 0 padded)
mean characters of a life story: its lines, outings, nerve and close, without who they were on arrival                                            PASS     world 484 (of 200 told lives)  (target at most 600)
mean share of a life's lines (of lives with three or more) that rest on a kind of event no other line of that life rests on                       WATCH    world 95%  (target watch)
felt clauses read from an event of their person's own that the line rests on                                                                      PASS     world 398 of 398  (target every one)
highlights told with a felt clause                                                                                                                WATCH    world 52.9% (398/751)  (target at least 40% (watch))
told outing, tie and company sentences that name a creature, item, boss or person beyond who and where                                            FAIL     outings 48.9% (47/96) · ties 8.6% (52/598) · companies 22.2% (6/27)  (target at least 80.0%)  [fixed by P0.5, P0.6, P3]
motive lines built from ambient reasons (a plan the event only inherited)                                                                         PASS     0 of 722  (target 0)
events recorded with the considerations of a plan though their kind is no decision                                                                FAIL     19 of 4617205  (target 0)  [fixed by P4]
digests over four sentences, 75 words, 28 words a sentence                                                                                        PASS     0 of 722  (target 0)
events a row could open a why on whose digest has nothing to say, so that the row has no link                                                     WATCH    63 of 722  (target watch)
chosen or answered events in a list whose record names no reason, so that the row has no link                                                     WATCH    12 of 149  (target watch)
chosen or answered events the page links a why on whose digest names a reason                                                                     PASS     137 of 137  (target every one)
vague referents in told sentences                                                                                                                 FAIL     floor-1 4 · floor-2 11 · floor-3 4 · world 6 · library 344  (target 0)  [fixed by P0.7]
machine tokens (ids, calls, stray marks, signed numbers)                                                                                          FAIL     floor-1 6 · floor-2 3 · floor-3 6 · world 6 · library 4064  (target 0)  [fixed by P0.7, P0.8, P0.9]
bad plurals and ungrouped numbers                                                                                                                 FAIL     floor-1 3 · floor-2 1 · floor-3 1 · world 1 · library 731  (target 0)  [fixed by P0.2, P0.9]
developer notes shown to a reader                                                                                                                 PASS     0 (every tab)  (target 0)
grammar defects in rendered sentences                                                                                                             FAIL     floor-1 1 · floor-2 3 · floor-3 0 · world 3 · library 625  (target 0)  [fixed by P0.2]
dated life lines that say a quantity in a word (several, many, dozens, hundreds, thousands, once, twice, again and again) or count with a figure  FAIL     47.3% (424/896) (words 120, figures only 304) (every tab)  (target at most 25.0%)  [fixed by P3]
mean characters of a life story                                                                                                                   PASS     483 chars over 200 lives (every tab)  (target at most 600)
chapter lines on a day an earlier line of the chapter already told                                                                                PASS     floor-1 0.0% (0/5) · floor-2 0.0% (0/20) · floor-3 0.0% (0/5) · world 0.0% (0/8)  (target at most 10.0%)
sections of the page that tell the same death (the most told, outside the Monument and the sheets)                                                FAIL     floor-1 2 (Mito) · floor-2 3 (Hina Sato) · floor-3 2 (Mio Takahashi) · world 2 (Mito)  (target at most 2)  [fixed by P2]
lines that tell the same death (the most told, outside the Monument and the sheets)                                                               WATCH    floor-1 3 (Mito) · floor-2 5 (Hayato Yamamoto) · floor-3 3 (Mio Takahashi) · world 5 (Hina Sato)  (target watch)
lines in one surface that say one thing twice from either side (same shape, same names)                                                           WATCH    floor-1 0 · floor-2 15 · floor-3 3 · world 2  (target 0)
adjacent lines in one surface of one shape with the names and figures taken out                                                                   WATCH    floor-1 2 · floor-2 10 · floor-3 3 · world 2  (target watch)
front-page by-lines that repeat a headline word for word                                                                                          WATCH    floor-1 0 of 3 · floor-2 0 of 5 · floor-3 0 of 5 · world 0 of 4  (target 0)
adjacent life lines of one shape                                                                                                                  WATCH    library 0 of 896  (target watch)
gazette sentences of a shape an earlier sentence of the same gazette already had                                                                  WATCH    floor-1 8 of 29 · floor-2 7 of 39 · floor-3 9 of 39 · world 8 of 40  (target watch)
chips that repeat a target an earlier chip of the same section already showed                                                                     PASS     floor-1 0 of 48 · floor-2 0 of 55 · floor-3 0 of 41 · world 0 of 77 · library 0 of 428  (target 0)
chips whose label is already words of the line they follow                                                                                        PASS     floor-1 0 of 48 · floor-2 0 of 55 · floor-3 0 of 41 · world 0 of 77 · library 0 of 428  (target 0)
the most paragraphs of one section that carry one chip                                                                                            WATCH    0 of 0 (every tab)  (target watch)
links to a target already linked in the same paragraph, row or card                                                                               PASS     floor-1 0.0% (0/662) · floor-2 0.0% (0/776) · floor-3 0.0% (0/582) · world 0.0% (0/912) · library 0.0% (9/131371)  (target at most 5.0%)
rows of facts, before the first heading, whose words are the sheet's opening line's                                                               PASS     library 0 of 4122  (target 0)
tooltips that read 'Reasons' or are the label they hang from                                                                                      PASS     library 0 of 11124  (target 0)
entries with nothing to say on hover, whose mentions show no tooltip                                                                              WATCH    library 0 of 11124  (target watch)
sheets whose whole body is their tooltip (they are stored as the tooltip alone)                                                                   PASS     library 0 of 11124  (target 0)
entries stored as a tooltip alone, which a click on a mention pins                                                                                WATCH    library 732 of 11124  (target watch)
entries whose explanation is kept in the sheet they belong under: their tooltip stays, a click opens that sheet at the term                       WATCH    library 2057 of 11124  (target watch)
entries that are a sheet of their own (neither a tooltip alone nor folded into another)                                                           WATCH    library 8335 of 11124  (target watch)
tooltips with a link in them whose own tooltip has links, and tooltips that lead back to themselves                                               PASS     library 0 nested, 0 in a cycle (of 84 with links)  (target 0)
extra copies stored of a sheet key (one body for each key)                                                                                        PASS     library 0 of 11124  (target 0)
sheets whose tabs would have told them differently, stored once with their as-of note                                                             WATCH    library 2554 of 11124  (target watch)
a chapter's title against the person its lead event is about                                                                                      PASS     0 of 3 (every tab)  (target 0 wrong)
a stage line's clock word against the minute of its event                                                                                         PASS     0 of 0 (every tab)  (target 0 wrong)
a comeback that 'found their nerve again' only with nerve mended on record                                                                        PASS     0 of 0 (every tab)  (target 0 wrong)
'company' only for two or more (never 'nobody stood beside them')                                                                                 FAIL     floor-1 0 of 0 · floor-2 0 of 0 · floor-3 0 of 0 · world 0 of 0 · chronicle 2 of 4  (target 0 wrong)  [fixed by P0.8]
what a life, the Monument, a chapter or a death sheet says killed someone against the cause the death cites                                       PASS     0 of 18  (target 0 wrong)
'It happened N times' against the events of the thread that say it                                                                                PASS     0 of 0 (every tab)  (target 0 wrong)
a level 'reached' and a death in one line                                                                                                         PASS     0 of 0  (target 0)
'stood beside' a boss-clear leader: only those alive when the boss fell                                                                           PASS     floor-1 0 of 0 · floor-2 0 of 0 · floor-3 0 of 0 · world 0 of 0 · chronicle 0 of 5  (target 0 wrong)
'stood over' someone only where and when they died                                                                                                PASS     floor-1 0 of 0 · floor-2 0 of 0 · floor-3 0 of 0 · world 0 of 1 · chronicle 0 of 5  (target 0 wrong)
one story under different titles in different tabs                                                                                                PASS     0 of 3  (target 0)
chapter titles that repeat inside one tab                                                                                                         PASS     0 of 32  (target 0)
deaths whose mourners are counted differently by the Monument, the death sheet or another tab                                                     PASS     0 of 14  (target 0)
the longest roster of names one place lists before 'mourned'                                                                                      PASS     3  (target at most 4 names then 'N others')
Rust sentence frames that read wrongly at 0, 1, 2 or many                                                                                         FAIL     1 of 3  (target 0)  [fixed by P0.2]

43 pass · 14 fail · 17 watch
time: structure 30.3s · motive 21.8s · render 59.7s · language 0.6s · redundancy 0.0s · truth 60.8s · frames 0.1s · total 173.7s
```

Gates I cannot support from the pages (marked PASS or WATCH in the table, unmet in the pages):

- `chips whose label is already words of the line they follow` PASS 0 of 48: every boss line on the front page carries
  `[Raid battle · Illfang the Kobold Lord · Victory]  [Raid on Illfang the Kobold Lord · boss fell]` after a sentence that names
  Illfang the Kobold Lord and says it fell; the Ending is eight chips and no prose. Unmet (A6).
- `tooltips`/`dropdowns`: there is no gate and the pages have 6,793 closed `<details>`. The owner's ban is unmet.
- `history.html` size and sheet count (watch, in the campaign's table): 16.96 MB and 11,128 against at most 8.5 MB and 2,500. Unmet.
- The retell test: 7 of 10 against 8. Unmet. The owner's read: my verdict is skim, not keep reading; I would not say yes.
- `mean characters of a life story` PASS 484 (target at most 600) is true and is the cause of the 3-of-10 empty lives: the length gate
  was met by cutting, and the content gates around it (`told outing, tie and company sentences that name a creature, item, boss or
  person beyond who and where`: outings 48.9%, ties 8.6%, FAIL) show the cut did not add a thing. The gate pair passes length and
  fails substance, as expected.
- `events in the top 3% by notability with stakes of 500 or more, told to each person they name` FAIL 17.2% (1,960/11,394): supported
  by the pages (Sasha's accusation is told, the 6,389 untold `affair-discovered` events are not).
- `sections of the page that tell the same death` FAIL (Mito 2, Hina Sato 3): supported; I count Hina Sato 16 lines in 6 places.
- `known grammar defects in chronicle sentences` FAIL 669 and `vague referents` FAIL: supported.
- Truth gates (`a chapter's title against the person its lead event is about`, `what a life ... says killed someone`, `deaths whose
  mourners are counted differently`) PASS and are supported by what I read (12 / 12 mourner counts agree; Shun Takahashi's cause is
  now right). But **no gate checks who a boss-fall headline credits**, and it is wrong on the page's first line (defect 1).

## 2. The 25 worst remaining defects, ranked

Quote, where, count (r3 dump line counts, world / floors / library), what is wrong, fix, owner.

1. **The first line of the page credits a dead man with the kill.** `Mito brought down Illfang the Kobold Lord at Illfang's
   Chamber on day 21. Mito had sounded the call four times in the month before.` (front page, masthead, chapter heading: world 3,
   floors 3). The same chapter says `Asuna struck the last blow on Illfang the Kobold Lord at Illfang's Chamber. Mito, who had led
   the march, did not live to see it. Shigeru Hayashi ran before the end.` and the outing log has the right sentence (`Asuna struck the
   last blow and brought down Illfang the Kobold Lord at Illfang's Chamber, in the company Mito led. Mito fell in the room; ...`).
   Same in r5 (`Haruto Inoue brought down Illfang the Kobold Lord ...` where Asuna struck the last blow and Haruto ran). Reader 2 recorded
   this fixed; it has regressed. Fix: the lead names who struck, as Asterius's line already does. Owner: telling-pack sentence selection.
2. **The owner's dropdown ban is broken 6,793 times.** 7,771 `<details>`, 978 open (above, section 0). Chapter tails (`eight other things
   recorded in that scene`), 200 player sheets with nine of ten sections closed, 2,087 blow rows with a closed calculation, 1,810 closed
   "What it rests on" lists. Fix: render or drop; do not fold. Owner: sheet layout.
3. **The page weighs 16.96 MB and 11,128 sheets.** 3,742 "Why" sheets (3.0 MB, 417 under 200 bytes), 1,284 "Way of life" sheets, 200
   player sheets at 15 KB, 65 inline SVGs at 1.54 MB; target 8.5 MB and 2,500. Fix: why as a line under the statement, not a sheet.
   Owner: sheet layout/links.
4. **A death sheet is a scoring ledger.** All 14 open with a summary and then `Close calls` (14), `The N courses they weighed, as they were scored` (13), `The
   choice`, `The scores` and `Course | Score | What counted` tables; `Ahead by` tables in 14 sheets with negative rows (`−110`, `−180`, `−1776`); `look for where tempering materials are found shut out | 3454` above a chosen 2500 (`shut out` 42); `The 2 courses they weighed` under `Yuna Mori
   had 3 courses open`; `None of their last decisions was a close call: no other course looked nearly as good as the one they were on.` (9 of 14).
   Fix: one sentence of choice; the table is a different page. Owner: sheet layout.
5. **"Why" is the same trait sentence.** `Why Sota Suzuki chose to go on with the raid they had joined because they were bold, they were ambitious and they longed
   for the world outside.` / `Why Emiko Ito chose to go on with the raid they had joined because they were ambitious, though they did not long for the
   world outside.` (`because they were ambitious` 3/5/11; `longed for the world outside` 2/3/8). It is recorded and it explains nothing: the
   same three traits on every raider. In r5 it is false: `Yuna Suzuki chose to gather materials to temper their weapon because they were
   ambitious ...` for a woman who died in the boss room, with the sheet's own table showing that course 1776 points behind.
   Fix: lead with the recorded trigger (the call, the accusation, the debt). Owner: motive.
6. **A "Why" that is not a why.** `Why Sasha and Sota Suzuki had been married since day 12.` / `Why Daiki Yoshida and Hina Sato had been married since day 7.` /
   `Why It was not the first time: one theft by Kaede Yamamoto before it, the first on day 0.` (2/6/0 for the married form). A label over a fact.
   Fix: relabel or give the cause. Owner: telling-pack sentence.
7. **The mirrored and the trivial lead the front page.** Four of fifteen items are 20-col thefts (`Sakura Yoshida stole 20 col from Lisbeth ...`, `Kaede Ikeda and
   Yuna Kato stole 20 col from Asuna`, `Sora Nakamura and Sakura Yoshida stole 20 col from Argo`, `Riku Hayashi stole 20 col from Godfree ...`; r5 four, r1 three; `stole 20 col` 4/7/24); the same affair is
   told as `Kaede Abe was unfaithful to Ayaka Yamaguchi, with Daichi Sato.` and `Ayaka Yamaguchi was unfaithful to Kaede Abe, with Daichi Sato.`; the block headed
   `The people it was about:` holds no person. Fix: rank by consequence; fold the mirror. Owner: episodes/grouping.
8. **The same death is told over and over.** Hina Sato: 16 lines on 6 surfaces, three times in its own chapter; Sota Suzuki on 5; the gate itself fails it
   (Mito 2, Hina Sato 3 sections). Owner: episodes/grouping.
9. **Ties are promise accounting.** `a place in a party` 2,971 library lines (why sheets and ties); `over a lesson in making ...` 52; `Sardines on Toast` 940; `for 0 col`
   1,679. `Klein`: `They broke their word to Sakura Yoshida twice, against once kept; the first break, on day 46, was over a lesson in making Sardines on
   Toast`. A tie labelled `friend` or `mourned` whose only sentence is a betrayal (Ren Hayashi to Shun Takahashi, Yuto Kimura to Shigeru Abe). Fix: pick the
   deed of most consequence; skip the lesson. Owner: lives/ties.
10. **A chronicle of nerve.** `Lost their nerve 16 times under the dark and betrayal; it left its marks: unsteady and short tempered.` (322 `left its mark` library lines; 41 `Around
    then their nerve eased`; 28 `Their nerve eased there`; 1,323 `broke under ... it left them`). In a death chapter the folded tail is mostly these (`broke under the fight itself at
    Illfang's Chamber, and it left them with hands that would not stay steady at their work`, 10 times). Fix: one sentence for the break that mattered. Owner: telling-pack sentence.
11. **Lives that say nothing.** 3 of 10 sampled lives name no thing (Akari Ito, Yuto Kimura, Saburo Kato); the shortest are one line (`Ren Yamazaki: Day 18 · Mourned Sota
    Suzuki.`). Mei Ikeda and Daichi Yamada each end on `Lost a fight they had the upper hand in` after the line that says they died (18 library lines). Fix: say what was lost
    (Daichi Yamada's "most of what they had") and drop a fight after a death. Owner: lives/ties.
12. **An outing sheet that contradicts its own log.** `x3971`: header `Raid on Illfang the Kobold Lord set out from Town of Beginnings and came home, having got as far as East Hills`, `Came back 3 of 3`, `Lost nobody`,
    and line 53 of its log `Day 16 · 10:35 | Emiko Ito died in Illfang's Chamber.` Floors tab: `A raid of 3 went in; Emiko Ito did not come back from the march that followed. Out on the raid ...
    as far as East Hills: nothing came of it.  [Raid on Illfang the Kobold Lord · came home]` (2 floor lines, 2 library). `x10955` (Lisbeth) says `Went 5 people` and three abandoned it at Taran.
    Fix: one furthest-reached place from the same record; a death is a loss. Owner: telling-pack sentence/sim record.
13. **A chapter tells the loot before the kill.** `Kaede Yamamoto took Regina Fang Blade.` then `Kaede Yamamoto brought down Nephila Regina ... alone.`; `Asuna took Coat of Midnight.` then
    `Asuna struck the last blow` (3 chapters in r3, same in r1 and r5), and `nobody among them knew how Nephila Regina fights in phase 2` for a soloist. Owner: episodes/grouping.
14. **Expeditions page leaks.** `...the better for it, though they were badly hurt.Kibaou alone · came home` (the chip glued to the sentence: 4/11/0), `among them the Herd Shadow, the Herd Shadow and the
    Cut Shelf` (2/2/0), `The richest: 18,240 col, all taken alone.` as a boss fight under "richest", three "furthest down" entries for one place (Sanctum Stair). Owner: telling-pack sentence/sheet layout.
15. **Fame and karma label everybody the same.** `FameIllustrious` on 122 player-sheet lines and `FameExalted` on 192 (400 `Fame` lines in all; the gate: 'Exalted' reads 48.0% of 200 people);
    `Karma+1000` 124. Ren Yamazaki, whose life is one line, is "Illustrious". Owner: sheet layout.
16. **Player-sheet numbers contradict.** Jiro Inoue: `Purse10,506 col` at the top and `Purse12,773 col` under `Rose from level 1 to 6 over 61 days` in a 60-day run (186 `over 61 days`
    lines); `Pack11 of 8 places` (6); `Level 1 → 6` twice. Fix: one purse, one as-of. Owner: sheet layout.
17. **Place sheet headings.** `Here are a vendor, a vendor, a vendor, a vendor, a vendor, a vendor, an inn, a tavern and homes` (21 library lines of the shape). Owner: telling-pack sentence.
18. **Battle logs: figures that do not add and a death not shown.** Kibaou's last blow is `94 slash damage` in the prose and `119 delivered` in the log; the hill wolf `Taken 100` against 58 narrated;
    Coper `Dealt 201 / Taken 31` and `Coper died.` with no cause line; Daichi Yamada's killing stings are a count. Owner: battle narration.
19. **Battle logs: stems and residue.** `Daichi Yamada's low cut at the leg` (all 5 narrated blows, three landing on the head); `a deep cut that left it reeling with pain and off balance` (5), `left it on the ground` (5);
    `Lind carried a Recruit's Practice Sabre that Kuradeel had made what it was.`; `Another sting from the thornback wasp, timed like all the others`; `A rout` (8 library lines) over a victory;
    `A grind:` over a death (2). Owner: battle narration.
20. **Kitchen and line is an engine table on a story page.** `1371 bouts, 12 kept / sugar toast | 111111111 / ✕1 Issin · sugar toast day 56 · 0/3 signs read · the dough fold left heavy ...` (9 lines, 3 gate hits for
    `1 bouts`/`1 more dishes`). Owner: sheet layout.
21. **Companies repeat the list and omit the best fact.** `its sheet` 7/16/0; the sheet for the 44-hunt pair repeats the line and adds `Where`; the married pair (`Nishida and Jiro Mori married on day 15`)
    is the fourth line. `Kunimittz and Ren Yamazaki hunted in one party on day 3 ... left the party on day 3` (a company of a day). Owner: episodes/grouping.
22. **The best pair in the gazette is lost, and the gazette is last-seven-days.** `Day 59 ... married, after a date together` / `Day 60 ... was unfaithful`, nothing joins them; `made a pact for West Wind of the
    River Bend with Asuna` (`made a pact` 1/5/40: of what?). Owner: episodes/grouping.
23. **Vague referents that remain.** `a place in a party` (above), `a pact` (40), `lost a member` (15), `a promise` (55 in why sheets), `Mourned ... and one more`, `had not been ready` (2/3/19). Owner: telling-pack sentence.
24. **Chips as decoration.** 12 world lines and 16 floor lines carry two chips for one fact; `Raid battle ·` 12/16/42, `Raid on ... ·` 16/18/41; the Ending is eight chips. The Records chip for Emiko Ito is
    `[Raid on Illfang the Kobold Lord · driven off]` (true) but r1's Records row for Diavel's death says `came home`. Owner: sheet layout/links.
25. **Sheets end on a boilerplate as-of line.** `Told so far: day 60, at the end of the run.` on 2,554 of 11,124 library entries (23%). Owner: sheet layout.

## 3. What is genuinely good and must be preserved

- **The chapter shape "X's charge against Y, and the loss that followed"** (Sasha/Sota, Daiki/Hina): a title that names two recorded facts, a body
  of five to ten lines, `Daiki Yoshida had not married again by day 60.` Nothing else on the page makes an episode.
- **The epitaph from a marriage** on a death sheet: `Married Daiki Yoshida in Town of Beginnings on day 7, after a date. Daiki Yoshida had already named them
  heir, on day 1. They broke the vow with Sakura Takahashi on day 13.` And Coper's `Paused in Dessel at “A hat on a fence post”.`
- **Short lives with a turn:** Akari Yamazaki (`Married Daiki Matsumoto ... on day 59 ... Daiki Matsumoto broke the vow with Kuradeel on day 60. They were still
  married at the end.`); Sota Suzuki (`Was accused by Sasha of an affair with Ren Sasaki on day 17, and died within the week.`); Mito (`Named Asuna heir, and Asuna came
  into what was left.`); Mio Yamaguchi's `Came to depend on caffeine in the weeks after Daichi Yamada died.`; Ren Hayashi's wonder.
- **Small wonders**, and now they reach the lives: `A bridge of joined fingers` on Ren Hayashi's page; `The crooked scarecrow` on Tatsuya Matsumoto's.
- **The Monument:** grouped by place, spouse named, mourners counted.
- **Records' contrast:** `Nobody died for 15 days. Then Emiko Ito did, on day 16, in Illfang's Chamber.`
- **Raid companies:** `Ten marches were mustered ... seven never set out. The tenth march, Mito's, took it.`
- **The battle narrator at its best:** `That was the blow that ended the Taurus King, and it was Kibaou's. Everyone in the room knew what the last blow was worth.`;
  `The first storm hornet kicked once and lay dead.`; `Emiko Watanabe pointed out the thornback wasp: that one, all of you.`; inline figures on every headline blow.
- **The chapter spine for a death:** `How Three went in. The lord changed its fighting form. Diavel and Lind ran and left them on the ground.`; the hazard run in Shun/Hayato's
  tail (`Shun Takahashi did not see the snare ... and came through it with a scratch.` ... `Hayato Yamamoto did not see the pit ..., and was killed by it.`).
- **Ties with a deed:** `They ran and left Emiko Ito on the ground, day 16.`
- **Honest quiet:** `Nothing is told of days 18–60: 42 days.`

## 4. The three changes that would most increase delight

1. **Make a death one told page, with the ledger gone.** The first screen of a death sheet is already good (the epitaph, the mourners, who ran). Stop there: add the
   fight in three witness lines from the battle narrator (who struck, who ran, the blow that mattered), the trigger of the day before where one is recorded (Sota Suzuki was accused
   on day 17), and one felt moment; send the course scores to a different place. Fixes defects 4, 5, 8, 12.
2. **Fix the lead and cast the front page.** The first line must be true (Asuna struck the last blow; Mito had sounded the call four times and did not live to see the lord fall; Shigeru Hayashi, who ran, was the
   first on floor 2), the thefts and mirrored affairs must go, and the page should carry three stories in the "charge and loss" shape. Fixes defects 1, 6, 7, 13.
3. **Let ties and lives choose the deed of most consequence, and show the quiet ones their wonder.** Replace promise accounting with the marriage, the affair, the rescue or the
   thing found; show the thing lost (Daichi Yamada's "most of what they had"); drop mood counts. Fixes defects 9, 10, 11, 22. (And, as a condition not a delight: unfold the page and
   cut it to half its size.)

# Part 2: comparison with readers 1 and 2

## 5. Verdict counts against readers 1 and 2

| Verdict | Reader 1 (45) | Reader 2 (45) | Reader 3 (48) |
|---|---|---|---|
| keep reading | 9 | 13 | 10 |
| skim | 23 | 19 | 25 |
| stop | 13 | 13 | 13 |

Movement from reader 2 by group (keep/skim/stop, reader 2 -> reader 3): surfaces 1/3/1 -> 1/5/0; deaths 2/2/1 -> 1/2/2; chapters 0/4/1 -> 2/3/1; lives 3/3/4 -> 2/5/3; outings and
companies 1/2/2 -> 1/3/2; battles 3/2/0 -> 1/3/1; ties 3/3/4 -> 2/4/4. The program is better on the surfaces (the Overview and Records lines are
no longer stops) and on the chapters (two keeps, both "charge and loss"), and no better on deaths, lives, outings, ties. The retell score is 7 of 10, equal to reader 2. Items
differ between readers, so this is a rough comparison, but nothing in my read says the page crossed from skim to keep reading: **no net improvement in the verdict between
ref19 and ref20, and a strictly harsher one on the battle logs** (reader 2 kept three of five; I keep one, because I read the loser's half and found it counted, not told).

## 6. Status of reader 2's 25 defects (ref19 -> ref20)

Key: fixed (the quoted text or pattern is gone and what replaced it is true), partly fixed, unchanged, worse.

1. **Field boss as the floor's lord; a solo kill as a company.** Titles now read "Kaede Yamamoto's march on Nephila Regina"; lives say `Took on and brought down Nephila Regina, a field boss of floor 3, alone`;
   `the lord of floor`/`company that brought down` remain only where true (Asterius on floor 2, Illfang on floor 1). Still: `The fight was over, and Kaede Yamamoto was the one standing closest at the end. The floor's
   lord was dead` (4 library lines, 2 fight sheets); `nobody among them knew how Nephila Regina fights in phase 2` for a soloist (gate flags `'company' only for two or more` FAIL). **Partly fixed.**
2. **Extraordinary events with no why or feeling.** `Kaede Yamamoto had sounded the call eight times in the month before. 1 answered at Dessel.` plus `ruined knee` and `stress rose to 31 of 100`; `alone and took` 1/3/3. Why and cost now
   present; feeling is a number. **Partly fixed.**
3. **Every death's "Why" is the death again.** `Why Earlier that day` is gone (0). Replaced by the trait sentence (defect 5 above) and, on the sheet, `Why there | They came to Throne Approach on day 41, 08:11.` with nothing after. **Partly fixed.**
4. **One accusation sentence, one quote.** `to their face` 0/2/0; the accusations now read `Sasha accused Sota Suzuki of an affair with Ren Sasaki on day 17` and the denial `"It is not true," X told Y, of Z.` (2/4/68, the same quote in every chapter). **Partly fixed.**
5. **Thefts are always 20 col and lead the front page.** Folded (`It was one of six like it, from day 1 to day 6.`), still always 20 col, still 4 of 15 front-page items (`stole 20 col` 4/7/24). **Unchanged.**
6. **Epitaphs are three templates.** Epitaphs are now a marriage with its vow, or a small wonder (5 `remembered for this` sheets); `twice in all` 0; `Missed the clear of the floor` gone from epitaphs; `Lost a fight they had the upper hand in` now a life line (18), not an epitaph. **Fixed.**
7. **Lives close with bookkeeping.** `bargains struck` 0/0/1, `Besides these` 0, `chiefly with` 0, `several in all` 0, `each citing a promise already broken` 0. Replaced with short lives that end on a death or a
   mourning. **Fixed.**
8. **False cause of death in a life.** Shun Takahashi: `Day 41 · A Lapis Winder killed them in Throne Approach.` The gate now checks it (0 of 18). **Fixed.**
9. **Time runs backwards.** `learned of ... on day` 0. **Fixed.**
10. **Chapters are bags that share a name.** The chapter count is now 8 on every run (r1 8, r3 8, r5 8) and the bag chapters (Jiro Kobayashi accused, Mio Yamaguchi caught thieving) are gone from r3's world tab, but death chapters
    still fold in unrelated lines (`Daichi Yamaguchi joined Hearthward of the North Wall.`) and `Kaede Yamamoto and the goods taken from Griselda` is a 5-line chapter of a 20-col theft. **Partly fixed.**
11. **One loan is five lines; mirrored duplicates.** `It happened again` 0; the loan chapter is gone. Duplicates survive: `Hoops and Hinges lost` twice in one section, the mirrored affair pair on the front page. **Partly fixed.**
12. **"Under Cardinal's witness" and the commitment ledger.** `Cardinal's witness` 0, `kept their sworn word` 0. The ledger moved: `a place in a party` 2,971, `for 0 col` 1,679. **Partly fixed.**
13. **Mood labels instead of moods.** `broke under strain` 0, `The last straw` 0 (now plain: `broke under the fight itself at Illfang's Chamber, and it left them with hands that would not stay steady at their work`); the volume is
    unchanged (1,323 library lines). **Partly fixed.**
14. **Chips repeat or contradict the sentence.** Two chips after every boss line (12/16/42), eight at the Ending, one glued to a sentence (`badly hurt.Kibaou alone · came home`). **Unchanged.**
15. **A march that lost a life "came home".** `nothing came of it` and `[... · came home]` remain for Emiko Ito (2 floor lines, 2 library); the outing sheet `x3971` is still `Lost nobody` above a log that holds her death. **Unchanged.**
16. **Death sheet opens on a score ledger.** `shut out` 42, `Ahead by` 14, `Close calls` 14, still the whole lower half of every death sheet. **Unchanged.**
17. **The death sheet's own labels.** `Kept blow by blow: The outing they were on:` 0; `The fight | They died in a fight with a Storm Hornet, which the run kept blow by blow:` reads properly; `they were sure of it` 0. **Fixed.**
18. **Outings are ledgers.** Sheets now open with a summary block (`Set out / Out for / Led by / Went / Came back / Lost / Against / Takings / Found`) and a one-line verdict, but 64 `Met ... and won` lines and the 20-line
    day log remain, and `walked away from the party` is 101 library lines. **Partly fixed.**
19. **Companies say nothing about the company.** They now name a quarry and a bond (`Their quarry was mostly the Frenzy Boar: 34 of 41 hunts`, `They kept a date`) but `its sheet` is 7/16/0 and the sheet repeats the line. **Partly fixed.**
20. **Ties are promise accounting with undefined labels.** `rival`/`mended` as tie labels are gone (the 18 `mended` hits are "mended a hundred wounds"); the accounting is the sentence now (defect 9). **Partly fixed.**
21. **Callbacks left on the table.** Sasha/Sota and Daiki/Hina are now titled chapters; Hayato still "was left" Shun Takahashi's spear while dying in the same minute. **Partly fixed** (two of three).
22. **The best content is orphaned.** Small wonders appear in lives (Ren Hayashi, Tatsuya Matsumoto) and a death epitaph (Coper); the front page still has none. **Partly fixed.**
23. **Vague referents persist.** `another person's goods` 0, `won from behind` 0, `prevailed over` 0, `what they had meant to keep` 0; but `a place in a party` 2,971, `a pact` 40, `lost a member` 15, `a promise` 55. **Partly fixed.**
24. **Expeditions headings and numbers collide.** `The furthest down` ×3 for one place, `The boss fell to a raid of 3` fine, glued chip, duplicated `Herd Shadow, the Herd Shadow`. **Unchanged.**
25. **Overview and Records are single lines.** Overview now names floors 1 to 3, bosses, days and counts (fixed); Records is still three lines under a superlative title. **Partly fixed.**

Tally: **fixed 5** (6, 7, 8, 9, 17), **partly fixed 15** (1, 2, 3, 4, 10, 11, 12, 13, 18, 19, 20, 21, 22, 23, 25), **unchanged 5** (5, 14, 15, 16, 24), **worse 0** (but reader 2's "fixed" number 2 of reader 1's list, the
front-page roster, has regressed; see defect 1 and new defect 1).

## 7. New defects not in reader 2

1. **Regression: the dead leader "brought down" the lord** (defect 1; reader 2 saw `Asuna struck the last blow and brought down Illfang the Kobold Lord ..., in the company Mito led`).
2. **A sheet contradicts itself on casualties** (`x3971`: `Lost nobody` and the death in its own log; `x10955`: `Went 5 people` and three abandoned at Taran).
3. **The unit that tells a chapter is capped at eight**: 8 chapters on every run, regardless of its deaths: r5 has 17 deaths and three death chapters; r3's 14 deaths get 6 told stories; the other 8 are Monument row plus sheet only.
4. **Loot before kill** in three chapters (`took Regina Fang Blade` before `brought down`).
5. **A dead man's stress and a runner's glory**: `Mito's stress rose to 18 of 100 ... from the fight itself.`; `Shigeru Hayashi was the first to stand on floor 2, at Urbus, and the gate there opened for everyone.`
   is in an outing log and nowhere else; the runner opened the floor.
6. **Epitaph is a small wonder unrelated to the death** (Coper). It is delightful and it is not about him.
7. **Two chips with no sentence about them** on a tie row (`Yuto Kimura to Shigeru Abe`).
8. **Everyone is Illustrious or Exalted** (400 `Fame` lines; the gate's scale 48.0%).
9. **`Pack11 of 8 places`, `over 61 days` on a 60-day run, two purses on one sheet.**
10. **A detached `Day 1 | ` before each small wonder** (heading separated from the date, 134 lines of dump).
11. **A why sheet whose title and body name different people**: title `Daichi Yamaguchi heard that Kaede Kobayashi and Keiko Yamazaki were having an affair.`, body `On day 46, Yuna Yamamoto heard ...`; and a why sheet that
    lists the counterparty's *kept* promise under "How it came about" for a *broken* one (`Nanami Kato broke their word to Keiko Tanaka on an exchange of what they knew of how Asterius The Taurus King fights in phase 1 for 120 col`
    with `Day 53 | Keiko Tanaka kept their word to Nanami Kato on an exchange of what they knew of how Asterius ...`).
12. **A why sheet for a kept promise explained by an unrelated bankruptcy**: `Keiko Yamazaki kept their word to Kaede Abe on a place in a party.` with `Kaede Abe lost 257 col at Tolbana.` under "How it came about".
13. **Mourners and ties with no reading of the same people**: Ren Hayashi mourns Mei Ikeda (life); Mei Ikeda refused Ren Hayashi (life); neither life links the other.

## 8. Are the defects specific to r3? r1 and r5 fronts and deaths

- **Fronts.** r1 (100 people, 30 days; 9.28 MB; 6,008 sheets): `Honoka Yamaguchi brought down Illfang the Kobold Lord at Illfang's Chamber on day 25` is *true* (she struck the last blow); `Misaki Abe brought down Bullbous Bow ... alone`;
  `Haruto Yamazaki and Emiko Mori stole 20 col from Asuna`; `Koharu Takahashi heard that Shun Mori and Hayato Yamada were having an affair. It was one of 41 like it` and again `one of 67 like it`; `Yuki Watanabe ended the infection Ducker carried`; a duel.
  r5 (200/60; 16.95 MB; 11,165 sheets): `Haruto Inoue brought down Illfang the Kobold Lord` where Asuna struck the last blow and Haruto ran (the same regression as r3); four 20-col thefts
  (`Mei Yamada named Kota Inoue at the Registry ... the one who had taken 20 col from Mito. It was one of two like it, on days 0 and 1.`); two near-deaths (`Kaito Sasaki came within a breath of dying at South Mistwood, with 54 in a thousand of their health left.`).
  The front page's *shape* is the same in all three runs (four bosses or two, an accusation, thefts, affairs, near-deaths); the regression is specific to the runs where the leader is not the one who strikes (r3, r5).
- **Deaths.** r1: `The deaths of Diavel and Haruto Yamazaki` (two died at 17:07) is a good chapter; Records says `Then Diavel did, on day 15, in Illfang's Chamber.  [Raid on Illfang the Kobold Lord · came home]`, a chip that contradicts a
  death. r5: 17 deaths and three death chapters (Yuna Suzuki, Tatsuya Yoshida, Kota Ishikawa); `Hornet Cave took six of them, the first on day 17 and the last on day 55.` is a place that killed 35% of the dead and has no chapter; the Yuna Suzuki
  sheet is false (`chose to gather materials to temper their weapon` while the chosen course is 1776 points behind); Kota Ishikawa's chapter has the page's best hazard run (`did not see the snare ... came through it with a scratch. ... was nearly gone ...
  Herbal Draught was what kept them alive. ... did not see the pit ..., and was killed by it.`).
- **Conclusion.** Almost nothing is specific to r3: dropdowns, bloat, trait "Why", score ledgers, 20-col thefts, promise ties, nerve chronicle and the battle-log stems are template-wide and scale with the run (r1 is half). Three things
  are conditional: the boss-credit regression (needs a leader who dies or runs), the 8-chapter cap (hurts the large runs: 17 deaths, three told), and the glued-chip/`Herd Shadow` expeditions leaks (need a run with several "furthest down" entries).
