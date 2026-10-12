import Aincrad.Oracle.Registry
import Aincrad.World.Check

/-!
The oracle side of the `world` domain: JSON codecs around the model in `Aincrad/World`.
The projection is lossless for the model (every field the model reads is in it) and
canonical (keys ascending). The oracle never calls production.
-/

namespace Aincrad.Oracle.Ops.WorldOps

open Aincrad.World (World Rules ItemOwner Status Duty Phase Lot Obligation Act Turn Failure)

private def paramsSchema := "world.params/1"
private def stateSchema := "world/1"

/-! ### Reading -/

private def field (ms : List (String × J)) (k : String) : P J :=
  match ms.find? (·.1 == k) with
  | some (_, v) => pure v
  | none => throw .missingKey

private def obj (j : J) : P (List (String × J)) :=
  match j with
  | .obj ms => pure ms
  | _ => throw .wrongType

private def arr (j : J) : P (List J) :=
  match j with
  | .arr xs => pure xs
  | _ => throw .wrongType

/-- A bare JSON number, non-negative. -/
private def nat (j : J) : P Nat :=
  match j with
  | .num d =>
    match d.toNat? with
    | some n => pure n
    | none => throw .outOfRange
  | _ => throw .wrongType

private def optNat (j : J) : P (Option Nat) :=
  match j with
  | .null => pure none
  | other => do return some (← nat other)

/-- An unsigned amount as an exact decimal string. -/
private def amount (j : J) : P Nat :=
  match j with
  | .str s =>
    let cs := s.toList
    let ok :=
      match cs with
      | ['0'] => true
      | c :: rest => ('1' ≤ c && c ≤ '9') && rest.all Char.isDigit
      | [] => false
    if ok then
      match s.toNat? with
      | some n => pure n
      | none => throw .malformedNumber
    else throw .malformedNumber
  | _ => throw .wrongType

private def bool (j : J) : P Bool :=
  match j with
  | .bool b => pure b
  | _ => throw .wrongType

private def str (j : J) : P String :=
  match j with
  | .str s => pure s
  | _ => throw .wrongType

private def ownerOf (j : J) : P ItemOwner := do
  match j with
  | .str "destroyed" => pure .destroyed
  | .obj [(k, v)] =>
    let n ← nat v
    match k with
    | "group" => pure (.group n)
    | "player" => pure (.player n)
    | "location" => pure (.location n)
    | "dwelling" => pure (.dwelling n)
    | _ => throw .unknownKey
  | _ => throw .wrongType

private def phaseOf (s : String) : P Phase :=
  match s with
  | "proposed" => pure .proposed
  | "refused" => pure .refused
  | "expired" => pure .expired
  | "open" => pure .open_
  | "closed" => pure .closed
  | _ => throw .outOfRange

private def statusOf (s : String) : P Status :=
  match s with
  | "pending" => pure .pending
  | "met" => pure .met
  | "broken" => pure (.broken 0)
  | "withdrawn" => pure .withdrawn
  | "void" => pure .void
  | _ => throw .outOfRange

/-- `membership:<g>` or `other`. -/
private def dutyOf (s : String) : P Duty :=
  if s == "other" then pure .other
  else
    match s.dropPrefix? "membership:" with
    | some rest =>
      match rest.toString.toNat? with
      | some g => pure (.membership g)
      | none => throw .outOfRange
    | none => throw .outOfRange

private structure PlayerRow where
  alive : Bool
  armor : List (Option Nat)
  carried : List Nat
  episode : Option (Nat × Nat)
  member : Option (Nat × Nat)
  place : Nat
  wakeGen : Nat
  wallet : Nat
  weapon : Option Nat

private structure BandRow where
  address : Nat
  dissolved : Bool
  leader : Option Nat
  members : List Nat
  purse : Nat
  store : List Lot

private structure ItemRow where
  kind : Nat
  cls : String
  owner : ItemOwner

private structure CommitRow where
  phase : Phase
  obligations : List Obligation

