# Nerve: stress as a first-class thing

Status: **N0–N4 implemented.** Campaign N of [CAMPAIGNS.md](CAMPAIGNS.md).

The world pack now owns typed stress-cause rows, five standing levels, weighted
break and hold tables, temporary and enduring graded responses, and a bounded recent ledger. Shared
verbs cover confiding, wakes, lighting and requests to turn back. Home comfort,
bathing, meals, pastimes, remedies, sickness and dungeon strain use the same ledger
and crossing gateway. Sheets, fight rosters, boards and expedition pages show
outlined greyscale bars; lives retain each test and its causal strain event.

The authored `nerve "rules"` block requires `gain-share` in 0..1000. The shipped
share is 500: positive strain gains in the world and fights are halved after
personal modifiers, and sheets expose the resulting rate. Cause modifiers still
apply; relief, daily fade, thresholds and medical pressure keep their own rules.
Discrete gains use floor rounding, so a one-point event may add zero. Continuous
dungeon strain retains its fractional felt gain between visits, including personal
and cause modifiers, so two one-point intervals at half gain still add one point.

| Delivery | State | Focused evidence |
|---|---|---|
| N0: levels and bars | Built | Every level crossing is chronicled; full-pack nerve is bounded at 100 and never changes vitality |
| N1: tests and marks | Built for world outcomes | Armed crossings, hysteresis, reprieve, grade bounds, held responses and snapshot provenance are covered by resolver tests |
| N2: relief and dungeon | Built | Shared confiding and wake hours, delayed drink return, paid burning lights, snuffers, camps, quiet rooms, requests and leader choices are covered by resolver tests; existing leisure tests retain their relief semantics |

N3 passes armed levels, personal thresholds, karma-adjusted holding odds and opaque
weighted fight entries into the engine. `strain` and `ease` effects change carried
stress; the ledger and crossing tests survive `Recorder::Off`. Freezing interrupts
clocks, running uses the ordinary flight resolver, berserk narrows admissible targets,
and dropping loses held weapons. The bridge records each accepted change and mark
without drawing another test. Reprieve suppresses later strain events while every
armed crossing of one accepted change is still tested. The authored conversion is
60 battle ticks per world minute for reprieve only; it adds no world-clock dependency.
Standing level V remains broken even when disarmed, until relief lowers stress.

Rally and steady ease nerve, bonds strengthen a respected caller, jests cost recovery,
seen deeds and held nerve hearten witnesses, and winning eases a share of fight strain.
Surprise, dreadful creatures, severe sights, pressure and routed tide strain it.
The fight sheet retains exact stress for its owner and the chronicler, with outlined
greyscale entering/after bars and causal per-step chips.

N4 gives each biography a nerve chapter drawn from chronicle tests and explicit
confiding or leader choices. Six authored observer patterns have positive and
near-miss fixtures and speak in the new Nerve history chapter. Codex explanations
read levels, marks, break effects and relief from the pack. Inspiration and karma
already share the authored relief and chance gateways; hall support uses the same
world relief providers. Resolve enters heartened for one completed fight and
remains held while a human choice is pending; previewing or declining spends none.
Guild departure and player-attack providers are integrated
with their owning campaigns. No exercise batch or outcome balance claim is made here.

## Historical Campaign N rationale

The following paragraphs describe the original Campaign N proposal. Its permanent
mark semantics are superseded by the recovery contract below.

At the campaign's outset stress was a quiet number: the fight carried it out and a
sheet gave it one word. The five levels now test who a person is and leave marks
that persist.

This plan makes it the second health bar of a life: five levels, each crossed with a
test of who the person is and a mark that stays; dealt and healed in fights where the
reader can see it; piled on by the dark and taken off by a bath, a bed, a drink and a
friend; and drawn everywhere as a bar that fills with black.

## 1. Starting point before implementation

