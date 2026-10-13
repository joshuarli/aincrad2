import Aincrad.Battle.Engine

/-!
The transitions of a fight that touch a body: losing a part, wounding, settling the
state-based checks, the scripted effects, the upkeep bleed and the boundary inputs.
-/

namespace Aincrad.Battle

def World.fighter? (w : World) (a : Nat) : Option Fighter := w.fighters[a]?

def World.setFighter (w : World) (a : Nat) (f : Fighter) : World :=
  { w with fighters := setAt w.fighters a f }

def Run.emit (r : Run) (e : Ev) : Run := { r with evs := r.evs ++ [e] }

def Run.emitAll (r : Run) (es : List Ev) : Run := { r with evs := r.evs ++ es }

/-- Replaces fighter `a` and logs events the change produced. -/
def Run.put (r : Run) (a : Nat) (fe : Fighter × List Ev) : Run :=
  { w := r.w.setFighter a fe.1, evs := r.evs ++ fe.2 }

/-- Whether a fighter takes part in effects aimed at it (`present`). -/
def Life.present : Life → Bool
  | .active | .downed => true
  | _ => false

/-! ### Losing a part (`set_condition`) -/

/-- The gear a lost or crippled mount lets go of, in gear order. A held weapon drops
when its mount cannot close; anything drops when its mount is gone. -/
def dropGear (pk : Pack) (f : Fighter) (below : List Nat) : Fighter × List Ev :=
  let (gears, evs) := (f.gear.zip (List.range f.gear.length)).foldl
    (fun (st : List Gear × List Ev) (gi : Gear × Nat) =>
      let (gs, evs) := st
      let (g, _) := gi
      match g.part with
      | none => (gs ++ [g], evs)
      | some m =>
        if g.lost || !below.contains m then (gs ++ [g], evs)
        else
          match pk.equip? g.def_ with
          | none => (gs ++ [g], evs)
          | some e =>
            let heldWeapon := e.isWeapon && !e.natural
            let cannotGrip := (f.eff pk m).rank ≥ 2
            if f.cond m = .gone || (heldWeapon && cannotGrip) then
              (gs ++ [{ g with lost := true, dropped := true }],
               if e.natural then evs else evs ++ [Ev.dropped f.id g.def_ g.slot])
            else (gs ++ [g], evs)) ([], [])
  ({ f with gear := gears }, evs)

/-- One part of the subtree is forced gone: no event of its own beyond the condition
change, and it takes its parent's detachment. -/
def goneStep (d : Bool) (st : Fighter × List Ev) (c : Nat) : Fighter × List Ev :=
  let (g, es) := st
  let old := g.cond c
  (modPart g c fun q => { q with cond := .gone, detached := d },
    if old = .gone then es else es ++ [Ev.condChanged g.id c old .gone])

/-- The loss itself: the part is detached or destroyed in place, and everything hanging
from it is gone with it, with no event of its own beyond the condition change, no injury
identity, and the detachment of its parent. -/
def forceGone (pk : Pack) (f2 : Fighter) (part : Nat) (below : List Nat) : Fighter × List Ev :=
  let p := f2.part part
  let kind :=
    if p.detached && ((pk.body.part? part).any (·.severable)) && p.prosthetic.isNone
    then Ev.severed f2.id part else Ev.destroyed f2.id part
  let (fc, evc) := (below.drop 1).foldl (goneStep p.detached) (f2, [])
  (fc, [kind] ++ evc)

/-- The part gains an injury identity once, the first time it is structurally changed. -/
def withInjury (f : Fighter) (part : Nat) : Fighter :=
  if (f.part part).injury.isNone then
    { (modPart f part fun p => { p with injury := some f.nextInjury }) with
      nextInjury := f.nextInjury + 1 }
  else f

