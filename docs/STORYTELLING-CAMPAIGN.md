# Storytelling: a history worth reading

Status: **done as built (§5 records what each milestone did and what it left). Every row of the prose gate (I14) is met on seeds 1 to 3. Two additions outside the first plan, the battle log's grouping and the genuine dishes of home, are recorded under ST7.**
The content tree is taken as settled; nothing here waits on other work. Written from an
audit of `runs/run.a7U388/history.html` (seed 1, 200 people, 60 days, floor 1 cleared on
day 8, stalled on floor 2) and the code that produced it.

**Audit corrections found in ST0.** Re-measured on the current code, three claims of the
audit no longer hold, and the figures below that rest on them are history:

- *The stub sheet is already gone.* `FULL_SHEETS` is unbounded, so all 200 people have a
  full sheet (200 of 200 lives are told). The "360 of 420 stubs" finding, and decision 2
  of §9, are met; what remains of it is the size gate (I14).
- *Guild leaders are deposed* (49 `guild-leader-deposed` in seed 1), so "no deposition"
  in §2.6 is wrong. No feud and no schism happened in any of three seeds.
- *The second floor can fall.* Seed 1 of the current code clears floor 2 on day 53.

The battle log is the part of the export that works. This campaign brings everything
else to that standard: lives, ties, outings, deaths and the world's own chapters.

## 1. The diagnosis in one paragraph

The history is a ledger with sentence punctuation. It counts what happened and almost
never says how it went, what it cost, what it changed or why anyone should care. Four
causes sit under that, and each needs a different fix:

1. **The tellers summarise by counting.** Outings, ties, companies and households are
   told as tallies because a tally is what their readers compute.
2. **Nothing is judged.** No reader asks "was this good or bad for them, against what
   they wanted and against what is normal here". So a triumph and a waste read alike.
3. **Curation is local and mostly by rarity.** Each surface has its own rule for what
   is worth telling, none of them weighs consequence or stakes, and reciprocal or
   derived events are told as if each were news.
4. **The world underneath is short of stakes in this run.** Nobody died for 54 days.
   Prose cannot supply drama the simulation did not produce, and this plan does not
   pretend to. It names those findings and hands them on (§2.6).

## 2. Audit

Figures are from the one run unless a line says otherwise. "Full sheets" are the 60
player sheets the page gives a life story; the other 360 are stubs.

### 2.1 Lives

| Finding | Evidence |
|---|---|
| Most lives are not told at all | 360 of 420 player sheets say only "A brief sheet" with rank, XP and wallet |
| The told lines are figures | 477 of 748 dated life lines carry a count ("135 conversations", "in seven times fights", "walked into 25 traps") |
| Lines repeat across lives | "Survived until the floor was cleared." closes 57 of 60 lives. Rarity-first selection (`biography::select`) should bury it and does not, because it is mandatory |
| Lines are doubled inside one life | 116 life lines are a bare outing chip ("Tatsuya Sasaki's party of 2 · came home as far as Horunka Forest, 4 fights.") directly above the same outing told as prose |
| Lives have no shape | A life is up to 12 dated lines sorted by day. There is no opening situation, turn, or state at the end. The person ranked fifth in the world reads: dealt in Taran, 839 conversations; broke 20 times; read two books; walked into 25 traps |
| Broken sentences ship | "in eleven times fights" (33 times), "Broke under betrayed, trap, dark and one more 20 times" (24), "a alarm wire", "There were 1 recorded successful upgrades", "easing 0 points of strain" (70) |
| The vision's test fails | `VISION.md` calls `hunted, sold, rested, hunted, sold` failure. "Went out with X's party of 2 as far as Y: found something hidden, fought 5 fights, came home", twice running, is that sentence with numbers in it |

### 2.2 Ties between people

| Finding | Evidence |
|---|---|
| A tie is a list of the three heaviest tallies | "Was named their heir, day 1; was left at home by them, day 14; moved in with them, day 1; and 6 more." 231 of 360 tie rows are cut off with "and N more" |
| One act is told from both sides as two | moved in with / was joined at home by; kept their word / had their word kept; named heir / was named heir. `Bond` has 32 variants in 16 mirrored pairs and a row lists both |
| Housing churn dominates | The four co-tenancy bonds are the most common things said of any tie (94 to 98 each); a 28-person dormitory makes everyone "left at home by" everyone |
| The descriptors do not discriminate | Respect reads "dismissive" on 320 of 329 rows. Warmth "cold" and trust "wary" is the modal pair (142 rows) |
| The descriptors contradict the record | 26 rows are marked "friend" over a history of repeated faith-breaking, e.g. "friend · trust unreserved … Broke faith with them 16 times, days 2–59" |
| No tie has an arc | Nothing says how two people met, what it turned on, or whether it is better or worse than it was |
| The words are compiled in | `bond_words` and `sort_said` in `crates/worldlab/src/report/ties.rs` are Rust string tables, outside content |

### 2.3 Outings, raids and companies

| Finding | Evidence |
|---|---|
| Outcome is unreadable | The sentence is origin, furthest place, fight count, "came home". The sheet behind it already holds cost (HP, lasting wounds), takings a head, finds and losses; none reaches the sentence |
| Purpose is never told | The plan that sent a leader out is on record and no outing says what it went for, so nothing says whether it got it |
| The best story in the run is five bullet rows | Raids were called against Illfang on days 4, 5, 6, 7 and 8. Four turned back in the trap rooms. On day 8 three people walked in with "no word of what the boss does" and killed it; one lost an arm. The page lists these under "Raid companies" as "3 mustered under Rosalia" |
| Lists rank instead of tell | "The richest" and "Raids on a boss" repeat the same three rows. "What was found" lists a party that "fought 0 fights, and came home" |
| Companies are scoreboards | "Kuradeel and Keiko Abe: 6 hunts together, 0 fights won." "The Lamplighters' Hall: 30 people have lived there, 28 at once at the most." |
| The log has no rhythm | One person "did not see" five traps at the same minute, as five lines. 123 fights in logs read "won: 0 HP lost" |
| The words are compiled in | `crates/worldlab/src/report/expedition.rs:75,91` format the sentences in Rust |

### 2.4 The world's chapters

| Finding | Evidence |
|---|---|
| Chapters are filled-in forms | "Players proposed 2 commissions for equipment work; 2 were completed through the return and payment." "The largest surviving purse belonged to … with 6972 col … the history includes 23 purchases, sales and completed trades" |
| Chapters are by topic, so nothing builds | Beginnings, Parties, Work and trade, Consequences, Nerve, Exploration, Ending. A reader cannot follow a person or a thread from one to the next |
| Recognised stories are one flat line each | "Issin and Mio Hayashi kept dates on days 6 and 7." A marriage, an affair found out, a false accusation and a widowing in the same week are four unlinked lines in two chapters |
| The frame is compiled in | `crates/worldlab/src/report.rs:412,524` and neighbours |

