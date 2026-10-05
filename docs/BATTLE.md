# Battle system

> **Executing this document.** Part I (this section through Appendix B) is the
> specification: what to build and why. **Part II is an unattended execution plan** with
> ordered tasks and measurable acceptance gates, and Appendix C holds the binding
> interface contracts. To build the system, follow Part II from "Operating contract"
> to "Definition of Done".

# Part I. Specification

Status: **architecture, pre-implementation.** Nothing here is built. This is the
working specification for replacing the abstract combat resolver with a deep,
deterministic, event-driven battle engine whose logs read as living stories. It
folds in a broad survey of RPG, tactics, roguelike, action and tabletop combat
(Appendix A records what was adopted, adapted or rejected, and why).

> **Scope change.** Rich battle is part of the MVP. That supersedes
> [floor1.md §5](mvp/floor1.md) ("There is no tactical combat in the MVP"), the
> abstract-combat framing of D2/D18 in [DECISIONS.md](DECISIONS.md), and the
> Phase 3 "tactical combat for the human" item in [ROADMAP.md](ROADMAP.md). Those
> are updated when the first milestone lands, not before.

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
content/rules/battle/*.kdl ──cardinal──▶ BattlePack (ids, fingerprint, ids.lock)
content/rules/text/*.kdl ─cardinal──▶ NarrationPack (phrasebook, battle storylets)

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
        world bridge (later): builds Setup + Dossier from World, applies Outcome
```

| Crate | Role | Depends on |
|---|---|---|
| `a2-battle` | Pack types, engine, rules, decision interface, doctrine AI | `a2-base`, `serde`, `postcard`, `blake3` (existing workspace deps) |
| `a2-battle-text` | Phrasebook, battle storylets, beat composer, prose realization | `a2-battle` |
| `a2-battlelab` (binary `battlelab`) | CLI: scenarios, duels, sweeps, explain, narrate, fuzz, bench, viewer | all of the above, `a2-cardinal` |
| `a2-cardinal` | Gains `battle` and `battle-text` compile targets | existing |
| world bridge | In `a2-sim` later; the only code that knows both sides | `a2-battle`, `a2-battle-text` |

Engine modules, layered by visibility: `pack` → `stats` → `anatomy` → `timeline` →
`pipeline` → `effects` → `statuses` → `perception` → `decide` → `engine` →
`record`. The text crate may use strings and the engine may not (names are IDs
and keys).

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
- **Tempo credits (optional, M5).** Exploiting a weakness or a precise opening can
  grant the actor, or a nominated ally, an immediate follow-up. Expressed as a
  transferable credit that schedules an early `Decide`, not as a separate turn system.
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
endurance, perception, will) feeds **derived stats** (speed, accuracy, carry
capacity, stamina maximum, bleed resistance, cast stability, ...). Derived stats form
an acyclic dependency graph, checked at compile time. Every stat query goes through
one stack: `base → flat → stage/percent → clamp`, with named stacking categories,
and returns the final value **and its contributing modifiers** for the trace.
Stackable combat modifiers (accuracy, evasion, damage dealt and taken) are
**categorical stages** with clamps, not free percentages, so AI can reason about
them and logs can explain them.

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
  `nerve-damage` (rare), `crush`, `burn`. A wound has a severity, a function penalty,
  a healing profile and a permanence flag. Equally valid variants are selected by a
  named stream only when several remain.
- **Capacities drive everything.** A two-handed weapon needs grip ≥ 2; a lost leg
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
- **Rage**: builds when hurt or when an ally falls; a high threshold applies a
  berserk status (damage up, defense down, retreat suppressed per doctrine).
- **Morale**: individual gauge plus a side-level cohesion value. Ally death, leader
  loss, overwhelming force, injuries and intimidation lower it; leadership, rally and
  victory raise it. Thresholds move a combatant to *shaken*, then *broken* (rout or
  surrender per doctrine and traits). Seeing an ally flee is itself an event.
- **Stress** persists after the fight and shifts later behavior through deterministic,
  trait-dependent threshold outcomes (no random affliction table).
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
  opportunity reactions.
- **Interception**: a defender can subscribe to attacks on a protected ally and step
  in if timing, reach and posture allow. Front-line integrity (protection for the rear)
  is derived from active protectors, not a magic meter.
- **Selectors** define lines, cones, chains, rows and zones over this topology, so AoE
  and friendly fire are real. **Forced movement and collision** work across bands and
  slots.
- Spectacular terrain stories (a doorway, a ledge, a bridge) come from authored zone
  features, not a coordinate system. A bespoke encounter topology can be added later
  for a specific boss without taxing every tavern brawl.

### 4.10 Perception and knowledge

Decisions consume a `CombatView`, never truth. It contains:

```
CombatView {
  self_exact_state,
  perceived_allies[]  (health and injury at the viewer's precision),
  perceived_enemies[] (observable equipment, injuries, stance, estimated bands),
  observed_intents[]  (telegraphs at the granularity the viewer can perceive),
  known_environment[],
  recalled_facts[]
}
```

It never contains hidden HP, unobserved cooldowns, true resistances, boss state-machine
state, unseen enemies, true intentions or any RNG state.

- **Telegraphs have quality**: observability, required perception or knowledge, and
  specificity ("raising a weapon" → "overhead attack" → "Skullsplitter, resolves in 22
  ticks"). The same cue gives a veteran an early, specific reading and a novice a vague
  one. An intent observation is a different event from the action's start.
- **KnowledgeFact** `(key, subject, value, confidence, provenance, last_confirmed)`.
  An ordinary combatant carries roughly **32–64** combat facts, evicted by salience ×
  confidence × recency. Specialists (scouts) have larger capacity as a capability.
  Rumors copy a fact with reduced confidence and altered provenance.
- **Two memories**: a tiny *instance* memory (this wolf favors its left) and durable
  *archetype* knowledge (wolves flank, ogres have long leap recovery), so fighting ten
  kobolds teaches something transferable.
- **Pattern memory and conditioning**: the last few enemy signatures and intervals
  (top 4–8) raise confidence in predictions; repeated tactics become predictable and
  counter-priority rises. This is how a party genuinely learns a boss.
- **Briefings** enter `Setup` from the world's beliefs, possibly wrong. A wrong
  briefing produces a wrong action and costs tempo or a life. Discoveries leave in
  `Outcome.learned` for the world to turn into beliefs.
- **The eyes overrule the word.** A fact definition may name one it `contradicts`
  (nothing both resists and is weak to the same thing). A combatant who becomes sure
  of one by observation drops the other if it was held on someone's word, and the
  `FactLearned` event names what it `overturned`. Two values of one fact about one
  subject exclude each other the same way.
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
  briefing does harm without any rule of its own.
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
ActionIntent = ability + target selection + aim + stance | Wait | Flee | Surrender
```

- **Doctrine** (content) has two layers: **ordered gambit-style rules** (condition,
  target selector, action; the first actionable rule wins; predictable and debuggable)
  and a **utility fallback** that scores a bounded candidate set of `(ability, target)`
  pairs from the ability's `intent` features and the actor's traits and risk weights.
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
  plus `run_to_end(deciders)` used for simulated fights. The log of submitted intents
  plus the seed is the replay. The human is never stripped of command involuntarily;
  fear and shock constrain what is *possible* and how well, not who decides.
- Candidate generation has a structural cap; ties end in ascending ID.

### 4.12 Builds and progression

A `Build` is compact: attribute allocation, picked spec nodes, ability slots,
per-family proficiencies. Principles:

- **Horizontal growth.** Late progression adds options and specialization, not
  unbounded stat inflation. A weeks-long single-floor life cannot afford geometric
  growth.
- **Proficiency by use** reduces startup, recovery and stamina cost or widens
  acceptable targeting, rather than mostly raising damage, with aggressive diminishing
  returns. Weapon-family proficiency gates sword skills.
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

The same Cardinal DSL parses all three; battle storylets use `anchor on
"<battle-event-kind>"` and read the **battle Log** as their history, with the same
bounded, indexed, typed matching described in STORYLETS.md §3.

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
evidence: [event ids], span, significance, tags }`. Significance is computed from
severity, irreversibility (severing, death), tempo swing, surprise (relative to what the
observer knew), social stakes (relationship weight, leader involvement) and rarity,
using authored weights per event kind and per storylet, exactly as chronicle kinds have
significance weights today.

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
  `out-of-fight`, `side-won`, `side-lost`, `was-endangered`, `survived`, `fell`, and
  `degree` (`is=` or `at-least=`, for blows).
- **Temporal predicates** relative to the anchor: `before`, `after`, `within` (with
  `ticks=`, optional for the first two) and `never`, each over `kind="<event kind>"`
  with optional `on=` (whom it happened to), `by=` (who did it), `count=` and
  `where="landed|missed"` on blows.

A storylet fires at most once per cast per battle. Its beat is told just after the moment
its anchor belongs to, and `present` keys name phrases whose people are the storylet's
roles.

### 5.4 Realization and voice

Prose is never stored in a storylet; `present` keys select **phrasebook templates**.

- **Specificity-ranked matching.** A template names the conditions it needs (event
  kind, damage channel, ability tag, part tags, severity band, weapon family, outcome
  degree, observer knowledge level); the most specific match wins, falling back
  gracefully. This is how a slash to the forearm, a slash to the neck and a slash that
  opens a bleed read differently.
- **Severity vocabulary** comes from resulting state, not raw numbers: grazed, cut,
  gashed, pierced, crushed, shattered, severed. Verb choice follows weapon and channel
  (slashed, cleaved, thrust, bashed) as the `strike` content does today; that content
  becomes the first phrasebook.
- **Location-aware.** Left or right limb, armor piece, and function ("her sword hand").
- **Knowledge-dependent.** The same event is phrased by the **viewpoint's** knowledge:
  a novice sees "a rapid diagonal cut"; a veteran sees "Horizontal Arc". Technique
  names appear only if the viewpoint knows them. Statuses are narrated as causal
  manifestations ("the shield rim caught him under the jaw; his next swing died before
  it began"), never as "Stun applied".
- **Viewpoint** is a choice: omniscient chronicler, a participant, or an observer, each
  with a different information and vocabulary set.
- **The dossier** is the narration crate's only view of the world: names, pronouns,
  trait tags, relationship tags between combatants, item provenance (maker, history),
  and prior-history tags ("survivor of the Burrow", "the drake that took Mei's arm").
  Pronouns come from the dossier; the default is they/them, never inferred from a
  name. The bridge fills the dossier from `World`; `battlelab` supplies synthetic ones.
  This is what lets a log say "the spear that Keiko forged" and "his old rival" without
  the narration crate knowing the world.
- **Voice from character.** Traits and morale select register: a cautious fighter
  "gave ground", a reckless one "threw himself forward" (pronouns per dossier).
- **Variation without randomness drift.** Phrase choice among equally specific
  candidates rotates deterministically from `(battle seed, beat id, local counter)` and
  avoids recent repeats. It uses its own keyed stream, never the engine's.

### 5.5 Composition, tiers, compression

- **Hierarchical compression.** Runs of low-significance events (grazes, parries,
  repositioning) collapse into one beat with counts ("three cautious exchanges") while
  the full typed log is retained for significant fights.
- **Tiers.** Headline (one line), summary (a paragraph of the top beats in causal and
  temporal order), full play-by-play. The viewer toggles tiers; a biography takes the
  headline of the highest-significance beats.
- **Ordering** follows time, but causal links pull a cause beside its effect ("the
  wound, then the blood loss, then the retreat").
- **Callbacks and foreshadowing.** A beat may reference an earlier beat in the same
  fight ("the shield Ren had already split") or a dossier history tag.

### 5.6 Promotion to the life simulation

Beats and rule facts are the only things that leave the narration/engine boundary:
rule facts affect relationships, reputation and morale via the bridge; beats above a
significance threshold become biography lines and chronicle events (a lasting injury, a
rescue, a cowardly flight, a boss kill), so the existing biography and story detectors
see combat as part of lives. Battle beats can themselves be matched by *world*
observe storylets ("rescued twice by the same person").

### 5.7 Compilation and tooling

Cardinal compiles the phrasebook and battle storylets into a `NarrationPack` with its
own ids and fingerprint. Static checks: every event kind, tag and part referenced
exists; every role is reachable from the anchor (no cross products); templates have all
their holes bound; every engine event kind has at least one fallback template (so no
event is ever silent). `battlelab` adds:

- `narrate` (scenario + seed → prose at a chosen tier and viewpoint);
- **coverage**: which events were narrated by which template/storylet, uncovered kinds,
  and templates never selected;
- **repetition and diversity metrics**: n-gram repeats, verb variety, beats per fight;
- **explain-this-line**: the storylet, cast, template and evidence events behind a
  sentence;
- a **conformance corpus** of fixtures asserting *coverage and structure*, not exact
  strings, so copy edits do not require re-approving anything.

## 6. Persistence and consequences

`Outcome.carryover` per combatant: vitality and blood, persistent gauges (fatigue,
stress, partial mana), **injuries** (part, wound kind, severity, permanence, healing
profile), lasting statuses, durability change **per equipment piece**, consumables and
coatings spent, proficiency gains from use, kills and assists, and learned facts.
Contribution accounting (damage shares, assists, last hit, rescues) feeds XP, danger
and envy rules. Loot and XP remain world-side.

- **Healing is slow and structural.** Rest mends bruises and light wounds; fractures,
  tendon and nerve damage need treatment or long time; severing is permanent unless
  content provides a prosthetic or regeneration. Potions and ordinary healing magic
  restore vitality, not structure.
- **Injury frequency is a calibration target**, to be set by simulation, starting from
  roughly **death : severe permanent injury : meaningful temporary injury = 1 : 2–4 :
  15–30**. Too frequent and adventuring stops or injury becomes banal; too rare and
  anatomy is decoration.
- **Prosthetics and the craft economy** close the loop: a severed arm leads to a smith
  and a changed fighting style (a new biography line). A made part stands for the lost
  part and everything below it, gives back only the capacities it was built for, has no
  flesh to wound, and can be knocked off; `Injury.prosthetic` carries it in and out.
- **Equipment wear drives the economy.** Armor and weapons carry per-piece integrity;
  repair quality depends on maker skill and materials; crafted items carry maker,
  material and repair provenance into the dossier ("the spear that pierced the boss was
  forged by...").
- **Reputation and loot rights.** Witnessed rescue, abandonment, cowardice, friendly
  fire and mercy become relationship and reputation updates through rule-level social
  events. Drops keep ownership claims and provenance; party doctrine decides division,
  so conflict after a fight can happen.

## 7. Determinism, recording, verification

- **Numeric policy.** Integer / fixed-point only; the float lint extends to
  `a2-battle`. One canonical rounding rule. Collections are `Vec` or `BTreeMap`; every
  tie ends in ascending ID. Derived-stat and trigger graphs are acyclic at compile time.
- **RNG.** Named streams from `a2_base::rng`, keyed by `(battle seed, tag, actor,
  per-actor action counter)`, with append-only tags (`aim`, `wound-variant`,
  `margin-perturbation`, `status-proc`, `doctrine-tiebreak`, ...). A cosmetic or new
  draw can never shift combat.
- **Log and Trace.** Unless the recorder is `Off`, the Log is produced: typed events with
  id, tick, causal parents and the intent / telegraph distinction. Two digests exist:
  `state_digest` (always) and `log_digest` (when a Log exists). The Trace (optional) records modifier
  provenance, margins, stream keys and values, thresholds, and layer-by-layer defense,
  so "why did I die?" and a **counterfactual death audit** ("no helmet → skull exposed;
  slowed → missed the recovery; potion interrupted") are generated from data.
- **Fast / full equivalence.** Routine fights run with the trace off and a compact log.
  A property test runs sampled battles both ways and requires identical terminal state.
- **Verification without pinned hashes** (see D28):
  - equality of two separate native runs for a list of battle scenarios, added as
    determinism cases next to the world seeds;
  - invariants: bounds on every gauge, no negative integrity, dead actors never become
    ready, a severed hand cannot hold an item, damage never repairs armor, timestamps
    never regress, causal log is acyclic, consumables are conserved, trigger depth cap
    is honored, permuting input order with fixed ids does not change the result,
    mid-battle snapshot and resume are identical, intent-log replay regenerates the log;
  - fuzzing random loadouts and bodies for panics, stalls and violations;
  - **trace diff**: replay identical fixtures across two engine versions and report the
    first *semantic* event divergence, not just final health.
- **Balance tooling** (`battlelab`): Monte Carlo seed sweeps; doctrine-vs-doctrine and
  build-vs-enemy tournaments recording the whole consequence vector (win, injury, death,
  permanent loss, resource burn, combat length, flee rate); an **effect-budget report**
  that normalizes each ability to expected tempo, damage, control, defense and resource
  impact and flags outliers (an anomaly detector, not an auto-balancer); **dominant
  strategy search** that flags actions and loadouts that win across unrelated matchups; a
  distribution dashboard (wound locations, death causes, status uptime, event diversity).
  Balance is judged on distributions, never on win rate alone.

## 8. Content and authoring

Content lives in `content/rules/battle/` (rules) and `content/rules/text/` (narration), each
with its own compile target, ids and fingerprint, independent of the world pack until
the bridge exists. Planned tables: attributes, derived stats, damage channels, gauges,
body plans and parts, wound profiles, armor and weapon families, equipment, abilities
(effects inline), statuses, environment states, doctrines, species, specs and builds,
encounter scripts, phrasebooks and battle storylets.

The authoring burden is the largest practical risk, so: **inheritance** (`extends`) for
weapon families, species and roles; **templates**; and a Cardinal **linter**:
trigger and derived-stat cycles, unreachable or unaffordable abilities, statuses with
no way to apply or remove them, abilities with no machine-readable `intent`, telegraphs
nobody can respond to, uncovered body-part references, overflow, build nodes dominated
on all axes, and damage-per-tick outliers.

Bosses are not special engines. They are large body plans with part graphs, several
ActionSources, doctrines with phase predicates, exposure windows and event-storylet
scripts. No categorical immunity: stronger layers, odd anatomy, resistance and control
protection instead. Size is a `scale` on a species' gauges (their maxima and what they
recover per upkeep); the lint refuses a species tagged `boss` that lacks the poise or
shock gauge, or that has a technique taking control off itself.

## 9. The world boundary

The bridge is the only code that knows both worlds.

- **In:** `Setup` and `Dossier` are built from `World`: stats, equipment with condition,
  build, consumables, party, sides and objectives, zone, the briefing from beliefs, and
  the battle seed derived from `(world seed, episode, encounter index)`. The battle pack
  travels beside the world pack (`World::new(&content, &battle_pack, seed)`), and a
  Cardinal cross-pack check ties every world monster, weapon and armor kind to a battle
  counterpart by explicit `mirrors` declarations.
- **Out:** carryover (§6), rule-level social events, contribution accounting, learned
  facts, the Log, beats above the significance threshold, and the optional Trace.
- Player state gains persistent injuries, stress and a build; each needs a size note in
  the memory budget. Existing `Policy` (`potion_below`, `retreat_below`) maps onto
  doctrine parameters, so current agents keep working through the bridge.
- Simulated episodes stay atomic (resolved at completion). A human encounter uses the
  pause API.
- **Bosses.** The bridge's `boss` block ties a world boss to a species and says what
  its phases are as a fight: for each of the world's own thresholds, a doctrine, an
  optional lasting status, and how many of the world's sentinels arrive (optionally
  for every so many who came against it). It also maps the world's pattern names to
  technique tags and broken parts to the items they yield. `BossBridge::script` turns
  that into the fight's script. What a group believes of a phase enters as knowledge
  of the techniques carrying that pattern's tag; `Carryover.broken` says which parts
  ended the fight past use. An attempt is kept like any fight (`sim::boss`).
- `BattleRecord` / `BattleStep`, the world's combat metrics and `sim::combat` are
  replaced. The report's battle sheet is rewritten to read the new Log, Trace and
  beats, which also removes combat rules from the report.

## 10. Milestones

The ordered, checkable version with acceptance gates is **Part II §II.3**. Summary:

| # | Milestone | Proves |
|---|---|---|
| M0 | **Kernel**: integer policy, ids, RNG tags, scheduler, events, reducer, Log and Trace, battle determinism cases, trace diff, `battlelab` skeleton | The loop and tooling |
| M1 | **Vertical-slice duel** with anatomy, armor, phased timeline, guard/dodge/called shot, bleed, fracture, severing; **and a first narrator** | Two swordsmen already produce an injury story |
| M2 | **Decision layer**: `CombatView`, gambit rules plus utility, retreat, surrender, knowledge store | Autonomous agents can use the rules |
| M3 | **Party combat**: range bands, formations, engagement, interception, morale and rout, friendly fire | A readable 3v3 |
| M4 | **Skill vocabulary**: statuses, gauges, triggers, sword skills, spells, consumables; linter; **first battle storylets** | New content is data |
| B1 | **Bridge v1**: ordinary world encounters on the new engine, persisted injuries, recalibration | Integration, early enough to feel real |
| M5 | **Knowledge warfare**: graded telegraphs, learnable signatures, misinformation, conditioning | The thing that makes this game |
| M6 | **Persistence**: healing, prosthetics, provenance, stress, reputation, speech acts, biography promotion | Battle participates in lives |
| M7 | **Boss and raid layer**; old resolver removed | The Floor 1 boss on the new engine |
| M9 | **Human interface**: pause API, protocol types, MCP | The human plays by the same rules |
| M8 | **Industrialize**: tooling, dashboards, authoring guide, demo gallery | Authoring at volume, and a finished product |

A first narrator in M1 is deliberate: narration is how the owner will *feel* whether a
mechanic is good, so it must exist from the first duel.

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
| Magic | Engine and test pack support spells; Floor 1 content ships none | Aincrad canon is sword skills | Floor 1 gains a magic fiction |
| Victory | Objective-based per side, not only "all enemies dead" | Source of many stories | — |
| Speed | Ordinary action-rate band ~0.7×–1.4× plus recovery floors | Speed multiplies everything | — |
| Knowledge | Instance + archetype memory; qualitative expert knowledge; 32–64 facts | Bounded memory, transferable learning | — |
| Engine count | One engine, fast and full modes tested equal | No semantic drift | — |
| Verification | No pinned hashes; self-consistency, invariants, trace diff, distribution sweeps | D28 | — |
| Narration | Built on storylets: observe → beats, offer → speech acts, event → encounter scripts; engine emits no prose | Reuses proven machinery and guardrails | — |
| Bridge timing | Bridge v1 (all encounters) after M4; boss on the new engine at M7 | World feedback early | Engine churn makes early bridging costly |

## 12. Risks, pitfalls and open content questions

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

**Open content and setting questions** (not engine decisions)

1. ~~Does Floor 1 ship magic?~~ **Decided:** the engine supports it and the test pack
   exercises spells (M4), but Floor 1 content ships sword skills, items and thrown
   consumables only; adding Floor 1 spells later is a content change.
2. ~~Do prosthetics exist?~~ **Decided:** yes, made by smiths (M6).
3. Concrete lethality and injury numbers: set by `battlelab` sweeps, not by intuition.
4. Which Floor 1 monsters get distinctive anatomy and doctrine first (the boar, wolf,
   Nepent, kobold family, the boss)?
5. Extent of environmental zone features on Floor 1 (doorways, a ledge in the boss room)?

## Appendix A. Research ledger

Numbers refer to the catalog in the survey. **Core** = in the engine's first-class
vocabulary; **Option** = expressible as content and shipped when a milestone needs it;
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
one-more as transferable tempo credits (M5), 18 multi-slot sequences for sword-skill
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

**Balance and tooling (193–204).** All *core*, ordered by when needed: replay tests and
named-stream tests (M0), invariants and linter (M1+), seed sweeps and tournaments (M2+),
trigger-loop detection and trace diff (M0+), effect-budget, dominant-strategy search and
dashboards (M8), fast/full equivalence (non-negotiable from M0). → §7.

**Deferred or rejected primitives.** Arbitrary replacement-effect rules (MTG style):
rejected until content proves necessity, because unrestricted "instead" rules turn a
data engine into a language. Zones for hand/deck economies: deferred, not modeled. True
map surfaces: handled as zone tags on range bands.

## Appendix B. Parking lot

Further research and brainstorm output goes here, each entry naming its source, what it
adds, and whether it maps to an existing primitive or needs a new one.

-

---

# Part II. Execution plan

**To implement BATTLE.md, follow this part.** Part I is the specification. This part
turns it into an ordered, checkable, unattended build with measurable acceptance
gates. If the two ever disagree, Part I's principles (§2) win and the disagreement is
recorded in the deviation log (§II.7).

## II.0 Operating contract for the implementing agent

You are working unattended. Nobody will answer questions. Finish the whole plan.

**Prime directive.** Reach the Definition of Done (§II.5) by completing milestones in
order, each ending in a green gate run and a commit. A milestone is done only when
every acceptance item for it passes by running the stated command, not by inspection.

**Read first, every session.** `AGENTS.md`, this file, `docs/battle/PROGRESS.md` (the
checklist you maintain), `docs/battle/DEVIATIONS.md`, and the code you are about to
touch. Then pick the first unchecked task and continue.

**Operating loop (per task).**
1. Read the relevant spec section and contract (Appendix C).
2. Write the failing test or scenario first when behavior is clear.
3. Implement the smallest change that passes it, in the layer the spec assigns.
4. Run the narrowest check (the test, then the crate), then widen to the gates.
5. Tick the task in `PROGRESS.md`, and commit when a coherent unit is green.

**Autonomy rules.**
- Never stop to ask. Resolve ambiguity with the smallest reversible assumption, and
  append it to `docs/battle/DEVIATIONS.md` (what, why, how to undo) in the same commit.
- Never block on a failing target number. If an honest implementation misses a
  calibration bound, tune **content** (data), not the test. Acceptance bounds live as
  named constants in one file, `crates/battlelab/src/bounds.rs`. A bound may be changed only
  in a commit that contains no other code or content change, and only together with
  `docs/battle/evidence/<name>.json` holding the before/after sweep output that shows the
  bound unreasonable (for example binomial noise larger than the tolerance), plus a
  DEVIATIONS entry. Missing a bound is never grounds to relax it.
- Never weaken, delete or skip a test to make it pass unless the test is wrong, and
  then say so in the commit and log. Tests of removed old combat code are replaced, not
  dropped: log old intent → new test in `docs/battle/TEST-MIGRATION.md`.
- Never add a dependency that is not already in the workspace. `a2-battle` and
  `a2-battle-text` use only `std`, `serde`, `postcard` and `blake3`; native tool crates
  (`a2-battlelab`, Cardinal) may also use the workspace's existing `lexopt`, `serde_json`,
  `kdl`, `miette` and `rayon`. (AGENTS.md: new dependencies need approval; none is
  available.)
- Never run a formatter. Never `git push`. Never rewrite published history.
- Keep every commit building with `cargo test --workspace` green. The only exception is
  inside B1 and M7, where up to three consecutive commits may be red (subject starting
  `WIP-RED:`) while the old path is replaced; the sequence must end green.
- Obey every AGENTS.md hard invariant: determinism, no floats in the deterministic
  crates, no `HashMap`/`HashSet` in anything affecting results, no wall clock, no
  protagonist exceptions, agents decide from views, decision and mutation separated,
  one definition per verb, dense content IDs with committed `ids.lock`.
- Code comments say why, are self-contained, and never cite plan sections, milestones
  or documents.

**Failure protocol.** If a task fails after three honest attempts: (1) write the
smallest reproduction as a test, (2) simplify the design within the spec's own
primitives (never add a special case), (3) if still blocked, implement the narrowest
version that satisfies the acceptance item, log the gap in DEVIATIONS.md with a
`FOLLOW-UP` tag, and move on. Do not leave a milestone half-done: either its gates
pass or it is marked `PARTIAL` with each failing item listed, and later milestones
may not rely on the missing piece.

Gate G6 can never be `PARTIAL`. It compares two separate native runs of every case;
the `wasm32-wasip1` comparison this plan first asked for was dropped with the target
(DECISIONS D52), so nothing about the environment can block it.

**Subagents.** You may delegate independent, well-bounded work (content authoring,
test writing, doc updates) to subagents with full context in the prompt, and review
their diffs yourself. You own integration and the gate runs.

**Commit protocol.** Commit at the end of every task group that leaves gates green.
Message: imperative subject, a short body saying what and why, and the attribution
line the harness specifies. Content or format changes say so. Never mention
milestone numbers in code comments (messages may).

**Progress file.** Create `docs/battle/PROGRESS.md` in M0 as a checklist mirroring the
tasks below (`- [ ] M1.3 ...`). Tick as you finish. Add a dated one-line note for each
milestone gate run (commands passed, key metrics). This file is how a fresh session
resumes.

**Review artifacts.** At each milestone gate, generate human-review artifacts under
`runs/battle-review/<milestone>/` (gitignored): narrated sample fights (text and HTML),
sweep summaries, bench output. Add a 5-line summary and the artifact paths to
`docs/battle/REVIEW.md`. These are for the owner to look at later; do **not** wait for
feedback.

**Documentation duties** (part of each milestone, not a final cleanup):
`docs/STRUCTURE.md` and `AGENTS.md` layout blocks gain new crates when created;
`docs/DECISIONS.md` gets an entry for the scope change (M0) and for each contract that
changes; `docs/mvp/*` statements made false by the work are updated in the milestone
that falsifies them, saying which of code or doc was wrong.

## II.1 Repository layout to create

```
crates/battle/            a2-battle        engine (wasm-ok, no World)
crates/battle-text/       a2-battle-text   phrasebook, battle storylets, composer, sheet fragments
crates/battlelab/         a2-battlelab     CLI (binary `battlelab`); bounds in src/bounds.rs
content/rules/battle/           rules pack source (KDL) + ids.lock
content/rules/text/      narration pack source (KDL) + ids.lock
tests/battle/scenarios/   scenario files (KDL), the shared fixture set
docs/battle/              PROGRESS.md, DEVIATIONS.md, TEST-MIGRATION.md, REVIEW.md,
                          BENCH.md, AUTHORING.md
crates/cardinal/src/battle.rs   battle and battle-text compile targets
```

Compile-target rule: the world compiler writes its lock to the pack directory's parent;
the shared compiler module takes the lock path as a parameter, so a battle pack's lock is
`<pack dir>/ids.lock` and never collides with `content/ids.lock`.

## II.2 Quality gates (run at every milestone gate)

Run all of these; every one must pass. `battlelab check` is the single umbrella that
milestones extend, so there is always one command that says "the battle system is
healthy".

| Gate | Command |
|---|---|
| G1 build | `cargo build --workspace --all-features` |
| G2 lint | `cargo clippy --workspace --all-targets --all-features -- -D warnings` |
| G3 float ban | `cargo xtask lint-floats` (extended to cover `crates/battle` and `crates/battle-text`) |
| G4 tests | `cargo test --profile iteration-test --workspace --all-features` |
| G5 wasm builds | `make wasm-check` (extended to include `a2-battle` and `a2-battle-text`) |
| G6 determinism | `cargo xtask determinism` (extended with battle scenarios) |
| G7 contracts | `cargo xtask codegen --check`, only if `crates/protocol` changed |
| G8 umbrella | `cargo run -p a2-battlelab --release -- check` |
| G9 docs | `cargo run -p a2-battlelab --release -- check --docs` |

`battlelab check --docs` verifies mechanically: every crate in the workspace appears in the
`AGENTS.md` and `docs/STRUCTURE.md` layout blocks; `PROGRESS.md` has no unticked task in a
milestone it marks complete; every `DEVIATIONS.md` entry has a valid tag and all four
fields; every test listed in `TEST-MIGRATION.md` exists.

`battlelab check` (default, fast suites, target under 5 minutes) runs: content lint of both packs, all invariant and property suites,
every scenario twice natively with equal digests, fast/full equivalence on sampled
battles, view-leak tests, narration coverage and structure checks, and prints a
one-line summary per suite plus a nonzero exit on any failure. Heavy sweeps (2,000-seed
sweeps, 10,000-duel runs, 5,000-fight property tests, the 2,000-battle equivalence run)
sit behind `check --full`; each milestone's acceptance says which it needs, and the
milestone gate runs `--full`. Each milestone adds its suites to the right tier.

## II.3 Milestones

Each milestone lists **Deliver**, ordered **Tasks**, and **Acceptance**. Numeric
acceptance bounds are targets for seeded sweeps (`battlelab sweep <scenario> --seeds
1..2000 --json`); tune content to meet them. "Win rate" excludes timeouts, and timeouts
(structural limit hit) must stay under 1% unless a scenario states otherwise.

### M0. Kernel

**Deliver.** The three new crates compiling for native and wasm; the scheduler, event
types, reducer, Log and Trace, keyed RNG tags; a minimal rules pack and its compile
targets; the scenario format and loader; determinism wiring; trace diff; a `battlelab`
skeleton; the start-state record and the old-responsibility table.

**Tasks.**
- [ ] M0.0 *Start state.* On the clean tree run G1–G6, then
  `worldlab batch --seeds 1..20 -o runs/baseline-pre-b1` and the memory audit
  (`cargo run -p a2-worldlab --features memory-audit -- audit-memory
  runs/baseline-pre-b1/s1`). Save `docs/battle/baseline-pre-b1.json` (schema in B1.0).
  Record any gate that is already red in DEVIATIONS.md and do not fix unrelated reds.
  Known when this plan was written: 20/20 seeds clear the floor in 13–53 days; hard gates
  in `evaluation.json` pass with memory at 58,566 B per player of 65,536, chronicle at
  985 of 2,048 B per player-day, and the slowest seed at 4.5 s in the iteration profile
  against a 5 s release gate. These leave little headroom: see B1.4 and B1.A5.
- [ ] M0.1 Create packages `a2-battle`, `a2-battle-text` and `a2-battlelab` (binary
  `battlelab`); add them to the workspace, the float lint, `make wasm-check` (the first
  two) and the layout docs. `a2-battle` and `a2-battle-text` depend only on `a2-base` (and
  `a2-battle` for the text crate) plus the existing workspace deps `serde`, `postcard` and
  `blake3`; no `kdl`, no clock. A test in `battlelab check` asserts, via `cargo metadata`,
  that `a2-battle` never depends on `a2-sim`, `a2-content` or `a2-cardinal`.
- [ ] M0.2 Ids; numeric helpers. Add `ceil_div` to `a2_base::fixed` (a base-crate addition:
  unit tests and a DECISIONS entry) and build the single `scaled` rounding rule on it.
  `RngTag` (append-only, Appendix C.3) and `stream` wrappers over `a2_base::rng::stream`.
- [ ] M0.3 Scheduler (§4.1): occurrence queue ordered by `(tick, phase priority, source
  id, event id)`; `ActionSource`; phased-action skeleton; structural limits and the
  recorded stalemate result.
- [ ] M0.4 `Event`/`EventKind` (Appendix C.2), `Log`, reducer, causal parent links, and the
  two digests defined in C.1 (`state_digest` always, `log_digest` unless `Recorder::Off`).
- [ ] M0.5 `Trace` records and `Recorder` (`Off`, `Log`, `Full`) with the invariant that
  recorder choice never changes the outcome.
- [ ] M0.6 Cardinal. (a) Extract the KDL reading, source-node errors, dense-id assignment
  and lock handling out of the world compiler into a shared module parameterized by
  category list, field allow-lists and lock path; prove floor1 is unchanged by a test that
  the compiled pack fingerprint and `content/ids.lock` are byte-identical before and after.
  (b) `compile_battle(dir)` with its lock at `<dir>/ids.lock`. (c) `compile_scenarios`.
  (d) CLI: `a2-cardinal build-battle <dir> -o battle.pack` and `a2-cardinal
  build-scenarios <dir> --battle-pack battle.pack -o scenarios.pack`, postcard with a magic
  and `BATTLE_PACK_FORMAT` / `SCENARIO_FORMAT` header like world packs. The runtime never
  parses KDL.
- [ ] M0.7 Minimal `content/rules/battle/` (one channel, one humanoid body plan, one weapon
  family, one basic attack, a vitality gauge, one doctrine `swing`); the scenario format
  (Appendix D) with the five M0 scenarios of C.7.
- [ ] M0.8 `battlelab digests --seed <n>` prints one digest per scenario flagged
  `determinism`. `cargo xtask determinism` runs it for seeds 1,2,3,42,1337 in two
  separate processes each, printing `battle <name> seed <n> <digest>`. (First built as
  an `a2-runner battle` mode compared under wasip1 as well; see DECISIONS D52.) The
  world-seed lines and `make determinism` behave exactly as before. The Makefile `content` target
  also builds the battle packs, and every new target is added to `.PHONY` and `make help`.
- [ ] M0.9 `battlelab`: `run`, `check`, `trace-diff`, `bench` (the only place a clock is
  used), with `check` split into fast suites (default) and `--full`.
- [ ] M0.10 `docs/battle/*` created; `RESPONSIBILITIES.md` seeded from §II.4a; DECISIONS
  entries (scope change, new crates, `ceil_div`, the removal of old-combat duties as they
  occur); `PROGRESS.md` mirrors this plan.

**Acceptance.**
- A0.1 G1–G9 pass.
- A0.2 Unit tests: the scheduler breaks ties by ascending id and is independent of
  insertion order (200 shuffled permutations); `scaled` matches a table for rates 500–2000
  and never returns 0 for positive input; adding a draw in one RNG stream leaves another
  stream's outputs unchanged.
- A0.3 Property test over 500 random tiny scenarios: `state_digest` is identical for
  `Recorder::Off`, `Log` and `Full`, and `log_digest` is identical for `Log` and `Full`.
- A0.4 `cargo xtask determinism` prints the five M0 scenarios × 5 seeds; the
  world-seed lines are unchanged.
- A0.5 `battlelab trace-diff` on two runs of one scenario prints `identical`; on a scenario
  with one changed content number it prints the first diverging event index and kind
  (a test).
- A0.6 Floor1 compiles to the same fingerprint and the same `ids.lock` as before M0.6.
- A0.7 `battlelab bench` writes a baseline to `docs/battle/BENCH.md`, including the
  Off : Log : Full cost ratios.

### M1. Vertical-slice duel (and first narrator)

**Deliver.** Two humanoids fight with anatomy, armor, phased attacks, guard, dodge, a
called shot, stamina, bleeding, fractures, severing and death, narrated into readable
prose, with `explain`.

**Tasks.**
- [ ] M1.1 Attributes and derived stats with the modifier stack and provenance (§4.3);
  derived-stat acyclicity check in Cardinal.
- [ ] M1.2 Body plans and part graph, capacities, categorical wounds, condition ladder,
  vitality, blood and shock gauges, thresholded severing, downed state with bleed-out,
  stabilization (§4.4).
- [ ] M1.3 Defense layers: avoidance, guard/parry, per-part armor with coverage,
  ablation and penetration axes, damage channels (slash, pierce, blunt) (§4.5).
- [ ] M1.4 The hit pipeline stages 1–13 (§4.6) with the margin ladder, aim and called
  shot, helpless-skips-avoidance, state-based fixed-point stabilization.
- [ ] M1.5 Phased abilities: basic attack set per weapon family, guard, dodge, called
  shot; stamina costs and stamina-debt recovery; interrupts by stagger.
- [ ] M1.6 Minimal doctrine ("swing"/"guard when low") and `Decider` trait; no
  utility yet.
- [ ] M1.7 Content: humanoid, 3 weapon families (edged, pierce, blunt), armor pieces for
  head/torso/arms/legs in cloth/mail/plate, 6 wound kinds.
- [ ] M1.8 `a2-battle-text` v0: phrasebook templates for every event kind (severity
  vocabulary, weapon verbs, location-aware, no storylets yet), composer with tiers
  headline/summary/full, dossier struct with they/them default.
- [ ] M1.9 `battlelab`: `narrate`, `explain <scenario> --seed --event`, `sweep`, `html`
  (a standalone page embedding the shared stylesheet from
  `crates/worldlab/src/report/style.css` via `include_str!`). Extend that stylesheet,
  through its existing tokens, for any battle class it lacks (`.calc`, `.hp` details).
- [ ] M1.10 Scenarios and the relation tests below as `battlelab check` suites.

**Acceptance** (sweeps over seeds 1..2000):
- A1.1 G1–G9 pass.
- A1.2 *Fairness.* `duel-mirror` (identical builds, sides swapped by seed parity): each
  side wins 44–56%; timeouts < 1%.
- A1.3 *Armor monotonicity.* `duel-armor-ladder` (defender wears 0,1,2,3,4 covered
  pieces), seeds paired across steps (common random numbers): mean vitality lost per
  attacker hit strictly decreases per step; defender win rate is non-decreasing per step
  within 6 percentage points (the 2,000-seed noise on a difference of two win rates is
  about 2.2 points one sigma, so tighter tolerances fail spuriously).
- A1.4 *Channel identity.* In `duel-channel-matrix`, with probabilities measured **per
  landed hit on a limb part**, and each cell having at least 200 such hits and a nonzero
  numerator: P(sever | edged vs unarmored) ≥ 3× P(sever | blunt vs unarmored);
  P(fracture | blunt) ≥ 2× P(fracture | edged); against plate, blunt's mean armor ablation
  exceeds edged's; against mail, pierce's mean direct penetration exceeds edged's.
- A1.5 *Speed.* In `duel-speed` (rate 0.7, 0.8, 1.0, 1.2, 1.4 vs 1.0): win rate is
  strictly increasing in rate; actions per 1000 ticks scale with rate within 5% over the unclamped rates (ceiling
  rounding on short phases makes 3% unattainable).
- A1.6 *Anatomy invariants* (property tests over 5000 random fights): a severed grip
  part never later holds an item; a two-handed ability is unavailable with grip < 2; a
  destroyed vital part leads to death within a bounded tick count; dead actors never
  become ready; bleed with no treatment never improves vitality; stabilization stops
  blood decline.
- A1.7 *Explain.* `battlelab explain duel-mirror --seed 7 --event <hit>` prints, in order,
  the margin ladder inputs, location, each defense layer's contribution, penetration,
  wound and capacity change, each traceable to the Trace (a test parses it).
- A1.8 *Narration coverage.* Every `EventKind` has a fallback template (a test iterates
  the enum); 100 narrated mirror duels contain no unresolved placeholder, no unescaped
  name, every wound/sever/death event appears in the full tier, and the summary tier is
  ≤ 40% of the full tier's sentence count. In any single narration, no sentence repeats
  more than twice, and a fight with ≥ 20 hits uses ≥ 6 distinct hit verbs.
- A1.9 *Fast/full equivalence* holds for all M1 scenarios.
- A1.10 `battlelab bench` records the new baseline; `Recorder::Off` costs at most half of
  `Full` per fight on `duel-mirror` (a ratio, so machine noise cancels).

### M2. Decision layer

**Deliver.** `CombatView`, perception projection, gambit rules plus utility, traits and
risk weights, retreat/surrender/flee, small knowledge store, objectives, sweeps.

**Tasks.**
- [ ] M2.1 `Observation` projection and `CombatView` (§4.10) built only from observable
  state; engine never passes truth to a `Decider`.
- [ ] M2.2 Doctrine content type: ordered gambit rules and utility fallback over a bounded
  candidate set from ability `intent` features; ties end in ascending id.
- [ ] M2.3 Trait/risk parameters; doctrines `bold`, `cautious`, `opportunist`,
  `wolf-pack` (later), `kobold-guard` (later).
- [ ] M2.4 Per-side objectives and results; flee, rout hook, surrender (accept/refuse by
  belief), incapacitated actors remain entities.
- [ ] M2.5 `KnowledgeFact` store with capacity, eviction by salience × confidence ×
  recency; instance and archetype memory (§4.10).
- [ ] M2.6 `battlelab sweep` supports doctrine matrices; leak test harness.
- [ ] M2.7 Narration: viewpoint selection (omniscient, participant) and knowledge-
  dependent phrasing hooks (technique names only if known).

**Acceptance.**
- A2.1 G1–G9 pass.
- A2.2 *View leak test.* Two battles that differ only in unobservable truth (exact enemy
  vitality inside the same health band, enemy hidden gauges, enemy doctrine id, an
  unobserved cooldown) produce byte-identical `CombatView` sequences and identical
  decisions when the same events have been observed.
- A2.3 *Doctrine relations* in `duel-doctrine-matrix` (bold, cautious, opportunist
  pairwise, 2000 seeds each): cautious flee rate exceeds bold by ≥ 10 percentage points;
  bold death rate ≥ cautious death rate; no doctrine wins >70% against every other.
- A2.4 *Candidate bound.* Decision cost is bounded: a test with 40 abilities available
  evaluates at most the structural candidate cap and returns deterministically.
- A2.5 *No stalls.* Across 10,000 duels (a `--full` suite), structural-limit stalemates
  < 0.1% (this scenario family overrides the 1% default).
- A2.6 *Surrender and flee* produce the right objective results and leave the actor as a
  living entity in `Outcome` (tests for each).
- A2.7 Viewpoint test: the same fight narrated from a novice and a veteran differs in
  technique naming only where knowledge differs (structural assertion).

### M3. Party combat

**Deliver.** Range bands, formations, engagements, interception, assist, leadership and
orders, morale and rout, revive/stabilize, friendly fire, area selectors.

**Tasks.**
- [ ] M3.1 Range bands, formation slots, facing relations, bounded engagements, reach
  (§4.9); movement as timed actions.
- [ ] M3.2 Selectors: single, row, lane, cone, line, chain, zone, self, ally; friendly
  fire; forced movement and collision.
- [ ] M3.3 Reactions: guard, parry, intercept, opportunity attack, counter, with bounded
  depth and canonical trigger ordering (§4.1, §4.6).
- [ ] M3.4 Morale gauge, side cohesion, thresholds, rout and rally, leader orders as
  utility modifiers (§4.8, §4.11).
- [ ] M3.5 Downed rescue and stabilize/revive actions; threat as AI belief.
- [ ] M3.6 Rule-level social events (`AllyRescued`, `AllyAbandoned`, `FriendlyFire`,
  `MercyShown`, `Surrendered`) emitted into `Outcome.social`.
- [ ] M3.7 Doctrines for wolf pack, kobold squad; scenarios `party-3v3-wolves`,
  `party-vs-kobolds`.
- [ ] M3.8 Narration: causal ordering and exchange compression (§5.5).

**Acceptance.**
- A3.1 G1–G9 pass.
- A3.2 *Interception.* In `party-guarded-rear`, enabling a front-line protector reduces
  mean damage to the rear member by ≥ 30% versus no protector.
- A3.3 *Engagement.* Leaving melee without disengaging provokes an opportunity reaction in
  100% of eligible cases (property test); fleeing success rate falls as enemy count rises.
- A3.4 *Area selectors.* A cone/line/chain test hits exactly the actors the topology
  defines, including allies in line (friendly fire occurs and is recorded).
- A3.5 *Morale cascade.* In `party-leader-death`, scripted removal of the leader at a fixed
  tick leads, deterministically for a given seed set, to a rout by ≥ 1 member within a
  bounded time in ≥ 60% of seeds; with a rallying leader present the rout rate is ≥ 25
  points lower.
- A3.6 *Social events* are emitted exactly once per qualifying situation and carry causal
  parents (tests).
- A3.7 `party-3v3-wolves` (level-appropriate) yields player-side win rate in 55–85%, death
  rate per player 3–20% per fight, timeouts < 1%.
- A3.8 Narration of a 3v3 summary-tier output is ≤ 12 sentences and contains every death,
  severing, rout and rescue event.

### M4. Skill vocabulary and battle storylets (first set)

**Deliver.** Statuses, gauges with thresholds, triggers, cooldowns and charges, sword
skills with telegraphs, spells (in the test pack), consumables, thrown items, coatings,
the Cardinal linter, and the first ~10 observe storylets.

**Tasks.**
- [ ] M4.1 Generic `Status` (§4.8): stacking, duration, modifiers, periodic effects,
  triggers; control resistance and post-control immunity; tiny depth-capped environment
  reaction table.
- [ ] M4.2 Gauges shipped: stamina/fatigue, focus, mana, shock, poise, momentum, rage,
  stress; thresholds applying statuses.
- [ ] M4.3 Effects (§4.7) including Treat vs Heal, Move/Push, Summon, Reveal, If, Repeat;
  trigger depth cap and canonical ordering.
- [ ] M4.4 Ability system: tags, costs, phases, requirements, telegraph cues with
  specificity, interrupt/refund policy, cooldowns, charges, once-per-battle.
- [ ] M4.5 Items as abilities: potion (slow, interruptible, vitality only), bandage
  (Treat bleed), bomb (thrown AoE), smoke, net, coatings; equipment switching with draw
  time and free hands.
- [ ] M4.6 Content: ≥ 7 statuses (bleed, poison, burn, stun, slow, haste, silence),
  ≥ 4 sword skills with telegraphs and recovery windows, ≥ 2 spells (test pack),
  ≥ 3 consumables, reactions guard/parry/intercept.
- [ ] M4.7 Cardinal linter (§8): derived-stat and trigger cycles, unreachable or
  unaffordable abilities, statuses with no apply/remove path, abilities lacking `intent`,
  telegraphs no observer can respond to, build-node dominance, overflow, effect-budget
  outliers (report only).
- [ ] M4.8 Battle storylet engine in `a2-battle-text` (§5.1–5.3). This is a **new engine
  with the existing surface syntax**: the world's storylet matcher uses sim registry
  functions and cannot be reused. Cardinal's battle-text target accepts the `observe` kind
  now and `offer` / `event` kinds at M6 / M7 (the world pack still rejects `event`).
  `observe` kind with anchors, bounded role casting over the causal event graph, temporal predicates, beats
  with significance; compile target `content/rules/text/`; coverage tooling.
- [ ] M4.9 First observe storylets: first-blood, rescue, last-stand, disarm, comeback,
  telegraph-punished, friendly-fire, rout-cascade, ironic-reversal, near-miss-spoil.
- [ ] M4.10 Phrasebook v1: specificity-ranked templates, deterministic rotation avoiding
  recent repeats, callbacks (§5.4–5.5), `strike` content imported into the phrasebook.

**Acceptance.**
- A4.1 G1–G9 pass.
- A4.2 *Linter.* Deliberately broken fixture packs (a trigger cycle, a derived-stat cycle,
  an unaffordable ability, a status that can never be removed, an ability lacking
  `intent`) are each rejected with a file/line error; the real pack lints clean.
- A4.3 *Trigger safety.* A fixture with mutual retaliation terminates at the depth cap and
  records a `TriggerCapped` event; no infinite loops in 5,000 fuzzed fights.
- A4.4 *Status semantics.* Property tests: stun cancels or delays queued occurrences of
  its target; slow lengthens durations by exactly `scaled`; a barrier absorbs before
  anatomy; silence blocks exactly the tagged abilities; post-control immunity prevents
  chain-stun (a 200-fight stun-spam scenario never exceeds the cap on stunned ticks).
- A4.5 *Items.* Potions never repair a fracture or a severed part (property); bandages
  stop bleed; interrupting a drink wastes the potion per its refund policy.
- A4.6 *Telegraphs.* An interruptible sword skill started at tick T is cancelable only
  between startup and resolve, and recovery is a punish window (a scenario shows a
  counter during recovery succeeds ≥ 2× as often as during neutral).
- A4.7 *Storylet engine.* Each of the ten storylets has a positive fixture (a crafted log
  producing the beat with the right cast) and a negative fixture (near-miss that must not
  match). Role casting is bounded (≤ 4 roles, ≤ 16 candidates each).
- A4.8 *Narration quality metrics.* Definitions: the narration pack's `beat-threshold` is
  400 (on a 0..1000 significance scale). An event is *covered* if its id is in the evidence
  of a beat that the tier prints. The corpus is 50 seeded fights from each of four
  scenarios (`duel-mirror`, `party-3v3-wolves`, `party-vs-kobolds`, `party-leader-death`).
  Requirements: every event kind is narrated by some template; the summary tier covers
  ≥ 90% of events with significance ≥ threshold; ≥ 8 distinct beat kinds appear across the
  corpus and each of the ten storylets fires in at least one fixture; no identical
  consecutive sentences; repeated-sentence share per fight < 10% in the full tier. These
  metrics must also hold with the explain view available for every sentence (A4.9), and the
  fixture tests of A4.7 are the structural check that metrics are not satisfied by padding.
- A4.9 `battlelab narrate --explain` lists, for every sentence, the storylet or template
  and the evidence events behind it.
- A4.10 Observe storylets never mutate battle state: a test runs narration on a finished
  log, then re-runs the battle and asserts identical digests.

### B1. Bridge v1 (encounters)

**Deliver.** The world simulation resolves every `combat()` encounter (routine, raid and
fatal) with the new engine. **Only the boss fight (`fight_boss`) stays on the old
resolver until M7**; its helper code moves into a clearly named legacy module so the rest
of the old combat code can be deleted now. The report and storage handle both record
kinds until M7.

**Tasks.**
- [ ] B1.0 *Baselines.* From the M0.0 batch, write `docs/battle/baseline-pre-b1.json`:
  for each seed 1..20, the values of `metrics.json` keys `deaths`, `clear_day`,
  `chronicle_bytes_per_player_day` and the run time, plus mean and median of each, plus
  the `hard_gates` object of `evaluation.json`. Add a small script
  `experiments/battle_baseline.py` (with a Python test) that produces this file and the
  post-B1 one from any batch directory, so comparisons are mechanical.
- [ ] B1.1 *Pack linkage.* The battle pack travels beside the world pack:
  `World::new(&content, &battle_pack, seed)`; snapshots and run directories store both
  fingerprints and the compiled battle pack; `worldlab` (`--battle-content`,
  default `content`), wasm bindings and MCP accept it. Battle content declares
  `mirrors` (`species "Dire Wolf" mirrors-monster="Dire Wolf"`, `equipment "Anneal Blade"
  mirrors-item="Anneal Blade"`), and `a2-cardinal check-bridge` fails if any world monster,
  weapon or armor kind lacks a battle counterpart or any counterpart is ambiguous.
  `PACK_FORMAT` changes only if the world pack's own layout changes. The battle pack's
  size counts toward the memory audit; keep it under 1.5 KB per player amortized.
- [ ] B1.2 *Floor 1 battle content.* Author the 12 monsters (distinct anatomy or doctrine
  where it matters: boar, wolf, nepent, wasp, burrower, kobold family), 3 weapons, existing
  armor and the vest/cloak/coat, with numbers derived so average matchup outcomes
  approximate the old resolver (tune by `battlelab sweep` against the old per-band death
  rates in `metrics.json`). The boss stays unauthored until M7.
- [ ] B1.3 *Builders and applier.* `Setup` and `Dossier` built from `World` truth (stats,
  equipment with condition, build, consumables, party, zone, briefing from beliefs). Battle
  seed: `stream_key(world.seed, BATTLE_SEED_TAG, episode, encounter_index)` (a new
  append-only tag). The applier consumes `Outcome` (carryover, injuries, durability,
  consumables, proficiency, learned facts, contribution, social events); XP, loot, col and
  danger shares stay world-side (see §II.4a).
- [ ] B1.4 *Player state and budget.* Add build, persistent injuries and stress to `Player`.
  At planning time the audit bound was 58,566 of 65,536 B per player, so the new per-player
  state plus retained fight records must add ≤ 4 KB per player amortized; add the size
  notes to `docs/mvp/architecture.md`; retained Logs are bounded (cap per run, evict the
  least significant) and counted.
- [ ] B1.5 *Policy mapping.* `potion_below` and `retreat_below` become doctrine parameters;
  heuristic agents keep working unchanged at the decision layer; external controllers keep
  their non-battle acts.
- [ ] B1.6 *Chronicle.* New kinds with text templates and significance weights: lasting
  injury, rescue, abandoned, flight, friendly fire, mercy, surrender; beats above the
  narration threshold promoted to chronicle and biography lines.
- [ ] B1.7 *Replace.* Route `combat()` for all encounter types through the bridge; move
  `fight_boss` and its shared helpers into `legacy_boss`; delete everything else of the old
  encounter code, `monster_exchange`, `validate_battles` and the old combat metrics, with
  each deleted test's intent logged in `TEST-MIGRATION.md`.
- [ ] B1.8 *Storage and consumers.* New retained-battle storage replaces `battles.bin` for
  encounters (bump `RUN_FORMAT` / `SAVE_FORMAT` as the formats require); update `memory.rs`
  backing accounting and its test, `World::battle_for_event` (or its successor),
  `docs/mvp/worldlab.md`, and every reader of `BattleRecord` (report, analysis, worldlab
  commands, MCP) so both record kinds work until M7.
- [ ] B1.9 *Analysis and experiments.* Migrate `combat_metrics` and the keys in
  `analysis/metrics.rs` (keep names where meaning survives, document renames); update
  `experiments/*.kdl` overlays, `acceptance.py` and `review.py` for removed or renamed
  tuning keys; the Python tests in `experiments/` stay green.
- [ ] B1.10 *Report.* Rewrite the report's battle sheet to render a Log, Trace and beats via
  `a2-battle-text` fragments, keeping the legacy boss record rendering; port the report
  tests (escaping, expansion in place, one sheet per fight, no duplicated markup).
- [ ] B1.11 *Cleanup.* Remove the `strike` content table, its Cardinal validation and tests
  once the phrasebook owns that content (bump `PACK_FORMAT`, regenerate `ids.lock`).
- [ ] B1.12 *Docs.* `docs/mvp/floor1.md` §5, `docs/mvp/worldlab.md`, DECISIONS (D2/D18
  superseded note), ROADMAP Phase 3 text.
- [ ] B1.13 *Post-bridge baseline.* Run the same batch and write
  `docs/battle/baseline-post-b1.json` with the same script.

**Acceptance.**
- B1.A1 G1–G9 pass, including the Python experiment tests, `worldlab` and the report tests.
- B1.A2 `worldlab batch --seeds 1..20` completes with no panic and repeat-determinism
  holds; at least 18 of 20 seeds end in a floor clear (baseline 20 of 20).
- B1.A3 Against `baseline-pre-b1.json`, same seeds: mean `deaths` per run within
  [0.5×, 1.5×]; median `clear_day` within [0.6×, 1.6×].
- B1.A4 *Injury calibration*, pooled over seeds 1..40 (extend the seed range until at least
  100 deaths exist): permanent injuries per death in [1, 6] (target 2–4); meaningful
  temporary injuries per death in [8, 40] (target 15–30); at least 80% of runs contain at
  least one permanent injury.
- B1.A5 *Existing hard gates*: every gate in `evaluation.json` is no worse than its
  pre-bridge status; memory `peak_allocation_bound_bytes_per_player` < 65,536; the slowest
  seed's run time ≤ 1.5× that seed's pre-bridge time on the same build profile, and the
  release-profile maximum ≤ 5 s.
- B1.A6 The report's battle sheet renders a narrated three-tier fight from a real run
  (structure tests); the narration metrics of A4.8 hold on fights taken from real runs.
- B1.A7 A seeded hunt in which a player is maimed produces a biography line and a
  chronicle event (test), and that player's later fights show the capacity change in their
  Log.

### M5. Knowledge warfare

**Deliver.** Graded telegraph perception, learnable signatures, briefings and
misinformation affecting fights, pattern memory, conditioning, feints, tempo credits.

**Tasks.**
- [ ] M5.1 Telegraph specificity levels and per-observer perception thresholds; `intent
  observed` events distinct from `action started`.
- [ ] M5.2 Learnable signatures: observing an ability's cue raises confidence for the
  archetype fact; early specific recognition grants reaction advantage (earlier or
  cheaper interrupt/dodge) bounded by the pipeline, not a special rule.
- [ ] M5.3 Briefings: `Setup` carries per-actor beliefs with confidence and provenance
  (possibly wrong); wrong beliefs choose wrong abilities; discoveries return in
  `Outcome.learned`.
- [ ] M5.4 Pattern memory and conditioning (top 4–8 signatures); feints for elite doctrines.
- [ ] M5.5 Optional tempo credits (transferable follow-ups) behind a content flag.
- [ ] M5.6 Bridge: beliefs ↔ knowledge facts both ways (world beliefs feed briefings;
  learned facts become beliefs).
- [ ] M5.7 Storylets: tell-recognized, wrong-briefing disaster, pattern-exploited,
  conditioned-counter.

**Acceptance.**
- A5.1 G1–G9 and B1 acceptance still pass, measured against `baseline-pre-b1.json` (the
  single reference) and not worse than `baseline-post-b1.json` beyond binomial noise.
- A5.2 *Recognition.* In `duel-caster-vs-veteran`, a combatant who has observed the cast
  three times interrupts it ≥ 60% of the time versus ≤ 10% for a novice, with identical
  stats; both run through the same ability and pipeline.
- A5.3 *Misinformation.* A party briefed with a wrong weakness uses the wrong ability and
  loses a measurable amount of tempo versus a correctly briefed party (mean time to kill
  ≥ 25% longer); the same party after observing the truth recovers (second fight in one
  battle is faster).
- A5.4 *Leak test* from A2.2 still passes with telegraphs, memory and conditioning.
- A5.5 *Conditioning.* A doctrine that repeats one move is countered ≥ 2× more often by
  the 5th use than the 1st (scenario).
- A5.6 `Outcome.learned` round-trips into world beliefs with the right confidence and
  provenance (bridge test).

### M6. Persistence and consequences

**Deliver.** Healing timelines, permanent injuries, prosthetics, repair and provenance,
stress carry-over, reputation effects, biography promotion, speech-act (offer) storylets.

**Tasks.**
- [ ] M6.1 Wound healing profiles; world-side healing by rest/treatment/time; structural
  injuries slow; severing permanent unless prosthetic.
- [ ] M6.2 Prosthetics (decided: they exist, made by smiths) as item-backed anatomy nodes
  with different capacities; the world verbs `treat`, `rest-to-heal` and `craft-prosthetic`
  each ship with content definition, resolver, resolver tests, chronicle templates and an
  MCP schema-test entry (AGENTS.md verb rule); fighting-style change via capacities.
- [ ] M6.3 Per-piece equipment integrity; repair quality by maker skill and materials;
  maker/material/repair provenance carried into the dossier.
- [ ] M6.4 Stress carry-over and deterministic threshold outcomes; treatment downtime.
- [ ] M6.5 Rule-level social events feed relationship, reputation and trust updates;
  loot rights with provenance and party division doctrine.
- [ ] M6.6 Offer-kind storylets as `speech` abilities: rally, taunt, warning, call-out,
  surrender plea, order; effects on morale, knowledge and intent only.
- [ ] M6.7 Promotion of beats above a significance threshold to chronicle/biography.
- [ ] M6.8 Narration callbacks to dossier history, provenance and relationships.

**Acceptance.**
- A6.1 G1–G9 and prior acceptance pass.
- A6.2 *Healing.* Timeline tests: a bruise heals in the authored days; a fracture does not
  heal without treatment before its authored bound; a severed part never regrows; a
  prosthetic restores grip capacity but with its own penalties.
- A6.3 *Economy loop.* In a 20-seed world batch, ≥ 1 smith-made prosthetic or repair
  appears in the chronicle in ≥ 50% of runs, and repaired items carry maker provenance
  that narration can cite (test).
- A6.4 *Calibration.* The injury ratios from B1.A4 hold; population does not collapse:
  mean player combat power at the end of the run ≥ 90% of baseline, and the clear rate
  does not worsen versus B1.
- A6.5 *Speech acts.* Rally raises morale of listeners within the authored range and only
  that; a taunt shifts target preference only; no speech act grants damage or healing
  (property tests); they are chosen by doctrine like any ability.
- A6.6 Narration cites at least one history callback (maker, prior wound, relationship)
  in ≥ 30% of significant-beat summaries in a 20-seed corpus, and never cites a fact not
  in the dossier (structural check).

### M7. Boss and raid layer

**Deliver.** Multipart bodies, multiple ActionSources, phased boss doctrines, breakable
parts, adds, hazards, raid doctrines, event-kind encounter scripts, learning across failed
attempts; the Floor 1 boss on the new engine; old boss path removed.

**Tasks.**
- [ ] M7.1 Large-body plans with independently breakable parts and multiple
  ActionSources; part-gated attacks and drops.
- [ ] M7.2 Boss doctrine as phase predicates over observable thresholds; exposure
  windows; control-protection and poise layers; diegetic enrage.
- [ ] M7.3 Event-kind encounter scripts (spawn adds, hazards) acting only through
  game-layer actors, recorded as authored causes (§5.1).
- [ ] M7.4 Raid doctrines: roles, orders as utility modifiers, focus-part orders,
  retreat thresholds, failed-attempt knowledge carry-over.
- [ ] M7.5 Floor 1 boss content (Illfang, sentinels, three phases, pattern telegraphs)
  reproducing the authored phase thresholds and pattern/briefing facts the world already
  uses; stale beta pattern beliefs now bite through telegraphs and briefings.
- [ ] M7.6 Bridge: replace `fight_boss`, raid encounters and the old boss tests;
  migrate intents; remove the old resolver and any dead code.
- [ ] M7.7 Storylets and phrasebook for bosses (phase change, part broken, exposure,
  enrage, last-hit).

**Acceptance.**
- A7.1 G1–G9 and all earlier acceptance pass; the old resolver is gone: `git grep` for
  `fight_boss`, `legacy_boss`, `BattleRecord`, `BattleStep`, `begin_battle`,
  `retain_battle` and `battle_damage` returns nothing outside `docs/` and the migration log.
  `RngTag::Combat` stays defined (tags are append-only) but unused.
- A7.2 *Boss scenarios* (sweeps): a well-briefed party of level-appropriate players clears
  `boss-floor1` in 35–75% of seeds; a party briefed with the stale pattern clears at least
  20 points less often; a party with half the reference party's members (the scenario fixes the reference party and
  the content's `recommended-power`) clears < 5%.
- A7.3 *Part breaks.* Breaking the authored part removes the attacks gated on it for the
  rest of the fight (property test) and produces the part drop.
- A7.4 *No categorical immunity.* The lint fails any boss content that grants blanket
  status immunity; resistance and control protection are used instead.
- A7.5 World batch (`--seeds 1..20`): clear rate within 5 points of or better than B1;
  boss attempts that fail leave a retreat/defeat record with learned facts that raise the
  next attempt's clear rate (aggregate test over the batch).
- A7.6 Report renders a boss fight with phases, part breaks and exposure beats.

### M9. Human interface

**Deliver.** External controllers (the human, MCP, scripted tests) play battles through
the same `ActionIntent`, by suspending the world episode at each decision.

**Tasks.**
- [ ] M9.0 *Design note, then build.* Write a short design in `docs/mvp/protocol.md`:
  an episode that contains a fight with an external participant enters a `pending_battle`
  state; the world observation exposes a `BattleRequest`; `Turn`/`Act` gain a battle choice
  that is validated against truth; the heuristic path and the external path share every
  step past the decider. Follow AGENTS.md rules 4 and 5 (one definition, no protagonist
  exceptions).
- [ ] M9.1 `Battle` resumable state machine (`advance` / `submit`); `snapshot` / `restore`
  cover everything that affects later decisions (combatant memory, knowledge store,
  conditioning state), not just the event queue.
- [ ] M9.2 `a2-sim`: suspension and resumption of an episode mid-fight, scheduler
  interaction, input log carrying battle choices, replay.
- [ ] M9.3 Protocol: `BattleRequest` (serialized `CombatView` and legal intents) and
  `BattleChoice`; kebab-case variants, snake_case fields, no 64-bit integers; bump
  `PROTOCOL_VERSION` / `PROJECTION_VERSION`; `make codegen`; regenerate TS types; update
  `tests/conformance/turn.json`; add MCP tool schema test entries.
- [ ] M9.4 `worldlab play` and the MCP tools drive a battle to completion.
- [ ] M9.5 Docs: `docs/mvp/protocol.md`, `docs/mvp/knowledge-and-social.md` (beliefs and
  combat facts), `docs/STRUCTURE.md`.

**Acceptance.**
- A9.1 G1–G9 pass, including `codegen --check`, the conformance test and the MCP schema
  test.
- A9.2 A scripted external controller plays a full fight through the protocol; the same
  decisions through the in-process `Decider` give identical digests.
- A9.3 Mid-battle snapshot and resume produce digests identical to an uninterrupted run
  (property test, 500 fights, including fights with conditioning and learned facts).
- A9.4 A world input log containing battle choices reproduces the world hash.
- A9.5 A test asserts `a2-battle` contains no controller-kind branching (it never names
  `External` outside the decider adapter module).

### M8. Industrialize

**Deliver.** Full tooling, dashboards, equivalence suites, authoring guide, final cleanup,
the demo gallery.

**Tasks.**
- [ ] M8.1 Tournaments across doctrines × builds × enemies recording the full consequence
  vector; effect-budget report; dominant-strategy search; distribution dashboard
  (`battlelab dashboard` → HTML).
- [ ] M8.2 Narration metrics (n-gram repetition, verb variety, beats per fight, callback
  rate) in `battlelab check` with thresholds from A4.8/A6.6.
- [ ] M8.3 Fast/full equivalence over a 2,000-battle sample including bridge-generated
  fights; trace-diff regression workflow documented.
- [ ] M8.4 `docs/battle/AUTHORING.md`: how to add a weapon, armor, monster, ability,
  status, doctrine, phrase and storylet, with worked examples that compile.
- [ ] M8.5 Content breadth pass for Floor 1: every monster has distinct anatomy or
  doctrine; ≥ 3 distinguishable weapon identities; every armor piece distinct.
- [ ] M8.6 `make battle-demo` builds `runs/battle-demo/index.html`: a gallery of ≥ 12
  curated narrated fights (duel, armored duel, maiming, wolf pack, kobold ambush, rout,
  rescue, caster interrupt, wrong-briefing, boss raid, prosthetic veteran, surrender) (built, then removed at the owner's instruction; see docs/battle/DEVIATIONS.md).
- [ ] M8.7 Final documentation sweep; remove obsolete notes; ensure no code comments cite
  plan sections.

**Acceptance.**
- A8.1 G1–G9 pass with `battlelab check --full`; the default `check` runs in under 5 minutes
  on a developer machine.
- A8.2 Dominant-strategy search flags no build/doctrine that wins ≥ 70% against ≥ 80% of
  matchups; flagged outliers (if any) are tuned in content and the report is attached.
- A8.3 `make battle-demo` produces the gallery; every curated fight has headline, summary
  and full tiers, an explain view, and passes the narration metrics (built, then removed at the owner's instruction; see docs/battle/DEVIATIONS.md).
- A8.4 `AUTHORING.md` examples are compiled by a test (docs cannot rot).
- A8.5 All `FOLLOW-UP` items in DEVIATIONS.md are either resolved or listed in REVIEW.md
  under "Known gaps" with impact.

## II.4 Shared design details the implementer must follow

- **Sheet fragments.** `a2-battle-text` renders a battle as an HTML fragment (pane body)
  using the class vocabulary already in `crates/worldlab/src/report/style.css` (`.facts`,
  `.round`, `.phase`, `.hit`, `.beat`, `.hp`, `.tag`, `.calc`); the report embeds it,
  `battlelab html` wraps it. Add classes to that stylesheet only through its existing
  tiered tokens; escape every dossier string.
- **Calculation view.** The Trace drives the expand-in-place calculation (margin ladder
  inputs, layers, penetration, wound) so no calculation is recomputed in the viewer.
- **Visual checks are supplementary.** The gate for the viewer and report is a set of
  structure tests (the DOM contains one sheet per fight, expansion-in-place elements,
  escaped dossier strings, tier switches, `data-` hooks). Screenshots are an optional review
  aid for the owner: with a headless browser (for example `--headless=new --screenshot=out.png
  --window-size=1500,1000 --virtual-time-budget=3000 file:///abs/path.html`, injecting a
  style that disables transitions and animations for stable frames), save images under
  `runs/battle-review/` and list them in REVIEW.md. Skip silently if no browser exists.
- **Old data.** Existing saved runs from before B1 are not loaded by new code (the pack
  fingerprint and format guard it); do not write migration code.
- **Protocol/versioning.** Any `crates/protocol` change follows AGENTS.md rule 7 and bumps
  versions; battle content formats bump `BATTLE_PACK_FORMAT`.

### II.4a Old combat duties and their new owners

`sim::combat` does more than damage. Nothing on this list may be silently lost; each row
is a line in `docs/battle/RESPONSIBILITIES.md` ticked when its new owner has a test.

| Old duty (in `crates/sim/src/combat.rs` and callers) | New owner |
|---|---|
| Exchange loop, variance, ambush first strike, searching-skill check | Engine: timeline, pipeline, perception (searching is a perception stat) |
| Party XP, `xp_per_level`, `party_xp`, danger share and group danger, level-gap bands | World (bridge reads `Outcome.contribution` and applies existing tuning) |
| Loot, col, drops, loot-owner rotation | World |
| Weapon durability per encounter, `durability_per_encounter` | Carryover (per-piece integrity from hits and blocks); the tuning key is retired |
| Weapon kill counts | `Outcome.contribution`, applied by the bridge |
| Potion rule (`potion_below`); lethal damage cannot be reversed by a potion | Doctrine and abilities; engine invariant |
| Retreat rule (`retreat_below`), "retreat consumes only the encounters actually fought", victory-before-retreat | Doctrine flee plus bridge episode handling |
| `saved_survivors` and relation effects (`party-hunt` etc.) | Rule-level social events applied by the bridge |
| Death receipts with `Reason`s, `zone-danger` belief reason | Bridge, from briefing facts and death events |
| `combat_metrics` (bands, deaths, wins) read by `analysis/metrics.rs` | Bridge computes from `Outcome`; keys migrated (B1.9) |
| `validate_battles` and the retained-record rule (fatal, raid, boss) | Engine invariants plus the bridge's retention rule |
| Boss occupancy ("a second group cannot engage an occupied boss"), reset timer, last-attack envy, briefed snapshot, stale patterns | World-side until M7, then bridge plus M5 knowledge |
| Raid plumbing | B1: raid encounters use the engine; boss fight legacy until M7 |
| Roughly 16 `sim::combat` tests | `TEST-MIGRATION.md`: each intent mapped to a new test |

## II.5 Definition of Done

All of the following, verified by running the commands:

1. Every milestone's acceptance items pass (M0–M9, B1, M8), recorded in
   `docs/battle/PROGRESS.md` with the date and key metrics.
2. Gates G1–G9 pass on the final commit, and `battlelab check` exits 0.
3. `worldlab batch --seeds 1..20` completes with the world-level criteria of B1.A2–A4
   and A7.5 and the memory audit passing.
4. `make battle-demo` produces the gallery of ≥ 12 narrated fights (built, then removed at the owner's instruction; see docs/battle/DEVIATIONS.md); the viewer structure
   tests pass (calculations expand in place, tiers switch, strings are escaped). Review
   screenshots, if a browser is available, are saved under `runs/battle-review/final/`.
5. No old combat code remains; no dead code, no references to removed types; docs
   describe the system as it is (floor1.md §5, worldlab.md, STRUCTURE.md, AGENTS.md
   layout, DECISIONS entries).
6. `docs/battle/REVIEW.md` lists artifacts, calibration results, known gaps, and
   suggested next ideas (Appendix B parking lot items not yet built).
7. The working tree is clean and every commit is on the current branch (nothing pushed).

## II.6 Calibration and balance procedure

When an acceptance number is missed: (1) reproduce with `battlelab sweep ... --json` and
save the output; (2) explain it with `battlelab explain` on representative seeds; (3)
change **content** numbers or structure within the spec's primitives; (4) re-run the
sweep; (5) record before/after in DEVIATIONS.md only if a bound itself changed. Never
add engine special cases to hit a number.

## II.7 Deviation log format

`docs/battle/DEVIATIONS.md`, append-only, one entry per deviation:

```
### <date> <short title>  [ASSUMPTION | BOUND-CHANGE | PARTIAL | FOLLOW-UP]
What: ...
Why: ...
Evidence: (command and output summary)
Undo: ...
```

## II.8 Dependencies, minimum endings, scope control

```
M0 ─▶ M1 ─▶ M2 ─▶ M3 ─▶ M4 ─▶ B1 ─┬─▶ M5 ──┐
                                   ├─▶ M6   ├─▶ M7 ─▶ M8
                                   └─▶ M9 ──┘
```

M5 needs M2 and B1; M6 needs B1; M7 needs M3, M4, M5; M9 needs B1; M8 is last. M6 and M9
are independent of M5 and each other and may be reordered.

**Minimum viable endings** (the repo must be coherent at each; use if scope must be cut):
1. *After B1.* New engine for encounters, world coherent, old boss path isolated in
   `legacy_boss`, docs accurate about that.
2. *After M7.* Everything but the human interface and polish; old resolver gone.
3. *After M8.* Done.

If a milestone ends `PARTIAL`, list in PROGRESS.md which later milestones it blocks;
unblocked ones may proceed. Never leave the tree red at the end of a session.

---

## Appendix C. Contracts

These are the interfaces the implementation must provide. Names are binding; fields may
be extended compatibly. All numeric types are integers; ids are newtypes; collections in
state are `Vec` or `BTreeMap`.

### C.1 Engine API

```rust
// a2-battle
pub struct Setup {
    pub seed: u64,
    pub limits: Limits,                       // max_events, max_ticks (structural)
    pub arena: Arena,                         // zones with feature/env tags, band layout
    pub sides: Vec<SideSetup>,                // id, objective, orders
    pub combatants: Vec<CombatantSetup>,
}
pub struct CombatantSetup {
    pub id: ActorId, pub side: SideId, pub species: SpeciesId, pub body: BodyPlanId,
    pub attributes: Vec<(AttributeId, i32)>,
    pub build: Build,                         // spec nodes, ability slots, proficiencies
    pub equipment: Vec<Equipped>,             // slot, equipment id, integrity, provenance key
    pub consumables: Vec<(ItemRef, u16)>,
    pub injuries: Vec<Injury>,                // persisted from earlier fights
    pub start_gauges: Vec<(GaugeId, i32)>,
    pub knowledge: Vec<KnowledgeFact>,        // briefing + prior learning
    pub doctrine: DoctrineId, pub placement: Placement,
}
pub enum Objective { Kill, Incapacitate, Rout, Escape, Protect(ActorId), Capture,
                     Seize(ZoneId), BreakPart(ActorId, PartId), Survive(u32), Stall }

pub struct Outcome {
    pub results: Vec<SideResult>,             // per side: Won | Lost | Fled | Surrendered | Stalemate
    pub duration: u32,
    pub carryover: Vec<Carryover>,            // per combatant
    pub social: Vec<SocialEvent>,             // rule-level, with causal parents
    pub contribution: Vec<Contribution>,
    pub learned: Vec<(ActorId, KnowledgeFact)>,
    pub log: Log, pub trace: Option<Trace>,
    pub state_digest: [u8; 32],               // blake3 of canonical final state; always
    pub log_digest: Option<[u8; 32]>,         // blake3 of the canonical Log; None for Recorder::Off
}

pub fn resolve(pack: &BattlePack, setup: &Setup, deciders: &mut dyn Deciders,
               recorder: Recorder) -> Outcome;
pub trait Deciders { fn decider(&mut self, actor: ActorId) -> &mut dyn Decider; }
pub struct Battle { /* resumable */ }
impl Battle {
    pub fn new(pack: &BattlePack, setup: &Setup, recorder: Recorder) -> Battle;
    pub fn advance(&mut self) -> Step;        // Need(ChoiceRequest) | Done(Outcome)
    pub fn submit(&mut self, actor: ActorId, intent: ActionIntent) -> Result<(), Reject>;
    pub fn snapshot(&self) -> Vec<u8>;  pub fn restore(pack: &BattlePack, b: &[u8]) -> Battle;
}
pub trait Decider { fn choose(&mut self, view: &CombatView) -> ActionIntent; }
pub enum Recorder { Off, Log, Full }   // Off: no Log, no Trace; Log: Log only; Full: Log + Trace
pub struct Limits { pub max_events: u32, pub max_ticks: u32 }
pub struct Arena { pub zones: Vec<ZoneDef>, pub bands: u8 }
pub struct Placement { pub band: u8, pub slot: u8, pub zone: Option<ZoneId> }
pub struct ActionIntent { pub ability: AbilityId, pub targets: TargetSpec,
                          pub aim: Option<PartTag>, pub stance: Option<StanceId> }
