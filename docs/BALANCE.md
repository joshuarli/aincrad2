# Balance: current settings and why

This document records why the shipped settings are what they are, so a tuner knows what a
change trades away. Values live in code and content, not here: `CALIBRATION` in
`crates/base/src/calibration.rs`, `content/rules/world/{tuning,crafting,nerve}.kdl`,
`content/rules/battle/{bridge,rules}.kdl` and each floor's `world.kdl` and `boss.kdl`. How
to change and judge a setting is in [TUNING.md](TUNING.md). No setting has passed a
population qualification yet.

## Calibration in force

Every multiplier in `CALIBRATION` is neutral except these:

- **Encounter frequency is halved** (`supplies.encounter_frequency`): fewer fights per hour make
  each decision between fights count. Drop quantities are authored (one at a time) and
  unscaled. Drop
  chances, XP and col per fight, boss rewards and combat difficulty are unchanged.
- **Raid notice is doubled** (`pacing.raid_notice`), so companies have a day to gather;
  storylet announcements keep their authored start window.
- **Guild coordination weights are doubled** (`guilds.coordination_weights`): held aim
  priority and membership and standing benefit, cost and grievance weights.
- **Raid grace** is three hours (`raid-grace-minutes` 180) and **gossip** two facts (`gossip-facts` 2),
  both authored in `tuning.kdl`; no `Calibration::tuning` override is set.

## Character progression

Character level grows logarithmically in lifetime XP: each advance costs a fixed multiple of
the last (`xp-first-level`, `xp-growth`), with no floor cap and no level teleport.

Encounter XP is `encounter-xp` times the `xp-danger` share for the effective level
difference (nothing from weaker enemies) times the `party-xp` multiplier. The party table
is steep (a solo win pays double) so a challenging win is consequential and fewer victories
are needed per level; skill practice follows danger, not the party table.
Floor boss XP is in each `boss.kdl`; quests reward items and knowledge, not XP. A world
level adds four points of combat experience in the battle bridge (`bridge.kdl`).

Skill gains per practice (`*-skill-gain` in `tuning.kdl`) are scaled by remaining headroom;
larger encounter XP buys levels, not faster mastery. Craft practice is scaled by the work's
tier (`craft-practice-by-tier`), and work stops teaching above its tier's ceiling
(`craft-training-ceiling-by-tier`); proficiency above a ceiling is kept. Repair, tempering,
disassembly and ordinary making share the policy, so cheap repeated work reaches adequacy,
not mastery. Only rare-or-better output at quality V is a masterwork.

## Encounters and supply

A hunting ground starts with its `spawn-pool` of encounter groups; each `DayStart` event
(`crates/sim/src/world.rs`) it gains `respawn-per-hour` times the minutes elapsed, capped by
its pool. Replenishment is daily, not hourly; changing that cadence is a pacing contract
change. A hunt is a one-hour episode (`hunt` in `verbs.kdl`), so a person decides between
fights instead of grinding a long block. The pool is a real cap on a crowd: a population
that outgrows the authored groups waits for refills.

## Travel, exploration and dungeons

Boss rooms are near their towns, so what holds a floor back is gathering and coordinating a
company rather than walking.

- Labyrinths have two tiers on Floor 1 and three on Floors 2 to 10, each tier unavoidable on
  the boss approach.