| Exists | Missing |
|---|---|
| `stress: u16`, 0 to 100; thirteen causes with amounts; the stats `stress-gain` (and per cause), `stress-fade`, `shaken-at` that traits, conditions and remedies modify | Levels. A crossing that is an event. Anything permanent |
| Moods: `in-good-spirits` under 20, `worn-down` at 80, `broken-nerve` at 100 for three days; mourning that holds stress from fading | A break that differs from person to person. A person who holds |
| A battle `stress` gauge filled by wounds taken and companions falling, carried out, scaled by the person's stats; a nerve draught that drains 20 | Techniques that strain. Anything but a draught that eases. Any effect while the fight is on. Any sight of it on the fight's sheet |
| Pastimes whose worth grows with a place's comfort, company and freshness; a bathhouse and a tavern in a town; drink that takes off 40; a clear day in the fields | A home's comfort easing stress overnight on its own. Sickness as a strain. Drink that costs anything later beyond the habit |
| Traps (pit, dart, snare, alarm, gas), hidden rooms, expeditions as one record, a chance draw on entering a place | A dungeon that weighs on anyone. A trap that frightens. A reason to turn back that is not blood |
| Five fears as traits, each raising `stress-gain:fear` | A fear that is **acquired** |

## 2. Rules for this plan

1. **The meter never kills.** VISION's rule stands. No level of stress ends a life.
   A broken person may walk somewhere dangerous, freeze in a fight or drink their
   purse, and the world does what it does with that.
2. **A break is caused, drawn, and owned.** What tips a person over a level is a
   recorded cause. Which way they break is a keyed draw over an authored table,
   weighted by their own traits and by where they are. It is theirs: it goes in their
   life with its cause.
3. **Every source and every relief is something that was already in the world.** A
   bed, a bath, a meal, a drink, a friend, the dark, a sickness, a trap. Stress gets
   no item and no place of its own. This is enrichment's two-demands rule.
4. **Relief competes for the evening.** Stress is only interesting if easing it
   costs time and col that could have gone elsewhere. Nothing eases stress for free
   but a good home, and a good home was paid for.
5. **Seen in bands by others, in full by its owner.** A person knows their own
   stress and level. Others see only how someone looks (steady, strained, at the
   edge), as they see a level or a wound. No decision reads another person's number.

## 3. Five levels

### 3.1 The scale

The 0 to 100 scale is kept, and its existing rungs become the levels, so everything
tuned against 60, 80 and 100 stays where it is:

| Level | From | Name | Standing effects, while at this level or above |
|---|---|---|---|
| | 0 | calm | under 20, in good spirits, as now |
| **I** | 20 | **uneasy** | no good spirits; sleep mends a little less |
| **II** | 40 | **strained** | learns slower; ties warm slower; the hand is less sure (a grade's chance leans down); seeks leisure, as now |
| **III** | 60 | **shaken** | leaves fights sooner, as now; goes into a fight with less nerve to lose; notices less ([TEMPO.md](TEMPO.md) §3.2) |
| **IV** | 80 | **worn down** | the condition that exists; refuses more of what is proposed; work yields less; will not volunteer for a raid |
| **V** | 100 | **broken** | keeps to town for its days, as now; cannot muster; anything owed in that time is broken or begged off |

Thresholds are content. A person's own `shaken-at` already shifts level III; one stat,
`steadiness`, shifts all five together, and the traits that modify `shaken-at` are
re-pointed at it.

### 3.2 Crossing and lifecycle

A rising crossing draws a held/broken outcome from eligible authored rows, once while armed. Falling below the preceding threshold rearms the level; reprieve and exposure remainders retain their existing scheduling rules. Holds and breaks count separately. Mark count does not alter hold odds, and row selection has no novelty bonus.

Every `nerve-entry` declares `persistent`. Shipped levels I–III are acute and levels IV–V can persist. An acute response expires at the experienced day plus `max(days, 1) + 1`; recurring exposure refreshes that response. A persistent row keeps its authored functional modifier. Each trait is bounded at grade III, with at most three provenance grades per authored response. Actual held/broken receipt IDs identify onset. Daily review removes expired acute grades and modifiers, preserves remaining grades, and records one `nerve-recovered` receipt per response with its real onset as a cause. Recovery leaves the historical chronicle intact.

This is an engineering lifecycle, not a clinical diagnosis or a fitted human prevalence model. Severe consequences remain possible without labeling every ordinary crossing permanent damage. Persistent responses have their own modifiers; adding a beneficial hold cannot harm coping merely by growing the marks vector.

### 3.3 Capacity and chosen action

Bad sleep, off-food, shaking hands, collapse, intoxication and temporary wandering retain defined capacity/timing effects. Learned proficiency and skill slots survive every nerve response. Negative transient memory-capacity modifiers lower current projected accessibility confidence without trimming below the ordinary retention limit. Legitimate overflow and expiry of positive extra retention still compact evidence.

Irritability, resentment, suspicion, discouragement, attachment and urges to leave are response tendencies expressed through authored trait modifiers. A crossing does not select a bystander, accuse someone, break the first duty, or evict a person from every group/home. Intentional social acts still require the shared Turn/resolver route. The older entry identifiers remain pack-local names; their titles describe the response rather than claiming an unexecuted act.

A creature-specific fear requires a perceived place/ground cue, visible serious injury cue, or a sufficiently confident known technique belief linked to that fear. An unseen encounter-table edit does not qualify. An incorrect rumor can qualify. The local system danger rating is separately classified as an explicit MMO interface.

Stress-triggered drinking calls the same single `use_habit` exposure as ordinary drinking, without jumping to a tolerance/dependence threshold. It retains its expense, intoxication and delayed strain return. These are authored avatar rules, not a clinical drug model.

### 3.4 Loss and care

Bereavement starts when a relevant death becomes known, rather than when the world privately records it. Up to eight losses retain identity, learning time, bond, grief receipt, acute horizon and optional support receipt. Overflow compacts the oldest horizon into anonymous background burden, without relabeling another person as the deceased. Aggregate mourning uses the longest applicable horizon. Work and other ordinary actions remain possible; a wake supports only the named loss and eases current distress without clearing other grief.

Confiding needs mutual held trust, safe co-location, provider availability and cooldown. `SetSupportAvailability` permits an explicit refusal, without betrayal. The initiator receives relief; the helper has an authored effort cost and both can gain relationship warmth. Recipient and provider effects are separate. Treatment, gifts, shelter, escort, teaching and ritual keep their existing resource, consent and competence boundaries. No hidden mood manipulation verb bypasses them.

## 4. Stress in a fight

Morale is the weather of one fight. Stress is the climate a person brings to it and
carries away. They touch in both directions.

### 4.1 What strains, and the page says so

The gauge is shown. Every blow's ledger on the fight's sheet carries its stress
([TEMPO.md](TEMPO.md) §8), and each fighter's row ends with what the fight put on
them and from what.

Sources that exist: a share of vitality lost to one blow; a companion falling.
Added, each as an effect or a rule the battle pack already has the grammar for:

- **being surprised** (the opening);
- **seeing something terrible**: a companion maimed, a part severed, someone downed
  and not got to;
- **being hard pressed**: each span spent under a tenth of vitality, or cornered;
- **the tide**: a span on a side that is routed;
- **techniques that strain**. An effect `strain`, for creatures and bosses: a wolf's
  howl in the dark, the drone of a wasp nest (a little on everyone, every span), a
  kobold shaman's jeer at one fighter, a boss's roar at a phase change, a death
  rattle. A few player techniques too, where the source has them: a war cry strains
  the other side's people in a duel or a killing.

A creature with the tag `dreadful` strains by being looked at, more for whoever was
not told of it.

### 4.2 What eases

- **Rallying Cry.** `rally` restores morale to those who hear it. It now also takes
  stress off them, more the higher the caller's standing with each hearer, on a long
  cooldown. A leader worth following is a healer of nerve.
- **A steady word.** A second, smaller speech act for one companion at a time
  (`steady`), for the ones who are not leaders.
- **A jest.** For the witty: eases a little on everyone and costs the jester their
  next moment.
- **A deed.** A telling blow or a kill takes a little stress off everyone on the
  doer's side who saw it ([TEMPO.md](TEMPO.md) §4.1). The best cure for fear is
  watching the thing bleed.
- **The nerve draught**, as now.
- **Winning.** A fight won eases a share of what it put on, more if it was won from
  behind. A fight fled eases nothing. A rout adds.

### 4.3 The test, mid-fight

If an armed level is crossed while a fight is on, the test of §3.2 happens
there, in the engine, on the engine's own stream, and the break table's
entries marked for fights are drawn from: **freezes**, **runs**, **goes for the
nearest thing and does not stop** (berserk, as the status that exists), **drops what
they hold**. Or they **hold**, and holding in a fight heartens everyone who sees it
as a deed does.

The engine does not know the world's tables. The bridge passes each fighter the
levels armed as they go in, with the odds and the fight entries for each; the
engine tests, records and reports back; the bridge writes the mark. One definition of
the test, two places it can fall.

A level crossed while disarmed is only its standing effect: level III is
entered with less morale to lose, and level V in a fight is `broken`, as the morale
rung of that name.

## 5. The dungeon

A labyrinth should weigh on people, and that weight should be a reason to go home
that has nothing to do with blood.

- **Time below.** Each hour in a labyrinth strains everyone in it a little, more with
  depth. An expedition therefore has a clock made of nerve. A deep run is a run by
  people who started calm and brought what steadies them.
- **Light.** A lit party is strained less and notices more. Light is a field tool
  that burns down (a torch, a lantern and oil, [WHIMSY.md](WHIMSY.md)'s Lantern
  Berries), carried in the pack that exists. Running out below is the dark: the
  strain doubles and everything has the drop on you.
- **Camp.** Resting below eases a little if there is something to make it a rest: a
  fire, a hot meal from the pack, a song from someone who plays. Without, it only
  stops the clock.
- **Traps.** Every trap strains whoever it takes and, less, whoever saw. Three new
  kinds exist to strain and do little else: a **charnel pit** (what is at the
  bottom), a **whispering idol** (strains everyone in the room until someone breaks
  it or the party leaves), a **snuffer** (puts out the light). The `alarm` that
  exists strains as what it summons arrives.
- **Rooms.** A hidden room may be a **quiet place** (a spring, a shrine, a window):
  an hour there eases a good deal, and where it is is a fact worth selling. Or it may
  be the other kind.
- **Turning back.** A member at level III asks to turn back; at IV they say they are
  going. The leader decides from their own view: what they can see of each member
  (the bands of rule 5), what is left to do, what it will cost them to be the leader
  who pushed on. Pushing on past a member's asking is remembered by that member, and
  if they break below, it is the leader's name on the cause.

The expedition's record gains a line a member of what the run put on them and took
off, so the page can draw it (§7).

## 6. Life above ground

### 6.1 Sources added

- **Sickness and hurt.** Each day sick, infected, or carrying a serious wound
  strains. A long illness wears a person down as it should.
- **Being known.** The famous are asked for things and watched
  ([RENOWN.md](RENOWN.md) §2.4). A public failure strains them more than it would a
  nobody.
- **Having done harm.** For nearly everyone, striking or killing a person is the
  heaviest strain there is and does not fade as the rest does. A death in a duel
  both agreed to strains less, and less again if the cause was just, but it strains
  ([RENOWN.md](RENOWN.md) §5).
- **A guild in trouble.** Dues owed, a hall lost, a plot one is part of or has heard
  of ([GUILDS.md](GUILDS.md) §6).

### 6.2 Relief woven through what exists

| Relief | Today | Becomes |
|---|---|---|
| **Home** | comfort raises what a pastime is worth | a night's sleep in one's own dwelling eases by its comfort, on its own. Furnishings are how a home's comfort grows, so a better-furnished home is a faster recovery, every night, for everyone under its roof. Sleeping rough strains, as now; a bunk at an inn is between |
| **A bath** | the bathhouse is a pastime | a bath also washes off a share of what the day put on (the dungeon's strain most of all), once a day. A hot spring, when someone finds one, is worth a walk |
| **Drink** | takes off 40; the habit, the hangover and the craving exist | still the fastest relief there is. A share of what it took off comes back the next morning. It eases nothing for someone at level V, who has to stop first |
| **A meal** | fed or not | a good meal eaten in company eases; a comfort food from home eases its owner more; the genuine dish of their own home (an epic, found only by luck in a chest) does ten times what any meal does: its ease, its fullness and its savour |
| **Company** | someone warm at the same pastime adds a quarter | **confiding**: an hour with an available trusted person eases the initiator, requires consent/availability, costs provider effort, and can warm both directed ties. A person with nobody to confide in recovers on beds and drink alone |
| **Music, a view, a walk** | pastimes | unchanged, and joined by whimsy's moments |
| **Being inspired** | planned in [WHIMSY.md](WHIMSY.md) | a first moment is a **large, single relief**, chronicled as one, the size of a night's drinking with nothing to pay next morning |
| **Mourning done properly** | grief holds stress for its days | a wake kept with others supports the named loss and eases current distress; it does not end every guest’s mourning |
| **A guild's hall** | | its mess, its dormitory, its bath and its memorial are these same reliefs, shared and paid for by the purse ([GUILDS.md](GUILDS.md) §4) |

### 6.3 What people do about it

A person plans against their own level, as they already seek leisure from 40.
Added: a home's comfort is weighed when choosing where to live and what to buy for
it; a bath is taken after a run; someone at III puts off what is dangerous; someone
who has frozen once says so when asked to take the front. All from their own state.

## 7. On the page

Stress is drawn as a **bar that fills with black**, wherever a person's state is
shown:

```
 I    II   III   IV    V
┌────┬────┬────┬────┬────┐
│████│████│██▒▒│    │    │   shaken (III) · rising since day 31
└────┴────┴────┴────┴────┘
  ▪    ▪                     marks: light sleeper (day 12) · holds grudges (day 27)
```

- **Greyscale only.** An outlined track in five segments; the fill runs from pale
  grey at the left to full black at V, so a glance reads level by how dark the bar
  has become as well as how far along. The outline is a hairline in the page's text
  colour so the bar reads on a light and a dark page. No hue anywhere on it: on a
  page where health is green and red, the black bar is the one that looks like
  dread.
- **Marks** sit under the segment whose level left them: a filled square for a
  break, a hollow one for a level held. Hovering gives the day, the cause and the
  mark.
- Where the bar appears: a person's sheet (full, with its course over the run as a
  grey area chart, breaks notched on it, and a ledger of the ten largest strains and
  reliefs with their causes); every roster row of a fight (stress on entering, and
  after); the ledger beside each blow (a grey chip, `stress +6`); an expedition's
  page (a small bar a member at each stage of the run, so the reader sees a party
  darken as it goes down); a guild's page (its members' bars in a column: the mood
  of a hall at a glance).
