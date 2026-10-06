# World enrichment

Status: **E0 (the primitives) is built; E1 to E9 are plan.** §13 says what each
milestone builds and which have landed. This document opens a campaign that makes the people
of the first floor into individuals with bodies, tastes, habits and an address, and
gives them a life outside fighting: catching, cooking, eating, drinking, making,
resting, keeping house. It also puts a recognisable cast among them.

> **Scope change.** Food, drink, leisure, housing, a rebuilt materials and crafting
> system, a point-bought character sheet and a canon cast become part of the MVP.
> That supersedes "Hunger, cooking, tailoring, housing" in the out-of-scope list of
> [mvp/README.md](mvp/README.md), the "More professions" and "rented rooms" items of
> Phase 2 in [ROADMAP.md](ROADMAP.md), the materials and smithing sections of
> [mvp/floor1.md](mvp/floor1.md), and the wording "no metabolism" in principle 2 of
> [VISION.md](VISION.md). VISION and the MVP README were edited when the first
> milestone landed; floor1.md's materials and smithing sections are rewritten when
> making (E3) lands, so that the document never describes what is not built.
> Marriage, auctions and crime stay where they are. Guilds are planned in
> [FRONTIER.md](FRONTIER.md), the campaign after this one.

Six subcampaigns, on a handful of shared primitives:

| | Subcampaign | What it adds |
|---|---|---|
| **A** | Nerve and leisure | stress that matters in both directions; pastimes; weather and a calendar; habits |
| **B** | The larder | fishing, ingredients, cooking, drink and coffee, dependence; the apothecary's remedies and field tools |
| **C** | Making | bulk materials as fuel, rare ones as keys; recipes as knowledge found in books; chests; four crafts that need each other |
| **D** | A door that locks | lodging from a bunk to a deed; storage, kitchens, baths, workshops; households; furnishing; estates |
| **E** | Who a person is | a character sheet bought from a point budget: background, temperament, gifts and flaws in levels I to V, lifestyle traits earned by living |
| **F** | The cast | authored canon characters with fixed sheets and fixed ties, and unscripted lives |

## 1. Why this is not decoration

Principle 2 says every system earns its place and that we do not simulate bathroom
schedules. It still holds. What changes is the judgement that food, a home and a
craft are decoration. In a death game where people are trapped for years, what they do
between fights is most of who they are, and canon agrees: the bath Asuna would pay
anything for, black bread with cream, Kirito asleep in the grass, Lisbeth's
waterwheel, Agil's shop, Nishida's lake, the cabin on the twenty-second floor. Canon's
deepest question is not whether the game can be cleared. It is whether, two years in,
people still want it to be.

Three rules keep the campaign honest:

1. **Two existing demands.** Every piece must create demand for at least two things
   that already exist (the roadmap's own rule for a new profession). Anything that ends
   the campaign without two measured downstream effects is deleted, not kept for colour.
2. **No meter that kills.** Nobody starves, freezes or dies of drink. There is no
   spoilage, no nutrition table, no thirst, no rot. A person who eats badly, sleeps in
   a ditch and never rests is worse at everything and unhappier. That is all of it.
3. **Content, not code.** A dish, a vice, a trait, a pastime, a recipe, a book, a room
   is a KDL entry on top of the primitives in §2. If adding one needs a new code path,
   the primitive is wrong.

What it is for, in the terms of the north star. A biography that today reads "hunted,
was hurt, rested, hunted" should be able to read:

```
a kendo-club second-year, quick and stubborn, afraid of anything with too many legs ·
lost a friend to the nepents on day 4 · drank at the Tolbana tavern nine nights running
· promised, drunk, to join a raid, and went · came back with a bad knee · took a bunk,
then the loft over the dairy with two others · found "On the Curing of Hides" in a
chest nobody else had reached and would not sell it · her vests were on half the second
raid · took to fishing the millrace with the old man who sold her bait · never touched
ale again · left the loft and everything in it to Kaede
```

## 2. The primitives

Everything in A to D is content on top of these.

### 2.1 Person stats and modifiers

Today a rule that wants to know how fast someone tires reads a tuning constant.
Instead each such number becomes a **person stat**: a closed set, defined in Rust, of
the quantities the world's resolvers and the agents' considerations read about a
person.

| Group | Stats (to be cut to what something actually reads) |
|---|---|
| Body | `fatigue-rate`, `rest-rate`, `mending-rate`, `hp-recovery`, `alcohol-tolerance`, `carry` |
| Nerve | `stress-gain`, `stress-gain(cause)`, `stress-fade`, `shaken-at`, `leisure-need` |
| Learning | `xp-gain`, `proficiency-gain(skill)`, `family-gain(weapon type)`, `belief-capacity` |
| Craft | `reach(skill)` (how good a thing this person can make), `yield(skill)`, `speed(skill)` |
| Dealing | `haggle`, `warmth-gain`, `persuasion` |
| Taste | `enjoys(pastime)`, `enjoys(food group)`, `habit-gain(substance)`, `comfort-need` |
| Fight | battle attributes (`might`, `agility`, `endurance`, `perception`, `will`) and named build nodes, passed through the bridge |

A **modifier** changes one stat by a flat amount or a permille scale, exactly as a
battle status modifies a battle stat today. A person's value is the base from tuning,
then every modifier that applies, in a fixed order (flat, then scale, ties by source
id). Modifiers come from four sources only: **traits** (§7), **conditions** (§2.2),
**home** (§6) and, later, titles.

### 2.2 Conditions

A **condition** is to the world what a status is to a fight: a named, timed state on a
person, defined in content, that carries modifiers.

```kdl
condition "well-fed" {
    title "Well fed"
    slot "meal"
    describe "A proper meal sits well. Tires more slowly and mends a little faster."
    lasts-minutes 600
    graded #true                   // the grade of the dish is the level its modifiers count
    modifier stat="fatigue-rate" kind="scale" amount=-40 per-level=#true
    modifier stat="mending-rate" kind="scale" amount=30 per-level=#true
    then "peckish"                 // what it becomes when it runs out
}

condition "hungry" {
    title "Hungry"
    slot "meal"
    describe "Running on what is left."
    lasts-minutes 1440
    modifier stat="fatigue-rate" kind="scale" amount=300
    in-a-fight "A hungry fighter tires sooner in any exchange that drags on."
}
```

- **Slots** (`meal`, `drink`, `stimulant`, `mood`, `sleep`): a new condition in an
  occupied slot replaces the old one. This is what makes a daily routine a small
  puzzle with a right answer per person.
- **Chains** (`then`): drunk becomes hungover, well-fed becomes peckish.
- **Into a fight**: a condition reaches a fight in two ways. A modifier on a fight
  attribute (`might`, `agility`, `endurance`, `perception`, `will`) moves that
  attribute for the fight, by two points at most from any one source. And a battle
  status may say it mirrors a condition (`mirrors-condition="hungry"`); whoever holds
  the condition starts the fight in that status, at the condition's grade. A
  condition that says something happens in a fight (`in-a-fight`) must do one or
  the other; `check-bridge` enforces it. A fight writes nothing back but the stress
  it already carries out.
- **Cost**: expiry is one scheduler event per condition, never a poll. At most eight
  per person (one to a slot, three without one), 8 bytes each.
- **Told**: every condition has a `describe` line; the report's explainers, the text
  client read that one line.

### 2.3 Recipes

A **recipe** is the one way anything is made: a sword, a stew, a cask of ale, an iron
hand, a bed, a +4. Today an upgrade, a made part and (in this plan's first draft) a
dish were each their own mechanism. They become one.

```kdl
recipe "kobold-iron-spear" craft="smithing" station="forge" tier="uncommon" {
    makes "Kobold-Iron Spear"
    difficulty 300                 // proficiency at which a maker gets all of it
    minutes 180
    fuel "metal" 18                // bulk: any metal, by worth (§2.5)
    part "haft" 1                  // something another craft makes
    in-book "Kobold Ironwork"      // how it is learned (§5.3)
}

recipe "amber-set-rapier" craft="smithing" station="forge" tier="rare" {
    makes "Amber-Set Rapier"
    difficulty 520
    minutes 240
    fuel "metal" 22
    fuel "hide" 2
    key "Hollow Amber" 1           // rare and above: this thing and no other (§2.5)
    in-book "The Hollow Notebook"
}
```

A recipe has: a craft (skill), a station, a time, a difficulty, inputs (fuel, keys,
parts, optionally an item being worked on), an output and a tier. One verb,
`make(recipe)`, runs any of them. `upgrade` and `craft-prosthetic` become recipes
under it and their verbs go (decision 8).

**What comes out** is graded (§2.4):

```
grade = min( what the inputs allow,   // a key's or ingredient's own grade, plus the recipe's bonus
             the maker's reach )      // 1 + (proficiency − difficulty) / 150, clamped 1..5,
                                      //   shifted by reach(skill), the station and the home
```

The worst outcome of an honest attempt is grade 1: crude, edible, usable. It is never
nothing, except for tempering a weapon, where failure keeps its present meaning.

### 2.4 Grade

Every made or caught thing has a **grade** from 1 to 5. Rarity says what a thing *is*
(a rainbow trout is uncommon; an amber-set rapier is rare). Grade says how good *this
one* is.

| Grade | Gear | Food and drink | Fish and game |
|---|---|---|---|
| 1 | crude | poor | scrawny |
| 2 | plain | plain | fair |
| 3 | fine | good | good |
| 4 | superior | excellent | prime |
| 5 | masterwork | superb | trophy |

On gear, grade is the quality it enters a fight at and sets how far it can be
tempered (maximum plus is the item's base plus its grade). A maker's mark already
rides on every unique item; with grade it means something: a masterwork is the work of
one of perhaps two people in the world, and everyone knows which two.

### 2.5 Fuel and keys

Materials split in two, by rarity.

**Bulk** (poor, common, uncommon) is **fuel**: a number. There are five **stocks**:
`hide`, `metal`, `wood`, `fibre`, `bone`. A drop says which stock it feeds and how
much it is worth. A boar hide is hide 1. A wolf pelt is hide 2 and its fangs bone 1. A
kobold's iron is metal 4. A second-floor ox hide is hide 3. A person's holdings of
bulk are five integers, and so is a smith's stockpile, a recipe's bill, and a price:
"metal is nine col a unit in Tolbana this week".

- The name survives where it is told ("took two boar hides") and nowhere else.
- Nothing from an early floor ever becomes worthless; it becomes inefficient.
- The 24-kind carry limit stops being spent on sacks of near-identical trash.
- Price knowledge shrinks to five facts a town, and a merchant's whole trade is
  legible: five stocks, a few towns, who is short of what.

**Keys** (rare and above) are **things**: named, counted, and asked for by name. Each
has one or two ways into the world and no substitute. Floor 1's:

| Key | From | How |
|---|---|---|
| Hollow Amber | the Hidden Hollow | rare find while exploring it |
| Nepent Ovule | a Flowering Nepent | only if its bloom was not destroyed in the fight |
| Alpha Fang | the Hill Wolves | from the pack's largest, only if its head was not ruined |
| Queen's Sting | Thornback Wasps | rare; only if the abdomen was left whole |
| Sentinel's Plate | a Kobold Sentinel | only if the plate was not broken off it |
| Burrower's Claw | a Warren Burrower | only from a forelimb that was severed, not smashed |
| The Lord's Tail-Spike | Illfang | only if his tail was broken before he fell |
| The Old King's Scale | the Old King of the Mere | from landing him (§4.1) |

Most of those conditions are **harvest conditions**: a drop that depends on what the
fight did to the body. The battle engine already knows which parts were broken,
severed or left alone, and a party can already be ordered to go for a part. So hunting
for a key is a decision about *how* to fight, with a cost: sparing the bloom means
leaving the easiest target alone. This is the cheapest and best thing in the plan, and
it is only possible because fights are real.

### 2.6 Three small ones

Habit is built with the primitives. Batch is built with the cup (E6), its first
user, and weather with leisure (E8).

- **Habit.** One number per substance or pastime a person can come to depend on
  (alcohol, caffeine, dice). It rises with use, falls by the day, and at authored
  thresholds becomes tolerance and then dependence (§4.4). At most four per person.
- **Batch.** A thing that takes days to become itself: a cask of ale, a cured hide, a
  smoked ham. It belongs to someone, sits somewhere, and is ready at a known time.
- **Weather.** One draw per floor per day (clear, overcast, rain, fog, and on a few
  days of the year, snow), from its own stream. Rain fills the taverns and the fish
  bite; fog makes the fields more dangerous and the hills beautiful; a clear morning
  eases a little stress for everyone who is outdoors. One roll, a dozen readers.

## 3. Subcampaign A: nerve and leisure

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
| a debt of theirs came due unpaid; evicted | +10 |
| slept rough; ate nothing proper all day | +5 a day each |
| in want of something they depend on | +8 a day in place of the fade |
| a fear met (§7.3): insects, the dark of the labyrinth, blood | by the fear's level, in the fight |
| a month gone by | *homesick* for a few days, for those who long for outside (§7.3) |

**What it does**, beyond the shaken retreat that exists:

| Level | State | Effect |
|---|---|---|
| under 20, fed, rested and pleased in the last day | *in good spirits* | learns a little faster, warms to people faster, work comes out a grade better at the margin |
| 60 and over | *shaken* (exists) | breaks off fights early |
| 80 and over | *worn down* | sleeps badly, work a grade worse, weighs safety over ambition |
| 100 | *broken nerve* | will not leave town for some days; told in the chronicle; friends can see it |

We do not model self-harm. A broken person withdraws; that is all.

These states are written: `in-good-spirits`, `worn-down` and `broken-nerve` are
conditions in card pack 02 (§11), with `grieving`, `homesick` and the rest.

**What lowers it** is most of this document. The daily fade stays, so a person left
alone does recover. Leisure is faster, and it is the only road to *good spirits*.

### 3.2 Pastimes

A **pastime** is a content-defined way of spending an hour or an evening.

```kdl
pastime "bathe" {
    describe "A long hot bath. Few places have one, and those that do charge for it."
    needs "bath"                    // a feature of a place or a home
    fee 40                          // nothing in one's own
    eases-per-hour 14
    leaves "clean-and-rested"
    enjoys "calm" 300
    company "either"
}
```

What an hour of it is worth to a given person on a given day is
`eases-per-hour × enjoys(pastime) × freshness × company × comfort`:

- `enjoys` comes from the person's traits (§7). As written so far it comes from the
  lifestyle trait that doing a thing earns (an Angler enjoys fishing more at every
  level) and from a gift or two; what people enjoy by temperament (the timid a bath,
  the bold dice, the gregarious anything in company) is still to be written (§14).
- **Freshness** falls each time the same pastime is repeated within a few days and
  recovers with time. Nobody fishes seven days running unless they love it. A
  favourite still emerges, and becomes a lifestyle trait (§7.4).
- **Company** multiplies it when someone warm is there. An outing is a proposal like
  any other ("the mere, tomorrow at first light"), so it is a commitment that can be
  kept or broken, and it warms the tie when kept.
- **Comfort** is where it happens: a good tavern, a furnished home (§6.4).

The fourteen pastimes of card pack 02:

| Pastime | Needs | Fee | Eases an hour | Leaves | Also gives | Liked by |
|---|---|---|---|---|---|---|
| **Fishing** (§4.1) | a water | 0 | 8 | | fish, Fishing | Angler, Keen-eyed |
| **A meal out** | a tavern | 25 | 10 | *in good spirits* | the fed condition; the house specialty | Restaurant regular, Warm-hearted |
| **An evening's drinking** (§4.4) | a tavern | 24 | 12 | *tipsy* | talk, loosened tongues; the alcohol habit | Tavern regular |
| **A bath** | a bath | 15 | 14 | *clean and rested* | | Bath regular, Restful sleeper |
| **A nap in the grass** | a safe field, daylight | 0 | 6 | *refreshed* | fatigue back | Field napper, Hardy |
| **Sparring** | a willing partner | 0 | 7 | | weapon practice; a real first-strike duel in the battle engine, told like any fight | Sparring hand, Cool under pressure |
| **Dice** | a tavern | 10 | 9 | *in good spirits* | col changes hands; the dice habit | Dice regular, Sharp dealer |
| **A walk to a view** | a vista, found by exploring | 0 | 9 | | a place worth telling friends about (a fact) | Walker, Keen-eyed |
| **Reading** | a book | 0 | 8 | | what the book holds (§5.3), slowly | Reader, Capacious memory |
| **Eating together** | a kitchen | 5 | 11 | *in good spirits* | one dish for everyone present, warmth all round | Table companion, Warm-hearted |
| **An evening in** | a home | 0 | 12 | *in good spirits* | the home's comfort | Homebody, Restful sleeper |
| **Tending a plot** | a garden | 0 | 10 | | a few herbs a week | Gardener, Steady hands |
| **Cooking at home** | a kitchen | 0 | 10 | | Cooking; the meal | Home cook, Deft fingers |
| **Browsing the market** | a market day | 0 | 7 | | prices overheard (facts) | Market regular, Sharp dealer |

Existing verbs carry much of this: `hang-out` is already the tavern, `use` already
consumes, `propose` already makes an outing. New: `relax(pastime)`, and the proposal
kinds `outing` and `spar`.

### 3.3 The day, the week, the year

- **Hours.** Things have their hours: trout rise at dusk, the baker's bread is fresh
  till noon, the bathhouse shuts at ten, tavern sessions are when they are now. Each
  is a field on content that already exists.
- **Market day.** Once a week Tolbana's square fills: the grocer's stock is wider and
  a grade better, and stallholders (§6.6) sell to more people at once.
- **Feast days.** The calendar starts on the day canon does. A few dates are marked in
  content (midwinter, the turn of the year). On a feast day the taverns lay on
  something they never otherwise serve, eating together is worth half again, and
  anyone alone that night feels it. Nothing is scripted to happen. People who have
  friends get a good night, and the chronicle can say who spent it where.

## 4. Subcampaign B: the larder

### 4.1 Fishing

- **Waters.** A location may have a water with a catch table: fish, weight in the
  draw, the proficiency below which it never bites, and optionally hours, weather and
  bait. A water holds a stock that the day refills, like a hunting ground's spawn
  pool, so a crowded bank yields less and nobody can farm a pond.
- **The verb.** `fish(hours)`: each hour draws from the table (`Fishing` stream).
  Proficiency moves the draw toward the rare end, raises the grade of what is caught,
  and lowers the share of empty hours. A rod (carpenter's work, graded) shifts grade;
  bait opens table entries.
- **It is rest.** An hour fishing is a pastime: it eases stress, costs almost no
  fatigue and is safe. It is the first way a timid person can earn without risking
  their life.
- **Knowledge.** A hidden pool is a place found by exploring, with a better table. It
  is a fact: kept, told, sold, or written in a guide. So is "rainbow trout rise at the
  millrace at dusk in the rain".
- **The one that got away.** Each large water has one named fish at the top of its
  table, far beyond a beginner, and hooking it is not landing it: a contest of the
  angler's proficiency and rod against the fish, over several draws, any of which can
  lose it. Landing it is a chronicle event with real weight, its scale is a key
  (§2.5), and several anglers wanting it is a rivalry nobody wrote.

Floor 1 vocabulary (freshwater, nothing exotic):

| Rarity | Fish |
|---|---|
| poor | mud minnow, pond loach |
| common | silver sardine (shoals in the mere), river dace, brown perch, pond carp, crayfish |
| uncommon | rainbow trout, speckled char, whiskered catfish, river eel |
| rare | golden koi, moonscale salmon, glass pike |
| epic, one per water | the Old King of the Mere; the Millrace Widow |

### 4.2 Eating

A meal gives a fed condition in the `meal` slot for about ten hours, at the grade of
the dish. Beside the grade's general benefit a dish has one **savour** from its main
ingredient: fish sharpens (perception), red meat strengthens (stamina in a fight),
greens and broth mend, sweet things lift the mood at once. The same dish again within
a few meals gives its savour at half strength, so a varied table is worth more than a
rich one.

A person whose fed condition has run out is *peckish*: nothing lost but the benefit. A
full day without a proper meal is *hungry*: stress does not fade and fatigue comes
faster. That is the floor. It never gets worse.

Every sheet names a **comfort food** (§7.1). Eating it, well made, eases homesickness
as nothing else does. Canon is full of people crying over something that tasted nearly
right.

| Tier | What | Where from |
|---|---|---|
| raw | ingredients as they are | ends hunger, no benefit, some risk (river fish, an unknown mushroom) |
| 1 | plain fare: black bread, porridge, small beer | any inn, a few col; the money sink that makes better worth paying for |
| 2 to 3 | tavern cooking | system taverns; each has a **house specialty** found nowhere else (Horunka's cider and hunter's stew, Tolbana's black ale and mutton pie) |
| 1 to 5 | what a player cooked | only as good as the cook and what went in |

**Ingredients** come from four places, each giving an existing activity a second
market: fish from anglers; meat from hunters (boar loin, wolf haunch, hare, beside
what feeds the stocks); herbs, mushrooms, cress and wild honey found while exploring
(Searching finds more and better); staples (flour, salt, butter, eggs, cream, rice)
from the grocer for col. Ingredients are graded things, not fuel: a prime loin is not
a scrawny one.

### 4.3 Cooking

Cooking is the recipe primitive (§2.3) at a kitchen: an inn's by the hour, a campfire
for the simplest dishes, or one's own (§6).

- **Cooked is always better than raw.** The worst a recipe gives is grade 1.
- **A great ingredient needs a great cook.** A trophy koi in a novice's hands becomes
  an overdone koi: the fish is spent and the cook has learned something. So whoever
  lands a rare fish goes looking for the best cook they have heard of, and the
  existing commission (entrust, pay, return) is exactly that errand.
- **Recipes are knowledge** like every recipe (§5.3): from a book, a teacher, or
  working it out. Canon has Asuna deriving soy sauce from what the game had; here that
  is a recipe someone in each world discovers first, or nobody does.
- **Reputation.** "Ate at Kaede's: excellent" is a fact people hold and repeat. Being
  known as the cook is emergent, as being known as the smith is.
- **A pot feeds a party.** A recipe makes several servings. Eating together before a
  raid gives everyone the same condition and warms every tie in the room.

Floor 1 dishes, to set the tone: black bread; black bread with cream (the cream is a
quest reward, as in canon); boar skewers; hunter's stew; grilled rainbow trout with
herb butter; sardines on toast; eel over rice; fisherman's chowder; mushroom soup;
honey cakes; salt-baked koi; the Old King, served whole, enough for twelve.

### 4.4 Drink, coffee, and what they cost

**Stimulants** (`stimulant` slot): coffee, strong tea. *Alert* for some hours: tires
later, notices more. A second cup while alert gives *jittery* instead. A caffeine
habit forms easily and costs little: a morning without it is a dull head and a slow
start. This is the routine buff everybody ends up paying for, which is the point.

**Drink** (`drink` slot): small beer, barley ale, cider, honey mead, table wine, plum
wine, a clear spirit. Each has a strength and a grade.

| State | Reached by | Good | Bad |
|---|---|---|---|
| *tipsy* | a drink or two against `alcohol-tolerance` | stress eases now; warms to company; a little bolder | slightly worse aim and reading in a fight |
| *drunk* | past tolerance in one evening | a great deal of stress eased; grief forgotten for a night | talks: may tell a fact they were keeping. Agrees: proposals are judged loosely. Cannot do skilled work. Dangerous in a fight |
| *hungover* | the morning after | nothing | tired, dull, stress will not fade till noon |

The two behaviours under *drunk* are where the stories are. A kept secret leaks at a
tavern table. A raid sign-up or a loan made at midnight is a real commitment in the
morning, to be kept sober or broken.

**Dependence.** Each drink raises the alcohol habit; each dry day lowers it.

1. **Tolerance**: past a first threshold it takes more for the same ease, so the habit
   costs more col.
2. **Dependence**: past a second, a day without is *craving*: stress rises instead of
   fading and hands shake (aim, craft).
3. **Getting out**: enough dry days in a row and it lifts.

How fast a habit builds is a person stat, so it can differ by person (§7). Dice use
the same primitive. The three habits as written, on a scale of a thousand:

| Habit | A use adds | A day takes off | Tolerance at | Dependence at | Without it | Dry days to clear |
|---|---|---|---|---|---|---|
| alcohol | 24 | 8 | 420 | 720 | *craving* | 30 |
| caffeine | 36 | 10 | 300 | 650 | *caffeine withdrawal* | 14 |
| dice | 18 | 6 | 450 | 760 | *dice craving* | 21 |

Nothing written yet makes one person hold drink better than another or take to it
faster (§14).

**Making it** is the craft of **Mixing** (canon's name): ale, cider, wine, mead and
spirits as batches (§2.6) that take days and gain a grade if left, up to a cap, so a
patient merchant can lay stock down; and **draughts**, the healing kind, which today
only a vendor sells. A brewer and an apothecary are the same hands with different
books. That gives the craft a product fighters need and a reason for hunters to bring
herbs home.

**Age.** Sheets carry an age (§7). People under twenty do not drink: the rule reads
the age, and needs no trait. This matches canon's cast, most of whom are children.

### 4.5 The apothecary

One healing draught drunk below a threshold is not a decision. It was the whole of
what a person could carry into a fight, and the first draft of this plan only gave it
a stronger sibling. The fight rules have had more for some time: a bandage that stops
bleeding, a quickening tonic, a smoke pot, a weighted net, a fire flask, a venom
phial. None of them existed in the world. Fights already leave things worth treating
(wounds bleed; poison and burns are statuses with named treatments; wind and nerve
run out), and outside a fight a condition is exactly what a remedy is. So the single
draught is replaced by an apothecary's shelf, all of it content on what exists.

**Remedies differ in kind, not in size.**

| Kind | In a fight | Its cost |
|---|---|---|
| quick draught | health at once | *draught-sick* for a while: the next one does little |
| slow draught | health over the next minutes | nothing at once; wasted if the fight ends first |
| bandage | stops bleeding | takes a moment in which nothing else is done |
| antidote | ends poison | does nothing for anything else |
| tonic | wind back, quicker for a while | a harder fall when it wears off |
| nerve draught | steadies: stress eases, shaken later | heals nothing |

**Outside a fight** a remedy is a condition: a salve under which wounds mend faster, a
poultice that does for a wound nobody has set what a healer would have, a sleeping
draught that deepens a night's rest and can become a habit (§2.6) like any other.

**Field tools** are the other half of the shelf, and nobody heals with them: a smoke
pot to get away under, a net to hold something, a flask of fire, a phial of venom for
an edge. They are made, carried and used by the same rules.

**Made, and graded.** Every one is a recipe (§2.3): Mixing for what is brewed and
compounded, the other crafts for what holds it (a net is a tailor's; a flask needs a
smith's fittings). Herbs and stocks make the plain ones; the maker's grade sets how
strong or how long; the best ask for one of the floor's keys, so a Queen's Sting has
a use beyond a war pick. The towns' shops sell the plain one of each kind, at a plain
grade, as the price nothing a person makes may be dearer than without reason; the
keyed ones are only ever made. Things of one kind are one thing in a fight however
good each is: a grade above or below plain is worth 15% of what a plain one does.

**The pack and the belt.** Nobody carries everything they own. A person has a
**pack** of a few places, more for the strong-backed and for whoever bought a better
pack from a tailor, and it holds whatever is not worn: spare gear, remedies and
tools, food, a rod, books, and every unit of hide and iron taken on the way. What
does not fit stays behind, and the only place to leave it is a home's store (§6.3):
a bunk keeps nothing, which is one more reason to want a door that locks. Out in the
fields a full pack is the end of the trip, and what will not fit is left where it
fell.

So before leaving town a person **packs for where they are going**: by how
dangerous they believe the place to be against what they are, how long they mean
to be out, whether they go alone, and what they hope to bring back. A walk to the
West Field is a draught and an empty pack. The labyrinth is bandages, an antidote
if the stories about the place say so, food for two days, and little room left for
loot. A belief about a place that is wrong packs the wrong things.

Within the pack, the **belt** is the few things that can be reached in a fight, and a
fighting style says when each is used. A belt has four places, one kind of thing to a
place, and a place reaches three of it. Two people of one level and one weapon who
packed differently are in different fights. A pack that is full takes nothing more
up: loot is left where it fell and is not swapped for something worse, and what its
owner makes, or is handed back, may leave it over-full until they put something by.

**First aid** is a skill taken in a slot like any other, so taking it costs another.
Whoever has it slotted tends people faster and to more effect, in a fight (binding,
dosing, steadying and rousing a companion) and out of one (a remedy put on someone
else does more; a wound they set mends sooner), and fights as a party's medic:
the down, the poisoned and the bleeding first, enemies second. An untrained hand can
do the same things at the written numbers.

It earns its place by the plan's own rule: it gives Mixing a product line fighters
need, gives foraged herbs and three of the floor's keys a market, and makes bleeding
and poison matter between fights as well as in them.

## 5. Subcampaign C: making

Today there are five materials, one table of upgrades, and nothing is ever *made*:
every weapon and coat in the world came from a shop, a quest or a boss. A smith is
someone who improves other people's shop swords. This subcampaign makes makers.

### 5.1 The crafts

| Craft | Works | Makes | Needs from others |
|---|---|---|---|
| **Smithing** | metal, bone | blades, heads, metal armor, fittings, hooks, made parts; tempering and mending | hafts, grips |
| **Tailoring** | hide, fibre | leather and cloth armor, cloaks, packs, grips and straps, bedding, curtains | fittings |
| **Carpentry** | wood | hafts, staves, rods, casks, furniture, chests | fittings, cloth |
| **Cooking** | ingredients | meals | pots (smith), a kitchen |
| **Mixing** | ingredients, herbs | drink, draughts | casks (carpenter), a cellar |

Two are new skills (Tailoring, Carpentry); one replaces a draft name (Mixing). With
Fishing, Searching and Combat that is eight skills for two or three slots, which is
the point: nobody is self-sufficient.

**Parts.** A few things one craft makes only for another: *haft*, *grip*, *fittings*,
*cask*, *pot*. A spear is a smith's head on a carpenter's haft. A coat of plates is a
tailor's coat with a smith's plates. Five parts, no more. They are what makes a smith
need a carpenter, and a standing order between two makers is the most ordinary
commitment in a town.

### 5.2 What recipes ask for

By tier, a rule content must follow and Cardinal checks:

| Tier of the thing made | Asks for |
|---|---|
| common, uncommon | fuel only (and parts) |
| rare | fuel, and one key |
| epic | fuel, and two keys, one of them from a boss or a named creature |
| tempering to +1..+3 | metal, rising |
| tempering to +4 and beyond | metal, and for each step one key of the floor the weapon is from |

So the common run of gear is a matter of col and time, anyone's hunting feeds it, and
everything worth wanting leads back to a particular creature, a particular place, and
a decision about how to fight (§2.5).

### 5.3 Books

A recipe is **known or not**. Nobody starts knowing any but the plainest. There are
four ways to learn one:

1. **A book.** A book holds a handful of related recipes. Reading it with the craft
   slotted and enough proficiency to follow it teaches them; without, it is only a
   thing to sell. Books are unique items with provenance like any other. They can be
   sold, lent (and not returned), copied on blank pages by anyone patient (`copy-guide`
   exists), inherited, lost in the labyrinth with whoever carried them, and found
   again.
2. **A teacher.** Someone who knows a recipe can teach it to someone who could follow
   it: an hour together, a proposal like any other, usually paid. A master and an
   apprentice is a relationship the world can now have.
3. **Taking one apart.** A maker with a made thing in hand can destroy it for a chance
   to learn how it was made, by proficiency against difficulty. It is how a recipe
   survives its book.
4. **Working it out.** A maker far above a recipe's difficulty, holding its key, may
   find it by trying. Slow, costly, and how every world gets its first of something
   nobody was taught.

Where books come from is what makes them matter:

| Source | Example on Floor 1 | Copies in a world |
|---|---|---|
| a shop | *The Apprentice's Hammer*; *Needle and Awl*; *The Joiner's Rule*; *A Forester's Table*; *Small Beer and Better* | any number; the plain recipes of each craft |
| a quest | *On the Curing of Hides* (Horunka's tanner) | one per person who does it |
| **a chest** | *Kobold Ironwork* (the labyrinth); *The Hollow Notebook* (the Hidden Hollow); *Lake and Pan* (a fisher's hut nobody has found); *The Cellarman's Hand* (under Tolbana's old mill) | one to three, by seed |
| a boss | *The Lord's Armory* (Illfang's room, after) | one |

Each floor's books teach recipes that ask for **that floor's keys**. A book of the
third floor is useless without what the third floor's creatures carry, and the other
way about. A floor is therefore a set of things to be found: its keys, its books, and
the people who end up holding them.

**Chests** are the new piece. A dungeon, labyrinth or hidden place may hold chests,
found by exploring (Searching finds more), each opened once in a world. A chest's
table is authored per floor: a book, a key, a made weapon nobody sells, col. Where an
unopened chest is, is a fact. A sold fact about a chest someone else has since emptied
is the knowledge system's stale belief in its purest form.

Books of plain facts are the same object. *The Angler's Almanac* holds no recipe: it
holds where and when each fish of the floor rises. The guide system already is this.
A recipe book is a guide whose facts are recipes and whose author is the game.

### 5.4 Floor 1, as made

| Thing | Tier | Recipe from | Asks for |
|---|---|---|---|
| iron sword, mace, spearhead, hand-axe, rapier | common | *The Apprentice's Hammer* | metal |
| kobold-iron weapons, one per type | uncommon | *Kobold Ironwork* | metal, a part |
| Amber-Set Rapier; Hollow Charm | rare | *The Hollow Notebook* | Hollow Amber |
| Fang-Edged Falchion | rare | *Kobold Ironwork* | Alpha Fang |
| Stinger (a war pick) | rare | *Kobold Ironwork* | Queen's Sting |
| boar-hide vest, wolf-pelt cloak | common | *Needle and Awl* | hide |
| Sentinel Coat (a coat of plates) | rare | *On the Curing of Hides* | Sentinel's Plate, fittings |
| Burrower Gauntlets | rare | *On the Curing of Hides* | Burrower's Claw |
| ash haft, cask, plain bed, table, chest | common | *The Joiner's Rule* | wood |
| a trout rod, a pike rod | uncommon, rare | *The Joiner's Rule*; *Lake and Pan* | wood; the Old King's Scale for the best |
| herbal draught; strong draught | common, uncommon | *Small Beer and Better* | herbs |
| Kingscale Mail; the Lord's Edge | epic | *The Lord's Armory* | the Old King's Scale, the Lord's Tail-Spike |

The Anneal Blade stays a quest reward and the Coat of Midnight the boss's last-attack
bonus. What changes is that the second-best things in the world are made by people,
and say whose hands made them.

### 5.5 What this does to people

- A hunter's sack is fuel for whoever pays, and a key is a windfall worth a journey.
  **Orders** ("an Alpha Fang, 400 col, by market day") are a proposal kind; a key
  hunter is a career that falls out of them.
- A smith's worth is three things: proficiency, the books read, and standing orders
  with a carpenter and a tailor. The death of the one person who had read *Kobold
  Ironwork* is an event for the whole front.
- The world's first masterwork, the first of each rare recipe, and a book changing
  hands are chronicle events. So is the finest work of a craft yet (`finest-yet`):
  a piece better than a shop's plain and better than anyone in the world has made
  in that craft, read from the makers' tallies, so at most three a craft in a world.
- The system NPC smith keeps its place as the price ceiling for plain work. It knows
  no rare recipe.

## 6. Subcampaign D: a door that locks

Housing was out of scope in the first draft of this plan. It is in, because three
other things here need somewhere to stand: a kitchen, a cellar, a workshop and a bath
are *places*; a crafter's stock has to be kept somewhere; and nothing roots a person
in a town, among particular neighbours, like an address. Where people live decides who
they meet, and who people meet is the simulation.

### 6.1 The ladder

| Rung | What it is | Paid | Gives |
|---|---|---|---|
| **Rough** | a field, a doorway | nothing | poor rest, *slept rough*; outside a town, danger |
| **A bunk** | the common room of an inn | by the night | plain rest; nowhere to keep anything |
| **An inn room** | a door, a bed | by the night | good rest; privacy; a bath where the inn has one |
| **A let room** | a named room in someone's house | by the week | a chest; whatever the room has; an address |
| **A lease** | a named house or shop, several rooms | by the week, shared | stations can be fitted; co-tenants |
| **A deed** | a named property, bought | once, a great deal | the same, for good |

A person may hold one home. Rent is taken at each week's turn. A missed week is a
week's grace, told to the tenant and to nobody else; a second is eviction, with what
was in the room held against the debt. That is one recurring obligation and two
chronicle events, on machinery that exists.

### 6.2 Named places, and few of them

Rooms, houses and shops are **authored, named, and scarce**. A town has perhaps eight
let rooms, three leases and one deed, each different. The difference is the game.

```kdl
dwelling "The Dairy Loft" at="Tolbana" rung="let-room" {
    describe "A loft over a dairy farmer's kitchen at the edge of town. The only private bath in Tolbana, and fresh milk on the stair every morning."
    rent-weekly 420
    beds 2
    comfort 3
    feature "bath"
    feature "larder"
    furnish-slots 4
}
```

Floor 1, to set the tone:

| Place | Where | Rung | Why anyone wants it |
|---|---|---|---|
| The Dairy Loft | Tolbana's edge | let room, 2 beds | the bath (canon's farmhouse room) |
| Over the Whetstone | Tolbana | let room | above the system smith; a workbench; noise |
| The Bell Room | Tolbana, the inn's top floor | let room | the view; raid meetings happen under it |
| The Tanner's Back Room | Horunka | let room | cheap, smells, a curing rack (a station) |
| The Gatehouse Garret | Town of Beginnings | let room | cheapest door that locks; cold |
| The Church Dormitory | Town of Beginnings | let room, 6 beds, nearly free | company; for those with nothing (canon's Sasha kept children here) |
| Miller's Rest | by the millrace | lease, 4 beds | a kitchen, a cellar, the trout at the door |
| The Chandler's Shop | Tolbana square | lease, 3 beds | the square at the door, and a counter nobody sells over yet (§6.6) |
| The Old Forge | Tolbana | lease, 2 beds | a forge of one's own |
| Hollow Farm | between Horunka and the forest | **deed** | a house, a garden, a barn, quiet; nobody will afford it for weeks |

Who holds the Dairy Loft is a fact everyone in Tolbana soon knows. A place being
taken is the ordinary state of things, and waiting for one to fall vacant (or for its
tenant not to come back from the labyrinth) is a thing people will be found doing.

### 6.3 What a home is for

| It gives | Through | Existing things it feeds |
|---|---|---|
| **Rest** | bed and comfort set the `sleep` condition: *slept well*, *slept badly* | fatigue, mending, stress |
| **Storage** | a store of a few places beyond what a person can carry, more by the rung and more with every chest and shelf put in it (§6.4); a larder and a cellar for food and casks | crafters' fuel, cooks' ingredients, batches, books; carpenters' chests |
| **Stations** | kitchen, forge, bench, loom, still, curing rack, bath, garden: a feature of the place or fitted to a lease | every craft, at no hourly fee and at the home's grade |
| **A place to be** | *an evening in* | stress, relationships |
| **An address** | where a person can be found, where they come back to, who their neighbours are | meetings, messages, the tavern they become a regular of |
| **Something to lose** | rent, eviction, an estate | commitments, debt, inheritance |

Rent replaces the inn as the steady sink, and it scales with what a person can afford
in a way a flat inn price never did.

### 6.4 Furnishing

A home has **comfort**: its own, plus what is put in it. Furnishings are made things
with grades (a carpenter's bed, a tailor's bedding and curtains, a smith's lamp and
stove), a home has a few slots for them, and comfort is the sum, capped by the rung.
Comfort feeds rest, *an evening in*, and what a guest thinks of the evening.

This is the demand that keeps a carpenter and a tailor fed between wars, and it is the
first thing in the world that people buy because it is *nice*.

**Room to keep things** is furnished the same way. A home's store holds a number of
places set by its rung, counted as a pack counts them (§4.5), and it is never
unlimited. A chest or a shelf adds places, more the better it was made, and takes a
furnishing slot like a bed or a lamp does. So the same few slots are spent on comfort
or on room, a hunter's loft and a homebody's look different, and a smith who lays in
iron for a month of orders needs a carpenter first.

### 6.5 Households

People who share a home are a **household**: the tenants of one dwelling.

- **The kitty.** Each tenant's share of the rent is a weekly obligation to the
  household. A share unpaid is a broken commitment the others remember.
- **The store.** The home's chest is common. Taking from it is recorded, so "emptied
  the store and left" is recognisable as what it is without a theft system.
- **Living together.** Co-tenants warm to each other week by week, and grate on each
  other by temperament and habit: a night owl over an early riser, a drinker over an
  abstainer, the tactless over anyone. Households form, split and are thrown out, and
  each of those has reasons.

Friend groups that logged in together (Klein's six, Sachi's club) will take a lease
together if they live long enough to afford one. A household is a party that persists
when nobody is fighting: a shared address, a shared purse, a shared store. It is the
thing guilds will be made from on the third floor, and it will exist first.

### 6.6 Left out

Five things an earlier draft of this plan held are not built, by the owner's
decision: none had a gate, and each would have been kept for colour.

- **Shopfront sales.** A shop that sells for its tenant while they are away. A
  shopfront stays a feature a dwelling may have and nothing reads it; prices a shop
  sets belong with the town markets of [FRONTIER.md](FRONTIER.md).
- **Letting rooms.** Nobody is a landlord. A deed is a home that needs no rent.
- **Hosting**, and **the mantel**. An evening in is spent by the people who live
  there.
- **Birthdays.** A sheet has an age and no birthday.
- **Asking a friend to stop drinking.** A habit lifts when the days without it add
  up, and for no other reason.

### 6.7 Estates

When someone with a home dies:

1. If they named an **heir** (an instant act, a friend's name, changeable), what was
   theirs in the home is the heir's, and so is the room if the heir takes on the rent.
2. Otherwise it stays with the household.
3. With neither, the room is cleared at the end of the paid week and the town holds
   an **estate sale**: the dead tenant's things at the general vendor, marked down,
   for a week. Things with provenance come back into the world with a new line in
   theirs.

"Left the loft and everything in it to Kaede" costs one field and one act. It may be
the best sentence a biography ends on.

## 7. Subcampaign E: who a person is

### 7.1 The sheet

Today a person is six numbers drawn from triangles. They become a **character sheet**:

| Part | What it is | Bought with points | Changes in play |
|---|---|---|---|
| **Background** | who they were outside: an age, one of a short list of lives, a comfort food | yes | never |
| **Temperament** | the six existing axes (and perhaps a seventh, §7.3), each a pair of named ends in levels | where an end is an advantage | drifts on shocks, as now, at most two levels |
| **Gifts and flaws** | innate advantages and their opposites, in levels I to V | gifts cost, flaws refund | never |
| **Lifestyle** | what living has made of them | no | earned and lost |

Every trait of any kind is content: a name per level, a `describe` line, a cost, and
modifiers on person stats. Decision code keeps reading `trait(boldness)` as a
permille; a level is where on that scale the person stands and what they are called.

### 7.2 Points

- Everyone is built from the same **budget** (a tuning number; 20 to start). The
  generator draws a background, then buys traits by weighted draw until the budget is
  spent, from a `Character` stream keyed by seed and player.
- **Levels cost more as they rise**: I to V cost 1, 3, 6, 10, 15 times the trait's
  weight. Brave V is rare because it is expensive, and nobody is good at everything.
- **Flaws refund** at the same scale, up to a cap (a third of the budget), so a sheet
  can be lopsided but not absurd.
- **Opposites exclude.** Nobody is both Hardy and Sickly.
- **Costs are checked against the simulation.** `worldlab trait-value` runs a batch and
  reports, per trait level, what it did to survival, level, wealth and standing against
  people without it. A trait priced as an advantage that measures as a liability is
  flagged. Prices are authored, then corrected from evidence.

Two sheets the generator might deal, to show the grain:

```
Haruto Sato, 17 · high-schooler, track team · comfort: curry rice
  Brave II · Gregarious I · Quick III · Tireless II · Spearman I
  Slow Study I (refund) · afraid of deep water I (refund)

Noriko Ishikawa, 44 · nurse · comfort: miso soup
  Steadfast III · Content II · Composed III · Steady II · Fine Palate II · Long Memory I
  Frail II (refund) · Light-headed I (refund)
```

### 7.3 The traits

Card pack 02 holds the traits: 91 of them (§11). What follows is what it wrote.

**Temperament** (seven axes; levels I to V toward either end, none at the middle;
each level has its own word):

| Axis | Low end, I to V | High end, I to V |
|---|---|---|
| courage | Wary · Cautious · Timid · Fearful · Craven | Bold · Brave · Daring · Fearless · Audacious |
| drive | Content · Easygoing · Unhurried · Unambitious · Complacent | Purposeful · Ambitious · Driven · Relentless · Consumed |
| curiosity | Settled · Conventional · Uninquiring · Habit-bound · Incurious | Interested · Inquisitive · Curious · Exploring · Restless |
| sociability | Reserved · Private · Solitary · Withdrawn · Reclusive | Companionable · Sociable · Gregarious · Outgoing · Crowd-seeking |
| steadfastness | Changeable · Fickle · Flighty · Unreliable · Mercurial | Reliable · Steady · Steadfast · Loyal · Unyielding |
| grasping | Generous · Open-handed · Free-giving · Selfless · Prodigal | Careful · Possessive · Grasping · Avaricious · Miserly |
| longing | Present · Settled · At Home Here · Rooted · Reconciled | Nostalgic · Homesick · Longing · Yearning · Haunted |

The first six are the axes the game has (boldness, ambition, curiosity, sociability,
loyalty, greed) under the names a reader sees. Neither end is simply better (the
brave level fastest and die most), so they cost nothing and carry no modifiers:
decision code reads them as numbers, as it does now.

**Longing** is the seventh axis, and new, because it is canon's own subject. Someone
who longs for outside is driven toward the boss, is homesick, and is never quite
settled. Someone at home here keeps house, takes a craft, and may quietly stop wanting
the game to end. It drifts: a home, a household and a trade pull it down; a death
pulls it up. Whether a world's front thins as its towns grow comfortable is then
something the simulation says, not something we wrote. (Decision 10; the pack has
written the axis, so the decision left is whether rules read it.)

**Gifts** (cost) and **flaws** (refund), each in levels I to V. Every gift but two has
a flaw that is its opposite, and nobody holds both.

| Gift | Weight | Does | Its flaw | Weight |
|---|---|---|---|---|
| Quick study | 2 | learns everything faster | Slow learner | −2 |
| Steady hands | 1 | quicker at the forge and the bench | Clumsy | −1 |
| Strong-backed | 2 | carries more | Slight build | −2 |
| Hardy | 2 | tires slower, rests better | Tires easily | −2 |
| Cool under pressure | 3 | a near death shakes them less; shaken later | Rattled easily | −3 |
| Persuasive | 2 | proposals land | Tongue-tied | −2 |
| Sharp dealer | 1 | better prices | Easy mark | −1 |
| Fast healer | 3 | wounds mend and hit points return faster | Slow healer | −3 |
| Capacious memory | 2 | holds more beliefs | Forgetful | −2 |
| Warm-hearted | 1 | ties warm faster | Cold-natured | −1 |
| Restful sleeper | 1 | rest restores more | Restless sleeper | −1 |
| Light-footed | 2 | quicker in a fight, tires slower | Heavy-footed | −2 |
| Iron will | 3 | takes less stress; will in a fight | Weak nerve | −3 |
| Deft fingers | 2 | quicker at the loom and the still | Fumble-fingered | −2 |
| Keen-eyed | 2 | searching finds better | none | |
| Field sense | 2 | searching finds more and better | none | |

**Fears** (flaws, weight −1 or −2): of deep water, of dark places, of heights, of
insects, of blood. Each raises the stress taken in the presence of the thing, by level.

**Aptitudes** (weight 1): one for each of the fifteen weapon types and each of the
eight skills. A level of aptitude is a fifth faster learning of that weapon or skill.

**Knacks** (weight 1): Riposte, Parry, Feint, Charge, Aimed Blow, Guard, Dodge, First
Strike. A knack is a battle build node; the card can only name it.

**Appetite and keeping** (weight 1): Small appetite or Hearty appetite; Travels light
(needs little comfort) or Keeps everything (needs a good deal).

**Fears** do more than any other flaw for the price. Someone afraid of insects is a
different person in the wasp fields: the battle engine already tags species, so the
stress arrives in the fight. Someone who cannot bear the dark below ground will never
be a frontliner, however brave, and will find another way to matter. A career nobody
chose for them.

**Aptitude** is what gives a person a weapon. Each weapon in the world gains its type;
people start with the practice weapon of their best aptitude, buy and commission
within it, and change type only when something clearly better comes to hand. This is
also what gives the first floor more than one weapon identity in the world, which the
battle plan's breadth pass asks for and deliberately leaves to this campaign.

**Backgrounds** (sixteen, each a small bundle with a cost of 2 to 4 points): an age
range, one to three starting traits, two to four comfort foods, and the first line of
a biography.

| Background | Ages | Cost | Comes with | Comfort food |
|---|---|---|---|---|
| Middle-schooler | 12–15 | 2 | Quick study | curry rice, hamburg steak, omurice |
| High-schooler | 15–18 | 3 | Quick study, Searching aptitude | curry rice, ramen, fried chicken |
| University student | 18–24 | 3 | Capacious memory, Searching aptitude | gyudon, curry rice, onigiri |
| Office worker | 22–60 | 3 | Persuasive, Sharp dealer | ramen, tonkatsu, curry rice |
| Shopkeeper | 20–65 | 3 | Sharp dealer, Persuasive | grilled mackerel, miso soup, rice |
| Tradesman | 18–65 | 4 | Steady hands, Carpentry aptitude, Strong-backed | pork cutlet, rice, pickles |
| Cook | 18–65 | 3 | Deft fingers, Cooking aptitude | staff curry, omelette rice, grilled fish |
| Nurse | 20–65 | 4 | Cool under pressure, Warm-hearted | ochazuke, udon, nikujaga |
| Teacher | 22–65 | 4 | Persuasive, Capacious memory | soba, rice and miso soup, sweet bean buns |
| Athlete | 15–35 | 4 | Hardy, Light-footed | rice bowls, grilled chicken, udon |
| Kendo club member | 13–22 | 2 | Sword aptitude, knack: Parry | curry rice, yakisoba, rice balls |
| Programmer | 18–60 | 4 | Quick study, Capacious memory | instant ramen, curry rice, gyudon |
| Hardcore gamer | 13–45 | 3 | Combat aptitude, Quick study | pizza toast, cup noodles, curry rice |
| Farmer's child | 12–30 | 4 | Hardy, Strong-backed | rice, pickled vegetables, grilled fish |
| Retired worker | 55–78 | 3 | Restful sleeper, Field sense | simmered fish, rice and pickles, tea with sweets |
| Service worker | 18–55 | 4 | Persuasive, Deft fingers | ramen, fried rice, curry bread |

### 7.4 Lifestyle traits

A lifestyle trait is **recognised from what a person has actually done**, by the same
kind of rule that recognises a storylet, and it feeds back into what they enjoy.

The fourteen written so far are each the regular of a pastime. Every level makes the
pastime worth a little more to them.

| Trait | First level earned by | And also |
|---|---|---|
| Angler | twenty hours with a line in the water | a better catch |
| Tavern regular | ten evenings drinking in taverns | |
| Bath regular | eight baths | stress fades a little faster |
| Field napper | ten daytime naps away from a bed | rests a little better |
| Sparring hand | twenty hours of sparring | Combat grows a little faster |
| Dice regular | fifteen hours at dice | the dice habit builds faster |
| Walker | fifty kilometres walked on no errand | tires a little slower |
| Reader | twenty hours of reading | holds one more belief |
| Table companion | twenty meals shared by choice | ties warm a little faster |
| Homebody | fourteen evenings in at one address | needs more comfort |
| Gardener | twenty hours tending a plot | |
| Home cook | twenty meals cooked in a home kitchen | Cooking grows a little faster |
| Market regular | eight market days | a better price |
| Restaurant regular | twelve meals bought for pleasure | |

Still to be written are the ones that come from what happened to a person and not
from what they chose to do: Scarred, Survivor, Oathkeeper, Oathbreaker (§14).

They fade with neglect. Gaining or losing one is a chronicle event and a line in a
biography: "took to fishing after the second raid".

**Epithets** are the other face of the same thing: what *other people* call someone.
When enough people hold the same fact about a person (the best cook in Tolbana, landed
the Old King, never broke a promise, took the last blow), an observe storylet gives
them the name. It is never assigned and it can be wrong.

### 7.5 Where the sheet reaches

- **Fights.** Body gifts become battle attributes; a knack becomes a build node;
  aptitude feeds weapon-family proficiency; fears arrive as stress; temperament
  already sets retreat. People stop being the same body with a different level.
- **Fighting style.** A person's doctrine is chosen from their sheet (a fencer with a
  knack for the riposte fights as a duelist) in place of one doctrine for everybody.
  The doctrine tournament already shows plain aggression beats the defensive styles.
  That has to be fixed in content before styles are handed out, or the cautious are
  simply handicapped. It is the first task of the sheet's milestone.
- **External controllers.** An authored sheet within budget is how the cast is made
  (§8) and how a human makes a character. One mechanism, one validator,
  no check on who is asking.
- **The report.** A character sheet per person, every trait and condition with its
  explainer.

## 8. Subcampaign F: the cast

### 8.1 What is fixed and what is not

A cast member is an ordinary simulated player whose **sheet and starting ties are
authored** in `content/cast/`. Fixed across every seed: name, age, background, traits,
aptitude and starting weapon, comfort food, who their
friends were on day one, and a budget multiple. **Nothing else.** No one is protected,
no one is steered. Kirito can die on day three; in some worlds he will.

- **Budget.** The two leads get twice the points, as asked. Every other cast member
  gets one and a half times the ordinary budget, and that is their whole advantage:
  nobody starts knowing anything, the cast included. What makes them themselves is
  where it is spent.
- **Population.** The cast takes the first player ids and counts toward the hundred.
  The name generator avoids their names. `cast` can be switched off by overlay, and
  every emergence gate has to pass both ways.
- **Seeing them.** `worldlab cast --seeds 1..10` prints what became of each across
  worlds: survived, level, career, home, who they ended up beside, how they died. It
  is the most readable diagnostic we will have, and the most fun.

### 8.2 The roster

| Who | Budget | Sheet, in the pack's words | Starts |
|---|---|---|---|
| **Kirito** (Kazuto Kirigaya, 14) | ×2 | Sword aptitude V, Light-footed IV, Field sense III, Fearless, Driven, Curious, Solitary, Homesick; kendo club member | one-handed sword; no friends in the game but one he meets on day one; naps in any patch of sun |
| **Asuna** (Asuna Yuuki, 15) | ×2 | Rapier aptitude V, knack: Riposte, Light-footed IV, Consumed, Haunted, Cooking aptitude IV, Tailoring aptitude II, Quick study III; never played a game | rapier; begins with a *broken nerve*, shut in an inn, as in canon; would pay anything for a bath |
| **Klein** (Ryotaro Tsuboi, 24) | ×1.5 | Outgoing, Unyielding, Warm-hearted III, Curved Sword aptitude II; office worker | curved sword; five friends who logged in with him, already warm; they will want one roof |
| **Agil** (Andrew Mills, 27) | ×1.5 | Strong-backed IV, Greataxe aptitude III, Sharp dealer III, Free-giving, Iron will II, At Home Here; shopkeeper | two-handed axe; wants the Chandler's Shop |
| **Argo** (the Rat, 16) | ×1.5 | Light-footed III, Restless, Sharp dealer IV, Possessive, Capacious memory IV, Persuasive III, Searching aptitude III | knife; sells what she learns, including who asked, and writes it down |
| **Diavel** (22) | ×1.5 | Daring, Relentless, Persuasive IV, Warm-hearted III, Sword aptitude III | sword and shield; calls raids |
| **Kibaou** (24) | ×1.5 | Daring, Tongue-tied III, Driven, Steady | sword |
| **Lind** (20) | ×1.5 | Driven, Loyal to whoever leads him | curved sword; warm to Diavel |
| **Coper** (16) | ×1.5 | Avaricious, Unreliable, Sword aptitude II, Cautious | wants the Anneal Blade first |
| **Lisbeth** (Rika Shinozaki, 15) | ×1.5 | Smithing aptitude V, Gregarious, Strong-backed II, Steady hands III | mace; Smithing; wants a forge of her own |
| **Silica** (Keiko Ayano, 12) | ×1.5 | Light-footed III, Warm-hearted IV, Cautious, Rattled easily I; middle-schooler | knife; the youngest person in the world |
| **Sachi** (16) | ×1.5 | Craven, Weak nerve III, Loyal, Spear aptitude I, Afraid of dark places III; high-schooler | spear; four club friends who logged in with her (Keita, Tetsuo, Sasamaru, Ducker), carried as plain names with ties |
| **Nishida** (58) | ×1.5 | Fishing aptitude V, Cool under pressure IV, Habit-bound, Unambitious, At Home Here; retired worker | will never see the front; the best angler alive on day one |
| **Sasha** (24) | ×1.5 | Unyielding, Selfless, Timid, Warm-hearted III; teacher | holds the Church Dormitory and takes in whoever has nothing |

These are sketches in the traits that now exist; they have not been added up. The
`shared-cast` part of the pack (§11) will carry the sheets that do add up to their
budgets, and replaces this table when it arrives.

Fourteen sheets and nine tied friends. An **extended roster**, authored but enabled
only in larger worlds: Mito, Nezha and the Legend Braves, Thinker and Yulier,
Kuradeel, Godfree, Schmitt, Yolko, Caynz, Griselda, Grimlock, Rosalia.

Left out on purpose: Heathcliff (he is the game's maker with the game's protection,
which no player rule can express honestly; decision 5), and the murder guild (crime is
out of the MVP).

### 8.3 What makes it canon without a script

The sheets do the work, and existing systems do the rest. Diavel is good at getting
people to follow him and calls raids. Kibaou is tactless and driven and takes against
whoever seems to be holding something back. Argo writes down and sells what she
learns, and her guides are the guide system. Coper is grasping and fickle and wants
the quest reward that already exists. Asuna starts broken, is Driven V and Longing V, and
there is exactly one private bath in Tolbana. Lisbeth wants the Old Forge and Agil the
Chandler's Shop, and neither can afford it yet. None of that needs an event. Whether
it produces the story people know is for ten seeds to say, and the differences are
the entertainment.

Observe storylets recognise the echoes when they happen ("a solo swordsman took the
last blow and the blame"), and never cause them.

## 9. Words before numbers

The report says things like "Smithing 183‰" and "confidence 640‰". A permille is how
the simulation counts; it is not something a reader should have to decode. The rule
for everything shown to a person (the report, the text client, a biography):

> **A number is shown only where the reader could act on the number.** A price, a
> count, a level, a day, a plus. Everything else is a word, and the number sits behind
> it in the explainer for whoever wants it.

One more primitive carries it: a **scale** is a named ladder from a range of a
quantity to a word, in content, like everything else.

```kdl
scale "skill-proficiency" {
    describe "How practiced someone is at a skill, from first attempts to work they can rely on under pressure."
    below "Untrained"
    rung 1    "I"   "Novice"
    rung 200  "II"  "Journeyman"
    rung 400  "III" "Adept"
    rung 650  "IV"  "Expert"
    rung 850  "V"   "Master"
}
```

So a sheet reads **Smithing II (Journeyman)**, hovering it says "Journeyman: 200 to
399 of 1000; this smith stands at 312. Kobold-iron work asks for 300.", and nothing
in the report prints a bare ‰ again. Skill ranks use the same I to V as traits, which
is deliberate: a person is a list of named things at levels, all read the same way.

The thirteen scales of card pack 02, each with the word below its first rung:

| Quantity | Reads as |
|---|---|
| skill proficiency | Untrained · I Novice · II Journeyman · III Adept · IV Expert · V Master |
| how sure a belief is | uncertain · doubtful · leaning · likely · confident · certain |
| how old a belief is | new · fresh · settled · old · entrenched · long-held |
| warmth | cold · civil · comfortable · fond · attached · devoted |
| trust | wary · guarded · testing · trusting · reliant · unreserved |
| respect | dismissive · noted · regarded · respected · esteemed · authoritative |
| stress | calm · uneasy · strained · shaken · worn down · at the edge |
| health between fights | critical · failing · battered · recovering · sound · hale |
| fatigue | fresh · used · tired · weary · spent · exhausted |
| a chance (an upgrade, a catch, a recipe) | hopeless · long shot · unlikely · even · likely · near certain |
| comfort of a home (§6.4) | wretched · bare · plain · comfortable · good · fine |
| a habit (§4.4) | none · occasional · regular · habitual · tolerant · dependent |
| armor protection | none · light · modest · sound · heavy · formidable |

A trait reads as its own level names (§7.3) and a grade as its own words (§2.4). Two
scales are moved onto the game's own units when they are imported: stress, written
on a range of a thousand, onto the game's hundred (uneasy from 20, strained 40,
shaken 60, worn down 80, at the edge 95), and the age of a belief onto whole days
(fresh from 1, then 3, 5, 7, 9). Rule coefficients in the glossary are percentages
and multiples; the calculation view under a blow is the one place that keeps the
simulation's own figures.

Where a number stays: col, counts, levels, pluses, days and hours, vitality in a
fight's summary table, and the calculation view under a blow, which exists for people
who want the arithmetic and should keep every figure.

Scales also give content a vocabulary to gate on. A recipe that "asks for a
Journeyman" and a book that "a Novice cannot follow" are the same thresholds, said in
the words the reader has already learned. The agents never see a scale; they read the
permille as they do now.

## 10. A day, when it is all there

To check that the pieces are one world and not six features. Tolbana, day 23, rain.

> The rain started before light, so the millrace is lined with people who would
> otherwise be in the hills, and the trout are rising for all of them. Nishida has been
> there since four and has the only rod that will hold a char.
>
> In the Old Forge, Mio has had *Kobold Ironwork* for six days and has not sold it,
> lent it, or let anyone copy it. She has an order for a Fang-Edged Falchion, payment
> on delivery, and no Alpha Fang. The party she sent for one came back last night with
> two wolf pelts and a ruined skull: nobody told the new man to leave the head alone.
> She pays them for the pelts.
>
> Above the dairy, three people share two beds and a bath. One of them has not paid
> her share this week and the other two have noticed the store is short of metal.
> Tonight is the eve of a raid. Kaede is cooking for it: the Miller's Rest kitchen,
> eleven guests, a stew that needs prime loin she does not have and a plain one she
> does. It will come out good and not excellent, and eleven people will go into the
> labyrinth tomorrow fed, warm with each other, and one grade short.
>
> In the tavern under the Bell Room a man who lost his friend on day 19 is on his
> fourth ale. By ten he will have told the table where the second chest is. By
> midnight he will have signed for the raid.

Every sentence of that is a mechanism in this document and a line some biography
could carry. None of it is an event.

## 11. Content, cards, and where it lives

**What is written.** The request for all of this content, for all ten floors, was
`docs/content/ENRICHMENT-PROMPT.md` as it first stood. Its answer is card pack 02
(`content/cards/pack-02/`, whose README says what state it is in). Four of its
thirteen parts came: `shared-rules`, 166 cards (13 scales, 29 conditions, 3
habits, 91 traits, 16 backgrounds, 14 pastimes), from which §3, §4.4, §7 and §9 of
this plan are written; `shared-larder` (108 cards); `shared-cast` (35 sheets); and
`floor-01` (160 cards). `a2-cards check-cards` checks the whole pack against that
request's rules, and `import-cards` writes the kinds the game has. The life of
floors 2 to 10 never came. That file is now the request for it and for what the
next campaign needs besides ([FRONTIER.md](FRONTIER.md) §11), written against the
tree as this campaign leaves it.

Milestone by milestone, the cards are imported into the tree below as the kinds they
describe are built: E0 takes the scales, conditions and habits; E1 the traits and
backgrounds; E8 the pastimes.

```
content/
  rules/world/      conditions.kdl  traits.kdl (grown)  backgrounds.kdl  pastimes.kdl
                    habits.kdl  stocks.kdl  calendar.kdl  furnishings.kdl  scales.kdl
  larder/           fish.kdl  meat.kdl  forage.kdl  staples.kdl  dishes.kdl  drinks.kdl
  arsenal/<type>    gains the plain recipes of its type, beside the weapon they make
  cast/             kirito.kdl  asuna.kdl  …   (one file per person or group of friends)
  floors/<n>/       waters.kdl     catch tables
                    larder.kdl     the game, forage and dishes this floor adds
                    library.kdl    its books, and the recipes in them
                    dwellings.kdl  its rooms, houses and shops
                    world.kdl      gains chests; bestiary entries gain stocks, keys
                                   and harvest conditions on their drops
```

A recipe is written beside the thing it makes; a book lists recipes by name. The
larder is to food what the arsenal is to weapons: what belongs to no floor.

**Cards.** The ten-floor pack came in as content cards, and the same route serves
here. New card kinds: `fish`, `ingredient`, `dish`, `drink`, `water`, `material`
(a stock and a worth, or a key and its harvest condition), `recipe`, `book`, `chest`,
`dwelling`, `furnishing`, `pastime`, `trait`, `background`, `cast-member`.
`a2-cards pack-prompt` grows a section for them, so a second request can go out the
way the first did: *for each of floors 1 to 10, its keys and what carries them, its
books and where they lie, its waters and tables, its dishes, its rooms to let; each
following the floor's climate*.

The existing pack's 87 material cards already say what each drop is "used for" in a
sentence. Under this plan that sentence becomes a stock and a worth, or a key and the
recipes that ask for it, and the checker can refuse a rare material nothing asks for.

## 12. Contracts this changes

| Where | Change |
|---|---|
| World pack | conditions, pastimes, habits, calendar, traits with levels and costs, backgrounds, cast, waters, recipes, books, chests, stocks, dwellings, furnishings; item kinds `ingredient`, `food`, `drink`, `tool`, `part`, `book`, `furnishing`; a weapon type on weapons; stock and worth, or key and harvest condition, on drops. `PACK_FORMAT` bump. |
| Per-person state | sheet (about 40 B), conditions (≤ 64 B), habits (≤ 16 B), stocks (20 B), known recipes (a bitset, ≤ 32 B), last meals and pastimes (≤ 24 B), home and heir (6 B), age (1 B); stacks keyed by kind and grade. Each gets its line in the memory budget table. `SAVE_FORMAT` bump. |
| World state | water stocks; batches; opened chests; dwellings (tenants, paid-through, furnishings, store); weather. |
| Battle setup and outcome | statuses a fighter enters with; attribute overrides and build nodes from the sheet; per-person doctrine. `check-bridge` learns `mirrors-condition`. The outcome already carries part conditions; drops read them. |
| Protocol | `SelfStatus` gains sheet, conditions, habits, stocks, home; new verbs and proposal kinds; `PROTOCOL_VERSION` bump. |
| RNG | new tags `Character`, `Fishing`, `Making`, `Chest`, `Weather`, appended. |
| Verbs | new: `make`, `fish`, `relax`, `share-meal`, `rent`, `move-out`, `furnish`, `store`, `name-heir`, `teach`; proposal kinds `outing`, `spar`, `order`, `tenancy`, `lesson`. Gone: `upgrade`, `craft-prosthetic` (recipes under `make`). Each new one with content definition, resolver, tests, chronicle template. |
| Economy | bulk materials stop being items; price facts for them become per stock. Rent joins the sinks; the flat inn price becomes the bunk's. |
| Docs | VISION principle 2, mvp/README scope, ROADMAP phase 2, floor1.md §§7–8, agents.md, architecture.md budget table, DECISIONS. |

Invariants that do not move: integers only; ordered iteration; decisions see only the
view; one verb, one definition; no rule asks whether a player is human, or is cast.

## 13. Plan

**Landed: E0.** The campaign runs on the first floor and ends with the owner
reading the HTML history; [FRONTIER.md](FRONTIER.md) follows that review. A world
of the first floor lasts about three weeks (first clear on day 18 to 49), so a gate
below that needs months of someone's life may be unreachable; where that is so the
milestone records the gate as unmet for want of time and the next campaign's first
milestone measures it again. No number is tuned to force such a gate.

Each milestone ends with tests green, a three-seed `worldlab batch` compared against
the one before it, and the boss still cleared in every one of the three. Three seeds is
the size of every batch in this plan; a gate below that says "most worlds" means two
of the three. Primitives
first; then the sheet, which everything reads; then the cast, which is cheap once the
sheet exists and the best way to see whether sheets work; then making, because the
table and the cup are recipes; then the larder; then a roof to put it all under; then
leisure, which needs every place the others built.

| # | Milestone | Builds | Done when |
|---|---|---|---|
| **E0** | **Primitives** | person stats and modifiers; conditions with slots, chains and expiry; grade; habit; batch; scales, and the report, the text client and biographies saying every permille through one; conditions entering fights; explainer text on everything | with no new content a ten-seed batch is unchanged in every metric; a test condition changes fatigue, shows in the view and enters a fight as its status; no `‰` appears anywhere in a generated report outside a calculation view |
| **E1** | **The sheet** | doctrine balance first (no style wins seven in ten against most others); backgrounds, levelled temperament, gifts, flaws and fears, the point generator, aptitude and weapon types in the world, sheet into fights, per-person doctrine, `trait-value`, the sheet in the report | every sheet sums to its budget; at least four weapon types are each carried by a tenth of the living; no trait level measures against its price; clear rate holds |
| **E2** | **The cast** | `content/cast`, authored sheets and ties, the overlay switch, `worldlab cast` | cast sheets validate at their budgets; gates pass with the cast on and off |
| **E3** | **Making** | stocks and keys; harvest conditions read from fights; the recipe primitive and `make`, with tempering and made parts moved under it; grade on gear; books, reading, teaching, taking apart; chests; Tailoring and Carpentry; parts; orders | every rare thing on the floor is made in at least 5 of 10 worlds and by few hands; a book changes hands in most; a key is hunted to order in most; plain gear is cheaper from a player than from a shop; no world is locked out of a recipe for good |
| **E4** | **The table** | ingredients, fed conditions, plain fare, the grocer, house specialties, Cooking, comfort food, cooking to commission, shared meals, the Cook career, the *live well* goal | most people eat a proper meal on most days; a known cook exists in at least 7 of 10 worlds; food is between a tenth and a quarter of spending; deaths per world do not rise |
| **E5** | **The water** | waters, catch tables, stock, `fish`, rods and bait, hidden pools as facts, the Angler career, the named fish | fish reach cooks through trade in at least 7 of 10 worlds; a hidden pool changes hands as knowledge in some; the Old King is landed in a few worlds and not in most |
| **E6** | **The cup** | stimulants, drink, tipsy to hungover, loose tongues and rash promises, habits and dependence, Mixing, batches, draughts | between 3 and 12 in a hundred become dependent and someone in most worlds gets out; a secret leaked drunk and a promise made drunk each appear in at least 5 of 10 worlds; half the draughts drunk were made by a player |
| **E7** | **A door that locks** | the ladder, named dwellings, rent and eviction, storage with a limit that chests and shelves raise, stations, furnishing and comfort, households, heirs and estate sales | by day 30 most of the living have an address and a tenth share one; every named place on the floor is held in most worlds; an eviction, an inheritance and an estate sale each appear in at least 5 of 10; someone adds storage to a home in most worlds |
| **E8** | **Leisure and nerve** | the stress table and its upper states, pastimes, freshness and company, weather, the calendar, outings and sparring, lifestyle traits, the longing axis if taken | nine people in ten have a pastime they return to; time shaken falls for people who have one against those who do not; lifestyle traits appear in most biographies; the front is no slower than before the campaign |
| **EA** | **The apothecary** | remedies that differ in kind (quick and slow draughts, bandage, antidote, tonic, nerve draught) and field tools (smoke pot, net, fire flask, venom phial) as made things, each a world item with its counterpart in a fight; salve, poultice and sleeping draught as conditions; their recipes, grades and the keys the best ask for; the pack (one limit on everything carried and not worn, bulk included; the rest kept in a home's store) and the belt within it; packing for a trip by the believed danger of the place, its length and company; when each fighting style uses each thing; draught-sickness. Built after E3 to E8, on `make`, homes, the fight bridge and the styles | at least six kinds are used in fights in most worlds and the plain quick draught is under half of all uses; a bandage or an antidote is used on what it treats in most worlds; most of what is used was made by a person; four different belts are each carried by a tenth of the living; people carry more remedies to a place they believe more dangerous, and a trip ends on a full pack in most worlds; people with a home keep more than their pack holds and people without one sell or leave what they cannot carry; deaths per world do not rise |
| **E9** | **Telling and tuning** | chronicle kinds with templates and weights; biography chapters (a home, a craft, a habit, a household); codex entries; card kinds and the second pack prompt; the economy pass; docs | the biography review grades lives more distinct than before the campaign; "shaped by material conditions" rises; all hard gates pass |

The eight story shapes this campaign first planned for E9 (drowning grief, the cook
everyone waits for, the angler's secret, the feast before the raid, the drunk promise
kept, the book nobody would sell, the empty chest, the room that fell vacant) and its
epithets are not built here. They are written as story patterns in the campaign that
follows ([STORY.md](STORY.md)), which gives recognition a language of its own; writing
them first as Rust detectors would be writing them twice. E9 records the chronicle
events those patterns will read.

What can go wrong, and what watches for it:

- **People fish while the boss waits.** The clear day is compared at every milestone.
  The intent is that rested, fed, housed people fight *better*, so the front should
  move no slower. If comfort only delays it, comfort is priced wrong.
- **One best routine.** Savour variety, taste, price and scarce rooms are there to
  prevent it; the batch reports how many distinct routines and homes are in use.
- **A world locked out.** The only reader of a book dies with it. Taking apart and
  working out exist for this; the batch counts recipes no living person knows.
- **Stocks flatten the world.** If nobody can tell floors apart by what they carry,
  the keys are not doing their job. The batch reports which keys moved and why.
- **Decision cost.** Two or three more goals and a few dozen considerations. The
  optimization pass now under way sets the budget this must stay inside.
- **Size.** This is larger than the battle campaign's content side. E0 to E3 stand on
  their own as a release; the rest can follow in any order after E3.

## 14. Decisions

The campaign is built on the recommendation in each entry below, the owner having
asked for it to be carried through. Any of them can be reversed; each says what the
alternative was.

1. Section 8.2 is a sketch from canon; the sheets themselves are asked for in the
   content request and arrive as the pack's `shared-cast` part.
2. **Hunger.** Soft, as written: a day without a meal is unpleasant and never fatal.
3. **A third skill slot at level 6**, as in canon. Recommended: with eight skills,
   two slots makes everyone a specialist and nobody a person.
4. **Cast size.** Fourteen sheets plus nine tied friends is about a fifth of a world
   of a hundred. Recommended as written; a core of six is the cautious choice.
5. **Heathcliff.** Left out, because what makes him Heathcliff is an exception to the
   rules. He could come in as simply a very good shield-bearer with a ×2 sheet.
6. **Under-twenties do not drink.** Recommended.
7. **Bulk as pure numbers.** Recommended as written: a boar hide is "hide 1" the
   moment it is picked up. The alternative keeps every common drop as a named item
   that merely *counts as* fuel: more vocabulary in a pack, far more bookkeeping.
8. **One verb, `make`.** Recommended: tempering and made parts become recipes and
   their verbs go. It is the larger change and the cleaner world.
9. **Two new crafts** (Tailoring, Carpentry) **and Mixing** in place of Brewing.
   Recommended. Without Carpentry there is nobody to furnish a home or haft a spear.
10. **Longing**, a seventh axis. Recommended, with the front's pace watched closely.
11. **Player landlords** (letting rooms in a deed). Left out by the owner (§6.6).
12. **Weather.** Recommended in: one roll a day, and a dozen things read it.
13. **What the first part of the pack does not say.** Four things this plan describes
    that `shared-rules` did not write. Each is a handful of cards, to be asked for
    with the parts still outstanding or written here:
    - what people enjoy by temperament (the timid a bath, the bold dice): no pastime is
      liked by a temperament, only by the lifestyle trait it earns and a gift or two;
    - holding drink and taking to it: nothing touches `alcohol-tolerance` or
      `habit-gain:alcohol`, so everyone drinks alike;
    - a body in a fight: only Iron will and Weak nerve reach a fight attribute, so the
      sheet does not yet make anyone stronger, quicker or keener in a fight;
    - lifestyle traits that come from what happened to someone: Scarred, Survivor,
      Oathkeeper, Oathbreaker.
    Also: savours grow by a fight stat per grade of dish (to be capped on import).
