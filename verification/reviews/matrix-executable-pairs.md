# Executable matrix pairs: independent input review

This review covers the 27 battle pairs introduced by `98fab990` and the six
world/time pairs introduced by `205aea13`, with scope wording from `b9712d42`.
The final correction recheck covers battle `04676bcf` and world `ae96e63d`.
The independent worktree started at `cd16b803`; the source commits were
cherry-picked without replacing its history. This is review of concrete inputs
and their stated boundaries, not approval of R8 rows, a semantic profile, Lean
conformance, a release nomination, or executable evidence.

The reference is the native battle/world/scheduler implementation at the base,
the registered `reference-v1` domains, and the campaign's R8 contract. D128
controls the same-tick removal interpretation: removal of an actor cancels all
startup actions, including released actions. Loss of a part or granting gear
while the actor remains active cancels unreleased startup but does not cancel a
released action. Previously launched projectiles survive source removal;
sustained work rechecks its source. A successful JSON comparison cannot replace
a witness of those different behaviors.

## Admission checks

All 66 actual case records were inspected, including both sides of every pair.
`jaq` checks found 66 unique IDs, maximum ID length 52, one profile
(`reference-v1`), and only the registered `battle`, `battle-fight`, `world`, and
`time` domains. Every pair has a matching domain/profile and equally sized,
nonempty step arrays. The top-level case keys and step keys have the exact
order required by `trace.rs::parse_case`; params and inputs have recursively
ascending keys. Every number fits signed 32 bits. All literal lines equal their
parsed/reserialized JSON, contain printable ASCII strings without escapes, and
fit the version-2 limits: maximum 6,767 bytes and container depth nine. Exact
minified round trips also expose duplicate keys that parsing would discard.

The maximum-length control is
`a24-launched-projectile-opponent-source-loss-control` (52 characters), within
the case limit that reserves space for derived wire IDs. The domains are present
in both `adapter/src/ops/mod.rs::DOMAINS` and `Oracle/Ops.lean::domains`.
The pre-existing `/1` descriptors are unchanged: the initial fixture commits
only add files, and the wording correction changes only new `/2` descriptors.

At the initial pins, physical comparison of the complete inputs, excluding
only root `id`, finds one scalar leaf in 25 battle pairs and all six world/time
pairs. Two original battle pairs fail the rule:

- `a22-flesh-on-made-part`: `/params/body/parts/3/tissues` changes `[0,6]`
  to `[6]`. This replaces a container and changes its length.
- `a30-two-bosses`: `/params/fight/decisive` changes `[1,3]` to `[1]`.
  This also replaces a container and changes its length.

Both required correction before admission. A descriptor naming the container
does not turn that replacement into a physical leaf. The correction recheck
below finds exactly one scalar leaf in all 33 final pairs.

## Semantic findings

### EP-01: the made-part control does not cross wound compatibility

The original A22 artificial-part case and control retain the same prosthetic
injury. Both `crates/battle/src/effects.rs` (`Effect::Wound`) and
`Battle/Step.lean::effWound` reject a prosthetic part before comparing tissues.
The following strike likewise has no flesh-wound candidates for a made part
(`anatomy.rs::wound`, `Step.lean::candidates`). Removing flesh from the body
definition therefore cannot supply the biological compatible control. This is
a semantic defect in addition to the array-length defect. Merely observing
identical no-wound outputs or different echoed params gives no counterfactual
credit. Any replacement must actually reach a living compatible part on its
control branch.

### EP-02: the tide bounds are never reached

At `98fab990`, A29 changes `bound` from 100 to 1,000, with step 25 and surging
75. `Battle/FightInput.lean::FS.enter` starts tide at zero. There is only one
decisive fall, so `FightStep.lean::tideShift` computes
`min(max(0 + 25, 75), bound) = 75` on both sides. Native construction supplies
the same rules and no prior tide change. Guards survive, but neither the
clamping contrast nor maximum opposing tide is exercised. The case name
`a29-boss-falls-at-bound` is false for these parameters. A meaningful synthetic
clamp boundary is needed; source equality with different echoed bounds is
insufficient. This does not authorize changing shipped tuning or the native
engine to make the fixture produce a result.

### EP-03: A31 enemy controls refuse the ally-only operation

