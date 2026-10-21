# Whimsy: a world that is delightful to live in

Covers the small good things of a life: moments found on a walk and the inspiration they
give, the journal of firsts and the ways of life it earns, work told with the depth of a
fight (cooking, the line, the stalk), the named larder and countryside, game, picnics and
gifts. Code: `crates/sim/src/life/{whimsy,countryside,rituals,garden,game}.rs`,
`crates/model/src/whimsy.rs`, `crates/sim/src/bridge/work.rs`, `crates/battle/src/work.rs`.
Content: `content/rules/world/{whimsy,whimsy-ways,rituals,resolve,garden,stalking}.kdl`,
`content/floors/<n>/{moments,whimsy-larder,game,gardens}.kdl`,
`content/rules/battle/work-{bouts,stalking}.kdl`, `content/rules/telling/whimsy*.kdl`.

Whimsy is **content with one small rule each**, never a system per item, and nothing is only
a bonus: what delights can be known or not, shared or kept, mistaken for something else.

## 1. Moments, and being inspired

A **moment** (`moment` in a floor's `moments.kdl`) is a small discovery made while
unhurried. It names a place, an occasion (`walk`, `forage`, `fish`, `vista`, `evening`),
hours (a range may run past midnight), run days, optionally a weather, a `notice`
threshold, a temperament (a trait at or above a value), a keepsake and whether it is a
song. Day bounds use elapsed simulation days rather than a recurring day of the year, so a
book's annual observance remains descriptive unless another rule models it. Every built
floor authors the same shape: four moments of each flavour.

- **When.** Discovery is checked only when an episode finishes (`complete_whimsy`): travel
  is a walk, foraging and fishing are themselves, a pastime at a vista is a vista, any other
  pastime or hanging out is an evening. Someone hurt in the episode, or who found a moment
  within `cooldown-minutes`, finds nothing. Of the moments that fit place, occasion, hour,
  day, weather, the person's `notice` stat and temperament, an unseen one comes before an
  echo, then the lower ID. One draw decides it through the person chance gateway
  (`chance-draw "moment"`, `RngTag::Moment`): `chance` for a first, `echo-chance` for an
  echo, leaned by karma ([RENOWN.md](RENOWN.md) §3.2). Projections and renderings never draw.
- **Inspired.** The moment's flavour is a graded condition in the mood slot (grade from
  `first-grade`, `echo-grade`, `picnic-grade` in `whimsy.kdl`); one at a time, the newest
  replaces. Both controllers reckon the same stats from them:

  | Flavour | Lifts |
  |---|---|
  | *Wonder* | experience and the learning rate of most skills (the listed modifiers) |
  | *Stillness* | stress fade and rest |
  | *Delight* | warmth gained and persuasion |
  | *Appetite* | cooking reach, reading in the retained contest, meal duration, a meal's enjoyed savour |
  | *Craft* | reach for smithing, tailoring, carpentry, cooking, mixing |
  | *Resolve* | the next fight's opening |

  Durations are in each `inspired-*` condition. Resolve carries no standing modifier: the
  bridge starts the next fight with the fighter heartened ([TEMPO.md](TEMPO.md) §4.2) and
  the completed fight spends it. A fight waiting on a human's choice keeps it; a preview
  spends nothing.
- **A large relief** ([STRESS.md](STRESS.md) §6.2). `moment-found` and `moment-echo` ease
  their finder (`ease` on the chronicle kind), never more than the stress held; the event
  records the amount eased. Each day Stillness adds exactly its extra fade (none while
  mourning, a craving or harm done holds stress from fading), and a keepsake carried or on
  a home shelf comforts by `keepsake-comfort` once however many are held. All of it is
  recorded under the `inspiration` stress cause.
- **The world notices.** The kinds carry `karma` lines: a first find and a shared one
  raise karma, echoes add none ([RENOWN.md](RENOWN.md) §3.1).
- **Company.** When a first find happens on a shared episode, every companion who is
  alive, at the place, unhurt, off cooldown and new to the moment finds it too;
  `moment-shared` warms both. Standing nearby is not company.
- **A moment is a fact.** Each find gives its finder an observed, fallible `moment-place`
  belief that travels like any other; hearing it never puts the moment in a journal.
