import Aincrad.Oracle.Ops.Battle
import Aincrad.Battle.FightInput

/-!
The oracle side of the `battle-fight` domain: the anatomy scenario of `battle` plus the
authored abilities, clocks, placements and tide rule of a fight, over the timeline model
in `Aincrad.Battle.Fight*`.
-/

namespace Aincrad.Oracle.Ops.BattleFight

open Aincrad.Battle Aincrad.Oracle.Ops.Battle

def paramsSchema := "battle-fight.params/1"
def stateSchema := "battle-fight/1"

structure Scene where
  fp : FightPack
  actors : List ActorInit
  place : List FightInit
  script : List FStep

def delivery (name : String) (n : Nat) : P Delivery :=
  match name with
  | "contact" => pure .contact
  | "projectile" => pure (.projectile n)
  | "sustained" => pure (.sustained n)
  | _ => throw .wrongType

def shapeOf (name : String) (n : Nat) : P Shape :=
  match name with
  | "single" => pure .single
  | "row" => pure (.row n)
  | "lane" => pure .lane
  | "enemies" => pure .enemies
  | "allies" => pure .allies
  | _ => throw .wrongType

def readKind (j : J) : P FKind := do
  let [(name, args)] ← members j | throw .wrongType
  match name with
  | "doctrine" =>
    match ← exact args ["doctrine"] with
    | [d] => return .doctrine (← nat d)
    | _ => throw .wrongType
  | "remove" => let _ ← exact args []; return .remove
  | _ => return .anat (← readEff j)

def readScene (j : J) : P Scene := do
  let top ← exact j ["anatomy", "fight", "schema"]
  let [ja, jf, _] := top | throw .wrongType
  let sc ← readParams ja
  let f ← exact jf ["abilities", "decisive", "doctrines", "grants", "placements", "script",
    "sources", "tide", "wait"]
  let [jab, jdec, jdoc, jgr, jpl, jsc, jso, jti, jwa] := f | throw .wrongType
  let abilities ← many jab fun a => do
    let v ← exact a ["active", "aimable", "charges", "cooldown", "delivery", "delivery_ticks",
      "effects", "interrupt_by_damage", "reach", "recovery", "restricted", "shape", "shape_arg",
      "startup", "target"]
    let [ac, ai, ch, co, de, dt, ef, ib, re, rc, rs, sh, sa, st, ta] := v | throw .wrongType
    let effects ← many ef fun e => do
      let [(name, args)] ← members e | throw .wrongType
      match name with
      | "strike" =>
        match ← exact args ["channel", "power"] with
        | [c, p] => return FEffect.strike (← nat c) (← nat p)
        | _ => throw .wrongType
      | "protect" =>
        match ← exact args ["ticks"] with
        | [t] => return FEffect.protect (← nat t)
        | _ => throw .wrongType
      | _ => throw .unknownOp
    let target ← match ← text ta with
      | "enemy" => pure TargetKind.enemy
      | "ally" => pure TargetKind.ally
      | "own" => pure TargetKind.own
      | _ => throw .wrongType
    return ({ startup := ← nat st, active := ← nat ac, recovery := ← nat rc, cooldown := ← nat co,
              charges := ← nat ch, reach := ← nat re,
              delivery := ← (do delivery (← text de) (← nat dt)),
              restricted := ← optNat rs, aimable := ← flag ai,
              target, shape := ← (do shapeOf (← text sh) (← nat sa)), effects,
              byDamage := ← flag ib } : AbilityDef)
  let grants ← many jgr fun g => do
    let v ← exact g ["abilities", "equipment"]
    let [ab, eq] := v | throw .wrongType
    return ((← nat eq), (← many ab nat))
  let place ← many jpl fun p => do
    let v ← exact p ["actor", "band", "slot"]
    let [_, b, s] := v | throw .wrongType
    return ({ band := ← nat b, slot := ← nat s } : FightInit)
  let script ← many jsc fun st => do
    let v ← exact st ["actor", "effect", "tick"]
    let [a, e, t] := v | throw .wrongType
    return ({ actor := ← nat a, tick := ← nat t, kind := ← readKind e } : FStep)
  let tide ← exact jti ["bound", "step", "surging"]
  let [tb, ts, tu] := tide | throw .wrongType
  let fp : FightPack :=
    { pk := sc.pk, abilities, grants, sources := ← many jso nat, wait := ← nat jwa,
      decisive := ← many jdec nat, tideStep := ← int ts, tideSurging := ← int tu,
      tideBound := ← int tb, upkeep := 10, opening := 10, floor := 1,
      doctrines := ← nat jdoc }
  return { fp, actors := sc.actors, place, script }

