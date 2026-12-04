# Battle system

How the battle engine works, what it is built from, how it is checked and how to tune it.
Every fight in the game (world encounters and the floor boss included) is resolved by a
deterministic, event-driven engine whose logs read as stories. The engine knows nothing of
the world: everything it needs arrives in a `Setup`, and everything it produces leaves in
an `Outcome` (a typed event log, per-combatant carryover and the facts the world should
keep).

Where to look:

| For | Read |
|---|---|
| The model, the invariants, the engine contracts (this file) | §1 to §12, Appendices A to C |
| How to add a weapon, creature, status, doctrine, phrase or story shape | [battle/AUTHORING.md](battle/AUTHORING.md); its examples are compiled by a test |
| The grammar: units, quantities, predicates, selectors, narration conditions, scenarios | [battle/GRAMMAR.md](battle/GRAMMAR.md) |
| What passes, what fails, what is open | [BATTLE.md#historical-battle-qualification](BATTLE.md#historical-battle-qualification) |
| Real tellings, before and after | [battle/NARRATION-EXAMPLES.md](battle/NARRATION-EXAMPLES.md) |

## 1. Goals

1. **Depth.** Anatomy and per-part armor, dismemberment, hit location, moves with
   commitment windows, thrown items, potions, statuses, critical openings, builds,
   tick-based speed, resources, morale, rage, momentum, area of effect.
2. **Legibility.** Every outcome is explainable from recorded facts: a causal event chain
   back to stats, margins and decisions.
3. **Orthogonality.** A small closed set of primitives that compose. New mechanics are
   content, not engine code.
4. **Stories.** The log is raw material for narration, biographies and story detection,
   built on the storylet machinery, so a telling reads as events happening to *these*
   people (§5).
5. **Independence.** The engine is developed, balanced and verified without the world
   simulation.
6. **Same rules for everyone.** Simulated players, the human and monsters share action,
   effect and decision types.

Non-goals: real-time input, free 2D movement, animation, tile-grid tactics.

## 2. Principles

- **Pure core.** `resolve(pack, setup, deciders, recorder) -> outcome`. The engine never
  sees `World`.
- **One engine, two execution modes.** A fast run (no trace, minimal log) and a full run
  are the same semantic engine and are tested for identical terminal state. There is never
  a cheaper second combat formula.
- **Decision and resolution are separate.** A combatant decides from a perception-limited
  `CombatView` and returns an `ActionIntent`; the engine validates against truth.
- **Events are the truth.** State is a reduction of typed events. Narration, biographies,
  tracing and replay all read the same events. The engine never emits prose.
- **Declarative content, closed vocabulary.** Authored data composes a fixed set of
  primitives, quantities and predicates. No scripting language, no string function
  registry, no arbitrary loops.
- **Outcomes come from margins, not percentiles.** Degrees of success from integer
  margins; randomness is small, bounded, named and matters only near boundaries. A death
  must be explainable.
- **Consequences are anatomical.** Injuries change capacities (grip, mobility, vision,
  balance, breath), and capacities change what is possible.
- **Knowledge is a mechanic.** Beliefs carry confidence and provenance; wrong beliefs get
  people killed; a telegraph matters only if someone can perceive and act on it.
- **Recording never changes outcomes; narration never changes rules.**
- **Integer only; keyed randomness.** No floats, one rounding rule, every draw from a
  stream keyed by what is being decided.

## 3. System map

```
content (rules/battle, arsenal, floors) --cardinal--> BattlePack (ids, fingerprint, battle.ids.lock)
content (rules/text, arsenal, floors)   --cardinal--> NarrationPack (phrasebook, storylets)

 Setup (combatants, loadouts, builds, briefings, sides + objectives, arena, seed)
   |                                        CombatView
   v                                      <-------------  deciders: doctrine AI,
 a2-battle engine (pure)  ------------->   ActionIntent    human, test
   |
   v
 Outcome { result, carryover per combatant, social events, contribution, learned facts,
           Log (typed events, causal links), Trace (optional) }
   |--> a2-battle-text (with a Dossier of names, pronouns, relations, provenance): Beats -> Prose
   |--> battlelab: scenarios, sweeps, explain
   `--> report / analysis: viewer, biographies

 world bridge (a2_sim::bridge): builds Setup + Dossier from World, applies Outcome
```

The crates are listed in `AGENTS.md`. `a2-battle` production dependencies are held to a
short list by the `dependencies` suite; `a2-battle-text` depends on `a2-battle`; the world
bridge is `a2_sim::bridge` (§9). The text crate may use strings; the engine may not (names
are IDs and keys).

## 4. Core model

### 4.1 Time: an event-driven phased timeline

Time is integer **ticks**. The scheduler is a priority queue ordered by `(tick, phase
priority, source id, event id)`, so every tie ends in ascending ID. It never steps empty
ticks.

- **ActionSource.** Anything that acts on its own clock: each actor, plus each
  independently acting part of a large body (a boss's two heads, a tail). A technique
  belongs to the clock of the part that carries its gear: a tail's sweep is chosen on the
  tail's moments and is gone when the tail is.
- **Phased actions.** startup, resolve (optionally an active interval), recovery. Startup
  is the telegraphed, interruptible window; recovery is the punish window; the actor is
  committed until it ends. Heavy weapons and sword skills differ in phase lengths, not in
  special rules.
- **One rounding rule.** `scaled(ticks, rate_permille) = ceil_div(ticks * 1000, rate)`
  (`num::scaled`). Haste, slow, encumbrance, injuries and stamina debt all adjust a rate;
  faster actors simply become ready more often. Overspending stamina lengthens recovery.
- **Speed discipline.** The action rate is clamped to `rate-band` and recovery has a floor
  (`content/rules/battle/rules.kdl`); exceptional effects may leave the band briefly.
  Speed multiplies damage, control, healing and resources at once, so it is the most
  dangerous stat.
- **Queue edits.** Delay, advance, stun and stagger move or cancel a queued occurrence.
- **Reactions** are abilities with a trigger subscription (an enemy leaves reach, an ally
  is struck): guard, parry, intercept, counter, opportunity attacks. They cost resources
  and ready time and have a bounded depth. A **readied action** subscribes an action to a
  future trigger (overwatch, brace).
- **Simultaneity.** Occurrences at one tick run in a fixed phase order. Blows due on one tick are
  all past the point of interruption, so a damaging blow cannot stop another from landing; but a
  combatant that falls (dies, is downed, flees or yields) drops every action still in startup,
  including one due that very tick, so the first lethal blow to resolve wins the trade and a
  mutual kill needs a single blow's effects to kill both. A launched projectile is already away
  and still lands.
- **Tempo credits.** Exploiting an opening can grant a nominated ally an early `Decide`
  (the `tempo` effect, behind the rules flag `tempo-credits`). It refuses its own actor as
  a target: a credit that hands the caller their own next decision is a free action.
- **Structural limits** (max events, max ticks) end a stuck fight as a recorded stalemate.
  They are never tuning knobs.

### 4.2 Combatant

A combatant is a side and objective, attributes, a body, defense layers, a loadout
(equipment by slot, ability slots, consumables, coatings), gauges, statuses, a position
(band, formation slot, engagements), knowledge and a doctrine with orders. Summons, pets
and adds are ordinary combatants; a large monster is one combatant with several
ActionSources and a part graph.

### 4.3 Stats and modifiers

Content defines a small set of **attributes** (shipping set: might, agility, endurance,
perception, will, `experience`) feeding **derived stats** (speed, accuracy, carry capacity,
stamina maximum, bleed resistance, ...) in an acyclic graph checked at compile time. Every
stat query goes through one stack, `base -> flat -> stage/percent -> clamp`, with named
stacking categories, and returns the final value and its contributing modifiers for the
trace. Combat modifiers (accuracy, evasion, damage dealt and taken) are **categorical
stages** with clamps, so the AI can reason about them and logs can explain them.

`experience` is the world level in combat terms: the bridge block gives a new player one
point and each level four more (`attribute "experience" base=1 per-level=4000` in
`content/rules/battle/bridge.kdl`), and monsters normally use the same mapping from their
world level. A creature may author its own value for a stated reason. Accuracy, evasion,
power, toughness, frame and fleetness each take a term from it. It is a sixth attribute
because five body attributes could not carry the weight levels need: at ten points apiece
a level's worth of agility would move the action rate by a tenth.

### 4.4 Anatomy

- A **body plan** is a graph of **parts**: hit weight, integrity share, tags (`vital`,
  `limb`, `head`, `weapon-hand`, `locomotion`, `sense`), attachment points for equipment,
  a severability flag and the **capacities** it contributes (grip, mobility, vision,
  balance, breath, casting). Parts plus categorical wounds, not a tissue simulation.
  Syntax: [battle/GRAMMAR.md](battle/GRAMMAR.md).
- **Part state** is integrity and a condition ladder (`sound -> wounded -> crippled ->
  severed/destroyed`) plus attached **wounds**.
- **Wounds are categorical**, generated from damage channel, penetration depth, part tags
  and margin (`bruise`, `deep-cut` which opens `bleed`, `fracture`, `tendon-damage`,
  `nerve-damage`, `crush`, `burn` and kin), each with a severity, a function penalty, a
  healing profile and a permanence flag. A named stream picks only among equally valid
  variants. The table is graded by depth so wounds exist between a scratch and a maiming:
  shallow ones clot, middling ones matter for days, and a few permanent ones at modest
  depth (`lost-finger`, `ruined-knee`, `lost-eye`) are the lasting injuries. Without that
  middle, injuries counted only when a blow took a tenth of someone's vitality, and
  injuries and deaths rose together.
- **Capacities drive everything.** A two-handed weapon needs two working hands; a lost leg
  cuts mobility and with it speed and evasion; an eye lowers accuracy; a destroyed head
  removes casting. Requirements on abilities and equipment are predicates over capacities.
- **Vitality coexists with part integrity.** Parts decide function and injury; vitality is
  systemic survivability. Death is a vital part failing (all of a survival group) or
  vitality collapse.
- **Blood and shock.** Deep wounds drain blood over time. Pain and trauma fill shock,
  whose thresholds cause stagger, collapse or unconsciousness. A downed person has a
  recorded rescue window; stabilization halts decline without restoring fighting
  condition.
- **Dismemberment is thresholded.** A part is crippled or severed when accumulated damage
  crosses authored thresholds, modified by channel (edged severs, blunt cripples) and
  margin. Aiming raises the chance of landing on a part, never its consequences. Boss
  parts break the same way and change the monster's attacks and drops.
- **Equipment is attached to anatomy.** A severed part drops what it held. A prosthetic is
  an item-backed replacement node with its own capacities and durability.

### 4.5 Defense layers and armor

Defense is a list of layers, each traced separately so a log can say why an attack failed:
**avoidance** (dodge; agility, perception, mobility, stance); **guard** (shield or weapon
block, parry, cover); **armor** per part (coverage permille and per-channel protection;
gaps are real; padding, mail and plate reuse one mechanism); **barrier** (a transient pool
that absorbs damage before anatomy); **poise** (hits and blocks drain it, and crossing its
threshold opens the target; vitality loss slows its recovery); **control protection** (a
pool that suppresses stun and similar effects until depleted: how bosses resist stun-lock
without categorical immunity).

Armor has two axes, how much damage the armor takes (ablation) and how much passes through
(penetration), so a pick, a mace and a sword do different jobs and armor wears out piece
by piece. Damage channels (slash, pierce, blunt, a small elemental set) meet per-channel
protection, resistance, absorption and vulnerability. A toppled, daze-locked, sleeping or
paralyzed target is helpless and skips avoidance.

### 4.6 The hit pipeline

An ordinary attack resolves through a fixed sequence of pure stages, each appending a
breakdown record when tracing:

1. Validate intent against truth (requirements, costs, capacities, range).
2. Pay or lock startup costs; emit the telegraph.
3. Schedule resolve; run interrupt checks during startup.
4. Revalidate targets at resolve time (fizzle, redirect or retarget).
5. **Aim**: weighted hit location, or a called shot (costs focus and time, harder without
   knowledge, skill or an opening).
6. **Margin ladder**: `margin = attack_score - defense_score (+ bounded named
   perturbation)`; far below misses, slightly below grazes, at or above hits, far above is
   precise. Advantage and disadvantage are single bounded states that cancel.
7. Avoidance and guard (skipped for helpless targets).
8. Armor, barrier and coverage; build the penetrating damage packet.
9. Part and vitality damage; wound and sever thresholds.
10. Poise, shock, bleed, momentum and morale updates.
11. **State-based checks to a fixed point** (death, collapse, dropped items, invalid
    equipment, capacity recomputation).
12. Collect triggers, order them canonically, run them within the depth cap.
13. Schedule recovery.

A critical is not a random multiplier: it is a high-margin hit, a vulnerable location or a
special opening (off-balance, flanked, helpless, a known weak point). Spells, items and
moves use the same pipeline, skipping or substituting stages.

### 4.7 Abilities and effects

An ability is an id, tags, costs (gauge, amount), phases, a `requires` predicate
(capacities, loadout, statuses, gauges, knowledge), a selector, effects applied per
target, `telegraph` lines (tick offset, cue, specificity), an `interrupt` rule with refund
policy, and machine-readable `intent` features for the decision layer. The effect
vocabulary is closed (`Effect` in `crates/battle/src/pack.rs`; [battle/GRAMMAR.md](battle/GRAMMAR.md)).

- A weapon family grants default abilities. Sword skills have a recognizable pre-motion, a
  committed trajectory and a vulnerable post-motion; proficiency, stamina and spec gate
  them, and exhaustion removes them while the basic attack and guard remain.
- **Items are abilities.** A potion is slow, interruptible, and restores vitality or
  stamina but not structure. Thrown items, smoke, nets, acids, traps and coatings use the
  same primitives. Switching equipment costs draw time and needs free hands.
- **Treatment is not healing.** Closing a bleed, setting a fracture, stabilizing a downed
  ally, curing poison and restoring vitality are separate effects; that gives medics and
  crafters a role.
- **Magic** is tagged abilities with cast time, concentration, mana cost and refund. The
  engine supports it and the test layer (`tests/battle/content`) exercises it; the shipped
  floors use none.
- **Chains and loops.** The trigger graph is checked for static cycles at compile time; at
  runtime triggers carry a causal depth and a hard cap.

### 4.8 Gauges, statuses, psychology

- **Gauge**: range, start, regeneration or decay, visibility and **thresholds** that apply
  statuses. Shipped: vitality, blood, stamina (fatigue is its inverse), focus, shock,
  poise, momentum, rage, stress, barrier, control, morale and the work-contest gauges
  (4.14); `mana` is test-layer only. Persistent gauges (stress, fatigue) carry out of the
  fight.
- **Momentum**: landed hits, parries and objective gains raise it; a miss, a hit taken or
  inactivity decay it; it feeds accuracy through a curve of modest size. Companions who
  witness a combat deed gain `tempo-company-momentum`; the doer keeps the ordinary gain.
- **Rage** builds when hurt or when an ally falls; a high threshold applies a berserk
  status.
- **Morale** is an individual gauge with broken, shaken, steady, heartened and exultant
  rungs. Witnessed deeds lift companions and daunt opponents, with leader and run-of-play
  weights; each other active companion sharing a deed adds `tempo-company-deed-share` to
  the lift, up to `tempo-company-deed-cap` (downed, absent, surprised and unseen fighters
  do not count). The two principal sides share a signed **tide**: it changes morale drift
  and choices, never accuracy, damage or speed. First blood acts once, even in duels.
  Heartened fighters hold longer and recover one second wind; exultant fighters guard a
  stage worse; cornered fighters retain shaken nerve. A species declares ordinary,
  undaunted, enraged-by-parts or sentinel nerve (`NerveProfile`). The `tempo-*` rows of
  `rules.kdl` tune all of it.
- **Stress** persists after the fight through five authored levels and keyed break/hold
  tables (§6). The bridge passes armed levels, odds and opaque fight entries; the engine
  tests crossings on its own stream (`RngTag::NerveTest`) and reports each once, whatever
  the recorder. Deeds, rallying, steady words and winning ease stress; strain effects,
  pressure, dreadful creatures and terrible sights raise it.
- **Status**: tags, stacking rule (refresh, add, replace, independent, caps), duration,
  modifiers, a periodic effect and **triggers** (apply, expire, tick, hit taken, hit dealt,
  part lost, kill, ally down, gauge threshold). Immunity and diminishing returns are data
  on tags. A status must change a decision, or it does not exist. Control statuses (stun,
  sleep, root, silence, disarm) have resistance and post-control immunity. Fear, charm and
  confusion act on the **decision layer** (target preference, risk tolerance, admissible
  actions), not on the resolver.
- **Environment states** attach to range-band zones, not a tile map (wet, oil, burning,
  smoke, ice). The reaction table is tiny and depth-capped.

### 4.9 Space: range bands and formations

Decided: **no grid**. Range is `engaged | close | far` (the arena sets the number of
bands); formation slots are `front | support | rear`; facing is derived from engagements;
engagements are bounded links between actors; zones are optional tags (doorway, ledge,
smoke, oil).

- Weapons and abilities have **reach**; moving between bands costs ticks.
- **Engagement** gives a front line without taunt magic, and leaving it provokes
  opportunity reactions. **Flight** is a contest between the one leaving and each pursuer
  on `fleet` (agility plus a term from `experience`), so success falls with every pursuer
  and a level counts. With action rate alone, flight was nearly free.
- **Interception**: a defender can subscribe to attacks on a protected ally and step in if
  timing, reach and posture allow. The rear's protection is derived from active protectors,
  not a magic meter.
- **Selectors** define lines, cones, chains, rows and zones over this topology, so area
  attacks and friendly fire are real; forced movement and collision work across bands and
  slots.

### 4.10 Perception and knowledge

Decisions consume a `CombatView` (Appendix C.4), never truth. It never contains hidden HP,
unobserved cooldowns, true resistances, boss state-machine state, unseen enemies, true
intentions or RNG state.

- **Telegraphs have quality**: observability, required perception or knowledge, and
  specificity ("raising a weapon" -> "overhead attack" -> "Skullsplitter, resolves in 22
  ticks"). One mechanism sets how specifically a blow is read: perception, knowing the
  technique's look and having watched the opponent do it before add to the same reading
  against the same thresholds. An intent observation is a different event from the
  action's start.
- **KnowledgeFact** `(key, subject, value, confidence, provenance, last_confirmed)`. A
  combatant holds `knowledge::CAPACITY` combat facts; the least valuable (salience times
  confidence, recency breaking ties) is evicted when memory is full. Seeing for oneself
  overrides hearsay; rumors copy a fact at reduced confidence and altered provenance. A
  tiny *instance* memory (this wolf favors its left) sits beside durable *archetype*
  knowledge (wolves flank), so fighting ten kobolds teaches something transferable.
- **Pattern memory.** Each watcher keeps up to `state::PATTERNS` (opponent, technique)
  pairs it saw finished, with a count; the least seen is evicted first. A repeated
  technique is read `pattern-read` points better per watching, up to `pattern-cap`,
  through the same thresholds. There is no counter-priority number: the better reading
  makes a habit counterable by anything a doctrine already does with a timed blow (dodge,
  parry, interrupt). A use counts as countered when it is missed or only grazed. This is
  how a party learns a boss.
- **Briefings** enter `Setup` from the world's beliefs, possibly wrong. A wrong briefing
  produces a wrong action and costs tempo or a life. Discoveries leave in
  `Outcome.learned`.
- **The eyes overrule the word.** A fact definition may name one it `contradicts` (nothing
  both resists and is weak to the same thing). A combatant who becomes sure of one by
  observation drops the other if it was held on someone's word, and `FactLearned` names
  what it `overturned`. The shipped pair is `weak-to` and `resists`: a party told a
  shelled creature is weak to a point spends its first shards on the shell, sees them
  stop and replaces the briefing by sight.
- **Feints** are ordinary abilities that show a skill's first cue and resolve before the
  skill would; they work on an opponent who has learned to answer early (`expects`).
- **Reading is per clock and per person covered.** A body acting in two places is read in
  two; a blow that sweeps an area is coming at everyone it covers.
- **Look-alikes.** A cue shared by two techniques is read as the one the watcher is sure
  of. Someone who knows only the wrong one times the blow for the wrong moment and keeps
  that timing until a later cue shows otherwise: that is how a stale briefing does harm
  with no rule of its own. The world's old story of a floor boss is such a look-alike
  (§9).
- **A timing is worth something.** A watcher who had a blow timed to within `read-slack`
  ticks of when it lands gains `read-evasion`; one who had it timed for another moment
  loses `misread-evasion`. Either applies only to a timing held for `read-lead` ticks.
- Expert knowledge stays qualitative but precise ("very resistant", "left knee
  unarmored"), never raw numbers.

### 4.11 Decisions, doctrine, objectives

`Decider::choose(&CombatView) -> ActionIntent`; an intent is ability, target selection, aim
and stance. Wait, flee and surrender are abilities.

- **Doctrine** (content) has two layers: **ordered rules** (condition, target selector,
  action; the first actionable rule wins, so it is predictable and debuggable) and a
  **utility fallback** that scores the legal `(ability, target)` pairs from the ability's
  `intent` features and the actor's traits. A tie between targets goes to the one fewer
  allies are already locked with, then the lower id; without that, monsters nobody had
  hurt all chose the lowest-numbered party member. Species doctrines encode flanking,
  protecting young, retreating at injury, pack focus; boss doctrines add phases and
  exposure windows as data.
- **Orders**: a leader issues *intent* ("hold rear", "focus the horn", "retreat at half
  strength") that modifies allies' utilities; it never puppeteers. An order to go for a
  part is the one order that overrides a doctrine's own aim. Role switching is a doctrine
  swap.
- **Objectives** are per side: kill, incapacitate, rout, surrender, escape, protect,
  capture, seize, break a part, survive, stall. Incapacitated or surrendered actors remain
  entities after the fight.
- **Humans** answer through the same `ActionIntent`. The engine is a resumable state
  machine (`advance`, `submit`, `run`; Appendix C.1); the intent log plus the seed is the
  replay. Fear and shock constrain what is possible, never who decides.
- Legal choices are never truncated; ties end in ascending ID.

### 4.12 Builds and progression

A `Build` is attribute allocation, picked spec nodes, ability slots and per-family
proficiencies. Growth is horizontal: late progression adds options, not stat inflation.
**Proficiency** grows by use per weapon family, slowly and less the more is known, gates
the techniques that ask for it and is a quantity doctrines read; it does not yet shorten
startup or recovery (Appendix B). Every spec node changes behavior (a lint flags a node
dominated on every axis). A held spec node has a level from 1 to its `levels`; it grants
abilities (through the carried weapon of the `family` it asks for), stat modifiers and
`tune` lines that change the holder's use of the techniques carrying a tag (`accuracy`,
`power`, blow `startup`, `guard`, `evasion`, `toll`), once or `per-level`, under an
optional `when`. The shipped nodes are the eight knacks in
`content/rules/battle/knacks.kdl` and `first-aid`. The world grants them through traits
(`content/rules/world/traits.kdl`) and cast members; none is earned or spent.

### 4.13 Ultimates and a technique's standing

An **ultimate** is a technique tagged `ultimate`: a weapon's last word, with a long motion
before it and a long freeze after. The engine has no rule for it; ordinary ability fields
gate it. Each weapon type in `content/arsenal/` that has one makes it **earned**
(`proficiency 900`), **paid for in the fight** (`cost momentum=12` beside stamina, so about
two blows landed running), **once a fight** (`charges 1`) and **read and punished** (a
long startup that a stagger breaks, shown from its first tick and timed only in its last
few, then a long recovery). The lord's is the whirl of the long blade (`tsumujiguruma`):
his last phase only, with a cooldown and tells early enough for whoever was told the
truth about him. Doctrines reach for `tag:ultimate` only when their own last blow got
through recently, an enemy is busy, and they keep a share of vitality for the freeze
(`doctrines.kdl`).

A technique's **standing** (ultimate, signature, skill or basic) is derived from its tags,
charges, cost, cooldown and proficiency, never listed: `NarrationPack::standing`
(`crates/battle-text/src/pack.rs`). A technique above basic is named in the sentence of
its blow; a basic one is told by its verb. The report marks every mention with
`data-standing`.

### 4.14 Company, shared actions and work contests

- **Company standards** (`guild-standards.kdl`, `guild.rs`): guild statuses mirror world
  conditions and help only companions of the same company who entered together. Switch,
  cover, bonds and recipient-scoped company orders (`teamwork.rs`) are in [battle/GRAMMAR.md](battle/GRAMMAR.md).
- **Work contests.** Cooking, line fishing and stalking run on the ordinary battle clock,
  perceptions, effects and recorder (`crates/battle/src/work.rs`, rules in
  `content/rules/battle/work-*.kdl`). The challenge advances through authored phases and the
  worker reacts only to signs in their perception, so a late reading leaves a mishap. The
  work gauges (`work-quality`, `heat`, `moisture`, `patience`) never leave the contest. The
  world keeps the setup and replays it (`crates/sim/src/bridge/work.rs`).

## 5. Narration: battle storylets

The engine emits typed events and no prose. `a2-battle-text` reads a fight's `Log`, groups it
into beats, recognizes story shapes with authored storylets, and words the result from
authored phrases, for one viewpoint at one tier. It sees the fight and a `Dossier`, never
the world, and nothing it produces can reach back into a battle. Words are content: no
sentence lives in Rust. The storylet machinery is the world's ([STORYLETS.md](STORYLETS.md))
with the same guardrails, but a separate matcher, because the world's matcher reads
simulation registries.

The pipeline is `Log` -> moments and the beats storylets recognize over them -> the narrator
(select, order, compress, pick tier and viewpoint) -> phrases realized as sentences.

A rule fact (*rescued*, *abandoned*) is emitted by the engine because it changes
relationships and morale. An interpretation (*comeback*, *ironic reversal*) is an observe
storylet reading the finished log. Interpretations never feed back.

### 5.1 The three storylet kinds, applied to battle

- **observe** recognizes a shape in the log and writes a beat; it influences no decision or
  rule. It is the only kind a narration pack compiles (Cardinal rejects `kind="offer"` and
  `kind="event"`, since a second authoring form would be a second definition of the verb).
- **offer** is an in-fight speech act (rally, taunt, warning, call-out, order, surrender
  plea): an ability tagged `speech`, chosen by doctrine, with real effects ([battle/GRAMMAR.md](battle/GRAMMAR.md));
  its phrases are keyed `speech-act`.
- **event** is encounter scripting by the game layer: a `script` step of the `Setup`, built
  by the bridge from a boss's phases (§9) and recorded as an authored cause.

### 5.2 Beats and story shapes

A **beat** is the unit of narration: a phrase key, a cast of up to four people, the events
it accounts for (evidence), a span and a significance (0 to 1000): the heaviest event's
weight plus an eighth of the others'. Per-kind weights and the two thresholds are in
`content/rules/text/settings.kdl`: `line-threshold` (a beat at or above it gets a sentence
of its own) and `promote-threshold` (§5.6). A storylet's beat carries its authored
`weight`, chosen by how much a reader would miss it.

A storylet (an example is in [battle/AUTHORING.md](battle/AUTHORING.md)) starts from every
event of its `anchor` kind, casts roles from it and checks requirements and temporal lines
against the log. It holds no prose: `present` names a phrase whose people are its roles.
The vocabulary is closed and lives in `a2_battle_text::storylet` (Cardinal rejects an
unknown word):

- *Role sources*: the anchor's `event-actor`, `event-target` and `event-other` (when an
  event names no agent, the blow is found up the causal chain), `ally-of` / `enemy-of`
  `of=<earlier role>`, `member-of-winning-side`, `member-of-losing-side`, `side-with-drop`.
  At most `MAX_ROLES` roles; a side-cast role tries at most `MAX_CANDIDATES` combatants in
  ascending id and the first full cast wins.
- *Requirements*: on the cast (`same-side`, `different-side`, `distinct`, `last-standing`,
  `outnumbered`, `survived`, `fell`, `was-endangered`, `tagged of= tag=` where `boss` is a
  tag, `knew of=`, `degree is=|at-least=` for blows, ...) and on the opening and tide
  (`surprised`, `first-strike`, `sustained-turn`, `shape`, ...); the full list is
  `storylet.rs`.
- *Temporal lines*: `before`, `after`, `within` (needs `ticks=`) and `never`, each over
  `kind=` with optional `on=` (whom it happened to), `by=` (who did it), `count=`,
  `where=` (`landed`, `missed`, `timed`, `overturning`, `broken`, `turned`, `weapon`),
  `tagged=` and `same-technique=#true`. An event is *tagged* if its technique, the status
  it puts on or lifts, or the part it happens to carries the tag; an event's technique is
  the one it names or the one behind its nearest cause, so a stagger belongs to the feint
  that caused it. A reading of a cue supports a strike or interruption only for the exact
  startup it observed.
- `supersedes "<storylet>"` (same anchor kind) tells only the sharper reading where both
  find the same anchor about the same people: a recognized tell replaces the plain punished
  telegraph, a wrong briefing that lost replaces the plain wrong briefing.

A storylet fires at most once per cast. One anchor kind per storylet keeps casting bounded,
so a shape with two ways of happening ships as two storylets (rescue by interposing or by
tending, rout after a flight or after a fall). They are in `content/rules/text/storylets.kdl`,
`tempo-storylets.kdl` (openings, tide turns, switches, cover, nerve) and the lord's in
`content/floors/1/boss.kdl`. Positive and near-miss fixtures are in
`crates/battlelab/src/storylet_tests.rs`.

### 5.3 Realization and voice

- **Specificity-ranked phrases.** A phrase names the conditions it needs; of those whose
  conditions all hold, the one with the most conditions is tried first, equals rotate.
  Conditions are listed in [battle/GRAMMAR.md](battle/GRAMMAR.md), "Narration grammar".
- **Severity comes from resulting state**, not numbers: a `verbs` table per technique,
  weapon family or channel gives words per severity tier (graze, light, solid, grave) and a
  finisher, taking the part struck as its object.
- **Standing decides naming.** A technique above basic (§4.13) is named in its sentence; a
  basic one is told by its verb.
- **Viewpoint.** The omniscient chronicler knows every name; a participant names only the
  techniques they know (`Term` `known=` is the learned name), and is shown no event they
  could not have seen: other people's gauges, learned facts, carried injuries and private
  cue readings are not theirs, and a defeat report needs audience membership.
- **The dossier** is the narration's only view of the world: per person a name (empty for a
  creature), pronouns (default they/them, never inferred from a name), trait tags and
  history tags (`Scarred`, `Survivor`); relations (`Friend`, `SavedBy`); per item its maker,
  material and menders by provenance key. The bridge fills it from `World`; `battlelab`
  supplies synthetic ones.
