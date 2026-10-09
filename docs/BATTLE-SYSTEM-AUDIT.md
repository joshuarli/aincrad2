# Aincrad2 battle-system audit and implementation plan

Implementation tracking: [qualification record](battle/AUDIT-QUALIFICATION.md) and [completion review](battle/AUDIT-COMPLETION-REVIEW.md). The campaign is incomplete; focused passes do not satisfy the entire acceptance matrix. The original static findings below remain as the campaign specification; implementation and measured qualification status are recorded separately.

## Audit basis

Repository: `joshuarli/aincrad2`  
Revision inspected: `fd6e381241e63371a6dabcb4b48f848aebd40641`  
Deliverable: source-grounded audit and proposed engineering backlog; no repository changes.

This was a static review of the battle execution, anatomy, effects, equipment/capacity, spatial selection, perception, morale/tide, boss-world integration, representative arsenal and body-plan content, and battle authoring/status documentation. The repository was read through the GitHub connection. The code was not built or executed here. Consequently, findings below distinguish directly visible behavior from execution-path risks that still need an executable reproduction. This is not a claim that every content entry, scenario, or possible runtime state has been exhaustively tested.

**Core recommendation:** make the ability's stated intent, its legal anatomical targets, the contact that actually occurs, the resulting functional loss, the battle's reaction, and the persistent aftermath agree. Add depth by connecting those layers—not by adding disconnected injury names or arbitrary critical-hit death rolls.

The requested Skull Splitter change is a correctness requirement. Boss defeat should become a decisive encounter event. Creature-specific decapitation, individual eyes, and multiple heads require coherent anatomy and source identity, rather than isolated special cases.

### Evidence notation

- **C — source-confirmed:** the cited data or code directly establishes the behavior. This does not mean it was reproduced in a running game here.
- **E — execution-path risk:** the reviewed code implies a problematic interaction; add the named regression before treating it as a reproduced defect.
- **D — design gap:** a current abstraction cannot express the requested behavior cleanly; not necessarily a violation of the original design.
- **H — historical backlog:** recorded in repository documentation; current reachability and balance must be remeasured.

Priorities: **P1** correct broken semantics or prevent incorrect outcomes; **P2** extend shared infrastructure and consistency; **P3** deepen content after the foundation works. Source keys refer to the register at the end.

## 1. Findings register

### Targeting, contact, and space

| ID | Priority / evidence | Finding | Required change and acceptance condition |
|---|---|---|---|
| T01 | P1 / C | Illfang's `lord-axe` doctrine explicitly selects `skull-splitter` with `aim="limb"`. [S01] | Remove the contradictory order. The technique must select an available head, and a caller cannot override it to a leg. Test AI and submitted player intents. |
| T02 | P1 / D | A called shot only increases matching part weights; `locate` leaves all other attached parts eligible. Changing T01 to `aim="head"` alone therefore does not make Skull Splitter head-only. [S02] | Separate preferred targeting from restricted targeting. An undeflected Skull Splitter body hit must strike its selected head. A miss or explicit defensive interception is allowed; an unexplained leg hit is not. |
| T03 | P1 / C | Aim validation checks a static body tag, not an attached, currently eligible part instance. Legal choices contain an ability and actor, not an anatomical target/source. [S03, S10] | Use one canonical legality contract for UI, AI, submission, and resolution. Return structured reasons for absent, lost, hidden, protected, or unreachable anatomy. Revalidate at commitment boundaries. |
| T04 | P1 / C | `Struck` lacks the impacted part. Damage `on-hit` effects receive the victim and event but not the contact location. Its `delivered` value is actually vitality lost, although part damage can occur without vitality loss. Explicit wound effects choose the first matching part. [S02, S04, S05] | Introduce a typed impact result with actual part, contact surface, penetrating damage, transferred force, structural damage, vitality loss, and defensive outcome. Bind local follow-ups to that impact. |
| T05 | P1 / C | Representative content contradicts contact semantics: Close Hew applies `hamstrung` after any qualifying hit; Bell Ringer and Concussive Blow apply head-like control effects without head contact requirements; Shield Breaker applies generic `armor-cracked`; the greataxe haft shove inherits an edged/slashing attack. [S12] | Review every technique's mechanical promise. Make effects anatomy/contact-dependent or change the name/description. A haft contact must use its authored impact channel, not automatically the blade's. A shield-breaking claim needs a shield/guard interaction. |
| T06 | P1 / C | `expand_targets` validates primary range, but `Row` adds secondary actors by side/slot without a distance check. It also includes the primary before checking the row shape. Other shapes have their own side/range conventions. [S08] | Define eligibility for every affected actor, including range, geometry, side/friendly fire, and primary membership. A row/front melee sweep cannot reach a distant front-row actor merely because another target is in reach. |
| T07 | P2 / D | Knee-height Tail Sweep and chest-height Tsumujiguruma use general hit locations. The current range-band model does not encode those strike paths. [S01, S02, S08] | Add compact attack-height/contact profiles and posture/exposure rules. Do not replace every low sweep with a universal `leg` filter: a prone creature's torso or a low creature's head may occupy that path. |

### Anatomy and functional consequences