/-! ### Writing the state -/

def actionJ (a : Action) : J :=
  .obj [("ability", jnat a.ability), ("aim", jopt a.aim), ("instance", jnat a.instance_),
        ("part", jopt a.part), ("released", .bool a.released), ("resolve_at", jnat a.resolveAt),
        ("source_part", jopt a.sourcePart), ("started", jnat a.started),
        ("target", jopt a.target), ("via", jopt a.via)]

def phaseName : Phase → String
  | .idle => "idle" | .startup => "startup" | .active => "active" | .recovery => "recovery"

def clockJ (k : Clock) : J :=
  .obj [("action", match k.action with | some a => actionJ a | none => .null),
        ("generation", jnat k.generation), ("part", jopt k.part),
        ("phase", .str (phaseName k.phase)), ("ready_at", jnat k.readyAt)]

def knownJ (k : Known) : J :=
  .obj [("ability", jnat k.ability), ("clock", jopt k.clock), ("ready_at", jnat k.readyAt),
        ("uses", jnat k.uses), ("via", jopt k.via)]

def pairsJ (l : List (Nat × Nat)) : J := .arr (l.map fun (a, b) => .arr [jnat a, jnat b])

def fxJ (x : FX) : J :=
  .obj [("assists", jnat x.assists), ("attackers", .arr (x.attackers.map jnat)),
        ("band", jnat x.band), ("clocks", .arr (x.clocks.map clockJ)), ("dealt", jn x.dealt),
        ("kills", jnat x.kills), ("known", .arr (x.known.map knownJ)),
        ("last_attacker", jopt x.lastAttacker), ("last_hit", .bool x.lastHit),
        ("part_by", pairsJ x.partBy),
        ("protecting", match x.protecting with | some (w, u) => .arr [jnat w, jnat u] | none => .null),
        ("slot", jnat x.slot), ("vitality_start", jn x.vitalityStart),
        ("wound_by", pairsJ x.woundBy)]

def whatJ : What → J
  | .script i => .obj [("a", jnat i), ("c", jnat 0), ("gen", jnat 0), ("kind", .str "script")]
  | .upkeep a => .obj [("a", jnat a), ("c", jnat 0), ("gen", jnat 0), ("kind", .str "upkeep")]
  | .resolve a c g => .obj [("a", jnat a), ("c", jnat c), ("gen", jnat g), ("kind", .str "resolve")]
  | .finish a c g => .obj [("a", jnat a), ("c", jnat c), ("gen", jnat g), ("kind", .str "finish")]
  | .ready a c g => .obj [("a", jnat a), ("c", jnat c), ("gen", jnat g), ("kind", .str "ready")]
  | .work i => .obj [("a", jnat i), ("c", jnat 0), ("gen", jnat 0), ("kind", .str "work")]

def sortedQueue (q : List Occ) : List Occ := q.mergeSort fun a b => !(b.lt a)

def occJ (o : Occ) : J :=
  .obj [("phase", jnat o.phase), ("source", jnat o.source), ("tick", jnat o.tick),
        ("what", whatJ o.what)]

def workJ (w : Option Work) : J :=
  match w with
  | none => .null
  | some w => .obj [("action", actionJ w.action), ("actor", jnat w.actor), ("clock", jnat w.clock),
      ("source_generation", jnat w.sourceGeneration), ("until", jnat w.until_)]

def fighterFxJ (pk : Pack) (f : Fighter) (x : FX) : J :=
  match fighterJ pk f with
  | .obj ms =>
    .obj (ms.foldr (fun (m : String × J) acc =>
      if m.1 == "gear" then ("fx", fxJ x) :: m :: acc else m :: acc) [])
  | j => j

def stateJ (params : J) (s : FS) (pk : Pack) : J :=
  .obj [("actors", .arr ((s.fs.zip s.xs).map fun (f, x) => fighterFxJ pk f x)),
        ("deaths", .arr (s.deaths.map fun (t, b) => .arr [jnat t, jopt b])),
        ("friendly", jnat s.friendly), ("horizon", jn s.horizon), ("now", jnat s.now),
        ("over", .bool s.over),
        ("params", params),
        ("pending", match s.pending with | some (a, c) => .arr [jnat a, jnat c] | none => .null),
        ("phases", .arr (s.phases.map fun (a, d, o) =>
            .obj [("actor", jnat a), ("doctrine", jnat d), ("observers", .arr (o.map jnat))])),
        ("queue", .arr ((sortedQueue (s.queue.filter fun _ => true)).map occJ)),
        ("schema", .str stateSchema), ("tide", jn s.tide),
        ("work", .arr (s.work.map workJ))]

