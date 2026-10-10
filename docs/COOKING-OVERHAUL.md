# Cooking and provisioning: how the world eats

This note describes what the cooking system is and why its rules are shaped as they are.
Numbers live in content and `crates/base/src/calibration.rs`; the note names the constant
and does not copy its value. Marker bands are in [BALANCE-MARKERS.md](BALANCE-MARKERS.md)
(Cooking and provisioning). How agents choose is in [agents.md](agents.md) §5.

"Person" means any person in the simulation, heuristic or external. Every act below is
open to both through the same `Turn` and `Act` types, and no rule asks whether a person is
human. Paths under `life/`, `bridge/` and `guild_works.rs` are in `crates/sim/src/`.

## 1. The model

- Three tiers of food: raw ingredient, food that keeps, cooked meal (§3). A cooked meal
  belongs to a **sitting** at a table and is lost with it; what travels is the `well-fed`
  condition and food that keeps (§4).
- Shops sell raw ingredients, seeds, fuel, station access and drinks, never a dish or food that
  keeps (§2). Anyone with the makings and a fire makes **plain fare**; a slotted cooking skill
  gives finer dishes and a skill that grows (§5).
- Meals reach people from their own pot, a host's table, a guild hall, a **counter** (house,
  stall or bar), a soup kitchen or a cook-off feast (§8). Gatherers supply the better
  ingredients (§7).
- Some ingredients harm raw or unprepared, and look-alike doubles harm even cooked. Harm is
  learned, never announced, and no ordinary act may deliver food the actor knows harms (§6).

## 2. Rules that bind

| Rule | Why | Enforced by |
|---|---|---|
| No shop stocks a cooked dish or food that keeps. No drop, boss part, quest or errand reward, or table of item origins (drop, boss, quest, chest, find) yields a dish. The one exception is a `genuine` favourite found in a chest. | Shops that sell meals at a few col make cooking pointless. A guard on the compiled tables, not on files, stops a later overlay, card import or floor reopening the door. | `crates/cardinal/src/origins.rs` (any `ItemKind::Food` in a stock is refused); the battle bridge check refuses a boss part that yields a dish |
| Food that keeps is made by cooks only. | Keeps "shops sell raw only" free of exceptions. Adventurers depend on a cook or cook their own plain fare. | Same guard |
| No unplayed "inn cook". | It is a shop meal by another name. The cold start is solved by plain fare and street stalls. | Design |
| Raw < food that keeps < cooked meal is a **feeding-quality** ordering (how long it feeds, the best grade it reaches, what it does besides filling), not a price ordering. | A global price ranking would force a rare ingredient to cost less than porridge. | Property test in `life/larder/provisions.rs` over the authored content |
| A cooked serving exists only inside its holder's open sitting (§4). | A meal carried round the world makes the table nothing. Binding it to a checkable sitting makes the rule an invariant, not a habit. | `validate_sittings` in `validate_life` |
| Plain fare needs no slotted skill, and an unslotted cook learns nothing from it. | Most meals cannot be cooked by their eaters while the craft needs one of a few skill slots; yet unslotted practice grants nothing, so a slot still buys skill. | `plan_work` in `life/crafting.rs`; `can_follow` in `crates/model/src/craft.rs` |
| No person delivers food their own knowledge says harms, by any ordinary act; nobody may poison another. | Poison is an accident of ignorance or a bad cook, never a verb. | `World::refuse_harmful_food` (§6) |
| Drinks follow none of the food rules. | They keep well. | `cooked_dish` excludes drinks |
| Apprenticeship names no craft. | Proved by adopting it for smithing beside cooking. | `life/making/apprenticeship.rs` |
| The skill of taking game is `stalking` (verb `stalk`, career Stalker), never "hunting". | "Hunting", `could_hunt`, `Hunt` and the Hunter career already mean fighting monsters. One name per concept. | Naming |

## 3. The three tiers

