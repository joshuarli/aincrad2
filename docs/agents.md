# Agents: cognition

This is the part of the design most likely to decide whether aincrad2 works.
Reactive agents fail here: reacting only to current state with nothing
persisting produces flat lives. The model below is built around **things that persist**: a career,
a few goals, a committed plan, obligations to other people, and memories of
what they did.

Code: `crates/agent/src/agent.rs` and `crates/agent/src/agent/` (daily life in `agent/life/`),
`crates/sim/src/storylet.rs`. Content: `content/rules/world/{traits,drift,skills,careers,goals,methods,considerations,storylets,tuning,population}.kdl`
and their `-crafting` and `-water` companions.
A native decision borrows the player's subjective `AgentView`; external controllers
receive the same fields in an owned `a2_protocol::Observation`
([protocol.md §2](protocol.md)). Decision code never reads the world.

## 1. Shape of the model

```
 traits (+drift) ─┐
 skills (slots) ──┼──► CAREER  (chosen strategy; changes rarely, with hysteresis)
 beliefs ─────────┤        │ weights
 relationships ───┘        ▼
                        GOALS  (≤ 3 active; origin, priority, progress, abandonment)
                           │
 commitments ──► OBLIGATIONS (due soon → compete with the current intention)
                           │
                           ▼
                     INTENTION  = goal + METHOD (HTN-lite template) + bound steps
                           │       + assumptions (beliefs it relies on) + reasons
                           ▼
                 next step → Turn { instant acts, one Action (verb) }
```

Four persistent layers, each slower than the one below it:

| Layer | Changes | Mechanism that keeps it stable |
|---|---|---|
| Traits | almost never (bounded drift on shocks) | content-defined drift rules, ±200 cap |
| Career | every few days at most | hysteresis margin + reviews-in-a-row requirement |
| Goals | daily review or on completion/failure | abandonment conditions, failure counts |
| Intention | when a step fails, an assumption breaks, or something clearly better appears | inertia margin, minimum duration, assumption tracking |

