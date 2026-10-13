import Aincrad.Content.Decode
import Aincrad.Content.Pack

/-!
The frozen narration FORMAT16 body reader. Its projection mirrors the serialized Rust
tree, including fields which are metadata rather than prose, and charges the same
Serde entry points and sequence elements as the bounded Rust decoder.
-/

namespace Aincrad.Content.Narration

open Aincrad.Content

abbrev U8 := Fin 256
abbrev U16 := Fin 65536
abbrev U32 := Fin 4294967296

structure KeyId where
  value : U16
  deriving BEq, DecidableEq, Repr

structure ChannelId where
  value : U8
  deriving BEq, DecidableEq, Repr

structure FamilyId where
  value : U8
  deriving BEq, DecidableEq, Repr

structure AbilityId where
  value : U16
  deriving BEq, DecidableEq, Repr

structure TagId where
  value : U16
  deriving BEq, DecidableEq, Repr

structure WoundId where
  value : U8
  deriving BEq, DecidableEq, Repr

structure StatusId where
  value : U16
  deriving BEq, DecidableEq, Repr

structure SpeciesId where
  value : U16
  deriving BEq, DecidableEq, Repr

structure PartId where
  value : U8
  deriving BEq, DecidableEq, Repr

abbrev Deed := Fin 14
abbrev TideBand := Fin 5
abbrev Shape := Fin 7
abbrev NerveBreak := Fin 5
abbrev OpeningKind := Fin 4
abbrev Degree := Fin 4
abbrev Condition := Fin 4
abbrev GuardKind := Fin 2
abbrev Ending := Fin 6
abbrev Qualifier := Fin 7
abbrev Relation := Fin 4
abbrev Role := Fin 4
abbrev Form := Fin 7
abbrev MechanicalClaim := Fin 5
abbrev TermKind := Fin 14

inductive ControlScope where
  | body | part (id : PartId)
  deriving BEq, DecidableEq, Repr

inductive Interruption where
  | sourceLost | targetLost | control (scope : ControlScope) | interrupted
  deriving BEq, DecidableEq, Repr

inductive Cond where
  | deed (value : Deed) | tide (value : TideBand) | turn (value : Bool)
  | shape (value : Shape) | nerveHeld (value : Bool) | nerveBreak (value : NerveBreak)
  | opening (value : OpeningKind) | timely (value : Bool) | channel (value : ChannelId)
  | family (value : FamilyId) | abilityTag (value : TagId) | ability (value : AbilityId)
  | partTag (value : TagId) | degree (value : Degree) | severity (value : U8)
  | wound (value : WoundId) | status (value : StatusId) | stance (value : StatusId)
  | heartening (value : Bool) | unnerving (value : Bool) | mutual (value : Bool)
  | bleeding (value : Bool) | blow (value : Bool) | casualties (value : Bool)
  | ahead (value : Bool) | condition (value : Condition) | guard (value : GuardKind)
  | held (value : Bool) | stopped (value : Bool) | finisher (value : Bool)
  | severed (value : Bool) | made (value : Bool) | knows (value : Bool)
  | person (value : Bool) | participant (value : Bool) | countAtLeast (value : U16)
  | duel (value : Bool) | species (value : SpeciesId) | desperate (value : Bool)
  | killed (value : Bool) | dropped (value : Bool) | ending (value : Ending)
  | partWas (value : Condition) | destroyed (value : Bool) | sight (value : Bool)
  | sourceHandsAtLeast (value : U8) | sourceKnown (value : Bool)
  | anatomyChange (value : Bool) | interruption (reason : Interruption)
  | itemWeapon (value : Bool)
  deriving BEq, DecidableEq, Repr

inductive Hole where
  | person (role : Role) (form : Form)
  | other (kind : Fin 50)
  deriving BEq, DecidableEq, Repr

inductive Piece where
  | text (value : String)
  | hole (value : Hole)
  deriving BEq, DecidableEq, Repr

structure Template where
  pieces : List Piece
  deriving BEq, DecidableEq, Repr