| ID | Priority / evidence | Finding | Required change and acceptance condition |
|---|---|---|---|
| A01 | P2 / D | Generic severing and lethal head destruction exist, but default humanoid and Illfang heads are vital and not marked severable; they lack an explicit neck/head separation model. [S01, S05, S06] | Author actual decapitation where appropriate, with an attachment, a detachment mode, and a species survival rule. Do not implement it as an unconditional kill proc. |
| A02 | P1 / C | `lost-eye` is a repeatable categorical wound on any qualifying `head`, not the destruction of a particular eye. The wound list does not enforce an eye inventory. [S05, S06] | Allocate an injury to a specific remaining eye or a bounded organ-cluster member. A creature cannot lose more eyes than it possesses. Head wounds may damage an eye only when the contact and anatomy support it. |
| A03 | P1 / C | A wound's penalty affects every capacity on its part. A humanoid head supplies both vision and casting, so lost-eye's generic penalty affects both. [S06, S07] | Make impairments capability-specific. Eye loss affects appropriate sight functions; it must not inherently damage unrelated casting unless that creature or spell explicitly requires that eye. |
| A04 | P1 / C | Wound eligibility uses damage channel, depth, and broad part tags. A plant bulb tagged `head` can qualify for lost-eye/concussion, and a vine tagged `limb` can qualify for bone-related wounds. Imported ooze pseudopods are also `limb`. [S05, S06] | Separate anatomical role, material/tissue, and function. Fracture requires a suitable rigid structure; tendon injury requires tendons; organic bleeding requires the relevant physiology. Authored exceptions remain possible. |
| A05 | P2 / D | Survival uses a sticky `vital_lost` flag. There is no native rule for “at least one of these heads remains viable.” [S05] | Add bounded survival groups and distinguish death, collapse, and loss of a function. One head's loss must not necessarily kill a multiheaded actor; losing the final required head must not leave it indefinitely alive. |
| A06 | P1 / C | On parent loss, descendants are set to Gone directly; the vital flag is updated for the directly changed part, not each removed descendant. Descendant traversal also assumes parent-before-child array order. The imported serpent's head and neck are siblings. [S05, S06] | Resolve a validated anatomical subtree, emit attributable consequences, and reevaluate survival from resulting anatomy. Correct the serpent hierarchy. A non-vital neck cannot carry a vital head away without survival being reconsidered. |
| A07 | P2 / C | Accumulated structural damage is compared with the incoming channel's sever threshold, and a Gone severable part emits `PartSevered` irrespective of whether it was cut, crushed, or burned away. [S05, S13] | Distinguish destruction from detachment and record the cause/mode. Preserve the possibility of finishing a weakened attachment, but do not let a trivial later hit automatically inherit an incoherent cutting outcome. |
| A08 | P1 / C | Equipment mounts use the first matching slot, source clocks use the first associated part, and abilities are deduplicated by ability definition ID. Two heads sharing jaws/Bite therefore cannot simply be added as equivalent independent sources. [S03] | Introduce mount/source/ability-instance identity. A two-headed actor must have two independently usable Bite instances, while remaining one creature for vitality, victory, XP, and ordinary morale. |
| A09 | P1 / E | Readiness checks stop crippled source clocks, but `set_condition` does not itself invalidate their in-flight actions. Resolution checks generation, not current equipment/part usability. Tail Sweep has no authored stagger interruption. [S01, S03, S05] | Reproduce “tail lost during wind-up.” Cancel unreleased actions whose required source disappears; preserve already released projectiles/effects under an explicit release contract. Do not depend on generic stagger to make a missing source stop working. |
| A10 | P1 / C | Hand availability counts authored grip-bearing parts and condition, rather than their wound-reduced functional grip. Natural weapons use a Gone usability cutoff, whereas source clocks stop at Crippled. [S07, S08] | Make capability and resource requirements consistent. A nonfunctional hand cannot satisfy two-hand use; an unusable jaw cannot bite merely because it remains attached. Define free/occupied hand allocation and source-specific requirements. |
| A11 | P2 / C | `perceive` projects other actors' health bands, gear, injuries, position, and posture without gating those fields by the viewer's sensory capacity. It reports the first source clock's posture. [S10] | Separate truth from sensed facts. Blindness must change observability and targeting, not only accuracy. Multiple heads need source-aware telegraphs and posture; alternative senses need distinct limits. |
| A12 | P1 / C | Upkeep sums untreated wounds without excluding removed parts, then adds topmost stump bleeding. Existing wounds on an amputated subtree remain in the wound/carryover list. [S03, S07] | Retire removed tissue's active physiology, create appropriate stump trauma once, and preserve old injuries only as history. Bleeding from a detached hand must not continue draining the owner on top of the new stump. |
| A13 | P1 / C | Battle treatment marks every matching wound `treated` with one boolean. A wound requiring both bleed and fracture treatment does not retain separate completion states. Stabilization separately suppresses blood loss. [S04, S06] | Track the treatment dimensions actually needed: bleeding controlled, supported/set, infection care, stabilized, repaired. Define how many wounds a treatment action addresses and what temporary stabilization guarantees. |
| A14 | P1 / C | Entry rehydrates wound records but does not reapply a wound's `cripples` transition; the fresh part states retain their default condition unless absent/prosthetic. Part damage/condition are not fully represented by ordinary injury carryover. [S03] | Make the battle → world → battle round trip preserve functional impairment until explicit healing changes it. A still-fractured limb must not return as Sound with regained hand eligibility simply because a new encounter began. |

### Boss encounters, morale, and aftermath

