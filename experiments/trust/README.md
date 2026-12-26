# Does an accelerated run predict what a change does?

The roadmap's [trust rule](../../docs/roadmap.md#trusting-a-cheaper-profile), made exact. This page was written before
the first run it judges. The rule may be tightened later, not loosened.

Every verdict here is of the engine that made it. D256 (2026-12-23) has since made exploring safer in both profiles alike; the verdicts of that day stand until a corpus is run on the engine with it. Trust in levels is in which way a change moves their sum over everyone: who climbs, and how many come up behind the front, is
not for this profile, which credits a settled day's experience by rule ([found on 2026-12-23](../front/README.md)).

**Worlds.** 500 people, 10 floors, 15 days. Seeds 1 to 4 are for building and tuning the accelerated profile and are never
judged. Seeds 201 to 208 confirm. Every arm runs every confirmation seed under the reference profile and under the accelerated
one, so each effect is a paired difference from the unchanged arm of its own profile.

**Interventions.** `interventions.tsv` holds them, each a patch of tuning: helpful, harmful and one that should do nothing.

**Measures.** One a domain, read from `batch --screen`:

| Domain | Measure |
|---|---|
| Progression | Levels held by the living, summed |
| Mortality | `deaths` |
| Economy | `ledger.col.held`, all the money people hold |
| Commitments | `commitments.*.kept`, summed |
| Careers | `career_changes_per_player_permille` |

**Clear.** A reference effect is clear when its paired differences over the eight seeds have a two-sided 95 percent interval
that excludes zero: |mean| at least 2.365 standard errors. Effects that are not clear judge nothing.

**Verdict, a domain at a time.** The accelerated profile is trusted in a domain when at least five interventions have a clear
effect on it, the accelerated effect has the same sign in at least 80 percent of them, and none is a *false promotion*: a clear
change for the worse on the reference (fewer levels, more deaths, less money, fewer promises kept) that comes out clearly
for the better. Fewer than five clear effects is *not tested*, which is not trust. The size of the error and rank agreement are
reported and decide nothing.

`scripts/trust.sh` runs the arms one at a time, keeps every finished one, and prints the table.

