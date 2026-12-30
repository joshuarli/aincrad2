# Agents: cognition

How a heuristic agent decides: temperament, skills, career, goals, methods, considerations, intentions, the
per-wake decision procedure, social policy, proposal evaluation, reason codes and the metrics that watch for
flat lives. Reactive agents fail here, so the model is built around things that persist: a career, a few goals,
a committed plan, obligations and memories. Code: `crates/agent/src/agent.rs` and `crates/agent/src/agent/`
(daily life in `agent/life/`), `crates/sim/src/storylet.rs`. Content: `content/rules/world/` (`traits`, `drift`,
`skills`, `careers*`, `goals`, `methods*`, `considerations*`, `storylets`, `tuning`, `population`);
application-wide scoring weights are in `crates/base/src/calibration.rs` (`agent_scoring`, `world_physics`). A
native decision borrows the player's subjective `AgentView`; external controllers receive the same fields in an
owned `a2_protocol::Observation` ([protocol.md §2](protocol.md)). Decision code never reads the world. Lists the
content owns (goals, methods, considerations, career weights, drift amounts, thresholds) are not restated here.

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
| Traits | almost never (bounded drift on shocks) | content-defined drift rules, `trait-drift-limit` cap |
| Career | every few days at most | hysteresis margin + reviews-in-a-row requirement |
| Goals | daily review or on completion/failure | abandonment conditions, failure counts |
| Intention | when a step fails, an assumption breaks, or something clearly better appears | inertia margin, minimum duration, assumption tracking |