private def playerRow (j : J) : P PlayerRow := do
  let ms ← obj j
  keysExact ms ["alive", "armor", "carried", "episode", "id", "member", "place", "wake_gen", "wallet", "weapon"]
  let episode ← (match ← field ms "episode" with
    | .null => pure none
    | e => do
      let em ← obj e
      keysExact em ["ends", "id"]
      return some (← nat (← field em "id"), ← nat (← field em "ends")))
  let member ← (match ← field ms "member" with
    | .null => pure none
    | m => do
      let mm ← obj m
      keysExact mm ["band", "promise"]
      return some (← nat (← field mm "band"), ← nat (← field mm "promise")))
  return { alive := ← bool (← field ms "alive")
           armor := ← (arr (← field ms "armor")).bind (·.mapM optNat)
           carried := ← (arr (← field ms "carried")).bind (·.mapM nat)
           episode, member
           place := ← nat (← field ms "place")
           wakeGen := ← nat (← field ms "wake_gen")
           wallet := ← amount (← field ms "wallet")
           weapon := ← optNat (← field ms "weapon") }

private def bandRow (j : J) : P (Option BandRow) := do
  let ms ← obj j
  keysExact ms ["address", "dissolved", "id", "leader", "members", "purse", "store", "store_other"]
  if (← nat (← field ms "store_other")) != 0 then return none
  let lots ← (arr (← field ms "store")).bind (·.mapM fun l => do
    let lm ← obj l
    keysExact lm ["by", "item"]
    return (⟨← nat (← field lm "by"), ← nat (← field lm "item")⟩ : Lot))
  return some { address := ← nat (← field ms "address")
                dissolved := ← bool (← field ms "dissolved")
                leader := ← optNat (← field ms "leader")
                members := ← (arr (← field ms "members")).bind (·.mapM nat)
                purse := ← amount (← field ms "purse")
                store := lots }

private def itemRow (j : J) : P ItemRow := do
  let ms ← obj j
  keysExact ms ["class", "id", "kind", "owner"]
  return { kind := ← nat (← field ms "kind"), cls := ← str (← field ms "class")
           owner := ← ownerOf (← field ms "owner") }

private def commitRow (j : J) : P CommitRow := do
  let ms ← obj j
  keysExact ms ["id", "obligations", "phase"]
  let obs ← (arr (← field ms "obligations")).bind (·.mapM fun o => do
    let om ← obj o
    keysExact om ["duty", "status", "who"]
    return (⟨← nat (← field om "who"), ← dutyOf (← str (← field om "duty")),
             ← statusOf (← str (← field om "status"))⟩ : Obligation))
  return { phase := ← phaseOf (← str (← field ms "phase")), obligations := obs }

/-- The class of an item kind, read from the items that carry it. -/
private def classOf (items : List ItemRow) (k : Nat) : Option String :=
  (items.find? (·.kind == k)).map (·.cls)

private def rulesOf (j : J) (items : List ItemRow) : P (Rules × Nat × Nat × Nat) := do
  let ms ← obj j
  keysExact ms ["capacity", "episode_cap", "max_acts", "max_carried", "max_store", "n_dwellings",
    "n_locations", "slots", "start", "wait_max", "wait_min"]
  let r : Rules :=
    { capacity := ← nat (← field ms "capacity")
      maxCarried := ← nat (← field ms "max_carried")
      maxActs := ← nat (← field ms "max_acts")
      maxStore := ← nat (← field ms "max_store")
      slots := ← nat (← field ms "slots")
      isWeapon := fun k => classOf items k == some "weapon"
      armorSlot := fun k =>
        match classOf items k with
        | some c =>
          match c.dropPrefix? "armor:" with
          | some rest => rest.toString.toNat?
          | none => none
        | none => none
      waitMin := ← nat (← field ms "wait_min")
      waitMax := ← nat (← field ms "wait_max")
      episodeCap := ← nat (← field ms "episode_cap") }
  return (r, ← nat (← field ms "n_locations"), ← nat (← field ms "n_dwellings"), ← nat (← field ms "start"))

