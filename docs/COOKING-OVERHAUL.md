# Cooking overhaul: the world eats what its cooks make

Status: **Plan, ready to run. Nothing implemented.** This is one monolithic campaign. It is
written to be handed to an agent that works alone, start to finish, with no one to ask.

## 0. How to use this document (read first)

### 0.1 Who decides what

- **Locked decisions** are the owner's. They are in §2 and marked *Locked* wherever they
  recur. Do not reopen, soften, or work around them. If one turns out to be impossible, do
  not drop it silently: stop that phase, write what you found in the Campaign log (§15)
  with evidence, and carry on with whatever else is unblocked.
- **Everything else is yours to design.** This document gives intent, constraints and gates,
  and often a recommended shape. A recommended shape is a default, not an order: if you find
  a better one, take it, and write down why in the Decision log (§14). Names, numbers, data
  layouts, verb shapes, ordering inside a phase, and how to split the work into commits are
  all your calls. Do not ask. Make the smallest reversible assumption that serves the intent
  and record it.
- **Where this document and the code disagree**, the code is what exists today and this
  document is what is wanted. When a phase lands, make the document say what is now true in
  the same change (the repository rule: if code and docs disagree, fix one of them in the
  same change and say which).

### 0.2 Read before you touch anything

`AGENTS.md` (repository root) and `docs/VISION.md`, `docs/ROADMAP.md`,
`docs/BALANCE-MARKERS.md`, `docs/WHIMSY.md`, `docs/CONTENT.md`, `docs/content-cardinal.md`,
`docs/architecture.md`, `docs/protocol.md`, `docs/worldlab.md`, `docs/agents.md`.
Then the code named in §3. The hard invariants in `AGENTS.md` bind every phase:

- **Determinism.** No `f32`/`f64` in the listed crates; no `HashMap`/`HashSet` in simulation
  state or causal iteration; no wall clock; all randomness from `a2_sim::rng::stream` with
  **append-only** `RngTag` values; integer division through `a2_base::fixed`; explicit
  tie-breaks ending in ascending ID; overflow is a bug.
- **Agents cannot see the world.** Decision code (`a2-agent`) reads a borrowed `AgentView`
  only. External controllers get the same fields in an owned `Observation`. Anything a
  decision needs must come from a belief, a perception, or the agent's own state.
- **Decision and mutation are separate.** `decide_view(&AgentView, &Content) -> Turn`, then
  `World::apply` validates against truth and mutates.
- **One verb, one definition.** Every new verb: content definition, one resolver in
  `sim::verbs`, resolver unit tests, chronicle template(s). Heuristic agents and the human
  client use the same `Turn` / `Act` types. No code path only one controller kind can use.
  **No rule may check whether a player is human.**
- **Content.** Typed newtype IDs; dense IDs within a pack; Cardinal regenerates the three
  `*.ids.lock` files from source order, commit them; packs with different fingerprints never
  load each other's histories. Individual values live in content; application-wide balance
  controls and policy defaults live only in `crates/base/src/calibration.rs`. No scattered
  tuning literals.
- **Every new chronicle kind** ships a telling sentence (`content/rules/telling/`), a
  significance weight and a schema. **Every new story pattern** ships a fixture. **Every new
  per-agent or per-world state** gets a size note in the memory budget table in
  `docs/architecture.md`.
- **Fights are resolved only by `a2-battle`.** Work bouts (cooking, fishing) reuse the
  battle engine through a work profile; hunting must too. Every world monster, weapon,
  armour and draught needs a battle counterpart; `a2-cardinal check-bridge content content`
  enforces it.

The user's working contract also binds: read relevant code, callers and tests first; follow
local conventions; no speculative abstractions or config knobs; delete dead code instead of
deprecating it; fail loudly with no silent defaults; tests first when behaviour is clear;
bug fixes get a failing test first and it stays; never weaken or delete a test to make it
pass unless the test is wrong (and say so); **never run formatters** (`cargo fmt`, rustfmt
config) and do not add them; **do not `git push`**; reserve release builds for final
verification; add no dependency without asking (if you think you need one, find a way
without it and log the attempt); **code comments and docstrings must be self-contained**:
never cite this document, a phase name such as `C3`, a section number, a roadmap item, an
issue or a PR in a comment. State the local reason, constraint or invariant in domain terms.

### 0.3 Operating loop

For each phase in §12:

1. Read the code that phase touches. Write failing tests for the behaviour that is already
   clear (tests first), then implement.
2. Verify with the narrowest hard check (compiler, then the focused test, then the crate's
   tests), then widen. Use `cargo build --profile iteration -p a2-worldlab` and
   `target/iteration/worldlab` for runs. **Do not use `target/release/worldlab`**: it was
   built before the current content and refuses to load it.
3. Judge behaviour with `worldlab batch` over three seeds and `worldlab compare` against the
   previous phase's batch (see `experiments/README.md` for the commands and the rule that an
   output directory is never reused). One seed only smoke-tests.
4. Meet the phase's exit gate (§12) or, if you cannot after a serious attempt, log precisely
   what is missing and why, and decide whether to continue (§0.5).
5. Update the docs the phase touches (§13), append to the Campaign log (§15), and only then
   start the next phase.

`make ci` is the final gate. Run it once at the end (and sooner only for a specific
integration risk focused checks cannot cover, saying why first). Determinism has no pinned
hashes: `cargo xtask determinism` runs each case twice in separate processes and requires
identical hashes, so any failure is real nondeterminism. Clippy is not a gate.

You may delegate (subagents, parallel lanes) for independent work: content authoring of the
ingredient judgements, codex lines and dish recipes is the obvious candidate. Keep causal
code changes sequential on one tree.

### 0.4 Version control

**Commit at the end of each phase** (C0 to C9), on the current branch, with a message that
states what the phase delivered and its measured result. Commit only when the phase's tests
pass and the tree compiles; a phase that ends with a logged exception is still committed,
with the exception named in the message. End commit messages with the attribution lines your
environment instructs. **Never push. Never rewrite history. Never discard changes you did
not make.** Do not commit generated run output (`batches/`, `/tmp` probes); keep batch
directories out of the commit.

### 0.5 When to stop and when to continue

Keep going without asking in every case below except the last:

- A tuning gate misses or a target number cannot be reached: tune (through calibration and content), re-run, and log the numbers.
  If a *target number in this document* is unreachable for a structural reason, hit the
  closest honest number, say so in the Campaign log with the measured value, and propose
  the revised marker in the Decision log. Do not change a marker just to turn a gate green
  without logging it.
- A design question arises: decide, log, move on.
- A test fails: fix the cause. Never weaken a test to pass; if a test is wrong, fix it and say
  so.
