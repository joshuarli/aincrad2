# Balance markers

What a working world of 1,000 players on three floors looks like, as numbers: the owner's
intent, set by judgement and meant to be argued with. A marker measurement shows to be wrong
in kind is changed by a recorded decision, never left to drift. How a candidate is judged is
in [TUNING.md](TUNING.md).

The bands below are the reference form of `SPECS` in
`crates/worldlab/src/marker_catalogue.rs`, which `worldlab health` reads; change both
together. Readers are `stage_health.rs`, `bar_markers.rs` and `marker_*.rs` beside it.

## Gate and watch

A row whose name is in **bold** is a **gate marker**; there are thirty-one (a test holds
the count). A day or floor checkpoint passes only with each gate marker met in the median
seed and missed in no more than a quarter of seeds. Every other row is a **watch marker**: a
miss is listed and answered with a recorded reason but blocks nothing. A marker moves between
the two only by a recorded decision. Gates are few on purpose: a candidate that had to meet
two hundred judged bands would be tuned to the table, not to the world.

`worldlab health` prints every row per seed and for the batch with numerator, denominator,
checkpoint, band and a review (met, miss, unobserved, uncertain, not required, unsupported). Missing or failed runs keep their requested seed in
the batch denominator. The review describes evidence; acceptance is not automated.

## How a marker is read

- **Day columns** are read at the end of that day, as shares of the living then unless the
  row says otherwise; a weekly rate is over the seven days ending on it. A world that ended
  early (its last floor fell) is read on its last day and the print says so; a stalled or
  truncated world cannot stand in for an unseen day.
- **Floor columns** are read at that floor's clear, or over the span the row names. A world
  that has not cleared the floor has no reading: unobserved, and for a gate marker a miss.
- **The front** in a day column is fixed by the day: level 8 and above on day 7, 13 on
  day 14, 17 on day 30. In a floor column it is whoever meets that floor's authored ask.
- **Unobserved is never met.** A marker a run cannot show (no band formed, no clear, an
  observer record not kept) prints as unobserved with the reason.
- **Tiers** are first-fit in the order front, field, support, sheltering. Field is a
  fight or exploration outside a safe place in the trailing three days. Support needs proof
  that someone else used the output or service in that window (a `SupportUsed` record, a
  completed treatment, consumption of a known made lot); making, selling or telling alone
  is not enough.
- **Fit to fight**: strictly more than 80% of maximum HP, no permanent wound and none of
  severity 2 or more (treatment and prostheses do not exempt one), an effective nerve level
  below the pack's two worst, and an owned equipped item with positive durability.
- **Medians** average the two middle values of an even cohort; tenths are nearest-rank
  percentiles. Rank rows count each living person once by their highest skill.
- **Sleep location** is the most recent completed sleep in the preceding 24 hours; a home
  address or an inn payment is no substitute.
- **Waiting** is time in `Wait` with no bindable plan step, over time outside rest
  episodes. **Main work** is the skill domain with the largest timed labor in the preceding
  week, ties to the lower skill ID; buying and selling add no working time. Cooking counts
  only as far as it was for other people (servings eaten that week by someone else, plus
  the hours a counter is kept); one's own supper is provisioning, measured by food time.
- **Clear readings** use the protected winning boss fight and its clear snapshot; the
  survivor row counts attainment within five days even if the person later dies.

## Who is doing what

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

Sheltering has a floor as well as a ceiling: a death game in which nobody hides is false.

The two trade rows count cooking only as far as it was for other people: otherwise every
cook's own supper would make cooking the main work of half the world. The bands were set
when cooking was a career of about one person in a hundred; restating them after a
full-length batch measures cooking for others, stalking and gardening is a recorded decision.

## The front

| Marker | Floor 1 | Floor 2 | Floor 3 |
|---|---:|---:|---:|
| **Living people meeting the boss's level ask on the day of the clear** | at least 60 | at least 70 | at least 90 |
| **Of those, fit to fight (above 80% health, no serious wound, nerve not in its two worst levels, a working weapon)** | at least 70% | at least 70% | at least 70% |
| Their median level | 9–11 | 14–16 | 18–20 |
| **Raiders killed in the clear** | at most a tenth | at most a tenth | at most a tenth |
| **Survivors of the previous floor's clear who meet this floor's ask within five days of that clear** | n/a | at least 60% | at least 60% |
| New qualifiers in the week before the clear, against front deaths in it | at least 3 to 1 | at least 2 to 1 | at least 2 to 1 |

