# Independent battle statement review

The registered BTL-01 through BTL-18 statements contain useful model fragments, but none of these files approves the whole public obligation as complete. Eight claims are substantially overstated; the other ten have explicit, meaningful scoped guarantees with missing composition or generality. BTL-19 and BTL-20 are notyetstated.

This is an X12 statement review against the campaign's R1 battle obligations and R9 integrity rules. The inputs were the plain-language battle contract/register, elaborated theorem declarations and their Lean semantic definitions. Rust, drivers, corpus/extraction artifacts and mutation-result artifacts were not used. Registry evidence labels were not treated as evidence of statement meaning.

| Finding | IDs | Required distinction |
|---|---|---|
| Acceptance validates only part of the contract | BTL-01 | Parent forests versus every authored reference and permitted mount |
| Intent/contact and per-target validation remain unstated | BTL-08, BTL-09 | A valid protector or in-range expansion is not a validated contact/effect |
| Source identity and cancellation remain unstated | BTL-10, BTL-11 | Clock/controller generations versus distinct sources; released preservation versus unreleased invalidation |
| Decisive event and attribution remain unstated | BTL-16, BTL-17 | Bounds/idempotence or friendly no-credit versus occurrence, ordering and correct recipients |
| Settlement completion remains unstated | BTL-18 | Survival of one output actor and comparator ties versus rank/bound and invariant closure |
| Useful but incomplete scoped fragments | BTL-02..07, BTL-12..15 | Subtrees, survival, candidates, penalties, bleed, selection, projectile retention, drawing, carryover and one ledger step |

The highest priority concrete findings are model acceptance of a dangling body slot/tag (BTL-01), the absent unreleased-source theorem (BTL-11), and a mixed-side assist counterexample (BTL-17). In the latter, an opposite-side killer causes an attacker on the fallen side to receive an assist. This is checked on a constructed attacker-history state through `fDie`; it is not a checked submitted-input trace or a production defect claim. BTL-15 is at most once through the returned ledger, not across discarded/reset ledgers or duplicate reward delivery. BTL-18 needs successful closure under an actual rank/bound; fuel exhaustion alone cannot supply that result.

No theorem reviewed here accepts a caller-provided “expected true” value or a predicate defined as the desired full postcondition. Some helper implications would be vacuous under an always-empty selector or all-refusal implementation; positive controls below distinguish actual admitted states, successful starts, selections, extraction, milestone emission and surviving settlement. The original eye-loss witness preserves a zero grip capability; the additional control preserves nonzero casting while removing sight.

Verification was deliberately narrow: all registered formal names were inspected with `#check` in the elaborated environment, and the 41 retained `example` declarations below compiled with Lean 4.34.1 using `decide +kernel`. The reused battle `.lake` artifacts were used only after comparing the battle and semantic source directories and the pinned toolchain with the review worktree; those comparisons were equal. This is local kernel checking of review anchors with matched cached imports, not a fresh assurance build or evidence of implementation conformance. No full suite, production build, formatting, benchmark or fresh checker run was performed.

The declarations below are the complete standalone witness file used for this review. Fixture-only `Inhabited` instances permit indexing the concrete known-length lists; they do not add validation defaults to the model. Every `Option.get` has a kernel-checked success premise. The main fixture contains three actors on two sides and is admitted; there is no less-than-two-standing-sides escape.

To replay, place this block in a scratch file under the repository's ignored `.work/tmp`, use the pinned Lean toolchain, and run `lean` with `LEAN_PATH` pointing to matching built semantic modules. The compiled checks make no claims about the contents or trustworthiness of a production/extraction adapter.

