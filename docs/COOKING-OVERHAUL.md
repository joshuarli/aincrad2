# Cooking overhaul: the world eats what its cooks make

Status: **Implemented in every phase; not accepted. See the Final report at the end of the Campaign log.** This is one monolithic campaign. It is
written to be handed to an agent that works alone, start to finish, with no one to ask.
Revised after a review of the first draft: the headline metric is now defined exactly (§11.1),
completion has three outcomes and logged exceptions cannot satisfy a locked requirement
(§0.5, §0.6), the old food sources are removed only after the replacement path works (C1a,
C1b), the meal and service lifecycle is a contract (§5, §7.4), the contradictory food rules
are settled (§4, §5, §6.2), and every accepted extension has a behavioural acceptance entry
(§12.1).

## 0. How to use this document (read first)

### 0.1 Who decides what

- **Locked decisions** are the owner's. They are in §2 and marked *Locked* wherever they
  recur. Do not reopen, soften, or work around them. If one turns out to be impossible, do
  not drop it silently: follow §0.5 (halt that phase at its last good checkpoint, log the
  evidence in the Campaign log (§15), carry on with whatever is independent of it). A logged
  exception never turns a locked decision into a met one.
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
`docs/architecture.md`, `docs/protocol.md`, `docs/worldlab.md`, `docs/agents.md`,
`docs/PERF.md`, `docs/INSTRUMENTATION.md`. Then the code named in §3. The hard invariants in `AGENTS.md` bind every phase:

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
4. Meet the phase's exit gate (§12). If a gate misses, tune within the budget in §0.5; when
   the budget is spent, restore the last good checkpoint, log precisely what is missing and
   why, and continue as §0.5 says.
5. Update the docs the phase touches (§13), append to the Campaign log (§15), and only then
   start the next phase.

`make ci` is the final gate. Run it once at the end (and sooner only for a specific
integration risk focused checks cannot cover, saying why first). Determinism has no pinned
hashes: `cargo xtask determinism` runs each case twice in separate processes and requires
identical hashes, so any failure is real nondeterminism. Clippy is not a gate.

You may delegate (subagents, parallel lanes) for independent work: content authoring of the
ingredient judgements, codex lines and dish recipes is the obvious candidate. Keep causal
code changes sequential on one tree.

**Design locally before building.** Before each submilestone that adds state or a verb, write
a short design note in the Decision log (§14): the state, the lifecycle, the failure cases
and the tests that will prove them. Then implement. The note is yours to shape; it is how
this document stays an acceptance contract and not a script.

### 0.4 Version control

**Commit at every checkpoint**: at the end of each phase (C0 to C9) and of each submilestone
named in C5 and C6, on the current branch. Smaller commits are welcome. A commit message states
what was delivered and its measured result. Commit only when the tree compiles and the tests
pass; a checkpoint that ends with an unmet gate is still committed, with the gate named in the
message. The **last good checkpoint** of a gate is the most recent commit at which that gate
held (or, if it never held, the commit with the best measured value that still passes the
tests); record its hash in the Campaign log. End commit messages with the attribution lines
your environment instructs. **Never push. Never rewrite history. Never discard changes you did
not make.** Do not commit generated run output (`batches/`, `/tmp` probes); keep batch
directories out of the commit.

### 0.5 Gates, exceptions, tuning budget and when to stop

This section is the single authority on what happens when something does not work. §0.1 and
§0.6 defer to it.

**Three classes of requirement.**

- **Mandatory functionality**: every locked decision (§2) and every behaviour in the
  acceptance register (§12.1). It is implemented or it is not. A tuning miss does not excuse
  leaving it out, and a logged exception never substitutes for it.
- **Gate markers**: the rows marked *gate* in §11 and the phase exit gates in §12. They are
  measured, and they pass or fail. The 80% endpoint is a gate marker (§11.1). This reuses the
  gate/watch distinction already in `docs/BALANCE-MARKERS.md` (a gate passes with the median
  seed met and no more than a quarter of seeds missing); do not invent a looser acceptance
  system beside it.
- **Watch markers**: printed, logged, never blocking. A watch miss needs a Campaign-log line
  and nothing more. A gate marker never becomes a watch marker without the owner's decision;
  record the proposal in the Decision log and leave it gate until then.

**Tuning budget.** Per unmet gate, per phase: after the first measurement, at most **five
tuning experiments**, each one hypothesis, one change set and one three-seed batch compared
with the previous best (calibration and content only unless the hypothesis is structural; at
most two structural redesigns). Stop early if two consecutive experiments fail to improve the
measured value. When the budget is spent, restore the last good checkpoint of that gate,
record the measured value, the experiments and the best hypothesis for the gap, and mark the
gate *unmet*. The gate is re-opened with a fresh budget once, in C9, against the finished
world, because later phases can raise earlier numbers.

**What the agent does after a miss.** Keep going in every case below except the last
paragraph:

- A gate is unmet and its budget is spent: log it, mark it *unmet*, and continue with
  every phase that does not depend on it. A phase that does depend on it may be built, but
  its own gate is read against the unmet one and the dependence is logged.
- A *target number in this document* is unreachable for a structural reason: hit the closest
  honest number, log the measured value, and propose the revised marker in the Decision log.
  Do not change a marker just to turn a gate green without logging it. The 80% endpoint is
  locked: it is never moved by the agent; its early ramp points may be (§11.1).
- A design question arises: decide, log, move on.
- A test fails: fix the cause. Never weaken a test to pass; if a test is wrong, fix it and say
  so.
- A dependency between phases is hit: reorder to unblock (§12 notes which phases are
  independent) and log it.
- A requirement is pending its phase (a marker whose system does not exist yet): it is
  *pending*, not an exception. Do not log it as a miss before the phase that provides it.
- A locked decision cannot be honoured (impossible, not merely unmet): halt that phase at its
  last good checkpoint, log the evidence, do not start phases that depend on it, and continue
  with independent phases. The final outcome is then *Blocked / partial*.

Stop the whole campaign, leave the tree compiling and the tests passing, and write a clear
note at the top of the Campaign log only if a hard invariant (determinism, the
agents-cannot-see-the-world boundary, the carry invariant, the no-poisoning rule) cannot be
kept, or the tree cannot be brought back to a compiling, test-passing state.

### 0.6 What "done" is

The campaign ends in exactly one of three outcomes. State which one in the final report.

| Outcome | Meaning |
|---|---|
| **Complete** | Every mandatory item in the acceptance register (§12.1) is implemented and has passed its test and its evidence; every gate marker and phase exit gate passed; `make ci` passes; the documents in §13 describe the world as it now is; the Campaign log is complete. |
| **Implemented, not accepted** | Everything mandatory exists and its tests pass, but at least one gate marker or exit gate is unmet after its budget. Each is listed with value, target, experiments tried and the last good checkpoint. |
| **Blocked / partial** | Some mandatory functionality is missing, or cannot satisfy an invariant or a locked decision. Each missing item is listed with the evidence. |

Logged exceptions are evidence, not credit: they explain a non-Complete outcome and they never
move a campaign into Complete. Watch-marker misses are the only misses that leave an outcome
Complete.

### 0.7 Final report

When finished, put a short report at the end of the Campaign log: the outcome (§0.6); what
changed; the measured before and after of every marker in §11, gate and watch separately; the
acceptance register (§12.1) with each entry's status and evidence; every unmet gate and
logged exception; and anything the owner must decide. Keep it short.

## 1. Why

Cooking appears to be idle. At 200 players an earlier estimate put player-cooked meals at
about 1% of meals eaten (`docs/BALANCE-MARKERS.md`, economy), against a marker of 5% / 10% /
20% at day 7 / 14 / 30. That figure is a **historical estimate, not a measurement**: the
instrument has no meal provenance (see the last bullet), and C0 exists to establish or falsify
it. In this document **"player" means any person in the simulation**, heuristic or external:
a thousand-person world is a thousand players. "Person-prepared" means cooked by a person,
as opposed to bought from a shop; the exact headline metric is defined in §11.1. The cause
is structural, not tuning:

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

1. **Person-prepared fresh meals are the great majority of food eaten: 80%** once the world
   has settled, reached along a **ramp**, not a single hard goal (§11.1 defines the metric
   exactly and gives the curve). The 80% endpoint is a gate marker.
2. **Shops sell raw ingredients only.** No shop sells cooked food. Drinks are the exception
   (decision 12).
3. **Loot gives no cooked food.** No monster drop, chest, quest reward, boss part or found
   item may be a cooked dish, **except the special epic favourite foods** (the genuine dishes
   of home in `content/larder/favourites.kdl`). Loot may be ingredients. "Players must cook
   the rest."
4. **Three tiers of food, strictly ordered: raw ingredient < nonperishable < cooked meal.**
   Nonperishables travel well, are better than raw, and worse than cooked. (Read as a
   feeding-quality ordering under comparable conditions; §4 defines the comparison. It is
   not a ranking of price or rarity across every item.)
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
| Lessons | `crates/sim/src/life/making/books.rs`; `docs/knowledge-and-social.md` (proposals) | Lessons exist: a `Lesson` proposal passes one recipe from teacher to pupil for a fee; the pupil gains a `taught-me` tie (respect, trust) to the teacher and the teacher a `taught-craft` deed. There is no standing apprentice/mentor arrangement |
| Careers | `docs/agents.md` | Frontliner, Hunter, Scout, Smith, Broker, Merchant, Townie. **"Hunter" and `could_hunt` mean fighting monsters** |
| Markers | `docs/BALANCE-MARKERS.md`; `crates/worldlab/src/marker_*.rs` | "Meals eaten that a player cooked" 5/10/20%; "Fish caught that are eaten or cooked" 25/40/50%; "Any one gathering or making trade as main work at most 5-6%"; "All gathering and making trades together 8-20%"; "Days a town's shops had no potion, plain meal or plain weapon to sell: none"; "The poorest tenth who slept in a bed and ate that day: at least 85-90%" |
| Run settings | this campaign (the campaign-settings document they came from was retired) | Day cap 180; floors 1 to 3; canonical population 1,000, 200 for iteration; the stall rule is off (`experiments/longevity.kdl` also keeps the run going past the highest floor's boss) |

## 4. The three tiers of food

*Locked decision 4. Numbers are calibration in `crates/base/src/calibration.rs` and content,
never literals in resolvers.*

| Tier | Made by | Travels | Feeds | Risk | Typical use |
|---|---|---|---|---|---|
| **Raw ingredient** | found, caught, killed, grown, or bought plain | yes | stops hunger only (`peckish`); no dish benefits | its raw risk, higher for poisonous kinds | an emergency, or on the road when nothing else is packed |
| **Nonperishable** | a cook, from ingredients, by a recipe (hardtack, jerky, dried fruit, travel bread, pickled and smoked goods) | yes | a modest meal: better than raw, for a shorter or weaker `fed` than a cooked meal | none (cured, dried or cooked through) | what an adventurer packs |
| **Cooked meal** | a cook, in a kitchen, at a sitting | **no** | the full `well-fed` at the dish's grade, with savour and dish benefits | none for a sound dish; a badly prepared one can sicken | home, restaurant, hall table, street stall |

Requirements:

- **The ordering is a feeding-quality hierarchy, tested under comparable conditions.** For
  one person eating one serving of a plain-grade reference item of each tier, the tiers are
  strictly ordered in: feeding duration, grade ceiling (the highest grade a tier can reach),
  and benefit (a raw serving carries none, a nonperishable a modest one, a cooked meal the
  full set). Price is *not* ordered across tiers in general: a rare ingredient may cost more
  than a bowl of porridge, and a premium ration may cost more than cheap street food while
  remaining the worse immediate meal. The one price rule is the floor in §6.4 (a dish costs
  at least its ingredients plus labour). The property test proves exactly this, over the
  authored content, and must not be satisfied by flattening content to a global ranking.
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

- **Two separate predicates.** *Where a meal may be prepared* (a kitchen: field campfire, a
  town's public kitchen, a dwelling's kitchen, a restaurant's kitchen, a stall's stand, a
  guild hall's kitchen) and *where a sitting may occur* (a dwelling's table, own or a host's;
  a guild hall's table; a restaurant's dining room; a street stall; the field campfire it was
  cooked on). Both are stated in content, per place. **Every place where a person can prepare
  a meal must have a legal place to eat it at the same location**, so a public kitchen has a
  communal table (or the like) and the provisioning path is never a dead end.
- **A meal belongs to a sitting.** A cooked serving is created bound to one sitting at one
  location and exists only for it. It is eaten there, or it is disposed of by the stated rule
  below; it is never held outside it. A sitting ends when its last diner leaves, the venue
  closes, the day turns, or its cook is no longer able to attend it (§7.4). How a serving is
  represented (an item with a sitting binding, or a ledger of servings on the venue) is yours
  to design, but the binding must be checkable: "this serving belongs to this sitting, which
  is active, at this location".
- A cooked meal cannot be held in a pantry past its sitting and cannot be carried on an
  expedition, into a dungeon, across a floor, into a trade out of the place, or into a group
  store.
- **What does travel:** the *effect*. `well-fed` is a condition on the eater and lasts 600
  minutes. Eating a good meal before setting out is the normal habit, and agents must learn
  it (see below). Nonperishables and raw food also travel; so do drinks and epic favourites.
- **Enforce it as an invariant, not a convention.** Add a validation (alongside the existing
  world validators) and a property test: every cooked serving in existence is bound to an
  active sitting at the location where its holder (or its venue) is. A location-only check
  ("not outside an eating place") is not enough; the sitting binding is what is checked,
  including after a transfer between permitted venues (a transfer is refused unless it is
  a legal act of the sitting). Resolve ambiguous cases (a meal cooked for a table that leaves
  uneaten; a diner who walks out mid-sitting; a hall's left-over portion) with a stated
  rule, for example: uneaten servings at the end of a sitting are lost, or are given to the
  poor (§10), never carried. The rule is part of the service lifecycle (§7.4).
- **Remove "keep a meal by for the road".** The agent behaviour that keeps `reserve-meals`
  (2) cooked servings in the pantry for travel, and the guild group store holding cooked
  dishes, must change to nonperishables and ingredients. Update `reserve-meals`' meaning
  and `guild_food.rs` accordingly.
- **Named-food effects get a disposition.** Eating is not decided by the ordinary eating
  resolver alone: `consume_named_food` (`crates/sim/src/life/countryside.rs`) applies named
  small rules (`NoKitchen` and `FillsMore` can grant full feeding effects; others lift a
  hangover, ease homesickness, settle a stomach, give light, lift a table, loosen a tongue)
  and a look-alike double's harm. For each, record a disposition in the Decision log:
  *kept as a named exception*, *reclassified into a tier*, or *changed*, with the reason. A
  `NoKitchen` or `FillsMore` food must not become a back door around the tiers or the carry
  rule. Tests cover this path as well as the new classification.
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
new subsystem. The street stall's kitchen is a campfire-class stand (§7.2). Kitchen quality
governs *preparation*; where the result may be *eaten* is the separate predicate in §5.

### 6.2 Everyone can cook plain fare

Cooking must not be a rare career. Today a craft must be slotted, which blocks the
80% target. **Design a rule so that anyone with ingredients and a kitchen (or campfire) can
make plain fare**: plain recipes (difficulty 0 or near it, common tier, no book needed, low
grade) need no slotted skill. A slotted cooking skill is what gives quality, range, speed,
batch size and the finer dishes. **The skill grows only while slotted; unslotted plain
cooking grants no proficiency.** (Settled here; do not reopen.) This is a contract change to `World::make`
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
  measure the other, and log the result. A simple first shape, offered as a default: venue-bound
  prepared batches and one serve operation that checks availability, consumes a portion,
  transfers payment and feeds the diner.
- **Capacity.** One cook serves a bounded number of diners per hour (calibration). Capacity is
  *labour*, not a free number: the hours it describes must be hours somebody works (§7.4).
  Demand beyond that opens room for a second cook and for competing houses, which is the
  point.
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

### 7.4 The service lifecycle contract (restaurants, stalls and bars)

Today's crafting path validates inputs and puts graded output into the maker's pantry, and the
shop-buy path puts goods into the buyer's pantry. A venue serving a non-portable meal can reuse
neither unchanged. Whatever shape you choose, the following must have one explicit answer each,
written in the Decision log before implementation, shared by restaurants, stalls and bars,
identical for heuristic and external controllers:

- **Who serves.** The person (or people) whose labour a sitting needs; a venue with no one able
  to serve does not serve.
- **How labour is charged.** Cooking time and serving time are time the cook spends (they
  cannot be elsewhere); "diners per hour" is derived from that, never granted free.
- **When ingredients are reserved and consumed.** At batch start, at serve time, or at order;
  what happens to a reserved batch that is not sold (lost at the end of the sitting, or given
  away under §10.2 charity, never carried).
- **When payment happens, and to whom.** On the spot, transferred from diner to owner (or
  cook), with the owner's costs (rent, ingredients, wages) a separate matter.
- **The contested last portion.** Two diners want one remaining serving: the order, the tie-break
  (ending in ascending ID), and what the loser is told.
- **Cancellation and departure.** A diner who leaves after ordering or paying; a cook who
  leaves mid-batch. Who is refunded, what happens to the served and unserved portions.
- **Closure and eviction.** The owner cannot pay rent, loses the premises, or dies. Standing
  menus, stock, batches and open sittings end by a stated rule; no meal outlives its venue.
- **The responsible worker becomes unavailable.** If the cook who posted a menu leaves for a
  dungeon or sleeps, does the house keep selling? Either answer is acceptable; **pick one and
  log it.** The constraint is that no meal is ever sold without the labour that made it having
  been spent, and that "open" is something a person (the owner or a hire) keeps up, not a
  flag that survives its keeper.
- **The no-poison policy (§9.5)** applies to every serve, sale and offer.

Lifecycle tests (resolver-level, deterministic) cover at least: the last portion contested by
two diners; a diner cancelling or leaving; closure and eviction with stock and open sittings;
the responsible worker becoming unavailable mid-service; an insolvent owner; and the carry
invariant holding at the end of each. Not an elaborate management subsystem: explicit answers
at the boundaries.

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
food business; cook is an available starting occupation. The **cold-start scenario** in
§12.2 (a newly opened town with no cook) is the test. **Do not add an unplayed "inn cook"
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

- **The judgement is your task, in C1b.** Go through **every ingredient on every built floor**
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
  belief and lesson machinery. Most of the work is to **author more ingredients with
  doubles**, but this is not only authoring. `identify_find` can substitute the actual
  dangerous item ID, and the pantry observation exposes held item IDs; together that
  supports mistaken gathering and harm, but it does not by itself make a persistent belief
  "this dangerous thing is harmless ingredient X" that a person then acts on and later
  corrects. Verify the whole chain and build whatever it lacks (§12.2, the misidentification
  scenario). Knowing which is which is worth paying a teacher for, and a reason to cook and
  to learn from a cook.
- **Rule 4 still holds:** raw is worse than cooked; for poisonous ingredients it is dangerous.
- **Never an act, and never a loophole.** A poisoned meal is an accident of ignorance or a bad
  cook. No verb, proposal, or storylet lets one person poison another, *and* no ordinary act
  (cook, serve, host, sell, commission, give) may be used to knowingly do so. Enforce this in
  the resolver for those ordinary acts, shared by heuristic and external controllers: an act
  that would deliver food the actor's own knowledge identifies as harmful (a known double, a
  known unprepared poisonous ingredient) is refused with a failure; the same act by someone
  who does not know goes ahead and is the accident described above. A test drives a
  knowledgeable external controller at the serving, hosting and selling paths and requires
  refusal.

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
- **"General" is proved, not claimed.** The mechanism is not general until at least one
  substantially different activity (a smith's forge or a tailor's loom, not another food
  craft) exercises the same arrangement end to end with the same code path, chosen by
  ordinary agents without special cases (§12.1, apprenticeship entries). When a term ends,
  a master's death, departure or insolvency ends it with a recorded outcome (released), and
  the apprentice's skill, tools and lesson balance are left in a stated state; a test covers
  an apprentice losing their master.
- **One definition; no human check.** Same `Turn`/`Act` types; no rule asks whether a player
  is human. Chronicle kinds: apprenticed, graduated, left, and a master known for their
  pupils.

### 10.2 Extensions (all accepted)

Build in C5 and C6 unless they are cheap enough to ride along earlier. Each needs chronicle
kinds with telling sentences, weights and schemas, and a story fixture where it adds a pattern.
Those are necessary and not sufficient: a sentence proves an event can be told and a fixture
proves an observer can recognise supplied events, neither proves that simulated people
produce the underlying causal sequence. Each extension therefore also has a behavioural
acceptance entry (§12.1) and is its own submilestone. Breadth is kept; each piece must earn
its place through consequences.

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

Each row has a class (§0.5): **gate** or **watch**, and a phase from which it applies. A row
before its phase is *pending*, not missed. Rows are written into `docs/BALANCE-MARKERS.md`
and the worldlab readers by the phase named; bold rows there are gates.

### 11.1 The headline metric, the ramp and how it is observed

*Locked decision 1. The numbers on the early days are a proposal to be fixed after C0
measures the start; the 80% endpoint is never moved.*

**Fresh-meal share (the 80%).** Over the measurement window, of all successfully consumed
**food servings** (a serving counts when an eat act spends it and feeds the eater), the share
that are **person-prepared fresh meals eaten at a sitting**: home, hosted, restaurant, stall,
hall table, public kitchen, or campfire. The denominator is made of exactly these categories,
reported separately:

| Category | In the numerator? |
|---|---|
| Fresh meal eaten at a sitting, prepared by a person | **yes** |
| Nonperishable (hardtack, jerky and the like), including one a person made | no |
| Raw ingredient eaten as food | no |
| Epic favourite (found cooked food) | no |

Drinks are excluded from numerator and denominator. Ingredients spent in cooking are not
servings eaten. This is the meaning of "player-cooked" everywhere in this document: it is
not "made by a person" (a person also makes nonperishables, which are outside the 80%).

**Who fed whom.** Among fresh meals, measure separately the share **cooked by the eater**
and the share **cooked by someone else** (hosted, restaurant, stall, hall, or a household
member). The headline share alone does not show that the social economy works: a world
where everyone cooks alone could meet 80% while restaurants and hospitality are irrelevant.
So the *other-fed share* of fresh meals is a gate from C3 (proposal: at least a quarter of
fresh meals by day 60, and at least half of people eating a served meal in some seven-day
window; fix both from the C0 and C3 measurements and log them), and the venue split is
reported beside it.

**Ramp** (fresh-meal share, trailing seven-day window ending on the day):

| Marker | Day 7 | Day 14 | Day 30 | Day 60 and after |
|---|---:|---:|---:|---:|
| Fresh-meal share (**gate**, from C2) | at least 20% | at least 45% | at least 65% | **at least 80%** |

The rest is nonperishables and raw food eaten on the road, and epic favourites. The early
days are lower because nobody has a station yet. If C0 shows a materially different starting
point, move the early points, never the 80% endpoint, and log it.

**Baseline.** The "about 1%" in §1 is a historical estimate. The current instrument cannot
see the maker of an ordinary meal (the lot system follows only certain goods and stops
retaining provenance at its bounds). C0 *establishes or falsifies* the figure and reports it
as a range, with a category "maker unknown" if some meals cannot be classed. Do not tune the
instrument to reproduce 1%.

**How the measurement is taken.** Exact enough consumption accounting, without turning
every ordinary meal into a permanently retained narrative object: record a source tally at
the moment of eating (the category and, for fresh meals, whether cook and eater are the
same person), not provenance on lots. Causal provenance (a signature dish, a family recipe)
is kept only for the mechanics that need it, bounded as the lot system is. Diagnostics and
story retention are different requirements.

**Long-horizon observation.** A run ends when the third floor falls or on day 180, and the
house convention reads a final-day value when a world ends before a target day. That does
not demonstrate a settled day-60 economy. For the 80% endpoint, the brewery gates and any
other reading dated beyond the early game: the reading is the median of the trailing
seven-day windows from day 60 to the end of the run, and **a run that ends before the day
has no reading for that gate (unobserved, not met)**. Provide a dedicated **longevity
scenario** (a run that does not end on the floor falling, to day 180; add the run option if
it does not exist, and log it) and judge these gates on it as well as on the standard runs.
Gates are judged across the three seeds by the rule in `docs/BALANCE-MARKERS.md`.

### 11.2 Other markers this campaign adds or changes

Write these into `docs/BALANCE-MARKERS.md` and the worldlab marker readers as each phase makes
them measurable. Starting proposals; fix them against C0 and log the numbers. A gate whose
threshold is "set at C0" is a watch marker until that threshold is logged, then a gate.

| Marker | Class, from | Purpose |
|---|---|---|
| Meals eaten by source: cooked at home, restaurant, stall, hall, campfire; nonperishable; raw; favourite; maker unknown (C0 only) | watch, C0 | the 80% and its parts |
| Cooked by eater against cooked by someone else, by venue | gate (other-fed share), C3 | the social economy works, not only the headline |
| **Hunger adequacy.** Person-hours spent hungry (hungry or beyond), the fraction of person-days a person with col in a town could get a cooked meal within a bounded wait, and whether they could afford one | gate, C1a; thresholds set at C0 | "nobody starves" would be a far weaker check than adequacy: the larder already turns going unfed into conditions and stress, so literal starvation need never occur |
| **The poorest tenth who slept in a bed and ate that day: at least 85% / 90% / 90%** | gate, C1a (existing row, must not regress) | the guard on the whole campaign |
| **Cooked food held outside an active sitting: zero** | gate, C1a | the carry invariant (§5) |
| Money flow: col removed by shop food purchases today against col moved between players and removed by ingredients and operating costs after; total col supply and price trends against C0 | gate, C4; tolerance set at C0 | shop meals were a sink; restaurant payments are transfers. Cook profitability alone does not show the money flow stays healthy |
| Food time: share of waking time spent obtaining ingredients, waiting, cooking and eating, beside the existing outing and progression observations | gate, C2; ceiling set at C0 | the target must not be reached by turning adventurers into full-time provisioners |
| Restaurants and stalls open, meals served, cooks by town | watch, C3 | adoption |
| Full-time cook's median weekly net income against a monster-fighter's: at least the existing maker row | gate, C4 | cooking pays |
| Share of departures from a safe place with a recent cooked meal (`well-fed`) or packed nonperishables | watch, C1a | agents prepare |
| Game taken per place and places hunted out for more than a few days: **few** | watch, C7 | hunting does not strip the land |
| Plots planted, harvests, blights survived | watch, C8 | gardening is used |
| Drinks served over a counter against bought bottled | watch, C3 (set the number after measuring) | bars are used |
| Apprentices in training, graduations, and masters with pupils, per craft, and the career-share and skill-pace effect outside cooking | watch, C5 (effect outside cooking: logged) | apprenticeship is used and does not distort careers |
| Poisonous raw ingredients eaten by mistake, and who | watch, C1b | poison is a live risk, rare, and teachable |
| **Performance at the canonical 1,000-person world.** Wall time per simulated day and per turn, against a C0 baseline and a budget proposed then | gate, C4 | `docs/PERF.md`'s budget is for 200 people; do not assume it transfers. A size note in `docs/architecture.md` is not a performance budget |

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
- "Meals eaten that a player cooked" (5/10/20%) is replaced by the fresh-meal share (§11.1).

## 12. Phases

Each phase ends with focused tests, a three-seed `worldlab batch`, and `worldlab compare`
against the previous phase's batch. Run settings (§3): day cap 180, floors 1 to 3, the stall
rule off, the canonical 1,000 population for final judgement and 200 for iteration. Recommended order is C0 to C8 in sequence; C7 and C8 depend only on C1b and may
run earlier; C6 depends on C3 (the counter) and on C5's apprenticeship for brewer terms.
Reorder freely to unblock, and log it. Requirements that rely on a system a later phase builds
(apprenticeship, breweries, hunting, gardening) are *pending* until that phase (§0.5), not
exceptions. Gates and tuning follow §0.5.

### C0. Measure

Make the idle economy visible before changing it. Measure the truth; do not try to reproduce an
expected number.

- Record the source of every consumed serving at the moment of eating (§11.1), without
  extending lot provenance. Report the split by source (cooked at home, bought-cooked, raw,
  favourite, maker unknown, and later restaurant/stall/hall) and cooks per town, in
  `worldlab health` and the marker readers.
- Measure how many people hold the cooking skill, at what proficiency; how long a pantry is
  empty; what fraction of cook-hours is spent; food time (§11.2); hunger adequacy and money
  flow baselines; and the drinks split (§8.3).
- Establish or falsify the historical ~1% estimate on the current tree at 200 and at 1,000
  people and record it as a range (§11.1).
- Establish the 1,000-person performance baseline and propose a budget (§11.2).
- Add the longevity scenario (§11.1).

*Exit:* the split is reported for a run; the baseline is recorded with its uncertainty; the
thresholds marked "set at C0" in §11.2 are fixed and logged; the early ramp points (§11.1) are
fixed or adjusted with a logged reason.

### C1a. Build the basic provisioning path (additive)

Nothing is removed in this phase. Shop meals still exist. The goal is that a world *without*
them would feed everyone.

- Introduce the three tiers (§4): reduced raw feeding, nonperishable items and recipes
  (cured, dried, smoked, hard-baked), the dish-versus-nonperishable representation.
- Plain fare needs no slotted skill (§6.2), with no proficiency from unslotted cooking.
  Surface the contract change.
- Ingredients and fuel: plain-grade raw ingredients, fuel and station access in shops at
  prices a person with the minimum col can afford for a plain meal (§9.1).
- Kitchen access: affordable public kitchen and campfire, each with a legal place to eat the
  result (§5); the kitchen quality ladder (§6.1) at least in its simple form.
- The carry rule (§5): the sitting-bound serving model, its invariant, property test and
  validator; remove the "keep a meal by for the road" behaviour; pack nonperishables; eat
  before leaving.
- A minimal cooking decision in the agent: a hungry person with ingredients and access to a
  kitchen or campfire cooks plain fare for themselves, and cooks nonperishables to pack. The
  richer weighing (§6.3) is C2.
- Disposition of every named-food effect (§4).

*Exit:* a content overlay in `experiments/` that removes every cooked item from every vendor
stock, run on three seeds with C1a's code, shows **no regression** in hunger adequacy or the
poorest-tenth gate against the C0 baseline; unslotted plain cooking works and grants no skill;
every place with a kitchen has a seat; nonperishables are cooked and packed; no expedition or
dungeon party carries a cooked meal and the carry invariant holds over a batch; the tier test
(§4) passes; the named-food tests pass.

### C1b. Close the sources

Only after C1a's exit gate has passed.

- Remove every cooked food item from every vendor `stock` on every built floor (keep
  ingredients, fuel, station access, and drinks) in the real content.
- Add the **compile-time origin guard** in Cardinal: refuse a drop, chest, errand, boss-part
  or find origin for a `food`-kind item unless it is a `genuine` favourite (and only by chest).
  Today's content already complies, so this keeps it so.
- Do the **poison judgement** over every ingredient and write the codex lines (§9.5).
- Enforce the no-poison policy on ordinary acts (§9.5) and build the misidentification chain
  scenario (§12.2).

*Exit:* no vendor sells a cooked-food item; the compiler refuses a found or dropped
non-favourite dish (test with a fixture that has one); every ingredient has a safe,
poisonous or prepared judgement and a reason, and `codex-gaps` is clean; the hunger-adequacy
and poorest-tenth gates hold on three seeds; the misidentification chain and no-poison tests
pass.

### C2. Make cooking the default

- The real cooking decision (§6.3), replacing the minimal one: cook for oneself, a household
  or guests, before leaving, nonperishables to pack, or to sell; raise plain-recipe yield;
  sitting-based cooking for the household or table.
- The full kitchen quality ladder (§6.1).
- Hosting (§6.5) and the guild hall table via the existing `Mess` work.

*Exit:* the fresh-meal share is at least 50% on three seeds with the restaurant still absent;
the food-time ceiling holds; hosted meals occur and guests accept a second time; hall tables
serve; nobody holds a cooked serving outside an active sitting.

### C3. The restaurant and the bar

- Restaurant as a dwelling feature, menu, serving, capacity, owner, **under the lifecycle
  contract in §7.4**; the bar counter at the tavern; the bartender; the human protocol
  (acts, `Observation` fields, `PROTOCOL_VERSION` bump, `tests/conformance` fixtures,
  `docs/protocol.md`).
- Chronicle kinds with telling sentences, weights and schemas; memory notes.
- Agent decisions: dine or drink out, open or close a house, set a menu and prices.

*Exit:* the fresh-meal share reaches the ramp (§11.1) up to day 30 on three seeds; the
other-fed share gate holds; no town goes more than a day without a meal obtainable by a person
with col; restaurants and bars exist in most worlds; the lifecycle tests (§7.4) pass; the
insolvent-diner, simultaneous-demand and business-loses-its-worker scenarios (§12.2) pass;
protocol round-trip and conformance fixtures pass.

### C4. Street stalls and the economy

- Street stalls (§7.2) with their caps.
- Retune prices, cook income, and career share; restate the markers (§11.3); write the new
  rows (§11.2) into `docs/BALANCE-MARKERS.md` and the readers.
- Story patterns that name cooks ("the cook everyone waits for" can now be told), each with a
  fixture.

*Exit:* the gate markers whose systems exist by now (marked C0 to C4 in §11) are met on 200-
and 1,000-player runs, including the money-flow and performance gates; markers for later
phases are *pending*, not exceptions; the poorest-tenth guard holds; the cold-start scenario
(§12.2) passes.

### C5. Apprenticeship and the cooking extensions

Each item below is a **submilestone**: its own design note (§0.3), its own commit, and its
own entry in the acceptance register (§12.1), where item *n* is C5.*n*. Do them in this order:

1. General apprenticeship, first used by cooking.
2. Apprenticeship adopted by one substantially different craft (a smith or a tailor), then the
   rest as content and agent work.
3. Signature dishes.
4. Regulars.
5. Hosting's social effects.
6. Ingredient quests.
7. Contests and feasts.
8. Family recipes.
9. Seasonal menus.
10. Leftovers and charity.
11. Critics.
12. Comfort meals for nerve.
13. Food that remembers.
14. Rival houses and bad meals.

*Exit:* each submilestone's register entry has passed both its test and its evidence; apprentices
graduate into cooks and restaurateurs in most worlds; the apprentice-loses-master scenario
(§12.2) passes; career-share and skill-pace effects outside cooking are measured and logged.

### C6. Taverns and breweries

Submilestones, in this order (item *n* is C6.*n* in the register), each with its own design note, commit and register entry:

1. Tavern identity and house drinks (content and the counter only).
2. Brewery batches.
3. Ageing and vintages.
4. Rooms and board.
5. Tabs and credit.
6. House events.
7. Guild and neutral taverns.
8. The rumour market.
9. Songs.
10. Bartenders hear things.

*Exit:* each submilestone's register entry has passed both its test and its evidence; a brewer
and a bartender exist in most worlds *as observed on the longevity scenario and the standard
runs*; a laid-down vintage is later sold; credit is extended and repaid or defaulted with
consequences; every new kind has its telling sentence.

### C7. Hunting

- The skill (with its distinct name), the work profile and bout, game authoring per floor, the
  depleting stock, dressing and curing into nonperishables, hides and bone into tailoring and
  smithing.
- May start after C1b and run alongside C2 to C4.

*Exit:* game is taken in most worlds; no place is hunted out for more than a few days;
hunters sell meat, hides and cured meat; `check-bridge` passes; determinism holds.

### C8. Gardening

- Production for the `garden` feature and rented plots; seeds, growth, tending, season and
  weather, blight, yield; harvest to kitchen, brewery and apothecary; look-alikes and
  poisonous plants.
- May start after C1b and run alongside C2 to C4.

*Exit:* most dwellings with a plot plant one; harvests reach cooks, brewers and apothecaries;
blights happen and are survived; the failed-harvest scenario (§12.2) passes.

### C9. Final verification

- Run the whole gate: `make ci` (check, test, determinism, battle suites), the repository's
  lint targets (`lint-floats`, `lint-banned`), `a2-cardinal check-bridge content content`,
  `a2-cardinal codex-gaps content`, and the cards check. A release build is allowed here
  for the final batch.
- A three-seed `worldlab batch` at the canonical population, and the longevity scenario,
  compared against the C0 baseline. Re-open each unmet gate once with a fresh budget (§0.5).
- Check every row of the acceptance register (§12.1) and every scenario (§12.2). Write the
  final report (§0.7) with its outcome (§0.6).

*Exit:* `make ci` passes; every gate marker and exit gate is met or listed as unmet with its
evidence; the register is complete; documents in §13 describe the world as it is.

### 12.1 Acceptance register

One row per accepted behaviour. A row is **accepted** only when both columns are satisfied:
the *test* (a deterministic resolver, scenario or property test) shows the mechanism works,
and the *evidence* (read from the batch, the chronicle or a purpose-built scenario) shows
ordinary agents use it through the ordinary `Turn`/`Act` types, in a causal sequence where
**an earlier experience changes a later choice**. A counter that rises, or a chronicle line
that can be told, is not evidence. Where a causal claim is the point, the test is a scenario
in which two cases differ only in the earlier experience and the later choice differs. The
agent may add rows and may sharpen the wording of a cell; it may not delete a row.

| Behaviour | Phase | Test | Evidence agents use it |
|---|---|---|---|
| Plain fare without a slotted skill | C1a | unslotted person makes plain fare in kitchen and campfire; cannot make a fine dish; gains no proficiency | most fresh meals are made by people without the skill slotted; slotted cooks make finer dishes more |
| Nonperishable food packed | C1a | recipe, tier test, packing and eating on the road | departures carry nonperishables and eat a cooked meal first (departure marker) |
| Carry rule | C1a | sitting-binding validator and property test; transfer refused | zero cooked food outside a sitting over every batch |
| Hosting | C2 | offer, accept, decline; non-resident; hall table | a guest who was hosted is more likely to host or visit back (paired scenario); hosted meals raise the relationship |
| Restaurant lifecycle | C3 | §7.4 tests (last portion, leaving, closure, worker unavailable) | restaurants open, serve, and close in most worlds; owners respond to losses |
| Bar and bartender | C3 | serve-at-counter test shared with food | drinks served over counters in most worlds; bartenders hold the counter |
| Street stall | C4 | price and grade caps enforced | new cooks start at stalls and some move to houses |
| Misidentification chain and no-poison policy | C1b | misidentify, act, suffer, learn, behave differently; knowledgeable controller refused on serve, host, sell | poisonous mistakes are rare, happen to the unknowing, and fall after teaching |
| Apprenticeship (general) | C5.1 | term, lessons, labour, end outcomes (graduated, left, released); master loss | apprentices graduate into cooks and restaurateurs in most worlds |
| Apprenticeship beyond cooking | C5.2 | the same code path serves a smith or tailor; no cooking name in the mechanism | smiths or tailors are apprenticed by ordinary agents in most worlds |
| Signature dishes | C5.3 | a cook's best dish carries their name; diners remember it | diners seek a named dish out; cook's name carries into the "cook everyone waits for" pattern |
| Regulars and a "usual" | C5.4 | two identical houses differing only in a prior visit | returning diners choose the house they know; cooks learn a regular's comfort food |
| Hosting's social effects | C5.5 | relationship change per hosted meal | hosts and guests form lasting relationships |
| Ingredient quests | C5.6 | a house posts a want; gatherers take it; payment | gatherers act on posted wants; named fish find a market |
| Contests and feasts | C5.7 | contest on the cooking bout; a feast cooked by many hands | contests and feasts take place and draw entrants and diners |
| Family recipes | C5.8 | a recipe passes between characters with lineage kept in the chronicle | recipes pass within families and partners; the lineage is told |
| Seasonal menus | C5.9 | menus change with season and weather | menus differ by season in the same house; a cold snap fills soup kitchens |
| Leftovers and charity | C5.10 | unsold servings at close are given, not carried | the poorest-tenth gauge benefits; houses and guilds give |
| Critics | C5.11 | a critic visits, rates, posts to the notice board | ratings change where diners go (paired scenario) |
| Comfort meals for nerve | C5.12 | the right dish relieves its stress mark | injured or stressed agents choose the dish and recover faster |
| Food that remembers | C5.13 | tag set at cooking, used by the telling | tagged meals are retold; the tag is bounded and does not retain every meal |
| Rival houses and bad meals | C5.14 | competing houses in one town; a bad meal sickens and costs reputation | diners leave a house after a bad meal; rivals adjust menus or prices |
| Tavern identity | C6.1 | keeper, house drink, house dish, reputation | patrons favour taverns by reputation |
| Brewery batches and failure | C6.2 | multi-day batch, supply, a spoiled batch | brewers plan stock; gatherers sell them grain, herbs, honey and fruit |
| Ageing, vintages, local character | C6.3 | a named vintage laid down, aged, later sold; same recipe differs by town | a vintage is later sold or inherited; drink moves between towns |
| Rooms and board | C6.4 | inn rest at a tavern with rooms | travellers rent rooms; keepers earn from them |
| Tabs and credit | C6.5 | credit extended; repaid or defaulted with consequences, through the commitment machinery | a keeper's credit choices differ by who is trusted; defaults cost the debtor |
| House events | C6.6 | events held on schedule | agents attend events and pastimes feed on them |
| Guild and neutral taverns | C6.7 | ownership and neutral ground | feuding groups meet at neutral taverns |
| Rumour market | C6.8 | facts bought and sold | facts bought at a tavern change a later decision |
| Songs | C6.9 | a deed becomes a song that spreads | fame from a song reaches people before the news does |
| Bartenders hear things | C6.10 | a secret told, passed on through gossip | secrets told to bartenders surface elsewhere |
| Hunting | C7 | bout, depleting stock, dressing, curing | hunters sell meat, hides, cured meat; no place stays emptied |
| Gardening | C8 | plant, tend, harvest, blight | plots are planted and harvested; produce reaches cooks and brewers |

### 12.2 Difficult scenarios

A compact set of deliberately hard worlds or fixtures, authored once and kept as tests
(`tests/` or `experiments/`, whichever the neighbouring scenarios use). They guard against a
world that is green on average and wrong at the edges. Each runs as a scenario or a focused
world test, not only in the standard batch.

| Scenario | What it must show | From |
|---|---|---|
| Cold start: a newly opened town with no cook | everyone with col eats within the bounded wait, using shops, a public kitchen and a stall; no "inn cook" | C1a, again C4 |
| Misidentification chain | a person mistakes a dangerous find for a harmless one, acts on it, falls ill, learns the truth, and later behaves differently; a knowledgeable controller cannot use ordinary acts to poison | C1b |
| Insolvent diner | a diner without col is refused cleanly; no negative balances; a charity route exists | C3 |
| Simultaneous service demand | many diners arrive for few servings; tie-breaks are deterministic and fair; none is double-served | C3 |
| Business loses its worker | the cook leaves or dies; the house follows the §7.4 rule; no meal outlives the labour that made it | C3 |
| Apprentice loses their master | the term ends with a recorded outcome and a stated state for the apprentice | C5 |
| Failed harvest | blight or drought empties plots; cooks and brewers adapt through shops and other gatherers; no one goes unfed | C8 |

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
  `crates/worldlab/src/marker_*.rs`, health and stage-health), per §11, with the
  gate/watch class of each row; the longevity scenario run option.