- **A board**: who is most worn, who has been through all five, who held where
  others broke.
- **The codex** explains each level, each mark and each relief from the pack, as it
  does every other term.

## 8. Contracts this changes

| Where | Change |
|---|---|
| World pack | stress causes become rows (they are a Rust enum today), so other campaigns add causes in content; the five levels and their effects; `break` and `hold` tables; marks as traits referenced by typed entries, with saved grade provenance; the `steadiness` stat; `ease` and `strain` consequence lines on chronicle kinds; trap kinds; light as a field tool; quiet rooms; overnight easing by comfort; the bath's wash; drink's return; confiding as a rel-rule and an act. `PACK_FORMAT` bump |
| Battle pack | a `strain` effect and an `ease` effect; `steady`, `jest`; `rally` eases; `dreadful`; the fight entries of the break table; stress visible to its owner. `BATTLE_PACK_FORMAT` bump |
| Setup and outcome | armed levels with odds and entries in; tests taken and their results out |
| Per-person state | a 168 B course, including armed/highest levels, twenty bytes of counters, interval flags and collection handles; its 4 B exact bad-night expiry uses existing native padding. A 16-entry ring (16 × 12 B backing), plus 28 B per grade provenance record. Marks remain graded traits, bounded by the authored distinct mark count × three. Exact sizes are in a row in the memory budget of [architecture.md](architecture.md). Every test is a chronicle event, so the page reads a life's breaks from the chronicle and not from state. Snapshot format 47 saves evidence, loss identities and response expiry; older snapshots are explicitly rejected |
| RNG | `Break`, appended |
| Chronicle | kinds `level-reached`, `broke`, `held`, `confided`, `turned-back`, `pushed-on`, `wake-kept`, each with schema, template and weight. `nerve-broken` becomes the level V case of `broke` |
| Protocol | `SelfStatus` gains level and marks; what is seen of another person gains how they look. Protocol 27 gives the owner `NerveStatus.no_rest_until: Option<SimTime>`, distinct from the day-based `poor_sleep_until` |
| Docs | BATTLE §4.8 and §6 (the single threshold and "no random affliction table" are replaced); floor1.md's nerve section; agents.md; worldlab.md's sheets; tuning catalogue |

