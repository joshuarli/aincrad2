# Whimsy: a world that is delightful to live in

The small good things of a life: a flower found on a walk, a pear that makes people
sleepy, a stew that took nerve to get right, and ordinary work told with the depth
fights have.

Two rules hold throughout. Whimsy is **content with one small rule each**, never a system
per item: a thing is charming because it does one memorable thing. And nothing is only a
bonus: what delights can be known or not known, shared or kept, mistaken for something
else, given to the right person or the wrong one. That is what makes it a story.

Code: `crates/sim/src/life/{whimsy,countryside,rituals}.rs`, `crates/model/src/whimsy.rs`,
`crates/sim/src/bridge/work.rs`, `crates/battle/src/work.rs`. Content:
`content/rules/world/{whimsy,whimsy-ways,rituals,resolve}.kdl`,
`content/floors/<n>/{moments,whimsy-larder,whimsy-codex}.kdl`,
`content/rules/battle/work-bouts.kdl`, and the sentences in `content/rules/telling/whimsy.kdl`.

## 1. Moments, and being inspired

A **moment** is a small discovery a person stumbles on while unhurried. Each built floor
has 24 in its `moments.kdl`, four of each flavour. A moment names its place, its occasion
(`walk`, `forage`, `fish`, `vista` or `evening`), its hours (a range may run past
midnight), the run days it can happen on, optionally a weather, a `notice` threshold and
a temperament (a trait at or above a value), and optionally a keepsake and whether it is
a song.

- **When.** Discovery is checked only when an episode finishes: travel is a walk,
  foraging and fishing are themselves, relaxing at a vista pastime is a vista, and
  hanging out or any other pastime is an evening. A person hurt in that episode, or who
  found a moment in the last day (`cooldown-minutes`), finds nothing. Of the moments
  whose place, occasion, hour, day and weather fit, and whose notice and temperament the
  person meets (the `notice` stat, which ways of life raise), an unseen one comes before
  an echo, then the lower ID. One draw decides it through the person chance gateway
  (`chance-draw "moment"`, `RngTag::Moment`): `chance` for a first, `echo-chance` for an
  echo, leaned by karma by at most its authored 15 permille. No observation, journal,
  biography or history rendering draws chance or changes state.
- **Inspired.** The moment's flavour is a graded condition in the mood slot: grade 4 for
  a first, 1 for an echo, 5 from a picnic. One flavour at a time; the newest replaces.
  The six are ordinary authored conditions, so both controllers' subjective views reckon
  the same stats:

  | Flavour | Lasts | Lifts |
  |---|---|---|
  | *Wonder* | a week | experience and every skill's learning |
  | *Stillness* | a week | stress fade and rest |
  | *Delight* | a week | warmth gained and persuasion |
  | *Appetite* | a day | see below |
  | *Craft* | a day | see below |
  | *Resolve* | a day | the next fight's opening |

  Appetite raises cooking reach, reading in the retained contest, plain meal duration
  and the strength of the meal's enjoyed savour. Craft raises reach for smithing,
  tailoring, carpentry, cooking and mixing. Resolve is a graded mood with no standing
  combat modifier: the bridge carries it into the next fight as a starting status that
  enters the fighter heartened ([TEMPO.md](TEMPO.md) §4.2), and the completed fight
  spends it. A fight waiting on a human's choice keeps it; building a projection or a
  preview spends nothing.
- **Being inspired is a relief, and a large one** ([STRESS.md](STRESS.md) §6.2). The
  `moment-found` chronicle kind eases its finder by 100 and `moment-echo` by 80, never
  more than the stress actually held; the event records the amount eased, so a life can
  read "came down from the labyrinth worn to the edge, and sat an hour by the gentians".
  Each day afterwards *Stillness* adds exactly its extra daily fade (none while mourning,
  a craving or harm done holds stress from fading), and a keepsake
  carried or on a shelf at home comforts by `keepsake-comfort` once, however many are
  held. All of it is recorded under the `inspiration` stress cause.
- **The world notices** ([RENOWN.md](RENOWN.md) §3.1). A first find adds 50 to the
  finder's karma and a shared one 5 to each of the two; echoes add none. Since karma also
  leans the moment draw, those who stop to look are a little luckier, and the lucky are
  shown a little more.
