# Agents: cognition

This is the part of the design most likely to decide whether aincrad2 works.
Reactive agents fail here: reacting only to current state with nothing
persisting produces flat lives. The model below is built around **things that persist**: a career,
a few goals, a committed plan, obligations to other people, and memories of
what they did.

## 1. Shape of the model

```
 traits (+drift) ─┐
 skills (slots) ──┼──► CAREER  (chosen strategy; changes rarely, with hysteresis)
 beliefs ─────────┤        │ weights
 relationships ───┘        ▼
                        GOALS  (≤ 3 active; origin, priority, progress, abandonment)
                           │
 commitments ──► OBLIGATIONS (due soon → compete with goals for the next intention)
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
| Traits | almost never (bounded drift on shocks) | content-defined drift events, ±200 cap |
| Career | every few days at most | hysteresis margin + days-in-a-row requirement |
| Goals | daily review or on completion/failure | abandonment conditions, failure counts |
| Intention | when a step fails, an assumption breaks, or something clearly better appears | inertia bonus, minimum duration, assumption tracking |

The heuristic agent and every external controller go through the same `Turn`
type. Everything in this document is the *heuristic* controller.

## 2. Traits

Six dimensions, each a `Permille` base plus a `Signed` drift (capped at ±200).
Effective value = `clamp(base + drift)`.

| Trait | Low end | High end | Mechanical effects |
|---|---|---|---|
| **boldness** | timid | reckless | accepted risk band for zones; retreat HP threshold in combat; raid sign-up; career weights toward Frontliner/Scout vs Townie |
| **ambition** | content | driven | goal targets (level, +N, col); weight on Clear Boss; tolerance for long methods |
| **curiosity** | routine | explorer | weight on Discover; value of unknown facts; tavern attendance for news |
| **sociability** | loner | social | tavern attendance; gossip volume; party preference vs solo; size of friend list |
| **loyalty** | fickle | steadfast | commitment keep-score; trust decay rate; reluctance to leave parties |
| **greed** | generous | grasping | pricing; secrecy of valuable facts; willingness to lie; willingness to break deals for profit |

Traits are sampled at spawn from per-population distributions in content
(triangular, integer math). Beta testers skew bold and ambitious.

### Drift

Trait drift is how "became cautious after his friend died" happens without a
script. Drift events are a content table:

| Event | Drift |
|---|---|
| a party member died in the same episode | boldness −80 |
| survived an episode below 10% HP | boldness −50 |
| participated in a boss clear (applied in the run's final event) | boldness +40, ambition +30 |
| was betrayed (broken commitment, detected lie) | loyalty −20, sociability −20 |
| was saved (ended an encounter at ≤ 15% HP; someone else dealt the killing blow) | sociability +30 |
| lost ≥ 50% of wealth in a week | greed +40 |

Drift is applied at the next daily review. Each trait retains seven daily
buckets of effective signed changes after clamping; elapsed days rotate and
clear those buckets. A `trait-drift` event records a crossing where the absolute
seven-day sum exceeds the authored threshold (100 in the pack). It can cross
again only after falling back to or below the threshold. A shock that cannot
change an already clamped trait does not create a drift beat.

Near-death requires fresh damage in the completed episode and a survivor ending
below the authored HP threshold (10% in the pack); waiting while wounded does
not repeat it. Wealth loss compares the current wallet with the oldest of seven
daily-review wallet samples. A positive baseline losing at least the authored
50%, compared by exact integer cross-products, triggers a `wealth-loss` event
and drift once on crossing; recovery or a
changed rolling baseline clears the latch. Both events retain actual cause
references in the player's subjective shock metadata. Daily body, belief and
trait review happens before either controller receives its decision view, so
external players see the same effective drift timing as heuristic players.
External career and goal choices remain under their controller's control.

## 3. Skills: two slots

Floor 1 players have **two skill slots** and three skills to choose from:

| Skill | Use |
|---|---|
| **Combat** | adds to combat power; proficiency grows with won encounters, scaled by danger |
| **Smithing** | weapon upgrades and repair; success chance scales with proficiency |
| **Searching** | finds hidden locations and routes while exploring; reduces ambush damage; improves the accuracy of what is learned about zones |

Slotting a skill is an instant act (`set-skill-slot`). Removing a skill from a
slot **resets its proficiency to zero** (as in canon). That one rule turns
specialization into lock-in: switching careers late is expensive, which makes
early choices matter and makes biographies have chapters.

**Who fills the slots.** Everyone spawns with **Combat in slot 1 and slot 2
empty**. Each career declares the skill it wants slotted (Smith → Smithing,
Scout and Broker → Searching, others → none required). Adopting a career fills
the empty slot with that skill as part of the career-change decision; if both
slots are full, the career's score includes a `slot-switch-cost` consideration
equal to the proficiency that would be lost, so late switches happen only when
the case is strong. Careers therefore gate on *can slot* the skill, not on
*already has* it.

Proficiency is `Permille`-scaled (0..1000), grows with use along a content
curve with diminishing returns.

## 4. Careers

A career is the agent's own chosen *strategy for surviving and mattering in
the death game*. It is not a role the content assigns; it is a decision the
agent makes and can revisit. Being *known* as the best smith is still emergent
(reputation is beliefs other people hold); choosing to be a smith is a cause,
not an outcome.

| Career | Core goals it weights up | Typical slots |
|---|---|---|
| **Frontliner** | Level Up, Upgrade Weapon, Discover (labyrinth), Clear Boss | Combat + Searching/Combat-adjacent |
| **Hunter** | Level Up (moderate), Earn Col via materials | Combat + any |
| **Scout** | Discover, Sell Knowledge | Searching + Combat |
| **Smith** | Practice Craft, Earn Col via services | Smithing + Combat |
| **Broker** | Sell Knowledge, Keep Company (sources) | Searching + any |
| **Merchant** | Trade for Profit, Earn Col | any |
| **Townie** | Stay Safe, Earn Col (low risk) | any |

### Career selection

At each daily review, every career gets a score from considerations over the
agent's view: traits, slotted skills and proficiency, the cost of re-slotting,
wealth, level, beliefs about demand (e.g. "how many smiths do I know of?",
"what are people paying for upgrades?"), what friends are believed to do
(`player-occupation` beliefs), and recent shocks.

The current career keeps its place unless an alternative beats it by the
**switch margin** (content: e.g. +150 score) on **3 consecutive reviews**. Shock
events (a witnessed death, a near death, a betrayal, financial ruin) halve the
margin and the day requirement for that review, which is how sudden life
changes happen, with a recorded cause. The persisted own `recent_shock` stores
its event and time; like witnessed death/betrayal memories, it applies when
its day falls inclusively between the previous review day and the current day.
Witnessed death means the actual `party-member-died` memory from shared combat,
not merely news of a friend dying. Career-change reasons retain the most recent
actual shock event and two leading utility terms within the existing three-slot
limit, weighted by the actual margin reduction.

Day 0: every agent picks an initial career from traits alone, with beta testers
also using their beliefs (they know where the good hunting is). Many will pick
Townie or Hunter; the first deaths and the first rumors move people around.

Career changes are chronicle events with reasons; they are the main chapter
breaks in a biography.

## 5. Goals

```rust
pub struct Goal {
    pub kind: GoalKindId,
    pub params: GoalParams,     // e.g. target level, ItemKindId, LocationId, amount
    pub origin: GoalOrigin,     // Career | Event | Commitment | Relationship
    pub priority: Score,        // recomputed at review
    pub created: SimTime,
    pub progress: Permille,
    pub failures: u8,           // method failures toward this goal
}
```

The persisted protocol `GoalOrigin` records the adoption cause as
`Career(NamedCareer)`, `Event(EventId)`, `Commitment(CommitmentId)` or
`Relationship(NamedPlayer)`. Origin survives projection and snapshot/replay;
re-scoring a goal does not rewrite its original cause.

At most **3 active goals**. Goal generation runs at daily review: the career
proposes goals with weights; traits and state add or suppress some (low HP adds
nothing — that's an emergency, not a goal); relationships can add Keep Company.
Goals are dropped on completion, on `failures ≥ 3`, when estimated feasibility
falls below a threshold, or when displaced by a much higher-priority goal.

### Goal catalog (MVP)

| Goal | Completion | Abandon when | Example methods |
|---|---|---|---|
| **Level Up** (target L) | level ≥ L | 3 failures; boldness drop makes all believed zones too risky | train in a rewarding known zone · party training · find a new training ground · do quest |
| **Upgrade Weapon** (+N) | weapon at +N | no smith known for 3 days and own Smithing absent | commission known smith · self-upgrade · buy upgraded weapon |
| **Acquire Item** (kind) | owns one | believed source exhausted | buy from vendor · do the quest · buy from player |
| **Earn Col** (amount, purpose) | wallet ≥ amount | purpose gone | hunt and sell · sell services · sell knowledge · arbitrage |
| **Practice Craft** (proficiency P) | proficiency ≥ P | Smithing unslotted | take commissions · upgrade own spare weapons |
| **Discover** (frontier) | the target is known | 3 failed explorations | explore zone · explore labyrinth tier · buy a guide |
| **Clear Boss** | boss defeated | (in the MVP the clear ends the run; the final event records who had this goal and wasn't there) | scout boss room · organize raid · join raid |
| **Sell Knowledge** | completed K paid knowledge exchanges this calendar week (5 in the pack) | nothing sellable for 3 days | write guide and sell · offer facts at tavern · sell to known buyers |
| **Trade for Profit** | margin target | no spread believed | buy materials in field towns, sell to smiths |
| **Keep Company** (friend) | — (ongoing while affinity high) | affinity drops; friend dies | invite to party · go where they are · hang out |
| **Stay Safe** | — (ongoing) | boldness rises past threshold | low-risk hunts in the West Field · cheap inn · tavern |

Paid knowledge progress counts one completed paid `Exchange` selling facts or
a guide, even if it transfers multiple fact keys. Gifts do not count. The
player's counter resets when `floor(day / 7)` changes, is exposed as
`knowledge_sales_this_week`, and prevents re-adopting an already completed weekly
goal until the next week.

**Emergencies** are not goals. Low HP, high fatigue or an empty potion stock
preempt everything with a fixed Recover routine (retreat, rest, restock) and do
not displace the current intention; it resumes afterwards. This keeps survival
behavior from eroding plan persistence. Recovery rest uses a visible inn quote.
When short of col, the controller sells only enough owned stack goods at actual
local buyback quotes to cover that fee and already selected purchases. It sells
surplus before reserved materials; urgent recovery can then consume reserved
goods. Needed recovery reserves the current safe inn's quoted fee before
optional potions, and skips optional armor. It uses the actual wallet, without
assuming future sales or inventing free rest. After an observed group-rest `InsufficientCol`, a member that can fund
its own quoted inn may leave the group and rest alone. This is a response to
the failed shared payment, rather than a rule to dissolve resting parties.
A recovering follower keeps a compatible advertised group route when it
matches its own known safe recovery/supply first hop, or a safe group rest
that its own quote makes affordable. Incompatible or unadvertised recovery
can require leaving.
Followers budget the leader's current advertised hunting work rather than an
abandoned private hunt. Waiting together remains compatible across different
wait durations, while due commitments still enforce their travel horizon.

Ordinary hunt preparation budgets fatigue only to the earlier of the emergency
threshold and attack-penalty onset. Hunt hours use that remaining budget, the
authored hourly fatigue cost and existing episode/verb caps. If even one hour
cannot fit, the agent uses quoted inn recovery while preserving its intention.
This preparation does not lower the global health-emergency threshold; zero
hourly hunt fatigue adds no fatigue-duration cap.

Income hunt loops stop their repeated hunt when the emergency fatigue limit is
reached or the safe budget cannot fit another hour, then return and sell before
rest resets fatigue. A new hunting cycle prepares at the inn before departure
when needed. Preparation looks through known planned travel to the next actual
work step, including pending hunting steps; another time-consuming work step
stops that lookahead. It never assumes an unknown route. Zero hourly hunting
fatigue leaves the fatigue-duration behavior unchanged. This lookahead applies
to independent plans, including private work resumed after leaving a group.

## 6. Methods (HTN-lite)

A method is a content-defined template that achieves a goal:

```kdl
method "commission-known-smith" for="upgrade-weapon" {
    consider "knows-a-smith" gate=#true
    consider "can-afford-upgrade"
    consider "trust-in-best-smith"
    consider "distance-to-best-smith"
    min-minutes 240

    step "earn-col" kind="subgoal" amount=(sel)"upgrade-price-estimate"
    step "travel" to=(sel)"best-known-smith-location"
    step "propose" to=(sel)"best-known-smith" what="commission"
    step "attend"  commitment=(sel)"pending-commission"
}
```

- **Steps** are a verb, an instant act, or a subgoal (one level of subgoal
  only — no deep recursion).
- **Parameters** come from **selectors**: named Rust functions over
  `AgentView` (e.g. `best-known-smith`, `best-hunting-zone`,
  `nearest-safe-town`). Selectors read beliefs, never truth.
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
  until, goal, target }`. After each completed episode, the next decision evaluates the
  condition against the refreshed subjective view: advance when true; otherwise
  repeat the action. Repetition never reads world truth and survives emergency
  recovery and snapshot/replay. Instant acts, attendance macros and subgoals
  cannot carry `until`. A repeated hunt resumes at its previous bound travel
  destination after a recovery detour; recovery never silently changes the
  hunting ground. Cardinal rejects unknown or inadmissible conditions
  rather than accepting an unevaluated string.
