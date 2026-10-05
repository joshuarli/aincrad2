# World enrichment

Status: **plan, nothing built.** This document opens a campaign that makes the people
of the first floor into individuals with bodies, tastes and habits, and gives them a
life outside fighting: catching, cooking, eating, drinking, resting, playing. It also
puts a recognisable cast among them.

> **Scope change.** Food, drink, cooking, leisure, a point-bought character sheet and a
> canon cast become part of the MVP. That supersedes "Hunger, cooking" in the
> out-of-scope list of [mvp/README.md](mvp/README.md), the "More professions" item of
> Phase 2 in [ROADMAP.md](ROADMAP.md), and the wording "no metabolism" in principle 2
> of [VISION.md](VISION.md). Those are edited when the first milestone lands, not
> before. Housing, marriage, tailoring, auctions, crime and guilds stay where they are.

The campaign has three subcampaigns that share two primitives:

| | Subcampaign | What it adds |
|---|---|---|
| **A** | The good life | stress that matters in both directions; meals, drink, coffee; fishing, cooking, brewing; pastimes; habits and dependence |
| **B** | Who a person is | a character sheet bought from a point budget: temperament, gifts and flaws in levels I to V, a background, and lifestyle traits earned by living |
| **C** | The cast | authored canon characters (Kirito, Asuna, Klein, Argo, Diavel and others) with fixed sheets and fixed ties, and unscripted lives |

## 1. Why this is not decoration

Principle 2 says every system earns its place and that we do not simulate bathroom
schedules. It still holds. What changes is the judgement that food and leisure are
decoration. In a death game where people are trapped for years, what they do between
fights is most of who they are, and canon agrees: the bath Asuna would pay anything
for, the black bread with cream, Kirito asleep in the grass, Nishida's lake.

The test each piece below has to pass is the one the roadmap already sets for a new
profession: **it must create demand for at least two things that already exist.** And
the line we still do not cross: nothing here is a meter that kills. Nobody starves.
There is no spoilage, no nutrition table, no thirst. A person who eats badly and never
rests is worse at everything and unhappier, and that is the whole of the punishment.

What the campaign is for, in the terms of the north star: a biography that today reads
"hunted, was hurt, rested, hunted" should be able to read

```
a kendo-club second-year, quick and stubborn · lost a friend to the nepents on day 4 ·
drank at the Tolbana tavern nine nights running · promised, drunk, to join a raid, and
went · came back with a bad knee · took to fishing the millrace with the old man who
sold her bait · her trout fed the second raid the night before it left · never touched
ale again
```

## 2. The two primitives

Everything in A and B is content on top of these. If they are right, a new dish, vice,
trait or pastime is a KDL entry and never a code path.

### 2.1 Person stats and modifiers

Today a rule that wants to know how fast someone tires or how hard a death hits them
reads a tuning constant. Instead, each such number becomes a **person stat**: a closed
set, defined in Rust, of the quantities the world's resolvers and the agents'
considerations read about a person.

A first list, to be cut down to what something actually reads:

| Group | Stats |
|---|---|
| Body | `fatigue-rate`, `rest-rate`, `mending-rate`, `hp-recovery`, `alcohol-tolerance` |
| Nerve | `stress-gain`, `stress-fade`, `shaken-at`, `leisure-need` |
| Learning | `xp-gain`, `proficiency-gain(skill)`, `family-gain(weapon type)`, `belief-capacity` |
| Craft | `quality(skill)` (a shift in the grade of what a skill produces), `yield(skill)` |
| Dealing | `haggle`, `warmth-gain`, `persuasion` |
| Taste | `enjoys(pastime)`, `enjoys(food group)`, `habit-gain(substance)` |
| Fight | the battle attributes (`might`, `agility`, `endurance`, `perception`, `will`) and named build nodes, passed through the bridge |

A **modifier** changes one stat by a flat amount or a permille scale, exactly as a
battle status modifies a battle stat today. A person's value for a stat is the base
from tuning, then every modifier that applies, in a fixed order (flat, then scale,
ties by source id). Modifiers come from three sources only: **traits** (§4),
**conditions** (§2.2), and later, titles or gear if we want them.

This is the piece that makes B cheap. "Hardy II" is not a branch in the mending code;
it is `modifier stat="mending-rate" kind="scale" amount=150 per-level=#true`.

### 2.2 Conditions

A **condition** is to the world what a status is to a fight: a named, timed state on a
person, defined in content, that carries modifiers.

```kdl
condition "well-fed" slot="meal" {
    describe "A proper meal sits well. Tires more slowly and mends a little faster."
    lasts-minutes 600
    grades 5                       // the grade of the dish is the intensity
    modifier stat="fatigue-rate" kind="scale" amount=-40 per-grade=#true
    modifier stat="mending-rate" kind="scale" amount=30 per-grade=#true
    enters-fight-as "well-fed"     // a battle status of the same name, checked by check-bridge
    then "peckish"                 // what it becomes when it runs out
}
```