The heuristic agent and every external controller go through the same `Turn`
type. Everything in this document is the *heuristic* controller. Fights are
resolved by the battle engine, not by a decision: an agent chooses where to
hunt, for how long and with whom, and its `Policy` carries the potion and
retreat thresholds the fight uses (§2). How an encounter becomes a fight is in
[BATTLE.md §9](BATTLE.md#9-the-world-boundary).

## 2. Traits

Seven temperament axes, declared in content (`trait` with `family "temperament"` in
`traits.kdl`). Each is a `Permille` base plus a `Signed` drift (capped at ±200,
`trait-drift-limit`). Effective value = `clamp(base + drift)`. Players hold them by trait
ID; considerations name a trait as their argument and Cardinal resolves it to the ID.
Rules in the engine look a trait up by its name (`TraitName` in
`crates/content/src/runtime.rs`); a named trait the pack does not declare reads as 0.

Traits of the other families (gifts, flaws, fears, weapon aptitudes, knacks, appetites,
keepings) come from the character sheet dealt at spawn (`crates/sim/src/sheet.rs`,
`sheet-budget` in `population.kdl`), as do the innate natures (`evil`, `selfless`, `vain`,
`light-fingered`, dealt outside the budget); lifestyle traits are earned
([WHIMSY.md](WHIMSY.md)). They act mostly through stat modifiers.

| Trait | Low end | High end | What reads it |
|---|---|---|---|
| **boldness** | timid | reckless | zone risk tolerance (0 levels above own level up to 699, 1 level from 700; curve `risk-levels-by-boldness`); the potion and retreat thresholds of the player's `Policy` (potion 600 to 250, retreat 600 to 150 permille, curves `policy-*-by-boldness`); the risk of signing up to a raid; career considerations `bold` and `timid` |
| **ambition** | content | driven | value of a raid sign-up; consideration `ambitious` (Frontliner, `organize-raid`, `continue-formed-raid`); envy at losing the last attack on a boss (affinity toward the winner falls by ambition / `last-attack-envy-divisor`) |
| **curiosity** | routine | explorer | consideration `curious` (Scout, Broker, exploration and quest methods); an angler's looking for better water; a third skill slot given to Searching |
| **sociability** | loner | social | conversation capacity at taverns (1 to 4 partners); value of a friend, party or meeting proposal; considerations `social` and `smith-independence` |
| **loyalty** | fickle | steadfast | the keep score of a commitment; staying in a group; trust gained from a good act is scaled up by loyalty; warranted negative integrity evidence is not suppressed by loyalty; trust decay; considerations `loyal` (Townie) and the `loyal` predicate of the friendship offers |
| **greed** | generous | grasping | how freely facts are shared (`policy-share-by-greed`: open, guarded, secretive); motivation to take commercial proposals; what a fact costs its seller; considerations `greedy`, `smith-motivation`, `smith-interest` |
| **longing** | at home here | longs for outside | homesickness: from day 10, every 30 days, a person at 650 or more is strained and may take the `homesick` mood (`homesick` in `leisure.kdl`); considerations `longs-for-outside` (Frontliner) and `at-home-here` (Smith, Tailor, Carpenter, Cook, Merchant, Townie); pastime tastes |

Each craft career is gated on one axis at 800 or more (curve `specialist-interest`) and
kept at the work by it: Smith greed, Tailor loyalty, Carpenter curiosity, Cook
sociability, Brewer longing.

Traits are sampled at spawn from per-population ranges in content
(`population.kdl`: minimum, mode, maximum, triangular, integer math; all seven are 0, 500,
1000 in the pack).

### Drift

Drift is how "became cautious after his friend died" happens without a script. Drift is a content
table (`drift` rules); the engine applies a rule by its name:

| Rule | Applied when | Drift |
|---|---|---|
| `party-member-died` | a party member died in the same episode (to each survivor) | boldness −80 |
| `narrow-survival` | survived an episode below 10% HP | boldness −50 |
| `clear-participation` | took part in the clear of a floor boss (not a field boss), applied at once | boldness +40, ambition +30 |
| `betrayed` | a counterparty broke an accepted commitment for a non-physical reason; contradictory information alone changes accuracy reliability | loyalty −20, sociability −20 |
| `saved` | was rescued in a fight (the rescued player) | sociability +30 |
| `wealth-loss` | lost at least 50% of wealth in a week | greed +40 |
| `bereaved` | began grieving a known death (`leisure.kdl`) | longing +30 |
| `housed` | a week begins while they have a home | longing −10 |
| `household` | a week begins with others living under the same roof | longing −10 |

Drift is otherwise applied at the next daily review. Each trait retains seven daily
buckets of effective signed changes after clamping; elapsed days rotate and
clear those buckets. A `trait-drift` event records a crossing where the absolute
seven-day sum exceeds the threshold (`trait-drift-significance`, 100). It can cross
again only after falling back to or below the threshold. A shock that cannot
change an already clamped trait does not create a drift beat.

Near-death requires fresh damage in the completed episode and a survivor below
`narrow-survival-hp-threshold` (100 permille); waiting while wounded does not repeat it. Wealth loss
compares the wallet with the oldest of seven daily-review samples; a positive baseline losing at least
`wealth-loss-threshold` (500 permille), by exact integer cross-products, triggers the event and drift once
on crossing, and recovery or a changed baseline clears the latch. Both events keep actual cause references
in the player's shock metadata. Daily body, belief and trait review happens before either controller
receives its view, so external players see the same drift timing; their career and goal choices stay theirs.

## 3. Skills: three slots

Players have **three skill slots**; the third opens at `third-slot-level` (level 2 in
`rules-materials.kdl`). The skills are declared in `skills.kdl`:

| Skill | Use |
|---|---|
| **Combat** | its proficiency sharpens the player's weapon proficiency in a fight; grows with won encounters, scaled by the player's share of the work |
| **Smithing** | weapon upgrades and repair; a player's upgrade has the recipe's chance scaled by `player-upgrade-success-base` (500 permille) plus proficiency divided by `player-upgrade-skill-divisor` (2); grows with each attempt, more for a higher plus and double on success, up to the recipe tier's training ceiling |
| **Searching** | an exploring player finds each hidden route from the place with chance proficiency + 1000 − the target's difficulty (permille); while slotted it is a perception stat in fights; grows with explore and hunt hours |
| **Tailoring**, **Carpentry**, **Cooking**, **Mixing** | crafts: making at a station, each the slot of its craft career |
| **Fishing** | fishing; the Angler's slot |
| **First Aid** | tending people: binding, setting, dosing |
| **Foraging** | knowing what grows where and what it is good for |
| **Stalking** | coming on game in the fields unseen, taking it in a bout and dressing it; the Stalker's slot. Not fighting: a fighter is no better at it for being one |
| **Gardening** | sowing, tending and bringing in a plot: its reach is a bigger, better harvest, fewer crops lost to blight and an eye for a poisonous look-alike come up among the crop. Anyone may garden plainly; it grows only while slotted |

Slotting a skill is an instant act (`set-skill-slot`). Removing a skill from a
slot **resets its proficiency to zero** (as in canon). That one rule turns
specialization into lock-in: switching careers late is expensive, which makes
early choices matter and makes biographies have chapters. A skill grows only
while slotted.

**Who fills the slots.** Everyone spawns with **Combat in the first slot and the others
empty** (`combat-skill` in `population.kdl`). Each career may declare the skill it wants
slotted (§4). A player whose career wants an unslotted skill slots it in the first empty
one of the first two slots, or if both are full in the slot with the least proficiency
(ties to the lower slot). The career's score includes a slot-cost consideration
(`smith-slot-cost`, `search-slot-cost`, and one for each craft and fishing) equal to the
proficiency that would be lost, so late switches happen only when the case is strong.
Careers therefore gate on *can slot* the skill, not on *already has* it. Once open, the
third slot goes to the craft of a book the person holds, or to Searching for someone who
knows of a chest or leans curious, or to Gardening for someone whose home or guild hall has a
garden; anyone else keeps it free. No career takes Gardening, so it costs no career its slot.

**Apprenticeship** ([knowledge-and-social.md](knowledge-and-social.md#lessons-and-apprenticeships)).
A person with a trade of `apprentice-craft` slotted at `master-proficiency` (100) or more,
in a safe place, with no apprentice and no offer out, offers a term (`apprentice-fee`,
`apprentice-days`) to someone here: first whoever they believe practises the trade at
least `master-lead` (50) below them, then anyone they know. The one asked weighs it at
`apprenticeship-value` if they are nobody's apprentice, have the skill slotted or a free
slot their own career does not still want, and can pay for the lessons that make a
graduate; they slot the skill in the same turn as they accept. An apprentice who has not
had today's lesson spends the working day by their master, waiting where the master is or
going to where they saw them last if that was today, somewhere safe, by a known way (scored
`apprentice-work-priority` against what they meant to do). An apprentice who cannot pay a
lesson leaves the term; a master whose career has turned to another trade releases their
apprentice. Which trades take apprentices is content: the arrangement serves any skill.

Proficiency is `Permille`-scaled (0..1000); each gain is scaled by the headroom left and the
person's own learning rate, `gain × rate × (1000 − proficiency) / 1,000,000` rounded up. The
bases are `combat-skill-gain`, `searching-skill-gain` and `smithing-skill-gain` in
`tuning.kdl`, and each other skill's in its own rules. The floor's skill rules are in
[Floor 1, skills](floors/01-town-of-beginnings.md#skills).

## 4. Careers

A career is the agent's own chosen *strategy for surviving and mattering in
the death game*. It is not a role the content assigns; it is a decision the
agent makes and can revisit. Being *known* as the best smith is still emergent
(reputation is beliefs other people hold); choosing to be a smith is a cause,
not an outcome.

A career is a set of weighted goals, an optional skill, and considerations that score it
(`careers.kdl`, `careers-crafting.kdl`, `careers-water.kdl`):

| Career | Goals (weight) | Slot |
|---|---|---|
| **Frontliner** | Clear Boss 1800, Level Up 900, Upgrade Weapon 800, Discover 600 | none |
| **Hunter** | Earn Col 800, Level Up 700 | none |
| **Scout** | Discover 1000, Sell Knowledge 500 | Searching |
| **Smith** | Practice Craft 900, Earn Col 500, Upgrade Weapon 400 | Smithing |
| **Broker** | Sell Knowledge 900, Keep Company 600, Discover 500 | Searching |
| **Merchant** | Trade for Profit 900, Earn Col 700 | none |
| **Townie** | Stay Safe 900, Earn Col 300, Keep Company 500 | none |
| **Tailor** | Practice Craft 900, Earn Col 500 | Tailoring |
| **Carpenter** | Practice Craft 900, Earn Col 500 | Carpentry |
| **Cook** | Practice Craft 900, Earn Col 500, Keep Company 400 | Cooking |
| **Brewer** | Practice Craft 900, Earn Col 600 | Mixing |
| **Angler** | Work the Water 900, Keep Company 300 | Fishing |
| **Stalker** | Work the Land 900, Keep Company 300 | Stalking |

Each career is scored by the matching trait considerations (Frontliner and Hunter `bold`, Scout `curious`,
Merchant `greedy`, Townie `timid`, Frontliner `longs-for-outside`, the settled careers `at-home-here`,
and so on). Each craft career has the gates `can-slot-<craft>` and `<career>-interest` (its axis at 800
or more, §2) plus motivation, a second temperament term, experience and slot-cost terms. The Angler is
gated on knowing a water to fish, and the Stalker on knowing a field with game in it it would dare (its
terms are timidity, keeping to oneself, its own skill and the slot cost; nothing in it reads fighting).

A goal's weight is the priority it gets while the career holds it. A career with more
than three goals gets its three heaviest; the rest are adopted when a slot frees.

### Career selection

At each daily review, every career gets a score from its considerations over the
agent's view. In the pack that is mostly traits, slotted skills and proficiency, and the
cost of re-slotting. Content may use any registered input (§7), such as beliefs
about demand or what friends are known to do (the `occupation` their relationship records).

The current career keeps its place unless an alternative beats it by the
**career margin** (`career-margin`, 150) on **3 consecutive reviews** (`career-reviews`),
the same alternative each time. A career whose gate fails (a gate consideration at zero) is never chosen. Shock
events (a witnessed death, a near death, a betrayal, financial ruin) halve the
margin and the review count for that review (150 becomes 75, 3 becomes 1), which is how sudden life
changes happen, with a recorded cause. The persisted own `recent_shock` stores
its event and time; like witnessed death/betrayal memories, it applies when
its day falls inclusively between the previous review day and the current day.
Witnessed death means the actual `party-member-died` memory from shared combat,
not merely news of a friend dying. Career-change reasons retain the most recent
actual shock event and two leading utility terms within the existing three-slot
limit, weighted by the actual margin reduction.

A career change drops all goals and the current intention. Day 0: every agent picks
an initial career from the same scores (traits and slot costs); the first deaths and
the first rumors move people around.

Career changes are chronicle events with reasons; they are the main chapter
breaks in a biography.

## 5. Goals

A goal as the mind holds it (`GoalStatus`) has a kind, an `origin` (why it was adopted:
`Career(career)`, `Event(event)`, `Commitment(commitment)` or `Relationship(player)`; the engine adopts
goals from the career, and Keep Company from the relationship with a friend when it has one), a
`target` fixed at adoption that the completion test compares to, a `priority` (the career's weight,
the base of every method score), `progress` (permille, recomputed at review), a `failures` count,
the abandon conditions that currently hold with the time each began, and the creation time.
Origin survives projection and snapshot/replay; re-scoring a goal does not rewrite
its original cause.

At most **3 active goals**. Goal generation runs at daily review: the career's goals
are offered in descending weight (ties by goal ID) until three are held. A weekly
goal already completed this week is not offered again (below). Low HP adds
nothing: that is an emergency, not a goal.
Goals are dropped on completion, on `failures ≥ 3` (`abandon-after-failures`),
or when one of their abandon conditions has held for its authored number of days
(`abandon-if "<condition>" days=N`; 0 means at once). Dropping a goal clears the
intention that served it.

### Goal catalog

Every goal kind is content (`goals.kdl`, Work the Water in `careers-water.kdl`, Work the Land in `stalking.kdl`): a
completion test, abandon conditions and the methods that serve it (listed there).
Targets are set when a goal is adopted: Level Up the next level, Upgrade Weapon the next
plus, Earn Col and Trade for Profit the current wallet plus the starting wallet, Discover
one more known location, Practice Craft proficiency 1000, Acquire Item a wanted quest
reward (else a remedy the person's belt lacks).

| Goal | Completes when | Abandoned when (besides 3 failures) |
|---|---|---|
| **Level Up** | level ≥ target | `no-safe-hunting-zone` |
| **Upgrade Weapon** | weapon at +target | `no-upgrade-path` for 3 days: no known smith, Smithing unslotted and no known NPC smith |
| **Acquire Item** | owns the target item | `source-exhausted`: the last hunt found nothing |
| **Earn Col** | wallet ≥ target | — |
| **Practice Craft** | proficiency in the career's craft ≥ target | `craft-unslotted` |
| **Discover** | known locations ≥ target | — |
| **Clear Boss** | the person's last outcome includes a boss clear. When a floor boss falls, each living person who held this goal, was up to the boss's `raid-min-level` and was absent gets a `clear-missed` event | — |
| **Sell Knowledge** | `knowledge-sales-week-target` (5) paid knowledge exchanges this calendar week | `nothing-sellable` for 3 days |
| **Trade for Profit** | wallet ≥ target | `no-profitable-trade` |
| **Keep Company** | never (ongoing) | `friend-unavailable`: the friend is believed dead or no longer a friend with positive affinity |
| **Stay Safe** | never (ongoing) | — |
| **Work the Water** | never (ongoing) | — |
| **Work the Land** | never (ongoing) | — |

Paid knowledge progress counts one completed paid `Exchange` selling facts or
a guide, even if it transfers multiple fact keys. Gifts do not count. The
player's counter resets when `floor(day / 7)` changes, is exposed as
`knowledge_sales_this_week`, and prevents re-adopting an already completed weekly
goal until the next week.

**Emergencies** are not goals. HP at or below `emergency-hp` (300 permille) or fatigue at
or above `emergency-fatigue` (850) is an emergency; with the hunt fatigue budget spent
(below) or a serious injury mending, rest is needed. Either preempts plans and obligations
with a fixed Recover routine (rest at the inn here, or travel toward the nearest known safe
town) and does not displace the current intention; it resumes afterwards, so survival
behavior does not erode plan persistence. Recovery rest uses a visible inn quote. When short of col, the controller sells only enough
owned stack goods at actual local buyback quotes to cover that fee and already selected purchases, surplus
before reserved materials; urgent recovery can then consume reserved goods. Needed recovery reserves the
inn's quoted fee before optional potions, skips optional armor, and uses the actual wallet, assuming no
future sales. After an observed group-rest `InsufficientCol`, a member that can fund its own quoted inn may
leave the group and rest alone. A recovering follower keeps a compatible advertised group route when it
matches its own known safe recovery or supply first hop, or a safe group rest its own quote makes affordable;
incompatible or unadvertised recovery can require leaving. Followers budget the leader's advertised hunting
work, not an abandoned private hunt, and due commitments still enforce their travel horizon.

**Body care.** Between emergencies and plans a player sees to its body in a safe place: it treats its own
wounds, a slotted smith makes a prosthetic for itself and then for anyone present who lacks a part, and it takes
bed rest (`rest-to-heal`) when stress is at the shaken level or a serious injury is mending. It repairs a broken
weapon itself (Smithing slotted) or at a shop it can afford, travelling for it; worn-out armor is mended when
the road passes a smith. A leader does not hold a company for its own body.

**Game.** The Stalker's method walks to the field most worth stalking now (`stalking-ground`: the expected
col an hour of the game about there that the person could take, at the head they see where they stand and
at the head a place holds at most elsewhere, against the walk), stalks bout after bout until the bag is
full (`game-bag-full`: six kills' meat, a full pantry, nothing worth it left here, or the end of the working
day), and goes to the nearest town. In daily life a stalker in the field with a full bag smokes the take
over a fire (plain fare that keeps); whoever carries game sells meat and cured game at a vendor unless they
cook; a stalker who works no hide or bone sells those at the town's market; a stalker buys a tool of game
they lack out of what they have to spare (one that takes game of a known place they could not take
without it, or a better grade); and someone hard up whose plan earns nothing stalks for their keep, taking
the skill up in a free slot, where it would bring more an hour than the best water they know. All of it
reads the authored game, the place's observed head (`LocalLife.game`), their tools and skill.

**Food.** There are three tiers of food, and an agent treats them so (`fare` in the rules; `docs/COOKING-OVERHAUL.md`).
A meal cooked to be eaten at once belongs to the sitting it was made for and is lost when its holder leaves the
table, goes to bed or the day turns, so none is bought, cooked or kept for the road. A person whose meal has worn
off eats what is in the pantry or sold here; with none to be had, they buy the makings from the shops here and cook
the cheapest plain fare they can follow (plain fare needs no slotted craft; a dish that soothes a passing nerve mark
they hold comes before the cheapest at a town's table, [STRESS.md](STRESS.md) §6.2, and then a remembered dish whose
memory is live: one once cooked with someone they now mourn, or the first meal after a boss fell while they are in a
raid again, and then a dish family handed down to them when the one who taught it is at the table; a cook offers
family standing with them a home recipe by a free lesson, and a pupil takes one from family though they do not cook,
[RELATIONSHIPS.md](RELATIONSHIPS.md) §6) at a kitchen or campfire, before resting
and, for a follower, by leaving the company; they do not rest or wait hungry. On a feast day, where a town's cook-off
is open, whoever holds a cooked serving enters the best of it (a dish that won before first), and someone with cooking
slotted who holds none cooks the finest dish they can for it (again a dish that won before first), at
`enter-cook-off-priority`. Setting out from a safe place (the next
plan step leaves it), a person eats a meal cooked there if less than `departure-margin` of the last remains, and, short
of `reserve-meals` servings of food that keeps or ingredients safe raw, cooks food that keeps to pack. Raw food is for
the hungry with nothing else, and never what might turn on them.
A pot of plain fare feeds a table (four servings), and a cook prefers the pot that covers everyone they would seat.
Servings they will not eat now are offered, one each, to the people at the table with a `meal` proposal: first whoever
they owe a meal (their tie remembers being fed at that person's table, `hosted-me`, more lately than feeding them,
`hosted-meal`), then housemates, then fellow members of their company, then by affinity and ascending id, only people
they know or live or belong with, never twice while an offer stands. A keeper offers none of what they cooked for
their counter here. A hungry person who owes a meal to someone at the table, and could cook here, cooks a pot for the
table rather than buy themselves a serving off a shelf or a counter. A person at a table with someone their tie
remembers `table-friend-meals` meals with (at either one's table), who is not yet a friend, is familiar enough to
befriend by the pack's `friendship-eligibility` curve and has not turned down a proposal of theirs they still
remember, proposes friendship in passing. A guest values a meal they would eat now at the proposal threshold
plus their sociability, so only distrust or a remembered wrong refuses it, and one they would not eat now at their
sociability alone, so the warmth an earlier meal at that table left is what seats a fed guest; a hungry person with a
meal offered in their inbox cooks nothing that turn. A member in the hall of a guild that keeps a lit mess, with
another member there, cooks within the hour before the mess meal the pot that feeds most of them (`cook-urgency`),
keeps it for the table (offers none of it about) and waits there for the meal, where the mess serves it.
What might turn on them includes what they have been made ill by or told harms: a person who holds the
`ingredient-harm` belief for a look-alike double (by eating it, or by being told) does not eat it as a safe supper,
cooks nothing with it, is not fooled by it again in the field, and does not hand it on; a person who took it for its
harmless twin and has learned nothing yet does the opposite of each, and is the one it harms.

**Gardens.** A person whose home or guild hall has a garden works it as daily life, in the working day or the
evening, weighed by the garden rules' `urgency` through `outweighs` like any timed choice: they bring in a ripe crop
of theirs that stands where they are, then tend one that has gone half the days it bears untended or has suffered,
and otherwise sow an empty plot here with the crop that bears most for what they make (a mixer's fruit, hops and
herbs, anyone else's pot), buying one seed from a grocer here when none is held. An allotment is sown, one at a
time, only by someone with no garden of their own who gardens or keeps their home in that town and so comes back to
it, and only when its rent and the seed fit what their purse spares. Produce beyond what they keep back for their
own pot is offered, in passing, by an exchange to a cook (or, for fruit, hops and herbs, a mixer) who is here,
the most trusted first, at what an angler asks of a cook; a mixer values a garden's produce as a cook values an
ingredient. All of it is read from `self.making.plots`, the pantry and the shops here.

**Counters.** A serving at a counter being kept where the person stands is one of the meals on offer, beside the
pantry and the shelves, and is weighed with them: a hungry person who can be served one orders it (ordering is eating
it there) rather than cook, and a round or a morning cup may be poured at a bar the same way. A person with cooking
slotted, in a town, with three hours of their working day ahead and nothing they mean to do that outweighs earning
their keep (`work-urge`), opens a counter: a house if their home there has a kitchen and a shopfront, otherwise a
street stall if what is spare covers the day's pitch. The menu is the cooked meal they can lay in the makings for and
cook there most cheaply a serving, priced at that serving's share of the makings and kitchen hours with the pack's
`markup` for the work (a stall's capped). A keeper cooks for the counter while it holds less than an hour's diners,
keeps it for an hour or two while there is something to serve, sets the price again when the stock is out, and closes it when
the craft leaves their slot; a mixer holding drink opens the town's bar of an evening, pouring at the shops' price. A
bartender also offers each drink mixed to order (a mixing recipe made at once at a kitchen, without a cask) that the
makings they hold make, priced at what those makings cost at the shelves here with the pack's `markup`, never under a
shop's price for the drink; a mixer in a town's evening with nothing to pour lays in, out of what is spare, the makings
of an hour's rounds of the cheapest such drink the shelves here make possible and opens the bar to mix it, and a bar
run dry lays them in again and keeps on. Someone too drunk to work mixes nothing. A
cook values a shopfront in a home as they value a kitchen. The shops quote an ingredient out of its season dearer
(the garden calendar), so the cheapest meal, and with it a counter's menu and price, follows the seasons with no
rule of its own. Someone without cooking slotted who is hard up, whose plan
earns nothing, with three hours of the working day ahead and not too tired to work, may pitch a street stall for their
keep: plain fare needs no craft, so the menu is the plain fare they can cook there most cheaply, priced as a cook's
would be, and the pitch comes with the first pot as one choice that takes their time, out of what is free. Daily life
asks a line or a stalk for their keep first, so a stall is the keep of someone with neither to hand. They keep the
stall as a cook would while it keeps them, and close it once their purse covers their keep again.

**Wants.** A keeper of a house or a stall, standing at it in a town, with no want out, looks among the cooked meals
they can follow and have a fire for there for one whose every line they hold or a shop here sells but one, and that
one a gathered ingredient (a fish, a find, game, produce) no shop here sells; the rarest and hardest such dish wins.
They ask it, for the recipe's line, of the person here they trust most of those they hold to gather that kind (by the
trade they follow or the craft they are said to practise: fishing, stalking, foraging or gardening), as an order
brought to the counter from `want-days` days on, at what a shop pays for it at the plain grade and the pack's
`want-markup`, out of what is spare; it is asked at the lowest grade, since an order is met by what was asked or
better. An order of a gathered ingredient not in hand is worth taking only to someone who knows where it is to be had
and would go (a water they know whose line of that fish they can work, a field they know with that game in season
that their tools can take, a place they know it is found) or has it growing. Whoever has taken one goes after it
there, walking out and fishing, stalking or foraging, until there is no longer time to bring it back by its day, and
then gives the promise back before that day; with it in hand, the ordinary attendance of promises takes them to the
counter. What is promised is kept out of every sale and offer of a catch, a kill, makings or produce.

**Charity.** A keeper of a house or a stall who is not grasping (greed below the pack's `leaning`), in the evening,
with cooked servings of the menu still held, posts them at no price and keeps the counter an hour more if that
outweighs their evening: what the day's cooking left is given away rather than lost. A free serving at a counter is
one of the meals on offer only to someone hard up, so what is given goes to those in want; anyone else leaves it.
Someone hard up and not yet hungry, where a guild keeps a lit soup kitchen (`here.life.soup_kitchens`), holds off
buying or cooking a meal in the patronage rules' `alms-wait` minutes before the guild meal, and is fed there; on a
cold day (its weather one of the garden rules' frosts) anyone does, since a kitchen then feeds whoever comes in. A
guild's steward builds a soup kitchen only once it keeps a mess, scored by how far below grasping they are; a member
cooking for the hall's table counts those outside the guild present, as far as the kitchen's places, among those
the pot is to feed.

**Critics.** The curious (curiosity at least the patronage rules' `critic-curiosity`) review what they eat: standing
in a town with no crime mark, with a meal at a counter still fresh enough to review (`self.larder.last_counter`,
within `review-days`) and no review of their own of that keeper on the town's board (`self.registry.reviews`), they
post one in passing (`review`). Nobody seeks a house out to rate it; a curious person's career takes them about, so
their ratings land on the boards of the towns they pass through. A diner weighs a serving at a counter one grade
better for a keeper they hold `well-reviewed` more often than `ill-reviewed`, and one grade worse the other way, so of
two counters alike the praised one is chosen, even at a higher price, and a panned one is passed by. What they hold
came from the posting they saw, the board they read or what they were told.


**Rumours.** A bartender posts for sale over the counter the dearest of what they know surely enough
(`guide-facts`: beliefs held at `assumption-confidence` or more with a price, and what their map shows), at most the
`bar` rules' `rumour-lines`, each at its kind's price at the confidence they hold it with, whenever that differs from
what is posted. Someone at a bar being kept buys in passing, out of what is spare and one a turn, a rumour that bears
on them (whether something in their pantry harms, a belief their plan rests on, or where the material their next
tempering lacks is to be had) when its price, for as little as they hold it surely, covers the asking. A seller of
knowledge offers it to a bartender serving where they stand before anyone else (the `fact-buyers` selector), and a
bartender weighs news they lack at `rumour-resale` per mille of its worth to anyone else.

A drink at a bar is a word with the bartender: a regular may let a secret slip to them, likelier drunk, and the
bartender tells each drinker something they hold that their own share policy lets them say and that they do not sell
([knowledge-and-social.md §4](knowledge-and-social.md#4-gossip)); neither is a decision of the drinker's or the keeper's
beyond the share policy each has set.

**Songs.** The keeper of a bar in a town whose tavern holds sessions makes a song, in passing, of the loudest admired deed
(regard above nought) they hold at `assumption-confidence` or more of someone else that weighs at least `song-weight` and
is not sung there yet (`here.life.songs`), when none of the songs there is theirs and younger than `song-days`.

**Named dishes.** A cook whose dish diners have praised enough is known by it (`self.larder.signature`), and a keeper
who can cook that dish here cooks and posts it rather than the cheapest. A diner who holds a `signature-dish` belief
about a keeper (served it by them, or told it) takes that keeper's serving of the dish over any other counter's of the
same kind of meal, after the dish of home for the homesick: the cook's name draws them.

**Regulars.** A counter the person has been served at before and not left (`self.larder.houses`) draws them over
one they do not know, after a named dish; and a regular of a house (served there the pack's `regular-visits` times)
takes their dish of home there as the homesick take it anywhere: the usual. A keeper who holds a `home-dish` belief
about someone at the counter, and can cook that dish here, cooks and posts it before the cheapest dish.

**Bad meals and rivals.** A diner never orders at a counter they left after a meal there made them ill
(`self.larder.houses[].left`), nor from a keeper whose name, from the deeds they hold of them (a `served-bad-meal`
told them is one), stands below nought; and refuses a meal offered at the table of someone whose house they left. A
keeper whose dish another counter here sells for less matches that price while it still covers what a serving costs
them to make, even with stock in hand; and when the stock is out, a dish a rival undersells below that cost gives way
to one no rival here undersells.

**Making and brewing.** A maker buys the makings of their next piece, and pays a station's hours for practice,
only out of what their purse has to spare beyond the days of bed and board they keep back (`Means::spare`), so a
maker whose work does not sell is not left with nothing to eat or sleep on. A drink laid down to stand (`batch-days`
with `needs-cask`) asks its brewer for no cask: it stands in a cellar's cask where its station is, let by a
brewhouse at `cask-hire` a day or a home cellar's own, and the brewer weighs that hire with the station's fee. A
brewer holds what one cask gives (`cask-cups` for each the recipe makes) before laying down another of the same
drink, takes a batch that does not age when it is ready, and leaves one that ages (a vintage) in its cask until it
has reached the grade age stops at (`age-cap`). Where a shop stands, a brewer sells over its counter the cups of
each drink their craft lays down beyond what a maker keeps to sell by hand (`stock-pieces`), dearest first
(`sell-drink-priority`). Whether a batch has gone wrong in its cask is found only when it is opened; nothing in the
view says so beforehand.

Hunt preparation budgets fatigue only to the earlier of the emergency threshold and attack-penalty onset
(`fatigue-penalty-at`, 700); hunt hours use that remaining budget, the hourly cost (`hunt-fatigue`, 200) and
the episode and verb caps. If one hour cannot fit, the agent uses quoted inn recovery and keeps its
intention. This does not lower the global emergency threshold; zero hourly hunt fatigue adds no cap. Income
hunt loops stop when the emergency limit is reached or the budget cannot fit another hour, then return and
sell before rest resets fatigue. A new cycle prepares at the inn first when needed; preparation looks
through known planned travel to the next time-consuming work step (another such step stops the lookahead)
and never assumes an unknown route. This applies to independent plans, including private work resumed
after leaving a group.

## 6. Methods (HTN-lite)

A method is a content-defined template that achieves a goal (`methods.kdl`,
`methods-crafting.kdl`, and the Angler's in `careers-water.kdl`):

```kdl
method "commission-known-smith" {
    says "have a smith they knew temper their weapon"
    for "upgrade-weapon"
    min-minutes 60
    consider "weapon-upgrade-possible" gate=#true
    consider "upgrade-materials-ready" gate=#true
    consider "known-smith" gate=#true
    step "travel" selector="best-known-smith-location"
    step "propose" selector="best-known-smith" argument="commission"
    step "attend" selector="pending-commission"
}
```

- **Steps** are a verb or instant act (the registered operators, §7), an `attend`, or a
  subgoal (`step "level-up" kind="subgoal"`; one level of subgoal only, no deep
  recursion). A method expands to at most 8 steps once subgoals are expanded; Cardinal
  checks the count.
- **Parameters** come from **selectors**: named Rust functions over the agent's view (e.g.
  `best-known-smith`, `nearest-safe-town`) that read beliefs, never truth. `argument` names the kind of act
  or proposal (`commission`, `party-invite`, `sell-fact`, `potion`, `armor`...).
- **Binding** happens when a step starts (late binding), so a plan adapts to
  new information without being thrown away. Child-method pending steps capture
  their own `goal` and `target`; repetition retains that same child goal and
  target when bound. Subgoal conditions therefore use the child's completion
  threshold rather than the parent intention's target, including after replay.
  The first executable travel step must have a held route before a method is
  adopted; knowing the destination alone is insufficient. Later travel remains
  pending so intervening exploration can supply missing routes.
- **Repetition**: an action step may carry `until="…"`, a registered
  subjective condition. It binds as protocol `BoundStep::Repeat { action,
  until, goal, target }`, with `until` stored as `a2_base::Condition`.
  After each completed episode, the next decision evaluates the
  condition against the refreshed subjective view: advance when true; otherwise
  repeat the action. Repetition never reads world truth and survives emergency
  recovery and snapshot/replay. Instant acts, attendance macros and subgoals
  cannot carry `until`. A repeated hunt resumes at its previous bound travel
  destination after a recovery detour; recovery never silently changes the
  hunting ground. Cardinal rejects unknown or inadmissible conditions
  rather than accepting an unevaluated string.
- **`attend(commitment)`** is a built-in step macro, not a verb: travel to the commitment's location (if not
  there), then `wait` until the player's obligations in it are terminal or the window closes. Exchanges,
  payments and returns execute automatically on co-location; an `Upgrade` obligation is met by the smith's own
  `upgrade` action. Following a proposal or raid announcement, it binds that exact agreement (a raid
  announcement matches organizer, boss, location and advertised window; an unrelated invitation cannot satisfy
  raid attendance). Missing evidence leaves the step pending until ordinary bounded failure and replanning.
- **`min-minutes`** is the minimum time an intention using this method is
  protected from voluntary re-selection (failures and emergencies still break
  it). Every method in the pack uses 60.

Training methods select `best-training-zone` from known danger beliefs and route knowledge, checking the
authored danger-to-XP table (`xp-danger` in `tuning.kdl`) against the agent's level and visible party maximum. A zone with
zero expected training XP is inadmissible for training (a cash hunt there can still be worthwhile), and a
bound training hunt replans when its subjective XP share becomes zero. With no rewarding training source,
Level Up and boss preparation can travel to and explore an admissible frontier, and Discover may use one
Level Up subgoal first when the frontier needs more training; ordinary risk gates still apply. Information
purchases require a missing relevant fact and affordable payment; the requested key must be advertised in the
buyer's inbox or come from a remembered Told/Guide source that is presently local (knowing someone's
occupation or a location's existence does not prove stock). Stored tavern plans select a local session that
has not elapsed and wait within the maximum episode duration when the next one is farther away.

Level Up and Clear Boss have optional two-step armor-preparation methods:
travel to a known supplier, then buy armor. Suppliers come from visible local
quotes or confident price beliefs with known routes. A purchase must fit
uncommitted col and offer strictly greater base defense than the best owned or
equipped armor; ordinary training remains available when funds are insufficient.
Owned armor selection ranks base defense, including legal zero-durability armor,
then ascending item ID. Equipping armor does not skip weapon repair.

Armor is worn in five independent slots (head, torso, arms, legs, shield). A person
equips the best working owned piece for each slot and, while other work continues, can
buy one affordable missing piece from a vendor here. Living costs, the selected
episode's fee, queued payments and any shared date or wedding fee accepted in that turn
keep their share of the purse first; when the selected step's fee cannot be observed,
the optional purchase waits.

Working owned weapons are compared by actual base attack plus per-plus attack against the worn weapon's
effective contribution (halved when broken), so a stronger quest reward can replace a starting weapon at the
same upgrade level. Both equipment paths use the shared Buy/Equip acts.

An accepted upgrade obligation becomes ready only with actual weapon custody,
the next-plus recipe materials and slotted Smithing. The smith travels through
known routes to a safe workshop and performs the shared upgrade before
returning to the original agreed meeting. Handover and return retain that
meeting even if it is unsafe. A follower can leave for preferred ready own work
in the same town; a compatible advertised workshop trip may keep the party.
The keep-versus-alternative decision still applies.

Material gathering targets the first missing kind in the next recipe, requiring
a positive, sufficiently confident held `zone-material` fact, an acceptable
subjective risk and a known route. `upgrade-material-source-unavailable` also covers known sources that are
unreachable or too risky. With no feasible matching source, the authored
`find-upgrade-material-source` method travels to an admissible frontier and explores; unrelated
hunting is not treated as progress toward the missing material.

Boss-room scouting additionally requires the raid-readiness level (the standing boss's authored
`raid-min-level` in its floor's `boss.kdl`); under-level
preparation uses training and frontier discovery. Party training proposes an invite, attends that exact
agreement, then travels and hunts; refusal, expiry or break counts as a plan failure, delivery alone does not
complete it. An organizer must know a complete route to the boss room before announcing a raid; knowing the
destination alone is not enough, and missing routes leave frontier discovery available instead.

A formed raid's member can choose `continue-formed-raid` for
Clear Boss without creating another meeting or sign-up. Its gate uses the actor's
own raid membership and readiness level; travel targets that raid's designated boss
through known routes. Existing utility comparisons, protection and recovery
still apply. Boss-fight planning uses the authored fight duration bounded by the
maximum episode length (`max-episode-minutes`, 360).
For a follower with an existing Clear Boss goal, an advertised first hop along
its known route to the raid's boss, or a fight at that known room, contributes
that goal's priority to the value of staying. Unknown routes, detours and
waiting add no goal benefit. Stronger alternatives and the existing health,
risk, level and commitment safeguards can still cause departure.

The knowledge methods (`sell-facts`, `offer-facts-at-tavern`) go to a tavern, may introduce the actor and
hang out, then propose a paid fact exchange and attend it; they require valuable held information, and
meeting customers alone does not complete a sale.

## 7. Considerations (utility)

A consideration is `input → curve → weighted score` (`considerations.kdl`,
`considerations-crafting.kdl` and beside the rules that use them; curves in `tuning.kdl`):

```kdl
consideration "risk-fits" {
    says "how the danger they expected of the hunting ground sat with the risk they will bear"
    input "believed-zone-danger-minus-risk-tolerance"
    curve "risk-acceptance"     // points (-300, 1000) (0, 800) (200, 100) (400, 0)
    weight 900
}
```

- **Inputs** are named Rust functions over the agent's view returning `i32`. An
  input may take one typed argument (a trait, skill, location or career), written with
  `argument`. `says` is how a reader meets the consideration in a reason; nothing
  decides on it.
- A method's score is `goal.priority + Σ weight × curve(input) / 1000`. A career's score
  is the same sum from zero; an offer storylet's from its `weight`.
- A consideration marked `gate=#true` on a method, career or storylet vetoes it when
  its curve returns 0 (e.g. "knows a smith").
- Every scored term is kept as a reason (`ReasonRef::Consideration`, contribution); the top three
  by magnitude become the **reason codes** of the chosen intention.

The registered names are the lists in `crates/content/src/registry.rs` (from the name
enums in `crates/content/src/runtime.rs`). The simulation implements every name, and
Cardinal refuses a pack that uses any other.

### Inputs

Grouped by what they read; `Input` in `crates/content/src/runtime.rs` is the complete list.

Self: `level`, `hp-fraction`, `fatigue`, `wallet`, `weapon-plus`,
`weapon-durability`, `weapon-upgrade-possible`, `proficiency(skill)`, `slot-switch-cost(skill)`,
`can-slot(skill)`, `days-in-career`, `trait(t)`.
For an unknown unsafe destination, risk starts with the lowest positive
high-confidence wilderness danger belief, or the player's own level if none
exists. It adds the content-authored uncertainty curve evaluated at the known
route's travel duration (`uncertainty-danger-by-travel-minutes`). A safe origin's zero danger never becomes the
wilderness baseline; no remote encounter truth enters this estimate. Reliable positive remembered routes
keep both endpoint locations known, including a safe waypoint after returning
home. `friend-to-accompany` selects an actual friend; it has no stranger
fallback, while party recruitment can select local players.

Labyrinth risk also adds `dungeon-caution-by-companions`: two danger levels
alone, one with one credible perceived active companion, none with two or more.
The recruitment information input asks whether locally recruitable company
could make a wanted frontier safe under this same subjective risk model. It
does not credit invitations as company for actual travel or exploration.
Discover and ClearBoss can invite, attend the exact response, recruit again if
needed, then travel and explore. Already-terminal attendance receipts advance
without another wait episode. Followers value shared dungeon scouting that
advances their own goals, subject to ordinary health, obligation and risk checks.

Beliefs: zone, training and frontier danger against risk tolerance, `knows-location(l)`, `knows-npc-smith`,
`known-smith-count`, `unsold-valuable-facts`, information gain of a frontier or known zone (and of one
recruitable company could make safe), whether a new training zone or frontier training is needed,
`boss-pattern-confidence`, `boss-navigation-needed`, armor and weapon availability and gain, upgrade
material deficit and source availability. Work and trade: `can-make`, `craft-material-needed`,
`craft-supplies-known`, `has-wares`, `stock-dearer-elsewhere`, `fishing-water-known`,
`named-fish-within-reach`, `catch-buyer-known`, `catch-for-buyer`, `unsearched-place-known`, `stalking-ground-known`.
Raids: `raid-level-gap`, `raid-level-ready`, `formed-raid-member`, `guild-raid-resolve`.
Social: `trust`, `affinity`, `known-reliability` (of the best known smith, else a friend),
`friends-in-occupation(o)`, `party-size`. Commitments: `minutes-until-next-obligation`, `obligation-value`.
Shocks: `days-since-witnessed-death`, `days-since-betrayal`.

### Selectors, conditions, operators

The registered names are in `crates/content/src/registry.rs`: selectors (locations such as
`best-hunting-zone`, `best-training-zone`, `nearest-safe-town`, `tavern`, `frontier-target`, `boss-room`;
players such as `best-known-smith`, `fact-buyers`, `party-candidates`; and `pending-commission`,
`guide-content`, `upgrade-price-estimate`), conditions for `until` and `abandon-if`, and step
operators (the verbs plus `attend`, a macro and not a verb;
[content-cardinal.md §3](content-cardinal.md#3-the-verb-set-mvp)).

## 8. Intentions

An intention as the mind holds it (`IntentionStatus`) names the goal slot it serves and the
method; holds the bound `steps` (`BoundStep`: `Action`, `Repeat`, `Act`, `Attend`, or `Pending` for a step
not yet bound) and the current `step`; and records `last_step_at`, the `utility` of the method at the last
review, `started`, `protected_until` (`started + min-minutes`), a `failures` count and the top three
`reasons`. Its `assumptions` are up to four beliefs the plan relies on, each held at confidence at
least `assumption-confidence` (500): the boss pattern when a boss fight is planned, and
`location-exists` and `zone-danger` of travel targets. A target the person has stood in is on
their map and is no assumption: only a place they have heard of can turn out not to be there.
What they know of the person a proposal is for is on the relationship and is no belief either.

Obligations are not intentions. A due commitment is handled in the decision (§9) and the
intention resumes afterwards.

### When an agent reconsiders

The review runs at every wake, before the decision.

1. **Step failed** (`apply` or a resolver returned a `Failure`, or a proposal step went unanswered or refused). Count a failure
   on the goal, drop the intention, then replan.
2. **Assumption broken.** When a belief in `assumptions` changes value or drops
   below the confidence threshold, a consideration gate no longer holds, or the planned
   training zone gives no XP share, the intention is dropped. Example: the
   agent hears the smith it is walking toward has died.
3. **Method completed.** All steps are done: replan, or renew (below).
4. **Goal completed or abandoned.**
5. **Career changed** at the daily review.
6. **Voluntary**: only after `protected_until`, and only if the best alternative
   method scores more than the current intention's score plus the **inertia margin**
   (`method-margin`, 100).

An emergency does not end the intention (§5).

An accepted unfinished quest preserves its return and turn-in work when leveling
would otherwise complete the current goal. Its method still competes with other
purposes after the protection deadline and inertia margin permit reconsideration;
choosing another method leaves the quest accepted. Discovery plans retain their
remaining exploration when arriving at a waypoint completes the known-place count.

Boss-route scouting requires a remaining subjective navigation need. Its target
is the member's own raid boss, or the first boss they believe still stands.
Being in that room, or knowing a usable route from current perceptions, map or
beliefs, satisfies the need. Route fares and restrictions remain part of usability.
Independent discovery keeps its own information-gain consideration.

When a method cycle ends but its goal remains unfinished, the same method may
renew its steps if its consideration gates and assumptions remain valid and
its first executable step is feasible. Renewal refreshes bindings and
assumptions while preserving `started` and `protected_until`; it grants no new
protection window. Ordinary alternatives can still replace it by the usual
margin once protection expires. A retained refusal blocks the identical
proposal to that peer until its actual window ends; a different purpose or
partner can still bind. After the exact record is evicted, a refusal memory
provides only a bounded peer pause from its actual response timestamp, using
the maximum episode duration. Real goal completion, failure or broken
assumptions ends that intention identity.

Otherwise the agent takes the next step. This is the whole anti-thrash
mechanism: persistence is the default and has to be beaten, with the reason
recorded.

## 9. The decision procedure (one wake)

```
at each wake, for a heuristic player (an external player gets only the daily review):
  daily review (once per day): day mark, wealth and drift, belief and relationship decay,
    observe the place's facts and own skills
  review: career (daily), goals, intention, as in §4, §5, §8
  decide(view):
    1. Policy: derive potion and retreat thresholds, tavern talk and share mode from
       traits, and lodging from daily life; set it when it differs. Fight mode and
       encounter policy are left as they are.
    2. Leave the party or raid if its next action conflicts with an obligation, the
       player's risk, level or health, or a soured relationship. Slot the career's skill.
       Equip a better owned weapon.
    3. A nerve break's required response (collapse, wandering) or urgent tending of a
       bleed, an infection or an open wound takes the episode.
    4. With no working weapon at all: buy the cheapest affordable one here, travel to a known
       vendor that sells one, or wait at the agreed meeting for a weapon out on commission.
    5. A party or raid follower waits: the leader decides the group's action. It still
       sees to itself in passing and takes its own plan's instant acts.
    6. Emergency or needed rest? → Recover routine (does not replace the intention)
    7. Obligations: for each accepted or active commitment whose window opens within
       travel time (plus the current step's length); commissioned work already in hand first
         keep = keep_score(c)            // §11
         alt  = the current intention's utility
         if keep ≥ alt → attend (or do the work, for a smith's commission)
         else if the window has not opened → withdraw act (smaller penalty)
         else → let it lapse (broken at deadline)
    8. Body care, weapon repair (§5), daily life, quest turn-in
    9. Next step of the intention (acts first, then the one action); with none, wait for
       the next tavern session or wait out an episode
   10. Offers (social policy, §10)
   11. Finish: a reply act for each proposal in arrival order (§11), band and renown acts,
       armor, packing for the road. Return Turn { acts, action }, at most 32 acts:
       planned acts, replies, then at most two optional offers
```

Daily life (`crates/agent/src/agent/life/`) offers scored candidates (lights, making, the
larder, fishing, game, home, leisure, remedies and treatment, courtship), chosen in a fixed order
within the purse not already committed this turn. At step 8 it may choose the turn's
action; elsewhere (resting, following) it adds only instant acts in passing.

A proposal reply that accepts a party or meeting invitation turns the turn's action into a wait,
so a joiner does not start work the party will not share. Information that arrives with
a message or a trade updates beliefs in the world ([knowledge-and-social.md §3](knowledge-and-social.md#3-beliefs)), not in
the decision.

A full pack's unloading trip selects a known reachable place that can accept its
spare goods: a bulk market with a vendor, a vendor for unused ingredients, or the
person's own home with room for a whole carried lot. It continues through safe
intermediate stops that cannot unload that load. Preparation also recognizes a
held wilderness journey whose first hop is safe, including return to the prior
destination of an active exploration, hunt, forage or fishing step. The capable
endpoint sells or stows goods before that journey resumes. When the current
place can accept the load, an equally fast hub trip does not take it elsewhere.
Unrelated safe trips do not ask
for wilderness preparation; party followers and formed raids keep their existing
group constraints.

## 10. Social policy (opportunistic acts)

Step 10 evaluates **offer storylets** ([STORYLETS.md](STORYLETS.md)): authored
social situations matched against the agent's own view, each casting its roles
from beliefs and perception and producing a `propose`, `tell` or `announce-raid` act. Every
matching offer is a candidate act scored by its storylet weight plus its considerations; the best
ones scoring at least `offer-threshold` (200) are added to the turn, at most two, with
ascending IDs only as the final tie-break. The
human sees the same matches as suggestions. Optional offers
respect resources already selected in the turn as well as existing promises.
Material reservations are the maximum of the owner's next upgrade recipe and
the aggregate pending material transfers plus pending commission work recipes.
Proposed, accepted and active transfers reserve goods; accepted and active work
reserve its recipe. Own accepted/active pending `Give` duties also reserve
their actual col for routine purchases, services and optional commercial offers;
multiple same-turn purchases share the remaining budget. Proposed or terminal
duties do not reserve cash. This is planning rather than escrow: urgent quoted
inn recovery can spend that wallet and legitimately preempt payment.
Chosen commission items, materials and payment cannot be
promised again by an optional same-turn offer. The commission's implicit unique
weapon is reserved against another commission as well as an explicit item
transfer.
A player whose unavailable equipped weapon is awaiting another participant's
pending commission return first travels by a known route to the agreed meeting,
then waits within the episode/window limit when no usable owned replacement or
affordable local supply exists. An unknown route receives no truth fallback.
The terminal commission releases that wait.

An optional party invitation is an offer to be found here: it is not made in a turn
whose action is travel, since whoever accepts waits where they were asked
([DECISIONS.md](DECISIONS.md) D71). Party invitation willingness is in [knowledge-and-social.md §10](knowledge-and-social.md#10-parties-and-raids).

Service occupation announcements use ordinary Tell acts to local recipients
outside the speaker's own party, ordered by the speaker's familiarity (absent
edge means zero) and then player ID. They do not inspect recipients' minds or
maintain an introduction ledger.

The pack's offer storylets are in `storylets.kdl`, described in
[STORYLETS.md §2](STORYLETS.md#2-anatomy). Adding a social initiative is authoring when it
reuses a registered offer kind, and an engine change when it needs a new act shape.

Most social contact happens through the `hang-out` verb at taverns. In each tavern
conversation a speaker passes at most `gossip-facts` (2 in the pack) held facts, ranked by
topic and filtered by their share mode, and the share-a-discovery offer shares at most as
many; zero turns both off. Explicit Tell, occupation introductions and paid knowledge
transfers are separate
([knowledge-and-social.md §4](knowledge-and-social.md#4-gossip)).

## 11. Evaluating proposals and keeping promises

### Responding to a proposal

```
accept_score = value(proposal)                           // by proposal kind
             + trust(sender)                              // direct edge, else the reputation belief
             + affinity(sender)
             − risk(proposal)
             − conflict(proposal)
             + Σ terms                                    // each recorded as a reason
accept if accept_score ≥ proposal-threshold (400)
```

`value` is, by kind: the exchange surplus (curve `proposal-exchange-surplus`) for an exchange; the
payment for a commission or escort; the amount for a pay; the player's own sociability for a friend,
party invitation or meeting; the player's own ambition for a raid sign-up. A
local party invitation also gains the recipient's own Discover/ClearBoss priority,
bounded by 1000, when company helps a solitude-blocked dungeon frontier.
`risk` is the destination's
danger above the player's level times 100 for an escort, `1000 − boldness` for a raid sign-up, 1000 for a
commission without Smithing slotted, and enough to force a refusal for a party invitation while already
grouped or a friendship already held. Selling the sole equipped weapon also
adds the priority of the gear-dependent goals (level, weapon plus, proficiency, boss) it would lose to the
opportunity cost; enough compensation can still make the sale worthwhile. `conflict`
refuses a meeting place the player has no route to. Terms are a negative term for each
remembered broken promise or betrayal by the sender, and for commercial proposals a term from
greed (`proposal-commercial-by-greed`).

The terms are recorded as reason codes on the reply. A refusal whose top reason
is a memory of a broken commitment is exactly the "Bob refuses Alice" chain from
the vision, and worldlab can show it (`worldlab why`).

### Keeping a commitment

```
keep_score = obligation-base (1500)
           + obligation-loyalty-weight (500) × loyalty / 1000
           + obligation-relationship-weight (300) × (trust + affinity toward the counterparty) / 1000
alt_score  = utility of the current intention
```

A commitment is due when its window opens within the travel time to it plus the length of the
current step, and has not closed. When due, the player attends if `keep_score ≥ alt_score`. Otherwise it
withdraws if the window has not opened yet; after that the obligation lapses and is broken at the deadline.
A greedy, low-loyalty agent with a lucrative
alternative and weak ties will flake; a loyal one with friends in the party will
show up even when it is costly. Withdrawing before the window opens is a
separate, cheaper failure (smaller trust penalty) and agents prefer it when they
see the conflict early. Counterparties' rules are in
[knowledge-and-social.md §7](knowledge-and-social.md#7-relationships). A group member weighs
leaving against the same loyalty and relationship terms plus `method-margin` and, for a raid
heading to its boss, the Clear Boss priority.

## 12. Reason codes

A `Reason` is a weight and a reference: a consideration, a belief, a memory of a player (`Memory { about,
slot }`), a commitment, an event (a shock, a death), a trait, a condition the person carries, or how well
the proposer put a proposal (`Appeal`). The top three by absolute weight are stored on
every intention. A chronicle entry carries reasons in two ways only. A kind that declares `decided-by` is a
scored decision, and its entry takes the deciding person's current intention reasons unless its writer supplies
others (career changes, goal adoption, achievement and abandonment, refusals, and the like). Any other kind
records explicit evidence that its resolver names and nothing else: a theft records the light-fingered or evil
nature behind it, a challenge the vanity and the grudge, an affair the temperament for and against and the
sourest memory of the spouse, a friendship or confidence the sociability and warmest memory, a lent, returned
or sold book its agreement, a career change the event that put the person in the career left, an offered bribe the
belief of the deed it would bury, a taken or refused bribe greed for it, the natures that will not sell, what the
witness remembers of the briber on either side and the sum against the going price on the deed's belief (a
statement they already hold true cannot be bought), a refused public challenge boldness and the name the
challenger has with the refuser, and a plan nobody came to the plan the absentee was on instead, set against the
company they like. These weights are for or against the act the event records, except that those of an answer to
an offer are for or against taking it up, so a refusal is what weighed negative. An act the plan
did not choose never inherits the plan, so a kind with no evidence has no reasons. That is what makes
`worldlab why` possible without a replay. The full scoring of a decision (every career and method candidate,
proposal and obligation) is regenerated from the observation on demand and stored nowhere (`worldlab trace`).

The telling pack reads reasons through a **frame** declared for every chronicle kind (`frame=` on the kind's
sentence; Cardinal refuses a kind with none): `chose` (the actor's scored decision, or the adoption of a plan),
`acted` (an act from a rule or a daily-life candidate, explained only by the evidence its resolver recorded),
`answered` (a reply to a proposal or demand, explained by the memories and appeal behind it and for a broken word
by what keeping it scored against the best other course), `reacted` (a response to an earlier event, explained by
that event and what the two had been to each other), `befell` (told as circumstance and never as a reason) and
`settled` (a rule's consequence, told by the condition it counted). `a2_analysis::motive` assembles from them a
digest of two to four sentences: trigger, want, alternatives, opportunity, consequence, in that order, at most
four sentences and 75 words, none over 28, at most three other people named; over budget it gives up
alternatives, opportunity, consequence, trigger and want, in that order. A part with nothing recorded behind it is
left out, and an event nothing explains has no digest and no why link. Each sentence is a template of the telling
pack (`motive.kdl`: `want-trait-<trait>`, `want-memory-<memory>-<side>`, `want-belief-<fact>`, `motive-tie-<bond>`,
`settled-<kind>`, `alt-*`) and says whether it was *recorded* or *worked out again* (read from a replayed decision or
from the state the run ended in).

## 13. Anti-flatness metrics

Each player carries passive counters no controller reads (`cognition_metrics.rs`); `worldlab` reports them
([worldlab.md](worldlab.md)). Targets: voluntary intention switches under 3 per player-day; over 60% of waking
time on an intention aligned with the career; median completed intention above 4 sim-hours; at least 5
careers held; 0.3 to 1.5 career changes per agent per 30 days (fewer is static, more is thrash); high
method-sequence diversity (flag it if 80% of agents share one 5-gram of methods). Metric names are in
`crates/analysis/src/metrics.rs`.

Waking time counts everything but rest; recovery, waiting and social episodes count.

## Renown in decisions

Names are reckoned from the deciding person's deed beliefs with
`a2_model::renown::name`. Proposal acceptance cites the actual deed facts as reasons;
smith, supplier and invitation selection and raid distrust use held standing.
Luck beliefs can draw someone into a party. `SelfStatus.fame_rung` and its local
Registry projection describe what the interface showed them. Karma and true Fame
are absent from both owned observations and borrowed views.

## Bands

At the end of a decision, a person with enough regard for someone visibly here may
offer band membership, one offer at a time. Leaders recruit up to the band bound.
A visible band excludes a candidate already committed elsewhere. Costs are weighed
from the actor's own unpaid share and reserve; dissatisfaction uses their held tie
to the leader. A member at the band's address delivers loot carried for its store
through `group-stow`. Membership proposals use the ordinary sociability, trust,
affinity and refusal-memory calculation, and an existing member refuses one.
Every check uses the subjective view and every mutation is a shared act.

## Nerve

A person's own view includes their current and highest nerve level, armed levels,
held and broken tests, graded marks, losses being mourned, support availability,
active incapacity intervals and their light's expiry ([STRESS.md](STRESS.md)). Other
people reveal only an appearance band and a request to turn back.
Native agents and external controllers use the same `Confide`, `KeepWake`, `Light`
and `AskTurnBack` verbs. Native relief, lights, return travel and mark-sensitive
proposal scores read only that view and known routes. Proposal reasons retain
trait references so a lasting mark's change in value can be inspected in `why`.

Combat collaboration reads only the actor's own bonds and retained same-side fight
counts. The bridge supplies armed nerve thresholds and weighted fight entries; a
combat break constrains what the fighter can do through the ordinary decision and
flight paths. Native and owned relationship views expose the same fight count.

## Guilds

Native guild choices read the same subjective group terms as an external controller. Leaders register, delegate and choose from authored works and standards; members weigh their own standing, answer orders, share claims and vote. Private backing uses reserved references, so political pledges cannot displace ordinary work. An aim weights personal goals and makes no decision for the guild.

Guild compliance weighs procedural legitimacy, material dependency, coercion and a
personally known reachable outside bed independently of liking. Accepted known backing
commitments can enable participation; unseen promises cannot. An outside option removes
the modeled housing dependency without editing temperament. These terms are bounded in
the existing planner and charter system; they are not a general theory of personality,
social identity or all economic opportunities.

## Crime and player violence

The native controller uses subjective deed testimony, physically visible marks and the local Registry board. It cannot read the crime ledger, hidden karma, another person's purse or their private beliefs. Theft requests are amounts or goods visibly available, and innate light-fingered or evil natures admit those choices. Own successful attempts and local accusations prevent repeated submissions. A publicly named accuser can be offered a bribe; unposted witnesses are not discovered through world state. Selfless and vain recipients reject bought testimony even when friendship would otherwise make a proposal attractive. Marked people see closed town services and choose a shown exit; their own company can still tend them. Selfless people include injured strangers in urgent treatment and feel strain when walking past visible grave trouble.

Duels require explicit consent. Refusing a much stronger perceived opponent costs no name. An attack enters native consideration only from held immediate defence, a remembered friend's killing at extremity, a known bounty or an innate evil opportunity. The resolver checks the requested situation separately. A claimed attack cannot grant the system's defence exemption without the corresponding actual harm. Guild orders are specific accepted obligations shown to their recipient.

## Reliability in proposals

Information offers combine integrity with information reliability. Practical
exchange, commission and lesson proposals additionally use craft/trade reliability;
time-bound practical proposals use retained promise reliability. Affection remains
a separate term. Routine counts summarize history without inventing a particular
receipt. Confiding and equally priced medical offers prefer care reliability and
existing personal regard before numeric identity. Medical eligibility still uses
actual offered qualifications. Gossip partner and initiator priorities share keyed
jitter; final ties remain ascending IDs.

## Taverns

Each town's tavern is a house with a character: its name, look, dish and drink are the
town's in content (`town.kdl`); what a run makes of it is kept by the world
(`crates/sim/src/life/tavern.rs`), one `Tavern` to a town.

- **A keeper.** Nobody keeps a house at first. Someone who lives in the town, is sociable
  (`keep-sociability`, 650) and holds `keep-reserve-weeks` (3) of its rent beside the
  days of bed and board they keep back takes it on with `keep-tavern`, paying the town the
  week's rent: `tavern-rent-nights` (10) nights of the town's bunk. Each week the keeper
  pays again or loses the house (`tavern-lost`); a week whose takings fell short of the
  rent is counted, and a keeper `keep-loss-weeks` (2) short weeks in a row gives the house
  up (`leave-tavern`, `tavern-given-up`). A keeper's death ends the keeping.
- **Its crowd and its standing.** When a session ends, everyone who sat in it counts an
  evening among the house's regulars (`tavern-regulars`, 8, kept; one evening a day), and
  the evening moves the house's standing (per mille, from `tavern-standing-start`, 400)
  a `tavern-standing-weight` (200 per mille) share of the way toward what it was:
  `tavern-standing-patron` (60) for each patron and `tavern-standing-keeper` (200) when
  the keeper sat in. Whoever was there sees how it stands: a `tavern-standing` belief,
  which everyone in the town also sees each day and which travels by gossip.
- **Patrons favour a house by its name.** The `tavern` selector picks the known tavern
  whose travel minutes, less `tavern-walk-per-standing` (10) minutes for each hundred of
  standing the person believes it has above an unknown house's, are fewest: an evening at
  a house that stood well draws them further, one that stood badly sends them elsewhere.
- **Rooms.** A tavern with `rooms` is the town's inn. While its keeper is in the town, the
  price of each inn bed paid there, up to its rooms a night, goes to the keeper instead of
  the town (the keeper's takings); beyond its rooms, or with its keeper away, the town's
  lodging takes it as before. Inn rest and recovery are unchanged.
- **Tabs and credit.** A keeper says whom they let run a tab (`tavern-credit`): the
  regulars of `tavern-regular-evenings` (3) evenings or more whom they know and have not
  been let down by (a tie that is not distrust, a promise record that is not bad, no
  memory of a broken word), at most `tab-patrons` (4). One of them, in the town for the
  evening without a home there and short of a bunk and the day's board, has the shortfall
  stood them (`run-tab`, up to `tab-nights` (2) nights of the bunk, one tab at a time,
  only while the keeper is in the town). The debt is an ordinary `pay` agreement from the
  debtor to the keeper at the house, owed from the next morning for `tab-days` (7). Until
  that morning it holds none of the debtor's purse back, so the col stood pays tonight's bed
  (any other accepted payment holds its col back from acceptance). It is
  paid whenever the two stand in the town together with the col, and the debtor goes back
  to pay it only with the col in hand and its last day within a day of the road there. A
  tab not paid by then is a broken promise: soft (`insufficient-col`: the keeper holds
  their word as worth less, and they carry the debt's strain) or, for someone who had the
  col and stayed away, hard (betrayal, the keeper's memory of it, the broken-word deed).
  Either way the keeper stops letting them run one.
- **House events.** A kept house holds a night at its evening session (the first that
  begins from `evening-from`): cards and dice on the first day of the week, a song night
  on the third, a quiz night on the fifth, a storytelling night on the seventh, and on a
  feast day the feast-day gathering (`house-night` and `gathering` in
  `pastime-tastes.kdl`). It is held only if the keeper sits in on the session; then
  everyone else in the room pays the pastime's fee to the keeper if they can, has the
  session's length of the pastime (ease, mood, the way of life it earns) in the company
  of anyone warm to them there, and the evening counts `tavern-standing-event` (250)
  more toward the house's standing (`house-event-held`). The song night, quiz night,
  storytelling night and feast-day gathering are pastimes had only so (`needs
  "house-event"`). A keeper in the town sits in on a night from the hour before it, weighed
  as a day's work (`work-urge`); anyone else in the town finds a night among what leisure
  offers there from the hour before it, valued like any pastime, so the ways of life
  earned at earlier nights draw them back to the next.
- **Guild and neutral taverns.** A keeper who belongs to a guild (level 1 or more) and
  is loyal (`keep-guild-loyalty`, 600) gives the house to it (`tavern-guild`,
  `tavern-given-to-guild`); any other keeper keeps or makes it neutral ground
  (`tavern-made-neutral`). A house is a guild's only while its keeper belongs to that
  guild. A guild's house turns away from its sessions (`hang-out` fails
  `not-allowed-here`) whoever belongs to a guild at feud with it, either way round; a
  house of no guild turns nobody away, and when two members of guilds at feud talk at one
  of its sessions they have met on neutral ground (`met-on-neutral-ground`). Whose a
  house is shows as `here.life.tavern.guild` and travels as the `tavern-guild` belief
  (seen by anyone in the town; seeing a house of no guild forgets it); the `tavern`
  selector passes over a house believed to be a guild's their own guild is at feud with,
  and nobody sits in at a house that turns them away.