/-- A world from its projection; `none` means the projection holds goods the model
does not state (an unsupported feature). -/
private def decodeWorld (j : J) : P (Option World) := do
  let ms ← obj j
  keysExact ms ["bands", "commitments", "items", "money", "next_episode", "players", "rules",
    "schema", "time"]
  let players ← (arr (← field ms "players")).bind (·.mapM playerRow)
  let bandsM ← (arr (← field ms "bands")).bind (·.mapM bandRow)
  if bandsM.any (·.isNone) then return none
  let bands := bandsM.filterMap id
  let items ← (arr (← field ms "items")).bind (·.mapM itemRow)
  let commits ← (arr (← field ms "commitments")).bind (·.mapM commitRow)
  let (rules, nLoc, nDw, _) ← rulesOf (← field ms "rules") items
  let money ← obj (← field ms "money")
  keysExact money ["bounties", "initial", "sinks", "sources"]
  let pa := players.toArray
  let ba := bands.toArray
  let ia := items.toArray
  let ca := commits.toArray
  let dP : PlayerRow := { alive := true, armor := [], carried := [], episode := none, member := none,
                          place := 0, wakeGen := 0, wallet := 0, weapon := none }
  let dB : BandRow := { address := 0, dissolved := false, leader := none, members := [], purse := 0, store := [] }
  let dI : ItemRow := { kind := 0, cls := "other", owner := .destroyed }
  let dC : CommitRow := { phase := .closed, obligations := [] }
  return some
    { rules
      nPlayers := players.length, nGroups := bands.length, nItems := items.length
      nLocations := nLoc, nDwellings := nDw, nCommitments := commits.length
      time := ← nat (← field ms "time"), nextEpisode := ← nat (← field ms "next_episode")
      alive := fun p => (pa.getD p dP).alive
      wallet := fun p => (pa.getD p dP).wallet
      place := fun p => (pa.getD p dP).place
      weapon := fun p => (pa.getD p dP).weapon
      armor := fun p s => ((pa.getD p dP).armor.getD s none)
      carried := fun p => (pa.getD p dP).carried
      member := fun p => ((pa.getD p dP).member).map (·.1)
      memberPromise := fun p => ((pa.getD p dP).member).map (·.2)
      episode := fun p => (pa.getD p dP).episode
      wakeGen := fun p => (pa.getD p dP).wakeGen
      purse := fun g => (ba.getD g dB).purse
      roster := fun g => (ba.getD g dB).members
      leader := fun g => (ba.getD g dB).leader
      store := fun g => (ba.getD g dB).store
      address := fun g => (ba.getD g dB).address
      dissolved := fun g => (ba.getD g dB).dissolved
      kind := fun i => (ia.getD i dI).kind
      owner := fun i => (ia.getD i dI).owner
      hearth := fun _ => 0
      furnished := fun d => (List.range items.length).filter fun i => (ia.getD i dI).owner == .dwelling d
      phase := fun c => (ca.getD c dC).phase
      obligations := fun c => (ca.getD c dC).obligations
      moneyInitial := ← amount (← field money "initial")
      moneySources := ← amount (← field money "sources")
      moneySinks := ← amount (← field money "sinks")
      bounties := ← amount (← field money "bounties") }

/-! ### Writing -/

private def jn (n : Nat) : J := .num (toString n)
private def js (n : Nat) : J := .str (toString n)
private def jo (o : Option Nat) : J := match o with | some n => jn n | none => .null

private def ownerJ : ItemOwner → J
  | .group g => .obj [("group", jn g)]
  | .player p => .obj [("player", jn p)]
  | .location l => .obj [("location", jn l)]
  | .dwelling d => .obj [("dwelling", jn d)]
  | .destroyed => .str "destroyed"

private def phaseJ : Phase → String
  | .proposed => "proposed" | .refused => "refused" | .expired => "expired"
  | .open_ => "open" | .closed => "closed"

private def statusJ : Status → String
  | .pending => "pending" | .met => "met" | .broken _ => "broken"
  | .withdrawn => "withdrawn" | .void => "void"

private def dutyJ : Duty → String
  | .membership g => "membership:" ++ toString g
  | .other => "other"

