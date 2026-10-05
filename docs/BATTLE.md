# Battle system

Status: **architecture draft, pre-implementation.** Nothing here is built. This
document is the working plan for replacing the abstract combat resolver with a
deep, tick-based battle engine, and it is where outside research and design ideas
get folded in. Sections marked **Decision needed** are choices the owner must make
before the affected layer is built.

> **Scope change.** Rich battle is now part of the MVP. That supersedes
> [floor1.md §5](mvp/floor1.md) ("There is no tactical combat in the MVP"), the
> abstract-combat framing of D2/D18 in [DECISIONS.md](DECISIONS.md), and the Phase 3
> "tactical combat for the human" item in [ROADMAP.md](ROADMAP.md). Those documents
> are updated when the first milestone lands, not before.

## 1. Goals

1. **Depth.** Anatomy and per-part armor, dismemberment, hit location, spells,
   thrown items, moves with windup and recovery, potions, effects, critical hits,
   builds and specs, tick-based speed (fast combatants act more often), energy and
   mana, stun / poison / burn, area of effect, rage, morale, momentum.
2. **Legibility.** Every outcome is explainable from recorded facts. A death, a lost
   arm or a rout traces back through a causal event chain to stats, rolls and
   decisions. The battle log is the raw material for narration, biographies and
   story detection.
3. **Orthogonality.** A small set of primitives that compose, not a pile of special
   cases. A new mechanic should usually be new content, not new engine code.
4. **Independence.** The engine is developed, balanced and verified without the
   world simulation. Changing combat never forces changes to unrelated machinery.
5. **Same rules for everyone.** Simulated players, the human and monsters use the
   same ability, effect and decision types. No protagonist exceptions.

Non-goals for the first version: real-time input, free 2D movement, animation,
networked play.

## 2. Principles

- **Pure core.** `resolve(pack, setup, deciders) -> outcome`. The engine never sees
  `World`. Everything it needs arrives in `Setup`; everything the world needs
  leaves in `Outcome`.
- **Decision and resolution are separate.** A combatant decides from a perception
  limited `BattleView` and returns a `Choice`. The engine validates the choice
  against truth and then resolves it.
- **One definition per thing.** Basic attacks, sword skills, spells, thrown items,
  potions and boss patterns are all `Ability` values built from `Effect`s.
- **Data over code.** Content is authored KDL compiled to a validated pack. The
  closed vocabulary of typed predicates and quantities (§4.9) replaces any string
  function registry or scripting language.
- **Recording never changes outcomes.** A fight run with the trace off must produce
  the identical outcome to one run with it on. This is property tested.
- **Integer only, keyed randomness.** No floats. Every draw comes from a stream keyed
  by what is being decided, so adding a stage does not shift unrelated draws.
- **Narration cannot influence rules.** Text lives in a separate crate that reads
  events; the rules crate contains no strings that matter.

## 3. System map

```
content/battle/*.kdl ──cardinal──▶ BattlePack (ids, fingerprint, ids.lock)
                                        │
 Setup ───────────────────────┐         ▼
 (combatants, loadouts,       │   ┌───────────────┐   decisions    ┌──────────────┐
  builds, briefing, arena,    ├──▶│  a2-battle    │◀──────────────▶│  deciders    │
  battle seed)                │   │  engine       │  BattleView /  │ doctrine AI, │
                              │   │  (pure)       │  Choice        │ human, test  │
                              │   └──────┬────────┘                └──────────────┘
                              │          │
                              │          ▼
                              │     Outcome { result, per-combatant carryover,
                              │               contribution accounting, learned facts,
                              │               Log (typed events + causal links),
                              │               Trace (stage breakdowns, optional) }
                              │          │
            ┌─────────────────┘          ├──▶ a2-battle-text   (narration, lexicon)
            │                            ├──▶ battlelab        (scenarios, sweeps, explain)
   world bridge (last milestone):        └──▶ report / analysis (viewer, biographies)
   builds Setup from World,
   applies Outcome to World
```

Crates (all wasm-ok except tooling):

| Crate | Role | Depends on |
|---|---|---|
| `a2-battle` | Pack types, engine, rules, decision interface, doctrine AI | `a2-base`, `serde` |
| `a2-battle-text` | Phrasebook content types and narration of a `Log` | `a2-battle` |
| `battlelab` | CLI: scenarios, duels, sweeps, explain, HTML viewer, fuzz, bench | all of the above, `a2-cardinal` |
| `a2-cardinal` | Gains a `battle` compile target for `content/battle/` | existing |
| world bridge | Lives in `a2-sim` later; the only code that knows both sides | `a2-battle` |