- **`attend(commitment)`** is not a verb but a built-in step macro: travel to
  the commitment's location (if not there), then `wait` until the player's
  obligations in it are terminal or the window closes. Exchanges, payments and
  returns execute automatically on co-location; an `Upgrade` obligation is met
  by the smith's own `upgrade` action.
  Following a proposal or raid announcement, it binds that exact agreement.
  Raid announcements match the organizer, boss, location and advertised window;
  an unrelated invitation cannot satisfy raid attendance. Missing evidence
  leaves the step pending until ordinary bounded failure and replanning.
- **`min-minutes`** is the minimum time an intention using this method is
  protected from voluntary re-selection (failures and emergencies still break
  it).

Training methods select `best-training-zone` from known danger beliefs and
route knowledge, checking the authored danger-to-XP curve against the agent's
level and visible party maximum. A zone with zero expected training XP is
inadmissible for training; a cash hunt there can still be worthwhile. A bound
level-training hunt rechecks its current source against the highest visible
own-party level and replans when its subjective XP share becomes zero.
Material/cash hunts and completed child goals keep their distinct purposes. With no
rewarding training source, Level Up and boss preparation can travel to and
explore an admissible frontier. Discover may use one Level Up subgoal before
travel and exploration when the frontier needs more training; ordinary risk
gates still apply. Information purchases require a missing relevant fact and
affordable payment rather than repeating purchases of known information. The
requested key must be advertised in the buyer's inbox or come from a remembered
Told/Guide source that is presently local; knowing someone's occupation or a
location's existence does not prove information stock. Stored tavern plans
select a local session that has not elapsed and wait within the maximum episode
duration when the next session is farther away.

