# A quiet day as one decision

**Status:** design, 2026-12-25. Nothing of it is built; its first question is answered below. It would be a profile of its own beside `production`, `reference`, `selective` and
`accelerated`, qualified alone, and no profile that exists changes.

## Why

A world of 10,000 on day 330 takes 54 s of one core for a day, where a phone needs 4.5, and its people hold 430 MB of memory where 300 is allowed for everything
([PERF](../PERF.md#what-day-330-costs-and-what-a-phone-needs-2026-12-25)). Three in four of the living are of level 10 or below. They decide about nine times a day each, 45,096 times in all, for 32 s.
Nothing in a decision stands out: seeing takes 16 percent of the day, weighing plans 15, choosing the act 14, keeping up 10, applying it 10. Two mends took five percent
together. So cheaper decisions do not get there, and fewer might. Only one in five of those decisions comes from a message; the rest are the ordinary turns of a day, a road, a hunt, a meal, a bench.

## What was learned from two earlier tries

- **The accelerated profile** settles three days in four for people behind the front: they wait, and are paid their calling's average. It takes 0.46 of the reference. It loses friendships (−13 percent) and promises (−16), because nobody is anywhere and nobody does anything on a settled day, so nobody meets.
- **Thinking once on a lived day** decided one act and settled the rest of the day. It took a tenth of the time and was a different world: deaths −60 percent, levels −41, raiders −17.

Both replace what a person does by an average. That is the fault to avoid. **A planned day replaces only the thinking.** Every road is walked, every fight fought, every meal eaten, bought and paid for by the
code that does it now, and what comes of it is that person's own.

## The change

**In the morning**, at the daily review that sets goals now, a quiet person thinks once and writes an agenda: up to eight steps with an hour for each, such as eat, work the bench till ten, sell, road to the field, hunt till tired, road home, supper, tavern, bed.
The steps are the bound steps plans are made of already, from the same scores, for the day and not for the hour: the best plan first, then the next best that still fits the hours and the strength left.
**Through the day** the engine carries the agenda out. When a step ends the next begins. A step has a condition under which it still makes sense, the same that a plan's assumptions check now, and nothing else is weighed.
**Who is quiet** is asked each morning: level and career leave them behind the front, no raid, no goal against a lord, no illness of the nerves, no courtship, no crime in hand. The player, whoever the player knows, and everybody on the player's floor are never quiet.

### What wakes somebody

A waking is one full decision as today. It may end in the old agenda taken up again, or in a new one for the rest of the day.

| What happens | What is done |
|---|---|
| A step fails, or its condition no longer holds (the field is empty, the shop is shut, the col is short) | wake |
| Health under half, a wound, an infection, a death seen or heard of among people they know | wake |
| A blow, a theft, a challenge, an accusation | wake |
| A promise falls due that is not on the agenda | wake |
| The player arrives on their floor | wake, and the day is lived in full from there |
| A message that only tells something | read at the next step's end, by the rules of belief that hold now, with no waking |
| An invitation or an offer | weighed at once, by itself (below) |
| Nothing | the agenda goes on |

### How others reach a planned day

This is where the accelerated profile failed, so each is settled here and each has its own measure.

- **Chance meetings.** People on an agenda really are in the tavern, on the road and in the field at their hours. Whoever stands beside them sees them and may speak to them, as now. What a decision does today and an agenda would miss is that *they* speak first. So the end of every step in company runs the storylet offers alone, with the scores used now, and takes the best if it fits before the next hour. That is about 3.5 of 54 s today and is the first thing to make cheaper.
- **Invitations and offers.** `answer_counted_view` already answers mail without a review. It scores a yes against the plan in hand. Here it scores it against the hours the agenda gives that time to. A yes writes the promise into the agenda and moves or drops what stood there. This is what the accelerated profile lacks: there a yes is weighed against nothing.
- **Asking others.** An agenda may hold a step in company, such as a hunt with somebody. Whom to ask is chosen when the step begins, from who is there, and the answer is waited for an hour at most. If nobody comes the step's own condition says whether to go alone or to wake.
- **Gossip.** Telling and hearing happen at the end of steps in company, by the rules of now. Nothing is told by average.
- **Crime.** Those who plan a theft are not quiet, and those stolen from are woken.

## What is exact and what is not

Exact, because the same code does it: fights, roads, prices, goods, col, wounds, deaths, what is believed and from whom, what is promised and whether it is kept, and who was where.
An approximation: **what people choose between one morning and the next**. They are slower to change their minds, they do not notice that a better field has turned up at noon, and they speak first less often if the storylet offers miss something a review would have found.
Not reproducible against another profile: every hash. Within the profile a world is the same each time, and an agenda is saved with the person.

## Memory

A person on an agenda is touched at most some eight times a day, at known hours. Between two of them their beliefs, ties and maps may lie packed as the dead's do. Packing the living was tried with people who could be asked something at any minute and cost half as much time again; here an answer needs only the ties to one person and the agenda.
This is a second step. It is worth nothing until the first has shown that wakings are few.

## How it would earn trust

1. **By the trust corpus as it stands**, against `reference`, on worlds the profile was not tuned on. The questions the accelerated profile passes (floors, deaths, levels, money) come first and are the condition for going on.
2. **Friendships and promises by a corpus that may say so.** The page of the last try fixed beforehand that a pass there would not count. A new one has to be written first, with changes that move friendship and promises both ways at several sizes, and with the count of friendships among quiet people alone, since the front's would hide a loss.
3. **By the person.** Ten quiet people of the same world followed for thirty days in both profiles: how many they met, spoke to, ate with, were asked by and asked. An average that agrees while these differ is a fail.

It fails if friendships formed or promises kept among quiet people differ by more than a tenth from three near-equal arms of the reference, if deaths differ by more than a tenth, or if it takes more than a third of the reference's time.

## The smallest first step

**Ask whether a morning can foresee a day**, before any agenda is built. A reader takes the world of seed 793 on day 330, asks every quiet person at the morning review for the plans they would weigh and in what order, lets the day run as it does now, and counts for each later decision whether its plan was among the morning's best four, how many wakings the table above would have caused, and what was chosen when neither holds. It changes nothing, needs one simulated day, and takes a few minutes.

- If at least seven in ten decisions were foreseen or follow a waking in the table, and wakings are at most two a day each, the agenda is worth building: 45,096 decisions become 15,000 or fewer.
- If fewer than half were, people's days are made of what happens to them, this design is wrong, and the way to a phone is the second change in PERF: decisions that read only what changed.

**Answered: a morning can foresee most of a day** (`foresee`, seed 793, day 330, main at `2b064a830` with the raid-call trial on top, 5,428 people followed from their first decision after six in the morning):

| decisions after the first of the morning | levels 1 to 10 | level 11 and up |
|---|---:|---:|
| go on with the plan in hand | 25,987 (77%) | 12,711 (81%) |
| turn to one of the morning's best four | 3,233 (10%) | 866 (6%) |
| hold no plan | 2,305 (7%) | 1,154 (7%) |
| turn to a plan the morning ranked lower or did not allow | 2,282 (7%) | 896 (6%) |

Among the quiet 86 in 100 were foreseen, where 70 was asked. Their surprises, planless hours and failed acts come to 6,100, or 1.3 a day for each of the 4,752, where two was allowed, and more than half of all people had no surprise all day. The commonest is fishing at the best water, 658, whose hours the morning does not know, so an agenda has to hold what opens later in the day.
Two things the count does not say. A plan that goes on still chooses within itself, such as whom to ask and when to turn for home, and an agenda has to choose that at the step. And some 6,500 of the decisions have an offer lying unanswered, so answering alone, well and cheaply, is worth as much care as the agenda.

And going on is seldom silent. Of the 25,987 only 7,105 did nothing but take the next step. The others also did something in passing: 4,532 only asked somebody something, 1,998 only answered, 1,941 only bought, 816 only put their belt in order, 532 only ate, and most of the rest a mixture of these. So the ends of steps carry what makes the day a person's own, and an agenda that ran its steps in silence would be a settled day again. Buying, eating and the belt can be put on the agenda. Asking and answering cannot, and they are what the ends of steps have to stay awake for.

**Few decisions fall in the middle of anything** (the same world and day, levels 1 to 10, 45,244 decisions). Each was set beside the same person's decision before it:

| it comes in the middle of | decisions | of them with nothing done in passing |
|---|---:|---:|
| waiting, and waits on for the same plan or another | 6,977 | 2,075 |
| a road of the same plan | 3,252 | 1,664 |
| a road, and has no plan before or after | 2,316 | 2,328 of these two |
| a road, and turns it to another plan | 785 | |
| the same hunt | 1,739 | 24 |
| the same work at the bench | 1,033 | 60 |

So their days are already made of some nine stretches of one to eight hours, and the common decision stands where one ends and another begins. Letting a road or a stint run on without asking would change nothing about the person and save at most a seventh of the decisions, so there is no cheap exact form of this design, and what an agenda can win is the cost of a step's end and not their number. Waiting is the largest single piece. People seldom change their minds on the road: of the 785, 360 had a plan the day no longer allowed, mostly practice at a bench.

**And going on is not the plan's own next step**: only half the time is what they do next what the plan alone would have them do, because meals, sleep and the bench come between. [Thought that costs what it is worth](adaptive-thought.md) has the count, and this design is now one part of that one. An agenda has to hold daily life with its hours, or its people starve.

**Nor can a day run on habit.** If somebody who stands where they stood before does again what they did then, a memory of their own last days could answer for them. It was asked of 1,000 people (seed 781, day 160 to 169, 9,500 decisions a day): each decision was set beside the same person's last one in the same standing.

| the same standing means | on the ninth day, decisions whose standing was known | of those, the same kind of act | the same act |
|---|---:|---:|---:|
| the place and the step of the plan | 91% | 45% | 31% |
| and the hour | 52% | 55% | 44% |
| and health, tiredness, strain, company, mail | 25% | 67% | 57% |

(Levels 1 to 10; from level 11 up fewer are known and fewer the same.) The closer the standing is drawn, the more alike the act and the rarer the standing, and at no width do half of all decisions repeat. So people's days are regular in what they hold and not in when, and a day has to be planned from the needs and not remembered.

**Whose decisions they are** (the great world, seed 793, day 360: 6,187 living, 61,718 decisions): 42,000 are made by the 4,700 of levels 1 to 10. Anglers of those levels are 2,287 people and a quarter of all decisions, at 6.6 a day each; hunters of level 11 and up an eighth, at 11; frontliners a seventeenth, at 19. Of all acts chosen, 31 in 100 are a road, 28 a wait, 12 something made and 8 a hunt.

**The step after it** is an agenda of one calling, townsfolk who keep a counter or a bench, whose days are the most regular, in 1,000-person worlds against the reference. Hunters come last, because their deaths are what the last try lost.

## What it could be worth

At two wakings and a morning a day, about 15,000 decisions of the full kind and 45,000 ends of steps at a fifth of the cost. That is some 17 s in place of 32, and 54 s become 39: **a real step and still not a phone's 4.5**. The rest would have to come from the
front, 1,500 people who take 20 s, from fights at 8 s, and from memory asleep. This is said here so that nobody takes the design for the whole answer.
