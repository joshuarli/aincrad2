# Thought that costs what it is worth

**Status:** design and first measurements, 2026-12-26. Its exact parts are being built and need no trust, because a world's hash proves them. Its one approximation is the
[planned day](planned-day.md), which is a use of what is described here and not a profile of its own kind.

## Why

A day of 10,000 people on day 330 costs 54 s, and two thirds of it is 78,658 decisions at 0.6 ms each. Every one of them begins from nothing: it looks at the whole town, asks again where every known road leads, weighs every aim and
every chore, and then in most cases does what the plan in hand already said. A phone needs the day in 4.5 s. Fewer decisions alone do not get there, since [few of them are idle](planned-day.md#the-smallest-first-step), and neither does shaving.
What is asked here is that thinking costs as much as has changed since the last thought.

## Three ways to not think a thing again

1. **Shared**: many people ask the same of the same state. It is worked out once and kept beside what it rests on (`Kept` in `a2-sim`). Whoever asks looks first whether that still holds. The register of guilds every town shows is the first.
2. **Remembered**: one person asks again what they asked hours ago. The answer is kept by a digest of everything the question read, so it can never be given for another question, and nobody has to say when it went stale. Roads from where one stands are the first.
3. **Gone on with**: nothing that bears on the plan has changed, so the plan's next step is taken without weighing it against everything else. This is the one that approximates, and the one that saves most.

The first two are exact. They are derived, so no save holds them, and a world with them has the hash of one without.
The third approximates only what somebody chooses. What they then do is done by the code that does it now: roads are walked, fights fought, goods bought, offers answered, and what comes of it is theirs.

## What really changes between two decisions

Seed 793, 10,000 people, the first twelve hours of day 330, 34,780 decisions. A person's first has nothing to be compared with, so no row can reach 100.

| the same as at this person's last decision | percent |
|---|---:|
| errands | 81 |
| gear, skills, pack, wounds | 79 |
| who they are for the evening, their guild | 76, 70 |
| the ways they know | 69 |
| mail waiting | 65 |
| shelves of the shops here, food at home | 58 |
| place, promises, purse | 56, 54, 54 |
| the town's register | 48 (and 99 the same as somebody else's) |
| everything of town life here | 26 |
| their mind: goals and plan with its clocks | 16 |
| who is standing around them, and what is said of them | 9 |

So what a person *has* seldom changes, where they are changes every other time, and company always does. Remembering pays for roads, gear and plans, sharing pays for towns, and a view of the people around has to be built each time it is needed, so it has to be needed less often.

## What was won first

The register shared, the roads remembered and one sum of cooking worked out once instead of for each recipe: 11 percent of two hours of the day, side by side, and the same hash ([PERF](../PERF.md)).

Then a fourth way showed itself, which belongs before the others: **ask only what the thought needs**. Weighing a plan needs to know whether there is a water to fish, not which is best. Stopping at the first took 12 percent of all instructions.

And the plainest of all: **do not ask twice in one breath**. A turn asked daily life what it wants before it chose what to do, and asked again for what to do in passing beside it. Nothing had changed in between, so one look now serves both, about 4 percent of the time.
So does a turn's review, which asked what speaks for a career once for each goal it took up or let go, from nothing each time. One look for all of them, on top of what the turn already knows, took 4.8 percent; keeping the best places for a turn, 0.7.
And nobody without a craft goes over its recipes any more, nor shares out their larder for a dish that lacks a whole line: 7.3 percent.
One that did not pay: news for a friend who was already told today was worked out and thrown away. Leaving it out keeps the hash and saves nothing that can be seen, because some friend nearly always has yet to be told, and one is enough to need the news.
**Stop when you know.** Remembering roads (above) was the wrong half of a right thought. A question about roads was hashed whole to see whether it had been asked before, four in ten had, and the rest searched everything a person knows. Most questions are about places near by, so a search that waits
where it stopped and goes on when asked further beats both, and needs no memory from one decision to the next.
Nor did a third: whoever does several things in one turn looks around anew before each of them. Letting the later ones go by the turn's first look
was timed beside the present way (two hours of day 330 of the great world, five rounds): 35.6 s in all and 35.4, so nothing. It also changed the world, since what somebody has just done alters what the next act finds.

## Going on with a plan is not the plan's next step

The third way was asked of the same world before anything was built. At each decision where somebody kept the plan in hand (35,823 of 63,827 in the day, besides 13,514 that took a new one), the turn they really took was set beside the turn the plan alone would give:
its next step, the offers they would make anyway, and the answers to their mail.

| levels | kept the plan | the same action | the same whole turn |
|---|---:|---:|---:|
| 1 to 10 | 24,731 | 12,513 (51%) | 8,131 (33%) |
| 11 and up | 11,092 | 5,603 (51%) | 3,926 (35%) |

What comes between is daily life, and it does not look like the plan failing: the plan says the road, and they first cook (3,457), sleep or lie down (2,758), wait where they are (1,326) or fish (585).
What the same action lacks is mostly a meal taken in passing and an offer made with it.

So a plan taken up again without a look at the day around it would starve people and leave the benches cold, and the 77 percent of [the planned day](planned-day.md) that go on with a plan do not mean that 77 percent of thinking is spare. Two things follow.
- An agenda has to hold the day's own needs, with their hours, and not only the plan: meals, bed, bench, bath and drink. These are the more regular part of a day, so this may help it.
- The end of a step has to ask daily life every time. It is 15 percent of all time today, cooking the largest part, and has to become cheap before anything is skipped.

## Working out, or fetching

A person's records lie scattered, and 5,900 people follow one another through the processor's cache, so a slow decision might be mostly waiting for memory. It was measured by doing each half twice in a row, the second time with everything at hand: the first twelve hours of day 330.

| | the first time | again at once |
|---|---:|---:|
| what a person sees | 4.4 s | 2.5 s |
| what they decide | 5.9 s | 4.6 to 5.1 s |

So about three tenths is fetching, most of it in gathering what is seen, and seven tenths is working out. A tighter layout of people alone would win three tenths of this at the very best; the larger part has to be not worked out.

## Order of work

1. More of the first two ways, the dearest question first, each proved by the hash.
2. Daily life asked cheaply: a need that cannot be felt yet (a meal still holding, a full larder, the wrong hour) is told apart before any recipe or road is looked at.
3. Then an agenda with daily life in it, for townsfolk first, against the reference.
4. People who are asleep or waiting packed away, once 2 and 3 say how seldom they are touched.