The survivor row follows the previous clear: Floor 2 measures Floor 1's surviving raiders
reaching Floor 2's ask within five days of the Floor 1 clear; Floor 3 likewise from
Floor 2. Floor 1 has none.

Across twenty seeds, at least five see a failed boss attempt on some floor and at most one
sees a raid wiped out; a boss that never beats anyone is a formality. How many go, who
leads and how they are arranged are the players' to work out and are not marked. By day 30
at least 40% of the living meet the first floor's ask.

## The way to the boss

Counted from the day the floor opens (day 0 for the first).

The days follow canon since [D257](DECISIONS.md#d257--climb-at-canons-pace-and-die-as-canon-did): floor 1 fell on day 28, floor 2 ten days after and floor 3 seven after that
([CANON.md](CANON.md)). A floor that falls too soon misses as one that falls too late. Canon does not say when anyone was first strong enough or knew the way;
those rows only keep them ahead of the floor.

| Marker | Floor 1 | Floor 2 | Floor 3 |
|---|---:|---:|---:|
| **First person meets the level ask** | by day 30 | by day 10 | by day 8 |
| **First usable route to the boss room known** | by day 32 | by day 11 | by day 9 |
| **Half the front knows that route** | within 2 days of it | within 2 days | within 2 days |
| First raid call | by day 33 | by day 12 | by day 9 |
| First muster | by day 35 | by day 14 | by day 10 |
| **The floor falls** | 23–35 | 7–14 | 5–10 |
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

- **Fresh-meal share**: of every serving eaten in the seven days, the share that was a dish
  a person cooked for a sitting, eaten by its cook or anyone else. Food that keeps, raw
  ingredients and found favourites are in the denominator only; drinks in neither. The
  bands are the first three points of a ramp whose fourth, at least 80% from day 60, is
  read from `meals.ramp` in `worldlab health` as the median of the trailing weeks from
  day 60 on.
- **Fish caught that are eaten or cooked**: a fish sold to a cook and cooked counts, one
  sold to a shop does not. Unobserved when such fish also entered the world any way but a
  catch.
- **Days a town had no potion, plain weapon or meal**: a meal is to be had when a shelf
  sells a cooked dish, when its shelves sell every line of some plain fare and the town has
  a fire and a table, or when a counter served a dish that day. The row is the most days one
  open town went short of any of the three.
- **Game taken per place**: the share of game places whose current run standing hunted out
  (under a quarter of stock at the day's turn) exceeds three days; out of season a game is
  not hunted out. The run metrics `game.*` give the whole run.
- **Counter rows** are read from the passive capture over the seven days. Fresh meals cooked
  by another counts every fresh meal whose cook was not its eater (a counter's, host's,
  hall's or housemate's).
- **Col food takes out of the world**: of all col taken out in the seven days (the ledger's
  sinks), the share spent on makings and dishes bought from shops, on a station's hours
  cooking, and on stalls' pitches. Counter payments, food sales by exchange and hosted
  meals move col between people and are not sinks. Its companion, all the col in the world
  on day 180 within a fifth of a baseline run's, compares two runs: read it with `worldlab
  compare` on `ledger.col.held`.
- **Meals given for nothing** reads `meal-given`: a counter's free leftovers and soup
  kitchens.
- **Houses whose menu changed with the season** reads `menu-posted` between two seasons of
  the garden calendar. A run begins in winter and reaches spring on day 104, so days 7, 14
  and 30 read none; it is read at the end of the longevity scenario.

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

Canon counts about 2,000 dead of 10,000 in the first month, and fewer every month after. The bands for days 7 and 14 are ours.

| Marker | Day 7 | Day 14 | Day 30 |
|---|---:|---:|---:|
| **Dead, of the initial 1,000** | 3–12% | 6–18% | 15–25% |
| Deaths in the last seven days against the first seven | n/a | at most 80% | at most 50% |
| Deaths in a place two or more levels above the one who died | at most 30% of deaths | at most 25% | at most 20% |
| Living with a permanent injury | at most 2% | at most 3% | at most 5% |
| Poisonous raw ingredients eaten by mistake, and who | at most 3% of people | at most 2% | at most 1% |

The poison row is the share of the living made ill in the trailing week by a double taken
for its harmless twin or a step of preparation gone wrong. It counts the one who ate; a
person who held the warning when it struck is not a mistake, and a risk known and eaten
anyway is counted apart, as a choice.

## Nerve

Stress has to bite and has to lift: a front that cannot shed it stops volunteering at worn
down and cannot muster at broken, which no fight tuning repairs.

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

The comfort row is the share of passing responses some dish soothes that a comfort meal ended.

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

Mourners who remember a meal: of the living who mourn someone they once cooked a
remembered meal with (three at most per person), the share who have eaten it again. Recipes
family handed down: of recipes passed between spouses and those courting by an ordinary
lesson, the share their pupils have since cooked.

## Cooking and provisioning

Guardrails judged by hand from the `meals` section of `worldlab health` (`meal_share.rs`),
not from the registry above. "No worse than the baseline" means against the batch the change
is compared with.

| Guardrail | Class | Reading |
|---|---|---|
| **Fresh-meal share** | gate | the economy row at days 7, 14, 30; `meals.ramp[]` (`fresh_meal_share`, `by_source`) also for day 60 on |
| **Food time**: cooking, of waking actor-minutes, at most 8% | gate | `meals.food_time.share` |
| **Hosted meals** occur and guests accept a second time | gate | `meals.tables`: `hosted_meals`, `guests_hosted_twice_or_more`, `pairs_hosted_twice_or_more` |
| **Hall tables serve** meals at guild halls with a lit mess | gate | `meals.tables`: `hall_meals`, `people_fed_at_a_hall_table` |
| **Cooked food held outside an active sitting**: zero at the end and every daily checkpoint | gate | `meals.carry` |
| **Hunger adequacy** and the poorest-tenth row: no worse than the baseline | gate | `meals.hunger`; the economy row |
| No shop sells a cooked dish, and no ingredient or fish is unjudged | gate | the compiler refuses a shelf, drop or reward that is a dish; `docs/ingredient-judgement.tsv` is checked against the content |
| Departures fed and carrying food that keeps; cooked servings lost uneaten | watch | `meals.carry` |
| Plots planted, harvests, blights survived, where produce went | watch | `gardens` |

## Houses and tables

Watch rows read from the day's state and the chronicle (`marker_tables.rs`).

| Marker | Day 7 | Day 14 | Day 30 |
|---|---:|---:|---:|
| Cooks known by a named dish, and the diners served one | n/a | at least 1 | at least 1 |
| Diners who are a house's regular, and the usuals served them | n/a | at least 1% | at least 3% |
| Pairs who shared meals at a table and became friends, and meals returned | n/a | at least 10% | at least 20% |
| Diners who left a house after a bad meal there, and rival houses | at most 5% | at most 5% | at most 5% |

The rows count, in order: living cooks whose cooking is called by a dish's name (served
to others at the pack's `signature-grade` or better, doing no harm; a stall earns no name);
the share of the living who are some counter's regular (`regular-visits` served and not
gone after a bad meal); pairs who shared `table-friend-meals` meals at a table and are
friends; the share who left a counter or table for good after a meal there made them ill.
Whether diners seek, return to or leave a house is judged by paired scenarios, not these counts.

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

Feast-day cook-offs: the first row is the share of possible cook-offs held (a win needs
two entrants); the second, of living winners, the share who later presented the winning dish
again. The shipped year's feasts fall on days 14, 25 and 104, so day 7 reads none.

Leisure has a ceiling because a town at play clears nothing, and a floor because a front
that never rests breaks.

## Taverns

All five rows are watch markers (`marker_tavern.rs`).

| Marker | Day 7 | Day 14 | Day 30 |
|---|---:|---:|---:|
| Taverns with a keeper, of those in a town where somebody is | at least 25% | at least 40% | at least 50% |
| Tavern beds a keeper let to travellers, of the beds they let in the week | at least 50% | at least 50% | at least 50% |
| Tabs that fell due in the week and were paid | at least 70% | at least 70% | at least 70% |
| Living people who sat in on a house night in the week | at least 5% | at least 10% | at least 15% |
| Members of guilds at feud who met at a neutral tavern | n/a | at least 10% | at least 20% |

A house counts in the first row when somebody alive stands in its town that day. A traveller
is a guest whose home is in another town, or who has none; that row reads the `RoomLet`
tuning events and is unobserved where the trace does not cover the week. A tab fell due when
its window closed in the week. The house-night row counts distinct patrons of
`house-event-held`. The last reads `met-on-neutral-ground` against living members of guilds
holding a feud that day; with no feud it is unobserved, the usual case in a 200-person world.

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

Whether a bought fact changes what its buyer does is shown by paired scenarios, not by
the rumour and secret counts (`rumour-sold`, `heard-at-the-bar`).

## Outings and fights

The fight is the battle engine's; these mark how the world uses it.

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

Deeds first heard in a tavern song sums the `heard-first` count of `song-sung` events.

## Bands and promises

Whether to form a band, and of whom, is the players' own; what is marked is that those who
do are better for it.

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

The day columns read the front at levels 8, 13 and 17 (see [Open](#open)). The lowest
tenth has a floor because a person left at level 1 for a month has been abandoned by the
world, not by their own caution.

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

## Trades

The eight: smithing, tailoring, carpentry, cooking, mixing, fishing, foraging, first aid.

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

Apprenticeship, brewing and house orders (`ingredient-brought`) are read from the
chronicle; the registry reads brewing at days 7, 14 and 30 only, and whether a brewer and a
sold vintage, or gatherers acting on posted wants, exist in most worlds is judged on the
longevity scenario (`worldlab chronicle RUN --kind vintage-laid`).

## Quests

| Marker | Day 7 | Day 14 | Day 30 |
|---|---:|---:|---:|
| Have finished at least one quest | at least 15% | at least 30% | at least 50% |
| Quests of an open floor finished by somebody within a week of its opening | at least 50% | at least 60% | at least 60% |
| Quests taken up and abandoned | at most 40% | at most 35% | at most 30% |
| Quest rewards worn, wielded, used or sold within a week | at least 60% | at least 70% | at least 70% |

## Minds and lives

From [agents.md](agents.md#13-anti-flatness-metrics), on every day read.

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

| Marker | Day 7 | Day 14 | Day 30 |
|---|---:|---:|---:|
| Authored story shapes recognised at least once | at least 25% | at least 45% | at least 65% |
| People cast in at least one recognised story | at least 4% | at least 10% | at least 20% |
| People with at least three weighty events to their name | at least 15% | at least 35% | at least 55% |
| Weighty events with a recorded cause | at least 90% | at least 90% | at least 90% |
| Any one kind of event, of all weighty events | at most 30% | at most 25% | at most 25% |

## Breadth

Of each authored list in the built pack (recipes, pastimes, remedies, furnishings, books,
deeds, ways of life, chance draws, storylet offers, methods, creatures, trap kinds, feast
days), the share of entries that happened at least once in the median world.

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

Watch markers for guilds, crime and duels, whimsy, relationships, fame history, tempo
teamwork and nerve V: the 36 rows named in `MARKERS` in `marker_campaigns.rs`, each with a
stable `mechanic_id`, typed source and cohort. Uptake and function are reported separately
(membership is not use of a standard, an order published is not obedience, an accusation is
not a crime, a permanent nerve mark is not a current nerve grade). No numeric uptake
targets are set; `listed` keeps the reading and its opportunity denominator for review.
Effective nerve V is operationally absent through day 30: its three presence rows must
read none, and the band diagnoses without capping the simulation. Nerve V is band 5, never
character level 5.

No eligible opportunities is
unobserved with a reason; a known empty numerator over a nonempty population is an observed
zero. Work-quality and teamwork readings use only retained records and fight inputs and are
labelled a retained sample. A missing attainment time is unobserved, never zero days.
Strain and relief sum gross changes from ordered stress receipts; unattributed relief keeps
an explicit null source.

## Open

- The level-based rows predate the logarithmic level scale ([BALANCE.md](BALANCE.md)): the
  day-column fronts (levels 8, 13 and 17 in `stage_health.rs`), the front's median-level
  bands and the median and tenth-level bands of Levels and learning. Floor boss asks
  (`raid-min-level`) are now 2, 3 and 4 and the living median is near level 2 at day 60.
  Floor columns already read the authored ask. These rows need a recorded decision.
