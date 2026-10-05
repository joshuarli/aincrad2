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
content/battle/*.kdl ──cardinal──▶ BattlePack (ids, fingerprint, ids.lock)
content/battle-text/*.kdl ─cardinal──▶ NarrationPack (phrasebook, battle storylets)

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
| `battlelab` | CLI: scenarios, duels, sweeps, explain, narrate, fuzz, bench, viewer | all of the above, `a2-cardinal` |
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
  source has `ready_at` and an effective speed.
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
  doctrine swap, not a job change.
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

Example observe storylet (illustrative syntax):

```kdl
storylet "rescue-from-the-second-blow" kind="observe" {
    anchor on="hit-intercepted"
    role "rescuer" from=(sel)"event-actor"
    role "rescued" from=(sel)"event-protected"
    role "threat"  from=(sel)"event-attacker"
    require "was-endangered" of="rescued"        // a prior wound or telegraph targeted them
    within ticks=60 "wound-created" on="rescued" by="threat"
    weight 700
    present "rescue-interposed"
}
```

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
  and a changed fighting style (a new biography line).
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
- **Log and Trace.** The Log is always produced: typed events with id, tick, causal
  parents and the intent / telegraph distinction. The Trace (optional) records modifier
  provenance, margins, stream keys and values, thresholds, and layer-by-layer defense,
  so "why did I die?" and a **counterfactual death audit** ("no helmet → skull exposed;
  slowed → missed the recovery; potion interrupted") are generated from data.
- **Fast / full equivalence.** Routine fights run with the trace off and a compact log.
  A property test runs sampled battles both ways and requires identical terminal state.
- **Verification without pinned hashes** (see D28):
  - native-twice and wasm32-wasip1 equality for a list of battle scenarios, added as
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

Content lives in `content/battle/` (rules) and `content/battle-text/` (narration), each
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
protection instead.

## 9. The world boundary

The bridge is the only code that knows both worlds.

- **In:** `Setup` and `Dossier` are built from `World`: stats, equipment with condition,
  build, consumables, party, sides and objectives, zone, the briefing from beliefs, and
  the battle seed derived from `(world seed, episode, encounter index)`.
- **Out:** carryover (§6), rule-level social events, contribution accounting, learned
  facts, the Log, beats above the significance threshold, and the optional Trace.
- Player state gains persistent injuries, stress and a build; each needs a size note in
  the memory budget. Existing `Policy` (`potion_below`, `retreat_below`) maps onto
  doctrine parameters, so current agents keep working through the bridge.
- Simulated episodes stay atomic (resolved at completion). A human encounter uses the
  pause API.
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
| Magic | Engine supports it fully; whether Floor 1 content ships spells is a content call (§12) | Aincrad canon is sword skills | — |
| Victory | Objective-based per side, not only "all enemies dead" | Source of many stories | — |
| Speed | Ordinary action-rate band ~0.7×–1.4× plus recovery floors | Speed multiplies everything | — |
| Knowledge | Instance + archetype memory; qualitative expert knowledge; 32–64 facts | Bounded memory, transferable learning | — |
| Engine count | One engine, fast and full modes tested equal | No semantic drift | — |
| Verification | No pinned hashes; self-consistency, invariants, trace diff, distribution sweeps | D28 | — |
| Narration | Built on storylets: observe → beats, offer → speech acts, event → encounter scripts; engine emits no prose | Reuses proven machinery and guardrails | — |
| Bridge timing | Bridge v1 after M4, boss/raid at M7 | World feedback early | Engine churn makes early bridging costly |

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

1. Does Floor 1 ship magic, and in what fiction (crystals, scrolls, mana)? The engine
   supports it; canon suggests sword skills, items and thrown consumables first.
2. Do prosthetics exist in Aincrad, and who makes them?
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
  calibration bound, tune **content** (data), not the test. If a bound is shown to be
  unreasonable, change it, and record the evidence in the deviation log.
- Never weaken, delete or skip a test to make it pass unless the test is wrong, and
  then say so in the commit and log. Tests of removed old combat code are replaced, not
  dropped: log old intent → new test in `docs/battle/TEST-MIGRATION.md`.
- Never add a dependency. Use `std`, `serde`, `blake3`, `postcard` and the existing
  workspace crates. (AGENTS.md: dependencies need approval; none is available.)
- Never run a formatter. Never `git push`. Never rewrite published history.
- Keep every commit building with `cargo test --workspace` green, except inside a
  single documented bridging step (B1, M7) where the old path is being replaced.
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
crates/battlelab/         battlelab        CLI
content/battle/           rules pack source (KDL) + ids.lock
content/battle-text/      narration pack source (KDL) + ids.lock
tests/battle/scenarios/   scenario files (KDL), the shared fixture set
docs/battle/              PROGRESS.md, DEVIATIONS.md, TEST-MIGRATION.md, REVIEW.md,
                          BENCH.md, AUTHORING.md
crates/cardinal/src/battle.rs   battle and battle-text compile targets
```

Compile-target rule: a battle pack's lock file is `<pack dir>/ids.lock` (not the
parent directory), so battle packs never collide with the world pack's lock.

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
| G6 determinism | `cargo xtask determinism --require-wasm` (extended with battle scenarios) |
| G7 contracts | `cargo xtask codegen --check`, only if `crates/protocol` changed |
| G8 umbrella | `cargo run -p battlelab --release -- check` |
| G9 docs | layout blocks, `PROGRESS.md`, `DEVIATIONS.md`, relevant specs updated |

`battlelab check` runs: content lint of both packs, all invariant and property suites,
every scenario twice natively with equal digests, fast/full equivalence on sampled
battles, view-leak tests, narration coverage and structure checks, and prints a
one-line summary per suite plus a nonzero exit on any failure. Each milestone adds its
suites to it.

## II.3 Milestones

Each milestone lists **Deliver**, ordered **Tasks**, and **Acceptance**. Numeric
acceptance bounds are targets for seeded sweeps (`battlelab sweep <scenario> --seeds
1..2000 --json`); tune content to meet them. "Win rate" excludes timeouts, and timeouts
(structural limit hit) must stay under 1% unless a scenario states otherwise.

### M0. Kernel

**Deliver.** The three new crates compiling for native and wasm; the scheduler, event
types, reducer, Log and Trace, keyed RNG tags; a minimal rules pack and its compile
target; scenario loading; determinism wiring; trace diff; `battlelab` skeleton.

**Tasks.**
- [ ] M0.1 Create `a2-battle`, `a2-battle-text`, `battlelab` crates; add to workspace,
  float lint, `wasm-check`, layout docs. `a2-battle` depends only on `a2-base` and the
  existing workspace deps `serde`, `postcard` and `blake3` (no new dependency).
- [ ] M0.2 Ids, `Permille`-based numeric helpers, the single `scaled` rounding rule,
  `RngTag` (append-only) and `stream` wrappers over `a2_base::rng`.
- [ ] M0.3 Scheduler (§4.1): occurrence queue ordered by `(tick, phase priority, source
  id, event id)`; `ActionSource`; phased actions skeleton; structural limits and the
  recorded stalemate result.
- [ ] M0.4 `Event`/`EventKind` (Appendix C), `Log`, reducer, causal parent links,
  `Outcome.digest` (blake3 of the canonical encoded log + final state).
- [ ] M0.5 `Trace` records and the `Recorder` policy (`Off`, `Log`, `Full`) with the
  invariant that recorder choice never changes the outcome.
- [ ] M0.6 `BattlePack` types and `BATTLE_PACK_FORMAT`; Cardinal `compile_battle(dir)`
  with dense ids, fingerprint, `<dir>/ids.lock`; minimal `content/battle/` (one channel,
  one humanoid body plan, one weapon family, one basic attack, vitality gauge, one
  doctrine "swing").
- [ ] M0.7 Scenario format (KDL, `tests/battle/scenarios/*.kdl`) and loader; five
  starter scenarios (see Appendix C).
- [ ] M0.8 `a2-runner` gains `battle <scenario> <seed> [pack]` printing the digest;
  `cargo xtask determinism` runs every scenario for seeds 1,2,3,42,1337 natively twice
  and under wasip1 and prints `battle <name> seed <n> <digest> (native = wasip1)`.
- [ ] M0.9 `battlelab`: `run <scenario> --seed`, `check`, `trace-diff <a> <b>`,
  `bench <scenario>`.
- [ ] M0.10 `docs/battle/*` files created; DECISIONS entry for the scope change and the
  new crates; `PROGRESS.md` mirrors this plan.

**Acceptance.**
- A0.1 G1–G9 pass.
- A0.2 Unit tests: scheduler breaks ties by ascending id and is independent of
  insertion order (shuffle test, 200 permutations); `scaled` matches a table for rates
  500–2000 and never returns 0 for positive input; adding a draw in one RNG stream
  leaves another stream's outputs unchanged.
- A0.3 Property test: for 500 random tiny scenarios, `Recorder::Off`, `Log` and `Full`
  give identical terminal state and `digest` of state (Log digest equal for `Log` and
  `Full`).
- A0.4 `cargo xtask determinism --require-wasm` prints 5 scenarios × 5 seeds with
  `(native = wasip1)`.
- A0.5 `battlelab trace-diff` on two runs of the same scenario prints `identical`; on a
  scenario with one changed content number it prints the first diverging event index
  and kind (covered by a test).
- A0.6 `battlelab bench` writes a baseline to `docs/battle/BENCH.md`.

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
  `crates/worldlab/src/report/style.css` via `include_str!`).
- [ ] M1.10 Scenarios and the relation tests below as `battlelab check` suites.

**Acceptance** (sweeps over seeds 1..2000):
- A1.1 G1–G9 pass.
- A1.2 *Fairness.* `duel-mirror` (identical builds, sides swapped by seed parity): each
  side wins 44–56%; timeouts < 1%.
- A1.3 *Armor monotonicity.* `duel-armor-ladder` (defender wears 0,1,2,3,4 covered
  pieces): mean vitality lost per attacker hit strictly decreases per step; defender win
  rate is non-decreasing per step within 2 percentage points of noise.
- A1.4 *Channel identity.* In `duel-channel-matrix`: P(sever | edged vs unarmored) ≥ 3×
  P(sever | blunt vs unarmored); P(fracture | blunt) ≥ 2× P(fracture | edged); against
  plate, blunt's mean armor ablation exceeds edged's; against mail, pierce's mean direct
  penetration exceeds edged's.
- A1.5 *Speed.* In `duel-speed` (rate 0.7, 0.8, 1.0, 1.2, 1.4 vs 1.0): win rate is
  strictly increasing in rate; actions per 1000 ticks scale with rate within 3%.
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
- A1.10 `battlelab bench` shows no more than 25% regression versus the M0 baseline per
  event (new features may cost), and records the new baseline.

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
- A2.5 *No stalls.* Across 10,000 duels, structural-limit stalemates < 0.1%.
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
- [ ] M4.8 Battle storylet engine in `a2-battle-text` (§5.1–5.3): `observe` kind with
  anchors, bounded role casting over the causal event graph, temporal predicates, beats
  with significance; compile target `content/battle-text/`; coverage tooling.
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
- A4.8 *Narration quality metrics* over 200 seeded `party-3v3-wolves` fights: every
  event kind narrated; summary tier mentions ≥ 90% of events with significance above the
  threshold; ≥ 8 distinct beat kinds appear across the corpus; no identical consecutive
  sentences; per-fight repeated-sentence share < 10% in the full tier.
- A4.9 `battlelab narrate --explain` lists, for every sentence, the storylet or template
  and the evidence events behind it.
- A4.10 Observe storylets never mutate battle state: a test runs narration on a finished
  log, then re-runs the battle and asserts identical digests.

### B1. Bridge v1 (ordinary encounters)

**Deliver.** The world simulation uses the new engine for ordinary monster encounters.
Boss and raid fights stay on the old resolver until M7, and both paths coexist.

**Tasks.**
- [ ] B1.0 *Baselines first.* Before touching `sim`, record baselines from the current
  commit: `worldlab batch --seeds 1..20 -o runs/baseline-pre-b1`, extract per-run floor
  clear, deaths, level distribution, hunts, wall time, and store the summary in
  `docs/battle/baseline-pre-b1.json`; also note `worldlab mvp --seed 1` wall time.
- [ ] B1.1 Battle content for Floor 1: 3 sword-class weapons, existing armor, 11 monsters
  with body plans, doctrines and strikes mapped to phrasebook, boss left for M7.
  Re-derive numbers so average matchup outcomes approximate the old resolver (tune by
  sweeps against the baseline).
- [ ] B1.2 `Setup`/`Dossier` builders from `World` (stats, equipment with condition,
  build, consumables, party, zone, briefing from beliefs, seed from `(world seed,
  episode, index)`); `Outcome` applier (carryover, injuries, durability, consumables,
  proficiency, learned facts, contribution, social events, loot and XP stay world-side).
- [ ] B1.3 Player state: build, persistent injuries, stress; size notes in
  `docs/mvp/architecture.md`; memory audit still passes.
- [ ] B1.4 Policy mapping: `potion_below`/`retreat_below` become doctrine parameters;
  heuristic agents keep working; external controller path unchanged for non-battle acts.
- [ ] B1.5 Chronicle: new kinds for lasting injury, rescue, flight, prosthetic, with text
  templates and significance weights; biography lines from promoted beats.
- [ ] B1.6 Replace `BattleRecord`/`BattleStep` for ordinary fights with the new Log/Trace
  /beats; retain significant-fight rule (every fatal or raid fight keeps the full record).
- [ ] B1.7 Rewrite the report's battle sheet to render from Log, Trace and beats via
  `a2-battle-text` fragments (§II.4); keep the report test suite green by porting tests.
- [ ] B1.8 Remove the replaced `sim::combat` ordinary-encounter code and tests; migrate
  intents into `TEST-MIGRATION.md`; remove `strike` content and its Cardinal validation
  once the phrasebook owns it (bump `PACK_FORMAT`, regenerate `ids.lock`).
- [ ] B1.9 Update `docs/mvp/floor1.md` §5, `docs/mvp/worldlab.md`, DECISIONS (D2/D18
  superseded note), ROADMAP Phase 3 text.

**Acceptance.**
- B1.A1 G1–G9 pass, including `worldlab` and report tests.
- B1.A2 `worldlab batch --seeds 1..20` completes: 20/20 runs, no panics, all end by
  floor clear, all-dead or stall, repeat-determinism holds (`cargo xtask determinism`).
- B1.A3 Versus `baseline-pre-b1.json`: floor-clear count ≥ baseline − 4 of 20; mean deaths
  per run within [0.5×, 1.5×] baseline; median final level within ±2; mean hunts per
  player within ±30%.
- B1.A4 Injury calibration over the 20 runs: permanent injuries per death in [1, 6]
  (target 2–4); meaningful temporary injuries per death in [8, 40] (target 15–30); at
  least 80% of runs contain at least one permanent injury.
- B1.A5 `worldlab mvp --seed 1` wall time ≤ 3× the recorded baseline; `battlelab bench`
  fast mode for `party-3v3-wolves` ≥ the throughput needed (record events/s) and the
  trace-off path allocates no per-event strings (bench note).
- B1.A6 Memory audit passes (`cargo run -p a2-worldlab --features memory-audit --
  audit-memory runs/<dir>`: `below_64kib_per_player` is true).
- B1.A7 The report's battle sheet renders a narrated, tiered fight from a real run;
  report tests assert escaping, expansion in place and no duplicated sheets; narration
  metrics from A4.8 hold on real-run fights.
- B1.A8 A seeded hunt in which a player is maimed produces a biography line and a
  chronicle event (test), and the injured player's later fights show the capacity
  change (e.g. reduced mobility) in their Log.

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
- A5.1 G1–G9 and B1 acceptance still pass (re-run baseline comparison).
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
- [ ] M6.2 Prosthetics as item-backed anatomy nodes with different capacities; craft path
  for smiths; fighting-style change via capacities.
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
- A7.1 G1–G9 and all earlier acceptance pass; `sim::combat` old code is gone
  (`git grep` for the removed entry points returns nothing).
- A7.2 *Boss scenarios* (sweeps): a well-briefed party of level-appropriate players clears
  `boss-floor1` in 35–75% of seeds; a party briefed with the stale pattern clears at least
  20 points less often; a party of half the recommended power clears < 5%.
- A7.3 *Part breaks.* Breaking the authored part removes the attacks gated on it for the
  rest of the fight (property test) and produces the part drop.
- A7.4 *No categorical immunity.* The lint fails any boss content that grants blanket
  status immunity; resistance and control protection are used instead.
- A7.5 World batch (`--seeds 1..20`): clear rate within 5 points of or better than B1;
  boss attempts that fail leave a retreat/defeat record with learned facts that raise the
  next attempt's clear rate (aggregate test over the batch).
- A7.6 Report renders a boss fight with phases, part breaks and exposure beats.

### M9. Human interface

**Deliver.** The external controller (human, MCP) plays battles through the same
`ActionIntent`, via the pause API and protocol types.

**Tasks.**
- [ ] M9.1 `Battle` resumable state machine (`advance`/`submit`) with the intent log as
  replay; mid-battle snapshot/resume.
- [ ] M9.2 Protocol: `BattleRequest` (a serialized `CombatView` and legal intents) and
  `BattleChoice`; kebab-case variants, snake_case fields, no 64-bit integers; bump
  `PROTOCOL_VERSION`; `make codegen`; MCP tool schema test entries.
- [ ] M9.3 `worldlab play` and MCP tools drive a battle to completion; heuristic agents
  and the external controller share every code path past the decider.
- [ ] M9.4 Replay: an input log containing battle choices reproduces the world hash.

**Acceptance.**
- A9.1 G1–G9 pass, including `codegen --check` and the MCP schema test.
- A9.2 A scripted external controller plays a full fight through the protocol; the same
  script through the in-process `Decider` yields identical digests.
- A9.3 Mid-battle snapshot and resume produce a digest identical to an uninterrupted run
  (property test, 500 fights).
- A9.4 Search the code: no branch tests "is human" inside `a2-battle` (a test greps for
  `External` outside the decider adapter).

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
  rescue, caster interrupt, wrong-briefing, boss raid, prosthetic veteran, surrender).
- [ ] M8.7 Final documentation sweep; remove obsolete notes; ensure no code comments cite
  plan sections.

**Acceptance.**
- A8.1 G1–G9 pass; `battlelab check` runtime < 5 minutes on a developer machine.
- A8.2 Dominant-strategy search flags no build/doctrine that wins ≥ 70% against ≥ 80% of
  matchups; flagged outliers (if any) are tuned in content and the report is attached.
- A8.3 `make battle-demo` produces the gallery; every curated fight has headline, summary
  and full tiers, an explain view, and passes the narration metrics.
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
- **Visual checks.** There is no repo tool for screenshots; use headless Chrome on the
  generated HTML: `"/Applications/Google Chrome.app/Contents/MacOS/Google Chrome"
  --headless=new --disable-gpu --hide-scrollbars --window-size=1500,1000
  --virtual-time-budget=3000 --screenshot=out.png file:///abs/path.html`. For stable frames
  inject `<style>*{transition:none!important;animation:none!important}</style>`; to open a
  panel, inject a small module script that clicks the relevant `[data-ref]` link; to check
  dark mode, view a temp copy with `@media (prefers-color-scheme: dark)` replaced by
  `@media all`. Check 1500×1000 and 500×1000, light and dark, and read the images. If no
  browser is available, rely on the structural report tests and log it in DEVIATIONS.md.
- **Old data.** Existing saved runs from before B1 are not loaded by new code (the pack
  fingerprint and format guard it); do not write migration code.
- **Protocol/versioning.** Any `crates/protocol` change follows AGENTS.md rule 7 and bumps
  versions; battle content formats bump `BATTLE_PACK_FORMAT`.

## II.5 Definition of Done

All of the following, verified by running the commands:

1. Every milestone's acceptance items pass (M0–M9, B1, M8), recorded in
   `docs/battle/PROGRESS.md` with the date and key metrics.
2. Gates G1–G9 pass on the final commit, and `battlelab check` exits 0.
3. `worldlab batch --seeds 1..20` completes with the world-level criteria of B1.A2–A4
   and A7.5 and the memory audit passing.
4. `make battle-demo` produces the gallery of ≥ 12 narrated fights; the viewer expands
   calculations in place and renders correctly at desktop and mobile widths (the
   existing headless-browser screenshot procedure produces review images in
   `runs/battle-review/final/`).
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
    pub digest: [u8; 32],
}

pub fn resolve(pack: &BattlePack, setup: &Setup, deciders: &mut dyn Deciders,
               recorder: Recorder) -> Outcome;
pub struct Battle { /* resumable */ }
impl Battle {
    pub fn new(pack: &BattlePack, setup: &Setup, recorder: Recorder) -> Battle;
    pub fn advance(&mut self) -> Step;        // Need(ChoiceRequest) | Done(Outcome)
    pub fn submit(&mut self, actor: ActorId, intent: ActionIntent) -> Result<(), Reject>;
    pub fn snapshot(&self) -> Vec<u8>;  pub fn restore(pack: &BattlePack, b: &[u8]) -> Battle;
}
pub trait Decider { fn choose(&mut self, view: &CombatView) -> ActionIntent; }
pub enum Recorder { Off, Log, Full }
```

### C.2 Events (initial append-only set)

`BattleStarted`, `ActionIntentObserved{observer,source,cue,specificity}`,
`ActionStarted`, `ActionInterrupted{by,refund}`, `ActionResolved`,
`AttackResolved{target,location,margin,degree}`, `GuardResolved`, `ArmorDamaged{piece,
amount}`, `DamageApplied{part,vitality}`, `WoundCreated{part,kind,severity}`,
`PartConditionChanged`, `PartSevered`, `ItemDropped`, `StatusApplied`, `StatusExpired`,
`GaugeChanged`, `MoraleStateChanged`, `Moved`, `Intercepted`, `SpeechAct`, `Downed`,
`Stabilized`, `Died`, `Fled`, `Routed`, `Surrendered`, `ObjectiveMet`, `ScriptEvent`
(authored cause), `TriggerCapped`, `BattleEnded`. Every event carries `id`, `tick`,
`cause: Option<EventId>`. Discriminants are append-only.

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

### C.5 Knowledge and Dossier

```rust
pub struct KnowledgeFact { pub key: FactKey, pub subject: Subject, pub value: i32,
    pub confidence: u8, pub provenance: Provenance, pub last_confirmed: u32 }
