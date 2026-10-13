# Nerve: stress as a first-class thing

Stress is the second health bar of a life: 0 to 100 in five levels, each crossed with a
test of who the person is and a response that may outlast it. Covered here: sources, relief,
the tests and responses, stress in a fight, the dungeon, and how it is shown. Code: `crates/sim/src/life/nerve.rs` (crossings, responses, relief
verbs, the dungeon), `crates/sim/src/life/leisure.rs` (strain, fade, moods, grief),
`crates/sim/src/bridge/nerve.rs` (into and out of a fight), `crates/battle/src/nerve.rs`
(the test in a fight), `a2_model::reckon::nerve_level_of`. Content:
`content/rules/world/{nerve,leisure}.kdl` (causes, the `nerve "rules"` block, levels,
responses, strain amounts, moods, grief), the `nerve-*` numbers in
`content/rules/battle/rules.kdl`, and `content/rules/story/nerve-tempo.kdl`.

## 1. Rules

1. **The meter never kills.** No level ends a life or touches vitality.
2. **A break is caused, drawn and owned.** A recorded cause tips a person over a level; how
   they break is a keyed draw over an authored table, weighted by traits and place.
3. **Every source and relief is already in the world** (a bed, a meal, a friend, the dark, a
   trap); stress has no item or place of its own.
4. **Relief competes for the evening.** It costs time and col; only a good home eases it
   free, and that was paid for.
5. **Seen in bands by others, in full by its owner.** A person knows their own stress,
   level, marks and losses (`SelfStatus.nerve`); others see only
   `PerceivedPlayer.nerve_band` (0 below level III, 1 at III, 2 at IV or V) and whether
   they asked to turn back.

## 2. Strain, fade and the ledger

Causes are content rows (`stress-cause`) with an amount in `leisure.kdl`. Every source goes
through one gateway (`World::strain`, `strain_by`): the amount times the person's
`stress-gain` and `stress-gain:<cause>` rates. `gain-share` in the `nerve "rules"` block
scales the general rate in the world and in fights alike; relief, fade and thresholds are
untouched. Gains round down; dungeon strain carries its fractional remainder between visits.
Stress fades daily by `stress-fade` (`World::mend`) unless held by mourning, guilt, or habit
withdrawal (`stress_held`). Every change is a `nerve-strained` or
`nerve-eased` event naming its cause; the last sixteen are kept on the person as a ledger.

## 3. Five levels

### 3.1 The scale

Thresholds and effects are content (`level`, `level-effect` in `nerve "rules"`); an effect
holds at its level and above. The `steadiness` stat shifts all thresholds (clamped 1 to 100).

| Level | From | Name | Standing effects |
|---|---|---|---|
| | 0 | calm | under 20, good spirits are possible |
| I | 20 | uneasy | slower hit-point recovery; no good spirits |
| II | 40 | strained | slower experience, warmth and skill learning; lower skill reach; seeks leisure |
| III | 60 | shaken | leaves fights sooner, enters them with reduced morale (`shaken-morale`); one less perception and recalled belief |
| IV | 80 | worn down | `worn-down` mood; weaker persuasion and proposal value; lower skill yield; cannot call or join a raid or fight a boss |
| V | 100 | broken | `broken-nerve` mood; keeps to town for the mood's days, again while stress stays at the top; duties opening then break as no-shows; `broken` morale status in a fight |

### 3.2 Crossing and lifecycle