Level Up and Clear Boss have optional two-step armor-preparation methods:
travel to a known supplier, then buy armor. Suppliers come from visible local
quotes or confident price beliefs with known routes. A purchase must fit
uncommitted col and offer strictly greater base defense than the best owned or
equipped armor; ordinary training remains available when funds are insufficient.
Owned armor selection ranks base defense, including legal zero-durability armor,
then ascending item ID. Equipping armor does not skip weapon repair.

Working owned weapons are compared by actual base attack plus per-plus attack,
against the worn weapon's effective contribution (halved when broken). A
stronger quest reward can therefore replace a starting weapon at the same
upgrade level. Both equipment paths use the shared Buy/Equip acts.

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
find-source method travels to an admissible frontier and explores; unrelated
hunting is not treated as progress toward the missing material.

Boss-room scouting additionally requires the authored raid-readiness level;
under-level preparation uses training and frontier discovery. Party training
proposes an invite, attends that exact agreement, then travels and hunts.
Delivery alone does not complete the agreement: refusal, expiry or break counts
as a plan failure.

An organizer must know a complete route to the boss room before announcing a
raid. Knowing the destination alone does not make the mission executable;
missing routes leave frontier discovery available instead.

A formed raid's member can choose the authored continue-formed-raid method for
Clear Boss without creating another meeting or sign-up. Its gate uses the actor's
own raid membership and readiness level; travel targets that raid's designated boss
through known routes. Existing utility comparisons, protection and recovery
still apply. Boss-fight planning uses the authored fight duration bounded by the
maximum episode length.
For a follower with an existing Clear Boss goal, an advertised first hop along
its known route to the raid's boss, or a fight at that known room, contributes
that goal's priority to the value of staying. Unknown routes, detours and
waiting add no goal benefit. Stronger alternatives and the existing health,
risk, level and commitment safeguards can still cause departure.

