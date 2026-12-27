# The opening: how long the first floors take

Canon's first floor took 28 days and its fifth fell on day 55. On main at `3afbe19c2` they fall on about day 3 and day 15 ([CANON.md](../../docs/CANON.md)).

**Hypothesis.** The first floors go fast because nothing about them has to be learned: every labyrinth shows its way up to whoever walks in. If the way to
each boss has to be found, and finding it asks for a searching skill that only practice gives, then the opening lasts as long as it takes people to become good
at searching, whatever their number, and gets shorter by the floor as they do.

**What changes.**

1. The ways through each labyrinth are hidden and ask for a searching skill that rises by floor (`difficulty` on the edge).
2. Whoever has walked a labyrinth storey and knows no way on goes on looking (`no_way_on` in `routes.rs`).
3. Practice at searching no longer rounds up to a whole point an hour, so it slows as skill rises (`grow_searching_for_episode`), and it teaches half as much
   an hour (`searching-skill-gain` 1, was 2 in the trial packs and is 4 on main).
4. Luck turns a chance someone has and no longer gives one where there is none (`search_ways`).

**How the numbers were found.** On seed 761 alone, 1,000 people, reference profile. Floors 1 to 25 ask 420, 455, 480, 500, 515, 530, 545, then ten more a floor to 725.
Floors 26 to 100 rise from there to 980 by a curve that nothing has tested.
That world is spent: it chose the numbers and proves nothing about them.

## Question 1: does it hold in worlds that did not choose it?

Written before any of these worlds was run. Seeds 762, 763 and 764, 1,000 people, reference profile, 60 days, the same numbers.

- **Passes** if the median day of floor 1 is within 23 to 35 and of floor 5 within 48 to 65, and floor 1 falls within 20 to 40 in every one.
- **Fails** otherwise. A world where floor 5 has not fallen by day 60 counts as later than 60.
- Deaths are reported and decide nothing: the trial world lost 1 person in 1,000 by day 30 where canon lost about 200, and that is the next question.

One world of 10,000 people to day 35 then asks only whether floor 1 holds its day at ten times the number.

**Answer: it passes.** Floor 1 fell on days 23.0, 26.7 and 25.4 and floor 5 on days 53.6, 57.3 and 53.3; medians 25.4 and 53.6. Floors 2, 3 and 4 fell on median
days 34.8, 42.4 and 48.6, where canon has 38, 45 and 51. By day 30 two, two and one of 1,000 were dead, so the opening is as long as canon's and nothing like as deadly.
About nine minutes of computing a world.

## Question 2: does being new to fighting make the month deadly, and then stop?

**Cause.** On days 1 to 4 of the trial world 1,000 people fought 2,354 times and won every one: someone who has never held a sword fights as well as someone who
has held one for a month, because only level tells them apart. In `battlelab`, a newcomer alone who is five points of combat experience short of today's dies in 34 of 100 fights with a
hill wolf and none with a boar; four points short, in none of either.

**What changes.** `untried` in `bridge.kdl`: someone enters a fight `points` of experience short, and makes them up as their proficiency with what is in their hand
climbs to `until`. It is theirs to lose by fighting and nothing else, and it knows no date.

**How the numbers were found.** Seed 761 again, 30 days. Five points until 200 left 70 of 1,000 dead by day 25; six until 300 left 161 by day 30, with floor 1 on day 27.0, and
13.9 of 1,000 living died a day in the first ten days against 1.5 and 1.1 in the next two tens.

Written before the next worlds were run: seeds 765, 766 and 767, 1,000 people, reference profile, 60 days, six points until 300.

- **Passes** if the median dead by day 30 is 150 to 250 of 1,000, the median day of floor 1 is within 23 to 35 and of floor 5 within 48 to 65, and of the living fewer than a
  fifth as many die a day over days 30 to 60 as over days 0 to 10 in every one.
- **Fails** otherwise. Who is ready for the next boss at day 60 is reported and decides nothing.

**Answer: it passes.**

| Seed | Floor 1 | Floor 5 | Dead by day 30, of 1,000 | Dead a day, of 1,000 living: days 0 to 10 | days 30 to 60 | Living at day 60 | Of them ready for the next boss |
|---|---|---|---|---|---|---|---|
| 765 | 25.6 | 53.6 | 214 | 18.3 | 1.3 | 757 | 286 |
| 766 | 25.9 | 48.1 | 208 | 16.7 | 2.1 | 744 | 239 |
| 767 | 24.8 | 55.4 | 210 | 18.4 | 1.6 | 753 | 284 |
| Canon | 28 | 55 | about 200 | | | | |

Two things are still wrong. Most of the month's dead, 167 to 184, die in its first ten days, sooner than canon tells it. And after day 30 the risk climbs again, from 0.8 to 2.2 of 1,000 a day
over days 20 to 30 to 1.9 to 2.6 over days 50 to 60, where canon's goes on falling: those are frontliners and scouts on new ground, and a question of its own.

## Question 3: does it hold at ten times the number?

Written before the run. Seed 768, 10,000 people, reference profile, 35 days, the numbers of question 2. A searcher's skill should not care how many others search, but ten times as many
people have a best searcher who learns faster, and the company that goes for a boss is easier to fill.

- **Holds** if floor 1 falls within day 20 to 35 and 150 to 250 of 1,000 are dead by day 30.
- **Fails** otherwise, and then the numbers are set again at 10,000 people, which is the size canon speaks of.

**Answer: it holds.** Floor 1 fell on day 27.5, where canon has 28, and 223 of 1,000 were dead by day 30, 171 of them by day 10. Of 7,769 living that day 2,401 were ready for the next boss.
The run took 54 minutes of a machine that was also building and testing, 35 days. Floor 2 still stood on day 35, seven and a half days on; nothing here says what happens after.

## Question 4: what keeps the risk from falling after the first month?

Written before the runs. **What was seen first** (looking only): in the worlds of seeds 765 and 767, 29 and 37 people die between days 30 and 60, and of 1,000 living the daily risk goes 1.0, 0.8, 1.9 and 1.0, 1.4, 2.3 in
the tens of days, where canon has 0.2 to 0.4 after its first month. Of the 19 who died at level 8 to 10, 17 were alone, all 17 of those killed by creatures met them on the road, and in 16 of the 17 it was two to four of them, two to four levels
below the person. Eleven of the 19 meant to scout a boss's room. People weigh a pack by its creatures' level, plus one when there are more than two; they run at a share of their health that follows their boldness alone.
Neither changes with anything they live through.

**Selection.** Seeds 765 and 767 from their saved day 30 to 60, reference profile, against the same days unchanged. Candidates, all of them numbers that exist:

- `count`: each creature beyond the first counts as a level when a pack is judged, up to five (`encounter-group-danger-after` 1, `-cap` 5; it was `crowds-hard` in [the front trials](../front/README.md), dropped there for
  not adding a floor, which is another question).
- `run`: people break off at 400 to 800 permille of their health, by boldness, and not 150 to 600. (The pack refuses to load when people drink later than they run, so they drink at 400 to 800 too, and not 250 to 600.)
- `two`: being alone in a labyrinth counts as three levels of danger and not one.

A candidate goes on when deaths over the two worlds are at least a third fewer and no more than one floor fewer falls in all. The smallest change of those that pass goes on. These are screens of a cause: a rule that goes on main
should come from what somebody has lived through or been told, so what passes here says which judgement to make learnable. Budget: 1 CPU-hour.

**Result: none goes on.** Deaths in the thirty days, seeds 767 and 765, and floors cleared in them:

| | 767 | 765 | Both | Floors |
|---|---:|---:|---:|---|
| unchanged | 39 | 38 | 77 | 6 + 4 |
| `count` | 46 | not run | | 6 |
| `run` | 38 | not run | | 5 |
| `two` | 25 | 30 | 55 | 4 + 5 |

The two not run could no longer have passed. (The unchanged days are run again under the same fork as the others, so they are not the 37 and 29 of the worlds themselves; two runs of the same days differ by that much.)
`two` saves 29 percent where a third was asked, for one floor. It is the only one that moves anything, and it works through what is already there: whoever fears a labyrinth alone looks for company first.

## Question 5: do people who have lost somebody, and search in company, die less and climb as well?

Written before the runs. Two mechanics, each a number that is 0 as D258 left it:

- `lone-caution-after-loss` 2: a labyrinth entered alone counts two levels more dangerous to whoever knows somebody who has died. Nobody is told to be careful, and on the first day nobody is. It makes `two` above something people come to by what
  happens around them. The way out of the fear exists already: whoever will not go in alone looks for others who want to go.
- `searching-company-share` 50: when people explore together, each of the five best companions adds 5 percent of their own searching to what everyone there can find. So a floor's hidden way can be found sooner by scouts who organize than by one who
  practises longer. Without it a floor waits for a single person's skill: in the world of seed 767 floor 1 waited 23 days for a way and floor 2 eight, and neither a day for people strong enough (`waits`, an example of `worldlab`).

- `lone-field-caution-after-loss` 1: the same for a field, one level, and whoever feels it looks for company to go there as others do for a labyrinth. Added before any run, after the unchanged world of seed 767 was carried on from day 60 to 170 under
  D258: it cleared floors 6 to 22, the last on day 158, without stopping, and **625 of its 1,000 people were dead by day 170**, where canon has little more than 200. So this is the first fault of the world now, and most of those killed between days 30 and 60 in seeds 765 and 767 die in fields.

**Look first:** seed 769, day 0 to 60: neither; `labyrinth` (the first two); `everywhere` (all three). (Worlds saved before these numbers existed cannot be read by an engine that has them, so nothing is carried on from an older one.)
**The test:** the better of the two on fresh seeds 770 to 772 against neither, 1,000 people, reference profile, day 0 to 60. It passes when over the three worlds deaths between days 30 and 60 are at least a third fewer, no more than one floor fewer
falls in all, and the medians of floor 1, floor 5 and the dead by day 30 stay in canon's bands (23 to 35, 48 to 65, 150 to 250). Budget: 1.2 CPU-hours.

**Look, seed 769.** Floors by day: neither 23.5, 32.6, 40.8, 45.7, 50.2, 55.7, 60.0; `labyrinth` 19.4, 30.7, 43.1, 52.3, 58.4; `everywhere` 23.0, 32.7, 40.7, 48.0, 54.2.

| | Dead by day 30, in 1,000 | Dead from day 30 to 60 | Of 1,000 living a day, days 30 to 40, 40 to 50, 50 to 60 |
|---|---:|---:|---|
| neither | 177 | 49 | 1.3, 0.9, 3.9 |
| `labyrinth` | 179 | 23 | 1.6, 0.7, 0.5 |
| `everywhere` | 165 | 42 | 1.2, 1.7, 2.2 |

`labyrinth` goes to the test. One world is no measure of either, and the world with neither met floor 7's creatures ten days before it would have.

**The test: it does not pass.** It saves the lives it should and is slower than allowed. Stopped after two of the three worlds, because the rule could no longer be met on floors.

| | Floor 1 | Floor 5 | Floors by day 60 | Dead by day 30 | Dead from day 30 to 60 |
|---|---:|---:|---:|---:|---:|
| 770, neither | 28.3 | 53.6 | 6 | 204 | 55 |
| 770, `labyrinth` | 23.9 | 54.0 | 5 | 202 | 32 |
| 771, neither | 24.2 | 52.1 | 6 | 162 | 48 |
| 771, `labyrinth` | 25.3 | 57.2 | 5 | 173 | 24 |

Deaths after the first month fall by 46 percent, and by 53 in the world that was looked at. Each time the sixth floor falls after day 60 and not before it. That is still canon's pace (floor 6 on day 59), but the climb of seed 767 was already too slow for floor 25 by day 170.

## Question 6: does searching in company make up for the time that caution costs?

Written before the runs. `eyes`: as `labyrinth`, with each companion adding 10 percent of their searching and not 5, and floor 1's hidden way asking 445 and not 420, because a pair would otherwise open it before canon's band.
**Look first:** seeds 770 and 771 beside the runs above. **The test:** fresh seeds 773 to 775 against neither, and the same rule as question 5, with one part put better: what is asked of the pace is canon's band for floor 5 in the median and no more
than two floors fewer over the three worlds, because a world where fewer die need not climb as fast in its second month as one that spends its people. Budget: 1.2 CPU-hours.

**The look says no, and why.** Seed 770, `eyes`: floors on days 24.4, 36.3, 44.0, 54.4 and no fifth by day 60, 25 dead from day 30 to 60. `waits` on that world: floors 3, 4 and 5 waited 6, 7 and 6 days or more for a way while the best searcher stood at
516, 555 and 608 against ways asking 480, 500 and 515. So past floor 2 nobody is short of skill. Somebody 55 points over what a way asks finds it in one hour's search of eighteen, three times a floor, and only the few who have
come through the storeys below can look. More skill, or more eyes, hardly shortens that. The test was not run.

## Question 7: is a scout who is well able to find a way let down by the odds?

Written before the runs. `sure`: as `labyrinth` (5 percent from each companion, floor 1 asking 420), and each point a searcher stands over what a way asks is worth 3 permille of chance an hour and not 1 (`searching-certainty` 3). What a way asks still
stops whoever has not learned enough, and whoever has is not held at the same wall for a week. That is what the owner asked of the higher floors too: experienced scouts find ways soon, and no floor is a grind.
**Look first:** seed 771 from day 0 to 170 in one run, its first 60 days beside the runs above and all of it for the pace of the floors and the dead. **The test:** fresh seeds 773 to 775 against neither, rule of question 6. Budget: 1.8 CPU-hours.

**The look: seed 771 to day 170.** Floors 1 to 6 on days 24, 36, 40, 48, 53 and 61, 10 on 88, 15 on 117, 20 on 150 and 22 on 170: the pace of the world without it. **585 dead.** So neither caution in labyrinths nor surer scouts touch what kills after
day 60, and the test of question 7 waits for what does. Of 1,000 living 2 a day die to day 60, then 2.9, **8.7, 12.2**, 3.8, 2.2, 2.4 and 4 to 8.

**What does.** `wild_hazard` counts the people found out of doors at each day's end and how many of them are dead a day later. Days 60 to 99, by floor, everybody together: floors 1 to 5 almost nobody of 5,000, floors 6 and 7 between 0 and 1 percent, then of those standing one or
two levels over the floor, alone:

| Floor | Seen | Dead a day later |
|---|---:|---:|
| 7 | 290 | 2 (0.7%) |
| 8 | 143 | 3 (2.1%) |
| 9 | 178 | 9 (5.1%) |
| 10 | 120 | 11 (9.2%) |

Floors 12 to 18 on days 105 to 135: 1 of 316. The creatures say why. `experience` on their sheets is 4 for each of their levels on floors 1 to 10, as it is for people: 22 in the mean on floor 6, 26 on 7, 30, 34 and **38 on floor 10**. The cards of
floors 11 to 100 give 11 on floor 11, rising to 20 and no further. So a creature of floor 10 fights with twice the experience of one of floor 100, and everyone who would come up behind the front has to live among them from level 8 to 13. 160 of the 297 who were
ready for the next boss on day 60 were dead by day 90, most of them there.

## Question 8: does a wild without that spike let people come up?

Written before the runs. `level`: as `sure`, with the experience of floor 8 to 10's creatures scaled so that each floor's mean is 25, about floor 7's. Nothing else of theirs changes and no other floor's do.
**Look:** seed 771, day 0 to 170, beside the run above. **The test:** fresh seeds 773 and 774 to day 120, `level` against the engine and content of D258. It passes when deaths between days 30 and 120 are at least 40 percent fewer over both, no more than one floor fewer
falls in all, floor 1, floor 5 and the dead by day 30 stay in canon's bands in both, and more people are ready for the next boss on day 120. Budget: 2.5 CPU-hours.

**The look: seed 771 to day 170.** Floors fall on 61 (6), 82 (10), 109 (15), 137 (20) and 161 (24), where without it 22 fell on day 170 and none after. 306 are dead on day 120 where 440 were, and 166 people are ready for the next boss on day 90 and 162 on day 120, where it was 72 and 62. Then it happens
again on floors 18 to 25: 176 die between days 120 and 170, 106 of the 162 ready ones by day 150, and 22 ready ones are left at the end. 482 dead.

**Fought again.** `relive` takes the fatal fights a saved day still keeps (day 60 on, 38 of them at level 18 and up) and fights each again with 60 other rolls of the dice, once as it was and once with one thing about it changed:

| | Of those in it, die |
|---|---:|
| as it was | 53% |
| breaking off at 600 permille of health | 53% |
| without the wounds they went in with | 41% |
| one creature fewer | 14% |
| met from the front and not from behind | 13% |
| with full vitality, or full stamina | 51%, 53% |
| **with all their blood** | **3%** |

(Fatal fights are worse than others, so 53 percent is no measure of a fight.) And blood was never made again. A fight's end writes down how much is left, the next fight begins from it, and nothing in the world adds to it: no night's sleep, no healer, no month in bed. So whoever fights for a living
empties by the year (`blood`, of 1,000 on day 150): above level 25 the middle climber has 425 left of 1,000 and 61 percent have under half, below level 6 nobody does. This has been so since blood came to be carried from fight to fight on 2026-10-09,
and every finding about the front since then was made in a world where experience kills. It is why the risk rises with learning, why the ready die, and why nobody replaces them.

## Question 9: what does the climb look like when rest makes blood again?

Written before the runs. Rest makes all of it again in 1,920 minutes, four nights (`rest-full-blood-minutes`). It is a repair and not a proposal; what is asked is what else is still needed beside it. Seed 771, reference profile:
`all`, everything above and the repair, day 0 to 170; `blood`, the content of D258 and the repair alone, day 0 to 130. Whatever `blood` does as well as `all` does is left out of what lands. Budget: 1 CPU-hour.


Both worlds, seed 771, against the same seed before the repair (`level`, Question 8):

| | `level` to day 170 | `all` to day 170 | `level` to day 130 | `all` to day 130 | `blood` to day 130 |
|---|---|---|---|---|---|
| Floors cleared | 24 (day 161) | 27 (day 165) | | 20 (day 129) | 18 (day 126) |
| Dead, of 1,000 | 482 | 391 | 325 | 275 | 386 |
| Dead from day 30 | | 219 | | 103 | 210 |
| Ready for the next boss, day 120 | 162 | 173 | | | 121 |

The repair alone brings back the pace and not the safety: twice as many die between days 30 and 130 as with the rest beside
it, 117 of them between days 60 and 90. So all of it stays. Floor 25 falls on day 153, inside its band. What is left is a second
rise, from 1.8 a day in a thousand on days 120 to 130 to 5.6 on days 140 to 150, almost all of it people of level 14 and up on
floors 21 to 26. `relive` on forty of those fights, days 110 to 170:

| Fought again | Die |
|---|---|
| as it was | 44% |
| with full blood | 30% |
| with every wound that mends mended | 29% |
| met from the front | 28% |
| with one creature fewer | 25% |
| without any wounds | 9% |
| fresh | 5% |

`blood` shows why: on day 150 the people of levels 31 to 35 carry six wounds in the middle and sixteen at most, nearly all of them
light and due to mend within days. They go back out before that, because nothing they weigh before going anywhere asks how they are.

## Question 10: do people who weigh their own wounds live longer without climbing slower?

Someone hurt now sees every unsafe place as worse, by up to `hurt-caution` 6 levels: by the share of their blood that is gone, and by
`wound-burden` 60 permille for each step of severity of each wound still mending. What never mends does not count. They are told
their own blood for this (`medicine.blood_lost`), as they would feel it. How the experience of floor 8 to 10's creatures was lowered
is also made plain here: the common scale stops at floor 7's 25 instead of being scaled floor by floor, which moves no creature by more than three points.

*Written before the run.* Seed 771, 1,000 people, reference, to day 170, against `all`. Passes if fewer than 175 die after day 30
(a fifth fewer than 219), floor 25 falls by day 170, and at least as many are ready on days 120 and 170. If it passes, `all` with
this goes to two fresh seeds beside D258 to day 130 under Question 8's rule. If deaths fall and the climb is late, half the
caution (3) is tried once; if deaths do not fall by a tenth, it is dropped and what `all` holds goes to the fresh seeds.

**The run.** Floor 5 falls on day 60, floor 10 on 88, floor 20 on 139 and floor 25 on 165.

| Seed 771, to day 170 | Before the repair (`level`) | `all` | `all` and weighing wounds (`hurt`) |
|---|---:|---:|---:|
| Dead | 482 | 391 | 333 |
| Dead after day 30 | | 219 | 178 |
| Dead between days 30 and 130 | | 103 | 76 |
| Ready for the next boss, days 120 and 170 | 162, 22 | 173, 62 | 197, 91 |
| Floors, and the day floor 25 fell | 24, never | 27, 153 | 25, 165 |

By the rule as written it does **not** pass: 178 is not under 175. It is not dropped either, since deaths fell by 19 percent and the climb is not late, a case the rule did not provide for. One world
cannot tell 178 from 174, so it goes to the fresh seeds as an arm of its own.

What still kills, days 130 to 170: 92 people of level 14 and up, 42 of whose fights are kept, and in all 42 the dead stood alone, 33 of them met on the road. 39 died on floor 23, whose creatures
hit harder than those of any floor near it.

## Question 11: does all this hold in worlds that did not choose it?

*Written before the runs.* Fresh seeds 773 and 774, 1,000 people, reference, to day 120, three arms: D258's engine and content; `all`; `hurt`. `all` and `hurt` are one binary and differ in `hurt-caution` 0 and 6.