| ID | Priority / evidence | Finding | Required change and acceptance condition |
|---|---|---|---|
| B01 | P1 / C | A witnessed fall receives the same generic tide step as other deeds; leader multipliers affect individual morale, not tide magnitude. Ordinary configured step is 25, bound 100, Surging threshold 75. [S09, S13] | Add a decisive boss-defeat event and authored tide policy. With guards remaining, Illfang's true defeat must produce a conspicuous party-favorable surge, not merely one ordinary increment. |
| B02 | P1 / C | Illfang enters the world battle with `leader=false`. Meanwhile the morale path treats `NerveProfile::Sentinel` victims as leader-like. [S09, S11, S14] | Separate encounter importance, command role, command relationships, and psychological response profile. A guard's species classification must not stand in for the lord's command significance. |
| B03 | P1 / C | The FoeFelled matching path accepts Downed/Died with a credited actor without the hostile-side check used by the damage-deed path. [S09] | Reproduce allied lethal friendly fire and enforce relationship-correct deeds. Killing a companion must not generate an enemy-felled morale/tide reward for that same side. |
| B04 | P1 / D | Fall deeds require an attributed actor, and ordinary non-self-lift deeds require qualifying witnesses. Boss significance is not represented independently of those requirements. [S09] | Encounter milestones must remain valid after bleeding, hazards, a dead attacker, or missing killer attribution. Apply objective-level tide separately from each individual's perceived morale reaction. |
| B05 | P1 / C | The boss's nodachi is a zero-hand natural weapon on the torso. Phase text says the axe is discarded and a long blade is drawn in both hands. The declaration changes doctrine/status rather than performing a corresponding loadout transition. [S01] | Implement actual held/stowed/dropped equipment states and weapon switching. Injured hands, disarm, weapon recovery, and fallback attacks must remain valid through the phase transition. |
| B06 | P1 / C | Boss setup restores HP share but supplies no carried injuries. The world records the remaining boss HP, not its lost tail/other parts, between attempts. [S11] | Persist the boss's relevant body/equipment state, or author an explicit regeneration/reset event. Damage cannot be declared persistent while anatomy silently regenerates at setup. |
| B07 | P1 / C | Boss part drops use `Carryover::broken`, which includes Crippled as well as Gone. With a fresh body next attempt, repeat extraction also needs explicit policy. [S03, S11] | Bind material loot to a severed/harvested part instance and its ownership/generation. A bruised or merely disabled tail is not automatically a detached tail spine. Prevent duplicate extraction without authored regrowth. |
| B08 | P1 / C | `phases_reached` derives reached phases from final vitality, counting all phases on death. The world then uses reached phases to teach patterns. [S11] | Persist PhaseEntered and witnessed/communicated phase facts. Killing a boss before it uses its last form must not teach everyone that unseen form. |
| B09 | P1 / C | Each death sets the killer's generic `last_hit`; the boss prize chooses a surviving contribution entry with that flag. This is not specifically the boss's killing blow. [S05, S11] | Record the actual target-specific death cause and kill attribution. A sentinel kill must not qualify as Illfang's last hit for the Coat of Midnight. Specify assists and no-attribution fallback separately. |

### Robustness, presentation, and integration

| ID | Priority / evidence | Finding | Required change and acceptance condition |
|---|---|---|---|
| R01 | P1 / C | Legal choices are truncated at 48 ability/actor pairs while iterating abilities. Submission uses the truncated list too. A large target count can crowd out later abilities. [S03, S10] | Separate complete legality from bounded presentation. Use factorized choices or pagination without making omitted techniques mechanically illegal. Adding eyes and heads must not multiply this starvation problem. |
| R02 | P2 / E | Per-action target RNG identity uses the target ordinal's low six bits. Expanded areas have no corresponding 64-target limit in the reviewed function. [S03, S08] | Exercise 65+ affected actors and key independent hit streams by stable target/source/hit identity, or enforce a documented supported bound. Reorder tests must distinguish intended primary-first behavior from accidental correlation. |
| R03 | P2 / C | The wound chooser ignores eligible kinds after 12; the armor path collects at most six qualifying pieces before sorting. [S02, S05] | Remove silent semantic truncation, or reject unsupported content at compile/validation time with precise diagnostics. Do not silently change outcomes when a new wound/armor entry is added. |
| R04 | P1 / E | `validate` indexes an ability before checking whether it is known; it consumes only the first supplied actor target and does not validate every auxiliary choice in the shown path. [S03] | Audit external input boundaries. Out-of-range IDs, extra targets, stale part/source IDs, unsupported stance/zone values, and malformed snapshots must reject safely rather than panic or silently mean something else. |
| R05 | P1 / E | Ordinary interruption deliberately spares blows resolving on the same tick, but death removes all clocks and ending is checked after each occurrence. [S03, S05] | Add a lethal same-tick trade test. Explicitly define when attacks become irrevocably released and when victory is evaluated; avoid an undocumented actor-ID advantage in supposedly simultaneous trades. |
| R06 | P2 / D | Recovery locates dropped gear by a lost flag and an available hand, not a ground-item position. The status document also records gear ownership after flight as unfinished. [S05, S16] | Track dropped equipment location/ownership and recovery reach. Decide who actually carries a detached part or dropped weapon out of a retreat. |
| R07 | P2 / H | The status document records parry-price cliffs, duel-centric style calibration, world integration gaps, incomplete learning export, thin narration, and uncalibrated future-floor templates. Some entries are historical and coexist with later updates. [S16] | Reconcile the ledger against current code. Rerun present-day matrices before quoting old percentages. Treat combat diversity as unfinished until agents/world equipment/knowledge actually exercise it. |
| R08 | P1 / D | Part IDs and persisted wound fields are positional/narrow identifiers, and snapshots/replays serialize battle state. Adding necks/eyes can reinterpret old injuries if layouts are changed carelessly. [S03, S11, S15] | Version the affected formats and migrate anatomical identity explicitly, or reject incompatible data safely. Never let an old left-leg injury load as a newly inserted eye. |
| R09 | P2 / C | Tide comeback counting requires a direct negative-to-positive crossing; going through exactly zero across two updates is not counted. `move_tide` also emits TideChanged when clamping leaves the value unchanged. [S09] | Define a comeback across neutral consistently, retain the last meaningful side, and distinguish attempted pressure from an actual tide change. Test negative → zero → positive and repeated deeds at the tide bound. |