- **Slots.** A condition may name a slot (`meal`, `drink`, `stimulant`, `mood`). A new
  condition in an occupied slot replaces the old one. This is what makes a daily
  routine a small puzzle with a right answer per person: one meal, one drink, one
  stimulant.
- **Chains.** `then` names what follows: drunk becomes hungover, well-fed becomes
  peckish, grieving becomes nothing.
- **Into a fight.** A condition may name the battle status it enters a fight as. The
  bridge applies it at the start; the fight never writes a world condition back except
  through the stress it already carries out.
- **Cost.** Expiry is one scheduler event per condition, never a poll. A person holds
  at most eight; about 64 bytes.
- **Told.** Every condition has a `describe` line. The report's explainers, the text
  client and MCP all read that one line.

Conditions planned (each one content, listed in the sections that use them): fed and
unfed states, tipsy, drunk, hungover, alert, jittery, craving, grieving, worn down, in
good spirits, clean and rested, food-poisoned.

### 2.3 Three smaller additions the primitives need

- **Grade.** A stackable thing gets a quality grade from 0 to 5 (shown as stars). A
  stack is keyed by kind and grade. Rarity says what a thing *is* (a rainbow trout is
  uncommon); grade says how good *this one* is (a fine one, a poor one).
- **Habit.** One number per substance or pastime a person can come to depend on
  (alcohol, caffeine, dice): it rises with use, falls by the day, and at authored
  thresholds turns into tolerance and then dependence (§3.5). At most four per person.
- **Batch.** A thing that takes days to become itself (a cask of ale, a smoked ham): it
  belongs to someone, sits somewhere, and is ready at a known time. One scheduler event.

## 3. Subcampaign A: the good life

### 3.1 Stress, in both directions

Stress exists (0 to 100, fades 10 a day, at 60 nerve is shaken, it is carried into and
out of every fight). Two things are missing: almost nothing but a fight raises it, and
nothing but a bed lowers it.

**What raises it**, as a content table like trait drift, each row reading `stress-gain`:

| Cause | About |
|---|---|
| a friend died (by how warm the tie was) | +20 to +45, and *grieving*: stress does not fade for some days |
| saw someone die in the same fight | +25 |
| came out of a fight below a tenth of their life | +20 |
| was betrayed, or broke their own word | +15 |
| a debt of theirs came due unpaid | +10 |
| slept rough, or ate nothing proper all day | +5 a day |
| in want of something they depend on | +8 a day in place of the fade |

**What it does**, beyond the shaken retreat that exists:

| Level | State | Effect |
|---|---|---|
| under 20, with a meal and a pastime in the last day | *in good spirits* | learns a little faster, warms to people faster, work comes out a grade better at the margin |
| 60 and over | *shaken* (exists) | breaks off fights early |
| 80 and over | *worn down* | sleeps badly (rest restores less), work a grade worse, weighs safety over ambition |
| 100 | *broken* | will not leave town for some days; told in the chronicle; friends can see it |

We do not model self-harm. A broken person withdraws; that is all.

**What lowers it** is the rest of this subcampaign. The daily fade stays, so a person
left alone does recover. Leisure is faster, and it is the only way to *good spirits*.

### 3.2 Pastimes

A **pastime** is a content-defined way of spending an hour or an evening.

```kdl
pastime "bathe" {
    describe "A long hot bath. Few inns have one, and those that do charge for it."
    at "bathhouse"                  // a location feature
    fee 40
    eases-per-hour 14
    leaves "clean-and-rested"
    enjoys "calm" 300               // which tastes like it more
    alone-or-together "either"
}
```

What a pastime is worth to a given person on a given day is
`eases-per-hour × enjoys(pastime) × freshness × company`:

- `enjoys` comes from the person's traits (§4): the timid like baths and fishing, the
  bold like sparring and dice, the sociable like anything in company.
- **Freshness** falls each time the same pastime is repeated within a few days and
  recovers with time. Nobody fishes seven days running unless they love it. A favourite
  still emerges, and becomes a lifestyle trait (§4.4).
- **Company** multiplies it when someone warm is there. An outing is a proposal like
  any other ("fishing at the mere, tomorrow morning"), so it is a commitment that can
  be kept or broken, and it warms the tie when kept.

Pastimes for Floor 1:

| Pastime | Where | Costs | Also gives | Who likes it |
|---|---|---|---|---|
| **Fishing** (§3.3) | any water | bait, time | fish, Fishing skill | calm, patient, curious |
| **A proper meal out** | tavern, inn | the meal | the fed condition | everyone; gourmands most |
| **Drinking** (§3.5) | tavern session | the drinks | talk, loosened tongues | sociable, bold, grieving |
| **A bath** | bathhouse (Tolbana has one; a farmhouse room near Horunka rents one) | fee | *clean and rested* | calm; a few people a great deal |
| **A nap in the grass** | a safe field in daylight | time | fatigue back | loners, the easy-going |
| **Sparring** | any safe place, a willing partner | time, a little durability | a little weapon-family practice; a real first-strike duel in the battle engine, told like any fight | bold, ambitious, competitive |
| **Dice** | tavern session | stakes | money moves between players; a habit (§3.5) | bold, greedy |
| **A view** | a scenic place, found by exploring | travel | a place worth telling friends about (a fact) | curious |
| **Eating together** | anywhere with food | the food | the same dish for everyone present, and warmth all round | sociable, loyal |

Existing verbs carry most of this: `hang-out` is already the tavern, `use` already
consumes, `propose` already makes an outing. New verbs: `relax(pastime)`,
`fish`, `cook`, `brew`, `spar` (a proposal kind), `share-meal`.

### 3.3 Fishing

- **Waters.** A location may have a water with a catch table. Each entry is a fish, its
  weight in the draw, the proficiency below which it never bites, and optionally an
  hour range and a bait. A water holds a stock that the day refills, like a hunting
  ground's spawn pool, so a crowded bank yields less and nobody can farm a pond.
- **The verb.** `fish(hours)`: each hour draws catches from the table (`Fishing`
  stream). Proficiency moves the draw toward the rare end, raises the grade of what is
  caught, and lowers the share of empty hours. A rod (three tiers, bought) shifts
  grade; bait (bought, or from what hunters bring in) opens table entries.
- **The skill.** Fishing is a skill like the other three. Anyone may fish without it
  slotted, as someone with no proficiency who cannot improve and cannot catch what
  needs any. That rule is general (§3.6).
- **It is rest.** An hour fishing eases stress as a pastime, costs almost no fatigue,
  and is safe. It is the first way a timid person can earn without risking their life.
- **Knowledge.** A hidden pool is a place found by exploring, with a better table. It
  is a fact, so it can be kept, told, sold, or written in a guide. A catch table is
  learned by fishing it; "rainbow trout rise at the millrace at dusk" is a fact too.
- **The one that got away.** Each large water has one named fish at the top of its
  table, far beyond a beginner. Landing it is a chronicle event with real weight, and
  several anglers wanting it is a rivalry nobody wrote.

Floor 1 vocabulary (simple, freshwater, nothing exotic):

| Rarity | Fish |
|---|---|
| poor | mud minnow, pond loach |
| common | silver sardine (shoals in the mere), river dace, brown perch, pond carp, crayfish |
| uncommon | rainbow trout, speckled char, whiskered catfish, river eel |
| rare | golden koi, moonscale salmon, glass pike |
| epic, one per water | the Old King of the Mere; the Millrace Widow |

### 3.4 Food and cooking

**Eating.** A meal gives a fed condition in the `meal` slot for about ten hours, at the
grade of the dish. Beside the grade's general benefit, a dish has one **savour** from
its main ingredient: fish sharpens (perception), red meat strengthens (stamina in a
fight), greens and broth mend, sweet things lift the mood (a little stress eased at
once). Eating the same dish again within a few meals gives its savour at half
strength, so a varied table is worth more than a rich one.

A person whose fed condition has run out is *peckish*: no penalty beyond the lost
benefit. A full day without a proper meal is *hungry*: stress does not fade and
fatigue comes faster. That is the floor. It never gets worse.

**What there is to eat**, from least to most:

| Tier | What | Where from |
|---|---|---|
| 0 | raw ingredients | edible, ends hunger, no benefit, some risk (raw river fish, an unknown mushroom) |
| 1 | plain fare: black bread, porridge, small beer | any inn, a few col; the money sink that makes eating better worth paying for |
| 2 to 3 | tavern cooking | system taverns, fixed menu, fair price |
| 2 to 5 | what a player cooked | only as good as the cook and what went in |

**Ingredients** come from four places, each one giving an existing activity a second
market: fish from anglers; meat from hunters (boar loin, wolf haunch, hare, as new
drops beside hides); herbs, mushrooms, cress and wild honey found while exploring
(Searching finds more and better); staples (flour, salt, butter, eggs, cream, rice)
from the grocer for col.

**Cooking.** `cook(recipe)` at a kitchen (inns rent theirs by the hour; a campfire
serves for the simplest recipes) turns ingredients into servings.

