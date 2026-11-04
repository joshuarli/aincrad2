# Tempo: how a fight opens, swings and is told

How a fight begins (who saw whom first, at what distance, on what ground), how it swings for
everyone watching, how acting together is rewarded, and how it is told. The engine is in
[BATTLE.md](BATTLE.md); this is its tempo layer and the world, narration and story rules
built on it.

## 1. Where it lives

- Engine: `crates/battle/src/tempo.rs` (opening, deeds, tide, ladder, counterweights),
  `teamwork.rs` (switch, cover), `nerve.rs` (mid-fight nerve tests). Numbers: the `tempo-*`
  lines of the `rules` block, `content/rules/battle/rules.kdl`. Statuses `surprised`,
  `heartened`, `exultant`, `cornered` are in `statuses.kdl`; species carry `watch`, `stealth`,
  `nerve` and `commander`.
- Events: `opening`, `first-move`, `deed`, `tide-changed`, `second-wind`, `switched`,
  `covered`, `morale-state-changed`. The notice draw uses the `OpeningNotice` stream.
- World: `prepare_opening` (`crates/sim/src/bridge.rs`), `prepare_bonds`
  (`bridge/nerve.rs`), declining and the fight receipts (`crates/sim/src/combat.rs`).
  `Policy.encounters` (`avoid-stronger` by default) is set by the shared `set-policy` act.
- Words: `content/rules/text/{tempo,tempo-storylets,deeds}.kdl`, with shape and tide reading
  in `crates/battle-text/src/tempo.rs`. Stories: `content/rules/story/nerve-tempo.kdl`.
  Scenarios: `tests/battle/scenarios/tempo.kdl`.

## 2. Principles

1. **Natural first.** Every mechanic is something a person would say happened: they saw us
   first, that blow put heart into everyone, she stepped in as he stepped out.
2. **Swings can swing back.** Whatever helps the side ahead has a counterweight (§4.4).
3. **Preparation and knowledge still decide.** Tempo adds no die: the opening is a margin
   between what one side shows and the other notices, and a swing is caused by a deed.
4. **Duels move little.** A swing needs a witness, so only first blood moves one.
5. **Shown or it did not happen.** Each mechanic has its event, sheet chip and phrase.

Invariants: the engine never sees the world or names a controller; fast and full runs end in
the same state; phrase choice never draws on engine streams; nothing a storylet recognises
is written back.

## 3. The opening

### 3.1 The approach

Each side brings an `Approach`: `hunting`, `travelling`, `occupied`, `lying-in-wait`,
`arrayed` or `roused`. The bridge reads the party's first member's action: a hunt is
`hunting`, travel `travelling`, anything else `occupied`; creatures are `lying-in-wait`; at a
boss both sides are `arrayed`; an attacker is `hunting` against an `occupied` victim. `roused`
appears only in scenarios.

### 3.2 Noticing

For each side:

```
notice = watch + approach − other side's stealth − lying-in-wait − obscurity + perturbation
```

Watch is the best perception on the side plus the species' `watch`, less fatigue and carried
stress (`tempo-fatigue-watch`, `tempo-stress-watch`), so a worn party is jumped more;
`approach` is a per-approach term (`tempo-hunting-watch`, ...). Stealth is the lowest score on
the side plus the species' `stealth`, less `tempo-party-noise` per extra member. Obscurity is
dim ground and fog (§3.6); the perturbation is a bounded draw (`tempo-notice-spread`).

| The notices | The fight opens |
|---|---|
| one `tempo-notice-ambush` ahead | **ambush**: the other side is `surprised` |
| one `tempo-notice-drop` ahead | **the drop**: that side saw first, moves the distance, starts techniques begun, and may decline (§3.5) |
| neither | **a meeting**: both ready, at the usual distance |
| both below `tempo-notice-blunder` | **a blunder**: both surprised, at arm's length |

### 3.3 Surprise

`surprised` is a status: no action while it lasts, and the first decision comes late, shortened
by perception and experience. It costs morale (`tempo-surprise-morale`) and
stress (`tempo-surprise-stress`, [STRESS.md](STRESS.md)); a confident belief about the
creature's techniques shortens it (`tempo-surprise-knowledge-share`).

### 3.4 Distance and first moves

- **Distance.** Close in a narrow place or at a boss, one band in woods, two in the open
  (`tempo-*-distance`); the side with the drop moves it one band toward its longest weapon's
  reach, and a blunder starts at arm's length.
- **First moves.** A fighter's first moment is `tempo-first-ticks` less quickness (rate and
  perception) plus what is in hand plus a penalty for an unready approach: a knife is out
  before a greatsword. `arrayed` and `lying-in-wait` sides, and a side with the drop, start a
  technique's startup before the first tick; after that the clocks run as always.