def reasonName : Nat → String
  | 0 => "interrupted" | 1 => "source-lost" | _ => "target-lost"

def fevJ : FEv → J
  | .anat e => evJ e
  | .started a ab c t aim => .obj [("ability", jnat ab), ("actor", jnat a), ("aim", jn aim),
      ("clock", jnat c), ("kind", .str "action-started"), ("target", jn t)]
  | .resolved a ab => .obj [("ability", jnat ab), ("actor", jnat a), ("kind", .str "action-resolved")]
  | .attack a t l hit => .obj [("attacker", jnat a), ("degree", .str (if hit then "hit" else "miss")),
      ("kind", .str "attack-resolved"), ("location", jn l), ("target", jnat t)]
  | .intercepted p w a => .obj [("attacker", jnat a), ("kind", .str "intercepted"),
      ("protected", jnat w), ("protector", jnat p)]
  | .interrupted a ab r b => .obj [("ability", jnat ab), ("actor", jnat a), ("by", jn b),
      ("kind", .str "action-interrupted"), ("reason", .str (reasonName r))]
  | .launched a ab i => .obj [("ability", jnat ab), ("actor", jnat a), ("impact_at", jnat i),
      ("kind", .str "action-launched")]
  | .died a b => .obj [("actor", jnat a), ("by", jn b), ("kind", .str "died")]
  | .downedBy a b => .obj [("actor", jnat a), ("by", jn b), ("kind", .str "downed")]
  | .bossDefeated a b s => .obj [("actor", jnat a), ("by", jn b), ("kind", .str "boss-defeated"),
      ("side", jnat s)]
  | .tide f t => .obj [("from", jn f), ("kind", .str "tide-changed"), ("to", jn t)]
  | .phase a d => .obj [("actor", jnat a), ("doctrine", jnat d), ("kind", .str "phase-entered")]
  | .damageBy a b amt ch p v => .obj [("actor", jnat a), ("amount", jn amt), ("by", jn b),
      ("channel", jnat ch), ("kind", .str "damage-applied"), ("part", jn p), ("vitality", jn v)]
  | .sideResolved s r => .obj [("kind", .str "side-resolved"), ("result", jnat r), ("side", jnat s)]
  | .ended => .obj [("kind", .str "battle-ended")]

/-! ### Reading the state back -/

def readAction (j : J) : P (Option Action) := do
  match j with
  | .null => return none
  | j =>
    let v ← exact j ["ability", "aim", "instance", "part", "released", "resolve_at", "source_part",
      "started", "target", "via"]
    let [ab, ai, ins, pa, re, ra, sp, st, ta, vi] := v | throw .wrongType
    return some { ability := ← nat ab, aim := ← optNat ai, instance_ := ← nat ins,
                  part := ← optNat pa, released := ← flag re, resolveAt := ← nat ra,
                  sourcePart := ← optNat sp, started := ← nat st, target := ← optNat ta,
                  via := ← optNat vi }

def readPairs (j : J) : P (List (Nat × Nat)) :=
  many j fun p => do
    match ← items p with
    | [a, b] => return (← nat a, ← nat b)
    | _ => throw .wrongType

def readFX (j : J) : P FX := do
  let v ← exact j ["assists", "attackers", "band", "clocks", "dealt", "kills", "known",
    "last_attacker", "last_hit", "part_by", "protecting", "slot", "vitality_start", "wound_by"]
  let [as, at_, ba, cl, de, ki, kn, la, lh, pb, pr, sl, vs, wb] := v | throw .wrongType
  let clocks ← many cl fun k => do
    let w ← exact k ["action", "generation", "part", "phase", "ready_at"]
    let [ac, ge, pa, ph, ra] := w | throw .wrongType
    let phase ← match ← text ph with
      | "idle" => pure Phase.idle | "startup" => pure Phase.startup
      | "active" => pure Phase.active | "recovery" => pure Phase.recovery
      | _ => throw .wrongType
    return ({ part := ← optNat pa, generation := ← nat ge, phase, readyAt := ← nat ra,
              action := ← readAction ac } : Clock)
  let known ← many kn fun k => do
    let w ← exact k ["ability", "clock", "ready_at", "uses", "via"]
    let [ab, cl, ra, us, vi] := w | throw .wrongType
    return ({ ability := ← nat ab, clock := ← optNat cl, readyAt := ← nat ra, uses := ← nat us,
              via := ← optNat vi } : Known)
  let protecting ← match pr with
    | .null => pure none
    | j => do
      match ← items j with
      | [w, u] => pure (some (← nat w, ← nat u))
      | _ => throw .wrongType
  return { known, clocks, band := ← nat ba, slot := ← nat sl, protecting,
           lastAttacker := ← optNat la, attackers := ← many at_ nat, dealt := ← int de,
           kills := ← nat ki, assists := ← nat as, lastHit := ← flag lh,
           vitalityStart := ← int vs, woundBy := ← readPairs wb, partBy := ← readPairs pb }