The engine's modules form the layering and are enforced by visibility:
`pack` (data) → `stats` → `anatomy` → `timeline` → `pipeline` (hit stages) →
`effects` → `statuses` → `perception` → `decide` (view, choice, doctrine) →
`engine` (driver) → `record` (log, trace).

## 4. Core model

### 4.1 Time: an event-driven tick timeline

Time is integer **ticks** (about 100 per nominal round). The engine is event driven:
a priority queue of scheduled **occurrences** ordered by
`(tick, priority class, initiative, id, sequence)`, so ties always end in ascending
ID order. It never steps empty ticks, so cost scales with events, not duration.

Occurrence kinds: `Decide(actor)`, `Impact(action, target)`, `StatusPeriod`,
`GaugeTick` (a coarse global cadence for regeneration and decay), `Expire`,
`Cue` (a telegraph becomes perceivable), `Scripted` (boss phase changes).

An action has **windup → impact(s) → recovery**. The actor is busy until the
recovery ends, then a new `Decide` is scheduled. Speed scales durations by a
permille factor with floor rounding, so a combatant with twice the speed simply
acts twice as often. "More than one action per slower turn" is emergent, not a rule.
Haste, slow, stun, delay and advance are all operations on queued occurrences
(rescale, push back, cancel) and need no special turn logic.

Structural limits (max events, max ticks) end a stuck fight as a recorded
stalemate; they are never tuning knobs.

### 4.2 Combatant

```
Combatant {
  id, side, name_ref,
  attributes, derived stats        // §4.3
  body: Body                       // §4.4 parts, states, capacities
  loadout: equipment by slot, ability slots, consumables
  gauges: HP, stamina, mana, rage, morale, momentum, ...   // §4.7
  statuses: [StatusInstance]
  position: (row, lane)            // §4.8
  knowledge: briefing + learned    // §4.10
  doctrine                         // §4.11
}
```

### 4.3 Stats and modifiers

Attributes (a small content-defined set) feed derived stats through authored
linear terms and `Curve`s. Every stat query goes through one modifier stack:
`base → flat additions → percent modifiers → clamps`, with named stacking
categories. The query returns the final value **and the contributing modifiers**, so
the trace can show exactly why a number is what it is.

### 4.4 Anatomy and armor

- A **body plan** (content) is a tree of **parts**: hit weight, share of total
  health, tags (`vital`, `limb`, `head`, `weapon-hand`, `locomotion`, `sense`),
  severable or not, and the **capacities** it contributes (grip, mobility, vision,
  balance, breath, casting).
- Runtime part state: health, a condition (`healthy → wounded → crippled →
  severed/destroyed`), and attached wounds (bleeding, fracture).
- **Capacities are computed from part state** and feed stats and requirements. A
  two-handed weapon needs grip ≥ 2; a lost leg reduces mobility, which lowers speed
  and evasion; a lost eye lowers accuracy. Consequences emerge from anatomy instead
  of being scripted per injury.
- **Armor pieces** occupy equipment slots; a slot covers specific parts with a
  coverage permille and per-damage-channel protection (flat soak, percent
  reduction, penetration threshold). Coverage rolls model gaps. Each piece has its
  own durability. Layering (padding under mail under plate) is a later extension of
  the same coverage mechanism.
- **Dismemberment is thresholded, not a coin flip.** A part becomes crippled or
  severed when accumulated part damage crosses authored thresholds, modified by
  damage channel (edged damage severs, blunt cripples) and critical margin. Aiming
  at a part shifts probability of landing there, not the consequences. This keeps
  the vision's "a death should be explainable" intact while still letting a
  called shot at a joint matter.

### 4.5 The hit pipeline

A resolved attack on one target is an ordered list of pure **stages**, each reading
and extending a `HitContext` and each emitting a breakdown record when tracing:

1. **Target selection**: Selector → concrete targets (AoE expands here).
2. **Aim**: choose the hit part from weights and any called-shot bias.
3. **Defense ladder**: evade → parry/block (needs an eligible weapon or shield and
   an available reaction) → graze / hit / critical by margin. Margin of success
   (accuracy − defense + a narrow roll) is an integer; outcomes are degrees, not
   just hit or miss.