| Tier | Representation | Made by | Travels | Feeds |
|---|---|---|---|---|
| Raw ingredient | `ItemKind::Ingredient` | found, caught, killed, grown, or bought plain | yes | stops hunger only: the `raw` condition (`peckish`), no savour. A hazard may strike instead (§6). |
| Food that keeps | `ItemKind::Food` with `dish ... keeps #true` (hardtack, rusks, rice and bean cakes, cured and smoked game) | a cook, or anyone for plain recipes | yes | the fed condition for `ration-fed` of a meal's length, at no better than `ration-grade`, savour scaled by `ration-savour` (`fare.kdl`) |
| Cooked meal | `ItemKind::Food`, neither `keeps` nor `genuine`: `Content::cooked_dish` | a cook, or anyone for plain fare, at a kitchen or campfire | no, only at its sitting | the full `well-fed` at the dish's grade, with savour and the dish's benefits |

- Food that keeps is a dish flag, not an `ItemKind`: a new kind touches every `ItemKind`
  match, the ledger, icons and codex for nothing the flag does not do.
- **Epic favourites** (`genuine` dishes, `content/larder/favourites.kdl`) are cooked food that
  may be carried: found once, eaten once. They are the only cooked food any loot gives. For the
  person whose comfort food one is, eaten at `comfort-grade` or better, it does
  `favourite-multiple` times a meal. A chest holds one with chance `favourite-odds`.
- Raw food keeps as long as the ingredient; there is no spoilage timer.
- `well-fed` is graded and lasts the minutes `conditions.kdl` gives; it ends in `peckish`, then
  `hungry`. Shops sell at `shop-grade`; a tavern's own dish and drink are `house-grade`.
- Named wild foods (`consume_named_food`, `life/countryside.rs`) cannot go round the tiers: a
  raw find with `fills-more` or `no-kitchen` feeds as food that keeps, for one meal; a cooked
  `fills-more` dish still stretches the meal eaten at its table; a cooked `no-kitchen` dish is
  one meal; a double's harm survives cooking; other effects (light, a table's mood, a loosened
  tongue, a lifted hangover, a settled stomach, eased homesickness) apply as before and travel
  like the fed condition.

## 4. The carry rule: sittings

State: `Larder.sitting: Option<Sitting { at, day, memory }>` (`life/sitting.rs`).

- A **cooked serving** is a pantry stack of a cooked dish. `add_graded` refuses one where the
  pack's `seat` rules name no table, and otherwise opens or refreshes the holder's sitting at
  their place and day. Seats (`fare.kdl`): a town, a home (a dwelling's location), and the wild
  (any non-town place: the open fire). The last cooked serving leaving the pantry closes the
  sitting. The binding sits on the pantry, not a venue ledger, so cooking, buying, gifts and
  trade are caught at one funnel.
- A sitting ends, and every cooked serving still held is discarded (`Tally.wasted`), when the
  holder or anyone in their group starts an action that leaves the table
  (`World::leaves_the_table`: `Travel`, `Rest`, `RestToHeal`, `Hunt`, `Explore`, `FightBoss`,
  `Forage`, `Fish`, `Stalk`), when travel lands, at the day's turn, and at death (no heir
  receives a serving). Waiting, making, talk and care are done at the table.
- The legal acts of a sitting are eating and handing a serving to someone alive at the same
  place with a seat: a gift, hosting, an order, a hall pot, an exchange or commission that
  settles with both at the table (`cooked_hand_over_ok`). Dwelling and guild stores refuse
  cooked goods (`refuse_cooked_in_store`).
- `validate_sittings`: every cooked serving is held by a living person whose open sitting is
  today (or yesterday at the first minute), at the place they stand, which has a seat; no
  sitting exists without servings; no store holds one. A property test runs cooking, eating,
  trade, travel and sleep over several seeds.
- `reserve-meals` counts food that keeps and ingredients safe raw, never cooked servings.

## 5. Cooking

- **Who may make what.** `plan_work` uses the recipe's craft proficiency when the craft is
  slotted. Otherwise a recipe that is **plain fare** (`Content::plain_fare`) or handed down by
  family (§11) is made at proficiency 0. Plain fare is derived, not flagged: a food (not
  `genuine`) made at a kitchen or campfire, standing no days, of tier common or below, no
  harder than `plain-difficulty`, and the craft's own trade (no book teaches it); so a book or a
  harder recipe is never plain by accident. Only a slotted craft grows (`grow_craft`).