## 2. Proposed behavioral specification

The identifiers and field names below describe a proposed design. They are not claims about currently supported KDL grammar.

### 2.1 Abilities should declare what they can actually do

An ability should have a typed contract covering its emitting source, necessary capacities/equipment, target actor relationship, anatomical target policy, contact mode, spatial path, and local follow-up conditions.

Use distinct anatomical policies:

- **Unplaced:** an ordinary attack selects among currently reachable/exposed body surfaces.
- **Preferred:** a called shot biases the distribution toward a compatible region; a different legitimate hit remains possible.
- **Restricted:** a technique requires an eligible part or functional group. Resolve the selected instance at commitment. An undeflected body hit cannot silently fall outside the restriction.
- **Swept/profiled:** area contacts are drawn from the surfaces actually crossed by the attack's path for each victim.

Skull Splitter is Restricted(head), not merely Preferred(head). For a two-headed monster, the chosen head must be explicit. For a headless slime, the move is unavailable with a clear explanation; ordinary attacks remain available. For an inaccessible giant's head, the player needs appropriate reach or an opening such as a lowered head. That is an opportunity for tactics, not a special immunity.

A defensive interception may change what is physically contacted. A shield, raised forearm, or protector can block a head-directed attack. Preserve both **intended target** and **actual contact** so the log explains the difference. Do not disguise a random leg hit as an interception.

Loss of the selected part during wind-up has an authored policy: cancel, strike the vacated space, or perform a specifically allowed retarget. A head-only technique never defaults to the torso simply because its original head disappeared. Validate before costs at selection; apply the declared commitment/refund rule when legality changes after costs are paid.

### 2.2 One impact record should drive every consequence

Replace ambiguous follow-up context with an impact result that contains:

| Field | Purpose |
|---|---|
| Actor, ability instance, source instance, weapon/contact mode | Who performed which physical action. |
| Intended actor/part and actual actor/contact part or equipment | Preserve aim, interception, guard, and deflection. |
| Hit degree and failure/defense reason | Distinguish miss, graze, blocked contact, armor stop, and penetrating hit. |
| Delivered force, transferred force, penetrating/structural damage, vitality loss | Prevent HP loss from standing in for all physical consequences. |
| Wounds, capability changes, part transition, source interruption | Associate functional results with the actual impact. |
| Stable causal/root action IDs | Credit bleeding, assists, loot, tide, and narration without relying on the last unrelated hit. |

Distinguish triggers such as on-contact, on-guard-contact, on-penetration, on-local-injury, on-part-disabled, on-detachment, and on-death. A hamstring follow-up needs an appropriate injury site and mechanism. A weapon-clash technique may matter even when body vitality loss is zero. A barrier that prevents contact should prevent flesh injury; its impulse behavior should be explicitly authored.

### 2.3 Anatomy should separate role, material, function, and attachment

Keep one actor per creature. Represent the important anatomy as a bounded graph of stable instances. A useful human prototype is torso → neck → head → left/right eye, with jaw and other organs added only when they produce meaningful decisions.

Each relevant node needs a stable identity, parent attachment, semantic role, tissue/material profile, spatial exposure, capacities, equipment mounts, optional action source, injury eligibility, and survival contribution. These are different dimensions: `head` does not mean “has biological eyes, a brain vulnerable to concussion, and human blood.”

Avoid a full tissue simulator. Small interchangeable structures can use bounded organ clusters, provided a named injury consumes a real member and the UI can identify meaningful targets. Individual eyes/heads deserve separate instances when they create distinct tactics. Ordinary fingers can remain a constrained cluster until individual fingers matter.

Local damage must recompute local capabilities first, then aggregate into whole-body functions. Do not apply every injury's penalty indiscriminately to everything on its parent node. Movement should distinguish ground locomotion, flight, swimming, and other authored modes; damaged wings should affect flight rather than pretending every creature walks with one scalar mobility pool.

### 2.4 Decapitation and destruction are different outcomes

Define a small set of structural outcomes: injured, functionally disabled, destroyed in place, detached, and regenerated/replaced. Preserve historical identity even when a node is no longer active.

A decapitation requires a compatible attachment and an attack capable of detaching it under current protection and structural conditions. Prior damage can make detachment easier, but a trivial later damage channel should not produce a mechanically unearned clean severing. A hammer might crush a skull; extreme tearing or impact can detach anatomy when the creature/contact rules explicitly permit it. The prose should describe the actual mode.

