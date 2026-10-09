# Tempo: how a fight opens, swings and is told

A fight begins somehow (who saw whom first, at what distance, on what ground), swings
for everyone watching it, rewards people for acting together, and is told at the pace
it was fought. The battle engine is described in [BATTLE.md](BATTLE.md); this is the
part of it that concerns tempo, and the world, narration and story rules built on it.

## 1. Where it lives

| Part | Where |
|---|---|
| Opening, deeds, tide, ladder, counterweights | `crates/battle/src/tempo.rs`; switch and cover in `teamwork.rs` |
| Numbers | the `tempo-*` lines of the battle pack's `rules` block (`content/rules/battle/rules.kdl`); company support is `tempo-company-deed-share` 100, `tempo-company-deed-cap` 300, `tempo-company-momentum` 3 |
| Statuses | `surprised`, `heartened`, `exultant`, `cornered` (`content/rules/battle/statuses.kdl`) |
| Per species | `watch`, `stealth`, a `nerve` profile and `commander` on `species` |
| Engine events | `opening`, `first-move`, `deed`, `tide-changed`, `second-wind`, `switched`, `covered`; `morale-state-changed` carries the two upper rungs |
| Randomness | the opening's notice perturbation is the engine stream `OpeningNotice` |
| World side | `prepare_opening` in `crates/sim/src/bridge.rs` (approach, watch, stealth, ground, distance); declining and the fight receipts in `crates/sim/src/combat.rs`; bonds in `crates/sim/src/bridge/nerve.rs` |
| Policy | `Policy.encounters` (`avoid-stronger`, `take-weaker`, `always-fight`), set with the shared `set-policy` act |
| Words | `content/rules/text/tempo.kdl` (tide and turn phrases, reactions, shape), `tempo-storylets.kdl` (battle storylets) |
| Story patterns | `content/rules/story/nerve-tempo.kdl` |
| Scenarios | `tests/battle/scenarios/tempo.kdl`: `tempo-ambush`, `tempo-prepared` (narrow ground), `tempo-blunder` and the `tempo-switch-history` matrix |

A scenario that states no `opening` starts as a fight always did: both sides ready, on
one band. A kept fight stores its opening with its setup.

## 2. Principles

1. **Natural first.** Every mechanic is something a person would say happened: they
   saw us first, he was not ready, that blow put heart into everyone, she stepped in
   as he stepped out. A mechanic that needs its name explained is cut.
2. **Swings can swing back.** Anything that helps the side ahead has a stated
   counterweight (§4.4). A fight decided by its first good blow is a worse fight.
3. **Preparation and knowledge still decide.** Tempo adds no die where there was
   none. The opening is a margin between what one side shows and the other notices,
   as a blow is a margin. A swing is caused by a deed.
4. **Duels move as little as they can.** A swing needs a witness, so a fight of one
   against one is untouched by §4 except for first blood, which lifts whoever drew it.
5. **Shown or it did not happen.** Each mechanic has its event, its chip on the sheet
   and at least one phrase.

Invariants: the engine never sees the world or names a controller; the fast run and
the full run end in the same state; phrase choice never draws from the engine's
streams; nothing a storylet recognises is written back.

## 3. The opening

A fight's first sentence is how the two sides met.

### 3.1 The approach

Each side comes to the fight with an approach from a closed list:

| Approach | Means |
|---|---|
| `hunting` | looking for exactly this; weapons out; moving quietly |
| `travelling` | on the way somewhere; weapons sheathed; watchful by habit |
| `occupied` | gathering, fishing, resting, eating, carrying: hands and eyes elsewhere |
| `lying-in-wait` | still, hidden, chosen ground |
| `arrayed` | formed up and expecting it |
| `roused` | woken or disturbed in its own place |

In the world the bridge reads the party leader's current action: a hunt is `hunting`,
travel is `travelling`, anything else `occupied`. Creatures are `lying-in-wait`. At a
boss both sides are `arrayed`. A person who attacks another is `hunting` against an
`occupied` victim. `roused` appears only in scenarios.

### 3.2 Noticing

Each side shows something and notices something. For each side:

```
notice = watch + approach − the other side's stealth − lying in wait − obscurity + perturbation
```

- **Watch** is the best perception on the side plus the species' `watch` (a slotted
  Searching skill adds to a person's perception), less fatigue and carried stress: a
  worn-down party is jumped more. `hunting` and `arrayed` add; `occupied` and
  `roused` take away.
- **Stealth** is the worst on the side (a party is as quiet as its loudest member),
  plus the species' `stealth` (a hill wolf stalks, a thornback wasp is heard from the
  path), less a little for each member beyond the first. A side `lying-in-wait` is
  harder to notice.