4. **Damage packet**: one or more `(channel, amount)` pairs plus tags such as
   `pierces-armor`.
5. **Mitigation**: armor at the part, body resistance, status modifiers, per channel.
6. **Application**: part damage and global health, wounds, severing, capacity
   recomputation.
7. **Reactions**: on-hit and on-wound triggers, momentum and morale updates, status
   application chances.

Stages are ordinary functions registered in a fixed order in code; what they do is
parameterised by content. Adding a stage never reorders or re-seeds the others.

### 4.6 Abilities and effects

```
Ability {
  id, tags, name_key
  costs:       [(Gauge, amount)]
  timing:      windup, impact offsets, recovery   // permille speed scaling applies
  requires:    Predicate                          // loadout, body, status, gauge
  selector:    who and where (single, row, lane, cone, line, chain, all, self)
  effects:     [Effect]                           // applied per target
  telegraph:   [(tick offset, Cue)]               // what observers can perceive
  interrupt:   what cancels it and what it refunds
}
Effect = Damage(packet) | Heal | GaugeDelta | ApplyStatus | RemoveStatus
       | Wound(part) | Sever(part) | ShiftTime(delay/advance) | Move
       | Summon | Reveal(knowledge) | Trigger(ability)
       | If(predicate, then, else) | Repeat(n, effect)
```

- A weapon family grants default abilities (the basic attack set). Sword skills,
  spells, thrown-item behaviours, potion use and boss patterns are all abilities.
- Consumables and throwables are items that **grant an ability** when used. A
  potion is not special: it is an ability with a Heal effect and a short timing.
- Trigger chains carry a causal depth and a hard cap; the trigger graph is checked
  for static cycles at compile time.

### 4.7 Gauges, statuses, and the "psychology" mechanics

- **Gauge** (generic): range, start, regeneration or decay (flat, percent or curve),
  visibility, and **thresholds** that apply statuses. Health, stamina, mana, rage,
  morale and momentum are all gauges.
  - *Momentum*: grows on successful hits, decays on a miss or on taking a hit;
    feeds accuracy through a curve.
  - *Rage*: grows when hurt or when an ally falls; a high threshold applies a
    berserk status (damage up, defense down, doctrine overridden).
  - *Morale*: individual gauge plus a side-level cohesion value derived from living
    allies; crossing a threshold forces a rout or flee stance.
- **Status**: tags, stacking rule (refresh, add, replace, independent, with caps),
  duration, stat modifiers, a period with effects (poison, burn, bleed), and
  **triggers** (on apply, expire, tick, hit taken, hit dealt, part lost, kill, ally
  down, gauge threshold). Immunity and diminishing returns are data on tags.
- Stun is a status that cancels or delays queued occurrences, not a special turn
  rule.

### 4.8 Space (**Decision needed**)

Recommended: abstract **range bands and lanes** (for example front / mid / back ×
lanes). Weapons and abilities have reach; moving between bands costs ticks; AoE and
chain shapes are defined over bands and lanes; flanking comes from engagement
counts. This is cheap, readable in a log, and gives frontline, ranged and AoE real
meaning. The `Selector` abstraction hides the geometry so a grid could replace it
later. Alternatives: no space at all (simplest, loses AoE and ranged identity) or a
true grid (rich, but heavy for 100 autonomous agents and hard to narrate).

### 4.9 Predicates and quantities

A closed, serializable vocabulary used by requirements, conditional effects,
triggers and doctrine:

```
Quantity  = Const | Stat(s) | Gauge(g) | GaugeShare(g) | StatusStacks(s)
          | PartCondition(p) | Capacity(c) | Count(selector) | TimeSince(event)
Predicate = Cmp(Quantity, op, Quantity) | HasTag(t) | Not | And | Or | Known(fact)
```

Compile-time validation checks types and references. There is no string registry and
no scripting language (consistent with D8).

### 4.10 Perception and knowledge

The decision layer never receives truth. The engine builds a `BattleView` per
decision from a `perception` module:

- own state in full;
- allies' state at the precision the viewer's perception allows (health bands, not
  exact values);
- enemies' *observable* state: visible equipment and injuries, the cue of an action
  in progress, estimated health by band;