```
grade = min( ingredient grade + recipe bonus,          // what the food could be
             cook's reach )                            // what this cook can get out of it
cook's reach = 1 + (Cooking proficiency − recipe difficulty) / 150, clamped 1..5
```

- **Cooked is always better than raw.** The worst outcome of any recipe is grade 1.
- **A great ingredient needs a great cook.** A grade-5 golden koi in a novice's hands
  becomes a grade-1 "overdone koi": the fish is spent and the cook learns something.
  So whoever lands a rare fish goes looking for the best cook they have heard of, and
  the existing commission (entrust, pay, return) is exactly that errand.
- **Recipes are knowledge.** A recipe is a fact: learned from an NPC, found by trying
  combinations, told to a friend, sold, or written in a guide, which makes a cookbook.
  A secret recipe is as real as a secret hunting ground. (Canon has Asuna working out
  soy sauce from what the game had; here that is a recipe someone discovers first.)
- **Reputation.** "Ate at Kaede's: four stars" is a fact people hold and repeat. Being
  known as the cook is emergent, as being known as the smith is.
- **A pot feeds a party.** A recipe makes several servings. Eating together before a
  raid gives everyone the same condition and warms every tie in the room.

Floor 1 dishes, to set the tone: black bread; black bread with cream (the cream is a
quest reward, as in canon); boar skewers; hunter's stew; grilled rainbow trout with
herb butter; sardines on toast; eel over rice; fisherman's chowder; mushroom soup;
honey cakes; salt-baked koi; the Old King, served whole.

### 3.5 Drink, coffee, and what they cost

**Stimulants** (`stimulant` slot): coffee, strong tea. *Alert* for some hours: tires
later, notices more (Searching, and perception in a fight). A second cup while alert
gives *jittery* instead (worse aim). A caffeine habit forms easily and costs little: a
morning without it is a dull headache and a slow start. This is the routine buff
everybody ends up paying for, which is the point.

**Drink** (`drink` slot): small beer, barley ale, cider, honey mead, table wine, plum
wine, a clear spirit. Each has a strength and a grade.

| State | Reached by | Good | Bad |
|---|---|---|---|
| *tipsy* | a drink or two against `alcohol-tolerance` | stress eases now; warms to company faster; a little bolder | slightly worse aim and reading in a fight |
| *drunk* | past tolerance in one evening | a great deal of stress eased; forgets grief for a night | talks: may tell a fact they were keeping; agrees to things: proposals are judged loosely; cannot do skilled work; dangerous in a fight |
| *hungover* | the morning after drunk | nothing | tired, dull, stress will not fade till noon |

The two behaviours under *drunk* are where the stories are. A kept secret leaks at a
tavern table. A raid sign-up or a loan made at midnight is a real commitment in the
morning, to be kept sober or broken.

**Dependence.** Each drink raises the alcohol habit; each day lowers it.

1. **Tolerance**: past a first threshold it takes more to get the same ease, so the
   habit costs more col.
2. **Dependence**: past a second, a day without is *craving*: stress rises instead of
   fading and hands shake (aim, craft grade).
3. **Getting out**: enough dry days in a row and it lifts. A warm friend who sees it
   may ask them to stop, which is a proposal, and a promise.

How fast the habit builds is a person stat, so it differs by person (§4): some people
can drink every night and some cannot touch it. Gambling uses the same habit primitive
with different numbers.

**Brewing** is the third new skill. `brew(recipe)` at a brewhouse starts a **batch**:
ingredients in, a fee paid, bottles out in some days, graded by the brewer's
proficiency and what went in. Wine and mead gain a grade if left longer, up to a cap,
so a patient merchant can lay stock down. One skill covers ale, wine, mead and
spirits as recipe families; a brewer and a winemaker are the same hands with
different knowledge.

**Age.** Sheets carry an age (§4). People under twenty do not drink: they carry
*abstainer* from the start. This matches canon's cast, most of whom are children.

### 3.6 Skills, slots and careers

Six skills now compete for slots: Combat, Smithing, Searching, Fishing, Cooking,
Brewing.

- **Untrained use.** Any skill may be used without a slot, at zero proficiency that
  never grows. Anyone can fish for minnows or burn a skewer. Mastery costs a slot.
- **Slots.** With two slots and six skills a frontliner can never also be a cook, and
  canon's Asuna is both. Recommendation: adopt canon's curve, a third slot at level 6,
  as content. People who never fight stay at two, so a townie's choice stays hard.
  (Decision 3 below.)
- **Careers** gain three: **Angler**, **Cook**, **Brewer**. Townie stops being the
  career of doing nothing. Merchant gains food and drink to trade.
