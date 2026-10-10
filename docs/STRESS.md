# Nerve: stress as a first-class thing

Stress is the second health bar of a life: a number from 0 to 100, in five levels,
each crossed with a test of who the person is and a response that may outlast it;
dealt and eased in fights where the reader can see it; piled on by the dark and taken
off by a bath, a bed, a drink and a friend; and drawn everywhere as a bar that fills
with black.

Code: `crates/sim/src/life/nerve.rs` (crossings, responses, relief verbs, the dungeon),
`crates/sim/src/life/leisure.rs` (strain in, fade, moods, grief, pastimes),
`crates/sim/src/bridge/nerve.rs` (into and out of a fight), `crates/battle/src/nerve.rs`
(the test inside a fight), `a2_model::reckon::nerve_level_of`. Content:
`content/rules/world/nerve.kdl` (causes, the `nerve "rules"` block, levels and
responses), `leisure.kdl` (strain amounts, moods, grief), `content/rules/battle/rules.kdl`
(the fight's nerve numbers), `content/rules/story/nerve-tempo.kdl`.

## 1. Rules

1. **The meter never kills.** No level of stress ends a life or touches vitality. A
   broken person may walk somewhere dangerous, freeze in a fight or drink their purse,
   and the world does what it does with that.
2. **A break is caused, drawn and owned.** What tips a person over a level is a
   recorded cause. Which way they break is a keyed draw over an authored table,
   weighted by their own traits and by where they are, and it goes in their life with
   its cause.
3. **Every source and every relief is something already in the world.** A bed, a bath,
   a meal, a drink, a friend, the dark, a sickness, a trap. Stress has no item and no
   place of its own.
4. **Relief competes for the evening.** Easing stress costs time and col that could
   have gone elsewhere. Nothing eases it for free but a good home, and a good home was
   paid for.
5. **Seen in bands by others, in full by its owner.** A person knows their own stress,
   level, marks and losses (`SelfStatus.nerve`). Others see only how someone looks
   (`PerceivedPlayer.nerve_band`: steady below III, shaken at III, at the edge at IV
   or V) and whether they have asked to turn back. No decision reads another person's
   number.

## 2. Strain, fade and the ledger

Causes are content rows (`stress-cause`), each with an authored amount in `leisure.kdl`
(`strain "dark" 2`). Every source says what it puts on someone through one gateway
(`World::strain`, `strain_by`): the amount times the person's `stress-gain` rate and
their `stress-gain:<cause>` rate. The `nerve "rules"` block's `gain-share` (0..1000,
500 shipped) scales the general `stress-gain` rate, so every positive strain in the
world and in fights is halved after personal modifiers; relief, the daily fade and
thresholds are untouched. Gains round down, so a one-point event may add nothing.
Continuous dungeon strain carries its fractional remainder between visits.

Stress fades each day by the person's `stress-fade`, unless something holds it:
mourning, guilt for having harmed someone, or the withdrawal of a habit they depend
on. Every change of stress is a `nerve-strained` or `nerve-eased` event naming its
cause, and the last sixteen changes are kept on the person as a ledger for live
inspection; the chronicle keeps the whole course.

## 3. Five levels

### 3.1 The scale

The thresholds and their standing effects are content (`level` and `level-effect` in
`nerve "rules"`). An effect holds at its level and above.

| Level | From | Name | Standing effects |
|---|---|---|---|
| | 0 | calm | under 20 a person can be in good spirits |
| **I** | 20 | **uneasy** | hit points mend 8% slower; no good spirits |
| **II** | 40 | **strained** | experience, warmth and every skill's learning 10% slower; every skill's reach 30 less (the hand is less sure); seeks leisure |
| **III** | 60 | **shaken** | leaves fights sooner (`shaken-retreat`); goes into a fight with morale at `shaken-morale` (800 permille); one less perception; one less belief readily recalled |
| **IV** | 80 | **worn down** | the `worn-down` mood; persuasion 10% and what a proposal is worth 25% lower; every skill's yield 15% lower; cannot call or sign up for a raid or fight a boss |
| **V** | 100 | **broken** | the `broken-nerve` mood; keeps to town for three days, again while stress stays at the top; any duty whose window opens in that time is broken as a no-show; in a fight, the `broken` morale status |