- **Keepsakes.** A first find of a moment with a keepsake leaves a unique item, if the
  finder holds fewer than 16 unique items and has a free pack place; otherwise a pack-full
  event is recorded and the find still counts. The keepsake keeps its finder as author and
  the place lore through stowing, inheritance and gifts.
- **Naming.** The first finder may name a moment once (`name-moment`): 1 to 64
  characters, no surrounding whitespace or control characters.

## 2. The journal, and ways of life

Each person keeps a **journal** of firsts: a sorted typed set, each held once with its day.
Firsts are moments, keepsakes, songs (moments marked as songs), dishes tasted, fish landed,
plants gathered and places stood in (every completed episode notes its place). Its size is
bounded by what is authored.

Ways of life are lifestyle traits (`whimsy-ways.kdl`, reckoned by `reckon_ways`) at levels 1
to 5 with small standing gifts. Breadth counts; repetition does not. Each way has `first`
(firsts for level 1), `step` (firsts per further level) and `fade-days`: every `fade-days`
without a new relevant first takes a level, recorded as `way-earned` or `way-lost`.

| Way | Counts | Gifts |
|---|---|---|
| **Cultured** | every first, across at least `cultured_domains` kinds (calibration) | learns faster, warms faster, steadier nerve |
| **Naturalist** | plants and fish | notices more, forages better, searches better, reads a fight sooner |
| **Gourmand** | dishes | a meal does more for them |
| **Rambler** | places and moments | notices more, tires less |
| **Collector** | keepsakes | stress fades faster, remembers more |

## 3. Everyday work with the depth of a fight

The battle engine also runs a **bout** where the other side is not a creature: techniques
with a wind-up and a recovery, tells a trained eye reads sooner, gauges that are spent and
built, and a telling written from the log. Work profiles are `work-bout` entries in
`content/rules/battle/{work-bouts,work-stalking}.kdl`; `a2-cardinal check-bridge` ties them
to the world's dishes, fish and game.

- **Cooking.** The dish is the opponent, with phases, tells (the oil shimmers) and persistent
  mishaps (scorched, split, flat). The cook has timed techniques (fold, baste, rest, season
  to taste) and gauges (heat, moisture, patience). The grade is how the bout came out, not a
  roll. Cooking keeps each person's first completed attempt and every commission; repeat
  ordinary work keeps its quick reckoning. The grade is capped by craft and ingredient
  limits; an authored Moon Milk input can raise it once, to superb at most. Output capacity
  is checked at the actual grade before payment and before ingredients are spent.
- **The line.** Each catchable named fish fights with runs, dives and sulks; the angler gives
  line, strikes and turns it. A named fish is landed when its bout reaches
  `rare_fish_success_grade`; named fish absent from every catch table are lore only, and
  ordinary catches keep the quick reckoning.
- **The stalk.** Game never fights back: it notices, startles and runs. Reading a sign late
  leaves the kill bolted, winded or tainted. Every head of game is taken in a bout; the
  three stalking profiles (small game, deer, boar) list the game they take, and
  `check-bridge` requires each game in exactly one. Reach, tool and notice terms
  and the bag size are the `stalking` rules; a kill under `spoiled-below` has spoiled meat,
  with hide and bone still had.

Both sides of a bout are played by the engine's work deciders; no controller is asked
inside one. Work pressure moves morale and the signed tide but never injures the worker or
adds carried stress. Work
records store typed identity, immutable engine inputs, the skill and stress at entry, the
actual output and the engine digest; restore validates the setup and replays the digest.
Retention is bounded by the authored retained fight count (`retained_fights`), and
a replacement always leaves at least one record of each kind.

## 4. A larder and a countryside with personality

Named things have a place and a time they are found, and often a look-alike. A wild find may
also have a small effect; `fare-rule` gives that effect to a true fare, and `find` may describe
a wild find without one. The rule set is `SmallRuleKind` in
`crates/content/src/whimsy.rs`. Every built floor authors its own finds and fares in
`whimsy-larder.kdl`; the list lives there. A Big Apple fills twice an apple and takes two
pack places, a Thunder Plum is found only the morning after a storm, a Sleepy Pear makes any
bed sound, Moon Milk is drawn only at night and lowers a cooked dish a grade.