- **Stations** (`crafting.kdl`). `kitchen` at a town (the town's `kitchen-fee` an hour);
  `campfire` anywhere not a town (free; a town's kitchen serves as a campfire there);
  `curing-rack` at a town; `still` and `cellar` at a brewhouse. A dwelling's `kitchen`,
  `cellar`, `still` and `curing-rack` features give its household that station.
- **Grade** (`work_grade`). The craft's reach grade, held to at most `input-bonus` above the
  main ingredient's grade, then capped by the kitchen, then shifted by a town's cellar
  character for drinks. `kitchen_cap`: campfire < public kitchen < a home's or guild hall's
  kitchen < a restaurant's (the keeper of a house cooking in the home they keep, and work done
  across a counter): `campfire-cap`, `public-kitchen-cap`, `home-kitchen-cap` in
  `crafting.kdl`, `restaurant-kitchen-cap` in `counters.kdl`. Shop ingredients are plain grade,
  so fine dishes need a catch, a kill, a harvest or a find.
- **Bout.** A cook's first attempt at each recipe, and every commissioned piece, is a work bout
  on the battle engine (`Kind::Cooking`, `bridge/work.rs`); its grade caps the result.
  The bridge check requires exactly one default cooking profile.
- **Yield and price.** A recipe yields `quantity` times its `servings`; plain pots serve a
  table. A keeper prices a meal from its makings and kitchen hours plus `markup` (§8). Kitchen
  fees are a sink (`MoneySink::Station`).

## 6. Ingredients, hazards and look-alikes

- **Judgement.** Every ingredient and fish is judged safe raw, poisonous raw, or dangerous
  unless prepared, with a reason: [ingredient-judgement.tsv](ingredient-judgement.tsv). A test
  (`life/larder/hazards.rs`) requires each to appear once, the content to agree with each
  verdict, the codex to give the reason of every non-safe one, and most to be safe raw.
- **Hazard.** `Content.hazards`, keyed by item so a fish carries one like any ingredient:
  `raw-risk "<condition>" chance=N` (no chance means `raw-risk` in `fare.kdl`), optionally
  `prepare "soak|boil|dress"`. Conditions: `food-poisoned`, `violent-sickness`, `poisoning`; the
  last two have no meal slot, so a meal eaten ill feeds and does not cure. Eaten raw, an
  ingredient strikes with its chance, otherwise only stops hunger. A hazard with no step is
  removed by cooking alone.
- **Preparation.** An ingredient that needs a step is cooked only in a recipe that performs it
  (`Content.recipe_steps`, `step "..."`, `Content::sound_in`). Cardinal refuses a food or drink
  recipe that names such an ingredient without its step, and a step that prepares nothing. Each
  prepared ingredient fails with the hazard's chance scaled by the share of the cook's craft
  that does not reach, so a master never fails (`preparation_slips`).
- **Bad servings.** When the step fails for a cooked dish, the pot looks sound and every
  serving is bad (`Larder.bad`, `life/bad_servings.rs`): it carries the hazard's condition and its
  cook as server, passes with the serving from hand to hand, is eaten first, and is shown to
  nobody. For food that keeps and for drink, the batch is spoiled at the making and the cook
  sickened.
- **Doubles.** A double is a real ingredient with its own item, cooked dish, recipe and codex
  line (a countryside find with `lookalike`). `identify_find` and a garden's `stray` swap it for
  its twin unless the finder knows it or reach plus `Notice` beats its difficulty. The pantry
  shows the double under its own name, so the error is an error of belief.
- **The belief.** Fact `ingredient-harm` (an item; 1 = eating it harms). Taking a double for its
  twin records 0 at the lowest confidence a belief can have; being made ill by it records 1 at
  full confidence; trusted telling spreads it. Held, it is acted on: the finder spots the
  double, a hungry person does not eat it as a safe supper, a cook neither cooks with it nor
  makes a food recipe naming it (`avoided_kinds`), and nobody hands it on. A remedy may use a
  double knowingly; only recipes made to be eaten or drunk are refused. Masking the double as
  its twin in the observation was rejected: it would touch every act that names a kind.
- **No poison by ordinary act.** `refuse_harmful_food(giver, kind)` returns
  `Failure::HarmfulFood` when the actor's own `knows_harm` marks the food. It guards gifts,
  exchanges (proposal and settlement), hosting, counter menus and orders, the hall pot, cook-off
  entries, stowing in a home or group store, and cooking. `refuse_harm_to_company` refuses a
  knowing eater a double whose harm sours the whole table while company stands with them. The
  same act by someone who does not know goes ahead; that is the accident. A raw ingredient with
  a hazard is not covered: everyone knows it wants cooking.

## 7. Gathering

- **Shops** stock plain-grade raw ingredients, seeds, fuel and station access. Out of its
  seasons an ingredient costs `out-of-season` per mille of its price (`World::shelf_price`).
- **Fishing and foraging** feed the cooks; a catch or find is the best supply of good
  ingredients. Foraging finds and their doubles are in the countryside rules.
- **Seasons.** One calendar, `Content::season` from `garden.kdl` (`season "..." from=`, days of
  the year; a run starts in winter). An ingredient with `season` lines is in season only then
  (`Content.in_season`; naming all four is refused). Out of season it is dearer and the
  countryside does not yield it; game and crops keep their own season lines. Menus follow shelf
  prices, so they change with the year; there is no menu rule.
- **Game** (`floors/<n>/game.kdl`, `life/game.rs`, `stalking.kdl`). Game is not a monster: it
  flees and never fights. A `game` names its place, a `meat` ingredient (food group `game`, with
  a raw hazard; several game may share one meat), `stock`, `regrow`, `wariness`, `hide`, `bone`,
  and optional hours, weather and seasons. `World.game` holds a `GameStock` per game: a game
  under `hunted-out` of its stock at the day's turn counts a low day, and one in season
  regrows. The verb `stalk` (1 to 6 hours, in an unsafe field that has game) draws each hour
  whether the stalker comes on game (`RngTag::Stalking`); a find is a bout on the battle engine
  (`Kind::Stalk`) whose grade is the kill's, and a grade under `spoiled-below` spoils the meat
  (hide and bone are still had). Each kill takes one head. The bridge check
  (`crates/release/src/links.rs`) requires every game to be in exactly one `kind="stalk"` bout.
- **Gardens** (`garden.kdl`, `content/garden/`, `floors/<n>/gardens.kdl`, `life/garden.rs`). A
  plot belongs to a dwelling with a `garden` feature (its tenant, or a member of the guild whose
  hall it is) or is a town allotment rented per crop. One verb, `garden(plot, work)`: `sow(seed)`,
  `tend`, `harvest`. Sowing sets a ready day as a batch does, so no second scheduler exists.
  `day_garden` reads the day's one weather draw: frost kills a non-hardy crop, dryness past the
  crop's thirst plus the soil's hold is drought, neglect lowers care until the crop is lost, and
  blight comes on wet days (`RngTag::Garden`). Yield and grade come from soil, season share, care
  and reach; a crop's `stray` double may come up among it. A dead owner's crop passes to an heir
  who can work the plot. No career takes the gardening skill, so it costs no career its slot.

## 8. Where meals are eaten and served

- **Hosting.** `Proposal::Meal { dish, at, window }`: a person at a seat holding a cooked serving
  offers it to someone alive at the same place. Acceptance serves it at once across the table
  (`serve_across_table`) and the guest eats it there; it is told `hosted-meal` (`meal-returned`
  where the host owed one). The host's tie takes `hosted-meal`, the guest's the warmer
  `hosted-me`. Rejected: an exchange of a dish for nothing (no chronicle, no relationship
  effect), and an invitation made before cooking (a broken promise whenever a host leaves).
- **Guild hall.** The `Mess` work serves members at the hall who have not eaten today or whose
  meal has worn off, first from a member's pot cooked for the table, then from the common
  store's food that keeps (`daily_guild_halls`). A lit `soup-kitchen` work then lays places (its
  `effect`) for outsiders whose meal is worn off and who are in want (below `alms-below` col, the
  poorest first, a pot before the store) when a member is at the hall to serve; on a cold day
  (the garden rules' `frost` weather) it feeds anyone. Given meals are told `meal-given` and
  earn the deed `fed-the-hungry`.
- **Counters** (`life/counter.rs`, `counters.kdl`). One counter per person, of kind `house` (in
  the keeper's own home, which has `kitchen` and `shopfront` features, in a safe town or
  village), `stall` (anywhere in a town; `stall-fee` a day to the town at opening and each
  midnight; menu capped at `stall-price` and `stall-grade`) or `bar` (the town's tavern counter,
  for a mixer). Cookshops (`floors/<1..3>/cookshops.kdl`) are cheap homes with both features.
  - Acts: `open-counter {kind, menu}`, `post-menu`, `close-counter`; the action `keep-counter
    {hours}` (1 to 6); the diner's act `order {keeper, kind, grade}`. A menu has at most
    `menu-lines` lines. Food lines are cooked dishes; drink lines are for a bar, or a house whose
    keeper mixes. A line the keeper knows harms is refused.
  - **Labour.** The keeper alone serves, and only during their `keep-counter` episode at the
    place, which gives the shift `ceil(minutes * diners-per-hour / 60)` places; each order takes
    one. "Open" means a shift under way, kept up by a person. Capacity is labour spent.
  - **Stock** is the keeper's own pantry: dishes cooked at the place, bound to their sitting, and
    drinks. Restaurants cook ahead; there is no cook-to-order queue or refund.
  - **Order** is one act: payment on the spot (a transfer, not a sink); the serving passes to the
    diner and is eaten or drunk at once. Nothing ordered is held. For the last portion the first
    turn the world applies wins; the other is refused and pays nothing (`missing-items`, or
    `target-unavailable` when the shift is out). A drink the keeper does not hold that is
    **mixed to order** (`Content::mixed_to_order`: mixing craft, made at once, no cask, at a
    kitchen) is mixed in the act at the grade their hand would make it, spending places by its
    minutes. A drink may be an ingredient only of such a drink.
  - **Closure** (`counter-closed`, with a reason: keeper, left, died, lost home, unpaid) when the
    keeper closes it, travels from it or is found away at midnight, dies, loses the home a house
    stands in, or cannot pay a stall's day. No stock or shift outlives the keeper.
  - **Reputation is held, not read from the world** (`served_meal_eaten`, shared by counters,
    tables and hall pots; `life/{served,houses}.rs`, `rules/world/tables.kdl`). A serving at
    `fine-grade` or better is a remembered meal (`counter-meal`, relation `fed-me`). A dish served
    another at `signature-grade` or better, doing no harm, is praise; at `signature-praise` the
    cook's name is on it (`Larder.signature`, fact `signature-dish`). With the shipped values a
    stall's cap is below `signature-grade`, so a stall earns no name. Orders count as visits
    (`Larder.houses`); at `regular-visits` the diner is a regular, the keeper learns their comfort
    dish (`home-dish` belief), and serving it is "the usual". A meal that harms its diner makes
    the house one they leave (`bad-meal` memory and the `served-bad-meal` deed).
  - **Critics.** `review {keeper}` posts a rating of the last counter meal (within `review-days`,
    once per meal) on the notice board of the town where the reviewer stands. Stars at or above
    `praise-stars` give the keeper the deed `well-reviewed`, at or below `pan-stars`
    `ill-reviewed`; gossip carries deeds. A board entry stands `review-stands` days.
  - **Charity.** A keeper may post leftovers at price 0 in the evening. Given away or lost are
    the only fates of an uneaten cooked serving.
  - **Orders for ingredients.** A keeper's want is an ordinary exchange agreed before the thing
    exists (`is_order`, `crates/sim/src/social.rs`), not a board: it awaits a graded gathered ingredient
    (`Content::gathered`: fish, a find, game, produce) the recipient does not hold, met at the
    asked grade or better, paid when both stand at the counter in the window. Unmet, it breaks
    for want of goods with no broken-word deed. Settled, it is told `ingredient-brought`.

## 9. Drinks, bars, breweries, taverns

- **Drinks** (`content/larder/drinks.kdl`) are mixing recipes; some stand for `batch-days`, some
  need a cask, and `strength` drives alcohol (`fare.kdl`).
- **Bars.** A bar is the town's tavern given a counter and a mixer, not a new kind of place
  (`bar.kdl`). It posts at most `rumour-lines` pieces of news for sale (`post-rumours`,
  `buy-rumour`; the buyer learns the fact only once paid), its keeper makes songs of deeds
  (`make-song`) that everyone at a session hears at once, and an order is a word with the
  bartender: a regular may let a secret slip and the bartender passes on what they heard.
- **Breweries** (`brewing.kdl`, `life/crafting.rs`). A drink laid down to stand is a `Batch
  { reach, cask, vintage }`. `RecipeDef::brings_cask` (needs a cask and is made at once) is the
  one rule for when the maker brings a cask; a standing batch uses a carried cask, else a home
  or guild cellar's own, else a cask the brewhouse lets for `cask-hire` a day. A cask is drawn
  off by the cup (`cask-cups` per unit made). A cask batch opened may have gone wrong: bad cask
  (lost, an own cask destroyed), soured (lost, cask back) or stuck (grade 1, half the cups),
  each chance scaled by `Batch.reach`, so a master loses none. A drink that does not age keeps
  `keeps-days`, then goes flat. A drink that `ages` is a **vintage**: `vintage-laid` names it by
  the weather and day it was laid, its cups are followed as a lot so that a sale tells it,
  `age-cap` bounds how far age improves it, and an heir of a standing batch is told
  `batch-inherited`. A town's `cellar` block shifts the grade of named drink kinds
  (`Content::cellar_character`).
- **Taverns** (`life/tavern.rs`; constants in `calibration.rs`). One `Tavern` per town: keeper,
  rent paid through a day, `takings`, `standing`, `regulars`, `credit`, `guild`. A keeper pays
  the town a week's rent and loses the house, or gives it up after short weeks. Standing moves
  with each session's crowd and keeper and is seen as a `tavern-standing` belief that gossip
  carries. A tavern with `rooms` is the town's inn while its keeper is in town: beds pay the
  keeper, up to its rooms. The keeper lists trusted regulars who may `run-tab`; the tab is an
  ordinary `Pay` commitment, so it has deadlines, memories and the broken-word deed. House
  events are pastimes with `house_night` or `gathering` (`pastime-tastes.kdl`), held only when
  the keeper sits in. A keeper in a guild may give the house to it; a house of no guild is
  neutral ground.

## 10. Apprenticeship

`life/making/apprenticeship.rs`; `World.apprenticeships` of `Term { term, master, apprentice,
skill, fee, began, ends, at, lessons, last_lesson_day }`.

- A master with the skill slotted proposes `Proposal::Apprenticeship { skill, fee, days, at,
  window }`. A person is master in at most one term and apprentice in at most one. The term opens
  when both are at the place and the apprentice has the skill slotted.
- A **lesson** is given when the master finishes a piece of work in the term's skill with the
  apprentice at hand, at most once a day. The apprentice pays `fee`, gains
  `apprentice-lesson-gain` (bounded by the work tier's training ceiling and the master's own
  proficiency), learns the recipe if a book teaches it, and the ordinary `lesson-given` is told.
  Work with the apprentice at hand takes `apprentice-labour` per mille less time. The gain is
  fixed because a share of the master's practice rounds to zero on short plain work.
- Endings are recorded: **graduated** (days out with `graduation-lessons`, or the apprentice
  matches the master), **left** (the apprentice ends it, unslots or dies), **released** (the
  master ends it, unslots, dies, leaves the floor, has no col, or the term ends short of
  lessons). Proficiency and recipes are kept, goods are untouched, nothing is owed. Graduates
  reaching `pupils-for-name` make the master `master-of-pupils`.
- Which trades native masters take apprentices in is content: `apprentice-craft` in
  `rules-materials.kdl` (cooking and smithing). A trade is added once its effect on careers and
  skill pace has been judged on a batch.

## 11. Dishes that carry meaning

- **Comfort.** A dish may `soothes "<mark>" eases=N` (`Content.soothing`). Eaten at a town's
  table (`Content::comfort_table`) by someone holding that passing nerve mark, it ends the
  response and what it stood in the way of, eases stress by `eases` (cause `meal`) and tells
  `soothed` (`World::soothe`, `life/nerve.rs`). Persistent responses are never soothed. Cardinal
  refuses `soothes` on food that keeps or a favourite, on a mark of no passing response, and
  with `eases` 0.
- **Food that remembers** (`life/larder/remember.rs`). A cooked meal is tagged on its sitting as
  `WithLoved` (someone the cook loves is at the table) or `AfterBoss` (the first meal since a
  boss's fall). The cook remembers a tagged meal on first eating it (`Larder.remembered`, at most
  `MAX_REMEMBERED`, newest first, none twice) and it is told. A remembered dish is live when its
  loved one is mourned, while in a raid (after a boss), or at an open cook-off (a winning dish).
  Every other meal stays a count; ordinary meals carry no provenance.
- **Family recipes** (`life/making/family.rs`). A *home recipe* (`Content::home_recipe`) is a
  cooked dish at a kitchen or campfire, standing no days, common tier or below, not plain fare.
  Family (a spouse or someone being courted) may be given one by an ordinary lesson even if the
  pupil does not practise the craft (`may_hand_down`). It is kept as `HandedDown { recipe, from,
  event, hands, cooked }` (at most `MAX_HANDED_DOWN`) and told `recipe-handed-down`, caused by
  the teacher's own hand-down, so the chronicle keeps the line. The pupil cooks it unslotted at a
  beginner's hand and learns no craft from it.
- **Cook-offs** (`life/larder/feast.rs`, `calendar.kdl`). A feast day may carry `cook-off
  judged=N`. `enter-cook-off {kind, grade}` presents a cooked serving one holds, once a day,
  before the judging; the recipe is put to the cooking bout and its grade is the entry's. At
  judging, with two or more entries the best wins (`cook-off-won`) and remembers the dish
  (`MealMemory::CookOffWon`); each entrant keeps one serving and deals the rest at the table to
  those in the town holding none (`feast-shared`). No col changes hands: an entry fee and purse
  held by the world would sit outside every wallet and break money conservation.

## 12. How agents decide about food

Native decision code reads only the view; the detail is [agents.md](agents.md) §5.

- **Eating** (`crates/agent/src/agent/life/larder.rs`). A person eats when the meal has worn
  off, will before a planned fight (`fed-margin`), or when about to leave a safe place
  (`departure-margin`). From the pantry, the shelves and counters here, a cooked meal ranks
  before food that keeps, then: a dish that soothes a mark held, a live remembered dish, the dish
  of home for the homesick or a regular's usual, what draws them to a counter (a cook's named
  dish, a house they know), a dish not eaten lately, then grade (a counter's reviews move it a
  grade). Counters left after a bad meal and keepers of ill name are shunned.