Both A31 pairs keep ability 12 as `target: "ally"`, then move actor 2 to the
opposing side. `FightInput.lean::FS.targetable` and `FS.submit`, and native
`contracts.rs::sensed_targetable`, reject that target before damage. These are
valid ordinary-refusal probes, but not legal enemy-kill controls for the
credit behavior. The descriptors already state the refusal and exclusions
honestly, so they may remain as partial ally-kill/target-legality inputs. They
do not demonstrate positive enemy-felled credit or boss last-hit rewards.
The friendly-kill pair has no decisive boss at all; the guard/boss pair has
an actual boss but still supplies no legal opposing-side killing control.

### EP-04: the second A10 turn is rejected before membership is read

The first A10 input makes actor 1 leave and starts its ten-minute wait. No
advance occurs before the second actor-1 input. Native `verbs.rs::apply_turn`
rejects the busy now-independent actor before running acts, as does
`World/Acts.lean::World.applyTurn` when `episode actor != none`. The case
therefore does not attempt a repeated membership departure; the second
`leave-group` never runs. Actor 2's control departure is eligible. The
`b9712d42` scope still describes repeated membership, so it must be corrected
to the busy-turn boundary or replaced with a genuinely eligible repeat. This
pair supplies no commitment-expiry or cutoff witness in either form.

## Every battle pair

Each stem below identifies its actual two-record source under
`corpus/matrix/battle-pairs/` and the matching `/2` descriptor under
`corpus/paired/` (A12/A17/A18 use `*-executable.json`). “Partial” means a
source-supported narrower boundary, conditional on actual execution and an
independent semantic detector; it does not mean an R8 row passed.