structure Phrase where
  key : KeyId
  when : List Cond
  texts : List Template
  claims : List MechanicalClaim
  deriving BEq, DecidableEq, Repr

structure VerbTable where
  name : String
  families : List FamilyId
  channels : List ChannelId
  abilities : List AbilityId
  tiers : Vector (List String) 4
  finishers : List String
  claims : List MechanicalClaim
  deriving BEq, DecidableEq, Repr

structure Term where
  note : Option String
  claims : List MechanicalClaim
  kind : TermKind
  id : U16
  text : String
  known : Option String
  plural : Option String
  deriving BEq, DecidableEq, Repr

inductive RoleSource where
  | eventActor | eventTarget | eventOther | allyOf (role : U8) | enemyOf (role : U8)
  | winningSide | losingSide | openingAdvantage
  deriving BEq, DecidableEq, Repr

inductive Require where
  | firstOfKind | sameSide (a b : U8) | differentSide (a b : U8) | distinct (a b : U8)
  | desperate (role : U8) | lastStanding (role : U8) | outnumbered (role : U8)
  | outOfFight (role : U8) | sideWon (role : U8) | sideLost (role : U8)
  | wasEndangered (role : U8) | survived (role : U8) | fell (role : U8)
  | degree (low high : Degree) | trailed (a b bands : U8) | knew (role : U8)
  | tagged (role : U8) (tag : TagId) | surprised (role : U8) | hadDrop (role : U8)
  | neverRecovered (role : U8) | firstStrike (role : U8) | sustainedTurn (role : U8)
  | largestLift (a b : U8) | heartenedBlow (role : U8) | wasExultant (role : U8)
  | corneredReturned (role : U8) | coveredToEnd (a b : U8) | switchFinish (timely : Bool)
  | nerveFirst (role : U8) | turnsAtLeast (turns : U16) | shape (value : Shape)
  deriving BEq, DecidableEq, Repr

structure Pattern where
  kind : U8
  qualifier : Option Qualifier
  tagged : Option TagId
  deriving BEq, DecidableEq, Repr

structure CastRole where
  name : String
  source : RoleSource
  deriving BEq, DecidableEq, Repr

structure Temporal where
  relation : Relation
  ticks : Option U32
  pattern : Pattern
  onRole : Option U8
  byRole : Option U8
  count : U16
  sameTechnique : Bool
  deriving BEq, DecidableEq, Repr

structure Storylet where
  name : String
  kind : Fin 1
  anchor : Pattern
  roles : List CastRole
  requires : List Require
  temporal : List Temporal
  weight : Int
  present : KeyId
  supersedes : List U16
  deriving BEq, DecidableEq, Repr

structure Ranks where
  basic : Option TagId
  skill : Option TagId
  heavy : Option TagId
  ultimate : Option TagId
  deriving BEq, DecidableEq, Repr

structure Source where
  name : String
  fingerprint : Vector UInt8 32
  deriving BEq, DecidableEq

structure Pack where
  name : String
  sources : List Source
  battle : Vector UInt8 32
  lineThreshold : Int
  promoteThreshold : Int
  weights : List Int
  keys : List String
  phrases : List Phrase
  verbs : List VerbTable
  terms : List Term
  storylets : List Storylet
  ranks : Ranks
  deriving BEq, DecidableEq

inductive ReadError where
  | unsupportedFormat (observed : Nat)
  | decode
  | trailing (remaining : Nat)
  | limit (kind : Decode.LimitKind) (maximum : Nat)
  | invalidBudget
  deriving BEq, DecidableEq, Repr

structure View where
  pack : Pack
  budget : Decode.St
  deriving BEq, DecidableEq

private structure Cursor where
  bytes : ByteArray
  position : Nat
  limits : Decode.Limits
  budget : Decode.St

private abbrev Parser (α : Type) := StateT Cursor (Except ReadError) α

private def maximumFor (limits : Decode.Limits) : Decode.LimitKind → Nat
  | .containerItems => limits.container
  | .totalItems => limits.total
  | .stringBytes => limits.strings
  | .depth => limits.depth