- On Floors 2 to 10 the field boss bars the labyrinth entrance (its fall opens the way in).
  The ways on through a labyrinth are hidden on every floor and ask for a searching skill of 435 on floor 1, 530 on floor 6, 725 on floor 25 and 980 on
  floor 100 at the boss's door, 40 and 80 less on the storeys before it
  ([D258](DECISIONS.md#d258--an-opening-that-has-to-be-learned)). Each point a searcher stands over what a way asks is worth
  `searching-certainty` permille of chance an hour, and each companion exploring with them lends `searching-company-share` permille of their own skill.
- Each floor has its own compact graph (`edge` declarations in
  `content/floors/<n>/world.kdl`); on Floors 4 to 10 every edge is five minutes.
- Overland routes on Floors 1 to 5 carry `encounter-rate 1` (a fight can find a traveler on the road);
  routes on Floors 6 and up, stairs and labyrinth doors carry none. Eight paired seeds (500 people,
  five floors, 60 days) with the rate on Floors 2 to 5: 6 of 8 cleared Floor 5 against 4, deaths 61
  against 55 (inside noise), Floors 3 and 4 cleared 3 and 6 days sooner.
- Exploration takes `explore-minutes` in the field and `dungeon-explore-minutes` in a
  labyrinth; exposure, fatigue and practice follow the time actually spent.

## Bosses

Guild and company cooperation is meant to be the main source of strength against a floor
boss; a solo clear does not count toward that goal.

- All ten floor bosses ask for three raiders at one level above their floor. Phase HP,
  vitality and blood scales and recommended power are sized so a prepared company of three
  at the ask usually wins at a real cost and a lone fighter loses. Floors 4 to 10 carry
  shock and poise scales about twice Floor 3's, without which a boss could be interrupted
  again and again after one miss.
- The prepared reference parties are in
  [boss-party-budget.kdl](../tests/battle/scenarios/boss-party-budget.kdl) (`battlelab sweep
  boss-floor1-prepared`): ask level, local gear, two draughts each, a true, stale or absent
  briefing, a company of one to four. When the budget was set, three people with a true
  briefing won 79 to 100 of 100 seeds per floor (Floor 5 lowest), four at least 98, and solo
  attempts always lost; those counts have not been re-measured against current content.
- Field bosses on Floors 2 to 10 admit one person at their level ask and are stronger entry
  encounters that a prepared fighter can still clear alone.
- Asterius's axe is power 10: at its original power 15, three-person companies lost 14
  members in 20 fights against 2.
- On Floors 2 and 3 a true briefing beats a stale one by no meaningful margin.

## Nerve and the named cast

- Positive world and battle strain gains are halved after personal modifiers (`gain-share`
  in `nerve.kdl`); relief, daily fade, thresholds and medical rules are unchanged.
- Kirito and Asuna carry `combat-multiplier 5` and reciprocal +800 affinity
  (`content/cast/`), an intentional difficulty choice for the leads.

## Combat

Someone new to fighting enters a fight six points of combat experience short, and has made them up when their proficiency with the weapon in hand is 300 (`untried` in
`content/rules/battle/bridge.kdl`, [D258](DECISIONS.md#d258--an-opening-that-has-to-be-learned)). Level alone used to tell a beginner from a veteran.
A creature's combat experience follows the common scale (1 and four for each level past the first) up to level 7 and stays at 25 on floors 8 to 10; from floor 11 it is 11 to 20 by floor.

The blunt sever threshold sits well above the edged ones (`channel` rows in
`content/rules/battle/rules.kdl`) so blunt and edged injury profiles stay distinct.

## Where floors 2 to 5 spend their days

Control for progression work: commit `189e7588` (the D199 raid board plus the party-leader wake
fix), shipped pack, no overlay, 500 people, 5 floors, 60 days, seeds 3 to 18. Floor 5 was cleared in
2 of 16 (seeds 10 and 15). Days are counted from the day the floor below fell, within each seed;
medians over the seeds that reached both ends of the step, with the number of seeds in brackets and
seeds that reached the first end but not the second by day 60 in braces. "Route" is the first
daily checkpoint at which `stuck` reports a level-ready person on the floor who knows a usable route
to the floor boss. "Call" and "muster" are the first `raid-announced` and `raid-formed` for the floor
boss. The first attempt and the clear fall on the same day on 52 of the 63 floors (1 to 5) that
have both, so the two share a column; the clear came later on floor 4 in four seeds.

| floor | opens to field boss | field boss to route | route to call | call to muster | muster to attempt | floor total |
|---|---|---|---|---|---|---|
| 2 | 2.5 [16] | 4.0 [16] | 0 [16] | 3.0 [16] | **7.0 [16]** | 18.0 (mean 17.8) |
| 3 | 1.0 [16] | 2.0 [16] | 0 [16] | 3.0 [16] | **4.0 [16]** | 10.0 (mean 10.2) |
| 4 | 2.5 [16] | 2.0 [16] | 0 [16] | 4.0 [16] | **4.5 [14]** {2} | 15.0 [13] |
| 5 | 3.0 [13] | 2.0 [11] {2} | 0 [10] {1} | 6.0 [7] {3} | 1.0 [3] {4} | 13.5 [2] |

The largest share on floors 2 to 4 is the step from the first muster to the first attempt: 7.0 of
18 days on floor 2, 4.0 of 10 on floor 3 and 4.5 of 15 on floor 4. Knowing the way (field boss to
route) is second on floor 2 (4.0 days) and 2.0 on floors 3 to 5; calling follows the route the same day. Floor 5 is not slow in itself: it opens on day 46 on
average (floors 1 to 4 take about 7, 18, 10 and 15 days), so only 14 of its days are left, and four of
its seven musters had not reached the door by day 60.

What happens between the muster and the door: over the 16 seeds floor 2 mustered 279 companies and
the floor boss's door was opened 16 times; of 1,441 people mustered 799 abandoned the raid at the
muster town (floor 3: 98 musters, 16 attempts, 226 of 442; floor 4: 373, 19, 460 of 1,060; floor 5:
28, 3, 39 of 97). A raid in seed 15 mustered ten times between days 20 and 25 and each company came
apart within minutes of forming. The reason is in `leaves_group`: on six diagnostic seeds
(500 people, 5 floors, 30 days) 1,415 of 3,725 follower evaluations ended in leaving; 1,321 of those
were because the follower's own plan outweighed staying, and the exits for emergency, appointment,
hazard and unwillingness together were 94. The leader's first action after the
muster decides it: the leaders of formed raids chose `continue-formed-raid` travel in 735 of 2,752
decisions, cooked a meal (`Make`) in 291, rested to heal in 373 and kept a wake for the dead in 333
(the wake and 280 of the rests with no intention held). A follower whose plan is not the raid's
leaves over the leader's meal because only a hop toward the boss room, the fight, or rest for a
visibly hurt leader counts as raid progress.

Not measured: whether the same leaders would have been ready sooner had they eaten before calling;
the labyrinth's own exploring (the first push into its top level falls near the muster, 11 days after
floor 2 opened, and is not on the critical path as defined here).

## Open

- Stage C ([TUNING](TUNING.md)) was screened once on fresh seeds 441 to 448 (2026-10-31, `batch --screen
  --chronicle-window 2`, 1,000 people, ten floors, 120 days, shipped pack, no overlay): 0 of 8 cleared
  floor 10; five cleared floor 8 by days 88 to 119 and three stalled on floor 7, with 421 to 496 dead
  (median 466). The saved seed 441 stalled at floor 9 with 515 alive, 12 at level 10 on the floor, 5
  holding the clear-boss goal and 8 of those 12 hurt; of 201 calls, one mustered and none reached the
  room, and signup candidates refused mostly on an unknown meeting and then utility. Variants are not
  the shortfall (0 to 2 alpha encounters a seed, 0 to 2 losses, no chief). The raid-board read at the end
  of an episode there then put all eight seeds on floor 8 (deaths 458 to 513, median 489), but floor 9
  still stalled: seed 442 had 171 calls, 1 muster, 0 attempts, 12 on the floor, 7 at level 10 and only 2
  holding the clear-boss goal, with 70 of 158 formations missing their caller.
- [D219](DECISIONS.md#d219--a-raid-call-is-made-from-the-town-where-it-musters) then required the caller
  to stand in the muster town. Seeds 446 to 448 cleared floor 9 by days 97 to 105 against none before;
  the other five still reached floor 8, calls fell from 441 to 966 a seed to 227 to 292 and deaths held
  at 474 to 512. Stage C is now 1,500 people, ten floors and 120 days ([D220](DECISIONS.md#d220--stage-c-asks-1500-people-and-judges-floor-10-on-that-front)):
  seeds 446 to 448 put 20 to 26 people on floor 10, the smallest tested population that reaches it.
- The floor-10 wall on that stage is knowledge, not difficulty. The saved seed 446 cleared floor 9 on day
  107 and then made no floor-10 call: 23 people were on the floor, 20 at its level ask and 19 knew the way
  to the field boss, with 0 calls and 0 attempts, and `boss-desired` for White-Coil General was never
  evaluated. The cause is the `boss-fallen` belief cap of 16 against the 17 bosses ten floors put down:
  the newest fall always forces one out, so no one can hold every fall, the standing-boss planner settles on a
  fallen boss, and the world refuses those calls as `boss-fallen` (1,503 refusals on the seed).
  [D221](DECISIONS.md#d221--remember-every-boss-that-has-fallen) raises the cap to 256; seed 446 then
  cleared floor 10 on day 118, with 20 boss attempts and 19 clears against 18 and 17. On fresh seeds 454
  to 461 the paired screen cleared floor 10 in 1 of 8 against 0 of 8 (seed 456, day 103), called the field
  boss in 5 of 8 against 0, and mustered and attempted it in 4; the floor boss was called in 4 and
  attempted in 1. The 20-seed gate on fresh seeds 462 to 481 cleared floor 10 in 1 of 20 (Wilson 95 percent
  1 to 24 percent) and floor 9 in 15, deaths 626 to 728, against the 18 of 20 the stage asks. Stage B on
  fresh seeds 491 to 498 was unchanged
  (8 of 8, the same clear days and deaths).
- The wall on floor 10 is attendance at the muster, not knowledge. On fresh seeds 490 to 509, seed 490
  makes 24 calls and signs 22 of 26 signup evaluations yet musters none, and seed 504 fails `boss-muster`
  on `too-few-signed` in 30 of 36 with 42 calls and 64 signed. Twelve to eighteen people stand on floor 10
  at the end of a run, twelve at most at its level ask, and at the end none of those is free of an activity,
  obligation or raid. A public call board, where a call was heard at every safe place on the boss's floor,
  was screened and reverted ([D222](DECISIONS.md#d222--a-raid-call-stays-local-to-the-place-it-is-posted)):
  paired fresh seeds 490 to 509 cleared floor 10 in 0 of 20 against 1, floor 9 in 11 against 14, deaths 689
  against 678, so the eight-seed screen that showed one clear was noise. What remains is the front's size and
  how it gathers, not the boss and not the call.
- Stage B ([TUNING](TUNING.md)) passes at 90 days (below). Balance work continues on the faster loop
  ([D206](DECISIONS.md#d206--make-the-simulation-fast-and-freeze-the-clients)). With the raid board of
  [D199](DECISIONS.md#d199--post-a-raid-call-at-its-meeting-place) and the raid changes of
  [D200](DECISIONS.md#d200--a-raider-waits-out-the-leaders-cooking) and
  [D201](DECISIONS.md#d201--any-formed-raids-leader-holds-to-it), frozen at commit `18a918d5`, on
  fresh seeds 301 to 320 (60 days, shipped pack, no overlay): 200 people and three floors cleared
  all three floors in 20 of 20 (Wilson 95 percent interval 84 to 100 percent, latest clear day 50);
  500 people and five floors cleared floor 5 in 9 of 20 (26 to 66 percent) against the 18 asked.
  The unchanged-since-D199 tree cleared floor 5 in 2 of 16 screen seeds (4 to 36 percent), the
  candidate in 8 of 16 (28 to 72 percent) on the same seeds. The 1,000-person stage was not run, nor
  the 500-person stage C. The eleven short seeds ran out of days: floors 1 to 4 take about 7, 18, 10
  and 15 days (control medians) and floor 5 opens late. What remains in the muster-to-door step is
  the leader walking off or cooking, resting or keeping a vigil, which followers outweigh; closing
  the rest needs a decision on pacing (days per floor), which is not a mechanical or coordination
  change and is proposed, not made, below.
- [D202](DECISIONS.md#d202--ask-a-smaller-company-of-the-later-floor-bosses) eased the later floors
  as the owner asked (a company of two for the lords of floors 3 to 5). Frozen at `d624cb5d` and
  run once on fresh seeds 321 to 340: 200 people and three floors cleared in 20 of 20 (84 to 100
  percent, latest day 47); 500 people and five floors cleared floor 5 in 10 of 20 (30 to 70 percent)
  against the 18 asked, the other ten running out of days. Stage B still fails; the ease took
  it from 9 of 20 on seeds 301 to 320 to 10 of 20 on seeds 321 to 340, which two different seed sets
  cannot call a difference. The floors 11 to 100 generator is unchanged and still asks three.
- [D203](DECISIONS.md#d203--ask-a-company-of-two-of-the-floor-2-lord-as-well) extended the ease to
  floor 2 (only floor 1 still asks three). On the sixteen screen seeds floor 5 fell in 14 against 11;
  frozen at `df680d6b` and run once on fresh seeds 341 to 360, 200 people and three floors cleared in
  20 of 20 (84 to 100 percent, latest day 45) and 500 people and five floors cleared floor 5 in 11 of
  20 (34 to 74 percent) against the 18 asked. Three fresh sets (9, 10 and 11 of 20 as the ease grew) show
  at most a small gain, so the screen's 14 of 16 was selection on favourable seeds, not the effect.
  Stage B still fails; nine seeds ran out of days.
- Two further eases were screened on seeds 3 to 18 against the tree with D203 (14 of 16 cleared
  floor 5) and not adopted: 25 percent more hit points per level cleared floor 5 in 9 of 16 and 30
  percent more experience per encounter in 11 of 16. That both "easier" settings scored below the
  control is itself the reading: the sixteen-seed screen moves by several seeds between trajectories
  that differ in nothing the setting touches, as the control's own 14 of 16 on the screen and 11 of
  20 on fresh seeds also shows. A screen that small cannot rank levers whose effect is a seed or two.
- The stages above ran on the tree before the name pool, the location index and
  [D204](DECISIONS.md#d204--record-no-learning-event-for-a-deed-tally-a-person-watches); those change run hashes
  and what the chronicle holds but not, on the runs compared, the inputs or the metrics (see
  [BACKLOG](BACKLOG.md#scaling-follow-ups)). Re-run on 2026-10-26 on the tree at `04862780`, which adds
  [D208](DECISIONS.md#d208--witnesses-of-one-act-presume-it-of-each-other-as-one-audience) and
  [D209](DECISIONS.md#d209--a-person-sees-the-leisure-only-of-those-they-know), on fresh seeds 361 to 380
  (`batch --screen`, 60 days, shipped pack, no overlay): 200 people and three floors cleared all three in
  20 of 20; 500 people and five floors cleared floor 5 in 15 of 20 (Wilson 95 percent interval 53 to 89
  percent) against the 18 asked. Median clear days for floors 1 to 4 were 7, 19, 29 and 39, and floor 5
  fell on a median of day 56 (45 to 58); the five that stalled cleared floor 4 on days 37 to 44 and ran out
  of days, so the shortfall is still pacing, not a regression. The 11 of 20 before (seeds 341 to 360) is a
  different seed set on a different tree, so 15 of 20 is not evidence of a gain.
- Stage B is judged at 90 days ([D213](DECISIONS.md#d213--judge-stage-b-at-90-days)). Frozen at `31f3572b` and
  run once on fresh seeds 381 to 400 and again on 401 to 420 (`batch --screen --chronicle-window 2`, 500 people, five
  floors, shipped pack, no overlay): floor 5 fell in 20 of 20 and 20 of 20 (Wilson 95 percent interval 84 to 100
  percent on each set), the latest on day 75. The 60-day horizon on the same seeds would have passed 17 of 20 and 12
  of 20, so the clears sit at its edge, not in the middle.
- After the raid-board read at episode end, fresh seeds 449 to
  468 (500 people, five floors, 90 days, `batch --screen --chronicle-window 2`, release) cleared floor 5 in 20 of
  20 (Wilson 95 percent interval 84 to 100 percent), latest day 67, deaths 48 to 82. The loop screens in 33.26 s
  of CPU a seed, down from 36.16.
- The level-based marker bands in [BALANCE-MARKERS.md](BALANCE-MARKERS.md) predate the
  logarithmic scale and the current boss asks.
- The battle gate's reference-company bands have not been re-measured against current
  content.
- Stage C's 20-seed gate on fresh seeds 490 to 509 cleared floor 10 in 0 of 20 against the 18 the stage
  asks; 12 to 18 people stood on floor 10 at the end of a run and none of the level-11 ones was free. The
  stage now judges what it was a proxy for: balance is tuned at 10,000 people
  ([D228](DECISIONS.md#d228--tune-the-world-at-10000-people-now)), with its baseline in the
  [ROADMAP](roadmap.md#campaign-10000-person-balance).
