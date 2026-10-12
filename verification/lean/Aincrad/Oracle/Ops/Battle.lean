import Aincrad.Oracle.Registry
import Aincrad.Battle.Admit

/-!
The oracle side of the `battle` domain: JSON codecs around the anatomy model in
`Aincrad.Battle`. A state travels as its projection and carries the scenario it runs
under, so the oracle keeps nothing between calls.
-/

namespace Aincrad.Oracle.Ops.Battle

open Aincrad.Battle

private def paramsSchema := "battle.params/1"
private def stateSchema := "battle/1"

/-- Parts of a body in a state or a scenario fit a 32-bit mask on the wire. -/
private def maxParts : Nat := 30

/-! ### Reading -/

private def members (j : J) : P (List (String × J)) :=
  match j with | .obj ms => pure ms | _ => throw .wrongType

private def exact (j : J) (keys : List String) : P (List J) := do
  let ms ← members j
  keysExact ms keys
  return ms.map (·.2)

private def int (j : J) : P Int :=
  match j with
  | .num d => match d.toInt? with | some n => pure n | none => throw .outOfRange
  | _ => throw .wrongType

private def nat (j : J) : P Nat := do
  let n ← int j
  if n < 0 then throw .outOfRange else return n.toNat

private def flag (j : J) : P Bool :=
  match j with | .bool b => pure b | _ => throw .wrongType

private def text (j : J) : P String :=
  match j with | .str s => pure s | _ => throw .wrongType

private def items (j : J) : P (List J) :=
  match j with | .arr xs => pure xs | _ => throw .wrongType

private def many {α : Type} (j : J) (f : J → P α) : P (List α) := do
  (← items j).mapM f

/-- `-1` is "none". -/
private def optNat (j : J) : P (Option Nat) := do
  let n ← int j
  return if n < 0 then none else some n.toNat

private def pairs (j : J) : P (List (Nat × Int)) :=
  many j fun p => do
    match ← items p with
    | [a, b] => return (← nat a, ← int b)
    | _ => throw .wrongType

private def cond (j : J) : P Cond := do
  let n ← nat j
  match Cond.ofRank? n with | some c => pure c | none => throw .outOfRange

/-! ### The scenario -/

structure Scenario where
  pk : Pack
  actors : List ActorInit
  script : List Step

private def readEff (j : J) : P Eff := do
  let [(name, args)] ← members j | throw .wrongType
  match name with
  | "wound" => let a ← exact args ["tag", "wound"]
               match a with
               | [t, w] => return .wound (← nat t) (← nat w)
               | _ => throw .wrongType
  | "sever" => match ← exact args ["tag"] with
               | [t] => return .sever (← nat t)
               | _ => throw .wrongType
  | "draw" => match ← exact args ["equipment"] with
              | [e] => return .draw (← nat e)
              | _ => throw .wrongType
  | "rearm" => let _ ← exact args []; return .rearm
  | "strike" => match ← exact args ["channel", "power"] with
                | [c, p] => return .strike (← nat c) (← nat p)
                | _ => throw .wrongType
  | "treat" => match ← exact args ["class"] with
               | [c] => return .treat (← nat c)
               | _ => throw .wrongType
  | _ => throw .unknownOp