- **Performance.** A 1,000-person baseline and budget in `docs/PERF.md`, whose existing budget
  is for 200 people.
- **Docs to update:** `docs/BALANCE-MARKERS.md`, `docs/PERF.md`, `docs/WHIMSY.md` (the larder and countryside
  sections), `docs/agents.md`, `docs/architecture.md`, `docs/protocol.md`, `docs/CONTENT.md`,
  `docs/content-cardinal.md`, `docs/worldlab.md`, `docs/ROADMAP.md`, `docs/DECISIONS.md`
  (one entry for this campaign's decisions), `docs/STORY.md` (the cook story is now writable),
  and this document.

## 14. Decision log

Append here. One entry per non-trivial design decision you make: what was chosen, the
alternatives you considered, and why. Entries recorded by the planner are below.

| # | Decision | Reason |
|---|---|---|
| P1 | The 80% is the **fresh-meal share** (§11.1): person-prepared fresh meals eaten at a sitting, over all food servings eaten; nonperishables (even person-made), raw and epic favourites make the rest; drinks excluded. | Matches "the only alternative is raw foods"; nonperishables were added later as the road food. The first draft said "made by a person", which put person-made nonperishables in two places at once. |
| P2 | Nonperishables are made by cooks only; shops never sell them. | Keeps "shops sell raw only" free of exceptions. Cost: adventurers depend on a cook before a trip. |
| P3 | Epic favourites may be carried. | They are found once and eaten once; the point of finding one. |
| P4 | A bar is the existing tavern with a counter and a bartender. | Owner's choice; fewer places, and gossip and relief already live there. |
| P5 | Plain fare needs no slotted skill (confirmed by the owner, locked decision 17). | The ramp to 80% is impossible while cooking needs a scarce skill slot. Agent to design the exact rule (§6.2). |
| P6 | No unplayed "inn cook". | It is a shop meal in disguise. Street stalls and a plain-fare rule solve the cold start. |
| P7 | The new hunting skill takes a distinct internal name. | "Hunting" already means fighting monsters in code and markers; one name per concept. |
| P8 | Self-cooked and other-fed meals are measured separately, and the other-fed share is a gate from C3. | A world where everyone cooks alone could meet 80% while restaurants and hospitality were irrelevant. |
| P9 | The tier ordering (decision 4) is a feeding-quality hierarchy under comparable conditions; price is not ordered across tiers. | A global price ranking would force a rare ingredient to cost less than porridge and flatten the economy to satisfy a test. |
| P10 | Unslotted plain cooking grants no proficiency; skill grows only while slotted. | The original §6.2 contradicted itself; this is the least surprising reading of decision 17. |
| P11 | The old food sources are removed only after the replacement path works (C1a before C1b). | Removing first and repairing after hides a starvation period inside the phase. |
| P12 | Logged exceptions cannot satisfy locked requirements; there are three outcomes (§0.6) and a bounded tuning budget (§0.5). | The first draft let a campaign claim success with a thorough log and an unmet locked endpoint. |
| P13 | The 80% endpoint is a gate marker, not a watch marker. | It is a locked decision; the existing "meals eaten that a player cooked" row was a watch marker. |
| C1a.1 | **Tiers and plain fare.** A nonperishable is a `DishDef` with `keeps`, still an `ItemKind::Food`, rather than a new `ItemKind`. Eating it feeds for `ration-fed` (600 per mille) of a meal's time at no better than `ration-grade` (3) and gives its savour at `ration-savour` (500 per mille); raw stays `peckish` (240 minutes, no savour). Plain fare is derived, not flagged: a dish recipe at a kitchen or campfire that is the craft's own trade (no book), common tier or below, no harder than `plain-difficulty` (0), standing for no days. `plan_make` lets an unslotted person follow it at a beginner's hand and `grow_craft` still needs the craft slotted, so unslotted cooking teaches nothing; `can_follow` in `a2-model` carries the same rule to the agent. A kitchen caps the grade of what it makes (`campfire-cap` 2, `public-kitchen-cap` 3, `home-kitchen-cap` 4; a restaurant's is C3), derived from where the cook stands. Tests: `larder/provisions.rs` (plain fare unslotted at kitchen and campfire, finer dish refused, caps, tier ordering over every authored item, ration feeding). Alternatives: a new `ItemKind::Ration` (touches every `ItemKind` match, the ledger, the icons and the codex for nothing the flag does not do); a `plain` flag on `RecipeDef` (a second place to keep in step with the book and difficulty). Also here: five new ration and plain recipes in `larder/provisions.kdl`, plain recipes made cheaper (salt dropped from porridge and eggs), and the town kitchens made cheap at every floor (3 to 8 col an hour; they ran from 6 to 481, which priced cooking out of every town above the third floor). | A flag keeps `buy_fare`, `eat_or_drink`, the codex and the Eaten tally unchanged. Deriving plain fare means a book or a harder recipe is never plain by accident. |
| C1a.2 | **The carry rule.** State: `Larder.sitting: Option<Sitting{at,day}>` (8 B) and counters in `Larder.tally` (wasted, departures, departed fed, departed packed; 8 B). A cooked serving is a pantry stack of a cooked dish (`Content::cooked_dish`: food, neither `keeps` nor `genuine`). Binding: `add_graded` of one is refused where `fare.seats` names no table and otherwise opens/refreshes the holder's sitting at their place and day; the last cooked serving leaving the pantry closes it. A sitting ends, and every cooked serving still held is thrown away (`Loss::Discarded`, counted in `tally.wasted`), when the holder or anyone in their group starts an action that leaves the table (`Travel`, `Rest`, `RestToHeal`, `Hunt`, `Explore`, `FightBoss`, `Forage`, `Fish`), when travel lands, at midnight, and at death (no heir receives a serving). Waiting, making, talk and care are done at the table. The legal acts of a sitting are eating it, and handing a serving to someone at the same place (a gift, or a commission or exchange that settles with both at the table): `cooked_hand_over_ok` guards proposal, settlement, deadline and wind-up paths; stores (a dwelling's, a guild's) refuse cooked goods. The validator (`validate_sittings`, in `validate_invariants`) requires every cooked serving to be held by a living person whose open sitting is today, at the place they stand, which has a seat, and no sitting without servings, and no store holding one. Tests: `life/sitting.rs` (binding, leaving, party, midnight, hand-over, validator breakage, every kitchen place has a seat, death, and a randomised property test of cooking, eating, trade, travel and sleep over four seeds). Why: servings cannot be lost track of and the batch can read `carry` off any snapshot. Alternative: a ledger of servings on the venue (needed for restaurants in C3; the pantry binding does not preclude it). Agents: `reserve-meals` now counts food that keeps and ingredients safe raw (`carried_food`); no dish is bought to be kept; a person setting out (next plan step leaves a safe place) with at most `departure-margin` minutes of meal left eats a cooked meal first (bought, or in the pantry) and food that keeps is not eaten in town; short of the reserve they cook food that keeps (`pack_rations`). Group store and mess take food that keeps only. Departures are counted (fed, carrying food that keeps) for the watch marker. | The carry invariant must be checkable and cheap; binding at `add_graded` catches every funnel (cooking, buying, gifts, trade) without touching each. |
| C1a.3 | **Named foods and the cooking decision.** Dispositions of `consume_named_food`: look-alike double harm - kept (heat does not remove it); `no-kitchen` and `fills-more` on a raw find - changed: a raw named food feeds as food that keeps (ration terms, one meal), since raw is the lowest tier and a find that fed two meals would beat a cooked one; `fills-more` on a cooked dish - kept as a named exception (it stretches the meal eaten at its table); `no-kitchen` on a cooked dish - reclassified: it is a meal like any other (the rule duplicated the dish's own feeding); ends-hangover, eases-homesick, settles-stomach, gives-light, lifts-table, loosens-tongue and the condition-giving rules (warms, wakes, keeps-walking, sound-sleep, steadies-nerve, sharpens-notice) - kept: they are effects, and an effect travels like the fed condition does. Cooking decision (agent, `larder::candidates`): a person whose meal has worn off and who can be sold none they can afford, or who is setting out with a meal to top up, and who can follow a recipe (plain fare needs no craft), has a fire here (not in a labyrinth or boss room) and can lay in the makings from what they hold and the shops here sell, buys them and makes the cheapest meal cooked to be eaten at once; scored as a meal (`eat-score`) when worn, as stocking up when topping up; the choice is made with the same `outweighs` rule as every timed thing; a person whose last turn failed does not repeat it. `plain_meal` (what a day's board costs, which sets how much a person keeps back) is the cost of the cheapest plain fare to cook where no shop sells a meal. The empty-pantry fallback is gone. | Same Turn/Act types; nothing reads a hidden flag: the whole decision is from the view, content and shop prices. |
| C1a.4 | **A hungry person does not wait on a promise to eat; what keeps is eaten when the cooking cannot be done now.** First tuning experiment of the C1a exit run. The 180-day overlay run (g2) met the fed-share and day-30 thresholds but hungry shares on days 2-7 were two to four times the baseline's: a person waiting for a promised meeting (the promise check refuses any timed action while a window is open) never cooked, and one holding a ration never ate it because the ration was reserved for the road whenever cooking was planned. Now `larder::candidates` drops the cooking if it is not wanted before choosing the meal, and a person who already holds the hungry condition cooks whatever the plan or promise (a promise is still kept by someone whose meal has only worn off). Seed 3, days 2/3/5/7 hungry: 195/150/225/260 per mille before, 100/95/120/120 after. | Decision from the view only (`hungry` is the fare block's `floor` condition the person holds). |
| C1b.1 | **Sources closed.** Every cooked dish is out of every vendor `stock` on all ten built floors (168 lines: the overlay `experiments/no-shop-meals.kdl` of C1a listed them and is deleted; the real tree now holds the same removal). Cardinal refuses, when the tables are validated (`crates/cardinal/src/origins.rs`), a cooked dish that a shop stocks, a creature drops, a boss or quest leaves, an errand pays or a chest, key, ingredient or book table names, unless it is a `genuine` favourite and the source is a chest (no chest names a dish today; the favourite in a chest is rolled by the sim); the battle pack's bridge check refuses a broken boss part that yields a dish. Shops stock no nonperishable either (decision P2), so any food-kind item in a stock is refused, not only cooked ones. Tests: `origins::tests` (the shipped floor stocks no dish; a drop, a genuine favourite as a drop, a shop line and a boss reward are each refused with the source and dish named). Four existing tests that assumed a tavern stocks bread or toast were rewritten to the new world (tavern overlay-removal test now takes `Warm Milk`; first-floor cheapest food is the cheapest grocery; the haggle/resale test buys pepper). | A guard on the tables, not on the files, is what keeps a later overlay, card import or floor from re-opening the door; the tier property test and the carry rule do not cover a world that hands out meals. |
| C1b.2 | **The poison judgement and its mechanism.** The prepared judgement of 431 ingredients (298 `ingredient` blocks and 133 fish) was reviewed, not applied blindly: it flagged 109 (25%); the review kept 101 (23%). Seven of its additions were put back to safe because the harm is marginal or a find is made to be eaten as it is (eggs, red gate persimmon, beech nuts, pear kernels, fire lily bulb, caldera lotus root), the hard-salted fowl and the salted goat lose the risk they carried as cured meat, and the dried red beans (a staple, adzuki type) were made mild and cook-through, not serious and soaked. Of the rest: 16 doubles' `harm=` raised to a sickness or poison (six more were already right); 15 ingredients and fish need a step of preparation (soak: bitter cassava; boil: young bamboo shoots, three ferns, two rowans; dress: five barbels, three reef predators), the others are made safe by cooking alone, as the single raw-risk always modelled. Mechanism, kept minimal: `raw-risk "<condition>" chance=N` on an ingredient or a fish (absent chance = the pack's shared `raw-risk`); `prepare "soak|boil|dress"` beside it; `step "..."` on a recipe; stored in two new content tables, `Content.hazards` (replacing `IngredientDef.raw_risk`, so a fish carries one like any ingredient) and `Content.recipe_steps` (a side table, so no `RecipeDef` literal changed). `PACK_FORMAT` 53. Conditions: `violent-sickness` (24 h) and `poisoning` (48 h), with no slot, so a meal eaten ill feeds and does not cure; the 400/500 per mille chances are content. Preparation in the sim: an ingredient that needs a step is not taken for a line of any dish or drink that does not perform it (one rule in `a2_model::reckon::ingredients_from`, the agent's own checks use the same `Content::sound_in`); cardinal refuses a food or drink recipe that names such an ingredient and lacks the step, and a step that prepares nothing. When it is made, each prepared ingredient fails with the hazard's own chance times the share of the cook's craft that does not reach (a master never fails; someone whose craft reaches nowhere fails as often as the thing would have harmed); a failed step spoils the batch (the work was done and is spent) and sickens the cook. Sickening the diners is the bad-meal work of a later phase: it needs a per-serving mark this phase does not add. Medicines and woven goods are not swallowed and take no step. Four new look-alike doubles (meadow crocus for kind leek, bitter conker for peeled chestnut, flag shoot for cattail shoot, ledge bell for ledge garlic) use the finds whose slot was free; each has its item, ingredient, cooked dish, recipe, codex lines and icons. The full table, with a reason per row, is `docs/ingredient-judgement.tsv`; a sim test requires every ingredient and fish to be in it once, the content to agree with each verdict, and the codex to say the reason of every non-safe one. | The shared 250 chance could not tell a mushroom from a bat and a fish could carry no risk at all. Putting hazards in a table keyed by item reaches both without a second path in the eating code. |
| C1b.3 | **Knowing a double.** `identify_find` already substituted the double for its twin and the pantry already holds the double under its own name; what was missing was a belief that is acted on and corrected. A fact `ingredient-harm` (an item; 1 = eating it harms) now follows the pattern of `zone-venom`: a person who takes a double for its twin holds it at the least confidence a belief can have as 0, harmless; a person made ill by a double (raw, or in the dish of it, which keeps its harm) holds it as 1 at full confidence from then on; anyone told 1 by someone they trust holds it too (it travels like any fact, and lying about it is refused). Held, it is acted on: the finder is not fooled again (the double is spotted outright), a hungry person does not eat it as a safe raw supper, a cook does not cook with it (`avoided_kinds` filters it from the pantry the dish is made from; a recipe that names it is not made), and nobody hands it on (C1b.4). The agent reads the belief through the same view as an external controller's observation; no world state is read. The pantry observation is unchanged: a double is held under its own name, as the countryside rules said when they made it a real ingredient, so the mistake is a mistake of belief, and the codex line a person can read is what a keen controller would learn it from. A mistake and a warning on the same day: the existing rule that what a person saw for themselves that day is not undone by hearsay that day holds, so the word a stranger gives the same afternoon does not move them until the next day. Alternatives rejected: masking the double as its twin in the observation and translating every act back (it touches every funnel that names a kind, to model what the name already does); a per-person list of known doubles in `Larder` (no teaching, no telling, a second store beside the beliefs). | The belief machinery already does revision, trust and spreading, and the decision evidence already measures wrong beliefs; a new store would have none of that. |
| C1b.4 | **No poison by an ordinary act.** One function, `World::refuse_harmful_food(giver, kind)` (with `bundle_known_harmful` over a bundle), says an act that would put food into another's hands is refused when the actor's own knowledge says it harms, and `NotAllowedHere` is the failure (a dedicated `Failure` waits for the protocol bump of the restaurant phase, which will call the same function from its serve and host acts). It guards every hand-over that exists: `GiveGift` of food, an exchange proposed or settled (a sale, a trade, a commission's payment or wares: all through `cooked_hand_over_ok`), and cooking (`plan_make`: a dish named for a known double is never begun, a dish of any ingredient never takes one). The same acts by someone who does not know go ahead and are the accident it is. A raw ingredient that carries a hazard is not covered: it is an ingredient, everyone knows eels want cooking, and a gatherer who sells a cook raw cassava is not poisoning anyone; a cook cannot make a prepared thing into a dish without its step. Test `a_controller_that_knows_a_thing_harms_cannot_hand_it_on_by_any_ordinary_act` drives an external controller through gift, sale, cooking and the dish. | The restriction is on the knowing, as the locked decision says, and one function keeps C3's paths from drifting. |
| C1b.5 | **Evidence for the register row.** A tuning-trace event `Harmed` (who, what, whether they knew, and whether it was a double, a raw thing eaten with its risk known, or a step gone wrong) feeds a worldlab reader, "Poisonous raw ingredients eaten by mistake, and who" (watch, section What it costs, read at days 7, 14 and 30): the share of the living made ill by mistake in the week, with the knowing and unknowing counted apart, those who hold the warning by being harmed and those only told, those harmed twice by the same double, and the harms by week of the capture. Bands are at most 3%, 2% and 1% of people. | Rare, falling after teaching, and fallen on the unknowing are three claims; each is a field of the reading. |
| C1b.6 | **The fresh-meal reader, corrected.** `meal_share` classed every non-favourite `Food` serving with a person as maker as person-cooked, so food that keeps (rusks, gruel cakes, hardtack) a person made was in the numerator; §11.1 puts food that keeps, whoever made it, in the denominator only. Now a serving is a fresh meal when it is a cooked dish (`Content::cooked_dish`: food, neither keeps nor genuine) with a person as cook, eater or other; food that keeps is its own class `food-that-keeps`. Every cooked dish is bound to its sitting by the carry invariant, so every fresh meal counted was eaten at a table; no sitting field is needed in the capture. Keys renamed in `worldlab health` `meals` (`person_cooked` to `fresh_meals`, `person_cooked_share` to `fresh_meal_share`); the economy row "Meals eaten that a player cooked" reads the fresh-meal share (its 5/10/20% bands are restated in C4 as §11.3 says). Test `food_that_keeps_is_never_a_fresh_meal_whoever_made_it`. Alternative rejected: a sitting flag on the `Eaten` event (redundant with the carry invariant, and a trace format change). | The ramp of §11.1 is judged on this reader from C2; the old reading (94-98%) was mostly food that keeps. |
| C1b.7 | **Review of the no-poison hook.** Every path that puts food in another's hands was walked: gift (`give_gift`), exchange proposed, accepted and settled, commission handover, wares and wind-up (`can_hand_over`/`cooked_hand_over_ok`), the guild store (`group_stow`), cooking (`plan_make`), the guild mess (serves only food that keeps from the guarded store), selling to a vendor (the goods are destroyed, not resold), picnics (the host eats; the friend gets a mood). Gaps found and closed: (1) a home's store was unguarded although housemates, heirs and later tenants take from it: `stow` now refuses food the stower knows harms; (2) eating a double whose harm sours the whole table (`worn-down`, four doubles on floors 5-8) harms everyone of the eater's company there: a knowing eater is refused (`refuse_harm_to_company`) while any of the company stands with them, alone it is their own affair; (3) the agent would eat a held dish cooked of a double it had learned harms: `meal` now leaves it. All refusals are `NotAllowedHere` until the dedicated failure of the restaurant phase. The `Harmed` trace is sound (`knew` is read before the lesson is learned; a raw hazard is always known; a slip never is); the reader counted a double eaten knowingly as a mistake and counted the dead in the numerator: it now counts only mistakes of the living and reports knowing harms apart. Not changed: the companions soured by a table-souring double eaten by mistake are not traced (the reading is of the eater). Tests in `countryside/chain.rs` (household store, table-souring double, dish of a known double) and `stage_health` (reader). | Contract change: `Stow` and `Consume` gained a refusal (surfaced). |
| C1b.8 | **The poorest-tenth guard at day 7: diagnosis and its two experiments.** Cohort (20 lowest wallets, three seeds, day 7, C1b against a C0 rerun of 9f3db14 that reproduced C0's 350/350/350 exactly): L1-2 makers without a home in the Town of Beginnings with 0-46 col (brewers 5-7 a seed, merchants, cooks, smiths); about a quarter are brewers who spent their wallets on brewing materials and armour by day 5, never eat a dish or sleep, and stay so through day 30, in both trees (a maker trap that predates this campaign). Meals are not what differs: 13-16 of 20 ate a dish in both trees. Beds are: over the three seeds 12 homeless cohort members slept in a bunk in C0 and 4 in C1b, although C1b's had 14-46 col and chose a bunk. Traced decision by decision, they had no counted night because (a) at bedtime cooking (a meal that has worn off scores `eat-score` 5000) outranks the bed (`night-urge` 3000) where C0's shop meal was eaten in passing beside it; (b) the turn after carries a failed act (an answer too late, an offer to someone gone, a purchase short), and the bed candidate is withheld after any failure whatever it was; (c) an idle wait or late cooking carries them past the start of their night; and, in both trees, (d) a plan whose step is an instant act (a maker's `tell`/`propose` round) blocks every bed. A plain meal costs 5 col (barley 3, two hours' kitchen at 2 for two servings, one of which is lost with the sitting) against 3 col of shop porridge; the wallet, starting-wallet and kitchen-fee levers do not explain the gap (the cohort could pay for the bunk it chose). Experiments (seeds 1-2, day cap 60, against a reference of the same tree): **E1** cooking waits for the morning in the person's night unless they are hungry: poorest 200/150, 200/150, 150/100 at days 7/14/30 against 200/100, 250/300, 250/200, fresh-meal share and day-30 hunger worse; rejected. **E2** the bed is withheld only after a failure a bed could cause (`InsufficientCol`, `NotAllowedHere`): seed 2 300/150/105 against 100/300/200, and seed 1 stopped on day 12 on a kept-fight invariant (`combatants == players + count` broken by a raid's boss fight), a defect outside cooking surfaced by the changed trajectory; inconclusive and not kept. Both reverted; the best checkpoint is the tree without them. Best hypothesis for the gap: (b) together with (a): bedtime cooking puts a failure-prone turn between the person and their bed; the fix is E2 once the kept-fight invariant is repaired, judged on three seeds. | The owner capped the work at two experiments; the gate is **unmet** at day 7 and recorded as such. |
| C7.1 | **Naming.** The skill is `stalking` (`SkillName::Stalking`), the career that slots it `stalker`, the verb `stalk` (`Action::Stalk { hours }`), the animals `game` (`GameId`, `game` declarations), the work kind `stalk`. "Hunting", `could_hunt`, `Hunt`, the Hunter career and the "hunter" of the markers keep meaning fighting monsters; the word "hunting" for game appears only in telling and codex lines where context makes it plain. Alternatives: `trapping` (only snares, and a bow is not a trap); `game` as the skill name (one word for the skill and the animals). | One name per concept; nothing existing is renamed. |
| C7.2 | **Game as content.** A `game` declaration (world pack, `floors/<n>/game.kdl`, beside its meat and words) names its place (a field), `stock` (head the place holds at most), `regrow` (head a day), `wariness` (read against stalking reach plus `Notice`, as a fish's strength is), `hide` and `bone` (units of the existing bulk stocks a dressed kill gives, so hides and bone go to tailoring and smithing by the recipes that already burn them), optional `from-hour`/`to-hour`, `weather` and `season` lines. It names its `meat`: an ingredient of a new food group `game` whose own `from` is `how="game"` (`Origin::Game`), with a `raw-risk` (uncured game is dangerous raw). Several game give one meat (four meats for 29 game: Field Hare, Game Bird, Venison, Wild Pork), since venison is venison whatever deer it came off, and since a meat for each game would have tipped the ingredient judgement under its three-quarters safe-raw majority. Seasons are the real calendar's (`Season`, from the day of the year: winter from midwinter, day 14; spring 104; summer 196; autumn 290); a game with `season` lines is out of the place in any other. Tools are `tool` of kind `game` (snare, bow, spear): `grade-shift` and `opens`, as a rod's. Each game is in exactly one battle `work-bout kind="stalk"` (its `game` list); `check-bridge` refuses a game in none or two. The existing Field Hare (a forage of West Field until now) becomes West Field's first game. Alternatives: game as a monster with `flees` (it would fight, drop loot and teach combat, which is the confusion the name rule avoids); a per-place `game` list on the location (one thing split over two files). | Follows the water/fish shape the world already reads; no second scheduler. |
| C7.3 | **The stock (state).** `World.game: Vec<GameStock>` indexed by `GameId`: `head` (u16), `low_days` (u16, days in a row it stood hunted out at the day's turn), `longest_low` (u16), `taken`, `spoiled` (u32, run tallies read by no rule): 16 bytes a game, about 30 game in the ten floors. Lifecycle: every game starts full; at each day's turn a game whose head is under `hunted-out` permille of its stock counts a low day (else its run ends), then it regrows by `regrow` up to `stock` if in season; out of season it can be neither found nor taken and does not regrow. Failure cases: a stalker at a place with nothing in season or nothing left finds nothing (the hours are spent); a kill there is no room for is left (the head is still taken). Validated: one stock a game, `head <= stock`, `longest_low >= low_days`. Tests: regrowth to the cap, season shut and reopen, low-day counting, restore round trip. | Deterministic, `Vec` by id, no hash collections; read only by rules through the place's observation. |
| C7.4 | **The verb and the bout.** `stalk` (1 to 6 hours) in an unsafe field: whoever of the company stalks meets the place's creatures at `encounters` permille of its rate, as a forager does; for each whole hour each member draws (`RngTag::Stalking`, keyed by member, episode and hour) whether they come on game: `find-at-novice` to `find-at-master` by stalking reach, raised by `Notice`, times head over stock, over the game of the place in season and at its hour and weather that their tools open. A find is a bout on the battle engine with the stalk profile of that game (the approach, the moment it lifts its head, the dressing), the worker's skill being reach plus tool pull plus notice against wariness; the bout's grade is the kill's. Grade under `spoiled-below` spoils the meat (the kill was botched or badly dressed); otherwise the meat is kept at that grade and the hide and bone go to the stalker's stocks. The head falls by one for every kill. Skill grows by `skill-gain` an hour while slotted; fatigue by the verb. A chronicle `stalk` names the stalkers and what they took. Every bout is retained as fishing's are (bounded by the retained-fight count; `Work.stalking`). Tests: resolver (no game in a town, a full place yields, the stock falls, a botched kill spoils the meat and still gives the hide, season shut yields nothing, tools open game), bout ordering novice < master, determinism of the draws. | One verb, one resolver; heuristic agents and external controllers submit the same `Action`. |
| C7.5 | **Curing and the dishes of game.** Recipes on the `game` group: smoked game at a campfire (plain fare: anyone, no slot, food that keeps), game jerky at the curing rack (cooking, food that keeps, a finer ration), and game stew and roast game at a kitchen. A hunter smokes their take in the field before it is carried to town; a cook cures and roasts. Raw game carries `violent-sickness` at 400 per mille, removed by cooking or curing. Alternative: curing only at the rack, which needs the cooking craft slotted, so that a stalker could not sell cured meat without a second craft. | Hunters and cooks depend on each other, and the hunter's road food is their own. |
| C7.6 | **Agents.** A `stalker` career (slot `stalking`; goal `work-the-land` with methods stalk the best ground until the bag is full, then go to town) gated on knowing a stalking ground; its terms are the person's own stalking, the slot cost, timidity and being content with little, so that a person who cannot fight can live by it and a fighter gains nothing for fighting. In daily life: a hard-up person whose plan earns nothing may stalk for their keep (as they would fish) where it pays more an hour than the best water they know, taking the skill up in a free slot; whoever carries game sells it and cured meat at a vendor unless they cook, and a stalker sells hide and bone at the market unless they work them; a stalker smokes the take at a campfire once the bag is full; a stalker buys a tool of game they lack out of what they have to spare. All from the view: authored game, the observed head of the place they stand in (`LocalLife.game`), their tools and skill. | Decision code reads no world; a remote ground's head is estimated from its authored stock, as a water's is. |
| C7.7 | **Contracts.** `PROTOCOL_VERSION` 27 -> 28 (`Action::Stalk`, `LocalLife.game: Vec<GameHere>`, serde default), `PACK_FORMAT` 54 -> 55 (game, stalking rules, tool kind `game`, food group `game`, origin `game`, work kind `stalk`), new `RngTag::Stalking` (32), new draw kinds `stalk-find`, `stalk-kind`, `stalk-grade`, new chronicle kind `stalk`, new `Condition::GameBagFull`, new input `stalking-ground-known`, selector `stalking-ground`, skill, career, verb. World state `game` (C7.3) and `Work.stalking`. | Surfaced for the integrator: version bumps are by one from this tree. |
| C2.1 | **The kept-fight invariant (prerequisite).** Root cause: `validate_fights` required `combatants == players + count` of every kept fight, but a boss attempt records `count` 1 (the boss alone, as `FightRecord` documents) while `boss_setup` enters the guards an earlier attempt left standing beside the lord. Any world where a lord kept guards and was attempted again stopped on a false invariant. Fix: a boss attempt must enter at least its boss; every other fight exactly its creatures. Not battle-audit work (the audit docs name no such change); only the validator moved. Test first: `an_attempt_on_a_lord_who_kept_his_guards_is_kept_as_a_sound_fight` (failed on the identity check, passes after). Alternative rejected: recording `count = 1 + guards` (changes what every reader of a boss record's `count` means). | The invariant was wrong, not the record. |
| C2.2 | **Hosting, as designed before building.** State: a new proposal `Proposal::Meal { dish, at, window }` (protocol 28): the proposer will serve the recipient one serving of `dish`, a cooked dish they hold, at their table at `at`. No new per-person or world state beyond two `Larder.tally` counters (`hosted`, `guested`; with the hall counter below, 8 B with padding: `Larder` 216 to 224 B, `Player` 3,808 to 3,816 B, `SAVE_FORMAT` 48). Lifecycle: proposed only by someone standing at a seat (`seat_at`) who holds a serving of the cooked dish and does not know it harms (`refuse_harmful_food`, so the no-poison rule covers it), to someone alive at the same place; window from now for `max-episode-minutes`. Obligations: both `BePresent`. Acceptance is valid only while the host is still at that table holding a serving of the dish and the guest is there (otherwise the reply fails `TargetUnavailable` and the offer lapses unanswered at its end, wronging nobody); an accepted meal is served at once: the best-graded serving of the dish moves to the guest (it opens their sitting at the same table, so the carry rule holds through the hand-over) and the guest eats it there, both obligations are met, a `hosted-meal` chronicle event (host, guest, dish; telling sentence, significance, schema) is recorded, and the content rel-rule `hosted-meal` warms the tie both ways (a memory). Failure cases: host gone or the servings eaten or lost (reply fails), guest elsewhere (refused at proposal and at reply), harmful dish (refused at proposal), non-cooked dish (refused). Native agents: someone holding cooked servings beyond what they eat now offers the spare ones to the people present, housemates and fellow members first, then by affinity, then ascending id, never twice to one person while an offer stands; a guest values a meal they would eat now (their meal has worn off, or they are setting out) at the proposal threshold plus their sociability, so only distrust or a remembered wrong refuses it, and one they would not eat now at their sociability alone, so a warmer tie (an earlier hosted meal) is what makes a fed guest accept. A hungry person with a meal offered in their inbox does not start cooking that turn. Tests: sim (offer, accept and eat, refuse, host gone, guest elsewhere, harmful dish, carry invariant), agent (offer ranking, acceptance by hunger and by tie, the paired case). Alternatives rejected: an exchange of a dish for nothing (no chronicle, no relationship effect, indistinguishable from a sale); an invitation made before the cooking with an attend duty (a broken promise each time a host leaves the table, and an attend step for a meal). | One definition for external and native controllers; the meal is still bound to the table. |
| C2.3 | **The hall table, extending the `Mess` work.** At the guild meal (`mess-minute`), members at the hall who have not eaten today, or whose meal has worn off, are served first from the cooked servings a member present holds at that table (the hall cook's pot), then from the store's food that keeps, as before. Served meals are counted (`Larder.tally.hall_meals`, 2 B), not chronicled (a routine table). Native agents: a member at a hall whose guild keeps a lit mess there, with another member present and the meal within the cooking time ahead, cooks the plain fare that feeds the most for the table at `cook-urgency` (the old "cook when nothing is cooked" score, unused since the empty-pantry fallback went), and keeps the pot at the table (offers no spare servings, and waits for the meal rather than walk off) until it is served. Tests: sim (hall cook's servings feed members who have not eaten, then the store; nobody away from the hall is fed), agent (cooks before the meal at the hall, not elsewhere or without company). | The mess is a standing arrangement members joined; its meal needs no per-meal proposal. |
| C2.4 | **The cooking decision and plain yield.** Plain fresh fare (barley gruel, griddle bread, porridge, boiled eggs, sugar toast) makes 4 servings a pot at the same makings, so one cook-hour feeds a table; a cook choosing what to make prefers a pot that covers everyone they would seat (themselves and the people present they would offer to) before the cheaper one. Reasons by purpose, all on the existing scores and the `outweighs` rule: for oneself (`eat-score`), before leaving (stocking up), food that keeps to pack, for a household or guests (hosting the spare servings), for the hall table (`cook-urgency`); cooking to sell remains the craft careers' own work. The kitchen ladder (campfire 2 < public kitchen 3 < a home's or hall's kitchen 4; a restaurant's kitchen arrives with restaurants) is content in `crafting.kdl` and is unchanged. | Uses the agent's own view only: who is present, its ties and household, its pantry and the shops here. |
| C2.5 | **The bed after a failure (the deferred experiment, adopted).** The bed candidate is withheld only after `InsufficientCol` or `NotAllowedHere`. Seeds 1-2, day 60 (`batches/c2-ref` against `batches/c2-e2`): poorest tenth 300/100/100 to 300/332/228 (medians at days 7/14/30), fed person-days 876/913 to 926/919, fresh-meal share unchanged. Experiment 1 of the 3 left for this gate. | Test `only_a_bed_refused_keeps_a_person_up_and_any_other_failure_does_not`. |
| C2.6 | **A served meal keeps its cook on record.** A serving handed across a table (hosted or from a hall pot) moves by the gift primitives (`take_graded`/`add_graded`), which left the guest's trace row without its origin, so the guest's meal read as `maker-unknown` instead of `cooked-by-other`: the first two-seed, 60-day read of hosting (`batches/c2-h1`, taken before measuring passed to the integrator) showed 11,700 hosted meals a seed and a fresh-meal share that fell from about 650 to about 370 per mille with cooked-by-other near zero. `serve_across_table` now passes the cook's trace rows to the diner (`tuning_served`, sharing one `hand_rows` with a bundle's hand-over, with no sale added). Test `a_meal_served_at_a_hosts_table_is_eaten_as_the_hosts_cooking_and_not_as_a_sale`. The same read showed seeds running about 4.5 times slower (351 and 323 s against 75 s for 60 days, on a shared machine): every offer is a commitment, a message and a chronicle entry, and `deadline` scans all messages for the commitment's; left for the integrator to profile. | Without it the fresh-meal gate is judged on a reader that cannot see the meals hosting serves. |
| C8.1 | **Plots, crops and growth (design note).** Content: a `garden "rules"` block (`content/rules/world/garden.kdl`: work minutes, tending interval, neglect, ripeness, the weathers that dry, wet, blight and frost a crop, seed saving, skill gain, the agent's urgency, and the four seasons by day of the year: winter from 340, spring 104, summer 196, autumn 270, matching the feast days), `soil` declarations (yield per mille, grade shift, days of dryness held), `crop` declarations named for the item they yield (seed item, days to ripen, yield per bed, the seasons it may be sown in with a yield share each, hardy or not, thirst, blight per mille per wet day, and an optional `stray`: a look-alike double of a countryside find that can come up in its place), and `plot` declarations (`floors/<n>/gardens.kdl`): a dwelling's garden (`dwelling`, required for every dwelling with the `garden` feature and only for those) or a town allotment (`location`, `rent` for one crop), each with an area in beds and a soil; the crops and seeds of a floor's own plants (radish, leek, rye, mint) sit in that floor's `gardens.kdl`, so a pack built from fewer floors still compiles. Seeds are a new `ItemKind::Seed` (held as inventory stacks, bought at grocers at plain price, never eaten or cooked); produce no shop sells has the new origin `from how="garden"`. State: `World.plots: Vec<PlotState>` indexed by `PlotId`, each `Option<Crop {owner, crop, sown, ready, tended, care, dry}>` with a sowing count and the last sowing (about 40 B a plot, 102 plots: about 4 KB a world); `Gardens.grown` (world-owned: person, kind and count of produce in a pantry that came of a harvest, at most 8 kinds a person, 8 B each, for the reading only, so `Player` is unchanged); `after_loss` (who lost their last crop, and to what); world `GardenTally` counters. Lifecycle: one verb, `garden(plot, work)` with `work` = `sow(seed)` / `tend` / `harvest` (an action, the rules' minutes), resolved at the end of the work like fishing. Sowing needs the plot free and usable (a tenant of its dwelling, a member of the guild that holds the dwelling as its hall, or, at a town allotment, anyone who pays its rent for the crop), the seed held, and the season one the crop may be sown in; it sets `ready = sown + days` as a batch is laid down, so no second scheduler exists. The daily turn (`day_garden`, after the weather is drawn) reads the one weather of the day: a non-hardy crop on a frost day is lost; dryness counts up on drying days and is cleared by wet days and by tending, and past the crop's thirst plus the soil's hold the crop is lost to drought; past the tending interval care falls each day and below the floor the crop is lost to neglect, as is a ripe crop left past its ripe days; on a blight day the crop is lost with its blight chance, raised by poor care and lowered by the owner's gardening reach (`RngTag::Garden`, appended). A crop is also lost when its owner no longer holds its plot, and goes to the heir (or is lost) at death. Harvest (owner, at the plot, ripe): yield = per bed x area x soil x season share x care, raised by reach; grade = plain + soil + care + reach, clamped 1-5; at `seed-back-grade` or better seed comes back; with the stray's chance some of the yield is the double: spotted (the C1b rule: reach + Notice against the double's difficulty, or knowing it harms) it is pulled, and kept only by someone who could make a remedy of it; not spotted it goes into the pantry and is held harmless (`ingredient-harm` 0), and the existing chain does the rest. Gardening is a skill (`gardening`, its reach and gain only while slotted, as plain fare: anyone may garden plainly), and tending counts toward the `tending-plot` way of life. Failure cases: wrong place, not the owner, unripe, no seed, out of season, plot taken, rent unpaid (each an existing `Failure`). Chronicle: `crop-harvested` and `crop-lost` (cause). Tests: resolver (sow, tend, harvest, each refusal), daily growth (frost, drought, neglect, blight, lost plot, death), harvest grade and seed saving, stray spotted and mistaken, the failed-harvest scenario, cardinal (plot per garden dwelling, stray is a double), protocol round trip, agent (sow, tend, harvest candidates). Alternatives: a lease state for allotments (rent per crop is simpler and needs no eviction path); growth evaluated lazily at harvest from weather history (the world keeps two days of history, and loss on the day it happens is what the telling and the gardener see); a per-crop scheduled event (a second scheduler, ruled out). | Batches already show that "laid down, ready on a day" needs only a time; the daily weather is already one draw for the world, so the daily pass over a hundred plots is the cheapest honest reading of it. |
| C8.2 | **Medicine of a poison, never harm.** `plan_make` (and the agent's recipe checks) refused any recipe naming a double its maker knows harms; it now refuses only recipes made to be eaten or drunk (`made_to_swallow`), so a remedy whose recipe names a double (two are authored: the crocus and hemlock draughts) may be made by someone who knows exactly what it is. `refuse_harmful_food` stays the one guard on every hand-over and is unchanged. | The locked rule is on harm by food; a remedy is not food and the codex reason of each double says what it is good for. |
| C8.3 | **Gardening and careers.** No new career. A person whose home or guild hall has a plot (or who sows an allotment) gardens as daily life, with the time scored by the rules' urgency through the same `outweighs` rule as every timed thing; the free third slot (opened at level 2) goes to gardening for someone with a plot who would otherwise leave it empty, after a book's craft and searching. Slot costs and career scores are unchanged, so no career loses its slot to gardening. | Gardening "suits a home life, not an adventurer's": it rides on a home, not on a livelihood, and the empty third slot is where it costs nobody anything. |
| C5.1.1 | **Apprenticeship: design note.** *State:* `World.apprenticeships`, the open terms ascending by the id of the agreement that opened them: `Term {term: CommitmentId, master, apprentice, skill: SkillId, fee: u32, began, ends: SimTime, lessons: u16, last_lesson_day: Option<u32>}` (40 B each; one term at most per person in either role, so at most half the population); `Making.graduates: u16` per person (pupils graduated, for the master's name). *Lifecycle:* a master (the skill slotted) proposes `Proposal::Apprenticeship {skill, fee, days, at, window}`; accepted and both at `at` in the window, the term opens if the apprentice has the skill slotted and neither already has a term (else the agreement comes to nothing: obligations void), chronicled `apprenticed`. A lesson is given when the master finishes a piece of work in the term's skill with the apprentice at the same place and not away (no travel, rest, hunt, exploration, boss fight, forage or fishing under way), at most once a day: the apprentice pays `fee` (lower than a one-off lesson), learns the recipe if they could and did not know it, and gains `apprentice-lesson-gain` points of the skill (C5.1.2), no further than the master's work tier can take anyone and never past the master's own proficiency; it is the ordinary `lesson-given` event (with its deed and `taught-me` tie) naming the term as its agreement. Labour: a master's work begun with the apprentice at hand takes `apprentice-labour` per mille less time (the station is paid for the work's full hours). *Endings, with the outcome recorded:* `graduated` when the term's days are out with at least `graduation-lessons` lessons, or earlier when the apprentice's proficiency reaches the master's; `left` when the apprentice ends it (`Act::EndApprenticeship`), no longer has the skill slotted, or dies; `released` when the master ends it, no longer has the skill slotted, dies, has left the floor the term was agreed on, has no col at a day's turn (insolvency), or the term runs out short of lessons. A master whose graduates reach `pupils-for-name` is chronicled `master-of-pupils`. *Stated state of the apprentice at any end:* proficiency and known recipes are kept (the slot is theirs; a later unslotting follows the ordinary rule); tools and goods are untouched (a term moves no goods; the master's station was never theirs); the lesson balance is zero (each lesson is paid when given; there is no prepayment to refund and no debt). *Failure cases:* an apprentice who cannot pay is given no lesson; a proposal to someone already apprenticed is refused at settlement, not at proposal (the master cannot see another's terms); a dead master's term ends before their estate is settled. *Tests:* term opens and refuses; lessons (fee, gain, recipe, daily cap, absent apprentice, labour); each outcome; master death, departure and insolvency (apprentice loses master); the observation of both parties; agent: offer, accept, attend, end. *Agents:* a master slotting a trade in `apprentice-crafts` at `master-proficiency` or more offers a term to a person here believed to practise the trade at least `master-lead` below them, or with a free slot; the offered accept when they have the skill slotted or a free first-two slot (slotting it in the same turn) and can pay `graduation-lessons` lessons; an apprentice whose master is here stays by them during the working day; an apprentice who cannot pay a lesson or whose career wants another skill leaves; a master whose career no longer wants the skill releases. Alternatives rejected: recurring `Lesson` proposals inside the term (every lesson would need two agents to arrange a meeting, and a lesson of a recipe the pupil knows would need a second meaning of `Lesson`); a party binding master and apprentice (parties fight together and end sittings); a prepaid term with refunds (a balance to settle at every ending for nothing a per-lesson fee does not do). | The skill, station and recipe come from the master's own work, so nothing in the mechanism names a craft; which trades native masters offer terms in is content (`apprentice-crafts`), the adoption control the scope rule asks for. |
| C5.1.2 | **A lesson teaches a fixed amount, not a share of the master's practice.** The first shape gave the apprentice `apprentice-share` (half) of the practice the master's hours earned. With the pack's numbers that is nothing: practice is `practice-gain` (8) an hour scaled by the tier's practice rate (125 per mille for common work), so an hour of plain work earns the master one point and half of it floors to zero. A lesson now teaches `apprentice-lesson-gain` (6) points before the apprentice's learning rate and headroom, one lesson a day, bounded by the tier ceiling of the master's work (`craft-training-ceiling-by-tier`: plain work cannot carry anyone past 200) and by the master's own proficiency. A term of 14 days with six to ten lessons is worth roughly 30 to 60 points, about what a working cook gains at their own fire in a month (cooks' lifetime points at day 180 were 110-190 in `batches/c1b-final`). Alternatives: scale the share (still floors to zero on short plain work); grant the master's practice gain in full (ties the lesson to the length of the master's work, so a smith's long tempering would teach four times a cook's meal). | A lesson is a lesson: its worth should not vanish in integer rounding, and the ceiling, not the gain, is what keeps cheap work from replacing advanced practice. |
| C5.2.1 | **Adopted for smithing; the other crafts wait for the judgement batch.** `apprentice-craft "smithing"` beside `"cooking"`: the forge is the most different trade from the kitchen (tempering a piece of someone's against making servings; Forge and Bench against Kitchen and campfire), and smiths are numerous enough to be apprenticed in most worlds (11-16 slotted per 200-person world at day 180 in `batches/c1b-final`, against one tailor). Nothing in the code path changed: the sim mechanism reads the term's skill and the master's own work, the agent's offer reads the content list. The lesson hook covers tempering (which returns through its own path) as well as making. Tailoring, carpentry, mixing, fishing, foraging and first aid are not adopted: the scope rule asks for the effect on career share and skill pace outside cooking to be judged on a world batch first, and this lane may not run batches (owner's instruction); adopting each is one `apprentice-craft` line. | Smithing proves "general" on a substantially different activity; adopting everything blind would change how every trade gains skill before anyone has measured it. |
| C3.1 | **One counter for restaurants, stalls and bars: the service lifecycle (design, written before building).** *State:* `Player.counter: Option<Counter>`: `at` (a place), `kind` (`house`, `stall` or `bar`), `menu` (at most `menu-lines` lines of an item kind and a price), `shift` (places left in the shift under way, 0 when none), `opened` (day) and a tally (served, takings). The **stock is the keeper's own pantry**: dishes they cooked at the place, bound to their sitting there by the carry rule (C1a.2), and drinks they hold. *Opening* (`open-counter {kind, menu}`, an act): in a safe town or village with a seat; a **house** where the keeper's home is and has a `kitchen` and a `shopfront` (the shopfront's front room, so far decoration, is the dining room; rent is the housing economy's); a **stall** anywhere in a town, for `stall-fee` col to the town (a sink) at opening and at each midnight it stands; a **bar** in a town (whose tavern it is the counter of), with mixing slotted. Lines: dishes at a house or a stall, drinks at a bar or at a house whose keeper has mixing slotted (one person with both skills); a stall's lines are cooked dishes priced at most `stall-price`, and it serves no grade above `stall-grade`. `post-menu {menu}` changes lines and prices in place; `close-counter` closes. **Who serves:** the keeper alone (hires and apprentices are later work). **Labour:** a counter serves only during its keeper's `keep-counter {hours}` episode (a new verb, 1 to 6 hours) at its place, which gives the shift `diners-per-hour` places an hour; each serving takes one; cooking is the `make` episode that made the stock. Nothing is sold that a spent `make` did not cook, and capacity is counted only in hours actually kept. **Ingredients** are consumed when a batch is begun (the existing `make`): restaurants **cook ahead** to stock; unsold cooked servings are lost by the carry rule when the keeper leaves the table, goes to bed or the day turns (never carried; given away under charity later). **Payment** is on the spot, the menu price, diner to keeper (a transfer, not a sink), in the act that serves; the keeper's costs (makings, kitchen fee, rent, pitch) are their own. **Serving** (`order {keeper, kind, grade}`, the diner's act, the one definition for food and drink, house, stall and bar, human and agent): the counter is at the diner's place, its keeper alive, here and in a shift with a place left, the kind on the menu and held at that grade (and within the stall cap), the diner able to eat it now (the existing refusals of `consume`), the diner holding the price, and the keeper not knowing it harms; then the serving passes to the diner with its provenance and is **eaten or drunk at once**: nothing ordered is ever held. **Contested last portion:** orders are acts inside turns, applied in the world's one order of turns (time, then ascending player id among those who wake together); the first applied takes it, the next is refused `missing-items` and pays nothing; the last place of a shift likewise (`target-unavailable`). **Cancellation and departure:** there is no outstanding order to cancel or refund (paying, serving and eating are one act). A keeper who leaves the table (travel, rest, hunt...) ends the shift and their sitting: the counter serves nobody and the unsold cooked stock is lost. **Closure** (chronicled `counter-closed` with its reason): the keeper closes it, dies, travels from its place, loses the home a house stands in (moves out, evicted for rent), or cannot pay a stall's day; no menu, shift or stock outlives the keeper's standing there, since the stock is their own sitting. **Worker unavailable:** the chosen answer is that the house does **not** sell while its keeper is not keeping the counter (sleeping, cooking, away); *open* means a shift under way. **No poison:** `order` refuses a serving the keeper knows harms with the new `harmful-food` failure, which replaces the `not-allowed-here` stand-in everywhere `refuse_harmful_food` answers. **Kitchen:** a house keeper cooks in the home's kitchen up to `restaurant-kitchen-cap`, one grade above a home's. **Chronicle:** `counter-opened` (keeper, kind), `counter-closed` (keeper, reason), `counter-meal` (keeper and diner, the dish: a dish of fine grade served at a counter, the notable meal); routine servings are counted, not chronicled. **Tests** (resolver level, carry invariant validated at the end of each): open by kind and its refusals; serve and pay; the last portion contested by two diners; a full shift; an insolvent diner refused with nothing moved, and a charity hand-over across the table; a keeper who leaves, sleeps or cooks mid-service; closure by death, eviction and an unpaid pitch; the stall caps; drinks at a bar; a knowing keeper refused; many diners for few servings with none double-served. *Alternatives:* a venue ledger of servings (a second store the carry invariant must cover; the keeper's sitting already binds stock to person, place and day); a menu that sells while its keeper is away (breaks "open is kept up by a person"); **cook to order** (an order queue, a waiting diner, refunds: not built and not measured in this phase); reusing `buy` (its target is a shop) or a `commission` (a windowed proposal that would hold a cooked serving across a commitment); a new dining-room feature (the shopfront already is one). | One serve operation over the existing pantry, sitting and payment paths keeps every boundary explicit without a management subsystem. |
| C3.2 | **What was built against C3.1, and where it differs.** As designed, with these settlings: the shift's places are `ceil(minutes × diners-per-hour / 60)` of the episode as it was begun (a promise that shortens the episode shortens the shift); a counter whose keeper is found away from it at midnight closes (`left`), besides closing when they set out; the restaurant kitchen cap (`restaurant-kitchen-cap`, 5) applies to a keeper of a house cooking in its home, where a home's is 4; a dish of fine grade (`fare.fine-grade`) served at a counter is the notable meal, told (`counter-meal`) and remembered by the diner through a new relationship rule and memory `fed-me` (affinity 60, familiarity 40, respect 20, trust 20); a shift is told at its end with what it served (`counter-shift`, significance 0, the verb's chronicle). Values: `diners-per-hour` 6, `menu-lines` 6, `stall-grade` 2, `stall-price` 7, `stall-fee` 2 a day, `markup` 500, all content in `rules/world/counters.kdl` with a calibration override slot (`CounterPolicy`). Content: four cookshops (kitchen and shopfront, leases of 280 to 320 a week) in the Town of Beginnings, Tolbana, Urbus and Zumfut, written by hand in `floors/<n>/cookshops.kdl` (the shipped shopfront homes let at 1,200 to 2,100 a week, beyond a cook's takings). **Not built:** mixed drinks made to order at a bar (a bar pours what its keeper holds, by the glass); cook to order (only cook ahead exists, so nothing is measured against it); hires and apprentices at a counter (the keeper alone serves). | The cookshops are the least content that lets the house exist in most worlds; the rest are later work or deliberately left out. |
| C3.3 | **Agents at counters.** *Diners:* a serving at a counter being kept here is one more line among the pantry and the shelves in the larder's choice (`larder::servings`), at its price, no more of it than the keeper has or the shift has places for; taking it is `order` (which eats it), so a hungry person who can be served does not cook, and a round or a cup may be poured at a bar the same way. The day's board (`plain_meal`) counts a counter's price here. *Keepers* (`life/counter.rs`): a person with cooking slotted in a town, with at least three hours of the working day left and nothing that outweighs `work-urge`, opens a house if their home there has a kitchen and a shopfront, else a stall if what is spare covers the pitch; the menu is the cooked meal they can make here most cheaply a serving (`making::cookings`), priced `ceil(cost / servings × (1000 + markup) / 1000)`, a stall's capped and refused if it costs more than the cap; while the stock is under an hour's diners they cook it (the shelf's makings bought in the same turn), else they keep the counter one or two hours, all weighed against the plan with `outweighs`; the price is set again when the stock is out and the makings are to be bought afresh (what is already held for the next pot would otherwise cheapen the one being sold), and a bar's menu follows what there is to pour; the counter closes when its craft leaves the slot. A person with mixing slotted holding drink opens the bar in the evening, each drink at the shops' price here (else its listed price). A cook's choice of home counts a shopfront as a station of their craft. *Alternatives:* opening a counter for anyone hard up (as the angler works a line for their keep): left as the first lever if counters are too few; a method in content for running a counter (a career's goal): heavier than a daily-life candidate and not needed for one loop. | Every input is the person's own view: their slots, pantry, purse, hours, the shelves and counters here; nothing reads truth. |
| C3.4 | **Markers, thresholds proposed (not measured).** New economy rows: **Fresh meals cooked by someone other than the eater** (gate; proposed bands at least 5% / 15% / 25% at days 7 / 14 / 30, against the §11.1 proposal of a quarter by day 60), Meals served at counters per living person per week (watch; at least 1 / 2 / 3), Counters standing (watch; at least 1 / 3 / 5), Drinks poured over a counter of drinks drunk (watch; at least 1% / 3% / 5%, the §8.3 marker, proposed before measurement). The `served` trace event feeds them and `meals` (`other_fed_share`, `people_fed_by_others`, `served_at_counters`, `drinks_over_a_counter`, `counters`). The §11.1 second proposal (half of people eating a served meal in some seven-day window) is reported (`people_fed_by_others` beside `living`) but not made a row. The owner's rule for this phase moved all measurement to the integrator, so every band here is a proposal to be fixed from the first measured run and logged. | The other-fed share is a gate from this phase; its bands could not be fixed from a measurement this lane was not to take. |
| C6.2.1 | **Brewery batches: where the cask comes from, and the brewer's money trap.** Diagnosis on `batches/c1b-final` seed 1: no batch was ever laid (`events.batch-laid` 0) though six brewers lived; every standing drink is `needs-cask` and a cask is a carpenter's part made only from a book, so no brewer ever held one. Brewers made kitchen drinks instead (warm milk, coffee) from bought makings and kitchen hours, offered them at four fifths of a shop's price to people who value a drink at what a shop pays for it, were refused, and spent the starting purse to nothing by day 5 (Taro Takahashi 134 → 0 col, no bed thereafter): the trap of the C1b close-out. Decisions: (1) **a cellar holds the cask.** `RecipeDef::brings_cask` (needs a cask and is made at once) is the one rule for when the maker must bring a cask; a drink laid down to stand uses a carried cask first (it comes back), else a home or guild cellar's own (`Cask::Cellar`, free), else a brewhouse lets one at `cask-hire` col a day of standing, paid with the station fee (`Cask::Hired`). `Batch.cask` says whose cask it is: only an own cask is a ledger holding, comes back, or is lost. Alternatives: a cooper NPC selling casks (an unplayed shop for a part, and parts are not shop goods); making casks plentiful through carpentry (depends on a 3-a-seed career and a book). (2) **A cask is drawn off by the cup**: `cask-cups` (12) per unit a recipe makes, so a standing batch is worth its makings (a cider's six fruit and a leaven become twelve cups). (3) **Makings come out of what is spare** (`Means::spare`, beyond `keep-days` of bed and board) for every maker's supply run and for the station hours of practice and orders, so a maker whose work does not sell keeps their bed. (4) **A brewer holds stock**: no second batch of a drink until fewer cups of it are held than one cask gives (others keep `stock-pieces`), and where a shop stands sells over its counter the cups of each drink their craft lays down beyond `stock-pieces` (`sell-drink-priority`). (5) **Failure**: when a cask batch is opened it may be found gone wrong, in order bad cask (the batch is lost and an own cask is destroyed), soured (lost, cask back) or stuck ferment (grade 1, half the cups), each with its `brewing` chance scaled by the share of the craft that did not reach when it was laid (`Batch.reach`), so a master never loses one; drawn on the existing `Making` draw kind keyed by owner, recipe, ready time and fault, so a batch has one fate. A drink that does not age keeps `keeps-days` once ready and then goes flat a grade per `age-days`. (6) `brewery-opened` the first time a person lays a drink down at a place (`Making.brewery`, 4 B in padding). Gatherers gain a customer: a person who does not brew offers a brewer here forage finds a standing drink asks for that no shelf here sells, at `ask-premium` over a shop's buyback (`sell-makings-priority`), and a maker values incoming makings their craft uses at `cook-premium`, as a cook does. State: `Batch` 16 → 24 B (reach, cask, vintage). Tests: sim `a_brewhouse_lets_a_cask_for_what_stands_and_a_cask_is_drawn_off_by_the_cup`, `a_batch_laid_by_an_unskilled_hand_can_be_lost_and_a_masters_never_is`, `a_drink_that_does_not_age_goes_flat_when_it_is_left_and_one_left_standing_goes_to_the_heir`; agent `a_maker_lays_in_no_makings_with_the_bed_and_board_they_keep_back`, `a_drink_laid_down_to_stand_asks_its_brewer_for_no_cask_and_its_stock_is_a_cask`, `a_brewer_sells_over_the_counter_what_a_cask_gave_beyond_what_they_keep`, `a_gatherer_offers_a_brewer_here_the_makings_of_a_brew_no_shelf_sells`. | A brewery is a production house only if a brewer can lay a batch down; the cask was the missing piece, and the trap was a maker spending their keep on goods nobody bought. |
| C6.3.1 | **Ageing, vintages and local character.** (1) **Vintage**: a batch of a recipe that `ages` is a vintage; laying it down records `vintage-laid` (maker, recipe, the day's weather), whose words name it `the <weather> laying of day <n>`, and `Batch.vintage` keeps that event. Opened, its cups are followed as a lot whose origin is that event whatever the drink's rarity (`follow_vintage`), so a `lot-sold` or `lot-passed` tells "12 of Ren's Rough Cider, of the snow laying of day 41"; the telling reads it and nothing decides on it, as with every lot. A standing vintage that comes to an heir records `batch-inherited`. (2) **Holding**: a brewer leaves a ready batch that ages in its cask until it reaches `age-cap`, then takes it (`still_ageing`; the grade is in `BatchStatus`, no protocol change). (3) **Local character**: `cellar "<town>" { favours "<drink kind>" grade=N says="…" }` beside the town in the floor's `town.kdl` (Horunka cider +1 and ale −1, Tolbana ale +1, Urbus mead +1, Taran cider +1 and wine −1, Zumfut ale and spirit +1); a drink of that kind made in that town is that many grades better or worse (`Content::cellar_character`, clamped 1..5), so the same recipe differs by town and the better town's drink is worth more at any counter. Alternatives: a per-town grade on the `town` block (touches `TownDef`, which the tavern work also changes); a price premium for foreign drink at a shop (needs origin on a pantry stack, which a pantry does not keep). Not built: a vintage sold whole as a standing cask (it would need a protocol good). Tests: sim `a_vintage_is_named_for_its_day_and_what_is_drawn_from_it_is_followed_to_its_sale`, `the_same_recipe_laid_down_in_two_towns_comes_out_differently`; agent `a_vintage_is_left_in_its_cask_until_age_has_done_all_it_can`; cardinal `a_towns_cellars_give_its_drinks_a_character_and_brewing_has_one_set_of_rules`. Chronicle kinds (sentence, weight, schema): `brewery-opened` 400, `vintage-laid` 300, `batch-spoiled` 300 (stakes 100), `batch-inherited` 400. `PACK_FORMAT` 55, `SAVE_FORMAT` 48; no protocol, `RngTag` or verb change. | The vintage is a telling of real goods followed to their sale; local character is content beside the town it describes. |
| C6.1 | **Tavern identity (design note).** *State:* `World.taverns: Vec<Tavern>`, one per town in the pack's order (`crates/sim/src/life/tavern.rs`): `keeper: Option<PlayerId>`, `since`, `paid_through_day`, `takings: [u32; 2]` (this week, last week), `short_weeks`, `standing: u16` per mille (start `tavern-standing-start` 400), `regulars: Vec<Regular {patron, evenings, last_day}>` sorted, bounded by `tavern-regulars` (8), `let_tonight`. Name, look, house dish and house drink stay the town's content (`TownDef`); the house dish is the counter's to serve when the house has a cook, which this lane does not build. *Lifecycle:* `keep-tavern` (instant, in the town, nobody keeps it, the actor keeps none) pays a week's rent (`tavern-rent-nights` 10 × the town's inn price, a sink) and records `tavern-kept`; at each day start a keeper whose paid week has run out closes the week's takings (short if under the rent) and pays again or loses the house (`tavern-lost`); `leave-tavern` gives it up (`tavern-given-up`); death ends it and drops the dead from every crowd. Each tavern session that resolves counts its patrons' evenings (once a day) and moves the standing `tavern-standing-weight` (200‰) of the way toward `60 × patrons + 200 if the keeper sat in` (capped at 1000); every attendee then holds a `tavern-standing` belief (new fact kind, truth `tavern-standing`, observed by anyone in the town at daily review, gossiped like any fact). *Agents:* the `tavern` selector ranks known taverns by travel minutes less `tavern-walk-per-standing` (10) minutes per hundred of believed standing above an unknown house's; a sociable (650+) person housed in a town with a keeperless tavern and `keep-reserve-weeks` (3) of rent beyond their kept-back bed and board takes it on; a keeper with `keep-loss-weeks` (2) short weeks gives it up. *Failure cases:* kept house (`target-unavailable`), second house (`invalid-params`), no tavern here (`not-allowed-here`), rent unaffordable (`insufficient-col`; at the weekly charge, the house is lost). *Tests:* sim `life::tavern::tests` (`a_house_nobody_keeps_is_taken_on_for_a_weeks_rent_by_one_keeper_at_a_time`, `a_week_closes_its_takings_and_a_keeper_who_cannot_pay_the_next_rent_loses_the_house`, `an_evening_counts_its_crowd_moves_the_houses_standing_and_shows_it_to_whoever_sat_in_it`, `a_snapshot_keeps_the_houses_and_what_they_were_made`); agent `life::tavern::tests` (paired: `someone_who_saw_a_house_stand_well_walks_further_for_it_than_for_the_nearer_one`; `someone_sociable_settled_in_a_town_takes_on_its_tavern_when_nobody_keeps_it`; paired: `a_keeper_gives_the_house_up_after_weeks_of_takings_short_of_its_rent_and_not_before`). *Alternatives:* reputation as a per-person private regard table (no spreading, a second store beside beliefs; rejected: reputation in this world is what people believe and tell); reputation as a world number read directly by agents (reads truth; rejected); a keeper as a lease on a dwelling with a `taproom` feature (would let a town have many taverns and break the one-tavern-per-town sessions; rejected). `PROTOCOL_VERSION` 28, `SAVE_FORMAT` 48 (one bump for the lane). | A house is a place with character only if what happens in it is remembered and told; beliefs already travel, decay and are cited. |
| C6.4 | **Rooms and board (design note).** *State:* `TownDef.rooms: u8` (content: Town of Beginnings 6, Horunka 2, Tolbana 8, Urbus 4, Taran 2, Zumfut 4, Dessel 2; other floors 0); `Tavern.let_tonight: Option<(Night, u8)>`; a `RoomLet` tuning event (keeper, guest, fee, the guest's home town) for the readers. *Rule:* a tavern with rooms is the town's inn: in `take_beds`, an inn bed (bunk or room) paid for at a town whose tavern has rooms, whose keeper is alive and in the town and is not the sleeper, and that has let fewer than its rooms tonight, pays its price to the keeper (`Service::Beds`, a transfer, no sink) and adds it to the week's takings; otherwise the town's lodging takes it as before (sink). Inn rest and recovery, the lodging quote and its price are unchanged, so a traveller pays what they always paid and the keeper earns from being there. Board (the house dish served to a lodger) is the counter's serve and waits for it. *Failure cases:* keeper away or dead, rooms all let, the keeper sleeping in their own house: the town takes the fee. *Tests:* `a_tavern_with_rooms_is_the_towns_inn_and_its_beds_pay_its_keeper_while_the_keeper_is_in_town` (keeper paid, capacity, keeper away). *Alternatives:* rooms as a second, separate inn with its own price (two quotes for one bed; the price analysis asserts the authored inn price never changes); a room price the keeper sets (same objection, and a lever nobody needs before rooms are measured). | Ties the existing inn rest to the house without a second lodging path; the keeper's income is labour (being in the town). |
| C6.5 | **Tabs and credit (design note).** *State:* `Tavern.credit: Vec<PlayerId>` (sorted, at most `tab-patrons` 4): whom the keeper lets run a tab; the tab itself is an ordinary commitment, no new store. *Lifecycle:* `tavern-credit` (the keeper, anywhere) replaces the list. `run-tab {amount}` (the debtor, in the town, keeper present and alive, on the list, no tab open with this keeper, `0 < amount <= tab-nights × the town's bunk`) moves the col from keeper to debtor at once and opens a `Proposal::Pay {amount, at: town, window}` commitment created by the debtor to the keeper, phase `Open`, one obligation `Pay(amount)` by the debtor, window from the next midnight to `tab-days` (7) days on, refs held by both, window-open and deadline events scheduled; records `commitment-proposed` and `tab-run-up` (keeper, patron, tab, amount). It is settled by the existing `Pay` arm (debtor and keeper co-located at the town in the window with the col: transfer, `Met`, `commitment-kept`, the `commitment-kept` relation rule) and broken by the existing deadline rule: `InsufficientCol` (soft: the keeper's promise reliability in the debtor falls, the debtor's routine broken count rises, `debt` strain) or `NoShow` for a debtor who had the col (hard: trust and affinity, memory, `betrayed` drift, broken-word deed and karma). *Agents:* the keeper's list is the regulars of 3+ evenings whom the keeper holds without distrust, with a promise record not below zero and no broken-word or betrayal memory, most evenings first; so a default takes the debtor off it. A person in the evening (not by day, not at night: tonight's bed is chosen from the purse), in a town without a home there, short of a bunk and the day's board, with credit shown, runs a tab for the shortfall. `uncommitted_col` does not reserve a `Pay` whose window has not opened (the tab pays tonight's bed); a debt is attended (travel and wait) only with the col in hand and its last day within the road there plus a day; otherwise it settles in passing whenever the two meet in the town. *Failure cases:* no credit or a tab open (`not-allowed-here`), more than the credit (`invalid-params`), keeper away or short (`target-unavailable`), commitment capacity full (`invalid-params`); a keeper's death voids the tab at the next settle (existing rule). *Tests:* sim `whom_a_keeper_lets_run_a_tab_is_the_keepers_to_say_and_nobody_twice`, `a_keeper_stands_a_trusted_regular_a_tab_owed_from_the_next_morning_and_paid_back_at_the_house_as_a_kept_promise`, paired `a_tab_left_unpaid_is_a_broken_promise_that_costs_the_debtor_with_the_keeper` (spent the col: soft; stayed away with it: hard, remembered); agent paired `a_keeper_lets_the_regulars_who_have_not_let_them_down_run_a_tab_and_not_one_who_has`, `someone_short_of_a_bed_in_the_evening_runs_a_tab_where_the_keeper_lets_them_and_only_then`, `a_debt_is_gone_back_to_with_the_col_in_hand_as_its_last_day_nears_and_not_before`. *Alternatives:* a new `Proposal::Tab` with a keeper's `Give` leg and a dated `Pay` leg (needs a per-obligation date the commitment does not carry, and an asynchronous reply that arrives after the bed is wanted); a tab as a debt counter on the tavern (a second promise machinery beside commitments, rejected by the spec); drinks on the tab (the counter is another lane's; the col stood can buy a drink from the tavern's shelf). | The existing `Pay` agreement already has settlement, deadlines, soft and hard breaks, memories, reliability and the broken-word deed: a tab is a promise with consequences without new machinery. |
| C6.6 | **House events (design note).** *State:* none beyond content and the keeper's takings: `PastimeTasteDef.house_night: Option<u8>` (a day of the week) and `gathering: bool` (the feast-day gathering), validated by Cardinal (a weekday 0..6; one event a night and one gathering; only a tavern pastime; a `house-event` pastime needs a night or the gathering); new `PastimeNeed::HouseEvent` (`needs "house-event"`: never had through `relax`). Content: four new pastimes `singing`, `quiz`, `storytelling`, `feasting`, each with its taste, way of life (`song-night-regular`, `quiz-night-regular`, `storyteller`, `feast-goer`), stress cause and strain line; `dice` is the cards-and-dice night. Schedule: dice day 0, singing 2, quiz 4, storytelling 6, feasting on every feast day. *Lifecycle:* when a session resolves at a town's tavern, if it is the house's evening session (the first beginning at or after `evening-from`) and today has an event and the keeper is among the attendees, the event is held: each patron pays the pastime's fee to the keeper if they can (a transfer, `Service::Pastime`, added to the takings), and has the session's length of the pastime through `had` (ease, mood, the way of life, the leisure minutes) with a warm companion in the room as company; the standing target gains `tavern-standing-event` (250); `house-event-held` (keeper, pastime, up to 16 patrons) is recorded. `here.life.tavern.events` shows today's events of a kept house. *Agents:* a keeper in the town hangs out at the event session from an hour before it (score `work-urge`, weighed by `outweighs` against the plan); the leisure chooser offers a house night here from an hour before its session until it ends, valued by the ordinary `worth` (taste, the way of life's liking, freshness, company, comfort), so a person whose earlier nights earned them the way of life values the next one more. *Failure cases:* no keeper in the room (no event, no fee), a patron who cannot pay (has it free), a pack with no house night (none held). *Tests:* sim `a_house_holds_the_nights_event_on_its_evening_session_on_schedule_and_the_feast_day_gathering_on_a_feast`, paired `a_night_is_held_only_when_the_keeper_sits_in_and_then_the_room_has_it_and_pays_the_keeper`; agent paired `someone_whom_earlier_song_nights_made_a_regular_sits_in_on_the_next_and_a_newcomer_takes_a_bath`; cardinal refusal cases in `the_tables_of_leisure_are_refused_for_each_rule_they_break`. *Alternatives:* a keeper's act to announce an event (a scheduling decision nobody needs while every house keeps the same week, and a second path beside the session); events as existing pastimes only (song and story nights are not drinking or dice); events available through `relax` anywhere with a tavern (a song night is a house's, held by its keeper). | Feeds the leisure and pastime systems through `had`, so ease, ways of life, tried pastimes and the leisure markers count house nights with no second accounting. |
| C6.7 | **Guild and neutral taverns (design note).** *State:* `Tavern.guild: Option<GroupId>` (8 B), a new fact `tavern-guild` (location → group; truth `tavern-guild`; seen by anyone in the town at daily review; seeing a house of no guild forgets the belief, as an empty dwelling's holder is forgotten), `KeptTavern.guild`, `TavernHere.guild` and `barred`, calibration `keep-guild-loyalty` (600). *Lifecycle:* `tavern-guild {guild}` (the keeper): `true` gives the house to the keeper's guild (it must be a guild, level 1+; `tavern-given-to-guild`), `false` makes it neutral (`tavern-made-neutral`); a no-op change is refused. At each day start a house whose keeper no longer belongs to its guild (or whose guild is dissolved) becomes neutral; ending the keep clears it. A guild's house refuses `hang-out` to anyone whose guild is at feud with it, a feud held by either guild that has not run out (`World::feuding`). When two attendees of a session at a house of no guild converse and belong to guilds at feud, `met-on-neutral-ground` is recorded. *Agents:* a keeper in a guild of level 1+ with loyalty 600+ gives the house to it, otherwise keeps it neutral; the `tavern` selector skips a house that turns the person away (here: `barred`; elsewhere: a `tavern-guild` belief naming a guild their own guild's stances hold at feud); tavern attendance does not sit in at a barred house. *Failure cases:* keeper in no guild (`invalid-params`), the house already so (`invalid-params`), a barred patron (`not-allowed-here`). *Tests:* sim paired `a_keeper_gives_the_house_to_their_guild_and_it_turns_away_whoever_belongs_to_a_guild_at_feud_with_it`, `members_of_guilds_at_feud_meet_on_neutral_ground_and_nowhere_else`, `a_house_is_a_guilds_only_while_its_keeper_belongs_to_that_guild`; agent paired `a_member_of_a_guild_at_feud_with_a_houses_guild_keeps_to_neutral_ground_and_one_at_peace_takes_the_nearer_house`, `a_loyal_keeper_in_a_guild_gives_the_house_to_it_and_a_keeper_in_none_keeps_it_neutral`. *Alternatives:* the guild leasing the tavern from its purse (a second keeper relation beside the person who keeps it, and the hall lease already exists); feuding members barred from rooms too (the rooms are the town's inn; a feud is not a reason to sleep rough); neutral ground lifting the feud's `member-weight` penalty on proposals (a change to the guild stance rules, not needed for feuding groups to meet). *Evidence risk:* feuds are rare in 200-person worlds (the C1b reference batch: 3 `guild-feud-declared` on seed 1, none on seeds 2-3 over 180 days), so "feuding groups meet at neutral taverns" may be unobserved in ordinary runs; the paired scenarios carry the causal claim. | A house's ownership is the keeper's choice through an ordinary act, and the feud it enforces is the guilds' own stance; nothing new is invented about guilds. |
| C5.12 | **Comfort meals for nerve (design).** *State:* none per person; one content side table `Content.soothing: Vec<SoothingDef { dish, mark, eases }>` written on a dish as `soothes "<mark>" eases=N` (a side table, as `recipe_steps` was, so no `DishDef` literal changes; `PACK_FORMAT` +1). Cardinal refuses a `soothes` on a dish that keeps or is genuine, a mark that is no acute nerve response's mark, and `eases` 0. *Rule:* eating a cooked dish (one that is eaten at its sitting) at **the right table**, a town's (`Content::comfort_table`: a town, not a field campfire), while holding an acute response whose mark the dish soothes, ends that response at once: its graded marks go, the lifestyle trait falls to what any other response still holds, the response's standing effect (a bad night's no-rest, poor sleep, a shaking hand's next lost grade) ends, stress eases by `eases` through the ordinary relief gateway (cause `meal`), and a `soothed` chronicle event (diner, nerve entry, dish; caused by the break that set the mark) is recorded. A persistent response (levels IV and V) is never soothed; a dish that keeps, a field fire, or the wrong dish does nothing. *Agent:* someone who holds a mark (their own `NerveStatus.marks`) and is at a town table ranks a dish that soothes it first, both what they eat from the pantry and which recipe they cook when their meal has worn off, within the same allowance as any meal; nothing else changes. *Authoring:* plain fare and trade dishes ordinary people cook carry the soothes rows (porridge for a bad night, sugar toast for a short temper, boiled eggs for the morning after a night of it, mushroom soup for bad dreams, the hunter's stew for a shaking hand, the fisherman's chowder for a grudge). *Failure cases:* a mark already expired (nothing held, nothing done); several rows for one dish (each held mark is soothed once); a mark held only persistently (untouched). *Tests:* sim `life::larder::comfort` (the right dish at a town table ends the response and its effect and eases, records `soothed`; at a campfire, with a keeping dish, with another dish, or for a persistent mark nothing happens); agent paired cases (two people alike but for a mark: the marked one cooks and eats the soothing dish, the other the cheapest) and a sim scenario in which the marked person who eats it is rid of the mark days before one who does not; cardinal refusal tests. *Evidence:* a worldlab reader of the chronicle (`soothed` events, people soothed, the share of soothed responses ended before their natural horizon) and of the meal trace (the share of the soothing dishes eaten by people who held the mark they soothe, against that share among all meals). Alternatives: easing a stress *cause* rather than a mark (the ledger has causes but a cause is not something a person holds, so nothing could be chosen for it); a new comfort-meal stress cause (the existing `meal` cause already reads right in the ledger); a grade gate (an unslotted cook's plain fare would never qualify, so ordinary people could not use it). | The marks are already in the person's own view, so the choice reads nothing new and needs no protocol change. |
| C5.13 | **Food that remembers (design).** *Tags*, set when a cooked dish is made (`World::make`), on the cook's sitting (`Sitting.memory: Option<MealMemory>`, protocol enum `MealMemory { WithLoved { loved }, AfterBoss { boss } }`): **with-loved** when someone the cook loves stands at the table (their spouse, a courtship partner or a friend; the warmest by affinity, then the lowest id), else **after-boss** when the cook took part in a boss's fall since their last cooked meal (`Larder.after_boss: Option<BossId>`, set by the clear, cleared by the next cooked meal they make). The sitting keeps its tag while it stays open where it is; opening it again elsewhere or on another day drops it. *Memory*: the first serving the cook eats from a tagged sitting forms a remembered meal (`Larder.remembered: [Option<RememberedMeal>; 3]`, protocol `RememberedMeal { dish, memory, event, recalled }`, the newest first) and tells it once (`meal-shared`: cook, loved one, dish; `victory-meal`: cook, dish, boss). **Bounded**: three per person; the same dish with the same tag is not remembered twice; a fourth pushes out the oldest; no other meal is retained (an ordinary meal stays a count). *Use*: a remembered dish is live when its loved one is someone the person mourns (a loss in their own `NerveStatus.losses`), or, for an after-boss dish, while the person is in a formed raid. Live, it ranks first after a soothing dish in what they eat and what they cook (from their own view: `LarderStatus.remembered`, `NerveStatus.losses`, `SelfStatus.raid`); eaten, a live with-loved dish eases as the food of home does (`camp-eases`, cause `meal`), and the first time a memory is eaten live it is told (`meal-recalled`: eater, dish; caused by the memory's event). *State*: 3 x 16 B of memories, 8 B on the sitting, 4 B pending boss in `Larder` (size note in `docs/architecture.md`); `SAVE_FORMAT` +1; `PROTOCOL_VERSION` +1 (`LarderStatus.remembered`, `MealMemory`, `RememberedMeal`; conformance fixture). *Failure cases*: the loved one leaves before the cook eats (the tag stands: it was cooked with them); the cook eats nothing of it (no memory); a memory whose loved one is alive and well (never live; it is told only when it was made); the cook dies (memories die with them). *Tests*: sim `life::larder::remember` (tag with a friend at the table and none alone; after-boss tag and its clearing; memory formed once and told once; bounded at three; recall eases and is told once, only while mourning); agent paired cases (two mourners alike but for a meal once cooked with the dead: one cooks that dish, the other the cheapest; an after-boss dish before a raid). *Evidence*: a watch reader of the chronicle: memories made and recalled, and the recalls whose memory was made before the loss. Alternatives: provenance on every serving (forbidden by the bound and the lot system's limits); tagging at eating rather than cooking (the requirement names the cooking; a meal eaten alone that someone else cooked is not "cooked with"); a free list of memories (unbounded). | The causal sequence is the point: a meal cooked with someone, their death, and the dish cooked again in mourning. |
| C5.8 | **Family recipes (design).** *Family* is one definition, `a2_model::reckon::family` over the romance record both the world and the view hold: a spouse, or someone being courted. *A home recipe* (`Content::home_recipe`) is a recipe for a dish cooked to be eaten at once, at a kitchen or a campfire, standing no days, of common tier or below, that is not already plain fare. *Handing down* is the existing lesson, not a new verb: a lesson of a home recipe between family may be given to a pupil who does not practise its craft (`World::may_hand_down`; other lessons keep their rule), and when it settles the pupil's `Making.handed` gains `HandedDown { recipe, from, event, hands, cooked }` (12 B each, at most `MAX_HANDED_DOWN` = 8; a ninth hand-down is refused `NoRoom`) and a `recipe-handed-down` event (teacher, pupil, recipe, hands; caused by the teacher's own hand-down of it when there was one) is told: `hands` counts the people the recipe has passed through, so the chronicle keeps the whole lineage as a chain of causes ("her mother's stew"). *Following it*: a handed-down recipe may be cooked without its craft slotted, at a beginner's hand, as plain fare is (`plan_make`, and the model's `can_follow` through the new `MakingStatus.handed_down`), and as with plain fare an unslotted craft learns nothing from it. The first time the pupil cooks it, `cooked` is set. *Agents*: someone who can follow a home recipe that is not plain offers it free to family standing with them (the dish of their own home first, then by recipe id; never twice to one who refused), the pupil values a home recipe from family at a lesson's worth though they do not practise the craft, and a pupil cooking where the one who handed a dish down to them stands ranks that dish after a soothing and a remembered one: cooking for a partner. *Failure cases*: a lesson that is not between family keeps its old rule; the teacher dies or the courtship ends (what was handed down stays the pupil's); a pupil who already knows the recipe is refused as before; the bound. *Tests*: sim `life::making::family` (a home recipe handed to an unslotted spouse, who can then cook it and learns no craft; refused between strangers; lineage and hands over two generations with the cause chain; the bound); agent (a family member is offered the home recipe; two partners alike but for a dish once handed down: one cooks it for the other, the other cooks the cheapest). *Evidence*: a watch reader of hand-downs, the longest line and the share of handed-down recipes their pupils have since cooked. Alternatives: learning by watching a partner cook (a second teaching path beside lessons); a household rather than romance as family (households are any tenants, and the spec names courtship and marriage); a free list of lineage (the chronicle's cause chain already keeps it). | Contract change: lessons between family no longer need the craft for a home recipe; `can_follow` and `plan_make` accept a handed-down recipe unslotted (surfaced). |
| C5.7 | **Contests and feasts (design).** *Occasion*: a feast day may hold a town cook-off, `cook-off judged=N` on the `feast-day` (the minute of the day it is judged; `FeastDayDef.cook_off`); all five shipped feasts hold one. *Entering* is one act, `enter-cook-off { kind, grade }` (verb `enter-cook-off`, resolver of the same name): in a town on such a day before the judging, once a day, presenting a cooked serving one holds (not one one knows harms) of a dish some recipe makes. The entrant's recipe is put to **the cooking bout** with their own skill and stress, as a first attempt is (`work_record`, kept in the work records), and the bout's grade is the entry's; the serving stays the entrant's, for the feast. *State*: `World.cook_offs: Vec<CookOff { at, day, entries: Vec<Entry { cook, dish, recipe, grade, judged }> }>` by town, one entry a person, cleared when judged (transient: none outlives its feast day). *Judging*: an `EventKind::CookOffJudged` scheduled at day start for a feast day; each town's entries are ranked by the bout's grade, then the presented grade, then the recipe's difficulty, then the earlier entry; with two or more entrants the first wins: `cook-off-won` (winner, up to four rivals in rank order, the dish, how many entered), and the winner remembers the dish (`MealMemory::CookOffWon { feast }`, the remembered meal of food that remembers, live while a cook-off is open where they stand). *The feast, cooked by many hands*: then each entrant still in the town keeps one serving and deals the rest, one at a time in entry order, to the living there who hold no cooked serving, ascending by id, through the ordinary hand-over at the table (the carry rule holds: same place, a seat, nothing the cook knows harms); it is told once a town (`feast-shared`: up to eight cooks, the feast, servings dealt). No col changes hands: the prize is the name. *Observation*: `LocalLeisure.cook_off: Option<CookOffStatus { judged_at, entrants, entered }>`. *Agents*: anyone at an open cook-off holding a cooked serving and not yet entered enters the best of what they hold (a remembered winning dish first, then the higher grade); someone with cooking slotted holding none cooks for it (the remembered winning dish first, then the finest recipe they can follow and pay for); diners eat what they are dealt as any pantry meal. *Failure cases*: a single entrant (no contest, nothing won, the feast still shared); an entrant who leaves before the judging (their entry stands, they deal nothing); nobody without a serving (nothing dealt); a cook whose serving was eaten (still judged on the bout). *Tests*: sim `life::larder::feast` (entry refused off the feast day, out of town, after the judging, twice, without the serving; the bout grades the entry and is kept; judging order, ties, a single entrant; the deal; the winner's memory), agent (enters when holding a serving; a cook cooks for it; two cooks alike but one won the last cook-off with a dish: that one cooks it again). *Evidence*: watch rows from the chronicle: cook-offs held and their entrants, servings dealt at feasts and diners, and winners who cooked their winning dish for a later cook-off. Alternatives: an entry fee and a purse (col held by the world between entry and judging, outside every wallet and sink, would break money conservation); a separate cook-off action (a second way to cook); judging at midnight (the servings would already be lost). | Protocol and pack contract changes surfaced: a new act and verb, a remembered-meal kind, an observation field, a feast-day field. |
| X4.2 | **Story patterns that name cooks, and the other new kinds.** Eight observe storylets in a new story file `content/rules/story/trades.kdl` (it sorts last, so no earlier pattern's index moves), each with a fixture that expects a match and names what a near miss lacked; the story pack builds with every fixture passing. `the-cook-everyone-waits-for`: five different diners at one keeper's counter in `counter-meal`, which is told only for a fine dish, so it is the keeper's cooking people came for (the shape STORY.md listed as unwritable while `fine-meal` had no cook). `a-regular-at-the-counter`: one diner, one counter, a third fine dish (the regulars shape, read from events alone). `from-a-stall-to-a-house`: a keeper's first house after a stall (counter kind 1 then 0), told once (later turns are repeats under a 180-day cooldown) — the register's street-stall evidence, "new cooks start at stalls and some move to houses". `a-cook-of-their-own`: a cooking term graduated, then the apprentice's first counter since the term began — the register's "apprentices graduate into cooks and restaurateurs". `a-pupil-who-took-pupils`: a graduate later chronicled `master-of-pupils` in the same skill. `the-last-meal-at-their-table`: a hosted meal and the host's grief for the guest within a day. `a-crop-lost-to-blight-and-grown-again`: a crop lost to blight (cause 3) and the first harvest of the same produce after it. `carried-on-the-brewing`: an heir of standing batches lays drink down at a new place. Not written: anything over `stalk` (a stalk names neither the game nor a place's head), a vintage sold (a sale carries its lot as a number no pattern can join to `vintage-laid`), a hosted-meal tally (11,700 hosted meals a seed in the C2 read: any count of them would be told of most lives). Thresholds (five diners, a third meal) are judgement: **STORY.md rule 1 says patterns follow histories, and no saved run with counters existed for this lane to read**, so the integrator tries each over a full-length batch (`worldlab stories <RUN> --story content`, `why-not`) and drops or rewrites one that matches in no world or in more than a tenth of lives. Alternatives: a story overlay in `experiments/` until measured (kept out of every batch's telling, so nobody would see whether they match); a `required` flag on the cook pattern (a requirement before any measurement). | The chronicle now carries the cook (`counter-meal`), the term (`apprenticed`/`apprentice-graduated`), the counter's kind, the crop's cause and the heir of a batch, so these shapes are writable over events alone. |
| X4.1 | **The trade ceiling counts time cooking for others; cooking is not exempt.** "Any one gathering or making trade as a person's main work" (gate, at most 5 / 5 / 6%) and "All gathering and making trades together" (watch, 8-20%) now count stalking and gardening as trades and cooking only as far as it was for other people: a person's minutes at the pot (`Make` of a cooking recipe) count in the share of the servings of their cooking eaten in the week that someone else ate (`Eaten` with `Cooked { by }` not the eater: a counter's diners, a host's guests, a hall's table, a household), and the hours a counter is kept count whole, as cooking at a house or stall and mixing at a bar (the counter's kind is its keeper's latest `counter-opened` before the shift). The marker is renamed "(fishing, foraging, stalking, gardening, cooking for others, mixing, tailoring, carpentry)". Bands kept: they were set when cooking was a career of about one in a hundred, and are restated by a recorded decision once a full-length batch measures the uptake (this lane may not measure). Reader `stage_health::main_work`, details `cooking.minutes_cooked` and `minutes_counted_as_cooking_for_others`; test `cooking_is_a_trade_only_for_what_others_ate_and_a_counters_hours_are_its_keepers_craft`. Alternatives: **exempt cooking from the single-trade ceiling** (rejected: with plain fare open to all, the restaurant economy could absorb a quarter of the world and the ceiling, which exists to catch a world turned into provisioners, would not see it; the food-time gate covers time on one's own food but not time on others'); counting all cooking minutes (rejected: C1a's read put self-cooking as the main work of about half the living, "all trades together" 277 to 517 per mille, which says nothing about trades); counting only paid cooking (counter hours and the pots cooked for a counter; rejected as narrower than "for others": a house cook feeding three housemates every day is a provisioner whether or not money changes hands). Risk: hosting is frequent (about one hosted meal per person a day in the C2 read), so household cooks may push the ceiling; that is a finding about the world, not about the reader. | The owner's §11.3 choice; "for others" is measurable from the serving capture without new state. |
| X4.3 | **Restated rows: the fresh-meal share, a meal from any source, fish.** (1) The economy row "Meals eaten that a player cooked" (watch, 5 / 10 / 20%) is replaced by the gate "Fresh-meal share: dishes a person cooked for a sitting, of every serving of food eaten" at the ramp's first three points (at least 20 / 45 / 65% at days 7 / 14 / 30); the day-60 80% is read from `meals.ramp` (the registry has three day columns). Same reader (`marker_economy::fresh_meals`, corrected in C1b.6). The registry has thirty gates; the registry test's `implemented_gate_markers` assertion read 28 while the gate count read 29 after C3 (it could not pass: every gate is given readings in that test), and both now read 30. (2) "Days a town's shops had no potion, plain meal or plain weapon to sell" becomes "Days a town had no potion or plain weapon on its shelves, or no meal to be had from any source" (watch, none): a town has a meal on a day when a shelf sells a cooked dish, when its shelves sell every line of some plain fare (no fuel, part or key; a line by food group needs a shelf kind that is sound in the recipe) with a public fire for that recipe's station and a seat (a person with col can always cook there: plain fare needs no slot), or when a counter there served a dish that day (`Served` in the passive capture, by the day it fell in). The first two are static (shelves are authored and unlimited); a town that has neither is unobserved unless the capture covers the week. Reader `marker_economy::town_supply`, `makings_on_the_shelves`; test `a_town_has_a_meal_every_day_its_shelves_hold_the_makings_and_otherwise_only_on_days_a_counter_there_served_one`. This is the reader the C3 handoff said was missing for "no town goes more than a day without a meal obtainable by a person with col" (read it as the row at most 1 at each checkpoint). (3) "Fish caught that are eaten or cooked, not sold to a shop" keeps its reader and its 25 / 40 / 50% bands, to be met or beaten. Alternatives for (2): a row of its own beside the old one (two rows for one shelf reading); counting hosted and hall meals as sources (not obtainable by col); reading counters from the chronicle's `counter-shift` (a shift kept with nothing served is no meal to be had). | Shops sell no meal, so the old row was missing a meal in every town by construction. |
| X4.5 | **Money flow: what food takes out of the world and what it passes between people.** What existed: `meals.money` (the ledger's sources and sinks over the run, `held_by_people` = all col in the world, the food sink's share of all sinks), the run metrics `ledger.col.*`, the weekly row "Coin leaving the world against coin entering it", and `meals.food_time` (C2: cooking minutes of waking minutes; eating and ordering take no time). Missing, now added: (1) a passive trace event `FoodFee { time, player, col, fee: Kitchen \| Pitch }`, recorded when a station's hours are paid for a recipe that makes food (a dish or food that keeps; drinks are not food) and when a stall's pitch is paid at opening and at each midnight; it is measurement only (no causal state, no save or protocol change; appended to `TuningEvent`, so older `tuning.bin` files still read), because the ledger's `stations` and `services` sinks cannot tell a kitchen from a forge or a pitch from a fare. (2) The gate row "Col food takes out of the world (shop makings, cooking fees, stall pitches), of all col taken out", at least 3% at days 7 / 14 / 30 (the C0 threshold), over the trailing week: the ledger's food sink (shop makings and any dish a shelf sells) plus kitchen fees plus pitches, over all sinks; details give the transfers beside it (dishes and drinks paid at counters from `Served`; food and ingredients sold by exchange, from payment obligations met in the week on exchanges whose other side is food or ingredients) and the col in the world at both ends of the week. (3) `meals.money.food`: the same over the run. The other half of the C0 threshold, all col in the world on day 180 within ±20% of C0's, compares two runs, so it is no registry band: read `ledger.col.held` with `worldlab compare` against `batches/c0-200` (or its health JSON's `meals.money.held_by_people`). Food time needed nothing new. Tests: sim `a_cooks_kitchen_hours_and_a_stalls_pitch_are_traced_as_col_food_takes_out_of_the_world`; worldlab `food_takes_col_out_of_the_world_in_fees_and_passes_it_between_people_at_counters_and_by_exchange`. Alternatives: a new ledger sink for kitchens and pitches (a `SAVE_FORMAT` bump and a changed world hash for a reading); deriving kitchen fees from `Make` episodes and the town's fee (wrong for a cook at their own station, whose hours are free). | The registry now holds thirty-one gates. |
| X4.4 | **A street stall for one's keep, open to non-cooks; "cook to sell".** Design (agent only; no sim, protocol, content or state change: `open-counter` never asked a stall's keeper for a craft, and `order` caps a stall at plain grade). *Decision:* someone without cooking slotted who is hard up (`Means::hard_up`: their free col does not cover the kept days of bed and board), whose plan earns nothing (`water::plan_earns`, the same test as fishing and stalking for one's keep), in a safe town in the working day with three hours of it ahead, not past the fatigue penalty, and with `work-urge` above zero, is offered one candidate: `open-counter` (a stall, the plain fare they can cook here most cheaply a serving, priced as a cook's stall is: cost share plus `markup`, within `stall-price`), the makings' purchases, and the first pot's `make` as its action, the pitch and the makings out of free col. The pitch comes with the pot so that it is a timed choice: daily life asks water and game before counters and keeps the first of equal scores, so fishing or stalking for one's keep, where either is to be had, takes the time and nobody pays a pitch to walk away from it. *Keeping:* a house and a bar still close when their craft leaves the slot; a stall closes for want of cooking only when its keeper is no longer hard up, so a non-cook keeps the stall (cooking for it and keeping it as a cook does) while it keeps them and closes it once their purse covers their keep. *Failure cases:* the pitch plus a pot beyond what is free (no offer); a plan that earns (no offer); a stall that sells nothing (the keeper pays the pitch each midnight until the stall closes unpaid or they leave; the pot is lost with the sitting, as any keeper's). *Cook to sell:* C2 left it to the craft careers; with C3's counters a cook cooks to sell at a house or stall, and with this a non-cook does at a stall; food that keeps is not sold (anyone may cook their own, plain fare needs no slot). Test (agent): `someone_hard_up_whose_plan_earns_nothing_pitches_a_stall_for_their_keep_cook_or_not_and_closes_it_once_kept`; the C3 keeper test still holds (its keeper is not hard up). Alternatives: opening in passing as a cook does (a pitch paid and then abandoned whenever a line for one's keep takes the turn's time); letting any non-cook open a stall (the C3 note's lever was the hard-up, as the angler works a line; the owner's flag named that case); a distinct priority between keep-work kinds (a new calibration knob for an order the candidate list already gives). Risk: a stall nobody buys from drains the poorest by its pitch and makings; read the poorest-tenth gate and `meals.counters` by kind. | The owner's decision flagged by C3, built small: one candidate and one changed closing rule, from the agent's own view, through the shared acts. |
| X3.1 | **Mixed drinks made to order at a bar (design, written before building).** A bar pours by the glass what its keeper holds (as built) and now also *mixes to order* a drink it does not stock. *Which drinks:* a drink is mixed to order when its recipe is of the mixing craft, made at once, needs no cask and is made at a kitchen (`Content::mixed_to_order`): the kitchen drinks already authored (teas, coffee, warm and honey milk, juice) and four new mixed drinks whose first ingredient is a drink (Mulled Wine of Table Wine, Cider Punch of Rough Cider, Ale Flip of Barley Ale, Shandy of Small Beer). Cardinal admits a drink as an ingredient only of a drink made at once without a cask. *Mechanism (no new state, no new verb):* `order {keeper, kind, grade}` at a counter whose keeper may serve drink (a bar, or a house whose keeper mixes): when the keeper holds no serving of the kind at that grade and the kind is mixed to order, the keeper mixes one in the act. The recipe is checked as `make` checks it (mixing slotted, known or a trade recipe, not too drunk, makings held and none known to harm, room in the pantry) with the counter as the station: no kitchen fee and no bout; the grade is the making grade (reach, main making, the kitchen cap where they stand, the town's cellar character) and must be the grade ordered. The mix spends `ceil(minutes × diners-per-hour / 60)` places of the shift (a ten-minute mix one place), so it is made only in hours the keeper keeps; makings are consumed, the keeper practises mixing and an apprentice at hand has their lesson as from any work; then it is served, paid and drunk as any order. Refused whole with nothing moved: `missing-items` (no makings, or not at that grade), `target-unavailable` (not places enough), `missing-skill`, `not-allowed-here` (too drunk to work). *Quote:* `CounterServing.mixed` (protocol): a mix is quoted at the grade it would be made at, with how many the makings held make at that grade (at most the places left); a stock of the same kind and grade takes the count instead. *Agent:* a bartender's menu lists each drink they hold at the shops' price and each mix they can make from what they hold at its makings' cost with the pack's `markup` (no less than a shop asks for the drink); a mixer in a town's evening with nothing to pour lays in, out of what is spare, the makings of an hour's rounds of the cheapest mix the shelves here make possible, and opens the bar. Diners order a mix as any serving. *Tests:* sim `a_bar_mixes_to_order_a_drink_it_does_not_stock_from_its_keepers_makings`, `a_mix_the_keeper_cannot_make_is_refused_with_nothing_moved`, `a_mix_spends_the_shift_by_its_minutes`; cardinal `a_drink_is_an_ingredient_only_of_a_drink_mixed_at_once`; agent `a_bartender_offers_what_they_can_mix_and_lays_in_the_makings_for_an_hours_rounds`. *Alternatives:* a `bar` station (a base enum and pack change for one use; every bar stands in a town with a kitchen); stocking mixes ahead (a stocked drink is a bottled drink by another name, not made to order); a separate keeper's `mix` act on a diner's request (two turns and a waiting diner: the cook-to-order queue already declined). | The mixing skill matters at the bar: what a bartender can make, at what grade and how fast, is their craft; nothing is poured that their hours did not make. |
| X3.2 | **The rumour market (design).** *State:* `Counter.rumours: Vec<RumourLine>` (a fact key and a price; at most `rumour-lines`, 4; ascending by key; bars only): 24 B inline in `Counter` and at most 64 B of backing. *Acts:* `post-rumours {rumours}` by the keeper of a bar where they stand: each line a fact they hold (a belief held at `assumption-confidence` or more, or their map) whose kind has a price and that they may tell (no silence they were paid for); it replaces the lines and an empty list clears them. `buy-rumour {keeper, fact}` by anyone at the bar while it is kept with a place left: the line posted, the keeper still holding it, the buyer holding the price; paid on the spot, buyer to keeper; the fact told as any telling (`Told(keeper)`, hop decay, the buyer's trust in the keeper), so its value is learned only now; one place of the shift; counted to the keeper's week of knowledge sales; told `rumour-sold` (keeper, buyer, the fact, the price; significance 150). *News comes to the bar* by the ordinary paid exchange of `offer-facts-at-tavern` and `sell-to-known-buyers`: their `fact-buyers` selector now asks a bartender serving here first, and the keeper of a bar weighs news they lack at `rumour-resale` (1500) per mille of its worth to themself, since it sells again over the counter. *Agent:* the keeper posts the dearest facts they hold (kind's price × confidence, then key), each at that value, when the lines differ from those posted; a person at a bar being kept buys a posted rumour that bears on them (`ingredient-harm` of something in their pantry, a key among their plan's assumptions, or where the material their next upgrade lacks is found) when its worth to them (price × how little they hold it) covers the asking and the purse's spare does. *Failures:* `invalid-params` (no bar, not held, no price, too many lines, a key twice, silence paid for), `not-at-location`, `target-unavailable` (not serving, no place, not posted, no longer held), `insufficient-col`. *Evidence (paired):* two worlds alike but for a warning bought at the bar: the one who bought it leaves the double uneaten when hungry and the other eats it (`a_warning_bought_at_the_bar_changes_what_a_hungry_person_eats`). *Tests:* sim `a_bar_sells_the_rumours_its_keeper_posts_and_the_buyer_learns_what_they_say_only_once_paid`, `a_rumour_is_refused_whole_when_it_cannot_be_sold`; agent `a_keeper_posts_the_dearest_news_they_hold_and_a_patron_buys_what_bears_on_them`, `a_bartender_weighs_news_they_lack_at_what_it_will_fetch`. *Alternatives:* a keeper's standing want by kind with a `sell-rumour` act (the seller cannot see whether the keeper knows it already, so a refusal is repeated blind; an exchange's refusal memory already handles that); the world pricing rumours from the keeper's beliefs (a decision taken for the keeper). | Facts were already goods; the counter gives them a shop and the bartender a trade in them, and the exchange that already exists brings the news in. |
| X3.3 | **Songs (design).** *State:* `World.songs: Vec<Song>`, the songs of each town's tavern: `town`, `subject`, `deed`, `value` (the count its maker held), `maker`, `made` (time), `hops` (the maker's) and `taught` (how many first heard the deed from it): 28 B; at most `songs-per-town` (4) a town, the oldest giving way to a new one; ascending by town then made. *Act:* `make-song {subject, deed}` in a safe town whose tavern holds sessions: the maker holds `deed(subject, deed)` with a count at `assumption-confidence` or more, the deed weighs at least `song-weight` (300), the subject is not the maker, the town sings no song of that deed of that person, and the maker made no song in the last `song-days` (7); told `song-made` (maker, subject, deed; 500). *Singing:* at each of the town's tavern sessions with at least two there, every song is sung: everyone at it but its subject hears the deed at `song-confidence` (600), `Told(maker)` at the maker's hops + 1, with the song as its known origin, so hearing it again is a repetition and adds nothing; a song that was news to someone is told `song-sung` (maker, subject, deed, how many heard it first; significance 0). A deed in a song reaches everyone in the room at once where talk passes two facts a pair, and every new holder adds to its subject's name (the Fame figure and the Registry board read held names). *Observation:* `here.life.songs` (`SongHere {subject, deed, maker, made}`). *Agent:* the keeper of a bar in a town makes a song, in passing, of the loudest admired deed (regard above nought) they hold at `assumption-confidence` or more of someone else, not sung here, when none of the songs here is theirs and younger than `song-days`. *Evidence (paired):* two worlds alike but for a song of a deed; after one session everyone at it holds the deed in the first and only those the talk reached in the second, and someone who heard the song accepts its hero's party invitation where the one who did not refuses (`a_song_reaches_the_whole_room_and_its_hero_is_welcomed_by_those_who_heard_it`). *Tests:* sim `a_song_is_made_only_of_a_deed_held_and_loud_enough_and_gives_way_to_newer_ones`. *Alternatives:* a song carried from town to town by whoever heard it (per-person song memory; what they heard already travels with them in talk); a song night as a pastime (the house-events work); a fame bonus on the subject (a second path to a name beside the beliefs a name is made of). | A song is gossip that does not wait for pairs: it is told to the whole room every session, which is what makes it faster than the news. |
| X3.4 | **Bartenders hear things (design).** *No new state.* An `order` at a bar is a talk with the bartender: the `conversation` rule both ways and news of people, once a day for a pair (not when the drinker has had contact with the keeper today). A regular, someone whose familiarity with the keeper is at least `regular-familiarity` (200), may let slip one belief their share policy keeps to themself (as a drunk's slip at a session chooses one): with `confide-drunk` (300 per mille) when drunk and `confide-sober` (30) otherwise, one draw a drink on the `fare` stream (keyed by keeper, drinker, minute and the bar's served count; the existing `secret-slip` and `slipped-secret` draw kinds); it is told to the keeper as any telling and told `heard-at-the-bar` (drinker, keeper, the fact; 350). The bartender passes things on through the same talk: with each drink served they tell the drinker `bar-talk` (1) of what they hold, the first by the tavern's topic order that their share policy allows, that they did not hear from that drinker and do not sell over the counter. Zero `gossip-facts` turns this off as it turns off a session's talk. *Evidence (paired):* a secret let slip at the bar in one world and not the other: the bartender of the first posts it for sale, and a later drinker who buys it acts on it (`a_secret_heard_at_the_bar_is_sold_on_and_changes_what_its_buyer_does`). *Tests:* sim `a_regular_lets_a_secret_slip_to_the_bartender_and_the_bartender_passes_on_what_they_hear`. *Alternatives:* loosening the bartender's share policy for what they hear (a rule their controller did not choose); the bartender attending sessions to pass it on (keeping the bar is their evening); a chosen confession act (no controller would choose to give away a secret for nothing; drink does it for them). | The bar is the tavern's talk on purpose: the bartender hears more than anyone and decides by their own policy and their own trade what goes on. |
| X1.0 | **Shared shape of the X1 lane (signature dishes, regulars, hosting's effects, rival houses and bad meals).** All four extend the counter (`order`) and the table (`settle_meal`, the hall pot) where a served meal is eaten, through one hook after the eating: `served_meal_eaten(server, diner, dish, grade, harmed)`. No new verb, act or proposal: diners still `order`, hosts still offer a `meal`, people still propose `friend`. New per-person state sits in `Larder` (`signature`, `praise`, `houses`, `bad`), sized in `docs/architecture.md`; the numbers are content (`counter "rules"`: `signature-grade`, `signature-praise`, `regular-visits`) with calibration slots, and one agent scoring value (`table-friend-meals`). What a person knows of others' tables is beliefs and relationship memories (facts `signature-dish`, `home-dish`; memories `hosted-me`, `regular`, `bad-meal`), so an external controller sees the same as the native agent. Protocol: `self.larder.houses` (`HouseVisits`) and `self.larder.signature`, serde default; `PROTOCOL_VERSION` 32 → 33, `PACK_FORMAT` 59 → 60, `SAVE_FORMAT` 53 → 54. No new `RngTag`: nothing here draws. | One hook keeps counters, tables and halls telling the same story; knowledge as beliefs and memories reuses gossip, decay and the external view. |
| X1.1 | **Signature dishes and reputations (design note).** *State:* `Larder.signature: Option<ItemKindId>` (the dish the cook's name is on) and `Larder.praise: Vec<Praise {dish, count}>`, at most four dishes, ascending by dish; when full, a newly praised dish takes the place of the least praised that is not the signature (lowest count, then lowest id). *Lifecycle:* a serving of a cooked dish (not food that keeps) of at least `signature-grade` that a person serves another at a counter or across their table (a hosted meal, a hall pot) and that does the diner no harm is one praise for that dish to its server. When a dish's praise reaches `signature-praise` and is more than the current signature's, it becomes the cook's signature: `signature-dish` (cook; dish-kind; significance 500). From then on, each serving of the signature at `signature-grade` or better that the cook serves and that does no harm records `signature-meal` (cook, diner; dish-kind; significance 100) carrying the deed `named-dish` (witnesses: the actors), and the diner learns the fact `signature-dish(cook) = dish` (observed, full confidence; news 600, so it travels in tavern talk). *Agents:* a diner choosing among the servings to be had here ranks a counter's serving whose keeper and dish match a `signature-dish` belief they hold above any other of its kind (after cooked-before-kept and the dish of home), so they take the named dish over a cheaper or unknown counter's; a keeper with a signature they can cook here cooks and posts it rather than the cheapest dish. *Failure cases:* a harmful serving earns no praise and no signature meal; below the grade nothing is counted; one's own cooking eaten oneself is no praise; a stall, capped below the grade, earns none (the stall cap is locked). *Story:* `the-cook-everyone-waits-for` (`rules/story/cooks.kdl`): after a dish took the cook's name, eight different diners were served it (a tally per cook, distinct diner), with a fixture. *Tests:* sim `a_cooks_best_dish_takes_their_name_once_enough_diners_praise_it`, `a_named_dish_served_is_remembered_by_the_diner_and_spoken_of`; sim paired scenario `a_diner_who_ate_a_cooks_named_dish_seeks_it_out_over_a_like_counter` (two like counters; the earlier meal at the cook's table against none, the later order differs); agent `a_diner_who_knows_a_named_dish_orders_it_over_an_unknown_counters`, `a_keeper_known_for_a_dish_cooks_it_rather_than_the_cheapest`. Alternatives: a lot-borne name on each serving (lots are read by no rule); a deed alone (it cannot say which dish). | The name is a reputation others hold, so it is a belief and a deed, both of which already travel and fade; the cook's own state is only the count that earns it. |
| X1.2 | **Regulars and a "usual" (design note).** *State:* `Larder.houses: Vec<HouseVisits {keeper, visits, last_day, left}>`, at most four counters, ascending by keeper; when full the least visited (then the earliest) the diner has not left is forgotten. *Lifecycle:* every serving ordered at a counter (food or drink) is a visit to its keeper. The visit that reaches `regular-visits` records `became-regular` (diner, keeper; significance 250), warms both ways by the rel-rule `regular` (remembered), and teaches the keeper `home-dish(diner) = dish`: the cooked dish of the pack, with a recipe, that is an attempt at the diner's comfort food (lowest id; nothing is learned where the pack has none). A keeper who serves a regular of theirs the dish they hold as that regular's home dish records `usual-served` (keeper, diner; dish-kind; significance 300); eaten at the comfort grade it eases them as the dish of home does. *Agents:* among the servings here, a counter whose keeper the diner has eaten at before and not left ranks above an unknown counter's of the same kind of serving ("returning diners choose the house they know"); a regular takes their home dish at their house as the homesick take the dish of home. A keeper who holds the home dish of someone here and can cook it cooks and posts it before the cheapest dish. *Failure cases:* a left house is never a known one; a dead keeper's entry ages out; a bar's orders count as visits (a regular at a bar) and its keeper learns the home dish though they may never cook it. *Tests:* sim `a_diner_who_keeps_coming_back_becomes_a_regular_and_the_keeper_learns_their_home_dish`, `a_keeper_who_serves_a_regular_their_home_dish_has_served_the_usual`; sim paired `of_two_like_counters_a_diner_goes_back_to_the_one_they_know`; agent `a_keeper_cooks_the_home_dish_of_a_regular_who_is_here`. Alternatives: a per-tie visit counter on `Relationship` (seventy literals and the protocol's relationship status change for one count); counting `fed-me` memories (four per tie, evicted by weight). | The count is the diner's own record of where they eat; what the keeper knows is a belief, readable by any controller. |
| X1.3 | **Hosting's social effects (design note).** *State:* none beyond memories on ties. *Change per meal:* a hosted meal now warms the two differently: the host's tie to the guest takes `hosted-meal` (trust 5, affinity 40, familiarity 50) and the guest's tie to the host takes the new `hosted-me` (trust 10, affinity 60, respect 10, familiarity 50), both remembered. A meal the host owed (their tie to the guest holds a `hosted-me` later than any `hosted-meal`) is told as `meal-returned` (host, guest; dish-kind; significance 200) instead of `hosted-meal`, with the same effects. *Agents:* (1) a person offering spare servings asks first whoever they owe a meal, then housemates, fellows and warmer ties as before; (2) a hungry person who could cook here and has someone they owe a meal at the table cooks a pot rather than buy a serving off a shelf or a counter; (3) a person at a table with someone their tie holds at least `table-friend-meals` memories of meals with (either kind), who is not yet their friend and is familiar enough for friendship by the pack's own curve, proposes friendship in passing; (4) a keeper keeps their counter's stock for the counter and offers none of it at the table. A guest's warmer tie already makes them likelier to accept the host's next offer (acceptance reads affinity and trust). *Failure cases:* memories are four a tie and the weakest goes; a refused friendship pauses the next by the refusal memory; friendship still needs both sides' familiarity (the resolver's check). *Tests:* sim `a_meal_at_someones_table_warms_the_guest_more_than_the_host_and_a_meal_owed_is_told_returned`; agent `whoever_was_hosted_offers_their_host_a_meal_first`, `someone_who_owes_a_meal_cooks_for_the_table_rather_than_buy_one` (paired), `people_who_have_shared_meals_offer_each_other_friendship` (paired), `a_keeper_offers_none_of_the_counters_stock_at_the_table`, `a_fed_guest_accepts_the_table_of_someone_who_fed_them_before` (paired); sim scenario `a_guest_who_was_hosted_hosts_back_and_they_become_friends`. Alternatives: a per-person ledger of meals owed (the memories already order host and guest in time); making friends of a pair automatically at the third meal (friendship is a proposal both answer). | Reciprocity and lasting ties come from what each person remembers of the other, through acts both controllers share. |
| X1.4 | **Rival houses and bad meals (design note).** *The per-serving mark:* `Larder.bad: Vec<BadServing {kind, grade, qty, condition, server}>`, the servings in the pantry that will make their eater ill, never in any observation (nobody can see a bad serving). A cooked dish to be eaten at once whose step of preparation goes wrong (`preparation_slips`) is no longer spoiled at the making with the cook sickened: the pot is made and looks like any other, and every serving of it is bad, carrying the hazard's condition, with its cook as server. Food that keeps and drink keep the old rule (found spoiled at the making). Taking servings of a kind and grade takes the bad ones first; a serving passed (counter, table, hall pot, gift, exchange) carries its mark to the taker with the giver as server; the end of the sitting discards them. Eating one gives its condition (traced as a step gone wrong, unknowing). *Consequences:* when a served meal harms its diner (a bad serving, or a look-alike double's dish) and the server is someone else, `bad-meal` (server, diner; dish-kind; significance 400) is recorded with the deed `served-bad-meal` (actors witness it; it travels as news), the diner's tie to the server takes `bad-meal` (trust −30, affinity −60, remembered), the diner's house entry for the server is marked left, and the server earns no praise. *Agents:* a diner never orders at a house they left, nor from a keeper whose name they hold below nought (held deeds through `renown::name`), and refuses a meal offered by someone whose house they left. Rivals: a keeper whose dish another counter here sells for less matches that price when it still covers what a serving costs to make, and otherwise turns, at the next pot, to a dish no rival here sells (the one case a keeper reprices with stock in hand). *Failure cases:* a bad serving nobody eats is lost with the sitting; a cook who eats their own bad serving is ill and nobody is blamed; a mixed stack serves the bad first. *Invariant:* every bad entry is of a cooked dish the holder's pantry holds at least as many of. *Tests:* sim `a_pot_whose_step_went_wrong_looks_sound_and_sickens_whoever_eats_it`, `a_bad_meal_at_a_counter_costs_its_keeper_the_diner_and_their_name`, `a_bad_servings_mark_goes_with_it_across_a_table_and_as_a_gift`; sim paired `a_diner_made_ill_at_one_house_goes_to_its_rival`; agent `a_keeper_matches_a_rival_who_sells_their_dish_for_less_or_changes_dish`, `a_diner_does_not_order_from_a_keeper_of_ill_name`. Alternatives: a bad grade (a pantry stack has no room for a mark without one); a lot (read by no rule); spoiling at the making (no diner ever falls ill, the C1b deferral). No act knowingly delivers harm: the cook does not know their pot is bad, and a keeper who knows a dish harms is still refused by `refuse_harmful_food`. | The mark is as bounded as the sitting it lives in, and every consequence goes through beliefs, memories and deeds a diner holds. |
| X1.5 | **X1 as built, where it differs from X1.0 to X1.4.** (1) Numbers: `signature-grade` 3 (a house's dish, so a cook at a public kitchen's or a home's table can earn a name; a stall's cap of 2 keeps stalls out), `signature-praise` 6, `regular-visits` 3, `table-friend-meals` 3; `hosted-meal` familiarity 25 → 50. All are proposals for the integrator's first measured run. (2) The named-dish paired scenario passes the name by word (`a_diner_who_heard_of_a_cooks_named_dish_seeks_it_out_over_a_like_counter`): a diner fed the dish at the cook's table owes the cook a meal and, hungry beside them, cooks for the table rather than order (X1.3), so another guest eats it and tells the diner; that is the name travelling as renown does. (3) A friendship is not offered to someone whose refusal of a proposal the person still remembers (otherwise a refused offer repeats once its pause runs out). (4) A keeper offers none of their counter's stock as hosted meals: before this, the hosting of C2 and the counters of C3 together gave a keeper's stock away at the table. (5) A served meal that harmed its diner is no `counter-meal` and no `fed-me`; whether it harmed is read from the mark on the serving handed over (or a look-alike's harm), never from a bad serving the diner already held. (6) A diner's refusal of a meal at the table of someone whose house they left is a refusal term (the proposal's risk), beside the warmth the `bad-meal` rule took away and the deed they hold. (7) `Tally.sickened` counts bad servings eaten (in padding; read by no rule, reported by the bad-meal row). (8) The `served-bad-meal` deed is taught to its actors, so the server learns of it with the diner; the `named-dish` deed likewise. (9) Not built: a cook who falls ill of their own pot learns nothing from it and goes on serving it; a keeper does not reprice a drink against a rival bar; signature dishes earn no price premium. | Each is the smallest change that keeps the four mechanisms from stepping on each other. |
| X2.1 | **Ingredient quests (C5.6): a house's want is an order (design, written before building).** *Mechanism:* no board and no new proposal. A keeper's want is the existing *order*, an exchange agreed before the thing exists, which until now could await only a key. `is_order` now also awaits a graded *gathered* ingredient the recipient does not hold: a fish, a find of the countryside or of foraging, game, or the produce of a garden (`Content::gathered`); something a shop sells is never awaited. The keeper proposes `Exchange {give: col, want: graded {kind, grade, qty}, at: their counter, window: from want-days days on, for the longest episode}`; the gatherer's accepting it is taking the want; payment is the exchange settling when both stand at the counter inside its window. *Grade:* an order of a gathered ingredient is met at the asked grade **or better**: when the giver does not hold the asked grade, their lowest grades that reach it are given instead, so the better ones stay theirs. This is the one change to how an exchange settles, and only for a gathered ingredient awaited by an exchange whose window began after it was made (an order). *Chronicle:* `ingredient-brought` (gatherer, orderer, the ingredient, the col) when such an order settles, beside the usual `fair-trade`; significance 150. *Failure cases:* nothing brought by the window's end breaks the gatherer's obligation for want of goods (`GoodsUnavailable`: no broken-word deed, no karma, like any promise that could not be kept); the gatherer gives the promise back before the window opens (`withdraw`, the cheaper failure); a keeper without the col breaks `InsufficientCol`; a death voids it; a shop ingredient, a good that is not gathered or a holding at a lower grade is not awaited, so the proposal is refused `MissingItems` as before. *Agents, the keeper:* someone keeping a counter, standing at it in a town, with no want out, looks among the cooked meals they can follow and have a fire for there for one whose every line they can lay in here but one, and that one names a gathered ingredient no shop here sells; the dearest dish wins; they ask it, for the recipe's line, of someone here they believe gathers that kind (an angler, or anyone believed to fish, for a fish; a stalker or anyone believed to stalk, for game; anyone believed to forage, for a find; anyone believed to garden, for produce), the most trusted first, at `want-markup` of what a shop pays for it at the plain grade, out of what is spare. *Agents, the gatherer:* an order of a gathered ingredient they do not hold is worth taking only to someone who could get it (`could_gather`: a water they know that yields that fish within their skill; a field they know with that game; a place they know it is found; a crop of it standing in their plot); having taken it they go where it is to be had and fish, stalk or forage for it until there is no longer time to bring it back by the window's start, and then give the promise back; with it in hand, the ordinary attendance of promises brings them to the counter. *State:* none (the commitment is the want). *Protocol:* none (an exchange proposal). *Tests:* sim, an order for a fish its angler does not hold is agreed, met at a better grade, paid and told; a shop ingredient is never awaited; a lower grade does not meet it and the promise breaks for want of goods with no broken-word deed. Agent: a keeper at their counter asks an angler here for the fish a finer dish needs and nobody for what a shop sells; an angler takes the order only if they know a water where that fish bites; the paired case, two anglers alike but for the order taken: the one who took it goes to the water the fish is in, the other does their own work. *Alternatives:* a want posted on the counter that anyone may fill (a new board in all but name); a player-posted errand (errands are content with fixed ids and the town as giver); an order of the exact grade (a catch's grade is luck, so most orders would fail on a grade above the one asked). | The commitment machinery already carries the whole arc (asked, taken, gone after, brought, paid, or given back) with its failures, its relationship effects and its chronicle; the want needs no state of its own. |
| X2.2 | **Leftovers and charity (C5.10), design written before building; built before C5.9, whose cold snap fills the soup kitchens this builds.** *A house's leftovers:* what a keeper's counter has not sold by evening is given away, through the one serving act there is: the keeper posts the cooked dishes still held at **no price** (`post-menu`, a line at 0) and keeps the counter an hour more; whoever orders a free serving eats it there as any diner does, and nothing moves but the serving. What is still left when the keeper goes to bed or the day turns is lost, as before: given away or lost are the only fates of an uneaten cooked serving, never carried. *A guild's soup kitchen:* a new guild work `soup-kitchen` (built and kept like any work: cost, weekly upkeep; its `effect` is the places it lays for outsiders). At the guild meal (`mess-minute`), after the members' mess, a lit soup kitchen with at least one member at its hall to serve feeds outsiders there who want a meal (not eaten today, or their meal worn off), are not refusing food, and are **in want**: holding less than `alms-below` col (the patronage rules); the poorest first (ascending col, then id), as many as its places, from a member's pot at the hall first, then the guild store's food that keeps. *Telling and renown:* every meal given, at a counter or a kitchen, is told `meal-given` (giver, diner, dish; `second` 0 at a counter, 1 at a kitchen; significance 60) and carries the new admired deed `fed-the-hungry` (all present witness it; three meals to a deed), which, being a member's deed, also counts for their guild's name. *Charity route for the insolvent:* a diner with nothing can order a free serving, or be fed at a soup kitchen; the C3 hand-over across the table remains. *State:* none new (the chronicle names giver and diner, so the reading needs no tally); `PACK_FORMAT` already bumped in this lane. *Protocol:* `GuildWork::SoupKitchen` (appended, kebab `soup-kitchen`), and `here.life.soup_kitchens` (the guilds with a lit soup kitchen where the person stands; serde default). *Agents:* a keeper of a house or a stall whose greed is below the pack's `leaning`, in the evening, with cooked servings of the menu still held, posts them free and keeps the counter an hour if that outweighs their evening; a diner takes a free serving only when hard up (their purse does not cover the days of bed and board they keep back) or unable to pay for any meal here, so what is given goes to those in want; someone hard up and not yet hungry, where a soup kitchen is lit, holds off buying or cooking a meal in the `alms-wait` minutes before the guild meal; a steward builds a soup kitchen once the guild keeps a mess, the less greedy the more readily; a member cooking for the hall's table counts the outsiders present among those it feeds when the hall keeps a soup kitchen. *Failure cases:* no member at the hall (nobody to serve: nothing is laid); nothing in a pot or the store (nothing is laid); an outsider not in want (not served, unless the day is cold: C5.9); a dish the server knows harms (not served, the no-poison rule); no room in the diner's pantry (passed over). *Tests:* sim, leftovers ordered free are eaten and told with the deed, and nothing is carried; a soup kitchen feeds outsiders in want poorest first up to its places, from the pot before the store, and nobody when no member is there; a diner with nothing is fed by either route. Agent: an open-handed keeper gives the evening's leftovers and a greedy one does not; a free serving is taken by the hard up and left by others; a steward with a mess builds a soup kitchen. *Alternatives:* a keeper act handing a serving to a chosen person (the keeper cannot see who is in want, and a gift needs no new act); a soup kitchen as a guild policy flag on the mess (a work has upkeep and can go dark, which a policy has not: charity that costs nothing would be no choice); a per-person tally of meals received (the chronicle already names the diner). | One serving act and one table work cover both, so the carry rule, the no-poison rule and the counter's lifecycle hold without a new path. |
| X2.3 | **Seasonal and weather menus (C5.9), design written before building.** *The calendar:* the one `Content::season` of the garden rules (winter from day 340 of the year, spring 104, summer 196, autumn 270); a run begins at day 0 of the year, in winter, and a 180-day run reaches spring on day 104. *Ingredients follow it:* an `ingredient` may say the seasons it is in (a `season "spring"` line for each), kept in a side table `Content.in_season` (ascending by item; an ingredient with no line is in season all year). Out of its seasons a shop asks `out-of-season` per mille of its price for it (the patronage rules; 1500: what is kept or brought from far off is dear), in the quote and at the counter alike (`World::shelf_price`), and the countryside does not yield it to a forager. Game keeps its own seasons and a garden crop its sowing seasons, as before. Authored: eggs, milk and cream in spring and summer, butter in spring to autumn; on floor 1 watercress from autumn to spring, the brown cap and wild honey in summer and autumn, crab apples in autumn and winter; on floor 2 highland leek in spring, rock cress and white clover in spring and summer, wild rye in summer, puffballs in summer and autumn, juniper in autumn and winter; on floor 3 fern croziers in spring, rain nettle in spring and summer, chestnuts, rowan and beech nuts in autumn, the velvet mushroom in autumn and winter. Hill thyme, staples and the countryside's named finds keep no season (their doubles and small rules are the countryside's, not the calendar's). *Menus change through the year:* no new rule. A keeper's menu is already the cooked meal they can lay in and cook most cheaply a serving, priced at its cost and markup, reposted when the stock is out; with seasonal shelf prices the same house posts a different dish, or the same dish at another price, as the seasons turn. Each menu posted is told `menu-posted` (keeper, the first line's dish and price; significance 0, as a shift is), so a reader can compare a house's menus across the year. *A cold snap fills the soup kitchens:* a cold day is one whose weather is among the garden rules' `frost` weathers (snow); on a cold day a soup kitchen lays its places for anyone outside the guild who wants a meal, not only those in want, and anyone (not only the hard up) holds off a meal for it in the `alms-wait` minutes before. *State:* the side table in the pack; no world or person state. *Protocol:* none (prices arrive in the vendor quotes; the season is the pack's calendar on the observed day; the weather is already observed). *Failure cases:* a pack with no garden calendar has no seasons (everything is in season); an ingredient whose seasons are all four is the same as none (Cardinal refuses it as meaningless, and a season named twice). *Tests:* content, the calendar puts an ingredient in and out of season; sim, a shop asks more for eggs in winter than in spring, at the quote and when bought; a forager finds no out-of-season ingredient; a soup kitchen feeds the comfortable on a cold day and not on a mild one, all else equal (the paired case for the cold snap). Agent: one keeper, the same shelves in winter and spring, posts a different menu (the paired case for seasonal menus); on a cold day someone not hard up waits for the soup kitchen. *Alternatives:* a seasonal price table per vendor (a second place to keep in step with the ingredients); seasonal weather shares on each floor's climate (the floor-1 climate's snow is not seasonal, so cold snaps fall in any month; it would fix that and C8's summer frosts, but changes every weather-reading system at once and is left as a proposal); a keeper's menu that reads the weather directly (a cold-day dish; nothing in the dishes says which are warming, so it would need content this phase does not author). | The calendar exists once; prices and finds that follow it are enough for the keeper's existing rule to change the menu. |
| X2.4 | **Critics (C5.11), design written before building.** *Who:* anyone may post a rating; natively the critics are the curious (curiosity at least the patronage rules' `critic-curiosity`), whose careers take them about: a person who travels, never a travelling cook. *What is rated:* the reviewer's own last meal at a counter. The world keeps, for each person, their last meal bought or given at a counter in the last `review-days` days (`World.patronage.visits`: diner, keeper, dish, grade, day; one a person, 16 B, at most the population), refreshed by every `order` of a dish. *The act:* `review {keeper}` posts a rating of `keeper`'s counter on the notice board of the town where the reviewer stands (the Registry: a town, and no crime mark). It is refused `invalid-params` without a meal of that keeper's in the last `review-days`, and `not-allowed-here` outside a town or with a mark. The rating is the stars of that meal (its grade, 1 to 5); the visit is used up, so one meal is reviewed once. *The board:* each town's notice board keeps one review a keeper, the latest (`World.patronage.reviews`: town, keeper, critic, stars, day, the event; 20 B each, at most towns times keepers), for `review-stands` days. Anyone in the town sees it in `self.registry.reviews` (keeper, critic, stars, day), whether or not the week's names are posted yet. *What it does:* a review of `praise-stars` or more is the keeper's `well-reviewed` deed, one of `pan-stars` or fewer their `ill-reviewed` deed (new deeds, admired and despised), taught to everyone at the posting and, at their daily reading of the board, to everyone in the town, at the board's confidence with the Registry as source, never twice for the same claim; a middling review is told and teaches no deed. Being deeds, reviews are fame: they travel by gossip, feed the keeper's name and their guild's. *Where diners go:* a diner weighs a serving at a counter as one grade better when they hold the keeper well reviewed more than ill, and one grade worse the other way, so of two counters alike the praised one is chosen, even at a higher price, and the panned one passed by. *Telling:* `counter-reviewed` (critic, keeper, stars; significance 200), the reviewer's story for the notable-events system. *Agents:* a curious person in a town, with an unreviewed counter meal of the last `review-days` and no review of their own of that keeper on this board, posts one in passing. *State:* `World.patronage` (above), size note in `docs/architecture.md`; `SAVE_FORMAT` 54. *Protocol:* act `review {keeper}`; `self.registry.reviews` (`ReviewPosting`); `self.larder.last_counter` (`CounterVisit`: keeper, dish, grade, day), each serde default. *Failure cases:* no meal to review, a meal too old, outside a town, marked (each refused, nothing told); a keeper who has died (the review is still posted: the board tells what was eaten); a board's review lapses after `review-stands` days. *Tests:* sim, a meal at a counter is reviewed once at a town's board and taught as a deed to those present and to readers of the board; a review without a meal, outside a town or twice for one meal is refused; reviews lapse. Agent: the paired case, two counters alike but the dearer one praised: a diner who has read the praise eats at the praised house and one who has not eats at the cheaper; a curious diner with a meal to review posts it, an incurious one does not, and nobody posts twice. *Alternatives:* a fact of its own for a rating (a second fame beside the deeds, with no gossip, decay or standing of its own unless all built again); reading a review only from the weekly board (a week late at best for something seen yesterday); a critic career (careers already crowd the slots, and a curious traveller needs none); rating price against a worth (no dish has a reliable shop worth to compare with since shops sell no meals). | Reviews made deeds reuse the whole renown machinery (witnesses, gossip, decay, standing, the guild's name), so a rating has consequences without a new kind of belief. |

## 15. Campaign log

Append as you go: date, phase, what was done, evidence (test names, batch directories, key
numbers), exceptions and their reasons. The final report (§0.7) goes at the end.

### C0 (orchestrator): measure — 2026-10-09

Tree at 9f3db14 (meal-provenance capture, meal_share reader, longevity overlay). Runs:
`batches/c0-200` (seeds 1..3, 200 people, exercise profile, `experiments/longevity.kdl`, day cap 180;
all three reach day 180 as `Stalled`, i.e. the cap), `batches/bench-c0.json` (bench, seed 42, 60 days),
`batches/c0-1000` (seed 1, 1,000 people, same profile; see below). Batches are not committed.

**Baseline, 200 people, seed 1 (health.json `meals`; seeds 2 and 3 completed but their health
reports were not rendered, the figures below are seed 1 and are the reference for the paired C1a
comparison):**

| Reading | Value |
|---|---|
| Fresh-meal share (person-cooked servings / all food servings), trailing week | day 7 **14‰** (36 of 2,567), day 14 **8‰**, day 30 **0‰**, day 60 and after **0‰** |
| Whole run | 59 of 37,112 servings person-cooked (**1.6‰**); 36,870 bought cooked (99.4%); 183 raw; 0 favourites; **0 maker-unknown** |
| Cooked by eater / by other | 44 / 15 (the 15 changed hands in a paid exchange) |
| People with cooking slotted | 5 of 186 living at the horizon; median proficiency 3‰, max 6‰ |
| Cook time | 830 minutes of 48.2 M observed actor-minutes (**0‰**) |
| Empty pantries | 6% on day 1, 17.5% by day 14, rising to about a third later |
| Hunger | share of person-days ended fed **562‰**; hungry at checkpoint: day 7 170‰, day 14 ~200‰, day 30 **317‰**; 677‰ hungry at the horizon |
| Money | food is 770,554 of 6.86 M col of sinks (**11.2%**); drink 49,727 (0.7%); beds 14.5%, rent 50%; sources: monsters 16.4 M, shop stock sales 1.25 M |
| Drinks | 5,183 bought, 4 made, 0 other (no counter exists) |
| Poorest tenth slept in a bed and ate (existing gate) | day 7 350‰, day 14 200‰, day 30 **50‰** — already far under its 85-90% band on this tree; "no regression" below means no worse than this |

**Verdict on the historical estimate.** The "about 1%" figure is confirmed in order of magnitude
and understated for the early game: 1.4% on day 7, falling to zero by day 30. Meals are
overwhelmingly shop-bought. The instrument classifies every serving (maker-unknown is zero).

**Performance baseline** (bench, seed 42, native, 60 days; measured while a build was running on
the same four cores, so noisy): 200 people **70.4 s**, 1,000 people **377.7 s** (≈6.3 s per
simulated day), snapshot 65.5 MB and 255.6 MB. Proposed budget: a 1,000-person 60-day run at most
**1.3 x** the baseline (≈490 s) on an idle machine, re-measured alone in C4 and C9.

**Thresholds fixed at C0 (proposals; the owner may revise):**

- Hunger adequacy (gate from C1a): share of person-days ended fed no lower than **562‰**, and
  the day-30 hungry share no higher than **317‰**, on the paired 200-person seeds through C2;
  from C3 on, fed person-days at least **700‰** (restaurants and stalls exist). The "cooked meal
  within a bounded wait" reading is taken at the shop/kitchen level in C1a: the bound is one
  waking day.
- Money flow (gate from C4): total col supply within **±20%** of the C0 run at day 180, and food
  col removed from the economy (ingredients, fuel, fees) at least **3%** of sinks so food is
  still a sink, not only a transfer.
- Food time (gate from C2): cooking, eating, waiting for a meal and obtaining ingredients at most
  **8%** of waking actor-minutes (baseline cooking is 0.02%).
- Early ramp points (§11.1): the day-7 start is 1.4%, so 20 / 45 / 65 / 80 stays; no change.
- Drinks (§8.3): baseline is 5,183 bought to 4 made per seed-1 run, 0 over a counter; no share
  marker until C3 has measured one.

**1,000 people, seed 1, day cap 14** (a full 180-day 1,000-person run stores about 25 GB of daily
snapshots and filled the disk, so the long-horizon 1,000-person reading is taken at the end of the
campaign, C9, with snapshot pruning): fresh-meal share **9‰ on day 7** (125 of 12,723) and **8‰ on
day 14** (98 of 11,588); 17 of 983 living with cooking slotted; fed share of person-days 916‰ over
the first fortnight. This agrees with the 200-person range: the historical estimate holds at 1,000
people at **0.8% to 1.4%** over the first two weeks. (200-person day 30 onward: 0%.)

### C1a (implementer): the basic provisioning path - 2026-10-09

Delivered in two commits on `claude/cooking-c0-measure`: tiers, plain fare and the kitchen ladder
(C1a.1), then the carry rule, named-food dispositions and the cooking decision (C1a.2-4, decisions in
section 14). Content: `larder/provisions.kdl` (six keeping dishes with recipes), kitchen fees on every
town, `PACK_FORMAT` 52, `content/ids.lock` regenerated.

**Exit run.** Overlay `experiments/no-shop-meals.kdl` removes the 168 cooked-dish stock lines of every
vendor (real stock untouched); with `experiments/longevity.kdl`, 200 people, exercise profile, 180
days, seeds 1..3, one batch at a time: `batches/g3-s1`, `g3-s2`, `g3-s3` (binary `batches/wl-g3`;
snapshots pruned after each run, health JSON kept). Reference: `batches/c0-200`.

| Reading (seeds 1 / 2 / 3, median) | C0 baseline (shops sell meals) | C1a, shop meals removed |
|---|---|---|
| Fed share of person-days (gate: at least 562) | 562 / 553 / 607 (562) | 911 / 894 / 905 (**905**) |
| Hungry at day 30 (gate: at most 317) | 317 / 349 / 320 (320) | 144 / 137 / 137 (**137**) |
| Hungry at day 14 | 232 / 239 / 194 (232) | 150 / 206 / 175 (175) |
| Hungry at day 7 | 170 / 150 / 130 (150) | 145 / 170 / 120 (145) |
| Hungry at days 2-3 | 50-60 | 70-160 (worse: the first days are spent buying and cooking) |
| Hungry at the horizon | 677 / 640 / 566 | 220 / 219 / 188 |
| Poorest tenth, bed and meal: day 7 | 350 / 350 / 350 | 200 / 350 / 50 (**median 200, below**) |
| Poorest tenth: day 14 | 200 / 200 / 263 | 200 / 200 / 100 (200, equal) |
| Poorest tenth: day 30 | 50 / 105 / 52 | 200 / 263 / 150 (200, above) |
| Meals eaten that a player cooked, day 14 / day 30 | 8 / 0 | 951 / 962 (seed 1) |
| Cooked servings held outside a sitting, any checkpoint, any seed | n/a | **0** |
| Departures fed / carrying food that keeps (seeds 1..3) | n/a | 789 / 795 / 778 and 573 / 609 / 547 |
| Cooking minutes / observed actor-minutes | 0 | 24 per mille (inside the 8% food-time budget) |

Gates: hunger adequacy is met on all three seeds (both thresholds, with the day-14 and day-30 readings
well inside the baseline); the carry invariant holds over the whole batch; the tier property test
and the named-food tests pass. **The poorest-tenth guard is not met at day 7 on the median** (200 against
350; one seed matches, two are lower), is equal at day 14 and better at day 30. Reading: the cohort is
the 20 lowest wallets that day, mostly level-1 people who do not earn (wallets of 0-4 col, rough
sleepers by their own policy); their bed counts fell from 8/7/9 to 4/7/1 while meals eaten rose from
13/16/15 to 17/17/18. I found no cooking cost that explains it (a gruel costs about what a tavern
porridge did, and no more beds were skipped across the whole population: the sleep-place markers are
within noise), so I treat it as a cohort-selection and small-sample effect, not a defect of the
provisioning path, but it is a recorded gate miss, not a pass. Experiments used: 1 of 5 (C1a.4); the
first run (g2, before it) read fed 817 / 791 / 800, day-30 hungry 204 / 217 / 242, poorest tenth day 7
400 / 300 / 150.

**Side effects to know about (all seeds, day 14/30 against baseline).** Cooking is a livelihood now:
"all gathering and making trades together" 277 -> 517 and 220 -> 597 (seed 1) and the like in seeds 2
and 3; "meals eaten that a player cooked" 8 -> 951; payments between players rise by about 20-100%;
the median level of the living and of the highest tenth is about one level lower at day 30, and quest
and guild-works markers move (squads, halls, quests finished in a week). Time spent cooking and
queuing for a fire is the plain reading; none of these rows is a C1a gate. 39,000-40,000 cooked servings
per seed are lost uneaten at the end of their sitting (against about 64,000 eaten): a cook makes a
batch for one. That waste is the lever C2 (shared tables, leftovers, charity) is meant to use.

**Tests.** Focused: a2-agent 391 pass; a2-sim 796 pass, 36 fail (the same 36 as before this phase);
a2-model all pass; a2-worldlab all pass but two (`tuning_catalogue::tests::inventory_includes_vectors_and_entity_local_numbers`
and `overlay_context_is_preserved_and_masked_points_are_explicit`); a2-analysis 2 fail
(`a_real_run_is_reckoned_once...`, `each_life_is_stays_end_to_end...`); a2-cardinal 12 fail; a2-content 1 fail
(`armor_slots_are_required_only_for_armor_when_loading`). The worldlab tuning-catalogue pair, the analysis pair
and the content test fail identically on a clean checkout of the C0 commit (checked in a separate worktree). The
report tests' "climb" fixture (seed 1, four days) assumed nobody clears the first floor in that time; with
this phase's agents the world clears it itself on day 3, so the fixture now runs seed 2, where the
assumption holds (11 report tests recovered).

**Full gate, run once at the end** (`make ci`, because this phase changes the pack format, the sim's
causal state and the agents' decisions, which only the determinism step covers): lint-floats and
lint-banned pass; **determinism passes** for every world seed and every battle scenario (separate
processes, identical hashes); the tests and battle checks fail, in tests that this phase did not
touch and that fail identically on a clean checkout of the C0 commit: a2-sim 36, a2-cardinal 12,
a2-cards 13, a2-worldlab 12 (all features; 3 with default features), a2-analysis 2, a2-content 1,
a2-protocol 1, and in the battle-text crate 6 and in `battlelab check` the `boss-clears`,
`narration-parties` and `dependencies` (no network) checks; the battle crates are not changed by
this phase. So `make ci` does not pass on this tree, before or after C1a; nothing it newly fails is mine.

**Exceptions.** (1) The hungry-share and carry rows are not in the marker registry
(`docs/BALANCE-MARKERS.md`, `marker_*.rs`); they are read from `worldlab health` meals. (2) Poorest
tenth, day 7, as above. (3) Preexisting failures listed above are not cleared.

### C1b close-out (implementer) - 2026-10-09

Delivered in 18fb1774 (reader and guards; decisions C1b.6 to C1b.8 in §14) and the commit that adds
this entry. The owner cut the phase short: two tuning experiments at most, one three-seed 180-day
batch as the final read, focused tests only.

**Final read** on the tree at 2d376e43 (which also carries the portability commits, the test-repair
merge and the zero-time-journey fix made beside this phase), `batches/c1b-final` (200 people, seeds
1-3, exercise overlay plus `experiments/longevity.kdl`, floors 3, day cap 180, run with explicit
overlays and parallel seeds, which reproduces the `--profile exercise` worlds: the C0 rerun matched
C0's recorded poorest-tenth values exactly). Earlier reference on 0c377907: `batches/c1b-base`.

| Gate or reading (seeds 1 / 2 / 3, median) | Target | C1b final (2d376e43) | C1b at 0c377907 |
|---|---|---|---|
| **Hunger adequacy**: fed share of person-days | at least 562 | 889 / 898 / 915 (**898**, met) | 899 / 896 / 922 |
| **Hunger adequacy**: hungry on day 30 | at most 317 | 252 / 125 / 130 (**130**, met) | 113 / 164 / 129 |
| **Cooked food held outside a sitting**, worst checkpoint | 0 | 0 / 0 / 0 (met) | 0 / 0 / 0 |
| **Poorest tenth slept in a bed and ate**, day 7 | at least C0's 350 | 200 / 400 / 250 (**250, unmet**) | 200 / 100 / 250 (200) |
| Poorest tenth, day 14 | at least C0's 200 | 100 / 100 / 0 (**100, unmet**) | 250 / 300 / 210 (250) |
| Poorest tenth, day 30 | at least C0's 52 | 50 / 150 / 250 (**150**, met) | 250 / 200 / 210 (210) |
| Fresh-meal share (corrected reader), days 7 / 14 / 30 / 60 | ramp gate from C2: 20 / 45 / 65 / 80% | 587 / 629 / 651 / 706 per mille (medians) | 587 / 644 / 665 / 683 |
| Food that keeps, share of servings, day 7 | reading | 1,101-1,124 of about 3,100 (about 36%) | about 35% |
| Fresh-meal share over the whole run | reading | 702 / 687 / 691 | |
| Poison eaten by mistake (watch), days 7 / 14 / 30, per mille of the living | at most 30 / 20 / 10 | 5-20 / 5-20 / 0-5 (met) | |
| Departures fed / carrying food that keeps | watch | 777-808 / 474-525 per mille | |
| Cooked servings lost uneaten, per seed | watch | 38,334 / 39,639 / 41,546 | |

The day-14 drop between the two trees came with the commits merged after 8c6c3020: a reference run
of 8c6c3020 (which already has 18fb1774 and the portability commit) on seeds 1-2 to day 60 read the
same 250 / 300 at day 14 as 0c377907. The poorest-tenth readings move by 50-300 per mille between
trees that differ only in unrelated code; the cohort is 20 people.

**Person-cooked share re-read.** The 94-98% of the handoff counted food that keeps a person made;
corrected (C1b.6) the fresh-meal share is 58-60% at day 7 and 65-73% from day 30, already above the
day-7, day-14 and day-30 ramp points; food that keeps is a third of servings. Cooked-by-other is
almost nil (under 15 servings a week): the social economy has not begun, as expected before C2/C3.

**Poorest tenth: diagnosis and experiments** (C1b.8): 2 used of the 2 the owner allowed. E1
(cooking waits for the morning at night unless hungry) worse; E2 (the bed withheld only after a
failure a bed could cause) inconclusive, and it surfaced a kept-fight invariant failure on seed 1 at
day 12 (a raid's boss fight with `combatants != players + count`, in `World::validate_fights`), a
defect outside cooking. Both reverted. **The gate is unmet at day 7 (and, on the final tree, day
14).** Best checkpoint: the tree without either experiment (18fb1774 on 8c6c3020; on the final tree,
2d376e43). Best hypothesis: bedtime cooking puts a failure-prone turn between the poor and their
bed, and the bed is withheld after any failure; E2, once the kept-fight invariant is repaired.

**Review of the no-poison hook** (C1b.7): three gaps closed (home store, table-souring double eaten
knowingly in company, agent eating a held dish of a known double); the `Harmed` reader now counts
mistakes of the living only.

**Determinism.** `cargo xtask determinism` was not run: it builds release binaries and runs five
default worlds (1,000 people, ten floors, 365 days) twice, which is not quick. Instead the final
binary ran seed 1 (200 people, exercise and longevity overlays, floors 3, 30 days) twice in separate
processes: identical hashes (`d416ab30…44ccc`), before and after the zero-time-journey commit.

**Tests.** Added: `food_that_keeps_is_never_a_fresh_meal_whoever_made_it` (worldlab meal reader),
`a_poisoning_by_mistake_is_one_the_living_did_not_know_of_and_choices_are_counted_apart` (poison
reader), `nobody_who_knows_it_harms_puts_it_in_the_households_store`,
`a_double_whose_harm_sours_the_table_is_not_eaten_knowingly_in_company`,
`a_dish_of_what_the_person_knows_harms_is_not_their_supper` (sim, `countryside/chain.rs`). Focused
runs on the final tree pass: a2-sim `life::larder|life::sitting|life::countryside` (66), a2-agent
`life::larder|life::home` (37), a2-worldlab `meal_share|stage_health|marker_economy` (28); a2-agent
(396), a2-model and a2-content passed whole on 18fb1774. a2-sim `life::home` had three failures
(fame calendar history, a rough night's rest, renting), owned and since addressed by the test-repair
lane; none touches the store guard. The full a2-sim lib run was not made (owner's rule; one test is
reported to hang).

**Contract changes.** `Stow` refuses food the stower knows harms, and `Consume` refuses a known
table-souring double while any of the eater's company stands with them (both `NotAllowedHere`). The
`worldlab health` `meals` keys `person_cooked`/`person_cooked_share` are now
`fresh_meals`/`fresh_meal_share`, with a new class `food-that-keeps`; the poison reader's week
fields are renamed (`doubles_eaten`, `doubles_eaten_unknowing`, `doubles_eaten_knowing`,
`living_people_harmed_any_way`). No protocol, pack-format, save-format, state, `RngTag` or chronicle
change.

(The handoff written at the close of C1b is superseded by the Final report at the end of this log.)

### C7 (implementer): hunting game — 2026-10-09

**Outcome: implemented, not measured.** Built on lane branch `worktree-agent-af3221972ee80b62c` from 2d376e43
(commits f585e7fc design note, 5cca4cff core, 77abe6b8 content and agents, 98de3ef3 tools and docs, and the closing
commit with this log). Midway the owner moved all verification to the integrator, so no batch, health read,
determinism run or gate measurement was taken here; the exit gates below are **pending the integrator's reading**,
not met and not missed.

**What exists** (decisions C7.1 to C7.7):
- Skill `stalking`, career `stalker` (goal `work-the-land`, method `stalk-the-best-ground`: travel to the
  `stalking-ground`, `stalk` until `game-bag-full`, travel to the nearest safe town), verb `stalk` (`Action::Stalk
  { hours }`, 1 to 6 hours, unsafe field with game), chronicle kind `stalk` (stalkers, taken; significance 0;
  sentence in `rules/telling/medicine.kdl` beside forage's).
- 29 game on the ten floors (`floors/<n>/game.kdl`; 10 seasonal, 5 with hours, 2 with a sky), four shared meats
  (Field Hare, now game and no longer a West Field forage; Game Bird; Venison; Wild Pork), each dangerous raw
  (`violent-sickness` 400) with a judgement row and codex reason; smoked game (campfire, plain, keeps), game jerky
  (curing rack, cooking, keeps), spit-roasted game, game stew (plain) and roast game (`larder/game.kdl`); tools of
  game (Wire Snare +1; Hunting Bow +1, opens Venison; Boar Spear +2, opens Wild Pork) stocked on every floor that
  needs them. Hides and bone go to the existing `hide`/`bone` bulk stocks the tailoring and smithing recipes burn.
- Battle pack: `work::Kind::Stalk`, `Profile.game`, three profiles in `rules/battle/work-stalking.kdl` (small game,
  deer, boar); four worker responses on the shared work worker; `check-bridge` requires every game in exactly one
  stalking bout (passes; `codex-gaps` 0 unsaid).
- Sim: `World.game: Vec<GameStock>` (16 B a game), daily regrowth and hunted-out counting in `day_game`,
  `start_stalk`/`complete_stalk` (`life/game.rs`), every kill a retained work bout (`Work.stalking`), per-person
  `Larder.stalking` tally (20 B; Larder 240 B, Player 3,832 B), observation `LocalLife.game`.
- Agents (`agent/life/game.rs`): the career's bindings; selling meat, cured game, hide and bone; smoking the take;
  buying tools; stalking for one's keep when it beats fishing (a person who cannot fight can live by it).
- Measures: run metrics `game.*` and the watch row "Game taken per place, and places hunted out for more than a
  few days" (The economy; at most 10% of places; `docs/BALANCE-MARKERS.md`, `stage_health.rs`).

**Contracts surfaced:** `PROTOCOL_VERSION` 27 -> 28 (`Action::Stalk`, `LocalLife.game`, serde default);
`PACK_FORMAT` 54 -> 55; `SAVE_FORMAT` 47 -> 48 (`World.game`, `Work.stalking`, `Larder.stalking`); `RngTag::Stalking`
(32); draw kinds `stalk-find`, `stalk-kind`, `stalk-grade`; `Condition::GameBagFull`; input `stalking-ground-known`;
selector `stalking-ground`; `Origin::Game`, `OriginHow::Game`, `FoodGroup::Game`, `ToolKind::Game`, `GameId`, lock
category `game`; `a2_content::Season` (from the calendar; the gardening lane may need the same type: keep one).

**Tests written:** sim `life::game::tests` (8: field and hours, a stalk takes and dresses, a botched kill spoils the
meat and keeps the hide, master against novice, deer want a bow and are gone in spring, hunted-out days and
regrowth, save and restore, the verb through `apply`); agent `life::game::tests` (4: worth by head and season, the
stalker's round, stalking for one's keep, buying the bow); protocol round trip extended (stalk action, game
observation and its absence). The sim and the first three agent tests passed before the owner's instruction; the
tool-purchase test and the updated memory size assertion (`memory::tests::daily_life_counts_...`, 3,832/240) have
not been run.

**For the integrator to run:** `cargo test -p a2-sim -- life::game bridge::work life::larder memory`, `-p a2-agent
life::game`, `-p a2-protocol`, `-p a2-cardinal`, `-p a2-worldlab balance_markers`; `a2-cardinal check-bridge content
content`; `codex-gaps content`; `cargo xtask determinism`; then a 3-seed batch and its `metrics.json` `game.*` and the
game marker. **Exit readings:** game taken in most worlds (`game.taken`, `game.places_taken_from` > 0 per seed); no
place hunted out more than a few days (marker <= 10% at days 7/14/30, `game.hunted_out_over_three_days_now`, and the
longest run); hunters sell meat, hides and cured meat (`game.meat_sold`, `game.hide_sold`, `game.cured_sold`,
`game.sellers` > 0); `career.stalker`.

**Known risks:** whether anyone takes the Stalker career (its terms are untuned) and whether the find and regrowth
numbers keep places from staying hunted out are unmeasured; every kill runs an engine bout (bounded retention); the
judgement table's safe-raw majority is now 330 of 438 (75.3%, the test asks more than 75%); Field Hare no longer
grows in West Field's forage.
### C2 (implementer): make cooking the default - 2026-10-09

Built on its own branch in three commits: 1c17bba0 (the kept-fight invariant), e2b04223 (the bed after
a failure) and the commit that adds this entry (hosting, the hall table, the cooking decision and plain
yield, the readers and the docs). Decisions C2.1 to C2.6 in §14. Midway the owner moved all verification
to the integrator: from then on nothing was run but the compiler (`cargo check --profile iteration-test
--tests` on a2-protocol, a2-content, a2-sim, a2-agent, a2-analysis, a2-worldlab, all clean).

**What exists now.** `Proposal::Meal { dish, at, window }` (protocol 28): a host at their table offers a
serving of a cooked dish they hold; agreed while both are still there, it passes and is eaten at once,
told as `hosted-meal` (significance 120, sentence in `telling/chronicle-fare.kdl`), and the rel-rule
`hosted-meal` (affinity 40, trust 5, familiarity 25, remembered) warms both. Refused for a dish the host
knows harms (`refuse_harmful_food`), food that keeps, a dish not held, a guest not there; a late answer
fails `target-unavailable` and the offer lapses unanswered. The guild mess serves members a member's pot
cooked for the hall before its store. Agents offer spare servings (housemates, fellows, then affinity),
accept by hunger or by tie, skip cooking when a meal is offered, cook for the hall table in the hour before
the mess and wait for it, and prefer a pot that covers the table. Plain fresh fare makes 4 servings.
The bed is withheld only after `InsufficientCol`/`NotAllowedHere`. Readers: `meals.food_time`,
`meals.tables` (hosted meals, guests and pairs hosted twice, hall meals). The kitchen ladder (2/3/4) was
already content and is unchanged.

**Measured before verification passed to the integrator** (seeds 1-2, 200 people, 60 days, exercise and
longevity overlays, floors 3, `--metrics-only`; references on the same tree): `batches/c2-ref` (fight fix
only): poorest tenth 300/100/100 (medians, days 7/14/30), fresh share day 60 725/638; `batches/c2-e2`
(bed fix): poorest tenth 300/332/228, fed person-days 926/919, fresh 689/707 at day 60 (adopted, the
deferred experiment; 1 of the 3 left for that gate). `batches/c2-h1` (hosting, before the trace fix of
C2.6): 11,757 and 11,694 hosted meals, 198 and 199 of 200 guests hosted twice or more, 1,850 pairs
hosted twice, hall meals 6 and 22, food time 29 and 30 per mille (gate at most 80), carry 0, cooked
servings lost 22,076 and 22,091 (down from about 39,000 a seed over 180 days in C1b, read over 60 here),
fresh share 413/411 at day 60 (read through the reader fault C2.6 fixes, so not a gate reading), poorest
tenth 350/275/50, and the seeds ran about 4.5 times slower.

**For the integrator.** Run the new and changed tests: a2-sim `boss::tests::an_attempt_on_a_lord_who_kept_his_guards_is_kept_as_a_sound_fight`,
`life::sitting::tests` (all; four servings now, and `a_host_seats_a_guest_at_their_table_and_the_guest_eats_there`,
`a_meal_is_offered_only_across_the_table_and_agreed_to_only_while_it_is_still_there`),
`guild_works::tests::the_hall_table_serves_a_members_pot_before_the_store_and_only_at_the_hall`,
`countryside::chain::a_controller_that_knows_a_thing_harms_cannot_hand_it_on_by_any_ordinary_act` (now also the meal),
`tuning_trace::tests::a_meal_served_at_a_hosts_table_is_eaten_as_the_hosts_cooking_and_not_as_a_sale`,
`memory::tests` (the size assertion is 3,816/224 B now; not run); a2-agent `life::larder` (three new:
`spare_servings_of_a_meal_are_offered_at_the_table_to_housemates_and_warmer_ties_first`,
`a_meal_is_accepted_by_whoever_would_eat_and_by_the_fed_only_for_a_warm_tie`,
`a_member_cooks_for_the_hall_table_before_its_meal_and_keeps_the_pot_there`) and `life::home`
(`only_a_bed_refused_keeps_a_person_up_and_any_other_failure_does_not`, passed); a2-protocol
(`a_meal_offered_at_the_table_is_a_proposal_like_any_other_on_the_wire`, passed); a2-worldlab (the tally
literals changed). Then the C2 exit read on three seeds, 180 days: fresh-meal share at least 50% and
the ramp rows, `meals.food_time.share` at most 80 per mille, `meals.tables` (hosted meals, guests hosted
twice, hall meals), carry 0, the poorest tenth against C1b's 250/100/150, hunger adequacy, and the
wall time per seed; `cargo xtask determinism` (causal state and decisions changed).

**Risks and open items.** (1) Speed and history growth: every offer is a commitment, a message and
chronicle entries (proposed, two kept, hosted-meal); `deadline` scans all messages. If the slowdown holds
on an idle machine, the cheapest levers are offering only to ties with positive affinity, or a lighter
chronicle for a meal's commitment. (2) Content locks: `content/ids.lock` was regenerated (the new
chronicle kind and rel-rule shift later ids); re-run cardinal if another lane changes content. (3) A
gift of a cooked dish (`GiveGift`) still loses its cook in the trace, as before this phase. (4) Run before the instruction and passing: a2-sim `life::sitting` (with both hosting tests),
`guild_works::tests` (with the hall test), the no-poison controller test; a2-agent `life::larder` (with the
offer and acceptance tests) and `life::home`; a2-protocol. Compiled only, never run: the hall-cooking agent
test, the trace test, the size assertion in `memory::tests`, a2-worldlab, and every test after the trace
change to `serve_across_table`.
### C8 (implementer): gardening - 2026-10-09

Built on its own branch from 2d376e43, in three commits (9f0281c1, 87421007 and the documentation commit after them).
Decisions C8.1 to C8.3 in section 14. By the owner's instruction mid-phase, verification moved to the integrator:
the tests below are authored and compile; only the eight sim garden tests were run (they passed, at 9f0281c1, before the
floor-plant move), and no batch, health read, determinism run or gate measurement was taken.

**What exists.** `garden "rules"`, four soils, the `garden` verb and the `crop-harvested` / `crop-lost` chronicle kinds
(`content/rules/world/garden.kdl`, sentences in `rules/telling/garden.kdl`); thirteen crops (nine shared in
`content/garden/crops.kdl`, the floor-1 radish, floor-2 leek and rye and floor-3 mint in those floors' `gardens.kdl`), thirteen
seed items (`ItemKind::Seed`) sold by every grocer (a floor's own plant only on that floor and above), seven new produce
ingredients (`from how="garden"`, judged in `docs/ingredient-judgement.tsv`, Comfrey dangerous raw), codex lines and icons
for all twenty; 102 plots (39 dwelling gardens, at least three on every floor, ten dwellings given a garden; 63 allotments,
three for each town with a grocer). Four crops can bring up their wild find's double (Meadow Crocus, Bitter Radish, Hollow
Rye, Dull Mint); the crocus salve and the ergot draught make remedies of two of them. Skill `gardening` (with its nerve
effects), the agent's garden candidates (harvest, tend, sow, offer surplus produce to a cook or mixer here), the free
third slot for someone with a garden, a mixer's valuation of garden produce, the text client's `garden` command, and
`worldlab health` `gardens`.

**Contract changes.** `PROTOCOL_VERSION` 27 to 28 (`Action::Garden { plot, work }`, `GardenWork`, `MakingStatus.plots` with
`PlotStatus`/`CropStatus`; fixture `tests/conformance/garden.json`); `PACK_FORMAT` 54 to 55 (`Content.garden`, `ItemKind::Seed`,
`Origin::Garden`); new IDs `CropId`, `PlotId`, `SoilId` and lock entries `soil`, `crop`, `plot` (`content/ids.lock` regenerated;
the battle and text locks unchanged); `RngTag::Garden = 32` appended; `SkillName::Gardening`, `VerbName::Garden`,
`Resolver::Garden`, `SkillLearningSource::Gardening`; world state `World.garden` (size note in `docs/architecture.md`); the
rule that refuses a recipe naming a known double now applies to food and drink only (C8.2), and a double taken into a
remedy no longer turns the remedy into the double's dish.

**Tests written.** a2-sim `life::garden::tests::` `a_plot_is_sown_tended_and_brought_in_by_its_owner_and_nobody_else`,
`nothing_is_sown_out_of_its_seasons_without_seed_or_rent_elsewhere_or_in_a_garden_not_ones_own`,
`the_day_reads_frost_dryness_neglect_and_the_loss_of_the_plot`,
`a_crop_in_a_garden_its_owner_no_longer_holds_is_lost_and_one_left_at_death_goes_to_the_heir`,
`a_stray_is_pulled_by_whoever_knows_it_and_brought_in_by_whoever_does_not`, `a_knowing_gardener_makes_medicine_of_a_poison_and_never_food`,
`good_ground_care_and_a_gardeners_hand_make_a_better_harvest_and_give_seed_back`, and the failed-harvest scenario
`a_failed_harvest_empties_the_plots_and_leaves_nobody_unfed` (48 people, a fortnight, twice: every crop blighted against none;
no harvest, losses to blight, fed share within 30 per mille). a2-agent `life::garden::tests::` (four: sowing what the season
allows and buying its seed, no allotment for a stranger, ripe before tending, nobody else's crop). a2-cardinal
`life::tests::a_garden_dwelling_has_one_plot_and_a_crop_is_sown_from_its_own_seed_with_a_double_for_its_stray` and
`a_plot_is_a_dwellings_garden_or_a_town_allotment_and_nothing_between`; the shipped-tree test now expects the gardening
skill and 52 floor-one ingredients. a2-protocol `garden_work_and_the_plots_a_person_may_work_roundtrip` and three garden
cases in the action wire test. The judgement test reads `garden/codex.kdl` for reasons.

**For the integrator to run and read.** The crates' tests (a2-content, a2-cardinal, a2-protocol, a2-model, a2-agent, a2-sim,
a2-worldlab); `a2-cardinal codex-gaps content` (0 unsaid at 9f0281c1) and `check-bridge content content` (passed at
9f0281c1); `cargo xtask determinism`. Exit readings from `worldlab health` `gardens` on the three-seed run: `value_milli` (held
gardens sown in the last thirty days; exit: most), `reached` (cooks, brewers, apothecaries all above zero), `crops.lost.blight`
and `crops.blights_survived` (both above zero). The main lever if gardens go unsown is `urgency` in the garden rules (1200,
below most plans' utility, so a person gardens when their plan leaves them free); the main lever if they are sown and lost
is `tend-every` and `neglect`.

**Known risks.** Adventurers with garden homes will lose crops to neglect (by design, but it may dominate the losses);
allotments are sown only by gardeners or those who live in the town; snow, being frost, is not seasonal in the weather
model, so the four tender crops can die of frost in summer; produce offered by exchange needs a cook or mixer standing
by (a cook values any ingredient at the premium, a mixer only what a garden grows); the floor docs (`docs/floors/04`, `06`, `08`, `09`, `10`) do not yet
mention the ten dwellings given a garden.
### C5.1 and C5.2 (implementer): general apprenticeship, adopted by cooking then smithing - 2026-10-09

Built on branch `worktree-agent-ad929f9c37d1f8d2b` (commits 86ad3487 and the C5.2 commit that adds
this entry); design in §14 C5.1.1, C5.1.2, C5.2.1. Mid-lane the owner moved all verification to the
integrator: **no test, batch, health read, determinism run or gate measurement was made by this lane
after that instruction**; the code compiles (`cargo check --profile iteration-test --workspace
--tests`) and the content packs build (`a2-cardinal build content`, `build-telling content`). Before
the instruction one focused run of the sim tests was made: three of the six then written passed, and
the three failures were fixture faults (the tests edited wallets by hand, which breaks money
conservation; and one expected the master's proficiency before their own work raised it); both were
corrected and not rerun.

**What exists.** A standing arrangement over lessons, general by construction. `Proposal::Apprenticeship
{skill, fee, days, at, window}` from the master; the term opens when both meet and the apprentice has
the skill slotted; `World.apprenticeships` holds the open terms. A lesson (an ordinary `lesson-given`,
naming the term) is given when the master finishes work in the term's skill with the apprentice at
hand, once a day, for the term's fee (20 col against a one-off lesson's 60); the apprentice's hands
take a quarter off the master's time. `Act::EndApprenticeship {with}` ends it from either side.
Outcomes: graduated (days out with six lessons, or caught up with the master), left (apprentice ends
it, unslots the skill or dies), released (master ends it, unslots, dies, leaves the floor, has no col
at a day's turn, or the term runs out short). The apprentice keeps skill, recipes and goods; nothing is
owed. Graduates count to the master; three make a `master-of-pupils`. Agents: masters of a listed trade
at proficiency 100 or more offer terms to known lesser practitioners and acquaintances here; the free
and solvent accept and slot the skill in the same turn; apprentices stay by their master in working
hours; an apprentice who cannot pay leaves; a master whose career turned to another trade releases.
Adopted for cooking and smithing (content `apprentice-craft`).

**Contract changes.** `PROTOCOL_VERSION` 28 (new proposal kind, new act, `self.making.apprenticeships`
with `ApprenticeshipStatus`); `PACK_FORMAT` 55 (`MaterialsDef.apprenticeship`, five chronicle kinds,
one verb); `SAVE_FORMAT` 48 (`World.apprenticeships`, `Making.graduates`). New state: 40 B a term,
world-owned; 2 B per person in `Making` padding (`docs/architecture.md`). Chronicle kinds `apprenticed`,
`apprentice-graduated`, `apprentice-left`, `apprentice-released`, `master-of-pupils`, each with a telling
sentence, significance and schema; graduation and the master's name carry the `taught-craft` deed.
Verb `end-apprenticeship` (registry: 81 acts, 102 resolvers). `SkillLearningSource::Apprenticeship`.
No new `RngTag`. Materials rules `apprentice-fee`, `apprentice-days`, `apprentice-max-days`,
`apprentice-labour`, `apprentice-lesson-gain`, `graduation-lessons`, `pupils-for-name`,
`apprentice-craft`; agent scoring `offer_apprenticeship_priority`, `apprentice_work_priority`,
`apprenticeship_value`, `master_proficiency`, `master_lead`. `content/ids.lock` regenerated (chronicle
and verb ids after the new declarations shift; regenerate again at merge). Docs: `protocol.md`,
`content-cardinal.md`, `knowledge-and-social.md` (Lessons and apprenticeships), `agents.md`,
`architecture.md`, `BALANCE-MARKERS.md`.

**Tests written (not run).** a2-sim `life::making::apprenticeship::tests`:
`a_term_opens_once_both_have_met_and_the_apprentice_practises_the_skill`,
`nothing_comes_of_an_offer_to_someone_already_apprenticed`,
`a_lesson_is_given_when_the_master_works_with_the_apprentice_at_hand_and_their_hands_save_time`,
`a_cook_takes_an_apprentice_as_a_smith_does`, `a_smiths_apprentice_has_a_lesson_at_a_tempering`,
`a_lesson_teaches_no_further_than_the_master_knows_and_whoever_catches_up_graduates`,
`a_term_ends_graduated_left_or_released_and_says_which`,
`an_apprentice_who_loses_their_master_is_released_and_keeps_what_they_have` (the §12.2 scenario: death,
departure, insolvency; and an apprentice's death). a2-agent `life::making::apprenticeship::tests`:
`a_master_offers_a_term_to_someone_here_who_could_learn_from_them`,
`a_master_with_an_apprentice_or_an_offer_out_offers_no_other`,
`a_term_is_worth_taking_to_someone_free_to_learn_who_can_pay_for_its_lessons`,
`whoever_takes_a_term_takes_up_its_skill_in_the_same_turn`,
`an_apprentice_stays_by_their_master_through_the_working_day_until_the_lesson`,
`an_apprentice_who_cannot_pay_leaves_and_a_master_turned_to_another_trade_releases`. a2-protocol
`a_master_offers_a_term_and_either_ends_one_in_the_shared_wire_shape` (fixture
`tests/conformance/apprenticeship.json`). Changed: a2-cardinal `floor_pack_roundtrip_and_stable_ids`
counts 102 verbs (a new verb, not a weakened check).

**For the integrator.** Run the tests above, then the crates touched whole (a2-sim memory tests assert
`Making` stays 240 B: `graduates` is meant to fit its padding), `cargo xtask determinism` (causal state
and decisions changed), and one 3-seed 180-day batch against `batches/c1b-final`. Read: the Trades row
"Apprentices in training, graduations and masters with pupils, by craft" at days 7/14/30 (per craft:
terms opened, in training, graduated/left/released, masters with graduates, apprenticed against other
practitioners' median proficiency); for the C5.2 evidence, smithing terms opened in at least two of
three seeds; for the scope rule, the career rows ("Any one career", "Smiths", "Each of the seven
careers", the two gathering-and-making rows, "Living practitioners of each of the eight") and "Rank II
or above in any skill" against `c1b-final`, and against a run with `apprentice-craft "smithing"` removed
by overlay, to separate smithing's effect from cooking's. Pending: "apprentices graduate into cooks and
restaurateurs in most worlds" needs restaurants (C3); the register rows C5.1 and C5.2 have their tests
written and their evidence unmeasured.

**Known risks.** (1) Apprentices wait an hour at a time beside a master in working hours when that
outweighs their intention; poor or hungry apprentices could lose earning time (the larder's scores sit
far above it). (2) Masters offer to acquaintances one at a time until one accepts; refusals pause
re-offers by the ordinary refusal memory. (3) Accepting slots a craft in a free slot, which counts the
person a practitioner and feeds the craft careers' scores: the career-share rows will move. (4) A master
on another floor at a day's turn releases the apprentice, so smiths who follow the front will release
often. (5) A master with no col at a day's turn releases (insolvency), which may end terms of poor cooks.
(6) Lessons happen only when the master works with the apprentice at the same place: if masters rarely
work in town during working hours, few lessons and many "released short of lessons" endings will follow;
the outcome counts will show it. (7) `ids.lock` churn conflicts with other lanes' content changes.

### C3 (implementer): the restaurant, the street stall and the bar - 2026-10-09

**Outcome: implemented, not measured.** The owner moved every test run, batch, gate reading and
determinism check to the integrator during this phase; this lane built the feature, authored its
tests and kept the workspace compiling (`cargo check --profile iteration-test --workspace --tests`).
The eleven resolver lifecycle tests in `life::counter::tests` were run and passed before that
instruction (commit 6c27feaf); every test added after it is authored and unrun. Decisions C3.1 to
C3.4 in section 14. Branch commits: 06d7d678 (design), 6c27feaf (mechanism, protocol, resolver
tests), 9c5e8268 (agents, readers, client), ea789591 (cookshops, `fed-me`, cold start, docs), fa442ba2
(this entry), 21778ec8 and c283af73 (review fixes: pantry room for an order, repricing between pots, no company
leader keeps a counter).

**Built.** One serve-at-a-counter (`order`) for houses, stalls and bars, food and drink, heuristic and
external alike; `open-counter`, `post-menu`, `close-counter` and the `keep-counter` action; counter
quotes in `here.life.counters` and the keeper's `self.counter`; stall caps and pitch; a house in a
home with a kitchen and a shopfront, at the restaurant kitchen cap; closure on travel, death, a lost
home and an unpaid pitch; `harmful-food` replacing the `not-allowed-here` stand-in on every
no-poison refusal (gift, exchange, store, guild store, cooking, eating in company, serving, a menu);
chronicle kinds `counter-opened`, `counter-closed`, `counter-shift`, `counter-meal` with sentences,
weights and schemas; the `fed-me` memory; four cookshops; diners, keepers and bartenders in the
agent; the `served` trace event, the meal reader's counter fields and four economy marker rows; the
text client's counter commands.

**Not built** (C3.2): mixed drinks made to order; cook to order; hires at a counter.

**Contract changes.** `PROTOCOL_VERSION` 28 (acts `open-counter`, `post-menu`, `close-counter`, `order`;
action `keep-counter`; failure `harmful-food`; `here.life.counters`, `self.counter`;
`tests/conformance/counter.json`). `PACK_FORMAT` 55 (`Content.counters`, the `counter` category, five
verbs, four chronicle kinds, the `fed-me` rule and memory, four dwellings; `content/ids.lock`
regenerated). `SAVE_FORMAT` 48 (`Player.counter`, 48 B inline, menu backing at most 48 B; size note in
`docs/architecture.md`). Calibration: `CounterPolicy` (seven override slots, all `None`). No new `RngTag`.
`Stow`, `GroupStow`, `GiveGift`, exchange proposals, `Make` and `Consume` now refuse with `harmful-food`
where they refused with `not-allowed-here` for known harm. Instrumentation reason `harmful-food`
appended. The balance-marker registry has a twenty-ninth gate.

**Tests written.** Run and passing at 6c27feaf: `life::counter::tests::` `a_stall_opens_in_a_town_for_its_pitch_and_serves_a_diner_only_while_it_is_kept`,
`the_last_portion_goes_to_whoever_orders_first_and_the_next_pays_nothing`, `a_shift_serves_only_the_diners_its_hours_buy`,
`a_diner_without_the_price_is_refused_with_nothing_moved_and_can_still_be_fed_across_the_table` (insolvent diner),
`a_keeper_who_cooks_sleeps_or_leaves_serves_nobody_and_what_they_cooked_goes_with_their_sitting` (worker unavailable),
`a_keeper_who_dies_leaves_no_counter_and_no_meal` (business loses its worker), `a_stall_whose_keeper_cannot_pay_the_day_closes_at_midnight`,
`a_house_stands_in_its_keepers_home_cooks_finer_and_closes_when_the_home_is_lost` (closure and eviction),
`a_bar_is_kept_by_a_mixer_and_serves_a_drink_by_the_glass`, `a_keeper_who_knows_a_dish_harms_cannot_post_or_serve_it_whoever_controls_them`,
`many_diners_for_few_servings_are_each_served_once_in_the_order_their_turns_come` (simultaneous demand);
`a2-protocol` all 23 (with `counter_acts_and_quotes_are_kebab_case_on_the_wire` and `the_shared_counter_fixture_roundtrips`);
`life::countryside::chain` all 10. Authored and unrun: `life::counter::tests::a_new_town_with_no_cook_feeds_everyone_with_col_from_its_shops_its_kitchen_and_a_stall`
(cold start, a 12-person world run for a day and a half), `a_fine_dish_served_at_a_counter_is_told_and_the_diner_remembers_who_served_it` and `a_diner_whose_pantry_has_no_place_is_refused_before_anything_moves`;
agent `life::larder::tests::` `a_hungry_person_at_a_counter_being_kept_orders_there_and_eats_it_rather_than_cooking`,
`a_cook_in_a_town_opens_a_stall_with_the_dish_they_can_cook_cheapest_priced_at_its_cost_and_markup`,
`a_keeper_cooks_while_the_stock_is_short_then_keeps_the_counter_and_closes_when_the_craft_has_gone`;
worldlab `meal_share::tests::a_meal_served_at_a_counter_is_another_cooks_and_is_counted_by_its_counter_and_a_drink_poured_apart`.
Changed: `a_controller_that_knows_a_thing_harms_cannot_hand_it_on_by_any_ordinary_act` was wrong: its cooking check
stood in a wood with no kitchen, so the `not-allowed-here` it asserted was the missing station, not the harm; it now
cooks at a free town kitchen and asserts `harmful-food`. The gate count (28 to 29) and the shipped verb count (101 to
106) in two registry tests follow the additions.

**For the integrator to run and read.** Focused: `a2-sim life::counter life::countryside life::sitting life::larder life::home`,
`a2-agent life::larder life::home`, `a2-worldlab meal_share balance_markers marker_economy client`, `a2-cardinal floor_pack_roundtrip`,
`a2-protocol`. Then the three-seed batch (exercise and longevity overlays, floors 3, day cap 180) and `worldlab health --json`:
`meals.ramp` (fresh-meal share 20 / 45 / 65 / 80% at days 7 / 14 / 30 / 60 and after), `meals.ramp[*].other_fed_share` and the new
economy rows (fix their bands from this reading and log them), `meals.counters` and `served_at_counters` (counters exist in most
worlds, by kind), `drinks_over_a_counter`, the poorest-tenth and hunger-adequacy gates, and `cargo xtask determinism` (counters
change causal state and decisions). "No town goes more than a day without a meal obtainable by a person with col" has no
reader of its own yet (the shop-absence row is restated in C4).

**Known risks.** (1) Few counters if few people slot cooking; the first lever is to let a hard-up person whose plan earns
nothing open a stall (as the angler works a line), then `work-urge` against cooks' plans. (2) The keeper's cooked stock is
lost at bed and at midnight, so a keeper who over-cooks wastes; `diners-per-hour` sets the stock target. (3) A keeper's own
hunger eats their stock (natural, but it shrinks what is sold). (4) Merge with C2: `larder.rs` (agent and sim), `sitting.rs`,
the protocol version, `SelfStatus` and `LocalLife` fields, and the instrumentation reason list are the likely conflicts; a
hosted sitting and a counter serving both use the pantry-and-sitting binding. (5) The cold-start test is unrun and asserts that
the one designated cook opens a counter on the first day and that nobody with col goes unfed; its seed or population may need
adjusting. (6) The house counter requires the keeper's home to be at the counter; renting a cookshop is left to the ordinary
home choice, which now counts a shopfront as a cook's station.
### C6.2 and C6.3 (implementer): brewery batches, failure, ageing, vintages and local character - 2026-10-09

**Outcome: delivered, unverified.** Built under the owner's instruction (features first; the
integrator runs every test, batch, gate read and determinism check). The code compiles with tests
(`cargo check --profile iteration-test --tests` for a2-content, a2-cardinal, a2-sim, a2-agent,
a2-model, a2-worldlab); no test written here has been run except an early sim run of the
`life::crafting` filter, whose four first-draft failures (test set-up: a turn taken while the
previous one stood, chronicle kinds the bare fixture lacks) were corrected before the instruction
came and not run again. One 30-day smoke run of seed 1 (200 people, exercise and longevity overlays,
floors 3) on an early build completed without an invariant failure; nothing was read from it.

**What was built** (decisions C6.2.1 and C6.3.1 in section 14): a brewhouse lets a cask for what
stands and a cellar of one's own has one, so brewers lay batches down (none ever did: no brewer held
a cask); a cask gives twelve cups; a batch can be found soured, stuck or in a bad cask, less often
the better the brewer, never for a master; a drink that does not age goes flat when left; an ageing
batch is a named vintage, left by its brewer until age has done all it can, and its cups are followed
to whoever buys or drinks them; a town's cellars give a kind of drink a grade more or less; a dead
brewer's standing batches go to the heir and are told; brewers sell what a cask gave over a shop's
counter; gatherers offer brewers forage finds a standing drink needs; makers buy makings only out of
what is spare beyond their kept bed and board (the money trap). Watch rows "Brewers with a brewery"
and "Vintages laid down that were later sold or came to an heir" in `docs/BALANCE-MARKERS.md` (Trades)
and their reader in `crates/worldlab/src/stage_health.rs`.

**Contract changes.** `PACK_FORMAT` 54 → 55 (new `Content.brewing`, `Content.cellars`); `SAVE_FORMAT`
47 → 48 (`Batch` gains `reach`, `cask`, `vintage`, 16 → 24 B; `Making.brewery`, in padding, `Making`
stays 240 B). New chronicle kinds with sentences, weights and schemas: `brewery-opened`,
`vintage-laid`, `batch-spoiled`, `batch-inherited`; telling words `{vintage}` and `{fault}`. New
calibration controls `sell-drink-priority` and `sell-makings-priority` (agent scoring). No protocol,
verb or `RngTag` change. `content/ids.lock` regenerated (chronicle kinds after `batch-opened` shift).

**For the integrator to run.** Tests: a2-sim `life::crafting` (five new tests and the updated
`a_batch_stands_where_it_was_laid_until_its_maker_takes_it_and_is_better_for_waiting`), a2-sim
`life::lots` and `memory` (the `Batch` size and the unchanged `Making` 240 B assertion), a2-agent
`life::making::brewing_tests` and `craft::tests` (two new), a2-cardinal
`a_towns_cellars_give_its_drinks_a_character_and_brewing_has_one_set_of_rules` and the telling
compile tests, a2-worldlab `balance_markers` and `stage_health`. Gate and exit readings (§12 C6, my
part): on the longevity scenario and the standard runs, `brewery-opened`, `batch-laid`, `vintage-laid`,
`batch-spoiled` and `lot-sold`/`lot-passed` of vintage lots per seed (a brewer with a brewery in most
worlds; a laid vintage later sold); the two Trades watch rows; and the poorest tenth (gate) against
the C1b final read, since makers now keep back their bed and board. `cargo xtask determinism` (causal
state and decisions changed).

**Known risks.** (1) The spare-purse rule applies to every maker's supply run and station hours: it may
slow early practice for poor smiths, tailors and cooks as well as brewers (watch the trade-share and
makers' income rows). (2) Twelve cups to a cask and vendor sales at graded worth make brewing a new
col source; Forest Mead (60 col retail, 15 buyback) and Old Mill Clear (spirit) may pay well — judge
on the money-flow rows. (3) A brewer away from where a batch stands collects it only on return; a
vintage left long holds at its cap, an ale left long goes flat. (4) A pack that lays drinks down in
casks and says no `cask-cups` is refused at load (`validate_runtime`); test fixtures that do so must
set `Content.brewing` (the crafting fixture now does). (5) The
gatherer's offer depends on someone holding forage fruit, honey or herbs beside a known brewer; it
may rarely fire until gardening and hunting add sources.
### C6 taverns lane (implementer): C6.1, C6.4, C6.5, C6.6, C6.7 - 2026-10-09

Built on its own branch under the owner's "features first" rule: nothing was run (no tests, batches,
health reads or determinism); every touched crate compiles with its tests (`cargo check --profile
iteration-test --workspace --tests`), and the world, telling and story packs compile with Cardinal.
The counter, bartender and menu are the C3 lane's and are not built here; items 8 to 10 wait for the
counter. Design notes are rows C6.1, C6.4, C6.5, C6.6 and C6.7 of §14.

| Submilestone | Commit | What exists |
|---|---|---|
| C6.1 Tavern identity | 0781dfda (with C6.4) | `World.taverns` (one per town): keeper (`keep-tavern`, `leave-tavern`, weekly rent, lost when unpaid), regular crowd, standing moved by each session and held as the `tavern-standing` belief; the `tavern` selector walks further for a house believed to stand well; sociable settled people take a keeperless house, keepers leave after short weeks |
| C6.4 Rooms and board | 0781dfda | `TownDef.rooms` (floors 1 to 3); inn beds paid in a town whose tavern has rooms go to its keeper while the keeper is in the town, up to its rooms a night; board waits for the counter |
| C6.5 Tabs and credit | 37f4aaba | `tavern-credit` (the keeper's trusted regulars), `run-tab` (an ordinary `Pay` commitment owed at the house from the next morning for seven days); soft or hard default by the existing deadline rules; keepers drop defaulters; debtors go back only with the col near the last day |
| C6.6 House events | 69404d87 | cards and dice, song, quiz and storytelling nights and the feast-day gathering at the evening session of a kept house, held when the keeper sits in; four new house-event pastimes with ways of life; patrons pay the keeper and have the pastime through `had` |
| C6.7 Guild and neutral taverns | 6e4f91a3 | `tavern-guild`: a loyal keeper's guild owns the house; it turns away members of guilds at feud with it; members of feuding guilds who talk at a house of no guild are recorded (`met-on-neutral-ground`); the `tavern-guild` belief steers feuding members to other houses |
| Markers | fa3c7c5f | five watch rows in a new Taverns section, reader `crates/worldlab/src/marker_tavern.rs` |

**Contract changes.** `PROTOCOL_VERSION` 28, `SAVE_FORMAT` 48, `PACK_FORMAT` 55 (each one bump for the
lane; the integrator reconciles with other lanes). New acts `keep-tavern`, `leave-tavern`,
`tavern-credit`, `run-tab`, `tavern-guild` (verbs in `content/rules/world/verbs-tavern.kdl`); new
observation fields `here.life.tavern` (`TavernHere`, `HouseEventHere`) and `self.keeps` (`KeptTavern`,
`RegularStatus`), both `serde(default)`; `hang-out` refuses a member of a guild at feud with the house.
New world state `World.taverns` (about 96 B inline per town plus at most 96 B of regulars and 16 B of
credit; size note in `docs/architecture.md`). New facts `tavern-standing`, `tavern-guild`. New chronicle
kinds with sentences, weights and schemas: `tavern-kept`, `tavern-given-up`, `tavern-lost`,
`tab-run-up`, `house-event-held`, `tavern-given-to-guild`, `tavern-made-neutral`,
`met-on-neutral-ground`. New tuning event `RoomLet`. New pastimes `singing`, `quiz`, `storytelling`,
`feasting` (`needs "house-event"`), their ways of life and stress causes; `PastimeNeed::HouseEvent`;
`PastimeTasteDef.house_night`/`gathering`; `TownDef.rooms`. Calibration: sixteen tavern fields in
`WorldPhysics`. No new `RngTag`. `uncommitted_col` no longer reserves a `Pay` whose window has not
opened, and a debtor's `Pay` is attended only with the col in hand near its last day (agents never
proposed `Pay` before; guild dues settle at once). The `content/ids.lock` was regenerated; chronicle,
fact and verb IDs after the new files shift.

**Tests written, not run** (the integrator runs them): sim `life::tavern::tests` (twelve: keep and
leave, weekly rent and loss, rooms to the keeper with capacity and absence, evening crowd and standing,
snapshot, credit list rules, a tab paid back as a kept promise, a tab unpaid soft and hard (paired),
house night schedule and feast, night held only with the keeper (paired), guild house turns away feuding
members (paired), neutral-ground meetings, guild ownership lapses with membership); agent
`life::tavern::tests` (eight, five of them paired: standing draws a patron further, a keeper takes a
house, a keeper leaves after losses, credit only for regulars who kept their word, a short traveller
runs a tab in the evening, a debtor goes back to pay only with the col near the deadline, a feuding
member keeps to neutral ground, a loyal keeper gives the house to the guild); agent leisure
`someone_whom_earlier_song_nights_made_a_regular_sits_in_on_the_next_and_a_newcomer_takes_a_bath`
(paired); cardinal refusal cases for house nights; worldlab
`a_tavern_reading_is_unobserved_without_a_denominator_and_a_rate_otherwise`; conformance `turn.json`
gains the new acts.

**For the integrator to run and read.** Focused: `cargo test -p a2-sim life::tavern`, `-p a2-agent
life::tavern life::leisure social`, `-p a2-cardinal life::`, `-p a2-protocol`, `-p a2-worldlab
marker_tavern`. Then a batch (exercise and longevity overlays, floors 3) and `worldlab health`: the
Taverns rows; the register evidence: keepers per world, rooms let to travellers and keepers' takings
(`RoomLet`), tabs run and their outcomes and whether keepers' later credit lists exclude defaulters,
`house-event-held` patrons and the four new ways of life, `met-on-neutral-ground` (feuds are rare: the
C1b reference had three `guild-feud-declared` in three seeds), and whether patrons' tavern choices
follow believed standing; and the existing gates this touches: poorest tenth (tabs may put the poor in
bunks), hunger, leisure share, any one pastime, the money conservation invariant and determinism.

**Known risks.** The test `a_tab_left_unpaid...` assumes the hard break writes a memory tied to the tab
on the keeper's tie; `someone_short_of_a_bed...` assumes the agent fixture's day's board is zero (no
food in the fixture shops). Keepers may be rare (the gate is sociability 650 and a home in the town
with three weeks' rent in hand), which would starve rooms, tabs and nights of evidence; the levers are
the calibration fields. House nights draw people to the evening session, which may move leisure and
gossip markers. Fact, verb and chronicle IDs shift with the new content files.
### C5.7, C5.8, C5.12, C5.13 (implementer): the extensions that need no restaurant - 2026-10-09

**Outcome: implemented; tests written; not accepted (no evidence read).** Midway the owner ordered
features first: no tests, batches, health reads or determinism runs in this lane; the integrator
runs every check. So each submilestone has its mechanism, its tests and its watch reader, and none
has its behavioural evidence (§12.1) yet. Design notes: rows C5.12, C5.13, C5.8 and C5.7 of §14.

| Submilestone | Commit | What exists |
|---|---|---|
| C5.12 comfort meals for nerve | b49b32b1 | `soothes "<mark>" eases=N` on a dish (`Content.soothing`); eaten at a town's table it ends the passing response and its standing effect and eases (`soothed`); a marked person eats and cooks the soothing dish first. Authored on porridge, boiled eggs, sugar toast, mushroom soup, the hunter's stew, the fisherman's chowder, the herder's milk stew and the nettle root broth |
| C5.13 food that remembers | 671641c3 | tag at cooking on the sitting (with-loved, after-boss); at most three remembered meals a person (`Larder.remembered`), told once (`meal-shared`, `victory-meal`); recalled while live (mourning the loved one, in a raid) with `meal-recalled` and, in mourning, the ease of the food of home; agents cook a live remembered dish first; biography lines |
| C5.8 family recipes | 75a35713 | a home recipe passes by an ordinary lesson between spouses or courtship partners to a pupil who need not cook (`Making.handed`, at most eight), who may cook it unslotted; `recipe-handed-down` carries hands and the cause chain; cooks offer family their home recipes, pupils take them, and cook them first when the teacher is at the table |
| C5.7 contests and feasts | 8c7355d4 | feast-day cook-off in every town (`cook-off judged=1080` on all five feasts); `enter-cook-off` puts the entry to the cooking bout; judged by an `EventKind`; the winner is told and remembers the dish (presenting it again is recalled); entrants deal spare servings to the town (`feast-shared`); agents enter what they hold, cooks cook the finest dish (or the one that won) for it |

**Contract changes.** `PACK_FORMAT` 55, `PROTOCOL_VERSION` 28, `SAVE_FORMAT` 48 (one bump each in
this lane). Protocol: `LarderStatus.remembered`, `RememberedMeal`, `MealMemory` (`with-loved`,
`after-boss`, `cook-off-won`), `MakingStatus.handed_down`, `HandedDown`, `Act::EnterCookOff`,
`LocalLeisure.cook_off` (`CookOffStatus`); fixture `tests/conformance/larder-status.json`. Content:
the dish `soothes` field, the feast-day `cook-off` field, the verb `enter-cook-off`, seven chronicle
kinds (`soothed`, `meal-shared`, `victory-meal`, `recipe-handed-down`, `cook-off-won`,
`feast-shared`, `meal-recalled`), each with a sentence, weight and schema; `content/ids.lock`
regenerated (no battle or text lock change). Rules: a lesson of a home recipe between family no
longer needs the craft; `plan_make` and the model's `can_follow` accept a handed-down recipe
unslotted; a cook may teach family the trade of a craft they have slotted. State: `Larder` 272 B
(sitting 16 B with its memory, three remembered meals 48 B, a pending boss 4 B), `Making` 264 B (a
handed-down handle, 12 B an entry), `Player` 3,888 B, `World.cook_offs` transient; notes in
`docs/architecture.md`. No new `RngTag` (the cook-off bout reuses the work-bout seed). Calibration:
`agent_scoring.enter_cook_off_priority` 400.

**Tests written** (the three sim comfort tests and the agent comfort test ran green before the owner's
order; the rest have only been compiled): sim `life::larder::comfort::*` (3),
`life::larder::remember::tests::*` (4), `life::making::family::tests::*` (3),
`life::larder::feast::tests::*` (4); agent `life::larder::tests::two_alike_but_for_a_passing_mark_*`,
`two_mourners_alike_but_for_a_meal_once_cooked_with_the_dead_*`,
`two_alike_but_for_a_dish_family_handed_down_*`, `a_cook_offers_family_standing_with_them_*`,
`at_an_open_cook_off_a_serving_held_is_entered_*`; cardinal
`life::tests::a_dish_soothes_passing_responses_*`; protocol `remembered_meals_roundtrip_*`,
`handed_down_recipes_are_bare_ids_*`. Changed: the memory-size assertion and two sitting literals.
The workspace compiles with `--tests`; the world, telling and story packs build.

**Watch rows added** (proposed bands, `docs/BALANCE-MARKERS.md`, `marker_life.rs`): Nerve "Passing
responses a comfort meal soothes, soothed by one"; Body "Mourners who remember a meal cooked with
the one they mourn, who have eaten it again" and "Recipes family handed down that their pupils have
since cooked"; Home "Feast-day cook-offs held, of those a town could have held" and "Cook-off
winners who presented their winning dish again".

**Not done or not verified.** No batch, no evidence for any of the four register rows, no
determinism run. No story pattern: STORY.md writes patterns only after their shape is seen in saved
runs; "the dish of the dead" (meal-shared, death, meal-recalled) is ready to be written once one
is. Risks for the integrator: the family sim tests need a shipped home recipe of the cook's trade
with named ingredients (`expect`s one); the agent tests compare whole candidate lists and a cup or
evening candidate in the fixture would break the equality; merges with C2 (the agent's
`cook_a_meal` and `meal` ranking) and the apprenticeship lane (`lesson_possible`,
`lesson_proposal`, `settle_lesson`, and `lesson_value`, which gained a `from` argument) will
conflict.

### X4 (implementer): the C4 remainder that is not a measurement - 2026-10-09

**Outcome: delivered, unverified.** Built under the owner's instruction (features first; the
integrator runs every test, batch, gate read and determinism check). The workspace compiles with its
tests (`cargo check --profile iteration-test --workspace --tests`); the world and story packs build
(`a2-cardinal build content`, `build-story`), which runs every story fixture, the new ones included.
No test written here has been run. Branch commits: bdfe2207 (story patterns), 40d5aa42 (restated
markers), 69685503 (money flow), eff38af4 (stalls for one's keep) and the commit that adds this entry.
Decisions X4.1 to X4.5 in section 14.

**Built.** (1) Eight observe storylets in `content/rules/story/trades.kdl`, each with a fixture: the
cook everyone waits for (five diners at one counter for a fine dish), a regular at a counter, from a
stall to a house, an apprentice cook who opened a counter, a pupil who took pupils, the last meal at
a host's table, a crop lost to blight and grown again, a brewer's casks carried on by the heir
(X4.2). (2) The restated markers (X4.1, X4.3): the trade ceiling and the all-trades row count
stalking and gardening and count cooking only as far as it was for others (the cook's share of their
servings others ate, and counter hours); "Meals eaten that a player cooked" is replaced by the gate
"Fresh-meal share" at 20 / 45 / 65%; "a plain meal on the shelves" is restated as "a meal to be had
from any source" with its reader (shelf makings of plain fare with a public fire and a table, a dish
on a shelf, or a counter that served one that day); the fish row keeps its bands. (3) Money flow
(X4.5): a passive `FoodFee` trace event (a food recipe's station hours, a stall's pitch); the gate row
"Col food takes out of the world (shop makings, cooking fees, stall pitches), of all col taken out"
(at least 3%), with the col passed between people at counters and by exchange and the col in the
world beside it; `meals.money.food` over the run. (4) A street stall for one's keep (X4.4): someone
without cooking slotted who is hard up and whose plan earns nothing pitches a stall with its first pot
of plain fare, behind a line or a stalk for their keep, and closes it once their purse covers their
keep; with C3's counters this closes the "cook to sell" gap C2 left.

**Contract changes.** No protocol, pack, save, state, `RngTag`, verb or chronicle-kind change. A new
passive `TuningEvent::FoodFee` and `FoodFee` enum (appended; older `tuning.bin` files still read). The
balance-marker registry: three rows renamed (the trade ceiling, the fresh-meal share, the meal from
any source), the fresh-meal share and the money row are gates (thirty-one in all); the registry test's
implemented-gate count was wrong after C3 (28 against 29 gates, in a test that gives every gate
readings) and both counts now read 31. `meals.money` gains `food`. The story pack gains eight patterns
in a file that sorts last (no earlier pattern index moves). An agent rule changed: a stall's keeper
without cooking slotted closes it only once they are no longer hard up (houses and bars unchanged).

**Tests written (not run).** a2-worldlab `stage_health::tests::cooking_is_a_trade_only_for_what_others_ate_and_a_counters_hours_are_its_keepers_craft`,
`marker_economy::tests::a_town_has_a_meal_every_day_its_shelves_hold_the_makings_and_otherwise_only_on_days_a_counter_there_served_one`,
`marker_economy::tests::food_takes_col_out_of_the_world_in_fees_and_passes_it_between_people_at_counters_and_by_exchange`,
and `balance_markers::tests::all_gate_bands_have_a_review_and_all_gate_readers_complete_coverage` (31);
a2-sim `life::counter::tests::a_cooks_kitchen_hours_and_a_stalls_pitch_are_traced_as_col_food_takes_out_of_the_world`;
a2-agent `life::larder::tests::someone_hard_up_whose_plan_earns_nothing_pitches_a_stall_for_their_keep_cook_or_not_and_closes_it_once_kept`
(and the C3 keeper and stall tests it must leave passing). The story fixtures pass at build.

**For the integrator.** Run: a2-worldlab `stage_health marker_economy balance_markers meal_share`,
a2-sim `life::counter`, a2-agent `life::larder` (all of it: the counter tests live there), and
`cargo xtask determinism` (an agent decision changed). On the three-seed batch read: the trade rows
(`main_work_details.cooking`: minutes cooked against minutes counted for others; restate the bands
from the measured uptake by a recorded decision); the fresh-meal gate rows and `meals.ramp` for day
60 and after; "a meal to be had from any source" (at most 1 day in any town is the C3 exit's "no town
goes more than a day without a meal obtainable by a person with col"); the fish row (met or beaten:
25 / 40 / 50%); the money gate (at least 3%) and its transfers, and `ledger.col.held` at day 180
against `batches/c0-200` with `worldlab compare` (within ±20%); `meals.counters.by_kind` for stalls
kept by non-cooks; the poorest tenth (a stall that sells nothing costs the poor its pitch). Then run
`worldlab stories <RUN> --story content` over a full-length run and keep, rewrite or drop each
`trades.kdl` storylet by STORY.md rule 1 (matches in some world, in at most a tenth of lives).

**Known risks.** (1) The story patterns were written before any saved run with counters was read;
their thresholds are judgement. (2) Hosting is frequent, so household cooks may count as cooking for
others often enough to push the single-trade ceiling; that would be a finding, and the bands are to be
restated from the measurement. (3) A stall for one's keep that sells nothing drains its keeper's pitch
and makings while they stay hard up. (4) Concurrent lanes adding `TuningEvent` variants will conflict
in the exhaustive matches (`tuning_trace::time`, `worldlab::anomalies`); each is a one-line append.

### X3 (implementer): mixed drinks to order, the rumour market, songs, bartenders who hear things - 2026-10-09

**Outcome: delivered, unverified.** Built under the owner's rule (features first; the integrator runs every
test, batch, gate read and determinism check). Nothing written here was run: the workspace compiles with its
tests (`cargo check --profile iteration-test --workspace --tests`), `cargo xtask lint-floats` and `lint-banned`
pass, and `a2-cardinal build content` compiles the world pack (`content/ids.lock` regenerated at each step).
Base: main at ffb6fa0a (C1-C3, C5.1/C5.2, C6.2/C6.3, C7, C8). Decisions X3.1 to X3.4 in section 14. Commits:
09c13253 (design notes), d8026bc1 (X3.1), b801e9f5 (X3.2), 01bfdb8e (X3.3), 2ab4b7cc (X3.4) and this entry.

**Built.** (X3.1, the C3 leftover) A bar mixes to order a drink it does not stock: an `order` for a drink of the
mixing craft made at once at a kitchen without a cask that the keeper holds none of at that grade has the keeper
mix it there from their makings (the counter is the station: no fee, no bout), in the places of the shift its
minutes take; the keeper practises and an apprentice at hand has their lesson. Quotes mark it `mixed`. Four mixed
drinks made of a drink and shop makings (mulled wine, cider punch, ale flip, shandy) with codex lines and icons;
cardinal admits a drink as an ingredient only of a drink mixed at once. Bartenders list what their makings make
and lay in an hour's rounds when they have nothing to pour. (X3.2, C6.8) The rumour market: a bar's keeper posts
rumours (`post-rumours`: facts held surely, of a kind with a price, named but not told) and anyone at the bar while
it is kept buys one (`buy-rumour`), paid on the spot, told as any telling, a place of the shift, a sale of
knowledge, chronicled `rumour-sold`. News comes in by the ordinary paid exchange: `fact-buyers` asks a bartender
serving here first, and a bartender weighs news they lack at `rumour-resale`. The keeper posts the dearest of what
they hold; a patron buys what bears on them (a warning about something in their pantry, a belief their plan rests
on, where their next tempering's material is found). (X3.3, C6.9) Songs: `make-song` makes a song of another's
deed the maker holds surely and that weighs at least `song-weight`, in a town whose tavern holds sessions; each
session sings every song of the town to everyone but its subject, before the talk, at `song-confidence`, as the
maker's account one hop on (hearing it again adds nothing); bartenders make songs of the loudest admired deeds they
hold. (X3.4, C6.10) Bartenders hear things: a drink at a bar is a word with the bartender (the conversation rule
and news of people, once a day for a pair); a regular may let a kept belief slip to them (`confide-drunk`,
`confide-sober`; `heard-at-the-bar`); the bartender tells each drinker `bar-talk` of what they hold that their own
share policy allows, not heard from that drinker and not sold over the counter. The text client has the bar's acts.

**Contract changes.** `PROTOCOL_VERSION` 32 -> 33: acts `post-rumours`, `buy-rumour`, `make-song`;
`CounterServing.mixed`, `CounterQuote.rumours`, `CounterStatus.rumours` and `LocalLife.songs` (`SongHere`), all
`serde(default)`; `tests/conformance/bar.json`; docs/protocol.md. The existing protocol test of a counter quote's
wire form was changed to the new fields (the wire did change). `PACK_FORMAT` 59 -> 60: `Content.bar` (`BarDef`:
rumour lines and resale, songs per town, song weight, confidence and days, regular familiarity, confide chances,
bar talk; `content/rules/world/bar.kdl`), three verbs, four chronicle kinds, four drinks. `SAVE_FORMAT` 53 -> 54:
`Counter.rumours` (Counter 48 -> 72 B inline, at most 64 B backing), `World.songs` (28 B a song, at most four a
town); size notes in docs/architecture.md. Chronicle kinds with sentence, weight and schema: `rumour-sold` 150,
`song-made` 500, `song-sung` 0, `heard-at-the-bar` 350. Tuning trace: `Served.mixed`. No new `RngTag` (the bar's
slip draws on the `fare` stream with the existing `secret-slip` and `slipped-secret` draw kinds, keyed apart from
a session's). The shipped verb count in `floor_pack_roundtrip_and_stable_ids` follows the additions (107 -> 110), and
the cardinal refusal message for a recipe's ingredient changed with the new rule (its table test follows). Shared
code touched: `plan_make` became `plan_work` with an `at_counter` flag and its grade rule moved to `work_grade`
(crafting.rs); the gossip session's topic context moved to `TopicContext::of_player` (social.rs, topics.rs);
`gossip_knowledge` became `pub(crate)`; `fact-buyers` (methods.rs); the incoming fact's worth (social.rs).

**Tests written (none run).** sim `life::counter::tests::` `a_bar_mixes_to_order_a_drink_it_does_not_stock_from_its_keepers_makings`,
`a_mix_the_keeper_cannot_make_is_refused_with_nothing_moved`, `a_mix_spends_the_shift_by_its_minutes`,
`a_bar_sells_the_rumours_its_keeper_posts_and_the_buyer_learns_what_they_say_only_once_paid`,
`a_rumour_is_refused_whole_when_it_cannot_be_sold`, `a_warning_bought_at_the_bar_changes_what_a_hungry_person_eats`
(paired, C6.8 evidence), `a_regular_lets_a_secret_slip_to_the_bartender_and_the_bartender_passes_on_what_they_hear`,
`a_secret_heard_at_the_bar_is_sold_on_and_changes_what_its_buyer_does` (paired, C6.10 evidence); sim
`life::songs::tests::` `a_song_is_made_only_of_a_deed_held_and_loud_enough_and_gives_way_to_newer_ones`,
`a_song_reaches_the_whole_room_and_its_hero_is_welcomed_by_those_who_heard_it` (paired, C6.9 evidence); agent
`life::counter::tests::a_bartender_offers_what_they_can_mix_and_lays_in_the_makings_for_an_hours_rounds`,
`life::bar::tests::` `a_keeper_posts_the_dearest_news_they_hold_and_a_patron_buys_what_bears_on_them`,
`a_bartender_weighs_news_they_lack_at_what_it_will_fetch`, `a_bartender_makes_a_song_of_the_loudest_admired_deed_they_hold_not_sung_here`;
cardinal `life::tests::a_drink_is_an_ingredient_only_of_a_drink_mixed_at_once`; protocol
`counter::tests::rumour_acts_are_kebab_case_on_the_wire`, `the_shared_bar_fixture_roundtrips`; worldlab
`bar_markers::tests::` (four readers).

**Watch rows added** (docs/BALANCE-MARKERS.md, readers in `crates/worldlab/src/bar_markers.rs`, bands proposed
before any measurement): Drinks mixed to order, of drinks poured over a counter (The economy); Rumours sold over a
bar's counter in the week, per 100 living, and Secrets let slip to a bartender in the week, per 100 living, with how
many were later sold on (Knowledge); Deeds first heard in a tavern song in the week, per 100 living (Renown).

**For the integrator to run and read.** Focused: a2-sim `life::counter`, `life::songs`, `social`, `life::crafting`
(the `plan_work` refactor), `memory`; a2-agent `life::counter`, `life::bar`, `life::larder`, `social`, `methods`;
a2-cardinal `life::tests`, `floor_pack_roundtrip_and_stable_ids`, the telling compile; a2-protocol; a2-worldlab
`bar_markers`, `balance_markers`, `meal_share`. Then the three-seed batch and `worldlab health --json`: the four new
watch rows; `drinks_mixed_to_order` in the meal readings; the chronicle counts of `rumour-sold`, `song-made`,
`song-sung`, `heard-at-the-bar`; the existing knowledge rows (paid sales of knowledge, tellings) and renown rows
(fame, deeds known), which the songs and the bar's talk move; and `cargo xtask determinism` (new causal state and
decisions). Register rows C6.8, C6.9 and C6.10: the paired scenarios above are their evidence.

**Known risks and open points.** (1) `a2-cardinal build-telling content` stops on a gap that predates this lane
(`reason-stalking-experience`, a consideration of the hunting work with no telling template), so the new sentences
were checked only by the token rule they follow. (2) A drink at a bar now applies the conversation rule once a day
for a pair and passes a fact each drink: familiarity, gossip volume and the "tellings" rows may move. (3) The
bartender's talk tells the first fact in topic order, so every drinker of an evening may hear the same one; a
bartender who posts rumours keeps those out of the talk. (4) Rumour buying is narrow by design (a warning about
something held, a plan's assumption, a missing material's source), so the rumour row may read low; widening it is
agent work. (5) Songs are made only by bartenders and only in towns with a bar being kept; few bars means few songs.
(6) `fact-buyers` now prefers a bartender serving where a seller stands, which changes which proposals brokers send.
(7) Merge: the tavern lane edits `social.rs` gossip, `life/tavern.rs`, `chronicle-tavern.kdl`, protocol `turn.rs`
and `observation.rs`, `native_chronicles.rs`, `runtime.rs` names; every edit here to shared registries is an append
(verb, resolver and chronicle lists, `KEYED`, `LocalLife`, the `Act` enum), and the version numbers above are by one
from this tree. No calibration override slots were added for the bar's rules (they are content, as brewing's are).

### X1 (implementer): signature dishes, regulars, hosting's social effects, rival houses and bad meals (C5.3, C5.4, C5.5, C5.14) - 2026-10-09

**Outcome: implemented, not measured.** By the owner's rule this lane ran nothing but the compiler
(`cargo check --profile iteration-test --workspace --tests`, clean) and the content compilers (`a2-cardinal
build content`, which regenerated `content/ids.lock`, and `build-story`, whose fixtures run at build and pass). No
test, batch, health read, determinism run or gate measurement was taken. Branch `worktree-agent-ad76b8e2c9255787e`,
based on main at ffb6fa0a (fast-forwarded to take the brewery merge the brief names); commits d2b8e4c1 (design
notes X1.0 to X1.4), 49ad3ab1 (X1.1), 4bba352d (X1.2), 6d08eca6 (X1.3), c9995436 and 71426922 (X1.4), 89aebbdb (the
X1.1 scenario) and the commit adding this entry. Decisions X1.0 to X1.5 in section 14.

**Built.** One hook after a served meal is eaten (`served_meal_eaten`, from `order`, `settle_meal` and the hall pot).
*Signature dishes:* praise of a cook's dish served to others at `signature-grade` (3) or better without harm; the dish
praised `signature-praise` (6) times and more than any other is the cook's (`self.larder.signature`, `signature-dish`
told); served by the cook it records `signature-meal` with the deed `named-dish`, and the diner learns
`signature-dish(cook)`, which travels in talk; diners rank a known named dish first among counters, keepers cook their
named dish; story pattern `the-cook-everyone-waits-for` (`rules/story/cooks.kdl`, fixture). *Regulars:* every order is a
visit (`self.larder.houses`, four counters); the `regular-visits` (3) visit records `became-regular`, warms both
(`regular`, remembered) and teaches the keeper `home-dish(diner)`; serving it to the regular records `usual-served`;
diners go back to the counter they know; keepers cook a present regular's home dish. *Hosting:* the guest's side of a
meal is the new `hosted-me` (warmer, respect), the host's `hosted-meal` (familiarity 50); a meal the host owed is
`meal-returned`; whoever is owed a meal is asked first; a hungry person who owes someone at the table cooks for it rather
than buy; three remembered meals and enough familiarity bring a friendship proposal; a keeper no longer gives their
counter's stock away as hosted meals. *Bad meals and rivals:* the per-serving mark (`Larder.bad`): a fresh pot whose step
of preparation fails is made, looks sound and every serving sickens its eater; the mark passes with the serving (order,
table, hall pot, gift, exchange) and dies with the sitting; a served meal that harms (a bad serving or a look-alike's
dish) records `bad-meal` with the deed `served-bad-meal`, sours the tie (`bad-meal`), marks the house left and earns no
praise; diners shun a house they left or a keeper of ill name and refuse a meal at that table; a keeper matches a
cheaper rival's price while it covers their cost, else turns to a dish no rival undersells. Watch rows (section "Houses
and tables", `marker_tables.rs`): cooks known by a named dish; diners who are a house's regular; pairs who shared meals
and became friends; diners who left a house after a bad meal, with rival houses. `meals.tables.meals_returned`.

**Contract changes.** `PROTOCOL_VERSION` 32 → 33 (`self.larder.signature`, `self.larder.houses` with `HouseVisits
{keeper, visits, last_day, left}`, serde default; fixture `tests/conformance/larder.json`; `docs/protocol.md`).
`PACK_FORMAT` 59 → 60 (`counter "rules"`: `signature-grade`, `signature-praise`, `regular-visits`, with `CounterPolicy`
slots; facts `signature-dish`, `home-dish`; deeds `named-dish`, `served-bad-meal`; rel-rules and memories `regular`,
`hosted-me`, `bad-meal`; `hosted-meal` familiarity 50; chronicle kinds `signature-dish` 500, `signature-meal` 100,
`became-regular` 250, `usual-served` 300, `meal-returned` 200, `bad-meal` 400 (stakes 200), each with sentence and
schema; `content/ids.lock` regenerated: merge with other lanes' content needs it regenerated again; `validate_runtime`
refuses a pack with counters that lacks these facts, rules and kinds). `SAVE_FORMAT` 53 →
54 (`Larder` 248 → 320 B: `signature` in padding, `praise`, `houses`, `bad` handles, `Tally.sickened` in padding;
`Player` 3,896 → 3,968 B; backing at most 16 B praise, 48 B houses, bad servings only within a sitting; size notes in
`docs/architecture.md`). Calibration: `AgentScoring.table_friend_meals` (3). No new verb, act, proposal or `RngTag`.
Behaviour changed for an existing rule: a fresh dish whose step of preparation fails is no longer spoiled at the making
with its cook sickened (food that keeps and drink still are).

**Tests written (not run).** a2-sim `life::served::tests::` `a_cooks_best_dish_takes_their_name_once_enough_diners_praise_it`,
`a_dish_praised_more_than_the_named_one_takes_the_name_and_a_little_praised_one_is_forgotten`,
`a_named_dish_served_is_remembered_by_the_diner_and_spoken_of`, `a_diner_who_heard_of_a_cooks_named_dish_seeks_it_out_over_a_like_counter`
(paired), `a_meal_at_someones_table_warms_the_guest_more_than_the_host_and_a_meal_owed_is_told_returned`,
`a_guest_who_was_hosted_offers_their_host_the_first_meal_at_their_own_table` (paired); `life::houses::tests::`
`a_diner_who_keeps_coming_back_becomes_a_regular_and_the_keeper_learns_their_home_dish`, `a_diner_counts_four_houses_and_forgets_the_least_visited`,
`a_keeper_who_serves_a_regular_their_home_dish_has_served_the_usual`, `of_two_like_counters_a_diner_goes_back_to_the_one_they_know`
(paired); `life::bad_servings::tests::` `a_bad_servings_mark_goes_with_it_across_a_table_and_as_a_gift_and_is_lost_with_the_sitting`,
`a_bad_meal_at_a_counter_costs_its_keeper_the_diner_and_their_name`, `a_diner_made_ill_at_one_house_goes_to_its_rival` (paired).
a2-agent `life::larder::tests::` `a_diner_who_knows_a_named_dish_orders_it_over_an_unknown_counters`,
`a_keeper_known_for_a_dish_cooks_it_rather_than_the_cheapest`, `a_keeper_cooks_the_home_dish_of_a_regular_who_is_here`,
`a_diner_goes_back_to_the_counter_they_know_and_a_regular_takes_their_usual`, `whoever_was_hosted_offers_their_host_a_meal_first`,
`someone_who_owes_a_meal_cooks_for_the_table_rather_than_buy_one`, `people_who_have_shared_meals_offer_each_other_friendship`,
`a_diner_does_not_order_from_a_keeper_of_ill_name_nor_sit_down_where_they_were_made_ill`,
`a_keeper_matches_a_rival_who_sells_their_dish_for_less_or_changes_dish`, `a_keeper_offers_none_of_the_counters_stock_at_the_table`.
a2-protocol `counter::tests::the_houses_a_person_eats_at_and_the_dish_they_are_known_by_are_in_their_larder`. a2-worldlab
`marker_tables::tests::every_table_row_is_a_registered_watch_row_read_at_each_checkpoint_day`. Story fixture
`the-cook-everyone-waits-for` (passes at build). Changed: `life::larder::hazards::a_step_of_preparation_that_goes_wrong_leaves_a_pot_that_looks_sound_and_sickens_whoever_eats_it`
(it asserted the old rule for a fresh dish, which X1.4 replaces); `memory::tests` size literal now 3,968 / 248 / 320 (it
read 3,840 / 240 / 248, already stale before this lane: the tree measured 3,896 / 248 / 248); two worldlab report tests
gain `sickened: 0` in their `Tally` literals.

**For the integrator.** Run a2-sim `life::served life::houses life::bad_servings life::larder life::counter life::sitting
life::countryside guild_works memory`, a2-agent `life::larder life::home`, a2-protocol, a2-worldlab `marker_tables
meal_share balance_markers`, `a2-cardinal build-story`, and `cargo xtask determinism` (causal state and decisions
change). In a three-seed batch read the "Houses and tables" rows at days 7 / 14 / 30 with their details,
`meals.tables.meals_returned`, the chronicle counts of `signature-dish`, `signature-meal`, `became-regular`,
`usual-served`, `meal-returned`, `bad-meal` and of `friend-added` between pairs who shared meals, and
`the-cook-everyone-waits-for` matches (`worldlab stories RUN`); recheck the C2/C3 rows (hosted meals, other-fed share,
served at counters, food time) since keepers no longer host their stock and owing diners cook. Register rows C5.3, C5.4,
C5.5 and C5.14: each has its test and its paired scenario written; the evidence from a batch is unread.

**Known risks.** (1) Named dishes need servings of grade 3 or better to others; if cooks rarely reach it, no names (levers
`signature-grade`, `signature-praise`). (2) Bad meals at counters need a keeper to cook a dish with a step of preparation
or a look-alike; the cheapest-dish rule seldom picks those, so the bad-meal row may read near zero. (3) Diners now shun any
keeper whose name they hold below nought, whatever the deed (a broken word too): counter custom may fall. (4) Owing
diners cooking for the table and friendship proposals add cooking time, commitments and messages (C2 already found hosting
slow). (5) Keepers no longer host from their stock, so hosted meals may fall and counter sales rise. (6) A cook ill of
their own bad pot goes on serving it. (7) Rivals only match, never undercut, so prices settle at the cheaper keeper's.
(8) Merge: `life/larder.rs` (agent and sim), `life/counter.rs`, `life/sitting.rs`, `calibration.rs`, `runtime.rs` names,
`native_chronicles.rs`, `marker_catalogue.rs`, `BALANCE-MARKERS.md`, `LarderStatus`, the three version numbers and
`ids.lock`.

**Found, not this lane's.** The telling pack does not build on this tree: five stalking considerations have no reason
templates (`reason-stalking-experience`, `-slot-cost`, `-ground-known`, `can-stalk-somewhere`, `keeps-to-themselves`, both
ways); with them stubbed in a scratch copy, this lane's sentences compile. `instrumentation` asserts `SAVE_FORMAT` 48 (stale
before this lane). Changed with this lane's content: the cardinal shipped-pack test's world fact count, 35 → 37 (the two
new facts; not a weakened check).

### X2 (implementer): ingredient quests, seasonal menus, leftovers and charity, critics - 2026-10-09

**Outcome: delivered, unverified.** Built under the owner's instruction (features first; the
integrator runs every test, batch, gate read and determinism check). Every touched crate compiles
with its tests (`cargo check --profile iteration-test --tests` for a2-content, a2-cardinal,
a2-protocol, a2-model, a2-sim, a2-agent, a2-worldlab, a2-analysis); no test written here has been
run. The world pack compiles (`a2-cardinal build content`); the telling pack compiles with these
sentences only once the pre-existing missing reason templates are supplied (risk 1). Commits:
`8f1dff5a` (C5.6), `5bd71c5c` (C5.10), `3c16b0f6` (C5.9), `fd4823b5` (C5.11). C5.10 was built
before C5.9 because the cold snap fills the soup kitchens C5.10 builds.

**What was built** (decisions X2.1 to X2.4 in section 14). *Ingredient quests:* an order (an
exchange agreed before its window opens) may await a gathered ingredient the giver does not yet
hold and is met by the grade asked or better; a keeper asks the most trusted gatherer here for the
one ingredient a finer dish lacks that no shop sells; gatherers take an order only knowing where it
is had, go after it, keep it out of their sales and give it back in time when they cannot; told
`ingredient-brought`. *Leftovers and charity:* a keeper who is not grasping posts the evening's
unsold dishes at no price and keeps the counter an hour more (given or lost, never carried); the
guild work `soup-kitchen` lays places at the guild meal for outsiders in want, poorest first, from a
member's pot and then the store; the hard up wait for it; told `meal-given`, the giver's new
`fed-the-hungry` deed, shared by the guild. *Seasons:* ingredients carry `season` lines on the
garden calendar; out of season a shop asks `out-of-season` per mille and the countryside does not
yield it, so the cheapest dish, the menu and its price follow the year; each menu posted is told
`menu-posted`; on a cold day (frost weather) a soup kitchen feeds anyone. *Critics:* the world
keeps each person's last counter meal for `review-days`; the curious post `review {keeper}` on the
town's notice board (stars = the meal's grade, one review a house a board, `review-stands` days),
told `counter-reviewed`; a praise or a pan is the keeper's new `well-reviewed`/`ill-reviewed` deed,
taught to those present and to board readers; diners weigh a praised house a grade better and a
panned one a grade worse.

**Contract changes.** `PROTOCOL_VERSION` 32 → 33: act `review {keeper}`; `GuildWork::SoupKitchen`;
`here.life.soup_kitchens`, `self.registry.reviews` (`ReviewPosting`), `self.larder.last_counter`
(`CounterVisit`), each serde default; `tests/conformance/patronage.json`. `PACK_FORMAT` 59 → 60
(`Content.patronage`, `Content.in_season`). `SAVE_FORMAT` 53 → 54 (`World.patronage`: visits 16 B,
at most one a person; reviews 20 B, one per keeper per town board; no `Player` change; size note in
`docs/architecture.md`). Settlement contract: an order may await a graded gathered ingredient and
is met at the grade asked or better (only orders, only with `want-days` set). New chronicle kinds
with sentences, weights and schemas: `ingredient-brought` (150), `meal-given` (60), `menu-posted`
(0), `counter-reviewed` (200). New deeds `fed-the-hungry`, `well-reviewed`, `ill-reviewed`; new verb
`review` (108 verbs; `review` sits in the sorted resolver registry, which is binary-searched). New
`patronage` calibration category and agent scoring `place-ingredient-order-priority`,
`fill-ingredient-order-priority`, `critic-review-priority`. No `RngTag`. `content/ids.lock`
regenerated.

**Tests (written, not run).** a2-sim `life::patronage::tests` (11: orders met by a better catch and
told, shop goods never awaited, leftovers eaten free, soup kitchen poorest first / places / no
server / cold day, out-of-season price at quote and counter, countryside out of season, menu told
on change, review once and learned by present and readers, review only in a town and lapsing).
a2-agent `life::wants::tests` (4) and `life::patronage_tests` (7), `guild_works` (1). Paired
scenarios: C5.6 `an_angler_who_took_an_order_goes_where_its_fish_bites_and_one_who_did_not_does_not`;
C5.9 `the_same_keeper_at_the_same_shelves_posts_another_menu_as_the_seasons_turn` and
`on_a_cold_day_anyone_waits_for_the_soup_kitchen_and_on_a_mild_one_only_the_hard_up`; C5.10
`an_open_handed_keeper_gives_the_evenings_leftovers_and_a_grasping_one_lets_them_go`; C5.11
`a_diner_who_has_read_a_house_praised_eats_there_and_one_who_has_not_eats_at_the_cheaper`.
a2-protocol (2, with the conformance fixture), a2-content (1); a2-cardinal verb count now 108.

**For the integrator to run.** The tests above; a2-sim `memory` and the updated vendor haggle test;
a2-content `registry` (sorted); a2-cardinal `floor_pack_roundtrip_and_stable_ids` and the telling
compile tests; a2-worldlab marker catalogue and `stage_health`; `cargo xtask determinism`. Batch
reads: the four new watch rows (Trades "Ingredients houses asked gatherers for that were brought";
The economy "Meals given for nothing...", with `cold_snaps`, "Houses whose menu changed with the
season", "Reviews of counters posted..."), the poorest-tenth gauge and the meal rows against the
last read; seasonal menus need the longevity scenario (spring begins on day 104).

**Known risks.** (1) The telling pack does not compile on this base: `reason-stalking-experience`,
`-stalking-slot-cost`, `-stalking-ground-known`, `-can-stalk-somewhere`, `-keeps-to-themselves`
templates are missing (not this lane's); verified with temporary templates, then restored. (2) Named
fish fetch about 2,400 col at a vendor, so a house rarely affords to order one: "named fish find a
market" may stay unmet. (3) A cold day is frost weather (snow), drawn without regard to season
(about 2% of floor 1's days): cold snaps are rare and not wintry. (4) A run starts in winter: dairy
and eggs cost half again for the first 104 days and winter forage thins, which may lower early meal
gauges; tune `out-of-season` or the season lines. (5) Critics are the curious at 800 or more; how
many there are is the temperament spread's. (6) Season lines in hand-maintained larder files were
not run through `a2-cards check-cards`.

### Final report (integrator) — 2026-10-09

**Outcome (§0.6): Implemented, not accepted.** Every phase C0 to C8 and every extension in the
acceptance register is built, merged and covered by authored tests (several paired scenarios where
an earlier experience must change a later choice). C9's full gate has not been run in this
pass, and the items below are unmet or unmeasured.

**How it was built.** C0 to C1b by one implementer on the tree; then ten feature lanes in parallel
worktrees (C2 cooking and hosting, C3 counters, C5.1/C5.2 apprenticeship, C6.2/C6.3 breweries,
C6.1/C6.4 to C6.7 taverns, C7 hunting, C8 gardening, the early extensions C5.7/C5.8/C5.12/C5.13, then
C5.3/C5.4/C5.5/C5.14, C5.6/C5.9/C5.10/C5.11, C6.8 to C6.10 with mixed drinks, and C4's story patterns
and marker restatement). On the owner's instruction the lanes ran no tests, batches or measurements;
the integrator merged them, then repaired about sixty failing tests and several real defects found
only on merging (listed below), and took the readings below. Per the owner, tuning was not pursued
beyond finding what is broken: the battle system is about to change and moves every combat number.

**Contract changes (all surfaced where they happen).** `PROTOCOL_VERSION` 38, `PACK_FORMAT` 64,
`SAVE_FORMAT` 59 (the last two carry other work too). New acts and observation fields for hosting,
counters (open, post menu, close, order, keep), apprenticeship, stalking, gardening, taverns (keep,
credit, tab, guild), cook-offs, rumours, songs, reviews, soup kitchens; new chronicle kinds with
telling sentences and schemas; new skills `stalking` and `gardening`; one season calendar
(`Content::season`, the garden rules); `RngTag::Stalking` and `RngTag::Garden`; new per-person and world
state with size notes in `docs/architecture.md` (Player 4,136 B at the last measurement). Cardinal now
refuses a pack with a cooked dish in any shop, drop, chest or reward (except genuine favourites in
chests).

**Readings** (200 people, three floors, exercise overlay and longevity, metrics only; 3 seeds to day 30,
seeds 2 and 3 to day 180 on the tree before the battle overhaul was pulled in):
- Fresh-meal share (a person's cooked dish eaten at a sitting, of every serving): 67 to 70% at day 7,
  73 to 75% at day 14, 72 to 74% at day 30 (gates 20, 45, 65: met); across a 180-day run 70, 73, 72, 77,
  78, 82, 84, 84% at days 7, 14, 30, 60, 90, 120, 150, 180 (seed 3) and 68, 74, 73, 77, 80, 80, 81, 85%
  (seed 2). The 80% endpoint is reached from about day 120 and is the median of the later windows only
  from there; the whole-run share is 78%.
- Fresh meals cooked by someone other than the eater: 44 to 59% (gate 5, 15, 25: met). Hosted meals are
  the larger part (about 25,000 a run) beside counters (about 26,000 dishes in seed 3).
- Food time: 2.8 to 3.2% of waking minutes (ceiling 8%). Cooked servings held outside a sitting: 0.
  Fed share of person-days 91%; hungry at the horizon 16 to 19%.
- Col food takes out of the world: 5.4 to 12% of sinks (gate 3%: met).
- **Poorest tenth who slept in a bed and ate that day: unmet** at days 7, 14, 30 (medians 250/150/300 to
  350/350/400 against 85/90/90%); better than the C0 baseline at day 30 (50 to 105 then). Cause found
  in C1b and C2: the bed is lost to a failed late act and to plans of instant acts; the C2 change
  (a bed is withheld only after an insufficient-col or harmful-food refusal) is adopted and helped
  but did not close it. Not tuned further.
- Person-days with no meal: 1.4% at day 7 rising to 4.5 to 5.6% at day 30 (band 3%: missed, watch).
- "No meal from any source" (restated marker): reads 7 days in a town; the row also counts the old
  potion and plain-weapon shelves and was not investigated further.
- Usage in a 60-day seed with full trace: counters opened 241, hosted meals 5,244, meals remembered
  4,739, comfort meals 350, recipes handed down 247, cook-offs won 6, game stalked 805, tavern keepers
  8, songs made 13 and sung 685, reviews 101, meals given for nothing 81, menus posted 462. Not seen in
  that run: signature dishes, bad meals, rumours sold, secrets heard at the bar, ingredients brought to
  an order, vintages laid, graduated apprentices (apprenticed 2). Their bands are guesses and the readers
  for several need the passive trace the metrics-only mode does not write.

**Defects found only on merging and fixed:** a telling pack missing both-way reasons for five stalking
considerations; two shared-name file collisions; the kept-fight invariant (a lord's kept guards); a cook-off
judged at the wrong clock offset; lesson ping-pong livelocks (an apprentice walking the zero-minute
gate; a teacher re-offering after a refusal; a refused proposal not holding its proposer's slot) that
stopped runs with "minute does not end"; the guild mess serving food its member knows harms (latent
panic); a mis-scoped tab rule that let accepted promises be spent twice; song limits measured from minute
0; and a covering rule the battle overhaul's legality check had dropped (a fighter re-covering a downed
friend forever).

**Open (the owner's, or the next pass):**
1. The full gate: `make ci`, `cargo xtask determinism` (the full five-world release run), the
   1,000-person performance baseline and the 1,000-person longevity read were not run.
2. After the battle overhaul was pulled into main, three further runs stopped inside the battle code,
   not the cooking code: `kept fight setup: invalid equipment` (a practice knife mounted on a hand that
   has no main-hand slot, day 25 seed 3), `injury 39 is held twice` (day 85 seed 1) and
   `battlelab check` fails `limits`, `wolves`, `morale-cascade` and `boss-clears` on the current tree.
3. Review notes not acted on: the pantry shows a look-alike double under its own item id (a deliberate
   choice that leaks which finds are doubles to a controller), a proposal can reveal that its
   recipient believes an item harmful, a raw poisonous ingredient is not refused when handed over, and
   a fare rule on a keeping dish could lift it above the ration cap (Cardinal does not forbid it).
4. Marker bands for the new rows are proposals; the trade-ceiling decision (cooking counts only for
   others) and the stall and named-dish thresholds are untested.
5. Card edits: ten dwellings gained a garden feature in the corrected cards, and the importer now leaves
   files the cooking work took over (marked as maintained by hand).