private def encodeWorld (w : World) : J :=
  let players := (List.range w.nPlayers).map fun p =>
    J.obj [("alive", .bool (w.alive p)),
      ("armor", .arr ((List.range w.rules.slots).map fun s => jo (w.armor p s))),
      ("carried", .arr ((w.carried p).map jn)),
      ("episode", match w.episode p with
        | some (id, ends) => .obj [("ends", jn ends), ("id", jn id)]
        | none => .null),
      ("id", jn p),
      ("member", match w.member p, w.memberPromise p with
        | some g, some c => .obj [("band", jn g), ("promise", jn c)]
        | _, _ => .null),
      ("place", jn (w.place p)), ("wake_gen", jn (w.wakeGen p)),
      ("wallet", js (w.wallet p)), ("weapon", jo (w.weapon p))]
  let bands := (List.range w.nGroups).map fun g =>
    J.obj [("address", jn (w.address g)), ("dissolved", .bool (w.dissolved g)), ("id", jn g),
      ("leader", jo (w.leader g)), ("members", .arr ((w.roster g).map jn)),
      ("purse", js (w.purse g)),
      ("store", .arr ((w.store g).map fun l => .obj [("by", jn l.by_), ("item", jn l.item)])),
      ("store_other", jn 0)]
  let cls := fun (k : Nat) =>
    if w.rules.isWeapon k = true then "weapon"
    else match w.rules.armorSlot k with
      | some s => "armor:" ++ toString s
      | none => "other"
  let items := (List.range w.nItems).map fun i =>
    J.obj [("class", .str (cls (w.kind i))), ("id", jn i), ("kind", jn (w.kind i)),
      ("owner", ownerJ (w.owner i))]
  let commits := (List.range w.nCommitments).map fun c =>
    J.obj [("id", jn c),
      ("obligations", .arr ((w.obligations c).map fun o =>
        .obj [("duty", .str (dutyJ o.duty)), ("status", .str (statusJ o.status)), ("who", jn o.who)])),
      ("phase", .str (phaseJ (w.phase c)))]
  .obj [("bands", .arr bands), ("commitments", .arr commits), ("items", .arr items),
    ("money", .obj [("bounties", js w.bounties), ("initial", js w.moneyInitial),
      ("sinks", js w.moneySinks), ("sources", js w.moneySources)]),
    ("next_episode", jn w.nextEpisode), ("players", .arr players),
    ("rules", .obj [("capacity", jn w.rules.capacity), ("episode_cap", jn w.rules.episodeCap),
      ("max_acts", jn w.rules.maxActs), ("max_carried", jn w.rules.maxCarried),
      ("max_store", jn w.rules.maxStore), ("n_dwellings", jn w.nDwellings),
      ("n_locations", jn w.nLocations), ("slots", jn w.rules.slots), ("start", jn 0),
      ("wait_max", jn w.rules.waitMax), ("wait_min", jn w.rules.waitMin)]),
    ("schema", .str stateSchema), ("time", jn w.time)]


/-! ### Operations -/

private def unsupportedAnswer (input : J) (feature : String) : Answer :=
  { input, result := .unsupported feature, events := [], random := [], post := .null }

/-- Player rows of a small-world recipe, the arrival kit and the bands, as a world. -/
private def initOp (params : J) : P Answer := do
  let ms ← obj params
  match ms.find? (·.1 == "schema") with
  | some (_, .str sch) =>
    if sch != paramsSchema then return unsupportedAnswer params "schema-version"
    keysExact ms ["bands", "items", "players", "rules", "schema"]
    let playerRows ← arr (← field ms "players")
    if playerRows.length < 2 ∨ 8 < playerRows.length then
      return unsupportedAnswer params "population-size"
    let itemRows ← arr (← field ms "items")
    let kit ← itemRows.mapM fun r => do
      let rm ← obj r
      keysExact rm ["class", "kind", "owner"]
      return (← str (← field rm "class"), ← nat (← field rm "kind"), ← nat (← field rm "owner"))
    let rulesJ ← field ms "rules"
    let rm ← obj rulesJ
    keysExact rm ["capacity", "episode_cap", "max_acts", "max_carried", "max_store", "n_dwellings",
      "n_locations", "slots", "start", "wait_max", "wait_min"]
    let start ← nat (← field rm "start")
    let nLoc ← nat (← field rm "n_locations")
    let nDw ← nat (← field rm "n_dwellings")
    let itemsAsRows : List ItemRow := kit.map fun (c, k, o) => { kind := k, cls := c, owner := .player o }
    let (rules, _, _, _) ← rulesOf rulesJ itemsAsRows
    let rows ← playerRows.mapM fun r => do
      let pm ← obj r
      keysExact pm ["wallet", "weapon"]
      return (← amount (← field pm "wallet"), ← optNat (← field pm "weapon"))
    let bandRows ← (arr (← field ms "bands")).bind (·.mapM fun r => do
      let bm ← obj r
      keysExact bm ["leader", "members", "purse"]
      let leader ← nat (← field bm "leader")
      let who ← (arr (← field bm "members")).bind (·.mapM nat)
      return (leader, who.mergeSort (· ≤ ·), ← amount (← field bm "purse")))
    let pa := rows.toArray
    let ia := itemsAsRows.toArray
    let ba := bandRows.toArray
    let dP : Nat × Option Nat := (0, none)
    let dB : Nat × List Nat × Nat := (0, [], 0)
    let dI : ItemRow := { kind := 0, cls := "other", owner := .destroyed }
    let ownedBy := fun (p : Nat) => (List.range ia.size).filter fun i => (ia.getD i dI).owner == .player p
    let bandOf := fun (p : Nat) => ((List.range ba.size).filter fun g => p ∈ ((ba.getD g (0, [], 0)).2.1)).getLast?
    let nP := rows.length
    let initial := (rows.map (·.1)).foldl (· + ·) 0 + (bandRows.map (·.2.2)).foldl (· + ·) 0
    let w : World :=
      { rules
        nPlayers := nP, nGroups := bandRows.length, nItems := itemsAsRows.length
        nLocations := nLoc, nDwellings := nDw, nCommitments := bandRows.length
        time := 0, nextEpisode := 0
        alive := fun _ => true
        wallet := fun p => (pa.getD p dP).1
        place := fun _ => start
        weapon := fun p => (pa.getD p dP).2
        armor := fun _ _ => none
        carried := ownedBy
        member := bandOf
        memberPromise := bandOf
        episode := fun _ => none
        wakeGen := fun _ => 0
        purse := fun g => (ba.getD g dB).2.2
        roster := fun g => (ba.getD g dB).2.1
        leader := fun g => if g < ba.size then some (ba.getD g dB).1 else none
        store := fun _ => []
        address := fun _ => start
        dissolved := fun _ => false
        kind := fun i => (ia.getD i dI).kind
        owner := fun i => (ia.getD i dI).owner
        hearth := fun _ => 0
        furnished := fun _ => []
        phase := fun _ => .open_
        obligations := fun g => ((ba.getD g dB).2.1).map fun p => ⟨p, .membership g, .pending⟩
        moneyInitial := initial, moneySources := 0, moneySinks := 0, bounties := 0 }
    return { input := params, result := .applied (.obj []), events := [], random := [],
             post := encodeWorld w }
  | _ => throw .wrongType

