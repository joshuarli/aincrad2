import Aincrad.Content.Decode
import Aincrad.Content.Pack

/-!
The frozen StoryPack format 9 reader. It traverses the complete typed program
definition and charges the same bounded decode structure as the pack loader. It
does not build or validate a recognition program.
-/

namespace Aincrad.Content.Story

open Aincrad.Content

structure EntityId where
  domain : Nat
  id : Nat
  deriving BEq, DecidableEq, Repr

inductive Value where
  | number (value : Int)
  | bool (value : Bool)
  | entity (value : EntityId)
  | event (value : Nat)
  | fact (values : List Value)
  | group (values : List EntityId)
  deriving BEq, Repr, Inhabited

inductive ValueType where
  | number
  | id (domain : String)
  | fact
  | group (domain : String) (maximum : Nat)
  deriving BEq, DecidableEq, Repr

structure FieldDef where
  name : String
  valueType : ValueType
  optional : Bool
  deriving BEq, DecidableEq, Repr

structure SchemaDef where
  kind : String
  fields : List FieldDef
  caused : Bool
  deriving BEq, DecidableEq, Repr

structure ConstantDef where
  domain : String
  name : String
  id : Nat
  deriving BEq, DecidableEq, Repr

structure TableDef where
  name : String
  values : List Value
  deriving BEq, Repr

inductive LinkKind where
  | because | directlyBecause | after | within
  deriving BEq, DecidableEq, Repr

structure LinkDef where
  kind : LinkKind
  stage : String
  minutes : Nat
  deriving BEq, DecidableEq, Repr

inductive Phase where
  | setup | act | complication | turn | resolution | aftermath | feeling
  deriving BEq, DecidableEq, Repr

structure BindDef where
  field : String
  variables : List String
  whole : Bool
  deriving BEq, DecidableEq, Repr

structure PairDef where
  fields : String × String
  variables : String × String
  deriving BEq, DecidableEq, Repr

structure StageDef where
  name : String
  kinds : List String
  binds : List BindDef
  filters : List String
  links : List LinkDef
  phase : Option Phase
  optional : Bool
  many : Bool
  pairs : List PairDef
  unordered : Bool
  horizonMinutes : Option Nat
  deriving BEq, DecidableEq, Repr

structure NegativeDef where
  stage : StageDef
  between : String × String
  deriving BEq, DecidableEq, Repr

structure TallyDef where
  per : List String
  distinct : Option String
  atLeast : Nat
  spanMinutes : Option Nat
  deriving BEq, DecidableEq, Repr

structure CastDef where
  varName : String
  asDomain : Option String
  deriving BEq, DecidableEq, Repr

structure ToldDef where
  castVariables : List String
  text : String
  many : Option String
  deriving BEq, DecidableEq, Repr

inductive Chapter where
  | company | work | consequences | reach | nerve
  deriving BEq, DecidableEq, Repr

structure HistoryDef where
  chapter : Chapter
  text : String
  deriving BEq, DecidableEq, Repr

inductive Form where
  | episode | habit | moment
  deriving BEq, DecidableEq, Repr

structure RoleDef where
  name : String
  varName : String
  optional : Bool
  many : Option Nat
  deriving BEq, DecidableEq, Repr

inductive WhyKind where
  | motive | precedent | circumstance
  deriving BEq, DecidableEq, Repr

structure WhyDef where
  kind : WhyKind
  source : Option String
  text : String
  deriving BEq, DecidableEq, Repr

structure BeatDef where
  stage : String
  text : String
  deriving BEq, DecidableEq, Repr

inductive OutcomeWhen where
  | stage (name : String) | lapsed | open_
  deriving BEq, DecidableEq, Repr

structure OutcomeDef where
  when : OutcomeWhen
  text : String
  deriving BEq, DecidableEq, Repr

structure EpisodeDef where
  title : String
  lead : String
  dek : Option String
  beats : List BeatDef
  feels : List BeatDef
  whys : List WhyDef
  whyGap : Option String
  outcomes : List OutcomeDef
  deriving BEq, DecidableEq, Repr

structure Glue where
  sameDay : String
  oneDay : String
  days : String
  dayAfter : String
  daysAfter : String
  more : String
  separator : String
  lastSeparator : String
  dayParts : List (Nat × String)
  alsoThisStretch : String
  deriving BEq, DecidableEq, Repr

