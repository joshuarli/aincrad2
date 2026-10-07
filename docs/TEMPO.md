# Tempo: fights that swing

Status: **T0–T4 implemented.** Campaign T of [CAMPAIGNS.md](CAMPAIGNS.md). The
battle system is in [BATTLE.md](BATTLE.md) and where it stands in
[battle/STATUS.md](battle/STATUS.md); this plan adds to both and is folded into them as
it is built.

At this campaign’s starting point a fight was accurate and a little airless. Every world fight starts with both
sides ready, on one band, nobody having seen the other first. Morale only ever falls.
Momentum is each fighter's private number. The gauges that decide who breaks are
hidden, and the page says "morale became shaken". The engine knows a great deal that
the reader is never shown, and the people in the fight do not react to each other's
best and worst moments.

This plan makes a fight **begin** somehow, **swing** for everyone watching, reward
people for **acting together**, and be **told at the pace it was fought**.

## Implementation record

T0 provides three inline gauge chips per step with overflow counts, a tide chip when
the tide changes band, and private start/low/end nerve pips. The sheet tells no bare
gauge movement as a step, lists no full ledger of gauge changes, and carries no
explanatory notes on mechanics; all three were built and then removed as noise. T1 provides typed
approaches, deterministic notice breakdowns, surprise, distance, first moments, five
ground readers, and `Policy.encounters` through the shared `set-policy` act. The
three scenarios are `tempo-ambush`, `tempo-prepared`, and `tempo-blunder`; narrow
ground is exercised by the prepared fight. T2 replaces one-way cohesion with
witnessed deeds, both upper morale rungs, tide, counterweights and species nerve.
The bridge records `turned-fight`, `heartened`, `lost-heart-first`, `fight-comeback`
and `fight-rout`, and keeps the causal event for the fight panels.

Company support was added on 2026-10-07: each other active companion sharing a
successful combat deed adds 100 permille to the friendly morale multiplier,
capped at 300 extra permille. The active, unsurprised doer and eligible friendly
witnesses count. Witnesses also gain three momentum from the deed; the doer's
personal momentum keeps its ordinary cause. Successful combat deeds are first
blood, telling blows, foes felled, parts broken, blows turned aside and actions
interrupted. Other sights and speech use their existing rules. This works for
either side, with the existing perception and facing gates, and gives larger
companies a basis for later guild coordination.

Focused checks cover opening delays and recalled warning, blunders, first blood,
witnesses, recorder independence, underdog scaling without attack bonuses, second
wind, rounded cornered floors, known phases, overreach, private sheet values and
declining versus fighting with the same act. Compiler checks and these focused
checks replace the milestone performance and sweep gates for this feature wave.
Integrated calibration, duel tables and world exercise observations remain the
integration owner’s verification; no new sweep numbers are claimed here.

Provider coupling: Renown grants the turned-fight deed; Nerve gives an authored
eight-point comeback reprieve and eight-point rout strain, both tied to the fight
receipt. Bonds and persistent personal fight familiarity are passed by the bridge. A subjective monster-strength estimate has no provider on this base:
notice uses perception (including the bridge’s searching bonus) and own recalled
techniques; avoidance compares authored monster level to the leader’s level.
Party members retain a receipt-backed memory when the leader’s encounter policy
overrides their own, whether the leader fights or declines.

Counters are authored in `experiments/exercise-counters.kdl`: openings and
heartened facts, observed ambushes/deaths, meetings/deaths, declined fights,
first-blood and first-heartened winner shares, unchosen fights/deaths, and
zero/one/several turns. Unchosen means travelling, occupied or roused; it is
counted from the recorded approach, before any outcome.

T3 adds subjective bonds and a bounded same-side fight count on each retained tie.
The bridge passes only companions on the same side. Bonds scale witnessed deeds and
companion falls; switches consume their opening and swap formation slots, with the
incoming fighter's delay shortened by fights together. A timely answer begins
its first full technique with the existing preparation credit. Cover persists through its
authored interception window and corners the defender beside the fallen. Adventurers
rally, steady, cover, switch and call out; leaders can issue orders. Call-outs teach
at rumour confidence. Wolves howl and sentinels steady their own side.