- **Variation without dice.** Among equally specific candidates the pick rotates from
  `(battle seed, beat, local counter)` on a stream of its own, never the engine's. A
  wording avoids the last `RECENT_WORDINGS` wordings and any sentence *built* like one of
  the last `RECENT_SHAPES` (a shape is the skeleton with names, figures and verb masked).
  Only sentences every viewpoint tells feed that memory, so what a viewpoint cannot see
  never changes how the rest is worded; the others keep a memory of their own. When every
  fresh wording is used, a must-tell moment (a wound, severing, death or
  downing, rout, rescue, flight, surrender, the ending) repeats one and anything else goes unsaid. A sentence is told once.
- **Bare keys.** Every event kind still needs a condition-free fallback phrase so no event
  is silent, but for the keys in `BARE_KEYS` (deed, status, gauge, tide, speech and
  morale-state moments) the telling never uses it: those moments are told only where a
  conditioned phrase fits.
- **Agreement and reference.** When two people in a wording share a pronoun, the name is
  said. A group takes a plural verb and possessive (`{winners} was left standing` reads
  *Ren, Kaito and Mei were left standing*); names, not pronouns, stand for a group of
  creatures.
- **Figures.** A blow's damage is quoted in its own sentence ("for 55 slash damage"); the
  ledger beside each sentence on the sheet may repeat it, and holds the other gauge arithmetic
  (breath, pain, nerve), which prose never recites.