pub struct Dossier { pub people: Vec<PersonCard> /* name, pronouns (default they/them),
    trait tags, history tags */, pub relations: Vec<(ActorId, ActorId, RelationTag)>,
    pub items: Vec<ItemCard> /* provenance: maker, material, repair history */ }
```

### C.6 Content schemas (KDL, illustrative; names binding)

```kdl
// content/battle/anatomy.kdl
body-plan "humanoid" {
    part "torso" weight=40 integrity=100 tags="vital" 
    part "head"  parent="torso" weight=8  integrity=40 tags="vital head" capacity "vision" 1000
    part "left-arm" parent="torso" weight=14 integrity=45 tags="limb" severable=#true {
        capacity "grip" 500
    }
    part "left-hand" parent="left-arm" weight=3 integrity=20 tags="limb weapon-hand" capacity "grip" 500
    part "left-leg" parent="torso" weight=15 integrity=50 tags="limb locomotion" severable=#true
    // right side mirrors the left
    wound-threshold "crippled" at=600 ; wound-threshold "severed" at=1000 channel="slash"
}

// content/battle/equipment.kdl
weapon-family "longsword" channel="slash" reach=1 hands=1 grants="slash" "thrust" "guard"
armor "iron-vambrace" slot="arms" covers="left-arm right-arm" coverage=800 integrity=60 {
    protection channel="slash" soak=4 reduce=250 threshold=8
    protection channel="blunt" soak=1 reduce=100 threshold=6
}