- A dependency between phases is hit: reorder to unblock (§12 notes which phases are
  independent) and log it.

Stop the whole campaign, leave the tree compiling and the tests passing, and write a clear
note at the top of the Campaign log only if: a locked decision cannot be honoured; a hard
invariant (determinism, the agents-cannot-see-the-world boundary) cannot be kept; or the
tree cannot be brought back to a compiling, test-passing state.

### 0.6 What "done" is

Every phase's exit gate is met or has a logged, justified exception; `make ci` passes; the
documents in §13 are updated to describe the world as it now is; the Campaign log is
complete; and the final report (§0.7) is written.

### 0.7 Final report

When finished, put a short report at the end of the Campaign log: what changed, the measured
before and after of the markers in §11, every logged exception, and anything the owner must
decide. Keep it short.

## 1. Why

Cooking is idle. At 200 players about 1% of meals eaten were player-cooked
(`docs/BALANCE-MARKERS.md`, economy) against a marker of 5% / 10% / 20% at day 7 / 14 / 30.
In this document **"player" means any person in the simulation**, heuristic or external:
a thousand-person world is a thousand players. "Player-cooked" means cooked by a person,
as opposed to bought from a shop. The cause is structural, not tuning:

- **Shops sell cooked meals.** Vendors stock plain dishes (black bread, porridge, boiled
  eggs, plain stew) at 3 to 8 col, bought through `buy_fare` in `crates/sim/src/life/larder.rs`
  at `shop-grade` 2. A cook cannot beat a price of a few col, so nobody has a reason to cook.
- **A cook cooks only when their pantry holds no food at all.** `crates/agent/src/agent/life/making.rs`
  offers a meal at `cook-urgency` (300) only to someone with the cooking skill slotted and no
  food held. Cooking is a fallback for a few cooks, not a decision anyone else considers.
- **Raw is cheap and not much worse.** Eating an ingredient raw stops hunger (it gives the
  `peckish` condition and a 250-per-mille chance of its raw risk) and costs no time, station
  or skill.
- **Doing it needs a slot.** `World::make` refuses a craft that is not slotted
  (`Failure::MissingSkill`), and a person has few skill slots (two at the start), so the
  world cannot be mostly cooks even if it wanted to.
- **The instrument is blind.** The balance-marker row "Meals eaten that a player cooked" is
  reported as unobserved ("ordinary meals lack a maker"); `crates/worldlab/src/marker_economy.rs`
  notes that consumed lots do not retain their maker.

## 2. Locked decisions (the owner's, from the planning session)

These are fixed. They are the spec.

1. **Player-cooked meals are the great majority of meals eaten: 80%** once the world has
   settled, reached along a **ramp**, not a single hard goal (§11 gives the curve).
2. **Shops sell raw ingredients only.** No shop sells cooked food. Drinks are the exception
   (decision 12).
3. **Loot gives no cooked food.** No monster drop, chest, quest reward, boss part or found
   item may be a cooked dish, **except the special epic favourite foods** (the genuine dishes
   of home in `content/larder/favourites.kdl`). Loot may be ingredients. "Players must cook
   the rest."
4. **Three tiers of food, strictly ordered: raw ingredient < nonperishable < cooked meal.**
   Nonperishables travel well, are better than raw, and worse than cooked.
5. **Cooked food cannot be taken on adventures.** A cooked meal must be eaten **in a house
   or in a restaurant** (and the other eating places in §6). Adventurers pack nonperishables
   or raw food.
6. **A kitchen is necessary to cook a cooked meal.** A **campfire in the field works but is a
   low-quality kitchen.**
7. **A restaurant mechanic.** Restaurants are **dwelling features** (a cook rents or buys a
   building), the first of two ways to run a food business. The second is **street food
   vendors**, who are **capped to cheap, low-quality cooked food**.
8. **Hosting.** A person may feed a guest a cooked meal in their house. **Guild halls count
   as a table** too.
9. **Poisonous raw ingredients** exist **where it makes sense botanically** (or
   zoologically). **Judging which is part of this task**, not a list the owner supplies.
   Nobody may poison another person: no sabotage act of any kind.
10. **Apprenticeship is general:** for **all crafts and professions**, not only cooking.
11. **Bars and bartenders exist.** The bar **is the existing tavern** given a counter and a
    bartender, not a new kind of place.
12. **Drinks do not follow the food rules** (they keep well): they may be carried, stocked,
    and sold by shops.
13. **Breweries and taverns are expanded** in the same spirit (§8).
14. **Hunting (game) and gardening are added** as gathering crafts (§9), beside fishing and
    foraging.
15. **All the "creative extensions"** in §10 are accepted. **Travelling cooks are rejected**
    (too much overhead). **Poisoning or sabotaging a rival is rejected.**
16. **One monolithic campaign document** (this one), phased inside, run in full (C0 to C9)
    in one unattended pass.
17. **Plain fare needs no slotted skill** (§6.2): anyone with ingredients and a kitchen or
    campfire can make plain fare; a slotted cooking skill gives quality, range, speed and
    finer dishes.

## 3. What exists today (ground truth, verified against the tree)

Use this to find the code. Re-verify before relying on a line number.