- **Company.** When a first find happens on a shared episode, every companion in it who
  is alive, at the place, unhurt, off cooldown and new to the moment finds it too. The
  `moment-shared` event warms both through its relationship rule and is told in both
  lives. Standing nearby is not company.
- **A moment is a fact.** Every find gives its finder an observed `moment-place` belief:
  tracked, priced and fallible, carried by telling, gossip, guides and knowledge
  exchanges like any other. Hearing where something is never puts the moment in the
  hearer's journal.
- **Keepsakes.** A first find of a moment that has one (80 of the 240) leaves a unique
  item: a pressed flower, a smooth stone. It needs room (fewer than 16 unique items and a
  free pack place); with none, a pack-full event is recorded and the find still counts.
  The keepsake keeps its finder as author and the place lore through stowing,
  inheritance and gifts.
- **Naming.** The first finder may name a moment once with the shared `name-moment` act:
  at most 64 characters, no surrounding whitespace or control characters. Native
  controllers submit the same act.

## 2. The journal, and ways of life

Each person keeps a **journal** of firsts: a sorted typed set, each first held once with
its day. Firsts are moments, keepsakes, songs (moments marked as songs), dishes tasted,
fish landed, plants gathered and places stood in (every completed episode notes its
place). Its size is bounded by what is authored, not by how long a run lasts.

Ways of life grow from it. Each is a lifestyle trait (`whimsy-ways.kdl`) held at levels 1
to 5 with small standing gifts; breadth counts and repetition does not:

| Way | Counts | First level, then one per | Gifts |
|---|---|---|---|
| **Cultured** | every first, across at least three kinds (`cultured_domains` in calibration) | 6, then 4 | learns faster, warms faster, steadier nerve |
| **Naturalist** | plants and fish | 3, then 3 | notices more, forages better, searches better, reads a fight sooner |
| **Gourmand** | dishes | 3, then 3 | a meal does more for them |
| **Rambler** | places and moments | 4, then 4 | notices more, tires less |
| **Collector** | keepsakes | 3, then 3 | stress fades faster, remembers more |

Every 21 days (`fade-days`) without a relevant new first takes a level away. Each change
is a `way-earned` or `way-lost` event.

## 3. Everyday work with the depth of a fight

A fight here is a clock, techniques with a wind-up and a recovery, tells that a trained
eye reads sooner, gauges that are spent and built, and a telling written from the log.
The same engine runs a **bout** where the other side is not a creature.

- **Cooking.** The dish is the opponent. It has phases (the sear, the simmer, the rest),
  tells (the oil shimmers, the smell turns nutty) that a better cook reads sooner and more
  surely, and it punishes a mistimed hand with a state that stays (scorched, split, flat).
  The cook has techniques with timings (fold, baste, rest, season to taste) and gauges
  (heat, moisture, patience). The grade is how the bout came out, not a roll, and the
  telling reads like one: who let the onions go a breath too long and caught it.
- **The line.** A named fish fights with runs, dives and sulks under a log; the angler
  gives line, strikes and turns it.
- **The stalk.** Game is the other side: it never fights back, it only notices, startles
  and runs. A hare's run along the hedge, a head coming up from grazing, the moment a flank
  turns broadside, and the dressing of the kill are its phases; the stalker keeps downwind,
  freezes, looses and dresses clean. A sign read late leaves the kill bolted, winded or
  tainted, and the bout's grade is the kill's.

Cooking and all six named fish use the existing battle resolver with twelve
dedicated authored work profiles. Three phases reveal increasingly clear signs;
a worker chooses only from the signs in their engine perception. Timed folds,
basting, rest, seasoning and line techniques protect quality. Misses leave
persistent scorched, split, flat or line mishaps; the final quality gauge sets
the contest grade. Heat, moisture and patience are ordinary engine gauges.
Work pressure and recovery move morale and the existing signed tide. Those
fictional changes never injure the worker or add to their carried world stress.
Cooking retains each person's first completed attempt and every commission;
repeat ordinary work keeps its quick reckoning. The contest grade is capped
by existing craft and ingredient limits, then an authored Moon Milk input can
improve it once. Output capacity is checked at the actual grade before payment
and ingredients are spent. Named fish use the contest result instead of the
legacy independent hold rolls; ordinary catches keep the quick reckoning.