The `steadiness` stat shifts all five thresholds together (within 1 to 100). A few
traits and marks move it.

### 3.2 Crossing and lifecycle

A rising crossing of an **armed** level is tested once: a held-or-broken draw through
the chance gateway (`nerve-hold`, odds `hold-odds` 80 permille plus `resolve-step` 12
per point of the fight attribute `will`, leaned by karma at most 15 permille), then a
weighted choice among the eligible `nerve-entry` rows of that level and outcome on the
`Break` stream. A row's weight is its `weight` plus its trait `leans`. Eligibility is
the row's `needs`: anyone, someone else present, a warm tie present, a purse, a tavern,
a way out to the wild, a pending duty, a party, band or home, more than one skill, a
target the attack resolver would accept, or being out in the wild. Having marks does
not change the odds, and the world's choice has no novelty bonus.

The test disarms the level. It re-arms only when stress falls below the threshold
beneath it, so hovering at a threshold tests nothing. Holds and breaks are counted per
level. Every crossing, tested or not, is a `level-reached` event citing the strain that
caused it; a test is a `held` or `broke` event citing that strain, and also the leader's
`pushed-on` event when the person had asked to turn back and was refused (§5). Each test
grants `reprieve-minutes` (60) in which no further strain lands, so one break cannot
tip the next.

A response is its entry's `mark`, a lifestyle trait graded I to III. A repeat deepens
the grade; each grade keeps its provenance (entry, day, cause and the test event).
Entries declare `persistent`: the shipped levels I to III are acute and IV and V
persist. An acute response expires at the experienced day plus `max(days, 1) + 1`, and
a recurrence refreshes it. Daily review removes expired grades and their modifiers and
records one `nerve-recovered` event per response, citing its onset; the chronicle keeps
the history. A persistent response keeps its modifiers. Holding has its own entries,
whose marks are small gifts (clear-headed, unbowed, iron, came through it), so a long
life is not only loss. Holding is also a deed others witness.

### 3.3 Responses and what they change

| Level | Breaks (fight effect) | Hold |
|---|---|---|
| I | bad night (freeze: no rest until the next morning); irritable; off food (run: off their food for a day); shaking hand (drop: the next making loses a grade) | steady hands |
| II | resentful; night of it (berserk: a share of the purse on drink, the habit and the drunk mood, and a strain that returns next morning); doubtful of keeping up; bad dreams (freeze: poor sleep for a week) | clear headed |
| III | an acquired fear (one of five); gambled (run: a share of the purse); overwhelming dreams (freeze) | unbowed |
| IV | urge to leave (run); suspicious of a friend; discouraged in craft (drop); clinging; solitary (run); urge to strike | iron |
| V | collapse (freeze: bedridden for a week); done with the dungeon (run: no travel into a labyrinth while the mark is held); distracted (wanders for three days); went cold (berserk: deaths no longer strain, warmth comes slowly) | came through it |

Defined capacity effects are enforced by the resolver: a collapsed person may only
rest or wait; a wandering one may only leave a safe place for the wild and may not
come back in; a person broken at V may not leave town for the wild unless wandering.
Learned proficiency and skill slots survive every response. A lower readiness to
recall lowers projected confidence without trimming beliefs below the ordinary
retention limit.

Irritability, resentment, suspicion, discouragement, attachment and urges to leave or
strike are tendencies expressed through their marks' modifiers. A crossing does not
pick a bystander, accuse anyone, break a duty or end a membership; any act still goes
through the shared `Turn` and its resolver.