A rising crossing of an **armed** level is tested once: a hold-or-break draw (`nerve-hold`:
`hold-odds` plus `resolve-step` per point of the fight attribute `will`, karma leaning it by
the draw's `lean` in `chance.kdl`), then a weighted choice among the eligible `nerve-entry`
rows of that level and outcome on the `Break` stream. A row's weight is its `weight` plus
its trait `leans`; eligibility is its authored `needs` (a warm tie present, a tavern, a way
out to the wild, a target the attack resolver would accept, and so on). Marks do not change
the odds.

The test disarms the level; it re-arms only when stress falls below the threshold beneath
it, so hovering tests nothing. Every crossing is a `level-reached` event citing its strain;
a test is a `held` or `broke` event citing it too, and the leader's `pushed-on` event if the
person had asked to turn back (§5). Each test grants `reprieve-minutes` in which no further
strain lands, so one break cannot tip the next.

A response is its entry's `mark`, a lifestyle trait graded I to III; a repeat deepens it. Levels I to III are acute and IV and V persist
(`persistent` on the entry). An acute mark expires at day + `max(days, 1)` + 1 (a recurrence
refreshes it); the daily review removes expired grades and records one `nerve-recovered`
event. A hold has its own entries (small gifts as marks) and is a deed others witness.

### 3.3 Responses

Entries in `nerve.kdl`; the fight effect applies when the crossing falls in a fight (§4.3).

| Level | Breaks (fight effect) | Hold |
|---|---|---|
| I | bad night (freeze; no rest until morning); irritable; off food (run); shaking hand (drop; next making loses a grade) | steady hands |
| II | resentful; night of it (berserk; purse share on drink); doubtful of keeping up; bad dreams (freeze; poor sleep a week) | clear headed |
| III | an acquired fear (one of five); gambled (run; purse share); overwhelming dreams (freeze) | unbowed |
| IV | urge to leave (run); suspicious of a friend; discouraged in craft (drop); clinging; solitary (run); urge to strike | iron |
| V | collapse (freeze; bedridden a week); done with the dungeon (run; no labyrinth while held); distracted (wanders three days); went cold (berserk; deaths stop straining) | came through it |

The resolver enforces capacity: a collapsed person may only rest or wait; a wandering one
may only leave a safe place for the wild; one broken at V may not leave town for the wild
unless wandering. Proficiency and slots survive every response. The rest are tendencies
expressed through marks' modifiers: a crossing never picks a bystander, accuses anyone,
breaks a duty or ends a membership, and any act goes through the shared `Turn`. A fear
needs a cue the person perceives (its place or ground, a seriously hurt person present, or a
confident belief in a linked technique), so a wrong rumour can qualify but an unseen
encounter table cannot.

### 3.4 Loss and care

Grief begins when a death becomes known to the person. A tie at or above `grief from` is
mourned: a `grief` event strains from the `friend-died` amount up to `warmest`, and stress
does not fade for `grief days`. Up to eight losses keep identity, bond, event and whether a
wake supported them; older ones fold into an anonymous background horizon.

`confide` (an hour, a shared verb) needs mutual trust of `trust-from`, a safe place, the
listener available (`set-support-availability`) and not busy, and neither having confided
within `confide-days`. It eases the confider by `confide-eases`, costs the listener
`support-fatigue` and warms both ties. Refusing to listen is not a betrayal.

`keep-wake` for a dead friend costs `wake-cost` and needs at least two guests warm to the
dead. Each guest is eased by `confide-eases` (plus a guild memorial's ease) and their loss
is marked supported; mourning does not end. A repeat pays and eases again, but the chronicle
tells one `wake-kept` per host, dead friend and night.

No verb moves another person's mood directly.

## 4. Stress in a fight

Morale is the weather of one fight; stress is the climate a person carries into and out of
it. The bridge passes each fighter their stress, strain rate, armed levels and, per level,
threshold, re-arm point, hold odds and weighted entries as opaque ids; the engine changes
the gauge, tests and reports back, and the bridge records each change and test without
drawing again (`battle_nerve_outcome`).

### 4.1 What strains

Wounds taken and companions falling, plus: surprise at the opening (`tempo-surprise-stress`,
[TEMPO.md](TEMPO.md) §3.3); a companion's part severed or a grave wound seen
(`nerve-terrible-strain`); being hard pressed or cornered (`nerve-pressed-strain`); each span
on a routed side (`nerve-routed-strain`); techniques with a `strain` effect (the wolf's
howl); and a creature tagged `dreadful`, by being looked at (`nerve-dreadful-strain`, more
for whoever was not told of it; no shipped species carries the tag). A routed company's
survivors are strained afterwards by `fight-rout`.

### 4.2 What eases

The abilities `rally`, `steady`, `jest`; a successful deed eases friendly witnesses
(`nerve-deed-ease`), holding one's nerve more (`nerve-held-ease`, [TEMPO.md](TEMPO.md) §4.1); a won fight eases `nerve-win-ease-share` of the strain it put on
each winner, plus `nerve-comeback-ease-share` when won from behind (and `fight-comeback`
eases more in the world); a fight fled eases nothing. The nerve draught raises steadiness
and fade while it holds.

### 4.3 The test, mid-fight

An armed level crossed during a fight is tested there, on the engine's own `NerveTest`
stream, with the odds the world supplied. Breaks offered are the entries with a fight
effect, preferring a mark not yet drawn that fight. Effects: **freeze** (`nerve-freeze-ticks`,
clocks reset), **run** (ordinary flight), **berserk** (status for `nerve-berserk-ticks`),
**drop** held weapons. Holding is a deed that heartens the side. A test grants the same
reprieve (`nerve-ticks-per-minute`), but every armed crossing of one accepted change is
still tested. A level crossed while disarmed is only its standing effect.

## 5. The dungeon

- **Time below.** Each hour strains everyone by `dungeon` (lit) or `dark` (unlit), times
  depth.
- **Light.** `light` burns a carried field tool (a torch, a lantern and oil); its time is
  shared by the group (`dungeon_nerve`). A lit group is strained less and notices traps
  better. Natives buy and light it for a planned trip.
- **Camp.** Resting below stops the clock and eases `camp-eases` an hour given a fire, a hot
  meal from the pack or a song played today. A known quiet room (a hidden room marked
  `quiet`) eases `quiet-eases` instead and is a fact worth selling.
- **Traps.** A sprung trap strains its victim by `trap` and others there by `witness-strain`.
  The charnel pit, whispering idol (strains everyone in the place hourly until disarmed) and
  snuffer (puts out the group's light and fire) exist to strain.
- **Turning back.** A party member below at level III or more asks once (`ask-turn-back`).
  The leader's next step decides: heading shallower or to a safe place is `turned-back`;
  hunting, exploring or a boss fight is `pushed-on`, which a later break cites. A member
  pushed on at IV leaves the party.

## 6. Life above ground

### 6.1 Sources

The causes in `leisure.kdl` include deaths, near death, betrayal, debt, sleeping rough, hunger,
craving, homesickness, fear and solitude, and:

- **Sickness and hurt.** Each day infected or seriously wounded strains.
- **Being known.** Someone whose fame is past the authored threshold is strained by
  `failure-strain` (`renown.kdl`) for something ill regarded.
- **Having done harm.** Striking strains (`harm-strain`), killing far more (`kill-strain`),
  less in an agreed duel and less again when just; guilt holds stress from fading
  ([RENOWN.md](RENOWN.md) §5). A selfless person who walks past a stranger in grave trouble
  is strained too.

### 6.2 Relief

| Relief | What it does |
|---|---|
| **Home** | a night's sleep eases by the bed's comfort (`comfort-eases` per point) unless the night was bad; furnishings raise it. Sleeping rough strains |
| **A bath** | once a day washes off `bath-share` of the day's strain; a guild bathhouse counts |
| **Drink** | the fastest relief; `drink-return` of it comes back next morning; nothing at level V |
| **A meal** | a good meal in company eases; a comfort food from home more; the genuine dish of one's own home (an epic) ten times any meal; a remembered dish once cooked with someone now mourned as home food does ([WHIMSY.md](WHIMSY.md)) |
| **A comfort meal** | a dish cooked to be eaten at once that `soothes` a passing response's mark (`soothes "<mark>" eases=N` in the dish files), eaten at a town's table by someone holding that mark, ends the response at once (`soothe`), eases by the dish's amount and is told (`soothed`). A lasting response (IV, V) is no meal's to end |
| **Company** | confiding (§3.4) |
| **Pastimes** | music, a view, a walk; a clear day in the fields |
| **Being inspired** | a first moment is one large relief, an echo less; Stillness and keepsakes a little daily ([WHIMSY.md](WHIMSY.md)). Easing can re-arm a level |
| **A wake** | supports the named loss and eases current distress (§3.4) |
| **A guild's hall** | mess, dormitory, bath and memorial ([GUILDS.md](GUILDS.md)) |

### 6.3 What people do about it

Native choices read only the person's own view ([agents.md](agents.md)): rest or walk out
when collapsed or wandering, leisure from II, bed rest when shaken, confiding, wakes, and
turning back at III or leaving the party at IV below ground.

## 7. On the page

Stress is drawn as a bar that fills with black: five outlined segments, each a denser grey
toward black at V, with no hue. Person sheets add words and a lifeline over the run; fight
sheets show stress entering and after; the board ranks stress carried, tests held and
levels reached; the codex explains levels, marks and reliefs.

## 8. The telling

Each biography has a nerve chapter. Six story patterns, each with a fixture, open
`content/rules/story/nerve-tempo.kdl` (the file's other four are [TEMPO.md](TEMPO.md)'s):
`broke-in-the-boss-room`, `held-where-the-others-ran`, `drank-to-sleep`,
`never-went-down-again`, `pushed-past-then-broke` and `the-one-they-confide-in`.

## 9. Design notes

Levels IV and V keep people from raids; if the front empties, the first lever is relief (a
hall, a bath, a good bed), not the thresholds.