**Results.** `results-20261222.tsv`: `scripts/trust.sh OUT experiments/accelerated-profile.kdl` on E2, read in
[PERF](../../docs/PERF.md#the-accelerated-profile-2026-12-22).
`results-20261222-town.tsv`: the same for [town days](../../docs/PERF.md#town-days-2026-12-22), on the same reference arms.

## Grown worlds

Fifteen days from the first morning say little about a society that has grown, and summed levels are not how far the front
gets. This second corpus judges the same profile on worlds 20 days old, with kinds of change the first one never used, by
floors cleared, raids, deaths and what people are to one another. It was written before the first run it judges.

**Worlds.** 500 people, 20 floors, grown to day 20 under the reference profile, then continued for 8 days by every arm. Every arm
of a seed starts from the same world. Seeds 11 to 18 are for choosing changes and tuning the profile and are never judged; 301 to
308 confirm.

**Changes.** `interventions-late.tsv`: how much notice a raid gives, what a party's hunt is worth, how boldly and how tired people
fight, when they drink a potion, how many strangers they notice, what makes a friend, how fast ties fade, and what they offer. They
are the 13 that moved something on seeds 11 to 14 out of 32 tried. Four did nothing there or cannot be asked: `boss-reset-minutes`
and `withhold-muster-briefing` change nothing while no raid fails, and a lower belief or relationship limit is not a world's to take
up when people already hold more.

**Control.** The mean of three arms: `unchanged`, and two whose change is too small to matter (`control-gate`,
`control-repair`) but sets the run on another course. On seeds 11 to 14 nearly every change seemed to slow the front, because
the one unchanged run was a lucky one. The first corpus measured from a single run and has that weakness.

**Measures.**

| Domain | Measure, over the 8 days |
|---|---|
| Front | `clears`: for each floor cleared, the days left when it fell, summed |
| Raids | `raiders`: people who stood at the musters of floor-boss raids |
| Mortality | `deaths` |
| Commitments | `kept`: promises kept |
| Society | `friends`: friendships at the end |
| Progression | `levels`: levels gained |

**Verdict.** The rule above, unchanged: five clear effects, four fifths in the same direction, no false promotion. Fewer friendships
and fewer raiders count as worse. `scripts/trust-late.sh` runs it.

**Results.** `results-20261222-late.tsv`: seeds 301 to 308, judged once, read in
[PERF](../../docs/PERF.md#promises-kept-by-rule-2026-12-22). They are spent: a changed profile needs eight new ones.

### Raids and deaths

The corpus above had two clear effects on raiders and four on deaths, which is too few to say anything. This one asks about those two and
was written before the first run it judges, with the profile as it was judged there.

**Worlds.** As above, seeds 401 to 412: twelve in place of eight, since both measures are noisy. The interval is still the 95
percent one, which for twelve pairs is 2.201 standard errors.

**Changes.** `interventions-raids.tsv`: the five of the corpus above that moved either measure, `notice-short`, which came near it, and four new ones that moved
one on seeds 11 to 14 or came near it: raiders who do not wait to be ready (`half-ready`), more fear of a dungeon alone or in twos (`loners`), sleep that restores little
(`sleepless`) and larger packs that are much more dangerous (`crowds-hard`). Eight others tried there and before did next to nothing to either.

**Measures.** Those above and `money`, `ledger.col.held` at the end. The verdicts asked for are raiders and deaths. The other
domains are printed too, and count as a second look at what was judged on seeds 301 to 308: one that fails here is no longer trusted, whatever it was there.

`scripts/trust-late.sh OUT 401..412 --changes experiments/trust/interventions-raids.tsv` runs it.

**Results.** `results-20261222-raids.tsv`: judged once, read in [PERF](../../docs/PERF.md#promises-kept-by-rule-2026-12-22). Deaths are trusted, though the profile
missed the effect of `few-strangers` on them (−6.1 ± 5.6 on the reference, 0.1 ± 3.9 here); money is trusted at the rule's edge, with exactly five clear effects; raiders still have too few clear effects (three), and nothing trusted before failed. Promises passed here and failed on seeds 301 to 308, and stay
untrusted: this page did not say beforehand that a pass undoes a failure. Seeds 401 to 412 are spent.

### After the pause between gates

`27640131a` changes what people do: nobody goes straight from one gate through another. Every verdict above was judged on the engine before it. This
corpus asks again on the engine with it, with the accelerated profile as it was, and was written before the first run it judges.

**Worlds.** As above, seeds 501 to 512: twelve, each grown afresh by the new engine.

**Changes.** `interventions-gates.tsv`: twelve of the changes above, chosen for having had a clear effect on front, deaths, friendships, levels or money, and four new
ones for raiders, chosen among thirteen tried on seeds 11 to 14 of the old engine: people act only on what they are nearly sure of (`doubting`, and `unsure` for
a milder form), a gate costs 300 col (`gate-dear`), and people have more health a level (`hp-more`). `doubting` and `unsure` are two strengths of one thing
and count as two effects, which makes raiders easier to test and no easier to pass.

**Measures and verdict.** Those of the raids corpus, the same control, interval and rule. For front, deaths, friendships, levels and money the verdict
here replaces the earlier one, whichever way it falls. Raiders have never been tested enough to judge, and a pass here is their first verdict. Promises failed on
seeds 301 to 308, so a pass here alone does not make them trusted. A domain with fewer than five clear effects is not tested on this engine, and is then not
trusted on it.

`scripts/trust-late.sh OUT 501..512 --changes experiments/trust/interventions-gates.tsv` runs it.

**Results.** `results-20261223-gates.tsv`: judged once. Front, deaths, levels and money are trusted. Friendships are not: two of seven clear effects have the other sign, where the rule
allows one. Raiders have three clear effects and stay untested. Promises passed, which was said above not to be enough. Seeds 501 to 512 are spent.

### Whether people change what they do

The first corpus had two clear effects on careers. This one asks about careers alone and was written before the first run it judges.

**Worlds.** Those of the first corpus, 500 people, 10 floors and 15 days from the first morning, with seeds 601 to 608, on the engine with the pause between gates.

**Changes.** `interventions-careers.tsv`: six that moved careers on seeds 1 to 4 (no margin before a change, a wide one, ten daily reviews in place of three, fighting learned
2.5 times as fast, characters that never drift, and traits and skills that all weigh the same) and five that did little there: one review, fighting learned slowly,
a slot that costs three times as much, characters that drift further, and the same flattening for what pulls the other way. Two controls as in the grown worlds.

**Measure and verdict.** `careers`, by the first corpus' rule: five clear effects, four fifths in the same direction. Neither way is worse, so no promotion can be false. The other
four measures are printed and judge nothing here.

`scripts/trust.sh OUT experiments/accelerated-profile.kdl --seeds 601..608 --changes experiments/trust/interventions-careers.tsv` runs it.

**Results.** `results-20261223-careers.tsv`: judged once, on engine `0f2690761`, whose results are those of `27640131a`. Careers are trusted: eight clear effects, seven in the
same direction. The one missed, `drift-wide`, is a small one. Seeds 601 to 608 are spent.

## Climbers: the selective profile

Written 2026-12-24, before the first run it judges. `--profile selective` settles as the accelerated profile does, but nobody whose career is going out to fight, nobody within six levels of the next boss's ask,
and nobody in company with either. It is meant for the one question the accelerated profile cannot answer: [who comes up behind the front](../front/README.md).

**Development,** not evidence: seeds 711 to 716, whose reference runs of question 6 existed. A first form, which lived in full only those near the ask, came within 7 percent of the reference in deaths and levels of everyone up to five levels
short, and cleared 43 floors against 44; but it gave people six to nine short two thirds more levels than they earn, by rule. So the careers that fight were added at every level.

**Worlds.** 1,000 people, 100 floors, seeds 751 to 756, never run before, grown to day 20 at the reference, then 20 days by every arm in both profiles.

**Measures,** over those within five levels of the ask at the start of each day (the bands `ready`, `short-1-2` and `short-3-5` of `diagnose-from`), whatever their career, summed over the window: *deaths*, *levels* gained, and over everyone *became* (came to the
ask of the day) and *floors* cleared. Also reported: levels and deaths of those six to nine short.

**Does it tell the plain story?** The unchanged world is run in both profiles. A measure agrees when the mean paired difference is under 15 percent of the reference's mean, or its 95 percent interval holds zero and the mean is under 25 percent.

**Does it tell what a change does?** `interventions-climbers.tsv`: six changes to how people gain and risk, of kinds no earlier corpus used, and one control. The baseline is the mean of `unchanged` and the control. Effects are clear, agree, and are false promotions as
above (for *deaths* more is worse, for the others less). Five clear effects are needed, but with six changes a measure with three or four that all agree is called *leaning* and may screen, never decide.

**Trusted** for a measure that agrees in the plain story and passes on changes. Trust is for worlds of about a thousand people; a larger one leans on it.

## Certificates

A verdict says that a profile passed. It does not say for which engine, worlds or kind of change, and nobody is stopped from leaning on it after those have moved. Since 2026-12-25 a corpus is therefore
frozen before its first world, and what it earns is a certificate that names all of it. The machinery is [simlib](https://github.com/joshuarli/simlib)'s; the rule above is unchanged and still decides trust alone.

A **study** (`gates/study.json`) names the cheaper profile, the kind of change asked about (`class`), the people, floors, days grown and days run, the seeds by use, the file of changes and the measures.
`scripts/trust-late.sh OUT --study STUDY.json` and `scripts/trust.sh OUT PROFILE.kdl --study STUDY.json` freeze it with the engine, program, pack and profiles in OUT, run it, and refuse to go on in an OUT that
another program or pack began. OUT keeps its own copy of the program, and the study, pack and profiles are checked again before each change and before the verdict. Before, a corpus stopped halfway and taken up after a rebuild mixed two engines
in one table without a word.

A measure earns a certificate when it is trusted by the rule and, further:

- every declared world is there, and no other. The table by itself passes over a world that is missing;
- the clear effects on the reference hold a change for the better *and* one for the worse. "No clearly harmful change is promoted" says nothing where none was tried;
- the study did not withhold it beforehand, as `gates` does for promises kept, which failed another corpus.

`worldlab trust ask OUT MEASURE ...` says whether a question may go to the cheaper profile under the program and pack of today. Any other engine, pack, profile (either side's), population, floors, age, days or kind of change is
answered with "ask the reference" and the first thing that differs. A certificate is not a file: it is worked out again from the recorded worlds each time.

**What that says of the corpora above.** `gates/` and `careers/` hold the whole table of worlds of the two that carry today's trust; their tables come out as recorded. (Their studies were written into this form afterwards, and the program
that ran them was not recorded.)

| Measure | By the rule | Certificate |
|---|---|---|
| Levels (`gates`) | trusted | yes |
| Career changes (`careers`) | trusted | yes |
| Floors cleared (`gates`) | trusted | no: all eight clear effects are for the worse, so nobody knows whether the profile sees a change that helps |
| Money (`gates`) | trusted | no: all seven are for the worse |
| Deaths (`gates`, and seeds 401 to 412) | trusted | no: all five, and all six, are for the better, so nobody knows whether it sees a change that kills |
| Promises kept | passes here | no: withheld |

The two certificates are for engines `27640131a` and `0f2690761`. The engine and the pack have changed since, so **no question about today's world is certified, and all go to the reference** until a corpus is run on it. That corpus needs
changes that move each measure both ways.

## What the cheaper profile drops

Trust asks whether clear effects of the reference point the same way under the cheaper profile. A screen asks something else: whether a change it finds nothing in may be *dropped*. An effect can point the right way, be too weak to be clear, and be dropped although it
helps. The rule never counted that. `worldlab trust audit OUT MEASURE` does: it calls the changes that come out clearly for the better *promising* (they go on to fresh reference seeds), draws at least a fifth of the others, all of them under ten, and looks them up
under the reference. The draw follows from the study and what it ran with, so nobody picks it. While drawn worlds are missing it names them and exits 3.

Every change of both corpora has its reference worlds, so all drops can be looked at (2026-12-26, `--share 100`, 95 percent intervals):

| Measure | By the rule | Changes that help, by the reference | Of them dropped | Of all drops mistaken |
|---|---|---|---|---|
| Levels (`gates`) | trusted | 1 | 0 | 0 of 15 (0 to 20 percent) |
| Deaths (`gates`) | trusted | 5 | **2:** `crowds-hard`, `notice-days` | 2 of 13 (4 to 42) |
| Floors cleared, money (`gates`) | trusted | 0 | none to drop | 0 of 16 (0 to 19) |
| Levels (`careers`) | not tested, 4 clear | 3 | **2:** `careers-settled`, `skill-much` | 2 of 10 (6 to 51) |

**So trust in a direction is no leave to drop.** Every mistaken drop pointed the right way. In *deaths* the profile would have thrown away two of the five changes that save lives. With many changes looked at some clear effects are chance, so the shares are rough.

**What screening with it would have been worth.** Counting the changes judged rightly for each hour of simulation, against running everything on the reference (the 2 or 3 control arms and the confirmation of the promising included; a drop that the audit does not catch
counts as wrong; clock time on a shared machine, so read it to a tenth or two):

| Measure | Fast profile's worlds | Screen and confirm | With the audit of a fifth |
|---|---|---|---|
| Levels (`gates`) | 1.4 times cheaper | 1.1 times as many | 0.9 |
| Deaths (`gates`) | 1.4 | 0.8 | 0.7 |
| Levels (`careers`) | 2.3 | 1.1 | 1.0 |
| Deaths (`careers`) | 2.3 | 2.3, nothing promising | 1.2 |

**No gain worth the name,** and the bookkeeping is not why: the profile is too little cheaper. Control, confirmation and audit alone cost about a third of the whole reference plan of 16 changes, so to judge twice as many in the same time its worlds must be at least six times
cheaper. Until then a plain reference trial on few seeds is as good and simpler.

## Twins: may the accelerated profile speak for a grown world of 10,000?

*Written 2026-12-26, before any of its worlds.*

**Why again.** Everything above was judged on worlds of 1,000 people and 90 days, on engines of days ago. The questions asked now are about 10,000 people over a hundred days and more, and a run at that size is what [has to become six times cheaper](../../docs/PERF.md#the-baseline-for-a-sixfold-cheaper-research-run-2026-12-26).
On the fixed baseline world four days (360 to 364) take 80 s of the accelerated profile and 114 of the selective one, 20 and 29 s a day, where one day of production takes 41 on the same build. Half the time is worth having only if the answer is the same.

**The cheap way to ask.** A production world that has been run for a question is there already. A *twin* starts from one of its saved days, on the very same engine, and lives the same days in the accelerated profile. So one twin costs a quarter of what a new pair would, and is set beside a world and not beside an average.

**The first two twins** are of the worlds of [Question 37](../opening/README.md) with `setout`: seed 797 from its saved day 100, and seed 793 from its last saved tenth day before floor 10 falls or the nearest after it. Each lives until floor 24 has fallen, or 20 days past the day it fell in its original. Afterwards, if these agree, the unchanged worlds of both seeds, so that the *difference* between changed and unchanged can be set beside the difference in production.

**It may be used for deaths and pace between floors 10 and 24 if, in each twin,**
- the dead from the twin's first day to the fall of floor 24 are within 15 percent of its original's (two production worlds of different seeds differ by 2, and chance alone gives about 8);
- floor 24 falls within 10 days of its day in the original;
- the ready at that moment are within 15 percent.

And if both twins miss in the same direction by more than 10 percent on any of the three, that is a leaning and not chance, and the measure is out.

**What a pass allows:** dropping or going on with an idea at this size by an accelerated pair, with a production pair before anything lands, as always. A measure that fails is asked of production alone. Nothing is said about friendships, promises, raids or the opening, and an engine that changes what people do off the front asks for new twins.

### The accelerated twin of seed 797: it fails

*2026-12-26, engine 555130ac7, from the saved day 100. The dead are counted from the living at the start and at the end of the day floor 24 fell, the ready at the minute after it.*

| | Accelerated twin | Original | Allowed | |
|---|---:|---:|---:|---|
| Floor 24 falls | day 167.8 | 165.6 | 10 days | kept |
| Dead from day 100 to that fall | about 227 | about 302 | 15% | **missed**, a quarter fewer |
| Ready just after it | 257 | 366 | 15% | **missed**, 30% fewer |

Up to day 117 it kept close (51 dead to 59), and the date of a floor would not have shown anything. **So this profile does not speak for the deaths or the ready of a grown front**, and one miss is enough to say so: the accelerated twin of seed 793 is not run. What it settles is three days in four of everybody behind the front, and that takes in the strong who sleep a floor or two below it: they neither gain what they would have gained nor die where they would have died.

**What is asked next, written before it is run:** the *selective* profile, which settles nobody who climbs or is within six levels of the next lord, by the same rule and from the same days, seed 797 from day 100 and seed 793 from day 90. It costs 0.7 of production and not 0.5. If it fails too, no profile there is may be used at this size.

### The selective twin of seed 797: it fails too

*2026-12-26, engine 555130ac7, from the saved day 100, stopped at the end of day 176, because the limit for floor 24 had passed on day 175.6 with two floors still to take.*

| | Selective twin | Original | Allowed | |
|---|---:|---:|---:|---|
| Floors taken by day 175 | 22 | 24, on day 165.6 | floor 24 within 10 days | **missed** |
| Living at the end of day 165 | 7,440 | 7,381 on day 166 | | |
| Dead from day 100 to day 175 | 305 | 302 to day 165.6 | not reached | |
| Ready for the next lord on day 140 | 778, for level 25 | 495, for level 26 | not reached | |

It is not that fewer people are strong: half as many again stood ready on day 140. They take the floors more slowly all the same, five between days 133 and 171 where the original took six between days 135 and 166. Whether that is the scouts' news, the gathering or the goods that townsfolk no longer bring was not looked at.
One miss is enough by the rule, so **neither profile there is may stand for a world of this size by itself.** The twin of seed 793 runs to its end on the other machine all the same, because two that miss the same way are a leaning, and a leaning can be asked about.

**What this rule did not ask.** Both profiles were set beside the original's own figures, which is what a question with fixed limits needs. Most questions set a changed world beside an unchanged one, and what both arms lean by in the same way falls out of the difference. That is another claim, and it needs its own rule and its own pairs, whose verdict in production is known, before any profile is used for it.

### The selective twin of seed 793: it fails the same way

*2026-12-26, engine 555130ac7, from the saved day 90, on a second machine; cut off on day 135 and gone on from its saved day 130.*

| | Selective twin | Original | Allowed | |
|---|---:|---:|---:|---|
| Floor 24 falls | day 178.7 | 168.8 | 10 days | just kept |
| Dead from day 90 to that fall | 430 | 396 | 15% | kept |
| Ready just after it | 587 | 416 | 15% | **missed**, 41% more |

It is even with its original to floor 15 (day 119.7 and 119.5) and falls behind after. So both twins lean one way: many more strong people, slower floors, about as many dead.

**Where the days go** (seed 797, floors 14 to 22, `raid_funnel`): from the fall of one floor to the first call for a raid on the next 3.1 days in the twin and 3.0 in the original; from that call to the fall 2.5 and 2.0, and then one floor where 67 calls went out in 13 days and no more than seven people came to any. Floors are found as fast. It is raids that gather later.

**Two causes and not one** (seed 797, day 160 of both, by `tmp_calls`, a throwaway reader; the twin stood before floor 22 and the original before 23):

| Ready for the next lord | Twin | Original |
|---|---:|---:|
| Frontliners | 182 | 146 |
| - who want him dead, stand near the front and have heard of a call in two days | 136 | 101 |
| Scouts | 306 | 234 |
| Brokers | **117** (247 ten days later) | 38 |

- *Who is ready.* Half of the excess are brokers, whom no raid gains by. Their days are settled and paid the calling's average, and the average climbs faster than they do.
- *Why raids gather later* is something else. It is not that calls go unheard: more of the willing had heard of one than in the original. What it is was not found.

So mending the profile would mean mending two things, one of them unknown, for three tenths of the time. It is left as it is.

### May a cheap pair speak for the difference between two arms?

*Written 2026-12-26, before the second arm of any cheap pair was run.*

**The pair.** Two accelerated twins of seed 797, one of its world with `setout` and one of its unchanged world (Question 36). Both start from the saved day 110, the earliest from day 100 on that is still stored for both, and live until floor 24 falls, or day 209.
The `setout` twin above began on day 100 and had lived ten accelerated days by then, so it is not used: that arm is lived again from day 110. Each arm runs on the engine its world was made with.
In production the two worlds gave the verdict of [Question 37](../opening/README.md#the-pair-of-seed-797): floor 24 sooner, the dead within the limit, the ready short of theirs.

**It agrees if** it gives that verdict by the same limits set to its own unchanged arm: floor 24 falls sooner with `setout`, the dead from day 110 to that fall are no more than 15 percent above the unchanged arm's, and the ready at the fall are fewer than 85 percent of the unchanged arm's.
The dead are counted from day 110 here and from the fall of floor 10 there, because the twins begin on day 110. In production, from day 110 to the fall of floor 24, both worlds' own dead are counted beside them, for the size of the difference; the verdict alone decides.

**What agreement earns** is a second pair, seed 793, and nothing else. Two that agree may be used to *drop* an idea at this size, never to land one. One that disagrees ends it. Such a pair would cost about half a production pair.

**The pair of seed 797: it disagrees, and that ends it** (*2026-12-26; both arms on the second machine, each on the engine its world was made with*).

| From day 110 to the fall of floor 24 | Quick, `setout` | Quick, unchanged | Asked | | In production |
|---|---:|---:|---:|---|---|
| Floor 24 falls on day | 188.3 | 197.7 | sooner | agrees | 165.6 against 189.2 |
| Dead | 253 | 286 | 329 at most | agrees | 261 against 332 |
| Ready the minute after | 471 | 466 | under 396 | **disagrees** | 366 against 490 |

The quick pair sees that the raids climb faster and cost no more lives, and it misses the one thing that decided the question: that fewer stand ready behind them. The reason is the one found above. Quick worlds pay some people too much on the days they do not live, so the ready never run short there. The lead is less than half as large, too, 9 days for 24.
An idea with this fault would have been waved through, so neither profile speaks for grown worlds of 10,000 people, not even about which of two is better. Seed 793 is not run.