Survival needs explicit rules, not a head-name special case:

| Creature design | Proposed outcome of head loss |
|---|---|
| Single-headed humanoid | Loss/destruction of the required head or its life-critical system is fatal. |
| Two-headed creature with redundant heads | One head removes its associated sensing/actions; the actor survives while another required head remains. |
| Hydra-like creature | Head loss follows an authored survival/regrowth rule; the final head and body-core rules must be explicit. |
| Body-core-powered construct | Removing a head/sensor assembly may disable sight or attacks without destroying the core. |
| Headless or distributed organism | No decapitation target exists. Damage affects its actual critical structures. |
| Undead creature | Behavior is authored for that kind; neither universal head immunity nor universal head-shot death is assumed. |

Removing a parent must remove/disable its descendants, stop their active physiology, invalidate relevant unreleased actions, detach relevant gear, and reevaluate survival as one deterministic transaction. Record enough child consequences for UI/narration without rewarding a separate “part break” for every eye and tooth that left with one head.

### 2.5 Eye injury must be a real tactical state

Separate irritation/obscuration, a temporary eye wound, permanent damage, and eye destruction. A general head hit need not injure an eye; compatibility and contact determine whether it can.

For a human, one eye lost should seriously impair precision/depth-dependent actions and affect relevant awareness, without automatically erasing all vision or unrelated spellcasting. Two eyes lost removes normal vision. A cyclops' single eye matters differently. A creature with several eyes or several heads loses the function of the affected organs, not a universal fixed fraction copied from human anatomy.

Alternative senses must be useful but limited. Hearing does not disclose exact exposed eye locations; scent does not supply a visual telegraph's precise timing; tremorsense should depend on its authored environmental coupling. A blind actor can remember, hear, feel, or infer a threat without receiving a perfect visual inventory of everyone in the room.

Protection is local. Eye targets must inherit the appropriate helmet/visor/face protection, with genuine openings where authored. Adding eye nodes must not accidentally create permanently unarmored targets simply because existing armor covers `head` rather than `eye`.

Make permanent injuries consequential, not frequent arbitrary ambushes by RNG. Use clear exposure, significant contact, suitable damage, and readable risk. Measure maiming/death rates after the Skull Splitter change; moving its attacks from limbs to vital heads is an intentional balance change, not a cosmetic patch.

### 2.6 Multiheaded creatures need source instances

Separate an ability definition from an executable ability instance. A suitable conceptual identity is `(ability definition, source instance, mounted equipment instance)`. Cooldowns, charges, telegraphs, and local disabling belong to an instance unless content deliberately declares a shared pool.

A two-headed creature should be one actor with two head/jaw/eye subtrees and two Bite sources. Each can wind up, choose targets, be read, and be disabled independently. Shared body movement, blood/vitality, and body-wide stagger remain shared where appropriate. Local head concussion need not stun the entire creature; body-wide loss of footing may disrupt all unreleased heads.

Build in this order: one head, two heads without regeneration, different head functions, then regeneration. A three-headed creature can have distinct bite/breath/gaze capabilities without becoming three independent actors with duplicated XP and death rewards.

Regrowth must have a finite authored bound, timing, resource/condition requirements, and source-generation identity. It must explicitly reactivate or replace clocks. Fire suppresses regrowth only if the relevant stump is actually treated by the required effect. Regrowing heads does not create an unlimited loot, XP, or tide farm.

### 2.7 Boss death should be a decisive encounter event

Add a typed event such as `BossDefeated`/`DecisiveThreatRemoved` carrying the encounter threat identity, actor, causal death, attribution where available, affected side, and surviving dependent actors. Keep this generic enough for commanders, summoners, queens, and multiple-boss encounters.

For Illfang, the proposed acceptance rule is deliberately strong:

> After Illfang truly dies while hostile guards remain, the encounter tide is at least the party-relative Surging threshold before the next guard decision. This occurs exactly once for that true defeat, and does not itself end the fight.

On the current configured scale, a proposed implementation is:

`party_relative_tide_after = min(bound, max(surging_threshold, party_relative_tide_before + boss_defeat_impulse))`

This is a proposed policy, not a description of current code. Merely adding 75 to a tide of -100 would leave the party behind; a floor expresses the user's requested decisive reversal. Calibrate the impulse and subsequent decay through scenarios. Do not permanently clamp tide or make counterplay impossible.

Separate encounter-level tactical change from individual emotion. Party morale/momentum and guard reactions can depend on witnessing, credible calls, loyalty, discipline, and species psychology. A mindless guardian may continue fighting; fanatics may become desperate; ordinary guards may lose cohesion, surrender, or flee. All of those can coexist with the party having removed the main threat.

Do not use the `Sentinel` nerve profile as a substitute for a commander relationship. Do not require a living credited attacker or a high-perception witness for the encounter milestone itself to exist. Do not grant a foe-felled benefit for killing an ally. A downing followed by death should not receive duplicate fall credit; a phase change, false death, regrowth, or snapshot restore is not another true boss defeat.

Avoid stacking the same decisive action's telling blow, head loss, downing, death, and milestone into an accidental series of independent massive swings. Preserve the causal subevents for narration while applying an explicit aggregation/deduplication policy to morale rewards.

### 2.8 Boss phases and aftermath must carry real state

