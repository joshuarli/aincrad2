# Balance markers

What a working world of 1,000 players on three floors looks like, as numbers. They
are the owner's intent, set by judgement before measurement, and they are meant to be
argued with: a marker that measurement shows to be wrong in kind is changed by a
recorded decision, never left to drift. How a candidate is run and judged is in
[TUNING.md](TUNING.md); the qualification stages are in [ROADMAP.md](ROADMAP.md).

## Gate and watch

A row whose name is in **bold** is a **gate marker**. There are thirty-one. A day or
floor checkpoint passes only with each of its gate markers met in the median seed and
missed in no more than a quarter of seeds. Every other row is a **watch marker**: printed beside
the gates in every batch, and a miss is listed, looked into and answered with a
recorded reason, but blocks nothing. Watch markers are where the bands are least sure
and where a band is most likely to be the thing that is wrong. A marker moves between
the two only by a recorded decision.

The gates are kept few on purpose. Two hundred bands set by judgement cannot all hold
at once, and a candidate that must satisfy them all would be tuned to the table and not to
the world.

`worldlab health` prints every row, per seed and for the batch, with its numerator,
denominator, the day or clear it was read at, its band and a review (met, miss,
unobserved, uncertain, not required or unsupported), from saved runs. The registry of
labels, gate classes and bands is `crates/worldlab/src/marker_catalogue.rs`; the
readers are `stage_health.rs` and `marker_*.rs` beside it. Missing or failed runs keep
their requested seed in the batch denominator. The review describes evidence;
acceptance is not automated.

## How a marker is read

- **Day columns** are read at the end of that day. Shares are of the living then,
  unless the row says otherwise. A later checkpoint answers for its own column and
  every one before it.
- **A world that ended before the day** (its third floor fell) is read on its last
  day, and the print says so. It is not a miss for ending early.
- **Floor columns** are read at that floor's clear, or over the span the row names. A
  world that has not cleared the floor has no reading: unobserved, and for a gate
  marker a miss.
- **The front, in a day column,** is fixed by the day and not by what has fallen:
  level 8 and above on day 7, level 13 and above on day 14, level 17 and above on day
  30. A clear on day 6 or on day 8 then gives the same kind of reading. In a floor
  column the front is whoever meets that floor's authored level ask.
- **A weekly rate** is over the seven days ending on the day read.
- **Unobserved is never met.** A marker a run cannot show (no band formed, no quest on
  that floor, no clear) is printed as unobserved with the reason.

### Reader definitions

- **Tiers** are assigned first-fit in the order front, field, support, sheltering.
  Field means a fight or exploration outside a safe place in the inclusive trailing
  three days. Support needs proof that someone else used the output or service in that
  window (a `SupportUsed` record, a completed treatment, consumption of a known made
  lot); making, selling or telling alone is not enough.
- **Fit to fight** means strictly more than 80% of maximum HP, no permanent wound and no
  wound of severity 2 or more (treatment and prostheses do not exempt one), an effective
  nerve level below the pack's two worst levels, and an owned equipped item with
  positive durability.
- **Medians** average the two middle values of an even cohort; the lowest and highest
  tenth are nearest-rank 10th and 90th percentiles. Rank rows count each living person
  once by their highest skill; rank V is a count of people.
- **Sleep location** is the most recent completed sleep in the preceding 24 hours, over
  everyone living; a home address or an inn payment is not a substitute.