// content/battle/abilities.kdl
ability "slash" tags="weapon:sword melee" {
    intent "damage" "single"
    phases startup=12 resolve=2 recovery=18
    costs stamina=6
    selector "enemy" range="engaged"
    effect damage channel="slash" scale=1000
    telegraph at=0 cue="weapon-raised" specificity=1 ; at=6 cue="diagonal-cut" specificity=2
    interrupt refund=#false
}

// content/battle/statuses.kdl
status "bleed" tags="wound" stack="add" cap=5 {
    period 20 { effect gauge "blood" -4 }
    removed-by "treat:bleed"
}

// content/battle/doctrines.kdl
doctrine "cautious" {
    rule when="self.vitality-share < 400" do="flee"
    rule when="enemy.exposed-part" do="called-shot" target="enemy.exposed-part"
    utility weight "damage" 600 ; weight "safety" 900
    retreat-below 450 ; potion-below 350
}

// content/battle-text/storylets.kdl
storylet "rescue-from-the-second-blow" kind="observe" {
    anchor on="intercepted"
    role "rescuer" from=(sel)"event-actor"
    role "rescued" from=(sel)"event-protected"
    role "threat"  from=(sel)"event-attacker"
    require "was-endangered" of="rescued"
    within ticks=60 "wound-created" on="rescued" by="threat"
    weight 700
    present "rescue-interposed"
}
phrase "wound-created" when="channel=slash severity=deep part-tag=limb" {
    text "{attacker}'s blade opened {victim}'s {part}, and the blood came quickly."
}
```

### C.7 Starter scenarios (names binding; files in `tests/battle/scenarios/`)

`duel-mirror`, `duel-armor-ladder`, `duel-channel-matrix`, `duel-speed`,
`duel-doctrine-matrix`, `duel-caster-vs-veteran`, `party-guarded-rear`,
`party-3v3-wolves`, `party-vs-kobolds`, `party-leader-death`, `boss-floor1`. A scenario
declares sides, combatant templates (species, equipment, doctrine, knowledge), a seed
range, and the metrics a suite asserts.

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