| Area | Where | What is true |
|---|---|---|
| Fare rules | `content/rules/world/fare.kdl`; `crates/cardinal/src/fare.rs`; `crates/content/src/fare.rs` | `fed "well-fed"`, `arrive-grade 2`, `raw "peckish"`, `raw-risk 250`, `game-chance 300` (three in ten fallen creatures leave their larder drop), `shop-grade 2`, `house-grade 3`, `comfort-grade 3`, `fine-grade 5`, `favourite-multiple 10`, `favourite-odds 30` (three in a hundred chests also hold a favourite), `fed-margin 120`, `reserve-meals 2`, `meal-budget 50`, `eat-score 5000`, drink scores and budgets, `drinking-age 20`, `slip-chance 500` |
| Conditions | `content/rules/world/conditions.kdl` | `well-fed` lasts 600 minutes, graded, then `peckish` (240) then `hungry`; `food-poisoned` lasts 360 and hurts recovery and endurance |
| Eating | `crates/sim/src/life/larder.rs` `eat_or_drink`, `eat_dish`, `buy_fare` | A dish feeds at its grade; an ingredient eaten raw only stops hunger and may bring its `raw-risk`; a drink does what its kind does. Shop food is sold at `shop-grade` |
| Cooking decision | `crates/agent/src/agent/life/making.rs` | Cook only if the skill is slotted and the pantry holds no food; one candidate at `cook-urgency` |
| Making | `crates/sim/src/life/crafting.rs`, `making.rs`; `crates/agent/src/agent/craft.rs` | Crafts are `CRAFTS = [Smithing, Tailoring, Carpentry, Cooking, Mixing]`; a recipe needs its craft **slotted** (`MissingSkill`); a skill grows only while slotted and resets to zero if unslotted; recipes carry `servings`, `batch_days`, `ages`, `needs_cask`, `station`, `difficulty`, `minutes`, `in-book` |
| Stations | `content/rules/world/crafting.kdl` | `kitchen` at a town (the town sets its fee), `campfire` in the wild, `still` and `cellar` at a brewhouse (fees 12 and 6), `curing-rack` at a town (fee 10), plus forge, bench, loom. `DwellingFeature` already has `Kitchen`, `Larder`, `Cellar`, `Still`, `CuringRack`, `Garden`, `Stable` (`crates/content/src/definitions.rs`) |
| Garden | `content/rules/world/pastimes.kdl` (`needs "garden"`), `traits.kdl` ("Gardener" title), some `dwellings.kdl`/`lodgings.kdl` | A `garden` dwelling feature exists and enables a leisure pastime only. It produces nothing |
| Ingredients | `content/floors/<n>/larder.kdl`, `content/larder/` | `ingredient` has `group`, `from` (an `Origin`: drop, forage, shop, fish, find, boss-part, quest, chest) and `raw-risk` (a condition). Most meat is `from how="drop" id="<Monster>"` |
| Countryside | `crates/sim/src/life/countryside.rs`, `docs/WHIMSY.md` | Named wild finds with hours, weather and preceding-weather limits; **look-alike doubles** whose difficulty is read against foraging reach plus the finder's `Notice`; cooked-double outputs |
| Work bouts | `crates/battle/src/work.rs` (`Kind {Cooking, Line}`), `crates/sim/src/bridge/work.rs`, `crates/cardinal/src/battle.rs`, `docs/WHIMSY.md` | Cooking and the six named fish are bouts on the battle engine through work profiles (twelve in the shipped pack); one default cooking profile is required |
| Guild mess | `crates/agent/src/agent/guild_food.rs` | A guild hall can run a `Mess` work; members stow food in the group store, using `reserve_meals` |
| Drinks | `content/larder/drinks.kdl` | Drinks are `craft "mixing"`; some are multi-day (`batch-days`), some need a cask (`needs-cask`); `strength` drives alcohol |
| Taverns | `content/rules/world/calendar.kdl`, `goals.kdl`, `agents.md` | Taverns host timed sessions (gossip, `hang-out`, `offer-facts-at-tavern`); drink and company relieve stress; a tavern's own dish and drink are `house-grade` |
| Lessons | `docs/FRONTIER.md`, `docs/STORY.md` | Lessons exist; an apprentice/mentor relationship forms after three lessons given or taken |
| Careers | `docs/agents.md` | Frontliner, Hunter, Scout, Smith, Broker, Merchant, Townie. **"Hunter" and `could_hunt` mean fighting monsters** |
| Markers | `docs/BALANCE-MARKERS.md`; `crates/worldlab/src/marker_*.rs` | "Meals eaten that a player cooked" 5/10/20%; "Fish caught that are eaten or cooked" 25/40/50%; "Any one gathering or making trade as main work at most 5-6%"; "All gathering and making trades together 8-20%"; "Days a town's shops had no potion, plain meal or plain weapon to sell: none"; "The poorest tenth who slept in a bed and ate that day: at least 85-90%" |
| Run settings | `docs/CAMPAIGNS.md` | Day cap 180; floors 1 to 3; canonical population 1,000 (200 used in earlier measurements); the stall rule is off |

## 4. The three tiers of food

*Locked decision 4. Numbers are calibration in `crates/base/src/calibration.rs` and content,
never literals in resolvers.*

| Tier | Made by | Travels | Feeds | Risk | Typical use |
|---|---|---|---|---|---|
| **Raw ingredient** | found, caught, killed, grown, or bought plain | yes | stops hunger only (`peckish`); no dish benefits | its raw risk, higher for poisonous kinds | an emergency, or on the road when nothing else is packed |
| **Nonperishable** | a cook, from ingredients, by a recipe (hardtack, jerky, dried fruit, travel bread, pickled and smoked goods) | yes | a modest meal: better than raw, for a shorter or weaker `fed` than a cooked meal | none (cured, dried or cooked through) | what an adventurer packs |
| **Cooked meal** | a cook, in a kitchen, at a sitting | **no** | the full `well-fed` at the dish's grade, with savour and dish benefits | none for a sound dish; a badly prepared one can sicken | home, restaurant, hall table, street stall |

Requirements:

- Strict ordering holds in every number that matters: feeding duration, grade ceiling,
  benefit, and price. A property test proves it over the authored content.
- A nonperishable is a dish-like item made by a recipe. Telling it from a cooked dish in
  content is yours to design (a flag on the dish or its own `ItemKind`); choose whichever
  keeps the `buy_fare`/`eat_or_drink` paths and the codex simplest, and log the choice.
- **Epic favourites** (`favourites.kdl`) remain cooked food that is found, and *may be
  carried*: they are found once and eaten once, and carrying them is the point of finding
  one. They are the only cooked food any loot gives. They keep their ten-times effect for
  the person whose favourite they are.
- Raw food keeps as long as the ingredient does. Add no general spoilage system; a cooked
  meal's perishability is the carry rule (§5), not a timer.
- Shops sell **plain-grade raw ingredients only** (§9.1), plus fuel and station access. They
  also keep selling drinks (decision 12).

## 5. The carry rule: cooked food stays at the table

*Locked decisions 5 and 6.*

A cooked meal is made for a sitting and eaten at it.