Replace the nodachi's natural-weapon workaround with an actual equipment transition: stowed → drawn/held, axe → dropped/stowed. Enforce both-hand availability and recovery. Provide an appropriate fallback when the boss loses a hand; do not grant an invisible natural blade to make the script continue.

Process phase thresholds as transitions with explicit semantics for skipping multiple thresholds in one hit. A lethal hit cannot teach an unseen phase. Defeat, phase entry, reinforcement arrival, reset, and regeneration should be distinct events.

Persist boss anatomy and equipment through attempts when the fiction says damage remains. An authored reset can restore them, but should also establish when drops can be obtained again. Distinguish a broken part from an extracted material. Tie extracted loot to a specific part instance and who actually secured it.

Keep separate outcomes for killing the boss, holding the field, surviving/escaping, and clearing the floor. Specify what happens when the party kills the boss but retreats from the guards, both sides fall, or someone survives outside the chamber. These are product decisions that should not emerge accidentally from a generic living-player check.

Use target-specific death attribution for the boss prize. Carry the source of persistent wounds/effects so bleeding can receive sensible credit. Preserve assistance without making the most recent unrelated attacker responsible for every later consequence.

### 2.9 Treatment, recovery, and persistent wounds

Separate active physiology from injury history. Once a limb is gone, its old wound entries may remain in the chronicle but must not continue to reduce the owner's blood or capacities. A stump has its own active injury and treatment state.

A bandage should control relevant bleeding, not silently complete fracture treatment. A splint should not restore a destroyed eye. A vitality potion should not regrow anatomy unless an explicitly authored regenerative effect says so. Stabilization buys an authored safe state/time window; represent it separately from actually closing every wound.

Store enough state that reentering battle preserves disabled function, missing organs, treatment, prosthetic identity, and relevant recovery progress. Explicit healing may improve condition; merely constructing a new Setup may not. Attribute and retire injuries exactly once rather than merging multiple eye injuries by the word `head`.

Dropped equipment should have an actual location and ownership state. A recover-weapon action requires a free functional hand and reach to the item. Retreat must not teleport abandoned equipment into its former owner's inventory.

### 2.10 Narration, UI, and knowledge should explain the same facts

The event system is the source of truth. Extend it instead of asking narration to infer anatomy from a move name or a final HP value.

Show the important facts compactly: intended anatomical target, visible protection/opening, actual contact, local injury, lost capability, canceled source, head/eye count, and the cause of a tide reversal. Expose useful reason codes when an action is unavailable or fails after commitment.

Example desired event-derived narration: “The left head falls. Its bite breaks off; the right head is still tracking the party.” Another: “Illfang falls. The raid surges forward, and two sentinels begin backing toward the door.” Neither sentence is valid unless the corresponding action cancellation or retreat actually occurs.

Maintain perspective. Distinguish an observer seeing an eye destroyed from inferring blindness, and distinguish learning a phase through a report from witnessing it. Do not show hidden enemy state merely to make anatomical choices easier.

Compiler-backed phrase/content contracts should prevent mechanical nouns such as severed, shattered, blinded, disarmed, and two-handed from appearing in contexts that cannot establish them. Not every flourish needs a physics event, but a claim of functional change does.

## 3. Ordered implementation work packages

These are reviewable changesets, not time estimates. Package 1's boss/tide work can proceed alongside the targeting foundation once the baseline tests exist.

| Package | Scope and principal ownership | Dependencies | Exit criteria |
|---|---|---|---|
| 0. Baseline and reproductions | `crates/battle` tests; `battlelab`; existing scenario/content checks; a versioned semantic-contract inventory. | None. | Minimal fixtures for each P1 finding; existing checks run; failures and intended changes documented. No new balance claims from historical documentation alone. |
| 1. Decisive encounters and attribution | `battle/tempo.rs`, `anatomy.rs`, setup/state/record types; `sim/boss.rs`; boss/sentinel content. | Package 0. | Boss defeat yields party-relative Surging with guards alive; no allied-kill rewards, duplicate defeat, false phase learning, or guard-kill bounty attribution. |
| 2. Target and impact contracts | `battle/pipeline.rs`, `effects.rs`, `engine.rs`, `space.rs`, `perception.rs`, decision interfaces; `cardinal` grammar/validation. | Package 0. | Head-only Skull Splitter, live-part validation, actual-contact follow-ups, correct per-target range, and safe failures at commitment/resolution. |
| 3. Anatomical identity and survival | `battle` IDs/pack/setup/state/anatomy/stats/record; body/wound content; `cardinal`; world injury schema. | Package 2's target identity contract. | Stable part instances; anatomy/material/function separation; individual eyes; death/collapse rules; correct subtree loss; no excess-eye injuries. |
| 4. Source and equipment lifecycle | Engine/space/stats/effects; source/ability/mount instances; boss loadout. | Packages 2–3. | Independent duplicate Bite sources; no missing-tail attack before release; correct two-hand allocation; real nodachi transition; released-effect policy tested. |
| 5. Persistence, medicine, and extraction | `sim/bridge.rs`, `sim/boss.rs`, world medicine/equipment/loot; battle carryover; save/replay formats. | Packages 3–4. | Injury round trip preserves impairment; detached wounds no longer bleed; distinct treatment states; boss body persists/reset is explicit; extraction and bounty credited once. |
| 6. Content and perception conversion | Entire arsenal, active bestiary, shared body plans/statuses/doctrines; `battle/perception.rs`; `battle-text`; UI/protocol/codex integrations. | Packages 1–5. | Every shipped ability and creature has an audited contract; blindness and multi-source views work; no contradictory functional narration. Future-floor templates remain separately gated until converted. |
| 7. Showcase and release qualification | Two-headed fixture, cyclops, headless/material-diverse fixtures, then optional hydra; battle/world matrices; migration/performance tests. | Converted foundations and content. | Determinism, persistence, balance, clarity, and scaling gates pass; intentional semantic changes have explicit new baselines. |