- **`hurt` against D258** passes when deaths between days 30 and 120 are at least 40 percent fewer over both seeds, no more than one floor fewer falls in all, floor 1, floor 5 and the dead by day 30 stay in
  canon's bands in both, and more people are ready on day 120. This is Question 8's rule unchanged.
- **`hurt` against `all`**: weighing wounds is kept when it has fewer deaths between days 30 and 120 over both seeds and no more than two floors fewer. Otherwise it lands at 0 and is recorded as not shown.

**The runs.** Both seeds, 1,000 people, reference, to day 120:

| | D258 | `all` | `hurt` |
|---|---:|---:|---:|
| Dead between days 30 and 120, seeds 773 and 774 | 289, 261 | **88, 79** | 104, 89 |
| Of 1,000 living, a day, days 110 to 120 | 4.9, 4.2 | 0.8, 0.8 | 1.1, 0.9 |
| Floors cleared by day 120 | 16, 16 | 16, 16 | 16, 16 |
| Ready for the next boss on day 120 | 59, 84 | 213, 184 | 215, 202 |
| Dead by day 30 | 203, 197 | 199, 189 | 179, 176 |
| Day floor 1 fell | 27.0, 26.6 | **21.1, 22.7** | 25.0, 22.3 |
| Day floor 5 fell | 53, 52 | 57.3, 56.0 | 49, 58 |
| CPU | 895 s for seed 773 | 1,048 s | 1,073 s |

- **Against D258**: `hurt` has 65 percent fewer deaths, `all` 70 percent, for the same floors and nearly three times as many people ready. The risk now falls after the first month and stays down to day 120. One clause fails for both: floor 1 falls before day 23.
- **`hurt` against `all`: weighing wounds is not kept.** 193 died with it and 167 without. What looked like a gain on seed 771 (178 against 219 after day 30) was one world. It is taken out of the engine and not left at 0.
- The same days cost more because more people live them: about 11 ms for each person's day either way.

**What paces a floor now.** `waits` on `hurt`, seed 773 (the same floors as `all`): from floor 2 to 17 the days between one boss and the next are three to six, and in nearly all of them there are people strong enough and no known way up. The day a way
is found the boss falls, or the day after. 210 to 240 people are ready for each boss from floor 8 on. So the climb is paced by exploring, at about canon's 4.5 days a floor, and no longer by who is left alive. The best searcher
goes from 469 on floor 2 to 857 on floor 17, over the ask of each floor by some tens, where floor 25 asks 725 and floor 100 asks 980.

## Question 12: does floor 1 want a harder way up, now that searching pays more?

*Written before the runs.* Searching that counts three times as much brings floor 1 forward, to days 21.1 and 22.7, before canon's band. `first`: `all`, and the two ways of floor 1 ask 395 and 435 in place of 380 and 420, the second a little under
floor 2's 455. Seeds 773 to 776 to day 40, and `all` on 775 and 776 beside them. It lands if floor 1 falls on day 23 to 35 in at least three of the four with their median inside, and the dead by day 30 stay between 150 and 250. Budget: 0.4 CPU-hours.
(Begun once on `hurt` and stopped within the first world, when Question 11 dropped it.)

**The runs.** Floor 1 falls on days 25.0, 23.8, 25.4 and 24.2, and 200, 184, 158 and 192 are dead by day 30. It **passes** and lands. (`all` on seeds 775 and 776 ran beside them and is not needed for the rule.)

## Question 13: do climbers live longer when going alone looks worse still?

*Written before the runs.* On day 150 of `hurt` 28 of the 30 people of levels 26 to 30 who were out in the wild had nobody of their party with them (`company`), one in ten was in a party at all, and all 42 kept fatal fights of days 130 to 170 were fought alone.
Whoever has lost somebody finds a labyrinth two levels worse alone (`lone-caution-after-loss`). `four` and `six` make it 4 and 6. Forks of seed 771 on what lands from Question 12, from day 120 to 170, beside the same days unchanged.
A look, and no verdict: an arm goes to fresh seeds if at least a quarter fewer die and no more than one floor fewer falls. If neither does, the next thing to ask is why those who want company do not find it. Budget: 0.5 CPU-hours.

## Question 14: the first natural world of 10,000 people to day 170

*Written before the run.* Everything that landed, production profile, one worker, seed 779, `--day-cap 170`, some two CPU-hours. Snapshots are pruned as they come to the last two and every thirtieth.
**It passes** if floor 1 falls on day 23 to 35, floor 5 on 48 to 65 and floor 25 on 125 to 170, 150 to 250 of 1,000 are dead by day 30, fewer die in each of the 30-day spans after that than in the first, and at least 100 people are ready for the next boss on day 170.
**It is stopped early** if no floor falls for 15 days, or if by day 90 fewer than 8 floors have fallen, or memory passes 12 GB. One world says whether the shape holds at this size; the bands ask for the median of several.

**Result: it passes.** Seed 779, engine `998987432` and the content landed with it, production profile, one worker, E2. One world, so the bands' median of several is still open.

| | This world | Band or rule | Canon |
|---|---:|---:|---:|
| Floor 1 falls on day | 23.0 | 23 to 35 | 28 |
| Floor 5 | 59.7 | 48 to 65 | 55 |
| Floor 25 | 168.1 | 125 to 170 | 145 |
| Dead by day 30, in 1,000 | 176 | 150 to 250 | about 200 |
| Ready for the next boss on day 170 | 375 | 100 | - |

| Days | 0 to 30 | 30 to 60 | 60 to 90 | 90 to 120 | 120 to 150 | 150 to 170 |
|---|---:|---:|---:|---:|---:|---:|
| Dead | 1,761 | 184 | 236 | 103 | 100 | 164 |

Floors 2 to 25 take 6.0 days each on average, the slowest 15.7 (floor 2) and the quickest 3.4. Floor 1 and floor 25 both passed near the edge of their bands, floor 1 early and floor 25 late.
**What is left.** The risk rises again after day 150, from 0.4 to 1.1 of 1,000 living a day, later and lower than in the world of 1,000 people of Question 13 (8.0 at its peak). Of the 375 ready, 201 became so after day 150, 76 died in those 20 days and 128 fell behind what the next boss asks.
**Cost.** 3 hours 6 minutes on the clock beside builds and tests, 2.1 GB at the most (sampled every ten seconds), 36 seconds a day over the first ten days and about 95 over the last twenty.

## Question 15: do people climb together if company is worth asking for?

*Written before any run.* In the world of seed 771 on D259 the risk rises again after day 130: of 120 dead at level 18 or above on days 130 to 170, 108 were finding the way (half exploring, half scouting for the boss), and 27 of 29 fights followed were fought alone. The rules make it so. A person compares going alone, scored on what they'd learn and on how the danger sits with them, with gathering company, scored on what they'd learn only, so company never wins; and they think of asking at all only for a labyrinth they wouldn't dare alone. The `together` arm changes both. Gathering company is scored on the danger as it would be with whoever could be asked, on the same curve as going alone. And somebody who has lost a person they knew looks for company even where they would dare go without. Nobody is told that floors 20 to 26 are worse, and no creature changes.
**First check**: the world of seed 771 continued from day 120 for 50 days at full reference, against the same days as they went (floor 26 cleared, 147 dead). It goes on if the share of the strongest in the wild who have company rises above the 10% it was, at least 25% fewer die, and no more than one floor is lost.
**Then** two fresh worlds of 1,000 people to day 170, each with and without. It lands if deaths on days 120 to 170 fall by a quarter over both, floors cleared fall by no more than one in all, and as many or more are ready for the next boss on day 170. If the first check fails, nothing larger is run.

## Question 16: does what others have searched count?

*Written before any run.* Whether wild ground is worth exploring was decided by one thing: whether the person themselves had searched it. What they had been told of it never counted. So in the world of seed 771, on day 150, 28 people of level 15 or above were on their way to explore a field, every one of those fields had been searched before, by 66 living people on average, and 15 of the 28 already held how dangerous it was (`examples/told.rs`; day 170: 19, 37 and 10). In the first 30 days of the world of 10,000 people, 674 of 1,761 deaths are on `explore-frontier`.
On day 50 of the same large world, with floor 4 waiting for a way up that nobody had found, 1,256 people were ready for its boss. Of those of level 4 or above who were out to find something, 516 were on their way to a field that some 200 to 300 living people had already searched, and 65 to a labyrinth.
**Selection.** `heard`: ground whose danger a person holds and that they know a way through, two places next to it, needs no search of their own. Ground with one known way in is still worth a look, and so is a storey of a labyrinth nobody has told them the way on from. Nothing is known that wasn't seen or told.
**First check**: as in Question 15, the world of seed 771 continued from day 120 for 50 days, on its own and together with `together`. An arm goes on if at least 25% fewer die than the 147 who did and no more than one floor is lost.
**Then** the fresh worlds and the rule of Question 15, from the first morning. Because fewer explore, the opening may move too, so an arm lands only if floor 1 still falls on day 23 to 35 and 150 to 250 of 1,000 are dead by day 30 in the average of its worlds.

## Question 17: a guidebook

*Written before any run.* Counting what one has heard helps only those who hear. On day 90 of the world of 10,000 people, 347 people of level 8 or above were on their way to explore a field that 583 living people had searched on average. 112 had a friend who had searched it, and 30 held how dangerous it was. In canon the information brokers put out a guidebook, free in every town, as soon as anybody had been somewhere.
**Selection.** `guide`: `heard`, and in every town and village whoever comes by learns how dangerous each wild place of its floor is that somebody has searched and come away from. Not where the ways on are, nor what is there, and nothing of a place nobody has searched. An earlier form, towns telling the danger of all open ground from the first day, was dropped while exploring paid nothing for having been told (`experiments/front`, questions 5 and 7).
**First check and what follows**: those of Question 16, alone and with `together`. Of the arms that pass the first check, the one with the fewest dead goes on to the fresh worlds, and if two are within a tenth of each other the one with fewer changes.

**First check of questions 15 to 17,** the world of seed 771 from day 120 to 170 at full reference, each arm once:

| Arm | Dead | Against 147 | Floors down | Ready on day 170 |
|---|---:|---:|---:|---:|
| As it went | 147 | - | 26 | 53 |
| `together` | 129 | -12% | 27 | 61 |
| `heard` | 116 | -21% | 27 | 59 |
| `together`, `heard` | 113 | -23% | 27 | 65 |
| `guide` | 88 | -40% | 25 | 103 |
| `together`, `guide` | 97 | -34% | 25 | 102 |

**Result.** `guide` goes on, alone. `together` does not pass by itself and adds nothing to `guide` in this one world. `heard` without the guidebook falls just short of the quarter asked.

**Result: `guide` is dropped.** In the first fresh world, seed 781, 384 of 1,000 are dead by day 30 where 182 are without it, and 350 of them in ten days. 190 people die hunting for a living (`hunt-and-sell`) where 17 do: whoever reads that a field is bearable goes, and at level 1 it is not. It also climbs slowly, floor 17 on day 140
and floor 20 on day 157, though those who are left grow as never before: on day 170 the middle of the living is at level 16. The second fresh world was not run.

## Question 18: a guidebook that leaves the first floor and the labyrinths alone

*Written before its runs, after the first fresh world of Question 17.* Two things were wrong with the book. It came out on the first day, before anybody could have known enough to write it, and sent beginners out. And it told of labyrinths as well as fields: somebody who thought a storey might be bearable and now knows it is not stays away, and so nobody finds the way up (this second is a reading, not measured).
**Selection.** `fields`: the guidebook begins with the second floor, and tells of fields only. How dangerous a labyrinth is, one learns as before, by standing in it or from somebody who has.
**First check**: that of Question 16, seed 771 from day 120 to 170: at least 25% fewer than 147 dead and no more than one floor lost. **Then** the two fresh worlds and rule of Question 17, against unchanged ones, the opening included.

**Result: `fields` is dropped.** It passes its first check (104 dead where 147 were, 27 floors to 26, 228 ready to 53) and keeps the opening, 183 dead by day 30 to 182. But in the fresh world of seed 781 it climbs too slowly: 20 floors by day 170, the last on day 153, where the unchanged world has 27.
309 are dead to 378. The rule allows one floor fewer over both worlds, so the second pair was stopped at its start. Between days 60 and 125 floors wait longer for a way on, though the best searchers are as good; why is not settled.

The unchanged world of seed 781 is worth its own line: floors 1, 5 and 25 on days 27, 60 and 156, floors 2, 3 and 4 within a day of canon's, 182 of 1,000 dead by day 30 and 6 to 11 every ten days until day 70. Risk rises from day 140 there too: 47 of 688 die between days 150 and 160.

## Question 19: a guidebook each reader weighs against themselves

*Written before its runs.* Leaving floors out of the book treats the sign and not the cause. In the world of `guide`, seed 781, 329 of the 384 dead of the first week fell in one field, East Hills, whose danger is 2. A reader compares a place with their own level and their nerve, and looks for ground one level above them.
Nothing in that judgement knows that somebody new to a weapon fights six points of experience short of their level (D258), so to every beginner the book said that East Hills was made for them.

**Selection.** The guidebook of Question 17, on all floors, fields and labyrinths alike, saying the same to everyone. What changes is the reader: want of practice with the weapon they hold adds levels to any ground, wherever they learned of it, and it goes as they practise.
`able`: one level while anything is short. `able-2`: two levels while more than half is short, then one.
**Look first**: seed 781, day 0 to 30, both, beside 182 dead without a book and 384 with it. An arm goes on if 150 to 250 are dead by day 30 and floor 1 falls on day 23 to 35 or has not fallen by day 30; of two, the one nearer to 200 dead.
**Then** that arm to day 170 on seed 781 and on one fresh seed, 783, against unchanged worlds, with the rule of Question 18: deaths from day 120 to 170 down by a quarter, no more than one floor fewer in all, as many or more ready for the next boss, and the opening in its bands.

**Look, seed 781, day 0 to 30.** The reader was the cause: the same book that had 384 dead by day 30 has 91 with `able` and 50 with `able-2`. Both fall outside the rule on the other side, because canon's opening kills a fifth.

| | Dead by day 10 | Dead by day 30 | Floor 1 |
|---|---:|---:|---:|
| No book | 158 | 182 | 27.0 |
| `guide` | - | 384 | - |
| `able` | 81 | 91 | 24.5 |
| `able-2` | 24 | 50 | 22.0 |

## Question 20: a guidebook that has to be written first

*Written after one look at its opening, and before anything later than day 30.* `able` still has two faults of its own. Its book is out as soon as the first person comes back to town, on the first day, with everybody's findings in it.
And it makes beginners more careful of ground they know nothing about, though what a place takes can only be weighed by somebody who knows what is there.

**Selection.** `weekly`: as `able`, but a new guidebook comes out once a week, with what had been searched when the week began; and want of practice counts only on ground whose danger one has heard of or seen. Unknown ground is judged by nerve alone, as ever. The first book is out on day 7 because that is when a week is over, whatever the world.
**The look**: seed 781 has 149 dead by day 30 (137 by day 10) and floor 1 on day 24.0. That is one person under what Question 19 asked of a single world. It goes on all the same, because what decides is the average of the worlds below, where 150 stays the least.
**The test**: seeds 781 and 783, day 0 to 170, against unchanged worlds, with the rule of Question 18: deaths from day 120 to 170 down by a quarter over both, no more than one floor fewer in all, as many or more ready for the next boss on day 170, floor 1 on day 23 to 35, and 150 to 250 of 1,000 dead by day 30 on average.

**Half of the test, seed 781.** 103 die between days 120 and 170 where 117 did (-12%), 24 floors fall and not 27, 149 are dead by day 30. The deaths are the same ones, in the same places and of the same plans, with the book as without: 24 of those above level 18 in one place, The Stand on floor 23, going alone. So a book is not what they lack.

## Question 21: does a wound that never mends use climbers up, as lost blood did?

*Written before its runs.* `odds` sends everybody of level 20 or above into The Stand alone, as day 150 of the world above has them. 157 of 165 win every meeting tried, and eight do not. Three of the five who lose most carry a wound that never mends (a scarred hand, a damaged nerve), and four have lost parts of the body.
`relive` fights the 31 fatal fights kept from days 150 to 170 again, 60 times each:

| Changed | Die |
|---|---:|
| Nothing | 40.5% |
| Every lost part back | 38.6% |
| What mends, mended | 27.8% |
| No wounds at all | 11.6% |