## 9. Plan

Gates are those of [CAMPAIGNS.md](CAMPAIGNS.md) §3.

| | Milestone | Builds | Exercised when |
|---|---|---|---|
| **N0** | **Levels and the bar** | causes as rows; the five levels with today's effects re-expressed on them; the ledger ring; `level-reached`; the greyscale bar on sheets, rosters and the board. No new behaviour beyond levels I and II's small effects | every person's sheet draws a bar; each of levels I to IV is reached by someone |
| **N1** | **Breaks and marks** | the test on every armed crossing; arming; the break and hold tables; marks as graded traits that deepen; the events through existing rules; `broke` and `held` in lives | a break at each of levels I to IV occurs; someone is tested twice at one level; a mark deepens; someone holds (*rare*); a mark changes a later decision that `why` can show |
| **N2** | **Woven in** | overnight easing by comfort; the bath; drink's return; sickness; confiding; the wake; the dungeon (time, light, camp, traps, quiet rooms, turning back); the expedition's bars | a party turns back for nerve and not blood; someone's bar falls overnight by their furnishings; a strain trap is sprung; someone confides |
| **N3 built** | **In the fight** | stress on the sheet; the `strain` and `ease` effects and their techniques; rally and steady; deeds easing; winning easing; the test mid-fight. Needs [TEMPO.md](TEMPO.md) T0, and T2 for deeds | a creature strains a party; a rally eases one; someone freezes or runs by a break mid-fight; a fight's sheet shows all three |
| **N4 built** | **Telling** | a nerve chapter in biographies; story patterns (*broke at the door*, *held where the others ran*, *drank to sleep*, *never went down again*, *the leader who pushed on*, *the one they confide in*), each with its fixture; the codex; couplings as they land (inspiration, karma's lean, a hall's reliefs) | each pattern recognises something in the exercise run or has its reason recorded |