T4 adds tide, turn, shape and reaction conditions to narration. Even stretches can
compress; surges keep each blow and a turn gets a separate paragraph with the largest
named reaction. Shape is oriented to the first principal side (the world party):
wire-to-wire, comeback, collapse, see-saw, grind, rout or ambush. A deed changing a
band is a local turn; see-saw and the summary budget count reversals of the lead
across even. Twelve battle recognizers each have a positive and near-miss fixture;
four world observer patterns connect turns, heartening, routs and collapses to lives.
The bridge records each completed instance as a zero-significance `fight-fought`
receipt and a loss from ahead as `fight-collapse`, preserving its leader and
companions. Nerve tests and social facts share the instance as their cause. A later
departure is recognized only when it cites that loss; refusal after a rout also
requires the typed intended ground of the refused trip.

The `tempo-switch-history` scenario has a matrix over one pair's prior fights (zero
versus six), with all other combat inputs held equal. Focused tests cover timing,
cover, bonds, recorder independence, shape classification and storylet near misses.
Integrated world exercise and balance measurements remain the integration owner's
checks; this wave claims no calibrated win or death rates.

## 1. Starting point before this wave

| Exists | Missing |
|---|---|
| A morale gauge per fighter (its top is the `resolve` stat), `shaken` and `broken`, a side's cohesion that wears as members fall, a leader who steadies, rout that spreads | Anything that **raises** morale but a rally. Nobody is heartened by what a companion does |
| A momentum gauge per fighter and a `flowing` status | Any momentum a side shares. Any effect on the telling |
| Range bands, formations, engagement, flight | A world fight that starts anywhere but toe to toe (`bands: 1`, no zones). STATUS lists it as a gap |
| Per-source clocks; whoever is quicker acts more often | Who moves **first**, and why. Everyone's first moment is the same |
| Perception stats; telegraphs read by degree | Noticing the enemy before the fight. Surprise. Lying in wait |
| Speech acts as abilities: rally, taunt, warning, call-out, order; tempo credits; interception | Shipped doctrines that use any but the warning. STATUS lists it as a gap |
| `gauge-changed` events with causes; a trace of every blow's calculation; a sheet that tells the fight step by step | The sheet showing any gauge but vitality. An explanation of a mechanic in a sentence |
| Twenty-three battle storylets; significance; compression of dull stretches | A telling that changes pace. A storylet that knows the fight turned |

The work is therefore three parts new rule, two parts showing what is there.

## 2. Rules for this plan

1. **Natural first.** Every mechanic is something a person would say happened: they
   saw us first, he was not ready, that blow put heart into everyone, she stepped in
   as he stepped out. A mechanic that needs its name explained is cut.
2. **Swings must be able to swing back.** Anything that helps the side ahead has a
   stated counterweight (§4.4). A fight decided by its first good blow is a worse
   fight than today's.
3. **Preparation and knowledge still decide.** Nothing here adds a die where there
   was none. The opening is a margin between what one side shows and the other
   notices, as a blow is a margin. A swing is caused by a deed.
4. **Duels move as little as they can.** A swing needs a witness, so a fight of one
   against one is untouched by §4 except for first blood (§4.1), which lifts whoever
   drew it. A scenario that states no opening gets today's: both ready, one band.
   The mirror stays even by symmetry; the armor ladder, the duel tables and the
   style tournament are run again when first blood lands (T2) and their new numbers
   recorded in STATUS, and every other sweep keeps its numbers.
5. **Shown or it did not happen.** Each mechanic ships with its event, its chip on
   the sheet and at least one phrase. No hidden gauge decides
   a fight on the page without the page saying so.

## 3. The opening

A fight gains a first paragraph: how the two sides met.

### 3.1 The approach

The world already knows how an encounter came about and throws it away at the bridge:
a hunter went looking, a party was walking through, someone was gathering with their
hands full, a trap sprang, a door was opened on a room, a raid formed up at a boss's
gate. The bridge hands the engine an **approach** for each side, from a closed list:

| Approach | Means |
|---|---|
| `hunting` | looking for exactly this; weapons out; moving quietly |
| `travelling` | on the way somewhere; weapons sheathed; watchful by habit |
| `occupied` | gathering, fishing, resting, eating, carrying: hands and eyes elsewhere |
| `lying-in-wait` | still, hidden, chosen ground (a pack at a den, a person in ambush) |
| `arrayed` | formed up and expecting it: a raid at a gate, a duel |
| `roused` | woken or disturbed in its own place |

### 3.2 Noticing

Each side shows something and notices something. For each pair of sides:

```
notice = watcher's watch − other's stealth − ground and weather + bounded named perturbation
```