A fear needs a cue the person perceives: the place or ground it names, a seriously
hurt person present (for a fear of blood), or a sufficiently confident belief in a
technique linked to that fear. An encounter table they cannot see does not qualify;
a wrong rumour can.

Drinking from a break uses the same single habit exposure as ordinary drinking. These
are avatar rules, not a clinical model.

### 3.4 Loss and care

Grief begins when a death becomes known to the person, not when the world records it.
A tie at or above `grief from` is mourned: a `grief` event strains them from the
`friend-died` amount up to `warmest` for the warmest tie, and stress does not fade for
`grief days`. Up to eight losses keep their identity, learning time, bond, grief event,
horizon and whether a wake supported them; an older loss is folded into an anonymous
background horizon without being relabelled. Ordinary work stays possible. The `grief`
event cites the death it mourns, however long after the death the person learned of it.

`confide` (an hour, the shared verb) needs mutual trust at `trust-from` (350), both in a
safe place, the listener available (`set-support-availability`) and not busy, and
neither having confided in the last `confide-days` (3). It eases the one who confides
by `confide-eases` (24), costs the listener `support-fatigue` (12) of fatigue, and
warms both directed ties. Refusing to listen is not a betrayal.

`keep-wake` for a dead friend costs `wake-cost` (25 col) and needs at least two guests
warm to the dead. Each guest is eased by `confide-eases` (plus a guild memorial's
ease) and their loss is marked supported. It does not end anyone's mourning. The
`wake-kept` event cites the death. A host can keep the same wake again, and each
time pays and eases the guests; but the chronicle tells it once for each host, dead
friend and night (a night runs from one waking hour to the next), and the loss is
marked supported by that record. A busy wake was told over a thousand times for one
death, in the same words.

Treatment, gifts, shelter, escort, teaching and ritual keep their own resource,
consent and competence rules; no verb moves another person's mood directly.

## 4. Stress in a fight

Morale is the weather of one fight. Stress is the climate a person brings to it and
carries away. The bridge passes each fighter their stress, strain rate, armed levels
and, for each level, its threshold, re-arm point, hold odds and weighted entries, as
opaque ids. The engine changes the stress gauge, tests and reports back; the bridge
records each change and each test without drawing again (`battle_nerve_outcome`).

### 4.1 What strains

Wounds taken and companions falling, as the stress gauge always had; and:

- **being surprised** at the opening (`tempo-surprise-stress`, [TEMPO.md](TEMPO.md) §3.3);
- **a terrible sight**: a companion's part severed or a grave wound, seen (`nerve-terrible-strain`);
- **being hard pressed**: each span under a share of vitality, or cornered (`nerve-pressed-strain`);
- **the tide**: each span on a routed side (`nerve-routed-strain`);
- **techniques that strain** (effect `strain`), such as the wolf's howl;
- **a dreadful creature**, by being looked at (`nerve-dreadful-strain`), twice as much
  for whoever was not told of it. The `dreadful` tag is bound in the rules; no shipped
  species carries it yet.

A routed company's members are strained afterwards in the world by the `fight-rout`
event (`rout`).

### 4.2 What eases

- **Rallying Cry.** `rally` restores morale and eases stress for those who hear it,
  scaled by each hearer's bond to the caller, on a long cooldown.
- **A steady word.** `steady`, for one companion carrying some stress.
- **A jest.** `jest` eases a little on everyone near and costs the jester a long recovery.
- **A deed.** A successful deed eases friendly witnesses (`nerve-deed-ease`); holding
  one's nerve eases them more (`nerve-held-ease`) ([TEMPO.md](TEMPO.md) §4.1).
- **The nerve draught.**
- **Winning.** A won fight eases `nerve-win-ease-share` of the strain it put on each
  winner, and as much again when won from behind; the `fight-comeback` event eases more
  in the world. A fight fled eases nothing.

### 4.3 The test, mid-fight