The heuristic agent and every external controller go through the same `Turn` type; this document describes the
heuristic one. Fights are resolved by the battle engine, not by a decision: an agent chooses where to hunt, for
how long and with whom, and its `Policy` carries the potion and retreat thresholds the fight uses
([BATTLE.md §9](BATTLE.md#9-the-world-boundary)).

## 2. Traits

Seven temperament axes (`trait` with `family "temperament"` in `traits.kdl`). Each is a `Permille` base plus a
`Signed` drift capped at `trait-drift-limit`; effective value is `clamp(base + drift)`. Players hold traits by
ID; considerations name a trait as their argument. Engine rules look a trait up by name (`TraitName` in
`crates/content/src/runtime.rs`); a named trait the pack does not declare reads as 0. Base values are drawn at
spawn from per-population triangular ranges (`population.kdl`).

Traits of the other families (gifts, flaws, fears, weapon aptitudes, knacks, appetites, keepings) and the
innate natures (`evil`, `selfless`, `vain`, `light-fingered`) come from the character sheet dealt at spawn
(`crates/sim/src/sheet.rs`, `sheet-budget`); lifestyle traits are earned ([WHIMSY.md](WHIMSY.md)). They act
mostly through stat modifiers.

| Trait | Low / high | What reads it |
|---|---|---|
| **boldness** | timid / reckless | zone risk tolerance (`risk-levels-by-boldness`); `Policy` potion and retreat thresholds (`policy-*-by-boldness`); raid sign-up risk; `bold`, `timid` |
| **ambition** | content / driven | raid sign-up value; `ambitious` (Frontliner, `organize-raid`, `continue-formed-raid`); envy at losing the last attack on a boss |
| **curiosity** | routine / explorer | `curious` (Scout, Broker, exploration and quest methods); an angler's search for water; the third slot (Searching); critics |
| **sociability** | loner / social | tavern conversation capacity (`policy-talk-by-sociability`); value of a friend, party or meeting proposal; `social`, `smith-independence` |
| **loyalty** | fickle / steadfast | a commitment's keep score; staying in a group; trust gained and decay; `loyal` (Townie), friendship offers |
| **greed** | generous / grasping | how freely facts are shared (`policy-share-by-greed`); motivation for commercial proposals; what a fact costs its seller; `greedy`, `smith-motivation`, `smith-interest` |
| **longing** | at home here / longs for outside | homesickness (`homesick` in `leisure.kdl`); `longs-for-outside` (Frontliner), `at-home-here` (the settled careers); pastime tastes |

Each craft career (and Medic) is gated on one axis at the `specialist-interest` curve and kept at the work by
it: Smith greed, Tailor loyalty, Carpenter curiosity, Cook sociability, Brewer longing, Medic loyalty.

### Drift

Drift is how "became cautious after his friend died" happens without a script. A `drift` rule in content
(`drift.kdl`, plus `bereaved`, `housed` and `household` in `leisure.kdl`) moves named axes by fixed amounts; the
engine applies a rule by name:

| Rule | Applied when |
|---|---|
| `party-member-died` | a party member died in the same episode (each survivor) |
| `narrow-survival` | survived an episode below `narrow-survival-hp-threshold`; needs fresh damage in that episode, so waiting while wounded does not repeat it |
| `clear-participation` | took part in the clear of a floor boss (not a field boss), at once |
| `betrayed` | a counterparty broke an accepted commitment for a non-physical reason (contradictory information alone changes accuracy reliability, not this) |
| `saved` | was rescued in a fight |
| `wealth-loss` | the wallet fell to `wealth-loss-threshold` of the oldest of seven daily samples (positive baseline, exact integer cross-product); fires once on crossing, and recovery or a new baseline clears the latch |
| `bereaved` | began grieving a known death |
| `housed`, `household` | a week begins with a home, or with others under the same roof |

Other drift is applied at the next daily review. Each trait keeps seven daily buckets of effective signed
change after clamping; a `trait-drift` event records a crossing where the absolute seven-day sum exceeds
`trait-drift-significance`, and can cross again only after falling back to or below it. A shock that cannot move
an already clamped trait creates no beat. Daily body, belief and trait review runs before either controller
receives its view, so external players see the same drift timing; their career and goal choices stay theirs.

## 3. Skills: three slots

Players have three skill slots; the third opens at `third-slot-level` (`rules-materials.kdl`). Skills are
declared in `skills.kdl`:

| Skill | Use |
|---|---|
| **Combat** | sharpens weapon proficiency in a fight; grows with won encounters, scaled by the player's share |
| **Smithing** | weapon upgrades and repair; upgrade chance is `player-upgrade-success-base` plus proficiency over `player-upgrade-skill-divisor` |
| **Searching** | finds hidden routes (proficiency + 1000 − the target's difficulty, permille); a perception stat in fights while slotted |
| **Tailoring**, **Carpentry**, **Cooking**, **Mixing** | crafts made at a station; each is its craft career's slot |
| **Fishing**, **Stalking**, **First Aid** | the Angler's, Stalker's and Medic's slots. Stalking is not fighting: a fighter is no better at it |
| **Foraging**, **Gardening** | what grows where; sowing and tending a plot. No career takes Gardening, so it costs none its slot |

Slotting is an instant act (`set-skill-slot`). A skill grows only while slotted, and removing a skill from a
slot **resets its proficiency to zero** (as in canon). That one rule makes specialization lock-in: switching
careers late is expensive, so early choices matter and biographies have chapters. Proficiency is
`Permille`-scaled; each gain is `gain × rate × (1000 − proficiency) / 1,000,000` rounded up, with per-skill
bases in `tuning.kdl` and each other skill's own rules.

**Who fills the slots.** Everyone spawns with Combat in the first slot and the rest empty (`combat-skill`). A
career names the skill it wants slotted (§4). A player whose career wants an unslotted skill slots it in the
first empty one of the first two slots, or, if both are full, the one with the least proficiency (ties to the
lower slot; `skill_slot` in `crates/agent/src/agent/routes.rs`). Each career's score carries a slot-cost
consideration equal to the proficiency that would be lost, so late switches happen only when the case is strong,
and careers gate on *can slot* the skill, not *already has* it. The third slot goes to the craft of a book held,
or to Searching for someone who knows of a chest or leans curious, or to Gardening for someone with a garden of
their own to work; anyone else keeps it free (`third_slot` in `life/making/materials.rs`).

**Apprenticeship** ([knowledge-and-social.md](knowledge-and-social.md#lessons-and-apprenticeships)). A person
with an `apprentice-craft` trade slotted at `master_proficiency` or more, in a safe place with no apprentice and
no offer out, offers a term to someone here: first whoever they believe practises the trade at least
`master_lead` below them, then anyone they know. The one asked accepts only if they are nobody's apprentice, can
slot the skill (a free slot their own career does not still want) and can pay for the lessons that make a
graduate (`could_take_apprenticeship`). An apprentice without today's lesson spends the working day by the master
(`apprentice_work_priority` against their own plan); one who cannot pay a lesson leaves, and a master whose career
has moved to another trade releases the apprentice. Which trades take apprentices is content; the weights are in
`agent_scoring` and the term (`apprentice-fee`, `apprentice-days`) in `rules-materials.kdl`.

## 4. Careers

A career is the agent's own chosen strategy for surviving and mattering in the death game, not a role the content
assigns. Being *known* as the best smith is emergent (reputation is beliefs other people hold); choosing to be a
smith is a cause, not an outcome.

A career is a set of weighted goals, an optional skill slot, considerations that score it and, optionally, its
settled day (`settled xp= col= skill= at-the-front=`, a day's measured gain and whether it is settled on the
front floor too, below). The careers, their
goal weights and their considerations are declared in `careers.kdl`, `careers-crafting.kdl`, `careers-water.kdl`,
`stalking.kdl` and `medicine.kdl`: Frontliner, Hunter, Scout, Smith, Broker, Merchant, Townie, Tailor, Carpenter,
Cook, Brewer, Angler, Stalker and Medic. A goal's weight is the priority it gets while the career holds it; a
career with more than three goals gets its three heaviest, and the rest are adopted when a slot frees.

Each career is scored by trait considerations (`bold`, `curious`, `greedy`, `timid`, `at-home-here`...). A craft
career adds the gates `can-slot-<craft>` and `<career>-interest` (§2) plus motivation, a second temperament
term, experience and slot-cost terms. The Angler is gated on knowing a water to fish and the Stalker on knowing
a field with game in it that it would dare.

### Career selection

At each daily review every career gets a score from its considerations over the agent's view (mostly traits,
slotted skills and proficiency, and the cost of re-slotting; content may use any registered input, §7). Day 0:
every agent picks an initial career from the same scores.

The current career keeps its place unless an alternative beats it by `career-margin` on `career-reviews`
consecutive reviews, the same alternative each time. A career whose gate fails is never chosen. A recent shock (a
witnessed death, a broken promise or betrayal remembered, or the player's own near death or ruin) scales the
margin and the review count by `career_shock_margin_share` and `career_shock_reviews_share` (`agent_scoring`;
the review count never falls below one), which is how sudden life changes happen, with a recorded cause. A shock
counts when its day falls inclusively between the previous review day and today; a witnessed death means the
`party-member-died` memory from shared combat, not news of a friend's death (`recent_career_shock` in
`agent/careers.rs`). Career-change reasons keep the most recent shock event and the two leading utility terms.

A career change drops all goals and the current intention. Career changes are chronicle events with reasons and
are the main chapter breaks in a biography.

## 5. Goals

A goal as the mind holds it (`GoalStatus`) has a kind, an `origin` (`Career`, `Event`, `Commitment` or
`Relationship(player)`: the engine adopts goals from the career, and Keep Company from the relationship with a
friend), a `target` fixed at adoption that the completion test compares to, a `priority` (the career's weight, the
base of every method score), `progress` (permille, recomputed at review), a `failures` count, the abandon
conditions that currently hold with the time each began, and the creation time. Origin survives projection and
snapshot/replay; re-scoring never rewrites a goal's cause.

At most **3 active goals**. Goal generation runs at daily review: the career's goals are offered in descending
weight (ties by goal ID) until three are held; a weekly goal already completed this week is not offered again.
Low HP adds nothing: that is an emergency, not a goal. Goals are dropped on completion, on
`abandon-after-failures` failures, or when an `abandon-if "<condition>" days=N` has held for its authored days
(0 means at once). Dropping a goal clears the intention that served it.

### Goal catalog

Every goal kind is content: `goals.kdl` (Work the Water in `careers-water.kdl`, Work the Land in `stalking.kdl`)
lists its completion test, abandon conditions and the methods that serve it. The completion tests and abandon
conditions are the registered `Condition`s implemented in `goal_completed` and `condition`
(`crates/agent/src/agent/careers.rs`). Targets are fixed at adoption by the same code: Level Up the next level,
Upgrade Weapon the next plus, Earn Col and Trade for Profit the current wallet plus the starting wallet, Discover
one more known location, Practice Craft proficiency 1000, Acquire Item a wanted quest reward (else a remedy the
person's belt lacks). Keep Company, Stay Safe, Work the Water and Work the Land never complete.

Two behaviors are not obvious from the KDL. Sell Knowledge counts completed paid `Exchange`s selling facts or a
guide (an exchange counts once however many fact keys it carries; gifts do not count); the counter
(`knowledge_sales_this_week`) resets when `floor(day / 7)` changes and blocks re-adopting the completed goal
until the next week. When a floor boss falls, each living holder of Clear Boss who was up to the boss's
`raid-min-level` and absent gets a `clear-missed` event.

**Emergencies** are not goals. HP at or below `emergency-hp`, fatigue at or above `emergency-fatigue`, a spent
hunt fatigue budget or a serious injury mending needs rest, except that a scout of the way to the boss (whose
method weighs `boss-navigation-needed`) goes on with a mending injury. Any of these preempts plans and obligations with a
fixed Recover routine (rest at the inn here, or travel toward the nearest known safe town) and does not displace
the current intention, which resumes afterwards, so survival does not erode plan persistence. Recovery uses a
visible inn quote and the actual wallet. When short, the controller sells just enough owned stack goods at
actual local buyback quotes to cover the fee and selected purchases (surplus before reserved materials; urgent
recovery may consume reserved goods), reserves the fee before optional potions and skips optional armor. A group
member whose group rest failed with `InsufficientCol` and who can fund its own quoted inn leaves and rests
alone. A recovering follower keeps a compatible advertised group route and otherwise may have to leave; due
commitments still enforce their travel horizon.

**Fatigue budget.** Hunt preparation budgets fatigue to the earlier of the emergency threshold and attack-penalty
onset (`fatigue-penalty-at`); hunt hours use that remainder at `hunt-fatigue` an hour. If one hour cannot fit,
the agent takes quoted inn recovery and keeps its intention. Income hunt loops stop at the limit, return and sell
before rest resets fatigue; preparation looks through known planned travel to the next time-consuming step and
never assumes an unknown route.

**Body care.** Between emergencies and plans a player sees to its body in a safe place: it treats its own
wounds, a slotted smith makes prosthetics for itself and anyone present who lacks a part, and it takes bed rest
(`rest-to-heal`) when stress is at the shaken level or a serious injury is mending. It repairs a broken weapon
itself or at a shop it can afford, travelling for it; worn-out armor is mended when the road passes a smith.

### Daily life

Between the plan's steps a person lives: `agent/life/` offers scored candidates (lights, making, the larder,
fishing, game, home, leisure, remedies and treatment, courtship), chosen in a fixed order within the purse not
already committed this turn. Someone who leads a company takes only the timed candidates a company waits for (a
meal cooked at a kitchen or campfire, treatment) and the rest only in passing. Candidate priorities are in `agent_scoring` (`*_priority`); each module's header
comment is the detailed rulebook. What all of it shares: it reads only the person's own view (pantry, purse,
plots, counter, beliefs and what the place shows), it spends only what the person has to spare beyond the days of
bed and board they keep back (`Means::spare`), and a candidate competes with the plan through `outweighs` like
any timed choice.

| Concern | Module | What a person does |
|---|---|---|
| **Food** | `life/larder.rs`, `larder/feast.rs`, `making.rs` | Three tiers of food (`fare` rules, [COOKING.md](COOKING.md)); a meal cooked to be eaten at once belongs to its sitting. Whoever's meal has worn off eats from the pantry or a shop, else cooks the cheapest plain fare they can follow (no craft needed; comfort and remembered dishes first, [STRESS.md §6.2](STRESS.md#62-relief), [RELATIONSHIPS.md §6](RELATIONSHIPS.md#6-family-recipes)), before resting. Setting out, they eat if under `departure-margin` of the last meal remains and pack to `reserve-meals`. Raw food is a last resort, and nobody eats, cooks or passes on a look-alike they hold an `ingredient-harm` belief for. Servings they will not eat are offered to the table with a `meal` proposal: whoever they owe a meal first, then housemates, company, then by affinity and ascending ID |
| **Game** | `life/game.rs`, `stalking.kdl` | The Stalker walks to the field most worth stalking (expected col an hour against the walk), stalks until `game-bag-full`, then goes to town; smokes the take and sells meat and hide. Someone hard up whose plan earns nothing stalks for their keep |
| **Gardens** | `life/garden.rs` | Bring in a ripe crop, tend one neglected or blighted, else sow the crop that bears most for what they make; surplus goes to a cook or mixer here, most trusted first |
| **Counters** | `life/counter.rs`, `bar.rs` | A serving at a counter kept where the person stands is one of the meals on offer. A cook with the working day ahead and nothing that outweighs earning (`work-urge`) opens a house or a street stall serving the cooked meal cheapest to make here at cost plus `markup`; the hard up with a plan that earns nothing may pitch a plain-fare stall; a mixer opens the town's bar of an evening. Prices follow the garden calendar, so menus follow the seasons with no rule of their own. A keeper not grasping (greed under `leaning`) gives away the evening's leftovers to the hard up |
| **Wants** | `life/wants.rs` | A keeper who could cook a finer dish but for one gathered ingredient no shop here sells orders it from a trusted local gatherer (`want-days`, `want-markup`); the taker fetches it and gives the promise back while still able if time runs out. Promised goods stay out of every sale |
| **Critics and names** | `life/critics.rs`, `larder.rs` | The curious (`critic-curiosity`) review a counter they ate at (`review-days`); a diner weighs a serving one grade better for a keeper held `well-reviewed` more than `ill-reviewed`, one worse the other way. A cook praised for a dish is known by it (`signature-dish`), and diners pick the named dish, then a house they have been served at (`regular-visits`). Nobody orders at a counter after a meal there made them ill |
| **Rumours and songs** | `life/bar.rs` | A bartender posts the dearest of what they know surely enough (`guide-facts`), at most `rumour-lines`; a customer buys one that bears on their pantry, plan or next tempering; a seller of knowledge offers to a serving bartender first (`fact-buyers`), who values news they lack at `rumour-resale`. A bartender makes a song of the loudest admired deed (`song-weight`, `song-days`). Slips at the bar follow the share policy ([knowledge-and-social.md §4](knowledge-and-social.md#4-gossip)) |
| **Making and brewing** | `life/making.rs`, `craft.rs` | A maker buys makings and pays a station's hours only from spare purse. A drink laid down to stand stands in a cellar's cask (hired at `cask-hire`, or a home cellar); a vintage is left until `age-cap`. Whether a batch went wrong is learned only when it is opened |

Taverns and the people who keep them are in [Taverns](#taverns) below.

## 6. Methods (HTN-lite)

A method is a content-defined template that achieves a goal. The methods are in `methods.kdl`,
`methods-crafting.kdl`, `careers-water.kdl` and `stalking.kdl`, each listed under the goal that names it:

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

- **Steps** are a verb or instant act (the registered operators, §7), an `attend`, or a subgoal
  (`step "level-up" kind="subgoal"`; one level only). A method expands to at most 8 steps once subgoals are
  expanded; Cardinal checks both counts.
- **Parameters** come from **selectors**: named Rust functions over the agent's view (`best-known-smith`,
  `nearest-safe-town`...) that read beliefs, never truth. `argument` names the kind of act or proposal.
- **Binding** happens when a step starts (late binding), so a plan adapts to new information without being
  thrown away. A child method's pending steps capture their own `goal` and `target`, so subgoal conditions use
  the child's completion threshold, including after replay. The first executable travel step needs a held route
  before a method is adopted; later travel stays pending so exploration can supply missing routes.
- **Repetition**: an action step may carry `until="..."`, a registered subjective condition. It binds as
  protocol `BoundStep::Repeat { action, until, goal, target }`; after each completed episode the next decision
  evaluates the condition on the refreshed view and advances when true, otherwise repeats. Repetition never reads
  truth and survives emergency recovery and snapshot/replay (a repeated hunt resumes at its bound destination
  after a recovery detour). Instant acts, `attend` and subgoals cannot carry `until`; Cardinal rejects unknown or
  inadmissible conditions.
- **`attend(commitment)`** is a built-in step macro, not a verb: travel to the commitment's location, then `wait`
  until the player's obligations in it are terminal or the window closes. Exchanges, payments and returns
  execute automatically on co-location; an `Upgrade` obligation is met by the smith's own `upgrade` action. It
  binds the exact agreement it follows (a raid announcement matches organizer, boss, location and window).
  Missing evidence leaves the step pending until ordinary bounded failure and replanning.
- **`min-minutes`** is how long an intention using the method is protected from voluntary re-selection
  (failures and emergencies still break it).

Behaviors that bind regardless of what the KDL says (code in `agent/methods.rs`, `agent/careers.rs`,
`agent/craft.rs`):

- **Training.** `best-training-zone` checks the `xp-danger` table in `tuning.kdl` against the agent's level and
  the visible party maximum. A zone with zero expected training XP is inadmissible for training (a cash hunt there
  may still pay), and a bound training hunt replans when its subjective XP share becomes zero. With no rewarding
  source, Level Up and boss preparation travel to and explore an admissible frontier.
- **Armor and weapons.** Armor is worn in five independent slots; a person equips the best working piece per slot
  and buys one missing affordable piece when other work continues. A purchase must fit uncommitted col (living
  costs, the selected episode's fee and queued payments keep their share first; if the fee cannot be observed the
  optional purchase waits) and strictly beat the best owned base defense. A weapon of the person's own kind whose attack beats the best they own by
  `weapon-type-margin` is bought in passing the same way, except by someone leading a company or in a raid, and
  taken up as an owned weapon is. Owned weapons compare by base attack
  plus per-plus attack against the worn weapon's effective contribution (halved when broken).
- **Upgrades.** An accepted upgrade obligation becomes ready only with actual weapon custody, the next-plus recipe
  materials and slotted Smithing; the smith goes by known routes to a safe workshop, upgrades, and returns to the
  agreed meeting. Material gathering targets the first missing kind and needs a confident held `zone-material`
  fact, acceptable risk and a known route; with no feasible source `find-upgrade-material-source` explores a
  frontier, and unrelated hunting is not progress.
- **Information purchases** need a missing relevant fact and affordable payment, and the key must be advertised in
  the buyer's inbox or come from a remembered Told/Guide source that is presently local. Meeting customers alone
  never completes a sale.
- **Raids.** Boss-room scouting needs the standing boss's level ask: its `raid-min-level` (`boss.kdl`), or one more
  than the highest level the person holds it to have turned back (`boss-turned-back`), whichever is higher, and every
  raid readiness test reads the same ask; under-level agents train
  and discover instead. An organizer must know a complete route to the boss room before announcing a raid.
  Before routine errands, an attached guild leader in the muster town can call for the standing boss
  when enough eligible guildmates are visible to fill the minimum roster. A competing guild aim,
  another raid commitment or party membership prevents this initiative. The leader stays for replies
  for at most one episode. A solo volunteer meeting the caller there can also defer a routine trip
  for one episode while awaiting a reply. Recovery and due commitments take precedence.
  At the muster town, a current attendance step reserves up to one waiting episode for
  that signup, so a routine errand cannot send the attender away and immediately back.
  Members with positive guild attachment can volunteer for a guildmate's reachable call alongside their
  chosen work. They must be able to contact the caller locally or as a friend, meet the level and nerve
  requirements, have room for a proposal and be free of recovery needs. The caller still decides whether
  to accept. An optional offer cannot duplicate a signup for the same boss in that turn. Party
  training proposes an invite, attends that exact agreement, then travels and hunts; refusal, expiry or break is a
  plan failure. A formed raid's member can choose `continue-formed-raid` without a new meeting (its gate uses the
  actor's own raid membership and readiness level). A signup for the boss of the raid one is already in is served by
  that raid: it neither takes a follower out of the raid nor is attended, and is withdrawn while its meeting is ahead.
  A raider whose own next step is the raid's (the road to its boss room, or the fight there) stays with the raid
  through its leader's errands, though not a leader gone hunting or exploring, and a hungry raider eats in passing rather than leaving the raid to cook. Buying armor or a weapon for the boss
  (`buy-armor-for-boss`, `buy-weapon-for-boss`) is gated on not yet being pledged to a formed raid. For a follower holding Clear Boss, an advertised first hop
  along its known route to the raid's boss, or a fight at that room, adds that goal's priority to the value of
  staying.
- **Discovery** of a labyrinth frontier can invite company, attend the exact response, recruit again if needed,
  then travel and explore.

## 7. Considerations (utility)

A consideration is `input → curve → weighted score` (`considerations.kdl`, `considerations-crafting.kdl` and
beside the rules that use them; curves in `tuning.kdl`):

```kdl
consideration "risk-fits" {
    says "how the danger they expected of the hunting ground sat with the risk they will bear"
    input "believed-zone-danger-minus-risk-tolerance"
    curve "risk-acceptance"
    weight 900
}
```

- **Inputs** are named Rust functions over the agent's view returning `i32`; an input may take one typed
  argument (a trait, skill, location or career). `says` is how a reader meets the consideration in a reason;
  nothing decides on it.
- A method's score is `goal.priority + Σ weight × curve(input) / 1000`. A career's score is the same sum from
  zero; an offer storylet's starts from its `weight`.
- A consideration marked `gate=#true` on a method, career or storylet vetoes it when its curve returns 0.
- Every scored term is kept as a reason (`ReasonRef::Consideration`); the top three by magnitude become the
  reason codes of the chosen intention (§12).

The registered inputs, selectors, conditions (for `until` and `abandon-if`) and step operators are the name
enums in `crates/content/src/runtime.rs` (`Input` is the complete input list) and the lists in
`crates/content/src/registry.rs`. The simulation implements every name and Cardinal refuses a pack that uses
another. Step operators are the verbs plus `attend`, a macro and not a verb
([content-cardinal.md §3](content-cardinal.md#3-verbs)).

Subjective-risk rules the inputs share:

- Risk to an unknown unsafe destination starts from the lowest positive high-confidence wilderness danger
  belief held of the highest floor up to the destination's that the player holds any of, a level more for each
  floor past the one above that, or the player's own level if none, plus the
  `uncertainty-danger-by-travel-minutes` curve at the known route's duration. A safe origin's zero danger never becomes the baseline, and no remote encounter truth enters.
- Labyrinth risk adds `dungeon-caution-by-companions`, counting only companions actually perceived alongside.
  Whoever knows somebody who has died adds `lone-caution-after-loss` levels to a labyrinth they would enter alone.
- A company counts for those in it as a pack counts against them: each person beyond
  `encounter-group-danger-after`, the person included, takes a level off, up to `encounter-group-danger-cap`,
  counting the same perceived companions.
  The recruitment input asks whether locally recruitable company could make a frontier safe under this same
  model; it does not credit invitations as company for travel.
- `friend-to-accompany` selects an actual friend and has no stranger fallback; party recruitment can select
  local players.

The roster input, `raid-roster-seen`, is how many signers a person can see for a raid call they know of, and
only what their own view shows. For a call they have signed to, it is the pending attendances on that
commitment other than their own and the caller's. For one they would answer, it is the people seen where they
stand in the caller's party or guild who meet the boss's level ask and are in no raid, and nothing when the
caller is not in sight. A signer who is neither is not counted, so the count does not move with who signed out
of sight. The curve `raid-roster-gathered` is authored in `tuning.kdl` and is zero at none; it shapes the
`raid-roster-gathered` consideration on `join-raid` and is added to the keep score of a held sign-up
(below). `withhold-roster 1` turns the input off for both. The funnel row `roster-weighed` counts, per boss,
the weighings where the term was not zero. In method selection, its current pass flag compares the selected
score without that term against the next score-eligible rival or the held intention;
it does not check that rival's steps bind or remove rivals' roster terms. Treat it as a
scoring diagnostic, not proof that withholding the roster input changes the choice
([AINC-10](../work/tickets/AINC-10.json)).

The expected answer is not a consideration: it is a per-person term over what one person has been answered,
read where a proposal is put to someone and where the people to put it to are ranked (§10). It reaches a record
as `ReasonRef::ExpectedAnswer` (§12), never as a consideration.

## 8. Intentions

An intention as the mind holds it (`IntentionStatus`) names the goal slot it serves and the method; holds the
bound `steps` (`BoundStep`: `Action`, `Repeat`, `Act`, `Attend`, or `Pending` for a step not yet bound) and the
current `step`; and records `last_step_at`, the method's `utility` at the last review, `started`,
`protected_until` (`started + min-minutes`), a `failures` count and the top three `reasons`. Its `assumptions` are
up to four beliefs the plan relies on, each held at `assumption-confidence` or more: the boss pattern when a boss
fight is planned, and `location-exists` and `zone-danger` of travel targets. A target the person has stood in is
on their map and is no assumption, and what they know of a proposal's recipient is on the relationship, not a
belief.

The plan's adoption (`intention-change`) is recorded by the simulation with the goal's adoption as its cause and,
for each assumption, the event at which the assumed belief was learned, where it has one
([knowledge-and-social.md §3](knowledge-and-social.md#3-beliefs)): five causes at most. These are on the adoption
and not in `reasons`; every step of the plan cites the adoption, so the chain from a step to a telling runs
through it. Decision code neither sees nor supplies them.

Obligations are not intentions. A due commitment is handled in the decision (§9) and the intention resumes
afterwards.

### When an agent reconsiders

The review runs at every wake, before the decision.

1. **Step failed** (`apply` or a resolver returned a `Failure`, or a proposal step went unanswered or refused):
   count a failure on the goal, drop the intention, replan.
2. **Assumption broken**: a belief in `assumptions` changes value or drops below the confidence threshold, a
   consideration gate no longer holds, or the planned training zone gives no XP share. Example: the agent hears
   the smith it is walking toward has died.
3. **Method completed**: replan, or renew (below).
4. **Goal completed or abandoned.**
5. **Career changed** at the daily review.
6. **Voluntary**: only after `protected_until`, and only if the best alternative method scores more than the
   current intention's score plus the **inertia margin** (`method-margin`).

An emergency does not end the intention (§5). An accepted unfinished quest keeps its return and turn-in work when
leveling would otherwise complete the goal, and a discovery plan keeps its remaining exploration when arriving at
a waypoint completes the known-place count. Boss-route scouting needs a remaining subjective navigation need:
being in the boss room or knowing a usable route (fares and restrictions included) satisfies it.

When a method cycle ends with its goal unfinished, the same method may **renew**: if its gates and assumptions
still hold and its first executable step is feasible, bindings and assumptions refresh while `started` and
`protected_until` are kept and no new protection window is granted. A retained refusal blocks the identical
proposal to that peer until its actual window ends; after the exact record is evicted, a refusal memory still
pauses that peer for `max-episode-minutes` from the response. Real goal completion, failure or broken
assumptions ends the intention's identity.

Otherwise the agent takes the next step. This is the whole anti-thrash mechanism: persistence is the default and
has to be beaten, with the reason recorded.

## 9. The decision procedure (one wake)

```
at each wake, for a heuristic player (an external player gets only the daily review):
  daily review (once per day): day mark, wealth and drift, belief and relationship decay,
    observe the place's facts and own skills
  settled? (crates/sim/src/settling.rs, D217): someone safe in town, below the front floor or
    on it with a career settled `at-the-front`, in no party or raid, with nothing unread, no Clear Boss goal, a career with a settled day, no
    higher level than the fields of their floor and a full decision within `settle-full-every`
    minutes is not asked: by day they wait until 21:00 or an hour before their next commitment,
    and are credited their career's settled day for the minutes waited when they wake; by night
    they rest. A message, an attack or the due full decision wakes them to decide as below
  town day? only from `settle-full-every 1440`, the accelerated profile: a floor behind the front lives one day
    in four in full and is settled for the others, midnight to midnight. Then company, a level above the fields, the
    last full decision and unread mail do not matter: mail is answered, the day's meal eaten and the wait gone on
    with. A promise falling due that asks only for being there, or for col or goods in hand, is kept by rule: they
    go to a safe place one road away on the floor, or stay where it is to be, until its time is over; its own act
    then happens as ever. A settled day credits the career's whole measured day over the hours from 06:00 to
    21:00, its xp scaled by what a level costs by now. Whoever is badly hurt, infected, broken in nerve, in a
    romance episode, planning the way up, outside the town or owing more than that still decides as below
  waiting on? only in the accelerated profile: someone whose wait was cut
    short by mail to them or their company answers it and waits out the rest. Whoever takes
    something on decides in full a minute later, unless what they joined has them wait
  review: career (daily), goals, intention, as in §4, §5, §8
  decide(view):                                  // decide_internal in agent/actions.rs
    1. Policy: derive potion and retreat thresholds, tavern talk and share mode from
       traits, and lodging from daily life; set it when it differs.
    2. Leave the party or raid if its next action conflicts with an obligation, the
       player's risk, level or health, or a soured relationship. Slot the career's skill.
       Equip a better owned weapon.
    3. A nerve break's required response (collapse, wandering) or urgent tending of a
       bleed, an infection or an open wound takes the episode.
    4. With no working weapon: buy the cheapest affordable one here, travel to a known
       vendor that sells one, or wait at the meeting for a weapon out on commission.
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
       armor, packing for the road. Return Turn { acts, action }, at most
       MAX_ACTS_PER_TURN acts (crates/protocol/src/lib.rs): planned acts, replies, then
       at most `storylet_offer_limit` optional offers
```

Daily life (§5) may choose the turn's action at step 8; elsewhere (resting, following) it adds only instant acts
in passing. A reply that accepts a party or meeting invitation turns the turn's action into a wait, so a joiner
does not start work the party will not share. Information that arrives with a message or a trade updates beliefs
in the world ([knowledge-and-social.md §3](knowledge-and-social.md#3-beliefs)), not in the decision.

A full pack's unloading trip goes to a known reachable place that can take its spare goods (a bulk market with a
vendor, a vendor for unused ingredients, or the person's own home with room), through safe stops that cannot
unload it. Before a held wilderness journey whose first hop is safe, the capable endpoint sells or stows goods
first. Party followers and formed raids keep their group constraints.

## 10. Social policy (opportunistic acts)

Step 10 evaluates **offer storylets** ([STORYLETS.md](STORYLETS.md)): authored social situations matched against
the agent's own view, each casting its roles from beliefs and perception and producing a `propose`, `tell` or
`announce-raid` act. Every match is a candidate scored by its storylet weight plus its considerations; those
scoring at least `offer-threshold` are added, best first, up to `storylet_offer_limit` (`agent_scoring`), with
ascending storylet and cast IDs as the final tie-break (`collect_offers` in `agent/actions.rs`). While a recovery
episode is chosen, only raid announcements are offered. The human sees the same matches as suggestions. The
pack's offer storylets are in `storylets.kdl` ([STORYLETS.md §2](STORYLETS.md#2-anatomy)); a new social
initiative is authoring when it reuses a registered offer kind, and an engine change when it needs a new act
shape.

Optional offers respect resources already selected this turn and existing promises:

- Material reservations are the maximum of the owner's next upgrade recipe and the aggregate pending material
  transfers plus pending commission recipes; proposed, accepted and active transfers reserve goods, accepted and
  active work its recipe. A commission's implicit unique weapon is reserved like an explicit item transfer.
- The person's own accepted or active pending `Give` duties reserve their actual col against routine purchases,
  services and optional commercial offers; proposed or terminal duties reserve none. This is planning, not
  escrow: urgent inn recovery can spend that wallet and preempt payment.
- A player whose equipped weapon is out on a commission first travels by a known route to the agreed meeting, then
  waits within the episode limit when there is no usable replacement or affordable supply.
- A party invitation is not made in a turn whose action is travel, since whoever accepts waits where they were
  asked ([DECISIONS.md](DECISIONS.md) D71). Willingness to join is in
  [knowledge-and-social.md §10](knowledge-and-social.md#10-parties-and-raids).

**What a person holds someone to be** weighs on whom they depend on. Each impression held of a person
([knowledge-and-social.md](knowledge-and-social.md#impressions)) may add an `approach` weight, and the sum of
those is a term in three places: `can_propose`, which refuses a target when that sum is negative and the
person's own trust of them does not make it up (`turned_from`; trust alone never closes this gate, so with no
impression held nothing changes); the `trustworthy` predicate, which then reads trust plus the sum; and the keys
that choose a smith (`best_smith`) and a seller of materials (`material_seller`). A proposal made to someone the
proposer holds such an impression of records it as a reason beside the plan's. The offer `warn-a-friend` is made
by whoever holds `borne-out` of someone ([STORYLETS.md](STORYLETS.md)). An impression sets no trust, affinity,
goal or membership: these terms and that offer are all it does.

**What others have answered** weighs on whom they ask. A person keeps, per relationship and per class of
proposal (commercial, practical, social, information, command), how often that other has accepted, refused and
left their proposals unanswered, as they saw it. With no answer on record in a class there is no expectation, no
gate and no term: the person behaves as they did before. With `n` answers on record, `a` of them acceptances
(an answer left unanswered counts in `n`), the expected answer is `floor((1000 a + 500 k) / (n + k))` per mille,
`k` being `answer-prior` (2). It enters two places: `can_propose` refuses a target whose expected answer in the
proposal's class is under `approach-floor` (200), and the keys that rank whom to turn to add `expect-weight`
(200, per mille) of its distance from 500: `best_smith`, `material_seller`, the band's first recruit and the
`party-candidates` selector. The pause after a remembered refusal is unchanged and the counts outlast it, so a
person refused often enough in a class stops asking that person in it. These are three uncalibrated `tuning`
fields; `expect-weight 0` with `approach-floor 0` turns the expectation off. A proposal made to someone the proposer had
an expectation of records it as the `commitment-proposed` event's `expected-answer` (per mille, absent with none)
and, where it weighed (a switch on and an expectation held), as a `ReasonRef::ExpectedAnswer` term whose weight is
what it added to the key.

**What they are taken to know** weighs on what a person says and sells. A person reads only their own `presumed`
entry for the listener (`presumed` on `RelationshipStatus`): a fact the listener is taken to hold at the value
the speaker holds it at is left out of a telling, a conversation and a sale, and a buyer so taken is not asked.
The leader's and raiders' muster tellings are the same rule ([knowledge-and-social.md](knowledge-and-social.md#what-is-presumed-is-used-for)).
Nothing here looks at what the listener truly holds; `presumed-limit 0` is the decision made without it.

Most social contact happens through the `hang-out` verb at taverns. In each conversation a speaker passes at most
`gossip-facts` held facts, ranked by topic and filtered by share mode; the share-a-discovery offer shares at most
as many, and zero turns both off. Explicit Tell, occupation introductions and paid knowledge transfers are
separate ([knowledge-and-social.md §4](knowledge-and-social.md#4-gossip)).

## 11. Evaluating proposals and keeping promises

### Responding to a proposal

```
accept_score = value(proposal)                           // by proposal kind
             + trust(sender) + affinity(sender)          // direct edge, plus reliability (below)
             − risk(proposal) − conflict(proposal)
             + Σ terms                                    // each recorded as a reason
accept if accept_score ≥ proposal-threshold (and the kind's own consent rule holds)
```

Each impression the recipient holds of the proposer adds its `reply` weight as a term
(`ReasonRef::Impression {impression, about}`), for or against: `let-me-down` -300, `stood-by-me` +300,
`ill-spoken-of` -150 as shipped. A refusal records the term, and cites where the incidents behind it were
learned within the three learnings a refusal names ([STORY.md §3.2](STORY.md)).

`proposal_value` and `proposal_score` are in `crates/agent/src/agent/social.rs`. `value` is, by kind: the exchange
surplus (curve `proposal-exchange-surplus`) for an exchange; the payment for a commission or escort; the amount
for a pay; the player's own sociability for a friend, membership or meeting, and for a party invitation that plus half
the priority of their wish to rise a level; ambition for a
raid sign-up; boldness for a spar; the lesson, apprenticeship, loan, tenancy, meal, bribe and duel values from
their own modules. A local party invitation also gains the recipient's own Discover/Clear Boss priority, bounded
by 1000, when company helps a solitude-blocked dungeon frontier. A paid sale of facts that includes the room of the boss
the player stands before, while they do not yet hold where it is, also gains their Clear Boss priority.

`risk` is the destination's danger above the player's level times `danger_level_weight` for an escort,
`1000 − boldness` for a raid sign-up (zero when the applicant fills the player's own live raid call), 1000 for a
commission the player cannot follow or afford the station hours for, and enough to force a refusal for a party
invitation while already grouped, a friendship already held, a meal known to harm or from a house the person
left, and an order they have no way to fill. Selling the sole equipped weapon adds the priority of the
gear-dependent goals it would cost, which compensation can still outweigh. `conflict` refuses a meeting place with
no route.

Terms are: a negative term for each remembered broken promise or betrayal by the sender; the sender's standing
from held deed beliefs (the renown rules' proposal weight) and, for party invitations and raid sign-ups, held luck
beliefs; for commercial proposals a term from greed (`proposal-commercial-by-greed`); how well the proposer put it
(`Appeal`, times `persuasion-weight`); the loosening of drink; and lasting nerve marks. All are recorded as reason
codes on the reply. A refusal whose top reason is a memory of a broken commitment is the "Bob refuses Alice"
chain from the vision, and `worldlab why` can show it.

### Keeping a commitment

```
keep_score = obligation-base
           + obligation-loyalty-weight × loyalty / 1000
           + obligation-relationship-weight × (trust + affinity toward the counterparty) / 1000
alt_score  = utility of the current intention
```

A commitment is due when its window opens within the travel time to it plus the length of the current step, and
has not closed. When due, the player attends if `keep_score ≥ alt_score`; otherwise it withdraws if the window
has not opened, and after that the obligation lapses and is broken at the deadline. A greedy, low-loyalty agent
with a lucrative alternative and weak ties will flake; a loyal one with friends in the party shows up even when
it is costly. Withdrawing early is a cheaper failure (smaller trust penalty), which agents prefer when they see
the conflict early. Counterparties' rules are in [knowledge-and-social.md §7](knowledge-and-social.md#7-relationships).
A held raid sign-up adds the roster term (`raid-roster-gathered` at the signers its commitment shows) to
`keep_score`, so a person who sees others signed keeps their name on the call more firmly.
A group member weighs leaving against the same terms plus `method-margin` and, for a raid heading to its boss,
the Clear Boss priority. Weights: `obligation-*` in `tuning.kdl`.

### What the proposer expects

A recipient never sees the proposer's expectation or counts (`answers` on a relationship are the holder's own),
so replying reads neither. After the reply, the proposer counts it against the class
(`Answer::{Accepted,Refused,Unanswered}`, noted only if the proposer is alive and has a relationship with the
answerer), and `worldlab health` reads the forecast on `commitment-proposed` against the outcome.

### Reliability in proposals

An edge carries four reliabilities (information, craft, care, promise) beside integrity, which stays `trust`.
Information offers combine integrity with information reliability. Exchange, commission and lesson proposals add
craft reliability; time-bound practical proposals (meetings, payments, escorts, loans, outings...) add promise
reliability. Confiding and equally priced medical offers prefer care reliability and existing personal regard
before numeric identity; medical eligibility still uses the offered qualifications. Affection stays a separate
term. Routine counts summarize history without inventing a particular receipt.

## 12. Reason codes

A `Reason` is a weight and a `ReasonRef` (`crates/protocol/src/observation.rs`): a consideration, a belief, a
memory of a player (`Memory { about, slot }`), a commitment, an event (a shock, a death), a trait, a condition
the person carries, how well the proposer put a proposal (`Appeal`), or what the proposer expected of the one they asked
(`ExpectedAnswer { of, class }`, a term, not a cause). The top three by absolute weight are
stored on every intention. A chronicle entry carries reasons in two ways only. A kind that declares `decided-by`
is a scored decision, and its entry takes the deciding person's current intention reasons (plus an event reason
for that intention) unless its writer supplies others (career changes, goal adoption, achievement and
abandonment, refusals and the like). Any other kind records explicit evidence that its resolver names and nothing
else: a theft the light-fingered or evil nature behind it and the sourest memory the thief keeps of the person lifted from, a challenge the vanity and the grudge, an affair the
temperament for and against and the sourest memory of the spouse, a bribe the belief of the deed it would bury
and greed for it, a plan nobody came to the plan the absentee was on instead. These weights are for or against
the act the event records, except that those of an answer to an offer are for or against taking it up, so a
refusal is what weighed negative. An act the plan did not choose never inherits the plan, so a kind with no
evidence has no reasons. That is what makes `worldlab why` possible without a replay. The full
scoring of a decision (every career and method candidate, proposal and obligation) is regenerated from the
observation on demand and stored nowhere (`worldlab trace`).

The telling pack reads reasons through a **frame** declared for every chronicle kind (`frame=` on the kind's
sentence in `content/rules/telling/`; Cardinal refuses a kind with none): `chose` (the actor's scored decision or
adopted plan), `acted` (an act explained only by the evidence its resolver recorded), `answered` (a reply,
explained by the memories and appeal behind it, and for a broken word by what keeping it scored against the best
other course), `reacted` (a response to an earlier event), `befell` (circumstance, never a reason) and `settled`
(a rule's consequence, told by the condition it counted). `a2_analysis::motive`
(`crates/analysis/src/motive.rs`) assembles from them a digest of trigger, want, alternatives, opportunity and
consequence, within `MAX_SENTENCES`, `MAX_WORDS`, `MAX_SENTENCE_WORDS` and `MAX_NAMED` (four sentences, 75 words,
none over 28, at most three other people); over budget it gives up alternatives, opportunity, consequence,
trigger and want, in that order. A part with nothing recorded is left out, and an event nothing explains has no
digest and no why link. Each sentence is a template in `content/rules/telling/motive.kdl` (`want-trait-*`,
`want-memory-*`, `want-belief-*`, `motive-tie-*`, `settled-*`, `alt-*`) and says whether it was *recorded* or
*worked out again* (read from a replayed decision or from the state the run ended in).

A scored decision's *want* is told by its situational reasons first. A temperament reason (a consideration that reads a trait: bold,
ambitious, curious, social, loyal, greedy, careful, longing) is told only where it stands in the top tenth of what that trait weighed in
the run, since the same boldness and ambition sit behind every raider's choice and explain none of them; where nothing else is recorded
the plan is told by the goal it served (`motive-chose-goal`, `motive-plan-goal`), and temperament alone only when there is no goal to
put in its place. A course the replayed scores had trailing is kept by what is under way (`motive-held`) and never by a trait.

## 13. Anti-flatness metrics

Each player carries passive counters no controller reads (`crates/sim/src/cognition_metrics.rs`); the metrics are
computed in `crates/analysis/src/metrics.rs` and reported by `worldlab` ([worldlab.md](worldlab.md)):
`voluntary_switches_per_player_day_milli`, `career_aligned_waking_share_permille`,
`completed_intention_duration_*`, `daily_intention_persistence_*`, `career_changes_per_player_permille`,
`career.<name>` and `method_5gram_diversity_permille`. Waking time counts everything but rest; recovery, waiting
and social episodes count.

Design targets (for a person judging a batch; nothing in code enforces them): voluntary intention switches under 3
per player-day; over 60% of waking time on an intention aligned with the career; median completed intention above
4 sim-hours; at least 5 careers held; 0.3 to 1.5 career changes per agent per 30 days (fewer is static, more is
thrash); high method-sequence diversity (suspect it if 80% of agents share one 5-gram of methods).

## Where other decisions live

The native controller reads only the subjective view in all of these; each topic doc owns its facts.

- **Renown, crime and duels.** Names are reckoned from the deciding person's deed beliefs with
  `a2_model::renown::name`; proposal acceptance cites the actual deed facts as reasons. Karma and true Fame never
  enter an observation or view. [RENOWN.md](RENOWN.md); code `agent/renown.rs`.
- **Bands and guilds.** Membership offers, band stores, orders, backing, standards and compliance:
  [GUILDS.md](GUILDS.md); code `agent/bands.rs`, `agent/guild_*.rs`, `agent/cohesion.rs`.
- **Nerve.** A person's own view carries their nerve level, marks, losses mourned, support and incapacity; others
  show only an appearance band and a request to turn back. Native and external controllers use the same
  `Confide`, `KeepWake`, `Light` and `AskTurnBack` verbs: [STRESS.md](STRESS.md).

## Taverns

Each town's tavern is a house with a character: its name, look, dish and drink are the town's in content
(`content/floors/<n>/town.kdl`); what a run makes of it is kept by the world (`crates/sim/src/life/tavern.rs`, one `Tavern` to a
town) and decided by `crates/agent/src/agent/life/tavern.rs`. Its constants (`tavern_*`, `tab_*`, `keep_*`) are in
`WorldPhysics` in `crates/base/src/calibration.rs`.

- **A keeper.** Nobody keeps a house at first. Someone who lives in the town, is sociable (`keep_sociability`)
  and holds `keep_reserve_weeks` of its rent beside the days of bed and board they keep back takes it on with
  `keep-tavern`, paying the town a week's rent (`tavern_rent_nights` nights of the town's bunk). Each week the
  keeper pays again or loses the house (`tavern-lost`); `keep_loss_weeks` weeks in a row whose takings fell short
  of the rent make the keeper give it up (`leave-tavern`). A keeper's death ends the keeping.
- **Crowd and standing.** When a session ends, each patron counts an evening among the house's regulars
  (`tavern_regulars` kept, one evening a day; a full crowd forgets whoever has the fewest evenings and came least
  lately). The evening moves the house's standing (per mille, from `tavern_standing_start`) a
  `tavern_standing_weight` share of the way toward what it made: `tavern_standing_patron` per patron,
  `tavern_standing_keeper` if the keeper sat in, `tavern_standing_event` if the house held its night. Those there
  see the standing (a `tavern-standing` belief), everyone in the town sees it daily, and it travels by gossip. The
  `tavern` selector picks the known tavern with the fewest travel minutes, less `tavern_walk_per_standing` per
  hundred of standing believed above an unknown house's.
- **Rooms.** A tavern with `rooms` is the town's inn: while its keeper is in town, each inn bed paid for there, up
  to its rooms a night, pays the keeper instead of the town. Inn rest and recovery are unchanged.
- **Tabs.** A keeper says whom they let run a tab (`tavern-credit`): regulars of `tavern_regular_evenings`
  evenings or more whom they know and have not been let down by (no distrust, no bad promise reliability, no
  memory of a broken word), at most `tab_patrons`. One of them, in town for the evening without a home there and
  short of a bunk and the day's board, has the shortfall stood them (`run-tab`, up to `tab_nights` nights of the
  bunk, one tab at a time, only while the keeper is in town). The debt is an ordinary `pay` agreement owed from
  the next morning for `tab_days`; until then it holds none of the debtor's purse back, so the col stood pays
  tonight's bed. It is settled when the two stand in the town together with the col. An unpaid tab is a broken
  promise: soft (`insufficient-col`: the keeper holds their word as worth less, and they carry the debt's strain)
  or, for someone who had the col and stayed away, hard (betrayal, the keeper's memory, the broken-word deed).
  Either way the keeper stops letting them run one.
- **House events.** A kept house holds a night at its evening session (the first that begins from `evening-from`):
  the pastime whose `house-night` is today's weekday (`pastime-tastes.kdl`), or on a feast day the `gathering`. It
  is held only if the keeper sits in (from the hour before, weighed as a day's work, `work-urge`); then everyone
  else in the room pays the pastime's fee to the keeper if they can and has the session's length of the pastime
  in the company of anyone warm to them (`house-event-held`). Anyone else finds the night among what leisure
  offers there.
- **Guild and neutral taverns.** A keeper who belongs to a guild (level 1 or more) and is loyal
  (`keep_guild_loyalty`) gives the house to it (`tavern-guild`); any other keeper keeps it or makes it neutral
  ground (`tavern-made-neutral`). A house is a guild's only while its keeper belongs to that guild. A guild's
  house turns away from its sessions (`hang-out` fails `not-allowed-here`) whoever belongs to a guild at feud with
  it, either way round; a house of no guild turns nobody away, and two members of feuding guilds who talk at one
  of its sessions have met on neutral ground (`met-on-neutral-ground`). Whose a house is shows as
  `here.life.tavern.guild` and travels as the `tavern-guild` belief (seeing a house of no guild forgets it); the
  `tavern` selector passes over a house believed to be a guild's that the person's own guild feuds with.