- **Watch** is the best perception on the side, helped by an `occupied` or `roused`
  approach not at all and by `hunting` a good deal; a scout's skill adds; fatigue
  and stress take away (a worn-down party is jumped more).
- **Stealth** is the worst on the side (a party is as quiet as its loudest member),
  helped by `lying-in-wait` and by small numbers; a creature's own tags count (a
  wolf stalks, a wasp nest can be heard from the path).
- **Ground and weather** come from the place: fog, dark, tall grass, a corridor's
  corner.

The margin is read on a ladder, as a blow's is:

| Each side's notice | The fight opens |
|---|---|
| one far ahead | **ambush**: the other side is `surprised` |
| one ahead | **the drop**: that side saw first. It chooses the distance, starts with its technique already begun if it wants, and may decline (§3.5) |
| near even | **a meeting**: both ready, at the place's usual distance |
| both far behind | **a blunder**: both surprised, at arm's length |

### 3.3 Surprise

`surprised` is a status, so it is told and explained like any other:

- no guard, no dodge and no reactions while it lasts;
- the first decision comes late, by a delay that experience and perception shorten.
  Veterans gather themselves first. Each fighter's surprise ends on their own clock,
  so a surprised party comes to in a ragged order, which reads well;
- being surprised costs morale at once and puts stress on the nerves
  ([STRESS.md](STRESS.md) §4).

Someone who **knows** the creature ambushes (a `monster-technique` belief, a briefing)
is surprised for less: the knowledge the system already rewards.

### 3.4 Distance and first moves

- **Distance.** World fights stop starting on one band. The place gives a usual
  distance (a corridor is close, a meadow is not); the side with the drop moves it
  one band either way. This is what finally gives a charge, a thrown thing, a spear's
  reach and `knack-charge` a fight to matter in.
- **First moves.** Each source's first moment is set from what would set it:

  ```
  first moment = base − quickness (agility, perception) + what is in hand + approach
  ```

  A knife is out before a greatsword. Hands that were full come last. `arrayed` and
  `lying-in-wait` start a technique's startup before the first tick. After the first
  moment the clocks run as they do now; this is not a turn order and adds no system.
- The engine emits one **`opening`** event: approach, each side's notice with its
  parts, the ladder's reading, the distance, and every fighter's first moment with
  the parts that set it. It is the fight's first sentence and the sheet's first
  panel.

### 3.5 Seeing them first and not fighting

A side with the drop need not fight. This is a **standing policy** each person
already sets, beside the threshold they leave a fight at: avoid what looks stronger
than this; take what looks weaker; always fight. It is read by the bridge before the
fight is built, so it adds no pause for a human and no path only one controller has.
A party whose members' policies disagree does what its leader's says, and the others
remember.

Declining is recorded (`slipped-past`), counts as having seen the creature, and is
the first thing in the simulation that lets care avoid a fight outright. It is
meant for the weak above all: someone out of their depth who is lucky or watchful
enough to see the thing first gets to walk away from it. Hill wolves cause half of
all deaths today, most of them to people who had no say in whether the fight
happened. The default policy for a person with nothing else set is therefore to
avoid what looks stronger, and deaths in fights the dead never chose is the number
this is expected to move.

### 3.6 Ground

World fights are built with an empty arena. The place now gives one: a few zone states
from its ground and the day's weather, using the reaction table that exists.

- `narrow` (a corridor, a stair, a den mouth): at most two abreast. A line of two
  holds four; numbers count for less. The oldest tactic there is.
- `soft` (mud, sand, after rain): heavy techniques cost footing; a failed one opens
  the fighter.
- `broken` (scree, roots): flight is slower and catches more.
- `dim`, `fog`: notice suffers both ways; telegraphs are read a degree worse.
- `high ground`: one side's, from the approach.

Five states, each read by one existing stage of the pipeline. No sixth without a
reader.

## 4. The swing

### 4.1 Deeds are seen

When something weighty happens in a fight, everyone who can see it feels it. The
engine already weighs events for narration; the rules pack gains a table of **deeds**
and what each is worth to a witness:

| Deed | To the doer's side | To the other side |
|---|---|---|
| **first blood**: the first blow of the fight to draw it | heartened, the one who drew it most of all | daunted, a little; the one bled more |
| a telling blow (high margin, or a large share of the target's vitality) | heartened | daunted |
| a foe felled | heartened, more | daunted, more (exists as ally-fell) |
| a part broken or severed on something large | heartened | daunted, or enraged per creature |
| a heavy technique turned aside whole | heartened | daunted, a little |
| a wind-up broken before it lands | heartened | |
| a companion pulled out of danger (an interception, a tending under threat) | heartened | |
| a companion left to it | daunted | |
| a phase begins that the side **was told of** | steadied: "as she said it would" | |
| a phase begins that nobody was told of | daunted | |
| a rally, a taunt that lands, a war cry | by the ability | by the ability |

What a witness feels is the deed's weight scaled by three things, each already known
to the engine:

- **How much it was against the run of play.** A blow from the side that is losing
  is worth more than one from the side that is winning. This is the first
  counterweight (§4.4).
- **Who did it.** The leader's deed counts more. So does a deed by someone the
  witness is bound to (§5.3).
- **Whether they saw it.** Perception as it stands; a fighter facing the other way,
  or downed, feels nothing.
- **Who shares the success.** A friendly combat deed gains the capped company
  multiplier above. Each eligible witness also gains the authored small share
  of momentum. The same fall cannot pay again when downing is followed by death.

So a huge hit landed lifts the party, and a huge hit taken shakes it, by one rule.

First blood is the one deed that needs no witness and no margin: whoever draws it
is lifted themselves, in a duel as in a raid. It is small, it happens once a fight,
and it is why the first exchange of any fight is worth reading. In a duel to first
blood it is the whole fight; in one to the death ([RENOWN.md](RENOWN.md) §5.1) it is
the moment the crowd leans in.

### 4.2 The ladder, both ways

Morale has two rungs below steady and gains two above:

`broken · shaken · steady · heartened · exultant`

Every named status must change a decision, as the battle plan requires:

- **heartened**: holds on longer than their own leave-below; picks the bolder of two
  near-equal techniques; takes less stress from what they see.
- **exultant**: all of that, and overreaches: guard a stage worse. It is how a side
  that is winning gets someone hurt (the second counterweight).

### 4.3 The tide

A side's `cohesion` only ever wears down. It becomes the **tide**: one signed value
between the two principal sides, moved by every deed of §4.1 and settling back toward
the middle when nothing happens. Five bands:

`routed · on the back foot · even · pressing · surging`

The tide is deliberately weak as a rule and strong as a reading:

- **As a rule** it does three things, all through people and none through the dice.
  It sets which way morale drifts between deeds (a side pressing recovers nerve; a
  side on the back foot does not). It is the "run of play" §4.1 scales by. And it is
  something every doctrine may ask about, so it changes **what fighters dare**: a
  side pressing commits to its heavier techniques and closes; a side on the back
  foot guards, gives ground and looks for the door. It does not touch accuracy,
  damage or speed. A surge is felt because everyone in it starts fighting like
  people who are winning, not because a number was added to their blows.
- **As a reading** it is what the telling keeps pace with (§6), what the storylets
  recognise (§7), what a doctrine may ask about (`tide`), and what the sheet draws.

### 4.4 Counterweights

Stated because rule 2 demands it. Each is a mechanic in its own right.

| Counterweight | What it is |
|---|---|
| **Against the run of play** | the underdog's deed is worth more, the favourite's less (§4.1) |
| **Overreach** | `exultant` fighters guard worse (§4.2) |
| **Backs to the wall** | a fighter on a side at `on the back foot` or worse who cannot leave (no way out, or a downed companion they are standing over) gains `cornered`: morale cannot fall below shaken while it holds, and rage builds faster. A trapped party fights; it is the ones with a door who run |
| **Second wind** | once a fight, when a winded fighter is heartened, a share of stamina comes back |
| **The pack's own nerve** | a creature kind says what daunts it and what does not. Wasps do not care what happens to wasps. Kobolds break when their sentinel falls. A boss is daunted by nothing and enraged by a broken part. So a party cannot ride one good blow through everything |

### 4.5 What it does afterwards

Through the seams of [CAMPAIGNS.md](CAMPAIGNS.md) §4, with no Rust shared:

- The engine emits rule-level facts: **turned the fight** (the deed after which the
  tide crossed from behind to ahead and stayed), **heartened** (who lifted whom, for
  the largest lift of the fight), **lost heart first** (who broke with the most left
  in them). The bridge records them as chronicle kinds.
- Those kinds carry consequence lines. Whoever turned a fight is warmed to and
  respected by those they heartened (a relation rule). It is a **deed** for
  [RENOWN.md](RENOWN.md). A fight won from behind **eases** stress for the side that
  won it, and a rout strains ([STRESS.md](STRESS.md)).
- Fighting beside someone known for it starts a companion a little heartened. The
  bridge passes it in as a condition, from the companion's own belief about them.

## 5. Acting together

### 5.1 The switch

The source material's own party technique, and it is nearly free here. One fighter
turns or staggers the enemy and calls it; a companion steps into their place with a
full technique while the first steps back to breathe.

It is a speech act (`switch`), a swap of formation slots, and a tempo credit for the
one stepping in, all of which exist. What is new is a doctrine rule to call one, a
rule to answer one, and what makes it good: the opening lasts only as long as the
stagger, so a pair that has **fought together before** times it and a pair that has
not arrives late. Familiarity is a count on the tie between two people of fights
fought on the same side, passed in by the bridge.

A switch is a deed (§4.1) when it lands, and the fresh fighter's first blow is told
with it.

### 5.2 Standing over the fallen

A downed companion has a rescue window. A fighter who holds the ground beside them
(a `cover` action, an interception that lasts) keeps blows off them, is `cornered`
(§4.4), and is doing the most heartening or most ruinous thing in the fight depending
on how it ends. The engine already says who was rescued and who abandoned; this gives
it more to say it about.

### 5.3 Bonds

The bridge passes each fighter a short list of who on their side they are bound to
and how strongly, from the fighter's **own** ties (warmth, familiarity, later a
guild's standard). The engine reads it in three places and no others: how much a
companion's deed heartens (§4.1), how much their fall daunts and enrages, and how
well a switch is timed (§5.1). Strangers fight; friends fight for each other.

### 5.4 Voices

The shipped doctrines learn to speak. `adventurer` gains a rule to rally a shaken
companion, to call a switch, and to call out a technique it has read. A leader's
doctrine gains an order rule. Creatures get theirs: a wolf's howl daunts, a sentinel's
bark steadies kobolds. STATUS records why call-outs were left out (they spread
`monster-technique` too fast); the cap is that a call-out teaches at the confidence
of a rumour, not of a sighting.

## 6. Telling it at the pace it was fought

### 6.1 A register for tempo

The phrasebook matches the most specific template for an event. Two conditions are
added to what a template may ask: the **tide band** of the acting side and whether
this event was a **turn** (the tide crossed a band on it). So the same landed cut is
one sentence for a side that is surging and another for a side clawing back:

- surging: short, plain, driving. "Again. The wolf gave ground."
- on the back foot: effort and cost. "She got the blade up somehow, and it held."
- a turn: its own sentence and its own paragraph. "And that was the fight, though
  nobody knew it yet."

### 6.2 Pace

The composer already compresses dull stretches. It now compresses by tempo:

- an **even** stretch becomes one sentence of circling and counted exchanges;
- a **surge** is told blow by blow in short sentences with nothing between;
- a **turn** gets room: the blow, then who reacted (§6.3), then a break;
- the summary tier's length follows how many turns the fight had, not how long it
  lasted.

### 6.3 Reactions

After a deed, one line may say what it did to someone watching, chosen for the
largest change among named fighters and voiced by their traits from the dossier:

- "Mei whooped. Ren, who had been edging toward the stair, stopped edging."
- "Nobody said anything. Tomo looked at the way out."

This is the swing made visible in prose: the party gaining heart is something the
reader watches happen to people.

### 6.4 The shape of a fight

From the tide's course the telling names the fight's shape for its headline, and
storylets may ask for it: `wire-to-wire`, `comeback`, `collapse`, `see-saw`, `grind`,
`rout`, `ambush`. "A comeback against three hill wolves" tells the reader what to
expect before the first blow.

## 7. Storylets

Battle observe storylets gain two anchors (`opening`, `tide-turned`) and these
shapes, each with a fixture as the others have:

| Storylet | Recognises |
|---|---|
| `caught-napping` | ambushed, never got back to even, lost |
| `turned-the-ambush` | surprised, and won |
| `saw-them-first` | had the drop and used it: the first blow fell before the other side moved |
| `the-turn` | one deed after which the tide crossed and stayed; casts the doer and who it lifted most |
| `heart-put-back` | someone shaken, heartened by a companion's deed, then landed a telling blow themselves |
| `overreached` | exultant, then struck down |
| `backs-to-the-wall` | cornered, and held until the tide came back |
| `stood-over` | covered a downed companion to the end, either end |
| `the-switch` | a switch whose second blow felled or broke something |
| `late-to-the-switch` | a switch that arrived after the opening closed, and what it cost |
| `nerve-went-first` | a side that routed with most of its strength left |
| `see-saw` | three turns or more |

In the world's story pack, patterns over the new chronicle kinds, each a content
change with its fixture:

- **the one who turns fights**: three fights turned by one person, among overlapping
  companions. An epithet's raw material.
- **never the same after the rout**: a rout, then a refusal to go back to that
  ground or that creature.
- **fights better beside her**: the same person heartened by the same companion in
  three fights.
- **the leader they stopped following**: a fight lost from ahead, then members
  leaving and citing it.

## 8. The fight's sheet

What the history page shows for a kept fight, top to bottom. New parts marked.

```
A COMEBACK · three hill wolves · the Thornwood · day 34                    [headline: shape]

HOW IT BEGAN                                                               [new panel]
The wolves had the scent first: their nose 14 against the party's watch 9, fog −2.
The party was walking with blades sheathed. Surprised.
Close quarters, on soft ground.
First to move  wolf · wolf · Ren (knife in hand) · wolf · Mei (surprised) · Tomo (surprised)

THE TIDE                                                                   [new strip]
wolves ◀ ■■■■■■■■□□□□□□□□□□□□ ▶ party     a bar per step below; turns marked ◆

THE FIGHT, AS TOLD
 12  The first wolf had Tomo behind the knee before he had turned.         Tomo: nerve −14 · stress +6
 19  Ren's knife was already out. It did not do much.
 ...
 61 ◆ Mei's Linear went in under the jaw and the wolf dropped.             party: nerve +9 · wolves −12
     Ren stopped backing away.                                             tide: on the back foot → even
     ⤷ A telling blow lifts everyone on its side who sees it, more so
       when it comes from the side that is losing.
```

- **How it began.** The `opening` event in words: who noticed whom and why, the
  approach, the distance and ground, the order of first moves with a chip for
  whatever set each one late or early. Every number opens the calculation, as a
  blow's does now.
- **The tide.** A slim diverging strip above the telling and a small one beside each
  step. Turns are marked and linked.
- **A ledger beside each step.** The gauge changes the step caused, as chips: nerve,
  stress, footing, breath, and the tide when it leaves one band for another. Vitality
  stays as it is. A chip says who, which gauge and by how much, and nothing more. Gauges that are hidden from a fighter are still
  hidden in a participant's viewpoint and shown in the chronicler's.
- **Each fighter's row** in the roster gains what they brought in (approach, in
  hand, bound to whom) and, after the fight, their nerve's course as five pips and
  the stress the fight put on them.