/-- Moves a part down the ladder and applies what follows from it; a move that is not
downward does nothing. -/
def setCondition (pk : Pack) (f : Fighter) (part : Nat) (to : Cond) : Fighter × List Ev :=
  let from_ := f.cond part
  if !(from_.rank < to.rank) then (f, [])
  else
    let f2 := modPart (withInjury f part) part fun p => { p with cond := to }
    let below := pk.body.below part
    let evs0 : List Ev := [.condChanged f.id part from_ to]
    let (f3, evs1) := if to = .gone then forceGone pk f2 part below else (f2, [])
    let (f4, evs2) := dropGear pk f3 below
    let (f5, evs3) := refresh pk f4
    (f5, evs0 ++ evs1 ++ evs2 ++ evs3)

/-! ### Settling the state-based checks -/

/-- Kills a fighter: its life ends, and the anatomy summary is recorded. -/
def die (pk : Pack) (f : Fighter) : Fighter × List Ev :=
  if f.life = .dead then (f, [])
  else
    let f1 := { f with life := .dead }
    let (f2, es) := recordAnatomy pk f1
    (f2, [Ev.died f.id] ++ es)

def down (f : Fighter) : Fighter × List Ev :=
  ({ f with life := .downed }, [Ev.downedEv f.id])

/-- One fighter's turn in one pass of the settle loop. -/
def settleOne (pk : Pack) (f : Fighter) : Fighter × List Ev × Bool :=
  if !f.life.present then (f, [], false)
  else
    let vitalGone := survivalLost pk.body pk.vital f.conds
    let bledOut := f.blood = some 0
    if vitalGone || bledOut then
      let (g, es) := die pk f
      (g, es, true)
    else if f.life = .active && f.vitality = 0 then
      let (g, es) := if pk.downed then down f else die pk f
      (g, es, true)
    else
      let (g, es) := refresh pk f
      (g, es, false)

/-- The settle loop: passes over every fighter until nothing changes. A pass that changes
nothing leaves the state and the log as they were, so as many passes as fighters plus one
always reach the fixed point, because each change retires a fighter from `active`. -/
def settle (pk : Pack) (r : Run) : Run :=
  (List.range (r.w.fighters.length + 1)).foldl (fun (r : Run) _ =>
    (List.range r.w.fighters.length).foldl
      (fun (acc : Run) a =>
        match acc.w.fighter? a with
        | none => acc
        | some f => acc.put a (let (g, es, _) := settleOne pk f; (g, es))) r) r

/-! ### Wounding (`wound`) -/

/-- Wound kinds a blow of this depth through this channel may leave on a part, in content
order: a made part takes none; every tissue and part tag of the wound must be on the part;
an empty channel list means any channel; the depth must lie in the wound's band. -/
def candidates (pk : Pack) (p : PartDef) (made : Bool) (channel : Nat) (depth : Int) : List Nat :=
  if made then []
  else
    (List.range pk.wounds.length).filter fun w =>
      match pk.wounds[w]? with
      | none => false
      | some d =>
        d.tissues.all p.tissues.contains && (d.channels.isEmpty || d.channels.contains channel)
          && decide (d.depthMin ≤ depth) && decide (depth ≤ d.depthMax)
          && d.partTags.all p.tags.contains

def allocateInjury (f : Fighter) : Nat × Fighter := (f.nextInjury, { f with nextInjury := f.nextInjury + 1 })