- **Agents.** A new goal, *live well*, competes with the others, weighted by stress,
  spare col, taste, and how long since anything pleasant. Preparing for a hunt or a
  raid includes eating first when the person can afford it. How much of an income goes
  on the table is the person's living standard: a function of wealth, greed and taste.

### 3.7 The economy this makes

| New demand | Met by | Existing activity it pays |
|---|---|---|
| meals worth eating | cooks | hunters (meat), anglers, scouts (forage), grocers (sink) |
| fish | anglers | scouts (hidden pools as knowledge), vendors (rods, bait) |
| drink | brewers, taverns | cooks' suppliers; merchants (aged stock) |
| a place to cook, brew, bathe | system facilities | a steady col sink that scales with wealth |
| a good cook for a rare thing | commissions | the commitment and reputation systems, unchanged |

Target, to be tuned by batch and not asserted here: a working adventurer spends
between a sixth and a quarter of a day's income on food, drink and leisure; a careful
one half that; nobody is priced out of plain fare.

## 4. Subcampaign B: who a person is

### 4.1 The sheet

Today a person is six numbers drawn from triangles. They become a **character sheet**:

| Part | What it is | Bought with points | Changes in play |
|---|---|---|---|
| **Background** | who they were outside: age, and one of a short list of lives | yes | never |
| **Temperament** | the six existing axes, each now a pair of named ends in levels | yes, where an end is an advantage | drifts on shocks, as now, at most two levels |
| **Gifts and flaws** | innate advantages and their opposites, in levels I to V | gifts cost, flaws refund | never |
| **Lifestyle** | what living has made of them | no | earned and lost |

Every trait, of any kind, is content: a name per level, a `describe` line, a cost, and
modifiers on person stats. Decision code keeps reading `trait(boldness)` as a permille;
a level is just where on that scale the person stands and what they are called.

### 4.2 Points

- Everyone is built from the same **budget** (a tuning number; 20 to start). The
  generator draws a background, then buys traits by weighted draw until the budget is
  spent, from a `Character` RNG stream keyed by seed and player.
- **Levels cost more as they rise**: I to V cost 1, 3, 6, 10, 15 times the trait's
  weight. Brave V is rare because it is expensive, and nobody is good at everything.
- **Flaws refund** at the same scale, up to a cap (a third of the budget), so a sheet
  can be lopsided but not absurd.
- **Costs are checked against the simulation.** A new `worldlab trait-value` runs a
  batch and reports, per trait level, what it did to survival, level, wealth and
  standing against people without it. A trait priced as an advantage that measures as
  a liability is flagged. Prices are authored, then corrected from evidence.

### 4.3 The traits

**Temperament** (the six axes; levels I to V toward either end, none at the middle):

| Axis | Low end | High end |
|---|---|---|
| boldness | Timid | Brave |
| ambition | Content | Driven |
| curiosity | Settled | Curious |
| sociability | Solitary | Gregarious |
| loyalty | Fickle | Steadfast |
| greed | Open-handed | Grasping |

Neither end is simply better (the brave level fastest and die most), so most ends cost
little or nothing; `trait-value` decides.

**Gifts** (cost) and **flaws** (refund), each I to V unless marked:

| Group | Gifts | Flaws |
|---|---|---|
| Body | Strong, Quick, Hardy (mends and rests faster), Keen-eyed, Tireless, Hard-headed (holds drink) | Frail, Clumsy, Short-sighted, Sickly, Light-headed |
| Nerve | Steady (less stress taken), Composed (shaken later), Resilient (fades faster) | Nervous, Brittle, Brooding |
| Mind | Quick Study, Long Memory (holds more beliefs), Sharp (reads a tell sooner) | Slow Study, Forgetful |
| People | Silver-tongued, Likeable, Shrewd (prices) | Tactless, Gullible |
| Hands | an **aptitude** per weapon type (Swordsman, Fencer, Spearman, Axeman…) and per craft (Smith's Hands, Angler's Patience, Fine Palate, Brewer's Nose): faster learning, a head start | Two Left Hands (per craft) |
| Technique | a **knack** for one fighting technique (Riposte, Parry, Feint, a charge…): a battle build node | none |
| Appetite | Temperate (habits build slowly) | Prone (habits build fast), Glutton, Sweet Tooth |

Aptitude is what gives a person a weapon. Each weapon in the world gains its type;
people start with the practice weapon of their best aptitude, buy within it, and
change type only when something clearly better comes to hand. This is also what gives
the first floor more than one weapon identity in the world, which the battle plan's
breadth pass asks for and which is deliberately left to this campaign.

**Backgrounds** (a short list, each a small bundle with a cost): middle-schooler,
high-schooler, university student, office worker, shopkeeper, tradesman, cook, nurse,
athlete, kendo club, programmer, hardcore gamer, retired. A background sets age range,
one or two starting traits, and how the biography's first line reads. Beta tester
stays what it is now, a matter of knowledge, and is separate from the sheet.

### 4.4 Lifestyle traits

A lifestyle trait is **recognised from what a person has actually done**, by the same
kind of rule that recognises a storylet, and it feeds back into what they enjoy.

| Trait | Earned by | Effect |
|---|---|---|
| Angler I to V | hours fished | enjoys fishing more; freshness falls slower |
| Gourmand | eating well, often | needs better food for the same lift; pays for it |
| Drinker / Abstainer | evenings drunk / a long dry spell, or age | taste for or against the tavern cup |
| Early Riser / Night Owl | when they keep choosing to be awake | small edge in their hours |
| Homebody / Wanderer | nights in one town / places seen | where they like to be |
| Sparring Partner | duels fought for sport | enjoys it; a little family practice |
| Gambler | evenings at dice | enjoys it; the habit builds faster |
| Regular (of a place) | evenings at the same tavern | warms faster to others who are |
| Scarred, Survivor, Oathkeeper, Oathbreaker | what happened to them | how they weigh risk and promises |

They fade with neglect. Gaining or losing one is a chronicle event and a line in a
biography: "took to fishing after the second raid".

### 4.5 Where the sheet reaches

- **Fights.** Body gifts become battle attributes; a knack becomes a build node;
  aptitude feeds weapon-family proficiency; temperament already sets retreat. People
  stop being the same body with a different level.
- **Fighting style.** A person's doctrine is chosen from their sheet (a fencer with a
  knack for the riposte fights as a duelist) in place of one doctrine for everybody.
  The doctrine tournament already shows plain aggression beats the defensive styles;
  that has to be fixed in content before styles are handed out, or the cautious are
  simply handicapped. It is the first task of milestone E1.
- **External controllers.** An authored sheet within budget is how the cast is made
  (§5) and how a human or an MCP agent makes a character. One mechanism, one validator,
  no check on who is asking.
- **The report.** A character sheet per person, every trait and condition with its
  explainer.

## 5. Subcampaign C: the cast

### 5.1 What is fixed and what is not

A cast member is an ordinary simulated player whose **sheet and starting ties are
authored** in `content/cast/`. Fixed across every seed: name, age, background, traits,
aptitude and starting weapon, whether they were a beta tester, who their friends were
on day one, and a budget multiple. **Nothing else.** No one is protected, no one is
steered. Kirito can die on day three; in some worlds he will. A cast member with twice
the points is exceptional, and exceptional people in this world still depend on what
they know and who shows up.

That is the whole design, and it is why it is cheap: the cast is content for the
mechanism B builds.

- **Budget.** The two leads get twice the points, as asked. Everyone else in the cast
  is built from the ordinary budget; what makes them themselves is where it is spent.
- **Population.** The cast takes the first player ids and counts toward the hundred.
  The name generator avoids their names. `cast` can be switched off by overlay, and
  every emergence gate has to pass both ways.
- **Seeing them.** `worldlab cast --seeds 1..40` prints what became of each across
  worlds: survived, level, career, who they ended up beside, how they died. It is the
  most readable diagnostic we will have, and the most fun.

### 5.2 The roster

The roster named in the request was not at `../laputa` (decision 1). What follows is
adapted from canon and from the eleven names in the older `../aincrad` project, cut to
who matters on the first floor.

**Core cast, for the hundred-person world:**

| Who | Budget | Sheet, in canon's terms | Starts |
|---|---|---|---|
| **Kirito** (Kazuto Kirigaya, 14) | ×2 | Swordsman V, Quick V, Sharp IV, Brave IV, Driven III, Curious III, Solitary III; kendo club; hardcore gamer | beta tester; one-handed sword; no friends in the game but one he meets on day one |
| **Asuna** (Asuna Yuuki, 15) | ×2 | Fencer V, knack: Riposte, Quick IV, Driven V, Fine Palate IV, Quick Study IV, Steadfast III; never played a game | rapier; no game knowledge at all; begins *broken* and shut in an inn, as in canon |
| **Klein** (Ryotaro Tsuboi, 24) | ×1 | Gregarious IV, Steadfast V, Likeable III, aptitude for the curved sword; office worker; Hard-headed II | curved sword; five friends who logged in with him, already warm |
| **Agil** (Andrew Mills, 27) | ×1 | Strong IV, Axeman III, Shrewd III, Open-handed III, Steady III; shopkeeper | two-handed axe; inclined to trade |
| **Argo** (the Rat, 16) | ×1 | Quick IV, Curious V, Shrewd IV, Grasping II, Long Memory IV, Silver-tongued III | beta tester; claws; Searching; sells what she knows, including who asked |
| **Diavel** (22) | ×1 | Brave III, Driven IV, Silver-tongued IV, Likeable III, Swordsman III | beta tester who tells no one; sword and shield; calls raids |
| **Kibaou** (24) | ×1 | Brave III, Tactless III, Driven III, Steadfast II | sword; starts cold toward anyone known to be a beta tester |
| **Lind** (20) | ×1 | Driven III, Steadfast IV toward whoever leads him | curved sword; warm to Diavel |
| **Coper** (16) | ×1 | Grasping IV, Fickle IV, Swordsman II, Timid II | beta tester; knows the Anneal Blade quest and wants it first |
| **Lisbeth** (Rika Shinozaki, 15) | ×1 | Smith's Hands V, Gregarious III, Strong II | mace; Smithing |
| **Silica** (Keiko Ayano, 12) | ×1 | Quick III, Likeable IV, Timid II, Nervous I | dagger; the youngest person in the world |
| **Sachi** (16) | ×1 | Timid V, Nervous III, Steadfast IV, Spearman I | spear; four club friends who logged in with her (Keita, Tetsuo, Sasamaru, Ducker), carried as plain names with ties |
| **Nishida** (58) | ×1 | Angler's Patience V, Composed IV, Settled IV, Content IV | will never see the front; the best angler alive on day one |