T0 builds this sheet for the mechanics that exist. Each later milestone adds its
panel or its chips with its rule.

## 9. Contracts this changes

| Where | Change |
|---|---|
| Battle pack | an `opening` rules block (ladder bands, delays, approaches); a `deeds` table; two morale statuses; the tide's bounds and bands; `cornered`; `switch`, `cover`; ground zone states; per-species nerve lines. `BATTLE_PACK_FORMAT` bump |
| Setup and scenarios | an approach per side, a usual distance, the arena's ground, bonds per combatant. A scenario that says nothing gets today's start. `SCENARIO_FORMAT` and `SAVE_FORMAT` bumps (a kept fight stores its setup) |
| Engine events | appended: `opening`, `deed-witnessed`, `tide-changed`, `switched`, `covered`. `morale-state-changed` gains the two rungs |
| Engine streams | one new named stream for the opening's perturbation |
| Narration pack | `tide=` and `turn` as template conditions; reaction phrases; shape names; the new storylets and anchors. `NARRATION_FORMAT` bump |
| World | the approach of an encounter kept and passed in; a place's usual distance and ground; the avoid policy beside the leave threshold; familiarity counted on a tie; chronicle kinds `slipped-past`, `turned-the-fight`, `heartened`, `lost-heart-first`, with schemas, templates and weights. `PACK_FORMAT`, `SAVE_FORMAT` bumps; a size note for the tie's counter |
| Protocol | the avoid policy on `SelfStatus` and as an act; a fight request's view gains the tide band and the opening. `PROTOCOL_VERSION` bump |
| Docs | BATTLE §4.1, §4.8, §4.9, §5, §9, Appendix C and E; STATUS's gaps closed (one band, only warnings shouted, raids issue no orders is G3's); AUTHORING; worldlab.md's fight sheet |