The knowledge prospecting method introduces the actor at a tavern, hangs out,
then proposes a paid fact exchange and attends it. It requires valuable held
information; meeting customers alone does not complete an information sale.

The MVP needs roughly 25–35 methods across the 11 goal kinds.

## 7. Considerations (utility)

A consideration is `input → curve → weighted score`:

```kdl
consideration "zone-risk-fits-boldness" {
    input "believed-zone-danger-minus-risk-tolerance"
    curve "risk-acceptance"     // e.g. (−300, 1000) (0, 800) (200, 100) (400, 0)
    weight 900
}
```

- **Inputs** are named Rust functions over `AgentView` returning `i32`. An
  input may take one typed argument (a skill, a location, an occupation), bound
  in the consideration definition: `input "can-slot" arg="smithing"`.
- A method's score is `goal.priority + Σ weight × curve(input) / 1000`.
- A consideration marked `gate=#true` vetoes the method when its curve returns
  0 (e.g. "knows a smith").
- Every scored term is kept as `(ConsiderationId, contribution)`; the top three
  by magnitude become the **reason codes** of the chosen intention.

### Input functions (MVP set, ~30)

Self: `level`, `hp-fraction`, `fatigue`, `wallet`, `weapon-plus`,
`weapon-durability`, `proficiency(skill)`, `slot-switch-cost(skill)`, `days-in-career`, `trait(t)`.
For an unknown unsafe destination, risk starts with the lowest positive
high-confidence wilderness danger belief, or the player's own level if none
exists. It adds the content-authored uncertainty curve evaluated at the known
route's travel duration. A safe origin's zero danger never becomes the
wilderness baseline; no remote encounter truth enters this estimate. Reliable positive remembered routes
keep both endpoint locations known, including a safe waypoint after returning
home. `friend-to-accompany` selects an actual friend; it has no stranger
fallback, while party recruitment can select local players.