Work records store typed identity, immutable engine inputs, the skill and stress
at entry, the actual output and the engine digest. Restore validates the setup
and replays the digest. Their separate retention bound is the authored retained
fight count, and replacement preserves the last cooking and fishing record.

A named fish is landed when its bout reaches the calibrated success grade. Both sides
of a bout are played by the engine's work deciders; no controller is asked inside one.

Every head of game is taken in a bout: three stalking profiles (`kind="stalk"`: small
game, deer, boar) list the game they take, and `check-bridge` requires each game of the
world in exactly one. The worker's skill is their stalking reach, a hundred more for each
grade their best tool of game adds and ten for each point of notice, against the game's
wariness, from four hundred (`stalking` rules). A kill under `spoiled-below` (grade 2) was
botched in the taking or the dressing: its meat is spoiled, and its hide and bone are still
had. Stalking bouts are retained as cooking and fishing bouts are, and counted apart.

## 4. A larder and a countryside with personality

Named things, each with one small rule, a place and a time it is found, and often a
look-alike. In the spirit of a Big Apple or a Peeled Chestnut:

| Thing | Its one rule |
|---|---|
| Big Apple | fills twice what an apple does, and takes two places in a pack |
| Peeled Chestnut | needs no kitchen: eaten as it is, anywhere, and a welcome gift |
| Sleepy Pear | whoever eats one sleeps soundly, wherever they lie down |
| Grumble Radish | nobody likes it; it ends a hangover |
| Lantern Berry | glows: a handful lights a dark place for an hour |
| Thunder Plum | found only the morning after a storm; steadies the nerve |
| Giggle Cap | a mushroom that lifts the mood of a table; the Gloom Cap looks just like it |
| Moon Milk | drawn only at night; anything cooked with it comes out a grade gentler |

- **Named foods and the three tiers.** Found raw, a named food feeds as food that keeps (a short
  fed, a modest grade), whatever it fills or needs no kitchen for; cooked, a hearty dish still
  stretches the meal eaten at its table, and the effects (light, sleep, nerve, a hangover) travel
  as the fed condition does. A cooked dish is eaten where it was cooked. See the carry rule in
  [COOKING-OVERHAUL.md](COOKING-OVERHAUL.md).
- **A look-alike is a belief that fails.** A double is a real ingredient with its own name, harmless to the eye of
  one who has not met it. The person who takes it for its twin holds it as harmless (an `ingredient-harm` belief of
  0, held loosely) and acts on that; eaten, raw or in its dish, it sickens or poisons them, and they hold it as
  harmful from then on, spot it at once in the field, leave it out of what they eat, cook or hand on, and may say so,
  so that others hold it too. Nothing else about a double changes: it harms with the condition its `harm=` names
  (a mild sickness, a day's violent one, two days' poison), and heat does not take it out. Raw things that are not
  doubles carry a `raw-risk` instead, cooking removes it, and a few want a step as well (soak, boil, dress) which a
  skilled cook seldom fails. The judgement of every ingredient is in `docs/ingredient-judgement.tsv`. No one may
  poison another: a person who knows a thing harms cannot give, sell, trade, commission, cook it, or put it in a
  home's or a guild's store, and cannot eat a double whose harm sours the whole table (it falls on their company
  where they stand) while anyone of that company is with them; one who does not know can and does, by accident.
  Every such refusal is `NotAllowedHere`.
- **Comfort at the right table.** A dish may soothe a passing nerve response (`soothes` on the dish): eaten at a
  town's table by someone holding that response's mark, it ends it at once and eases ([STRESS.md](STRESS.md) §6.2).
  Someone carrying such a mark eats or cooks the dish that soothes it before any other.