The engine emits one `opening` event (approaches, notices with parts, reading, distance) and a
`first-move` per fighter.

### 3.5 Seeing them first and not fighting

A side with the drop need not fight. The meeting is judged as the fight reckons it: the
creature's level, a level more for a pack beyond `encounter-group-danger-after` and a level
less for a company beyond it, each up to `encounter-group-danger-cap`. `avoid-stronger`
declines a meeting so judged above the leader's level, `take-weaker` one at or above it,
`always-fight` enters.
`combat.rs` reads the leader's policy before the fight is built; a member whose own policy
disagrees records `encounter-disagreed` and remembers it of the leader. A declined meeting is `slipped-past`. Only a party's drop or
ambush against monsters can be declined; bosses never are.

### 3.6 Ground

The place's tags and the day's weather give zone states the reaction table reads
(`prepare_opening`): `narrow` (limits melee attackers on a target), `soft` in rain (a heavy
technique costs stamina, `tempo-soft-toll`), `broken` in loose footing (flight starts with a
worse margin, `tempo-broken-flee`), `dim` in dark ground or fog (`tempo-ground-obscurity`),
and `high` on heights (the holder guards better, `tempo-high-guard`; in the world it is the
creatures'). Each has one reader; no sixth without one.

## 4. The swing

### 4.1 Deeds are seen

When something weighty happens, everyone who can see it feels it (`see_deed`). The doer's
side is heartened and the other daunted by: **first blood** (the first blow to draw vitality;
the drawer and the bled most), a telling blow (a precise hit, or `tempo-telling-share` of the
target's vitality), a foe felled (more again for a leader or `commander`; a kill after a
downing is one fall), a part broken (or enraged, per species), a blow turned aside or a
wind-up interrupted, a companion pulled out of danger, a rally or taunt that lands, a switch
that lands, and a held nerve test (heartens only, the holder too). A companion left (fled while
one lay downed) daunts its own side. A boss phase the witness was told of steadies them; one
nobody told them of daunts.

A witness feels the deed's weight (`tempo-*-deed`) scaled by:

- **The run of play.** A deed from the side behind is worth more
  (`tempo-underdog-deed-share`), from the side ahead less (`tempo-favourite-deed-share`).
- **Who did it.** The leader's deed (`tempo-leader-deed-share`) and a bound companion's
  (§5.3) count more.
- **Whether they saw it.** Active, unsurprised, facing that way, with `tempo-witness-watch`
  perception; someone facing away, or downed, feels nothing.
- **Who shares the success.** A combat deed by an active, unsurprised doer lifts its side more
  per other friendly witness (`tempo-company-deed-share`, capped by `tempo-company-deed-cap`),
  and each such witness gains `tempo-company-momentum`.

Friendly witnesses of a combat deed, switch or held test also shed a little stress
(`nerve-deed-ease`, `nerve-held-ease`); a terrible sight strains the victim's side. First
blood needs no witness: its drawer is lifted themselves, and in a duel to first blood it is
the whole fight ([RENOWN.md](RENOWN.md)).

### 4.2 The ladder, both ways

Morale runs `broken · shaken · steady · heartened · exultant`. **Heartened** (from
`tempo-heartened-share` of full morale) leaves later than its own retreat threshold and takes
less stress. **Exultant** (`tempo-exultant-share`) does that and overreaches: guard a stage
worse. That is how a winning side gets hurt.

### 4.3 The tide

One signed value between the two principal sides, moved by every witnessed deed, rally and
taunt (`tempo-tide-step`, bounded by `tempo-tide-bound`) and settling toward the middle each
upkeep (`tempo-tide-settle`), read in five bands (`TideBand`): `routed`, `on the back foot`,
`even`, `pressing`, `surging`. It acts only through people: a side ahead regains a little nerve
(`tempo-tide-drift`), a routed side's people take strain, it scales the deeds' run of play,
and doctrine scoring and expressions read it (the `tide` quantity), so a side ahead favours
heavier techniques and one behind guards. It never touches accuracy, damage or speed. The
telling (§6), storylets (§7) and sheet read it too. A third side has morale, no tide.

### 4.4 Counterweights

The run-of-play scaling (§4.1) and exultant overreach (§4.2) come first. Then:

- **Backs to the wall:** a fighter on the side behind who cannot leave (no way out, or
  covering a downed companion, §5.2) is `cornered`: morale cannot fall below
  a protected floor (`tempo-cornered-share`) and rage builds. World encounters always have a
  way out, so there only standing over the fallen corners.
- **Second wind:** once per fighter per fight, a winded fighter (under `tempo-winded-share`
  stamina) who becomes heartened regains `tempo-second-wind-share` of it.
- **The pack's own nerve:** a species' `nerve` profile. `undaunted` (thornback wasps) is not
  daunted by what happens to its kind; `enraged-by-parts` (some bosses) is moved only by a
  broken part, as rage; a fallen leader or `commander` daunts its side more. `sentinel` (ruin
  kobold sentinel) is declared but no rule reads it.

### 4.5 What it does afterwards

The engine reports who **turned the fight** (the deed after which the tide crossed from behind
to ahead and stayed), who **heartened** whom (the largest lift) and who **lost heart first**.
The bridge records `turned-fight`, `heartened`, `lost-heart-first`, a `fight-fought` receipt
that nerve tests and social facts share as cause, and
`fight-comeback` (won after being behind; eases survivors), `fight-rout` (fled; strains
survivors, [STRESS.md](STRESS.md)) and `fight-collapse` (lost after being ahead). Whoever
turned a fight has a deed ([RENOWN.md](RENOWN.md)); the one heartened warms to, trusts and
respects whoever lifted them.

## 5. Acting together

### 5.1 The switch

One fighter staggers or opens an enemy and calls `switch`; a close, free companion steps into
their place with a full technique while the first steps back. The two swap band and slot, and
the companion's next action comes after `tempo-switch-delay`, shortened by
`tempo-switch-history-ticks` per fight the two have fought on the same side, up to
`tempo-switch-history-cap`. The opening lasts only as long as the stagger, so a practised pair
times it and a new pair arrives late. A timely switch begins prepared, and its blow on that
enemy while the opening holds is a deed (`tempo-switch-history` compares pairs by history).

### 5.2 Standing over the fallen

`cover` holds the ground beside a downed companion for its authored window: the coverer moves
to them, intercepts what comes at them, and is `cornered` while their side is behind.

### 5.3 Bonds

The bridge passes each fighter their ties to same-side companions: strength is the larger of
affinity and respect times familiarity, plus fights together. The engine reads them only for
how much a companion's deed heartens, how much a bound companion's fall daunts and how well a
switch is timed (`tempo-bond-share`).

### 5.4 Voices

The `adventurer` doctrine (`content/rules/battle/people.kdl`) covers a downed companion,
rallies the shaken, calls switches, steadies the most strained, calls out techniques it has
read (teaching those nearby at a rumour's confidence), orders when it leads and warns of a
blow it can see coming. A rally or taunt that changes morale is a deed.

## 6. Telling it at the pace it was fought

A phrase may ask for the acting side's **tide band** (`tide=surging`, `back-foot`, `even`)
and whether the event was a **turn** (`turn=true`: the tide left one band for another on it).
Minor exchanges (below the line threshold, no finisher) are told one move to a line.
A deed's sentence can name the witnesses it lifted or unnerved (`heartening=`, `unnerving=` in
`deeds.kdl`). The headline names the fight's shape from the tide's course, oriented to the
first principal side (the world party): `see-saw` (three reversals), `comeback`, `collapse`,
`rout`, `ambush`, `wire-to-wire`, else `grind` (`shape`, `battle-text/src/tempo.rs`).

## 7. Storylets and story patterns

Battle observe storylets (`content/rules/text/tempo-storylets.kdl`, tested in
`crates/battlelab/src/storylet_tests.rs`): `caught-napping`, `turned-the-ambush`,
`saw-them-first`, `the-turn`, `overreached`, `backs-to-the-wall`, `stood-over`, `the-switch`,
`late-to-the-switch` and `see-saw`. The world's story pack (`nerve-tempo.kdl`) adds lives
across fights, each with a fixture: `the-one-who-turns-fights`,
`never-the-same-after-the-rout`, `fights-better-beside-her` and
`the-leader-they-stopped-following`.

## 8. The fight's sheet

Beside each step, chips show each fighter's net change to every gauge but vitality, grouping
fighters who moved alike; a tide chip appears only when the tide leaves one band for another
("Tide turns" when it crosses even). Hidden gauges stay hidden to participants.

## 9. Watching it

`experiments/exercise-counters.kdl` reads tempo counters from saved runs (openings, ambush and
meeting deaths, declined fights, how often the side that drew first blood or was first
heartened wins, fights with no turn, one or several). If the side first heartened wins
nearly every fight the counterweights are too weak: first the run-of-play scaling, then the
tide's pull to the middle. Floors are calibrated on fights that open this way, since distance
and the opening move death rates.