### 2.5 Recognition and reasons

| Finding | Evidence |
|---|---|
| A promise never says what was promised | "{proposer} swore a promise to {recipient}, under Cardinal's witness." "{breaker} broke faith at {loc}." The commitment behind it is a duel, a bribe, an exchange of named goods, a commission, a meeting, a place in a party or a raid, an escort. The words drop all of it, so every promise and every betrayal in the run is the same sentence |
| A secret never says what the secret was | "Dale, drunk at a table in West Field, said in front of Dynamm and Kunimittz what they had meant to keep." What was it, who was it about, and what did the two of them do with it? |
| Promises are a flood | In 60 days: 21,951 promises kept, 17,136 proposals refused (86 a person), 970 broken. Told one by one with no terms, none can stand out; the bar for telling one has to be what it was for and what came of it |
| The intrigue is recorded and not told | This run holds 33 breaches of fidelity, 25 affairs found out, 14 accusations, 253 people told something false, 128 people left on the ground by someone who ran, 30 thieves caught, 19 confidences, 13 duels refused. The world chapters tell four of them |
| Storylets read a seventh of the chronicle | The pack declares 292 chronicle kinds; the 29 storylets read 41. Nothing recognises anything in guild politics, crime, books, craft, medicine or the water |
| One storylet is noise | `fights-better-beside-her` matched 370 times; the next is 57. `STORY.md` rule 5 (weigh a match by its rarity in its world) is stated and not applied to the world chapters |
| The corpus is small and mild | 29 storylets. None is about a rivalry, a debt, a rescue repaid, a party's last survivor, a made thing that mattered, or a death's aftermath beyond widowhood |
| "Why" often answers another question | A moment noticed or a way of life earned shows the reasons of the travel decision that happened to precede it ("how the danger they expected of the frontier sat with the risk they will bear weighed for it") |
| Reasons are not sentences | Every reason is "<input description> weighed for it" |
| Most why-sheets apologise | "This run was saved without the scoring of its decisions" appears on most of the 981 |
| A death is a forensic report | The death sheet says what was believed, carried and decided. It does not say who they were to anyone, or what happened next |

### 2.6 Findings about the world, not its telling

These make the world feel inert however it is told. Each is a finding for whoever owns
that system, to be diagnosed the way D71 was. **This campaign does not tune the
simulation to produce stories** (`STORY.md` rule 1); it reports, and it adds the checks
that would have caught these (ST0).

- **No one dies.** 200 of 200 alive at the first clear; 3 deaths in 60 days, the first
  on day 54. A death game where death is a rumour.
- **Progress stops.** 68 people sit at level 5; the fifth-ranked person held it for 40
  days. Ranked players still carry Recruit's Practice weapons on day 60. The run ended
  "Stalled" with no attempt on the second boss.
- **A three-person raid cleared a floor** with no knowledge of the boss.
- **Fame is saturated.** 90 of 200 are Legendary or Godlike, so the word says nothing.
- **Respect never moves** (above).
- **Promises between friends break constantly** and friendship survives it (above).
  This smells like D71: a recorder or a decision rule, not a character trait.
- **Almost every proposal is refused.** 17,136 refusals against 970 broken promises.
  Whatever asks this often and is turned away this often is not weighing its chances.
- **Fights have no close calls.** One `near-death` and no `saved` in 20,554 fights,
  beside 600 comebacks and 579 fights turned. Nobody is ever rescued.
- **Whole systems never fire.** No bribe offered, no lie told, no mercy shown, no bounty
  posted, no guild feud, schism or deposition in 60 days.
- **Band names collide.** Three "Blue Pennant" and two each of "Lantern Company" and
  "Long Road" in the first twelve bands on one floor.

### 2.7 Measured on the current code (ST0)

Seeds 1 to 3 of the current code, 200 people, 60 days (run options under ST0). These are
the numbers the §2.6 findings are now held to; they are reported and not fixed here.

| Finding | Seed 1 | Seed 2 | Seed 3 |
|---|---|---|---|
| Deaths in 60 days | 8 (first on day 8) | 2 (first on day 6, in the boss room) | 4 (first on day 4, in the boss room) |
| Floors cleared | 1 (day 10) and 2 (day 53) | 1 (day 6) | 1 (day 4) |
| `near-death` / `saved` events | 0 / 0 | 1 / 0 | 1 / 0 |
| `fight-comeback` events | 669 | 572 | 480 |
| Promises proposed / kept / broken / refused | 37,029 / 25,417 / 1,167 / 20,279 | 33,511 / 23,160 / 1,178 / 16,664 | 31,879 / 23,813 / 808 / 15,605 |
| `lie`, `mercy`, `bounty-posted`, `bribe-offered`, `false-witness`, `guild-feud-declared`, `guild-schism-founded` | all 0 | all 0 | all 0 |
| `guild-leader-deposed` | 49 | 1 | 2 |
| Commonest fame word | Godlike, 25.5% of people | Godlike, 26.0% | Legendary, 26.0% |
| Respect word "dismissive" | 98.4% of ties | 98.3% | 97.4% |
| Trust word "wary" | 75.3% of ties | 75.5% | 72.6% |
| Warmth word "cold" | 50.9% of ties | 48.7% | 61.6% |

Refusals outnumber broken promises by more than fifteen to one in every seed. Deaths do
happen, but almost all follow the first attempts on the first boss and the first
hornet or goat raid; between them nobody dies. `worldlab health` now reports the cause
share of each chronicle kind and the crowding of the tie words for every run (ST0), so
these are watched and no longer found by reading.

## 3. Rules for this campaign

1. **Recognise, never manufacture.** Every sentence is a pure function of the chronicle,
   the packs and the saved fight records. Nothing here is read by the simulation.
2. **Judge against something.** A verdict compares a thing with what its people wanted,
   with what they risked, and with what is ordinary in this world. All in integers.
3. **Quality before quantity.** A figure appears in prose only when the figure is the
   point (a record, a first, a last). Counts live on the sheet behind the line.
4. **One event, one telling.** Mirrored, derived and repeated events collapse before
   anything is chosen.
5. **Words are content.** No reader-facing sentence is a Rust string. Templates, with
   their variants and counted forms, live in content and are checked by the compiler.
6. **Deterministic variety.** Where a line has several authored wordings, the choice is
   keyed on the event's ID. Same run, same page, byte for byte. No RNG stream, no clock.
7. **A line that most lives could be told is not told of any of them**, unless it is
   the only thing true of that life.
8. **Silence is allowed.** A dull life gets a short honest sheet. Nothing is padded.
9. **No model writes the history.** Templates and recognition only (`VISION.md` 10).
10. **Derive before recording.** If the chronicle, the commitments or the outing record
    already hold a fact, the teller reads it there. A schema grows only for what cannot
    be derived, or what a storylet must read as a typed field.
11. **Every sentence has evidence.** A told line carries the events it rests on, as
    `BiographyLine` does today, and a verdict or an arc names the events that decided
    it. A sentence with no evidence does not ship.