- **Cooking.** With no meal to be had and a fire (not in a labyrinth or boss room), a hungry
  person lays in the makings and cooks the meal they can follow and pay for that ranks first by:
  soothes a mark held, live remembered dish, a dish family handed down when the teacher is here,
  not eaten lately, a pot that covers those they would seat, then lowest cost. It goes before
  rest. Before setting out they eat a cooked meal and cook food that keeps up to `reserve-meals`
  (`pack_rations`). Members cook the hall's table before the mess.
- **Hosting and keeping house.** Spare servings go one at a time to whoever fed them, then
  housemates, company, then by affinity and id. Counters, orders, critics, gardens, game,
  taverns and bars (`agent/life/{counter,wants,critics,garden,game,tavern,bar}.rs`) are
  daily-life candidates weighed against the plan with `outweighs`. A hard-up non-cook whose plan
  earns nothing may keep a stall. Careers: Cook (slot Cooking), Brewer (Mixing), Stalker
  (Stalking).
- Harm in a view comes from the `ingredient-harm` belief. No decision reads truth.

## 13. Where it lives

| Thing | Where |
|---|---|
| Rules | `content/rules/world/` `.kdl`: `fare`, `conditions`, `crafting`, `rules-materials`, `counters`, `bar`, `patronage`, `brewing`, `garden`, `stalking`, `calendar` (feasts), `guilds` (mess, soup kitchen), `tables` (names, regulars, bad meals) |
| Dishes, drinks, ingredients, crops | `content/larder/`, `content/garden/`; per floor `floors/<n>/{larder,whimsy-larder,game,gardens,cookshops,town}.kdl` |
| Words and stories | codex files, `content/rules/telling/`, `rules/story/{cooks,trades}.kdl` |
| Work bouts; ingredient judgement | `content/rules/battle/work-bouts.kdl`, `work-stalking.kdl`; `docs/ingredient-judgement.tsv` |
| Tier, plain fare, kitchen cap, hazard and soothing tests; cook-offs; remembered meals | `life/larder/{provisions,hazards,comfort,feast,remember}.rs` |
| Sittings, hosting; hall pot and store | `life/sitting.rs`; `guild_works.rs` |
| Eating, buying; making, grade, kitchens, batches | `life/larder.rs`; `life/crafting.rs`, `life/making.rs` |
| Counters and what they leave | `life/{counter,served,houses,bad_servings,patronage,songs}.rs` |
| Doubles, harm belief, named foods | `life/countryside.rs` |
| Taverns, game, gardens; apprenticeship, family recipes | `life/{tavern,game,garden}.rs`; `life/making/{apprenticeship,family}.rs` |
| Content queries; compile-time checks | `crates/content/src/making.rs`; `crates/cardinal/src/{origins,life}.rs`, `crates/release/src/links.rs` |
| Agent decisions | `crates/agent/src/agent/life/`, `agent/guild_food.rs`; `crates/model/src/{craft,reckon}.rs` |
| Memory size notes | `docs/architecture.md` |

