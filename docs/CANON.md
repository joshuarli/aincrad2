# What canon says of Aincrad

What the books record of how fast the castle was climbed, who died and how people organized, for calibrating a world that nobody scripts
([D257](DECISIONS.md#d257--climb-at-canons-pace-and-die-as-canon-did)). Facts are told in our own words. The numbers are in
[`experiments/canon/observations.tsv`](../experiments/canon/observations.tsv), one a line with its book, where it was read, how sure it is and what contradicts it;
the targets drawn from them are in `bands.tsv`. Day 0 is 2022-11-06, the day the game began.

## How far to trust this

Nobody here has opened the books for it. Everything was read on 2026-12-24 in secondary places: the fan wiki's timeline, boss, guild and volume pages, which cite
volume and chapter; a fan translation of *Hopeful Chant*; an excerpt of volume 2; and the official site's anime chronology. They were read through a tool that
summarizes a page, so a chapter number is a pointer and not a check. `read_in` says which. **Exact** is a date or count a book gives, **approximate** one it rounds,
**lower-bound** a number it says was passed. Whoever has the volumes should check the rows marked low and medium first.
What [How they organized](#how-they-organized) says of the test players, the guidebooks and the first two guilds is common knowledge of the books that no page read here
stated, and stands in no data row.

Where accounts differ the light novels win over the anime. *Progressive* retells floors 1 to 7 at length and is taken over volume 1 where it says more.

## When the floors fell

| Floor | Day | Date | Sure | What contradicts it |
|---:|---:|---|---|---|
| 1 | 28 | 2022-12-04 | high | The anime chronology has the fight a day sooner |
| 2 | 38 | 2022-12-14 | high | |
| 3 | 45 | 2022-12-21 | high | |
| 4 | 51 | 2022-12-27 | high | |
| 5 | 55 | 2022-12-31 | high | One guild tried to take it alone, ahead of its rival |
| 6 | 59 | 2023-01-04 | high | |
| 7 | 63 | 2023-01-08 | high | |
| 25 | 145 | 2023-03-31 | medium | |
| 28 | 184 | 2023-05-09 | medium | |
| 38 | 336 | 2023-10-08 | high | |
| 40 | 346 | 2023-10-18 | high | |
| 50 | 414 | 2023-12-25 | low | The owner's brief has January 2024, day 421 to 451 |
| 73 | 698 | about 2024-10-04 | medium | |
| 74 | 712 | 2024-10-18 | high | The brief has the day after |
| 75 | 732 | 2024-11-07 | high | The game ends here |

The front was seen on floor 30 on day 228, 49 on 413, 55 on 474, 56 on 486, 59 on 533 and 63 on 596. These are floors being climbed, not floors cleared, and a visit to a
lower floor is never read as its clear.

**The shape.** A month for the first floor, ten days for the second, then four to seven days each to floor 7 and 4.6 to floor 25. After floor 25 it breaks:
13 days a floor to 28 and 15 to 38. It quickens to about seven around floor 50, and holds near 12.5 from there to 74. So canon's pace does not simply slow. It slows
where the clearers were hurt, and D207's reading, four days a floor to floor 28, was wrong about 26 to 28.

## Who died

- 213 at once, killed from outside, before anyone knew the rules.
- About 2,000 of 10,000 within the first month, most of them before floor 1 had fallen. The wiki sets that count on day 15 and most tellings at about a month.
- About 6,000 alive on day 732, so 3,000 to 4,000 dead in all: 1,000 to 2,000 in the 23 months after the first.
- **So the daily risk falls about tenfold or more:** some 7 in 1,000 a day in the first month, and 0.2 to 0.4 after it.
- Disasters stand out of that. At floor 25 more than half of a guild of forty died in the boss room, and more of those who came to help. At floor 75 ten scouts of
  twenty died the day before and 14 raiders of 32 in the fight.
- Floors 25, 50 and 75 have bosses beyond their floor's measure. That is the one difficulty canon ties to a floor's number.

## Who climbed

- **Raids:** 44 people in seven parties for floor 1, 48 at most in one raid and six to a party, two raids at once for floor 25, 48 chosen of more than 100 clearers for floor 40,
  32 for floor 75.
- **The front** is a few hundred people, in canon's second year too. Nobody says how it was refilled, only that it was.
- **The middle:** by the second year many hunt well behind the front, for a living and company, at levels a little over the floor they choose.
- **Those who stayed:** more than 1,000 had never left the first town by day 474.
- **Levels:** people count themselves safe about ten levels over the floor. Raiders of floor 40 were at 48 to 57. A middle player on floor 35 was at 44 while the front
  was on 55. This is what careful people want, not what a boss demands.

## How they organized

- Those who had played the test knew the first floors, and the test was wrong in places that killed. What they knew reached others through a broker's free guidebooks.
- The first two clearing guilds formed on floor 3, with a quest for it, and raced each other. One broke on floor 25, went home and grew into the largest guild, 3,000 people
  holding floor 1 and climbing nothing.
- The strongest guild formed around that disaster and stayed small: 26 members at floor 40.
- What a guild gave its members, read on 2026-12-27: short messages at any distance, but never into or out of a dungeon; a store in common, closed to them inside one too; a list
  that shows where each member is, dungeons apart; a little more strength for those of one guild who party together; and a share taken from what they earn, for the guild's
  chest. Friends had the messages too, whatever the floor; to a stranger one could write only on the same floor and knowing the name. The guild page says the first and the
  Otapedia page the last; the two agree where both speak. Confidence: middling, for neither names a chapter. In the simulation friends talk at any distance already, and a guild's shared knowledge can only be read
  and added to at its hall.
- Smiths, merchants, cooks and brokers lived by those who climbed, and murderers by all of them: one red guild was hunted down by the clearers in June 2024. The wiki sets the front on floor 70 that week and on 63 two days before, so neither
  is used here after floor 63.

## What canon does not say

How many were at the front in the first month; anyone's level on most floors; how many died of what; how a middle player became a clearer; what lies above floor 75. No
number is given for these, here or in the data. Floor 100's band is a design target.

## Where the world departs from it

`canon RUN LAST_DAY DAY...` (an example of `worldlab`) prints a saved run beside this data. 10,000 people, 100 floors, seed 3, production profile, day 0 to 60, engine
`0f2690761` (before D256), E2. One world, so where it stands and not how sure.

| | Canon | This world |
|---|---:|---:|
| Floor 1 falls on day | 28 | **3.3** |
| Floor 5 | 55 | **15.4** |
| Floor 7 | 63 | **22.9** |
| Floors down by day 60 | 6 | **15** |
| Days a floor, 5 to 7 | 4 | 3.8 |
| Days a floor, 8 to 15 | 4.6 | 4.2 |
| Dead by day 30, in 1,000 | about 200 | **52** |
| Dead by day 60, in 1,000 | little more than 200 | 126 |

**The risk runs the wrong way.** Of 1,000 living people 0.8 die a day over days 0 to 10, 1.5 over the next ten, then 3.0, 2.2, 2.8 and 3.1. Canon's falls. People here are
safe at first, because the ones who climb are few and the first floors ask little (level 2 for the first boss), and they die more as they get further.

**It is the wrong people.** 1,177 of the 1,269 dead are frontliners and scouts, and 1,094 of the 1,269 died exploring new ground or scouting a boss's room. Four in the
first 30 days were at level 1. Canon's first month kills beginners.

**From floor 5 the pace is canon's already.** The excess is all in the opening: 15 days where canon took 55. After it the world climbs as fast as canon did, and does so by using
people up: 1,280 became ready for the next boss between days 10 and 20, 370, 158, 10 and 1 in the tens of days after. At day 60 the middle of the living is at level 3
and the top hundredth at 11, while the next boss asks 18.

**Small worlds show the same opening,** so it can be studied cheaply: 1,000 people (seed 3, an earlier engine of the same week) clear floors 1 to 7 on days 2.3, 5.8, 8.4, 11.1, 14.3, 17.9 and
21.9. Its first boss fell to the first company that tried, four people at level 2 or so. Canon sent 44 and lost their leader.

So there are three faults and not one: an opening too easy to climb and too kind to beginners, a risk that grows as people learn, and a front nobody joins. Slowing everything
would mend the first and worsen the third.

**Since [D258](DECISIONS.md#d258--an-opening-that-has-to-be-learned)** the first two faults are mostly mended in worlds of 1,000 people: floor 1 falls on days 25 to 26 and floor 5 on days 48 to 55, about 210 of 1,000 are
dead by day 30, nearly all of them at level 1, and 240 to 290 of 750 living are ready for the next boss on day 60 ([trials](../experiments/opening/README.md)). The table above is from before it.

**Since [D259](DECISIONS.md#d259--blood-lost-in-a-fight-comes-back-with-rest)** so is the third, in worlds of 1,000 people: the risk falls after the first month and stays down, 0.8 of 1,000 living a day between days 110 and 120, floors
2 to 25 take four to six days each, and floor 25 fell on day 153 in the one world run so far. It rises again on floors 20 to 26, where climbers go about alone.

**The first natural world of 10,000 people to day 170** (seed 779, production profile, 2026-12-24) is inside every band: floors 1, 5 and 25 fall on days 23.0, 59.7 and 168.1, 176 of 1,000 are dead by day 30, 103 and 100 people
die in days 90 to 120 and 120 to 150, and 375 are ready for floor 26. The risk rises again after day 150, to 1.1 of 1,000 living a day. It is one world, and floors 1 and 25 are near the edges of their bands ([question 14](../experiments/opening/README.md)).

**The same world to day 257** keeps canon's pace to floor 28 (day 184 in both) and not after: floor 40 falls on day 246, where the band opens on day 300. Lords above floor 10 are no obstacle, and the risk stays near 1 in 1,000
living a day in place of falling ([Questions 23 and 26](../experiments/opening/README.md#question-23-does-the-climb-go-on-above-floor-25)).

**With lords that count, a second natural world of 10,000 people** (seed 793, [D261](DECISIONS.md#d261--a-lord-is-a-fight-for-a-company-on-every-floor), production profile, 2026-12-25) clears floors 1, 5, 25, 28 and 40 on days 26.7, 63.0, 191.7,
219.5 and 321.3, where canon has 28, 55, 145, 184 and 346. Every band holds but floor 25's, which is missed by 22 days. 178 of 1,000 are dead by day 30 and 362 by day 330. Two things are still not canon's: the risk
stays near 1 in 1,000 living a day from day 210 where canon's is 0.2 to 0.4, and the front wears thin, from 523 ready for the next lord on day 170 to 272 on day 330 ([question 28](../experiments/opening/README.md)).
## Sources

- <https://www.swordart-onlineusa.com/chronology/>, <https://www.swordart-onlineusa.com/aincrad/story/?no=02>, <https://www.swordart-onlineusa.com/aincrad/story/?no=14>
- <https://swordartonline.fandom.com/wiki/Sword_Art_Online_Timeline>, [Boss](https://swordartonline.fandom.com/wiki/Boss),
  [25th Floor](https://swordartonline.fandom.com/wiki/25th_Floor_(Aincrad)), [Aincrad Liberation Force](https://swordartonline.fandom.com/wiki/Aincrad_Liberation_Force),
  [volume 1](https://swordartonline.fandom.com/wiki/Sword_Art_Online_Light_Novel_Volume_01), [Progressive 1](https://swordartonline.fandom.com/wiki/Sword_Art_Online_Progressive_Volume_01)
- <https://dreadfuldecoding.argos-cats.com/posts/hopeful-chant/>
- Read on 2026-12-27: <https://swordartonline.fandom.com/wiki/Guild>, <https://otakumode.com/otapedia/anime/sword_art_online/relationships_sao>