pub enum TargetSpec { Actors(Vec<ActorId>), Zone(ZoneId), SelfOnly }
// "Wait", "Flee" and "Surrender" are abilities with reserved ids, not special variants.
pub enum Step { Need(ChoiceRequest), Done(Box<Outcome>) }
pub struct ChoiceRequest { pub actor: ActorId, pub view: CombatView, pub deadline_tick: u32 }
pub enum Reject { NotYourTurn, IllegalIntent(LegalityReason), BattleEnded }
pub struct Carryover { pub actor: ActorId, pub vitality: i32, pub blood: i32,
    pub gauges: Vec<(GaugeId, i32)>, pub injuries: Vec<Injury>,
    pub integrity: Vec<(EquipSlot, i32)>, pub consumed: Vec<(ItemRef, u16)>,
    pub proficiency: Vec<(FamilyId, i32)>, pub alive: bool, pub status: LifeState }
pub struct SocialEvent { pub kind: SocialKind, pub subject: ActorId,
    pub object: Option<ActorId>, pub cause: EventId }
pub struct Contribution { pub actor: ActorId, pub damage_share: u16,
    pub assists: u16, pub rescues: u16, pub last_hit: bool }
```

Extended since, compatibly: `Setup.script` (steps fired at a tick or once a predicate
first holds of a combatant: remove, spawn, apply an effect, change doctrine);
`CombatantSetup.start_shares`, `leader`, `retreat_below`, `potion_below`;
`Carryover.vitality_max`, `vitality_start`, `dropped`, `broken` (parts that ended the
fight crippled or gone), `statuses`, `kills`. `Order` is `FocusTarget`, `FocusPart`,
`RetreatAt`, `HoldRear`.

### C.2 Events (initial append-only set)

`BattleStarted`, `ActionIntentObserved{observer,source,cue,specificity}`,
`ActionStarted`, `ActionInterrupted{by,refund}`, `ActionResolved`,
`AttackResolved{target,location,margin,degree}`, `GuardResolved`, `ArmorDamaged{piece,
amount}`, `DamageApplied{part,vitality}`, `WoundCreated{part,kind,severity}`,
`PartConditionChanged`, `PartSevered`, `ItemDropped`, `StatusApplied`, `StatusExpired`,
`GaugeChanged`, `MoraleStateChanged`, `Moved`, `Intercepted`, `SpeechAct`, `Downed`,
`Stabilized`, `Died`, `Fled`, `Routed`, `Surrendered`, `ObjectiveMet`, `ScriptEvent`
(authored cause), `TriggerCapped`, `BattleEnded`. Every event carries `id`, `tick`,
`cause: Option<EventId>`. Discriminants are append-only. Later kinds are listed in
`a2_battle::record::EVENT_KEYS`; among them `FactLearned{actor,fact,subject,value,
overturned}`, emitted when a combatant becomes sure of something, with the fact it
replaced when that one had only been told.

### C.3 RNG tags (initial, append-only)

`Aim`, `MarginPerturbation`, `WoundVariant`, `StatusProc`, `DoctrineTie`,
`ScriptSpawn`. Key: `(setup.seed, tag, actor id, that actor's action counter)`.
Narration uses its own tags in its own crate and never draws from these.

### C.4 CombatView

```rust
pub struct CombatView {
    pub now: u32, pub me: SelfState,                 // exact own state
    pub allies: Vec<PerceivedAlly>,                  // health band, visible injuries, stance, position
    pub enemies: Vec<PerceivedEnemy>,                // visible equipment/injuries, estimated bands
    pub intents: Vec<ObservedIntent>,                // cue + specificity at my perception
    pub environment: Vec<ZoneTag>,
    pub facts: Vec<KnowledgeFact>,                   // recalled
    pub legal: Vec<LegalIntent>,                     // abilities x targets I may choose, bounded
}
```

An `ObservedIntent` names the `source` and which of its action `clock`s the blow is
on, the `cue` and `specificity`, the technique if the reading named it, whether it is
coming `at_me`, and, when the reading could time it, the landing tick (`eta`) and the
tick from which the watcher has believed that timing (`timed`).

### C.5 Knowledge and Dossier

```rust
pub struct KnowledgeFact { pub key: FactKey, pub subject: Subject, pub value: i32,
    pub confidence: u8, pub provenance: Provenance, pub last_confirmed: u32 }
pub struct Dossier { pub people: Vec<PersonCard> /* name, pronouns (default they/them),
    trait tags, history tags */, pub relations: Vec<(ActorId, ActorId, RelationTag)>,
    pub items: Vec<ItemCard> /* provenance: maker, material, repair history */ }
```

### C.6 Content schemas

The normative grammar (units, quantities, predicates, selectors) and corrected examples
are in **Appendix E**; scenario files are in **Appendix D**. Narration content
(`content/rules/text/`) uses:

```kdl
storylet "rescue-from-the-second-blow" kind="observe" {
    anchor on="intercepted"
    role "rescuer" from="event-actor"
    role "rescued" from="event-protected"
    role "threat"  from="event-attacker"
    require "was-endangered" of="rescued"
    within ticks=60 kind="wound-created" on="rescued" by="threat"
    weight 700
    present "rescue-interposed"
}
phrase "wound-created" when="channel=slash severity=deep part-tag=limb" {
    text "{attacker}'s blade opened {victim}'s {part}, and the blood came quickly."
}
```

Storylet vocabulary beyond the example, all closed and checked by Cardinal:

- `where=` qualifiers on a pattern: `landed`, `missed` (a blow); `timed` (an intent
  observation that told the watcher when it would land); `overturning` (a fact learned
  that replaced one held on someone's word); `broken` (a `part-condition-changed` by
  which a part that worked stopped working).
- `tagged="<tag>"` on any pattern: the event is tagged if the technique it belongs to
  carries the tag, or the status it puts on or lifts does, or the part it happens to
  does. An event's technique is the one it names or the one behind its nearest cause,
  so a stagger belongs to the feint that caused it.
- `require "tagged" of="<role>" tag="<tag>"`: the role is of a species carrying the
  tag (`boss`).
- `same-technique=#true` on a temporal line: only events of the anchor's technique count
  (`before kind="action-started" by="habit" same-technique=#true count=3`).
- `require "knew" of="<role>"`: the role was sure of the look of the anchor's technique
  by then, from a briefing or from earlier in the same fight.
- `supersedes "<storylet>"`: where both read the same anchor about the same people,
  only the superseding storylet is told. Both must anchor on the same event kind.

Arrivals and scripted turns. Narration knows everyone who is ever in a fight, those a
script brings in as well as those there at the start, by the same names and terms. A
scripted step is told through what it did: the heaviest thing it caused (someone
arriving, a status coming over someone) leads its beat, and a step that caused
nothing worth a line is not told.

Recall. Just before the ending, a telling may say one thing known of the fight's
principal from before it. The phrase keys are fixed and tried in this order:
`recall-saved-by`, `recall-friend` (holes `{actor}`, `{savior}` / `{friend}`),
`recall-maker`, `recall-mender` (holes `{weapon}`, `{maker}` / `{mender}`),
`recall-scarred`, `recall-wound` (hole `{part}`), `recall-survivor`. A sentence made
this way carries a `Citation`, and `Dossier::bears_out` checks it against the dossier
and the setup: a telling cannot recall what it was not given. `settings
promote-threshold=` is the storylet weight from which a shape found in a kept fight is
offered as a line in the life of everyone cast in it.

### C.7 Scenarios (names binding; files in `tests/battle/scenarios/`)

| Scenario | Created in | Purpose |
|---|---|---|
| `kernel-solo-dummy`, `kernel-mirror-pair`, `kernel-speed-pair`, `kernel-three-way` (tie ordering), `kernel-stalemate` | M0 | Kernel determinism and ordering |
| `duel-mirror`, `duel-armor-ladder`, `duel-channel-matrix`, `duel-speed` | M1 | Anatomy, armor, channels, speed |
| `duel-doctrine-matrix` | M2 | Doctrine relations |
| `party-guarded-rear`, `party-3v3-wolves`, `party-vs-kobolds`, `party-leader-death` | M3 | Party behavior |
| `duel-caster-vs-veteran`, `party-wrong-briefing`, `duel-conditioning`, `duel-feint` | M5 | Recognition, misinformation, pattern memory, feints |
| `party-voices` | M6 | Speech acts chosen by doctrine |
| `boss-floor1` | M7 | The Floor 1 boss against the reference company (two of the eighth level), told the truth, the stale story or nothing; and one alone |
| `boss-floor1-veterans` | M7 | The same boss against what a world usually sends: two or three of the eleventh level, told nothing |
| `boss-floor1-tail` | M7 | A company ordered to take the tail: what breaking it removes |

A scenario declares sides, combatant templates (species, equipment, doctrine, knowledge),
a seed range and named metrics; see Appendix D.

### C.8 CLI

```
battlelab run <scenario> --seed N [--recorder off|log|full]
battlelab sweep <scenario> --seeds A..B [--json]
battlelab narrate <scenario> --seed N [--tier headline|summary|full] [--viewpoint ...] [--explain]
battlelab explain <scenario> --seed N --event ID
battlelab trace-diff <run-a> <run-b>
battlelab bench <scenario>
battlelab html <scenario> --seed N -o out.html
battlelab dashboard --scenarios ... -o out.html
battlelab check
```

## Appendix D. Scenario format

Scenarios are KDL compiled by Cardinal into `scenarios.pack`. The runtime never parses KDL.
One worked example per feature; Cardinal rejects anything else.

```kdl
// tests/battle/scenarios/duel-armor-ladder.kdl
scenario "duel-armor-ladder" determinism=#true {
    seeds 1 2000                          // inclusive range used by sweeps
    swap-sides #true                      // side assignment flips on odd seeds
    vary "defender-pieces" 0 1 2 3 4      // a ladder: one run set per value
    side "attacker" objective="kill" {
        combatant "a" species="human" doctrine="swing" {
            equip weapon="longsword"
        }
    }
    side "defender" objective="kill" {
        combatant "d" species="human" doctrine="swing" {
            equip weapon="longsword"
            equip-ladder "defender-pieces" "iron-helm" "iron-cuirass" "iron-vambrace" "iron-greave"
        }
    }
    script at=300 remove="d"              // scripted event at a tick (e.g. a leader dies)
    expect timeouts-below=10              // per-mille of seeds allowed to hit the limit
    metric "defender-win-rate" per="vary" // names a metric a suite asserts
}

// matrices: every attacker family against every defender armor
//   matrix "attacker.weapon" "longsword" "spear" "warhammer"
//   matrix "defender.armor"  "none" "padded" "mail" "plate"

// briefings: what a side goes in believing, right or wrong, as a matrix axis
//   briefing "wrong" {
//       knows "weak-to" about="species:shellback" value="pierce"
//   }
//   matrix "party.briefing" "right" "wrong"
// a doctrine can be an axis the same way:
//   matrix "watcher.doctrine" "anticipator" "reader"
// and one combatant's confidence in a fact can follow a `vary`:
//   bind confidence="signature" about="ability:firebolt"
// or how many of it there are:
//   bind count=#true

// a person of the world: attributes as the bridge gives a player of that level, and
// the thresholds a policy would give them (permille of vitality)
//   combatant "raider" species="human" doctrine="adventurer" level=8 retreat-below=300 potion-below=400

// a boss: the combatant brings the script the bridge's `boss` block gives it (phase
// doctrines, statuses, sentinels for the size of the company against it)
//   combatant "illfang" species="illfang" boss="Illfang the Kobold Lord"

// standing orders of a side
//   side "raid" objective="kill" {
//       order "focus-part" "tail"       // also: order "retreat-at" 500, order "hold-rear"
//   }
```

Sweep output (`--json`) is `{ scenario, seeds, runs: [{vary, matrix, side_wins, timeouts,
metrics...}] }`, one entry per vary/matrix cell, so suites assert on cells by name.
Scenario `determinism=#true` marks it for the xtask determinism run.

## Appendix E. Content grammar

Units: **ticks** (time), **permille** (shares, coverage, scaling, thresholds as shares of
maximum), **integrity points** (parts, armor), **plain integers** elsewhere. Every number
has one stated unit in its field name or doc.

**Quantities** (typed, all integers): `const(n)`, `stat(id)`, `gauge(id)`,
`gauge-share(id)` (permille of max), `status-stacks(id)`, `part-condition(part)` (ordinal),
`part-integrity-share(part)`, `capacity(id)`, `count(selector)`, `ticks-since(event-kind)`,
`known-confidence(fact)`.

**Predicates:** `cmp(q, op, q)` with `op` in `lt le eq ge gt`, `has-tag(tag)`, `not(p)`,
`and(p...)`, `or(p...)`, `known(fact)`, `exposed(part)`, `in-range(band)`,
`ability-ready(id)`. Nothing else; adding one is an engine change with a DECISIONS entry.

**Added since, each by a DECISIONS entry:** quantities `proficiency`, `threat-eta`,
`threat-read` (how specifically the sharpest blow coming at the actor has been read:
0 unseen, 1 something, 2 its timing, 3 its name), `retreat-threshold`,
`potion-threshold`, `threat`, `distance`; predicates `opening(range)`,
`believes(fact, value)` (sure, from the view's facts, that it holds of a standing
enemy's kind; the value is a number, a channel or a tag) and `expects(tag)` (the habit
watched most in a standing enemy has been seen `pattern-habit` times and carries the
tag). A `fact` definition may carry `contradicts="<fact>"`. For speech acts: the
quantity `watched-read` (`threat-read`, but of the sharpest blow seen coming at someone
else) and the predicate `leads` (the subject leads its side).

**Speech effects.** A speech act is an ability with the `speech` intent; resolving one
emits `SpeechAct` and never engages anyone. Three effects exist only for them, and none
touches a body: `warn` (each target is handed the actor's reading of every blow in
flight that the actor has read more sharply, as an `ActionIntentObserved`), `tell
share=<permille>` (each target hears what the actor is sure of about the enemies still
fighting and holds it as a briefing at that share of the actor's confidence) and `order`
or `order part="<tag>"` (a leader replaces the side's focus target, or focus part; from
anyone else it does nothing). A taunt is an ordinary `apply-status` of a status with
`bias "fixate"`; a rally is an ordinary `restore` of morale.

**Selectors:** `self`, `ally`, `enemy`, `allies`, `enemies`, `lowest(q)`, `highest(q)`,
`nearest`, `part(tag)`, `row(slot)`, `lane(n)`, `cone(width)`, `line`, `chain(n)`,
`zone(name)`. Each has a defined empty-set behavior.

Corrected telegraph and rule syntax (KDL requires child nodes, not `;`-chained
properties):

```kdl
ability "slash" tags="weapon:sword melee" {
    intent "damage" "single"
    phases startup=12 resolve=2 recovery=18        // ticks
    cost stamina=6
    selector "enemy" range="engaged"
    effect "damage" channel="slash" scale=1000     // permille of weapon power
    telegraph at=0 cue="weapon-raised" specificity=1
    telegraph at=6 cue="diagonal-cut"  specificity=2
    interrupt refund=#false
}
doctrine "cautious" {
    rule do="flee" when="cmp(gauge-share(vitality), lt, const(400))"
    rule do="called-shot" target="part(exposed)" when="exposed(any)"
    utility damage=600 safety=900
    retreat-below 450      // permille of vitality
    potion-below 350
}
prosthetic "iron-hand" mirrors-item="Iron Hand" {
    part-tags "hand"                      // the lost part must carry every tag
    capacity "grip" 600                   // permille of what the natural part and all below it gave
    integrity 1500                        // permille of the natural part's
}
species "illfang" body="kobold-lord" doctrine="lord-axe" bulk=12000 tags="kobold boss" {
    gauges "blood" "stamina" "shock" "poise" "control"
    scale "vitality" 4000                 // permille: this gauge's maximum, and what it recovers per upkeep
    source "lord"                         // one line per action clock; the first is the body's own
    source "tail"                         // a part with source=1 anchors the second; gear on it acts there
}
bridge {
    boss mirrors-boss="Illfang the Kobold Lord" species="illfang" sentinel="ruin-kobold-sentinel" {
        phase below=1000 doctrine="lord-axe"                               // permille of vitality; the world's own thresholds
        phase below=500 doctrine="lord-guarded" adds=1 per=3 status="lord-wary"   // one sentinel per three who came
        phase below=250 doctrine="lord-nodachi" status="lord-enraged"
        pattern "Nodachi" tag="nodachi"   // a world pattern name is the techniques carrying this tag
        drop part="tail" item="Lord's Tail Spine"                         // a part broken off yields a world item
    }
}
rules {
    read-evasion 80                       // gained against a blow timed to within read-slack ticks
    misread-evasion 160                   // lost against a blow timed for another moment
    read-slack 2
    read-lead 12                          // ticks a timing must have been held for either to apply
}
body-plan "humanoid" {
    part "torso" parent="" weight=40 integrity=100 tags="vital"
    part "left-arm" parent="torso" weight=14 integrity=45 tags="limb" severable=#true {
        capacity "grip" 500
    }
    threshold "crippled" share=600        // permille of integrity lost
    threshold "severed"  share=1000 channel="slash"
}
```