- **Waiting** is time in `Wait` with no bindable plan step, over time outside rest
  episodes. **Main work** is the skill domain with the largest timed labor in the
  preceding week, ties to the lower skill ID; buying and selling add no working time.
  Cooking counts as labor only as far as it was for other people: a cook's minutes at the
  pot count in the share of the servings of their cooking eaten that week that someone
  else ate (at a counter, a host's table, a hall's or a household's), and the hours a
  counter is kept count whole, as cooking at a house or a stall and as mixing at a bar.
  Cooking one's own supper is provisioning, measured by food time, not a trade.
- **Clear readings** use the protected winning boss fight and its clear snapshot. The
  survivor row counts attainment within five days even if the person later dies; a
  stalled or truncated follow-up window is unobserved.
- **Days** come from verified daily checkpoints. A world whose last floor fell early
  supplies its final state to later columns with its actual minute; a stalled or
  truncated world cannot stand in for an unseen day.

## What the readers need

Every row has a reader. Most read what a saved run already holds; the rest need
observer records like those in `tuning.bin`, which add no causal state, are seen by no
controller and leave the world hash unchanged. Where a record is not kept the row
prints as unobserved with its reason: full-time maker income cohorts, a trade's working
time apart from waiting for custom, and unique turns with a refused act are among them.
If the world does not do or record the thing a row names, the row is rewritten or
struck by a recorded decision, not quietly dropped.

## Coverage

Every subsystem answers to at least one table. One that has no marker
here has no claim to be balanced.

| Subsystem | Marked under |
|---|---|
| Careers, goals, plans, trait drift | Who is doing what; Minds and lives |
| Levels, skills and learning | Levels and learning; the front |
| Combat, fighting styles, tempo, bosses | The front; Outings and fights |
| Raid calls, sign-ups and musters | The way to the boss |
| Scouting, facts, brokers, books | Knowledge; The way to the boss |
| Expeditions, labyrinths, traps, hidden rooms, chance | Outings and fights; Breadth |
| Quests | Quests |
| Coin, shops, markets, upgrades, gear | The economy |
| Smithing, tailoring, carpentry, cooking, mixing, made parts, furnishings | Trades; The economy |
| Fishing, foraging, stalking and gardening | Trades; The economy; Who is doing what; Cooking and provisioning |
| Fare, wounds, sickness, first aid, remedies, habits | Body, food and medicine |
| Nerve, marks and relief | Nerve |
| Beds, homes, households, leisure, pastimes, feast days | Home and leisure |
| Friendship, trust, parties, promises | Cohesion |
| Bands | Bands and promises |
| Deeds, fame, the Registry | Renown |
| Moments, being inspired | Whimsy |
| Backgrounds, ways of life, the authored cast | Minds and lives |
| Chronicle, biographies, story shapes | The telling |
| Every authored list (recipes, pastimes, remedies, deeds, chance draws and the rest) | Breadth |
| Scheduler, invariants, memory limits | Soundness |

## Who is doing what

Each living person is placed once a day in the first tier that
fits: **front** (at or above the day's front level, as above), **field** (fought
or explored outside a safe place in the last three days), **support** (in the last
three days made, sold, mended, cooked, healed or told something that someone else
used), **sheltering** (none of these).


| Marker | Day 7 | Day 14 | Day 30 |
|---|---:|---:|---:|
| **Front** | 5–10% | 6–12% | 8–15% |
| **Field** | 40–55% | 38–52% | 35–50% |
| **Support** | 15–25% | 18–28% | 20–30% |
| **Sheltering** | 10–20% | 8–18% | 6–15% |
| **Sleep in the Town of Beginnings** | at most 70% | at most 50% | at most 35% |
| Sleep on a floor above the first | n/a | 10–25% | 30–55% |
| Sleep on the highest open floor | n/a | at least 6% | at least 8% |
| Has fought outside a safe place at least once | 75% by day 3 | 85% | 90% |
| Any one career | at most 40% | at most 40% | at most 35% |
| Each of the seven careers | at least 2% | at least 2% | at least 2% |
| Smiths | 1.5–4% | 2–4% | 2–5% |
| **Any one gathering or making trade (fishing, foraging, stalking, gardening, cooking for others, mixing, tailoring, carpentry) as a person's main work** | at most 5% | at most 5% | at most 6% |
| All gathering and making trades together | 8–15% | 10–18% | 12–20% |
| **Waking hours spent waiting with no step that can bind** | at most 8% | at most 5% | at most 5% |
| Waking hours of the field and front spent recovering | at most 25% | at most 20% | at most 20% |

Sheltering has a floor as well as a ceiling: a death game in which nobody hides is
false. What is not allowed is sheltering that grows, or a support tier whose output
nobody used.

The two trade rows count stalking and gardening as gathering trades and cooking only as
far as it was for other people (Reader definitions, main work). With everyone able to cook
plain fare, a cook's own supper would otherwise make cooking the main work of half the
world; the single-trade ceiling is meant to catch a world turned into provisioners, and a
house cook or counter keeper who feeds others is that, where someone feeding themselves is
not. The bands were set when cooking was a career of about one person in a hundred and are
kept until a full-length batch measures the uptake of cooking for others, stalking and
gardening; restating them then is a recorded decision. The details give each skill's
people, the trades counted, and the week's cooking minutes against those counted as cooking
for others.

## The front


| Marker | Floor 1 | Floor 2 | Floor 3 |
|---|---:|---:|---:|
| **Living people meeting the boss's level ask on the day of the clear** | at least 60 | at least 70 | at least 90 |
| **Of those, fit to fight (above 80% health, no serious wound, nerve not in its two worst levels, a working weapon)** | at least 70% | at least 70% | at least 70% |
| Their median level | 9–11 | 14–16 | 18–20 |
| **Raiders killed in the clear** | at most a tenth | at most a tenth | at most a tenth |
| **Survivors of the previous floor's clear who meet this floor's ask within five days of that clear** | n/a | at least 60% | at least 60% |
| New qualifiers in the week before the clear, against front deaths in it | at least 3 to 1 | at least 2 to 1 | at least 2 to 1 |

Across twenty seeds, at least five see a failed boss attempt on some floor and at most
one sees a raid wiped out. A boss that never beats anyone is a formality. How many
go, who leads, how they are arranged and whether they are the same people as last
time are the players' to work out and are not marked; only what their choice cost
and what it left standing is. By day 30
at least 40% of the living meet the first floor's ask: the middle has followed the
front, at a distance, and the floors it left are lived on.

The survivor row follows the previous clear: Floor 2 measures Floor 1's surviving
raiders reaching Floor 2's level ask within five days of the Floor 1 clear; Floor 3
measures Floor 2's surviving raiders reaching Floor 3's ask within five days of the
Floor 2 clear. Floor 1 has no previous clear.

## The way to the boss

Counted from the day the floor opens (day 0 for the first).


| Marker | Floor 1 | Floor 2 | Floor 3 |
|---|---:|---:|---:|
| **First person meets the level ask** | by day 3 | by day 3 | by day 4 |
| **First usable route to the boss room known** | by day 4 | by day 4 | by day 6 |
| **Half the front knows that route** | within 2 days of it | within 2 days | within 2 days |
| First raid call | by day 5 | by day 5 | by day 9 |
| First muster | by day 6 | by day 6 | by day 11 |
| **The floor falls** | by day 7 | by day 7 | by day 16 |
| Calls that muster | at least 40% | at least 50% | at least 50% |
| Signers who arrive | at least 80% | at least 80% | at least 85% |
| Longest stretch with fit qualifiers enough for the boss's roster ask, a known route and no open call | at most 1 day | at most 1 day | at most 1 day |

## The economy


| Marker | Day 7 | Day 14 | Day 30 |
|---|---:|---:|---:|
| Coin leaving the world in the week, against coin entering it | 60–100% | 70–100% | 80–105% |
| Coin held by the richest tenth | at most 45% | at most 50% | at most 50% |
| Coin lying in dead estates | at most 3% | at most 5% | at most 8% |
| Payments between players, per living person per week | at least 1 | at least 2 | at least 3 |
| **Front carrying a weapon better than the one they started with** | at least 60% | at least 80% | at least 90% |
| Front wearing armour bought or made since the start | at least 60% | at least 80% | at least 90% |
| Raiders' median weapon plus at the clear of that stage's floor | at least 1 | at least 2 | at least 3 |
| Days from being able to afford the next upgrade to having it, median on the front | at most 2 | at most 2 | at most 2 |
| **Upgrades done by player smiths** | at least 15% | at least 30% | at least 50% |
| Made goods in use, sold or eaten within a week of making | at least 60% | at least 70% | at least 75% |
| **Fresh-meal share: dishes a person cooked for a sitting, of every serving of food eaten** | at least 20% | at least 45% | at least 65% |
| Fish caught that are eaten or cooked, not sold to a shop | at least 25% | at least 40% | at least 50% |
| Game taken per place, and places hunted out for more than a few days | at most 10% of places | at most 10% | at most 10% |
| A full-time maker's median weekly net income against a hunter's | at least 50% | at least 60% | at least 70% |
| **The poorest tenth who slept in a bed and ate that day** | at least 85% | at least 90% | at least 90% |
| Field and front who leave a safe place carrying a potion | at least 70% | at least 80% | at least 85% |
| A field day's median net earnings, against a day's bed and meals | 1.5–3 times | 1.5–3 times | 2–4 times |
| Days of field earnings to buy what the next boss's level wants (the next plus, armour, three potions) | 2–5 | 2–5 | 3–6 |
| Median purse growth in the week | at most 60% | at most 40% | at most 30% |
| Goods bought from players, of goods bought, by value | at least 5% | at least 15% | at least 25% |
| Days a town had no potion or plain weapon on its shelves, or no meal to be had from any source | none | none | none |
| Bulk prices against their authored start | within 50% | within 50% | within 75% |
| Spread of a material's price between towns | 5–40% | 5–40% | 5–40% |
| **Fresh meals cooked by someone other than the eater** | at least 5% | at least 15% | at least 25% |
| Meals served at counters (houses, stalls and bars), per living person per week | at least 1 | at least 2 | at least 3 |
| Counters standing: houses, stalls and bars | at least 1 | at least 3 | at least 5 |
| Drinks poured over a counter, of drinks drunk | at least 1% | at least 3% | at least 5% |
| **Col food takes out of the world (shop makings, cooking fees, stall pitches), of all col taken out** | at least 3% | at least 3% | at least 3% |
| Drinks mixed to order, of drinks poured over a counter | n/a | at least 5% | at least 10% |
| Meals given for nothing at counters and soup kitchens in the week | n/a | at least 1 | at least 1 |
| Houses whose menu changed with the season | listed | listed | listed |
| Reviews of counters posted on the towns' notice boards | n/a | at least 1 | at least 1 |

**The fresh-meal share** is the share of every serving of food eaten in the seven days to
the day that was a dish a person cooked for a sitting, eaten at its table, by its cook or by
anyone else; food that keeps (whoever made it), raw ingredients and found favourites are in
the denominator only, and drinks in neither. Its bands are the first three points of the
cooking ramp; the fourth, at least 80% on day 60 and after, is read from `meals.ramp` in
`worldlab health` as the median of the trailing weeks from day 60 to the end of a run that
reaches it ([COOKING-OVERHAUL.md](COOKING-OVERHAUL.md) §11.1). It replaced "Meals eaten that
a player cooked", a watch row of 5 / 10 / 20% set when shops sold meals and about 1% of
meals were cooked by anyone.

**Fish caught that are eaten or cooked** reads the fish the waters gave (the ledger's found
fish of every kind a water yields) against those eaten or put into a recipe; a fish sold to a
cook and cooked counts, one sold to a shop does not. Its bands stand as they were and are to
be met or beaten now that cooks want fish; it is unobserved when fish of those kinds also
entered the world by any way but a catch, since a caught fish cannot then be told from
another.

**A meal to be had from any source** replaces "a plain meal to sell" now that no shop sells a
meal: a town has one on a day when a shelf there sells a cooked dish, when its shelves sell
every line of some plain fare and it has a fire anyone may cook that fare at and a table (a
person with col can always cook a plain meal there: plain fare needs no craft slotted), or
when a counter there served a dish that day, read from the passive capture. Shelves are
authored with unlimited quantities, so the first two hold or fail for the whole of a town's
open days; a town that has neither is unobserved unless the capture covers the week. The
potion and the plain weapon are read from the shelves as before; the row is the most days
one open town went short of any of the three.

Stalking should take game without stripping the land, so that hunters spread out and move on.
The game row (a watch) reads, at the checkpoint, the share of game places (one for each game of
the pack) whose current run of days standing hunted out, under a quarter of its stock at the day's
turn, is longer than three; its details give what was taken in all, the median and the most taken
from one place, how many places were taken from, how many ever stood hunted out more than three
days running and the longest such run. Out of season a game is not counted as hunted out. The run
metrics `game.*` (worldlab batch `metrics.json`) give the same over the whole run, and with it
who stalked and what of the take was sold: meat, cured game and hide.

The four counter rows are read from the passive capture over the seven days to the day.
**Fresh meals cooked by someone other than the eater** counts every fresh meal whose cook
was not its eater (a counter's, a host's, a hall's or a housemate's) over every fresh
meal, the same meals the fresh-meal share counts; its details name how many people were
fed so. Meals served at counters counts the dishes sold at houses, stalls and bars, per
living person; counters standing counts the counters the living keep on the day; drinks
poured over a counter is of every drink drunk, bottled or made. The bands of all four are
starting proposals to be fixed against the first measured run. Drinks mixed to order (a
watch) counts, over the same seven days, the drinks a counter's keeper mixed from their
makings when the drink was ordered, of every drink served at a counter; its bands are a
proposal made before any measurement, and day 7 is not read.

**Col food takes out of the world** keeps food a sink now that shop meals are gone: of all
col taken out of the world in the seven days to the day (the ledger's sinks), the share
spent on makings and any dish bought from shops (the ledger's food sink), on a station's
hours spent cooking a dish or food that keeps, and on stalls' pitches (the last two from the
passive capture's `food-fee` events). A payment at a counter, a sale of food or ingredients
by exchange and a hosted meal move col or food between people and are not sinks; the details
give them beside the share, with the col in the world at both ends of the week. The band (at
least 3%) is the one the cooking overhaul fixed from its baseline, where shop food was 11%
of all sinks. Its other half, all the col in the world on day 180 within a fifth of the
baseline run's, compares two runs and so is not a band here: it is read with `worldlab
compare` on the run metric `ledger.col.held` against the baseline batch.

Meals given for nothing is a watch row read from the chronicle (`meal-given`) over the seven
days to the day: a counter's leftovers ordered free and the places guilds' soup kitchens laid.
Its `given` details split them by where, count the givers and the fed, and say how many of the
poorest tenth of the living on the day (by the col they hold) were among the fed, which is how
charity reaches the poorest-tenth guard. Soup kitchens can be turned away from everyone by an
overlay setting the patronage rules' `alms-below` to 0; the guard read against such a batch
says what the kitchens are worth to it. Its `cold_snaps` details set the soup-kitchen meals of
cold days (frost weather, the day's sky told again from the seed) against those of other days
over the run so far: a cold snap fills the soup kitchens when the first mean is the higher.

Houses whose menu changed with the season is a watch row read from the chronicle
(`menu-posted`, by the first line's dish and price) over the run so far: the keepers whose
menus differ between two seasons of the garden calendar. A run begins in winter and reaches
spring on day 104, so the registry's days 7, 14 and 30 read none; the row is read at the end
of the longevity scenario, where its details also count the keepers who posted in two seasons
and the menus posted in each.

Reviews of counters is a watch row read from the chronicle (`counter-reviewed`) over the run so
far: the ratings posted on towns' notice boards by people who ate at a counter. Its `reviews`
details split them into praises, pans and middling ones by the patronage rules' stars and count
the critics, the houses reviewed and the reviews still standing. Whether ratings change where
diners go is the paired agent test's to show; the batch shows that critics post and houses are
rated.

## Cohesion


| Marker | Day 7 | Day 14 | Day 30 |
|---|---:|---:|---:|
| Field hours spent in a group of two or more | at least 50% | at least 60% | at least 65% |
| **Death rate per fight alone, against in a group, at the same level difference** | at least twice | at least twice | at least twice |
| Have at least one friend | at least 50% | at least 65% | at least 75% |
| Have no tie to anyone | at most 25% | at most 15% | at most 8% |
| Friendships first made outside a tavern | at least 25% | at least 30% | at least 30% |
| Hold a soured tie | 1–8% | 2–10% | 3–12% |
| Of those with a home, sharing it | 15–40% | 20–50% | 25–55% |
| Deaths that someone living counted a friend | at least 40% | at least 55% | at least 70% |
| In a party that has gone out together three times, or in a band | at least 20% | at least 30% | at least 40% |
| Promises kept, of those that came due | at least 85% | at least 85% | at least 85% |
| Deaths laid to wrong information | at most 5% of deaths | at most 5% | at most 5% |

## What it costs


| Marker | Day 7 | Day 14 | Day 30 |
|---|---:|---:|---:|
| **Dead, of the initial 1,000** | 2–6% | 4–10% | 7–15% |
| Deaths in the last seven days against the first seven | n/a | at most 80% | at most 50% |
| Deaths in a place two or more levels above the one who died | at most 30% of deaths | at most 25% | at most 20% |
| Living with a permanent injury | at most 2% | at most 3% | at most 5% |
| Poisonous raw ingredients eaten by mistake, and who | at most 3% of people | at most 2% | at most 1% |

Poison is meant to be a live risk that is rare, falls on the unknowing and falls away as the word
spreads. The poison row reads the share of the living made ill in the trailing week by a double taken
for its harmless twin or by a step of preparation gone wrong; its details give the doubles eaten
knowing and unknowing apart (people who held the warning when it struck should be none, and are not
counted as mistakes), those who hold the warning by having been harmed and those only told, anyone
harmed twice by the same double, and the mistakes by week of the capture. A raw thing known to carry
a risk and eaten anyway is counted apart, as a choice. It is a watch row. It counts the one who ate:
companions soured by a table-souring double are not counted.

Deaths have a floor too. The existing pacing targets stand beside these: about 2% of
the initial population at rank II or above at the Floor 1 clear, rank V effectively
absent.

## Nerve

Stress has to bite and has to lift. A front that cannot shed it stops
volunteering at worn down and cannot muster at broken, which no fight tuning repairs.


| Marker | Day 7 | Day 14 | Day 30 |
|---|---:|---:|---:|
| Calm or uneasy | at least 60% | at least 60% | at least 60% |
| Shaken or worse | 5–15% | 5–15% | 5–15% |
| **Worn down or broken** | at most 5% | at most 5% | at most 5% |
| Have broken at least once | 1–4% | 3–8% | 6–15% |
| **Days for someone who reached shaken to be back below strained, median** | at most 2 | at most 2 | at most 2 |
| The same, for the slowest tenth | at most 5 | at most 5 | at most 5 |
| Took some relief within a day of reaching shaken | at least 70% | at least 75% | at least 80% |
| Passing responses a comfort meal soothes, soothed by one | at least 20% | at least 20% | at least 20% |
| Largest single source of relief (bed and home, bath, drink, company, pastimes, meals, being inspired), of all stress lifted | at most 45% | at most 40% | at most 40% |
| Each of those sources, of all stress lifted | at least 3% | at least 5% | at least 5% |
| **Front person-days at worn down or broken** | at most 8% | at most 8% | at most 8% |
| Carrying a lasting mark | at most 2% | at most 5% | at most 10% |
| Deaths within a day of a break | at most 5% of deaths | at most 5% | at most 5% |

A comfort meal is part of recovering from a bad fight: the right dish eaten at a town's table ends
the passing response it soothes. The comfort row reads, of the passing responses some dish soothes
that began in the trailing week, the share a comfort meal ended (each `soothed` event names the
break it ended); its details give how many people were soothed in the week and by which dishes. It
is a watch row; its bands are a proposal until a world batch has read it.

## Body, food and medicine


| Marker | Day 7 | Day 14 | Day 30 |
|---|---:|---:|---:|
| Field and front starting the day below half health | at most 10% | at most 8% | at most 8% |
| Serious wounds treated within a day, by anyone | at least 60% | at least 70% | at least 80% |
| Wounds dressed by another player, not a shop or oneself | at least 10% | at least 20% | at least 30% |
| Wounds that become infected | at most 15% | at most 12% | at most 10% |
| Days from a serious wound to fighting outside again, median | at most 5 | at most 4 | at most 4 |
| Front person-days unfit for any reason (wound, sickness, nerve, no weapon) | at most 30% | at most 30% | at most 30% |
| Well-fed | at least 50% | at least 60% | at least 65% |
| Person-days with no meal | at most 5% | at most 3% | at most 3% |
| Remedies bought or made that were used within a week | at least 50% | at least 60% | at least 60% |
| Those who lost a part and have a made one within a week | at least 30% | at least 50% | at least 60% |
| Carry a habit | at most 3% | 0.5–6% | 1–10% |
| Mourners who remember a meal cooked with the one they mourn, who have eaten it again | n/a | at least 25% | at least 25% |
| Recipes family handed down that their pupils have since cooked | n/a | at least 50% | at least 50% |

Food remembers: a meal cooked with someone loved at the table, or the first after a boss's fall, is
one the cook remembers (three at most). The row reads, of the living who mourn someone they once
cooked such a meal with, the share who have eaten it again for that: an earlier meal changing a
later choice. Its details count the meals told as shared, as victory meals and as recalled in the
run, and the most any one person remembers, which the bound holds at three. It is a watch row with
proposed bands.

Family recipes pass between spouses and those courting by an ordinary lesson, to a pupil who need
not cook. The row reads, of the recipes family handed down to the living, the share their pupils
have since cooked; its details count the hand-downs told, the living who hold one and the longest
line in hands. It is a watch row with proposed bands.

## Cooking and provisioning

The cooking overhaul ([COOKING-OVERHAUL.md](COOKING-OVERHAUL.md)) reads these from the `meals`
section of `worldlab health` (`hunger`, `carry`, `hungry_profile`), not yet from the marker
registry above; its gate rows are judged by hand against the baseline the campaign logged,
and move into the registry when the campaign closes.

| Marker | Class | Reading |
|---|---|---|
| **Fresh-meal share**: dishes a person cooked for a sitting, of every serving of food eaten (food that keeps, raw and favourites in the denominator), trailing seven days | gate: at least 50% with no restaurant; the ramp (20 / 45 / 65 / 80% at days 7 / 14 / 30 / 60 and after) | the economy gate row of the same name for days 7, 14 and 30; `meals.ramp[].fresh_meal_share` for those and for days 60 and after, by class in `meals.ramp[].by_source`; a meal served at another's table counts as `cooked-by-other` |
| **Food time**: cooking, of waking actor-minutes (every episode but sleep and bed rest) | gate: at most 8% | `meals.food_time.share`; eating, buying the makings and sitting down to a served meal take no time of their own |
| **Hosted meals**, and guests who sat down to one more than once | gate: hosted meals occur, and guests accept a second time | `meals.tables.hosted_meals` (each told as a `hosted-meal` chronicle entry, or as `meal-returned` where the host owed the guest one, counted in `meals_returned`), `guests_hosted_twice_or_more`, `pairs_hosted_twice_or_more` (the same host and guest) |
| **Hall tables serve** | gate: meals are laid from a member's pot at guild halls with a lit mess | `meals.tables.hall_meals`, `people_fed_at_a_hall_table` |
| **Cooked food held outside an active sitting** | gate | zero in the final world and at every daily checkpoint (`meals.carry`) |
| **Hunger adequacy** | gate | the fed share of person-days and the share hungry at each checkpoint day, no worse than the campaign's recorded baseline (`meals.hunger`) |
| The poorest tenth who slept in a bed and ate that day | gate | the existing economy row, no worse than the baseline |
| Departures from a safe place fed, and carrying food that keeps | watch | `meals.carry.departures` |
| Cooked servings lost uneaten | watch | `meals.carry.cooked_servings_lost_uneaten` |
| No shop sells a cooked dish, and no ingredient or fish is unjudged | gate | the compiler refuses a shelf, drop or reward that is a dish; `docs/ingredient-judgement.tsv` is checked against the content |
| Plots planted, harvests, blights survived | watch | `gardens`: the share of gardens of lived-in dwellings and guild halls sown in the last thirty days (most, by the campaign's exit); harvests and produce brought in; crops lost by cause, and those who brought in a harvest after losing a crop to blight (`crops.blights_survived`); where the produce went (`produce_went`, `reached`: cooks, brewers, apothecaries) |

## Houses and tables

What meals served to others leave behind: a cook's name on a dish, a house's regulars, the
friendships of the table, and the bad meal that sends a diner to a rival. Every row is a watch row,
read from the day's state and the chronicle up to it (`marker_tables.rs`).

| Marker | Day 7 | Day 14 | Day 30 |
|---|---:|---:|---:|
| Cooks known by a named dish, and the diners served one | n/a | at least 1 | at least 1 |
| Diners who are a house's regular, and the usuals served them | n/a | at least 1% | at least 3% |
| Pairs who shared meals at a table and became friends, and meals returned | n/a | at least 10% | at least 20% |
| Diners who left a house after a bad meal there, and rival houses | at most 5% | at most 5% | at most 5% |

**Cooks known by a named dish** counts the living whose cooking is called by a dish's name
(`self.larder.signature`: a dish they served others at a counter or a table, at the pack's
`signature-grade` or better and doing no harm, praised `signature-praise` times and more than
any other of theirs). Its `details` count the `signature-dish` entries (dishes named), the
`signature-meal` entries (a named dish served by its cook), and the different diners served one
and cooks who served theirs. A stall, capped below the grade, earns no name. Whether diners seek
a named dish out is judged by the paired scenario
`a_diner_who_heard_of_a_cooks_named_dish_seeks_it_out_over_a_like_counter`; whether a cook's name
carries into a story, by `the-cook-everyone-waits-for` matches (`worldlab stories RUN`).

**Diners who are a house's regular** is the share of the living who are the regular of some
counter (served there `regular-visits` times and not gone from it after a bad meal). Its
`details` count `became-regular` entries, the `home-dish` beliefs the living hold of regulars
(what keepers have learned), and `usual-served` entries (a keeper serving a regular the dish of
home they learned) with the regulars served one. That returning diners choose the house they
know is judged by the paired scenario `of_two_like_counters_a_diner_goes_back_to_the_one_they_know`.

**Pairs who shared meals at a table and became friends** is, of the pairs who have shared the
agents' `table-friend-meals` meals at a table (`hosted-meal` and `meal-returned` entries, either
one hosting), the share who are friends on the day. Its `details` count the hosted meals told,
the meals returned (a host who owed the guest one), and the pairs who hosted each other both
ways. That a guest who was hosted hosts back is judged by the paired scenario
`a_guest_who_was_hosted_offers_their_host_the_first_meal_at_their_own_table`.

**Diners who left a house after a bad meal there** is the share of the living who left a
counter or a table for good after a meal served there made them ill (a pot whose step of
preparation went wrong, or a look-alike's dish nobody knew for what it was). A bad meal is a live
risk and rare. Its `details` count `bad-meal` entries and the people who served them, and the
places where two or more houses or stalls stand at once (rival houses). That a diner made ill at
one house goes to its rival is judged by the paired scenario
`a_diner_made_ill_at_one_house_goes_to_its_rival`; that rivals adjust prices or menus, by
`a_keeper_matches_a_rival_who_sells_their_dish_for_less_or_changes_dish`.

## Home and leisure


| Marker | Day 7 | Day 14 | Day 30 |
|---|---:|---:|---:|
| Keep a home, not a bed by the night | 10–25% | 25–45% | 45–70% |
| Housed who are turned out in the week | at most 3% | at most 3% | at most 3% |
| Waking hours at leisure (pastimes, the tavern, the bath) | 8–15% | 8–15% | 8–15% |
| The same, on the front | 5–12% | 5–12% | 5–12% |
| Any one pastime, of leisure hours | at most 35% | at most 30% | at most 30% |
| Have tried at least three pastimes | at least 25% | at least 45% | at least 65% |
| Coin spent on comfort and leisure, of all coin spent | 8–20% | 10–25% | 10–25% |
| Homes with something in them a player made | at least 10% | at least 25% | at least 45% |
| Feast-day cook-offs held, of those a town could have held | at least 50% | at least 50% | at least 50% |
| Cook-off winners who presented their winning dish again | n/a | n/a | at least 25% |

A feast day holds a cook-off in every town: entrants present a cooked serving, the cooking bout
judges it, the best wins (with two or more entrants) and the entrants' spare servings are dealt to
the town's table. The first row reads, of the cook-offs the towns could have held on the feast days
passed, the share that were held (a win needs two entrants); its details give the entrants, the
feasts shared and the servings dealt. The second reads, of the living who won one, the share who
presented the winning dish again at a later cook-off. Both are watch rows with proposed bands; the
shipped year's feasts fall on days 14, 25 and 104, so day 7 reads none.

Leisure has a ceiling because a town at play clears nothing, and a floor because a
front that never rests breaks. Both ends are failures.

## Taverns

| Marker | Day 7 | Day 14 | Day 30 |
|---|---:|---:|---:|
| Taverns with a keeper, of those in a town where somebody is | at least 25% | at least 40% | at least 50% |
| Tavern beds a keeper let to travellers, of the beds they let in the week | at least 50% | at least 50% | at least 50% |
| Tabs that fell due in the week and were paid | at least 70% | at least 70% | at least 70% |
| Living people who sat in on a house night in the week | at least 5% | at least 10% | at least 15% |
| Members of guilds at feud who met at a neutral tavern | n/a | at least 10% | at least 20% |

All five are watch markers, set by judgement before any measurement
(`crates/worldlab/src/marker_tavern.rs`). A house counts in the first row when somebody
alive stands in its town that day. A traveller is a guest whose home is in another town,
or who has none; the row reads the `RoomLet` tuning events and is unobserved where the
trace does not cover the week. A tab fell due when its window closed in the week; paid is
its debt met. The house-night row counts distinct patrons of `house-event-held` in the
week. The last reads `met-on-neutral-ground` over the whole run against the living
members of guilds holding a feud that day; with no feud it is unobserved, which in a
200-person world is the usual case.

## Knowledge


| Marker | Day 7 | Day 14 | Day 30 |
|---|---:|---:|---:|
| Fights outside begun in a place the person held a danger belief about | at least 80% | at least 85% | at least 90% |
| Paid sales of knowledge in the week, per 100 living | at least 3 | at least 5 | at least 8 |
| Scouts and brokers who sold or told something used that week | at least 40% | at least 50% | at least 60% |
| Hops a useful fact took to reach the front, median | 2–4 | 2–4 | 2–4 |
| Hidden places of the open floors found by someone | at least 40% | at least 55% | at least 70% |
| People who know a given hidden place, a week after its finding | 10–50% | 15–60% | 20–70% |
| Tellings that were lies | 0.5–5% | 0.5–5% | 0.5–5% |
| Have read a book | at least 8% | at least 18% | at least 30% |
| Recipes and facts learned from a book and then used | at least 40% | at least 50% | at least 50% |
| Useful facts that died with the only person who held them | at most 15% | at most 10% | at most 10% |
| Rumours sold over a bar's counter in the week, per 100 living | n/a | at least 1 | at least 2 |
| Secrets let slip to a bartender in the week, per 100 living | n/a | at least 0.5 | at least 1 |

Rumours sold over a bar's counter (a watch) counts the `rumour-sold` events of the seven days to
the day, per hundred living; its details give the col they fetched, how many bars sold one and how
many people bought one. Its bands are a proposal made before any measurement. Whether a fact
bought at a bar changes what its buyer does is shown by a paired scenario
(`a_warning_bought_at_the_bar_changes_what_a_hungry_person_eats`), not by this count.
Secrets let slip to a bartender (a watch) counts the `heard-at-the-bar` events of the seven days
to the day, per hundred living; its details say, of every secret heard at a bar so far, how many
the bartender who heard it later sold over the counter (a `rumour-sold` of the same fact by the
same keeper): a secret surfacing elsewhere. A bartender also passes what they hear on in talk,
which the chronicle does not record; the paired scenario
`a_secret_heard_at_the_bar_is_sold_on_and_changes_what_its_buyer_does` shows the whole chain.

## Outings and fights

The fight itself is the battle engine's and is held by the
difficulty budget; these mark how the world uses it.


| Marker | Day 7 | Day 14 | Day 30 |
|---|---:|---:|---:|
| Outings that end at home | at least 80% | at least 85% | at least 85% |
| Outings turned back by choice | 5–15% | 5–15% | 5–15% |
| Outings wiped out | at most 2% | at most 1.5% | at most 1% |
| Deaths per person per ordinary fight at an even level | at most 1% | at most 1% | at most 1% |
| Ordinary fights taken two or more levels above the fighter | at most 10% | at most 8% | at most 8% |
| People who left a fight still going | 5–15% of fighters | 5–15% | 5–15% |
| The downed in a group who were brought back | at least 50% | at least 55% | at least 60% |
| Group fights in which heart turned at least once | 10–30% | 10–30% | 10–30% |
| Fights that began with one side surprised | 10–30% | 10–30% | 10–30% |
| Creatures seen first and left alone | 5–20% of meetings | 5–20% | 5–20% |
| Traps met that were spotted or disarmed | at least 30% | at least 40% | at least 50% |
| Deaths laid to traps | at most 10% of deaths | at most 10% | at most 10% |
| Sustained farming of creatures that cannot hurt the farmer | none that health flags | none | none |

## Renown


| Marker | Day 7 | Day 14 | Day 30 |
|---|---:|---:|---:|
| Know a deed of at least one other person | at least 40% | at least 60% | at least 75% |
| Have any fame at all | at least 8% | at least 15% | at least 25% |
| Fame held by the ten most famous | at most 60% | at most 50% | at most 45% |
| Accepted proposals whose reasons cite a deed | at least 5% | at least 10% | at least 15% |
| Those who cleared a floor who are known for it in a town they have not stood in, a week after | n/a | at least 50% | at least 60% |
| Deeds first heard in a tavern song in the week, per 100 living | n/a | at least 2 | at least 5 |

Deeds first heard in a tavern song (a watch) sums, over the seven days to the day, how many
people at a tavern session heard of a deed for the first time from a song sung there (the
`song-sung` events' `heard-first`), per hundred living; its details give the songs made in the
week, those standing and the towns that sing. Its bands are a proposal made before any
measurement. That a song spreads fame faster than the news does, and that its hearers treat its
hero differently, is shown by a paired scenario
(`a_song_reaches_the_whole_room_and_its_hero_is_welcomed_by_those_who_heard_it`).

## Bands and promises

Whether to form one, and of whom, is the players' own.
What is marked is that those who do are better for it.


| Marker | Day 7 | Day 14 | Day 30 |
|---|---:|---:|---:|
| Bands that are still together a week after founding | n/a | at least 65% | at least 70% |
| Death rate of the banded in the field, against the unbanded at the same level | at most 80% | at most 75% | at most 70% |
| Dues paid, of dues owed | at least 75% | at least 80% | at least 80% |
| Bands whose store has been both put into and taken from | at least 30% | at least 50% | at least 60% |
| Largest single reason for leaving a band, of all leavings | at most 60% | at most 50% | at most 50% |
| Commissions delivered inside their window | at least 75% | at least 80% | at least 85% |
| Refusals whose top reason is a remembered broken promise | 1–10% | 1–10% | 1–10% |

## Whimsy


| Marker | Day 7 | Day 14 | Day 30 |
|---|---:|---:|---:|
| Have had a moment | at least 20% | at least 40% | at least 60% |
| Person-days spent inspired | 3–10% | 3–10% | 3–10% |
| Each of the six flavours, of all moments | at least 5% | at least 5% | at least 5% |
| The inspired whose flavour was spent on what it lifts before it faded | at least 40% | at least 50% | at least 50% |

## Levels and learning

The day columns read the front at levels 8, 13 and 17, as above.


| Marker | Day 7 | Day 14 | Day 30 |
|---|---:|---:|---:|
| **Level of the living, median** | 3–5 | 5–8 | 7–11 |
| Level of the lowest tenth | at least 2 | at least 2 | at least 3 |
| Level of the highest tenth | 8–10 | 12–15 | 16–20 |
| Front's median level above everyone's median | at most 7 | at most 9 | at most 11 |
| Experience earned in fights at or above the fighter's own level | at least 55% | at least 60% | at least 60% |
| **Rank II or above in any skill** | 1–3% | 5–10% | 15–25% |
| Rank III or above | none | at most 1% | 2–6% |
| **Rank V** | none | none | at most 3 people |
| Skill gained from work whose result somebody used | at least 60% | at least 70% | at least 75% |
| People who emptied a skill slot that week and lost what was in it | at most 3% | at most 2% | at most 2% |

The lowest tenth has a floor because a person left at level 1 for a month has been
abandoned by the world, not by their own caution.

The rank rows' denominator is the living population at that checkpoint, as for other
day shares.

## Trades

Smithing, tailoring, carpentry, cooking, mixing, fishing, foraging and
first aid.


| Marker | Day 7 | Day 14 | Day 30 |
|---|---:|---:|---:|
| Living practitioners of each of the eight | at least 0.5% | at least 1% | at least 1% |
| A practitioner's working hours spent working, not waiting for stuff or custom | at least 50% | at least 60% | at least 65% |
| Fishing hours that caught nothing | at most 45% | at most 40% | at most 35% |
| Made goods graded above plain | at least 5% | at least 10% | at least 20% |
| Superb works in a world | none | at most 1 | 1–5 |
| Made parts that went into another maker's work | at least 40% | at least 50% | at least 60% |
| Repairs done by a player | at least 10% | at least 25% | at least 40% |
| Makers who sold to or made for at least three different people that week | at least 30% | at least 45% | at least 60% |
| Those who took up a trade and dropped it within a week | at most 30% | at most 25% | at most 20% |
| Apprentices in training, graduations and masters with pupils, by craft | listed | listed | listed |
| Brewers with a brewery: a drink of theirs laid down to stand | n/a | at least 1 | at least 1 |
| Vintages laid down that were later sold or came to an heir | n/a | n/a | at least 1 |
| Ingredients houses asked gatherers for that were brought | n/a | at least 1 | at least 1 |

Apprenticeship is meant to be used and not to distort who does what. Its row reads the
share of the living in an open term and lists, per craft, the terms opened, those in
training, how terms ended (graduated, left, released), the masters with a graduate and
those known for their pupils, and the median proficiency of the living with the craft
slotted who were ever apprenticed in it against those who were not: the skill pace a term
gives. It is a watch row; the career-share effect is read from the career and trade rows
above against a batch without the craft adopted.

Both brewing rows are watch rows. The first counts living people whose career's craft
is mixing and who have laid a drink down to stand somewhere; the second counts vintages
(batches of a recipe that ages, each told by a `vintage-laid` event) whose cups were later
sold to a shop or passed to someone (a `lot-sold` or `lot-passed` of the lot the vintage's
cups are followed as), and vintages that came to an heir standing (`batch-inherited`).
Each reading's `brewing` details also give breweries opened, batches laid, opened and gone
wrong by fault (bad cask, soured, stuck ferment), what stands now, vintages laid, and
vintages sold away from the town they were laid down in (drink moving between towns).
The registry reads them at days 7, 14 and 30 only; whether a brewer and a sold vintage
exist in most worlds is judged on the longevity scenario beside the standard runs, from
the chronicle of the whole run (`worldlab chronicle RUN --kind brewery-opened`,
`vintage-laid`, `batch-spoiled`, `lot-sold`).

Ingredients houses asked gatherers for is a watch row. A keeper's want is an order, an
exchange agreed before the thing exists that awaits a gathered ingredient (a fish, a find,
game, produce); the row counts those brought to the house and paid for by the day read
(`ingredient-brought`). Its `orders` details count the orders asked, agreed, given back,
broken and still open, what was brought by how it is gathered (fish, game, forage, garden),
the named fish among it and the col paid. Whether gatherers act on posted wants in most
worlds, and whether a named fish ever finds a house, is judged on the longevity scenario
beside the standard runs from the chronicle (`worldlab chronicle RUN --kind ingredient-brought`).

## Quests


| Marker | Day 7 | Day 14 | Day 30 |
|---|---:|---:|---:|
| Have finished at least one quest | at least 15% | at least 30% | at least 50% |
| Quests of an open floor finished by somebody within a week of its opening | at least 50% | at least 60% | at least 60% |
| Quests taken up and abandoned | at most 40% | at most 35% | at most 30% |
| Quest rewards worn, wielded, used or sold within a week | at least 60% | at least 70% | at least 70% |

## Minds and lives

From [agents.md](agents.md#13-anti-flatness-metrics) where it sets
a number, on every day read.


| Marker | Day 7 | Day 14 | Day 30 |
|---|---:|---:|---:|
| Voluntary changes of intention, per person per day | under 3 | under 3 | under 3 |
| Waking time on an intention that serves the career | over 60% | over 60% | over 60% |
| Length of a finished intention, median | over 4 hours | over 4 hours | over 4 hours |
| Career changes per person, at a 30-day rate | 0.3–1.5 | 0.3–1.5 | 0.3–1.5 |
| Career changes that follow a shock | 10–40% | 10–40% | 10–40% |
| Goals that ended finished, of goals that ended | at least 45% | at least 50% | at least 55% |
| Goals dropped after three failures | at most 25% | at most 20% | at most 20% |
| Plan steps that failed | at most 15% | at most 12% | at most 10% |
| Proposals accepted | 30–70% | 30–70% | 30–70% |
| People whose temper has visibly drifted | 2–8% | 5–15% | 10–25% |
| Have earned a way of life | at least 5% | at least 15% | at least 35% |
| Any one way of life, of those earned | at most 35% | at most 30% | at most 25% |
| Any one background's share of the front, against its share of everyone | 0.3–3 times | 0.3–3 times | 0.4–2.5 times |
| Any one fighting style's deaths per fight, against the average | at most 2 times | at most 2 times | at most 1.75 times |
| Most common run of five methods, of all people | under 80% | under 70% | under 60% |

## The telling

A balanced world that reads flat has failed the project.


| Marker | Day 7 | Day 14 | Day 30 |
|---|---:|---:|---:|
| Authored story shapes recognised at least once | at least 25% | at least 45% | at least 65% |
| People cast in at least one recognised story | at least 4% | at least 10% | at least 20% |
| People with at least three weighty events to their name | at least 15% | at least 35% | at least 55% |
| Weighty events with a recorded cause | at least 90% | at least 90% | at least 90% |
| Any one kind of event, of all weighty events | at most 30% | at most 25% | at most 25% |

## Breadth

Of each authored list in the built pack, the share of entries that
happened at least once in the median world: recipes made, pastimes taken, remedies
used, furnishings placed, books read, deeds done, ways of life earned, chance draws
drawn, storylet offers made, methods chosen, creatures fought, trap kinds sprung,
feast days kept.


| Marker | Day 7 | Day 14 | Day 30 |
|---|---:|---:|---:|
| Every such list | at least 35% | at least 55% | at least 75% |
| Entries reachable on the open floors that no world of twenty ever saw | listed | listed | none |
| Feast days that fell, kept by at least a third of those in a town | all | all | all |

## Soundness

Not balance, but nothing above can be read without it.


| Marker | Day 7 | Day 14 | Day 30 |
|---|---:|---:|---:|
| **Mechanical failures and invariant breaks** | none | none | none |
| **Living people who went a day without a decision** | none | none | none |
| Turns the world refused | at most 1% | at most 1% | at most 1% |
| Living people at their belief limit | at most 5% | at most 5% | at most 5% |
| People in sustained waiting that health flags | at most 1% | at most 0.5% | at most 0.5% |

## Integrated mechanics

These are watch markers for the integrated company and personal mechanics. Uptake
and function are reported separately: membership is not evidence of a standard's
use, publishing an order is not proof of obedience, an accusation is not a crime,
and a permanent nerve mark is not a current nerve grade. No numeric uptake targets
are invented here. `listed` retains the reading and its opportunity denominator for
review. Effective nerve V remains operationally absent through day 30; that watch
band diagnoses its distribution and causes and imposes no simulation cap.

Each row includes a stable `mechanic_id`, typed source, cohort and dimensions. Day
readings use the existing checkpoint rules. Event readings are cumulative through
the actual read minute. No eligible opportunities means unobserved, with a reason;
a known empty uptake numerator over a nonempty population is an observed zero.

| Marker | Day 7 | Day 14 | Day 30 |
|---|---:|---:|---:|
| Living members of travelling companies | listed | listed | listed |
| Companies registered as guilds | listed | listed | listed |
| Registered guilds with occupied offices | listed | listed | listed |
| Registered guilds with squads | listed | listed | listed |
| Combat standards actually used | listed | listed | listed |
| Guild orders entering fights | listed | listed | listed |
| Guild bounties collected | listed | listed | listed |
| Registered guilds with halls | listed | listed | listed |
| Built guild works currently lit | listed | listed | listed |
| Thefts with witness or possession testimony | listed | listed | listed |
| Accused people reaching a posting | listed | listed | listed |
| Living people carrying an orange or red mark | listed | listed | listed |
| Duel invitations ending in a completed duel | listed | listed | listed |
| Player attacks ending in a kill | listed | listed | listed |
| Living people who found a moment | listed | listed | listed |
| Moment findings shared with someone | listed | listed | listed |
| Made keepsakes given to someone else | listed | listed | listed |
| Living people with an earned journal way | listed | listed | listed |
| Living people currently inspired | listed | listed | listed |
| Recorded cooking and fishing contests | listed | listed | listed |
| Retained work contests yielding above-plain quality | listed | listed | listed |
| Living people who completed a date | listed | listed | listed |
| Living people currently married | listed | listed | listed |
| Marriages whose partners shared intimacy | listed | listed | listed |
| Marriages with a recorded fidelity breach | listed | listed | listed |
| Recorded fidelity breaches learned by a nonparticipant | listed | listed | listed |
| Marriages ending in separation | listed | listed | listed |
| Marriages ending in widowhood | listed | listed | listed |
| Fame history covers every subject and calendar day | listed | listed | listed |
| Fame history agrees with sparse held deeds and sealed checkpoints | listed | listed | listed |
| Retained group fights with cover or switch teamwork | listed | listed | listed |
| Current effective nerve V among living people | none | none | none |
| Reached effective nerve V among initial people | none | none | none |
| Reached effective nerve V among people still living | none | none | none |
| First effective nerve V, in days | listed | listed | listed |
| Recorded strain and relief with exact source attribution | listed | listed | listed |

Guild standards join distinct company/standard choices to completed-fight use
receipts. Order readings examine recipients in retained frozen fight setups and
report entry into combat, without attributing obedience or causal benefit. Bounties
use their objective guild-funded escrow ledger. Halls and lit works report present
availability; no facility-use benefit is inferred. Crime and violence use objective
ledgers, while testimony is explicitly the share of distinct accused people reaching
a posting. Duel denominators exclude invitations still pending before their window
ends. Relationship readings use actual bonds and completed private receipts;
nonparticipant discovery must name an actual recorded breach and a positive claim.

Whimsy covers discovered and shared moments, keepsakes, earned journal ways,
unexpired inspiration, and committed cooking/fishing contest counts. Work-quality
readings use retained records with grade 4 or 5, above plain grade 3; they are labelled
as a retained sample. Group teamwork replays only retained, verified fight inputs,
checks their digest, and counts cover of another player or a timely same-side switch.
The read-side replay cache avoids repeating a retained fight across checkpoints.
Unretained fights cannot be credited with a replayed outcome or population rate.

The nerve rows include an early series at days 1, 3, 7, 14 and 30 with exact available
snapshot minutes, current effective-band counts and unique lifetime incidence.
Nerve V is band 5, never character level 5 or a permanent mark's grade. Incidence
counts each person once, separately among the initial population and people living
at the checkpoint. Crossing receipts and retained crossing peaks preserve interim
combat V that can ease before the terminal passive sample. Complete initial passive
capture also preserves effective-band changes due to modifiers. The first attainment
minute is the earliest live crossing receipt or passive V observation; missing
attainment time is unobserved, never zero days.

Strain and relief retain gross changes from every ordered resulting-stress receipt,
starting from the initial passive stress, rather than subtracting two distant
snapshots. Source IDs come from typed stress-cause fields. Changes after a recorded
death are excluded, inconsistent or unknown preceding values are reported, and
unattributed relief keeps an explicit null source. This exposes fight, betrayal and
other causes without confusing a changed band with a changed stress value.
The relief-source shares also validate the complete same-minute receipt chain
against passive states. A fight's relief still counts if later strain cancels its
net decrease. An unreceipted fatal carry is accepted only at its observed death
boundary; subsequent corpse relief is validated and excluded from living totals.

Fame coverage checks every original subject's calendar cells, including deceased
subjects and days without a decision. Parity reduces living holders' sparse deed
subjects once, then compares current totals and sealed previous-day checkpoint
cells. It never calls `World::fame` once per person per day. The current calendar day
is explicitly partial; earlier days are compared after their following boundary.
Missing historical checkpoints keep parity unobserved with the unchecked days listed.

## Open

- The level-based rows were written for an earlier linear level scale and boss asks of
  levels 8, 13 and 17: the fixed day-column fronts, the front's median-level bands,
  and the median and tenth-level bands of Levels and learning. The floor boss asks are
  now levels 2, 3 and 4, and the logarithmic scale ([BALANCE.md](BALANCE.md)) puts the
  living median near level 2 at day 60. Floor columns already read the authored ask;
  the day-column fronts in `stage_health.rs` still use 8, 13 and 17. These rows need a
  recorded decision.