- **Feasts and cook-offs.** A feast day holds a cook-off in every town until the evening (`cook-off judged=` on the
  feast). Anyone holding a cooked serving presents it (`enter-cook-off`), and their recipe is put to the cooking bout,
  their own hand on it, under the eye of the town; a cook holding none cooks the finest dish they can for it. At the
  judging the best entry wins, with two or more (`cook-off-won`), and its cook remembers the dish and presents it again
  at the next; then the feast is cooked by many hands: each entrant keeps one serving and deals the rest at the table
  to those of the town who have none (`feast-shared`). No col changes hands; the prize is the name.
- **Food that remembers.** A meal cooked with someone loved at the table (a spouse, a partner, a friend), or the
  first a cook makes after a boss they fought fell, is one its cook remembers once they eat of it (`meal-shared`,
  `victory-meal`). A person remembers three such meals at most, the newest pushing out the oldest; every other meal
  is only counted. The dish is eaten again for what it remembers: in mourning for the one it was cooked with, when it
  eases as the food of home does, or in a raid again; the first time is told (`meal-recalled`), and the life story
  tells all three.
- **Creatures have tastes.** A boar will leave a fight for a Big Apple. A treat thrown is
  a field tool.
- **The country changes.** Finds and moments keep their hours, weather and days: mushrooms
  after rain, a plum the morning after a storm, milk drawn only at night.
- **Gardens grow while their owners are elsewhere.** A dwelling with the `garden` feature has a plot
  (`floors/<n>/gardens.kdl`), worked by whoever lives there or, where a guild holds the house as its hall,
  by its members; each town with a grocer lets three allotments for a crop's rent. A plot has an area in
  beds and a soil (loam, clay, sand, stony: what share it bears, how it shifts the grade, how many dry days
  it holds water). Grocers sell seed as plain goods; a crop (`garden/crops.kdl`, and the floor's own plants
  in its `gardens.kdl`) is sown in the seasons it allows, the year's four seasons beginning on the feast
  days' marks, and is ripe so many days later, as a batch laid down is. Each day turns on the one weather
  of the day: snow is frost and kills what is not hardy; clear and windy days dry a bed and rain, fog and
  snow wet it, and a crop that goes past its thirst untended dies of drought; four days untended and it
  loses care, and a crop gone below three tenths of its care, or ripe and left a week, is lost to neglect;
  on a wet day blight may take it, more often for poor care, less for a gardener's reach. Tending waters a
  bed and restores care, and counts toward the gardener's way of life. A harvest bears by beds, soil, the
  season it was sown in, care and the gardener's reach, at a grade from plain up by soil, care and skill,
  and a harvest better than plain gives a seed back. Four crops (radish, leek, rye, mint) can bring up the
  look-alike double of their wild find among them: whoever knows it or has the gardening and the eye for
  it pulls it, and keeps it only if a remedy is made of it (the crocus salve and the ergot draught, which a
  knowing mixer can make and nobody can cook into food); anyone else brings it in with the crop, holds it
  to be what it looks like, and learns otherwise as the countryside teaches. `crop-harvested` and
  `crop-lost` are told; `worldlab health` reads the gardens in its `gardens` section.

The countryside now has twelve finds and ten true fares on each built floor,
twelve honest doubles (and four more, on the second, third, fourth and sixth floors, from the poison judgement), and tastes for all twenty-five eligible creatures.
Each find and fare has one typed authored rule. Actual saved weather history,
location and inclusive overnight hours constrain acquisition; identifying a
double reads foraging skill and subjective notice. A double remains its own
item through trade. Cooking one selects its authored unsafe food output, so
ordinary ingredient-group recipes cannot remove its harm. Big Apples consume
two ordinary carrying places. Treats consume one owned serving and can avert
an actual encounter without loot or experience; a hated offering can give the
creature the authored berserk status in the actual battle setup.

The larder card pack authors 36 finds, 30 true fares, 12 doubles and 25 creature
tastes across the three built floors. A find has a real ingredient ID, one rule,
a forage origin, hours and optional weather or preceding weather. Moon Milk is
available at night, Thunder Plum only in the morning after a recorded storm,
and Giggle Cap after rain. Actual daily weather history is bounded to two days
and is saved; a storm is rain following rain or wind.