structure PatternDef where
  name : String
  stages : List StageDef
  negatives : List NegativeDef
  tally : Option TallyDef
  cast : List CastDef
  weight : Nat
  cooldownMinutes : Nat
  required : Bool
  told : List ToldDef
  history : List HistoryDef
  form : Option Form
  family : Option String
  stakes : Nat
  roles : List RoleDef
  identity : List String
  episodeGapMinutes : Option Nat
  episode : Option EpisodeDef
  deriving BEq, DecidableEq, Repr

structure ProgramDef where
  domains : List String
  constants : List ConstantDef
  schemas : List SchemaDef
  tables : List TableDef
  patterns : List PatternDef
  glue : Glue
  deriving BEq, Repr

structure View where
  worldFingerprint : ByteArray
  definition : ProgramDef
  budget : Decode.St

inductive ReadError where
  | unsupportedFormat (observed : Nat)
  | decode
  | trailing (remaining : Nat)
  | limit (kind : Decode.LimitKind) (maximum : Nat)
  | invalidBudget
  deriving BEq, DecidableEq, Repr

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

private def u8 : Parser Nat := withCall rawByte
private def u16 : Parser Nat := withCall (rawVarint 16)
private def u32 : Parser Nat := withCall (rawVarint 32)
private def transparentU16 : Parser Nat := withCall u16
private def transparentU32 : Parser Nat := withCall u32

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

private def optionText : Parser (Option String) := withCall do
  match ← rawByte with
  | 0 => pure none
  | 1 => return some (← text)
  | _ => throw .decode

private def optionU8 : Parser (Option Nat) := withCall do
  match ← rawByte with
  | 0 => pure none
  | 1 => return some (← u8)
  | _ => throw .decode

private def optionU32 : Parser (Option Nat) := withCall do
  match ← rawByte with
  | 0 => pure none
  | 1 => return some (← u32)
  | _ => throw .decode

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

private def pair (first : Parser α) (second : Parser β) : Parser (α × β) := withContainer do
  charge .item
  let left ← first
  charge .item
  let right ← second
  pure (left, right)

private def zigzag32 (value : Nat) : Int :=
  if value % 2 == 0 then Int.ofNat (value / 2) else -(Int.ofNat (value / 2 + 1))

private def signed32 : Parser Int := withCall do
  return zigzag32 (← rawVarint 32)

private def readEntityId : Parser EntityId := withContainer do
  charge .item
  let domain ← transparentU16
  charge .item
  let id ← u32
  pure { domain, id }

private def readLinkKind : Parser LinkKind := withCall do
  let tag ← rawVarint 32
  let tag ← withCall (pure tag)
  match tag with
  | 0 => pure .because
  | 1 => pure .directlyBecause
  | 2 => pure .after
  | 3 => pure .within
  | _ => throw .decode

private def readPhase : Parser Phase := withCall do
  let tag ← rawVarint 32
  let tag ← withCall (pure tag)
  match tag with
  | 0 => pure .setup
  | 1 => pure .act
  | 2 => pure .complication
  | 3 => pure .turn
  | 4 => pure .resolution
  | 5 => pure .aftermath
  | 6 => pure .feeling
  | _ => throw .decode

private def optionPhase : Parser (Option Phase) := withCall do
  match ← rawByte with
  | 0 => pure none
  | 1 => return some (← readPhase)
  | _ => throw .decode

private def readChapter : Parser Chapter := withCall do
  let tag ← rawVarint 32
  let tag ← withCall (pure tag)
  match tag with
  | 0 => pure .company
  | 1 => pure .work
  | 2 => pure .consequences
  | 3 => pure .reach
  | 4 => pure .nerve
  | _ => throw .decode

private def readForm : Parser Form := withCall do
  let tag ← rawVarint 32
  let tag ← withCall (pure tag)
  match tag with
  | 0 => pure .episode
  | 1 => pure .habit
  | 2 => pure .moment
  | _ => throw .decode

private def optionForm : Parser (Option Form) := withCall do
  match ← rawByte with
  | 0 => pure none
  | 1 => return some (← readForm)
  | _ => throw .decode

private def readWhyKind : Parser WhyKind := withCall do
  let tag ← rawVarint 32
  let tag ← withCall (pure tag)
  match tag with
  | 0 => pure .motive
  | 1 => pure .precedent
  | 2 => pure .circumstance
  | _ => throw .decode

private def readOutcomeWhen : Parser OutcomeWhen := withCall do
  let tag ← rawVarint 32
  let tag ← withCall (pure tag)
  match tag with
  | 0 => return .stage (← text)
  | 1 => pure .lapsed
  | 2 => pure .open_
  | _ => throw .decode