Files headed `Maintained by hand` (for example `calendar.kdl`, `town.kdl`, `larder/dishes.kdl`)
are not rewritten by the card importer.

## 14. Known limits

- The pantry shows a look-alike double under its own item id, so which finds are doubles is
  visible to a controller. This is deliberate: the codex line is what a keen controller learns
  it from.
- A refused hosted meal can reveal that the guest believes the dish harmful.
- A raw ingredient with a hazard is not refused when handed over.
- A `fills-more` or `no-kitchen` rule on a food that keeps would feed it as a cooked dish; no
  Cardinal check forbids authoring one.
- Not built: cook-to-order, hires at a counter, a vintage sold whole as a standing cask, and a
  price premium for a signature dish. Rejected by the owner: travelling cooks, and sabotage of a
  rival's meal or business.

## 15. Measuring

The headline is the **fresh-meal share**: of every serving of food eaten, the share that was a
dish a person cooked for a sitting. Food that keeps (whoever made it), raw ingredients and found
favourites are in the denominator only; drinks are in neither. Cooked-by-the-eater is split from
cooked-by-another, and venues are read. The instrument records a source at the moment of eating
(category and cook) in the passive trace; it does not keep provenance on lots, which exist for
the telling. Bands, the ramp and the other cooking rows are in
[BALANCE-MARKERS.md](BALANCE-MARKERS.md); the reader is the `meals` section of `worldlab health`
(`crates/worldlab/src/meal_share.rs`). The normal run ends when the highest floor's boss falls,
so a reading dated beyond it is unobserved, never met; judge long-horizon gates on a run with
`experiments/longevity.kdl`.
