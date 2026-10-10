# Reader 2: an independent read of run r3 (200 people, 60 days, seed 3) at the ref19 program

Brief: read as the owner would, knowing only the house style (`docs/STORY-STYLE.md`) and the campaign's sections 1, 4
and 7.3. No implementation notes, lane reports or checkpoint logs were read. Source: `runs/ref19/worldlab prose
runs/ref19/r3 --telling content --story content --dump` (11,302 pages), plus `bio` for 31 lives. Part 2 compares with
`reader-1.md` and also reads r1 (seed 1, 100 people, 30 days) and r5 (seed 5, 200 people, 60 days) from the same program.

Counting convention (same as reader 1): a count is a line count from a grep of the dump. `world` is the all-floors tab
set, `floors` the three per-floor tab sets (they repeat the world tab's items, so do not add them), `library` the
sheets. "Sheets" are files. A quote with no count was seen once. Every quote is verbatim from the dump; the dump drops
link text, so a `(?)` link shows as `()`. Questions per item: **H** what happened, **N** the named thing, **F** a felt
moment and its recorded event, **W** why, **C** what I would cut, **E** what I expected and did not find; then the
verdict (keep reading / skim / stop).

# Part 1

## 1. Item by item

### 1.1 Surfaces

- **Front page.** H: four bosses fell (two of them solo kills), then a run of affair accusations, 20-col thefts and two
  near-deaths. N: Illfang, Asterius The Taurus King, Nephila Regina, Bullbous Bow, "Coat of Midnight", "Kingbreaker
  Axe". F: only the near-death ("Agil came within a breath of dying at Throne Approach, with 86 in a thousand of their
  health left."); no reaction clause on the boss lines. W: none; two bosses were soloed and the page does not say why
  nobody went with them. C: the second accusation and the third theft ("It was one of six like it"); the double chip
  `[Raid battle · ... · Victory]  [Raid on ... · boss fell]` that repeats the sentence it follows. E: floor 1 falling as
  the lead (it is first, good), who the 14 dead were (only Mito appears, inside the Illfang line), Sasha widowed on day
  18 and remarried on day 51, the 87 who mourned Shun Takahashi, a single small wonder. Better than a ledger: the
  lead names who struck the last blow. Verdict: **skim**.
- **Overview.** H: "200 players began ... Floor 1 fell on day 21 and floor 2 fell on day 50; 186 of them were still
  alive." N: nothing named. F: none. W: none. C: nothing; it is one sentence. E: floor 3 (its own tab says "The
  objective that followed was Nerius The Evil Treant, the floor boss of floor 3"), any name. Verdict: **stop**.
- **Records.** H: "Nobody died for 15 days. Then Emiko Ito did, on day 16, in Illfang's Chamber." / 13 others / Nanami
  Sasaki charted Hidden Hollow. N: Emiko Ito, Illfang's Chamber, Hidden Hollow. F: the contrast sentence, both halves
  recorded. W: n/a. C: nothing. E: records (the 44-hunt pair, 14 calls against the Taurus King, 18,240 col from one
  solo kill, the shortest marriage); it is three lines under a title that promises superlatives. Verdict: **skim**.
- **Monument.** H: 14 deaths, grouped by place ("Illfang's Chamber took three of them, the first on day 16 and the
  last on day 21.") with killer, time, spouse and mourner count. N: "a Storm Hornet in Hornet Cave", "They had been
  married to Sasha since day 12". F: the mourner counts (87 for Shun Takahashi, 4 for Kenta Ito) stand in for feeling
  and do it well. W: n/a. C: the tail `died day 16` on all 14 rows (the row already starts `Day 16 |`). E: who the dead
  were. Verdict: **keep reading**.
- **Gazette, days 59 and 60.** H: weddings, lessons, house moves, three promised evenings that never happened. N:
  Sleepy Pear Preserve. F: day 59 "Daiki Matsumoto and Akari Yamazaki married, after a date together." then day 60
  "Daiki Matsumoto was unfaithful to Akari Yamazaki, with Kuradeel." is the best pair on the page; nothing connects them
  and the second line does not say it was the next day. W: none. C: "Kaito Mori turned down their friend Daiki
  Yoshida's offer of a date by day 56" (441 `turned down their friend` lines in the dump). E: a lead item per day. The
  page is the last seven days only ("Talk worth telling from 7 days"). Verdict: **skim**.

### 1.2 Deaths (chapter and sheet)

- **Emiko Ito (chapter `03`, sheet `d81`).** H: Emiko Ito died in Illfang's Chamber on a march that turned back,
  abandoned by Jiro Inoue and Haruto Watanabe. N: Illfang, "their place in The Forester's Spare Room". F: "Jiro Inoue
  stood over their friend Emiko Ito, and for a while said nothing." (grief event) and the consequence "On day 17,
  Nanami Shimizu refused a proposal from Jiro Inoue. The refusal cites a promise Jiro Inoue broke on day 16." W: the
  "Why" line restates the setting: "Why Earlier that day, Emiko Ito, Jiro Inoue, and Haruto Watanabe stepped through the
  door to Illfang the Kobold Lord at Illfang's Chamber." C: that line; "Jiro Inoue and Haruto Watanabe broke under strain
  ... What it left: Off food." E: that the runner stood over the friend he left, said as irony. The raw material is all
  there. Verdict: **keep reading**.
- **Sota Suzuki (chapter `04`, sheet `d162`).** H: Sota Suzuki died on a second turned-back march; Diavel and Lind ran. N:
  Sasha ("They had been married to Sasha since day 12."), the lord's changed form. F: "Sota Suzuki put heart back into
  Diavel" (the dead man steadying the one who ran); 76 mourners, 72 wakes. W: same restating Why. C: "Daichi
  Yamaguchi joined Hearthward of the North Wall.", "Diavel turned down their friend Lind's offer of a place in the raid
  on Illfang the Kobold Lord." E: that Sasha accused him of an affair with Ren Sasaki on day 17 (floor-1 gazette) and
  confided in him on day 18, the day he died; that she remarried on day 51. Verdict: **keep reading**.
- **Shun Takahashi and Hayato Yamamoto (chapter `02`, sheets `d51`, `d55`).** H: two men died at 08:11 on day 41 at Throne
  Approach, one to Lapis Winders, one to a pit. N: Lapis Winder, Sting Salve, the eight items, "their place in The
  Windbreak Loft". F: 87 mourned Shun including his wife of six days; "Hayato Yamamoto broke under strain ... The last
  straw: friend died." W: restating Why x2. C: "Mio Yamaguchi changed their way of getting by within days."; the eight
  "other things". E: the irony in the record: Hayato "took up Shun Takahashi's Recruit's Practice Spear" (outing `x9636`)
  and was killed by the pit in the same minute, so "Hayato Yamamoto was left Recruit's Practice Spear +1, ..." under
  Shun's cost line is an inheritance to a man who is already dead. Verdict: **skim**.
- **Mito (floor-1 chapter `04`, sheet `d3`).** H: Mito led the march that took the floor and fell; Asuna struck the last
  blow, Shigeru Hayashi ran. N: Illfang, Coat of Midnight, the halberd Asuna inherited. F: "Asuna stood over their
  friend Mito, and for a while said nothing." (backed) and "Mito put heart back into Asuna". W: restating Why. C: "Asuna
  and Shigeru Hayashi won from behind at Illfang's Chamber." (Shigeru ran, in the same chapter); on the sheet "Was left
  on the ground in Illfang's Chamber when Shigeru Hayashi ran. Their nerve eased there, with the fight." (eased?). E: that
  Mito called the tenth march himself after 43 calls that mustered nobody (raid sheet `r9`). Verdict: **skim**.
- **Koharu Mori (floor-3 chapter, sheet `d116`).** H: Koharu Mori died alone to a Glassweb Spider at Spider Glade
  scouting the way to the boss. N: Spider Glade. F: none. W: "scout the way to the boss", then a 14-row score ledger. C:
  "The fight | The outing they were on:  [Koharu Mori alone · none came back]" (no fight is shown), the "They are
  remembered for this: Missed the clear of the floor, though their heart was set on it." E: any fact about who she was.
  Verdict: **stop**.

### 1.3 Other chapters

- **Jiro Kobayashi accused (`05`, 35 lines; was 53).** H: Shigeru Ikeda accused Jiro Kobayashi of an affair eight times
  in four days, forgave, and broke under it ten times. N: Keiko Yamazaki, Ayaka Shimizu, Mio Takahashi (the names of the
  affairs). F: "Shigeru Ikeda broke under strain ten times, from day 32 to day 59." (one line now; felt). W: none; the
  chapter does not say why he believed it. C: the five lines of one book loan ("Small Beer and Better"), "Mio Takahashi
  sold Hayato Takahashi word of where a small wonder may be seen for 12 col.", the four "became a meal to remember"
  lines, "under Cardinal's witness". E: the marriage (Jiro married Shigeru on day 24 and broke the vow 12 times; that
  is the story and it is in Jiro's bio, not here). Verdict: **skim**.
- **Kaede Abe accused (`07`, 24 lines).** H: Ayaka Yamaguchi and Kaede Abe accused each other of the same affair with
  Daichi Sato, both forgave, both broke. N: Daichi Sato. F: "Ayaka Yamaguchi was pushed to breaking at Tolbana and held.
  ... What it left: Steady hands." W: none. C: "Ayaka Yamaguchi appointed Ren Kobayashi an officer of Oaken Table of the
  Fallow Field." E: a triangle told as one; each side is told as a mirror. Verdict: **skim**.
- **Mio Yamaguchi, caught thieving (`08`).** H: on day 0 Mio Yamaguchi took 20 col from Kibaou; he was seen; he stole
  five more times and walked into four traps. N: Kibaou, "20 col". F: none. W: none. C: the trap lines, the founding of a
  band by Yuki Yamamoto, "took up a new way to survive, scouting". E: the catch; the title promises it. Verdict:
  **stop**.
- **The fall of the floor's lord at Taurus Throne (`09`).** H: Taro Abe led Diavel, Kibaou and Ren Kato; Kibaou struck the
  last blow and took Kingbreaker Axe. N: Kingbreaker Axe. F: "Taro Abe put heart back into Diavel at Taurus Throne." W:
  none. C: "won from behind" / "had not been ready" in the same breath. E: the 13 marches that never set out before it (it
  is on the Raid companies list, not here). Verdict: **skim**.
- **The fall of the floor's lord at Queen Spider Cave (`06`).** H: Kaede Yamamoto alone killed Nephila Regina and took
  Regina Fang Blade, with a ruined right knee. N: Regina Fang Blade. F: the knee only. W: none; the reason (13 calls
  mustered nobody) is on a raid sheet. C: "Kaede Yamamoto won from behind" beside "Kaede Yamamoto had not been ready for
  Nephila Regina: nobody had known how it fought in phase 2." E: why alone, how it felt, the 18,240 col; and a true
  title (Nephila Regina is a field boss; the floor boss of floor 3 is Nerius). Verdict: **skim**.

### 1.4 Ten lives (bio; the first five are in the bottom half by length)

- **Mei Suzuki (193, 385 chars).** H: a 59-year-old tradesman who talked to Ayaka Kimura and lost money six times. N:
  Ayaka Kimura. F: none. W: none. C: "Besides these, they lost money 6 times." E: her small wonder ("A thyme-scented
  sleeve", day 2, West Field, `world/small-wonders`), and the fact that she was "First of anyone to hold 1 fact: where a
  small wonder may be seen" (on her own sheet). Verdict: **stop**.
- **Ayaka Kimura (187, 379).** H: learned that Yuto Yamazaki broke a marriage vow; traded in Town of Beginnings. N: Yuto
  Yamazaki. F: none. W: none. C: "4 bargains struck". E: why a 12-year-old was told. Verdict: **stop**.
- **Dale (13, 431).** H: broke twice under betrayal; "Was let down by Haruto Suzuki, whom they had made a friend." N:
  Haruto Suzuki. F: "short tempered and holds grudges" (marks). W: none. C: the last line. E: what Haruto Suzuki did
  (the sheet's "A secret slipped" on day 2 is Dale's). Verdict: **stop**.
- **Mito (3, 528).** H: named Asuna heir, died in Illfang's Chamber, was left when Shigeru Hayashi ran. N: Asuna, Shigeru
  Hayashi. F: "Their nerve eased there, with the fight." (a dying man eased?). W: none. C: "4 bargains struck". E: that he
  led the march. Verdict: **skim**.
- **Noriko Sasaki (88, 535).** H: mourned two, turned away proposals, lost nerve once. N: Kaede Nakamura. F: "Lost their
  nerve under betrayal in Town of Beginnings". W: none. C: the last two lines. E: anything done. Verdict: **stop**.
- **Sasha (28).** H: married Sota Suzuki day 12; "Sota Suzuki died on day 18, 6 days after the wedding, and they were
  widowed"; married Hayato Hayashi day 51. N: both husbands. F: "Around then their nerve broke, under the death of their
  spouse; it left its mark: short tempered." (backed). W: none. C: "Besides these, they were let down 26 times." E: the
  day-17 accusation. Verdict: **keep reading**.
- **Kaede Yamamoto (124).** H: killed Nephila Regina; married Yuna Yamamoto on day 15, who broke the vow five times.
  N: Yuna Yamamoto, Queen Spider Cave. F: "Around then their nerve eased, with the fight." W: none. C: "Went in with
  the company that brought down Nephila Regina, the lord of floor 3." (false twice: she went alone; Nerius is floor 3's
  lord). E: that she stood alone, and the thief on day 1 (the registry named her for 20 col from Griselda). The
  sheet version splices the fight into the grief line: "Days 2–60 | Mourned Daichi Yamada, Yuki Tanaka, Mio Takahashi and
  one more. In Queen Spider Cave, the fight was over, and Kaede Yamamoto was the one standing closest at the end." Verdict:
  **skim**.
- **Shun Takahashi (51).** H: married Rin Inoue on day 35, who broke the vow on day 36; died day 41. N: Rin Inoue, Daichi
  Yamamoto. F: "Learned that Daichi Yamamoto had broken a marriage vow with Rin Inoue." W: none. C: "Missed the clear of the
  floor, though their heart was set on it." E: a true cause: "Day 41 · Died in Throne Approach of a trap nobody saw." is
  false (the Monument says "fell to a Lapis Winder"; the trap line is Hayato's). Verdict: **keep reading** (with one false
  line).
- **Kaede Ikeda (115).** H: married Daichi Ishikawa on day 51; "Daichi Ishikawa broke the vow with Yui Shimizu that same
  day." N: both. F: "Around then their nerve broke, under betrayal; it left its mark: light sleeper." W: none. C: "Turned
  away proposals from Riku Suzuki and Daichi Ishikawa, several in all, each citing a promise already broken." E: that she
  turned away the man she married. Verdict: **keep reading**.
- **Riku Suzuki (42).** H: married Aoi Ishikawa day 30, broke the vow six times; lost nerve 18 times. N: Aoi Ishikawa,
  Haruto Suzuki. F: "Lost their nerve 18 times under betrayal and the dark". W: none. C: the five-name refusal line. E: the
  fame (rank 1, "Godlike") is nowhere in the life. Verdict: **skim**.

Retell test (one sentence each): concrete for Mito (barely), Sasha, Kaede Yamamoto, Shun Takahashi, Kaede Ikeda, Riku
Suzuki and Dale; empty for Mei Suzuki, Ayaka Kimura, Noriko Sasaki. 7 of 10: below the 8 of 10 the campaign sets.

### 1.5 Five outings and companies

- **Godfree alone (`x44`).** H: set out from Town of Beginnings at 18:45 on day 0, fought five boars, "found the Rim". N:
  "the Rim", Frenzy Boar. F: none. W: none. C: the five near-identical `Met Frenzy Boar ×1 at West Field and won: 0 HP
  lost, 618 XP, 23 col.` lines, the empty Nerve table. E: anything. Verdict: **stop**.
- **Hayato Yamamoto's party of 2 (`x9636`).** H: 28 minutes, Taran to Throne Approach, a won fight in which Shun died, a pit
  that killed Hayato. N: Lapis Winder ×3, Shun's spear. F: none stated; the record has it (strain +35). W: none. C: "(8 in
  the same minute)". E: told as the outing the page lists as "The deadliest: 2 of 2 did not come back." Verdict: **skim**.
- **Mio Yamada's party of 2 (`x1516`).** H: "turned back, after a trap was sprung on it"; 4 traps sprung, 3 spotted. N: Burrow
  Depths. F: "Mio Yamada's strain rose to nerve level 1" (twice, in the same minute). W: none. C: all of it. E: why anyone
  went. Verdict: **stop**.
- **Ren Yamada and Noriko Watanabe (Companies page).** H: "hunted together 44 times, most often at West Field and won 41
  fights"; steadied each other 16 and 28 times; named each other heir. N: West Field. F: "Each named the other heir,
  Noriko Watanabe on day 26 and Ren Yamada on day 28." W: none. C: "its sheet". E: what they fought, took, became.
  Verdict: **skim**.
- **Raid companies (Companies page).** H: "Ten marches were mustered on Illfang the Kobold Lord, from day 4 to day 21; seven
  never set out. The tenth march, Mito's, took it." and "14 marches ... on Asterius The Taurus King ... 13 never set out.
  The 14th march, Taro Abe's, took it." N: Mito, Taro Abe. F: the count is the feeling. W: implicit. C: nothing. E:
  why each broke up ("Walked away", 20 lines on the raid sheets say who). Verdict: **keep reading**.

### 1.6 Five battle logs (prose only)

- **Boss: Illfang with Mito, Asuna, Shigeru Hayashi (`e5532`).** H: Mito falls, Shigeru runs, Asuna ends the lord and the
  sentinel. N: bone axe, Tail Sweep, Coat of Midnight. F: "Asuna had no one left to fight beside since Mito was lost, and
  did not stop for that." and "Asuna had struck last. Whatever the Kobold Lord had kept in that room belonged to the
  company now, and nobody there would forget whose hand had done it." W: n/a. C: "Mito had lain where the Kobold Lord left
  Mito ever since" (name twice), the label "A rout:" over a victory. E: nothing, it is the best page. Verdict: **keep
  reading**.
- **Party: Tatsuya Yamaguchi, Kaede Nakamura, Mio Hashimoto against three windwasps (`e11729`).** H: they win; Kaede takes
  an eye and a wing. N: "the third windwasp's fourth eye". F: "Kaede Nakamura's deed turned the fight, and Mio Hashimoto
  stood straighter for the sight." W: n/a. C: "The third windwasp had three eyes left." E: a reason to be in South Pasture.
  Verdict: **skim**.
- **Solo: Coper against the dark elf skirmisher (`e12766`).** H: Coper takes the arm and dies. N: left arm, Elf Frontier. F:
  "Coper had left the dark elf skirmisher short a limb and with a reason. The reason turned out to be enough." and "Coper
  died." W: none; death sheet `d4`: "set out to gather materials for their craft". C: "A grind:" (a title for a death).
  E: the reason. Verdict: **keep reading**.
- **Flight: Emiko Ito, Jiro Inoue, Haruto Watanabe (`e4680`).** H: Jiro ran, fear spread, Emiko was brought down by Skull
  Splitter. N: Skull Splitter. F: "Fear had gone from Jiro Inoue to Emiko Ito like fire along a rope." and "Emiko Ito and
  Jiro Inoue had been friends before the fight; that was who was watching." W: nerve line. C: "Emiko Ito's head lay on the
  ground nearby." E: nothing. Verdict: **keep reading**.
- **Death: Hina Sato against four windwasps (`e5579`).** H: she goes down at South Pasture. N: low cut at the leg. F: "Hina
  Sato tried 29 times to get clear and was headed off every time." W: n/a. C: "Hina Sato's low cut at the leg ..." opens five
  paragraphs. E: that she was married to Daiki Yoshida (day 7) and had broken the vow with Sakura Takahashi (day 13);
  the sheet `d40` has both, the log neither. Verdict: **skim**.

### 1.7 Ten ties (player-sheet "Closest to")

- **Diavel to Sota Suzuki.** H: "mourned | outlived: they died day 18 / They ran and left Sota Suzuki on the ground, day
  18." N: Sota Suzuki, the day. F: shame, backed by the flight event. W: n/a. C: nothing. E: nothing. Verdict: **keep reading**.
- **Haruto Watanabe to Emiko Ito.** H: "soured | outlived: they died day 16 / They ran and left Emiko Ito on the ground, day
  16." Same strengths. Verdict: **keep reading**.
- **Shigeru Hayashi to Mito.** H: "soured | outlived: they died day 21 / They ran and left Mito on the ground, day 21." The
  third copy of one template, still true. Verdict: **keep reading**.
- **Asuna to Mito.** H: "mourned | friend · outlived: they died day 21 / They mourned Mito, day 21." N: Mito. F: grief, flat.
  C: "They mourned". E: that she struck the last blow for him. Verdict: **skim**.
- **Asuna to Kirito.** H: "rival | friend: Kirito kept their word to them 23 times and broke it 5 times; the first break, on
  day 34, was over a meeting at Hornet Cave by day 34." N: Hornet Cave. F: none. W: none. C: the counts. E: what "rival"
  is (the label sits beside "friend"). Verdict: **skim**.
- **Takumi Suzuki to Ren Kato.** H: "mended | friend: On day 35, Ren Kato broke their word to them over a place in the raid on
  Asterius The Taurus King." N: the raid. F: betrayal, said plainly. W: none. C: "mended" (undefined). E: how it mended.
  Verdict: **skim**.
- **Grimlock to Taro Abe.** H: "mended | friend: On day 51, Taro Abe broke their word to them over a lesson in making Big Apple
  Bake, for 0 col, at Town of Beginnings by day 51." N: Big Apple Bake. F: none. W: none. C: all of it. E: Grimlock married
  Griselda; she broke the vow with Jiro Mori on day 45 (bio) and that is not here. Verdict: **stop**.
- **Akari Yamazaki to Taro Abe.** H: "rival | friend: Of the promises they made Taro Abe, 32 were kept and 2 broken; the first
  break, on day 57, was over a lesson in making Sleepy Pear Preserve, for 0 col". Same. Verdict: **stop**.
- **Jiro Kobayashi to Riku Suzuki.** H: "rival | friend: Of the promises Riku Suzuki made them, 208 were kept and 16 broken; the
  first break, on day 24, was over a lesson in making Sleepy Pear Preserve, for 0 col". C: 224 promises of bookkeeping.
  E: Jiro was married and unfaithful 12 times; this is the "closest" tie. Verdict: **stop**.
- **Agil to Yui Abe.** H: "mended | friend: Of the promises Yui Abe made them, 45 were kept and 3 broken; the first break, on
  day 24, was over an exchange of Standing Bookcase for 187 col". E: the affair (Agil's bio: "Broke the marriage vow with Yui
  Abe, and told Sakura Yoshida so.") is the whole relationship. Verdict: **stop**.

### 1.8 Verdict counts (45 items)

| Verdict | Count |
|---|---|
| keep reading | 13 |
| skim | 19 |
| stop | 13 |

By group (keep/skim/stop): surfaces 1/3/1, deaths 2/2/1, chapters 0/4/1, lives 3/3/4, outings and companies 1/2/2, battles
3/2/0, ties 3/3/4. Retell test passes for 7 of 10 lives.

## 2. The 25 worst remaining defects, ranked

Quote, where, count (r3 dump: world / floors / library lines), what is wrong, fix, owner.

1. **A field boss is the floor's lord, and a solo kill is a company.** `The fall of the floor's lord at Queen Spider Cave`
   (chapter title, world `06`, floor-3 `03`, plus the "Read next" masthead; also `...at Bullbous Den` on floor 2);
   `The fight was over, and Kaede Yamamoto was the one standing closest at the end. The floor's lord was dead, and the last
   blow was Kaede Yamamoto's.` (fight sheets `e11262`, `e5927`, and two player sheets); `Went in with the company that
   brought down Nephila Regina, the lord of floor 3.` (Kaede Yamamoto's bio and sheet); `Was among the company that brought
   down Bullbous Bow on floor 2.` (Sho Nakamura). Counts: 4 titles, 4 fight lines, 3 `lord of floor` lines. False: the
   expeditions page calls both "the field boss" and the floor-3 tab names Nerius The Evil Treant as floor 3's boss; both
   kills were solo. Fix: field boss vs floor boss and the number who went come from the same record the front page already
   reads ("alone"). Owner: telling-pack sentence.
2. **The most extraordinary events of the run are told with no why and no feeling.** `Kaede Yamamoto brought down Nephila
   Regina at Queen Spider Cave alone and took Regina Fang Blade. Nobody was lost taking it.` (front page, chapter, 14
   `alone and took` lines; 21 `Nobody was lost taking it`, the tautology after "alone"). The raid sheet holds the why: `called
   the first march on Nephila Regina on day 51, after 13 calls that mustered nobody. 1 answered at Dessel: Kaede
   Yamamoto.`, plus 467 HP lost, a ruined knee and 18,240 col. Fix: "Nobody answered Kaede Yamamoto's thirteen calls, so Kaede
   Yamamoto went in alone on day 51 and came out with a ruined knee and 18,240 col." Owner: episodes/grouping; telling-pack
   sentence.
3. **Every death's "Why" is the death again.** `Why Earlier that day, Hayato Yamamoto did not see the pit at Throne Approach,
   and was killed by it.`; `Why Earlier that day, Tatsuya Yoshida fought at Elf Frontier.` (r5); `Why Earlier that day,
   Emiko Ito, Jiro Inoue, and Haruto Watanabe stepped through the door to Illfang the Kobold Lord at Illfang's Chamber.`
   14 chapter lines (world 3), and on every death sheet `Why there | They came to Spider Glade on day 54, 09:13. They had
   set out to scout the way to the boss on day 54, 08:58 ().` (14 of 14, `()` is a `(?)` link; 18 `had set out to`
   library lines). Wrong: restates the setting; the recorded reasons (the sixth call on Illfang came after 95 calls that mustered nobody; "call a raid on the boss" scored
   +149) sit under the sheet's score tables and the raid sheet. Fix: lead with the reason ("They had joined the tenth call on Illfang"). Owner:
   motive/why; episodes/grouping.
4. **One accusation sentence, one quote, everywhere.** `Shigeru Ikeda accused Jiro Kobayashi of an affair with Keiko Yamazaki,
   to their face: "You and Keiko Yamazaki. I know."` 58 `to their face` lines (4 of the 15 front-page items); the quote is a template of the two names, so no accusation sounds like a person. Fix: show
   what was answered ("It is not true"), what it cost, once per chapter. Owner: telling-pack sentence; storylets.
5. **Thefts are always 20 col and still lead the front page.** `Sakura Yoshida stole 20 col from Lisbeth at Town of
   Beginnings. It was one of six like it, from day 1 to day 6.` 45 lines (100% of thefts are exactly 20 col; r5: 101 of 101;
   r1: 36 of 36). Two of the top ten items are thefts ("Yuki Yamamoto saw Mio Yamaguchi with goods taken from Kibaou" is the third strand) and "Kaede Ikeda and Yuna Kato stole 20 col from Asuna" is in the second block.
   Wrong: a flat world fact promoted by the page's own ranking; it also tells the same minor fact in the Thefts table
   ("took 20 col | unseen | 3 accounts later") and the chapter "Mio Yamaguchi, caught thieving". Fix: rank by consequence
   (not on the front page unless the victim or amount is unusual); sim: vary the take. Owner: sim record missing; episodes
   /grouping.
6. **Epitaphs are three templates.** `They are remembered for this: Lost a fight they had the upper hand in, in Hornet
   Cave.` (4 of 14 deaths; 23 sheets), `Missed the clear of the floor, though their heart was set on it.` (2 of 14; 35 lines,
   twice in one life for Kirito, Takumi Suzuki), `Mourned Emiko Ito, Sota Suzuki, Yuki Tanaka and one more.` (Hayato
   Yamamoto's epitaph), `Was left on the ground in Illfang's Chamber when Diavel and Lind ran, twice in all.` (8 `twice in
   all`; "twice" of what?), `Was left on the ground ... Their nerve eased there, with the fight.` (Mito, dying). Fix:
   pick the one fact of the death, drop "twice in all", never say "eased" over a death. Owner: lives/ties; telling-pack
   sentence.
7. **Lives close with bookkeeping, and the middle is two formulas.** 31 of 31 bios end with `Traded words and goods in Town
   of Beginnings, chiefly with Kibaou: 4 bargains struck.` / `Their conversation was in Taran, and it was mostly Diavel.`
   / `Besides these, they were let down 26 times.` (81 `bargains struck`, 32 `chiefly with`, 38 `Besides these`). The
   middle: `Turned away proposals from Riku Suzuki, Haruto Suzuki, Takumi Takahashi, Aoi Ishikawa and Jiro Kobayashi, several in
   all, each citing a promise already broken.` (30 lines; "a promise" is the vague referent the style bans) and
   `Mourned Sota Suzuki and Shun Takahashi.` (177 lines; no tie, no cause, same pair in dozens of lives). Fix: end a life
   on its last turn; name the promise once or cut. Owner: lives/ties.
8. **False cause of death in a life.** `Day 41 · Died in Throne Approach of a trap nobody saw.` (Shun Takahashi's bio and
   sheet) against the Monument `Shun Takahashi fell to a Lapis Winder in Throne Approach` and the outing log (the winder
   fight, the last Field Medkit). The trap is Hayato Yamamoto's. Owner: lives/ties.
9. **Time runs backwards.** `Day 37: Kaede Abe learned of Ayaka Yamaguchi's affair with Daichi Sato on day 39.` / `Day 44: Rin
   Kato learned of Kaede Abe's affair with Daichi Sato on day 45.` (5 lines) / `Day 57: Dale learned of Yuna
   Yamamoto's affair with Mio Yamaguchi on day 58.` Wrong: one learns after the fact; the "on day N" is the act date and
   reads as the learn date. Fix: "learned that it had happened on day 45" or drop the date. Owner: telling-pack sentence.
10. **Chapters are bags that share a name.** "Jiro Kobayashi accused" carries `Mio Takahashi sold Hayato Takahashi word of where
    a small wonder may be seen for 12 col.`, a five-line book loan (`It happened again two hours later`), four `became a
    meal to remember`, and `Haruto Suzuki taught Daichi Yamamoto to make Sleepy Pear Preserve`. "Mio Yamaguchi, caught
    thieving" holds four trap lines and a band founding. Titles also name only the accused ("Kaede Abe accused"), not the
    turn. Fix: keep what shares the cause; title the turn ("Eight accusations in four days"). Owner: episodes/grouping.
11. **One loan is five lines.** `Haruto Suzuki promised Shun Tanaka the loan of Small Beer and Better ... under Cardinal's
    witness. It happened again two hours later.` then `kept their sworn word` (x2), `lent`, `gave back`, each with `It
    happened again two hours later` (10 lines, 5 in one chapter). The floor-3 front page prints both
    `Dynamm and Issin sat down together ... and chose to put it behind them.` and `Issin and Dynamm sat down together ...`
    back to back (the notable events page also lists `Hoops and Hinges lay where Hina Sato fell at South Pasture` twice in
    one section). Fix: one beat per mirrored event. Owner: episodes/grouping.
12. **"Under Cardinal's witness" and the commitment ledger.** `Tatsuya Matsumoto promised Shigeru Ikeda a meal of Barley Gruel at
    Town of Beginnings by day 33, under Cardinal's witness.` 2,353 lines (6 on the world tabs: chapters), and
    `kept their sworn word` / `broke their word to ... on a place in a party` (2,976 `a place in a party`). The system's name
    is unexplained jargon and the promises are a ledger no one asked for. Fix: leave the witness to the chip; speak the
    promise only if it breaks or matters. Owner: telling-pack sentence.
13. **Mood labels instead of moods.** `Ayaka Yamaguchi broke under strain three times, on days 37, 47 and 49. The last straw:
    betrayed. What it left: resentful, irritable, bad dreams and two others.` and the death-scene filler `Schmitt broke under
    strain at Throne Approach. The last straw: dark. What it left: Shaking hand.` 1,367 `broke under strain` lines and 1,518
    `The last straw` (`Shaking hand` 311, `Off food` 247). The style note names this ("Broke under friend died"). In a
    death chapter, 2 or 3 of the 6 to 10 "other things" are these. Fix: one plain sentence ("Schmitt, who was there, could
    not eat for days") for the one that matters. Owner: telling-pack sentence.
14. **Chips repeat or contradict the sentence.** `...Victory]  [Raid on Illfang the Kobold Lord · boss fell]` (41 lines carry
    two chips that say what the sentence said); `Agil and Thinker won from behind at Throne Approach.` under `[Agil alone ·
    turned back]`; `Kibaou: Went out alone ... came back from Sanctum Stair ... the better for it ...Kibaou alone · turned
    back` (3 entries); `[Raid on Illfang the Kobold Lord · came home]` on the Records row for a death. Fix: one chip, true
    to the text. Owner: sheet layout/links.
15. **A march that lost a life "came home".** `A raid of 3 went in. Out on the raid against Illfang the Kobold Lord, led by Emiko
    Ito, as far as East Hills: nothing came of it.  [... came home]` (floor-1 expeditions) and the outing sheets `x3971`,
    `x4379` ("came home, having got as far as East Hills") for the marches that lost Emiko Ito and Sota Suzuki in Illfang's
    Chamber. False. Also `after 95 calls that mustered nobody` (21 `calls that mustered nobody` lines) and `14,400 col
    col` (4). Owner: telling-pack sentence; sim record missing (the furthest place reached).
16. **Death sheet opens on a score ledger whose columns contradict the story.** 14 rows of `day 54, 02:58 | travel to
    Throne Approach | scout the way to the boss | look for new ground to train on 2500 | +2153`; the "choice" says `On the
    morning of day 54, Koharu Mori had 5 courses open` yet the course changes four times that day; the "scores" table prints
    `look for where tempering materials are found shut out | 3454` above a chosen course at 2500 (`shut out` 42 lines); 44
    `nothing else open` rows; `Ahead by −110`. Fix: one sentence of choice, the table behind a disclosure; drop rows with no
    alternative. Owner: sheet layout.
17. **The death sheet's own labels.** `The fight | Kept blow by blow: The outing they were on:  [Fatal battle · Storm Hornet ×3
    · Defeated]` (8 sheets; 6 more say `The outing they were on:` alone); `Koharu Mori alone ... Danger believed | That Spider
    Glade was level 4, and they were sure of it; it was level 4.` (11 of 11 sheets with a danger line say the person was sure and right,
    which is not a reason). Owner: sheet layout.
18. **Outings are ledgers.** `Day 0 · 22:05 | Met Frenzy Boar ×1 at West Field and won: 13 HP lost, 618 XP, 29 col.` five per
    sheet; `Reached West Field, where one of them had never stood.`; `(2 in the same minute)` (63 lines); `walked away from
    the party` (107 lines, still on 3 of 22 solo sheets, three times on Ren Kobayashi's); the empty `Nerve | 0/100 | | 0/100 |
    +0 | −0` table. Fix: one line per outing and the one thing found. Owner: episodes/grouping; sheet layout.
19. **Companies say nothing about the company.** `Sora Tanaka and Mei Mori ... hunted together 6 times, most often at West Field
    and won 4 fights. The one fight kept was against a Forest Elf Scout, and 1,045 col came of them.` ("them": the scout? the
    pair?); `Ren Yamada and Noriko Watanabe hunted together 44 times ... won 41 fights`; 7 `its sheet` (world), 16 (floors);
    `Sota Kobayashi named Hayato Hayashi their heir on day 36.` Fix: a quarry, a take, a bond. Owner: episodes/grouping;
    telling-pack sentence.
20. **Ties are promise accounting with undefined labels.** `rival | friend`, `mended | friend` (167 and 157 lines), `Of the promises
    Riku Suzuki made them, 208 were kept and 16 broken; the first break, on day 24, was over a lesson in making Sleepy Pear
    Preserve, for 0 col`. The affair that is the actual tie (Agil/Yui Abe; Kaede Ikeda/Daichi Ishikawa; Grimlock/Griselda)
    is not on the tie. Fix: define or drop the label; say the deed that mattered. Owner: lives/ties.
21. **Callbacks left on the table.** Sasha accused Sota Suzuki of an affair with Ren Sasaki on day 17 and confided in him on
    day 18 (floor-1 gazette); he died on day 18; his chapter, the Monument and her bio say neither. Hayato "took up Shun
    Takahashi's Recruit's Practice Spear" and died in the same minute. Hina Sato's widower and her lover both mourned her and
    the lover inherited her bed (sheet `d40`), told as three separate facts. Owner: storylets; episodes/grouping.
22. **The best content is orphaned.** 33 small wonders ("A thyme-scented sleeve, found by Mei Suzuki") appear only on their
    own tab (heading `Day 1 |` is separated from the title) and one place sheet line; no life, outing or front page cites
    one (0 in Mei Suzuki's bio and sheet, though her sheet says she was first to hold the fact). Owner: sheet layout/links;
    lives/ties.
23. **Vague referents persist.** `Yuki Yamamoto saw Mio Yamaguchi with goods taken from Kibaou on day 0, after the theft on day
    0.` (5; the 20 col is known), `another person's goods` (24; the style names it), `said in front of Harry One and
    Kunimittz what they had meant to keep` (7), `Daiki Matsumoto sold goods for 900 col`, `privately forgave one answered
    accusation` (37), `prevailed over Lapis Winder in a hunt for col and steel` (101) and `won from behind` (38; behind what?).
    Owner: telling-pack sentence.
24. **Expeditions headings and numbers collide.** `The furthest down: level 3 of floor 3 ... came back from Sanctum Stair, level 3
    of the labyrinth` (three entries, one place, three people); `In Illfang's Chamber, level 3 of the labyrinth` (47
    `of the labyrinth`); `The boss fell to a raid of 1.` (3); `The richest: 18,240 col` is the solo kill. Owner: telling-pack
    sentence.
25. **Overview and Records are single lines.** `200 players began ... 186 of them were still alive.` and `14 people died in this
    stretch.` carry no name or turn; floor 3 is missing from the Overview and from the Ending
    (`The world remained uncleared`). Owner: episodes/grouping; telling-pack sentence.

## 3. What is genuinely good and must be preserved

- The Small Wonders page: 33 entries, two sentences each ("The baker whistles back": "A child whistles three uncertain notes
  outside the ovens. From inside, a baker answers with the missing fourth."). Nothing else in the dump is as delightful.
- The town's place sheet: "It stands where it does because of gravel. The rise beside the mere is the only dry footing on the
  western side of the floor ..." (Town of Beginnings).
- The battle narrator: "Hina Sato tried 29 times to get clear and was headed off every time."; "Fear had gone from Jiro Inoue
  to Emiko Ito like fire along a rope."; "Emiko Ito and Jiro Inoue had been friends before the fight; that was who was
  watching."; "Coper had left the dark elf skirmisher short a limb and with a reason. The reason turned out to be enough.";
  "Asuna had struck last. Whatever the Kobold Lord had kept in that room belonged to the company now, and nobody there would
  forget whose hand had done it."; "Everyone in the room knew what the last blow was worth."
- Contrast built from two recorded facts: Records' "Nobody died for 15 days. Then Emiko Ito did, on day 16"; Diavel, Haruto
  Watanabe and Shigeru Hayashi's ties, "They ran and left Sota Suzuki on the ground, day 18."; Mito's epitaph-in-two-words
  "Named Asuna heir, and Asuna came into what was left."
- Grief lines backed by a record: "Jiro Inoue stood over their friend Emiko Ito, and for a while said nothing."; "Keiko Sasaki
  stood over Noriko Yoshida, whom they had married, and for a while said nothing." (r5).
- Compact lives with an arc: Sasha (married day 12, "6 days after the wedding, and they were widowed", remarried day 51),
  Shun Takahashi, Kaede Ikeda ("Daichi Ishikawa broke the vow with Yui Shimizu that same day").
- Death chapter spine: "How Three went in. The lord changed its fighting form. Diavel and Lind ran and left them on the
  ground."; the Monument's grouped line ("Illfang's Chamber took three of them ...").
- Raid companies compression: "Ten marches were mustered on Illfang ...; seven never set out. The tenth march, Mito's, took
  it."
- A why that answers: "Sakura Yoshida is light-fingered and lifts things when the hand can go unseen, for the having of them.
  Nobody was watching in Town of Beginnings." (23 sheets); Sho Nakamura's "had been after the boss's fall since day 22."

## 4. The three changes that would most increase delight

1. **Tell the solo boss kills, the failed marches and the widow as the spine of the run.** The record already holds "13 calls
   that mustered nobody", "1 answered: Kaede Yamamoto", the ruined knee, the 18,240 col, Sasha's day-17 accusation and
   day-18 loss, Hayato taking up Shun's spear. Lead the front page with them, in true terms (field boss, alone), and give
   each a felt clause from the record (defects 1, 2, 21).
2. **Make "why" the first line of every death and accusation.** Replace the restating "Why Earlier that day ..." with the
   recorded reason, and put the score ledger behind a disclosure (defects 3, 16, 17).
3. **Cut the bookkeeping: tails of lives, promise accounts in ties, "Cardinal's witness", mood-label pairs, 20-col thefts**
   so that the front page, lives and ties carry only the turn (defects 4, 5, 7, 12, 13, 20).

# Part 2: comparison with reader 1

Reader 1 read `runs/ref17/r3`; this read is `runs/ref19/r3` (same seed and size; the world differs in detail but the same
people and events recur, for example Sota Suzuki, Shun Takahashi, Koharu Mori, Akari Yamazaki). Counts are r3 dump line
counts, now against the count reader 1 reports.

## 5. Verdict counts, now against reader 1

| Verdict | Reader 1 (45) | Reader 2 (45) |
|---|---|---|
| keep reading | 9 | 13 |
| skim | 23 | 19 |
| stop | 13 | 13 |

Movement: surfaces 1/3/1 -> 1/3/1; deaths 1/3/1 -> 2/2/1; chapters 0/1/4 -> 0/4/1; lives 2/6/2 -> 3/3/4; outings and
companies 0/3/2 -> 1/2/2; battles 3/2/0 -> 3/2/0; ties 2/5/3 -> 3/3/4. The gain is in chapters (four former stops are now
skims after folding), deaths and the raid list. The lives improved at the top (three keeps, all built on a marriage) but the bottom half (five items)
is still four stops and a skim, and the retell test is 7 of 10 (reader 1 reported only its three battles, Mito, Shun Takahashi, Akari
Yamazaki and Sasha). Reader 1 read different items, so the counts are a rough, not a paired, comparison.

## 6. Reader 1's 25 defects

Status key: fixed (the quoted text or pattern is gone and what replaced it is true), partly fixed, unchanged, worse.

1. **Why is empty.** Reader 1: 4,849 of 4,935 why sheets (98%) open with "No reason for this is recorded". Now: 0 of 3,841 do;
   every sheet opens with a `recorded` or `worked out again` line, and thefts answer ("Sakura Yoshida is light-fingered and lifts
   things when the hand can go unseen, for the having of them. recorded / Nobody was watching in Town of Beginnings."; 23
   `light-fingered` sheets). But most are echoes ("Earlier that day, Diavel's stress rose to 32 of 100 ..., from this: friend
   died.") and only 112 sheets contain a `Because`; the accusation's why is a non-trigger: `Kaito Mori and Akira Matsumoto
   had shared a private hour on day 10. recorded` under `Kaito Mori accused Akira Matsumoto of an affair with Issin`.
   **Partly fixed.**
2. **False front-page roster and wrong lead.** Reader 1: "Mito led the company ...; Asuna and Shigeru Hayashi stood beside
   them." Now: "Asuna struck the last blow and brought down Illfang the Kobold Lord at Illfang's Chamber, in the company Mito led.
   Mito fell in the room; Shigeru Hayashi ran; Asuna took Coat of Midnight." and it is the first line. **Fixed.**
3. **Tautological "Why".** Reader 1: 13 `Why ... had set out to` lines (3 world, 9 floors, 13 library). Now: `Why Earlier that day,
   Emiko Ito, Jiro Inoue, and Haruto Watanabe stepped through the door to Illfang the Kobold Lord at Illfang's Chamber.`; 14
   chapter `Why ` rows (world 4, floors 10) and 18 `had set out to` library lines. New
   words, same restating. **Unchanged.**
4. **One event repeated 22 times.** Reader 1: 22 of 53 lines in "Jiro Kobayashi accused", 703 `broke under strain` library
   lines. Now: the chapter holds one line, "Shigeru Ikeda broke under strain ten times, from day 32 to day 59. The last straw:
   betrayed. What it left: resentful, gambled, irritable and seven others." (35 lines, down from 53). But the library has 1,342
   `broke under strain` lines (1,065 why-sheet, 277 way-of-life) against 703, 1,518 `The last straw`. **Partly fixed.**
5. **Mirrored double with a repeat marker.** Reader 1: `...to Shun Tanaka at Town of Beginnings. It happened twice, on day
   44.` (6 world, 13 floor). Now: `Haruto Suzuki lent Small Beer and Better to Shun Tanaka at Town of Beginnings. It happened again
   two hours later.` still with its four siblings (promise, two "kept their sworn word", return) in one chapter; 10 lines, 2
   files; `It happened N times, on day N` 7 world, 7 floors. The marker is better worded; the mirrored events are not folded.
   **Partly fixed.**
6. **"With it" and the unexplained quote.** Reader 1: `faced Jiro Kobayashi with it: "You and Keiko Yamazaki. I know."` (10 world,
   20 floors). Now: `Shigeru Ikeda accused Jiro Kobayashi of an affair with Keiko Yamazaki, to their face: "You and Keiko
   Yamazaki. I know."` and `with it` is gone. (The quote is now the template of defect 4 above, 58 lines.) **Fixed.**
7. **"Company" on a solo death.** Reader 1: `Mei Ikeda's company lost a fight after having the upper hand at Rootway.` (9 floors, 29 library).
   Now: 0 `company lost a fight`; the chapter reads "Mei Ikeda alone" / `How Mei Ikeda met it alone.` (r5 still has two death
   sheets that say `Nobody: they were alone.` beside "party of 2"). **Fixed.**
8. **Lives lead with trivia and skip the marriage and widowhood.** Reader 1: Sasha opens "Business in Town of Beginnings meant ...:
   one bargain struck." Now: Sasha: "Day 12 · Married Sota Suzuki ... Day 18 · Sota Suzuki died on day 18, 6 days after the wedding, and they
   were widowed ... Day 51 · Married Hayato Hayashi"; Sota's Monument row says `They had been married to Sasha since day 12.`
   **Fixed.** (Trivia moved to the tail, see new defect 3.)
9. **"It took them" for death and for a graze.** Reader 1: 11 world, 14 floor, 49 library lines. Now: 0 lines. "Yuki Tanaka did
   not see the dart trap at Horned Gallery, and was killed by it, at 08:30 on day 35." vs "... came through it with a
   scratch." **Fixed.**
10. **Nonsense battle lines.** Reader 1: `one head and two eyes` (33 lines, 15 sheets), `had made what it was` (3 sheets), `the head gone` (8 in 7).
    Now: 0 / 1 (`Lind carried a Recruit's Practice Sabre that Kuradeel had made what it was.`) / 0; injuries read "The Kobold Lord carried six
    earlier injuries into the fight, among them the tail, the torso, the left leg and two more." **Fixed** (one residue).
11. **Wrong label.** Reader 1: `A comeback:` over a one-sided fight (10), `A rout:` with a runner holding the field (6). Now: 0 `A comeback`;
    8 `A rout` lines in 4 sheets, still over a victory (`A rout: Asuna, Mito and Shigeru Hayashi against the Kobold Lord and the kobold
    sentinel; Mito, the Kobold Lord and the kobold sentinel fell, and Asuna held the field`); the runner no longer holds the field.
    **Partly fixed.**
12. **Contradictory or templated log lines.** Reader 1: `Seven blows came and went ... and none told.` (7), `timed like all the others` (6),
    `The room went dark for` (14), `could see nothing now` (12). Now: 0 / 3 / 3 / 4. **Fixed.**
13. **"Worth the walk" is back.** Reader 1: 12 lines in 9 outing sheets. Now: 0; finds are named ("Misaki Takahashi found a water nobody had
    shown them: The Amber Pool, at Hidden Hollow"; "Godfree found the Rim at West Field"; "they found the Herd Shadow at South
    Pasture"). The small wonders are still not linked to anyone. **Fixed** (naming), see new defect 22.
14. **"Walked away from the party" for a solo.** Reader 1: 8 of 22 solo outing sheets, 71 lines in 28 sheets. Now: 3 of 22 solo sheets
    (Ren Kobayashi three times), 107 lines in 48 files overall (they include real parties). **Partly fixed.**
15. **HP "cost" and "turned back" mean nothing.** Reader 1: `Cost 1,120 HP` (3 world, 6 floors). Now: 0 `Cost 1`. `turned back` remains
    beside text that says the opposite: `Kibaou: Went out alone ... came back from Sanctum Stair, level 3 of the labyrinth, the
    better for it ...Kibaou alone · turned back` (3 expeditions entries). **Partly fixed.**
16. **Floor-boss contradictions.** Reader 1: Overview without floor 3; Bullbous Bow "lord of the floor" in the expeditions page. Now:
    expeditions say "the field boss was brought down" (fixed), but the chapter title `The fall of the floor's lord at Bullbous
    Den` (floor 2), `...at Queen Spider Cave` (world, floor 3, masthead), "The floor's lord was dead" (fights, 2 sheets +
    2 player sheets), "the lord of floor 3" (3) are false and the world Overview still has no floor 3. **Partly fixed** (one
    page of the original; the same error is now made on a second boss and in lives).
17. **Boss-fall formula.** Reader 1: `the boss bared a new blade in phase 1 ...` (4 world, 6 floors, 11 library). Now: 0; one line
    "Diavel, Kibaou, Taro Abe and one other had not been ready for Asterius The Taurus King: nobody knew how it fought, and it changed
    form three times." **Fixed.** (`had not been ready` 27 and `won from behind` 38 remain in the same chapters and
    contradict each other.)
18. **Ties name no deed and drop the one that matters.** Reader 1: `broke faith with them ... against the record` (371 and 193). Now: 0 `against
    the record`, 17 `broke faith`; ties lead with the spouse ("Sota Suzuki former spouse / Married on day 12; widowed on day 18.") and name
    the deed ("over a lesson in making Sleepy Pear Preserve, for 0 col"), but the deed is trivia and Kaede Ikeda's tie says only
    `Daichi Ishikawa spouse / Married on day 51.` **Partly fixed.**
19. **Same tail in every life.** Reader 1: `Besides these, they were let down 17 times ...` in 205 of 205 lives, `other turns as heavy` in 187. Now: 38
    `Besides these`, 0 `other turns as heavy`; but 31 of 31 bios end in a trade or talk tail (`chiefly with Kibaou: 4 bargains struck`).
    **Partly fixed.**
20. **Spliced and malformed life lines.** Reader 1: `and because of that, the blows had taken less than fear took ...` spliced into a mourning line; `?` after
    life lines (173 of 200); `Their nerve eased there, with eating together.` Now: 0 `and because of that`; the `?` is still a `(?)`
    link on 13 death-sheet lines; the same splice now joins a fight to the grief line (`Mourned Daichi Yamada, Yuki Tanaka, Mio
    Takahashi and one more. In Queen Spider Cave, the fight was over ...`, 2 player sheets); `Their nerve eased` 22, `nerve eased
    there, with the fight` 11; `11,163 conversations` (1). **Partly fixed.**
21. **Death sheet junk.** Reader 1: `Kept blow by blow: The outing they were on:` (12), `They are remembered for this: Besides these ...` (5),
    `(?)` (13), `level 0` (3). Now: 8 (plus 6 half-label), 0, 13, 0 (the 101 `level 0` hits are gourmand/rambler lines). **Partly fixed.**
22. **Mourner wall includes the dead.** Reader 1: Shun Takahashi's "All 88 who mourned" lists Hayato Yamamoto. Now: "87 people mourned Shun
    Takahashi by day 44, among them Rin Inoue, their spouse since day 35, and Godfree and Rin Tanaka; 42 kept wakes." **Fixed.**
23. **Titles promise what the lines do not.** Reader 1: `What the dark cost Shun Kimura`, `Nanami Sasaki nearly lost`, `A band founded by Takumi Suzuki`,
    `[and 1 more kept fight without a sheet in this tab]` (1 world, 4 floors, 53 library). Now: "Shun Kimura wounded for good" (true, 3 lines),
    "Nanami Sasaki nearly died" (still 3 lines, no word on how she lived), "A band founded by Takumi Suzuki" is still a floor-1 title,
    "Mio Yamaguchi, caught thieving" has no catch; the bracket is gone (0). **Partly fixed.**
24. **List pages with no stakes.** Reader 1: 27 raid lines `The 12th call against Asterius ... which never set out`; companies naming no quarry. Now: raid
    page: "14 marches were mustered on Asterius The Taurus King, from day 34 to day 50; 13 never set out. The 14th march, Taro Abe's,
    took it."; companies: "Ren Yamada and Noriko Watanabe hunted together 44 times, most often at West Field and won 41 fights" with 7
    `its sheet` (world) / 16 (floors), unchanged. **Partly fixed.**
25. **Withheld referents.** Reader 1: `Griselda said that what was theirs should go to Grimlock.` (126), `Godfree moved out while others stayed.` (157),
    gazette `... waited: An evening in.` (54). Now: "Griselda named Grimlock their heir" style (companies, 63), `Days 1–25 | Godfree moved out.`, "Shigeru Ikeda waited for Riku
    Suzuki, who had promised an evening in and never came." (0 of the old three). **Fixed.** (New vague ones, see new defect 14.)

Tally: **fixed 11** (2, 6, 7, 8, 9, 10, 12, 13, 17, 22, 25), **partly fixed 13** (1, 4, 5, 11, 14, 15, 16, 18, 19, 20, 21, 23, 24),
**unchanged 1** (3), **worse 0**.

## 7. New defects not in reader 1

1. **Solo kills told as "the company", and a field boss as the floor's lord** (defect 1 above): reader 1 saw the Bullbous page only. New in
   lives and logs.
2. **False cause of death in a life**: `Day 41 · Died in Throne Approach of a trap nobody saw.` for Shun Takahashi (Lapis Winder).
3. **Lives now end on a trade/talk tail in 31 of 31 bios** (the old "Besides these" moved, not left).
4. **Time paradox**: `Day 37: Kaede Abe learned of Ayaka Yamaguchi's affair with Daichi Sato on day 39.` (5 lines).
5. **"under Cardinal's witness"** (2,353 lines; r1 822, r5 2,544) and the commitment ledger ("kept their sworn word", "a place in a party",
   2,976): unexplained system name, mass of promise bookkeeping.
6. **The accusation's why is the pair's shared hour**, not the trigger (11 such sheets).
7. **Epitaph nonsense**: `twice in all` (8), `Their nerve eased there, with the fight` on a man left to die (Mito), `Mourned Emiko Ito, Sota Suzuki,
   Yuki Tanaka and one more.` as Hayato Yamamoto's epitaph.
8. **Heir inherits after dying in the same minute**: `Hayato Yamamoto was left Recruit's Practice Spear +1, ...` (Shun's cost line),
   with the outing log showing Hayato picking up the spear and dying.
9. **A march that lost a life "came home" / "nothing came of it"** (floor-1 expeditions, outing sheets `x3971`, `x4379`).
10. **Duplicates**: `Dynamm and Issin sat down together ...` / `Issin and Dynamm sat down together ...` on the floor-3 front page;
    `Hoops and Hinges lay where Hina Sato fell` twice in one section; `col col` (4).
11. **Chips contradict the text**: `Agil and Thinker won from behind` under `[Agil alone · turned back]`; r5 `Companions | Nobody: they were
    alone.` under `[Grimlock's party of 2 · driven off]`.
12. **Death sheet score table**: `look for where tempering materials are found shut out | 3454` above a chosen 2500 (`shut out` 42);
    `Ahead by −110` on the chosen course; "5 courses open" when the course changes four times.
13. **Missed callbacks** (Sasha's day-17 accusation of Sota, Hayato and the spear, the widower and the lover both at Hina Sato's death).
14. **Vague referents that survived**: `another person's goods` (24), `what they had meant to keep` (7), `goods taken from Kibaou on day
    0, after the theft on day 0` (5), `prevailed over ... in a hunt for col and steel` (101), `won from behind` (38).
15. **Always exactly 20 col stolen** (45 lines; r5 101 of 101), promoted to three of ten front-page items.
16. **Fight sheet leaks the ledger**: `Taro Abe to Kibaou: focus on the Taurus King; regard 0‰, no effect.` (2) and `A grind:` over a death.
17. **The first sentence of Overview/Records unchanged and floor 3 absent** while its own tab names its boss, Nerius The Evil Treant.
18. **Small wonders unlinked from the finder** (33 wonders; zero references in the finder's life).

## 8. Are the defects specific to r3? r1 and r5 front pages and deaths

r1 (seed 1, 100 people, 30 days; 4 deaths) and r5 (seed 5, 200 people, 60 days; 17 deaths) were dumped with the same program.

- **Front pages are the same page.** r1: `Honoka Yamaguchi led the company that brought down Illfang the Kobold Lord ..., and struck the last
  blow.`; `Misaki Abe brought down Bullbous Bow at Bullbous Den alone and took Bullbous Horn Maul. Nobody was lost taking it.`; an
  accusation with the same quote (`"You and Kaito Yamada. I know."`); `Sota Hashimoto and Keiko Mori stole 20 col from Argo`;
  `Koharu Takahashi heard that Shun Mori and Hayato Yamada were having an affair. It was one of 41 like it, from day 16 to day 22.`
  r1 also has a duel ("Shigeru Nakamura and Sasamaru fought a duel to first blood ... the winner was Shigeru Nakamura.") that r3 lacks, and the
  line `Yuki Watanabe ended the infection Ducker carried, at Tolbana.` which is also Yuki Watanabe's death-sheet epitaph ("They are remembered
  for this: Ended an infection Ducker carried, in Tolbana.") for a man who died leading the clear. r5: four bosses (Illfang by Asuna in Haruto
  Inoue's company, Asterius, a solo Nephila Regina by Keiko Matsumoto, a solo Bullbous Bow by Rosalia), `Nishida saw Taro Ikeda with goods
  taken from Nishida on day 14, after the theft on day 14.`, 101 thefts of exactly 20 col.
- **Deaths.** r1: `Why Earlier that day, Koharu Abe fought at Hornet Cave.` / `How Koharu Abe met it alone.`; `Records ... [Raid on Illfang
  the Kobold Lord · came home]` for a row that is Diavel's death; the chapter holds `Daichi Yamada named Kibaou to have their place at the
  Forester's Spare Room when they were gone.` inside Yuki Watanabe's death. r5: `Why Earlier that day, Kota Ishikawa did not see the pit at
  Throne Approach, and was killed by it.`; `How Tatsuya Yoshida met it alone.` (it?); Yuna Suzuki's chapter says `Asuna and Haruto Inoue won
  from behind` though Haruto Inoue ran; `Hornet Cave took six of them, the first on day 17 and the last on day 55.` (a place that killed six
  people, 35% of the dead, and no chapter about it); Koharu Shimizu and Grimlock `They are remembered for this: Lost a fight they had the
  upper hand in`; `Companions | Nobody: they were alone.` under `[Grimlock's party of 2 · driven off]`.
- **Counts across the three dumps** (lines, r3 / r1 / r5): `though their heart was set on it` 41 / 17 / 46; `Lost a fight they had the
  upper hand in` 23 / 4 / 35; `each citing a promise already broken` 30 / 6 / 29; `under Cardinal's witness` 2,353 / 822 / 2,544;
  `to their face` 58 / 31 / 69; `stole 20 col` 45 / 36 / 101; `alone and took` 14 / 8 / 15; `Nobody was lost taking it` 21 / 8 / 22; `Besides
  these` 38 / 9 / 60; `mended` 157 / 60 / 159; `The floor's lord was dead` 4 / 0 / 2 (the r1 solo boss page is titled "The fall of the floor's
  lord" and says "floor 2"); `the company that brought down` 8 / 9 / 13; `Kept blow by blow` 8 / 4 / 6.
- **Conclusion.** The defects are not specific to r3; they scale with the run (r1 is half the size and half the count) and are the same
  templates. The ones that only show up in r3 are artefacts of what happened: the floor-3 solo kill, the 87-mourner double death, the
  Sasha/Sota story. The floor-boss falsehood appears in every run that has a solo field-boss kill (r1 has one, r5 two).