def readWhat (j : J) : P What := do
  let v ← exact j ["a", "c", "gen", "kind"]
  let [a, c, g, k] := v | throw .wrongType
  let (a, c, g) := (← nat a, ← nat c, ← nat g)
  match ← text k with
  | "script" => return .script a
  | "upkeep" => return .upkeep a
  | "resolve" => return .resolve a c g
  | "finish" => return .finish a c g
  | "ready" => return .ready a c g
  | "work" => return .work a
  | _ => throw .wrongType

/-- A state: the scene it runs under and the fight in it. -/
def readFS (j : J) : P (J × Scene × FS) := do
  let top ← exact j ["actors", "deaths", "friendly", "horizon", "now", "over", "params",
    "pending", "phases", "queue", "schema", "tide", "work"]
  let [ac, de, fr, ho, no, ov, pa, pe, ph, qu, _, ti, wo] := top | throw .wrongType
  let sc ← readScene pa
  let fighters ← many ac fun a => do
    let ms ← members a
    let fxj := ((ms.find? (·.1 == "fx")).map (·.2)).getD .null
    let rest := ms.filter (·.1 != "fx")
    return (← readFighter (.obj rest), ← readFX fxj)
  let fs := fighters.map (·.1)
  let fs := fs.map fun f =>
    { f with side := ((sc.actors.find? (·.id = f.id)).map (·.side)).getD 0 }
  let queue ← many qu fun o => do
    let v ← exact o ["phase", "source", "tick", "what"]
    let [p, s, t, w] := v | throw .wrongType
    return ({ tick := ← nat t, phase := ← nat p, source := ← nat s, seq := 0,
              what := ← readWhat w } : Occ)
  -- the sorted queue stands in for insertion order: ties never decided by it again
  let queue := (queue.zip (List.range queue.length)).map fun (o, i) => { o with seq := i }
  let pending ← match pe with
    | .null => pure none
    | j => do
      match ← items j with
      | [a, c] => pure (some (← nat a, ← nat c))
      | _ => throw .wrongType
  let work ← many wo fun w => do
    match w with
    | .null => return (none : Option Work)
    | w =>
      let v ← exact w ["action", "actor", "clock", "source_generation", "until"]
      let [ac, a, c, sg, un] := v | throw .wrongType
      match ← readAction ac with
      | some act => return some { actor := ← nat a, clock := ← nat c, action := act,
                                  until_ := ← nat un, sourceGeneration := ← nat sg }
      | none => throw .wrongType
  let phases ← many ph fun p => do
    let v ← exact p ["actor", "doctrine", "observers"]
    let [a, d, o] := v | throw .wrongType
    return ((← nat a), (← nat d), (← many o nat))
  let deaths ← many de fun d => do
    match ← items d with
    | [t, b] => return ((← nat t), (← optNat b))
    | _ => throw .wrongType
  let s : FS := { fs, xs := fighters.map (·.2), now := ← nat no, seq := queue.length, queue,
                  pending, work, tide := ← int ti, over := ← flag ov, horizon := ← int ho, deaths,
                  friendly := ← nat fr, phases, evs := [] }
  return (pa, sc, s)

/-! ### The domain -/

def unsupportedA (input : J) (feature : String) : Answer :=
  { input, result := .unsupported feature, events := [], random := [], post := .null }

def initOp (params : J) : P Answer := do
  let J.obj ms := params | throw .wrongType
  match ms.find? (·.1 == "schema") with
  | some (_, .str s) =>
    if s != paramsSchema then return unsupportedA params "schema-version"
    let sc ← readScene params
    if maxParts < sc.fp.pk.body.size then return unsupportedA params "wide-body"
    match admit sc.fp.pk sc.actors with
    | some r => return { input := params, result := .refused r.id, events := [], random := [],
                         post := .null }
    | none =>
      match FS.enter sc.fp sc.actors sc.place sc.script with
      | .error f => return unsupportedA params f
      | .ok s =>
        if s.over then return unsupportedA params "battle-end"
        return { input := params, result := .applied (.obj []), events := [], random := [],
                 post := stateJ params s sc.fp.pk }
  | _ => throw .wrongType