Beliefs: `believed-zone-danger(z)`, `believed-zone-danger-minus-risk-tolerance`,
`knows-location(l)`, `known-smith-count`, `believed-upgrade-price`,
`believed-material-price(item)`, `unsold-valuable-facts`,
`frontier-known` (labyrinth tier), `believes-raid-meeting`,
`boss-pattern-confidence`. Social: `trust(p)`, `affinity(p)`,
`friends-in-occupation(o)`, `friends-at(location)`, `party-size`,
`known-reliability(p)`. Commitments: `minutes-until-next-obligation`,
`obligation-value`. Shocks: `days-since-witnessed-death`,
`days-since-betrayal`.

### Selectors (MVP set, ~20)

`best-hunting-zone`, `safest-hunting-zone`, `nearest-safe-town`,
`best-known-smith`, `best-known-smith-location`, `best-buyer-for(item)`,
`best-seller-of(item)`, `frontier-target`, `quest-for(goal)`,
`friend-to-accompany`, `party-candidates`, `raid-meeting`,
`upgrade-price-estimate`, `pending-commission`, `guide-content`,
`fact-buyers`, `tavern`.

## 8. Intentions

```rust
pub struct Intention {
    pub goal: GoalSlot,           // which active goal, or Obligation(CommitmentId)
    pub method: MethodId,
    pub step: u8,
    pub bound: SmallVec<[Binding; 8]>,
    pub started: SimTime,
    pub protected_until: SimTime, // started + method.min_minutes
    pub assumptions: SmallVec<[FactKey; 4]>, // beliefs the plan relies on
    pub reasons: [Reason; 3],
}
```

### When an agent reconsiders

1. **Step failed** (`apply` or a resolver returned a `Failure`). Count a failure
   on the goal, then replan.
2. **Assumption broken.** When a belief in `assumptions` changes value or drops
   below the confidence threshold, the intention is marked dirty. Example: the
   agent hears the smith it is walking toward has died.
3. **Obligation due.** A commitment's window opens within its travel time.
4. **Goal completed.**
5. **Daily review.**
6. **Voluntary**: only after `protected_until`, and only if the best alternative
   beats the current intention's score plus the **inertia bonus** (content,
   e.g. +200).