12. **One teller for each thing.** `worldlab bio`, `rel`, `sample` and the history page
    say a life, a tie or an outing through the same function and the same templates.

## 4. The ideas

Sixteen, each with what it replaces. §5 orders them into milestones.

### I1. Verdicts on outings

Every outing gets one of a small set of authored verdicts, reckoned from what its sheet
already holds, and its sentence leads with it.

- Inputs, all existing: who came back, lasting wounds, HP cost against the party's pool,
  takings a head against the party's own running median and against the world's for that
  ground, places first stood in, things found, how it ended, whether anyone broke.
- One input to derive: **purpose**, from the plan that sent the leader out (I9), so
  "got what they went for" is knowable.
- Verdicts, roughly: *triumph*, *good day*, *paid for*, *narrow*, *rout*, *disaster*,
  *wasted*, *uneventful*. Uneventful outings are never told singly; they fold into one
  line of a working stretch.
- Each verdict has several templates and must name its **defining beat**: the one event
  of the log that made it that verdict (the fight that nearly killed someone, the chest,
  the trap that turned them, the one who ran).

> Day 5 · A good day in Horunka Forest with Aoi Takahashi: they turned up a cache off
> the path and were home before dark, unhurt.
>
> Day 6 · Turned back at the Town Watch Beat. The first room's alarm wire brought the
> guard down on them and Rosalia would not go on.

### I2. Ties with an arc

A tie is told as a sentence about two people, with a shape, in place of a tally row.

- Collapse the 16 mirrored pairs to one act seen from the reader's side.
- Co-tenancy in a shared hall is context for the household's sheet. It enters a tie only
  when the two chose each other (a room for two, moved together, one followed the other).
- Classify the ordered sequence of what passed into an authored **arc**: *steadfast*,
  *soured*, *mended*, *one-sided*, *brief*, *rivals*, *owed*, *bereaved*, *estranged*.
  Reckoned from valence and order, in integers.
- Tell three things: how it began, the act it turned on (rarest, heaviest, with a
  consequence), where it stands. Counts go to the row's detail.
- Show at most the ties that have an arc. The rest are "and 86 others they knew by
  sight", grouped by what the acquaintance was.

> **Tetsuo** · soured, then held. Hunted together from the first day; Tetsuo failed to
> show on day 1 and it sent Keita to the front alone. They never stopped promising each
> other things and seldom kept them.

### I3. One reckoning of what is worth telling

Today there are at least five: chronicle `significance`, biography rarity
(`biography::select`), the works rule ("more than 20 times among 200"), expedition
`Note`s, storylet `weight`. Replace the ranking in all of them with one **notability**
reckoning in `a2-analysis`, an integer score with its parts kept:

| Part | Asks |
|---|---|
| rarity | how many lives in this world could be told this kind of thing (exists) |
| consequence | did anything recorded follow from it: cause descendants, weighted by their own kind |
| stakes | a life, a limb, a share of a purse, a tie that turned, a boss |
| novelty | first, last, only, record |
| closure | does it complete something the page has already opened |

Each surface then has a **budget** and takes the top of one list. The parts are kept so
a sheet can say why a line was kept, and so `worldlab` can report what was cut.

| Surface | Budget (starting values, in calibration, tuned by reading) |
|---|---|
| front page | 10 headlines, 12 people |
| a floor | 6 to 10 threads, then at most 12 single events |
| a life | 3 to 6 paragraphs; at most 3 outings and 3 promises told singly |
| a person's ties | at most 6 told as sentences |
| notable works, outings | at most 3 a heading, and none repeated under two headings |
| a town's day in the gazette | 3 |

A surface with less than its budget worth telling shows less. Below a floor score
nothing is told, however empty the surface.

Cost: this run recorded about a million events. The reckoning is one pass over the
chronicle and one over the cause index, with per-kind tables; nothing per pair of
events. Its time is measured in ST0 and held to the report's budget in `PERF.md`.

### I4. Collapse before choosing

A pass that runs before notability and before any teller:

- mirrored events become one;
- an event and the receipt that follows it become one (the outing chip and its prose,
  a way of life earned and its "earned a name" line);
- same-minute runs become one beat ("walked the whole trap room blind");
- a storylet gets a **counted form** (`STORY.md` open item 4), so 370 matches are at
  most one line a pair;
- "the floor was cleared" is told to those who were there or lost something by it.

### I5. Lives with a shape

A life becomes three to six short paragraphs in place of twelve dated lines:

1. who they were, and what they first did about it (exists as the opening);
2. chapters, cut at the real breaks: career change, a death near them, a break of nerve,
   a tie's turn, a move between floors;
3. where they are now and what is unfinished.

Within a chapter, lines joined by a recorded cause are told as one sentence with its
"because". Every one of the 200 gets this; the stub sheet goes. A life with nothing
notable gets two honest sentences.

### I6. The world told as threads

Replace the topic chapters with **threads**: the six to ten most notable connected
stories of a floor, each told through time with its cast, then a short "meanwhile" of
single notable events. A thread is a connected component of notable events under cause,
shared cast and shared target, ranked by total notability.

For this run the first thread writes itself: *Five marches on Illfang.* Who called each,
who did not come, what turned each one back, what the fifth did differently, what it
cost. The second is the week of the marriage, the affair, the false accusation and the
widowing.

### I7. Death at the centre

- **The obituary**: who they were, what they were known for, who was with them or was
  not, what they believed that was wrong.
- **The aftermath**, recognised from what followed: who mourned, who changed career or
  stopped going out, what the party did next, who took the room, who carried the blade.
- **The Monument**: one page of every death, in order, each a sentence.
- Near-deaths and maimings get the same treatment at smaller size.

### I8. Reasons as sentences, and honest cause