So wounds that never mend are worth as much as the fresh ones, and lost parts little. The three are `nerve-damage`, `scarred-hand` and `ruined-knee`. Nobody heals of them, so whoever fights for months collects them. In canon even a severed limb is back after three minutes ([Status Effect](https://swordartonline.fandom.com/wiki/Status_Effect), a wiki and not the books).

**Selection.** `mend`: the three mend in 30 days, as `tendon-damage` does. A lost eye and a lost limb stay lost, so a made part keeps its use. Content only, on the engine and content of main, with no guidebook.
**The test**: seeds 781 and 783, 1,000 people, reference, day 0 to 170, against unchanged worlds. It passes when deaths from day 120 to 170 are down by a quarter over both, no more than one floor fewer falls in all, as many or more are ready for the next boss on day 170, floor 1 falls on day 23 to 35, and 150 to 250 of 1,000 are dead by day 30 on average.

**Result of Question 20: `weekly` does not pass.**

| Seed, arm | Dead by day 30 | Floor 1 | Floor 5 | Floor 25 | Floors by day 170 | Dead from day 120 to 170 |
|---|---:|---:|---:|---:|---:|---:|
| 781, unchanged | 182 | 27.0 | 59.7 | 156.3 | 27 | 117 |
| 781, `weekly` | 149 | 24.0 | 52 | - | 24 | 103 |
| 783, unchanged | 187 | 24 | 56 | 159 | 26 | 126 |
| 783, `weekly` | 163 | 23.3 | 51.0 | 166.6 | 25 | 88 |

191 die late where 243 did, 21% fewer and not 25%, and four floors fewer fall where one was allowed. The opening keeps its bands. So a reader who weighs what is written against their own practice is sound, and it is what the book was missing; what costs floors is still open. The likeliest cause is the other half of the arm, that ground others have
searched is not searched again: fewer people walk where the hidden ways are. The two were never tried apart in a fresh world.

Both unchanged worlds clear floor 25 in canon's band (days 156 and 159) with 182 and 187 of 1,000 dead by day 30, as the world of 10,000 people did.

**Result of Question 21: `mend` misses its rule by four deaths.**

| Seed, arm | Dead by day 30 | Floor 1 | Floor 5 | Floor 25 | Floors by day 170 | Dead from day 120 to 170 | Ready on day 170 |
|---|---:|---:|---:|---:|---:|---:|---:|
| 781, unchanged | 182 | 27.0 | 59.7 | 156.3 | 27 | 117 | 84 |
| 781, `mend` | 203 | 26.2 | 60.8 | 159.4 | 26 | 100 | 91 |
| 783, unchanged | 187 | 24 | 56 | 159 | 26 | 126 | 86 |
| 783, `mend` | 178 | 24.2 | 55.0 | 158.8 | 27 | 86 | 122 |

186 die late where 243 did, 23.5% fewer where 25% was asked, for the same 53 floors, and 213 are ready for the next boss where 170 are. It is the best result of any form so far, and it does not pass, so it is not in the game. The reason given for it was also too strong. The 31 fights fought again above are the ones the world happened to keep.
Of all 200 people of level 18 or more who died after day 125 in the two unchanged worlds, 181 had no mending wound older than their death.

**What kills them instead.** Healthy people of the right level were sent, as days 150 and 170 of the unchanged worlds have them, against every group of creatures on floors 14 to 28 (16 people, six or eight meetings each), first without the way a meeting opens in the world, then with it.

- Without the opening nobody dies. With it, a few groups kill many people who are alone: two Race Harpooners at The Stand 260 of 1,000 meetings, a Gorge Fisher at Firstword 146, two Gorge Eagles at The Head 125, two Leaf Mantises on floor 20 about 125. Most groups kill nobody.
- One to six levels more hardly help. The same groups killed nobody in any trial against two people walking together, or three. (The trials for company put each group in one place only, so the places above were not all tried with company.)
- By place, somebody alone dies in 0 to 10 of 1,000 meetings on floors 14, 21, 22, 24, 27 and 28, and in up to 60 on floor 23 and 46 on floor 26. What people are told of all these places is their level, which is 25 to 33 and rises evenly.
- So floors 23 and 26 are a step up that nobody can see coming. It is ours and not canon's: canon's floor 25 is known for its boss.

## Question 22: a guidebook that says where people have died alone

*Written before its runs.* What a place has done to people who went alone is knowable: in canon the Monument of Life names the dead and how they died. A guidebook that gives only a level leaves it out.

**Selection.** `toll`: the weekly guidebook of Question 20, on all floors, with want of practice counted by each reader, and with two changes.
- It also tells, for a floor's places where people fighting alone have died, how many levels worse the place is for somebody alone: 0 up to 5 dead in 1,000 such fights, 2 levels at 10, 4 at 20, 6 at 40. Every place is taken to have seen 100 fights end well first. A reader adds those levels only when nobody is with them, and may look for company because of them, as they do for labyrinths.
- What costs floors is taken out: ground others have searched still counts as worth searching.

No creature is made easier, and no floor is named.
**The test**: seeds 781 and 783, 1,000 people, reference, day 0 to 170, against unchanged worlds, with the rule of Question 21: deaths from day 120 to 170 down by a quarter over both, no more than one floor fewer in all, as many or more ready for the next boss on day 170, floor 1 on day 23 to 35, and 150 to 250 of 1,000 dead by day 30 on average.
If it passes, a third fresh seed is run with and without it before it goes into the game, because these two worlds have now judged four forms.

**Half of the test, seed 781: `toll` does not look like passing.** 149 of 1,000 are dead by day 30, floor 1 falls on day 25.5, floor 5 on 59.3, floor 25 on 167.4, and 25 floors by day 170 where 27 fall without it. 111 die from day 120 to 170 where 117 did. 97 are ready for the next boss where 84 are.
The book is right and it is late. By day 170 it had marked the places that kill: The Stand, 18 dead in 204 lone fights, six levels worse; The Head, 4 in 97; East Hills on floor 1, 128 in 5,407. But a floor at the front stands for three to six days, and a book that comes out once a week mostly comes out when the front has gone on.
On floor 26 it had nothing to say on the last day, after 7 dead in 156 lone fights on The Larch Belt. And what still costs floors is not that people leave searched ground alone, since this form took that out. The likeliest left is that beginners who are told what a place takes grow more slowly: on day 120 the top tenth are at level 18 where they are at 21 without it.
**Dropped without running seed 783** (2026-12-25). To pass now, that world would have to clear a floor more than it does unchanged and lose no more than 71 people late where 126 die, after a first world that lost two floors and saved six people. [D261](../../docs/DECISIONS.md#d261--a-lord-is-a-fight-for-a-company-on-every-floor) has also changed the climb it was to be set beside.
What it leaves: a guidebook has to be written before the front has moved on, and beginners must not be slowed by it. Question 25 tries the first by telling daily, and the second by leaving out how dangerous a place is for a level.

## Question 23: does the climb go on above floor 25?

*Written before the run.* Josh put this ahead of more work on floors 20 to 26. The 10,000-person world of Question 14 (seed 779) goes on from its stored day 170, in place of a new world, because its first 170 days are known and three hours of computing are spared.

**What runs**: production profile, one worker, the engine and content that world ran with (engine `998987432`). Main has changed since only by a hunt that no feast opens, so these are main's rules. No guidebook and no healing of old wounds. It is carried on with `extend`, which saves every day and can be stopped and taken up again.
**How far**: to day 390, the last day canon's band allows for floor 40, or until floor 40 falls and ten days after it, whichever is first. It also stops at 12 GB of memory, or when no floor has fallen for 40 days, which is a stall.
**What is asked**: floor 40 between day 300 and 390, as the band says. Besides that, for every thirty days: floors, deaths for each 1,000 living, how many are ready for the next boss, and what paces a floor (the way up, or people strong enough). A stall is a result, and what causes it is the next question.

**A fault found before the start, and what it touched.** A world taken up from a saved day was meant to hold its last week of events and held only the last few thousand (4,451 where 29,116 belonged to the last day alone, in seed 781 on day 120). So on its first day it missed most kept and broken promises, and for a week what guild halls had served, and went another way than a run that never stopped.
It is there since `6629d917f` (December 22) and mended with this commit; `extend` now goes on event for event as the unbroken run does.
Every continuation from a stored day in this file and in `experiments/front` and `experiments/trust` ran with it. Where both sides were continuations, both had it alike. Where a continuation was set beside an unbroken run, a part of the difference may be this and not the change tried; the fresh worlds from day 0 (Questions 11, 14 and 17 to 22) do not have it.

**Result: it goes on, and too fast.** Floor 40 fell on day 246.1, where the band is 300 to 390 and canon has 346. The run stopped as planned on day 257 with 42 floors down. One world, stored as `climb-779`; `canon` and the reader of lords' rooms gave the figures.

| Floors | Days | Days a floor | Canon |
| --- | --- | --- | --- |
| 26 to 30 | 168 to 194 | 5.2 | floor 28 on day 184, here 184.3 |
| 31 to 35 | 194 to 217 | 4.6 | - |
| 36 to 40 | 217 to 246 | 5.8 | floor 38 on day 336, floor 40 on 346 |

- **It keeps canon's pace to floor 28 and not after.** Canon takes 13 to 15 days a floor from there, this world five.
- **No lord holds it up.** The lords of floors 26 to 38 fell to companies of 3 to 13, each at the first attempt, and nobody died in one of their rooms. Question 26 found why.
- **The risk doesn't fall again.** From day 150 to 240 between 0.8 and 1.3 of 1,000 living people die each day, and 1.5 from 240 to 250, where days 110 to 150 had 0.35 to 0.53 and canon has 0.2 to 0.4. They die on the way and not in the lords' rooms, most by far while exploring the front or training for the next lord, at level 14 and up. 319 of 1,000 are dead by day 250.
- **The front lives on**: on day 230, 61 healthy people were at level 42 to 45, enough for floor 36 and the next.
- **Cost**: about 60 s a day, and 2.3 GB of memory at the most seen.

The run broke off on day 216, when floor 35's field boss called creatures into a fight that nobody had planned for; it was mended (`b6099a863`) and taken up from day 210, and days 211 to 215 came out as before. How long a floor waits for its way up and how long for people was not read: the reader needs more memory than was free beside the next run.

## Question 24: do healed wounds save as many in worlds that did not suggest it?

*Written before its runs.* Question 21's form, unchanged, missed its rule by four deaths in the two worlds it was tried in. Its rule stays as it is.

**The test**: `mend` and unchanged on fresh seeds 787, 789 and 791, 1,000 people, reference, day 0 to 170. None of the three has been run before. It passes when, over the three alone, deaths from day 120 to 170 are down by a quarter, no more than one floor fewer falls in all, as many or more are ready for the next boss on day 170, floor 1 falls on day 23 to 35, and 150 to 250 of 1,000 are dead by day 30 on average. Seeds 781 and 783 are not counted.
*Added 2026-12-25, still before any of its runs*: both arms run on main with [D261](../../docs/DECISIONS.md#d261--a-lord-is-a-fight-for-a-company-on-every-floor), whose lords can wound for good too. The rule stays.

**Result: it does not pass, and stays out of the game.** Main at `c3e14ed83`, 1,000 people, reference, day 0 to 170, frozen before its runs as [a trial](question-24.json) and judged by [`worldlab trial`](../../docs/worldlab.md#trials) ([its table](question-24-verdict.tsv), 2026-12-26).

| Seed | Dead on days 120 to 170 | Floors | Ready on day 170 | Floor 1 falls on day | Dead by day 30 |
|---|---|---|---|---|---|
| 787, unchanged | 65 | 19 | 150 | 25.3 | 195 |
| 787, `mend` | 76 | 20 | 122 | 22.5 | 211 |
| 789, unchanged | 68 | 20 | 135 | 25.0 | 206 |
| 789, `mend` | 76 | 21 | 152 | 23.4 | 197 |
| 791, unchanged | 95 | 23 | 101 | 23.5 | 152 |
| 791, `mend` | 57 | 18 | 169 | 24.1 | 156 |
| All unchanged | 228 | 62 | 386 | | 184 a world |
| All `mend` | 209 | 59 | 443 | | 188 a world |

Three of the five things asked are missed: late deaths are down by 8 percent where a quarter was asked, three floors fewer fall where one was allowed, and floor 1 falls half a day early in seed 787. More are ready, 443 against 386, and the opening is as deadly as before.
In two of three seeds *more* die late. All the gain is in seed 791, whose changed world also cleared five floors fewer, so its people met less. With the four deaths by which Question 21 missed, healed wounds have now missed on five worlds: whatever they do is smaller than what
three worlds can show, and smaller than what was wanted of them.

**What it cost**: 2.70 CPU-hours for one verdict, at most 503 MiB. No cheaper profile is [certified](../trust/README.md#certificates) for this engine, so every world ran on the reference. The three unchanged worlds, half the cost, serve Question 25 as well: floor 5 fell in them on days 54.4, 59.5 and 49.1, and floor 25 did not fall by day 170.

## Question 25: does a plain word of who died alone help, if it comes in time?

*Written before its runs.* The books of Questions 20 and 22 were in the right and came late, and both made beginners grow more slowly.

**Selection.** `warn`: no guidebook. Each morning a town or village tells of the places on its own floor where people fighting alone have died, by the measure of Question 22 (100 fights taken as read, 2 levels at 10 dead in 1,000, 4 at 20, 6 at 40), and it goes on by talk as any word does. It says nothing of how dangerous a place is otherwise, and want of practice does not count. A reader adds the levels only when nobody is with them.
**What could go wrong**: the opening. In the unchanged worlds of seeds 781 and 783, 119 and 128 of 1,000 die in the first two days, before anybody could be warned, and 182 and 187 by day 30. Warned from the second morning on, fewer than 150 may die.
**The test**: seeds 781 and 783, day 0 to 170, against unchanged worlds, by the rule of Question 21. If it passes, it goes on to seeds 787, 789 and 791, whose unchanged worlds Question 24 makes, by the same rule over those three alone, before it goes into the game.
*Added 2026-12-25, still before any of its runs*: it runs on main with [D261](../../docs/DECISIONS.md#d261--a-lord-is-a-fight-for-a-company-on-every-floor), and the worlds to beat are those of Question 27's `ramp`: 44 floors, 179 late deaths, 249 ready, in both together.

**Before its runs (2026-12-26).** Rebased on `10c1765b6`, the change fails one test, `a_failed_harvest_empties_the_plots_and_leaves_nobody_unfed`: over its three worlds a side a failed harvest costs 32 per mille where 30 are allowed. Over 32 seeds it costs 5.1 with the change and 9.7 without; the change's
extra, seed by seed, is -4.8 with a standard error of 5.2. So three worlds were too few to tell, and it is no effect. The engines of `3781d82fd`, `c3e14ed83` and `10c1765b6` take the unchanged world of seed 787 a day on from days 30 and 150 to the same worlds, so the figures to beat hold.

**Result: it does not pass, and one world is enough to say so.** Reference, 1,000 people, frozen before its runs as [a trial](question-25-first.json) ([its table](question-25-first-verdict.tsv)).

| Seed 781 | Dead on days 120 to 170 | Floors | Ready on day 170 | Floors 1, 5 and 20 fall on day | Dead by day 30 |
|---|---|---|---|---|---|
| Unchanged (`ramp` of Question 27) | 99 | 22 | 113 | | |
| `warn` | 141 | 23 | 122 | 27.3, 55.8, 140.0 | 132 |

Both worlds together may have 134 late deaths and the first alone has 141, so seed 783 was stopped as it began, and seeds 787, 789 and 791 were not run. Floor 25 did not fall by day 170.

- **It works where it was not wanted.** 132 are dead by day 30, fewer than the 150 the rule asks for on average, as was feared. The unchanged worlds of this seed had 182 before the lords were changed.
- **It does not reach those it was for.** 122 of the 141 late dead are of level 18 and up. 23 of them died alone while scouting for a lord (15) or exploring (8), and of 61 more with those two plans the fight was no longer kept, so how many of these were alone is not known. They die on floors 19 to 24, where few have
  been before them: a town can only tell of a place once people have died there alone.

It cost 0.57 CPU-hours, where both stages in full would have cost about 2.5 and with their unchanged worlds twice that.

## Question 26: is a floor's lord anything to fear above floor 10?

*The survey was done while Question 23 ran; the test below is written before its runs.*

**Hypothesis.** Canon slows to about 13 days a floor after floor 25, and the world of Question 23 doesn't: it clears one every four days. In canon it is the lords that take the time, with raids of 44 to 48 people and heavy losses on floors 25, 50 and 75. Here they may ask too little.

**Evidence.** Seed 779, 10,000 people, unchanged rules. In 170 days 25 lords fell to companies of 3 to 16, and from floor 6 on to 3 to 9. Every one from floor 6 up fell at the first attempt, and nobody died in a lord's room from floor 11 up. `boss_odds` sends healthy people of the level a lord asks into his room, 16 times for each size (wins, and deaths in each fight):

| Lord of floor (day) | 1 person | 3 | 6 | 12 |
| --- | --- | --- | --- | --- |
| 2 (30) | 1, 0.56 | 5, 0.88 | 11, 0.50 | 12, 0.00 |
| 6 (60) | 1, 0.62 | 8, 0.94 | 14, 0.38 | 16, 0.00 |
| 16 (120) | 16, 0.00 | 16, 0.00 | 16, 0.00 | 16, 0.00 |
| 26 (170) | 16, 0.00 | 16, 0.00 | 16, 0.00 | 16, 0.00 |

**Cause.** A person has one point of combat experience and four more for each level, and accuracy, evasion, power and frame all rest on it. The lords of floors 2 to 10 follow the same scale, up to 41. Those of floors 11 to 100 have 12 to 20, while the people before them have 45 to 400: they can hardly hit, or keep from being hit. The ordinary creatures of those floors have the same 11 to 20, so what does kill people there is what strikes before they can defend themselves, as Question 22's survey found on floors 20 to 26. This question leaves the creatures alone and asks only about the lords.

**What was tried on the lord of floor 26**, 8 fights a size, with the experience its level gives (117):

| Force | Staying power | 3 people | 6 | 12 |
| --- | --- | --- | --- | --- |
| as now | as now | 8, 0.25 | 8, 0.00 | 8, 0.00 |
| as now | three times | 4, 1.62 | 8, 0.00 | 8, 0.00 |
| three times | three times | 0, 1.75 | 7, 1.25 | 8, 0.00 |

The last is nearest to what floors 2 and 6 ask. By the same recipe floor 16's lord is beaten by three 3 times in 8 with 0.50 dead and by six always, and floor 22's by three 5 times in 8 with 1.12 dead and by six always: they differ, as their techniques do.

That is still a party's fight, and canon sends seven parties, 44 people, to floor 1. The lords' own cards, which the floors were made from, recommend 18 to 24. Looking at how such a lord falls showed why more vitality does little against a company: he ends with seven tenths of it left, because his limbs are broken or his neck is. How sturdy his parts are (`bulk`) is what counts. With his level's experience, six times the force, six times the bulk and three times the staying power, 6 fights a size:

| Lord of floor (day) | 6 people | 12 | 24 | 36 |
| --- | --- | --- | --- | --- |
| 11 (90) | 1, 4.50 | 6, 0.67 | 6, 0.33 | 6, 0.00 |
| 16 (120) | 6, 0.00 | 6, 0.00 | 6, 0.00 | 6, 0.00 |
| 25 (150, people of level 26 to 29 for his 29) | 5, 0.67 | 6, 0.00 | 6, 0.00 | 6, 0.00 |
| 26 (170) | 1, 3.50 | 6, 0.67 | 6, 0.00 | not tried |
| 25 with twice the force and bulk and four times the staying power of that | 0, 4.00 | 6, 1.83 | 6, 0.83 | 6, 0.50 |

They differ as their techniques do: floor 16's scarecrow stays harmless, and that is for his own file to mend. Canon makes the bosses of floors 25, 50 and 75 far worse than their neighbours, and the last row does.

**Selection.** `lords`: every floor lord from floor 11 up has the experience of a person of his level, six times the force, six times the bulk and three times the staying power, and asks twelve people, two parties, in place of three. Those of floors 25, 50 and 75 have twelve times each, and ask twelve as well. More may come than are asked for, and nothing tells them how many to be. What a failed attempt teaches stays as it is: the next company must be a level higher than the one turned back. Lords of open country and all other creatures are unchanged, and so is everything up to floor 10.
*(This replaces a first form, one party of six and three times the force and staying power, before any world ran with either.)*

**The test**: seeds 781 and 783, 1,000 people, reference, day 0 to 170, against their unchanged worlds (27 and 26 floors). It passes when, in both worlds together,

- somebody dies in a lord's room above floor 10, or some company is turned back there, on at least a quarter of the floors cleared, so that a lord is a danger again;
- the climb does not stall: at least 20 floors fall in each, and no floor above 10 stands for more than 25 days once its lord's room is known;
- no more than a tenth more people die from day 120 to 170 than in the unchanged worlds, so that the danger is met by preparing and not paid in lives;
- as many, or more, people are ready for the next lord on day 170, and the lords do not kill faster than people grow up to them: over each thirty days from day 90, more become ready than die in lords' rooms.

If it passes, the next is one new world of 10,000 people, which can say how far it slows the climb; two worlds of 1,000 can't, because they have a tenth of the people to choose a company from.

**Result: too hard for a small world, and not in the game.** Seed 781 clears 18 floors by day 170 where the unchanged world clears 27, the test asks for 20, and floor 18 stood 26.6 days. Seed 783 was not run, because one world is enough to fail.

| Floor | Tries (day, people) | Dead in the lord's room |
| --- | --- | --- |
| 11 | 94 with 14 | 3 |
| 12 | 98 with 12 | 1 |
| 13 | 107 with 20 | 2 |
| 14 | 115 with 13, 116 with 21 | 5 |
| 15 | 121 with 12 | 4 |
| 16 | 128 with 13, 129 with 13, 136 with 13 | 4 |
| 17 | 142 with 12 | 5 |
| 18 | 149 with 13, 156 with 13, 169 with 15 | 6 |

What it was meant to do it did: a lord turns companies back, they come again a level higher, and some don't come home. 44 people die from day 120 to 170 where 117 do unchanged, though most of that is because the front is still below floors 20 to 26, where the ambushes are.
What stops the climb is mostly not the fight but the gathering. For floor 18 a call goes out every day from 145 on, 2 to 16 people turn up, and only on three days in 25 are there twelve. A world of 1,000 has too few people of the level.

## Question 27: may the lords grow with their floors?

*Written before its runs.*

**Hypothesis.** One party is what a thousand people can gather for most floors, and one party is enough of a company if the lords between floor 10 and 25 are only somewhat worse than floor 10's. Canon's own turning point is floor 25, and it climbs faster before it than after.

**Selection.** `ramp`: a lord has the experience of a person of his level and three times the staying power, as in Question 26. His force and bulk start at twice today's on floor 11 and grow by a fifth of today's with every floor, to eight times on floor 41 and above. He asks six people up to floor 24 and twelve from floor 25 on. Those of floors 25, 50 and 75 have twice the force and bulk of their place in the row, and twelve times the staying power.
Six fights a size against healthy people of the level: six people win 61 of 84 on floors 11 to 24 with 1.2 dead in a fight, and twelve win 83 of 84 with 0.25 dead.

**The test**: that of Question 26, unchanged, seeds 781 and 783.

**What it can't show, and what to watch.** The world of 10,000 people cleared floor 25 on day 168 with harmless lords, and the band closes on day 170. If the lords of floors 11 to 24 cost it even a few days, it falls out of that band, and the days have to be won back where the way up is searched, not by making the lords harmless again.

**Result: it passes, and goes into the game** ([D261](../../docs/DECISIONS.md#d261--a-lord-is-a-fight-for-a-company-on-every-floor)). Engine of [D260](../../docs/DECISIONS.md#d260--a-feast-may-open-a-hunt-that-closes-by-itself), 1,000 people, reference, day 0 to 170. Seed 783 was stopped on day 145 by a full disk and carried on with `extend` from day 140.

| | 781 unchanged | 781 `ramp` | 783 unchanged | 783 `ramp` |
| --- | --- | --- | --- | --- |
| Floors by day 170 | 27 | 22 | 26 | 22 |
| Dead on days 120 to 170 | 117 | 99 | 126 | 80 |
| Ready for the next lord on day 170 | 84 | 113 | 86 | 136 |
| Floors 11 up where a company was turned back, or somebody died in the lord's room | 0 of 17 | 7 of 12 | 0 of 16 | 7 of 12 |
| Longest a floor above 10 took, days | 6.0 | 11.1 | 8.9 | 11.8 |

- **A lord is a danger again**: 14 of the 24 lords cost a life or turned somebody back, and it took up to five tries (floor 18 of seed 781). Companies are of 6 to 15 people.
- **It is not paid in lives**: 179 die late where 243 did, 26% fewer. Part of that is the front being four or five floors lower, so it is no proof of a safer climb.
- **People grow up faster than lords kill them**: from day 90 to 120, 120 to 150 and 150 to 170, 114, 35 and 20 become ready in both worlds together, while about 25, 12 and 14 die in lords' rooms. The stock of the ready still shrinks after day 120, as it does unchanged, because more of them die exploring.
- **What it costs is pace**: 44 floors where 53 fell. In these worlds floors 11 to 22 take about seven days each in place of five.

Next is a new world of 10,000 people, which has ten times the people to choose a company from.

## Question 28: how far do real lords slow a world of 10,000?

*Written before the run.*

**What runs**: main with [D261](../../docs/DECISIONS.md#d261--a-lord-is-a-fight-for-a-company-on-every-floor), 10,000 people, production profile, one worker, a seed never run before (793), from day 0. It has no twin without the change: it is also the second of the worlds the bands' medians need, and floors 1 to 10 are untouched by D261.
**How far**: to day 170, then on with `extend` by the rules of Question 23, to day 390, or ten days after floor 40, or 40 days without a floor, or 12 GB of memory.
**What is asked**, by canon's bands: floor 1 on day 23 to 35, floor 5 on day 48 to 65, 150 to 250 of 1,000 dead by day 30, floor 25 on day 125 to 170, floor 40 on day 300 to 390.
**What I expect**: floor 40 later than day 246 and still before 300, because the lords of floors 11 to 22 cost the worlds of 1,000 people about two days each. Floor 25 may fall after day 170. That would not take D261 back: harmless lords can't be the way to keep a date. It would mean that floors 6 to 24 take too long for another reason, to be found in what their days are spent on.
**What would take it back**: a stall below a lord, or more people dying in lords' rooms over thirty days than become ready.

**As far as day 70** (main at 3781d82fd, seed 793, x86-64 cloud machine of 15 GB; the run goes on). The opening holds in a second world of 10,000 people, by canon's bands:

| Floor | This world | Seed 779 | Canon | Band |
|---|---|---|---|---|
| 1 | 26.7 | 23 | 28 | 23 to 35 |
| 2 | 39.1 | | 38 | |
| 3 | 46.5 | | 45 | |
| 4 | 55.9 | | 51 | |
| 5 | 63.0 | 60 | 55 | 48 to 65 |

178 of 1,000 are dead by day 30, where the band is 150 to 250, and 206 by day 70. The risk of a day falls from 16.2 in 1,000 living in the first ten days to 1.2 in the next ten and to between 0.65 and 1.2 after that. Floor 5 falls near the late edge of its band in both worlds, eight days after canon's.

**On day 170** (same run): 21 floors down (22 stood here first; floor 22 fell on day 171.5), where seed 779 had 25, so floor 25 misses its band, as expected.

| Days | 0 to 30 | 30 to 60 | 60 to 90 | 90 to 120 | 120 to 150 | 150 to 170 |
|---|---:|---:|---:|---:|---:|---:|
| Dead, seed 793 | 1,786 | 213 | 223 | 104 | 68 | 86 |
| Dead, seed 779, before D261 | 1,761 | 184 | 236 | 103 | 100 | 164 |

523 people are ready for the next lord, where 375 were in seed 779. In the last twenty days 184 became ready, 51 of the ready died and 133 fell behind what the next lord asks. The risk of a day comes to its lowest, 0.25 in 1,000 living, on days 140 to 150, and is back at 0.70 on days 160 to 170: the second rise is there still, at some two thirds of the 1.1 of seed 779.
The lords of floors 11 to 22 stood 14 attempts by companies of 6 to 15. Those of 11 and 18 each threw one back, and 16 people died in the twelve rooms, none to four a lord. Each floor from 11 to 22 took 4.9 to 8.0 days. Two seeds are not a twin pair, so none of this says how much is D261's and how much the seed's.

**On day 270** (carried on from day 170 with `extend`, same engine and content): 33 floors down, where seed 779 had cleared its 42nd by day 257.

| Floor | 25 | 26 | 27 | 28 | 29 | 30 | 31 | 32 | 33 |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| Fell on day | 191.7 | 199.1 | 204.6 | 219.5 | 226.6 | 235.5 | 244.8 | 253.3 | 258.4 |
| Attempts | 2 | 1 | 1 | 1 | 1 | 2 | 1 | 3 | 1 |
| Dead in the lord's room | 14 | 4 | 1 | 3 | 2 | 7 | 2 | 5 | 3 |

Floor 25's lord threw back a first company of thirteen and fell to thirteen more the day after; its fourteen dead are the most of any lord so far.
*The risk* of a day goes from 0.7 to 1.4 in 1,000 living over days 160 to 200, and stays between 0.7 and 1.2 from there to day 270. 320 of 1,000 are dead. Of 245 people of level 18 or above who died on days 170 to 210, 71 died on one ground, The Stand on floor 23, mostly exploring; 28 died to lords, and some 30 of wounds after the fight.
*Those ready* for the next lord: 523 on day 170, 469 on 220, 374 on 240, 429 on 270. Over days 240 to 270, 156 became ready, 63 of the ready died and 38 fell behind; 13 people died in lords' rooms.
*What held floor 28 up for fifteen days* was not strength. 424 to 469 people were ready for its lord, who asks twelve, and 162 calls went out, 35 of them on one day, most with 12 hours' notice. People join the earliest call they know of, so the willing were spread over many calls and hardly any reached twelve.

**Result: floor 40 falls on day 321.3**, inside its band and 25 days before canon's 346. The run stopped on day 332, ten days past it, with 41 floors down.

| | Seed 793 | Band | Canon | Held? |
|---|---:|---:|---:|---|
| Floor 1 falls on day | 26.7 | 23 to 35 | 28 | yes |
| Floor 5 | 63.0 | 48 to 65 | 55 | yes |
| Dead by day 30, in 1,000 | 178 | 150 to 250 | about 200 | yes |
| Floor 25 | 191.7 | 125 to 170 | 145 | no, 22 days late |
| Floor 40 | 321.3 | 300 to 390 | 346 | yes |

Floors 26 to 40 take 8.6 days each on average; floor 28 (14.9) and floor 34 (19.0) take the longest. Of the lords from 34 on, those of 35 and 37 threw a company back. 362 of 1,000 are dead on day 330, and from day 210 on the risk of a day stays between 0.8 and 1.5 in 1,000 living. Neither ground for taking D261 back came to pass: no stall below a lord, and over days 270 to 300, 86 became ready while fewer than twenty died in lords' rooms.
**What it doesn't show.** One world: two big worlds now hold floors 1 and 5, one holds floor 25 and one floor 40, each of the two on different rules.
**What it does show is a front that wears thin.** Those ready went from 429 on day 270 to 357 on day 300 and 272 on day 330. Over days 270 to 300, 86 became ready, 86 of the ready died and 72 fell behind. Only 102 people stood within nine levels below, and 6,269 further down. People of levels 17 to 30 gain four to eleven levels in those thirty days and more than one in five of them die; people of levels 9 to 12, most of them hunters, gain about one. Question 29 asks why.

## Question 29: do people who agree to hunt together wait for nothing?

*Written before any run of it.* The front of seed 793 wears thin because hardly anyone comes up behind it. On day 330 the 129 hunters of level 10 wait 16.4 hours a day, hunt 1.1, and gain a fortieth of a level; on day 90 those of level 8 wait 14.7 hours. A quarter to a half of the fields of floors 1, 2 and 4 to 10 are hunted empty at any hour while those of floors 11 to 41 stand full.
**A first guess was wrong.** The production profile passes a quiet day in town in one step, for hunters too, and pays them by a table for level 1. Without that step they wait 16.0 hours and hunt 1.5.
**The cause found** is in how a company comes together. Whoever asks somebody along sits down to wait for as long as the invitation stands, six hours. A yes puts the other in the company only when what the leader is doing is over, and what the leader is doing is that wait. So both sit it out, and the promise stays open beside them. A no doesn't end the wait either.
**The change** (`answered`): an answer ends the wait of whoever asked, and somebody who comes to the company of a leader who waits is in it at once. Hunts, journeys and rests are still finished first. Nobody is made to accept, and no number changes.
**What I expect**: more hunting among the middle ranks, so more people ready for the next lord and a somewhat quicker climb; more deaths at low levels, because more people are out; and fewer of the lone deaths at the front, because companies set out the same hour.
**The test**: seeds 781 and 783, 1,000 people, reference profile, day 0 to 170, against the two worlds of Question 27 (44 floors, 179 dead on days 120 to 170, 249 ready). It is a fault and not a balance choice, so it lands unless it does harm: floor 1 outside day 23 to 35 or floor 5 outside 48 to 65, more or fewer than 150 to 250 of 1,000 dead by day 30, floor 25 before day 125, more late deaths, or fewer ready. If it does, what it upsets is looked for before anything is tuned.

**A first run stopped itself.** On day 79 seed 781 came to a minute that did not end: people left a company, were asked back, said yes, and left, 64,001 decisions in one minute. The long wait had kept that from happening. Now whoever came and went again is not asked back by the same person within the hour, and both worlds were begun again.
**Added before its run**: worlds of 1,000 are too small to show a front that thins, which only the large world did, after day 170. So the same fork as in Question 30 is run here too, from day 200 to 220 of seed 793 with 10,000 people and this change alone, and read against its own past: how many hours the hunters of levels 8 to 12 wait and hunt, how many levels the middle ranks gain, how many are ready on day 220, and who dies. The change does what it was made for if those hunters hunt at least twice as long. If they do not, the cause is not the one named above.

**Result in the two small worlds: it misses, narrowly.**

| seed | floors by day 170 | floor 1 | floor 5 | dead by day 30 | dead days 120 to 170 | ready on day 170 |
|---|---|---|---|---|---|---|
| 781 | 21 (was 22) | 23.0 | 53.3 | 188 | 68 (was 99) | 96 (was 113) |
| 783 | 24 (was 22) | 22.6 | 46.7 | 184 | 107 (was 80) | 94 (was 136) |

Together 45 floors against 44, 175 late dead against 179, and 190 ready against 249. In 783 floors 1 and 5 fall just before their bands open, and fewer are ready, so by its own rule it does not land from this. The fork in the large world is still to say whether it does what it was made for.

**Result in the fork: half of what was asked.** Everyone of level 8 to 12 who hunts for a living was followed decision by decision for one day (`tmp_wait`, 636 people on day 220 without the change, 624 on day 210 with it):

| hours a day | without | with |
|---|---|---|
| waiting | 13.0 | 10.1 |
| hunting | 1.04 | 1.58 |
| resting | 2.1 | 3.5 |
| making, travelling, foraging, company | 4.9 | 5.6 |

They hunt half as long again, and twice was asked. The cause named above is real and is not the whole of it. The rest shows in the same decisions, by the plan each person held while they waited:

- **Alone, having asked somebody along: 2,153 hours without the change, 1,056 with it.** They sit for up to six hours. The person asked is busy, and nothing ends the wait.
- **Already leading company, and asking one more: 1,734 hours, and 651 with it.** The plan to gather company and hunt begins by asking somebody, whoever is there already. So two people who could set out ask a third and sit down again, for hours, all day.
- Just joined, waiting for whoever leads: 782 hours, and 308 with it.

**Second form, written before its run** (`gather`, on top of the change above):
1. **Whoever leads company sets out with it.** The plan to gather company and hunt counts that part as done. Others can still be asked on the way.
2. **An invitation to come along now is awaited for an hour**, not six. After that they go without, where the ground suits one person alone, or make another plan.

A company that gathers for the way to a boss's room is left as it is, since there the danger of the place says how many must come. The test is the same: the fork from day 200 to 220, the same people followed on day 220, and twice the hours hunted, 2.1 of them. Then seeds 781 and 783, within the bounds above. If the opening comes too early again, that is looked at as a question of its own: people who waste no days may need the first floors to be what canon says they were.

**Result of the second form in the fork: better, and still short.** On day 220, 706 such people hunted 1.83 hours each and waited 8.75, where the world without it had 636 at 1.04 and 13.0. Together they hunted almost twice as many hours, but each of them 1.76 times and 2.1 hours was asked, so it does not land from this. 475 were strong enough for the next lord, against 469. 161 died in the twenty days, where 124 had without the change and 133 with its first form. Nearly half of the waiting that is left, 1,823 hours, is of people who hold no plan at all.

**Why they hold none.** They gave up. A person who fails at an aim three times in a day drops it until the next morning's thinking. Of 552 aims to gain a level taken up that day, 532 were dropped after three failures and 25 were met. The failures were counted by the step they happened at (the commonest forty kinds, 1,066 for this aim):

| what failed | times |
|---|---|
| somebody asked along said no, or their yes came to nothing | 455 |
| the asking itself: a party is full, or the person has gone | 325 |
| the way to the ground | 243 |
| anything else | 43 |

So three people who are busy cost a hunter the day. That is not what a refusal costs anybody.

**Third form, written before its run** (`undaunted`, on top of the second): **whoever wanted company for a hunt and is turned down goes without.** A no, or an invitation that cannot be made, costs them that companion and is no failure at the aim. Whether the ground suits one person alone is weighed as it always is, and the next round of the same plan asks somebody else. Nothing else about failing or giving up changes. **What I expect**: well over two hours hunted, most of the people without a plan gone, more invitations sent, and more people hunting alone, which may cost lives. **The test** is the one above: 2.1 hours in the fork from day 200 to 220, then seeds 781 and 783. It is dropped if deaths in the fork's twenty days rise by more than a tenth.

**Result of the third form in the fork: the hours are there, and the lives they cost are too many.** 704 people hunted 2.11 hours each and waited 7.2, so the first half of the rule is met, just. A no is no longer the end: 306 aims to gain a level were dropped that day where 532 had been. But 147 died in the twenty days, against 124, a fifth more where a tenth was allowed. **It is dropped by its own rule.**

| who died in the twenty days | without | third form |
|---|---|---|
| to level 7 | 4 | 12 |
| level 8 to 10 | 10 | 22 |
| level 11 to 17 | 1 | 5 |
| level 18 and up | 109 | 108 |

(`deaths`.) The front is no worse off. All of the difference is among people who hunt to grow, and for levels 8 to 12 an hour's hunting is as deadly as it was, about 0.75 dead for each 1,000 hours. They simply hunt more than twice as many. So people here sit in town for want of company, and that is also what keeps them alive. Nothing that only sends them out more can pass; an hour out has to become safer first, by wounds that heal, by warnings heard in the morning, or by company that comes. Should one of those land, this form may be asked again with it, as a question of its own, on worlds it has not seen.

## Question 30: why do 400 willing people answer 162 calls?

*Written before any run of it, and tried apart from Question 29.* Floor 28 stood for fifteen days with 424 to 469 people strong enough for a lord who asks twelve. Everyone who was ready and knew of no call they could answer sounded their own, up to 35 on a day, most with twelve hours' notice, and people answer the earliest they know of.
**What is looked at first**: whether the calls of one day knew of each other; how many callers would have answered another's call had they heard of it; why companies of ten to fifteen names came apart at the muster; and whether Question 29's change alone alters any of it.
**What may be tried** is what people could do for themselves: a caller who hears of a fuller call may offer to bring their own names to it, and each of those is free to say no; names gather around callers whose earlier musters set out; guilds ask their own members first. Not tried: a notice board that knows everything, a merger nobody agreed to, weaker lords, or leaving calls scattered because it keeps the date.
**What I expect of a cure**: floor 28 in under eight days instead of fifteen; floor 25 some days before 191 and still perhaps after 170; and floor 40 well before 321, maybe before 300. That would be a truer world with a quicker climb, and what then slows it must be found in exploration, preparation or the lords themselves.
**What the first look found** (seed 793, days 207 to 219, read back from the run). 162 calls were sounded by 69 people, all at Quarrel Ford; 156 came to their hour and 153 of those had too few names, 48 of them the caller's alone. The people were there: at the hour of each failed muster about 97 others strong enough stood in the same town with no raid. 116 people ever asked to sign.
1. **Nobody can see a call filling.** A person weighs how many have signed only after signing. Before that they see the caller's own party and nothing else, although the call hangs in the town where they stand.
2. **They answer the earliest call, not the fullest**: 286 of 518 requests went to a call while one with more names stood open.
3. **A caller never gives up a call of their own.** 157 were sounded while another was open, and two callers asked to join someone else's.
4. **Names come and go.** One in five requests was turned down by the caller, 48 names were missing at the hour and 8 had been withdrawn.

The guess that calls did not know of each other was half right: they hung side by side, and a person keeps at most eight in mind.
**The change** (`board`): whoever stands in the town where calls hang reads on each how many names it bears, the caller's among them, and forgets nothing by having too many to remember. They answer the fullest, as far as the lord asks for names, and among equals the first to set out; the names they see count for a call as they always have once signed. Whoever stands on a call that has fewer others than another shows, its caller too, may take their name off and ask to sign the fuller one, whose caller has to be there and is free to say no. Nobody is let down by a name crossing to a fuller call against the same lord. Elsewhere than in that town nobody knows how a call fills. No call is merged by anyone but the people on it, and no lord is weaker.
**The test**, apart from Question 29's change. First the same people: seed 793 forked at day 200 with 10,000 people and run to day 230 with nothing else changed, against its own past, where floor 28 stood from day 204 to 219 and floor 29 followed. Then seeds 781 and 783 from day 0 to 170 as in Question 29. It is kept if floor 28 falls in under eight days in the fork, no more of its raiders die for each lord felled than before, and the two worlds stay within Question 29's bounds. What it does to the dates of floors 25 and 40 is reported and is no reason to drop it.

**Result of the first form, in the fork: it misses.** Floor 28 opened on day 207.0 and fell on day 222, fifteen days again. The calls did what was hoped: to day 220, 41 were sounded where 162 had been, 24 people sounded them where 69 had, 161 of 227 who asked were signed and 170 kept their hour. Three companies set out. None reached the lord.
- **A company of just enough comes to nothing.** On day 217 two of exactly twelve set out, and each was at an end when one person turned back, after 90 and 125 minutes. One of fifteen on day 215 lost four in its first hour, while it still ate and made ready in the town.
- **The change made that worse.** It has people answer the fullest call only up to the twelve the lord asks, so names spread again once a call has twelve. At the hour one in ten who signed is missing.
- The first call came three days after the floor opened, when the way to the lord was found. That is exploring and not coordination.

The world's own past says the same. Three companies set out against floor 28 there too. Two had exactly twelve and were at an end when one person turned back, one of them seven hours out; the third had fourteen, lost one at once, and won.

**Second form** (`board` with some to spare): a call is worth joining over another until it has a third more names than the lord asks, sixteen for twelve. Nothing else is changed, and the same test stands.

**Result of the second form: no better, because it never mattered.** To day 220 the fork is the same world as with the first form, call for call: the same 41 calls, the same three companies of 15, 12 and 12, and floor 28 still standing after 13 days. Sixteen is only wanted of a call that already has twelve, and only four calls in 41 were ever asked for by that many. It was stopped there. How calls are shared out is not what keeps a company small, so neither form lands from this, though a town where calls show their names needs 41 of them where it needed 162.

## Question 31: who may be asked at all?

*Written before any run of it.* The second form of Question 30 pointed at the people rather than the calls. Counted in the world of seed 793 (`tmp_ready`, everyone alive and strong enough for the lord who stands in the way):

| day | next lord | strong enough | want the lord dead | scouts | brokers | with a serious wound | of those who want it, with one |
|---|---|---|---|---|---|---|---|
| 170 | floor 22 | 523 | 142 | 292 | 71 | 298 | 70 |
| 210, with Question 30's change | floor 28 | 450 | 113 | 246 | 81 | 345 | 94 |
| 220 | floor 29 | 469 | 91 | 240 | 104 | 308 | 64 |
| 270 | floor 34 | 429 | 120 | 186 | 83 | 275 | 71 |
| 330 | floor 42 | 272 | 85 | 120 | 38 | 190 | 62 |

Only a frontliner ever takes the fall of a lord for an aim. A scout wants to find new ground and to sell what they learn, and never gives a thought to the one thing that stands between them and all the ground above. So they cannot sound a call, answer one, or look for the way to the room, however strong they are and however well they know the caller. Of the 450 strong enough on day 210, 294 were exploring.
**The change** (`scouts`): a scout also wants the lord dead, below both of their own aims: finding ground weighs 1,000 with them, selling what they know 500, and this 400. Nothing else changes. They still judge for themselves whether they are strong enough, whole enough and trust the caller, and they may turn back.
**What I expect**: more names to a call, companies of more than twelve, floors 25 and up quicker by days; the way to the room found sooner, since scouts will look for it; and somewhat more deaths of scouts in boss rooms, perhaps fewer alone on new ground.
**The test.** First the fork of seed 793 from day 200 with 10,000 people, with this change alone and then with Question 30's too, to the fall of floor 28 or day 220. A form is worth small worlds if floor 28 falls in under eight days. Then seeds 781 and 783 from day 0 to 170, with Question 29's bounds and the 44 floors, 179 late dead and 249 ready of Question 27. If the opening leaves its band because scouts join the first raids, that is a finding about the opening and not a reason to hold scouts back.

**Result of the change alone, in the fork: it misses.** Floor 28 opened on day 207 and stood on day 220. On that day 354 of 491 strong enough wanted the lord dead, where 91 of 469 had. It did not help them: 74 people sounded 177 calls, 337 of 474 who asked were signed, and the fullest call had eleven. More hands without a way to see where they are wanted scatter over more calls. Two other things show in the same count: 223 of the 354 carry a serious wound, and 278 of the 491 were exploring that evening while 95 stood in the floor's town. Next, both changes together.

**Result of both changes together, in the fork: the best so far, and it misses.** Floor 28 opened on day 207 and its lord fell to a company of twelve that set out on day 219.0, twelve days, where fifteen had been and under eight was asked. To then 32 people sounded 51 calls, 191 of 265 who asked were signed, and six calls bore twelve names or more, one of them sixteen, where scouts alone never got past eleven. A first company of fifteen set out on day 217.7 and came apart.

## Question 32: where does a company go that is two short?

*Written before any run of it.* With calls that show their names and scouts who answer them, the musters of days 212 to 217 brought 9, 8, 7, 8, 8, 10, 11, 10 and 10 of the twelve the lord asks. Then everyone went home. All 156 who kept the hour of a muster of four or more were followed (`tmp_short`):

| the next call they stood on | people |
|---|---|
| set out within 14 hours | 32 |
| within 38 hours | 47 |
| later | 29 |
| none before the lord fell | 48 |

So four in five of a company that was nearly large enough are gone from the next, which begins again from one name. 27 gave up an aim in the half day after, since an hour kept with too few beside them counts as a failure of their own.
**The change** (`hold`, with both of the others): **a company too small for its lord puts the hour off instead of going home.** When the caller and at least half as many as the lord asks have come, and no call beside theirs has more names to go to, the hour moves by the notice every call gives, half a day. Whoever came keeps their name on it, hears the new hour, and may take the name off again and be thought no worse of. Whoever stayed away has let the others down, as before. The lord asks what he asked, and nobody is signed who had not signed.
**What I expect**: a company of twelve or more within two or three half days of the first muster of six; fewer calls again, perhaps thirty; floor 28 in under eight days. If companies then turn back or die more, preparation is what is short, and not hands.
**The test** is the one above: the fork of seed 793 from day 200 to 220, under eight days for floor 28, and no more raiders dead for each lord felled than before. Then seeds 781 and 783 from day 0 to 170 within Question 29's bounds. What it does to the dates of floors 25 and 40 is reported and is no reason to drop it.

**Result in the fork: it does what it was made for.** Floor 28 opened on day 205.8. Twelve calls were sounded for it, by ten people, where 162 had been. One on day 211.2 had too few at its first hour and was put off twice; it grew to 26 names, sixteen of them came, and on day 212.9 they set out and won at the first try. That is **a little over seven days**, where fifteen had been and under eight was asked. Floor 29 opened after it and fell in the same way: nine calls, one put off once with 34 names on it, and twenty people who set out on day 217.3 and won. On day 220 floor 30 is open.

| who died in the twenty days | without | with |
|---|---|---|
| to level 7 | 4 | 9 |
| level 8 to 10 | 10 | 14 |
| level 11 to 17 | 1 | 4 |
| level 18 and up | 109 | 124 |
| of all, in a fight with a lord | 4, for one felled | 3, for two felled |

So no more raiders die for each lord felled. More people die all told, 151 where 124 had, and **the faster climb is not why**. Counted before and after the lord of floor 28 fell on day 213:

| dead | days 200 to 213, without | with | days 213 to 220, without | with |
|---|---|---|---|---|
| to level 17 | 7 | 18 | 8 | 9 |
| level 18 and up | 65 | 81 | 44 | 43 |

All of the difference comes while both worlds stand before the same lord. Eleven of the 27 are people of low level, whom calls and lords do not touch, so chance alone makes differences of that size between two forks. Sixteen are at the front, eleven of them exploring and three training for the lord, which may be chance too or may be scouts who set out for more. One fork cannot tell. An earlier text of this paragraph blamed the new floors, and was wrong. The two small worlds are judged on late deaths, as was written before.

**Result in the first small world: worse than without.** Seed 781 clears 22 floors, as many as before. Floor 1 falls on day 22.7, a few hours early, and floor 5 on day 53.4; 185 are dead by day 30. From day 120 to 170 113 die where 99 had, and 69 are ready on day 170 where 113 were. Of the 103 dead of level 18 and up 50 were exploring, 33 scouting a lord's room and 14 with a raid.

Seed 783 was stopped on day 50. To meet the rule the two together needed 249 ready, so 180 in that world alone, and no world of 1,000 has had more than 136. **The form with all three does not land.**

**Another form, written while seed 783 still ran** (`stay`): Question 30's calls that show their names, and companies that stay together, **and scouts left as they are**. It is the one pair of the three that was never tried; the text of the plan above had taken it for granted that scouts were needed. In the fork the lord fell to people who had stayed together, and scouts who want him dead look for his room, each alone; that this is what killed the more of them is a guess, as in the large world the unchanged past had as many dead at it.
**What I expect**: fewer names to a call than with the scouts, a company of twelve all the same, a day or two later; and front deaths back where they were. **The test** is the same: under eight days for floor 28 in the fork of seed 793, then seeds 781 and 783 from day 0 to 170, 44 floors, 179 late dead and 249 ready. If it takes longer than eight days it misses, and the choice between hands and lives is then a question of its own.

**Result of `stay` in the fork: it misses, by a day.** Floor 28 opened on day 205.8 and its lord fell to fifteen people who set out on day 214.6, nearly nine days, where fifteen had been and under eight was asked. Fifteen calls were sounded by thirteen people; the one that won was put off twice and grew to 19 names. Floor 29 fell in the same way on day 219.6 to nineteen people, after seven calls, where the world's own past took until day 227 and 41 calls. Nobody was turned back. 135 died in the twenty days, against 124 without a change and 151 with the scouts.

## Question 33: does a company that stays together hold where it was not thought of?

*Written before its run.* Question 32's eight days were set for a change with more hands in it. The rule stays as it is, and `stay` missed it. What it was made against is another thing: strong people who scatter over calls for one lord. So that is asked again, in days of the large world that suggested nothing.

Read from the past of seed 793 to day 330, floor 28 was not the worst. Floor 34 stood nineteen days, from 258 to 277, and 103 people sounded 300 calls; 1,046 times somebody asked to sign. Floor 35 then took nine days and 79 calls, floor 36 five and 13.
**The test**: `stay` alone from day 270, when floor 34 had already stood eleven days, to day 300. It passes if
- the lords of floors 34, 35 and 36, whose conquerors set out in the past on days 277.0, 286.5 and 291.1, are all down by day 286, so that they stand sixteen more days in all and not over twenty-one;
- the calls sounded for the three from day 270 are at most half of the 265 of the past;
- no more raiders die for each lord felled, and no more than a tenth more people in all by day 300, where 229 died.

If it passes, seeds 781 and 783 from day 0 to 170 decide whether it does harm, by Question 29's bounds, and then it lands. If it does not, the scattering has another cause above floor 30, and it is looked for there.

**Result in the fork: it passes.** Seed 793 from day 270 to 300, 10,000 people, `production`, one worker.

| | the past | `stay` |
|---|---|---|
| floor 34, conquerors set out on | 277.0 | 271.7, 17 people |
| floor 35 | 286.5 | 277.2, 12 people |
| floor 36 | 291.1 | 283.3, 23 people |
| calls for the three from day 270 | 265 | 41 |
| dead in a fight with a lord | 8, for three felled | 10, for four felled |
| dead in the thirty days | 229 | 241 |

Floor 34 fell in the second day of the fork, though it had stood for eleven. Floor 37 fell as well, on day 289.6, after 13 calls, where the past sounded 101 to day 302. The raiders dead for each lord are 2.5 against 2.7, which is no difference. The twelve dead more in all are within the rule, and none of them is at the front: of level 18 and up 200 died where 201 had, and below level 14, whom no raid touches, 41 where 28 had.

What it does not mend: floor 34 fell to 17 people of the right strength who had been there all along. So the front above floor 30 waited for agreement and not for strength, and the lords from here on will meet companies sooner than this world's dates suggest. Those dates were bought with scattered calls and are not to be calibrated on.

Seeds 781 and 783 follow, from day 0 to 170.

**Result in the small worlds: by the rule it does not land from them.** Seed 781 clears 22 floors, as many as before, floor 1 on day 25.7 and floor 5 on day 54.4; 182 are dead by day 30 and 92 die from day 120 to 170, where 99 had. But 81 are ready on day 170 where 113 were, and the two worlds had to keep 249 between them. So 168 would be needed in seed 783, and it was stopped on its eighth day. (The disk ran full on day 163 of seed 781, which went on with `extend` from day 150.)

## Question 34: does staying together do harm in a whole world, from its first day?

*Written before its run.*

**What the small worlds can tell.** This is the third change in a row to miss the 249, and the three changes have little in common. Worlds of 1,000 under rules as good as the same had 68 to 113 late dead and 69 to 136 ready for the next lord on day 170, and `ramp`, whose two worlds set the bound, was taken because its two were good. A bound of "not one fewer" set by a lucky pair turns away most changes that do nothing at all. The old verdict stands as it was written: from seeds 781 and 783 `stay` does not land. The question goes to a world that can answer it. In 10,000 people chance weighs a third as much, and there are companies of twelve to speak of.

**The test**: `stay` with 10,000 people, seed 793, production, day 0 to 170, beside the natural world of Question 28, which is the same seed under the rules without it. The two part at the first call for a lord, so they are two worlds and not one. It lands if
- floor 1 falls on day 23 to 35 and floor 5 on day 48 to 65, 150 to 250 of 1,000 are dead by day 30, and floor 25 does not fall before day 125;
- from day 120 to 170 no more than 177 die, which is 15 percent more than the 154 without it. Two equal worlds would differ by that much one time in ten;
- on day 170 at least 445 are ready for the next lord, which is 15 percent fewer than 523.

**What it is for besides.** If it lands, this is the world that goes on toward floor 50, with the healed wounds of Question 24 tried beside it in small worlds or after it. Floor 25 fell on day 191.7 without the change; when it falls with it is a finding and is not judged.

**Result: it does not land.** The opening and the pace hold; the two counts of the late days miss, both by far. Engine and content of main at 3781d82fd with `stay`; x86-64 cloud machine of 15 GB, one worker.

| | `stay` | Without it (Question 28) | Rule | Held? |
|---|---:|---:|---|---|
| Floor 1 falls on day | 26.7 | 26.7 | 23 to 35 | yes |
| Floor 5 falls on day | 59.3 | 63.0 | 48 to 65 | yes |
| Dead of 1,000 by day 30 | 179 | 178 | 150 to 250 | yes |
| Floors down on day 170 | 24 | 21 | 25 not before day 125 | yes |
| Dead on days 120 to 170 | 239 | 154 | at most 177 | **no** |
| Ready for the next lord on day 170 | 230 | 523 | at least 445 | **no** |

- **Most of the extra dead died on ground the other world had not reached.** Of people of level 18 and above, 143 died where 73 had, and 63 of the 143 died on floor 23, 46 of them on The Stand. The other world opened that floor on day 171.5 and then lost 61 people on The Stand by day 200. Below level 18, 96 died where 81 had.
- **For the same floors about as many died.** From day 120 to 170 `stay` went from 15 floors to 24 and lost 239. The other world went from 14 floors on day 120 to 23 on day 180 and lost 240.
- **So the climb is paid for in people, and this change makes it quicker, not dearer.** That is seen after the fact, on one world a side, and does not mend the verdict. The rule compared two worlds on the same day, which is the wrong measure for a change whose point is to climb without waiting. The count of the ready suffers from the same thing: it is taken against floor 25's lord here and floor 22's there.
- **What follows.** `stay` stays out. A next question about it compares worlds on the same floors, in a world of its own, with the rule written before. And the ground of floor 23 needs its own answer; the warnings of Question 25 are the first.

## Question 35: does the natural world climb on to floor 50?

*Written before the run.*

**What runs**: the world of Question 28 (seed 793, 10,000 people, production, one worker), under the rules it has had from its first day, which are main's, and with nothing tried in it. It goes on with `extend` from its stored day 330, when 41 floors were down.
**How far**: ten days past the fall of floor 50, or to day 480, the last day of the band, or 40 days without a floor, or 11 GB of memory, or 2.5 GB of disk left, whichever comes first.
**What is asked**: floor 50 on day 390 to 480; canon has day 414. Besides that: days a floor, deaths for each 1,000 living, how many are ready, and what a floor waits for. Floors 41 to 49 are not tuned for this run and will not be while it runs.
**What I expect**: floor 50 between day 400 and 430 if the pace of eight days a floor holds. Floor 50's lord is one of the three great ones and may throw a company back. 272 were ready on day 330 where 429 were on day 270, so what could stop it is too few people, and not the way up.

**Result: it stalls below floor 50.** Lived 2026-12-26 on the x86-64 cloud machine of 15 GB, production, one worker, 35 to 70 seconds a day, 1.4 GB. The eight floors after day 330 fell on days 336, 342, 353, 360, 366, 375, 392 and 397 (floors 42 to 49), 8 days each on average, and none in the forty days after, so it ended on day 437 by its own rule. The band is still open, so this is no miss of the band; it is a front that has run out.

| | Day 330, floor 42 is next | Day 430, floor 50 is next |
|---|---|---|
| Level enough for the next lord | 272 | 126 |
| Of them frontliners | 111 | 34 |
| Of them scouts | 120 | 58 |
| Frontliners alive, of any level | 287 | 102 |
| Hunters alive of level 10 to 19 | 724 | 630 |
| Hunters alive of level 20 and up | 16 | 144 |

**What floor 50 waits for is people.** Three raids gathered for it in thirty days. Fourteen set out on day 401 and never came; thirteen of level 60 to 62 came to the lord on day 407, fought and withdrew, nobody dead; twelve gathered on day 424 and did not come either. Of the 126 only 28 want this lord dead.
**The front is one generation.** Nearly everybody near it stands at level 60 to 62, and only 30 people stand between levels 50 and 59, and 31 between 45 and 49. In those hundred days 219 frontliners died and about 34 people took up the calling. The hunters below gain a few levels in a hundred days. That was the finding of Question 28 at floor 40, and the cause of it looked for in Question 29 is still there. Question 40 takes it up again.

## Question 36: do people who gather for a lord get there, and what does it cost on the same floors?

*Written before its runs.*

**What suggested it.** Two ignored tests of guild raids (`make mechanisms`) failed since [D261](../../docs/DECISIONS.md#d261--a-lord-is-a-fight-for-a-company-on-every-floor), because they sent five to eight people to lords who now ask twelve. With guilds large enough they went on failing, and showed what the large world shows too: of 48 raids that gathered for floors 26 to 42 in the world of Question 28, 23 came to the lord's room.
**The change** (`kept-word`), on top of `stay`:
- **A caller wants raiders.** Volunteers were weighed by the caller's own ambition, so one of little ambition turned everybody away. A fit volunteer is now refused only for what is held against them, and a guildmate who writes from elsewhere is taken at their word.
- **A gathered raid is a promise still being kept.** Coming to the muster counted as all a raider had promised, so any meeting with a friend that evening weighed more. The word now weighs on the way what it weighed on the call: with their loyalty, the caller, the others who came and their own wish to see the lord dead. It holds while what the leader does serves the raid. Whoever is hurt, shaken, not up to the door or cares more for something else still leaves.
- **The leader sets out.** A leader carried on with the plan they had before the raid gathered, an evening at the tavern in the test. That plan now gives way to the raid unless it is worth more to them.

**First, whether it does what it is for**: the world of Question 28 from its stored day 300 to 330, 10,000 people, against its own past. At least three in four gathered raids come to the room, and no more raiders die for each lord felled than before. If not, it goes no further.
**Then what it costs**: a new pair of worlds from day 0, seed 797, 10,000 people, production, one with `kept-word` and `stay` and one without. They are compared **on the same floors and not on the same days**, as Question 34 taught. It lands if
- in the changed world floor 1 falls on day 23 to 35 and floor 5 on day 48 to 65, 150 to 250 of 1,000 are dead by day 30, and floor 25 does not fall before day 125;
- from the fall of floor 10 to the fall of floor 24 no more than 15 percent more people die than in the other world;
- on the first stored tenth day after floor 24 falls, no more than 15 percent fewer are ready for the next lord.

The world without the change is also the third of the natural worlds that the bands' medians need.

### What came of it

*2026-12-26. The world of Question 28 (10,000 people, seed 793, production) from its stored day 300 to 330 on `stay3`, against its own past. `raid_funnel`, `deaths`, and every gathering and attempt read one by one.*

**It fails its first step and goes no further.**

| Day 300 to 330 | With `kept-word` | Without |
|---|---:|---:|
| Raids that gathered for a floor's lord, but for one still on its way on day 330 | 14 | 11 |
| Of them came to his room | 9 (64%) | 6 (55%) |
| Floors down on day 330 | 39 | 41 |
| Killed by lords, field lords with them | 16 | 11 |
| Lords felled, field lords with them | 6 | 9 |
| Dead from all causes | 206 | 200 |

Three in four were asked, and no more raiders dead for each lord. Both are missed: 2.7 died for each lord against 1.2. The numbers are small, and one lord (floor 37) makes most of the difference, holding five raids off where the other world beat him with its second.

**What it shows all the same.** Of the five raids that never came one was forestalled by another, and the other four did not lose heart on the way. Between one and seven people left at the gate, within the first hour or so, and with fewer than the lord asks (`raid_min_size`, twelve) the engine breaks the whole raid up. Twice exactly twelve or thirteen had come, and the first or second to leave ended it.
Once a raid broke up in the lord's own room, while its people made ready. Each of them had begun to make ready for himself, so ten fights with the lord followed in the same minute, nine of them by one person alone. That is a fault of the engine and is mended apart from this question.

**What is left.** The three mends stay on their branch. A further question would have to ask what a raid does that is one or two short: today it cannot wait for others, nor choose to go on.

### The world without the change, seed 797

*2026-12-26. 10,000 people, production, day 0 to 191, engine and content of main at `fe2c344f7`, run beside the campaign on a second machine.*

| | Seed 797, unchanged |
|---|---:|
| Floors 1, 5, 10 and 24 fell on day | 27.6, 69.0, 102.9 and 189.2 |
| Dead by day 30 | 1,848 |
| Dead from the fall of floor 10 to that of 24 | 356 |
| Ready for the next lord when floor 24 fell | 490 |
| Ready on day 190, the first stored tenth day after | 511 |
| Dead of level 18 and up, day 120 to 190 | 184, of them 65 on The Stand |

Floor 5 falls four days after its band. The median of the three natural worlds (60, 63 and 69) stays inside it. Floor 25 is past its band here as in seed 793.

**One sum of the rule is read otherwise from here on**, for this question's pair and so for Question 37. The ready were to be counted on the first stored tenth day after floor 24 falls. In this world that count says above all how long ago the last floor fell: 584, 301 and 404 on days 150, 160 and 170,
but 528, 490, 462, 537, 535 and 490 when floors 19 to 24 fell. So the ready are counted **on the saved state of the fall of floor 24**: 490 here, so at least 417 in the changed world. The other count is still shown beside it (511, at least 435). It decides nothing. The dead may be 409 at most, as written.
This was changed while the world with `setout` stood at day 71 and seven floors, before any count of its ready was looked at.

## Question 37: does a raid set out whole when its people weigh the road and their aim as raiders?

*Written before its runs.*

**What suggested it.** Four days of the world of Question 36 were run again (from day 300), with the reason of each raider who left written down. Of the 27 who left in them:
- 12 found the first labyrinth on the way too dangerous. They were of level 43 and 44 with eleven to twenty-nine others beside them, and any company, of three or of thirty, made a road seem one level easier.
- 12 had a plan of their own worth more. For three of them it was to hunt until they were strong enough to be asked by a lord, which this raid had just done. Three left while the leader stood at a stove.
- 3 disliked the leader, which ended their part whatever else they thought of it.

**The change** (`setout`), on top of `kept-word`:
- **A road is shared by all who walk it.** It seems one level easier for each full party of six beside somebody. Parties are as they were.
- **The same aim is no other plan.** Nobody leaves a raid on its way to a lord to make themselves ready for one.
- **The leader's stove waits** while a raid stands gathered, as their other errands do since `kept-word`.

Who dislikes the leader still goes. That a raid does not override an unwilling relationship is a rule of the world and is kept.

**First, whether it does what it is for**: the same world from day 300 to 330 against its own past, as in Question 36 and by the same rule. At least three in four gathered raids come to the room, a raid forestalled by another's victory left out, and no more raiders die for each lord felled than the 1.2 of its past (field lords counted on both sides). This world has suggested the change, so a pass here says only that the change does its work and proves nothing about its price.
**Then what it costs**: a pair of worlds of seed 797, as in Question 36 and by its rule.
**And once more**, *added on 2026-12-26 before it was begun*: a world with `setout` from day 0 on seed 793, whose unchanged world is that of Question 28 (but for the raid that breaks up in the lord's room, mended since). One pair of this size sees a change of about a quarter at best, so this one is a check on the first and does not replace it.
The pair of seed 797 decides by the rule above. If the second world leaves one of the opening's bands, or loses over 15 percent more people from the fall of floor 10 to that of 24 than the two unchanged worlds do on average, the change does not land, or is taken out again if it has landed.
*The limit, written down on 2026-12-26 before that world had come so far:* between the falls of floors 10 and 24 (days 92.3 and 183.2) 348 people died in the unchanged world of seed 793, and 356 in that of 797. That is 352 on average, so **404 at most**. The two lie within 2 percent of each other, closer than small worlds let one hope.
No state of the unchanged world of 793 was kept from when floor 24 fell, so its ready cannot be told for that day. On day 200, 17 days and two floors later, they were 424.

### The first step

*2026-12-26. The world of Question 28 from its stored day 300 to 330 on `setout`, against its own past and against Question 36. `raid_funnel`'s events read one by one, `deaths`.*

**It passes: the change does what it is for.**

| Day 300 to 330 | With `setout` | With `kept-word` alone | Without |
|---|---:|---:|---:|
| Raids that gathered for a floor's lord | 6 | 14 | 11 |
| Of them came to his room | 5, and the sixth was forestalled | 9 | 6 |
| Attempts on a floor's lord that failed | 0 of 5 | 15 of 18 | 1 of 6 |
| Killed by lords, field lords with them | 7 | 16 | 11 |
| Lords felled, field lords with them | 10 | 6 | 9 |
| Killed for each lord | 0.7 | 2.7 | 1.2 |
| Floors down on day 330 | 41 | 39 | 41 |
| Dead above level 17, from all causes | 166 | 184 | 175 |

Fewer raids gather because one is enough: 12 to 27 people stand before a floor's lord where 12 to 16 did. The lord of floor 37, who held out against the other two worlds, fell to the first raid, of 25.
It says nothing about the price, and one thing to watch is plain: no lord turned anybody back in thirty days. If raids of thirty make lords harmless, floors will fall too fast, and the second step's band for floor 25 has to catch that.

### The pair of seed 797

*2026-12-26. 10,000 people from day 0, `production`, `setout` against the unchanged world of Question 36. The machine's disk filled on day 102 and the world went on from its saved day 100; it was stopped on day 170, since floor 24 had fallen. Counted by `tmp_cost`; the ready at the minute floor 24 fell by living on from the saved day 165.*

**It does not land.** It keeps every limit but the one on those who come up behind.

| | With `setout` | Unchanged | Asked | |
|---|---:|---:|---:|---|
| Floor 1, floor 5 | 26.1, 60.5 | 27.6, 69.0 | day 23 to 35, 48 to 65 | kept |
| Dead by day 30, of 10,000 | 1,830 | 1,848 | 1,500 to 2,500 | kept |
| Floor 24 | day **165.6** | 189.2 | floor 25 not before 125 | kept |
| Dead between the falls of floors 10 and 24 | 376 | 356 | 409 at most | kept |
| Ready when floor 24 falls | **366** | 490 | 417 at least | **missed** |

- **Floor 24 falls 24 days sooner for about the same lives** (376 and 356 differ by less than chance does). Most of the lead is from before floor 10, which falls on day 85 and not 103; floors 10 to 24 take 80 days where they took 86.
- **And fewer stand ready for what comes next.** On day 170 they are 339, so the number falls while the floors go on. Questions 29, 32 and 33 hinted at the same in small worlds (85 ready against 127, taken together). Ready is counted against the next lord, and a quicker climb raises that bar sooner, so this need not mean that raids harm anybody. It does mean that people do not come up as fast as raids that hold can climb.
- **The second world, seed 793, agrees.** Floor 10 fell on day 87.3 and floor 24 on 168.8, where the unchanged world had 92.3 and 183.2. 411 died between them against 348, and 404 were allowed. 416 were ready when floor 24 fell; the unchanged world is known only on day 200, with 424. Dead by day 30: 1,785.
- **Who comes up, and who is lost** (`ready_flow`, seed 797). The ready gain 0.16 to 0.2 of a level a day and those one to nine levels short of them 0.16 to 0.26, while the lords ask 0.2 to 0.25 more each day. So the front only just keeps up, and nearly everybody else, 6,600 people of ten levels less and more, gains 0.02 a day and never comes. On days 160 to 170, 115 became ready, 148 were left behind by the next lord, and 47 of the 419 ready died, 11 in 1,000 each day. Keeping those alive would do most.

**What follows.** The raids do what they should, and what is short is people growing into the front behind them. Holding the climb back by raids that fall apart is no answer, and neither is a lower limit for the ready. So `setout` is kept as it is, beside main, until something brings more people up, and is then asked again together with it on fresh seeds.

**The two tests of a late floor's guild.** `synthetic_late_reserves` and `synthetic_late_societies` sent a guild of five to twelve against lords that have asked for twelve or more since D261. That was a fault of the tests, and they now have a guild of 24 to 48 in a world of 48. So grown they still fail on main (`346327962`): the raid gathers and comes apart before it reaches its lord. This is the fault that `setout` mends, and with it both pass. They stay as they are and fail until such a mend lands. `make mechanisms` runs them; CI does not.

## Question 38: do people live longer if they run before they bleed to death?

*Written 2026-12-26, before any world of it.*

**What was seen first, in fights and not in worlds.** The living of a saved day, up to 40 for each of every fourth or fifth ground of their level, sent out alone in the state they were in to meet each kind and number of creatures there, eight and six times over, counted by how often a ground shows them:

| | Fights | Dead | Of them bled out | Ran before they died |
|---|---:|---:|---:|---:|
| Grounds of level 18 to 27, seed 797 with `setout`, day 160 | 32,623 | 39 | 37 | 0 |
| Grounds of level 20 to 46, seed 793, day 330 | 51,774 | 145 | 145 | 0 |

They had 40 to 100 percent of their health left. A person binds a wound if they carry something to bind it with, and runs when their *health* is under what their boldness allows. Nothing in how anybody fights looks at blood, so whoever has no bandage left stands and strikes until they fall. A handful of people hold most of these deaths: those with a maimed hand or leg.

**A fault found on the way.** A limb hurt in one fight and lost in a later one kept the first hurt's day of mending, and on that day the loss was struck off the record. After that no made limb was offered, and the stump bled as if new in every fight. One of the 76 lost limbs of the living on day 330 was in that state, and its owner had 77 of the 145 deaths. It is mended by itself.

**The change** (`blood`): people who fight by a style of their own run once less than 55 percent of their blood is left and nothing they carry has stopped it; at half they would faint. Whoever fights as people ordinarily do, which is how everybody begins, goes on as before: it is something that comes with knowing one's weapon, or with a careful or upright temper. So the first month should stay as hard as it is. No creature changes, and nobody runs sooner for a wound that is bound.

In the same fights as above, with it for every way of fighting: 20 die where 39 did, 19 of the 20 being one person with a maimed leg, and 983 in 1,000 are lived through by standing where 989 were.

**What is asked, cheapest first, each only if the one before holds.**
1. *The first month.* Seeds 821, 823 and 825 with 1,000 people to day 30: on average 150 to 250 dead, and floor 1 on day 23 to 35. This looks for large harm only.
2. *The strong, and the raids that wait for them.* Seed 797 with `setout`, whose floors 10 to 24 failed for want of people coming up, goes on from its saved day 100 with `blood` until floor 24 falls or 20 days past the day it did. **It goes on if** the dead from day 100 to that fall are at least 20 percent fewer than its original's 302, so at most 241; at least 417 are ready just after it, which is what Question 37 asked; and floor 24 falls no more than ten days later than day 165.6. One world against its own past sees about a quarter, so a pass here is a reason to go on and proves nothing.
3. *What decides.* `setout` and `blood` together from day 0 with 10,000 people on a fresh seed, 827, by the limits of Question 37, unchanged.

If the second step has fewer dead and not enough ready, `blood` is asked alone. If raids lose more often because their people run, that is told and counts against it.

### The first month

*2026-12-26. 1,000 people, `blood` and nothing else on top of main, pack `217512a2`, 40 days.*

| | Seed 821 | Seed 823 | Seed 825 | Average | Asked |
|---|---:|---:|---:|---:|---|
| Dead by day 30, of 1,000 | 189 | 185 | 137 | 170 | 150 to 250 |
| Floor 1 falls on day | 22.7 | 24.5 | 24.5 | 23.9 | 23 to 35 |

**It passes, near the lower end of both bands.** Small worlds run a little safer and quicker here than large ones in any case, and there is no world without `blood` beside these, so nothing is said about what it did to the month. The next step is the world of seed 797.

### The strong, and the raids that wait for them

*2026-12-26. Seed 797 with `setout`, lived on from its saved day 100 with `blood` (`tmp_live`, engine of `setout`, `iteration`). The dead and the ready are counted at the minute floor 24 fell, as before.*

| From day 100 to the fall of floor 24 | With `blood` | Without | Asked | |
|---|---:|---:|---:|---|
| Floor 24 falls on day | 168.4 | 165.6 | 175.6 at most | kept |
| Dead | **216** | 302 | 241 at most | kept |
| Ready the minute after | **411** | 366 | 417 at least | **missed** |

**It misses, by six people of 417, and the limit stays where it was written.** The step after it, both together from day 0, is not begun.

**What it shows all the same.** 28 percent fewer die, floor by floor at the same pace: by the end of day 153 it was 147 against 204, with 21 floors known in both. The ready are 12 percent more, 45 of the 51 that were missing. Whether raids lose more often because their people run was not counted; no floor took noticeably longer.

### Then `blood` alone

*Written 2026-12-26, before any world of it.* As was said beforehand: fewer dead and not enough ready, so `blood` is asked without `setout`. The two unchanged worlds of this size, seeds 793 and 797, lost 348 and 356 people between the falls of floors 10 and 24, 352 on average, and floor 24 fell on days 183.2 and 189.2. 490 were ready at that minute in the second.

1. *From where the question starts.* The unchanged world of seed 797 goes on from the state saved as its floor 10 fell, on day 102.9, with `blood` until floor 24 falls or day 210. (Written first as from day 100, which is no longer kept. Nothing had been run, and what is counted began at floor 10 all along: 356 died from there in the unchanged world itself.) **It goes on if** at most **282** die between the falls of floors 10 and 24, a fifth fewer than 352; at least **417** are ready at the fall of floor 24; and that is no later than day **196**, ten days after the average of the two. Two mends of today are in the engine that lives it and were not in the unchanged world's: a raid no longer breaks up in the lord's own room, and a limb lost after it was hurt stays lost. So the same state is lived on without `blood` too, by the same engine, and told beside it. It decides nothing, but if it alone kept the limit on the dead, that is said, and `blood` gets no credit for it.
2. *What decides.* `blood` from day 0 with 10,000 people on the fresh seed 827, by the same three limits, and with floor 1 on day 23 to 35, the median day of floor 5 over the natural worlds so far (60, 63, 69) and this one within 48 to 65, and 1,500 to 2,500 dead by day 30. If it keeps them all, `blood` lands. If it does not, it is dropped in this form.

**When `setout` may be asked again with it**, *written at the same time, so that nobody can say later that a limit was moved.* The miss by six stands and is not looked at again.
- It is asked again once, and only if `blood` has landed by the rule above. If `blood` is dropped, `setout` waits for something else that brings people up.
- In two worlds of 10,000 people from day 0, seeds 829 and 831, which nothing has been tried on. What is on main then, with `setout` on top.
- By the limits of Question 37 as they stand: at most 404 dead between the falls of floors 10 and 24 (15 percent above the 352 of the unchanged worlds without `blood`), at least 417 ready at the minute floor 24 falls, floor 25 not before day 125, floor 1 on day 23 to 35, and 1,500 to 2,500 dead by day 30. **Both worlds have to keep all of them.** The median day of floor 5 over the natural worlds and these two stays within 48 to 65.
- One world that misses ends it, and the second is then not lived.

**What it costs is written beside the verdict:** the CPU-hours of every world lived for it, against the 3 hours a question that [six could add up](../../docs/PERF.md#how-six-could-add-up) counts on.

### What `blood` did alone

*Lived 2026-12-26 on the second machine, one worker, by the engine of a51255547 with the doctrines of `blood` at 550, from the state of the unchanged world of seed 797 on day 102.9.*

| | Asked | With `blood` | The unchanged world itself |
| --- | --- | --- | --- |
| Dead between the falls of floors 10 and 24 | at most 282 | **313** | 356 |
| Ready as floor 24 falls | at least 417 | 615 | 490 |
| Floor 24 falls | by day 196 | **196.2** | 189.2 |

**It misses two of three limits, so `blood` is dropped in this form.** 12 percent fewer died, where a fifth was asked, and the world took a week longer. The second step, seed 827, is not lived, and `setout` is not asked again on top of it. More people are ready, which fits: nobody who runs is dead, and nobody who runs has won either. That is a reading, not something this world shows by itself.

**Beside the same state without it, on the same engine**, as the rule says, and deciding nothing:

| From floor 10, day 102.9, to the fall of floor 24 | With `blood` | Without |
| --- | --- | --- |
| Floor 24 falls | 196.2 | 197.0 |
| Dead | 313 | 383 |
| Ready as it falls | 615 | 571 |
| Floors 15 and 20 fall | 137.7, 170.2 | 136.1, 167.2 |
| CPU seconds | 3,942 | 3,498 |

18 percent fewer dead, 8 percent more ready and the same pace, in one pair of one seed. **The limits came from the older worlds**, 352 dead on average, and this engine's own world without `blood` lost 383: a fifth fewer than that would have been 306, and 313 misses that too. So the verdict does not hang on it. The lesson for the next rule: a limit that depends on the engine is set against an unchanged arm of the same engine, lived beside it, and not against a number from an older one. `blood` may be asked again only by a new rule, on fresh seeds.

**What it cost**: 7,440 CPU seconds, 2.1 hours for the pair, where the plan counts on 3 for a question. It stayed below that because both arms start from a saved floor and the miss made the second step needless. A pass would have cost some 1.5 to 2 hours more for the world from day 0.

## Question 39: a shield that takes the weapon out of one's hands

*Found 2026-12-26, looking for how people of levels 7 to 13 die.* A shield took one hand for the whole fight, and a greatsword, a two-handed axe, a halberd and a staff take two. So whoever owned both a shield and such a weapon could not use the weapon at all, and fought with bare hands. In trial fights with every second fighter of a grown world of 10,000 people, day 150 of the world of seed 797 with `setout`, all but two of the 102 with such a pair struck with their fists, and one of the 83 with such a weapon and no shield. No rule and nobody in the world meant it, and nobody in it could find out.

They died of it. Of the people of levels 6 to 13 alive on day 150 of that world:

| Weapon | Shield | People | Dead by day 170 |
| --- | --- | --- | --- |
| for two hands | yes | 166 | 11 (6.6%) |
| for two hands | no | 92 | 1 (1.1%) |
| for one hand | yes | 1,123 | 7 (0.6%) |
| for one hand | no | 583 | 3 (0.5%) |

So a twelfth of them were half of the dead, in that one stretch of one world. A person with a weapon for two hands and both hands to hold it with now keeps the shield on their back in a fight. It stays theirs, unworn, and comes out again beside a weapon for one hand or when a hand is lost. People still buy a shield they will not hold, which costs them its price: that is left as it is, and said.

This is a mend of a flaw, not a change of balance, and it lands on its tests. What it does to a world is measured all the same, *and this is written before any world of it is lived*: the natural world of seed 793 is lived on from its day 360 to day 390 with the mend, beside the same thirty days without it. The mend works if, of the people of levels 6 and up alive on day 360, those with a shield and a weapon for two hands die at no more than half the rate they die at without it. If more people die in all, by over a tenth, that is a harm to be explained before anything is built on it.

Question 38 and what follows from it are lived to their end by the engine they began with, without this mend, so that `blood` gets no credit for it.

**Result: the mend works, by exactly what was asked of it.** Lived 2026-12-26, seed 793 from its day 360, 10,000 people from the start and 6,187 left, production, one worker, the mend of f7fc24ea8. The arm without the mend is the climb of Question 35.

| People of levels 6 and up on day 360, dead by day 390 | People | Without the mend | With it |
| --- | --- | --- | --- |
| for two hands, with a shield | 185 | 6 | 3 |
| for two hands, without | 285 | 3 | 3 |
| for one hand, with a shield | 1,462 | 59 | 87 |
| for one hand, without | 1,532 | 29 | 35 |
| Everyone, at any level | 6,187 | 100 | 133 |

Below level 20, where the flaw was found, it is 5 against none. Three against six is as thin as evidence gets, and the weight is carried by the trial fights above, not by this.

**A third more people died in all, which is more than a tenth, and is a harm to be explained.** The two worlds have 6,109 and 6,114 people living on day 381, so until then there is nothing between them. Then floor 48 falls in the mended world on day 382, and in the other on day 392, and people begin to die on the floor above it. Of the mended world's 116 dead of level 18 and up, 34 or more fell on floor 49; without the mend nobody could go there before day 392. Scouts looking for its boss are 23 of the dead against 3, and people exploring 46 against 33. Counted from day 360 to eight days after floor 48 falls, 133 died with the mend and 161 without it. So the deaths belong to a floor that opened ten days sooner and not to the shield. Why it opened sooner is not shown: one pair of worlds can't tell the mend from luck.

It cost 1,131 CPU seconds for the arm with the mend; the other was already lived.

## Question 40: may the middle ranks hunt, now that their weapons work?

*Written 2026-12-26, before any run of it.* The third form of Question 29 (`undaunted`) doubled the hours that people of levels 8 to 12 hunt, and was dropped because 147 died in the fork's twenty days where 136 were allowed. Twenty-four more died up to level 17 than without it, and one fewer above. It was to be asked again only with something that makes hunting safer. Question 39 is that: of the people of levels 6 to 13, those who carried a shield and a weapon for two hands were a twelfth, and half of the dead.

**The change**: `undaunted` as it was, all three forms, on main with the shield mended. Nothing else.
**First a fork**: the natural world of seed 793 from its day 170 to day 200, once with it and once without, both with the shield mended, 10,000 people, production, one worker. It goes on if both hold:
- the people of levels 8 to 17 on day 170 who live to day 200 gain at least one and a half times as many levels, on average, as without it;
- no more than a tenth more people die in the thirty days than without it.

The first is asked of levels and not of hours this time, because levels are what the front runs out of.
*Added the same day, while the first arm without the change was running and before any day with it:* the same is asked of a second world, seed 797 from the fall of its floor 10 on day 102.9 to day 133, on the second machine. The two limits then hold for both pairs taken together, and in neither pair alone may more than a fifth more people die.

**Then a world of its own**: 10,000 people from day 0 on the fresh seed 833 to the fall of floor 24 or day 210. It lands if floor 1 falls on day 23 to 35, the median day of floor 5 over the natural worlds and this one stays within 48 to 65, 1,500 to 2,500 are dead by day 30, floor 25 does not fall before day 125, at most 404 die between the falls of floors 10 and 24 (15 percent above the 352 of the unchanged worlds), and at least 490 are ready as floor 24 falls, as many as in the unchanged world that was counted.
**What I expect**: the fork passes on levels and is close on deaths. If it fails on deaths again, it is dropped for good in this form.

**Result: it is dropped.** Lived 2026-12-26, one worker, engine f7fc24ea8; seed 793 on the cloud machine of 15 GB, seed 797 on the second one.

| | Seed 793, day 170 to 200, without | with | Seed 797, day 102.9 to 133, without | with | Both, with against without |
| --- | --- | --- | --- | --- | --- |
| Dead | 189 | 223 | 86 | 92 | 315 against 275, 15 percent more; 10 allowed |
| Of them of levels 8 to 17 | 8 | 16 | 32 | 37 | |
| Levels gained by each survivor of levels 8 to 17 | 2.13 | 2.47 | 4.04 | 4.02 | 3.28 against 3.14, 1.05 times; 1.5 asked |
| Floors down at the end | 24 | 26 | 14 | 14 | |

**Hours are not what the middle ranks lack.** In the fork of Question 29 they hunted twice as long with it, and here they gain next to nothing by it, because what they hunt pays a half or a fifth and is often not there. Question 41 follows that. `undaunted` is dropped for good in this form, as was said beforehand.
**What it cost**: 4,779 seconds, 1.3 CPU-hours for both pairs (this machine's two arms by the clock).

## Question 41: does it help to ask others which ground is worth one's while?

*Written 2026-12-26, before any run of it.*

**What suggested it.** In the arm of Question 40 without its change, 17 hunters of level 11 were followed through day 200. They won 0.032 of a level each and 7 won nothing. 26 of the 29 hours they hunted were spent on creatures a level or two below them, which pay a half and a fifth. 40 to 60 percent of the wild places of floors 4 to 10 were hunted empty, and hardly any of floors 11 to 19. Only two of the 17 held a danger for any ground above their own level. So they were asked about one by one (`tmp_known`, every fourth person of a level, ground as dangerous as they are strong or up to two levels more):

| Level | Know such a field | Know a way there | Know how dangerous it is | Somebody in the same place knows |
|---|---|---|---|---|
| 9 | 83% | 83% | 25% | 81% |
| 10 | 84% | 84% | 27% | 81% |
| 11 | 94% | 91% | 48% | 89% |
| 12 | 97% | 97% | 23% | 72% |
| 13 | 100% | 100% | 5% | 80% |

**It is not the way and not the nerve, it is that nobody says it.** Two facts pass in a talk, chosen by what the speaker cares about. This was half seen before: questions 3, 5 and 7 of [the front trials](../front/README.md) sent people to look for ground or had towns announce it, and were judged under the accelerated profile, which was then found unable to say who comes up.
**The change** (`ask`): somebody who wants to grow stronger asks whoever they sit with at the tavern. If the other knows ground as dangerous as the asker is strong, or a level more, they name the hardest of it, beside the two facts that pass anyway. It goes by what the speaker holds, right or wrong, and by whether they share such things. Nobody else is told, and whether to go is weighed as ever.
**What I expect**: the middle ranks gain levels a good deal faster, on fields that stand full, and a few more of them die. In the opening beginners may outgrow floor 1 sooner, which could bring floor 1 forward: that is the danger to the bands.
**First two forks**, against the arms already lived for Question 40 (seed 793, day 170 to 200: 189 dead, 2.13 levels gained by levels 8 to 17; seed 797, day 102.9 to 133: 86 dead, 4.04 levels), on the same engine with only this added. It goes on by the limits of Question 40: over both pairs together at least one and a half times as many levels, no more than a tenth more dead, and in neither pair more than a fifth more dead.
**Then a world of its own** from day 0 on the fresh seed 839, by the limits Question 40 sets for its own world.

**Result: dropped alone.** Lived 2026-12-26, one worker, on the engine of the arms without it.

| | Seed 793, day 170 to 200, without | with | Seed 797, day 102.9 to 133, without | with | Both, with against without |
| --- | --- | --- | --- | --- | --- |
| Dead | 189 | 170 | 86 | 86 | 256 against 275, 7 percent fewer |
| Levels gained by each survivor of levels 8 to 17 | 2.13 | 2.17 | 4.04 | 4.04 | 3.15 against 3.14, 1.01 times; 1.5 asked |

It cost 2,465 CPU seconds, two thirds of an hour, as the arms without it were already lived.

**They were told, and forgot it at once.** Twenty days in, the share who know how dangerous such a field is had hardly moved (`tmp_known`: level 11 27 percent, level 12 13, level 13 11). So it was looked up what the middle ranks of day 190 had talked of since day 180 and what they hold (`tmp_heard`; whether the partner could answer goes by what both are on day 190):

| Levels | People | Want to grow stronger | Talks each in ten days | Of them with somebody who could answer | Sure of the danger of a fitting field | Fitting fields held: seen, told | Dangers held each |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 6 to 8 | 1,165 | 29% | 35.9 | 29.1 | 74% | 1,352, 895 | 29.7 |
| 9 and 10 | 341 | 52% | 30.3 | 13.3 | 39% | 152, 142 | 37.8 |
| 11 to 13 | 542 | 66% | 17.5 | 5.7 | 23% | 203, 10 | 39.9 |
| 14 to 17 | 128 | 17% | 17.0 | 3.8 | 56% | 102, 0 | 40.0 |
| 18 and up | 834 | 22% | 66.3 | 11.1 | 26% | 524, 2 | 40.0 |

A person holds the danger of at most 40 places. When a 41st comes, the least sure goes. From about level 11 on all 40 are places they have stood in, held at 800 in 1,000 or better, and a stranger's word is taken at 540 at most. So hearsay about ground can't be kept at all by whoever has seen 40 places, and what fills their mind is mostly ground they have long outgrown. Asking was the wrong half of it.

## Question 42: what should a full memory forget first?

*Written 2026-12-26, before any run of it.*

**The change** (`outgrown`, with `ask` of Question 41): when somebody already holds the danger of as many places as they can and hears of or sees one more, the first to go is ground three or more levels below them, which pays them nothing and hardly hurts them. Among such ground, and where there is none, the least sure goes as before. The bound of 40 stays, so no mind grows. It is asked together with `ask`, because neither can do anything for the middle ranks without the other: talk hardly ever turns to such a field by itself, and what is said of it is lost.
**First whether it does what it is meant to**: five days of seed 793 from day 170. It goes on only if at least half of the people of levels 11 to 13 are then sure how dangerous some fitting field is, where 23 percent were after twenty days of `ask`. Otherwise it stops there.
**Then the two forks of Question 41**, against the same arms and by the same limits: over both pairs together at least one and a half times as many levels gained by levels 8 to 17, no more than a tenth more dead, and in neither pair more than a fifth more dead. The five days are the start of the first of them.
**Then a world of its own** from day 0 on the fresh seed 839, by the limits Question 40 sets for its own world.
**What could go wrong**: the strong forget the low floors and can no longer tell beginners of them, and whoever has lost a low ground's danger may shy from walking through it. Both would show in levels 1 to 7, which are reported beside the rest.

**Result: it stops at its first check.** Lived 2026-12-26, seed 793, day 170 to 175. Of the 529 people of levels 11 to 13, 33 percent are sure how dangerous some fitting field is, where half was asked. The bound is no longer what stops them: of the 40 dangers they hold 33 are still of ground three or more levels below them, so there is room. But they hold 26 fitting fields by hearsay between them where they had 4 talks each with somebody who holds one by day 175.

**The asking reached a quarter of the talk.** `ask` was put where tavern tables talk. Of the 5,508 talks of levels 11 to 13 in those five days about 1,500 fall on the minutes at which a tavern slot ends. The rest are had in the street, one person speaking to another, and there nobody asked anything. That is a hole in the change and not a finding about people.

## Question 43: and if they ask in any talk?

*Written 2026-12-26, before any run of it.* The change of Question 42 with the hole filled (`everytalk`): whoever wants to grow stronger asks whomever they talk with, wherever that is, and whichever of the two began it. Nothing else differs, and everything else stands as Question 42 has it: the same five days with the same half to reach, the same two forks against the same arms with the same limits, the same world on seed 839. It is the third form of one idea on the same two worlds, so a narrow pass of the forks counts for little: it is the world on the fresh seed that decides. If this form fails too, asking after ground is dropped for good.

**Result: it misses its first check, and asking after ground is dropped for good.** Lived 2026-12-26, seed 793, day 170 to 175. 47 percent of the people of levels 11 to 13 are sure how dangerous some fitting field is, where half was asked (33 percent with the asking at the tavern only). They hold 115 such fields by hearsay where they held 26. It misses by little, and the half was written down beforehand, so it is a miss. It cost 187 CPU seconds, and Question 42 about 200.

**It would not have helped the people it was meant for.** This was looked up afterwards in the thirty days without any change, where some were sure of such a field on day 170 and most were not (`tmp_split`, levels 9 to 13):

| On day 170 | People | Dead by day 200 | Levels gained by each survivor |
| --- | --- | --- | --- |
| Frontliners who want to grow stronger, not sure of a fitting field | 420 | 4 | 1.92 |
| Frontliners who want to grow stronger, sure of one | 54 | 0 | 1.98 |
| Hunters who want to, not sure | 41 | 0 | 0.46 |
| Hunters who want to, sure | 16 | 0 | 0.88 |
| Brokers | 209 | 0 | 3.09 |
| All of levels 9 to 13 | 895 | 5 | 1.97 |

More than half of these levels are frontliners, and knowing of better ground makes no difference to them. It may to hunters, who are few. (Read with care: the ground they are sure of is nearly always as dangerous as they are strong and hardly ever more, on the floors where most fields are hunted empty. So this says nothing about ground above them, which almost nobody here knows.) Questions 41 to 43 looked at hunters because the day of hunters was what had been read, and took them for the rest: that was the mistake. The next thing to read is the day of a frontliner of level 11.

## Question 44: may people outgrow ground that still pays a little?

*Written 2026-12-26, before any run of it.*

**What suggested it.** The day of the 79 frontliners of level 11 in the unchanged arm, through day 200 (`day_book`). They hunt 3.7 hours each, wait 4.0 and rest or heal for some eight, and gain 0.044 of a level; 51 of them gain nothing. Of the 289 hours they hunt, 84 are on creatures three levels below them, which pay nothing, 181 on creatures two below, which pay a fifth, and 24 on creatures one below. The hardest ground they know that is not above them is two levels below for 22, one below for 38 and their own level for 19, and only 4 know any above. At four hours of the day they were asked what keeps them from ground to train on (`training_barrier`): 309 of 316 times nothing does, they have some. They search only once no ground they know pays anything at all.

- What they take for ground a level below them pays a quarter to a half of what an equal creature does, not the half they expect: a place is held as dangerous as the worst it commonly sends (`training_ground`).
- 43 to 62 percent of the wild places of floors 4 to 10 stand hunted empty, and hardly any of floors 11 to 19. So they crowd on the ground that is left over.
- Most of the waiting is for a leader: of the 284 frontliners of levels 8 to 12 some 640 hours went to people who had said yes to a company and stood by until whoever leads it was done. Question 40 has already taken that away, and more hours hunted brought hardly any levels.

**It was tried before and got no verdict.** Questions 3 and 7 of [the front trials](../front/README.md) sent people to look once ground paid less than half. Question 3 judged it under the accelerated profile at a time when exploring killed far more. Question 7 found that this profile cannot say who comes up, and says of itself that it is no verdict. So it is asked again, once, at full detail.

**The change** (`par`): ground weaker than a person is strong counts as outgrown while they know of anywhere they could still search. Then they look for new ground, by the plan they already have for that. Where nowhere is left to look they train on what there is, as today. Whether they dare go is weighed as ever, and hunting for money is not touched.
**What I expect**: levels 8 to 17 gain a good deal more, by what searching itself pays, as brokers show (3.1 levels in those thirty days at levels 9 to 13) and by finding the full floors above. More of them die, because searching is what kills most of the strong. In the opening it could send beginners out sooner, which is the danger to the bands.
**First the two forks**, against the arms already lived, by the limits of Questions 40 to 43: seed 793 from day 170 to 200 (189 dead, 2.13 levels), seed 797 from day 102.9 to 133 (86 dead, 4.04); over both pairs together at least one and a half times as many levels gained by levels 8 to 17, no more than a tenth more dead, in neither pair more than a fifth more dead. Those two worlds have now judged several ideas, so a pass here only opens the next step.
**Then a world of its own** from day 0 on the fresh seed 839, by the limits Question 40 sets for its own world. That one decides.

**Result: it does what nothing did before, and fails on one of its limits.** Lived 2026-12-26, one worker, on the engine of the arms without it.

| | Seed 793, day 170 to 200, without | with | Seed 797, day 102.9 to 133, without | with | Both, with against without |
| --- | --- | --- | --- | --- | --- |
| Levels gained by each survivor of levels 8 to 17 | 2.13 | 5.42 | 4.04 | 4.41 | 4.89 against 3.14, 1.56 times; 1.5 asked |
| Dead | 189 | 181 | 86 | 108 | 289 against 275, 5 percent more; 10 allowed |
| Dead, against the pair's own | | 4 percent fewer | | **26 percent more; 20 allowed** | |
| Of them of levels 1 to 7 | 20 | 27 | 54 | 79 | |
| Floors down at the end | 24 | 25 | 14 | 13 | |
| Ready as floors 11, 12 and 13 fell | | | 416, 485, 567 | 633, 751, 807 | |

It cost 2,233 CPU seconds, 0.6 of an hour. By the rule it does not go on in this form.

**Who the extra dead are.** On seed 797 hunters went from 15 to 25 and brokers from 11 to 22, and frontliners from 30 to 35. On seed 793 deaths at levels 8 to 10 went from 10 to 26, and of those 26 eleven were out by the plan of people who only want a higher level (`find-training-ground`) and one by the plan of people who train for a boss. So what kills is sending people out who hunt or trade for a living and have no need of better ground.
**Floors on seed 797 fall four to five days later.** All of it is lost before the first of them: floor 11 falls on day 116.5 and not 111.1, and from there to floor 13 it takes 12.1 days where it took 13.3. On the day the change begins everybody who trains on weak ground leaves to look at once, which a world that has had it from its first day does not do. Whether that is all of it is for that world to show.

## Question 45: and if only those look on who mean to meet a boss?

*Written 2026-12-26, before any run of it, and after the forks of Question 44 were read: it is made from what they showed, so they can't count for it.*

**The change** (`par-boss`): that of Question 44 for those who hold the aim of seeing a boss fall, and for nobody else. A hunter, a broker or a smith trains where it pays, as today, and looks on when nothing does.
**First a check for harm**, on the two forks of Question 44 against the same arms: no more than a tenth more dead over both pairs and in neither more than a fifth, and over both at least one and a half times the levels. It can stop the change here and speaks for nothing: these worlds chose it.
**Then the world that decides**: 10,000 people from day 0 on the fresh seed 839, production, to the fall of floor 24 or day 210. It lands if all of these hold, which are Question 40's and one more:
- floor 1 falls on day 23 to 35, the median day of floor 5 over the natural worlds and this one stays within 48 to 65, and 1,500 to 2,500 are dead by day 30;
- floor 25 does not fall before day 125, and floor 24 falls by day 203, about a week after it did in the later of the two unchanged worlds (day 197);
- at most 404 die between the falls of floors 10 and 24;
- at least 490 are ready as floor 24 falls.

**What I expect**: it lands, with a good deal more than 490 ready. What I am least sure of is the opening, where many who take up the calling of the front would leave floor 1's safer fields sooner.

**Result: the check for harm stops it, and seed 839 was not spent.** Lived 2026-12-26, one worker, on the engine of the arms without it.

| | Seed 793, day 170 to 200, without | with | Seed 797, day 102.9 to 133, without | with | Both, with against without |
| --- | --- | --- | --- | --- | --- |
| Dead | 189 | 226 | 86 | 123 | **349 against 275, 27 percent more; 10 allowed** |
| Dead, against the pair's own | | 20 percent more | | **43 percent more; 20 allowed** | |
| Of them of levels 1 to 7 | 20 | 19 | 54 | 77 | |
| Of them of levels 18 and up when the days began | 161 | 170 | | | |
| Levels gained by each survivor of levels 8 to 17 | 2.13 | 5.13 | 4.04 | 4.91 | 5.01 against 3.14, 1.60 times; 1.5 asked |
| Floors down at the end | 24 | 26 | 14 | 14 | |

It cost 2,159 CPU seconds, 0.6 of an hour.

**Brokers don't hold the aim.** None of the 210 of levels 6 to 13 on seed 793 does (`tmp_split`), so their 26 dead on seed 797, against 11, are the change at second hand or chance: the five arms lived there have 11, 15, 18, 22 and 26, and the arm without any change is the lowest. Those who hold it, 472 frontliners of those levels, gained 8.9 levels each in the thirty days, and brokers 3.6.

**Those who died of looking for ground are few on seed 793**, 11 of 226 by their last plan. Of the 193 who were of level 18 or above when they died 108 were exploring the frontier and 40 scouting the way to a lord, where 87 and 26 were without it: more people come to the front, two more floors open, and the front kills as it did. So whatever brings people up is held to the front's own deadliness, and that comes first now. On seed 797 frontliners went from 30 to 47, mostly at levels 8 and 9.

## Question 46: do people who will never be whole again know it?

*Written 2026-12-27, before any run of it.*

**What suggested it.** The dead of level 18 and up of the natural world of seed 793, and beside them the living, by the wounds they had carried for half a day or longer (`tmp_maim`). A part is counted as past use when it is gravely hurt for good (a ruined knee, a damaged nerve, a lost eye) or gone with nothing made worn in its place:

| Parts past use | Dead from day 170 to 200, and living on day 200 | Share dead | Dead from day 360 to 430, and living on day 430 | Share dead |
| --- | --- | --- | --- | --- |
| None | 124, 784 | 14% | 131, 651 | 17% |
| One | 24, 40 | 38% | 40, 34 | 54% |
| Two | 9, 14 | 39% | 25, 12 | 68% |
| Three and more | 4, 2 | | 16, 1 | 94% |

In the later seventy days 128 people so hurt had 81 of the 212 deaths. Lesser scars tell next to nothing. Wounds that will mend can't be read this way, since the record of the dead does not keep them.

**Nobody minds it.** How dangerous an unsafe place seems to somebody goes by what they hold of it, their level, their boldness, their fears, the fog and who is with them. Somebody with a ruined knee goes where they went before. Question 10 tried having people weigh their blood and the wounds that mend, and left out on purpose what never mends. Questions 21 and 24 healed these wounds instead, which made them no loss, and fell short.
**The change** (`maimed`): every part past use makes every unsafe place seem 3 levels worse to them, whatever they go there for. They know their own body, so it is no news from outside. A made limb or eye worn in its place takes that away again, which gives people a reason to have one. No creature, no fight and no wound changes.
**What I expect**: the maimed turn to lower ground or to work in town, and a good part of them leaves the front for good. They are a fifteenth of the living of those levels. If they died like the others there would be 15 percent fewer dead of level 18 and up in the earlier days and 28 percent fewer in the later ones.
**Two forks**, on seed 793 with 10,000 people, production, one worker, the engine with the shield mended: day 170 to 200 against the arm already lived (189 dead, floor 24), and day 360 to 390 against the arm of Question 39 (133 dead, floor 48), which is lived again for its people, since only its counts were kept. It goes on if all of these hold:
- of those with a part past use half a day before they died, at most half as many die over both forks together;
- at least a tenth fewer die in all over both together, and in neither do more die;
- in neither has more than one floor fewer fallen at the end.

**Then Question 45's change with it**, by a rule of its own. It is what brings people up, and it was stopped by the front's deadliness.

**Result: the maimed live, others die in their place, and it is dropped.** Lived 2026-12-27, one worker, seed 793 with 10,000 people, day 170 to 200, on the engine of the arm without it.

| | Without | With `maimed` | Asked |
| --- | --- | --- | --- |
| Dead with a part past use half a day before | 37 | 19 | at most half, over both forks |
| Dead in all | 189 | **192** | **no more in either fork** |
| Floors down on day 200 | 24 | 26 | 23 or more |
| Levels gained by each survivor of levels 8 to 17 | 2.13 | 2.12 | |

One fork with more dead ends it, so the later one was stopped in its first minutes. It cost 1,200 CPU seconds, a third of an hour. That limit was a poor one: two worlds like these differ by some twenty deaths for no reason at all, so 189 and 192 are the same number, and a rule has to leave room for that. The verdict stands as the rule was written. What it leaves is that the mechanism does what was meant and that the number of the dead does not hang on who is maimed. It hangs on what the strong are out for.

## Question 47: who still has to search ground behind the front?

*Written 2026-12-27, before any run of it.*

**What suggested it.** The same two worlds, day 170 to 200, read for what the dead of level 18 and up were doing (`tmp_sought`):

| Their last plan, and where they died | Without `maimed` | With it |
| --- | --- | --- |
| Exploring, on a floor already won | 55 | 67 |
| Exploring, on the floor still open or above | 32 | 32 |
| Looking for the way to the lord | 26 | 31 |
| All dead of level 18 and up | 161 | 165 |

On day 200, 510 of the 806 living of those levels with a plan are out by the plan of exploring, and 312 of them stand on a floor already won. Of the 67 who died there, 62 were at a place more than a hundred others had searched, and 60 had not searched it themselves. That is the reason: whoever wants to discover goes to the nearest place they have not searched themselves, and does not ask what is still to be found there. Question 16 let people count what others had searched, by whether they had been told of the place. It took 21 percent of the dead away where 25 was asked, in one world of 1,000 people, which is too small to tell the two apart ([below](#what-can-a-trial-of-1000-people-see-at-all)).

**The change** (`onward`): wild ground on a floor whose lord somebody holds to have fallen is no longer worth a search to them, as long as they know a place that still pays them to train. The way up from there is open, and the gates take anyone past it. Whoever has nowhere left to train looks everywhere, as today, since that is how they find better ground. Towns are still worth seeing anywhere. It goes by what each person believes, so whoever has not heard of the fall goes on searching. No creature changes and nobody is told anything new.
**What I expect**: the strong train instead, which kills about a third as many of them for each day they do it, and search where a way is wanted. A quarter fewer of level 18 and up die. The floors may come sooner, since more people look for the open way. What I am least sure of is scouts and brokers of lower levels, who grow by exploring.

**First the two forks of Question 44**, against the arms already lived: seed 793, day 170 to 200 (189 dead, 24 floors down) and seed 797, day 102.9 to 133 (86 dead, 14 floors). It goes on if all of these hold:
- at least 15 percent fewer die over both together, at most 233 of 275, and in neither more than a tenth more;
- the survivors of levels 8 to 17 gain at least nine tenths of the 3.14 levels they gained over both, 2.83;
- in neither has more than one floor fewer fallen.

Seed 793 suggested the change, so a pass proves nothing yet. **Then a world that suggested nothing**: seed 839, 10,000 people from day 0, with and without, by limits written before it is lived. Whether Question 45's change goes into it too, which brings people up and was stopped by the front's deadliness, is settled beforehand by a rule of its own.

**Result: it saves two lives in five in the later world, and the middle ranks stop growing, so it does not go on.** Lived 2026-12-27, one worker, on the engine of the arms without it; seed 793 on the cloud machine of 15 GB, seed 797 on the second one.

| | Seed 793, day 170 to 200, without | with | Seed 797, day 102.9 to 133, without | with | Both, with against without |
| --- | --- | --- | --- | --- | --- |
| Dead | 189 | 111 | 86 | 86 | 197 against 275, 28 percent fewer; 15 asked |
| Levels gained by each survivor of levels 8 to 17 | 2.13 | 1.35 | 4.04 | 3.00 | **2.22 against 3.14; 2.83 asked** |
| The same, levels 18 and up | 5.42 | 3.75 | | | |
| Floors down at the end | 24 | 24 | 14 | 14 | |
| Ready as floors 11 to 14 fell | | | 416, 485, 567, 563 | 413, 482, 504, 439 | |

It cost 2,410 CPU seconds, 0.7 of an hour. **Searching is what kills the strong, and it is also how scouts and brokers grow.** Those two callings have no aim that sends them to train. Taken off the ground behind the front, they neither die there nor gain anything instead. I expected them to train, and they don't. On floors 10 to 14 it saves nobody at all: what kills there is something else.

## What questions 38 to 47 show together

*Written 2026-12-27.* One change of this row has landed, the shield of Question 39. Side by side they say more than one by one. Every pair is of 10,000 people, and two equal worlds differ by some twenty deaths.

| Change | What it does to the dead | What it does to levels 8 to 17 |
| --- | --- | --- |
| `blood` (38), run before one bleeds to death | 18 percent fewer in the pair of one engine, 28 in the earlier one | 8 percent more ready |
| shield (39), landed | halves the deaths of those who carried one with a weapon for two hands | none |
| `undaunted` (40), more hours | 15 percent more | 1.05 times |
| `ask`, `outgrown`, `everytalk` (41 to 43), asking for better ground | about none | 1.01 times, the later two stopped early |
| `par` (44), everybody looks on from ground that pays little | 5 percent more | 1.56 times |
| `par-boss` (45), only those who mean to meet a boss | 27 percent more | 1.60 times |
| `maimed` (46), knowing one's own ruined limbs | none in all; half among the maimed | none |
| `onward` (47), no search behind the front | 28 percent fewer, 41 in the later world | 0.71 times |

**What brings people up** is one thing: leaving ground that has become too weak for them. More hours on it, more talk about it and safer fights on it do next to nothing.
**What kills** is looking for a way alone, at level 18 and up. Three in four of the dead of those levels were exploring or scouting. In a small part it is bleeding, ruined limbs or the wrong shield; mostly it is how many days they spend out there.
**What the stall at floor 50 needs is people coming up.** From day 330 to 430, 219 frontliners died and 34 people took up the calling. With two fifths fewer dead it would still have lost some 130 for those 34. In thirty days at that stage a person of level 8 to 17 gains 0.9 of a level, and the front stands at level 60. So fewer deaths alone put the stall off and don't end it. But whatever brings people up brings them to where the front kills, so it can only be paid for together with something that saves lives and does not cost growth. Of all these only `blood` does that.

## Question 48: may people outgrow weak ground if they run before they bleed to death?

*Written 2026-12-27, before any run of it.* It joins two changes that each stopped at one limit, and each has what the other lacks: `par-boss` of Question 45 (levels passed, deaths missed) and `blood` of Question 38 (fewer dead, too few ready). Question 38 left `blood` to a new rule on fresh seeds, and this is that rule. Neither is changed: whoever holds the aim of seeing a boss fall looks on from ground weaker than they are, and whoever fights by a style of their own runs once less than 55 percent of their blood is left and nothing they carry has stopped it.

**First three forks, which can stop it and prove nothing**, against arms of the same engine already lived: seed 793, day 170 to 200 (189 dead, 24 floors), seed 797, day 102.9 to 133 (86 dead, 14 floors), and, because this is where the climb stalled, seed 793, day 360 to 390 (133 dead, 48 floors, 0.92 levels for each survivor of levels 8 to 17). It goes on if all of these hold:
- no more than a tenth more dead over all three, at most 448 against 408, and in none more than a quarter more;
- the survivors of levels 8 to 17 gain at least one and a half times as many levels over the first two, and at least one and a quarter times in the third, where the front is far above them;
- in none has more than one floor fewer fallen.

The first two are lived at the same time on two machines and the third after them. One that misses a limit of its own, or makes one of the joint ones impossible, ends it.

**Then the world that decides**: seed 839, which nothing has been tried on, 10,000 people from day 0 to the fall of floor 24 or day 210, production, with and without, on one engine. Question 45's limits took their numbers from older engines, and that was the lesson of Question 38. It lands, both changes at once, if with it
- floor 1 falls on day 23 to 35, floor 5 on day 48 to 69, no later than the latest natural world so far, and 1,500 to 2,500 are dead by day 30;
- floor 25 does not fall before day 125, and floor 24 falls no more than seven days later than without it;
- between the falls of floors 10 and 24 no more than a tenth more die than without it;
- at least a quarter more are ready as floor 24 falls than without it.

**What I expect**: the forks pass, with the dead close to the limit in the second. What I am least sure of is the third, where what the middle ranks look for may be too far away.

**Result of the three forks: they pass all but one limit.** Lived 2026-12-27, one worker, on the engine of the arms without it; seed 793 on the cloud machine of 15 GB, seed 797 on the second one.

| | 793, day 170 to 200, without | with | 797, day 102.9 to 133, without | with | 793, day 360 to 390, without | with |
| --- | --- | --- | --- | --- | --- | --- |
| Dead | 189 | 161 | 86 | 89 | 133 | 85 |
| Levels gained by each survivor of levels 8 to 17 | 2.13 | 5.28 | 4.04 | 4.96 | 0.92 | **1.09** |
| The same, levels 18 to 40 | 5.42 | 5.52 | | | 2.51 | 3.21 |
| Floors down at the end | 24 | 26 | 14 | 15 | 48 | 48 |

Over all three 335 die against 408, 18 percent fewer, where a tenth more was allowed. Over the first two the middle ranks gain 5.11 levels against 3.14, 1.63 times. **In the third they gain 1.19 times as many, and 1.25 was asked, so by the rule it stops there.** It cost 4,390 CPU seconds, 1.2 hours. The miss stands as a miss.
**The deciding world is lived all the same, because Josh said so** (2026-12-27), asked with the miss before him and before anything of that world was run. Its limits stay exactly as written above.
**A mend before it, found by the tests of single fights and not by any world.** With `blood` the bold win more than seven in ten duels against either other way of fighting, because whoever bleeds turns their back on a person who means to win. So the rule now holds against creatures only (`faces`), and against people everybody leaves as they did before. The forks were lived without this mend; the deciding world has it.
**So the forks tested a somewhat different change**, and by more than duels: some 120 of the 1,200 kinds of creature fight by the same six ways as people, and in the forks, and in the worlds of Question 38, those creatures ran from people too once they had bled that much. In the deciding world only people run, which is what the change always said. Some of the lives the forks saved may have been saved by a creature giving up.

**Result of the deciding world: it misses, so neither change lands.** Seed 839, 10,000 people from day 0, production, one worker, one engine (main at `5d48cac7b`, with and without the changes); with on the cloud machine of 15 GB, without on the second one. Judged by the limits above, unchanged.

| | without | with | limit |
| --- | --- | --- | --- |
| Floor 1 falls | day 25.4 | day 24.0 | day 23 to 35, holds |
| Floor 5 falls | day 51.7 | day 60.3 | day 48 to 69, holds |
| Dead by day 30 | 1,724 | 1,631 | 1,500 to 2,500, holds |
| Floor 24 falls | day 181.5 | day 160.5 | no more than 7 days later, holds |
| Dead between the falls of floors 10 and 24 | 309 | 299 | at most a tenth more, holds |
| Ready as floor 24 falls | 590 | **475** | at least a quarter more, 738: **missed** |

It isn't a near miss, and one moment didn't make it: with the changes fewer are ready at 13 of the 14 falls from floor 11 to floor 24. **What the changes do is spend people faster, not make more of them.** The climb from floor 10 to floor 24 takes 76 days where it took 90, and floor 24 falls where canon's pace has it, for about the same number of lives. The survivors of levels 8 to 17 gain 0.20 levels a day against 0.16. (The 15.5 and 14.1 levels of the whole stretch are over those 76 and 90 days, and so not to be set beside the 30 days of the forks.) But the raids take them up as they come, and the front stands thinner at every floor. A quicker climb on a thinner front is the opposite of what is asked for: a front that lasts.
**What is worth keeping in mind**: of the dead of those stretches 75 had level 15 or more with the changes and 166 without, 1.0 a day against 1.8. Who runs from a creature in time seems to save the experienced above all, and this is one world. It may come back only as part of a new question.
**Cost**: 4,086 and 2,892 CPU seconds with, 4,988 and 3,097 without, 4.2 CPU-hours together, some of it lived twice around floor 10. With its three forks the question cost 5.4.

## What can a guild do for the front? What was looked at first

*2026-12-27. No verdict and no world lived for one: counts in saved worlds of seed 793 (days 170, 360 and 430) and two pairs of five days. They come before Question 49, which gets its rule before its first run.*

**How the front of that world died.** Of 614 frontliners who stood below level 23 on day 170, 538 were dead by day 430, at level 38 in the middle, and only 50 of them below level 14. They do come up, and then they die. So "it needs people coming up more than fewer deaths", said here of this world before, is wrong. Of all 1,360 who died above level 14 after day 170, 859 were searching, 297 training or hunting, and 99 on a raid. 1,103 fell in open fields.
**What a guild is there.** On day 360, 238 registered guilds, 235 of them at the highest level, hold 755 million col. In 360 days no purse paid a member and nothing was taken from a store: the engine allows both and no person's deciding ever chooses either. Raising members is not among the aims there are. 168 of 370 climbers of level 15 and up are in 74 guilds, and 38 of those guilds have one climber and 14 have two.
**What guild mates tell each other.** All 9,280 facts in the pools on day 170 say that a place exists. None says how dangerous a field is, because each member pools the first 64 facts they learned that day and those come first. Yet a present mate has searched 77 percent of the fields that a member above level 14 knows of and has not searched.
**Money is no lever.** Frontliners of level 8 to 17 hold some 200,000 to 300,000 col in the middle on day 170, and the best weapon of a shop costs 13,500 to 26,000 on floors 11 to 26. Shop weapons stop getting better at floor 10.
**Weapons count as they should.** A fifth of the climbers above level 14 still carry the practice weapon of their first day, and die no more often than others. So one in twelve of them was sent, alone, against creatures two levels below, at and two above their level, once with the practice weapon of their kind and once with a shop's plain best. The better one ends the fight in a third to a half less time, and more of the fights are won. But of all 6,360 fights one killed. No single meeting on ground of one's own level is what kills, with either weapon.

**Two forms were tried for five days each from day 360, and only the second happens at all.** In the first a guild raising members only weighed their training higher, mates asked each other to train, and members told the guild at its hall what they had seen. Climbing members were in a party with a mate on 252 of some 3,250 person-days, against 227 without it, and had a mate's word on 2,122 of 87,000 fields they had heard of and not searched. In the second, with recruiting by promise and word by message as canon has it, those are 316 and 56,519 of 100,116 *(these shares, both of them, take in towns, which have a danger on the books and which nobody searches; they are no measure of C, as the second machine's session found, and the trial counts anew)*; members search won floors 993 times against 1,257. Five days say nothing about lives or levels, and both pairs had trained people run at half their blood, which the trial below does not.

## Question 49: what can a guild do for the front?

*Written on 2026-12-27, before any of its worlds has run.*

**The three changes.** All three use what the engine already lets people do. Nobody gains experience that they did not win, and nobody knows what they were not told.
- **A, raising members.** One more aim a leader can set: when fewer than six climbers of the guild whom they see are up to the next boss they know of, and somebody is behind. While it stands, members who train or climb weigh that higher, as every aim does. And a guild's recruiter who lives by climbing may ask in any climber they know and have nothing against, the highest first, where today only friends are asked.
- **B, training parties.** Somebody who sets out to train asks a mate who is there, climbs too and is within two levels. The other weighs it as any invitation, and higher the more they want to train themselves.
- **C, sharing the searching.** Members tell the guild by message how dangerous the fields are that they have seen for themselves, and read there what others told, everywhere but in a labyrinth. A field that a present mate has searched and told of is no longer worth searching again.

**The worlds.** Eight, one for each combination, each 30 days from day 170 of the world of seed 793 with 10,000 people. That day and not day 360, because 111 frontliners of level 8 to 17 are in guilds there and only 20 later. The base is main as it stands. Four run on each of the two machines, from one executable.

**How they are read.** Each change is judged by the four worlds with it against the four without. The four contrasts between changes give the spread: the root of the mean of their squares. With eight worlds that is a rough measure, and "no difference seen" means no more than that.

**It has to have happened,** or the change was not tried and is neither good nor bad:
- A: at least ten guilds a day hold the aim in the middle of its four worlds, and people join guilds at least a quarter more often than in the four without.
- B: climbing members are in a party with a mate on at least half as many days again as without.
- C: members hold a mate's word on at least a quarter of the fields they have heard of and not searched.

*Made exact on 2026-12-27, before any world with a change in it was read, after the second machine's session checked the program and asked. "People join guilds" is somebody coming into a registered guild that was registered the day before and that they were not in then, counted day by day; the chronicle's own count takes in unregistered bands, and a band that registers brings nobody in. "Fields they have heard of and not searched" is every place that is not a safe one, that they hold to exist or hold a danger for, or know a way to, and have not searched; those whose danger they hold are fewer, and that count alone would have been too easy. All of it is counted at the end of each of the thirty days, over the climbers who are in a registered guild then; a mate is somebody in the same guild at that moment, whenever they told it; a mate's word is one that the mate saw for themselves; and what somebody holds counts when they are sure enough of it to act on it (the pack's `assumption-confidence`). A way they know is one on their map or one they were told of, and both its ends count. Neither count takes in towns, and no more does C itself: members tell the guild of fields and labyrinths only, as the rule says, which the first form of the code did not keep to. "Strong enough for the boss of the fourth floor above" is level 30, what floor 26 asks. Two starts were thrown away: in the first a world stopped as floor 24 fell, in the second the program asked for level 14 there. Of all that, only the world without a change was read here to its end, and the second machine's session saw the closing lines of the world with B and passed nothing on.*

**What is measured,** for everybody and for those who were in a guild on day 170:
1. people strong enough, on day 200, for the boss of the fourth floor above the one that stands next on day 170. It is one fixed level for all eight, for each world may have come to another floor by then;
2. deaths above level 14, and among those of level 18 and more on day 170;
3. levels gained at 8 to 17 and above, and by scouts and brokers alone, who grow by searching.

**The rule for going on.**
- A change that clearly harms is dropped: fewer strong enough, or more deaths above level 14, by more than twice the spread.
- None is dropped for missing a mark. They are ranked by the first measure and then by the second.
- For C, fewer deaths alone do not carry it. If scouts and brokers gain less than nine tenths of what they gain without it, more people have to be strong enough, or it is shaped again before it is tried again.
- What goes on to a deciding world is the set of changes whose own estimates raise the first measure. It goes only if those estimates together make it at least a tenth more than in the world with none, and deaths above level 14 no more than a twentieth more. The best single world is not picked for being the best.
- If nothing meets that, none goes on, and the next question is what a guild in this world is for.

**The rule for landing** stays strict: a fresh world of 10,000 people from day 0, with and without, on a seed used for nothing before, with limits written before it runs.

## Is The Stand a worse ground than others?

*2026-12-26. No new worlds. The living of the world of Question 28 on day 330, read-only.*

The Stand on floor 23 has the most deaths of any ground over that world's life, and of the one before it. For each of 171 wild places of levels 14 to 36, up to 60 of the living who stand one to five levels above its lowest were sent there alone in the state they were in that day, to meet each kind and number of creatures its table holds six times.

**No.** 2 in 1,000 meetings at The Stand kill, while grounds one or two levels lower reach 11. On 95 of the 171 nobody died at all. The field lord lives there and the only way to the next climb leaves from it, so everybody who goes up passes. It has many dead because it has many visitors.
**What kills is a few creatures.** Of 426 kinds and numbers met, 362 killed nobody, and 33 killed eight or more in 1,000. The first of them stand at level 22 to 26 and again at 31 to 37, and the levels between have hardly any. The worst, three together of one kind at level 31, killed 62.
**And one meeting is not what kills most.** Old Willows on floor 31 has the most dead of days 300 to 330, 25 of the 175 above level 17, and there not one of 1,560 single meetings killed. So people die there of what they bring with them, or of one meeting after another. That is the next thing to look at.

## What can a trial of 1,000 people see at all?

*2026-12-26. No new worlds. A finding about our own tests, and at its end the rule for the next ones. It changes no verdict: a dropped change comes back only by a new question on new worlds.*

**How much equal worlds differ.** The five unchanged worlds under today's rules (engine of D261 and after, reference, day 0 to 170) differ in nothing but their seed:

| Seed | Dead from day 120 to 170 | Floors by day 170 | Ready on day 170 | Dead by day 30 |
|---|---:|---:|---:|---:|
| 781 | 99 | 22 | 113 | 182 |
| 783 | 80 | 22 | 136 | 187 |
| 787 | 65 | 19 | 150 | 195 |
| 789 | 68 | 20 | 135 | 206 |
| 791 | 95 | 23 | 101 | 152 |
| **Mean** | 81 | 21.2 | 127 | 184 |
| **Spread (standard deviation)** | 15, or 19% | 1.6, or 8% | 20, or 15% | 20, or 11% |
| **The spread may truly be** (95%) | 9 to 44 | 1.0 to 4.7 | 12 to 57 | 12 to 58 |

Five worlds tell the spread only to within a factor of 0.6 to 2.9, so every figure below is about right and not exact, and is more likely to flatter small trials than to wrong them.

**A pair is not a pair.** A changed world soon goes its own way, and then its seed says nothing about it. Over the eight pairs we have, a world's late dead go with those of its unchanged twin at 0.3, its floors at 0.1 and its ready at 0.0, where 1 would be a true pair. So the twin takes no chance away, and a changed world may as well be read against every unchanged world under the same rules.

**The least change that is seen four times in five** (t-test, 5% two-sided, the spread above):

| Worlds | Late dead | Floors | Ready | Dead by day 30 |
|---|---:|---:|---:|---:|
| 2 beside 2 | 106% | 9 | 87% | 62% |
| 3 beside 3 | 58% | 5 | 48% | 34% |
| 4 beside 4 | 45% | 4 | 37% | 26% |
| 6 beside 6 | 34% | 3 | 28% | 20% |
| 3 beside the 5 we keep | 47% | 4 | 38% | 27% |
| 4 beside 10 kept | 34% | 3 | 28% | 20% |

**The old rule** asks for a quarter fewer late dead, at most one floor fewer in all and as many ready. Drawn 20,000 times or more for each case, over the spread above and one 1.7 times as wide, and with late dead, floors and ready going together not at all, half or as closely as in the five worlds:

| It passes when | 2 pairs | 3 pairs | 4 pairs | 6 pairs |
|---|---:|---:|---:|---:|
| the change does nothing | 0.1 to 6% | 0 to 4% | 0 to 3% | 0 to 2% |
| a quarter fewer truly die late | 8 to 17% | 8 to 16% | 7 to 15% | 7 to 15% |
| 40% fewer die late and 20% more are ready | 29 to 52% | 33 to 55% | 36 to 56% | 39 to 57% |

So a pass is hardly ever luck, and a miss says almost nothing. **More worlds do not mend it.** Its line stands where the hoped-for effect is, so a change that does just what is asked falls under it half the time, and "as many ready" alone fails half of all changes that leave the ready as they are.

**Which sums are better read on the same floors.** From the saved floors of Question 24's six worlds, three unchanged and three with `mend`, spread within each arm:

| | On the same days | On the same floors |
|---|---:|---:|
| Ready | 18% (day 170) | **5% (when floor 14 falls), 9% (floor 18)** |
| Dead | 19% (day 120 to 170) | 38% (from floor 10 to 18) |

- **Ready: on the same floor.** Two to three times steadier, because day 170 finds one world at floor 19 and another at 23. Three worlds beside three would then see 15 to 28 percent and not 48.
- **Late dead: not simply on the same floors.** Between two floors fewer die, and a world that is held up at one floor counts all those days. But a world that has climbed further has lost more: over the five, about 8 more late dead for each floor (they go together at 0.9). At the floors each reached, `mend`'s worlds would have 71, 80 and 55 late dead if nothing had changed, and had 76, 76 and 57. So late dead must be read beside the floors reached, never alone. Five worlds are too few to correct by.
- **Counting longer helps a little:** the dead from day 100 on spread by 14%, and those from day 30 on by 13%.
- The two bands of the opening are read by day, as canon gives them, and need nothing else.

**Past verdicts on 1,000 people that were no more than chance either way.** Means of the changed worlds against the five, or against their own two where the rules were older, always with the spread of the five:

| Question | What it said | What the worlds can say |
|---|---|---|
| 11, `hurt` against `all` | not kept, 193 dead to 167 | nothing either way (p 0.3, by its own four worlds) |
| 20, `weekly` | dropped, 21% fewer late dead, four floors fewer | late dead nothing (p 0.17), floors nothing (p 0.3) |
| 21, `mend` | missed by four deaths, 23.5% fewer | nothing (p 0.14), and a pass by five deaths would have said no more |
| 22, `toll` | did not look like passing, 111 to 117 | nothing: one world |
| 24, `mend` again | dropped, 8% fewer late dead, 15% more ready | nothing (p 0.3 and 0.2) |
| 27, `ramp`, which **passed** | a quarter fewer late dead, 47% more ready | nothing sure for either (p 0.11 each). Nine floors fewer fell, and that is likely real (p 0.05). It is in the game for the lords, which the world of 10,000 in Question 28 bore out, and not for the lives |
| 29, asked again | missed on the ready, 190 to 249 | late dead and floors nothing; ready p 0.08 against all five, a hint of harm |
| 32 and 33, `stay` and its kin, one world each | stopped on the ready, 69 and 81 | the same hint (p 0.05 and 0.10). Late dead nothing (p 0.13 and 0.6) |

The three of Questions 29, 32 and 33 are changes to how companies wait and gather, and all four of their worlds have fewer ready than any of the five unchanged. Taken as one group, 85 ready against 127, that is p 0.01, though the group was made after seeing them. So it is the one thing in this list worth asking again.

**Verdicts that stand by themselves:** the first fix of Question 11 (88 and 79 dead where 289 and 261 were), `guide` in Question 17 (384 dead by day 30, ten times the spread off), `fields` in Question 18 (seven floors fewer in its one world), Question 26 (nine floors fewer in its one world), and `warn` in Question 25 (141 late dead, p 0.02, though from one world and picked by its result). Question 5 fails on floors by two in two worlds; how much the first 60 days differ between equal worlds is not measured here.

**The rule for small trials.** *Agreed with the canon campaign on 2026-12-26. It holds for questions written after that day.*

> **A trial of 1,000 people looks for large harm, and checks that a change does what it is built to do. It ends in one of three words, *better*, *worse* or *not seen*. *Not seen* lands nothing and reopens nothing.**
>
> 1. **What it is for.** Large harm, and the change's own work counted at its cause, such as raids that reach their lord. An idea hoped to change deaths by 20 to 30 percent goes straight to 10,000 people.
> 2. **The sum that decides** is named before the runs, with the size of change hoped for. If the worlds planned would not see that size four times in five, no small trial is run.
> 3. **The worlds.** At least three changed worlds on fresh seeds, read against **every** unchanged world under the same rules, five or more. Unchanged worlds are kept and added to for as long as the rules stay the same.
> 4. **The spread** is worked out again from every unchanged world under the same rules. Until there are ten, the larger of the new figure and today's (19 percent for late dead) is used.
> 5. **The tests** are two-sided. *Better* or *worse* is a t-test at 5% on the deciding sum. Every other sum may only stop the change, and only when it is *worse* at 1%. A sum that is merely a little lower stops nothing.
> 6. **Lives and the ready are compared on the same floors**, named beforehand, and not on the same days. The dead are shown beside the floors reached.
> 7. **Stopping early** is only for an opening outside canon's bands on average, or for a changed world further from the mean of the unchanged than four times their spread.

*An estimate, not measured:* in 10,000 people chance should weigh about a third as much, so late dead would differ by some 6 percent between equal worlds, and one pair would see about a quarter. Seed 797 is to help check that.

What it costs: a change that saves a quarter of late lives cannot be shown by any trial of 1,000 people we can afford (about 10 worlds a side). That was as true under the old rule, which did not say so.