### Content audit inventory

Export one machine-readable row for every ability, natural attack, body plan, status, and boss phase. For abilities record emitting source, contact mode/channel, target policy, required anatomy/capabilities, affected scope, protection interactions, triggers, telegraph contract, interrupt/release semantics, costs, cooldown/charge scope, and narrative claims.

For creatures record actual sensory structures, survival groups, physiology/material, attachments, movement modes, action sources, mount instances, fallback behaviors, nerve/command roles, recovery/reset rules, and extractable parts. Validate both currently active content and future-floor content; do not assume imported templates are production-ready because they compile.

An empty cell must mean “explicitly unrestricted/not applicable” or an actionable missing contract, never a silent default that imports human biology into every creature.

### Compiler and runtime responsibilities

The compiler should reject cyclic/dangling anatomy, invalid survival references, duplicate instance keys, impossible source mounts, contradictory restricted aim, incompatible wound/material declarations, unsupported cardinalities, and invalid phase/loadout references. It should lint suspicious claims such as a two-handed technique without grip requirements and eye-loss wounds on anatomy with no eye inventory.

The runtime must still validate changing facts: whether a particular head remains attached, whether an eye is currently exposed, whether a source has been disabled, whether range still holds, and whether a held item is actually in reach. Static validation cannot replace this.

Keep complete legality independent of the UI's display budget. Factorized choices—ability instance, target actor, eligible part choices—avoid a giant Cartesian product while preserving all valid options.

## 4. Acceptance-test matrix

| Suite | Required cases |
|---|---|
| Restricted targeting | Skull Splitter on one head, two heads, no head, protected head, inaccessible giant head, head lowered by an opening, already removed selected head, target dying during wind-up, intercepting protector, raised shield/arm, caller attempting a leg override, AI fallback. |
| Contact-local effects | Hamstring effect after hand hit versus suitable leg hit; skull-control effect after torso hit; shield-breaker without shield; fully blocked and fully armored hits; graze; structural damage with zero vitality loss; transferred blunt force; a wound effect following an intercepted strike. |
| Biological/material eligibility | Flesh/bone humanoid, plant vine, calcified plant exception, insect wing/carapace, stone construct, prosthetic, ooze, undead subtype. Each receives only compatible injury mechanisms and terminology. |
| Eye function | First/second human eye, single cyclops eye, many-eye cluster, left eye on left head, alternate senses, obscured eye, closed/open visor, already destroyed eye, temporary versus permanent condition, save/reload and reentry. |
| Survival and detachment | Single-head lethal separation, one of two heads removed, final required head, body-core survival, non-vital neck carrying a vital head, destroyed rather than severed head, parent/child part order variations, no duplicated death/tide from descendants. |
| Source lifecycle | Both heads use the same Bite definition independently; local head stun; body-wide stagger; tail severed before release; source lost on release tick; launched projectile after source death; sustained attack canceled; regenerated source gets a new generation; no orphan scheduled work. |
| Hands and equipment | Wound-reduced grip despite attached hands, broken arm affecting hand, missing off-hand, two-hand blade with occupied off-hand, natural jaw disabled but attached, real phase weapon draw, disarm before phase switch, fallback action, ground-item recovery after movement/retreat. |
| Tide and command | Boss death from neutral and maximum opposing tide; guards alive; party/monster side IDs swapped; several bosses; down then die; false death/phase change; attacker already dead; bleed/hazard with no attribution; no visual witness; explicit report; fanatical and mindless guards; friendly-fire allied kill; event restore/replay. |
| Boss-world aftermath | Boss dead but guards hold field; survivors retreat; mutual death; boss survives with severed tail; retry before and after explicit reset; cripple without extraction; repeated extraction; actual boss killer versus guard killer; lethal skipped phase yields no witnessed phase knowledge. |
| Injury persistence and care | Wound → carried injury → next battle equality; crippling fracture remains disabling; two wounds on one part remain distinct; detached tissue stops active bleeding; one stump counted once; bandage does not set fracture; potion does not regrow eye; prosthetic replacement preserves correct anatomy/identity. |
| Scale and boundaries | More than 48 candidate choices without lost techniques; 65+ area targets; extra eligible wound kinds; excess armor layers; maximum supported body/source count; invalid ability/part/source/stance/zone IDs; stale target generation; malformed or wrong-version snapshots. |
| Determinism and presentation | Same seed/setup/choices → same result; outcome equivalence with recording disabled, event-only recording, and full tracing, for the supported modes; snapshot restore equivalence; stable IDs under input reordering; declared lethal same-tick behavior; event-derived head counts and tide summaries; no unsupported blindness/severing claims. |

Tests for hidden information should compare two states differing only in an unobservable fact and require equivalent views/choices until an observation makes that fact available. Do not simply remove an obvious health field while letting legal-target availability leak the same hidden information.

## 5. Balance, safety of rollout, and performance gates