- **Where cooking happens and where cooked food may be eaten:** a dwelling with a kitchen or
  table (own, or a host's); a guild hall's table; a restaurant; a street stall; or the field
  campfire it was cooked on. A cooked meal cannot be held in a pantry past its sitting and
  cannot be carried on an expedition, into a dungeon, across a floor, into a trade out of
  the place, or into a group store.
- **What does travel:** the *effect*. `well-fed` is a condition on the eater and lasts 600
  minutes. Eating a good meal before setting out is the normal habit, and agents must learn
  it (see below). Nonperishables and raw food also travel; so do drinks and epic favourites.
- **Enforce it as an invariant, not a convention.** Add a validation (alongside the existing
  world validators) and a property test: no player holds a cooked meal outside a place where
  it may be eaten. Resolve ambiguous cases (a meal cooked for a table that leaves
  uneaten; a diner who walks out mid-sitting; a hall's left-over portion) with a stated
  rule, for example: uneaten servings at the end of a sitting are lost, or are given to the
  poor (§10), never carried.
- **Remove "keep a meal by for the road".** The agent behaviour that keeps `reserve-meals`
  (2) cooked servings in the pantry for travel, and the guild group store holding cooked
  dishes, must change to nonperishables and ingredients. Update `reserve-meals`' meaning
  and `guild_food.rs` accordingly.
- **Agents eat before they leave.** Expedition, hunt and dungeon preparation must include
  eating a cooked meal at a table where one is available (using the existing `fed-margin`
  reasoning), and packing nonperishables for the rest. Check that 600 minutes of `well-fed`
  covers a typical outing; if it does not, that is a tuning knob to log, not a reason to
  allow carrying.

## 6. Cooking, kitchens and who can cook

*Locked decisions 6, 7, 8.*

### 6.1 Kitchen quality

A kitchen has a quality that caps the grade of what it makes. Order, lowest to highest:
**field campfire** < **a town's public kitchen** < **a dwelling's kitchen** < **a restaurant's
kitchen** (fitted, with dining room and the owner's furnishings). A campfire makes plain fare
of lower grade, and the meal is eaten at the fire. Build on the existing `Station` /
`DwellingFeature::Kitchen` / `campfire` mechanisms; add a quality ladder in content, not a
new subsystem. The street stall's kitchen is a campfire-class stand (§7.2).

### 6.2 Everyone can cook plain fare

Cooking must not be a rare career. Today a craft must be slotted, which blocks the
80% target. **Design a rule so that anyone with ingredients and a kitchen (or campfire) can
make plain fare**: plain recipes (difficulty 0 or near it, common tier, no book needed, low
grade) need no slotted skill. A slotted cooking skill is what gives quality, range, speed,
batch size and the finer dishes, and the skill still grows only while slotted. Unslotted plain cooking
may or may not grow the skill; choose and log. This is a contract change to `World::make`
validation and to `can_follow`/recipe knowledge in the agent; surface it (§13).

### 6.3 The decision to cook

Replace the "empty pantry" fallback in `making.rs` with a real decision that any hungry
person with access to a kitchen weighs: cook for oneself, cook a batch for the household or
guests, cook before leaving, cook nonperishables to pack, cook to sell. Use the existing
considerations and scoring rather than special cases. The decision must use only the agent's
own view (beliefs, perceptions, own state).

### 6.4 Servings, batches and price

- A batch of a recipe feeds `servings` people at a sitting; raise plain-recipe yield so one
  cook-hour feeds a table, which is how a few cooks feed many (§4 and the 80% target).
- With shop meals gone the price of a meal is set by cooks and eaters. Seed prices from an
  ingredient-plus-labour floor so a full-time cook earns at least the marker's share of a
  monster-fighter's income (`docs/BALANCE-MARKERS.md`, maker income row).
- Cooks sell, take commissions, and cook for a guild's table. All go through the same `Turn`
  / `Act` types a human uses.

### 6.5 Hosting

A cooked meal may be eaten in a host's house by someone who is not a resident, and at a
guild hall's table by members or guests. Hosting is a **first-class act**, not an incidental
case: the host offers a meal (a proposal the guest answers), the guest eats at the sitting,
and it is a social act that raises the relationship between host and guest. A hall's table is
a guild work (the existing `Mess` work is the natural home; extend it rather than add a
second one). A hosted meal is chronicled; routine solo meals are counted and not chronicled
(as `buy_fare` does today).

## 7. The restaurant, the street stall and the bar

### 7.1 Restaurant

*Locked decision 7.* A restaurant is a place where a cook serves meals to whoever walks in,
paid on the spot. It is how a few cooks feed many, and gives non-cooks an ordinary route to a
cooked meal.

- **A dwelling feature.** A cook rents or buys a building that has a kitchen and a dining
  room, in the housing economy's terms (`DwellingDef`, `DwellingFeature`, rent or price).
  Add what is needed in content; do not build a second property system.
- **A standing offer, not a new verb for the diner.** The owner posts a *menu*: dishes they
  will cook, each at a price. A hungry diner at the location with col buys a serving. Reuse
  the existing buy/commission shapes. The human and the heuristic agent share one path.
- **Cook ahead or to order.** Cooked food cannot be carried, so a restaurant cooks a batch for
  its hours' sittings, or cooks on order at the cost of the diner's wait. Pick one first,
  measure the other, and log the result.
- **Capacity.** One cook serves a bounded number of diners per hour (calibration). Demand
  beyond that opens room for a second cook and for competing houses, which is the point.
- **It exists in the world.** Bound to a location and a kitchen, with an owner, a
  chronicle record (opened, a notable meal, closed) and a telling sentence per new kind.
- **The agent's decisions**: when to dine out, when to open or close a house, what to put on
  the menu and at what price, when to hire or take on an apprentice (§10.1).

### 7.2 Street stalls

*Locked decision 7.* The low end of the same mechanism: a cook with a stand and no building or
dining room. A stall is **capped to cheap, low-grade cooked food** (a price ceiling and a
grade ceiling in calibration) and eaten at the stall. It is cheaper to open than a
restaurant, so a new cook can start there and a new town can have food before it has a
restaurant, but it cannot outcompete a house on quality. It is not a loophole in the carry
rule: the meal is eaten where it is served. Street stalls also soften the cold start (§8.4).

### 7.3 Bars and bartenders

*Locked decisions 11 and 12.* Drinks are made by the mixing craft, keep well, and follow none
of the food rules: they may be carried, stocked and sold by shops as today. What they gain is
a place to be served and someone to serve them.

- **A bar is the existing tavern** with a counter and a bartender. It reuses the restaurant
  machinery (§7.1): a posted menu, capacity, an owner or keeper, chronicle kinds, telling
  sentences. One definition of "serve at a counter", shared by food and drink, human and
  agent.
- **A bartender is a mixer who serves at a bar.** Not a new skill or occupation: someone with
  the mixing skill who holds the counter. A house serving food and drink needs a cook and a
  bartender, or one person with both skills.
- **What a bar offers a shop does not:** the drink by the glass, cocktails and mixed drinks
  made to order and not stocked, and the tavern's company. Taverns already host sessions and
  the nerve system counts drink and company as relief; the bar is where that happens on
  purpose.
- **Shops keep selling bottled and packaged drinks,** so a town with no bartender still has
  drink, as it has raw ingredients.

## 8. Taverns and breweries (expanded)

*Locked decisions 11 and 13: the tavern stays the tavern; all these ideas are accepted.*

### 8.1 Breweries

Drink recipes already support multi-day batches, casks and ageing (`batch-days`,
`needs-cask`, `ages`; `still` and `cellar` stations at a `brewhouse` location).

- A **brewery** is a production house: a brewer owns or rents a building with vats and casks
  and brews in batches that take days, so a brewer plans ahead and holds stock. It is the
  opposite rhythm to a cook, whose meals cannot be carried.
- **Casks age:** a drink improves or turns with time. A year's batch is remembered by a name
  ("the harvest of the cold winter"). Old casks are valuable, sold or inherited.
- **Local character:** a town's water, grain and fruit give its drinks a house character,
  so the same recipe tastes different in two towns, which makes trade between towns worth
  doing.
- **Supply:** brewers need grain, hops-like herbs, honey and fruit from farmers, gardeners,
  foragers and shops (§9), so the gatherers gain another customer.
- **Failure:** a spoiled batch, a stuck ferment or a bad cask are real losses for a bad
  brewer.
- **Apprentices:** brewing is slow, so it suits a long apprenticeship (§10.1).

### 8.2 Taverns

- **Identity.** Each tavern has a keeper, a house drink, a house dish if it has a cook, a
  regular crowd and a reputation. A tavern is a place with character.
- **Rooms and board.** A tavern with rooms is an inn, tying into the existing inn rest and
  recovery and giving the keeper another income.
- **House events.** Song and quiz nights, cards and dice, storytelling nights and feast-day
  gatherings, feeding the leisure and pastime systems (`content/rules/world/pastimes.kdl`,
  `calendar.kdl`).
- **Tabs and credit.** A regular drinks on credit and settles later; a debt is a promise with
  consequences (use the existing commitment and obligation machinery), so a keeper who
  knows who can be trusted does better.
- **Consequences of drink.** Drunk characters already slip secrets at sessions. A keeper can
  cut someone off, throw them out or break up a fight, and drinking too much has a cost in
  work and fights. This is a keeper's decision through ordinary acts, not a hidden rule.
- **Guild and neutral taverns.** Some belong to a guild; some are neutral ground where
  feuding groups can meet.
- **Rumour market.** Facts and news are bought and sold at a tavern, building on
  `offer-facts-at-tavern` and the bartender-hears-things extension (§10).
- **Songs.** A deed becomes a tavern song, which spreads fame faster than the news does and
  feeds renown (`docs/RENOWN.md`).

Every new chronicle kind (a brewery opened, a vintage laid down, a tab owed, a song made, a
patron turned out) needs a telling sentence, a weight and a schema.

### 8.3 Drinks measure

No share-of-drinks target is set. Instrument drinks served over a counter against drinks
bought bottled in C0 and report them; set a marker only once the baseline is measured, and
log the number you pick.

### 8.4 The cold start

A new town or floor has no cook at first. This must not starve anyone. Mechanisms, all
yours to combine and tune: shops sell plain raw ingredients so anyone can make plain fare at
a public kitchen or campfire (§6.2); street stalls (§7.2) are the cheapest way to start a
food business; cook is an available starting occupation. **Do not add an unplayed "inn cook"
NPC that serves meals**: that is a shop meal by another name and breaks decision 2. If you
believe one is the only workable answer, stop and log it (§0.5) rather than add it.

## 9. Gathering: shops, fishing, foraging, hunting, gardening

*Locked decision 14.*

### 9.1 Shops sell plain ingredients, so the gathering crafts matter

Shops keep selling raw ingredients (flour, salt, barley, milk, eggs, leaven and the like),
fuel and station access, at **plain grade**. Plain-grade ingredients cap a cook's best dishes.
Fine dishes need fresher, better-grade ingredients: a catch, a kill, a harvest or a forage.
That is what makes the gathering crafts worth doing and a restaurant worth being known for.
Implement as a grade ceiling or grade contribution of ingredients in the dish's grade
calculation; reuse the existing grade machinery.

### 9.2 Fishing and foraging (already exist)

Keep them. Connect them: a catch that goes to a cook is the best supply of good ingredients;
the marker "fish caught that are eaten or cooked" (25/40/50%) must not regress and should
rise now that cooks want fish. Foraging finds already have look-alikes; poisonous ones extend
that (§9.5).

### 9.3 Hunting game

A gathering craft for wild animals in the countryside around towns, **distinct from fighting
monsters in dungeons and zones**.

- **Game is not a monster.** It lives in fields, woods and hills near safe places, is weak,
  usually flees and does not hunt people. Hares, birds, deer, boar-like game and the like,
  authored per floor with where, when and in what weather each is found, as foraging finds
  are. Existing monster meat drops (`game-chance`, "Boar Loin" and others) stay: they
  are the combat route to meat; game is the skill route.
- **A skill and tools.** A new skill (so it takes a skill slot like any craft) with tools (a
  snare, a bow, a spear) that matter to the catch. Tracking reads the `Notice` stat as
  foraging does. A person who cannot fight can still hunt, and a good fighter is not a good
  hunter for being one.
- **The bout.** A hunt is a short contest on the battle engine with a work profile of its
  own, as cooking and fishing are: extend `a2_battle::work::Kind`, the cardinal parser
  (`kind` today accepts only `cooking` and `line`), the bridge, and the pack's required
  profiles. Success grades the kill; a bad one spoils the meat. Use `a2-cardinal check-bridge`.
- **Game is a stock that depletes.** Each place holds a small population that regrows over
  days. Over-hunting empties it, and seasons shut some game off, so hunters spread out and
  move on. This is world state: deterministic, indexed by ID in a `Vec`, no hash collections,
  size note in `docs/architecture.md`.
- **Dressing and curing.** A kill is dressed in the field or the meat spoils; uncured
  game is dangerous raw (§9.5). Curing and smoking (the existing `curing-rack` station) turn
  meat into nonperishables (jerky, smoked meat), the adventurer's food, so hunters and cooks
  depend on each other.
- **Hides and bone** go to tailoring and smithing as materials, so a hunter supplies more
  than a kitchen.
- **Naming (decide and log).** "Hunting" already means fighting monsters in the code
  (`could_hunt`, the `safe-hunt` method, the Hunter career, "hunter" in the balance
  markers). One word, one concept: give the new skill and its code a distinct name
  (for example `stalking`, `trapping` or `game`), and keep the player-facing word "hunting"
  for it only in the telling and codex where context is clear. Do not rename the existing
  combat usage.

### 9.4 Gardening

A gathering craft over time: plant, tend, harvest. It is the one craft whose work happens
while its owner is elsewhere, so it suits a home life, not an adventurer's.

- **Plots.** A garden is a dwelling feature (the `garden` feature already exists and today
  only enables a pastime; give it production), a rented plot in town, or a guild hall's
  garden. A plot has an area and a soil.
- **Seeds and growth.** Shops sell seeds as plain raw items. A planted crop grows over days,
  reads the season and weather (the climate rules exist), and needs tending visits. Model
  growth like the existing multi-day batch (`batch_days`) so no second scheduler is needed.
- **Harvest.** Yield and grade depend on skill, soil, season and care. Neglect, frost,
  drought and blight cost a crop. A good harvest can be saved for seed.
- **What grows:** vegetables, grain, fruit and herbs for the kitchen; grain, hops-like herbs
  and fruit for the brewery; healing herbs for the apothecary. A garden supplies all three,
  which is why gardening arrives with the kitchen rather than after it.
- **Gardens grow mistakes:** a plant can be mistaken for its harmless look-alike; a poisonous
  plant can come up where a safe one was sown (§9.5). A knowledgeable gardener can use
  poisonous plants for medicine, never for harm.
- **Social uses:** a shared guild garden, a garden given to a neighbour, a harvest feast, a
  gardener known for one rare plant.
- It is a new skill, so it takes a skill slot; consider what that does to the careers (§13).

### 9.5 Poisonous raw ingredients

*Locked decision 9.* Some ingredients are poisonous raw where that is botanically or
zoologically true: mushrooms and fungi with deadly look-alikes, bitter or unripe tubers and
beans, certain shoots and leaves, some fish and shellfish, uncured game. They are a property
of the ingredient, not a fourth tier.

- **The judgement is your task, in C1.** Go through **every ingredient on every built floor**
  (`content/floors/<n>/larder.kdl`, `whimsy-larder.kdl`, `content/larder/`) and decide, from
  what the plant, fungus, fish or game is in the real world, whether it is **safe raw,
  poisonous raw, or dangerous unless prepared**. Write the reason in its codex line
  (`floors/<n>/codex.kdl`; `a2-cardinal codex-gaps content` must list nothing new). Judge
  conservatively and plausibly; this is flavour with consequences, not a toxicology text. The
  list is yours to write and nobody will hand it to you.
- **Mechanism.** Today an ingredient names a `raw-risk` condition and one shared chance
  (250 per mille). Poisonous ingredients carry a stronger condition and a higher chance; a few
  stay dangerous even cooked unless prepared in a certain way (soaked, boiled, cured),
  represented as a preparation step in the recipe that removes the risk, which a skilled cook
  fails less often.
- **Knowledge decides.** A forager or gardener who does not know a plant may take it for its
  harmless look-alike. Use the existing look-alike machinery in the countryside rules (a find's
  double with a difficulty read against foraging reach plus `Notice`) and the existing
  belief and lesson machinery. The work is to **author more ingredients with doubles**, not to
  build a mechanism. Knowing which is which is worth paying a teacher for, and a reason to
  cook and to learn from a cook.
- **Rule 4 still holds:** raw is worse than cooked; for poisonous ingredients it is dangerous.
- **Never an act.** A poisoned meal is an accident of ignorance or a bad cook. No verb,
  proposal, or storylet lets one person poison another.

## 10. Apprenticeship and the extensions

### 10.1 Apprenticeship, for every craft

*Locked decision 10.* All crafts and professions, not only cooking: cooking is the first user
and not its owner.

- **Built on what exists.** Lessons and the apprentice/mentor relationship are already in the
  world. An apprenticeship is a **standing arrangement over lessons**, not a new teaching verb.
- **The arrangement.** A master takes an apprentice for a term. The apprentice works in the
  master's shop, kitchen, forge or brewery, does the plain work (prep, stock, fetching), and
  learns by recurring lessons at a lower price than one-off teaching. The master gets labour
  and a name for training. Either may end it; the outcome is recorded (graduated, left,
  released).
- **General from the start.** The skill, the station and the recipe are parameters. Nothing in
  the mechanism names cooking. The same path serves smiths, tailors, carpenters, mixers,
  bartenders, brewers, anglers, foragers, hunters and gardeners.
- **Why it matters here.** Plain fare needs no skill (§6.2), and apprenticeship is how someone
  becomes a restaurant cook and how the 80% is sustained.
- **Scope control.** Build it on the cooking path first on a general mechanism (C5); then
  adopt it for the other crafts as content and agent work, not new rules. It changes how every
  making profession gains skill, so judge its effect on career share and skill pace on a full
  world batch before adopting it widely, and log the numbers.
- **One definition; no human check.** Same `Turn`/`Act` types; no rule asks whether a player
  is human. Chronicle kinds: apprenticed, graduated, left, and a master known for their
  pupils.

### 10.2 Extensions (all accepted)

Build in C5 and C6 unless they are cheap enough to ride along earlier. Each needs chronicle
kinds with telling sentences, weights and schemas, and a story fixture where it adds a pattern.

- **Signature dishes and reputations.** A cook's best dish carries their name and diners
  remember it. Feeds renown and the story pattern "the cook everyone waits for"
  (`docs/STORY.md`).
- **Regulars and a "usual".** A diner returning to one house builds a relationship with its
  cook, and the cook learns the diner's favourite home food (the comfort food on each sheet).
- **Ingredient quests.** A restaurant wants a rare ingredient, sending hunters, anglers,
  foragers and gardeners after it. Gives the named fish a market.
- **Cooking contests and feast days.** A town-wide cook-off built on the existing cooking
  bout, and seasonal feasts cooked by many hands.
- **Food that remembers.** A dish cooked with someone loved, or the first meal after a boss
  kill, carries a tag the telling can use.
- **Rival houses and bad meals.** Competing restaurants in one town; a bad meal (including one
  from a badly prepared poisonous ingredient) can sicken a diner, with reputation
  consequences.
- **Bartenders hear things.** A regular tells a bartender a secret and the bartender may pass
  it on, through the gossip system.
- **Family recipes.** A dish handed down between characters keeps its lineage in the
  chronicle ("her mother's stew"). Pairs with the comfort-food field and with courtship and
  marriage, where cooking for a partner is a natural act.
- **Seasonal and weather menus.** Ingredients follow a floor's climate and season, so a menu
  changes through the year and a cold snap fills the soup kitchens.
- **Leftovers and charity.** A house closes the day by giving away what is left (the one
  allowed fate of an uneaten cooked serving besides being lost), and a guild may run a soup
  kitchen. Helps the "poorest tenth fed" marker and earns renown.
- **Critics and guides.** A travelling character visits houses and posts a rating on the notice
  board, giving the notable-events system a reviewer's story. (A person who travels, not a
  travelling cook.)
- **Comfort meals for nerve.** The right dish at the right table relieves a specific stress
  mark, so a meal is part of recovering from a bad fight (`docs/STRESS.md`).

**Rejected, do not build:** travelling cooks (too much overhead); poisoning or sabotaging a
rival's meal or business (a dark use of the crime system; not wanted).

## 11. Targets and markers

### 11.1 The ramp

*Locked decision 1 (the numbers are a proposal to be fixed after C0 measures the start).*

| Marker | Day 7 | Day 14 | Day 30 | Day 60 and after |
|---|---:|---:|---:|---:|
| Meals eaten that a person cooked | at least 20% | at least 45% | at least 65% | **at least 80%** |

The rest is nonperishables and raw food eaten on the road, and epic favourites. The 80%
applies to the settled world; early days are lower because nobody has a station yet and
cooks and kitchens take time to appear. If C0 shows a materially different starting point,
move the early points, never the 80% endpoint, and log it.

### 11.2 Other markers this campaign adds or changes

Write these into `docs/BALANCE-MARKERS.md` and the worldlab marker readers as each phase
makes them measurable. Starting proposals; fix them against C0 and log the numbers.

| Marker | Purpose |
|---|---|
| Meals eaten by source: cooked at home, restaurant, stall, hall, campfire; nonperishable; raw; favourite | the 80% and its parts |
| Hungry-person coverage: a person with col who is in a town can get a cooked meal within a bounded wait | no starvation by design |
| The poorest tenth who slept in a bed and ate that day: **stays at least 85% / 90% / 90%** | the guard on the whole campaign; it must not regress |
| Cooked food held outside an eating place: **zero** | the carry-rule invariant |
| Restaurants and stalls open, meals served, and cooks by town | adoption |
| Full-time cook's median weekly net income against a monster-fighter's: at least the existing maker row | cooking pays |
| Share of departures from a safe place with a recent cooked meal (`well-fed`) or packed nonperishables | agents prepare |
| Game taken per place and places hunted out for more than a few days: **few** | hunting does not strip the land |
| Plots planted, harvests, blights survived | gardening is used |
| Drinks served over a counter against bought bottled | bars are used (set the number after measuring) |
| Apprentices in training, graduations, and masters with pupils, per craft | apprenticeship is used |
| Poisonous raw ingredients eaten by mistake, and who | poison is a live risk, rare, and teachable |

### 11.3 Existing markers that must be restated (do this in C4)

- "Any one gathering or making trade as a person's main work at most 5-6%" and "all gathering
  and making trades together 8-20%" were set for fewer trades and a cook's career near 1%.
  Restate for cooking, hunting and gardening once their real uptake is measured. Either
  cooking is exempt from the single-trade ceiling, or the ceiling counts time spent cooking
  *for others*. Pick one and log it.
- "Days a town's shops had no potion, plain meal or plain weapon to sell: none" cannot hold
  once shops sell no meals. Restate as "no meal available from any source".
- "Fish caught that are eaten or cooked, not sold to a shop" (25/40/50%) should be met or
  beaten.

## 12. Phases

Each phase ends with focused tests, a three-seed `worldlab batch`, and `worldlab compare`
against the previous phase's batch. Run settings follow `docs/CAMPAIGNS.md` (day cap 180,
floors 1 to 3, the canonical 1,000 population for final judgement; 200 is fine for quick
iteration). Recommended order is C0 to C8 in sequence; C7 and C8 depend only on C1 and may run
earlier; C6 depends on C3 (the counter) and on C5's apprenticeship for brewer terms. Reorder
freely to unblock, and log it.

### C0. Measure

Make the idle economy visible before changing it.

- Record the maker of every consumed meal (the loss is in lot ancestry for ordinary meals;
  `crates/sim/src/life/larder.rs`, `lots.rs`, `tuning_trace.rs`). Report a split of meals by
  source (cooked at home, bought-cooked, raw, favourite, and later restaurant/stall/hall) and
  cooks per town, in `worldlab health` and the marker readers.
- Measure how many people hold the cooking skill, at what proficiency; how long a pantry is
  empty; what fraction of cook-hours is spent; and the drinks split (§8.3).
- Reproduce the ~1% baseline on the current tree and record it.

*Exit:* the split is reported for a run; the baseline is recorded; the ramp numbers (§11.1)
are fixed or adjusted with a logged reason.

### C1. Close the sources and set the tiers

- Remove every cooked food item from every vendor `stock` on every built floor (keep
  ingredients, fuel, station access, and drinks). Keep prices of raw plain ingredients low
  enough that a plain meal is always makeable.
- Add the **compile-time origin guard** in Cardinal: refuse a drop, chest, errand, boss-part
  or find origin for a `food`-kind item unless it is a `genuine` favourite (and only by chest).
  Today's content already complies, so this keeps it so.
- Introduce the three tiers (§4): reduced raw feeding, nonperishable items and recipes
  (cured, dried, smoked, hard-baked), the dish-versus-nonperishable representation.
- Introduce the **carry rule** (§5) with its invariant, property test and the agent changes
  (remove the "reserve meals for the road" behaviour; pack nonperishables; eat before leaving).
- Do the **poison judgement** over every ingredient and write the codex lines (§9.5).
- Plain fare needs no slotted skill (§6.2). Surface the contract change.
- Make plain-grade shop ingredients (§9.1).

*Exit:* no vendor sells a cooked-food item; the compiler refuses a found or dropped
non-favourite dish (test with a fixture that has one); no expedition or dungeon party carries
a cooked meal (invariant test holds over a batch); strict tier ordering test passes; every
ingredient has a safe/poisonous/prepared judgement and a reason, and `codex-gaps` is clean; a
bounded-hunger check shows nobody starves for want of food across three seeds; the poorest
tenth marker has not regressed.

### C2. Make cooking the default

- Replace the empty-pantry fallback with the real cooking decision (§6.3); raise plain-recipe
  yield; sitting-based cooking for the household or table; cook before departing; cook
  nonperishables to pack.
- Kitchen quality ladder (§6.1) including the campfire.
- Hosting (§6.5) and the guild hall table via the existing `Mess` work.

*Exit:* the player-cooked share is at least 50% on three seeds with the restaurant still
absent; hosted meals occur; hall tables serve; nobody holds a cooked meal away from a table.

### C3. The restaurant and the bar

- Restaurant as a dwelling feature, menu, serving, capacity, owner; the bar counter at the
  tavern; the bartender; the human protocol (acts, `Observation` fields, `PROTOCOL_VERSION`
  bump, `tests/conformance` fixtures, `docs/protocol.md`).
- Chronicle kinds with telling sentences, weights and schemas; memory notes.
- Agent decisions: dine or drink out, open or close a house, set a menu and prices.

*Exit:* the player-cooked share reaches the ramp (§11.1) up to day 30 on three seeds; no town
goes more than a day without a meal obtainable by a person with col; restaurants and bars
exist in most worlds; protocol round-trip and conformance fixtures pass.

### C4. Street stalls and the economy

- Street stalls (§7.2) with their caps.
- Retune prices, cook income, and career share; restate the markers (§11.3); write the new
  rows (§11.2) into `docs/BALANCE-MARKERS.md` and the readers.
- Story patterns that name cooks ("the cook everyone waits for" can now be told), each with a
  fixture.

*Exit:* markers in §11 are met on 200- and 1,000-player runs, or each miss is logged with the
measured value and reason; the poorest-tenth guard holds.

### C5. Apprenticeship and the cooking extensions

- General apprenticeship (§10.1), first used by cooking; then the extensions in §10.2 that
  concern food, in the order: signature dishes, regulars, hosting's social effects, ingredient
  quests, contests and feasts, family recipes, seasonal menus, leftovers and charity, critics,
  comfort meals for nerve, food that remembers, rival houses.

*Exit:* apprentices graduate into cooks and restaurateurs in most worlds; each extension has
chronicle kinds, sentences, weights, schemas and a story fixture where it adds a pattern;
career-share and skill-pace effects outside cooking are measured and logged.

### C6. Taverns and breweries

- Tavern identity and house drinks first (content and the counter only), then brewery batches,
  ageing and vintages, then rooms, tabs and credit, house events, guild and neutral taverns,
  the rumour market, songs, and the bartender-hears-things extension.

*Exit:* a brewer and a bartender exist in most worlds; a laid-down vintage is later sold;
credit is extended and repaid or defaulted with consequences; every new kind has its telling
sentence.

### C7. Hunting

- The skill (with its distinct name), the work profile and bout, game authoring per floor, the
  depleting stock, dressing and curing into nonperishables, hides and bone into tailoring and
  smithing.
- May start after C1 and run alongside C2 to C4.

*Exit:* game is taken in most worlds; no place is hunted out for more than a few days;
hunters sell meat, hides and cured meat; `check-bridge` passes; determinism holds.

### C8. Gardening

- Production for the `garden` feature and rented plots; seeds, growth, tending, season and
  weather, blight, yield; harvest to kitchen, brewery and apothecary; look-alikes and
  poisonous plants.
- May start after C1 and run alongside C2 to C4.

*Exit:* most dwellings with a plot plant one; harvests reach cooks, brewers and apothecaries;
blights happen and are survived.

### C9. Final verification

- Run the whole gate: `make ci` (check, test, determinism, battle suites), the repository's
  lint targets (`lint-floats`, `lint-banned`), `a2-cardinal check-bridge content content`,
  `a2-cardinal codex-gaps content`, and the cards check. A release build is allowed here
  for the final batch.
- A three-seed `worldlab batch` at the canonical population, compared against the C0
  baseline. Write the final report (§0.7).

*Exit:* `make ci` passes; markers in §11 are met or each miss is logged; documents in §13
describe the world as it is.

## 13. Contract changes to surface (and docs to update together)

Surface each of these in the Decision log and update code, tests and docs in the same change.

- **Content packs.** Vendor stock loses cooked food; new dishes, nonperishables, recipes,
  ingredients and codex lines; new floors' content for game and plots. The **content
  fingerprint changes**: old runs and snapshots no longer load. Cardinal regenerates
  `ids.lock`, `battle.ids.lock`, `text.ids.lock`; commit them.
- **New origin guard** in the content compiler.
- **Carry rule** as a world invariant with a validator and property test.
- **Plain fare needs no slotted skill**: a change to make-validation and to the agent's recipe
  knowledge check.
- **A new food tier** (nonperishable) in content and in `eat_or_drink`/`buy_fare` paths.
- **Protocol:** new acts (post menu, order or serve, host a meal, offer an apprenticeship, and
  so on, as you design them), new `Observation` fields, and `PROTOCOL_VERSION` (and
  `PACK_FORMAT` if needed) bumped; `docs/protocol.md` and `tests/conformance` fixtures updated.
  Enums externally tagged kebab-case, snake_case fields, no 64-bit integers.
- **New skills** (the hunting skill and gardening) extend `SkillName` and `skills.kdl`, and
  their slots compete with cooking, mixing and combat; check the effect on careers and on the
  slot arithmetic.
- **Battle pack:** a hunting work profile and the extension of `work::Kind` and the cardinal
  parser; `check-bridge`.
- **New persistent state**, each with a size note in the memory budget table in
  `docs/architecture.md`: menus, batch stocks, restaurant and bar state, game stocks, plots,
  casks and vintages, tabs, apprenticeships.
- **New `RngTag` values**, append-only.
- **Chronicle kinds** each with sentence, weight, schema (`content/rules/telling/`); new story
  patterns with fixtures (`content/rules/story/`).
- **Balance markers and worldlab readers** (`docs/BALANCE-MARKERS.md`,
  `crates/worldlab/src/marker_*.rs`, health and stage-health), per §11.
- **Docs to update:** `docs/BALANCE-MARKERS.md`, `docs/WHIMSY.md` (the larder and countryside
  sections), `docs/agents.md`, `docs/architecture.md`, `docs/protocol.md`, `docs/CONTENT.md`,
  `docs/content-cardinal.md`, `docs/worldlab.md`, `docs/ROADMAP.md`, `docs/DECISIONS.md`
  (one entry for this campaign's decisions), `docs/STORY.md` (the cook story is now writable),
  and this document.

## 14. Decision log

Append here. One entry per non-trivial design decision you make: what was chosen, the
alternatives you considered, and why. Entries recorded by the planner are below.

| # | Decision | Reason |
|---|---|---|
| P1 | The 80% is a share of meals eaten whose cook is a person; nonperishables, raw and epic favourites make the rest. | Matches "the only alternative is raw foods"; nonperishables were added later as the road food. |
| P2 | Nonperishables are made by cooks only; shops never sell them. | Keeps "shops sell raw only" free of exceptions. Cost: adventurers depend on a cook before a trip. |
| P3 | Epic favourites may be carried. | They are found once and eaten once; the point of finding one. |
| P4 | A bar is the existing tavern with a counter and a bartender. | Owner's choice; fewer places, and gossip and relief already live there. |
| P5 | Plain fare needs no slotted skill (confirmed by the owner, locked decision 17). | The ramp to 80% is impossible while cooking needs a scarce skill slot. Agent to design the exact rule (§6.2). |
| P6 | No unplayed "inn cook". | It is a shop meal in disguise. Street stalls and a plain-fare rule solve the cold start. |
| P7 | The new hunting skill takes a distinct internal name. | "Hunting" already means fighting monsters in code and markers; one name per concept. |

## 15. Campaign log

Append as you go: date, phase, what was done, evidence (test names, batch directories, key
numbers), exceptions and their reasons. The final report (§0.7) goes at the end.

*(empty)*