```lean
import Aincrad.Battle.FightTheorems
open Aincrad.Battle
set_option maxRecDepth 4096
set_option maxHeartbeats 2000000

namespace BattleReview
instance : Inhabited Fighter := ⟨freshFighter 0⟩
instance : Inhabited Clock := ⟨{ part := none, generation := 0, phase := .idle, readyAt := 0, action := none }⟩
instance : Inhabited FX := ⟨{
  known := [], clocks := [], band := 0, slot := 0, protecting := none,
  lastAttacker := none, attackers := [], dealt := 0, kills := 0, assists := 0, lastHit := false,
  vitalityStart := 0, woundBy := [], partBy := [] }⟩
deriving instance DecidableEq for Except
def pk : Pack :=
  { bodyPack neckBody none with
    tags := ["head", "vital"],
    channels := [("slash", 1000)],
    body := { neckBody with parts := [{ blank with severable := false, weight := 1, vitalShare := 1000 },
      { blank with parent := some 0 }, { blank with parent := some 1, tags := [1] }] } }
def ability : AbilityDef :=
  { startup := 5, active := 0, recovery := 1, cooldown := 0, charges := 0,
    reach := 1, delivery := .contact, restricted := none, aimable := true,
    target := .enemy, shape := .single, effects := [.strike 0 10], byDamage := false }
def fp : FightPack :=
  { pk, abilities := [ability], grants := [], sources := [1, 2], wait := 0,
    decisive := [2], tideStep := 25, tideSurging := 75, tideBound := 100,
    upkeep := 10, opening := 0, floor := 1, doctrines := 1 }
def actor (id side : Nat) : ActorInit :=
  { id, side, nextInjury := 0, vitality := none, equipment := [], injuries := [] }
def actors := [actor 1 0, actor 2 1, actor 3 1]
def places : List FightInit := [{ band := 0, slot := 0 }, { band := 0, slot := 0 }, { band := 0, slot := 0 }]
def initial : FS := (FS.enter fp actors places []).toOption.get (by decide +kernel)
def readyState : FS := { initial with pending := some (0, 0) }
def input : Submit := { actor := 1, instance_ := 0, generation := 0, ability := 0, target := 2, part := -1, aim := -1 }
def restricted : AbilityDef := { ability with restricted := some 1 }
def warded : FS := initial.modFX 2 fun x => { x with protecting := some (1, 10) }
def act : Action :=
  { instance_ := 0, ability := 0, via := none, target := some 1, aim := none,
    part := none, started := 0, resolveAt := 5, released := false, sourcePart := some 1 }
def startup : FS := initial.modClock 0 0 fun k => { k with phase := .startup, action := some act }
def sourceLost : FS :=
  startup.setFighter 0 (setCondition pk (startup.fs[0]!) 1 .gone).1
def released : FS := sourceLost.modClock 0 0 fun k => { k with action := some { act with released := true } }
def proj : FightPack := { fp with abilities := [{ ability with delivery := .projectile 5 }] }
def beam : FightPack := { fp with abilities := [{ ability with delivery := .sustained 1, active := 10 }] }
def work : Work := { actor := 0, clock := 0, action := { act with released := true }, until_ := 10, sourceGeneration := 0 }
def deadWork : FS := { initial.setFighter 0 { initial.fs[0]! with life := .dead } with work := [some work] }
def detached : CarriedInjury :=
  { id := 0, bled := 0, condition := .gone, damage := 100, detached := true,
    care := 0, part := 1, wound := none, severity := 3, permanent := true, treated := false, prosthetic := none }
def liveWoundF : Fighter :=
  { woundedNeck with nextInjury := 1 }
def goneWoundF : Fighter := (setCondition bleedPack liveWoundF 1 .gone).1
def lostGearF : Fighter := (dropGear handsPack
  { bothHands with parts := setAt bothHands.parts 1 { bothHands.part 1 with cond := .crippled } } [1]).1
def penaltyPk : Pack := { bleedPack with wounds := [{ bleedingWound with impairs := [1], penalty := 500 }] }
def allLostGear : Fighter := (setCondition handsPack bothHands 0 .gone).1
def stumpPk : Pack :=
  { bleedPack with
    tags := ["blood"],
    body := { neckBody with
      stumpBleed := 5,
      parts := [{ blank with severable := false }, { blank with parent := some 0, tissues := [0] },
        { blank with parent := some 1 }] } }
def stumpF : Fighter := (setCondition stumpPk (freshFighter 3) 1 .gone).1
def castPk : Pack :=
  { eyePack with
    capacities := ["grip", "vision", "cast"],
    body := { eyeBody with parts := [{ blank with severable := false, capacities := [(2, 1000)] },
      { blank with parent := some 0, tags := [0] },
      { blank with parent := some 1, tags := [1], capacities := [(1, 500)] },
      { blank with parent := some 1, tags := [1], capacities := [(1, 500)] }] } }
def castF : Fighter := enterFighter castPk eyeActor

-- Positive controls and concrete premises, independent of external expected values.
example : admit pk actors = none ∧ pk.body.wellFormed = true := by decide +kernel
example : (readyState.submit fp input).isOk = true := by decide +kernel
example : (pk.body.ancestors 2).length < pk.body.size ∧ pk.body.parentsInRange = true := by decide +kernel
example : (freshFighter 3).parts.length = pk.body.size ∧
  1 < pk.body.size ∧ (freshFighter 3).cond 1 ≠ .gone ∧ pk.body.hangsFrom 1 2 = true := by decide +kernel
example : twoHeads.part? 1 = some { blank with parent := some 0, tags := [1], survival := some 7 } ∧
  twoHeads.part? 2 = some { blank with parent := some 0, tags := [1], survival := some 7 } ∧
  Conds.at [Cond.sound, .gone, .sound] 2 ≠ .gone := by decide +kernel
example : survivalLost twoHeads (some 1) [.sound, .gone, .sound] = false ∧
  survivalLost twoHeads (some 1) [.sound, .gone, .gone] = true ∧
  survivalLost neckBody none [.gone, .gone, .gone] = false := by decide +kernel
example : candidates fracturePack bonePart false 1 700 = [0] ∧
  candidates fracturePack vinePart false 1 700 = [] := by decide +kernel
example : ∀ w ∈ liveWoundF.wounds, ∀ d, penaltyPk.wounds[w.wound]? = some d →
  d.impairs ≠ [] ∧ 0 ∉ d.impairs := by decide +kernel
example : woundPenalty penaltyPk liveWoundF 1 1 = 500 ∧
  woundPenalty penaltyPk liveWoundF 1 0 = 0 := by decide +kernel
example : let lost := (setCondition castPk (setCondition castPk castF 2 .gone).1 3 .gone).1
  castF.capacities.getD 2 0 = 1000 ∧ lost.capacities.getD 2 0 = 1000 ∧ lost.visual castPk = false := by decide +kernel
example : (∀ w ∈ goneWoundF.wounds, goneWoundF.cond w.part = .gone) ∧
  woundBleed bleedPack liveWoundF = 5 ∧ woundBleed bleedPack goneWoundF = 0 := by decide +kernel
example : (∀ g ∈ (dropGear handsPack lostGearF [0, 1, 2]).1.gear,
  g.lost = true) = False := by decide +kernel
example : (dropGear handsPack lostGearF [1]).2 = [] := by decide +kernel
example : (∀ g ∈ allLostGear.gear, g.lost = true) ∧
  (dropGear handsPack allLostGear [0, 1, 2]).2 = [] := by decide +kernel
example : openStump stumpPk stumpF 1 = true ∧ stumpPk.body.parent 1 = some 0 ∧
  stumpF.cond 0 ≠ .gone ∧ openStump stumpPk stumpF 2 = false ∧ stumpBleed stumpPk stumpF = 5 := by decide +kernel
example : selectPart fp initial 1 restricted none = some 2 ∧
  partReason fp initial 1 restricted 2 = none ∧
  locateWeighted fp initial 1 none = [0] := by decide +kernel
example : let s := initial.setFighter 1 (setCondition pk (initial.fs[1]!) 2 .gone).1
  locateEligible fp s 1 (some restricted) 2 = false ∧ locate fp s 1 (some restricted) (some 2) = .ok none := by decide +kernel
example : interceptor warded 0 1 = some 2 ∧
  ((warded.fx? 2).map (·.band)) = ((warded.fx? 1).map (·.band)) := by decide +kernel
example : 1 ∈ initial.expand fp 0 ability (some 1) ∧
  bandDist (initial.band 0) (initial.band 1) ≤ ability.reach := by decide +kernel
example : (initial.fx? 0).bind (·.clock? 0) = some (initClocks fp)[0]! ∧
  (initClocks fp)[0]!.generation ≠ 1 ∧ initial.ready fp 0 0 1 = initial ∧
  initial.resolveAction fp 0 0 1 = .ok initial := by decide +kernel
example : (readyState.submit fp { input with generation := 1 }) = .error "stale-source" := by decide +kernel
example : (sourceLost.lostStep fp 0 0).xs[0]!.clocks[0]!.action = none ∧
  (released.lostStep fp 0 0) = released ∧
  (sourceLost.ready fp 0 0 0) = sourceLost := by decide +kernel
example : (proj.ability? work.action.ability).map (·.delivery) = some (.projectile 5) ∧
  (deadWork.cancelInvalidWork proj).work = [some work] ∧
  (deadWork.cancelInvalidWork beam).work = [none] := by decide +kernel
example : (drawEquipment handsPack bothHands 1).isSome = true ∧
  (drawEquipment handsPack oneHand 1).isNone = true := by decide +kernel
example : ∀ w ∈ maimed.wounds, w.id < maimed.nextInjury := by decide +kernel
example : maimed.parts.all (fun p => p.injury.all fun id => decide (id < maimed.nextInjury)) = true := by decide +kernel
example : let g := enterFighter maimedPack (reenter maimedPack maimed)
  g.conds = maimed.conds ∧ g.wounds = maimed.wounds ∧
  g.parts.map (·.injury) = maimed.parts.map (·.injury) ∧ g.nextInjury = maimed.nextInjury := by decide +kernel
example : extract { consumed := [] } detached = some { consumed := [0] } ∧
  extract { consumed := [0] } detached = none ∧
  extract { consumed := [] } { detached with condition := .crippled } = none := by decide +kernel
example : (extract { consumed := [] } detached).bind (fun _ => extract { consumed := [] } detached) =
  some { consumed := [0] } := by decide +kernel
example : 0 ≤ fp.tideBound ∧ -fp.tideBound ≤ initial.tide ∧ initial.tide ≤ fp.tideBound := by decide +kernel
example : let fallen := initial.fDie fp 1
  fallen.life 1 = .dead ∧ fallen.tide = 75 ∧ fallen.fDie fp 1 = fallen ∧
  (fallen.evs.filter fun e => match e with | .bossDefeated _ _ _ => true | _ => false).length = 1 := by decide +kernel
example : initial.creditKill 2 1 [2] = initial ∧
  (initial.creditKill 0 1 [0]).xs[0]!.kills = 1 := by decide +kernel
example : (settleOne pk (initial.fs[0]!)).1.life.present = true ∧
  survivalLost pk.body pk.vital (settleOne pk (initial.fs[0]!)).1.conds = false := by decide +kernel
example : let a : Occ := { tick := 0, phase := 4, source := 0, seq := 0, what := .work 0 }
  let b : Occ := { a with seq := 1 }
  a.tick = b.tick ∧ a.phase = b.phase ∧ a.source = b.source ∧ a.lt b = true := by decide +kernel

-- Weak-model holes and actual semantic discrepancies.
example : admit (bodyPack neckBody (some 1)) actors = none ∧
  (bodyPack neckBody (some 1)).tags.length = 0 ∧
  ((bodyPack neckBody (some 1)).body.part? 2).any (fun d => d.tags.contains 1) = true := by decide +kernel
example : let broken := { pk with body := { pk.body with parts := [{ blank with slots := [99] }] } }
  admit broken actors = none ∧ broken.slots.length = 0 := by decide +kernel
example : let credited := initial.creditKill 0 1 [0, 2]
  initial.sideOf 2 = 1 ∧ credited.xs[2]!.assists = 1 := by decide +kernel
example : let boss := initial.modFX 1 fun x => { x with attackers := [0, 2], lastAttacker := some 0 }
  let credited := boss.fDie fp 1
  boss.sideOf 2 = boss.sideOf 1 ∧ credited.xs[2]!.assists = 1 := by decide +kernel
example : let wrongEnemy := { ability with target := .enemy, reach := 1 }
  2 ∈ initial.expand fp 1 wrongEnemy (some 2) ∧ initial.targetable fp 1 wrongEnemy 2 = false := by decide +kernel
example : let third := initial.setFighter 2 { initial.fs[2]! with side := 2 }
  2 ≤ third.sideIndex (third.sideOf 2) ∧ third.decisiveFall fp 2 = third := by decide +kernel
example : let s := initial.setFighter 1 { initial.fs[1]! with vitality := 0 }
  (s.fSettle fp).fs[1]!.hands = s.fs[1]!.hands := by decide +kernel

end BattleReview
```
