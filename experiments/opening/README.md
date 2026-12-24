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