An armed level crossed during a fight is tested there, on the engine's own stream,
with the odds the world supplied. Breaks offered in a fight are the entries with a
fight effect; within one fight the engine prefers a mark not yet drawn. The effects:
**freezes** (`nerve-freeze-ticks`, clocks reset), **runs** (the ordinary flight),
**goes berserk** (the berserk status for `nerve-berserk-ticks`), **drops** held weapons.
Holding is a deed that heartens the side. A test grants the same reprieve, converted at
`nerve-ticks-per-minute` (60); the reprieve suppresses later strain, but every armed
crossing of one accepted change is still tested. A level crossed while disarmed is only
its standing effect; level V in a fight is `broken` until relief lowers stress. One
definition of the test, two places it can fall.

## 5. The dungeon

A labyrinth weighs on people, and that weight is a reason to go home that has nothing
to do with blood.

- **Time below.** Each hour in a labyrinth strains everyone in it by `dungeon` (1) lit
  or `dark` (2) unlit, times the depth. An expedition therefore has a clock made of
  nerve.
- **Light.** `light` burns a carried field tool (a torch, a lantern and oil,
  [WHIMSY.md](WHIMSY.md)'s Lantern Berries), and its time is shared by the group. A lit
  group is strained half as much and notices traps better. Native people buy light
  before a planned trip below and light it there.
- **Camp.** Resting below stops the clock and eases `camp-eases` (6) an hour if there is
  something to make it a rest: a fire, a hot meal from the pack, a song from someone who
  played today. A known **quiet room** (a hidden room marked `quiet`) eases
  `quiet-eases` (20) an hour instead, and where it is is a fact worth selling.
- **Traps.** Every trap sprung strains the one it takes by `trap` and everyone else
  there by `witness-strain`. Three kinds exist mainly to strain: the **charnel pit**,
  the **whispering idol** (strains everyone in the place each hour until someone
  disarms it) and the **snuffer** (puts out the group's light and fire).
- **Turning back.** A party member below at level III or more asks once to turn back
  (`ask-turn-back`, a `turn-back-asked` event). The leader decides from their own view:
  heading shallower or to a safe place is `turned-back`; hunting, exploring or a boss
  fight is `pushed-on`, which the member remembers, and if they break below it is on
  the cause of the test. A member pushed on at level IV leaves the party. Native
  leaders head for a safe town when a member has asked or looks at the edge.

Each expedition keeps every member's stress on entering and after, the total strain and
the total easing; a told expedition also keeps the stages, so its page shows a party
darken as it goes down.

## 6. Life above ground

### 6.1 Sources

Besides deaths seen and learned of, near death, betrayal, debt, sleeping rough, going
unfed, a craving, homesickness, fear and being alone:

- **Sickness and hurt.** Each day infected or carrying a serious wound strains.
- **Being known.** A person whose fame is past the authored threshold is strained by
  `failure-strain` when they do something ill regarded.
- **Having done harm.** Striking a person strains (`harm-strain`), killing one far more
  (`kill-strain`), less in a duel both agreed to and less again when the cause was
  just, and the guilt holds stress from fading ([RENOWN.md](RENOWN.md) §5). A selfless
  person who walks past a stranger in grave trouble is strained too.

### 6.2 Relief

| Relief | What it does |
|---|---|
| **Home** | a night's sleep eases by the bed's comfort (`comfort-eases` a point), unless the night was bad; furnishings raise a home's comfort, so a better-furnished home is a faster recovery for everyone under its roof. Sleeping rough strains |
| **A bath** | besides the pastime, once a day washes off `bath-share` (half) of the day's strain. A guild hall's bathhouse counts as one's own |
| **Drink** | the fastest relief there is; `drink-return` (a quarter) of what it eased comes back next morning. It eases nothing for someone at level V |
| **A meal** | a good meal eaten in company eases; a comfort food from home eases its owner more; the genuine dish of their own home (an epic, found only by luck in a chest) does ten times what any meal does: its ease, its fullness and its savour; a remembered dish once cooked with someone now mourned eases as the food of home does ([WHIMSY.md](WHIMSY.md), food that remembers) |
| **A comfort meal** | the right dish at the right table: a dish cooked to be eaten at once that `soothes` a passing response's mark, eaten at a town's table (not a field fire) by someone holding that mark, ends the response at once with its standing effect (a bad night's lost rest, poor sleep, a shaking hand's lost grade), eases by the dish's own amount and is told (`soothed`, caused by the break). A lasting response (IV, V) is no meal's to end. Porridge soothes a bad night, sugar toast a short temper or a shaking hand, boiled eggs the morning after a night of it, mushroom soup bad dreams, and the floors' stews, chowders and broths others |
| **Company** | **confiding** (§3.4). A person with nobody to confide in recovers on beds and drink alone |
| **Music, a view, a walk** | pastimes; a clear day in the fields eases whoever is out in it |
| **Being inspired** | a first moment is a **large, single relief**, chronicled with the amount it eased; an echo less; Stillness and keepsakes ease a little each day ([WHIMSY.md](WHIMSY.md) §1). Easing can re-arm a level |
| **Mourning done properly** | a wake kept with others supports the named loss and eases current distress (§3.4) |
| **A guild's hall** | its mess, its dormitory, its bath and its memorial are these same reliefs, shared and paid for by the purse ([GUILDS.md](GUILDS.md) §4) |

### 6.3 What people do about it

A person plans against their own level. Native decisions, all from the person's own
view: a collapsed person rests and a wandering one walks out before anything else; someone holding a
mark a dish soothes, at a town's table, eats or cooks that dish before any other when they eat; from
level II they seek leisure, and while shaken a day's leisure has no cap and they take
bed rest; a mourner keeps a wake when they can pay for one; a stressed person confides
in the most reliable trusted person present; below ground at level III a follower asks
to turn back, at IV leaves the party, and anyone at III heads for a safe town.

## 7. On the page

Stress is drawn as a **bar that fills with black** wherever a person's state is shown:
an outlined rail in five segments, each a denser grey ink toward full black at V, so
level reads by how dark the bar has become as well as how far along. No hue: on a page
where health is green and red, the black bar is the one that looks like dread. The rail
is drawn in the page's line colour so it reads on light and dark pages.

- **A person's sheet**: stress on the bar, said in words; the lifeline draws the course
  of stress over the run with the largest changes marked, and the spells of a broken
  nerve. Marks show among the person's traits.
- **A fight's sheet**: each fighter's stress entering and after, and stress chips on the
  steps that changed it; exact figures for the owner and the chronicler.
- **An expedition's page**: each member's bar entering and after.
- **The board**: who carries the most stress, who held most tests, and who reached all
  five levels.
- **The codex** explains the levels, their standing effects, crossings, each mark and
  each relief from the pack.

## 8. The telling

Each biography has a nerve chapter drawn from the person's tests and their confiding,
turning back and pushing on. Six observer patterns, each with a fixture, speak in the
history's Nerve chapter: *broke at the door*, *held where the others ran*, *drank to
sleep*, *never went down again*, *the leader who pushed on* and *the one they confide
in*.

## 9. Design notes

- **Every crossing is tested**, with arming as the guard against breaks as weather: a
  level must be properly left before it is tested again, and the lever is how far
  below a threshold re-arms it.
- **Reprieve is the guard against a spiral**: nothing strains for an hour after a test,
  in the world or in a fight.
- **Responses recover.** Ordinary responses end at their authored horizon; only levels
  IV and V leave lasting marks, grades stop at III, and holding gives gifts. Long-lived
  people do not become steadily unfit.
- **The scale is 0 to 100** with the older rungs (60, 80, 100) as levels III to V, so
  every authored strain and threshold kept its meaning.
- **Light is one field tool** a party must remember to bring; forgetting it is a story.
- **The idle front.** Levels IV and V keep people from raids. If the front empties, the
  first lever is relief (a hall, a bath, a good bed), not the thresholds.
