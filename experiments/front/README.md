# Why the front stops

Questions about how far a natural world climbs, asked down the [ladder](../../docs/roadmap.md#profiles). Each is written here before the runs that answer it.
Every run's CPU is counted toward S4, those of dropped candidates too.

## The reading every question gives

Floors cleared are the point, and few enough in a window that chance moves them. What feeds them is the flow of people ready for the next boss, so from question 6 on every arm also reports it (`diagnose-from` gives it by day, the `ready_flow` example between a run's saved days):
how many come to the level the next boss asks, how many of the ready die, how many a harder boss leaves behind, how many are left, and for each band of levels below the ask how many people it holds, the levels they gain and how many die.
**A change that lowers deaths without raising the number who become ready, or the floors cleared, is not progress,** whatever else it does. A pass rule names floors cleared or the ready who arrive, never deaths.

The large world of seed 3 (production, engine `0f2690761`, ten days at a time):

| Days | Ask at the end | Ready at the end | Became ready | Ready who died | Left behind | One or two levels short: people, levels gained, deaths | Three to five short |
|---|---|---|---|---|---|---|---|
| 10 to 20 | 8 | 314 | 1,280 | 74 | 1,561 | 2,637, 3,347, 68 | 6,614, 2,807, 11 |
| 20 to 30 | 10 | 230 | 370 | 166 | 288 | 899, 1,000, 112 | 2,910, 2,580, 16 |
| 30 to 40 | 13 | 114 | 158 | 99 | 175 | 288, 358, 64 | 2,070, 1,466, 38 |
| 40 to 50 | 14 | 80 | 10 | 36 | 8 | 47, 25, 26 | 546, 424, 148 |
| 50 to 60 | 18 | 26 | **1** | **53** | 2 | 45, 11, 18 | 368, 176, 124 |

So the flow stops around day 40. After it the front lives off those it has, and two in three of them die in ten days. Those three to five levels short gain half a level in ten days while a third of them die: nobody can cross that band.

## 1. Does the front run out of people because they go out alone?

**What was seen first** (looking only, nothing judged). In the 10,000-person world of seed 3 (production, 100 floors) 727 of the living were at the level the next boss
asked on day 20, 201 on day 30, 72 on day 40, 44 on day 50 and 18 of 8,621 on day 60. Between days 40 and 50 more than half of those at level 10 to 12 died, nearly all of them exploring.
In a 1,000-person one nobody dies in the wild of floors 1 to 5 and 5 to 15 percent of those out on floors 6 to 9 are dead a day later. In 36 grown reference worlds of 500 people a
fight at one or two levels above the creatures kills 4 to 7 in a thousand of those who fight alone, about 1 in a thousand of two and next to none of three, and 95 percent of those killed in a fight were alone.
Continued from day 60 (`checkpoints/front`, accelerated) the front clears floor 16 on day 61 and floor 17 only on day 91.

**Selection.** 1,000 people, 100 floors, grown to day 40 and continued to day 80, all accelerated, seeds 701 to 704, beside one long look at `checkpoints/front` from day 60 to 100. Candidates:

- `together`: being alone in a field counts as a level of danger, as it already does in a labyrinth, and people look for company for a field as they do for a labyrinth.
- `meeker`: nobody goes where the creatures are above their level (`risk-levels-by-boldness` 0 at both ends).
- `crowds-hard`: each creature beyond the first counts as a level of danger, up to six.

A candidate goes on when its mean over the four worlds is at least one floor above the unchanged arm's and it is behind in at most one. At most two go on. Budget: 1.5 CPU-hours.

**Confirmation.** The reference profile throughout, worlds grown by it, seeds 711 to 716, same days. The answer is yes for a candidate whose paired difference in floors cleared
over the window has a 95 percent interval above zero. Deaths, levels and money are reported beside it. Budget: 6 CPU-hours.

**Result: no candidate goes on.** Floors cleared from day 40 to 80, seeds 701 to 704: unchanged 6, 1, 2, 4; `together` 6, 2, 1, 6; `meeker` 6, 0, 4, 6; `crowds-hard` 6, 3, 2, 4.
The gains of 0.5 to 0.75 floors are below the one the rule asks. Deaths hardly move, and `together` left the share of fights had in company where it was: the dead are mostly exploring ground they hold no
belief about, so a rule about believed danger never reaches them. None was run at reference, so these are unproven rejections, not refutations. CPU: 0.72 hours.

## 2. Do the people behind the front stop growing because the ground is hunted out?

**What was seen first.** In the 10,000-person world on day 58, 788 people at level 7 won 182 fights between them in a day; the 402 of them who are frontliners hunted 4.2 hours each and gained 0.033 of a level,
276 of them nothing. Looked at every hour, 87, 83, 76, 82 and 77 percent of the wild places of floors 2 to 6 held no creature, and 0 percent of those from floor 11 up. A ground on
floors 2 to 10 holds 10 groups (a road 4) and refills once a day; on the floors above it holds 60. So a floor there feeds at most 72 fights a day, however many live there. In 1,000-person worlds
0 to 26 percent stand empty, so what this asks is a question of crowding and a small world cannot answer it. The doubled supply rejected on 2026-11-13 changed the 60s to 120 and left these 10s and 4s alone.

**Selection.** The 10,000-person world of seed 3 (production) from day 40 to 60, accelerated, one run each: unchanged, `pools-2.5` and `pools-6` (the pools of floors 2 to 11 times that, so 6 gives them the 60 of
the floors above; the refill rate stays, and still fills them in a day). A candidate goes on when levels gained over the window are at least a quarter above the unchanged arm's and
floors cleared are no fewer. The smaller of two that pass goes on. Budget: 1 CPU-hour.

**Confirmation.** Reference throughout, 4,000 people, worlds grown by it, seeds 711 to 714, days 20 to 50. Yes when the paired difference in levels gained has a 95 percent interval above zero;
floors cleared, deaths and money are reported beside it, and the pace of floors 1 to 10 must not be faster than D207 asks. Budget: 6 CPU-hours.

**Result: it does not go on.** With grounds six times as full floors 12 to 15 fell on days 43.2, 48.6, 52.0 and 56.6 against 43.4, 49.4 and 55.3 for 12 to 14: one floor more, but 15 percent more levels gained (15,210
against 13,252) where the rule asks 25, and 1,181 dead against 1,037 by day 60. `pools-2.5` was stopped, since it could only do less. The scarcity is real and is not what binds: on day 58 with the fuller grounds the level-7
frontliners still gained only 0.123 of a level. CPU: 0.66 hours, 0.22 of them a run whose fuller grounds never reached the world (`--tuning` took no pools then; it does now).

## 3. Do people stay on ground they have outgrown because it still pays a trickle?

**What was seen first.** Of the 402 frontliners at level 7 on day 58, 175 know no ground nearer than two levels below them, 150 none nearer than one, and 77 any at their own level. 84 percent of their hunting is of creatures two or
three levels below them, which pay a fifth or nothing. The mind has a wish for this, `needs-training-ground`, "having outgrown the ground they train on", but it wakes only when no known ground pays anything at all. And a place is
believed as dangerous as the worst it commonly sends (D238), so what training there is expected to pay is also the worst meeting's share: truth pays 0.55 to 0.75 of what is expected at par and 0.1 to 0.5 of it
two levels below (`training_ground` example). Told that ground paying under half is outgrown while there is somewhere to look, the same 402 gain 0.198 of a level that day in place of 0.033, and 35 in place of 276 nothing.

**Selection.** `outgrown`: known ground whose share is under 500 permille counts as outgrown whenever the person has a frontier they would go to. Accelerated, against the unchanged runs above: the 10,000-person world from
day 40 to 60, and seeds 701 to 704 from 40 to 80 (seed 701 was seen before this was written: no floor either way). It goes on when the large world gains at least a quarter more levels and clears no fewer floors, and the
small ones clear no fewer on average. Budget: 0.5 CPU-hours.

**Confirmation.** As question 2's.

**Result: it does not go on.** The large world gains 10 percent more levels (14,530 against 13,252), clears two floors against three and loses 1,153 people against 1,037. The small ones clear 6, 0, 0 and 3 floors against 6, 1, 2 and 4.
People who go looking learn more in the first day and are laid up more after it, and what they gain is not at the front. CPU: 0.31 hours.

## 4. Do the bosses ask for higher levels than winning takes?

**What was seen first.** In the large world 36 attempts by day 60 brought down 30 bosses, and floors 3 to 15 fell 3.6 days apart, which is D207's pace. What runs out is people at the level the next boss asks:
26 for floor 16's 18. The asks were written with the floors' cards, one or two levels above the floor's own ground, and are what decides who may call, sign up and scout.
A raid turned back already raises what people hold the boss to ask (`level_asked_of`), so an ask that is too low corrects itself, and one that is too high never does.

**Selection.** First, the odds: every boss attempt of the small worlds fought again 64 times (`--boss-draws 64`). If the median attempt wins under 90 percent of them, the question ends there with a no.
Otherwise two candidates, `ask-1` and `ask-2`: every ask above 7 that many levels lower, boss and field boss. Accelerated, seeds 701 to 704 from day 40 to 80, question 1's rule: a mean of at least one floor more than the unchanged arm
and behind in at most one world. The smaller change of two that pass goes on. Budget: 0.7 CPU-hours.

**Confirmation.** Reference throughout, 1,000 people, worlds grown by it, seeds 711 to 716, days 40 to 80. Yes when the paired difference in floors cleared has a 95 percent interval above zero. Deaths (D249), deaths of raiders and
the pace against D207's are reported beside it. Budget: 6 CPU-hours.

**Result: neither goes on.** Of 16 attempts of seeds 701 and 702 (most of a floor's lords met by three to five people, its field boss by one) 13 win all 64 draws. The asks are indeed far below what stops a raid, and yet lowering them does nothing: on seeds
701 and 703 both arms tell the unchanged story to the last death, because nobody stands within two levels below an ask. On seed 702 `ask-1` clears no floor and `ask-2` one, as the unchanged arm does. Seed 704 was not run: no result there could pass the rule.
CPU: 0.67 hours, 0.47 of them the large world from day 60 to 100, which every later question is compared with: it clears floor 16 on day 61.2 and floor 17 on day 67.4, and then **nothing until day 100**.

## 5. Does nobody follow the front because nobody is told what lies outside a town?

**What was seen first.** On day 60 of the large world 25 people are at level 18 to 21, two at 15 or 16, none at 14 or 17, and the 13 at 13 are the best of everyone else: the first climbers rose with the floors, and nobody comes after them. Of the 34 frontliners at level 10 on day 58
none holds a danger for any ground nearer than one level below them, and 30 none nearer than two, so they train on floor 7, some while staying in floor 9's town. A person learns how dangerous a place is by standing in it or by being told by someone who has. Those who go to look
are the ones who die there (question 1), and those who do not stay where they are (question 3). The Town of Beginnings already tells whoever comes to it how dangerous West Field is (`briefing`); no other town says anything.

**Selection.** Two candidates, content alone: `gates`, every town and village tells how dangerous the open grounds its own ways lead to are, and `floor`, how dangerous every open ground of its floor is. Hidden places, labyrinths and boss rooms stay untold. Accelerated, seeds 701 to 704
from day 40 to 80, question 1's rule. Budget: 0.4 CPU-hours. One that passes is then run in the large world from day 60 to 100, where it must clear at least one floor after day 68 (0.5 CPU-hours).

**Confirmation.** As question 4's.

**Result: neither goes on.** Floors cleared 5, 3, 2 and 4 with `gates` and 6, 3, 2 and 3 with `floor`, against 6, 1, 2 and 4: a quarter of a floor more on average. Levels gained rise by 8 and 10 percent. Four days after the large world is given `floor`, 24 of 30 frontliners
at level 10 still hold no danger nearer than two levels below them: they stay around floor 7 and do not come to the towns that would tell them. CPU: 0.21 hours.

**Looked at afterwards, not a verdict.** The screens of questions 1 to 5 did not record the ready flow. They did follow the scouts and brokers within six levels of the ask at the start of the window, 792 in all. In `together` 158 of them die and a survivor gains 4.89 levels, against 183 and 4.91 unchanged: it kept
some people alive and made nobody grow. `floor` is the only arm where both are better: 180 die and a survivor gains 5.08.

## 7. Does anyone come up behind the front once exploring is survivable and people look for ground that pays?

**What was seen first.** Since D256 the front goes further, and in the large world still nobody becomes ready between day 60 and 100. The band below grows by 0.05 to 0.1 of a level a day (questions 2 and 3), where keeping up with a floor every four or five days takes a quarter of one. They train two or three levels
under themselves because it is all they know. Two ideas that touch this were dropped while exploring killed: `outgrown` sent people to look and cost floors, `floor` told them and they did not come to hear it. What made the first costly has changed, and neither was tried with the other.

**Selection.** Three candidates on the engine with D256: `seek` (question 3's `outgrown`), `told` (question 5's `floor`) and `both`. Accelerated, fresh worlds of 1,000 people grown on that engine, seeds 721 to 724, day 40 to 80. The measure is the people who came up: those who on day 80 are at a level the boss of day 40 asked, or above, and were below it on day 40.
A candidate goes on when over the four worlds at least a quarter more come up than in the unchanged arm, in at least three worlds no fewer, and floors cleared are fewer by at most one in all. The most who come up decides between several. Budget: 0.8 CPU-hours.

**Confirmation.** Reference throughout, 1,000 people, seeds 731 to 736 grown on that engine, days 40 to 80. Yes when the paired difference in people who came up has a 95 percent interval above zero and floors cleared are no fewer in all. Then the large world, grown again, from day 60 to 100: more than the unchanged arm must become ready.

**Result: no verdict, because the accelerated profile cannot judge this.** All three came out level with the unchanged arm (1,004 came up unchanged, 988 `seek`, 965 `told`, 944 `both`), and the level is the profile's own. From one and the same reference world (seed 711, day 40) the reference sees 61 of its 69 scouts and brokers dead by day 80
and 6 at the ask, the accelerated profile 33 dead and 36 at the ask: a day settled by rule credits the experience the career earns and keeps the person out of the wild. So **who comes up behind the front is not a question for R2.** Its trust in levels is in which way a change moves their sum; its trust in floors is untouched, and D256's floors were
confirmed at the reference. The levels gained that questions 2, 3 and 5 quote are the profile's too. CPU: 0.50 hours.

**What the reference says instead**, from question 6's six worlds. Of the 424 scouts and brokers within six levels of the ask on day 40, 392 are dead by day 80 without D256 and 354 with it; 21 come up to that ask without it and **45 with it**. So it does bring more of them up by a fixed mark, though no more people meet the mark that rises with each floor
(72 and 77). They die at 5 to 7 percent a day one or two levels short, and in 37 of the 48 kept fights that killed people at levels 8 to 13 in an older 1,000-person world the dead went in already wounded: exploring and scouting ask nothing about wounds.

## 8. Do more come up when scouts keep a hunter's watch, or go out whole?

**What was seen first.** Five of six scouts and brokers near the ask on day 40 are dead by day 80, and in the large world nearly everyone who died at their levels was out to look at something. `watchful` passed question 6's screen beside `mindful` and was never confirmed. And a person with a serious wound still mending keeps to their bed, unless they are scouting the way to the
boss: then they go as they are, and from level 14 up it is on that errand that 85 of 92 died there.

**Straight at the reference,** since question 7 showed that no cheaper profile can say who comes up. Two candidates against D256 as it stands: `watchful`, exploring counts as hunting does, and `whole`, scouting the way to the boss waits for a serious wound to mend as everything else does. The worlds of seeds 711 to 716 grown for question 6, day 40 to 80, whose runs with D256 are the
unchanged arm. The measure is the scouts and brokers within six levels of the ask on day 40 who were below it and are alive on day 80 at that ask or above. Yes for a candidate whose paired difference has a 97.5 percent interval above zero (two are tried) and which clears no fewer floors in all. If both, the one with more floors. Budget: 0.8 CPU-hours.

**Neither passes.** Reference throughout, seeds 711 to 716, days 40 to 80, paired differences a world with 97.5 percent intervals.

| Over the window, six worlds | D256 | `watchful` | Difference | `whole` | Difference |
|---|---|---|---|---|---|
| Of 424 near the ask, came up to it | 45 | 61 | +2.7 (−2.4 to 7.8) | 56 | +1.8 (−2.6 to 6.3) |
| Of them, dead by day 80 | 354 | 340 | −2.3 (−8.4 to 3.7) | 345 | −1.5 (−6.2 to 3.2) |
| Floors cleared | 44 | 46 | +0.3 (−0.7 to 1.4) | **35** | −1.5 (−2.6 to −0.4) |
| Levels gained | 7,601 | 7,927 | +54 (−56 to 165) | 7,686 | +14 (−53 to 82) |
| Became ready for the next boss | 77 | 88 | +1.8 (−2.2 to 5.9) | 105 | +4.7 (−0.7 to 10.0) |
| Ready on day 80 | 87 | 110 | +3.8 (−4.5 to 12.1) | 142 | +9.2 (1.7 to 16.6) |

`watchful` is ahead in five worlds of six and may be a small gain; these six worlds cannot tell. `whole` shows why a larger stock of ready people is no success by itself: it holds nine more a world because they wait, the bosses wait with them, and the rising ask that disqualifies the rest rises more slowly.
Both leave the main fact where it was: four in five of those near the ask on day 40 are dead forty days later. 0.83 CPU-hours.

## Where the hours of those near the ask go

Not a question yet, a look at one world (reference, 1,000 people, seed 741, D256, day 40 to 60; example `plan_ledger`): 182 people up to six levels below the next ask, of whom 41 die and the
rest gain 148 levels.

| Plan held | Hours | Levels' worth of experience | Deaths | Levels a death |
|---|---|---|---|---|
| `explore-frontier` | 10,967 | 55 | 26 | 2.1 |
| `hunt-and-sell` | 11,707 | 30 | 5 | 6.0 |
| `train-for-boss` | 4,147 | 17 | 3 | 5.7 |
| `party-hunt` | 16,099 | 9 | 0 | none died |
| none | 15,779 | 7 | 0 | none died |

Exploring is both the best teacher and the worst killer, and two thirds of its hours are spent in bed afterwards. **The other half of the story is waiting.** Of the hours given to a hunt in company, or to no plan, 44 percent of
all, two in three go to `Wait` (days 40 to 50), against 324 of 8,001 to hunting: a party is proposed and then waited for. Company is the one way of gaining here that killed nobody, and it hardly happens.

## What the answers have cost (S4)

| Questions | Verdicts | CPU-hours | Verdicts an hour |
|---|---|---|---|
| 1 to 5 | nine, all no | 2.54 | 3.5 |
| 1 to 6, with the confirmation and the audit | eleven | 5.11, of them 1.80 at the reference | 2.2 |
| 1 to 7 | eleven; three more gave no verdict | 5.65 | 1.9 |
| 1 to 8 | thirteen, of them two at the reference from the start | 6.48 | **2.0** |

The hours hold every arm, the unchanged ones, the small worlds grown, two runs that a mistake voided (0.25) and the large world's forty more days, twice (0.9). Not counted: growing the large world (0.74, done for S6) and looking at single days before asking (about 0.5).
Two of the eleven verdicts have been checked at the reference, the one yes and the nearest no, and both held. `watchful` passed question 6's screen and got no confirmation for itself; question 8 asked it something else, and beside D256 it shows no gain that six worlds can tell.

### An audit of the drops

Nine rejections by one screen say nothing of its misses. So the nearest of them is run as if it had passed: the dropped candidate with the highest mean difference in floors cleared over seeds 701 to 704, which is `meeker` (0.75 of a floor more, behind in one world). Reference throughout, 1,000 people,
worlds grown by it to day 40, continued to day 80, seeds 711 to 716. The drop counts as wrong if the paired difference in floors cleared has a 95 percent interval above zero, the rule a passed candidate must meet, and as correct otherwise. A wrong one is a finding about the screen's rule and its four seeds; it reopens no other
candidate. Budget: 1.5 CPU-hours.

## 6. Do those behind the front die because someone exploring is caught unready?

**What was seen first.** In the large world from day 40 to 60, 181 people died at level 11 to 13, the band nobody crosses. 172 of them were carrying out the plan `explore-frontier` and 4 were training; at levels 8 to 10 it is 198 and 11 of 223, and from level 14 up 85 of 92 were scouting a boss room. They were not out of their depth:
the place was at their level or below for all of those at 11 to 13. Where the fight was kept they were mostly alone against two or three, and the fight had opened on them `Occupied`. A meeting asks how a person came to it: hunting adds 20 to their watch and being occupied takes 20 away, and exploring, having no line of its own, counts as occupied, like foraging.
So whoever looks over ground they have never seen is as easily surprised there as someone picking herbs.

**Selection.** Two candidates, one line of the rules each: `watchful`, exploring counts as hunting does, and `mindful`, as travelling does (no change to watch). Accelerated, seeds 701 to 704 from day 40 to 80 against an unchanged arm that records the ready flow, and the large world from day 60 to 100 for the one that passes. It passes when
it clears at least one floor more on average and is behind in at most one world, **or** when over the four worlds together at least a quarter more people become ready, in at least three of them no fewer, and floors cleared are no fewer in all. In the large world it must then clear a floor after day 68. Budget: 0.9 CPU-hours.

**Confirmation.** As question 4's, with the ready flow beside it.

**Screened.** Both pass, and level with each other: 21 floors in the four worlds with either, against 13.

| Floors cleared, day 40 to 80 | 701 | 702 | 703 | 704 | All |
|---|---|---|---|---|---|
| unchanged | 6 | 1 | 2 | 4 | 13 |
| `watchful` | 7 | 3 | 4 | 7 | 21 |
| `mindful` | 8 | 1 | 6 | 6 | 21 |

As in the earlier questions the smaller change goes on: `mindful`. In the large world from day 60 to 100 it clears six floors, 16 to 21, on days 61.2, 66.9, 73.7, 80.3, 84.5 and 89.2, where the unchanged world clears 16 and 17 and then nothing.

**Confirmed.** Reference throughout, 1,000 people, seeds 711 to 716, days 40 to 80, all six worlds ahead:

| Over the window, six worlds | Unchanged | `mindful` | Paired difference a world, 95 percent interval |
|---|---|---|---|
| Floors cleared | 29 | **44** | +2.50 (1.40 to 3.60) |
| Levels gained | 6,785 | 7,601 | +136 (75 to 197) |
| Deaths | 808 | 698 | −18 (−30 to −7) |
| Became ready for the next boss | 72 | 77 | +0.8 (−4.7 to 6.4) |
| Ready who died | 215 | 144 | −12 (−19 to −4) |
| Ready on day 80 | 21 | 87 | +11 (2 to 20) |

Landed as D256. Floors now fall about 5.5 days apart in these small worlds, no faster than D207 asks. **What it does not do** is bring anyone up: as many become ready as before, and the front goes further because those who are ready live to fight the next boss. In the large world nobody at all becomes ready between day 60 and 100, and three
of the ready are left at the end. The climb will stop again when they are gone.

**Result: the drop was correct.** 32 floors against 29, a paired difference of 0.50 (−0.79 to 1.79). It also loses 105 levels a world (−132 to −78) and brings up nobody more: caution keeps people alive (718 dead against 808) and holds them back.