def fsFault (sc : Scene) (s : FS) : Option String :=
  let base : Scenario := { pk := sc.fp.pk, actors := sc.actors, script := [] }
  match stateFault base { fighters := s.fs, horizon := s.horizon } with
  | some c => some c
  | none =>
    if s.queue.any (fun o => o.tick < s.now) then some "queue-in-the-past"
    else if s.pending.any (fun (a, c) => a ≥ s.fs.length || ((s.xs[a]?).any fun x => c ≥ x.clocks.length))
      then some "pending-without-clock"
    else if !(s.xs.length = s.fs.length) then some "body-shape"
    else none

def validateOp (state : J) : P ResultClass := do
  let J.obj ms := state | throw .wrongType
  match ms.find? (·.1 == "schema") with
  | some (_, .str s) =>
    if s != stateSchema then return .unsupported "schema-version"
    let (_, sc, fs) ← readFS state
    match fsFault sc fs with
    | none => return .applied (.obj [])
    | some c => return .refused c
  | _ => throw .wrongType

def stepOp (pre input : J) (_supply : List Nat) : P Answer := do
  let J.obj ms := pre | throw .wrongType
  match ms.find? (·.1 == "schema") with
  | some (_, .str s) =>
    if s != stateSchema then return unsupportedA input "schema-version"
    let (params, sc, s) ← readFS pre
    let fp := sc.fp
    let finish (s : FS) (res : ResultClass := .applied (.obj [])) : Answer :=
      { input, result := res, events := s.evs.map fevJ, random := [],
        post := stateJ params { s with evs := [] } fp.pk }
    let refuse (c : String) : Answer :=
      { input, result := .refused c, events := [], random := [], post := pre }
    let J.obj [(name, args)] := input | throw .wrongType
    match name with
    | "advance" =>
      let a ← exact args ["to"]
      let [t] := a | throw .wrongType
      let to ← int t
      if to < 0 then throw .outOfRange
      if to < s.horizon then return refuse "time-regression"
      if s.pending.isSome then return refuse "decision-pending"
      let s' := { s with horizon := to }
      if s.over then return finish s' .ended
      match s'.pump fp sc.script to.toNat 100000 with
      | .error f => return unsupportedA input f
      | .ok r => return finish r (if r.over then .ended else .applied (.obj []))
    | "submit" =>
      let a ← exact args ["ability", "actor", "aim", "generation", "instance", "part", "target"]
      let [ab, ac, ai, ge, ins, pa, ta] := a | throw .wrongType
      let sub : Submit := { actor := ← nat ac, instance_ := ← nat ins, generation := ← nat ge,
                            ability := ← nat ab, target := ← int ta, part := ← int pa,
                            aim := ← int ai }
      match s.submit fp sub with
      | .error c =>
        if c.startsWith "!" then return unsupportedA input (c.drop 1).toString else return refuse c
      | .ok r => return finish r
    | "destroy" | "medical-death" =>
      let keys := if name == "destroy" then ["actor", "part"] else ["actor"]
      let a ← exact args keys
      let (actor, part) ← match a with
        | [ja, jp] => do pure ((← nat ja), (← nat jp))
        | [ja] => do pure ((← nat ja), 0)
        | _ => throw .wrongType
      let tick := (max s.horizon 0).toNat
      let next := if s.pending.isSome then some s.now else peekTick s.queue
      if s.over || tick < s.now || next.any (· < tick) then return refuse "outside-frontier"
      match s.indexOfId actor with
      | none => return refuse "unknown-actor"
      | some i =>
        if name == "destroy" && fp.pk.body.size ≤ part then return refuse "unknown-part"
        let s := { s with now := tick }
        let s :=
          if name == "destroy" then (s.fSetCondition fp i none part .gone).fSettle fp
          else (s.modFX i fun x => { x with lastAttacker := none }).fDie fp i
        return finish (s.checkEnd fp)
    | _ => throw .unknownOp
  | _ => throw .wrongType

def domain : Domain :=
  { name := "battle-fight", init := initOp, validate := validateOp, step := stepOp }

end Aincrad.Oracle.Ops.BattleFight