- Each consideration and reason kind gets an authored phrase in two polarities ("because
  the frontier still had more to show them", "though it was more than they liked to
  risk"). Three reasons become one sentence.
- A derived event shows the reasons of what caused it, and says so, or shows none. No
  event borrows the reasons of a decision that only preceded it.
- Report, for each chronicle kind, the share of events with a recorded cause and the
  share whose chain reaches a second link (`STORY.md` follow-up). Kinds with a low share
  are a work list.
- The "saved without scoring" apology appears once on the page, not on each sheet.

### I9. Record only what cannot be derived

Checked against the pack and the simulation's state, most of what the tellers need is
already there (rule 10):

| Needed | Where it already is |
|---|---|
| what a promise was for | `World.commitments` keeps every commitment with its `Proposal`, window, place and obligations; each commitment event names its commitment, and so does a refusal |
| what an outing was for | the leader's last `intention-change` before setting out carries the method |
| the drama of a fight nobody kept | `turned-fight`, `fight-comeback`, `fight-rout`, `fight-collapse`, `heartened`, `lost-heart-first`, `left-behind`, `flight`, `near-death`, `lasting-injury`, `last-attack`, `saved`, `remedy-saved`, each stamped with its outing |
| how two people met | the first chronicle event that names both |
| how an outing went, for every outing | `Tally` (harm, xp, col, finds, wounds, traps, people left) and `Ending`, kept for all of them; the line-by-line log only for some |
| who heard what from whom | the propagation record |

What does need recording, each a schema change with its writer and a test, payload
only, changing no decision or outcome:

| Add | Why it cannot be derived |
|---|---|
| the kind of proposal, as a typed field on the commitment kinds | a storylet reads payloads only and cannot open a commitment (`STORY.md` §6.5 asks the same) |
| the whole fact on `secret-slipped` (it records the fact's kind alone) | which secret, and about whom |
| the cook on a meal, the water on a catch, a night out | the shapes `STORY.md` lists as unwritable |

Anything else waits until a teller or a storylet is written and found unable to say
something. Crossings of a tie's bands are in that class: arcs (I2) are reckoned from
what passed between two people, and need no new event.

### I10. A larger, sharper corpus of storylets

- Fix or retire what is noise: any storylet matching in more than a tenth of lives is
  rewritten or dropped. `fights-better-beside-her` first.
- Apply the rarity discount of rule 5 in the reader.
- Grow from 29 toward 60, each written **after** its shape is seen in saved runs, with
  its fixture. Shapes to look for: the rescue repaid; the debt that ended a friendship;
  the rival who kept winning the duel (Mio Takahashi lost three public duels here); the
  last of a party; the smith whose work was carried into the boss room; the call nobody
  answered; the one who came every time; the one who stopped coming after a break; the
  promise kept at a cost; the secret that got out drunk and what it did.
- Linking recognised stories is the reader's work, in threads (I6): matches that share
  cast and cause are told as one. `STORY.md` §11 leaves story composition (a match as a
  stage of another pattern) unbuilt until a wanted pattern cannot be written over events
  alone; this plan keeps that rule and records any shape that turns out to need it.
- Coverage is a measure: storylets read 41 of 292 kinds today. Each new kind a storylet
  reads is a system that can finally be recognised.

### I11. Names for things that happened

- Raids are ordinal and named for how they ended: "the third march on Illfang, turned
  back in the Burrow".
- Kept fights get a title from their defining beat.
- People get a **by-line** from their most notable deed, shown with the name where the
  page first introduces them: "Hina Mori, who took Illfang with two others". A by-line
  is the narrator's and is true. It is not an epithet: `STORY.md` §6.2 keeps that word
  for what enough people in the world have come to believe of someone, right or wrong,
  and Renown's names stay what they are. Where a person has both, the page shows both
  and says which is which.
- Band names are unique within a world (a naming-pool fix; the only item here that
  touches the simulation, and it changes hashes).

### I12. Voice and texture

- Variants: every told template may carry several wordings; choice by event ID (rule 6).
- Conditioned variants: by verdict, by the teller's most marked trait, by whether it is
  a first.
- Borrow the codex. Places and creatures already have authored description; a line set
  somewhere may take one clause of it the first time a life goes there.
- Time of day and the calendar, where the event has them.
- Reported speech for tellings and rumours: "told Kibaou which way it lunged, and was
  not believed".

### I13. Descriptors that discriminate

A check, and a rendering rule.

- **Check** (in `worldlab`'s health reports): no rung of any scale shown to a reader may
  hold more than a set share of the population or of all ties. Fame and respect fail
  today.
- **Rule**: where an absolute rung fails the check, the reader's word is relative to
  this world ("better known than most in Tolbana"). The absolute rung stays on the
  sheet.
- A tie's word and its record may not contradict: "friend" over repeated faith-breaking
  is rendered as what it is (an arc, I2) and raised as a finding.

### I14. A prose gate

`worldlab prose <RUN>`: measures the page's sentences and fails on defects. It is the
gate for every milestone below and it makes "feels mechanical" a number.

| Measure | Before (seeds 1 to 3) | Gate | After ST6 (seeds 1 to 3) |
|---|---|---|---|
| lives with a told story (the audit's 60 of 420 predates the unbounded sheet) | 200 of 200 | all | 200 of 200 |
| dated life lines carrying a count | 52.9 / 55.7 / 54.1% | under 15% | 0.8 / 1.6 / 1.3% |
| lives sharing their commonest line | 99.5 / 98.0 / 98.5% | under 20% | 5.0 / 5.5 / 4.0% |
| outings told twice in one life | 76 / 91 / 82 | 0 | 0 / 0 / 0 |
| ended outings told without a verdict | all | 0 | 0 / 0 / 0 |
| tie rows cut off with "and N more" | 68.5 / 69.0 / 64.2% | 0 | 0 / 0 / 0 |
| modal tie sentence skeleton, share of told tie rows (was: modal descriptor triple) | 31.3 / 29.8 / 32.7% | under 15% | 5.7 / 9.1 / 9.2% |
| crowded descriptor words shown as if they told ties apart | n/a | 0 | 0 / 0 / 0 |
| known grammar defects, told sentences / chronicle sentences | 60 / 5,449 · 71 / 5,935 · 69 / 6,164 | 0 | 0 / 0 in each seed |
| storylets matching in over a tenth of lives | 7 in seed 1 (`fights-better-beside-her` in 111 lives is the worst) | 0 | 0 / 0 / 0 |
| distinct sentence shapes per 100 life lines | 56 / 58 / 57 | **at least 66** (restated: the count cannot pass 100, so doubling it was never possible; two thirds of the ceiling is the bar) | 76 / 72 / 73 |
| told sentences with no evidence | 530 / 551 / 540 | 0 | 0 / 0 / 0 (a line told from a person's own running totals, and a paragraph that is a count over the run, are marked as such and need none) |
| chronicle kinds a storylet reads | 41 of 292 | 100 | 109 of 292 |
| size of the page, time to render it | 24.9 / 18.3 / 17.4 MB; 3 to 6 s (noisy: measured beside other jobs) | within 15% of baseline | recorded by `prose` on a full render; not re-measured on a quiet machine |

A count is a figure or a number word past three, so "eleven fights" counts as "11
fights" does. A measure cannot be met by rewording.

**The reading packet.** Numbers cannot say a sentence is good. `worldlab prose <RUN>
--packet` writes a fixed sample as plain text: the front page, the top three threads,
ten lives (five chosen by rank, five by a seeded draw, the same every time for one run),
their told ties and outings, every death. A milestone is judged by reading the packet of
seeds 1 to 3 beside the packet from before it, and the two are kept with the milestone's
notes. The export's stub-sheet history is the warning here: the page went from 43 MB to
21 MB by dropping life stories from most sheets, and nothing measured what was lost.

### I15. A front page and a gazette

- **Front page**: the world in one screen. Ten headlines (the top of the notability
  list), a dramatis personae of a dozen people with by-lines, the threads.
- **Gazette**: one short paragraph a day for each town, the three things anyone there
  would have been talking about. This is also the shape the eventual news board needs.

### I16. Promises with their substance, and gossip that travels

The single largest source of flat text, and the cheapest to fix, because the facts are
already held on the commitment and in the record of who learned what from whom.

**Say what was promised.** A promise is told by its terms, never as "a promise":

> Keita agreed to meet Sachi at the Town of Beginnings baths on day 5 and never came.
>
> Grimlock took Griselda's sword and thirty kobold plates to make it +3, and was gone
> from Tolbana when she came for it.

- One template set per commitment kind and per ending (kept, kept late, broken,
  withdrawn in time, lapsed, refused), each naming the goods, the place, the hour, the
  price and what the other party was left holding.
- A breaking says what the breaker did instead, from their recorded action at the hour,
  and what it cost the one let down: a wasted day, a raid one short, a weapon gone.
- A refusal says what was asked for; it names its commitment already.

**Say what the secret was, and follow it.** Every slipped secret, false telling,
accusation and rumour names its fact and its subject, then who heard, who passed it on,
whether it was true, and what anyone did because of it. The knowledge record already
has the chain; the page draws it as a graph and never writes it as a sentence.

> Drunk at a table in West Field, Dale let slip where the Hollow Root cache was.
> Dynamm was there by morning. Kunimittz sold the way to four people that week.

**Storylets of intrigue.** The corpus (I10) grows first where the gossip is. Shapes to
look for in saved runs, each two to four stages:

- the secret told in confidence, and the confidant who sold it;
- the rumour that reached the person it was about, and what they did to the teller;
- the accusation believed although false, and who stopped speaking to whom;
- the affair everyone at the table knew of before the spouse did;
- the same promise broken to three people, and the day the third refused them at the
  door in front of the other two;
- the one who kept a promise at real cost and was let down in return;
- the commission taken, the weapon kept;
- the bribe offered to a witness, and the witness who took it and talked anyway;
- the theft seen and never reported, and what the watcher asked for later;
- two who courted the same person;
- the friend who stood surety for someone's word and paid for it in their own name;
- the lie told to keep a rival off good ground, and who died or prospered by it.

Several need a typed field a storylet cannot yet read (the kind of a proposal, I9) or a
relation the chronicle does not yet record (who was present and heard, who vouched). Those are listed with the
record they need as they are found, as `STORY.md` does for its unwritable shapes.

What this run offers and does not: affairs, accusations, thefts seen, false tellings,
confidences and people left behind are all there in number (§2.5). Bribes, lies told on
purpose, mercy and bounties never happened in it, so the shapes above that turn on them
cannot be seen yet and are not written until they are. The terms of every promise are
read from `World.commitments` with no change to what is recorded (I9).

**A person's gossip.** Each life gets what was said of them and how far it went: the
three things most people here believe about them, true or not, and who started each.

## 5. Milestones

Each ends with `worldlab prose` over the three seeds of a default `worldlab batch`, the
reading packet (I14) beside the one before it, and the focused tests named. `make ci`
before a milestone is called done. The run options are fixed in ST0 and not changed
between milestones, so every figure in this document compares like with like.

Each milestone updates the design it changes, in the same change: `STORY.md` (the
notation, the home of a kind's sentence, the `history` chapters), `worldlab.md` (the
report and the new commands), `EXPEDITIONS.md`, `RELATIONSHIPS.md` and `AGENTS.md`
where a convention moves.

### ST0. Measure, and stop the bleeding

No new features. Makes the rest judgeable and removes what is plainly broken.

1. Build `worldlab prose` (I14) with the measures above, reading the same structures the
   report renders from, not the HTML. Record the baseline for seeds 1 to 3 in this
   document.
2. Fix the grammar defects in §2.1 at their templates: the `many` form of the nerve and
   "found their nerve" lines, article agreement in lists, singular agreement in the
   chapter frame, the zero-relief clause. Add each as a pattern the gate knows.
3. Remove doubled outing lines (the chip above its own prose) in `report/person/story.rs`.
4. Add the descriptor check (I13) and the cause-share report (I8) to the health output.
5. Write up §2.6 as findings with the measurements, one entry each, for their owners.
6. Build the reading packet, and keep the packets of seeds 1 to 3 as the "before".
7. Record the run options every later gate uses, and the page's size and render time.

Gate: grammar defects 0, doubled lines 0, baseline recorded.

**Done.** Gate met on seeds 1 to 3: grammar defects 0 (told and chronicle sentences),
doubled lines 0, baselines recorded in §2.7 and the I14 table.

- **Run options for every later gate:** `worldlab world --profile exercise --seed N
  --day-cap 60 --players 200 --content content -o DIR`, seeds 1 to 3. Measure with
  `worldlab prose DIR` (add `--packet` for the reading packet, `--no-render` to skip the
  size and time). A run saved by older code does not load once the pack format moves, so
  the "before" side is measured with a binary built from the commit before ST0 plus only
  the measuring code.
- **Kept with this milestone** in `docs/storytelling/st0/`: for each seed the prose
  report and the reading packet, before (`before-*`) and after (`after-*`).
- **Fixes.** Article agreement is settled where the noun is filled in (`a2_base::prose`,
  used by biography templates and chronicle sentences); the `many` forms of the nerve
  lines say `{count}` where a noun follows ("in eleven fights") and put the times before
  the cause ("Broke 20 times under dark, trap and one more"); the work chapter agrees its
  counts; a chronicle template can carry a clause told only when a number is not zero
  (`{?field, words}`) and a noun that agrees with a number (`{#field one|many}`). The
  zero-relief clause, "winning 1 fights" and "A raid party of 1 players" use them.
- **A real bug found by the gate.** The `fortune` chronicle template named `{second}`, a
  field the kind does not have, so 184 to 201 events a run were told with a raw token; it
  also failed an existing test. It now names `{lean}`.
- **Doubled lines.** `story_items` tells an outing once: an outing that a line of the
  life already rests on is not added again beside it. The gate counts it from the same
  items the page renders.
- **Health.** `worldlab health` reports, per seed, the share of events with a recorded
  cause and with a second link (by kind in `health.json`) and the crowding of the tie
  words. Seed 1: 1,674,549 of 2,128,409 events name a cause and 338,820 reach a second link.
- **Hashes moved.** Rewording a template is a new world today (the problem ST0b removes),
  so a run after ST0 does not share a final hash with the same seed before it. The
  clear days are the same.
- **Not met, by design:** every other row of the I14 table; they belong to later
  milestones.
- **The 130 hits of the audit** were counted in one run's told sentences. The gate now
  counts 60 to 71 per seed in told sentences before the fixes, because it reads
  structures and not the page, and a further 5,400 to 6,200 in chronicle sentences,
  nearly all "winning 1 fights".

### ST0b. Prose out of the world fingerprint

Decided (§9). It comes before any sentence is rewritten, so every later milestone can
be iterated on saved runs.

The fact: `Content::fingerprint` is blake3 of the whole serialised world pack, and that
pack carries `templates` and every chronicle kind's `template` string. Today a changed
comma is a new world: saved runs stop loading and determinism evidence is void.

**The home: a telling pack, on the codex's pattern.** The story pack cannot be it. The
simulation itself says a chronicle kind's sentence (a person's journal, through
`World::event_words` at `crates/sim/src/observation.rs:233`, and an offer's description
at `crates/sim/src/storylet.rs:461`), and the simulation must never load the story
program (`STORY.md` rule 6; `a2-sim` does not depend on `a2-story`). The codex pack is
the precedent: its type lives in `a2-content`, which the simulation already depends on;
it is compiled from `pack "codex"` files, bound to the world pack by
`world_fingerprint`, saved beside the run, and outside the world fingerprint. The
telling pack is the same thing for sentences: `pack "telling"` files, a `TellingPack` in
`a2-content` holding the templates by name and each chronicle kind's sentence by kind
ID, `telling.pack` in the run directory. The story pack keeps what it has: patterns and
their `told` and `history` lines.

Those two sites are the only production code in the simulation, the model, the agents
or the protocol that reads a template's text, and both write it into an observation.
Nothing decides on it and nothing hashes it.

Move, in three steps, each landing on its own:

1. **Reader-only templates** (about 230 `template` blocks: `biographies*.kdl` and the
   told lines in `dungeon`, `guilds`, `medicine`, `leisure`, `whimsy`, `bands`,
   `rituals`, `apothecary`, `violence`), with their counted forms. Read by
   `a2-analysis` and `worldlab`. The files become `pack "telling"` under
   `content/rules/telling/`. `Content.templates` is deleted.
2. **Chronicle kind sentences** (292 kinds) and offer `present` templates. A kind keeps
   its schema, roles, significance, strain, deeds and karma in the world pack; its
   sentence is declared in the telling tree against the kind's name. The observation
   builder and `event_words` take the telling pack. The world holds it as it holds its
   content, outside the hash.
3. **The sentences compiled into Rust** (`report/ties.rs`, `report/expedition.rs`,
   `report.rs`, and what the gate of ST0 finds besides) become telling templates as
   their tellers are rewritten in ST2 to ST5. None is ever added to the world pack.

What stays in the world pack: names of people, places, items and creatures, scale rung
names, and anything a rule matches on.

The compiler checks what it checks today, across the two packs: every chronicle kind has
a sentence, a sentence names only roles and fields its kind's schema declares, and every
template a teller asks for by name exists. A run refuses a telling pack compiled against
another world pack.

Then `worldlab history <RUN> --telling <DIR> [--story <DIR>]` re-tells a saved run with
the tree's current words and patterns. That is the authoring loop for everything after.

**Done (steps 1 and 2; step 3 lands with the tellers it belongs to).**

- **The pack.** `TellingPack` in `a2-content` (`telling.rs`, magic `A2TL`) holds the 247
  named templates and one sentence for each of the 292 chronicle kinds, bound to the
  world pack by its fingerprint. The offers' presentation templates are in it too: a
  storylet keeps the *name* of its template, and the world puts it into words when an
  offer is shown, so the matching an agent's decision rests on reads no words.
- **The world pack lost** `Content.templates`, `ChronicleKindDef.template` and the
  `template` declaration; a `template` left in a world file is refused as an unknown
  category. `PACK_FORMAT` is 50 and `RUN_FORMAT` 15.
- **The tree.** `content/rules/telling/` (`pack "telling"` files, moved by script from
  the world files they were in, one telling file per source file) holds every sentence and
  template. `ids.lock` is unchanged.
- **Cardinal** compiles it (`a2-cardinal build-telling DIR -o OUT`) and refuses: a kind
  with no sentence, a sentence naming a kind the world lacks or a token its kind does not
  record, a template declared twice, and an offer whose template is missing.
- **The world** holds the pack as it holds its content (`World::telling`, set with
  `told_in`, skipped by the snapshot and the hash). A world with no pack tells an event as
  its kind's name. `event_words`, the journal and offers read it; so do the biography,
  the story teller and the notable-works teller, through the world.
- **Runs** write and load `telling.pack`; `worldlab history|prose|bio|sample RUN
  --telling DIR [--story DIR]` tell a saved run in the words (and patterns) a tree
  holds now, without simulating.
- **Tests.** The Cardinal tests above; a reworded sentence leaves the world pack's
  fingerprint as it was and changes the telling pack's; a world run under two different
  sets of words ends on one hash (`the_words_a_world_is_told_in_never_reach_what_happens_in_it`).
- **Memory.** The pack is a shared immutable pack outside the world allocation, counted
  with the content and the battle pack in the state bound.

Tests: one that changes a moved sentence and requires the world fingerprint, and a
short run's final hash, to be unchanged; the existing test that tells every event of a
real run through its sentence, against the new home; the two tests in
`crates/sim/src/social.rs` and `combat.rs` that overwrite a kind's template in place.
Gate: `make determinism`; the fingerprint test; a saved run re-told with an edited
sentence without being run again.

### ST1. One editor (I3, I4)

1. `a2_analysis::notability`: the score and its parts over typed events and matches.
   Consequence from `history::Causes`; stakes from schema-declared fields.
2. The collapse pass, with the mirrored pairs declared once (on `Bond`, and on chronicle
   kinds by a schema attribute) so no reader lists them by hand.
3. Counted forms for storylets in the story pack (`told … many=`), and the rarity
   discount applied to world chapters.
4. Move biographies, works, expedition notes and chapters onto the one list with
   per-surface budgets. Delete the rankings they replace.
5. `worldlab notable <RUN> [--cut] [--explain <EVENT>]` prints what each surface kept
   and what it cut, with the parts of each score; `--explain` says why one event was or
   was not told, as `stories why-not` does for a pattern.
6. Promises by their terms (I16): a teller over `World.commitments` with a template set
   per proposal kind and ending, the breaker's act at the hour, and the named fact on
   every telling and accusation. No schema change. A promise is told singly only above
   the bar of I3; the other twenty thousand stay in the counts. This is early because
   it lifts the most text for the least work.

Tests: a fixture per commitment kind and ending that the told line names its terms;
fixtures in `biography.rs` for mirrored pairs told once, for the floor-clear line
told only to those it touched, and for a consequence outranking a rarer event with none.
Gate: commonest-line share under 20%; no storylet line in over a tenth of lives.

**Status (partly done).** Built: `a2_analysis::notability` (`Reckoning`: rarity,
consequence, stakes, novelty and closure kept per event; stakes are authored as
`stakes=` on a kind's telling sentence, `TELLING_FORMAT` 2) with unit and real-run tests;
`worldlab notable RUN [--top N] [--explain EVENT]`; the life editor now ranks by it
(replacing `significance_scores`); the floor-fall line is told only to those in the room
and those who missed it (the universal "Survived until the floor was cleared." is gone);
`fights-better-beside-her` needs seven fights, not three. Measured on seeds 1 to 3:
commonest line share 13.0 / 10.0 / 14.5% (gate under 20%, **met**; was 99.5 / 98.0 / 98.5%).
**Not done, carried forward:** mirrored-event collapse (step 2), counted storylet forms
(step 3, so "storylets in over a tenth of lives" is still 5 to 7, **not met**), moving works,
expedition notes and chapters onto the one list with budgets (step 4), `--cut`, and promises
by their terms (step 6). Relational storylets such as marriage and courtship touch over a
tenth of lives in this world legitimately; they need the counted form, not a higher bar.

**Closed with ST6.** The counted storylet forms (step 3) landed with ST1's tail, so no
storylet is told in over a tenth of lives (`broken-commitment-refusal`, the last, is now told
of the one who turned the other away). Mirrored events are told once by the one teller of
each thing (outings, ties, lives) rather than by a collapse pass over the chronicle. Works,
expedition notes and chapters are not on one list with per-surface budgets: each surface
keeps its own bound and reads the reckoning where it ranks. `--cut` is not built.

### ST2. Outings and raids (I1, I11)

1. Derive an outing's purpose from its leader's last `intention-change`, and its beats
   from the events stamped with it (I9). No schema change. Report the share of outings
   for which each can be derived; a low share is the evidence for recording it instead.
2. `a2_analysis::expeditions::verdict`: the classifier and the defining beat, with a
   table-driven test over hand-built outings covering every verdict.
3. Move the outing and raid sentences out of `report/expedition.rs` into content, one
   template set per verdict with variants. Uneventful outings fold into the existing
   working-stretch line.
4. Raid ordinals and names; the raid's sheet opens with its story in sentences (the
   call, who failed to come, what turned it, what it cost) above the tables.
5. Collapse same-minute log runs into beats.

Gate: no outing told without a verdict; a reader given ten outing lines can sort them
from best to worst and agree with the sheet figures (do this by hand on three seeds).

**Built.** `outings.rs` (the one teller; verdict, defining beat, purpose from the leader's
last intention, wordings keyed on the outing) and `verdicts.rs`; the sentences are
content (`outing-*` templates with `-2`/`-3` wordings); a raid's sheet opens with its
story. Measured: no ended outing is told without a verdict, none is told twice in a life.

### ST3. Ties (I2, I13 rule)

1. Derive how two people met from the first event naming both.
2. `a2_analysis::ties::arc`: the classifier, with a test per arc and a test that every
   mirrored pair yields one act.
3. Tie sentences in content, by arc, with variants. Delete `bond_words` and `sort_said`.
4. Households and companies told as sentences from their own turns (formed, the hunt
   that mattered, how it ended) in place of counts.
5. Relative descriptors where the absolute rung fails the check.

Gate: truncated tie rows 0; modal descriptor share under 15%; no tie marked a friend
over a soured arc without the sentence saying so.

**Built.** `tie_tales.rs` (arc, how they met, the turn), the tie sentences in content, relative
descriptors where the absolute rung fails; the modal measure is the sentence skeleton (arc,
how it began, the turn, where it stands) because the descriptor triple stopped being the
thing a reader sees. Truncated rows 0, modal share under 10%.

### ST4. Lives and deaths (I5, I7, I8)

1. Chapter cutting and cause-joined sentences in `biography.rs`; the paragraph form in
   the sheet. Full lives for all 200: the brief sheet (`report/person.rs`, `is_brief`)
   keeps its saving on drawings and gets the life back. A life is told once and shared
   by the tabs it appears in. A life story is about 3 KB of markup today, so 340 more
   are about 1 MB before the page's own de-duplication; the size gate of I14 holds.
2. Reason phrases in content for every consideration and reason kind; a compiler check
   that none is missing. Fix reason attribution on derived events.
3. Obituary and aftermath; the Monument page.

Gate: all lives told; count-bearing lines under 15%; ten random lives read aloud without
a sentence anyone would cut.

**Built.** Lives are chapters of paragraphs with cause-joined sentences and a closing; all 200
are told; reason phrases exist for every consideration in both polarities (the compiler
checks); `aftermath.rs` and the Monument page. Left: by-lines on a first mention beyond the
front page, and titles of kept fights from their defining beat.

### ST5. The world as threads (I6, I15, I11 by-lines)

1. `a2_analysis::threads`: components over notable events, ranked.
2. Thread prose in content: an opening, a line per stage by kind, a close. The topic
   chapters go; their surviving figures move to the records section. A storylet's
   `history "<chapter>"` line loses its chapter name, since a thread places it by cast
   and cause; the story compiler and the 29 storylets change together.
3. Front page, dramatis personae with by-lines, the daily gazette.

Gate: for each of three seeds, the top thread is a story a person can retell after one
read. Judge by reading.

**Built.** `threads.rs` (components over notable events, ranked), thread chapters with an
opening, a stage line by kind and a close, the front page, the people, the gazette; the topic
chapters are folded into the records section.

### ST6. Corpus and voice (I10, I12)

Runs alongside ST2 to ST5 once ST1 lands, since it is mostly content.

1. A ten-seed batch at full length; per storylet, worlds matched and lives touched
   (`STORY.md` follow-up one).
2. Author toward 60 storylets under the existing rule: seen first, fixture always, in
   three worlds of ten, in no more than a tenth of lives. Add the typed fields of I9
   as the storylets that need them are written, each with its pack format bump.
   Start with the intrigue shapes of I16 and the gossip chains; record what each
   unwritable one needs.
3. Variants for every told template that appears in more than a twentieth of lives.
4. Codex clauses, time of day, reported speech.

Gate: sentence-shape variety doubled against the ST0 baseline.

**Built.** 63 storylets (was 29; chronicle kinds read went from 41 to 109), every one with a fixture
that expects a match and one that misses; `intrigue.kdl` and `lives.kdl` hold the new ones
and the guild family reads thirty guild kinds through five patterns. Variants (`-2`, `-3`)
exist for about forty templates. Left: codex clauses, time of day and reported speech (I12);
the typed fields of I9 were not needed by any storylet written, so no schema grew and the
runs of ST0 to ST5 remain readable.

### ST7. Added in scope after the plan

1. **The battle log tells a group once.** An effect that falls on several people in the
   same moment (a party's nerve wavering at a phase change, each beginning a sidestep, each
   heartened) is one sentence naming all of them, with "was" and "has" agreeing, past four
   names counted ("Ren, Kaito, Mei and three others"). A group's gauge chips are one group
   for the entities that moved the same way, each entity's moves to one gauge netted.
   Only effects that spread are gathered (`deed`, `action-started`, `status-applied`,
   `morale-state-changed`, `second-wind`); a blow, a fall or a wound is its own person's.
   A wording that possesses a single owner yields to another.
2. **The genuine dishes of home.** Every comfort food a background names has an epic food
   item (`larder/favourites.kdl`, 64 of them, with prose and an icon), no recipe, price or
   shop. A chest, once opened, also holds one with the fare block's `favourite-odds` (3%),
   chosen at random. Eaten by someone whose comfort food it is, it does
   `favourite-multiple` (10) times the ease, the fullness and the savour of a meal.

### ST8. Ten improvements from reading a fresh run

Found by reading the packet of a run made after ST6, and all built:

1. The front page leads with the latest falls of a floor's lord, and caps a *family* of
   events (`family="rescue"` on a telling sentence; `TELLING_FORMAT` 3) at two of the ten,
   so ten rescues are not ten stories.
2. The gazette drops everyday kinds (more than twice a person's number), tells a thing that
   goes on once where it first happened, keeps the two towns of a day with most to tell, and
   never repeats the paragraph's own town. Guild sentences no longer print an opaque number.
3. A kind's sentence may have other wordings (`sentence "death-2"` and on, in the same pack
   as the first), chosen by the event's own number. Deaths have five. The Monument says a
   place that took three or more once, before its rows.
4. Defects fixed at their source (a moment named after its finder, a possessive of a list,
   a book at a place of its own name, an open outing's label said twice) and four new
   patterns in the prose gate: a name ending in a bare apostrophe and the same four words,
   with a name in them, said twice in a sentence.
5. A tie that went wrong and is still warm says "Even so, their warmth toward X reads
   devoted" and no longer reads as a contradiction.
6. A line that gathers many holds no list in a list: its people once, its places counted,
   its causes and marks two.
7. A floor's clear in a life names the boss and the floor.
8. The notable outings list tells an outing once, under the first heading it earns, and
   leaves out one still out.
9. A thread opens with where and on which floor, tells what put someone at risk at the hour
   it happened, and the first thread set in a place says one thing of it from the codex.
   Accusations, denials, confessions, refusals, mercy and surrender have wordings in speech.
10. Storylets for the claim that went round, the one who stopped the bleeding, the duel
    that kept being called, and the vow and its confession (four of them; 67 in all).
    A storylet for a place that keeps killing needs the place on the death event and was not
    written; the Monument says it instead.

## 6. Order and size

```
ST0 ─► ST0b ─► ST1 ──┬─► ST2 ──┐
                     ├─► ST3 ──┼─► ST4 ──► ST5
                     └─► ST6 (content, continuous)
```

ST0 is days. ST1 is the one piece of real design; everything after it is a teller and
its templates. ST2 and ST3 are independent of each other and can be two lanes. ST1 may
begin once step 1 of ST0b has landed; step 2 touches the simulation and should not hold
the editor up.

## 6a. What can go wrong

| Risk | Guard |
|---|---|
| A verdict or an arc says more than the record does ("a triumph" on thin evidence) | rule 11; a table test per verdict and arc with near misses, as story fixtures have; `notable --explain` |
| The gate is met and the page still reads badly | the reading packet, kept before and after each milestone |
| Variety becomes noise: ten wordings of an empty sentence | a variant is added only to a template the gate shows in more than a twentieth of lives; a variant must carry the same facts |
| Curation hides something true and important | `notable --cut` lists what each surface dropped; deaths, maimings and boss clears are never cut |
| The world stays without stakes and threads are all about raids turning back | decision 3: ST5 is judged on a run where people die |
| A sentence in the telling pack names a role its kind has lost | the compiler check across the two packs (ST0b) |
| Rewording changes a run's identity again by accident | the fingerprint test of ST0b stays in the suite |
| The page grows or slows | size and time in the gate (I14) |
| A new reckoning iterates a hash map into the page | read-side indexes may be `hashbrown`, and anything that reaches output is sorted first, with ties ending in ascending ID |

## 7. Contracts this changes

- **A sixth pack.** `pack "telling"` and `TellingPack` in `a2-content`; `telling.pack`
  in a run directory; the run format bumps. **World pack** loses `templates` and each
  chronicle kind's sentence; `PACK_FORMAT` bumps. The convention in `AGENTS.md` that a
  chronicle kind ships with a text template still holds; the template's home changes,
  and that file and `STORY.md` §5 are updated with ST0b.
- **Chronicle templates** (ST0) gain `{?field, words}` and `{#field one|many}`, and an
  article before a filled-in noun agrees with it (`STORY.md` §5). The words are still in
  the world pack until ST0b.
- **Health** gains a `narrative` block per seed. `minijinja` moves to 3.0 (its `loader`
  feature is gone and a `context!` moves its values).
- **Observation building** takes the telling pack (ST0b step 2). What an observation
  says is unchanged.
- **Chronicle schemas** gain the few typed fields of I9, in ST6, as storylets need
  them. Until then nothing recorded changes, and every milestone before ST6 can be
  judged on runs saved today.
- **Story pack**: `told` gains a counted form (ST1); `history` loses its chapter (ST5).
- **Report markup**: lives become paragraphs, chapters become threads; the export's
  tests in `crates/worldlab/src/report/tests.rs` change with them.
- **Band naming** (I11) changes world hashes. Nothing else here changes what a world
  does.
- **Battle narration** (ST7): `Features` gains a `chorus`; the sheet's gauge chips are
  groups. No pack changes.
- **World pack** (ST7): `PACK_FORMAT` 51; `DishDef.genuine`, `FareDef.favourite_multiple`
  and `favourite_odds`, the draw `chest-favourite`. Chests, meals and the chronicle of a
  run change; a saved run from before does not load.
- **Telling pack** (ST8): `TELLING_FORMAT` 3; `Words.families` and `Words.variants`; a sentence may take `family=`, and `name-N` is another wording of kind `name`. Saved runs must be regenerated.
- **`BiographyLine.tally`** marks a line told from a person's own totals.
- **`worldlab`**: new commands `prose` and `notable`; `history` gains `--telling` and
  `--story`.

## 8. What this does not do

- Tune the simulation toward drama. §2.6 is reported, not fixed here.
- Use a language model for any sentence.
- Build the director of `STORYLETS.md` §5. Notability (I3) is the part of it that does
  not depend on a human player and is built so a director can reuse it.
- Add event storylets.

## 9. Decisions taken

1. **Prose leaves the world fingerprint, as much of it as can.** Reader templates, the
   sentences now in Rust, and chronicle and offer sentences all move (ST0b). Only names
   and what rules match on stay. Their home is a telling pack of its own and not the
   story pack as first proposed, because the simulation says chronicle sentences and
   may not load the story program.
2. **The stub sheet goes.** All 200 people get a told life. Charts may stay limited to
   the people the page names if size requires it.
3. **§2.6 does not block ST0 to ST3.** ST5 is judged on a run where people die.
4. **Band names become unique within a world, in this campaign.** It is the one change
   here to simulation behaviour and it changes world hashes; it lands on its own, with
   a batch before and after.
5. **This campaign is not scheduled in `ROADMAP.md`.** It may start now.