- known patterns: `Setup` carries a **briefing** of what each combatant believes
  (boss patterns, weaknesses), possibly wrong. Recognising a cue early grants a
  reaction advantage, and a wrong belief produces a wrong reaction.
- discoveries made in the fight leave in `Outcome.learned` for the world to turn into
  beliefs.

This is how the project's "knowledge kills" theme reaches the fight itself.

### 4.11 Decisions

```
trait Decider { fn choose(&mut self, view: &BattleView) -> Choice }
Choice = Ability + target selection + aim + optional stance change | Wait | Flee
```

- **Doctrine** (content): utility scoring over candidate `(ability, target)` pairs
  using the predicate / quantity vocabulary, plus role, preferred range, retreat and
  potion thresholds, and morale behavior. Monster doctrines and player doctrines are
  the same type. A player's doctrine is derived from traits, spec and the existing
  `Policy` (which generalises `potion_below` and `retreat_below`).
- **Humans** answer through the same `Choice`. The engine is a resumable state
  machine: `advance() -> Need(ChoiceRequest) | Done(Outcome)` with
  `submit(Choice)`, plus a `run_to_end(deciders)` convenience used by the world.
  The input log of choices is the replay.
- Candidate generation is bounded (structural cap), and ties end in ascending ID.

### 4.12 Builds and progression

A `Build` is compact: attribute allocations, picked spec nodes, ability slots,
per-family proficiencies. Points are earned by the world's level rules; **how an
agent spends them** is a life-simulation decision driven by career and traits, which
is what gives players distinct fighting identities. Weapon-family proficiency grows
with use and gates sword skills. Specs unlock abilities and passive modifiers.
Per-player build state needs a size note in the memory budget when integrated.

## 5. Determinism, recording, verification

- Integer math only; the float lint extends to `a2-battle`. Collections are `Vec` or
  `BTreeMap`; every tie ends in ascending ID.
- **RNG tags** (append-only) are keyed by `(battle seed, tag, actor, actor's action
  counter)` so each decision's draws are independent of other actors and stages.
- Two outputs: the **Log** (always produced: typed events with ids, tick and causal
  parent, compact enough to retain) and the **Trace** (optional stage breakdowns:
  modifier provenance, rolls with their stream keys, thresholds). The trace is what
  the viewer's "show the calculation" reads.
- Routine fights run with the trace off. Same outcome, lower cost.
- **No pinned golden hashes.** Verification is structural:
  - native-twice and wasm32-wasip1 equality for a list of battle scenarios, added as
    determinism cases next to the world seeds in the existing check;
  - property tests: health and gauge bounds, conservation of consumables, monotone
    time, causal log is acyclic, trace-off equals trace-on, permuting input order
    with fixed IDs does not change the result, mid-battle snapshot and resume is
    identical;
  - fuzzing random loadouts and bodies for panics, stalls and invariant violations;
  - Monte Carlo balance sweeps in `battlelab` (win rate, time to kill, injury and
    death distributions by matchup) judged by distribution, not a stored value.

## 6. Content and authoring