def readParams (j : J) : P Scenario := do
  let top ← exact j ["actors", "blood", "body", "capacities", "channels", "equipment", "grip",
    "limb_tag", "prosthetics", "rules", "schema", "script", "slots", "species", "tags",
    "vital_tag", "vitality", "wounds"]
  let [jActors, jBlood, jBody, jCaps, jChans, jEquip, jGrip, jLimb, jPros, jRules, _, jScript,
       jSlots, jSpecies, jTags, jVital, jVit, jWounds] := top | throw .wrongType
  let body ← exact jBody ["crippled_at", "parts", "stump_bleed", "stump_treat", "wounded_at"]
  let [bCrip, bParts, bStump, bTreat, bWound] := body | throw .wrongType
  let parts ← many bParts fun p => do
    let f ← exact p ["capacities", "integrity", "parent", "severable", "slots", "survival",
      "tags", "tissues", "vital_share", "weight"]
    let [c, i, par, sev, sl, sur, tg, ti, vs, w] := f | throw .wrongType
    return ({ capacities := ← pairs c, integrity := ← int i, parent := ← optNat par,
              severable := ← flag sev, slots := ← many sl nat, survival := ← optNat sur,
              tags := ← many tg nat, tissues := ← many ti nat, vitalShare := ← int vs,
              weight := ← int w } : PartDef)
  let rules ← exact jRules ["capacity_crippled", "capacity_wounded"]
  let [rCrip, rWound] := rules | throw .wrongType
  let species ← exact jSpecies ["bulk", "downed", "natural"]
  let [sBulk, sDowned, sNat] := species | throw .wrongType
  let wounds ← many jWounds fun w => do
    let f ← exact w ["bleed", "channels", "clots", "cripples", "depth_max", "depth_min",
      "destroys", "impairs", "part_tags", "penalty", "permanent", "severity", "tissues",
      "treat_tags", "weight"]
    let [bl, ch, cl, cr, dmax, dmin, de, im, pt, pe, pm', sv, ti, tt, wt] := f | throw .wrongType
    return ({ bleed := ← int bl, channels := ← many ch nat, clots := ← nat cl,
              cripples := ← flag cr, destroys := ← flag de, depthMax := ← int dmax,
              depthMin := ← int dmin, impairs := ← many im nat, partTags := ← many pt nat,
              penalty := ← int pe, permanent := ← flag pm', severity := ← nat sv,
              tissues := ← many ti nat, treatTags := ← many tt nat, weight := ← nat wt } : WoundDef)
  let prosthetics ← many jPros fun p => do
    let f ← exact p ["capacities", "integrity", "part_tags"]
    let [c, i, t] := f | throw .wrongType
    return ({ capacities := ← pairs c, integrity := ← int i, partTags := ← many t nat } : ProstDef)
  let equipment ← many jEquip fun e => do
    let f ← exact e ["hands", "integrity", "kind", "natural", "slot"]
    let [h, i, k, n, s] := f | throw .wrongType
    let kind ← match ← text k with
      | "weapon" => pure (EquipKind.weapon (← nat h))
      | "armor" => pure EquipKind.armor
      | _ => throw .wrongType
    return ({ kind, natural := ← flag n, slot := ← nat s, integrity := ← int i } : EquipDef)
  let channels ← many jChans fun c => do
    let f ← exact c ["name", "sever_at"]
    let [n, s] := f | throw .wrongType
    return ((← text n), (← int s))
  let blood ← int jBlood
  let pk : Pack :=
    { tags := ← many jTags text, slots := ← many jSlots text, capacities := ← many jCaps text,
      channels, grip := ← optNat jGrip, limb := ← optNat jLimb, vital := ← optNat jVital,
      capWounded := ← int rWound, capCrippled := ← int rCrip, vitalityMax := ← int jVit,
      bloodMax := if blood < 0 then none else some blood, bulk := ← int sBulk,
      downed := ← flag sDowned, natural := ← many sNat nat,
      body := { parts, woundedAt := ← int bWound, crippledAt := ← int bCrip,
                stumpBleed := ← int bStump, stumpTreat := ← optNat bTreat },
      wounds, prosthetics, equipment }
  let actors ← many jActors fun a => do
    let f ← exact a ["equipment", "id", "injuries", "next_injury", "side", "vitality"]
    let [eq, id, inj, ni, side, vit] := f | throw .wrongType
    let equipment ← many eq fun g => do
      let f ← exact g ["def", "integrity", "part", "slot"]
      let [d, i, p, s] := f | throw .wrongType
      return ({ def_ := ← nat d, integrity := ← int i, part := ← optNat p, slot := ← nat s } : GearInit)
    let injuries ← many inj fun i => do
      let f ← exact i ["bled", "care", "condition", "damage", "detached", "id", "part", "permanent",
        "prosthetic", "severity", "treated", "wound"]
      let [bl, ca, c, d, de, id, p, pe, pr, sv, tr, w] := f | throw .wrongType
      return ({ bled := ← nat bl, care := ← nat ca, condition := ← cond c, damage := ← int d, detached := ← flag de, id := ← nat id,
                part := ← nat p, permanent := ← flag pe, prosthetic := ← optNat pr,
                severity := ← nat sv, treated := ← flag tr, wound := ← optNat w } : InjuryInit)
    let v ← int vit
    return ({ id := ← nat id, side := ← nat side, nextInjury := ← nat ni,
              vitality := if v < 0 then none else some v, equipment, injuries } : ActorInit)
  let script ← many jScript fun s => do
    let f ← exact s ["actor", "effect", "tick"]
    let [a, e, t] := f | throw .wrongType
    return ({ actor := ← nat a, tick := ← nat t, effect := ← readEff e } : Step)
  return { pk, actors, script }

/-! ### Writing -/

private def jn (n : Int) : J := .num (toString n)
private def jnat (n : Nat) : J := .num (toString n)
private def jopt (o : Option Nat) : J := jn (match o with | some n => n | none => -1)
private def jlist {α : Type} (f : α → J) (l : List α) : J := .arr (l.map f)

private def lifeName : Life → String
  | .active => "active" | .downed => "downed" | .dead => "dead"
  | .fled => "fled" | .surrendered => "surrendered"

private def lifeOf (s : String) : P Life :=
  match s with
  | "active" => pure .active | "downed" => pure .downed | "dead" => pure .dead
  | "fled" => pure .fled | "surrendered" => pure .surrendered
  | _ => throw .wrongType

private def condJ (c : Cond) : J := jnat c.rank

private def summaryJ (s : Summary) : J :=
  .obj [("live_eyes", jnat s.liveEyes), ("live_heads", jnat s.liveHeads), ("sight", .bool s.sight),
        ("working_eyes", jnat s.workingEyes), ("working_heads", jnat s.workingHeads)]

private def carriedGearJ (g : CarriedGear) : J :=
  .obj [("def", jnat g.def_), ("integrity", jn g.integrity), ("part", jopt g.part),
        ("slot", jnat g.slot)]

private def carriedInjuryJ (i : CarriedInjury) : J :=
  .obj [("bled", jnat i.bled), ("care", jnat i.care), ("condition", condJ i.condition),
        ("damage", jn i.damage), ("detached", .bool i.detached), ("id", jnat i.id),
        ("part", jnat i.part), ("permanent", .bool i.permanent), ("prosthetic", jopt i.prosthetic),
        ("severity", jnat i.severity), ("treated", .bool i.treated), ("wound", jopt i.wound)]

private def carryoverJ (c : Carryover) (life : Life) : J :=
  .obj [("alive", .bool c.alive), ("broken", jlist jnat c.broken), ("dropped", jlist jnat c.dropped),
        ("equipment", jlist carriedGearJ c.equipment), ("injuries", jlist carriedInjuryJ c.injuries),
        ("lost_equipment", jlist carriedGearJ c.lostEquipment), ("next_injury", jnat c.nextInjury),
        ("status", .str (lifeName life))]

private def fighterJ (pk : Pack) (f : Fighter) : J :=
  .obj [("anatomy", match f.anatomy with | some s => summaryJ s | none => .null),
        ("blood", match f.blood with | some b => jn b | none => .null),
        ("capacities", jlist jn f.capacities),
        ("carryover", carryoverJ (carryover pk f) f.life),
        ("gear", jlist (fun g => .obj [("def", jnat g.def_), ("dropped", .bool g.dropped),
            ("grips", jnat g.grips), ("integrity", jn g.integrity), ("lost", .bool g.lost),
            ("part", jopt g.part), ("slot", jnat g.slot), ("usable", .bool g.usable)]) f.gear),
        ("hands", jnat f.hands), ("id", jnat f.id), ("life", .str (lifeName f.life)),
        ("next_injury", jnat f.nextInjury),
        ("parts", jlist (fun p => .obj [("bound", .bool p.bound), ("condition", condJ p.cond),
            ("damage", jn p.damage), ("detached", .bool p.detached), ("injury", jopt p.injury),
            ("prosthetic", jopt p.prosthetic)]) f.parts),
        ("vitality", jn f.vitality),
        ("wounds", jlist (fun w => .obj [("bled", jnat w.bled), ("care", jnat w.care),
            ("id", jnat w.id), ("part", jnat w.part), ("severity", jnat w.severity),
            ("treated", .bool w.treated), ("wound", jnat w.wound)]) f.wounds)]

private def stateJ (params : J) (pk : Pack) (w : World) : J :=
  .obj [("actors", jlist (fighterJ pk) w.fighters), ("horizon", jn w.horizon),
        ("over", .bool false), ("params", params), ("schema", .str stateSchema)]

private def condOf (n : Nat) : P Cond :=
  match Cond.ofRank? n with | some c => pure c | none => throw .outOfRange

def evJ : Ev → J
  | .woundCreated a p w s => .obj [("actor", jnat a), ("kind", .str "wound-created"),
      ("part", jnat p), ("severity", jnat s), ("wound", jnat w)]
  | .condChanged a p f t => .obj [("actor", jnat a), ("from", condJ f),
      ("kind", .str "condition-changed"), ("part", jnat p), ("to", condJ t)]
  | .severed a p => .obj [("actor", jnat a), ("kind", .str "part-severed"), ("part", jnat p)]
  | .destroyed a p => .obj [("actor", jnat a), ("kind", .str "part-destroyed"), ("part", jnat p)]
  | .dropped a e s => .obj [("actor", jnat a), ("equipment", jnat e), ("kind", .str "item-dropped"),
      ("slot", jnat s)]
  | .drawn a e p => .obj [("actor", jnat a), ("equipment", jnat e), ("kind", .str "weapon-drawn"),
      ("part", jnat p)]
  | .recovered a e p => .obj [("actor", jnat a), ("equipment", jnat e),
      ("kind", .str "item-recovered"), ("part", jnat p)]
  | .damage a amt ch p v => .obj [("actor", jnat a), ("amount", jn amt), ("channel", jnat ch),
      ("kind", .str "damage-applied"), ("part", jn p), ("vitality", jn v)]
  | .treated a p w => .obj [("actor", jnat a), ("kind", .str "treated"), ("part", jn p),
      ("wound", jn w)]
  | .died a => .obj [("actor", jnat a), ("kind", .str "died")]
  | .downedEv a => .obj [("actor", jnat a), ("kind", .str "downed")]
  | .anatomy a s => .obj [("actor", jnat a), ("kind", .str "anatomy-changed"),
      ("live_eyes", jnat s.liveEyes), ("live_heads", jnat s.liveHeads), ("sight", .bool s.sight),
      ("working_eyes", jnat s.workingEyes), ("working_heads", jnat s.workingHeads)]

/-! ### Reading a state back -/

private def readFighter (j : J) : P Fighter := do
  let f ← exact j ["anatomy", "blood", "capacities", "carryover", "gear", "hands", "id", "life",
    "next_injury", "parts", "vitality", "wounds"]
  let [an, bl, ca, _, ge, ha, id, li, ni, pa, vi, wo] := f | throw .wrongType
  let anatomy ← match an with
    | .null => pure none
    | j => do
      let s ← exact j ["live_eyes", "live_heads", "sight", "working_eyes", "working_heads"]
      let [le, lh, si, we, wh] := s | throw .wrongType
      pure (some ({ liveEyes := ← nat le, liveHeads := ← nat lh, sight := ← flag si,
                    workingEyes := ← nat we, workingHeads := ← nat wh } : Summary))
  let blood ← match bl with | .null => pure none | j => do pure (some (← int j))
  let gear ← many ge fun g => do
    let f ← exact g ["def", "dropped", "grips", "integrity", "lost", "part", "slot", "usable"]
    let [d, dr, gr, it, lo, pa, sl, us] := f | throw .wrongType
    return ({ def_ := ← nat d, slot := ← nat sl, part := ← optNat pa, lost := ← flag lo,
              dropped := ← flag dr, usable := ← flag us, grips := ← nat gr,
              integrity := ← int it } : Gear)
  let parts ← many pa fun p => do
    let f ← exact p ["bound", "condition", "damage", "detached", "injury", "prosthetic"]
    let [bo, co, da, de, inj, pr] := f | throw .wrongType
    return ({ injury := ← optNat inj, detached := ← flag de, damage := ← int da,
              cond := ← (nat co >>= condOf), prosthetic := ← optNat pr, bound := ← flag bo } : PartState)
  let wounds ← many wo fun w => do
    let f ← exact w ["bled", "care", "id", "part", "severity", "treated", "wound"]
    let [bl, ca, id, pa, se, tr, wd] := f | throw .wrongType
    return ({ id := ← nat id, part := ← nat pa, wound := ← nat wd, severity := ← nat se,
              care := ← nat ca, treated := ← flag tr, bled := ← nat bl } : WoundState)
  let life ← lifeOf (← text li)
  return { id := ← nat id, side := 0, life, nextInjury := ← nat ni, parts, wounds, gear,
           vitality := ← int vi, blood, hands := ← nat ha,
           capacities := ← many ca int, anatomy }

/-- A state projection: the scenario it runs under and the fighters in it. The side of a
fighter is the scenario's, not state. -/
def readState (j : J) : P (J × Scenario × World × Bool) := do
  let top ← exact j ["actors", "horizon", "over", "params", "schema"]
  let [ac, ho, ov, pa, _] := top | throw .wrongType
  let sc ← readParams pa
  let fs ← many ac readFighter
  let fs := fs.map fun f =>
    { f with side := ((sc.actors.find? (·.id = f.id)).map (·.side)).getD 0 }
  return (pa, sc, { fighters := fs, horizon := ← int ho }, ← flag ov)

/-! ### The domain -/

private def unsupported (input : J) (feature : String) : Answer :=
  { input, result := .unsupported feature, events := [], random := [], post := .null }

/-- A refusal at init leaves no state; at a step it leaves the state it was given. -/
private def refused (input : J) (cls : String) (pre : J := .null) : Answer :=
  { input, result := .refused cls, events := [], random := [], post := pre }

private def withSides (sc : Scenario) (fs : List Fighter) : List Fighter :=
  fs.map fun f => { f with side := ((sc.actors.find? (·.id = f.id)).map (·.side)).getD 0 }

private def initOp (params : J) : P Answer := do
  let J.obj ms := params | throw .wrongType
  match ms.find? (·.1 == "schema") with
  | some (_, .str s) =>
    if s != paramsSchema then return unsupported params "schema-version"
    let sc ← readParams params
    if maxParts < sc.pk.body.size then return unsupported params "wide-body"
    match admit sc.pk sc.actors with
    | some r => return refused params r.id
    | none =>
      let fs := sc.actors.map (enterFighter sc.pk)
      -- the engine settles once everything has entered
      let r : Run := settle sc.pk { w := { fighters := fs, horizon := -1 }, evs := [] }
      if standingSides r.w < 2 then return unsupported params "battle-end"
      return { input := params, result := .applied (.obj []), events := [], random := [],
               post := stateJ params sc.pk r.w }
  | _ => throw .wrongType

/-- The model's own statement of a valid state. -/
def stateFault (sc : Scenario) (w : World) : Option String :=
  let pk := sc.pk
  let n := pk.body.size
  if !(w.fighters.all fun f => f.parts.length = n) then some "body-shape"
  else if !(uniqueNat (w.fighters.map (·.id))) then some "actor-order"
  else if !(w.fighters.all fun f =>
      uniqueNat (f.wounds.map (·.id) ++ f.parts.filterMap (·.injury)) &&
      (f.wounds.all (·.id < f.nextInjury)) && (f.parts.all fun p => p.injury.all (· < f.nextInjury)))
    then some "injury-identity"
  else if !(w.fighters.all fun f => (List.range n).all fun c =>
      (pk.body.parent c).all fun p => f.cond p != .gone || f.cond c = .gone)
    then some "subtree-not-gone"
  -- A piece on a gone mount is lost, or at least unusable: the engine stows a drawn-over
  -- weapon on a belt part even when that part is already gone (observed), where it is
  -- carried but cannot be used.
  else if !(w.fighters.all fun f => f.gear.all fun g =>
      g.part.all fun p => f.cond p != .gone || g.lost || !g.usable)
    then some "usable-gear-on-gone-mount"
  else if !(w.fighters.all fun f =>
      !f.life.present || !survivalLost pk.body pk.vital f.conds)
    then some "survival-lost-but-alive"
  else if !(w.fighters.all fun f =>
      decide (0 ≤ f.vitality ∧ f.vitality ≤ pk.vitalityMax) &&
      f.blood.all fun b => decide (0 ≤ b ∧ b ≤ pk.bloodMax.getD 0))
    then some "gauge-out-of-range"
  else none

private def validateOp (state : J) : P ResultClass := do
  let J.obj ms := state | throw .wrongType
  match ms.find? (·.1 == "schema") with
  | some (_, .str s) =>
    if s != stateSchema then return .unsupported "schema-version"
    let (_, sc, w, over) ← readState state
    if over then return .unsupported "battle-end"
    match stateFault sc w with
    | none => return .applied (.obj [])
    | some c => return .refused c
  | _ => throw .wrongType

/-- The class a boundary refusal is stated under. -/
private def boundaryCheck (sc : Scenario) (w : World) (actor : Nat) (part : Option Nat) :
    Option String :=
  match w.fighters.find? (·.id = actor) with
  | none => some "unknown-actor"
  | some _ =>
    match part with
    | some p => if sc.pk.body.size ≤ p then some "unknown-part" else none
    | none => none

private def indexOfId (w : World) (id : Nat) : Option Nat :=
  (List.range w.fighters.length).find? fun i => (w.fighters[i]?).any (·.id = id)

private def stepOp (pre input : J) (_supply : List Nat) : P Answer := do
  let J.obj ms := pre | throw .wrongType
  match ms.find? (·.1 == "schema") with
  | some (_, .str s) =>
    if s != stateSchema then return unsupported input "schema-version"
    let (params, sc, w, over) ← readState pre
    let pk := sc.pk
    let finish (r : Run) : Answer :=
      { input, result := .applied (.obj []), events := r.evs.map evJ, random := [],
        post := stateJ params pk r.w }
    let J.obj [(name, args)] := input | throw .wrongType
    if over then return unsupported input "battle-end"
    match name with
    | "advance" =>
      let a ← exact args ["to"]
      let [t] := a | throw .wrongType
      let to ← int t
      if to < 0 then throw .outOfRange
      if to < w.horizon then return refused input "time-regression" pre
      match advance pk sc.script w to.toNat with
      | .error feature => return unsupported input feature
      | .ok r => return finish r
    | "destroy" =>
      let a ← exact args ["actor", "part"]
      let [ja, jp] := a | throw .wrongType
      let actor ← nat ja
      let part ← nat jp
      match boundaryCheck sc w actor (some part) with
      | some c => return refused input c pre
      | none =>
        let some i := indexOfId w actor | return refused input "unknown-actor" pre
        let some f := w.fighters[i]? | return refused input "unknown-actor" pre
        let (g, es) := setCondition pk f part .gone
        let r := settle pk ({ w := w.setFighter i g, evs := es } : Run)
        match guardOpen r with
        | .error feature => return unsupported input feature
        | .ok r => return finish r
    | "medical-death" =>
      let a ← exact args ["actor"]
      let [ja] := a | throw .wrongType
      let actor ← nat ja
      match boundaryCheck sc w actor none with
      | some c => return refused input c pre
      | none =>
        let some i := indexOfId w actor | return refused input "unknown-actor" pre
        let some f := w.fighters[i]? | return refused input "unknown-actor" pre
        let (g, es) := die pk f
        let r := settle pk ({ w := w.setFighter i g, evs := es } : Run)
        match guardOpen r with
        | .error feature => return unsupported input feature
        | .ok r => return finish r
    | _ => throw .unknownOp
  | _ => throw .wrongType

def domain : Domain :=
  { name := "battle", init := initOp, validate := validateOp, step := stepOp }

end Aincrad.Oracle.Ops.Battle