When a method cycle ends but its goal remains unfinished, the same method may
renew its steps if its consideration gates and assumptions remain valid and
its first executable step is feasible. Renewal refreshes bindings and
assumptions while preserving `started` and `protected_until`; it grants no new
protection window. Ordinary alternatives can still replace it by the usual
margin once protection expires. A retained refusal blocks the identical
proposal to that peer until its actual window ends; a different purpose or
partner can still bind. After the exact record is evicted, a refusal memory
provides only a bounded peer pause from its actual response timestamp, using
the authored maximum episode duration. Real goal completion, failure or broken
assumptions ends that intention identity.

Otherwise the agent takes the next step. This is the whole anti-thrash
mechanism: persistence is the default and has to be beaten, with the reason
recorded.

## 9. The decision procedure (one wake)

```
decide(view):
  1. Inbox: for each message in arrival order
       - information → belief update (knowledge-and-social.md §3)
       - proposal → evaluate_proposal → reply act (accept/refuse, with reasons)
       - replies to my proposals → update pending commitments / plans
  2. Emergency? → Recover routine (does not replace the intention)
  3. Obligations: for each commitment whose window opens within travel time
       keep = keep_score(c)            // §11
       alt  = best alternative intention score
       if keep ≥ alt → obligation becomes the intention (attend; or upgrade, for a smith's commission)
       else if early enough → withdraw act (smaller penalty)
       else → let it lapse (broken at deadline)
  4. Intention valid and protected or not beaten? → next step
     else → replan:
       candidates = for each active goal, for each method: score (gates first)
       pick max by (score desc, method id asc); record reasons
  5. Opportunistic instant acts (social policy, §10)
  6. Return Turn { acts, action }
```

### Placeholder policy (M2 only)

Before M3, agents use a fixed policy: hunt the zone matching their level band,
return to town when fatigued or hurt, rest, repeat. It exists only to calibrate
zone difficulty and is deleted in M3.

## 10. Social policy (opportunistic acts)

Step 5 evaluates **offer storylets** ([STORYLETS.md](../STORYLETS.md)): authored
social situations matched against the agent's own view, each casting its roles
from beliefs and perception and producing a `propose` or `tell` act. Every
matching offer is a candidate act scored by its considerations (traits and
career); the best one or two above a threshold are added to the turn, with
ascending IDs only as the final tie-break. The
human and MCP players see the same matches as suggestions. Optional offers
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

Party invitation selection also requires own trust plus affinity at least
zero, or no relationship edge. Expired refusal cooldowns do not erase a soured
relationship; actual relationship repair can restore eligibility. The same own
view predicate governs leaving for a soured relationship, and explicit external
proposal permissions remain unchanged.

Service occupation announcements use ordinary Tell acts to local recipients
outside the speaker's own party, ordered by the speaker's familiarity (absent
edge means zero) and then player ID. They do not inspect recipients' minds or
maintain an introduction ledger.

The MVP set (≈ 10–15 storylets) covers at least:

| Storylet | Matches when |
|---|---|
| Offer facts for sale | Broker/Scout career, co-located players, unsold valuable facts |
| Offer materials | Hunter/Merchant, co-located known buyer, holding materials above own needs |
| Invite to party | remaining bound plan includes hunt, exploration, boss combat or unsafe travel; actor ungrouped or an unsuspended party leader with fewer than 6 members; no raid; candidates present |
| Propose meeting | needs something from a remote friend (trade, delivery) |
| Warn / share news | witnessed a death or learned a high-danger fact, sociability high |
| Announce raid | Frontliner, knows boss room and a complete route there, believes enough players are strong enough, boldness + ambition high |
| Ask for material | own commission or upgrade is short of a material; a present player is believed to source it |
| Ask for escort | wants to travel through a zone above own risk tolerance; a present, stronger, trusted player |