- **Where and when.** Location, hours, weather and preceding weather (`after`) limit what
  is found (`countryside_forageable`). The sim keeps the last two days of actual weather; a
  storm is rain following rain or wind, never a separate weather. Foraging filters
  eligibility before choosing a kind; a plain forage ingredient with `season` lines is
  absent out of season, while named finds keep none.
- **Named foods.** Found raw, a named food feeds as food that keeps; cooked, a hearty dish
  still stretches the meal at its table and its effects travel as the fed condition does
  (the carry rule is in [COOKING.md](COOKING.md)).
- **A look-alike is a belief that fails.** A double is a real ingredient with its own name.
  Foraging reach plus notice against the double's `difficulty` tells it apart; someone who
  knows its harm spots it at once. Otherwise a draw against its `chance` makes them take it
  for its twin, and they hold it harmless (an `ingredient-harm` belief of 0, held loosely)
  and act on that. Eaten, raw or in its cooked counterpart, it harms them (the condition its
  `harm=` names); they then hold it harmful, spot it, leave it out of what they eat, cook or
  hand on, and may tell others. Heat never takes a double's harm out, and any recipe that
  picks one yields the harmful counterpart. Raw things that are not doubles carry a
  `raw-risk` that cooking removes. Every ingredient's judgement is in
  `docs/ingredient-judgement.tsv`.
  No one may poison another knowingly: a person who knows a thing harms cannot give, sell,
  trade, commission or cook it, or put it in a home's or guild's store, and cannot eat a
  double whose harm would fall on their company; each refusal is `Failure::HarmfulFood`
  (`refuse_harmful_food`, `refuse_harm_to_company`). Someone who does not know can, by
  accident.
- **Comfort at the right table.** A dish with `soothes` eaten at a town's table by someone
  holding that nerve mark ends it at once and eases ([STRESS.md](STRESS.md) §6.2).
- **Feasts and cook-offs.** A feast day with `cook-off judged=` holds a cook-off in every
  town until the evening (`calendar.kdl`, `crates/sim/src/life/larder/feast.rs`). Anyone
  holding a cooked serving presents it (`enter-cook-off`); a cook with none cooks their finest.
  At judging the best bout grade wins with two or more entrants (`cook-off-won`); then each
  entrant keeps one serving and deals the rest to townsfolk with none (`feast-shared`). No col
  changes hands.
- **Food that remembers.** A meal cooked with someone loved at the table, or the first a cook
  makes after a boss they fought fell, is remembered once eaten (`meal-shared`,
  `victory-meal`). A person remembers `MAX_REMEMBERED` such meals, the newest pushing out the
  oldest. Eating one again in mourning for the one it was cooked with, or in a raid, eases as
  the food of home does; the first time is told (`meal-recalled`).
- **Creatures have tastes.** `creature-taste` names what a creature loves and hates and
  what it does (leaves the fight, stops to eat, is driven off, is enraged). `throw-treat`
  spends one carried serving and leaves an offering for the next matching encounter at that
  place: a loved one lets the party leave without a fight, loot or practice; an indifferent
  one is wasted; a hated one, thrown or held in the pantry, drives the creature off or
  provokes the encounter, and the bridge gives an enraged creature the authored Berserk
  status. Nothing is tamed or kept.
- **Gardens grow while their owners are elsewhere.** A dwelling with the `garden` feature
  has a plot (`floors/<n>/gardens.kdl`) worked by whoever lives there, or by a guild's
  members where it holds the house as its hall; towns also let allotments for a crop's rent.
  Soil, seasons, drought, frost, blight, neglect and harvest grade are the `garden` and `soil`
  rules (`garden.kdl`) and crops (`content/garden/crops.kdl`). Tending counts toward the
  gardener's way of life. A few crops can bring up the look-alike double of their wild find:
  whoever knows it, or has the gardening and eye for it, pulls it and keeps it only for a
  remedy; anyone else brings it in with the crop. `crop-harvested` and `crop-lost` are told;
  `worldlab health` reports gardens.

Tastes and doubles are authored per floor in the same file. A double stays its own item
through gifts, trade and stores. Soft remedial fares use the same Consume act as food.

### Game