### 5.4 Headline and shape

The `headline` tier is one sentence from recorded events only: who was on each side, the
course the fight took, how it ended and who fell. The shape (`a2_battle_text::tempo::shape`)
is one of wire-to-wire, comeback, collapse, see-saw (three or more tide reversals), grind,
rout, ambush. A comeback is a win by a side that had trailed by at least a third of what it
finally took. The shape is said in a clause after the sides ("..., with the lead changing
hands;"), never as a label before them: a label such as "a rout" does not say whose, and
over a victory reads as a defeat. A grind, which is only the fight that had no other shape,
says nothing of its course. The outcome names who fell and who held the field, never someone
who ran; of the side that lost, `{losers}` is those of it who lived (they broke and ran, or
yielded), except where the whole side died. A side that won by getting away is told as
having got away (`ending=escaped`), and the ones who ran are then its winners. The lint
refuses a headline that opens with a label, counts a combatant twice in how the fight ended,
or counts more of a kind than came.

### 5.5 Composition and compression

The `full` tier is the prose of a fight, not its ledger. Gauges (breath, pain, nerve) ride
as chips beside each sentence, so prose tells a break, a rout, a fall or a rally, never that
a gauge moved. A beat at or above `line-threshold` is told on its own line.

- **Cause-closed beats.** An action's begin and resolve are one sentence, and a consequence
  the blow's wording already told (a part crippled, a status left, a death) is not told
  again. What follows more than `LINGER` ticks later is a moment of its own.
- **Every move has its own line.** Minor exchanges are not grouped into stretches of fighting;
  each move is a sentence of its own. Only one move that strikes several is told whole.
- **Courage is the ledger's.** A deed the others saw is the news of its blow; its effect on
  witnesses' nerve is a chip. A deed is a sentence of its own only where it decided
  something: a rally or shaking word, a turn nobody foretold, a companion left, a leader's
  fall. The first of a side to break is told as a rout; the rest by their flights.
- **One fact, one telling.** A story's moment is not told again as its interruption or
  dropped weapon; a minor story (below `promote-threshold`) is told once about each person
  it is first about; a brief lapse of sight is the stun that caused it; a repeated deed that
  moves the same people the same way is one change of heart; two moments with the same
  words are told once; a call-out or taunt repeated to the same target is told once.
- **Many at once.** One state falling on several people is one sentence with up to
  `GROUP_NAMES` names, then a count. A move that struck several is told whole, saying who it
  reached and who got clear. `HELD_WORTH` failed attempts to get away are one sentence.
- **Turns.** The status a boss's phase lays on it is told whatever a status weighs.
- **Order** follows time; a storylet's beat follows the moment its anchor belongs to.
- **Participants.** Folded-away events are added to the evidence of the omniscient telling
  only; a participant is shown nothing they could not have seen.

### 5.6 Promotion to the life simulation

Beats and rule facts are the only things that leave the narration boundary. Rule facts
affect relationships, reputation and morale through the bridge and become chronicle events
there. A storylet beat at or above `promote-threshold` becomes a line in the biography of
everyone cast in it, in the narrator's own sentence, in the analysis layer and the report,
from kept fights only. Nothing is written back into the simulation: that would make the
world hash depend on the phrasebook.

### 5.7 Compilation and tooling

Cardinal compiles phrases, terms, verb tables, weights and storylets into a `NarrationPack`
(`NARRATION_FORMAT`, own ids and fingerprint). It checks that every referenced event kind,
tag and part exists, every role is reachable from the anchor, every hole is one the key
offers, every event kind and `present` key has a fallback the moment always fills, a strike
and its clauses have a wording for every combination, and every functional claim is
declared and provable.

`battlelab` tooling:

- `narrate <scenario> --seed N [--tier headline|full] [--viewpoint <combatant>] [--explain]`;
  `--explain` shows the phrase, variant and evidence behind each sentence. `--seeds A..B`
  tells every fight of a range, each under its seed and headline, to read many in one go.
- `measure [scenario...] --seeds A..B [--detail]`: prose rows per fight, damage rows no
  sentence tells, commonest sentence shape, distinct sentence skeletons per hundred
  sentences (variety; higher is better), gauge-only sentences, nerve chatter, verb share
  and the lint's findings (`--detail` names each with its phrase).
- The lint (`crates/battle-text/src/lint.rs`) finds what a reader would call an error:
  an unresolved or ambiguous pronoun, a restated sentence, gauge figures, a misplaced
  article or ordinal, a headline that names the wrong party, omits the outcome or counts
  someone twice, an unchanged body, and a part told destroyed after its owner died.
- `coverage <scenario>`: what told each event kind, what stayed silent, which phrases and
  storylets never fired.
- The narration suites (§10) assert coverage and structure, never exact strings.

### 5.8 Arrivals, scripted turns and recall

**Arrivals.** Narration knows everyone ever in a fight, scripted arrivals included, by the
same names and terms. A scripted step is told through what it did: the heaviest thing it
caused (someone arriving, a status coming over someone) leads its beat, and a step that
caused nothing worth a line is not told.

**Recall.** Just before the ending the full tier may say one thing known of the fight's
principal (a named combatant who died, else lost a part, else went down, else the first
named) from before it. Phrase keys are tried in this order and the first that applies is
told: `recall-saved-by`, `recall-friend`, `recall-maker`, `recall-mender`, `recall-scarred`,
`recall-survivor`. Each sentence carries a `Citation`, and `Dossier::bears_out` checks it
against the dossier and the setup: a telling cannot recall what it was not given. A carried
wound is told by the `entered-hurt` sentence, which cites the wound; the full tier never
asks for `recall-wound` ([BATTLE.md#historical-battle-qualification](BATTLE.md#historical-battle-qualification)).

## 6. Persistence and consequences

The engine keeps nothing: everything a fight leaves on a combatant leaves in
`Outcome.carryover` (`setup.rs`) and the keeper decides what to store. A `Carryover` holds
vitality (with its maximum and starting value, so the keeper converts in its own units),
blood, persistent gauges (stress among them), injuries, equipment as it ended (integrity,
and which pieces ended out of their owner's hands), parts that ended crippled or gone,
consumables spent, proficiency used, lasting statuses, kills, life state, the armed nerve
levels and the remaining reprieve. `contribution` (damage and effort share, assists,
rescues, last hit), `social` and `learned` come beside it. Loot and experience are never
engine concerns.

**Injuries are identified, not summarised.**

- A carried wound has an id scoped to its bearer, a part, a kind, a severity, a `permanent`
  flag, treatment state (`care` bits, `treated`) and a damage and condition record. Equal
  wounds on one part are cared for separately. A removed part keeps its injury history and
  loses its physiology.
- A wound remembers who dealt it as an opaque origin key, not an actor slot, so bleeding
  credits the original attacker (absent or dead), never whoever occupies the old slot in a
  later fight, and a delayed death is blamed on the original encounter's authorization and
  witnesses. A battle event id never becomes a causal parent in a later fight's log.
- Reentry keeps remaining blood and life state. An executed body stays dead; a downed body
  stays downed while its stabilization window runs (elapsed world time consumes it); fled
  or surrendered bodies enter the next fight active.
- A downed person wakes only through an explicit world act (bed rest, convalescence, a
  draught) that actually raises vitality while blood, head function and body controls
  permit consciousness (`World::awaken_after_vitality_recovery`). Loading a save, raising
  maximum vitality or entering a fight never wakes anyone. Waking spends the stabilization
  window and restores no blood.
- Unique gear keeps its mount, visor state and integrity by provenance; transfer, drop and
  destruction retire the previous owner's mount.

**Mending is slow and structural.** A wound's healing profile is `heal-days`,
`needs-treatment` and `permanent` (and the tags of the treatment that closes it). Rest
mends light wounds; a wound that needs setting takes `untreated-heal` times its days if
nobody sets it, and its days run from the setting if somebody does. Severing is permanent
unless a prosthetic is made. Potions and ordinary healing restore vitality, never
structure. Three world verbs tend the body for every controller: `treat` (the actor's own
company, a medic or the town healer), `rest-to-heal` (bed rest brings mending forward and
settles the nerves but does not knit an unset bone) and `make` with a patient and a
prosthetic recipe. Rates are in the bridge block of `content/rules/battle/bridge.kdl`. A
prosthetic stands for the lost part and everything below it, gives back only the
capacities its definition lists, can be knocked off, and is an item with a maker
(`Injury.prosthetic` carries it in and out). Injury frequency is a calibration target
(deaths rarer than permanent injuries, those rarer than temporary ones), measured with
`worldlab batch`.

**Gear wears.** A fight takes durability from a piece in proportion to the integrity it
lost. A mending restores a piece to `repair base` plus `repair skill` times the smith's
skill (a shop: `repair npc`), never below what it had; hand repair costs no materials, a
shop charges a fee. The piece keeps its last mender, quality and a count, which is what
narration cites.

**Stress** is a 0-100 gauge with five authored levels (`nerve "rules"` in
`content/rules/world/nerve.kdl`), shifted by steadiness. Armed crossings are tested inside
the fight (§4.8), so freezing, flight, berserk and dropped weapons happen during it; relief
below the previous rung rearms the level. The bridge stores the graded marks and the causal
strain without retesting. At level 3 a person enters a fight with shaken morale and breaks
off earlier (`stress-shaken`); at level 4 they cannot call a raid or fight a boss.
`stress-gain` scales only what a fight adds; `stress-fade` and rest ease what remains.

**Reputation and loot.** Witnessed rescue, abandonment, friendly fire, mercy and the turns
of a fight become chronicle events and relation effects through the rule-level social
events. A thing of its own that falls records who did most to win it (a damage share at or
above `loot-claim`). Loot is dealt by the party's rotation unless a company's loot rule
says otherwise (by claim, or to the store); when it goes to someone other than the
claimant a `loot-claim` event and a `loot-envy` relation effect follow. Stackable drops
carry no claim.

## 7. Determinism, recording, verification

- **Numeric policy.** Integer and fixed-point only; the float lint covers `a2-battle`.
  Collections are `Vec` or `BTreeMap`; every tie ends in ascending ID.
- **RNG.** Named streams keyed by `(battle seed, tag, actor, that actor's action counter)`
  with append-only tags (Appendix C.3). A cosmetic or new draw can never shift combat.
- **Log and Trace.** Unless the recorder is `Off`, the engine produces a Log: typed events
  with id, tick, causal parents and the intent/telegraph distinction. The Trace (optional)
  records modifier provenance, margins, stream keys and values, thresholds and defense
  layers, so "why did I die?" is answered from data (`battlelab explain`).
- **Fast/full equivalence.** Routine fights run with the trace off and a compact log; a
  property test runs sampled battles both ways and requires identical terminal state, as
  does a test over fights a real world generated.
- **Verification without pinned hashes.** The suites (§10) check two native processes
  agreeing on every scenario marked for it (beside the world seeds in `cargo xtask
  determinism`), fuzzing of random loadouts and bodies, and invariants (gauge bounds, a
  severed hand cannot hold an item, the causal log is acyclic, consumables are conserved,
  input order does not matter, snapshot and resume are identical, intent-log replay
  regenerates the log). `trace-diff` reports the first semantic divergence between two
  engine versions on one fixture.
- **Balance tooling** (`battlelab`): seed sweeps per scenario cell; tournaments (§10); an
  effect-budget report of expected damage per tick that flags outliers (a detector, not an
  auto-balancer). Balance is judged on distributions, never on win rate alone.

## 8. Content and authoring

Content is one tree, `content/`, compiled into three packs (world, battle, narration), each
with its own ids, fingerprint and lock (`ids.lock`, `battle.ids.lock`, `text.ids.lock`).
Rules that belong to no floor and no weapon live in `content/rules/battle/` and
`content/rules/text/`; a weapon type's techniques, tells, plain weapon and words are one
file in `content/arsenal/`; a floor's creatures, gear and boss, each with its world side,
fighting side and words together, are under `content/floors/<n>/`. `tests/battle/content`
is a test-only layer (spells, a summon, test doctrines) that the engine suites load beside
the shipped rules. How to add things: [battle/AUTHORING.md](battle/AUTHORING.md); the
grammar: [battle/GRAMMAR.md](battle/GRAMMAR.md).

Authoring burden is the largest practical risk, so Cardinal lints every battle pack it
compiles (`pack_validation.rs`, `crates/cardinal/src/battle.rs`). It rejects: trigger and
derived-stat cycles; abilities nothing grants, with no machine-readable `intent`, or whose
cost no holder can afford; damage with no room before overflow; telegraphs no observer can
respond to (a specificity the rules cannot read, a cue no earlier than the blow's
resolution); statuses nothing applies or that can never be removed, and control statuses
without an immunity window; spec nodes that grant nothing, tune a tag no technique carries
or are dominated on every axis; natural weapons no part of the body can carry; a doctrine
rule that aims a technique tag when an unaimable technique carrying it is held ahead of an
aimable one; and a species tagged `boss` without a poise or shock gauge or with an ability
that takes control-tagged statuses off its user (the two ways content could reach
immunity, which the engine has no flag to forbid). Damage-per-tick outliers are a question, not a rule.

Bosses are not special engines: they are large body plans with part graphs, several action
clocks, doctrines the fight's script swaps as phases begin, and parts whose loss removes
the attacks gated on them. No categorical immunity: stronger layers, odd anatomy,
resistance and control protection instead. Size is a `scale` on a species' gauges.

Design rules that bind the first floor's creatures: they do not flee (the injury
calibration needs lasting injuries far more common than deaths); each kind has one slow,
telegraphed attack of about three times its ordinary force aimed at limbs, because a limb
blow costs little vitality and wounds deeply and a plain-to-see blow rewards perception;
ordinary monster weapons carry an accuracy malus. A test refuses two monsters that share a
body plan and doctrine on the same or adjacent floors or fight with the same techniques and
natural weapons anywhere, and two first-floor armors that cover the same places at the same
depth.

## 9. The world boundary

The bridge (`a2_sim::bridge`, with `combat.rs`, `encounters.rs` and `boss.rs`) is the
only code that knows both the world and the engine. Every encounter and every boss
attempt is a fight in the engine. The battle pack travels beside the world pack
(`World::new(&content, &battle_pack, seed)`); a snapshot refuses a battle pack whose
fingerprint differs, and `worldlab` takes `--battle-content` and `--battle-text`.

`a2-cardinal check-bridge content content` (the check in `a2-release`, `links.rs`)
fails unless every world monster, weapon, armor, prosthetic and battle-usable consumable
has exactly one battle counterpart (`mirrors-monster` / `mirrors-item`, written in the
same file) agreeing in slot and weapon family; every status that `mirrors-condition`
names a world condition, and a condition that says what it does in a fight either moves
a fight attribute (or `shaken-at`) or has a mirroring status; every world boss has one
`bridge` entry with the world's own thresholds, sentinel, patterns and drops and a
species tagged `boss`; and every knack, fear and fighting style names something the
battle pack defines.

### In

`Setup` and `Dossier` are built from `World` (`combatant`, `encounter_setup`,
`boss_setup`). A person enters as their level, gear, policy and state make them:

- **Attributes.** The `bridge` block maps the world level to the `experience` attribute
  (§4.3); body attributes come from the person; an equipped searching skill adds
  perception (`searching`); a cast member's authored combat multiplier scales the five
  body attributes. Each world condition may move a fight attribute, bounded per source
  (`fight_attribute_step`); an attribute nothing moves is not written into the setup.
- **Equipment** with its integrity, grade and mount (visor state), proficiency per weapon
  family, consumables on the belt, carried injuries and stress, the party, sides and
  objectives.
- **Doctrine** from the person's fighting style (traits, proficiency and equipped skills,
  `World::fighting_doctrine`), else the `player` doctrine of the bridge block. The
  retreat and potion thresholds of their `Policy` reach the combatant; a nerve level of 3
  or more raises the retreat share and starts morale shaken.
- **Briefing.** The world fact `monster-technique` (about a monster kind, true or false)
  becomes the battle `signature` fact of each telegraphed ability of that kind's species,
  with the confidence its provenance gives (seen, told, rumor).
- **Conditions as statuses.** A status with `mirrors-condition` is put on the combatant
  at as many stacks as the condition's grade, before its first decision is timed, as the
  bearer's own doing and marked carried (an ordinary `StatusApplied` at the tick of
  entry). A fight writes nothing back to a condition.
- **Opening.** The bridge knows why the meeting happened; the engine receives only its
  `Opening`: approaches (hunting, travelling, occupied, or arrayed for a boss, against a
  side lying in wait), watch and stealth from perception, fatigue, stress and party noise,
  ground from the location and weather, and the starting distance.
- **Seed.** `stream_key(world seed, BattleSeed, episode, encounter index)`, so the same
  episode and encounter always draw the same fight.

### Out

The bridge applies carryover (§6) and the rest of the `Outcome`:

- hit points (only the change in vitality is converted); deaths with receipts and the
  `zone-danger` belief reason; draughts drunk; gear wear; new wounds and stress; kills
  counted on the weapon that made them; proficiency from use;
- what people did to each other, from the rule-level social events, as chronicle events
  and relation effects (a rescue is the existing kind `saved`);
- what a fight taught: the surest reading a survivor reached of any technique of a monster
  kind becomes one observed `monster-technique` belief for that kind (beliefs are keyed
  by at most two ids) and enters their next fight with that kind as a briefing; it can be
  told and sold like any fact. Learned resistances are not exported.

Experience, levels, group danger, col, drops and the loot rotation stay world-side; the
bridge reads `Outcome.contribution` and applies the world's tuning. Loot and col are paid
for monsters that died, to those still on the field; what the dead carried passes to them,
never to those who ran. A win that leaves someone too hurt to go on stays a win and ends
the episode; breaking off is a flight and ends it without a win.

### Kept fights

A fight is kept when it earns significance: deaths, permanent injuries, being fought as
part of a raid and social events, each weighted by `retain` in the bridge block. Significance 0 is
dropped, the number of ordinary kept fights is bounded by `retained-fights` (least
significant first, oldest on a tie), and every boss attempt, won or lost, is kept for good
and counts against nothing. A kept fight stores what went into it, not what happened: its
`Setup`, the choices made in it, the boundary receipts of a live encounter, the digest
of its end and the rewards the world paid. The Log and Trace come from resolving it again
when someone looks, and `validate_fights` resolves every kept fight and compares the end
digest. The world resolves every fight with `Recorder::Off`; the history report's fight sheet is
the narrator's telling with each blow's calculation from the Trace and holds no combat
rules. Size notes for per-player state are in `docs/architecture.md`.

### A fight played by hand

A person whose `Policy` says `fights: by-hand` is asked at each of their decisions: the
observation carries a `battle` request (their own state exactly, everyone else as they
perceive them, the blows they can read and what they may do, all by name, a projection of
`CombatView` because engine ids mean nothing to a controller and the protocol crate
depends on nothing of the engine), and the answer is a turn whose one action is
`battle-move` (an option, an exact ability instance, a target or none, an optional aim).
`habit` is the default for every controller, so nobody is asked who did not ask to be.
The rule reads the policy, never the kind of controller, and a test fails if the engine
names one (`the_engine_never_names_a_kind_of_controller`).

Two execution paths share the engine. *Live sessions* (`a2-runtime`) retain an
`ActiveEncounter` per fight (engine snapshot, participants, fine-time frontier and
boundary receipts). The runtime owns queued intentions, bound to an encounter and its
scheduled readiness clock. Sessions step the encounter with
`Battle::advance_through(horizon, budget)`, settle it exactly once, and use doctrine
when no valid intention arrives in time, so an absent controller never pauses the world (see *Live sessions and fine
time* in `docs/architecture.md`). *Legacy lockstep* (the `worldlab play` laboratory)
tries the ending episode on a copy of the world and, when a fight stops for want of a
choice, asks and replays the episode's earlier choices (`Chosen`).

To try it: `worldlab play --as <player>`, `set-policy` with every `Policy` field and
`"fights":"by-hand"` (`tests/conformance/turn.json`), travel to a field, `hunt 1`, and
answer each request with `battle-move <option> <source> <target or self> [aim]`. A kept
fight stores the choices, so it is told exactly as played.

### Bosses

The bridge's `boss` block (`content/floors/1/boss.kdl`) ties a world boss to a species and
says what its phases are as a fight: for each of the world's thresholds a doctrine, an
optional lasting status, an optional weapon to draw, and how many sentinels arrive
(`adds=N per=M`: N for every M who came against it, so a company smaller than M meets the
boss alone). It also maps the world's pattern names to technique tags and broken parts to
the items they yield. `BossBridge::script` turns that into the fight's script, which the
log records as authored causes. Believing a phase follows a pattern is knowing the look of
the techniques carrying its tag, so each fighter's own `boss-pattern` beliefs enter as
briefing: what they hold, or were told at the muster place.

`sim::boss` is the world's part of an attempt:

- *Before.* The briefing; the boss as earlier attempts left it (vitality, injuries,
  blood, gear, surviving guards, parts extracted); the script for the company's size.
- *After.* The phases reached become observed beliefs; a group plan (its surest member's belief) that
  was wrong or missing for a phase reached becomes a `boss-surprise` event, and a fighter's own wrong
  belief that raised their injury is laid to that belief and to whoever told it. Broken parts yield their drops. A
  company that wins the fight clears the boss: a boss still in the room, down or left with no part to act through,
  is finished where it lies, though the engine itself kills nobody for losing their last action source. A clear is
  chronicled with its prize, given to the killing source if alive, else to whoever did
  most damage to the boss; the others' envy scales with ambition. A retreat or wipe
  schedules a `BossReset` after `boss-reset-minutes`, which restores the boss fully; a
  later failed attempt restarts the wait.
- *Occupancy.* A second group cannot start an attempt while one is under way
  (`Failure::BossEngaged`); after a failed attempt the room is open at once, and an
  attempt interrupted or ended by death before its fight settles, with nobody left
  at it, frees the room and schedules the `BossReset` its start had cancelled. A nerve
  level of 4 bars the attempt. A raid is announced `raid-notice-minutes` ahead, and a
  member's reason to stay includes `obligation-base`.

Everything else is `engage` in `sim::combat`, shared with every encounter.

Illfang, the lord of Floor 1: a body with a tail that acts on its own clock (`source=1`)
and three phases that begin as his life falls (the axe; holding back behind his guard
with a sentinel for every three raiders; the long blade, drawn, and no caution). Breaking
the tail ends its sweeps and yields a spine nothing else drops. The world's fourth
pattern, `Talwar`, is never used: its techniques begin with the long blade's cues and land
at a different moment, so a party briefed with the old story times the blow wrong (§4.10).
The authored minimum raid is `raid-min-level` and `raid-min-size` in the world boss block;
`battlelab sweep boss-floor1` reports every company and briefing cell as a diagnostic,
not a gate.

## 10. How it is checked

`battlelab check` is the one command that says whether the battle system is healthy. It
compiles and lints both packs, runs every suite, prints one line each and exits nonzero on
any failure. `--full` adds the heavy suites and larger samples; `--only <suite>` runs one;
`--docs` checks only that every crate is named in the layout blocks of `AGENTS.md` and
`docs/STRUCTURE.md`.

Every bound is a named constant in `crates/battlelab/src/bounds.rs` (narration bounds
shared with world reports: `crates/battle-text/src/bounds.rs`). A bound changes only in a
commit that changes nothing else, with the sweep output that shows it unreasonable
(binomial noise larger than the tolerance, say). Missing a bound is a reason to tune
content, never to relax the bound.

### Gates

`make ci` is the gate (`make help`; `AGENTS.md` lists what it runs). For the battle system
alone, `make battle-check` runs `battlelab check` (`FULL=1` for the heavy suites) and
`check --docs`. `cargo test` also holds what the suites do not: behavior tests of statuses,
items, telegraphs and speech, storylet fixtures, the engine never naming a kind of
controller, the linter's rejection cases, `battlelab audit --check` and the authoring
guide's examples. Judge a change to anything a world uses with `worldlab batch`, not one
fight.

### The suites

`battlelab check` prints one line per suite with its measurement; the suites are listed in
`suites()` in `crates/battlelab/src/check.rs`. The groups:

- *Packs*: `dependencies` (the production graph stays inside its allowed sets: the battle
  crates never reach `a2-sim`, `a2-content`, `a2-cardinal` or `kdl`, `a2-agent` and
  `a2-model` cannot reach the world, the runtime and server stay out of authoring tools;
  needs the crates available offline).
- *Engine properties*: `determinism`, `recorder-equivalence`, `scenario-equivalence`,
  `order-independence`, `snapshot-resume`, `limits`, `invariants-*`, `view-leak` (twin
  duels differing only in what the viewer cannot see give byte-identical views);
  `no-stalls` and `recorder-cost` under `--full`.
- *Duels*: `mirror-fairness`, `armor-monotonicity`, `channel-identity` (edged severs and
  blunt fractures more, blunt ablates plate, pierce gets through mail), `speed`,
  `doctrine-relations` (cautious flees more than bold, bold dies at least as often, nothing
  dominates).
- *Parties*: `interception`, `flight-vs-numbers`, `morale-cascade` (someone routs after the
  leader falls; a living, rallying leader lowers the rate), `wolves`; `boss-tail` (a
  company ordered to take the tail breaks it, and a broken tail never sweeps again).
- *Knowing*: `recognition`, `misinformation`, `conditioning`, `feinting`: what a fighter
  knows decides fights with the same body and throw.
- *Narration*: `narration-parties`, `narration-fallbacks`, `narration-duels`,
  `narration-quality`, `narration-reads-well` assert coverage and structure of the telling,
  never exact words (§5.7).

The lord's clear rates, the stale-briefing gap and solo clears are diagnostics, not gates:
`battlelab sweep boss-floor1` reports every company and briefing cell, `limits` checks
every boss cell, and the roster test checks that the reference company matches the
authored minimum raid.

Not a suite: `battlelab tournament` fights every weapon and every doctrine against every
other, and the styles against each other with each weapon, and exits nonzero while
anything wins `DOMINANT_WIN` or more against `DOMINANT_SPREAD` of the field or a style
cannot be fought with a weapon people are handed (`HANDED_WEAPONS`). Results: [BATTLE.md#historical-battle-qualification](BATTLE.md#historical-battle-qualification).

### Tuning a fight

Reproduce a missed number with `battlelab sweep <scenario> --json` and keep the output;
explain representative seeds with `battlelab explain`; change content numbers or structure
within the engine's primitives; re-run the sweep, then the suites, then a world batch.
Never add an engine special case to hit a number. When a fight changed and nobody meant it,
`battlelab trace-diff` names the first event at which two runs part
([AUTHORING.md](battle/AUTHORING.md), "When a fight changed and you did not mean it").
Creatures are tuned on the `floor<n>-*` scenarios.

## 11. Decisions that still bind

The reasons behind the model are in the sections above; these are the choices a reader
might want to reopen, with what would reopen them.

| Choice | Reopen if |
|---|---|
| Integer-tick timeline with phased actions and per-source clocks | speed balance proves unmanageable |
| Range bands, formation slots and zone tags, no grid | a boss needs bespoke topology |
| Anatomy graph with categorical wounds, not tissues | wounds feel too uniform |
| Margin ladder with a small named perturbation; crits by opening; no random dismemberment | fights feel too deterministic to be tense |
| Several wounds normal, vital hits can end a fight; severing permanent, prosthetics available | armor becomes mandatory; population strength decays |
| Potions restore vitality and stamina only | (not expected to change) |
| Per-action doctrine (ordered rules, then utility over the legal set) | cost per fight is too high in `bench` |
| Shipped floors use no magic (engine and test layer support it) | a floor gains a magic fiction |
| No pinned hashes; self-consistency, invariants, trace diff, distributions | (not expected to change) |

## 12. Pitfalls

What is open is in [BATTLE.md#historical-battle-qualification](BATTLE.md#historical-battle-qualification) and Appendix B. The design already
answers these, so a change should not reintroduce them: tissue-level
anatomy, a second combat engine, statuses that change no decision, modifier soup, random
crits deciding permadeath, stun-lock, speed runaway, healing that erases consequences, AI
that cannot use the rules or sees the world, cosmetic telegraphs, boss immunity as design
glue, content growing into a programming language, trigger recursion and derived-stat
cycles, unbounded progression, narration coupled to mechanics, and balancing on win rate
alone.

## Appendix A. Rejected and deferred primitives

| Idea | Why not |
|---|---|
| Full tissue layers | Wound tags generated from penetration depth carry the consequence at a fraction of the cost |
| A tactical grid for the base simulation | Range bands and zone tags give readable logs and real area attacks for 100 agents |
| Binary hit/miss as the only model | Kept as one tier of the margin ladder |
| Unrestricted damage conversion, arbitrary replacement effects ("instead" rules) | They turn a data engine into a language; allowed only as authored exceptions once content proves need |
| Arbitrary set bonuses | Only diegetic sets, for the same reason as the closed vocabulary |
| Hand and deck zones | Not modeled |

## Appendix B. Not built, and worth building

Roughly in the order they would be taken:

- Harvest conditions: drops that depend on which parts a fight broke or spared
  (`Carryover.broken` already says).
- Raid roles and orders used by world raids once raids are large enough to need them.
- Ground and weather in a fight (zones with environment states exist; no shipped fight
  uses a zone feature such as a doorway or a ledge in the boss room), and a bespoke
  encounter topology for a specific boss.
- A drawn interface for a human in a fight; the request and answer already travel through
  the protocol (§9).
- Spec nodes a person can earn and spend in the world (traits grant them today), and
  proficiency that shortens startup and recovery instead of only gating skills.
- Inheritance (`extends`) between weapon families, species and roles, if authoring burden
  grows.
- Narration: an observer viewpoint beside the chronicler and the participant; voice from
  character traits; a callback to an earlier beat of the same fight; world storylets that
  match battle beats ("rescued twice by the same person").
- A counterfactual death audit generated from the Trace ("no helmet, skull exposed; slowed,
  missed the recovery; potion interrupted").
- Trait-dependent stress thresholds.

## Appendix C. Contracts

The source is the definition; long field lists live in one file and are not repeated.

### C.1 Engine API

`resolve(pack, setup, deciders, recorder) -> Outcome` (`engine.rs`) is the whole fight.
`Battle` is its resumable form: `advance` returns `Step::Need(ChoiceRequest)` or
`Step::Done(Box<Outcome>)`, `submit` answers a request, `run` drives a `Deciders`,
`snapshot`/`restore`, `try_new`/`try_restore` and `advance_through(horizon, budget)`.
`Recorder` is `Off` (no Log, no Trace), `Log` or `Full` (both).

A fight is reproduced from its pack, its `Setup` and the intents submitted. A snapshot
carries everything later decisions read: the event queue, what each combatant knows, the
habits it has watched and what it was told. Use `try_new`, `Setup::validate` and
`try_restore` at untrusted boundaries; an incompatible frame fails explicitly.

`BattleSnapshots` binds repeated decoding to an owned immutable pack and its verified
fingerprint. `BattleSnapshotRead` projects timing and consumed supplies from a fully
validated frame. Retained encounters reuse these projections only while both the exact
frame bytes and pack identity match. Native caches are omitted from snapshots and world
equality; their owned allocations enter the world census.

`Battle::upcoming_choice(actor)` returns the actor's scheduled clock, generation and
readiness tick with a view built from current knowledge. It executes no occurrences.
`World::advance_encounters_with_intents` accepts transient runtime candidates and
returns actual consumption results after ordinary boundary handling and native submit.
The no-candidate `advance_encounters_through` path retains doctrine behavior.

`Setup` (`setup.rs`) is everything that enters: the seed, structural `Limits`, the `Arena`
(zones, number of bands), sides (objective and orders), combatants and a `script` of
game-layer steps. A combatant brings species, attribute overrides, a build, equipment (with
integrity, quality and an opaque provenance key), consumables, persisted injuries
(prosthetics included), starting gauges, statuses with stacks, knowledge, a primary doctrine
and an optional secondary doctrine (survival first, secondary duty with triggers, then
primary work), a placement, whether it leads, and the person's retreat and potion thresholds.
Abilities may spend ammunition (`ammo item=count`, illegal when the quiver is short, tracked
in `Carryover.consumed`). Variants (`VariantDef`: prefix, chance, scales, status, ability,
commander) apply to a `Setup` at spawn. A script step
fires at a tick or when a predicate first holds and removes or spawns a combatant, applies
an effect or replaces a doctrine; each is logged as a `ScriptEvent`, an authored cause.

`Outcome` is everything that leaves: a result per side (`Won`, `Lost`, `Fled`,
`Surrendered`, `Stalemate`), the duration, a `Carryover` per combatant (§6), the
rule-level `SocialEvent`s (`AllyRescued`, `AllyAbandoned`, `FriendlyFire`, `MercyShown`,
`Surrendered`, each with its causing event), each combatant's `Contribution`, the learned
facts, the Log, the optional Trace, whether a structural limit was hit, and two blake3
digests: `state_digest` (identical under every recorder) and `log_digest` (`None` under
`Off`).

### C.2 Events

`EventKind` (`crates/battle/src/record.rs`) has `EVENT_KINDS` variants, each with a key in
`EVENT_KEYS` that narration and storylets name it by. Every event carries an `id`, a
`tick` and an optional `cause` with a lower id. `ActionIntentObserved` is distinct from
`ActionStarted`: it names the technique and its landing tick only if the reading was sharp
enough. Variants are append-only so recorded logs keep their meaning.

### C.3 RNG tags

`RngTag` (`crates/battle/src/num.rs`), discriminants append-only. A stream is keyed by
`(setup.seed, tag, actor id, that actor's action counter)` in a key space of its own, so
it never collides with a world stream from the same seed. Narration uses its own tags in
its own crate and never draws from these.

### C.4 CombatView

`CombatView` is in `crates/battle/src/perception.rs`: the decider's own exact state,
perceived allies and enemies, observed intents, recalled facts, watched patterns, and the
`legal` and `anatomy` choices. Those two are factored and never truncated. An
`ObservedIntent` names the
`source` and the action `clock` the blow is on, the `cue` and `specificity`, the technique
if the reading named it, whether it is coming `at_me`, and, when the reading could time
it, the landing tick (`eta`) and the tick from which the watcher has believed that timing
(`timed`). `SelfState.clock` says which of a multi-clock body's sources is deciding.

### C.5 Knowledge and Dossier

`KnowledgeFact`'s subject is none, a species, an actor or an ability; provenance is
`Observed`, `Trained`, `Briefed` or `Rumor`. The `Dossier`
(`crates/battle-text/src/dossier.rs`) is the narration crate's only view of the world: a
card per person (name, pronouns defaulting to they/them, trait and history tags), relations
between combatants and a card per piece of equipment (maker, material, repairs, by
provenance key). `Dossier::bears_out` checks a recall's `Citation` against the dossier and
the setup.

### C.6 Scenarios and CLI

Scenario files are in `tests/battle/scenarios/` (format: [battle/GRAMMAR.md](battle/GRAMMAR.md)). Families: `kernel-*`,
`duel-*`, `party-*`, `flee-from-many`, `tempo-*`, `audit-*`, `boss-floor1` (with
`-veterans`, `-tail` and `-prepared`) and, for floors 2 to 10, `field-floor<n>`,
`boss-floor<n>` and `boss-floor<n>-prepared`; every built floor has `floor<n>-<creature>`.

`battlelab --help` is the CLI reference (a bare `battlelab` prints it; every command has an example); sources (`--content`, `--layer`, `--scenarios`,
`--text`) go before or after the command. Cardinal's side is `a2-cardinal build-battle`,
`build-battle-text`, `build-scenarios` and `check-bridge`; `make battle-content` and `make
battle-check` wrap the common ones.

## Appendix D. Scenario format, and Appendix E. Content grammar

Both are in [battle/GRAMMAR.md](battle/GRAMMAR.md).

## Historical battle qualification

The following measurements were recorded on 2026-10-10, except morale-cascade rechecked on 2026-10-20. They require remeasurement for current claims.

### Historical checks

`battlelab check` (the suites are described in BATTLE.md §10; bounds are in
`crates/battlelab/src/bounds.rs`):

| Suite | Result |
|---|---|
| all but the two below | pass |
| `morale-cascade` | passes: 62.5% of fights see a rout after the leader is removed, above the 60% bound |
| `dependencies` | not evaluated here: `cargo metadata --offline` could not fetch a crate |
| `--full` suites (`no-stalls`, `recorder-cost`) | not run for this pass |

Measurements from that run, for orientation: mirror duels split left 48.6% / right 45.4%
over 2,000; a front-liner cuts what reaches the rear ally by 65.2%; flights get away in
94.8%, 88.7%, 83.2% and 79.0% of attempts against one to four pursuers; the party beats a
level-appropriate wolf pack 72.3% of the time and loses 11.8% of its members per fight; a
veteran breaks a cast's first use in 97.9% of fights and a novice in 0.0%; a repeated cut is
slipped 0.0% on the first use and about 76% on later ones; 65.5% of 116 feints catch a
watcher taught to answer the first sign and none of 138 catch one who waits; the tail
breaks in 200 of 200 company fights. The narration corpus shows 33 beat kinds and 14 of 33
storylets firing, with no unresolved or ambiguous pronoun, gauge prose, grammar slip or
restated sentence over 100 fights.

`battlelab audit --check` passes (2,477 production contracts have complete semantic review
evidence). `battlelab check --docs` passes. `battlelab measure --seeds 1..20` reports zero
for every lint column on the fifteen standard scenarios.

### Historical tournament

`battlelab tournament` (150 seeds a pairing) exits nonzero with 46 findings:

- Weapons: the field is every weapon in the pack (52 entrants, monsters' included), and
  `longsword`, `war-pick`, `hand-axe`, `katana` (unarmored) and `mace` (in mail) each win
  70% or more of their fights against 80% of it. Whether the field should be limited to
  weapons people are handed, or the dominance is real, is undecided.
- Styles: on six weapons (`curved-sword`, `greataxe`, `hand-axe`, `rapier`, `staff`,
  `longsword`) some pairing goes past the 80 to 20 bound (`cautious` over `honorable` with
  the staff, 99.0%), and on many monster weapons `bold`, `duelist` or `opportunist` wins
  70% or more against all but one style.

### Open battle findings

1. The tournament findings above.
2. Floors 2 to 10 are built and their abilities, bodies, wounds, statuses and boss phases
   are semantically reviewed, but their joint balance is not qualified: it needs a
   200-player, three-floor screening and the joint weapon and body matrix.
3. World use of the guard, aim, closing-distance and feint knacks, of fighting styles and
   of company orders is wired but unmeasured: count actual uses in fights before changing
   style rules.
4. The injury distribution (permanent injuries and serious ones that mend per death, against
   the 1 : 2-4 : 15-30 target) was last measured on forty Floor 1 worlds (2.0 and 11.0 per
   death) and must be re-measured with the ten-floor pack.
5. A fight teaches the world one `monster-technique` belief per monster kind; resistances and
   technique learning are not exported.
6. The `recall-wound` phrase key is never requested by the full tier (`recall` in
   `crates/battle-text/src/narrate.rs` is called with `wounds` off; a carried wound is told
   by the `entered-hurt` sentence); delete it or use it.
7. `crates/protocol/src/observation.rs` documents a `craft-prosthetic` verb that does not
   exist; a prosthetic is made with `make` and a patient.