Correctness must come before retuning. Fixing Skull Splitter's target changes lethality; implementing meaningful eyes and decapitation changes injury distributions; adding independent heads changes action economy. Preserve explicit old-version behavior only where compatibility requires it, not by weakening the new rules until old win-rate snapshots happen to match.

Measure by level, weapon, armor, doctrine, party size, preparation, and opponent body type. Track victory, escape, death, serious temporary injury, permanent injury, organ/part loss, boss-defeat-to-fight-end time, guard surrender/flee behavior, disabled-source attacks, rejected/no-op decisions, legal-choice truncation, and contribution/loot attribution. Review actual narrated examples, not only averages.

Use the repository's documented build/bridge/coverage/battle-check/world-batch workflow [S17]. Historical percentages in STATUS.md are evidence of previous tuning issues, not current measurements from this audit. Establish a new baseline with the current content and rerun representative world seeds as well as isolated duels.

Benchmark large parties and multi-source bodies against the baseline. Avoid scanning every wound/body/source across every actor on every event when a dirty-subtree/dirty-capability update suffices. Retain bounded deterministic representations where appropriate, but make unsupported bounds explicit instead of truncating semantics.

Version pack/schema, save, snapshot, protocol, and replay layouts where changed. Migrate old anatomical identities by explicit body/part mapping or reject the incompatible version. Keep intentional semantic redesign separate from behavior-preserving portability work. Commit content and lock-file changes with their grammar and tests.

## 6. Definition of done

The work is complete when every shipped ability's anatomical and physical promise is enforceable; every critical injury changes the correct functions and persists until an actual recovery event; no destroyed source continues an unreleased attack; multiheaded creatures behave as one actor with independently meaningful parts; Illfang's defeat decisively reverses tide without erasing surviving guards; boss phases, knowledge, drops, and rewards follow actual events; and narration/UI explain those same events at the observer's knowledge level.

The acceptance matrix must pass, supported limits must reject safely or work without silent omissions, and current battle/world balance and performance results must be recorded. A richer vocabulary of injuries without those guarantees is not completion.

## Source register

All paths below refer to the pinned revision in the audit basis. Function names and content identifiers identify the inspected evidence; references are to repository source, not executed test results.

- **S01** — `content/floors/1/boss.kdl`: Skull Splitter, `lord-axe` doctrine, tail/whirl abilities, kobold-lord anatomy, nodachi equipment, phase declarations, phase/sweep narration.
- **S02** — `crates/battle/src/pipeline.rs`: `Struck`, `strike`, `locate`, guard/armor pipeline, impact follow-up return values.
- **S03** — `crates/battle/src/engine.rs`: `enter`, `validate`, `begin`, `ready`, `resolve_action`, `interrupt`, `pump`, `upkeep`, `check_end`, `conclude`, `outcome`, `legal`, snapshots.
- **S04** — `crates/battle/src/effects.rs`: damage/on-hit application, wound/sever targeting, treatment, triggers, stabilization, summoning, rearm.
- **S05** — `crates/battle/src/anatomy.rs`: `wound`, `set_condition`, `settle`, `recoverable`, `remove_from_fight`, `die`, `allies_see_fall`.
- **S06** — `content/rules/battle/bodies.kdl` and `body-plans.kdl`: lost-eye/other wounds, humanoid/plant bodies, imported serpent/bird/ooze and other templates.
- **S07** — `crates/battle/src/stats.rs`: `refresh`, `recompute_capacities`, gear usability, `effective`, `open_stumps`, `bleeding`.
- **S08** — `crates/battle/src/space.rs`: `targetable_via`, `unusable`, `expand_targets`, range and formation semantics.
- **S09** — `crates/battle/src/tempo.rs`: `see_deed`, `move_tide`, witnessed morale and deed scaling.
- **S10** — `crates/battle/src/perception.rs`: `LegalIntent`, `LEGAL_CAP`, `build_view`, `perceive`, `ViewLens`.
- **S11** — `crates/sim/src/boss.rs`: `boss_setup`, `phases_reached`, `attempt_boss`, persistent boss HP, part drops, last-hit prize, observed pattern export.
- **S12** — `content/arsenal/hand-axe.kdl`, `greataxe.kdl`, `mace.kdl`, `hammer.kdl`: Close Hew, haft shove, Bell Ringer, Shield Breaker, Concussive Blow, and related contact prose.
- **S13** — `content/rules/battle/rules.kdl`: tide constants, aimed-shot weights/penalties, capacity scaling, combat stats, damage channels, gauge rules.
- **S14** — `content/floors/1/bestiary/ruin-kobolds.kdl`: sentinel species/nerve, equipment, doctrines, rallying bark.
- **S15** — `crates/sim/src/bridge.rs`: `Wounding`, injury identity, fight records, persisted setup/choices, world/battle boundary.
- **S16** — `docs/battle/STATUS.md`, especially the qualifications/backlog section: historical calibration, integration gaps, future-floor status, narration caveats.
- **S17** — `docs/battle/AUTHORING.md`: compiled authoring examples, content ownership, build/check/bridge/sweep/coverage/world-batch workflow.
- **S18** — `crates/battle/src/statuses.rs`: status application, control protection/immunity, stacking, gauge thresholds, interruption. Preserve these existing protections while making local anatomy meaningful.
- **S19** — `crates/battle-text/src/lib.rs`: event-driven, read-only narration architecture; extend facts rather than making narration mutate battle state.