private def charge (event : Decode.Ev) : Parser Unit := do
  let state ← get
  match Decode.step state.limits state.budget event with
  | .ok budget => set { state with budget }
  | .error kind => throw (.limit kind (maximumFor state.limits kind))

private def withCall (parser : Parser α) : Parser α := do
  charge .enter
  let value ← parser
  charge .leave
  pure value

private def withContainer (parser : Parser α) : Parser α := withCall do
  charge .open_
  let value ← parser
  charge .close
  pure value

private def rawByte : Parser Nat := do
  let state ← get
  if state.position ≥ state.bytes.size then throw .decode
  let value := (state.bytes.get! state.position).toNat
  set { state with position := state.position + 1 }
  pure value

private def rawVarint (bits : Nat) : Parser Nat := do
  let state ← get
  match Pack.varint state.bytes state.position bits with
  | none => throw .decode
  | some (value, next) =>
    set { state with position := next }
    pure value

private def u8 : Parser U8 := withCall do
  let value ← rawByte
  pure (Fin.ofNat 256 value)
private def u16 : Parser U16 := withCall do
  let value ← rawVarint 16
  pure (Fin.ofNat 65536 value)
private def u32 : Parser U32 := withCall do
  let value ← rawVarint 32
  pure (Fin.ofNat 4294967296 value)
-- Battle IDs are serde-transparent and therefore delegate straight to their integer.
private def channelId : Parser ChannelId := do pure ⟨← u8⟩
private def familyId : Parser FamilyId := do pure ⟨← u8⟩
private def abilityId : Parser AbilityId := do pure ⟨← u16⟩
private def tagId : Parser TagId := do pure ⟨← u16⟩
private def woundId : Parser WoundId := do pure ⟨← u8⟩
private def statusId : Parser StatusId := do pure ⟨← u16⟩
private def speciesId : Parser SpeciesId := do pure ⟨← u16⟩
private def partId : Parser PartId := do pure ⟨← u8⟩
-- KeyId is a newtype struct without serde-transparent, so it adds a call around u16.
private def keyId : Parser KeyId := withCall do pure ⟨← u16⟩

private def signed32 : Parser Int := withCall do
  let encoded ← rawVarint 32
  if encoded % 2 == 0 then pure (Int.ofNat (encoded / 2))
  else pure (-(Int.ofNat (encoded / 2)) - 1)

private def boolean : Parser Bool := withCall do
  match ← rawByte with
  | 0 => pure false
  | 1 => pure true
  | _ => throw .decode

private def text : Parser String := withCall do
  let state ← get
  match Pack.string state.bytes state.position with
  | none => throw .decode
  | some (length, start, next) =>
    let some value := String.fromUTF8? (state.bytes.extract start next) | throw .decode
    set { state with position := next }
    charge (.bytes length)
    pure value

private def option (value : Parser α) : Parser (Option α) := withCall do
  match ← rawByte with
  | 0 => pure none
  | 1 => return some (← value)
  | _ => throw .decode

private def field (value : Parser α) : Parser α := do
  charge .item
  value

-- A tuple enum payload exposes a sequence of fields but does not make another Serde call.
private def tuple2 (first : Parser α) (second : Parser β) : Parser (α × β) := do
  charge .open_
  let left ← field first
  let right ← field second
  charge .close
  pure (left, right)

private def tuple3 (first : Parser α) (second : Parser β) (third : Parser γ) :
    Parser (α × β × γ) := do
  charge .open_
  let left ← field first
  let middle ← field second
  let right ← field third
  charge .close
  pure (left, middle, right)

private partial def readElements (element : Parser α) : Nat → List α → Parser (List α)
  | 0, values => pure values.reverse
  | remaining + 1, values => do
    charge .item
    let value ← element
    readElements element remaining (value :: values)

private def vector (element : Parser α) : Parser (List α) := withCall do
  let count ← rawVarint 64
  charge .open_
  let values ← readElements element count []
  charge .close
  pure values