Ages and levels where canon gives none are my guesses and are marked for review in
the cast files. Thirteen sheets and nine tied friends. An **extended roster**, authored but enabled
only in larger worlds: Mito, Nezha and the Legend Braves, Sasha, Thinker and Yulier,
Kuradeel, Godfree, Schmitt, Yolko, Caynz, Griselda, Grimlock, Rosalia.

Left out on purpose: Heathcliff (he is the game's maker with the game's protection,
which no player rule can express honestly; decision 5), and the murder guild (crime is
out of the MVP).

### 5.3 What makes it canon without a script

The sheets do the work, and existing systems do the rest. Diavel is a beta tester with
stale knowledge of the boss who is good at getting people to follow him; the boss's
second weapon is already something the beta got wrong. Kibaou resents beta testers and
Diavel has not said he is one. Argo's guides are the guide system. Coper wants the
quest reward that already exists. Asuna starts broken and is Driven V. None of that
needs an event. Whether it produces the story people know is for forty seeds to say,
and the differences are the entertainment.

Observe storylets recognise the echoes when they happen ("a solo beta tester took the
last blow and the blame"), and never cause them.

## 6. Content, cards, and where it lives

```
content/
  rules/world/      conditions.kdl  traits.kdl (grown)  backgrounds.kdl  pastimes.kdl  habits.kdl
  larder/           fish.kdl  meat.kdl  forage.kdl  staples.kdl  recipes.kdl  drinks.kdl
  cast/             kirito.kdl  asuna.kdl  …   (one file per person or group of friends)
  floors/<n>/       waters.kdl     (catch tables)   larder.kdl  (what this floor adds)
```

The larder is to food what the arsenal is to weapons: what belongs to no floor. A
floor adds its own waters, fish, game and dishes.

**Cards.** The ten-floor pack came in as content cards, and the same route serves
here. New card kinds: `fish`, `ingredient`, `recipe`, `drink`, `water`, `pastime`,
`trait`, `background`, `cast-member`. `a2-cardinal pack-prompt` grows a section for
them, so a second request ("the larder and waters of floors 1 to 10; each floor's
table follows its climate") can go out the way the first did.

## 7. Contracts this changes

Listed so that none of it is a surprise later.

| Where | Change |
|---|---|
| World pack | conditions, pastimes, habits, traits with levels and costs, backgrounds, cast, waters, recipes; item kinds `ingredient`, `food`, `drink`, `tool`; a weapon type on weapons. `PACK_FORMAT` bump. |
| Per-person state | sheet (about 40 B), conditions (≤ 64 B), habits (≤ 16 B), last few meals and pastimes (≤ 24 B), age (1 B); stacks keyed by kind and grade. Each needs its line in the memory budget table. `SAVE_FORMAT` bump. |
| World state | water stocks; batches. |
| Battle setup | statuses a fighter enters with; attribute overrides and build nodes from the sheet; per-person doctrine. `check-bridge` learns `mirrors-condition`. |
| Protocol | `SelfStatus` gains sheet, conditions, habits; new verbs and proposal kinds; `PROTOCOL_VERSION` bump and `make codegen`. |
| RNG | new tags `Character`, `Fishing`, `Cooking`, `Brewing`, appended. |
| Verbs | `fish`, `cook`, `brew`, `relax`, `share-meal`, proposal kinds `outing`, `spar`; each with content definition, resolver, tests, chronicle template and MCP schema entry. |
| Docs | VISION principle 2, mvp/README scope, ROADMAP phase 2, floor1.md, agents.md, architecture.md budget table, DECISIONS. |

Invariants that do not move: integers only; ordered iteration; decisions see only the
view; one verb, one definition; no rule asks whether a player is human, or is cast.

## 8. Plan

Each milestone ends with tests green, a forty-seed `worldlab batch` compared against
the one before it, and the boss still cleared in at least 34 of 40 worlds. The order
puts the primitives first, then the sheet (which everything else reads), then the
cast (cheap once the sheet exists, and the best way to see whether sheets work), then
the table, the water, the cup, and leisure.

| # | Milestone | Builds | Done when |
|---|---|---|---|
| **E0** | **Primitives** | person stats and modifiers; conditions with slots, chains and expiry events; grade on stacks; conditions entering fights; explainer text on everything | with no new content, a forty-seed batch is unchanged in every metric; a test condition changes fatigue, shows in the view and enters a fight as its status |
| **E1** | **The sheet** | doctrine balance first (no style wins seven fights in ten against most others); then backgrounds, levelled temperament, gifts and flaws, the point generator, aptitude and weapon types in the world, sheet into fights, per-person doctrine, `trait-value`, sheet in the report | every sheet sums to its budget; at least four weapon types are each carried by a tenth of the living; no trait level measures against its price; clear rate holds |
| **E2** | **The cast** | `content/cast`, authored sheets and ties, the overlay switch, `worldlab cast` | cast sheets validate at their budgets; gates pass with the cast on and off; across forty seeds no cast member has one fate in more than three worlds in four |
| **E3** | **The table** | ingredients and drops, fed conditions, plain fare, the grocer, Cooking and recipes, grades, kitchen fees, cooking commissions, recipes as facts, shared meals, the Cook career, *live well* | most people eat a proper meal on most days; a known cook exists in at least 14 of 20 worlds; food is between a tenth and a quarter of spending; deaths per world do not rise |
| **E4** | **The water** | waters, catch tables, stock, `fish`, rods and bait, hidden pools as facts, the Angler career, the named fish | fish reach cooks through trade in at least 14 of 20 worlds; a hidden pool changes hands as knowledge in some; no water is fished out for more than a day in three |
| **E5** | **The cup** | drinks and stimulants, tipsy to hungover, loose tongues and rash promises, habits and dependence, Brewing and batches, the Brewer career | between 3 and 12 in a hundred become dependent and at least one in most worlds gets out; a secret leaked drunk and a promise made drunk each appear in at least 10 of 20 worlds |
| **E6** | **Leisure and nerve** | the stress table and its upper states, pastimes, freshness and company, outings and sparring, lifestyle traits | nine people in ten have a pastime they return to; time shaken falls for people who have one against those who do not; lifestyle traits appear in most biographies |
| **E7** | **Telling and tuning** | chronicle kinds with templates and weights, biography chapters, observe storylets (drowning grief, the cook everyone waits for, the angler's secret, the feast before the raid, the drunk promise kept), the codex entries, card kinds and the larder prompt, the economy pass, docs | the hundred-biography review grades lives more distinct than before the campaign; the qualitative gate's "shaped by material conditions" rises; all hard gates pass |

What can go wrong, and what watches for it:

- **People fish while the boss waits.** The clear day is compared every milestone. If
  leisure only delays the front it is priced wrong; the intent is that rested, fed
  people fight *better*, so the front should move no slower.
- **A best diet everyone converges on.** Savour variety, taste, and price are there to
  prevent it; the batch reports how many distinct routines are in use.
- **Decoration.** Any piece that ends the campaign without two measured downstream
  effects is removed, not kept for colour.
- **Decision cost.** One more goal and a handful of considerations per review. The
  optimization pass now under way sets the budget this has to stay inside.

## 9. Decisions wanted

1. **The roster.** `../laputa` does not exist here, and `../laputa-systems` is empty.
   The only roster found is eleven names in `../aincrad/content/config.ini`. Section
   5.2 is built from canon and those names. Point me at the full one and I will adapt it.
2. **Hunger.** Planned as soft: a day without a meal is unpleasant and never fatal.
   The alternative is no penalty at all, which makes cheap food pointless.
3. **A third skill slot at level 6**, as in canon. Recommended; without it nobody can
   both fight and cook.
4. **Cast size.** Thirteen sheets plus nine tied friends in a world of a hundred is
   about a fifth of everyone. Recommended as written; a core of six is the cautious
   choice.
5. **Heathcliff.** Left out, because what makes him Heathcliff is an exception to the
   rules. He could come in as simply a very good shield-bearer with a ×2 sheet.
6. **Under-twenties do not drink.** Recommended, since most of the cast are children.