| Source stem | Actual contrast and assessment |
| --- | --- |
| `a12-mutual-lethal` | Actor 1 vitality 15/1,000, identical due strikes. Partial same-tick first fall versus survival, with D128 startup cancellation; no general settlement or released-projectile witness. |
| `a17-preferred-head` | Default restricted-head choice versus explicit part 2 on a two-headed body. Partial concrete head preference; no headless refusal case. |
| `a18-ward-timing` | Actual protect ability duration 12/3, with the same head-restricted strike. Partial active/expired ward and intercepted impact location; not a shield policy. |
| `a19-head-lost-startup` | Destroy selected part 2 versus other head 1, while the target remains alive. Partial selected-part loss/no body fallback; does not cover all released-target-loss policies. |
| `a20-neck-sever` | Sever neck tag 3 versus vital-head tag 1. Actual head is a neck child; neck is nonvital. Partial subtree closure and death, with differing surviving neck state in control. |
| `a20-redundant-heads` | Head 1 group 13 versus ungrouped vital head, with two successive head severings. Partial survival after the first head and death after the second versus first-loss death; not generic vitality. |
| `a21-eye-destruction` | Destroy eye 2 twice, then eye 3 versus repeat eye 2 again. Partial idempotent structural loss and vision capacity zero/remaining eye. No authored hearing/smell preservation witness. |
| `a22-bone-on-vine` | Wound 1 tissue bone 6/vine 7 with a scripted wound targeting vine-tagged part. Actual compatibility branch is reached; partial authored-wound tissue gate, not all injury/equipment mechanisms. |
| `a22-flesh-on-made-part` | Originally rejected: EP-01. Final pair changes prosthetic ID 0/none (-1) on the same sound flesh-bearing part. Partial made-part wound rejection versus compatible biological wound. |
| `a23-head-clock-source` | Destroy head/source 1 versus 2 on two independent clocks granting identical ability 1. Partial source identity and surviving-head action/refusal, not generic ability identity. |
| `a24-tail-startup` | Destroy the attacking actor's part 2 versus the opponent's same part at tick 11. Actual contact ability 1 remains in startup and is granted by tail gear; partial unreleased source loss/control. |
| `a24-projectile-pre-release` | Advance to 11/13 before destroying the same tail source, with actual projectile ability 8 (startup 2, travel 5). Partial cancellation before launch versus survival after launch. |
| `a24-projectile-after-release` | At tick 13 destroy attacking actor's/opponent's part 2 with actual launched ability 8. Partial launched projectile retaining its target and damage versus intact source. No actor-removal witness. |
| `a24-sustained-source-loss` | At tick 13 destroy attacking actor's/opponent's part 2 with actual sustained ability 9 (interval 2, active 6). Partial work retirement versus subsequent sustained pulses. This control is the same beam, not a generic projectile substitute. |
| `a25-two-handed-draw` | Scripted hand wound `cripples` true/false followed by drawing the carried two-handed weapon. Actual two grip parts, one-handed starting weapon and belt state give refusal/usable draw branches. Partial equipment state; no phase-weapon transition. |
| `a26-row-reach` | Actual row ability 7 reach 1/3, primary at band 0, secondary at band 3. Native builder creates four arena bands from placements. Partial per-secondary target range exclusion/inclusion, not setup rejection. |
| `a27-wound-before-sever` | Limb `severable` true/false, old wound at tick 3 and sever attempt at 15, observed through 45. Partial detached-wound bleed suppression versus retained wound. Healing and a new battle are absent. |
| `a28-stale-generation` | Submitted generation 1/0 against an unchanged generation-zero ability instance. Partial source-token refusal versus current token; no replacement/rebinding, old in-flight action, released work or duplicate reward. |
| `a29-boss-tide-bound` | Originally inactive: EP-02. Final synthetic step 75/surging 50, bound 100/50 gives unclamped 75/clamped 50. Partial numeric bound; no maximum opposing tide. |
| `a30-absent-killer` | Medical death of recorded attacker 0 versus ally 2 after damage, before bleed death. Partial attribution to absent/present killer; no world settlement. |
| `a30-boss-phase` | Strike power 700/1 before authored doctrine change at 30. Partial lethal skipped phase/nonlethal phase entry with actual phase record. No rewards or cognition. |
| `a30-delayed-bleed` | Wound bleed 30/0, same attacker and trace through 60. Partial damage-origin retention and delayed bleed death/no bleed; not exactly-once world settlement. |
| `a30-downed-boss` | Species `downed` true/false, same lethal vitality strike with a live guard. Partial downed/fatal boss distinction; neither outcome alone establishes loot settlement. |
| `a30-two-bosses` | Originally rejected container replacement. Final decisive roster `[1,3]`/`[1,0]` changes one existing actor ID. Partial milestone identity sensitivity; both rosters have two IDs, so no one/two-boss settlement claim. |
| `a31-friendly-kill` | Target side 0/1 with unchanged ally-only ability 12. Partial friendly killing/refused enemy target only: EP-03. |
| `a31-guard-boss-strike` | Guard side 1/0 with unchanged ally-only ability 12. Partial allied guard/boss strike versus refusal only: EP-03. |
| `a32-boss-phase` | Same concrete power/phase trace as A30, under distinct IDs. Partial absent phase versus recorded phase/observers; no subjective knowledge update or unobserved-phase control. |

The A24 anatomy defines part 2 as the fixture's tail source, with its own
equipment slot, natural granting gear, and independent clock. Neither case
nor control removes its actor. Those pairs therefore exercise live part/gear
loss, not D128's actor-removal branch. No pair here proves the additional
same-tick released action survives a live part change, or launched damage
survives actor removal. Empty-effects projectile retirement from another
instance cannot fill those damage-delivery gaps.

A32 is not a knowledge proof. Both native and Lean expose phase records with
observer IDs. `FightEngine.lean::recordPhase` collects active visual actors;
the synthetic params have no persistent belief/knowledge or disclosure-update
operation. The power contrast can test whether a phase was entered and
recorded, but cannot establish that an unobserved phase was not learned.
Its descriptor correctly excludes subjective beliefs. A30 also has no reward
settlement, payout identity or durable exactly-once operation; the five source
branches do not establish those missing world outcomes.

## Every world/time pair

The five world pairs share `a06-a10-world.jsonl`; A11 uses
`a11-stale-wake.jsonl`, both under `corpus/matrix/world-time-pairs/`.
Their one-leaf contrasts are genuine, but their meaning is narrower than R8.