- **Obscurity** is dim ground and fog (§3.6).
- The **perturbation** is a small bounded draw from the `OpeningNotice` stream.

The two margins are read on a ladder, as a blow's is:

| The notices | The fight opens |
|---|---|
| one far ahead of the other | **ambush**: the other side is `surprised` |
| one ahead | **the drop**: that side saw first. It moves the distance and starts its techniques already begun, and may decline (§3.5) |
| near even | **a meeting**: both ready, at the place's usual distance |
| both far behind | **a blunder**: both surprised, at arm's length |

### 3.3 Surprise

`surprised` is a status, told and explained like any other:

- no action and no reactions while it lasts;
- the first decision comes late, by a delay that perception and experience shorten,
  so veterans gather themselves first and a surprised party comes to in a ragged
  order;
- being surprised costs morale at once and puts stress on the nerves
  ([STRESS.md](STRESS.md)).

Someone who holds a confident belief about the creature's techniques is surprised
for half as long: the knowledge the system already rewards. Surprise is strong on
purpose; seeing first and slipping away is the counter.

### 3.4 Distance and first moves

- **Distance.** The place gives a usual distance: close in a narrow place or at a
  boss, one band in woods, two in the open. The side with the drop moves it one band,
  to suit the longest reach it carries. A blunder starts at arm's length. This is what
  gives a charge, a thrown thing and a spear's reach a fight to matter in.
- **First moves.** Each fighter's first moment is set from what would set it:

  ```
  first moment = base − quickness (rate, perception) + what is in hand + unready approach
  ```

  A knife is out before a greatsword; hands that were full come last. `arrayed` and
  `lying-in-wait` sides, and a side with the drop, start a technique's startup before
  the first tick. After the first moment the clocks run as always; this is not a turn
  order.
- The engine emits one `opening` event (approaches, each side's notice with its
  parts, the reading, the distance) and a `first-move` for every fighter with the
  parts that set it.

### 3.5 Seeing them first and not fighting

A side with the drop need not fight. Each person's `Policy.encounters` is a standing
reflex beside the threshold they leave a fight at: `avoid-stronger` declines a
creature whose authored level is above the leader's, `take-weaker` declines one at or
above it, `always-fight` enters. The default is `avoid-stronger`. The bridge reads it
before the fight is built, so it adds no pause for a human and no path only one
controller has. A party does what its leader's policy says; a member whose own policy
disagrees records `encounter-disagreed` and remembers it of the leader.

Declining is recorded as `slipped-past`. It is meant for the weak above all: someone
out of their depth who is watchful enough to see the thing first gets to walk away.
Bosses are never declined.

### 3.6 Ground

The place gives the fight ground from its tags and the day's weather, as zone states
the reaction table reads:

- `narrow` (a corridor, a stair, a den mouth): at most two abreast.
- `soft` (rain): a heavy technique costs stamina, and a heavy technique that misses
  staggers its user.
- `broken` (loose footing): flight starts with a worse margin.
- `dim` (dark ground, fog): notice suffers both ways, and telegraphs are read a degree
  worse.
- `high ground` (heights, an overlook): the side holding it guards better. In the
  world it is the creatures'.

Five states, each read by one existing stage of the pipeline. No sixth without a
reader.

## 4. The swing

### 4.1 Deeds are seen

When something weighty happens in a fight, everyone who can see it feels it:

| Deed | To the doer's side | To the other side |
|---|---|---|
| **first blood**: the first blow of the fight to draw vitality | heartened, the one who drew it most of all | daunted; the one bled most of all |
| a telling blow (a precise hit, or a fifth of the target's vitality) | heartened | daunted |
| a foe felled (downed or killed; a kill after a downing is one fall) | heartened, more | daunted, more; twice over when it was their leader or a commander |
| a part broken | heartened | daunted, or enraged per creature (§4.4) |
| a blow turned aside, a wind-up interrupted | heartened | daunted, a little |
| a companion pulled out of danger (an interception, a stabilizing) | heartened | daunted |
| a companion left to it (fled while one lay downed) | daunted | |
| a boss phase the witness **was told of** | steadied: "as she said it would" | |
| a boss phase nobody told them of | daunted | |
| a rally or a taunt that lands | by the ability | by the ability |
| a switch that lands | heartened | daunted |
| a nerve test held | heartened, the one who held too | |

What a witness feels is the deed's weight scaled by:

- **The run of play.** A deed from the side that is behind is worth half again; from
  the side ahead, three quarters. This is the first counterweight.
- **Who did it.** The leader's deed counts a quarter more, and a deed by someone the
  witness is bound to counts more (§5.3).
- **Whether they saw it.** An active, unsurprised witness with enough perception who
  is facing that way; someone facing the other way, or downed, feels nothing.
- **Who shares the success.** A combat deed (first blood, a telling blow, a fall, a
  part broken, a blow turned aside, an interruption) by an active, unsurprised doer
  lifts its side by 100 permille more for each other friendly witness, up to 300
  more. Each friendly witness also gains three momentum; the doer's own momentum
  keeps its ordinary cause.

Friendly witnesses of a combat deed, a switch or a held test also shed a little
stress. A terrible sight (a part severed, a severe wound) strains the victim's side.

First blood is the one deed that needs no witness: whoever draws it is lifted
themselves, in a duel as in a raid. It is small, it happens once a fight, and it is
why the first exchange is worth reading. In a duel to first blood it is the whole
fight ([RENOWN.md](RENOWN.md)).

### 4.2 The ladder, both ways

Morale has two rungs below steady and two above:

`broken · shaken · steady · heartened · exultant`

Each rung changes a decision:

- **heartened** (from three quarters of full morale): leaves later than their own
  retreat threshold, leans toward heavier techniques, and takes less stress.
- **exultant** (near full): all of that, and overreaches: guard a stage worse. It is
  how a side that is winning gets someone hurt, and the one counterweight that is
  also a story.

### 4.3 The tide

The tide is one signed value between the two principal sides, moved by every
witnessed deed, rally and taunt of §4.1 and settling back toward the middle when
nothing happens. Five bands:

`routed · on the back foot · even · pressing · surging`

It is weak as a rule and strong as a reading:

- **As a rule** it acts only through people. A side ahead regains a little nerve as
  the fight goes on; a side behind does not. It is the run of play deeds are scaled
  by. Doctrines read it, so it changes what fighters dare: a side ahead favours its
  heavier techniques, a side behind guards. A routed side's people take strain. It
  never touches accuracy, damage or speed: a surge is felt because everyone in it
  starts fighting like people who are winning.
- **As a reading** it is what the telling keeps pace with (§6), what storylets
  recognise (§7), what doctrines may ask about (`tide`), and what the sheet marks.

A third side has morale and no tide.

### 4.4 Counterweights

| Counterweight | What it is |
|---|---|
| **Against the run of play** | the underdog's deed is worth more, the favourite's less (§4.1) |
| **Overreach** | `exultant` fighters guard worse (§4.2) |
| **Backs to the wall** | a fighter on the side behind who cannot leave (no way out, or standing over a downed companion) is `cornered`: morale cannot fall to broken while it holds, and rage builds. A trapped party fights; it is the ones with a door who run. World encounters always have a way out, so there it is standing over the fallen that corners |
| **Second wind** | once a fight, a winded fighter who becomes heartened gets back a fifth of their stamina |
| **The pack's own nerve** | a species' `nerve` profile: `undaunted` creatures (thornback wasps) are not daunted by what happens to their kind; `enraged-by-parts` creatures (the bosses) are moved only by a broken part, and that as rage. The fall of a leader or a `commander` species daunts its side twice over. The ruin kobold sentinel declares a `sentinel` profile that no rule reads yet |

### 4.5 What it does afterwards

The engine reports three facts about each fight: who **turned the fight** (the deed
after which the tide crossed from behind to ahead and stayed), who **heartened** whom
(the largest lift of the fight), and who **lost heart first** (who broke with the most
vitality left). The bridge records them as `turned-fight`, `heartened` and
`lost-heart-first`, each caused by the fight, and records the fight itself as a
zero-significance `fight-fought` receipt that nerve tests and social facts share as
their cause. It also records:

- `fight-comeback` when the party won after being behind; it eases the survivors by
  eight;
- `fight-rout` when the party fled; it strains the survivors by eight
  ([STRESS.md](STRESS.md));
- `fight-collapse` when the party lost after being ahead, naming its leader and
  companions.

Consequences sit on the chronicle kinds: whoever turned a fight has a deed for
[RENOWN.md](RENOWN.md), and the one heartened warms to, trusts and respects whoever
lifted them. A person carrying the Resolve inspiration starts their next fight
heartened.

## 5. Acting together

### 5.1 The switch

One fighter staggers or opens an enemy and calls it; a companion steps into their
place with a full technique while the first steps back to breathe. The `switch`
speech act needs an open enemy engaged by the caller and a close companion who is
free to act. The two swap band and slot, and the companion's next action comes after a
delay that each fight the two have fought on the same side shortens, up to six. The
opening lasts only as long as the stagger, so a pair that has fought together times it
and a pair that has not arrives late. A timely switch begins its first full technique
already prepared, and its blow on that enemy while the opening holds is a deed (§4.1).
`tempo-switch-history` compares a pair with no fights together against one with six,
all else equal.

### 5.2 Standing over the fallen

`cover` holds the ground beside a downed companion for its authored window: the
coverer moves to them, intercepts what comes at them, and is `cornered` (§4.4) while
their side is behind. It is the most heartening or most ruinous thing in a fight,
depending on how it ends.

### 5.3 Bonds

The bridge passes each fighter their own ties to companions on the same side: a
strength from their affinity or respect and familiarity, and the count of fights the
two have fought together. The engine reads them in three places and no others: how
much a companion's deed heartens, how much a bound companion's fall daunts, and how
well a switch is timed. Strangers fight; friends fight for each other.

### 5.4 Voices

The `adventurer` doctrine covers a downed companion, rallies a shaken one, calls a
switch, steadies the most strained, calls out a technique it has read, gives an order
when it leads (go for the weakest enemy) and warns of a blow it can see coming. A
call-out teaches those nearby at a rumour's confidence, not a sighting's, so knowledge
of a technique does not spread too fast. Creatures have theirs: a hill wolf's howl
strains the party, and a ruin kobold sentinel's bark steadies and eases its side. A
rally or taunt that changes morale is a deed and moves the tide.

## 6. Telling it at the pace it was fought

### 6.1 A register for tempo

A phrase may ask for the acting side's **tide band** (`tide=surging`, `back-foot`,
`even`) and whether the event was a **turn** (`turn=true`: the tide left one band for
another on it). The same landed cut is one sentence for a side that is surging and
another for a side clawing back.