-- Postcard reads the raw discriminant before Serde enters the identifier visitor.
private def enumTag : Parser Nat := do
  let tag ← rawVarint 32
  withCall (pure tag)

private def closedEnum (size : Nat) : Parser (Fin size) := withCall do
  let tag ← enumTag
  if h : tag < size then pure ⟨tag, h⟩ else throw .decode

private def enumPayload (size : Nat) (payload : Nat → Parser α) : Parser α := withCall do
  let tag ← enumTag
  if tag < size then payload tag else throw .decode

private def readControlScope : Parser ControlScope := enumPayload 2 fun tag => do
  if tag == 0 then pure .body
  else if tag == 1 then return .part (← partId)
  else throw .decode

private def readInterruption : Parser Interruption := enumPayload 4 fun tag => do
  match tag with
  | 0 => pure .sourceLost
  | 1 => pure .targetLost
  | 2 => return .control (← readControlScope)
  | 3 => pure .interrupted
  | _ => throw .decode

private def fixedBytes : (count : Nat) → Parser (Vector UInt8 count)
  | 0 => pure ⟨#[], rfl⟩
  | n + 1 => do
    charge .item
    let byte ← u8
    let rest ← fixedBytes n
    pure ⟨#[byte.val.toUInt8] ++ rest.toArray, by simp [rest.size_toArray]; omega⟩

private def digest32 : Parser (Vector UInt8 32) := withContainer (fixedBytes 32)

private def source : Parser Source := withContainer do
  let name ← field text
  let fingerprint ← field digest32
  pure { name, fingerprint }

private def readCond : Parser Cond := enumPayload 50 fun tag => do
  match tag with
  | 0 => return .deed (← closedEnum 14)
  | 1 => return .tide (← closedEnum 5)
  | 2 => return .turn (← boolean)
  | 3 => return .shape (← closedEnum 7)
  | 4 => return .nerveHeld (← boolean)
  | 5 => return .nerveBreak (← closedEnum 5)
  | 6 => return .opening (← closedEnum 4)
  | 7 => return .timely (← boolean)
  | 8 => return .channel (← channelId)
  | 9 => return .family (← familyId)
  | 10 => return .abilityTag (← tagId)
  | 11 => return .ability (← abilityId)
  | 12 => return .partTag (← tagId)
  | 13 => return .degree (← closedEnum 4)
  | 14 => return .severity (← u8)
  | 15 => return .wound (← woundId)
  | 16 => return .status (← statusId)
  | 17 => return .stance (← statusId)
  | 18 => return .heartening (← boolean)
  | 19 => return .unnerving (← boolean)
  | 20 => return .mutual (← boolean)
  | 21 => return .bleeding (← boolean)
  | 22 => return .blow (← boolean)
  | 23 => return .casualties (← boolean)
  | 24 => return .ahead (← boolean)
  | 25 => return .condition (← closedEnum 4)
  | 26 => return .guard (← closedEnum 2)
  | 27 => return .held (← boolean)
  | 28 => return .stopped (← boolean)
  | 29 => return .finisher (← boolean)
  | 30 => return .severed (← boolean)
  | 31 => return .made (← boolean)
  | 32 => return .knows (← boolean)
  | 33 => return .person (← boolean)
  | 34 => return .participant (← boolean)
  | 35 => return .countAtLeast (← u16)
  | 36 => return .duel (← boolean)
  | 37 => return .species (← speciesId)
  | 38 => return .desperate (← boolean)
  | 39 => return .killed (← boolean)
  | 40 => return .dropped (← boolean)
  | 41 => return .ending (← closedEnum 6)
  | 42 => return .partWas (← closedEnum 4)
  | 43 => return .destroyed (← boolean)
  | 44 => return .sight (← boolean)
  | 45 => return .sourceHandsAtLeast (← u8)
  | 46 => return .sourceKnown (← boolean)
  | 47 => return .anatomyChange (← boolean)
  | 48 => return .interruption (← readInterruption)
  | 49 => return .itemWeapon (← boolean)
  | _ => throw .decode