private def readValueType : Parser ValueType := withCall do
  let tag ← rawVarint 32
  let tag ← withCall (pure tag)
  match tag with
  | 0 => pure .number
  | 1 => return .id (← text)
  | 2 => pure .fact
  | 3 => do
    charge .open_
    charge .item
    let domain ← text
    charge .item
    let maximum ← u16
    charge .close
    pure (.group domain maximum)
  | _ => throw .decode

private partial def readValue : Parser Value := withCall do
  let tag ← rawVarint 32
  let tag ← withCall (pure tag)
  match tag with
  | 0 => return .number (← signed32)
  | 1 => return .bool (← boolean)
  | 2 => return .entity (← readEntityId)
  | 3 => return .event (← transparentU32)
  | 4 => return .fact (← vector readValue)
  | 5 => return .group (← vector readEntityId)
  | _ => throw .decode

private def readFieldDef : Parser FieldDef := withContainer do
  charge .item
  let name ← text
  charge .item
  let valueType ← readValueType
  charge .item
  let optional ← boolean
  pure { name, valueType, optional }

private def readSchemaDef : Parser SchemaDef := withContainer do
  charge .item
  let kind ← text
  charge .item
  let fields ← vector readFieldDef
  charge .item
  let caused ← boolean
  pure { kind, fields, caused }

private def readConstantDef : Parser ConstantDef := withContainer do
  charge .item
  let domain ← text
  charge .item
  let name ← text
  charge .item
  let id ← u32
  pure { domain, name, id }

private def readTableDef : Parser TableDef := withContainer do
  charge .item
  let name ← text
  charge .item
  let values ← vector readValue
  pure { name, values }

private def readLinkDef : Parser LinkDef := withContainer do
  charge .item
  let kind ← readLinkKind
  charge .item
  let stage ← text
  charge .item
  let minutes ← u32
  pure { kind, stage, minutes }

private def readBindDef : Parser BindDef := withContainer do
  charge .item
  let field ← text
  charge .item
  let variables ← vector text
  charge .item
  let whole ← boolean
  pure { field, variables, whole }

private def readPairDef : Parser PairDef := withContainer do
  charge .item
  let fields ← pair text text
  charge .item
  let variables ← pair text text
  pure { fields, variables }

private def readStageDef : Parser StageDef := withContainer do
  charge .item
  let name ← text
  charge .item
  let kinds ← vector text
  charge .item
  let binds ← vector readBindDef
  charge .item
  let filters ← vector text
  charge .item
  let links ← vector readLinkDef
  charge .item
  let phase ← optionPhase
  charge .item
  let optional ← boolean
  charge .item
  let many ← boolean
  charge .item
  let pairs ← vector readPairDef
  charge .item
  let unordered ← boolean
  charge .item
  let horizonMinutes ← optionU32
  pure { name, kinds, binds, filters, links, phase, optional, many, pairs, unordered, horizonMinutes }

private def readNegativeDef : Parser NegativeDef := withContainer do
  charge .item
  let stage ← readStageDef
  charge .item
  let between ← pair text text
  pure { stage, between }

private def readTallyDef : Parser TallyDef := withContainer do
  charge .item
  let per ← vector text
  charge .item
  let distinct ← optionText
  charge .item
  let atLeast ← u32
  charge .item
  let spanMinutes ← optionU32
  pure { per, distinct, atLeast, spanMinutes }

private def readCastDef : Parser CastDef := withContainer do
  charge .item
  let varName ← text
  charge .item
  let asDomain ← optionText
  pure { varName, asDomain }

private def readToldDef : Parser ToldDef := withContainer do
  charge .item
  let castVariables ← vector text
  charge .item
  let text ← text
  charge .item
  let many ← optionText
  pure { castVariables, text, many }

private def readHistoryDef : Parser HistoryDef := withContainer do
  charge .item
  let chapter ← readChapter
  charge .item
  let text ← text
  pure { chapter, text }

private def readRoleDef : Parser RoleDef := withContainer do
  charge .item
  let name ← text
  charge .item
  let varName ← text
  charge .item
  let optional ← boolean
  charge .item
  let many ← optionU8
  pure { name, varName, optional, many }

private def readWhyDef : Parser WhyDef := withContainer do
  charge .item
  let kind ← readWhyKind
  charge .item
  let source ← optionText
  charge .item
  let text ← text
  pure { kind, source, text }

private def readBeatDef : Parser BeatDef := withContainer do
  charge .item
  let stage ← text
  charge .item
  let text ← text
  pure { stage, text }