private def validateOp (state : J) : P ResultClass := do
  match ← decodeWorld state with
  | none => return .unsupported "store-goods"
  | some w =>
    match w.violation with
    | none => return .applied (.obj [])
    | some rule => return .refused rule

private def actOf (j : J) : P Act := do
  match j with
  | .obj [(name, args)] =>
    let a ← obj args
    let u32 := fun (j : J) => do
      let n ← amount j
      if n ≤ 4294967295 then pure n else throw .outOfRange
    match name with
    | "give-purse" =>
      keysExact a ["amount"]
      return .givePurse (← u32 (← field a "amount"))
    | "pay-from-purse" =>
      keysExact a ["amount", "to"]
      return .payFromPurse (← nat (← field a "to")) (← u32 (← field a "amount"))
    | "equip" =>
      keysExact a ["item"]
      return .equip (← nat (← field a "item"))
    | "group-stow" =>
      keysExact a ["items"]
      return .groupStow (← (arr (← field a "items")).bind (·.mapM nat))
    | "group-take" =>
      keysExact a ["items"]
      return .groupTake (← (arr (← field a "items")).bind (·.mapM nat))
    | "leave-group" =>
      keysExact a []
      return .leaveGroup
    | _ => throw .unknownOp
  | _ => throw .wrongType

private def stepOp (pre input : J) (_supply : List Nat) : P Answer := do
  let some w ← decodeWorld pre | return unsupportedAnswer input "store-goods"
  let [(name, body)] ← obj input | throw .wrongType
  if name != "turn" then throw .unknownOp
  let t ← obj body
  keysExact t ["actor", "acts", "wait"]
  let acts ← (arr (← field t "acts")).bind (·.mapM actOf)
  let actor ← nat (← field t "actor")
  let wait ← nat (← field t "wait")
  if 65535 < wait then throw .outOfRange
  let out := w.applyTurn { actor, acts, wait }
  let failures := out.failures.map fun (i, f) =>
    J.obj [("index", jn i), ("outcome", .str f.id), ("type", .str "act-failure")]
  let chronicle := out.events.map fun e => J.obj [("name", .str e), ("type", .str "chronicle")]
  let result : ResultClass :=
    match out.action with
    | none => .applied (.obj [])
    | some f => .refused f.id
  return { input, result, events := failures ++ chronicle, random := [], post := encodeWorld out.world }

def domain : Domain :=
  { name := "world", init := initOp, validate := validateOp, step := stepOp }

end Aincrad.Oracle.Ops.WorldOps