private def readHole : Parser Hole := enumPayload 51 fun tag => do
  if tag == 0 then
    charge .open_
    charge .item
    let role ← closedEnum 4
    charge .item
    let form ← closedEnum 7
    charge .close
    pure (.person role form)
  else if h : tag - 1 < 50 then
    pure (.other ⟨tag - 1, h⟩)
  else throw .decode

private def readPiece : Parser Piece := enumPayload 2 fun tag => do
  if tag == 0 then return .text (← text)
  else if tag == 1 then return .hole (← readHole)
  else throw .decode

private def template : Parser Template := withContainer do
  let pieces ← field (vector readPiece)
  pure { pieces }

private def claim : Parser MechanicalClaim := closedEnum 5

private def phrase : Parser Phrase := withContainer do
  let key ← field keyId
  let when ← field (vector readCond)
  let texts ← field (vector template)
  let claims ← field (vector claim)
  pure { key, when, texts, claims }

private def tuple4 (element : Parser α) : Parser (Vector α 4) := withContainer do
  charge .item
  let first ← element
  charge .item
  let second ← element
  charge .item
  let third ← element
  charge .item
  let fourth ← element
  pure ⟨#[first, second, third, fourth], rfl⟩

private def verbTable : Parser VerbTable := withContainer do
  let name ← field text
  let families ← field (vector familyId)
  let channels ← field (vector channelId)
  let abilities ← field (vector abilityId)
  let tiers ← field (tuple4 (vector text))
  let finishers ← field (vector text)
  let claims ← field (vector claim)
  pure { name, families, channels, abilities, tiers, finishers, claims }

private def termKind : Parser TermKind := closedEnum 14

private def term : Parser Term := withContainer do
  let note ← field (option text)
  let claims ← field (vector claim)
  let kind ← field termKind
  let id ← field u16
  let textValue ← field text
  let known ← field (option text)
  let plural ← field (option text)
  pure { note, claims, kind, id, text := textValue, known, plural }

private def roleSource : Parser RoleSource := enumPayload 8 fun tag => do
  match tag with
  | 0 => pure .eventActor
  | 1 => pure .eventTarget
  | 2 => pure .eventOther
  | 3 => return .allyOf (← u8)
  | 4 => return .enemyOf (← u8)
  | 5 => pure .winningSide
  | 6 => pure .losingSide
  | 7 => pure .openingAdvantage
  | _ => throw .decode

private def readRequire : Parser Require := enumPayload 31 fun tag => do
  match tag with
  | 0 => pure .firstOfKind
  | 1 => let (a, b) ← tuple2 u8 u8; pure (.sameSide a b)
  | 2 => let (a, b) ← tuple2 u8 u8; pure (.differentSide a b)
  | 3 => let (a, b) ← tuple2 u8 u8; pure (.distinct a b)
  | 4 => return .desperate (← u8)
  | 5 => return .lastStanding (← u8)
  | 6 => return .outnumbered (← u8)
  | 7 => return .outOfFight (← u8)
  | 8 => return .sideWon (← u8)
  | 9 => return .sideLost (← u8)
  | 10 => return .wasEndangered (← u8)
  | 11 => return .survived (← u8)
  | 12 => return .fell (← u8)
  | 13 => let (low, high) ← tuple2 (closedEnum 4) (closedEnum 4); pure (.degree low high)
  | 14 => let (a, b, bands) ← tuple3 u8 u8 u8; pure (.trailed a b bands)
  | 15 => return .knew (← u8)
  | 16 => let (role, tagId) ← tuple2 u8 tagId; pure (.tagged role tagId)
  | 17 => return .surprised (← u8)
  | 18 => return .hadDrop (← u8)
  | 19 => return .neverRecovered (← u8)
  | 20 => return .firstStrike (← u8)
  | 21 => return .sustainedTurn (← u8)
  | 22 => let (a, b) ← tuple2 u8 u8; pure (.largestLift a b)
  | 23 => return .heartenedBlow (← u8)
  | 24 => return .wasExultant (← u8)
  | 25 => return .corneredReturned (← u8)
  | 26 => let (a, b) ← tuple2 u8 u8; pure (.coveredToEnd a b)
  | 27 => return .switchFinish (← boolean)
  | 28 => return .nerveFirst (← u8)
  | 29 => return .turnsAtLeast (← u16)
  | 30 => return .shape (← closedEnum 7)
  | _ => throw .decode