Content lives in `content/battle/` with its own compile target, ids and fingerprint,
separate from the world pack until the bridge exists. Planned tables: damage
channels, attributes, gauges, body plans and parts, armor and weapon families,
equipment, abilities, effects (inline), statuses, doctrines, builds / specs, and
phrasebooks (in the text crate's own content).

Authoring burden is the largest practical risk, so the format has **inheritance**
(`extends`) for weapon families, species and roles, and Cardinal grows a **linter**:
trigger cycles, unreachable abilities, abilities nobody can afford, statuses with no
way to apply or remove them, and obvious damage-per-tick outliers.

The existing `strike` content is a stepping stone: it becomes the phrasebook for
narration (verb tiers by damage channel, part and severity) and is then retired from
the world pack.

## 7. The world boundary

The bridge is the only code that knows both worlds.

- **In:** `Setup` is built from `World` truth: stats, equipment with condition,
  build, consumables, party and side, zone and arena, the briefing from beliefs, the
  battle seed derived from `(world seed, episode, encounter index)`.
- **Out:** `Outcome.carryover` per combatant: health, persistent gauges (fatigue,
  partial mana), **injuries** (part, kind, permanence), lasting statuses, durability
  per equipment piece, consumables spent, proficiency gains, learned facts.
  Contribution accounting (damage shares, assists, last hit) feeds XP, danger and
  envy rules. Loot and XP stay world-side.
- Player state gains persistent injuries and a build. Healing rules (rest mends
  wounds; crippling needs treatment or time; severing is permanent unless content
  provides regeneration or prosthetics) are content, and chronicle events are
  recorded for the lasting ones so biographies can use them. **Decision needed**
  (see §9).
- Existing agent policies keep working through the doctrine mapping. The existing
  episode semantics (atomic, resolved at completion) hold for simulated players. A
  human encounter uses the pause API.
- `BattleRecord` / `BattleStep` and the world's combat metrics are replaced. The
  report's battle sheet is rewritten to read the new `Log` and `Trace`, which makes
  the report independent of combat rules.

## 8. Milestones

Each milestone ends with its own determinism cases and balance sweep, and none moves
the world simulation until M7.

| # | Milestone | Proves |
|---|---|---|
| M0 | Crate, pack format, ids, RNG tags, timeline, one-on-one melee with hit / dodge, Log and Trace, `battlelab duel`, determinism case | The skeleton, tooling and verification loop |
| M1 | Anatomy and armor: body plans, parts, coverage, wounds, severing, capacities | Injury consequences emerging from anatomy |
| M2 | Abilities, effects, gauges, statuses with triggers, weapon families, moves with windup and recovery | The primitive set composes |
| M3 | Groups, range bands and lanes, AoE, perception, telegraphs, doctrine AI, boss phases | Real fights with readable enemy behavior |
| M4 | Builds and progression, consumables, thrown items, potions, magic | Distinct fighting identities |
| M5 | Morale, rage, momentum thresholds, rout and flee | The psychology layer through gauges only |
| M6 | Phrasebook narration and the new battle viewer | Logs that read like stories |
| M7 | World bridge: replace `sim::combat`, rewrite Floor 1 content, calibrate XP and danger with `worldlab batch`, persistent injuries, chronicle events | Integration |

M0 through M2 give a vertical slice that is already interesting, so the owner can
judge the feel before the expensive layers.

## 9. Risks and design tensions

1. **Variance versus explainability.** The vision wants outcomes decided by
   preparation and knowledge. Hit location, crits and dismemberment add randomness.
   Mitigation: narrow rolls, degrees of success, thresholded injuries, telegraphs.
   **Decision needed:** how much randomness is acceptable at the extremes (a lucky
   crit killing a veteran).
2. **Permanence versus population.** Permanent dismemberment across 100 agents
   changes careers, the economy and the population's fighting strength. It needs
   treatment, prosthetics or careers that route around injury, or the population
   decays. **Decision needed.**
3. **Authoring burden.** Every monster needs a body plan and abilities; every weapon
   a family. Inheritance, templates and a linter are planned; generated variation
   may be needed.
4. **Decision cost.** Utility AI over many candidates for hundreds of fights. Bounded
   candidate sets, routine-fight fast paths, and the trace-off mode keep cost in
   check. Measure early in `battlelab bench`.
5. **Rule explosion.** The cure is the primitive set (§4); anything that cannot be
   expressed in it is a signal to extend the primitives, not to add a special case.
6. **Calibration.** The whole economy (XP, danger shares, loot, durability) was tuned
   against the abstract resolver. M7 includes a full rebalance, judged by multi-seed
   comparison.

## 10. Decisions needed from the owner

1. **Space model** (§4.8): range bands and lanes (recommended), none, or a grid.
2. **Injury permanence** (§4.4, §7): which lasting injuries exist, and what
   treatment, prosthetics or regeneration the economy offers.
3. **Randomness budget** (§9.1): how swingy extremes may be.
4. **Decision depth for simulated players:** full per-action utility decisions
   (recommended, richest), or a pre-fight plan executed by the engine (cheaper,
   less expressive).
5. **Human interaction:** pause-per-decision only for the human's own fights, or
   also for the human's party (and who commands them).
6. **Magic:** spell schools and a mana economy in Aincrad's setting, or sword-skill
   style techniques only for the first floor.
7. **First vertical slice contents:** which of M1's anatomy and M2's moves go first.

## 11. Parking lot

External research and brainstormed mechanics are folded in here, then triaged into
the sections above. Each entry should name its source, what it adds, and whether it
maps to an existing primitive or needs a new one.

-