**Eased in the exercise profile**, so that all five levels are seen in 180 days:
strain amounts for the dungeon and for deaths raised; thresholds for IV and V lowered
by ten. Intended numbers stay in the tree.

**Seen, not gated:** the share of the living at each level by day; how many reach V;
tests a person a month; marks a person by days lived; what share of people ever
break at III; how often a break at IV empties a party; the
split of relief by source (if drink is nine tenths of it, the others are too weak);
deaths within a day of a break.

## 10. What can go wrong

- **A spiral.** Breaks strain: a quarrel, a debt, a lost party each add stress. One
  break tipping the next within the hour is not a life, it is a cascade. A break
  grants a short reprieve in which nothing strains, and its own consequences are
  exempt from straining its owner.
- **Breaks as weather.** Testing every crossing risks a world where someone snaps
  at a friend every third day and nobody reads it. Arming is the guard: a level
  must be properly left before it can be crossed again. Tests a person a month is on
  the watch list, and the lever is how far below a threshold re-arms it.
- **The idle front.** The battle plan refused to let stress stop people fighting,
  for this reason. Levels IV and V keep people from raids. If the front empties, the
  first lever is relief (a hall, a bath, a good bed should bring a fighter back in a
  day or two), not the thresholds.
- **Everyone marked alike.** If the tables are drawn evenly, every life has the same
  five marks in a different order. The weights lean hard on traits and
  circumstances, and the board of marks by frequency is on the watch list.
- **Marks as pure loss.** Permanent penalties that deepen could make long-lived
  people steadily worse until nobody over a hundred days old is fit for anything.
  Holding gives gifts, a grade is small, grades stop at III, and the watch list
  carries marks a person by days lived.
- **A bar nobody can read.** Greyscale on a dark page is delicate. The outline rule
  of §7 is the guard; the first thing checked in N0 is the bar on both page themes.

## 11. Decisions

1. **Once a life, or each time.** **Taken: every crossing**, with a level re-arming
   once stress has fallen below the level beneath it (§3.2). Responses use the acute/persistent lifecycle in §3.2 and grades remain bounded.
2. **Can a mark be healed.** Taken: ordinary responses recover at their authored review horizon; persistent responses retain specific functional effects. This campaign supersedes the earlier permanent-only design.
3. **Holding at all.** Taken: yes, uncommon. A world where everyone breaks has
   no one to admire.
4. **Does light become a supply.** **Taken: yes,** as one field tool on the pack
   that exists. It is the one new thing here that a party must remember to bring,
   and forgetting it is a story.
5. **The scale.** Taken: keep 0 to 100 and the rungs that exist. A wider scale
   would read finer and would move every authored strain and every test that names a
   number.

Wave-one integrations use the same typed cause ledger: inspired discoveries and
echoes ease and rearm levels; Stillness and keepsakes add daily relief; a sustained
fight comeback eases and a rout strains. Holding grants a witnessed deed, and its
chance can lean by at most fifteen permille from karma. Walking out ends a band
membership with a fear reason and the break as its recorded cause.

Wandering interrupts the current plan through its lifecycle: the plan and its
decision handle are cleared together, and a cancellation receipt cites the break
and the prior plan. Daily validation and snapshot restoration cover that closure.
