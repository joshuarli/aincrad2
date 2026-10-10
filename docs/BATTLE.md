# Battle system

How the battle engine works, what it is built from, how it is checked and how to tune it.
Every fight in the game, every world encounter and the floor boss included, is resolved by
a deterministic, event-driven engine whose logs read as stories. The engine knows nothing
of the world: everything it needs arrives in a `Setup`, and everything it produces leaves
in an `Outcome` (a typed event log, per-combatant carryover and the facts the world
should keep). The document folds in a broad survey of RPG, tactics, roguelike, action and
tabletop combat; Appendix A records what was adopted, adapted or rejected, and why.

What is calibrated is judged afresh by the checks of §10 (`battlelab check`, `sweep`,
`tournament`) and by world batches; no measurement is kept here. How to add a weapon, creature, status, doctrine,
phrase or story shape is in [battle/AUTHORING.md](battle/AUTHORING.md); its examples are
compiled by a test.

The sections: goals and principles (§1, §2), the crates (§3), the model of a fight
(§4), narration (§5), what a fight leaves behind (§6), determinism and recording (§7),
content and authoring (§8), the boundary with the world (§9), how the system is checked
and tuned (§10), the decisions behind the design (§11), risks (§12). Appendices: the
research ledger (A), what is not built (B), the engine contracts (C), the scenario
format (D) and the content grammar (E).

## 1. Goals

1. **Depth.** Anatomy and per-part armor, dismemberment, hit location, moves with
   commitment windows, spells, thrown items, potions, statuses, critical openings,
   builds, tick-based speed, resources, morale, rage, momentum, area of effect.
2. **Legibility.** Every outcome is explainable from recorded facts: a causal event
   chain back to stats, margins and decisions.
3. **Orthogonality.** A small closed set of primitives that compose. New mechanics
   are content, not engine code.
4. **Stories.** The battle log is raw material for narration, biographies and
   story detection. Narration is built on the existing storylet machinery so logs
   read as events happening to *these* people, not as a damage ledger (§5).
5. **Independence.** The engine is developed, balanced and verified without the
   world simulation. Changing combat never forces changes to unrelated machinery.
6. **Same rules for everyone.** Simulated players, the human and monsters share
   action, effect and decision types. No protagonist exceptions.

Non-goals: real-time input, free 2D movement, animation, tile-grid tactics.

## 2. Principles

- **Pure core.** `resolve(pack, setup, deciders) -> outcome`. The engine never sees
  `World`; everything in arrives in `Setup`, everything out leaves in `Outcome`.
- **One engine, two execution modes.** A "fast" run (no trace, minimal log) and a
  "full" run (trace and complete log) are the same semantic engine. They are tested
  for identical terminal state. There is never a cheaper second combat formula.
- **Decision and resolution are separate.** A combatant decides from a perception
  limited `CombatView` and returns an `ActionIntent`; the engine validates against
  truth and resolves.
- **Events are the truth; everything else reads them.** State is a reduction of
  typed semantic events. Narration, biographies, tracing and replay all consume the
  same events. The engine never emits prose or chooses adjectives.
- **Declarative content, closed vocabulary.** Authored data composes a fixed set of
  primitives and a closed set of typed predicates and quantities. No scripting
  language, no string function registry, no arbitrary loops (consistent with D8).
- **Outcomes come from margins, not percentiles.** Degrees of success from integer
  margins; randomness is small, bounded, named, and only matters near boundaries.
  A death must be explainable.
- **Consequences are anatomical.** Injuries change capacities (grip, mobility,
  vision, balance, breath), and capacities change what is possible. Nothing is a
  cosmetic debuff.
- **Knowledge is a mechanic.** Beliefs carry confidence and provenance. Wrong
  beliefs get people killed. Telegraphs only matter if someone can perceive and
  act on them.
- **Recording never changes outcomes; narration never changes rules.**
- **Integer only; keyed randomness.** No floats. One canonical rounding rule. Every
  draw comes from a stream keyed by what is being decided.

## 3. System map

```
content (rules/battle, arsenal, floors) ──cardinal──▶ BattlePack (ids, fingerprint, battle.ids.lock)
content (rules/text, arsenal, floors)   ──cardinal──▶ NarrationPack (phrasebook, battle storylets)

 Setup ───────────────────┐
 (combatants, loadouts,   │      ┌───────────────┐  CombatView   ┌─────────────┐
  builds, briefings,      ├─────▶│  a2-battle    │◀─────────────▶│  deciders   │
  sides + objectives,     │      │  engine (pure)│  ActionIntent │ doctrine AI,│
  arena, battle seed)     │      └──────┬────────┘               │ human, test │
                          │             │                        └─────────────┘
                          │             ▼
                          │   Outcome { result, per-combatant carryover,
                          │             rule-level social events, contribution
                          │             accounting, learned facts,
                          │             Log (typed events, causal links),
                          │             Trace (optional breakdowns) }
                          │             │
   Dossier (names, pronouns,│            ├─▶ a2-battle-text: Beats → Prose
   relationships, item      │            ├─▶ battlelab: scenarios, sweeps, explain
   provenance, history) ───▶│            └─▶ report / analysis: viewer, biographies
                            │
        world bridge (a2_sim::bridge): builds Setup + Dossier from World, applies Outcome
```

| Crate | Role | Depends on |
|---|---|---|
| `a2-battle` | Pack types, engine, rules, decision interface, doctrine AI | `a2-base`, `serde`, `postcard`, `blake3` |
| `a2-battle-text` | Phrasebook, battle storylets, beat composer, prose realization, HTML sheet fragments | `a2-battle` |
| `a2-battlelab` (binary `battlelab`) | CLI: scenarios, sweeps, explain, narrate, tournaments, bench, the `check` suites | the two above, `a2-cardinal` |
| `a2-cardinal` | Compiles the battle, narration and scenario packs from KDL, lints them and checks the world bridge | `a2-battle`, `a2-battle-text` |
| world bridge | `a2_sim::bridge` (with `combat.rs` and `boss.rs`): the only code that knows both sides | `a2-battle`, `a2-battle-text` |

Engine modules (`crates/battle/src`): `pack` (compiled content types), `ids`, `num` (the
rounding rule and RNG streams), `expr` (quantities and predicates), `stats`, `anatomy`,
`space`, `state`, `statuses`, `effects`, `pipeline`, `perception`, `knowledge`, `decide`
and `engine`, with `setup` and `record` for what enters and what leaves, and `scenario` for
fixtures. The text crate may use strings and the engine may not (names are IDs and keys).

## 4. Core model

### 4.1 Time: an event-driven phased timeline

Time is integer **ticks**. The scheduler is a deterministic priority queue of
occurrences ordered by `(tick, phase priority, source id, event id)` so ties always
end in ascending ID. It never steps empty ticks; cost scales with events.