Because these are content, adding a new kind of social initiative ("ask a
broker about the boss", "offer to repay a debt early") is an authoring task,
not an engine change. They are intentionally few in the MVP. Most social contact happens through the `hang-out`
verb at taverns, which resolves contacts in bulk. Automatic news exchange and
the warn/share-news initiative are disabled in the current MVP by
`gossip-facts = 0`; explicit Tell, occupation introductions and paid knowledge
transfers remain available
([knowledge-and-social.md §4](knowledge-and-social.md#4-gossip)).

## 11. Evaluating proposals and keeping promises

### Responding to a proposal

```
accept_score = value_to_me(proposal)                     // content per proposal kind
             + trust_term(sender)                         // direct edge, else reputation belief
             + affinity_term(sender)
             − risk_term(proposal)   × (1000 − boldness)
             − conflict_term(proposal vs current intention & obligations)
accept if accept_score ≥ threshold(kind)
```

The terms are recorded as reason codes on the reply. A refusal whose top reason
is a memory of a broken commitment is exactly the "Bob refuses Alice" chain from
the vision, and worldlab can show it. Selling the sole equipped weapon also
includes lost progress on gear-dependent goals in the opportunity cost; enough
compensation can still make the sale worthwhile.

### Keeping a commitment

```
keep_score = base_obligation(kind)
           + loyalty × k_loyalty
           + Σ over counterparties (trust + affinity) × k_rel
           + expected_reputation_cost        // how many people are likely to hear
alt_score  = score of the best non-obligation intention right now
```

Break when `alt_score > keep_score`. A greedy, low-loyalty agent with a lucrative
alternative and weak ties will flake; a loyal one with friends in the party will
show up even when it is costly. Withdrawing before the window opens is a
separate, cheaper failure (smaller trust penalty) and agents prefer it when they
see the conflict early.

## 12. Reason codes

```rust
pub enum ReasonRef {
    Consideration(ConsiderationId),
    Belief(FactKey),
    Memory { about: PlayerId, slot: u8 },
    Commitment(CommitmentId),
    Event(EventId),         // a shock, a death
    Trait(TraitId),
}
pub struct Reason { pub r#ref: ReasonRef, pub weight: i32 }
```

Top three by absolute weight are stored on every intention and attached to
chronicle entries for career changes, goal adoption/abandonment, commitment
breaks, refusals, and party departures. That is ~60 bytes per significant
decision and is what makes `worldlab why` possible without a replay. Full
breakdowns (every term) are Tier 3, regenerated on demand.

## 13. Anti-flatness metrics

Computed by `worldlab` per run:

| Metric | Target |
|---|---|
| Intention switches per agent-day (voluntary) | < 3 |
| Share of waking time spent on an intention aligned with the career | > 60% |
| Median intention duration | > 4 sim-hours |
| Careers held by ≥ 1 agent | ≥ 5 of 7 |
| Career changes per agent per 30 days | 0.3–1.5 (too few = static, too many = thrash) |
| Distinct method sequences among sampled biographies | high; flag if 80% of agents share one 5-gram of methods |

## 14. A day in the life (illustrative)

Haru (bold 620, ambition 540, curiosity 300, sociability 710, loyalty 680,
greed 220), day 6, career Hunter, slots Combat + Searching.

- 06:10 wake in Horunka. Goals: Level Up (8), Keep Company (Mei), Earn Col (600
  for armor). Intention: party grind in the forest with Mei and Taro (method
  `party-grind`, protected until 10:00).
- 06:10–09:40 party hunt in Horunka Forest. Resolver: four hard fights won (11 kills), Taro drops to
  6% HP, survives. Haru's Searching proficiency triggers the discovery of an
  unmarked trail → belief `location-exists(hidden-hollow)` (observed).
- 09:40 wake. Inbox: Ren offers to buy boar hides. Accepts (trust 410, fair
  price) → commitment: meet in Horunka 18:00. Taro's near-death becomes
  drift for Taro, not Haru.
- 09:40 replan? No: intention still valid. Next step: hunt again.
- 13:00 returns, sells hides to vendor except those promised to Ren.
- 18:00 attends the meeting. Ren doesn't come (he found a better buyer in
  Tolbana). Commitment broken by Ren at 20:00 → Haru: trust in Ren −150,
  memory "broke a deal", belief `reputation(Ren, unreliable)`.
- 20:00 hang-out at the Horunka tavern: tells Mei and two others about the
  hollow (sociability high, greed low) and about Ren.
- Day 9: Ren proposes a party for the labyrinth. Haru refuses; top reason:
  `Memory{about: Ren, slot: 0}` (−420).

This illustrates the architecture with automatic gossip enabled. The current
MVP retains the goals, commitment lifecycle and relationship consequences,
while knowledge transfer uses explicit Tell, sales and guidebooks.