### 6.2 Pace

In an even stretch, plain exchanges between the same two fighters compress into one
sentence of counted exchanges. When one side is surging or routed, every landed blow
is told. A turn is never compressed: the blow that caused it is told with it, and a
deed is followed by its reaction (§6.3).

### 6.3 Reactions

After a deed, one line may say what it did to someone watching, chosen for the
largest change among named fighters and voiced by their temperament (bold, cautious
or quiet; lifted or not). The party gaining heart is something the reader watches
happen to people.

### 6.4 The shape of a fight

From the tide's course the telling names the fight's shape in its headline ("A
comeback: …"), oriented to the first principal side (the world party), and storylets
may ask for it. In order of precedence: `see-saw` (three reversals of the lead or
more), `comeback` (behind first, then won), `collapse` (ahead first, then lost),
`rout`, `ambush`, `wire-to-wire` (ahead from the first and never reversed, and won),
otherwise `grind`.

## 7. Storylets and story patterns

Battle observe storylets anchor on `opening`, `tide-turned` and `deed`, each with a
fixture:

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

The world's story pack recognises lives across fights, each pattern with a fixture:

- **the-one-who-turns-fights**: three fights turned by one person, each heartening the
  same companion.
- **never-the-same-after-the-rout**: a rout, then a refusal that cites it and names
  the same ground.
- **fights-better-beside-her**: the same person heartened by the same companion in
  seven fights.
- **the-leader-they-stopped-following**: a fight lost from ahead, then a member leaving
  the party and citing it.

## 8. The fight's sheet

- **The opening** is the telling's first sentence; the headline names the shape. Each
  fighter's row in the roster names their approach.
- **A ledger beside each step.** The gauge changes the step caused, as chips: each
  fighter's net change to each gauge but vitality, with fighters who moved alike
  grouped (three named, the rest counted). A chip says who, which gauge and by how much,
  and nothing more. A tide chip appears only when the tide leaves one band for another
  ("Tide turns" when it crosses even). Gauges hidden from a fighter stay hidden in a
  participant's viewpoint and are shown in the chronicler's.
- **Each fighter's tally** shows their nerve on entering and leaving.

The sheet tells no bare gauge movement as a step and carries no explanatory notes on
mechanics; both were tried and read as noise.

## 9. Watching it

`experiments/exercise-counters.kdl` reads the world's tempo counters from saved runs:
openings and heartened facts; ambushes and deaths in them against deaths in meetings;
declined fights; the share of fights won by the side that drew first blood and by the
side first heartened; fights with no turn, one and several; and fights the party never
chose (travelling, occupied or roused, counted from the approach before any outcome)
with their deaths.

- **The snowball.** If the side first heartened wins nearly every fight, the
  counterweights are too weak. The first lever is the run-of-play scaling, the second
  the tide's pull back to the middle.
- **Ambush as a leading cause of death.** Notice margins make an outright ambush of an
  alert party uncommon; the avoid policy and a careful party's watch are the counter
  the simulation rewards.
- **Calibration.** Distance and the opening move death rates; floors are calibrated
  against fights that open this way.