Invariants that do not move: the engine never sees the world or names a controller;
the fast run and the full run end in the same state; phrase choice never draws from
the engine's streams; nothing a storylet recognises is written back.

## 10. Plan

Gates are those of [CAMPAIGNS.md](CAMPAIGNS.md) §3, with `make battle-check` green at
every step. Most of the loop is `battlelab` on a scenario, which takes seconds.

| | Milestone | Builds | Exercised when |
|---|---|---|---|
| **T0 built** | **Show what is there** | the sheet of §8 for today's mechanics: the ledger of chips, nerve pips, a strip drawn from cohesion and morale as they are; plain words for `morale-state-changed`. No rule changes | every kept fight in seed 1 shows a ledger; the battle suites are untouched |
| **T1 built** | **The opening** | approaches from the world; notice; surprise; distance; first moves; ground; the avoid policy; the opening panel; three scenarios (`ambush-wolves`, `drop-on-kobolds`, `corridor-two-abreast`) | ambushes, drops, meetings and a declined fight each occur in the exercise run; no existing scenario's sweep moves |
| **T2 built** | **The swing** | deeds and witnesses; first blood, with the duel tables run again; the two rungs; the tide; the counterweights; species nerve; the tide strip; the rule facts and their chronicle kinds | fights with a turn occur; someone is heartened by a companion's blow; a comeback and a collapse each occur |
| **T3 built** | **Acting together** | bonds; familiarity; the switch; cover; voices in the shipped doctrines | a switch lands in a world fight; a pair with history times one better than strangers in a `battlelab` matrix |
| **T4 built** | **The telling** | the tempo register; pace; reactions; shapes; the storylets of §7 with fixtures; the story patterns; biography lines | each shape names at least one kept fight; `the-turn` fires; a reaction line appears in a telling |