Foraging filters eligibility before choosing a kind. A plain forage ingredient
may be in season only part of the year (its `season` lines, by the garden
calendar), and out of season it is not there to be found; the named finds keep
no season. A beginner may take a real
double; foraging reach plus the person's notice can distinguish it first.
Both outcomes are chronicled. The actual item remains in the same graded pantry
through gifts, shops, stores and cooking. Each double has a cooked counterpart;
any recipe choosing it produces that harmful counterpart, including ordinary
recipes accepting a food group. Heat cannot erase a double's harm.

The one-rule effects use existing conditions, meals, fatigue, notice, rest,
light and telling. Big Apple takes two pack places per apple and feeds for two
meals; Peeled Chestnut feeds properly uncooked; Grumble Radish ends a hangover;
Sleepy Pear makes a rough night sound. Moon Milk raises an actual making by one
grade at most once, capped at superb. Lantern Berry extends the real light
expiry. A shared Giggle Cap warms its actual company; Gloom Cap leaves that
company worn down. Soft remedial fares use the same Consume act as food.

### Game

The fields hold game: wild animals that flee and do not hunt people, which are stalked
and never fought. Game is not a monster and the Hunter career, `Hunt` and "hunting" in the
code keep meaning fighting monsters; the craft of game is `stalking`, and "hunting" is said
of it only in telling and codex lines. Each floor's `game.kdl` declares two to four game
(29 in the ten floors): a field, the meat a dressed kill gives (`Field Hare`, `Game Bird`,
`Venison` or `Wild Pork`, shared by every game of the kind), the head the place holds
(`stock`), how many come back a day (`regrow`), `wariness`, the units of hide and bone a
kill gives to the bulk stocks tailoring and smithing already burn, and optional hours, sky
and seasons. The seasons are the real calendar's (winter from midwinter, the fourteenth day
of the year; spring from the hundred and fourth; summer from the hundred and ninety-sixth;
autumn from the two hundred and ninetieth): a third of the game is out of its place in some
season, as deer in spring, grouse in summer and quail in winter.

Each place's head is world state. A stalk (`stalk`, one to six hours, in an unsafe field
with game) meets the place's creatures at a third of a hunter's rate; then, for each whole
hour, each stalker of the company draws whether they come on game (a fifth of hours for a
novice to three fifths for a master, raised by notice, times the head left against the
stock), which game (by head), and takes it in its bout. Every kill is one head fewer. At
each day's turn a game in season that stands under a quarter of its stock counts a day
hunted out, and then comes back by `regrow` up to its stock; out of season it neither
comes back nor is taken. A tool of game (`tool kind "game"`: the Wire Snare, the Hunting
Bow, the Boar Spear) adds to the grade, and the game whose meat a tool `opens` (deer,
boar) is taken only by someone holding one.

Game meat is dangerous raw (`violent-sickness`, 400 per mille) until cooked through or
cured. Smoked game is made over a field fire by anyone (plain fare that keeps), game jerky
on a curing rack by a cook, and a spit-roast, a game stew and a roast game are its meals
(`content/larder/game.kdl`). A stalker smokes the take where it was taken once the bag is
full and sells meat, cured game, hide and bone in town; a cook buys none of it from a
shop, since no shop sells game.

`throw-treat` spends exactly one carried serving and leaves an offering for the next
actual matching encounter at that place. A loved treat lets the party leave without a
fight, loot or practice; an offering the creature neither loves nor hates is wasted. A
hated thing, thrown or held in the pantry, drives a creature off or provokes its actual
encounter, by the creature's authored response; the bridge gives an enraged creature the
authored Berserk status. Humanoids and bosses have no tastes. Treats do not tame or
retain animals. Typed chronicle receipts retain the ingredient and, for field offerings,
the creature.

## 5. Picnics and gifts

**A picnic** (`picnic`, a one-hour action) names a vista moment at the host's place, a
serving the host holds at its exact grade, and a friend standing there. It reserves both
people: the friend must be free and in no other company. Completed at the moment's hour,
weather and day, it shares the discovery with whichever of the two lacks it, who is
inspired at the picnic grade, the strongest there is; a `picnic` event is recorded and,
when it was new to either, `moment-shared` warms both. An outing spoiled by the wrong
hour, weather or place, or by someone leaving, still spends the host's food and the
hour. Repeating a picnic cannot farm first-discovery relief, karma or shared warmth. The
host's death releases the friend at once with a spoiled outing.