private def pattern : Parser Pattern := withContainer do
  let kind ← field u8
  let qualifier ← field (option (closedEnum 7))
  let tagged ← field (option tagId)
  pure { kind, qualifier, tagged }

private def castRole : Parser CastRole := withContainer do
  let name ← field text
  let source ← field roleSource
  pure { name, source }

private def temporal : Parser Temporal := withContainer do
  let relation ← field (closedEnum 4)
  let ticks ← field (option u32)
  let eventPattern ← field pattern
  let onRole ← field (option u8)
  let byRole ← field (option u8)
  let count ← field u16
  let sameTechnique ← field boolean
  pure { relation, ticks, pattern := eventPattern, onRole, byRole, count, sameTechnique }

private def storylet : Parser Storylet := withContainer do
  let name ← field text
  let kind ← field (closedEnum 1)
  let anchor ← field pattern
  let roles ← field (vector castRole)
  let requires ← field (vector readRequire)
  let temporal ← field (vector temporal)
  let weight ← field signed32
  let present ← field keyId
  let supersedes ← field (vector u16)
  pure { name, kind, anchor, roles, requires, temporal, weight, present, supersedes }

private def ranks : Parser Ranks := withContainer do
  let basic ← field (option tagId)
  let skill ← field (option tagId)
  let heavy ← field (option tagId)
  let ultimate ← field (option tagId)
  pure { basic, skill, heavy, ultimate }

private def packBody : Parser Pack := withContainer do
  let name ← field text
  let sources ← field (vector source)
  let battle ← field digest32
  let lineThreshold ← field signed32
  let promoteThreshold ← field signed32
  let weights ← field (vector signed32)
  let keys ← field (vector text)
  let phrases ← field (vector phrase)
  let verbs ← field (vector verbTable)
  let terms ← field (vector term)
  let storylets ← field (vector storylet)
  let ranks ← field ranks
  let packValue : Aincrad.Content.Narration.Pack := {
    name := name, sources := sources, battle := battle, lineThreshold := lineThreshold,
    promoteThreshold := promoteThreshold, weights := weights, keys := keys,
    phrases := phrases, verbs := verbs, terms := terms, storylets := storylets, ranks := ranks
  }
  pure packValue

private def header (bytes : ByteArray) : Except ReadError Nat := do
  if bytes.size < 8 || bytes.extract 0 4 != "A2BN".toUTF8 then throw .decode
  let format := (bytes.get! 4).toNat + 256 * (bytes.get! 5).toNat +
    65536 * (bytes.get! 6).toNat + 16777216 * (bytes.get! 7).toNat
  if format != 16 then throw (.unsupportedFormat format)
  pure 8

/-- Read one complete FORMAT16 narration pack. A shared budget may already contain item and
string charges; active depth and container counters must be empty between pack roots. -/
def read (bytes : ByteArray) (limits : Decode.Limits) (initial : Decode.St) : Except ReadError View := do
  let bodyStart ← header bytes
  if initial.depth != 0 || !initial.counts.isEmpty || initial.total > limits.total ||
      initial.strings > limits.strings then
    throw .invalidBudget
  let cursor : Cursor := { bytes, position := bodyStart, limits, budget := initial }
  let (value, final) ← packBody.run cursor
  if final.position != bytes.size then throw (.trailing (bytes.size - final.position))
  else if final.budget.depth != 0 || !final.budget.counts.isEmpty then throw .decode
  else pure { pack := value, budget := final.budget }

end Aincrad.Content.Narration