/-- A blow that got past every defense lands on `part` with `delivered` damage through
`channel` (degree: a plain hit). Several equally valid wound kinds would be chosen by a
keyed random stream, which this model does not state. -/
def woundBlow (pk : Pack) (r : Run) (a part : Nat) (delivered : Int) (channel : Nat) : Out := do
  let some f := r.w.fighter? a | return r
  if delivered ≤ 0 then return r
  let some pd := pk.body.part? part | return r
  let some (chName, chSever) := pk.channels[channel]? | return r
  let made := (f.part part).prosthetic
  let vshare : Int := if made.isSome then 0 else pd.vitalShare
  let loss := pm delivered vshare
  let r := r.emit (.damage f.id delivered channel part loss)
  let vit := max 0 (min pk.vitalityMax (f.vitality - loss))
  let f := { f with vitality := vit }
  let baseInt := max 1 (pm pd.integrity pk.bulk)
  let integrity :=
    match made with
    | some x => max 1 (pm baseInt (((pk.prosthetics[x]?).map fun (q : ProstDef) => q.integrity).getD 1000))
    | none => baseInt
  let f := if (f.part part).injury.isNone then
      let (id, f') := allocateInjury f
      modPart f' part fun p => { p with injury := some id }
    else f
  let f := modPart f part fun p => { p with damage := p.damage + delivered }
  let depth := share delivered integrity
  let cands := candidates pk pd made.isSome channel depth
  let (f, r, cripples, destroys) ←
    match cands with
    | [] => pure (f, r, false, false)
    | [w] =>
      match pk.wounds[w]? with
      | none => pure (f, r, false, false)
      | some d =>
        let (id, f') := allocateInjury f
        let f' := { f' with wounds := f'.wounds ++ [{ id, part, wound := w, severity := d.severity,
                                                         care := 0, treated := false, bled := 0 }] }
        pure (f', r.emit (.woundCreated f.id part w d.severity), d.cripples, d.destroys)
    | _ => throw "wound-variant-draw"
  let portion := share (f.part part).damage integrity
  let severAt : Int := if made.isSome then 1000 else chSever
  let detach := decide (severAt ≤ portion) &&
    (made.isSome || (pd.severable && chName == "slash" && decide (pk.body.woundedAt ≤ depth)))
  let f := if detach then modPart f part fun p => { p with detached := true } else f
  let to : Cond :=
    if destroys || severAt ≤ portion then .gone
    else if pk.body.crippledAt ≤ portion || cripples then .crippled
    else if pk.body.woundedAt ≤ portion then .wounded
    else .sound
  let r : Run := { r with w := r.w.setFighter a f }
  let r :=
    if (f.cond part).rank < to.rank then
      let (g, es) := setCondition pk f part to
      (r.put a (g, es))
    else r
  return settle pk r

/-! ### Scripted effects (`effects.rs`) -/

/-- The first part carrying the tag that is not gone. -/
def firstLive (pk : Pack) (f : Fighter) (tag : Nat) : Option Nat :=
  (List.range pk.body.size).find? fun i =>
    ((pk.body.part? i).map (·.tags)).any (·.contains tag) && f.cond i != .gone

def effWound (pk : Pack) (r : Run) (a tag w : Nat) : Run :=
  match r.w.fighter? a with
  | none => r
  | some f =>
    if !f.life.present then r
    else
      match firstLive pk f tag, pk.wounds[w]? with
      | some part, some d =>
        match pk.body.part? part with
        | none => r
        | some pd =>
          if f.cond part = .gone || (f.part part).prosthetic.isSome
              || !(d.tissues.all pd.tissues.contains) || !(d.partTags.all pd.tags.contains) then r
          else
            let (id, f1) := allocateInjury f
            let f2 := { f1 with wounds := f1.wounds ++ [{ id, part, wound := w, severity := d.severity,
                                                            care := 0, treated := false, bled := 0 }] }
            let r1 := (r.put a (f2, [])).emit (.woundCreated f.id part w d.severity)
            if d.destroys then r1.put a (setCondition pk f2 part .gone)
            else if d.cripples then r1.put a (setCondition pk f2 part .crippled)
            else r1
      | _, _ => r

def effSever (pk : Pack) (r : Run) (a tag : Nat) : Run :=
  match r.w.fighter? a with
  | none => r
  | some f =>
    if !f.life.present then r
    else
      match firstLive pk f tag with
      | none => r
      | some part =>
        if !((pk.body.part? part).any (·.severable)) then r
        else
          let f1 := modPart f part fun p => { p with detached := true }
          r.put a (setCondition pk f1 part .gone)

/-- The slot a weapon taken into `hand` is held in: the first main- or off-hand slot. -/
def holdingSlot (pk : Pack) (hand : Nat) : Option Nat :=
  ((pk.body.part? hand).bind fun d =>
    d.slots.find? fun s => pk.slotIs s "main-hand" || pk.slotIs s "off-hand")

/-- Working hands a draw can use: not held by another carried non-weapon, not crippled by
themselves or what they hang from, and with some grip left. -/
def drawHands (pk : Pack) (f : Fighter) (index gr : Nat) : List Nat :=
  let occupied : Nat := (List.range f.gear.length).foldl (fun acc i =>
      match f.gear[i]? with
      | some g =>
        if i != index && !g.lost && ((pk.equip? g.def_).any fun d => !d.isWeapon) then acc ||| g.grips
        else acc
      | none => acc) 0
  (List.range pk.body.size).filter fun p =>
    !hasBit occupied p && (f.eff pk p).rank < 2 && decide (0 < localCapacity pk f p gr)

/-- The draw itself, once it is known to be possible: the weapon goes to the main hand (or
the first working hand), any other held weapon is stowed on the belt or, with no belt, dropped. -/
def drawApply (pk : Pack) (f : Fighter) (eq index gr : Nat) : Fighter × List Ev :=
  let hands := drawHands pk f index gr
  let stowed := (List.range pk.body.size).find? fun p =>
    ((pk.body.part? p).map (·.slots)).any fun ss => ss.any fun s => pk.slotIs s "belt"
  let primary := (hands.find? fun p =>
      ((pk.body.part? p).map (·.slots)).any fun ss => ss.any fun s => pk.slotIs s "main-hand").getD
    (hands.headD 0)
  let held := holdingSlot pk primary
  let stowSlot : Option Nat := stowed.bind fun p =>
    (pk.body.part? p).bind fun d => d.slots.find? fun s => pk.slotIs s "belt"
  let (gears, dropped) := (List.range f.gear.length).foldl
    (fun (st : List Gear × List Ev) i =>
      let (gs, ds) := st
      match f.gear[i]? with
      | none => st
      | some g =>
        let isOtherHeldWeapon := i != index && !g.lost &&
          ((pk.equip? g.def_).any fun d => !d.natural && d.isWeapon) &&
          g.part.any hands.contains
        if isOtherHeldWeapon then
          match stowSlot with
          | some s => (gs ++ [{ g with part := stowed, slot := s }], ds)
          | none =>
            (gs ++ [{ g with part := stowed, lost := true, dropped := true }],
             ds ++ [Ev.dropped f.id g.def_ g.slot])
        else if i = index then
          (gs ++ [{ g with part := some primary, slot := held.getD g.slot }], ds)
        else (gs ++ [g], ds)) ([], [])
  let (f2, es) := refresh pk { f with gear := gears }
  (f2, dropped ++ [Ev.drawn f.id eq primary] ++ es)

/-- Drawing needs exactly one live piece of that definition, a weapon, a grip capacity and
as many working hands as the weapon takes. -/
def drawEquipment (pk : Pack) (f : Fighter) (eq : Nat) : Option (Fighter × List Ev) :=
  match (List.range f.gear.length).filter (fun i =>
      (f.gear[i]?).any fun g => g.def_ = eq && !g.lost) with
  | [index] =>
    match pk.equip? eq, pk.grip with
    | some e, some gr =>
      if e.isWeapon && decide (max e.hands 1 ≤ (drawHands pk f index gr).length)
      then some (drawApply pk f eq index gr) else none
    | _, _ => none
  | _ => none

def effDraw (pk : Pack) (r : Run) (a eq : Nat) : Run :=
  match r.w.fighter? a with
  | none => r
  | some f =>
    match drawEquipment pk f eq with
    | none => r
    | some fe => r.put a fe

/-- The dropped weapon the fighter could take back up, and the hand it would go in. -/
def recoverable (pk : Pack) (f : Fighter) : Option (Nat × Nat) := do
  let gr ← pk.grip
  let occupied : Nat := f.gear.foldl (fun acc g => if !g.lost && g.usable then acc ||| g.grips else acc) 0
  let hands := f.hands - popcount occupied
  let gi ← (List.range f.gear.length).find? fun i =>
    match f.gear[i]? with
    | none => false
    | some g =>
      g.lost && g.dropped &&
        ((pk.equip? g.def_).any fun d => !d.natural && d.isWeapon && d.hands ≤ hands)
  let hand ← (List.range pk.body.size).find? fun p =>
    partHasGrip pk p gr && (f.eff pk p).rank < 2 && decide (0 < localCapacity pk f p gr)
      && !hasBit occupied p
  some (gi, hand)

def effRearm (pk : Pack) (r : Run) (a : Nat) : Run :=
  match r.w.fighter? a with
  | none => r
  | some f =>
    match recoverable pk f with
    | none => r
    | some (gi, hand) =>
      match f.gear[gi]? with
      | none => r
      | some g =>
        let g' := { g with lost := false, dropped := false, part := some hand,
                           slot := (holdingSlot pk hand).getD g.slot }
        let f' := { f with gear := setAt f.gear gi g' }
        (r.put a (f', [])).emit (.recovered f.id g.def_ hand)

def bleedingControlled (pk : Pack) (w : WoundState) (d : WoundDef) : Bool :=
  w.treated ||
    (d.treatTags.zip (List.range d.treatTags.length)).any fun (t, dim) =>
      pk.tagIs t "treat:bleed" && hasBit w.care dim

/-- Is the wound still open to the blood: not treated, on a part that is still on and not
made. A wound on a part that is gone or detached no longer bleeds. -/
def liveWound (pk : Pack) (f : Fighter) (w : WoundState) : Bool :=
  !w.treated && f.cond w.part != .gone && (f.part w.part).prosthetic.isNone

/-- Blood a fighter loses at one upkeep: every open, uncontrolled, unclotted wound bleeds,
and so does every open stump. -/
def woundBleed (pk : Pack) (f : Fighter) : Int :=
  f.wounds.foldl (fun acc w =>
    match pk.wounds[w.wound]? with
    | none => acc
    | some d =>
      if liveWound pk f w && !bleedingControlled pk w d && 0 < d.bleed &&
          (d.clots = 0 || w.bled < d.clots) then acc + d.bleed else acc) 0

/-- A part cut off a body whose stumps bleed: of flesh, gone, not bound, not made,
severable, and topmost (nothing above it is already gone). -/
def openStump (pk : Pack) (f : Fighter) (p : Nat) : Bool :=
  decide (0 < pk.body.stumpBleed) &&
  ((pk.body.part? p).map (·.tissues)).any (·.any fun t => pk.tagIs t "blood") &&
  f.cond p = .gone && !(f.part p).bound && (f.part p).prosthetic.isNone &&
  ((pk.body.part? p).any (·.severable)) &&
  !((pk.body.parent p).any fun q => f.cond q = .gone)

def stumpBleed (pk : Pack) (f : Fighter) : Int :=
  (List.range pk.body.size).foldl
    (fun acc p => if openStump pk f p then acc + pk.body.stumpBleed else acc) 0

/-- A treatment class closes one care dimension of one wound, or binds a stump. -/
def effTreat (pk : Pack) (r : Run) (a cls : Nat) : Run :=
  match r.w.fighter? a with
  | none => r
  | some f =>
    if !f.life.present then r
    else
      let hit := (List.range f.wounds.length).find? fun i =>
        match f.wounds[i]? with
        | none => false
        | some w =>
          match pk.wounds[w.wound]? with
          | none => false
          | some d =>
            match (d.treatTags.zip (List.range d.treatTags.length)).find? (fun (x : Nat × Nat) => x.1 = cls) with
            | none => false
            | some (_, dim) => !(w.treated || hasBit w.care dim || f.cond w.part = .gone)
      let (f1, r1) :=
        match hit with
        | none => (f, r)
        | some i =>
          match f.wounds[i]? with
          | none => (f, r)
          | some w =>
            let dims : List Nat := ((pk.wounds[w.wound]?).map fun (d : WoundDef) => d.treatTags).getD []
            let dim : Nat := (((dims.zip (List.range dims.length)).find? fun (x : Nat × Nat) => x.1 = cls).map fun (x : Nat × Nat) => x.2).getD 0
            let care := w.care ||| bit dim
            let w' := { w with care, treated := decide (popcount care = dims.length) }
            let f' := { f with wounds := setAt f.wounds i w' }
            (f', r.emit (.treated f.id w.part w.wound))
      let r2 := r1.put a (f1, [])
      if pk.body.stumpTreat = some cls then
        let stumps := (List.range pk.body.size).filter (openStump pk f1)
        match stumps with
        | [] => r2
        | p :: _ =>
          let f2 := modPart f1 p fun s => { s with bound := true }
          (r2.put a (f2, [])).emit (.treated f.id p (-1))
      else r2

/-- A blow the fighter lands on itself: the pipeline of `strike` for a plain hit with no
guard, barrier or armor. The hit location is the one part still on with weight; with
several, a keyed draw decides, which the model does not state. -/
def effStrike (pk : Pack) (r : Run) (a channel power : Nat) : Out := do
  let some f := r.w.fighter? a | return r
  if !f.life.present then return r
  let weighted := (List.range pk.body.size).filter fun i =>
    f.cond i != .gone && ((pk.body.part? i).any fun d => decide (0 < d.weight))
  match weighted with
  | [] => return r
  | [part] => woundBlow pk r a part power channel
  | _ => throw "hit-location-draw"

/-! ### Upkeep (`upkeep`: bleeding) -/

def upkeepOne (pk : Pack) (r : Run) (a : Nat) : Run :=
  match r.w.fighter? a, pk.bloodMax with
  | some f, some bmax =>
    if !f.life.present then r
    else
      let wounds' := f.wounds.map fun w =>
        if liveWound pk f w then { w with bled := min 65535 (w.bled + 1) } else w
      let bleed := woundBleed pk f + stumpBleed pk f
      let blood := (f.blood.getD 0)
      let blood' := if 0 < bleed then max 0 (min bmax (blood - bleed)) else blood
      let f' := { f with wounds := wounds', blood := some blood' }
      let r1 := r.put a (f', [])
      if 0 < bleed then settle pk r1 else r1
  | _, _ => r

/-! ### The inputs -/

inductive Eff where
  | wound (tag wound : Nat)
  | sever (tag : Nat)
  | draw (equipment : Nat)
  | rearm
  | strike (channel power : Nat)
  | treat (cls : Nat)
  deriving DecidableEq, Repr

structure Step where
  actor : Nat
  tick : Nat
  effect : Eff
  deriving DecidableEq, Repr

/-- The number of distinct sides with an active combatant. -/
def standingSides (w : World) : Nat :=
  (w.fighters.filter (·.life = .active)).foldl
    (fun (acc : List Nat) f => if acc.contains f.side then acc else acc ++ [f.side]) [] |>.length

/-- The model states fights that go on: with fewer than two standing sides the engine
concludes the fight, which belongs to a later tranche. -/
def guardOpen (r : Run) : Out :=
  if standingSides r.w < 2 then throw "battle-end" else return r

def runStep (pk : Pack) (r : Run) (s : Step) : Out := do
  let r ← match s.effect with
    | .wound tag w => pure (effWound pk r s.actor tag w)
    | .sever tag => pure (effSever pk r s.actor tag)
    | .draw e => pure (effDraw pk r s.actor e)
    | .rearm => pure (effRearm pk r s.actor)
    | .strike c p => effStrike pk r s.actor c p
    | .treat c => pure (effTreat pk r s.actor c)
  guardOpen (settle pk r)

def upkeepTick : Nat := 10

/-- Everything that happens at tick `t`: scripted effects in script order, then the
upkeep of every fighter in ascending id. -/
def processTick (pk : Pack) (script : List Step) (r : Run) (t : Nat) : Out := do
  let mut r := r
  for s in script do
    if s.tick = t then r ← runStep pk r s
  if t != 0 && t % upkeepTick = 0 then
    for a in List.range r.w.fighters.length do
      let some f := r.w.fighter? a | continue
      if f.life.present then
        r := upkeepOne pk r a
        r ← guardOpen r
  return r

/-- Runs every tick up to and including `to`. -/
def advance (pk : Pack) (script : List Step) (w : World) (to : Nat) : Out := do
  let first := (w.horizon + 1).toNat
  let mut r : Run := { w, evs := [] }
  for t in List.range (to + 1 - first) do
    r ← processTick pk script r (first + t)
  return { r with w := { r.w with horizon := to } }

end Aincrad.Battle