The fields hold game: wild animals that flee and do not hunt people, stalked and never
fought. Game is not a monster, and the Hunter career, `Hunt` and "hunting" in the code keep
meaning fighting monsters; the craft of game is `stalking` (the verb `stalk`). Each floor's
`game.kdl` declares two to four `game`: a field, the meat a dressed kill gives (shared by
every game of the kind), the head the place holds (`stock`), daily `regrow`, `wariness`,
the hide and bone a kill gives to the bulk stocks tailoring and smithing already burn, and
optional hours, sky and seasons. Season boundaries are the garden calendar's.

The place's head is world state. A stalk (one to six hours, in an unsafe field with game)
meets the place's creatures at the `encounters` share of a hunter's rate; then, for each
whole hour, each stalker draws whether they come on game (`find-at-novice` to
`find-at-master`, raised by notice, scaled by the head left against the stock), which game
(by head), and takes it in its bout. Each kill is one head fewer. At each day's turn a game in
season under `hunted-out` of its stock counts a day hunted out, then comes back by `regrow`;
out of season it neither returns nor is taken. A tool of game (`tool kind "game"`) adds to
the grade, and game whose meat a tool `opens` is taken only by someone holding one.

Game meat is dangerous raw (`raw-risk`) until cooked through or cured. Smoking, jerky and
game meals are in `content/larder/game.kdl`. A stalker smokes the take where it was taken
once the bag is full and sells meat, cured game, hide and bone in town; no shop sells game.

## 5. Picnics and gifts

**A picnic** (`picnic`, a one-hour action, `complete_picnic`) names a vista moment at the
host's place, a serving the host holds at its exact grade, and a friend standing there. It
reserves both people: the friend must be free and in no other company. Completed at the
moment's hour, weather and day, it shares the discovery with whichever lacks it, who is
inspired at `picnic-grade`; a `picnic` event is recorded and, when it was new to either,
`moment-shared` warms both. A picnic spoiled by the wrong hour, weather or place, or by
someone leaving, still spends the food and the hour. Repeating a picnic cannot farm
first-discovery relief, karma or warmth. The host's death releases the friend at once.

**A gift** (`give-gift`; `give-keepsake` is the same resolver) is a graded serving, an
ingredient, a drink or a unique keepsake, given to someone standing in the same place and
not walking on. The transfer keeps exact ownership, lots, origin and lore; a keepsake's
place lore is told to the recipient and becomes a journal first. It fails with `NoRoom`
before ownership changes if the recipient cannot hold it. Whether a gift pleases is a
per-item `gift-rule`: temperaments (trait thresholds) it welcomes and those it slights; a
keepsake with no rule is welcome. A welcomed serving warms the pair; a welcomed keepsake does
so only the first time the recipient gets one of that moment; a slight always cools.

Native choices (naming, picnics, gifts, treats) read only the subjective view and submit
the same acts as any controller. A controller sees `WhimsyStatus`: journal, found moments
(first finder, name, whether it may name them), keepsakes and ways of life.

## 6. On the page, and measured

The history's "Small wonders" panel (`crates/worldlab/src/report/whimsy.rs`) lists each
moment first found in the span told, under its given name. The Records destination's kitchen
(`report/records.rs`) shows retained bouts as a histogram of grades and a bar per dish or fish, read from engine events.
Every whimsy chronicle kind has a telling sentence, so life stories tell finds, names,
keepsakes, gifts and picnics.

Run metrics (`whimsy.*`, `game.*`) are in `crates/analysis/src/metrics.rs` and
`countryside.rs`.

## 7. Why it is shaped this way

- **A moment is rare**, so its relief can be large; it cannot be repeated at the same
  place, so nobody farms a view.
- **Only Resolve touches a fight, and only the next one.** More would make a walk before a
  raid a chore everyone must do.
- **Animals as company are left out.** Creatures have tastes; nothing is kept or tamed.

## Open

- Bouts beyond the kitchen, the line and the stalk: **the plant** (gathering the delicate or
  dangerous is a reading: ripe or a day early, the true cap or its look-alike) and **the
  table** (haggling, a song at a tavern, a toast at a feast).
- Rituals beyond picnics and gifts: pressing flowers, stargazing, naming a sword, a boat, a
  cat.
- Whether a human controller plays inside a work bout.