**A gift** (`give-gift`) is either a graded serving of food, an ingredient or a drink,
or a unique keepsake, given to someone standing in the same place and not walking on. A
giver does not hand on food their own knowledge says harms. The transfer keeps exact
ownership, lots, origin and lore; a keepsake's place lore is told to the recipient and
becomes a journal first for them. Whether a gift pleases is authored per item: a gift
rule names the temperaments (trait thresholds) it welcomes and those it slights, and a
keepsake with no rule is welcome. A welcomed serving warms the pair; a welcomed keepsake
does so only the first time the recipient gets one of that moment; a slight always
cools. `give-keepsake` is the same resolver.

Native choices (naming, picnics, keepsake and food gifts, treats) read only subjective
moment lore, owned item history, local danger and visible friends, and submit the same
acts as any controller. A controller sees its own `WhimsyStatus`: the journal, the
moments it has found with their first finder and name and whether it may name them, its
keepsakes, and its ways of life.

## 6. On the page, and measured

The history's "Small wonders" panel shows each moment first found in the span told, by
day and place, under its given name. A person's sheet lists the dishes tasted, fish
landed and plants gathered and the ways of life they hold; a keepsake's page tells the
moment it was kept from and every hand it passed through. "The kitchen and the line"
shows the retained bouts as a grade-coloured strip per dish or fish, with a tally and a
few best and worst bouts; each mark opens its person's sheet, and the signs read and
mishaps are replayed from engine events. Every whimsy chronicle kind has its sentence in
the telling pack, so life stories tell finds, names, keepsakes, gifts and picnics.

Run metrics (`crates/analysis/src/metrics.rs`, `countryside.rs`) count finds, echoes,
shared finds, names, keepsakes given, ways earned, inspirations by flavour, tellings of
a moment's place, journal firsts, picnics, gifts, cooking and fishing bouts and kept
bouts, and the countryside tallies (`whimsy.named_found`, `whimsy.timed_finds`,
`whimsy.lookalike_mistakes`, `whimsy.lookalikes_spotted`, `whimsy.named_food_consumed`,
`whimsy.treats_taken`, `whimsy.treats_wasted`, `whimsy.creatures_driven_off`,
`whimsy.creatures_enraged`), and what stalking came to (`game.taken`, `game.spoiled`,
`game.places_taken_from`, `game.hunted_out_over_three_days_now` and `_ever`,
`game.longest_hunted_out_days`, `game.stalking_bouts`, `game.stalkers`, `game.stalked`,
`game.meat_sold`, `game.cured_sold`, `game.hide_sold`, `game.earned`, `game.sellers`). Moments a week are reported for the tenth of people with
the most completed travel and the tenth with the least, over each person's actual lived
minutes, and inspiration's share of all stress relief as
`whimsy.inspiration_relief_share_permille`.

The words (moments, keepsakes, the named larder, creatures' tastes, the ways of life, the
phases and tells of a dish and a fish) are authored in floor KDL and codex files; the
larder was first written as content cards (`content/cards/whimsy/`).

## 7. Why it is shaped this way

- **A moment is rare.** A few a week for someone who wanders, almost none for someone
  who never leaves town. The relief is large because it is rare and cannot be repeated
  at the same place, so nobody can farm a view.
- **Only Resolve touches a fight, and only the next one.** Anything more would make a
  walk before a raid a chore everyone must do.
- **Animals as company are left out.** Creatures have tastes and can be bought off or
  distracted with a treat; nothing is kept, tamed or brought along. Too much for what it
  gives.

## Open

- Bouts beyond the kitchen and the line: **the plant** (gathering the delicate or the
  dangerous is a reading: ripe or a day early, the true cap or its look-alike; getting it
  wrong is a remedy that does harm) and **the table** (haggling, a song at a tavern, a
  toast at a feast).
- Rituals beyond picnics and gifts: pressing flowers, stargazing, naming a sword, a boat,
  a cat.
- Whether a human controller plays inside a work bout.