| Row | Actual input boundary and remaining scope |
| --- | --- |
| A06 | Give purse amount 11/10 from wallet 10. Supported insufficient/exact contribution; no request ID, retry or deduplication. |
| A07 | Actor 0 stows its own equipped item 0/member 1's item 1. Supported item ownership/stow versus ownership refusal; no trade, drop or interrupted transaction. |
| A08 | Actor 2 initially dead/alive applies a direct wait. Supported dead-turn refusal/living wait; no death transition, queued action or released projectile. |
| A09 | Actor 0/1 voluntarily leaves the group. Supported leader succession/member departure; no leader death, shared episode or nonjoined raid member. |
| A10 | Second turn actor 1/2 after actor 1 leaves and starts waiting. Busy whole-turn refusal/distinct eligible departure: EP-04; no eligible membership retry or expiry. Final descriptor says this explicitly. |
| A11 | Injected wake generation 1/2 at minute 40, after two waits make player 0's current generation 2. Supported superseded/current wake dispatch; no condition renewal or restore. |

World effects are read through `World::apply` and the actual `turn` decoder;
an act refusal may coexist with successful wait initiation, so an `Applied`
result alone must not be interpreted as a successful transfer or stow. The
ordered act-failure events and projected ownership/money state matter. The
world and time initializers also bind rules and arrival kit/scheduled initial
events to the shipped content; a source-valid JSON record does not guarantee
that content-binding admission passes for a different executable.

## Independent correction recheck

The fresh read of `04676bcf` closes the two container defects and EP-01/02
within this input-review scope. The fresh read of `ae96e63d` closes EP-04's
misdescription by accurately stating the busy-turn refusal, without pretending
to add a membership retry or expiry witness.

For A22 the common injury now has condition sound, damage zero, permanent
false, and no wound; only `prosthetic` is 0 versus -1. Native `battle.rs::opt`
maps -1 to `None`, while 0 names the existing prosthetic that fits limb tag 5.
Native `boundary.rs` accepts both injury shapes. Native `engine.rs` and Lean
`Engine.lean::enterParts` leave the part sound on both sides, made only on the
case side. The wound input can therefore reach a living flesh-bearing control
part; made-part rejection no longer masks the changed condition. No native or
model implementation changed to produce that result.

For A29 both sides now share synthetic step 75 and surging 50. Bounds 100/50
cross the actual clamp: the first boss fall changes tide to 75/50. This changes
fixture parameters only; it does not change shipped calibration. The unchanged
case ID is an opaque label, not evidence that its bound 100 is reached. The
corrected descriptor explicitly claims the numeric clamp only.

For A30 the two-entry decisive list now changes only element 1, from existing
actor 3 to existing actor 0. Both lists contain two distinct valid actor IDs.
The same second strike still kills enemy 3, but it is decisive only on the
case side; actor 0 is decisive only on the control side. The latter also adds
actor 0's initial phase record. This is accepted as the descriptor's explicit
identity-sensitivity contrast, not a single-boss control or payout proof.

A32's corrected wording expressly covers doctrine-1 entry and active visual
observer IDs and excludes unobserved-phase/knowledge-update claims. A31 keeps
its honest refused-control exclusions, so EP-03 remains a missing enemy-credit
boundary rather than a defect in the narrower declared input scope.

The final 66 records again have 66 unique IDs and maximum length 52. Fresh
recursive comparison finds one physical scalar contrast in every battle pair,
with matching descriptor case/control identities and contrast paths. Canonical
literal round trips and case/step key ordering still hold; the final maximum
line size is 6,780 bytes, with container depth nine. The world/time inputs
themselves were unchanged by either scope correction.

## Verification and decision

Checks were source inspection and bounded `jaq` comparisons of the actual
files: exact shapes/key order, literal round trips, limits, IDs, domain/profile,
nonempty steps and recursive physical differences. No build, test suite,
oracle, native fixture run, runtime, proof gate or qualification command was
run by this review. The parent lane owns actual execution against its frozen
CLI. Runtime observations, semantic projectors, detector assertions and
executable bindings are not invented here.

The final 33 pairs at `04676bcf` plus `205aea13`/`b9712d42`/`ae96e63d` are
approved as source-scoped partial inputs with the explicit exclusions above.
This approval grants no R8 row pass or executed conformance. Positive enemy
credit, unobserved phase knowledge, actor-removal projectile damage, live
same-tick released-source loss, and world payout/exactly-once settlement still
need their own semantic witnesses. An empty projector, different echoed
parameter, or matching refusal on the wrong semantic branch supplies no R8
row credit.