- **ActionSource.** Anything that acts on its own clock: each actor, plus each
  independently acting part of a large body (a boss's two heads, a tail). Each
  source has `ready_at` and an effective speed. A technique belongs to the clock of
  the part that carries its gear: a tail's sweep is chosen on the tail's moments and
  by nothing else, and is gone when the tail is.
- **Phased actions.** Every action has **startup → resolve (optionally an active
  interval) → recovery**. Startup is the vulnerable, telegraphed, interruptible
  window; recovery is the punish window. The actor is committed until recovery ends.
  Heavy weapons, big spells and sword skills differ in their phase lengths, not in
  special rules.
- **One rounding rule.** `scaled(ticks, rate_permille) = ceil_div(ticks × 1000,
  rate)`. Haste, slow, encumbrance, injuries and stamina debt all adjust a rate.
  Faster actors simply become ready more often: multiple actions per slower turn is
  emergent.
- **Speed discipline.** Effective action rate is clamped to roughly **0.7×–1.4×**
  for ordinary actors, recovery has a floor, and exceptional effects may briefly
  leave the band. More speed multiplies damage, control, healing and resource
  generation at once, so it is the most dangerous stat.
- **Stamina debt.** Overspending stamina does not just forbid actions; it lengthens
  recovery (the resource and the timeline are one system).
- **Time manipulation.** Delay and advance move a target's queued occurrence. Stun
  and stagger cancel or push back occurrences. All are queue edits.
- **Reactions.** A reaction is an ability with a trigger subscription (an enemy
  leaves reach, a spell begins, an ally is struck, a projectile enters the guard
  arc). Guard, parry, intercept, counter and opportunity attacks are reactions.
  Reactions cost resources and ready time like any action and have a **bounded
  depth**.
- **Readied actions.** An actor can spend tempo to subscribe an action to a future
  trigger (overwatch, brace against a charge).
- **Simultaneity.** Occurrences at the same tick are processed in a fixed phase
  order, with mutual kills allowed. Ordering within a tick is specified, not
  incidental.
- **Tempo credits (optional).** Exploiting a weakness or a precise opening can grant a
  nominated ally an immediate follow-up. Expressed as a transferable credit that
  schedules an early `Decide`, not as a separate turn system. The `tempo` effect exists
  behind the rules flag `tempo-credits` and refuses its own actor as a target: a credit
  that hands the caller their own next decision early is a free action.
- **Cooldowns, charges, once-per-battle moves** are per-ability counters and gauges.
- **Structural limits** (max events, max ticks) end a stuck fight as a recorded
  stalemate. They are never tuning knobs.

### 4.2 Combatant

```
Combatant {
  id, side, objective,
  attributes → derived stats          // §4.3
  body: Body                          // §4.4
  defense layers                      // §4.5
  loadout: equipment by slot, ability slots, consumables, coatings
  gauges: vitality, blood, stamina, focus, mana, shock, poise, morale,
          momentum, rage, stress, ...   // §4.8
  statuses, cooldowns, charges
  position: range band, formation slot, engagements   // §4.9
  knowledge: briefing + instance + archetype facts    // §4.10
  doctrine, orders                                    // §4.11
}
```

Summons, pets and adds are ordinary combatants with a lifetime or contract. Large
monsters are one combatant with several ActionSources and a part graph.

### 4.3 Stats and modifiers

A small content-defined set of **attributes** (shipping set: might, agility,
endurance, perception, will, and `experience`) feeds **derived stats** (speed, accuracy, carry
capacity, stamina maximum, bleed resistance, cast stability, ...). Derived stats form
an acyclic dependency graph, checked at compile time. Every stat query goes through
one stack: `base → flat → stage/percent → clamp`, with named stacking categories,
and returns the final value **and its contributing modifiers** for the trace.
Stackable combat modifiers (accuracy, evasion, damage dealt and taken) are
**categorical stages** with clamps, not free percentages, so AI can reason about
them and logs can explain them.

A world level maps to the sixth attribute, `experience`: a new player has one point,
and each later level adds four points through the authored `bridge`. Monster
declarations normally use the same mapping from their world level. An explicit
creature declaration can override that baseline for a stated mechanical constraint:
the Quarry Seam Mason authors combat experience 18 so a disabled mason remains
hittable by the level-six reference. Compilation preserves that authored value.
Accuracy, evasion, power,
toughness, frame and fleetness each take a term from it, and nobody has any unless a
setup says so. Five body attributes could not carry the weight levels need (at ten points
apiece a level's worth of agility moves the action rate by a tenth), and one attribute
that only the bridge and Floor 1 content use leaves the duel calibration where it was.

### 4.4 Anatomy

- A **body plan** (content) is a graph of **parts**. Each has a hit weight, an
  integrity share, tags (`vital`, `limb`, `head`, `weapon-hand`, `locomotion`,
  `sense`), attachment points for equipment, a severability flag, and the
  **capacities** it contributes (grip, mobility, vision, balance, breath, casting).
  Not a tissue simulation: parts plus categorical wounds.
- **Part state**: integrity and a condition ladder (`sound → wounded → crippled →
  severed/destroyed`) plus attached **wounds**.
- **Wounds are categorical**, generated from damage channel, penetration depth, part
  tags and margin: `bruise`, `deep-cut` (opens `bleed`), `fracture`, `tendon-damage`,
  `nerve-damage` (rare), `crush`, `burn` and their kin. A wound has a severity, a function
  penalty, a healing profile and a permanence flag. Equally valid variants are selected
  by a named stream only when several remain. The shipped table has twenty wounds graded
  by depth: shallow ones clot and mend; middling ones (`gash`, `torn-flesh`, `sprain`,
  severity 2) matter for days at a cost in vitality that does not kill; and a few
  permanent ones at modest depth and low weight (`lost-finger`, `ruined-knee`,
  `lost-eye`) are the lasting injuries a person can carry away from Floor 1. Without
  wounds between a scratch and a maiming, one serious enough to count needed a blow of a
  tenth of someone's vitality, so injuries and deaths rose together.
- **Capacities drive everything.** A two-handed weapon needs two working hands; a lost leg
  cuts mobility, which lowers speed, evasion and engagement options; an eye lowers
  accuracy; a destroyed head part removes casting. Requirements on abilities and
  equipment are predicates over capacities.
- **Vitality coexists with part integrity.** Parts decide function and injury;
  vitality is systemic survivability and shock. Death comes from a vital part failing
  or from vitality collapse.
- **Blood and shock.** Deep wounds drain a blood gauge over time (the bleed clock).
  Pain and trauma fill a shock gauge; crossing thresholds causes stagger, collapse
  or unconsciousness. A technically survivable wound can end a fight.
- **Downed before dead.** Blood loss and unconsciousness leave a recorded rescue
  window; stabilization halts decline without restoring fighting condition.
- **Dismemberment is thresholded.** A part becomes crippled or severed when
  accumulated part damage crosses authored thresholds, modified by channel (edged
  severs, blunt cripples) and margin. Aiming raises the chance of *landing* on a part
  but never changes its consequences. Boss and large-monster parts break the same way
  and change the monster's available attacks and drops.
- **Equipment is attached to anatomy.** Straps and mounts can be damaged (a burned
  strap detaches a plate). A severed part drops what it held. A prosthetic is an
  item-backed replacement node with different capacities and durability.

### 4.5 Defense layers and armor

Defense is a list of **layers**, each traced separately so a log can say why an
attack failed:

1. **Avoidance**: dodge / evade (agility, perception, mobility, stance).
2. **Guard**: shield or weapon block, parry (timed, costs stamina or posture), cover.
3. **Armor** per part: pieces occupy slots covering parts with a coverage permille
   and per-channel protection. Coverage gaps are real, and layering (padding, mail,
   plate) reuses the same mechanism.
4. **Barrier**: a transient pool that absorbs damage before anatomy.
5. **Poise / posture**: a separate gauge that hits and blocks drain; crossing the
   threshold opens the target (stagger, deathblow window). Vitality loss slows its
   recovery so both defenses reinforce rather than compete.
6. **Control protection**: a pool or stacking resistance that suppresses stun and
   similar effects until depleted. This is how bosses resist stun-lock without
   categorical immunity.

**Armor interaction has two axes**: how much damage the armor takes (ablation) and how
much passes through as direct penetration. A pick, a mace and a sword therefore do
genuinely different jobs, and armor wears out piece by piece. Damage channels (slash,
pierce, blunt, and a small elemental set) meet per-channel protection, resistance,
absorption (rare reflection) and vulnerability.

**Helpless means helpless.** A toppled, daze-locked, sleeping or paralyzed target skips
avoidance checks entirely.

### 4.6 The hit pipeline

An ordinary attack resolves through a fixed, specification-tested sequence of pure
stages, each of which appends a breakdown record when tracing:

1. Validate intent against truth (requirements, costs, capacities, range).
2. Pay or lock startup costs; emit the telegraph.
3. Schedule resolve; run interrupt checks during startup.
4. Revalidate targets at resolve time (fizzle, redirect or retarget rules).
5. **Aim**: weighted hit location, or a called shot (costs focus and time, harder
   without knowledge, skill or an opening).
6. **Margin ladder**: `margin = attack_score − defense_score (+ bounded named
   perturbation)`. Illustrative bands: far below → miss; slightly below → graze; at or
   above → hit; far above → precision/critical. Advantage and disadvantage are single
   bounded categorical states that cancel.
7. Resolve avoidance and guard (skipped for helpless targets).
8. Resolve armor, barrier and coverage; construct the penetrating damage packet.
9. Apply part and vitality damage; evaluate wound and sever thresholds.
10. Apply poise, shock, bleed and momentum / morale updates.
11. **State-based checks to a fixed point** (death, collapse, dropped items, invalid
    equipment, capacity recomputation).
12. Collect triggers, order them canonically, execute within the depth cap.
13. Schedule recovery.

A **critical** is not a random multiplier. It is a high-margin hit, a vulnerable
location, or a special opening (off-balance, flanked, helpless, known weak point).
Conditions shift the threshold, they do not multiply damage by dice. Every other
action (spell, item, move) uses this same pipeline, skipping or substituting stages.

### 4.7 Abilities and effects

```
Ability {
  id, tags, name_key
  costs:       [(gauge, amount)]
  phases:      startup, resolve (+active), recovery   // rate scaling applies
  requires:    Predicate   // capacities, loadout, statuses, gauges, knowledge
  selector:    who and where (single, row, lane, cone, line, chain, zone, self)
  effects:     [Effect]    // applied per target
  telegraph:   [(tick offset, Cue, specificity)]  // what observers can perceive
  interrupt:   what cancels it; refund policy
  commitment:  what it blocks while active
  intent:      machine-readable features for the decision layer
}
Effect = Damage(packet) | Heal(vitality) | Treat(bleed|fracture|poison|...)
       | Restore/Drain(gauge) | Apply/RemoveStatus | Wound / Sever(part)
       | ShiftTime | Move(band, slot) | Push / Pull | Summon | Reveal(fact)
       | Trigger(ability) | If(predicate, then, else) | Repeat(n)
```

- A weapon family grants default abilities. Sword skills have a recognizable
  pre-motion, an authored committed trajectory, and a vulnerable post-motion; they are
  gated by proficiency, spec and stamina, and exhaustion removes them while basic
  attack and guard remain.
- **Items are abilities.** A potion is an ability: slow to use, interruptible, and it
  restores vitality or stamina but does **not** heal structural injury. Thrown items,
  bombs, smoke, nets, acids, traps, ammunition types and weapon coatings all use the
  same primitives. Switching equipment costs draw/stow time and needs free hands.
- **Treatment is not healing.** Closing a bleed, setting a fracture, stabilizing a
  downed ally, curing poison and restoring vitality are separate effects, which is
  what gives medics and crafters a role.
- **Magic** is tagged abilities with cast time, concentration (a persistent effect
  that subscribes to damage and stagger), mana cost and refund policy. Whether and
  how magic exists in Aincrad is a content decision (§12), not an engine one.
- **Combos** are multi-slot sequences or joint actions requiring several actors to be
  ready within a tolerance; they are unlocked by training and relationship.
- **Chains and loops.** The trigger graph is checked for static cycles at compile
  time; at runtime triggers carry a causal depth and a hard cap.

### 4.8 Gauges, statuses, psychology

- **Gauge**: range, start, regeneration or decay (flat, percent, curve), visibility,
  and **thresholds** that apply statuses. Shipped gauges include vitality, blood,
  stamina (fatigue is its inverse, unified), focus, mana, shock, poise, morale,
  momentum, rage and stress. Heat/overheat is an inverted gauge for implements that
  need it. Persistent gauges (stress, fatigue) carry out of the fight.
- **Momentum**: successful hits, parries and objective gains raise it; a miss, a hit
  taken or inactivity decay it; it feeds accuracy through a curve of modest size.
  Active companions who witness a successful combat deed gain three momentum
  (`tempo-company-momentum`), caused by that deed. The fighter who performed it
  retains the ordinary personal gain. Rallying and phase expectations supply no
  shared momentum.
- **Rage**: builds when hurt or when an ally falls; a high threshold applies a
  berserk status (damage up, defense down, retreat suppressed per doctrine).
- **Morale**: an individual gauge with broken, shaken, steady, heartened and
  exultant rungs. Witnessed deeds lift companions and daunt opponents, with leader
  and run-of-play weights. The principal sides share a signed tide; it changes
  morale drift and choices, never accuracy, damage or speed. First blood acts once
  even in duels. Heartened fighters hold longer and recover one second wind;
  exultant fighters guard a stage worse. Cornered fighters retain shaken nerve.
  Species declare ordinary, undaunted, part-enraged or sentinel nerve.
  Successful combat deeds gain 100 permille of friendly morale lift per other
  active companion sharing the deed, capped at 300 extra permille
  (`tempo-company-deed-share`, `tempo-company-deed-cap`). The doer and eligible
  friendly witnesses count; downed, absent, surprised and unseen fighters do not.
  Enemy morale loss and the tide use their existing weights.
- **Stress** persists after the fight and shifts later behavior through five authored
  levels and keyed break/hold tables. The bridge passes armed levels, odds and opaque
  fight entries; the engine tests crossings on its own stream and reports them once.
  Freezing, flight, berserk and dropped weapons happen during the fight. Deeds,
  rallying, steady words and winning ease stress; explicit strain effects, pressure,
  dreadful creatures and terrible sights raise it. Recorder choice changes none of it.
- **Status**: tags, stacking rule (refresh, add, replace, independent, caps), duration,
  modifiers, a periodic effect, and **triggers** (apply, expire, tick, hit taken, hit
  dealt, part lost, kill, ally down, gauge threshold). Immunity and diminishing returns
  are data on tags. Every named status must change a decision, or it does not exist.
  Control statuses (stun, sleep, root, silence-by-tag, disarm) have resistance and
  post-control immunity. Fear, charm and confusion act on the **decision layer**
  (target preference, risk tolerance, admissible actions), not on the resolver.
- **Environment states** attach to range-band zones, not a tile map (wet, oil, burning,
  smoke, ice). The reaction table is deliberately tiny and depth-capped.

### 4.9 Space: range bands and formations

Decided: **no grid**.

```
range:      engaged | close | far            (a fourth band only if ranged play needs it)
formation:  front | support | rear           (slots with capacity)
facing:     front | flank | rear             (relation, derived from engagements)
engagements: bounded links between actors     (limits who can fight whom)
zones:      optional tags (doorway, ledge, bridge, smoke, oil)
```

- Weapons and abilities have **reach**; moving between bands costs ticks.
- **Engagement** lets a front line exist without taunt magic, and leaving it provokes
  opportunity reactions. **Flight** is a contest: the one leaving and each pursuer are
  compared on a `fleet` stat (agility plus a term from `experience`; the rate when a pack
  binds none), so success falls with every pursuer and a level counts. With action rate
  alone flight was nearly free and under-levelled people walked away from anything.
- **Interception**: a defender can subscribe to attacks on a protected ally and step
  in if timing, reach and posture allow. Front-line integrity (protection for the rear)
  is derived from active protectors, not a magic meter.
- **Selectors** define lines, cones, chains, rows and zones over this topology, so AoE
  and friendly fire are real. **Forced movement and collision** work across bands and
  slots.
- Spectacular terrain stories (a doorway, a ledge, a bridge) come from authored zone
  features, not a coordinate system. A bespoke encounter topology for a specific boss
  would not tax every tavern brawl (Appendix B).

### 4.10 Perception and knowledge

Decisions consume a `CombatView`, never truth. It contains:

```
CombatView {
  self_exact_state,
  perceived_allies[]  (health and injury at the viewer's precision),
  perceived_enemies[] (observable equipment, injuries, stance, estimated bands),
  observed_intents[]  (telegraphs at the granularity the viewer can perceive),
  known_environment[],
  recalled_facts[],
  watched_patterns[]  (what the viewer has seen each opponent do),
  legal[]             (what it may choose now, bounded)
}
```

It never contains hidden HP, unobserved cooldowns, true resistances, boss state-machine
state, unseen enemies, true intentions or any RNG state.

- **Telegraphs have quality**: observability, required perception or knowledge, and
  specificity ("raising a weapon" → "overhead attack" → "Skullsplitter, resolves in 22
  ticks"). The same cue gives a veteran an early, specific reading and a novice a vague
  one. An intent observation is a different event from the action's start. One
  mechanism sets how specifically a blow is read: perception, knowing the technique's
  look and having watched the same opponent do it before all add to the same reading,
  against the same thresholds.
- **KnowledgeFact** `(key, subject, value, confidence, provenance, last_confirmed)`.
  An ordinary combatant carries **48** combat facts, the least valuable (salience ×
  confidence, recency breaking ties) evicted when memory is full. Specialists (scouts)
  may have larger capacity as a capability. Seeing for oneself overrides hearsay; rumors
  copy a fact with reduced confidence and altered provenance.
- **Two memories**: a tiny *instance* memory (this wolf favors its left) and durable
  *archetype* knowledge (wolves flank, ogres have long leap recovery), so fighting ten
  kobolds teaches something transferable.
- **Pattern memory and conditioning**: each watcher keeps the last eight (opponent,
  technique) pairs it saw finished, with a count. A repeated technique is read
  `pattern-read` points better per watching, up to `pattern-cap` watchings, through the
  same thresholds perception and signature knowledge use. There is no separate
  counter-priority number: the better reading makes a habit counterable by anything a
  doctrine already does with a timed blow (dodge, parry, interrupt), without a rule that
  exists only for conditioning. A use counts as countered when it is missed or only
  grazed; a dodge that turns a clean cut into a graze is the counter working. This is how
  a party genuinely learns a boss.
- **Briefings** enter `Setup` from the world's beliefs, possibly wrong. A wrong
  briefing produces a wrong action and costs tempo or a life. Discoveries leave in
  `Outcome.learned` for the world to turn into beliefs.
- **The eyes overrule the word.** A fact definition may name one it `contradicts`
  (nothing both resists and is weak to the same thing). A combatant who becomes sure
  of one by observation drops the other if it was held on someone's word, and the
  `FactLearned` event names what it `overturned`. Two values of one fact about one
  subject exclude each other the same way. The shipped pair is `weak-to` and `resists`
  (a channel each): a party told a shelled creature is weak to a point spends its first
  shards on the shell, sees them stop and replaces the briefing by sight. (The shell
  makes the correction observable; elemental channels in the test layer pass through
  armor in part, so a resistance to fire could not be seen being shrugged off.)
- **Feints** are ordinary abilities that show a skill's first cue and resolve before
  the skill would: whoever has set a stance against the cue is caught set. They need
  no rule of their own; what makes them work is an opponent who has learned to answer
  early (`expects`).
- **Reading is per clock and per person covered.** A body that acts in two places at
  once is read in two places at once, and a blow that sweeps an area is coming at
  everyone it covers, not only at whoever it was pointed at.
- **Look-alikes.** A cue shared by two techniques is read as the one the watcher is
  sure of. Someone who knows only the wrong one times the blow for the wrong moment
  and keeps that timing until a later cue shows otherwise; that is how a stale
  briefing does harm without any rule of its own. Knowing a technique is being able to
  time it, and the world's old story of a floor boss is exactly such a look-alike (§9).
- **A timing is worth something in the pipeline.** A watcher who has had a blow timed
  to within `read-slack` ticks of when it lands gains `read-evasion` against it; one
  who had it timed for some other moment loses `misread-evasion`. Either applies only
  to a timing held for at least `read-lead` ticks: a quick cut read as it arrives is
  not a warning.
- Expert knowledge stays qualitative but precise ("very resistant", "about 20 ticks of
  recovery", "left knee unarmored"), never raw numbers.

### 4.11 Decisions, doctrine, objectives

```
trait Decider { fn choose(&mut self, view: &CombatView) -> ActionIntent }
ActionIntent = ability + target selection + aim + stance   // wait, flee and surrender are abilities
```

- **Doctrine** (content) has two layers: **ordered gambit-style rules** (condition,
  target selector, action; the first actionable rule wins; predictable and debuggable)
  and a **utility fallback** that scores a bounded candidate set of `(ability, target)`
  pairs from the ability's `intent` features and the actor's traits and risk weights.
  When a doctrine's preference between two targets is a tie, it takes the one fewer
  allies are already locked with, and only then the lower id: without that, monsters
  nobody had hurt all chose the lowest-numbered party member, who left every raid hurt.
  Species doctrines encode flanking, protecting young, retreating at injury, pack focus
  and scavenging. Boss doctrines add phases and exposure windows as data.
- **Orders**: a leader issues *intent* ("hold rear", "focus the horn", "retreat at half
  strength") that modifies allies' utilities; it never puppeteers. Role switching is a
  doctrine swap, not a job change. An order to go for a part is the one order that
  overrides a doctrine's own aim: whoever has it places their blow there when the
  target has such a part, taking a technique that can be aimed in place of one that
  cannot when both would be used on the same target.
- **Objectives** are per side, not just "kill all": kill, incapacitate, rout,
  surrender, escape, protect, capture, seize an objective, break a part, survive until
  reinforcement, stall. Surrender and prisoner-taking are real outcomes (incapacitated
  or surrendered actors remain entities after the fight).
- **Humans** answer through the same `ActionIntent`. The engine is a resumable state
  machine: `advance() -> Need(ChoiceRequest) | Done(Outcome)` and `submit(intent)`,
  plus `run(deciders)` used for simulated fights. The log of submitted intents
  plus the seed is the replay. The human is never stripped of command involuntarily;
  fear and shock constrain what is *possible* and how well, not who decides.
- Candidate generation has a structural cap; ties end in ascending ID.

### 4.12 Builds and progression

A `Build` is compact: attribute allocation, picked spec nodes, ability slots,
per-family proficiencies. Principles:

- **Horizontal growth.** Late progression adds options and specialization, not
  unbounded stat inflation. A weeks-long single-floor life cannot afford geometric
  growth.
- **Proficiency by use** is per weapon family and grows by use, slowly and less the more
  is known. It gates the techniques that ask for it (sword skills) and is a quantity
  doctrines read. It is meant to buy tempo (shorter startup and recovery, cheaper
  stamina) rather than damage; that effect is not built (Appendix B).
- **Every spec node changes behavior** (adds an action, changes a rule, creates a
  trigger). No flat "+2%" nodes. An **opportunity-cost linter** flags nodes dominated
  on every axis.
- **Gear-defined builds**: equipment grants abilities and passives; affixes are few and
  qualitatively distinct; unique items may add one trigger hook; no arbitrary set
  bonuses (only diegetic sets).
- **Respec has friction** (training, mentors, lost proficiency, time).
- Points are earned by the world's rules; **how an agent spends them** is a
  life-simulation decision driven by career and traits, which is what gives each
  player a distinct fighting identity.

As built, a held spec node has a level from 1 to the node's `levels`; it grants abilities
(through the carried weapon of the `family` it asks for, when it asks), stat modifiers
(one marked `per-stack` counts once a level) and `tune` lines, which change the holder's
own use of the techniques carrying a tag: `accuracy`, `power`, `startup` of a blow,
`guard`, `evasion` and `toll` (the price of a held guard) while a defense is held, under
an optional `when`, once or `per-level`. The shipped nodes are the eight knacks
(`content/rules/battle/knacks.kdl`), all tunes. A person in the world is still their
weapon-family proficiencies: the world hands no node out yet.

### 4.13 Ultimates and a technique's standing

An **ultimate** is a technique tagged `ultimate`: a weapon's last word, with a long
motion before it and a long freeze after. It has no rule of its own in the engine; what
makes it one is how the ordinary fields of an ability gate it. Each of the fourteen
weapon types in `content/arsenal/` has exactly one, last in its family, and each is:

- **earned**: `proficiency 900`, which the best fighters of a first-floor world hold about
  when its lord is fought (the ninetieth percentile of the living stood at 862 to 994 over
  four seeds; the skills below it ask at most 880);
- **paid for in the fight**: `cost momentum=12` beside its stamina. Momentum starts at
  nothing, a blow that lands or a guard that holds adds 12, a miss or a blow taken costs
  8 and it fades, so it means two blows landed running;
- **once a fight**: `charges 1`;
- **read and punished**: a startup of 20 to 32 ticks that a stagger breaks, shown from
  its first tick and timed only in its last eight, then a recovery of 38 to 54.

The lord's is the whirl of the long blade (`tsumujiguruma`): his last phase only, two
charges, a cooldown of 120 and tells at 9 and 18 of its 26 ticks, early enough to be timed
by whoever was told the truth about him. The ways of fighting a person (§4.11) reach for
`tag:ultimate` only when their own last blow got through within 30 ticks, an enemy is
busy with a blow or the gap after one, and they keep a share of vitality for the freeze;
four of them only in company.

Compressed exchanges can omit individual basic technique names. Each technique
mention that remains is rendered with its standing.

A technique's **standing** is derived, never listed, by `NarrationPack::standing` from
what the battle pack says of it (Cardinal resolves the four tags into the narration
pack's `ranks`), first match winning:

| Standing | When |
|---|---|
| ultimate | tagged `ultimate` |
| signature | tagged `heavy`, or `charges` set, or a cost in momentum |
| basic | tagged `basic` |
| skill | tagged `skill`, or a `cooldown`, or a `proficiency` |
| basic | anything else: an aimed blow, an answering cut, a guard, a step |

Standing decides how a blow is told and shown. A technique above basic is named in the
sentence of its blow; a basic one is told by its verb, which is then the word that opens
its entry. The report marks every mention of a technique, and the technique's own
entry, with `data-standing`, and the stylesheet sets the four apart by weight, rule and
shape rather than by a colour of their own.

## 5. Narration: battle storylets

The goal is a log that feels alive: it recognizes shapes (a rescue, a last stand, a
learned tell paying off), speaks from a viewpoint, remembers history, varies its
language, and compresses boredom. This is built on the existing storylet machinery
([STORYLETS.md](STORYLETS.md)), with the same three kinds and the same guardrails.

### 5.1 The three storylet kinds, applied to battle

| Kind | Battle meaning | May do | Must never |
|---|---|---|---|
| **observe** | Recognizes a story shape in the finished (or running) battle log and writes a **beat** | feed narration, biographies, worldlab detectors | influence any decision or rule |
| **offer** | An in-fight **speech act**: rally cry, taunt, warning, call-out, surrender plea, order | be an ability tagged `speech`, chosen by doctrine like any action, with real mechanical effects on morale, knowledge, intent | grant powers an ordinary ability could not |
| **event** | **Encounter scripting by the game layer**: boss phase transitions, adds, hazards, enrage | act only through game-layer actors, recorded as authored causes in the log | edit a combatant's beliefs, gauges or equipment directly |

Battle storylets use the world's surface syntax (`anchor on="<battle-event-kind>"`) and
read the **battle Log** as their history, with the same bounded, indexed, typed matching
described in STORYLETS.md §3. They are a separate engine in `a2-battle-text`, because the
world's matcher uses simulation registry functions. Only the `observe` kind is compiled
into the narration pack. The other two kinds exist without a second authoring form, since
a second form for one verb would be a second definition of it: a speech act *is* an
ability (rally, taunt, warning, call-out and order carry the `speech` intent, their
effects are in Appendix E, their phrases are keyed on `speech-act`, and a surrender plea
is the existing `surrender`); and an encounter script *is* a `script` of the setup,
which the bridge builds from a boss's phases (§9) and whose steps the log records as
authored causes.

### 5.2 Layers

```
Log (typed events + causal links)
  │
  ├─ rule-level social events (engine facts that feed the simulation):
  │     AllyRescued, AllyAbandoned, FriendlyFire, MercyShown, Surrendered, ...
  │
  ▼
Observe storylets ── cast roles over the causal graph ──▶ Beats
  │      (rescue, last-stand, disarm-duel, tell-recognized, rout-cascade,
  │       wrong-briefing, ironic-reversal, first-blood, comeback, ...)
  ▼
Composer: select, order, compress, choose viewpoint and tier
  ▼
Realization: phrasebook templates keyed by event/tag/severity/knowledge ──▶ Prose
```

- **Rule facts vs interpretations.** Whether someone was *rescued* or *abandoned* is a
  rule-level fact emitted by the engine because it changes relationships and morale.
  Whether a fight was a *comeback* or an *ironic reversal* is an interpretation by an
  observe storylet. Interpretations never feed back, preserving the existing guardrail
  that observe storylets are write-only.

### 5.3 Beats

A **beat** is the unit of narration: `{ storylet, cast: roles → combatants/parts/items,
evidence: [event ids], span, significance, tags }`. Significance is authored, on a scale
of 0 to 1000: a weight per event kind and per storylet, exactly as chronicle kinds have
significance weights. The weights are chosen for severity, irreversibility (severing,
death), tempo swing, surprise (relative to what the observer knew), social stakes and
rarity.

Example observe storylet, as `content/rules/text/storylets.kdl` writes them:

```kdl
storylet "rescue-interposed" kind="observe" {
    anchor on="intercepted"
    role "rescuer" from="event-actor"
    role "rescued" from="event-target"
    role "threat"  from="event-other"
    require "was-endangered" of="rescued"        // already wounded, downed or nearly spent
    before ticks=60 kind="wound-created" on="rescued" by="threat"
    weight 700
    present "rescue-interposed"
}
```

The vocabulary is closed and defined in one place, `a2_battle_text::storylet`:

- **Role sources** (at most 4 roles): `event-actor`, `event-target`, `event-other` (the
  anchor's own participants; where an event does not name who caused it, the agent is
  found by walking its causal parents to the blow), `ally-of` / `enemy-of` with
  `of="<earlier role>"`, `member-of-winning-side`, `member-of-losing-side`. Side sources
  try at most 16 candidates in ascending actor id; the first full cast wins.
- **Requirements**: `first-of-kind`, `same-side`, `different-side`, `distinct`,
  `trailed` (`a`, `b`, `bands`), `desperate`, `last-standing`, `outnumbered`,
  `out-of-fight`, `side-won`, `side-lost`, `was-endangered`, `survived`, `fell`,
  `degree` (`is=` or `at-least=`, for blows), `tagged` (`of=<role> tag=<tag>`: the role
  is of a species carrying the tag, `boss` for one) and `knew` (`of=<role>`: the role
  was sure of the look of the anchor's technique by then, from a briefing or from earlier
  in the same fight).
- **Temporal predicates** relative to the anchor: `before`, `after`, `within` (with
  `ticks=`, optional for the first two) and `never`, each over `kind="<event kind>"`
  with optional `on=` (whom it happened to), `by=` (who did it), `count=` and
  `where="landed|missed"` on blows. Beyond those: `where=` also takes `timed` (an intent
  observation that told the watcher when the blow would land), `overturning` (a fact
  learned that replaced one held on someone's word) and `broken` (a
  `part-condition-changed` by which a part that worked stopped working); `tagged="<tag>"`
  on any pattern (the event is tagged if the technique it belongs to carries the tag, or
  the status it puts on or lifts does, or the part it happens to; an event's technique is
  the one it names or the one behind its nearest cause, so a stagger belongs to the feint
  that caused it); and `same-technique=#true` on a temporal line (only events of the
  anchor's technique count: `before kind="action-started" by="habit"
  same-technique=#true count=3`).
- **`supersedes "<storylet>"`**: where both read the same anchor about the same people,
  only the superseding storylet is told. Both must anchor on the same event kind. A
  recognized tell replaces the plainer punished telegraph for the same moment, and a
  wrong briefing that lost the fight replaces the plain wrong briefing.

A storylet fires at most once per cast per battle. Its beat is told just after the moment
its anchor belongs to, and `present` keys name phrases whose people are the storylet's
roles. One anchor kind per storylet keeps casting bounded and each definition readable,
so a shape with two ways of happening ships as two storylets (a rescue by interposing or
by tending, a rout after a flight or after a fall, an ironic reversal by maiming or by
disarming, the wrong briefing on the winning and on the losing side). Twenty-three
storylets ship (eighteen in `content/rules/text/storylets.kdl`, five for the lord in
`content/floors/1/boss.kdl`); fixtures that craft a log and check the cast are in
`crates/battlelab/src/storylet_tests.rs`.

### 5.4 Realization and voice

Prose is never stored in a storylet; `present` keys select **phrasebook templates**.

- **Specificity-ranked matching.** A template names the conditions it needs (event
  kind, damage channel, ability tag, part tags, severity band, weapon family, outcome
  degree, observer knowledge level); the most specific match wins, falling back
  gracefully. This is how a slash to the forearm, a slash to the neck and a slash that
  opens a bleed read differently.
- **Severity vocabulary** comes from resulting state, not raw numbers: grazed, cut,
  gashed, pierced, crushed, shattered, severed. Verb choice follows weapon and channel
  (slashed, cleaved, thrust, bashed): a `verbs` table per technique, weapon family or
  channel gives a few words per severity tier and a finisher.
- **Location-aware.** Left or right limb, armor piece, and function ("her sword hand").
- **Knowledge-dependent.** The same event is phrased by the **viewpoint's** knowledge:
  a novice sees "a rapid diagonal cut"; a veteran sees "Horizontal Arc". Technique
  names appear only if the viewpoint knows them. Statuses are narrated as causal
  manifestations ("the shield rim caught him under the jaw; his next swing died before
  it began"), never as "Stun applied".
- **Viewpoint** is a choice: the omniscient chronicler, who knows every name, or a
  participant, who names only the techniques they know. Authored interpretations may
  select knowledge-dependent phrases; ordinary event sentences retain their identity
  while technique labels follow that knowledge.
- **The dossier** is the narration crate's only view of the world: names, pronouns,
  trait tags, relationship tags between combatants, item provenance (maker, history),
  and prior-history tags ("survivor of the Burrow", "the drake that took Mei's arm").
  Pronouns come from the dossier; the default is they/them, never inferred from a
  name. The bridge fills the dossier from `World`; `battlelab` supplies synthetic ones.
  This is what lets a log say "the spear that Keiko forged" and "his old rival" without
  the narration crate knowing the world.
- **Variation without randomness drift.** Phrase choice among equally specific
  candidates rotates deterministically from `(battle seed, beat id, local counter)`. It
  uses its own keyed stream, never the engine's. A wording is also chosen against what
  was just told: not one of the last six wordings, and not a sentence *built* like one of
  the last eight (a sentence's shape is its skeleton, with names, figures and verb masked).
  Only sentences every viewpoint tells feed that memory, so what a viewpoint cannot see
  never changes how the rest is worded; sentences only some viewpoints tell (gauge notes,
  storylets, a private fact) keep a memory of their own. When every fresh wording is used
  up, a must-tell moment repeats one and anything else goes unsaid.
- **Features drive the choice, not the dice.** Phrases condition on who did it, the
  weapon, the technique, the part, how the blow landed and what it left (`blow=`,
  `bleeding=`), how the fight stood (`tide=`, `turn=`, `mutual=`, `ahead=`, the stance a
  fighter is in with `stance=`), who just did what and whether it moved anyone's heart
  (`heartening=`, `unnerving=`), and whether it is the first of its kind. The more
  conditions a phrase names the earlier it is tried; the unconditional phrase is the
  fallback, and a key listed in `BARE_KEYS` (the morale-state notes, among others) has no
  unconditional wording at all, so a moment that no specific phrase fits is left unsaid.
- **Agreement and reference.** A pronoun that two people in the same wording answer to
  says nothing about which is meant, so the name is said instead. Only the people the
  wording names count, not everyone in the moment. A group named together takes a plural
  verb (`{winners} was left standing` reads `Ren, Kaito and Mei were left standing`) and
  a plural possessive (`two great wolves'`). Names, not pronouns, stand for a group of
  creatures; `They` agrees as `themselves`.

### 5.4a Headline

The headline is one sentence from recorded events only: how the fight ended and what it
cost. Its shape comes from how the fight ran (a rout of the side that lost, a fight one
side never lost its footing in, a close one, a flight; a comeback is a win by a side that
had really been behind, by a third of what it finally took), the outcome clause names who
fell (`{the-fallen}`) and who held the field (never someone who ran), and no party is
named that the telling never mentions.

### 5.5 Composition and compression

The play-by-play is the prose of a fight, not its ledger. The sheet's chip ledger beside
each step carries gauges (breath, pain, morale, nerve), so prose never tells that a gauge
moved by itself; it tells a break, a rout, a fall or a rally, which are events. A
beat is told on its own line from `line-threshold` (330 of 1000) up; the weights in
`content/rules/text/settings.kdl` are set so that a hunt is a handful of lines and a boss
fight about a third of what it was.

- **Cause-closed beats.** A moment and what it caused are one beat, so an action's
  begin and resolve are one sentence, and a consequence the blow's wording already told
  (a part crippled, a status left, a death) is not told again.
- **Stretches of fighting.** Blows that decided nothing are told together while the same
  stretch goes on (`RUN_GAP`, `RUN_LENGTH`): "Eight blows went each way between Ren and
  the second kobold, four drawing blood, and Ren landed more." The run's sentence says
  how many landed, how many drew blood, who had the better of it and whether the other
  side could answer at all. A stretch that opened no wound is not a sentence at all. Its
  blows ride in the evidence of the sentence told next, so coverage stays whole.
- **Figures are in the ledger.** Prose carries no per-blow damage: the ledger beside each
  sentence lists what fell in the moments it tells, one entry for each one hurt and
  channel with the number of blows it came to (a venom ticking or a bleed rides with the
  sentence that put it on). A figure is quoted in a sentence only where it is the point:
  the blow that ended a side's leader.
- **Courage is the ledger's too.** A deed the others saw (a telling blow, first blood, a
  part broken, a rescue) is the news of the blow itself, and what it did to the witnesses'
  nerve is a chip. A deed is a sentence of its own only where it decided something: a word
  that rallied someone who had lost heart or shook someone, a turn nobody foretold (told
  once to each person), a companion left to it, the fall of a side's leader. A rout is
  told for the first of its side to break; the others who then ran are told by their
  flights. The tide turning for good is the `the-turn` story, and the first blood the
  `first-blood` story.
- **One fact, one telling.** An interruption, a dropped weapon or a part crippled that a
  story or the blow's own wound already tells is not told again; a minor story is told
  once about each person it is first about; a brief lapse of sight is the stun that caused
  it, and a body is told only for a head or an eye lost, or sight lost or come back.
- **Many at once.** The same state falling on several people is one sentence with up to
  four names and then "and N others". A move that struck several (a sweep) is told whole,
  where its first blow stands, and says who it reached and who got clear.
- **Said once.** A call-out or a taunt repeated by the same side to the same target is
  told the first time; a deed that moves the same people the same way as the sentence
  just before is one change of heart; two moments that come out in the very same words
  are told once.
- **Turns.** The status a boss's phase lays on it, whatever a status weighs, is told: it
  is the turn the fight takes there.
- **Ordering** follows time, but causal links pull a cause beside its effect ("the
  wound, then the blood loss, then the retreat").
- **Callbacks.** Just before the ending a telling may recall one thing known of the
  fight's principal from before it, cited against the dossier (Appendix C.6). A selected
  account of the principal's carried wounds already recalls and cites that history,
  so the telling gives it no duplicate recall that would displace another beat.
- **Participants.** Nothing folded away is added to the evidence of a participant's
  telling: only the telling of the one who sees everything carries events on behalf of
  others.

### 5.6 Promotion to the life simulation

Beats and rule facts are the only things that leave the narration/engine boundary. Rule
facts affect relationships, reputation and morale via the bridge, and become chronicle
events there (a lasting injury, a rescue, a cowardly flight, mercy, a boss kill). Beats
whose storylet weight is at or above `promote-threshold` become lines in the biography of
everyone cast in them, in the narrator's own sentence, in the analysis layer and the
report, from kept fights only. Nothing is written back into the simulation: storylets are
narration content, and writing what they recognize into world state would make the world
hash depend on the phrasebook. Fights that were not kept have no log to read. Most
recalls in a kept fight's telling are of a wound the principal carried in, because most
people in kept fights are hurt before they start and most are fought alone.

### 5.7 Compilation and tooling

Cardinal compiles the phrasebook and battle storylets into a `NarrationPack` with its
own ids and fingerprint. Static checks: every event kind, tag and part referenced
exists; every role is reachable from the anchor (no cross products); templates have all
their holes bound; every engine event kind has at least one fallback template (so no
event is ever silent). `battlelab` adds:

- `narrate` (scenario + seed → prose at a chosen tier and viewpoint);
- `measure` (scenarios + a seed range → how the tellings read: prose rows per fight, the
  share of the commonest sentence skeleton, sentences that only move a gauge, and the
  lint's findings; `--detail` names each finding with the phrase and wording behind it);
- the **narration lint** (`a2_battle_text::lint`), which fails a telling that has a
  pronoun with no one or two people to stand for, a sentence that says again what the one
  before it said of the same people, a sentence that gives a gauge's figures or only
  moves a gauge, an article or reflexive that reads as an error, a headline that names a
  party the telling never mentions or leaves the outcome out, or one sentence shape
  above 15% of a long fight (`narration-reads-well`);
- **coverage**: which events were narrated by which template/storylet, uncovered kinds,
  and templates never selected;
- **repetition and diversity metrics**: n-gram repeats, verb variety, beats per fight;
- **explain-this-line**: the storylet, cast, template and evidence events behind a
  sentence;
- the narration suites of §10, which assert *coverage and structure*, not exact strings,
  so copy edits do not require re-approving anything.

## 6. Persistence and consequences

`Outcome.carryover` per combatant: vitality and blood, persistent gauges (fatigue,
stress, partial mana), **injuries** (part, wound kind, severity, permanence, healing
profile), lasting statuses, durability change **per equipment piece**, consumables and
coatings spent, proficiency gains from use, kills and assists, and learned facts.
Contribution accounting (damage shares, assists, last hit, rescues) feeds XP, danger
and envy rules. Loot and XP remain world-side.

Each carried wound has a monotonic identity scoped to its bearer, so equal wounds on
one part can receive different care without exchanging their histories. Structural
damage also retains its own identity and source alongside categorical wounds. The world
keeps the originating player, boss, encounter monster or environment and the encounter
receipt separately from the battle's current actor roster. Setup assigns opaque origin
keys and associates them with current actors when those sources are present. Bleeding
can therefore retain an absent or dead attacker without crediting whoever occupies
that attacker's former actor slot. Historic battle event IDs never become causal
parents in a new encounter log.

Death receipts use that retained source. A delayed wound from player violence also
keeps its original encounter's authorization and witnesses; a different current
opponent cannot inherit the blame. Existing marking and killing consequences use
the original attack context. A witness learns the historical killer only after seeing
both the original harm and the later death. Synthetic or environmental injuries can
have no player violence authorization receipt.

Reentry preserves remaining blood and the physiological life state of players, bosses
and retained guards. An executed body stays dead even when it had blood remaining;
a downed body stays downed while its rescue window runs. Leaving or surrendering
an encounter permits a living body to enter a new one as active. No blood recovery
is inferred from entering another encounter.

Explicit world rest, convalescence or a healing draught can awaken a living downed
person only when the operation actually increases vitality and the remaining blood,
head function and body controls permit consciousness. Dead bodies remain terminal.
Changing maximum vitality, loading a save or entering a fight cannot awaken anyone.
Awakening consumes the old stabilization window and restores no blood. Native
in-fight gauge healing still requires the separate rousing effect.

Nerve reprieve durations, native absolute deadlines and exported remaining ticks use
`u64` internally. This preserves every exact `u32` world-minute × `u32` tick-rate
product and a native `u32` clock offset without truncating a genuine safety window.
World minutes and controller protocol fields retain their existing `u32` domains;
export rounds the remaining native duration up to whole world minutes. A newly
exported deadline must fit the finite World minute domain; an unrepresentable
deadline fails explicitly instead of silently shortening the reprieve.

Clotting retains elapsed upkeep time across encounters, including elapsed world time.
Skin closure controls the bleeding dimension without setting a fracture. Stabilization
provides a bounded safety window using the packed status duration; its remaining ticks
survive world saves, and elapsed time consumes the window while an open wound can
remain untreated. Detached tissue keeps its injury history without active physiology.

Unique world equipment retains its actual holding or stowed mount and visor state.
Durability follows the item's provenance when equal weapons coexist or a weapon moves
to another hand. Transfers, drops and destruction retire the previous owner's mount;
explicit equipment replacement selects the new item through the ordinary equip verb.

- **Healing is slow and structural.** A wound's healing profile is three authored facts:
  `heal-days`, `needs-treatment` and `permanent`. Rest mends bruises and light wounds;
  a broken bone that nobody sets takes twice its days, and set, its days run from the
  setting; severing is permanent unless a prosthetic is made. A rest taken in bed brings
  mending forward (an hour in bed is worth four of going about) and settles the nerves,
  but does not knit an unset bone. Potions and ordinary healing magic restore vitality,
  not structure. Treating, resting and making a part are three verbs every controller
  shares (`treat`, `rest-to-heal`, `craft-prosthetic`), with their numbers in the bridge
  block. Anyone can treat anyone beside them, themself included: a healer's trade would
  be a career, a skill slot and a market, which nothing on Floor 1 asks for.
- **Injury frequency is a calibration target**, set by simulation, starting from
  roughly **death : severe permanent injury : meaningful temporary injury = 1 : 2–4 :
  15–30**. Too frequent and adventuring stops or injury becomes banal; too rare and
  anatomy is decoration. Read the ratio from a world batch (`worldlab batch`).
- **Prosthetics and the craft economy** close the loop: a severed arm leads to a smith
  and a changed fighting style (a new biography line). A made part stands for the lost
  part and everything below it, gives back only the capacities it was built for (an iron
  hand closes at three fifths of a hand's grip), has no flesh to wound, and can be
  knocked off; `Injury.prosthetic` carries it in and out. In the world it is an item with
  a maker.
- **Equipment wear drives the economy.** Armor and weapons carry per-piece integrity,
  worn by what fights take from them; armor protects until it has nothing left. A
  mending restores a piece to 70% of its full durability plus 30% by the smith's
  proficiency (85% from a shop), never less than it had, and consumes no materials
  (upgrades already consume materials; a second sink on a short repair would need its
  own supply calibration). The piece keeps its last mender and a count, not a full repair
  history: that is what narration cites ("the spear that pierced the boss was mended by
  ...") and what fits the per-item memory budget.
- **Stress** carries across fights on a 0–100 scale with five authored thresholds,
  shifted by steadiness. Armed crossings test immediately; relief below the previous
  rung rearms them. The bridge retains graded marks and the causal strain without
  retesting. Level III increases a person's chosen retreat share, IV restricts raids,
  and V remains broken until relieved. Personal `stress-gain` scales positive combat
  changes before testing, leaving entered stress and relief unscaled. `stress-fade`
  and comfortable rest ease what remains afterward. Wounds keep their independent
  `mending-rate` reader.
- **Reputation and loot rights.** Witnessed rescue, abandonment, cowardice, friendly
  fire and mercy become relationship and reputation updates through rule-level social
  events. A thing of its own that falls in a fight records who did most to win it (a
  share of the side's damage at or above `loot-claim`) and from what; the turn still
  gives it to the next in rotation, the only party doctrine, and when that is someone
  else a `loot-claim` event and a `loot-envy` relation effect follow, so conflict after a
  fight can happen. Stackable drops carry no claim.

## 7. Determinism, recording, verification

- **Numeric policy.** Integer / fixed-point only; the float lint extends to
  `a2-battle`. One canonical rounding rule. Collections are `Vec` or `BTreeMap`; every
  tie ends in ascending ID. Derived-stat and trigger graphs are acyclic at compile time.
- **RNG.** Named streams over `a2_base::rng`, keyed by `(battle seed, tag, actor,
  per-actor action counter)`, with append-only tags (Appendix C.3). A cosmetic or new
  draw can never shift combat.
- **Log and Trace.** Unless the recorder is `Off`, the Log is produced: typed events with
  id, tick, causal parents and the intent / telegraph distinction. Two digests exist:
  `state_digest` (always) and `log_digest` (when a Log exists). The Trace (optional) records modifier
  provenance, margins, stream keys and values, thresholds, and layer-by-layer defense,
  so "why did I die?" is answered from data (`battlelab explain`). A counterfactual death
  audit ("no helmet → skull exposed; slowed → missed the recovery; potion interrupted")
  is not built (Appendix B).
- **Fast / full equivalence.** Routine fights run with the trace off and a compact log.
  A property test runs sampled battles both ways and requires identical terminal state,
  and so does a test over fights a real world generated.
- **Verification without pinned hashes** (see D28; the suites are in §10):
  - equality of two separate native processes for every battle scenario marked for it,
    beside the world seeds in `cargo xtask determinism`;
  - invariants: bounds on every gauge, no negative integrity, dead actors never become
    ready, a severed hand cannot hold an item, damage never repairs armor, timestamps
    never regress, causal log is acyclic, consumables are conserved, trigger depth cap
    is honored, permuting input order with fixed ids does not change the result,
    mid-battle snapshot and resume are identical, intent-log replay regenerates the log;
  - fuzzing random loadouts and bodies for panics, stalls and violations;
  - **trace diff**: replay identical fixtures across two engine versions and report the
    first *semantic* event divergence, not just final health.
- **Balance tooling** (`battlelab`): Monte Carlo seed sweeps that count what happened per
  scenario cell (wins, flights, deaths, hits, wounds, injuries, fractures, severings,
  vitality dealt and lost); tournaments, weapon against weapon (bare and in mail) and
  doctrine against doctrine, each pairing fought from both sides, recording the
  consequence of each pairing (length, deaths, maimings, flights, vitality left); an
  **effect-budget report** that gives each damaging ability's expected damage per tick
  and flags outliers (an anomaly detector, not an auto-balancer); and a **dominant
  strategy search** in the tournaments, which flags anything that wins 70% or more
  against 80% of the field. `make battle-dashboard` writes the tournament tables and the
  budget as one page. Balance is judged on distributions, never on win rate alone.

## 8. Content and authoring

Content is one tree, `content/`, compiled into three packs: the world pack, the battle
pack and the narration pack, each with its own ids, fingerprint and lock
(`ids.lock`, `battle.ids.lock`, `text.ids.lock`). Rules that belong to no floor and no
weapon are in `content/rules/battle/` and `content/rules/text/`; a weapon type's
techniques, tells, plain weapon and words are one file in `content/arsenal/`; a floor's
creatures, gear and boss, each with its world side, its fighting side and its words
together, are under `content/floors/<n>/`. `tests/battle/content` is a test-only rules
layer (spells, a summon, test doctrines) that the engine suites load beside the shipped
rules and Floor 1 does not ship. The tables are: attributes, derived stats, damage
channels, gauges, body plans and parts, wound profiles, prosthetics, armor and weapon
families, equipment, abilities (effects inline), statuses, zone states, doctrines,
species, specs, facts, cues and stances, phrasebooks and battle storylets.
[AUTHORING.md](battle/AUTHORING.md) is the guide, and its examples are compiled by a test.

The authoring burden is the largest practical risk, so Cardinal runs a **linter** over
every battle pack it compiles. It rejects: trigger and derived-stat cycles; abilities no
species, weapon family, equipment, item, spec node or effect grants, and abilities with
no machine-readable `intent`; telegraphs no observer can respond to (a specificity the
rules cannot read, a cue no earlier than the blow's resolution); abilities whose cost no
holder can ever afford, and damage that leaves no room before overflow; statuses nothing
applies or that can never be removed, and control statuses without an immunity window;
spec nodes that neither grant an ability nor tune a technique, that tune a tag no
technique carries, or that are dominated on every axis by another; natural
weapons no part of the body can carry; a doctrine rule that aims a technique tag when an
unaimable technique carrying it is held ahead of an aimable one (the rule would never
choose the one it was written for: kobolds with mauls never used their slow swing for
exactly this reason, because the hammer's techniques were tagged `heavy`); and the boss
cases below. Damage-per-tick outliers are a report (`make battle-dashboard`), not a rule.
Inheritance between weapon families, species and roles is not built (Appendix B).

Bosses are not special engines. They are large body plans with part graphs, several
action clocks, doctrines the fight's script swaps as phases begin, and parts whose loss
removes the attacks gated on them. No categorical immunity: stronger layers, odd anatomy,
resistance and control protection instead. Size is a `scale` on a species' gauges (their
maxima and what they recover per upkeep); the lint refuses a species tagged `boss` that
lacks the poise or shock gauge (nothing could ever stagger or drop it) or that has an
ability taking control-tagged statuses off its user. Those are the two ways content can
reach immunity, and the engine has no immunity flag to forbid.

Floor 1 ships twelve monsters, three swords, three coats, a draught and the lord. Its
monsters do not flee: they are a game's monsters, and the injury calibration needs
lasting injuries far more common than deaths. Each kind has one slow, telegraphed attack
of about three times its ordinary force, aimed at arms and legs, because a blow to a limb
costs little vitality and wounds deeply, and a blow that is plain to see rewards the
perception the searching skill gives. Ordinary monster weapons carry an accuracy malus,
so someone of the monster's level slips about half of what comes at them. Every monster
has its own anatomy or doctrine (hill wolves hunt as a pack, all on the weakest; each
kobold rank fights its own way), and a test refuses a built floor with two monsters that
share both or two armors that cover the same places at the same depth.

## 9. The world boundary

The bridge, `a2_sim::bridge` with `combat.rs` and `boss.rs`, is the only code that knows
both worlds. Every encounter and the floor boss are fights in the engine.

### In

`Setup` and `Dossier` are built from `World`. A person enters a fight as their level,
gear and policy make them: attributes as the bridge block gives a person of that level
(§4.3), equipment with its condition, proficiency per weapon family, consumables, the
injuries and stress they carry from before (an injury is brought into every later fight
and the fight's log says so), the party, sides and objectives, the zone, the doctrine
`adventurer`, and the retreat and potion thresholds of their `Policy`. The battle seed
is derived from `(world seed, episode, encounter index)` by an append-only tag of the
world's RNG. The briefing comes from beliefs: the world's fact `monster-technique` (about
a monster kind, true or false) becomes the battle `signature` fact of each telegraphed
ability that kind's species has, with the confidence its provenance gives (seen, told or
rumor). The searching skill is a perception stat, so a fully trained searcher sees as if
four points keener; there is no ambush, a searcher's keener perception lets them read a
heavy blow in time to step out of it.

What a person is carrying for the moment comes in with them. Each of their conditions
(the world's timed states: fed, hungry, drunk, grieving) may modify a fight attribute
(`might`, `agility`, `endurance`, `perception`, `will`, the battle attribute of the same
name): the sum of those modifiers is added to the attribute, one condition moving it by
two points at most, and an attribute nothing moves is not written into the setup at all.
A condition's modifier on `steadiness` moves all five world thresholds, including
the point at which nerve counts as shaken and retreat comes sooner. The single
`shaken-at` threshold remains available only to legacy kernel packs without nerve
levels. And a status may declare
`mirrors-condition="<world condition>"`: a person holding that condition enters with the
status among the combatant's `start_statuses`, at as many stacks as the condition's
grade, in the order the conditions are held. The engine puts each on before the
combatant's first decision is timed, for the status's authored duration (the whole fight
when that is 0), as the bearer's own doing and past control protection, and records it
as an ordinary `StatusApplied` at the tick the combatant entered. A fight writes nothing
back to a condition.

The battle pack travels beside the world pack (`World::new(&content, &battle_pack,
seed)`); snapshots and run directories store both fingerprints and the compiled battle
pack, and `worldlab` takes `--battle-content` and `--battle-text`. `a2-cardinal
check-bridge content content` fails unless every world monster, weapon, armor and potion
has exactly one battle counterpart, declared by `mirrors-monster` or `mirrors-item` in
the file that writes it. For conditions it fails when a status's `mirrors-condition`
names no world condition, when two statuses mirror one condition, when a condition
modifies a fight attribute the battle pack does not have, and when a condition that
carries an `in-a-fight` line does nothing a fight reads: such a condition needs a
modifier on a fight attribute or on `shaken-at`, or its one mirroring status. The battle
lint accepts a mirrored status that nothing inside a fight applies or removes.

### Out

The bridge applies carryover (§6) and the Outcome's other parts:

- hit points by the share vitality moved; deaths, with their receipts and the
  `zone-danger` belief reason from the briefing facts and the death events; draughts
  drunk; weapon and armor wear; new wounds (up to a per-person limit) and stress; kills
  counted on the weapon that made them; proficiency from use;
- what people did to each other, from the rule-level social events, as chronicle events
  and relation effects: a rescue is recorded as the existing kind `saved` (one concept,
  one name), and abandonment, friendly fire, mercy and surrender have kinds of their own;
- what a fight taught: the surest reading a fighter reached of any of a monster kind's
  techniques becomes the belief, and the belief goes into their next fight with that kind
  as a briefing. It can be told and sold like any fact. It is one fact per kind because
  world beliefs are keyed by at most two ids and have no monster-and-technique pair.
  Resistances learned in a fight are not exported: no Floor 1 creature has a hide that
  teaches one. The fact has the lowest news value and price of any beside vendor prices
  (100 and 10) because people relearn it daily, so it is always fresh, and freshness
  times news value decides which beliefs are kept and passed on. At the news value of
  `location-exists` (300) word of raid meetings, a few days old, lost to it and two of
  twenty worlds never fought the boss. Any fact its holders relearn often will meet the
  same sensitivity in belief retention and topic ranking.

What stays in the world: experience and levels (party XP, the danger share and group
danger, level-gap bands: the bridge reads `Outcome.contribution` and applies the existing
tuning); loot, col and drops, paid for monsters that died to those still on the field,
with the loot-owner rotation and what the dead carried passing to those who held the field
and never to those who ran; the potion rule and the retreat rule (the person's thresholds
reach the doctrine, a potion never reverses death because that is an engine invariant);
and the episode. A win that leaves someone too hurt to go on stays a win and ends the
episode; breaking off a fight is a flight and ends the episode without a win; a retreat
consumes only the encounters actually fought. The old per-encounter weapon wear is
retired: a piece's wear is what the fight took from its integrity.

### Kept fights

A world keeps only the fights worth keeping: every death, the maimed, raids, and what
people did to each other, weighed (`retain` in the bridge block) and bounded
(`retained-fights`), the least significant dropped first; a boss attempt, floor boss or field boss, won or not, is always kept and counted against nothing.
A kept fight stores what went into it, not what happened: its `Setup`, the choices made
in it and the digest of its final state. The Log and Trace are produced by resolving the
setup again when someone looks, and every invariant check resolves each kept fight again
and compares its end. The world itself resolves every fight with the recorder off. A Log
is several kilobytes and 64 of them would spend the whole per-player memory allowance; a
setup is a few hundred bytes per combatant, and the engine is deterministic, so nothing
is lost. The history report's fight sheet is the narrator's full telling with each blow's
calculation from the Trace, and the report holds no combat rules.

Player state gains persistent injuries, stress and a proficiency per weapon family; each
has a size note in the memory budget (`docs/architecture.md`).

### A fight played by hand

A fight can be played through the same protocol as everything else. A person whose
`Policy` says `fights: by-hand` is asked at each of their decisions: the observation
carries a `battle` request (their own state exactly, everyone else as they perceive them,
the blows they can read and what they may do, all by name: a projection of `CombatView`,
since engine ids mean nothing to a controller and the protocol crate depends on nothing
of the engine) and the answer is a turn whose action is `battle-move` (an option, exact
ability instance, target and optional aim). A turn has exactly one action, and in a fight the move is it. Habit stays
the default for every controller, so nobody is asked who did not ask to be: a controller
that played a hundred days would otherwise answer some thirty questions in each of
thousands of fights with no way to decline. The rule reads the policy, never the kind of
controller, and the engine never names one (a test fails if its sources do).

The legacy text laboratory tries an ending episode on a copy of the world and replays
the episode's prior choices when another answer arrives. Live sessions instead retain
an `ActiveEncounter` with its own identity, engine snapshot, participant bindings, fine
timeline anchor and settlement watermark. `Battle::advance_through` bounds both the tick
horizon and occurrence count while preserving the engine's phase order. A due decision
uses an authorized intention assigned before its settlement, or ordinary doctrine at
that same simulation instant; controller absence adds no protected pause. Independent
encounters and unrelated world activities continue on their own timelines.

Hunt, exploration, travel and boss episodes retain their original work budget, planned
meetings and admission outcome baseline. Fighting consumes real time: hunting and
exploration earn only actual search work; travel postpones arrival by the fight's elapsed
duration. Bodies, injuries and death are projected from the retained engine as occurrences
commit. World resource operations cannot mutate a participant or their reserved kit.
Condition and medical boundaries, weather changes, felt world stress and rejected external
intentions are typed interventions, retained with their exact engine event frontier. An
actor ownership index remains valid during body publication: a witnessed death can queue
felt stress at that same fine instant while combat still owns crossing tests. Stress and
nerve tests publish once through persisted ledger cursors; finished combat releases nerve
ownership before terminal world callbacks.

Live reprieve minutes become ticks using the packed real tick duration, rounding up to
the next tick. Admission subtracts the exact elapsed fine fraction. An imported reprieve
keeps its existing world deadline when the engine has not reset it. A new crossing keeps
its actual source instant, including a world boundary between ticks; settlement rounds
that absolute deadline up to a world minute. Expired windows grant no new protection.
The legacy synchronous laboratory retains its authored ticks-per-minute mapping.

A boundary between ticks uses the next engine tick label, while the encounter frontier
retains its actual fine delivery time. Delivery runs no queued native occurrence early.
Native work resumes on its own grid; terminal settlement, owner release, cleanup and
episode fighting time use the physical frontier. The same boundary receipts replay the
engine, including a protected positive stress change normalized to zero. Relief remains
effective during reprieve.
Replay boundaries retain both event and processed-occurrence watermarks, so silent
native work at the same tick cannot move an intervention before or after its source.

Final carryover, consumables, equipment wear and rewards settle once. Finished execution state is removed
when its activity completes; existing fight records retain the setup, actual choices and
boundary receipts for replay. A dead boss remains dead even when the surviving party
withdraws before the remaining enemies are cleared; the floor clear and prize remain a
separate successful settlement.

A kept fight stores the choices made in it, so a fight a human played is read back and
told exactly as it was played. To try the legacy text mode: `worldlab play
--as <player>`, then `set-policy {"potion_below":400,"retreat_below":300,"tavern_talk":1,
"share":"open","fights":"by-hand"}`, travel to a field, `hunt 1`, and answer each
request with `battle-move <option> <source> <target or self> [aim]`.

### Bosses

The bridge's `boss` block ties a world boss to a species and says what its phases are as
a fight: for each of the world's own thresholds, a doctrine, an optional lasting status,
and how many of the world's sentinels arrive (`adds=N per=M`: N for every M who came
against it, and a company smaller than M meets the boss alone). One fresh armored
sentinel arriving at half strength was a wall for two tired people, and no tuning of the
lord made a pair's chances anything but nil while a company of three stayed near even; the
authored phase is "Sentinels", so it stays, and what it brings follows who came. The block
also maps the world's pattern names to technique tags and broken parts to the items they
yield. `BossBridge::script` turns that into the fight's script. What a group believes of a
phase enters as knowledge of the techniques carrying that pattern's tag (`monster-technique`
beliefs and a raid's agreed plan), and `Carryover.broken` says which parts ended the fight
past use. An attempt is kept like any fight.

Illfang, the lord of Floor 1, in content: a body with a tail that acts on its own clock;
three phases that begin as his life falls (axe, then holding back behind his guard with a
sentinel for every three raiders, then the long blade and no caution); a tail that can be
broken, which ends its sweeps and yields a spine nothing else drops; and the old story of
a talwar, whose techniques start exactly like the long blade's and land at a different
moment. Knowing a technique is being able to time it: a party briefed with the old story
times the blow for the wrong moment, and that is how a wrong briefing bites without any
rule of its own (§4.10). Over 400 seeds, the reference company clears him in 68.0% of
fights told the truth, 34.5% told the old story, and 20.7% told nothing
(`battlelab sweep boss-floor1`; historical measurement, not a current acceptance band).
The reference company matches the authored minimum raid: three adventurers of the
second level (`raid-min-level 2`, `raid-min-size 3`) with the sword the floor's smiths
sell, the cloak everyone starts in and one draught each. The first authored company
size is the calibration reference. Pairs remain a diagnostic cell and one alone
checks the lone-adventurer bound. `boss-floor1-veterans` measures older adventurers.

`sim::boss` (`World::attempt_boss`) is the world's part of an attempt and nothing of the
fight itself:

- what a group goes in believing (the raid's agreed plan, or the surest member belief,
  turned into knowledge of each believed pattern's techniques), what the boss still has
  left from earlier attempts (its vitality share on entry), and the script that carries
  it through its phases for the size of the company;
- what follows from the outcome: the phases reached become observed beliefs; a wrong or
  missing plan becomes a `boss-surprise` event; the broken parts yield their drops; and a
  clear or a retreat is chronicled with its prize (it goes to whoever struck the last
  blow, and the envy of it scales with ambition), relation effects, the reset timer and
  the end of the raid;
- boss occupancy (a second group cannot engage a boss while a fight is under way; after a
  failed attempt the room is open at once), and the attempt's chronicle events attached
  to the kept fight.

Everything else (who enters as what, wounds, draughts, flight, rescues, durability,
keeping the fight) is `engage` in `sim::combat` and the bridge, shared with every
encounter, raids included.

All harm in an attempt made on a wrong plan is laid to the plan: if the group went in with
a plan for a phase the fight reached and that phase was something else, every member's
harm in that fight is attributed to that belief. A wrong plan changes how the whole fight
goes (who reads what, who steps into what), and the fight is one fight. Having no plan for
a phase is ignorance and attributes nothing.

After a failed attempt the boss stays as that fight left it until `boss-reset-minutes`
(a week) has passed with no further attempt; a later failed attempt starts the wait over.
A boss that takes real attempts needs what an attempt cost him to matter to the next, or
a failed attempt leaves nothing but knowledge. Two rules about how raids gather matter
because a boss that takes about two attempts exposed them: a raid's meeting is announced
`raid-notice-minutes` ahead (two days), and while a raid's advertised action takes it to
the boss room a member's reason to stay includes `obligation-base`, as for any accepted
commitment. With six hours' notice a call was attended by its organizer and whoever stood
beside them, and members with no boss goal of their own left on the road for any better
errand; worlds that stalled were worlds whose raids never reached the door.

## 10. How it is checked

`battlelab check` is the one command that says whether the battle system is healthy. It
compiles and lints both packs, runs every suite below, prints one line per suite and exits
nonzero on any failure. The default tier takes about half a minute in a release build;
`--full` adds the heavy suites (marked below) and larger samples for several others;
`--only <suite>` runs one. `--docs` checks only that every crate is named in the layout
blocks of `AGENTS.md` and `docs/STRUCTURE.md`.

Bounds are named constants in `crates/battlelab/src/bounds.rs`; narration bounds
shared with world reports live in `crates/battle-text/src/bounds.rs` and are
reexported by battlelab. A bound changes only in a
commit that changes nothing else, together with the sweep output that shows it
unreasonable (binomial noise larger than the tolerance, for instance). Missing a bound is
a reason to tune content, never to relax the bound; a test is never weakened to make it
pass unless the test is wrong.

### Gates

Run all of these before a change is called done:

```
cargo build --workspace --all-targets --all-features
cargo xtask lint-floats          # no f32/f64 in the deterministic crates, battle and battle-text included
cargo xtask lint-banned          # no hash-ordered collections, wall clock, unkeyed randomness or free threads there
cargo test --workspace
cargo xtask determinism          # world seeds and battle scenarios, each run twice in separate processes
cargo run --release -p a2-battlelab -- check [--full]
cargo run --release -p a2-battlelab -- check --docs
```

`cargo test` also holds what the suites do not: behavior tests of statuses, items,
telegraphs and speech, storylet fixtures, the engine never naming a kind of controller,
the linter's rejection cases and the authoring guide's examples. Changes to anything a
world uses are judged with a world batch (`worldlab batch`, ten seeds), not with
one fight.

### The suites

*The engine's own properties.*

- `content`: both packs compile and lint clean (§8).
- `dependencies`: `a2-battle` depends only on `a2-base`, `serde`, `postcard` and `blake3`
  (`a2-battle-text` also on `a2-battle`), and neither reaches `a2-sim`, `a2-content` or
  the compiler.
- `determinism`: every scenario cell, over its first five seeds, run twice: equal state
  and log digests. `cargo xtask determinism` repeats this across separate processes for
  the scenarios marked `determinism`, beside the world seeds.
- `recorder-equivalence`: 500 random battles (2,000 under `--full`) under `Off`, `Log` and
  `Full` end in the same state digest; the log digest is the same with or without a Trace,
  and `Off` records nothing.
- `scenario-equivalence`: every authored scenario's fast and full runs end in the same
  state (20 seeds each; 100 under `--full`).
- `order-independence`: 200 permutations of the order combatants and sides are listed in,
  ids fixed, change nothing.
- `snapshot-resume`: a battle snapshotted and restored before every decision ends in the
  same state and log digests. It runs over random battles and over the four scenarios
  about knowing, whose snapshots must carry learned facts and watched habits.
- `limits`: no scenario cell ends at a structural limit more often than its own allowance
  (`expect timeouts-below`, default 10‰; the stalemate fixture allows all).
- `invariants-random` (600 fights; 5,000 under `--full`) and `invariants-scenarios`: fights
  stepped decision by decision. Gauges stay within bounds; damage is never negative and
  never repairs equipment; a part that cannot grip holds nothing; vitality rises only when
  something restores it; blood stops falling once stabilized; nobody acts while downed or
  after dying; no ability needing more hands than work is offered; time never runs
  backwards and a cause precedes its effect; a lost vital part is death on the spot;
  consumables used never exceed those carried.
- `view-leak`: twin duels that differ only in what the viewer cannot see (exact enemy
  vitality inside one health band, hidden gauges, the enemy's doctrine, an unshown
  cooldown) give the viewer byte-identical views, decision by decision (§4.10).
- `no-stalls` (`--full`): at most 1‰ of 10,000 duels end at a structural limit.
- `recorder-cost` (`--full`): `Off` costs at most 850‰ of `Full` per fight on
  `duel-mirror` (a ratio, so machine noise cancels). Recording is cheap here, so the
  promise is that skipping it is measurably cheaper, not that it halves the cost.

*Duels* (2,000 seeds, sides swapped by seed parity, the same seeds across the cells of a
scenario).

- `mirror-fairness`: in `duel-mirror` each side wins 44 to 56% of decided fights.
- `armor-monotonicity`: in `duel-armor-ladder` (0 to 4 covered pieces) vitality lost per
  landed hit falls with every piece, and the defender's win rate never drops by more than
  6 points between steps. Tighter tolerances fail on noise: the 2,000-seed noise on a
  difference of two win rates is about 2.2 points.
- `channel-identity`: in `duel-channel-matrix` (weapon family by armor material), per
  landed limb hit and with at least 200 such hits in a cell: edged severs at least 3
  times as often as blunt, blunt fractures at least 2 times as often as edged, blunt
  ablates more plate than edged, pierce gets more through mail than edged.
- `speed`: in `duel-speed` win rate rises strictly with action rate, and actions per tick
  track the rate within 5% (ceiling rounding on short phases makes 3% unattainable).
- `doctrine-relations`: in `duel-doctrine-matrix` the cautious doctrine flees at least 10
  points more often than the bold one, bold dies at least as often as cautious, and none
  of bold, cautious and opportunist wins more than 70% against every other.

*Parties.*

- `interception`: in `party-guarded-rear` a front-line protector cuts what reaches the
  rear-rank ally by at least 30%.
- `flight-vs-numbers`: the share of flights that get away falls with each added pursuer.
- `morale-cascade`: in `party-leader-death` someone routs in at least 60% of fights once
  the leader is removed at a fixed tick, and a living, rallying leader lowers that rate
  by at least 25 points.
- `wolves`: in `party-3v3-wolves` (a level-appropriate pack) the party wins 55 to 85% of
  fights, 3 to 20% of its members die per fight, and fights do not time out.

*Knowing* (§4.10).

- `recognition`: in `duel-caster-vs-veteran` someone who has watched a cast three times
  breaks its first use at least 60% of the time and someone who has not, at most 10%,
  with the same stats and the same ability. The first cast is measured: by the fourth
  cast of one fight the novice has watched it three times too.
- `misinformation`: in `party-wrong-briefing` a party told a shelled creature is weak to a
  point takes at least 125% as long over its first kill as one told the truth, spends
  shards on the shell that the right one never does, is quicker on the second creature
  than on its first, and each caster who corrects the briefing retains the observed
  resistance and stops casting shards. Both casters correct the briefing in at least half
  the fights; a precise shard can penetrate without teaching resistance. For those
  corrected parties, against the second creature on equal fresh bodies and resources,
  that learned resistance is within 130% of a rightly briefed party's time.
  The original fight's second-kill times are reported, but learning cannot erase spent
  mana, injuries, or the creatures' advance during the wasted casts. (The wrong weakness
  is about a shell because it must cost something the eyes can correct.)
- `conditioning`: in `duel-conditioning` one cut repeated five times is slipped (missed or
  only grazed) at least 30% of the time by the fifth use and at least twice as often as
  at the first.
- `feinting`: in `duel-feint` at least 30% of feints leave a watcher taught to answer the
  first sign of the skill staggered, and none catch one who waits to time the blow.

*The lord of a floor* (§9).

The owner removed `boss-clears` on 2026-10-10: reference-company clear rates,
the stale-briefing win-rate gap and solo clear rates are diagnostics, not CI gates.
`battlelab sweep boss-floor1` still reports every company and briefing cell. The
removed suite's structural-limit check was shared with `limits`, which still
checks every boss cell over the first 100 seeds (all 400 under `--full`).
`invariants-scenarios`, `determinism` and `scenario-equivalence` continue to
check boss mechanics, reproducibility and recorder behavior. The roster test
still checks that the reference company matches the authored minimum raid.
Other suites and acceptance bounds remain unchanged.

- `boss-tail`: a company ordered to take the tail breaks it in at least 25% of fights;
  once broken the lord never begins another tail sweep; the broken part is in the
  carryover.

*Narration* (§5; coverage and structure, never exact words, so copy edits need no
re-approval).

- `narration-fallbacks`: every event kind has a fallback template whose holes the moment
  always fills.
- `narration-duels`: 100 narrated mirror duels have no unresolved placeholder and no
  unescaped name, tell every wound, severing and death in the full tier, keep the headline to one sentence, say no
  sentence more than twice, and a
  fight with 20 or more landed blows words them in at least 6 distinct ways.
- `narration-quality`: over a corpus of 50 seeded fights from each of `duel-mirror`,
  `party-3v3-wolves`, `party-vs-kobolds` and `party-leader-death`: every event kind that
  occurs is told except bookkeeping below the line threshold; at least 8
  distinct beat kinds appear; at most 10% of a full-tier narration's sentences repeat an
  earlier one and no sentence repeats immediately; at most 15% of five-word runs echo an
  earlier sentence of the same fight; at least 80 of the pack's verbs for a blow are
  reached.
- `narration-reads-well`: ten fights from each of the ten standard scenarios (the boar
  hunt, the trooper pair, the kobold and wolf parties, both bosses, the mirror duel, a
  leader's death, a flight, an ambush): no pronoun without or with more than one thing to
  stand for, no sentence that gives a gauge's figures or only moves a gauge, no `a`
  before a vowel sound, a headline that names only parties the telling mentions and says
  the outcome, no one sentence shape above 15% of a fight of 16 sentences or more, and
  few enough fights (at most 5%) holding a sentence that says again what the one before
  said of the same people.

Not a suite: `battlelab tournament` fights every weapon and every doctrine against every
other, and the styles against each other with each weapon, and exits nonzero while
anything wins 70% or more against 80% of the field or a style cannot be fought with a
weapon people are handed
(`make battle-dashboard` writes the tables as a page). It is run as a matter of course.

### Tuning a fight

When a number is missed or a fight feels wrong: reproduce it with `battlelab sweep
<scenario> --json` and keep the output; explain it with `battlelab explain` on
representative seeds; change content numbers or structure within the engine's primitives;
re-run the sweep, then the suites, then a world batch of ten seeds. Never add an
engine special case to hit a number. When a fight changed and nobody meant it,
`battlelab trace-diff` names the first event at which two runs part
([AUTHORING.md](battle/AUTHORING.md), "When a fight changed and you did not mean it").
Tune creatures with `battlelab sweep` on the `floor1-*` scenarios, then judge with a
world batch.

## 11. Decisions taken

Made on the owner's instruction to use judgment; revisit by editing this table.

| Topic | Decision | Reason | Would change if |
|---|---|---|---|
| Time model | Integer-tick event timeline with phased actions and per-source clocks | One mechanism covers CTB, ATB, startup/recovery, interrupts, multi-clock bosses | Speed balance proves unmanageable |
| Space | Range bands, formation slots, engagement; zone feature tags; no grid | Cheap for 100 agents, readable logs, real AoE and frontline | A specific boss needs bespoke topology |
| Injury model | Anatomy graph + categorical wounds + vitality; thresholded severing | Causality without tissue-level cost | Wounds feel too uniform |
| Randomness | Margin ladder; small named perturbation near boundaries; crits by opening not dice; no random dismemberment | "A death should be explainable" | Fights feel too deterministic to be tense |
| Lethality | Several wounds normal; vital-location hits can end a fight | Room for anatomy to express itself | Armor becomes mandatory |
| Permanence | Severing permanent, structural injuries slow to heal, prosthetics available; calibration target 1 : 2–4 : 15–30 | Biography fuel without population collapse | Population fighting strength decays |
| Healing | Potions and ordinary magic restore vitality/stamina only | Injuries stay consequential; medics matter | — |
| Decision depth | Per-action decisions via doctrine (gambits + utility over a bounded set) | Richest behavior; auditable | Cost per fight too high in `bench` |
| Leadership | Orders modify utilities; no puppeteering | Preserves autonomy | — |
| Human | Same `ActionIntent` via a pause API; never stripped of command | No protagonist exceptions with agency intact | — |
| Magic | Engine and test layer support spells; Floor 1 content ships none | Aincrad canon is sword skills | Floor 1 gains a magic fiction |
| Victory | Objective-based per side, not only "all enemies dead" | Source of many stories | — |
| Speed | Ordinary action-rate band ~0.7×–1.4× plus recovery floors | Speed multiplies everything | — |
| Knowledge | Instance + archetype memory; qualitative expert knowledge; 32–64 facts | Bounded memory, transferable learning | — |
| Engine count | One engine, fast and full modes tested equal | No semantic drift | — |
| Verification | No pinned hashes; self-consistency, invariants, trace diff, distribution sweeps | D28 | — |
| Narration | Built on storylets: observe → beats, offer → speech acts, event → encounter scripts; engine emits no prose | Reuses proven machinery and guardrails | — |

## 12. Risks, pitfalls and open questions

**Pitfalls to design against**

1. Anatomy too literal (tissue by tissue). Use graph plus categorical wounds.
2. Two combat engines. Optimize logging and evaluation, never semantics.
3. Status proliferation. Each status must change a decision.
4. Modifier soup. Categorical stages and a strict pipeline.
5. Random crits deciding permadeath. Margin, opening and location criticals.
6. Stun-lock. Resistance, poise, control protection, post-control immunity.
7. Speed runaway. Rate band, recovery floors, independent pricing of heavy actions.
8. Healing erasing consequences. Treat is not Heal.
9. A gauge for everything. Gauge is a primitive; only some actors instantiate each.
10. AI that cannot use the rules. Every ability carries machine-readable `intent`.
11. Perfect-information AI. Decisions consume `CombatView` only.
12. Cosmetic telegraphs. A telegraph needs an observer who can act on it.
13. Boss immunity as design glue. Layers and anatomy instead.
14. Content becoming a programming language. Keep it declarative and closed.
15. Trigger recursion. Phase ordering, canonical ordering, depth cap, static cycle check.
16. Derived-stat cycles. Acyclic graph, compile-time check.
17. Permanent injury too frequent or too rare. Calibrate against the 1 : 2–4 : 15–30 target.
18. Unbounded progression. Horizontal growth.
19. Narration coupled to mechanics. Engine emits semantic events only.
20. Balancing only win rate. Balance the consequence vector.

**Settled by the build.** Floor 1 ships no magic: the engine supports it and the test
layer exercises spells (`tests/battle/content`), and Floor 1 spells would be a content
change. Prosthetics exist, made by smiths (§6). Every Floor 1 monster has its own anatomy
or doctrine, and a test refuses a built floor with two monsters that share both. The
concrete lethality and injury numbers come from `battlelab` sweeps and world batches, not
intuition; the present figures come from running them.

**Open**

1. How much of Floor 1 uses environmental zone features (a doorway, a ledge in the boss
   room)? The engine has zones; no Floor 1 fight uses one.
2. Whether the injury ratio of the calibration target should be met more closely (the
   present ratio of serious temporary injuries to deaths is below the target band).

## Appendix A. Research ledger

Numbers refer to the catalog in the survey. **Core** = in the engine's first-class
vocabulary; **Option** = expressible as content and shipped when content needs it;
**Insp.** = adapted idea rather than a literal mechanic; **Avoid** = rejected or
deferred, with the reason.

**Time and ordering (1–12).** *Core:* 1 variable-recovery timeline, 2 per-action
recovery, 3 fill-to-threshold solved analytically (as the scheduler, no polling), 5
commit-then-resolve windows (IP bar), 6 startup/active/recovery, 7 delay and advance, 8
haste/slow as rate modifiers, 10 reaction windows, 11 overwatch/readied actions, 12
deterministic simultaneity. *Insp.:* 4 ATB (continuous-time semantics only), 9 speed-
threshold follow-up (emergent from the timeline, never hardcoded). → §4.1.

**Action economy (13–24).** *Core:* 19 stamina debt lengthens recovery, 20 cooldowns
(sparingly), 24 action-ending commitments as move data. *Option:* 15 brave/default as
recovery debt, 16 press-turn style weakness economy as boss/party doctrine, 17 baton /
one-more as transferable tempo credits, 18 multi-slot sequences for sword-skill
chains, 21 charges, 22 once-per-battle moves, 23 cancel-for-resource as a rare defensive
technique, 13 generic action points (subsumed by the timeline). *Insp.:* 14 three-
action costing (multi-part action costs, not rounds). → §4.1, §4.7.

**Hit resolution (25–36).** *Core:* 25 margin-of-success ladder, 27 graze/hit/crit
tiers, 28 degrees of success as a reusable primitive, 29 advantage as one categorical
state, 30 criticals by margin/opening, 31 conditional critical thresholds, 32 glancing
blows, 36 helpless targets skip avoidance. *Option:* 33 probe-then-commit via aim/setup
effects, 34 single defense target kept internally but split into traced layers, 35
categorical accuracy/evasion stages. *Avoid:* 26 binary hit/miss as the only model
(kept as one ladder tier). → §4.5, §4.6.

**Anatomy (37–48).** *Core:* 37 simplified anatomy graph, 38 weighted hit locations, 39
called shots, 40 per-part integrity, 42 arterial bleeding, 44 fractures, 46
dismemberment, 47 functional consequences of loss, 48 monster part breaks. *Option:* 43
pain/shock as one bounded gauge, 45 tendon/nerve injury as rare wound tags. *Avoid:* 41
full tissue layers (replaced by wound tags generated from penetration depth). → §4.4.

**Damage and defense (49–60).** *Core:* 49 physical channels, 51 per-part ablative
armor, 52 penetration vs armor damage, 53 coverage, 57 poise/stagger, 59 guard and
parry. *Option:* 50 elemental channels (4–6, systemic), 54 resist/immune/absorb/reflect
(reflection rare), 55 barrier pool, 56 control-protection layer, 58 posture coupled to
vitality (duels, elites). *Avoid:* 60 unrestricted damage conversion (one generic
transform primitive for authored exceptions only). → §4.5.

**Resources (61–72).** *Core:* 61 vitality, 63 stamina, 64 fatigue (unified with
stamina), 69 morale, 71 momentum. *Option:* 62 mana, 65 rage, 66 focus, 67 heat, 70
stress (deterministic thresholds, persists), 72 chain gauge for bosses. *Insp.:* 68
tension meter (shapes momentum). → §4.8.

**Status effects (73–84).** *Core:* 73 generic status object, 74 bleed (anatomy-derived),
77 prerequisite chains (topple → daze), 82 disarm/break (hands and grip are modeled),
83 fear/charm/confusion acting on the decision layer. *Option:* 75 poison, 76 burning,
78 stun (with resistance), 79 sleep, 80 root, 81 silence/seal by tag, 84 environment
surfaces (a tiny depth-capped reaction table on zones). → §4.8.

**Targeting and space (85–96).** *Core:* 85 selectors as data, 86 range bands, 87
formation slots, 89 lines/cones/chains, 91 reach, 92 engagement and opportunity
reactions, 93 forced movement, 96 summons as ordinary actors. *Option:* 90 flank/rear,
94 collision, 95 cover (heavily simplified). *Avoid:* 88 full tactical grid for the base
simulation. → §4.9.

**Items (97–108).** *Core:* 97 item use takes time, 98 potions are not wound erasers, 99
thrown consumables, 102–104 weapon and armor durability with repair quality, 107
equipment switching costs time and hands, 108 provenance-bearing crafted items.
*Option:* 100 traps, 101 ammunition types, 105 pre-battle food buffs, 106 coatings. →
§4.7, §6.

**Magic and skills (109–120).** *Core:* 109 tags and schools, 110 cast time, 112
sword-skill pre-motion, 113 committed trajectory, 114 interruption (refund as action
data), 117 healing vs treatment, 118 skill mastery reduces cost and commitment, 119
weapon proficiency by use, 120 equipment-granted abilities. *Option:* 111
concentration, 115 elemental reactions (depth-capped), 116 summoning. → §4.7, §4.12.

**Character building (121–132).** *Core:* 121 small attribute set, 122 derived stats as an
acyclic graph, 125 behavior-changing talent nodes, 126 gear-defined builds, 130 respec
friction, 131 horizontal mastery, 132 explicit opportunity cost (linter). *Option:* 123
jobs/classes (soft, not exclusive), 124 secondary command family, 127 few distinct
affixes, 129 unique-item hooks. *Avoid:* 128 arbitrary set bonuses. → §4.12.

**Group dynamics (133–144).** *Core:* 133 threat as AI belief, 134 interception, 135
cover action, 139 leadership aura, 140 rally, 141 rout, 142 surrender. *Option:* 136
assist, 137 combination techniques, 138 front-line integrity derived from protectors,
143 prisoner-taking. *Insp.:* 144 paradigm-style role switching (a doctrine swap). → §4.9,
§4.11.

**Momentum and psychology (145–156).** *Core:* 145 momentum, 146 tension-style events,
149 ally-death shock, 152 intimidation, 154 conditioning, 155 knowledge confidence.
*Option:* 147 damage-fed limit meter (character-specific), 150 affliction (deterministic),
151 rage on injury, 153 feint, 156 defensive comeback valve. *Insp.:* 148 escalation
(symmetric fatigue instead of protagonist bonuses). → §4.8, §4.10.

**Enemy design and AI (157–168).** *Core:* 157 telegraphs, 158 telegraph quality, 163
behavior-state machine, 164 gambit-style rules, 165 utility over a bounded set, 166
pattern memory, 167 pack ecology, 162 exposure windows. *Option:* 159 phase transitions,
160 enrage via diegetic fatigue/rage, 161 adds, 168 multiple action clocks. → §4.10,
§4.11, §8.

**Persistence (169–180).** *Core:* 169 permadeath, 170 injury healing time, 171
permanent scars, 172 prosthetics, 173 equipment wear economy, 174 resource carryover,
176 reputation from battle behavior, 177 loot rights, 178 downed before dead, 179
stabilization window, 180 biography extraction. *Option:* 175 stress carryover. → §6.

**Legibility and narration (181–192).** All *core*: typed event log, breakdown trace,
intent vs start events, causal links, deterministic replay, counterfactual audit,
severity vocabulary, weapon verbs, location-aware prose, knowledge-dependent technique
names, causal status narration, hierarchical compression. → §5, §7.

**Balance and tooling (193–204).** All *core*: replay tests and named-stream tests,
invariants and linter, seed sweeps and tournaments, trigger-loop detection and trace
diff, effect-budget, dominant-strategy search and dashboards, and fast/full equivalence
(non-negotiable). → §7, §10.

**Deferred or rejected primitives.** Arbitrary replacement-effect rules (MTG style):
rejected until content proves necessity, because unrestricted "instead" rules turn a
data engine into a language. Zones for hand/deck economies: deferred, not modeled. True
map surfaces: handled as zone tags on range bands.

## Appendix B. Not built, and worth building

Ideas the engine or the content leaves room for, in the order they would be taken. New
research and brainstorm output goes here too, each entry naming its source, what it adds
and whether it maps to an existing primitive or needs a new one.

- Harvest conditions: drops that depend on which parts a fight broke or spared. The
  engine already knows (`Carryover.broken`); the world can use it to shape material drops.
- Raid roles and orders used by world raids, once raids are large enough to need them.
- Ground and weather in a fight: the engine has zones with environment states; no Floor 1
  fight uses one.
- A drawn interface for a human in a fight; the request and the answer already travel
  through the protocol (§9).
- A bespoke encounter topology for a specific boss, if a fight needs more than range
  bands and zone tags (§4.9).
- Spec nodes in content and a world way to earn and spend them (§4.12), and proficiency
  that shortens startup and recovery instead of only gating skills.
- Inheritance (`extends`) and templates between weapon families, species and roles, if
  the authoring burden grows.
- Narration: an observer viewpoint beside the chronicler and the participant; voice from
  character (a cautious fighter "gave ground", a reckless one "threw himself forward"),
  which needs templates that read the dossier's trait tags; a callback to an earlier beat
  of the same fight ("the shield Ren had already split"); and world storylets that match
  battle beats ("rescued twice by the same person").
- A counterfactual death audit generated from the Trace ("no helmet → skull exposed;
  slowed → missed the recovery; potion interrupted").
- Trait-dependent stress thresholds (§6 has one threshold for everyone).

---

## Appendix C. Contracts

The interfaces between the engine, its content and its callers. Types are integers or
newtype ids, collections in state are `Vec` or `BTreeMap`, and the source is the
definition: where a field list is long it lives in one file and is not repeated here.

### C.1 Engine API

```rust
// crates/battle/src/{engine,decide,setup}.rs
pub fn resolve(pack: &BattlePack, setup: &Setup, deciders: &mut dyn Deciders,
               recorder: Recorder) -> Outcome;
pub trait Decider  { fn choose(&mut self, view: &CombatView) -> ActionIntent; }
pub trait Deciders { fn decider(&mut self, actor: ActorId) -> &mut dyn Decider; }

impl Battle {   // the resumable form of the same fight
    pub fn new(pack: &BattlePack, setup: &Setup, recorder: Recorder) -> Battle;
    pub fn advance(&mut self) -> Step;       // Need(ChoiceRequest) | Done(Box<Outcome>)
    pub fn submit(&mut self, actor: ActorId, intent: ActionIntent) -> Result<(), Reject>;
    pub fn run(&mut self, deciders: &mut dyn Deciders) -> Outcome;
    pub fn snapshot(&self) -> Vec<u8>;
    pub fn restore(pack: &BattlePack, bytes: &[u8]) -> Battle;
}
pub struct ChoiceRequest { pub actor: ActorId, pub view: CombatView, pub deadline_tick: u32 }
pub struct ActionIntent { pub ability: AbilityId, pub targets: TargetSpec,
                          pub aim: Option<PartTag>, pub stance: Option<StanceId> }
pub enum TargetSpec { Actors(Vec<ActorId>), Zone(ZoneId), SelfOnly }
pub enum Reject { NotYourTurn, IllegalIntent(LegalityReason), BattleEnded }
pub enum Recorder { Off, Log, Full }   // Off: no Log, no Trace; Log: Log only; Full: both
```

"Wait", "flee" and "surrender" are abilities the rules pack names in its `core` block,
not special variants of an intent. A snapshot carries everything later decisions read: the
event queue, what each combatant knows, the habits it has watched an opponent form and
what it was told. A fight is reproduced from its pack, its `Setup` and the intents
submitted; the log of intents plus the seed is the replay.

`Setup` and `Outcome` are defined in `crates/battle/src/setup.rs`; the field lists are
there and not repeated. `Setup` is everything that enters a fight: the seed, the structural
`Limits`, the `Arena` (zones with feature and environment tags, the number of range
bands), the sides (objective and orders each), the combatants and a `script` of
game-layer steps. A combatant brings its species and body plan, attribute overrides, a
build, equipment (with integrity, quality and an opaque provenance key), consumables,
persisted injuries (including the prosthetic worn in place of a lost part), starting
gauges, the statuses it walks in with and their stacks, knowledge (the briefing and
prior learning), a doctrine, a placement, whether it
leads its side and the retreat and potion thresholds of the person. A script step fires
at a tick or the first time a predicate holds of a combatant, and removes a combatant,
spawns one, applies an effect or replaces a doctrine; each is recorded in the log as a
`ScriptEvent`, an authored cause.

`Outcome` is everything that leaves: a result per side (`Won`, `Lost`, `Fled`,
`Surrendered`, `Stalemate`), the duration, one `Carryover` per combatant (vitality with
its maximum and starting value so the keeper can carry the change in its own units,
blood, persistent gauges, injuries, per-slot equipment integrity, pieces that ended the
fight out of their owner's hands, parts that ended it crippled or gone, consumables
spent, proficiency gained, whether the combatant lives and in what `LifeState`, lasting
statuses, kills), the rule-level `SocialEvent`s (`AllyRescued`, `AllyAbandoned`,
`FriendlyFire`, `MercyShown`, `Surrendered`, each with the event that caused it), the
`Contribution` of each combatant (damage share, assists, rescues, last blow), the facts
learned, the Log, the optional Trace, whether the fight hit a structural limit, and two
digests: `state_digest`, the blake3 of the canonical final state, identical under every
recorder, and `log_digest`, the blake3 of the canonical Log, `None` under `Recorder::Off`.

### C.2 Events

`EventKind` (`crates/battle/src/record.rs`) has 48 kinds, each with a string key in
`EVENT_KEYS` that narration and storylets name them by. Every event carries an `id`, a
`tick` and an optional `cause` with a lower id. The kinds cover the fight (start, end,
side results, objectives, script events, capped triggers), actions (intent observed,
started, interrupted, resolved, reactions, item use, treatment, speech), blows and what
they do (attack, guard, armor and weapon wear, damage, wounds, part condition, severing,
dropped and recovered items), statuses, gauges, morale, tempo and zone changes,
position (moves, engagement, interception), the fall and leaving of combatants (downed,
stabilized, died, fled, routed, surrendered, mercy, caught, summoned) and what
combatants bring or learn (`EnteredHurt`, `FactLearned`). `ActionIntentObserved` is
distinct from `ActionStarted`: what an observer made of a telegraph is a different fact
from the action beginning, and it names the technique and its landing tick only if the
reading was sharp enough. `FactLearned` names the fact it `overturned` when it replaced
one held only on someone's word. Variants are append-only so recorded logs keep their
meaning.

### C.3 RNG tags

`Aim`, `MarginPerturbation`, `WoundVariant`, `StatusProc`, `DoctrineTie`, `ScriptSpawn`,
`Coverage` (`crates/battle/src/num.rs`; discriminants append-only). A stream is keyed by
`(setup.seed, tag, actor id, that actor's action counter)` in a key space of its own, so a
battle stream can never collide with a world stream derived from the same seed. Narration
uses its own tags in its own crate and never draws from these.

### C.4 CombatView

```rust
// crates/battle/src/perception.rs
pub struct CombatView {
    pub now: u32, pub me: SelfState,       // the decider's own exact state
    pub allies: Vec<PerceivedAlly>,        // health band, visible injuries, posture, position
    pub enemies: Vec<PerceivedEnemy>,      // visible equipment and injuries, estimated bands
    pub intents: Vec<ObservedIntent>,      // cue + specificity at this viewer's perception
    pub environment: Vec<ZoneTag>,
    pub facts: Vec<KnowledgeFact>,         // recalled
    pub patterns: Vec<Pattern>,            // what the viewer has watched each opponent do
    pub legal: Vec<LegalIntent>,           // abilities x primary targets it may choose
}
```

`legal` is bounded by a structural cap (`LEGAL_CAP`, 48). An `ObservedIntent` names the
`source` and which of its action `clock`s the blow is on, the `cue` and `specificity`, the
technique if the reading named it, whether it is coming `at_me`, and, when the reading
could time it, the landing tick (`eta`) and the tick from which the watcher has believed
that timing (`timed`). `SelfState.clock` says which of a multi-clock body's action
sources is deciding.

### C.5 Knowledge and Dossier

`KnowledgeFact` is `(key, subject, value, confidence, provenance, last_confirmed)`; the
subject is none, a species, an actor or an ability; provenance is `Observed`, `Trained`,
`Briefed` or `Rumor`. The `Dossier` (`crates/battle-text/src/dossier.rs`) is the narration
crate's only view of the world: a card per person (name, pronouns, defaulting to
they/them, trait tags, history tags), relations between combatants and a card per piece
of equipment (maker, material, repairs, by the provenance key in `Equipped`).
`Dossier::bears_out` checks a recall's `Citation` against the dossier and the setup.

### C.6 Narration content

Storylet and phrase syntax is in §5.3 and §5.4, and `docs/battle/AUTHORING.md` has
compiled examples. The cases the narration pack adds:

Arrivals and scripted turns. Narration knows everyone who is ever in a fight, those a
script brings in as well as those there at the start, by the same names and terms. A
scripted step is told through what it did: the heaviest thing it caused (someone
arriving, a status coming over someone) leads its beat, and a step that caused nothing
worth a line is not told.

Recall. Just before the ending, a telling may say one thing known of the fight's
principal from before it. The phrase keys are fixed and tried in this order, people
before things and things before wounds: `recall-saved-by`, `recall-friend` (holes
`{actor}`, `{savior}` / `{friend}`), `recall-maker`, `recall-mender` (holes `{weapon}`,
`{maker}` / `{mender}`), `recall-scarred`, `recall-wound` (hole `{part}`),
`recall-survivor`. These sentences and accounts of carried wounds carry a `Citation`,
and `Dossier::bears_out` checks it: a telling cannot recall what it was not given. `settings promote-threshold=`
is the storylet weight from which a shape found in a kept fight is offered as a line in
the life of everyone cast in it; `line-threshold`
sits in the same block (`content/rules/text/settings.kdl`).

### C.7 Scenarios

Scenario files live in `tests/battle/scenarios/` (format in Appendix D). The names below
are referred to by the suites in §10 and by the tools.

| Scenario | Purpose |
|---|---|
| `kernel-solo-dummy`, `kernel-mirror-pair`, `kernel-speed-pair`, `kernel-three-way` (tie ordering), `kernel-stalemate` | Kernel determinism and ordering |
| `duel-mirror`, `duel-armor-ladder`, `duel-channel-matrix`, `duel-speed` | Anatomy, armor, channels, speed |
| `duel-doctrine-matrix` | Doctrine relations |
| `party-guarded-rear`, `party-3v3-wolves`, `party-vs-kobolds`, `party-leader-death`, `flee-from-many` | Party behavior: interception, level-appropriate packs, morale, flight against numbers |
| `duel-caster-vs-veteran`, `party-wrong-briefing`, `duel-conditioning`, `duel-feint` | Recognition, misinformation, pattern memory, feints |
| `party-voices` | Speech acts chosen by doctrine |
| `boss-floor1` | The Floor 1 boss against the minimum reference raid (three of the second level), told the truth, the old story or nothing; pairs and one alone remain diagnostics |
| `boss-floor1-veterans` | The same boss against what a world usually sends: two or three of the third level, told nothing |
| `boss-floor1-tail` | A company ordered to take the tail: what breaking it removes |
| `floor1-<creature>`, `floor1-<creature>-pair`, `floor1-hill-wolf-party` | Each Floor 1 creature, alone and in a pair, against people over a ladder of levels (`vary "level"`); the sweeps creatures are tuned with |

A scenario declares sides, combatant templates (species, equipment, doctrine, knowledge),
a seed range and named metrics.

### C.8 CLI

`cargo run -q -p a2-battlelab -- --help` is the reference. The commands: `run`, `digests`,
`sweep`, `narrate`, `coverage`, `explain`, `html`, `trace-diff`, `bench`, `tournament`,
`check`. Sources (`--content`, `--layer`, `--scenarios`, `--text`) are accepted before
or after the command. Cardinal's side is `a2-cardinal build-battle`, `build-battle-text`,
`build-scenarios` and `check-bridge`, each taking the content tree root; `make
battle-content`, `make battle-check` (`FULL=1` for the heavy suites) and `make
battle-dashboard` wrap the common ones.

## Appendix D. Scenario format

Scenarios are KDL compiled by Cardinal into a scenario pack (`SCENARIO_FORMAT` in
`crates/battle/src/scenario.rs`); the runtime never parses KDL. A scenario may be a family
of related fights: a `vary` ladder and any number of `matrix` axes span cells, and every
cell is run over the same seeds, so differences between cells are not noise (common
random numbers). Cardinal rejects anything it does not know. The grammar is
`parse_scenario` in `crates/cardinal/src/battle.rs`; the shipped files are the worked
examples.

```kdl
// tests/battle/scenarios/duels.kdl
scenario "duel-armor-ladder" determinism=#true {
    seeds 1 2000                          // inclusive range used by sweeps
    swap-sides #true                      // combatant ids are handed out the other way round on odd seeds
    vary "defender-pieces" 0 1 2 3 4      // a ladder: one run set per value
    side "attacker" objective="kill" {
        combatant "a" species="human" doctrine="swing" {
            equip weapon="longsword"
        }
    }
    side "defender" objective="kill" {
        combatant "d" species="human" doctrine="swing" {
            equip weapon="longsword"
            equip-ladder "defender-pieces" "mail-shirt" "mail-coif" "mail-sleeves" "mail-chausses"
        }
    }
    metric "vitality-lost-per-hit" per="vary"
    metric "defender-win-rate" per="vary"
}
```

The vocabulary, by what it is for:

- *Scenario level.* `seeds A B`, `swap-sides`, `limits ticks= events=` (defaults 6,000 and
  20,000), `arena bands=`, `zone from= to= features= states=`, `expect timeouts-below=`
  (permille of seeds allowed to hit a structural limit, default 10), `metric "name"
  per="vary"|"matrix"` (names a metric a suite asserts), `script at=<tick>
  remove="<combatant>"` (a scripted removal, for example a leader falling; `bind=#true`
  makes its tick follow the `vary`). `determinism=#true` on the scenario marks it for the
  determinism run.
- *Axes.* `vary "name" v...` is a ladder of integers. `matrix "<side-or-combatant>.<field>"
  option...` takes every option in turn; the field is `weapon`/`equip` (equipment names),
  `armor`/`kit` (names of `kit` lines: `kit "mail" "mail-coif" ...`), `doctrine` or
  `briefing`; `none` is an option. A `briefing "name" { knows ... }` is what a side goes in
  believing, right or wrong: `knows "weak-to" about="species:shellback" value="pierce"` or
  `knows "signature" about="ability:skull-splitter" confidence=230 from="briefed"`.
- *Sides.* `side "name" objective="kill"` (also `incapacitate`, `rout`, `escape`,
  `capture`, `stall`, `survive(n)`, `seize(zone)`, `protect(who)`); inside, standing orders
  `order "focus-part" "tail"`, `order "retreat-at" 500`, `order "hold-rear"`, and
  combatants.
- *Combatants.* `combatant "name" species= doctrine= {...}` with `leader=#true`, `band=`,
  `slot=`, `count=`, `retreat-below=`, `potion-below=` (permille of vitality) and
  `level=` (attributes as the bridge gives a player of that level; needs the pack's
  `bridge` block), or `boss="<world boss name>"` (the combatant brings the script the
  bridge's `boss` block gives it: phase doctrines, statuses, sentinels for the size of
  the company against it). Inside: `equip`, `equip-ladder`, `attribute "name" n`,
  `carry "item" count=`, `knows`, `injury part= wound= treated= prosthetic=`,
  `gauge "name" n`, `proficiency "family" n`, `ability "name"`.
- *Bindings.* `bind` inside a combatant ties one of its properties to the scenario's
  `vary`: `attribute=`, `gauge=`, `count=#true` (how many of it there are),
  `present=#true`, `level=#true`, or `confidence="<fact>" about="ability:firebolt"` (its
  confidence in a fact). A doctrine can be an axis the same way (`matrix
  "watcher.doctrine" "anticipator" "reader"`).

Sweep output (`--json`) is `{ scenario, seeds, runs: [{vary, matrix, side_wins, timeouts,
metrics...}] }`, one entry per vary/matrix cell, so suites assert on cells by name.

## Appendix E. Content grammar

The authoring guide, [battle/AUTHORING.md](battle/AUTHORING.md), shows by compiled example
how to write a weapon type, a creature, gear, a status, a doctrine, a phrase and a story
shape. This appendix holds what the guide does not say: the units, the closed vocabulary
of quantities, predicates, selectors and speech effects, and the less common blocks.

Units: **ticks** (time), **permille** (shares, coverage, scaling, thresholds as shares of
maximum), **integrity points** (parts, armor), **plain integers** elsewhere. Every number
has one stated unit in its field name or doc.

**Quantities** (typed, all integers): `const(n)`, `stat(id)`, `gauge(id)`,
`gauge-share(id)` (permille of max), `status-stacks(id)`, `part-condition(part)` (ordinal),
`part-integrity-share(part)`, `capacity(id)`, `count(selector)`, `ticks-since(event-kind)`,
`known-confidence(fact)`, `proficiency`, `threat`, `distance`, `threat-eta`, `threat-read`
(how specifically the sharpest blow coming at the actor has been read: 0 unseen, 1
something, 2 its timing, 3 its name), `watched-read` (the same, but of the sharpest blow
seen coming at someone else), `retreat-threshold` and `potion-threshold`.

**Predicates:** `cmp(q, op, q)` with `op` in `lt le eq ge gt`, `has-tag(tag)`, `not(p)`,
`and(p...)`, `or(p...)`, `known(fact)`, `exposed(part)`, `in-range(band)`,
`ability-ready(id)`, `opening(range)`, `leads` (the subject leads its side),
`believes(fact, value)` (sure, from the view's facts, that it holds of a standing enemy's
kind; the value is a number, a channel or a tag) and `expects(tag)` (the habit watched
most in a standing enemy has been seen `pattern-habit` times and carries the tag). A
`fact` definition may carry `contradicts="<fact>"` (§4.10). Nothing else: adding a
quantity or predicate is an engine change.

**Speech effects.** A speech act is an ability with the `speech` intent; resolving one
emits `SpeechAct` and never engages anyone. Three effects exist only for them, and none
touches a body: `warn` (each target is handed the actor's reading of every blow in flight
that the actor has read more sharply, as an `ActionIntentObserved`), `tell share=<permille>`
(each target hears what the actor is sure of about the enemies still fighting and holds it
as a briefing at that share of the actor's confidence) and `order` or `order part="<tag>"`
(a leader replaces the side's focus target, or focus part; from anyone else it does
nothing). A taunt is an ordinary `apply-status` of a status with `bias "fixate"`; a rally
is an ordinary `restore` of morale. `surrender` keeps the `speech` tag and the `escape`
intent, so it emits `Surrendered` or `SurrenderRefused` and no `SpeechAct`.

**Selectors:** `self`, `ally`, `enemy`, `allies`, `enemies`, `lowest(q)`, `highest(q)`,
`nearest`, `part(tag)`, `row(slot)`, `lane(n)`, `cone(width)`, `line`, `chain(n)`,
`zone(name)`. Each has a defined empty-set behavior.

Blocks the guide does not show, from the shipped content:

```kdl
// content/rules/battle/rules.kdl: the rules every fight runs on
rules {
    read-evasion 80                       // gained against a blow timed to within read-slack ticks
    misread-evasion 160                   // lost against a blow timed for another moment
    read-slack 2
    read-lead 12                          // ticks a timing must have been held for either to apply
    pattern-read 12                       // reading gained per watching of a repeated technique
    pattern-cap 5                         // watchings that count
    pattern-habit 3                       // watchings after which `expects` holds
    tempo-credits #true                   // the `tempo` effect exists; it never targets its own actor
}

// content/rules/battle/statuses.kdl: what a person holding a world condition walks in with (§9)
status "slept-rough" tags="carried" mirrors-condition="slept-rough" {
    duration 60                           // ticks; without one it is theirs for the whole fight
    modifier stat="rate" kind="permille" amount=-40 category="stiffness"
}

// a made part: the lost part must carry every tag in part-tags
prosthetic "iron-hand" mirrors-item="Iron Hand" {
    part-tags "hand"
    capacity "grip" 600                   // permille of what the natural part and all below it gave
    integrity 1500                        // permille of the natural part's
}

// content/floors/1/boss.kdl: a boss is a large body with several action clocks
species "illfang" body="kobold-lord" doctrine="lord-axe" bulk=12000 tags="kobold boss" {
    gauges "blood" "stamina" "shock" "poise" "control"
    scale "vitality" 4000                 // permille: this gauge's maximum, and what it recovers per upkeep
    source "lord"                         // one line per action clock; the first is the body's own
    source "tail"                         // a part with source=1 anchors the second; gear on it acts there
}

// the bridge's boss block (§9): phases are the world's own thresholds
bridge {
    boss mirrors-boss="Illfang the Kobold Lord" species="illfang" sentinel="ruin-kobold-sentinel" {
        phase below=500 doctrine="lord-guarded" adds=1 per=3 status="lord-wary"   // permille of vitality
        pattern "Nodachi" tag="nodachi"   // a world pattern name is the techniques carrying this tag
        drop part="tail" item="Lord's Tail Spine"                             // a part broken off yields a world item
    }
}
```

### Shared actions and tempo narration

A switch is speech, a formation swap and an incoming tempo credit. Its delay is
shortened by the incoming fighter's own same-side fight count with the caller; the
first landed blow consumes the opportunity and records success if it still holds.
Cover keeps intercepting blows aimed at a downed companion during its authored
window, with the defender cornered while they stand there. Subjective bonds amplify
companions' deeds and falls and do not touch attack arithmetic.

Published company orders enter as recipient-scoped commands, retaining the issuer
and the recipient's frozen authority share. Focus, retreat and holding the rear
scale their existing utility by that share. Zero regard has no effect and remains
visible to the recipient in their observation and sheet. Side-wide scenario orders
retain their existing full weight; assigning a captain never applies a command to
another squad or guild on the same side.
Declared commanders (`OrderScope::Recipients`) changing a command during a fight update only recipients already
assigned to that issuer, retaining each recipient's authority share.
An ordinary party leader keeps `OrderScope::Side` even when they belong to a company.

Narration can condition phrases on tide bands, local turns, fight shapes and who took
heart or lost it. It classifies the course from the first principal side, gives a lead reversal
space, and compresses even stretches. Opening and tide-turned anchors and twelve
new observer patterns have executable positive and near-miss fixtures.

## Anatomical contracts

Sections above describe the pre-audit anatomy model in several places. The executable
contracts (restricted aim, individual eyes, survival groups, source delivery and release,
carried injuries, decisive defeat, format versions) are in
[battle/AUTHORING.md](battle/AUTHORING.md#anatomical-and-physical-contracts). They are
held by the audit tests in `crates/battlelab/src/audit_tests.rs`, the physics and tempo
tests, `crates/sim/src/boss.rs`, and `battlelab audit --check`, which validates
`docs/battle/semantic-review.json` against the compiled mechanical contracts.

**Open.** No joint weapon, armor, doctrine and body matrix, three-seed world comparison or
paired release measurement of multi-source bodies has been recorded since these contracts
landed; judge them with `battlelab sweep`, `tournament` and `worldlab batch` before
quoting a rate. Regrowing sources are unsupported and cannot reuse a retired identity.