**Seen, not gated** (printed by `make exercise` and by `battlelab sweep`):

- the share of party fights won by the side that was first heartened. If it is near
  all of them, the counterweights are too weak;
- how many fights have no turn, one, several;
- ambushes per hundred fights and deaths in them against deaths in meetings;
- how often a fight is declined, and by whom; deaths a hundred player-days before
  and after the avoid policy, by level band;
- the share of fights won by whoever drew first blood;
- switches called against switches that landed.

## 11. What can go wrong

- **The snowball.** The reason for rule 2 and §4.4, and the first number in the list
  above. If it shows, the first lever is the run-of-play scaling, the second is the
  tide's pull back to the middle.
- **Ambush as the leading cause of death.** Surprise is strong on purpose. Wolves
  already cause half of all deaths. The opening is introduced with notice margins
  that make an outright ambush of an alert party uncommon, and the exercise run
  reports it. The avoid policy and the watch of a careful party are the counter the
  simulation is supposed to reward.
- **Calibration debt.** Floor 1's creatures were tuned against fights that start
  ready and close. Distance and the opening will move the death rates. Under these
  campaigns' rules that is observed and recorded, not gated; the debt is paid when
  floors are calibrated for the next stage.
- **Chips as clutter.** A step with nine chips is worse than a step with none. A
  step shows at most the three largest changes and a count of the rest.
- **A tide nobody can read in a three-sided fight.** The tide is between the two
  principal sides. A third side has morale and no tide, and the strip says so.

## 12. Decisions

1. **Does the tide touch the dice?** **Taken: no.** It moves morale's drift, scales
   deeds and changes what fighters dare (§4.3). A hidden bonus for the side ahead
   would be felt by nobody reading the fight and would decide it by its first good
   blow; people visibly taking heart and pressing is the same momentum, shown.
2. **Declining a fight.** **Taken: a standing policy**, defaulting to avoiding what
   looks stronger. The weak are given their chance to dip out when they have the
   advantage of seeing first.
3. **How strong is surprise.** **Taken: strong**: no guard, no reactions and a late
   first move. Seeing first and slipping away is the counter.
4. **Exultant.** Recommended: keep it. It is the only counterweight that is also a
   story (the one who got careless when it was nearly won). If it reads as a
   punishment for winning, it goes and heartened stays.
5. **Call-outs.** Recommended: ship them, teaching at a rumour's confidence. The
   alternative leaves the shipped doctrines mute but for warnings.