private def readOutcomeDef : Parser OutcomeDef := withContainer do
  charge .item
  let when ← readOutcomeWhen
  charge .item
  let text ← text
  pure { when, text }

private def readEpisodeDef : Parser EpisodeDef := withContainer do
  charge .item
  let title ← text
  charge .item
  let lead ← text
  charge .item
  let dek ← optionText
  charge .item
  let beats ← vector readBeatDef
  charge .item
  let feels ← vector readBeatDef
  charge .item
  let whys ← vector readWhyDef
  charge .item
  let whyGap ← optionText
  charge .item
  let outcomes ← vector readOutcomeDef
  pure { title, lead, dek, beats, feels, whys, whyGap, outcomes }

private def readGlue : Parser Glue := withContainer do
  charge .item
  let sameDay ← text
  charge .item
  let oneDay ← text
  charge .item
  let days ← text
  charge .item
  let dayAfter ← text
  charge .item
  let daysAfter ← text
  charge .item
  let more ← text
  charge .item
  let separator ← text
  charge .item
  let lastSeparator ← text
  charge .item
  let dayParts ← vector (pair u8 text)
  charge .item
  let alsoThisStretch ← text
  pure { sameDay, oneDay, days, dayAfter, daysAfter, more, separator, lastSeparator, dayParts, alsoThisStretch }

private def readPatternDef : Parser PatternDef := withContainer do
  charge .item
  let name ← text
  charge .item
  let stages ← vector readStageDef
  charge .item
  let negatives ← vector readNegativeDef
  charge .item
  let tally ← withCall do
    match ← rawByte with
    | 0 => pure none
    | 1 => return some (← readTallyDef)
    | _ => throw .decode
  charge .item
  let cast ← vector readCastDef
  charge .item
  let weight ← u16
  charge .item
  let cooldownMinutes ← u32
  charge .item
  let required ← boolean
  charge .item
  let told ← vector readToldDef
  charge .item
  let history ← vector readHistoryDef
  charge .item
  let form ← optionForm
  charge .item
  let family ← optionText
  charge .item
  let stakes ← u16
  charge .item
  let roles ← vector readRoleDef
  charge .item
  let identity ← vector text
  charge .item
  let episodeGapMinutes ← optionU32
  charge .item
  let episode ← withCall do
    match ← rawByte with
    | 0 => pure none
    | 1 => return some (← readEpisodeDef)
    | _ => throw .decode
  pure {
    name := name,
    stages := stages,
    negatives := negatives,
    tally := tally,
    cast := cast,
    weight := weight,
    cooldownMinutes := cooldownMinutes,
    required := required,
    told := told,
    history := history,
    form := form,
    family := family,
    stakes := stakes,
    roles := roles,
    identity := identity,
    episodeGapMinutes := episodeGapMinutes,
    episode := episode
  }

private def readProgramDef : Parser ProgramDef := withContainer do
  charge .item
  let domains ← vector text
  charge .item
  let constants ← vector readConstantDef
  charge .item
  let schemas ← vector readSchemaDef
  charge .item
  let tables ← vector readTableDef
  charge .item
  let patterns ← vector readPatternDef
  charge .item
  let glue ← readGlue
  pure { domains, constants, schemas, tables, patterns, glue }

private def header (bytes : ByteArray) : Except ReadError (ByteArray × Nat) := do
  if bytes.extract 0 4 != (Pack.magic .story).toUTF8 then
    .error .decode
  else
    match Pack.formatOf bytes with
    | none => .error .decode
    | some format =>
      if format != Role.format .story then .error (.unsupportedFormat format)
      else if bytes.size < Pack.headerLen .story then .error .decode
      else .ok (bytes.extract 8 40, Pack.headerLen .story)

/-- Read one complete format-9 pack. Initial item and string totals carry work from
earlier pack bodies; every open container and call must balance between roots. -/
def read (bytes : ByteArray) (limits : Decode.Limits) (initial : Decode.St) : Except ReadError View := do
  let (worldFingerprint, bodyStart) ← header bytes
  if initial.depth != 0 || !initial.counts.isEmpty || initial.total > limits.total ||
      initial.strings > limits.strings then
    .error .invalidBudget
  let cursor : Cursor := { bytes, position := bodyStart, limits, budget := initial }
  let (definition, final) ← readProgramDef.run cursor
  if final.position != bytes.size then
    .error (.trailing (bytes.size - final.position))
  else if final.budget.depth != 0 || !final.budget.counts.isEmpty then
    .error .decode
  else
    .ok { worldFingerprint, definition, budget := final.budget }

end Aincrad.Content.Story
