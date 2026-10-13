import Aincrad.Content.Decode
import Aincrad.Content.Pack

/-!
The frozen CodexPack format 4 reader. The body is a finite tree of descriptions,
feeding references and image bytes. It is decoded into typed values so every field's
wire boundary is checked; no value here is interpreted as simulation state.
-/

namespace Aincrad.Content.Codex

open Aincrad.Content

inductive Eaten where
  | creature (monster : Nat)
  | item (kind : Nat)
  | fodder (index : Nat)
  deriving BEq, DecidableEq, Repr

structure CreatureLore where
  monster : Nat
  says : String
  sign : Option String
  eats : List Eaten
  eatsNothing : Bool
  deriving BEq, DecidableEq, Repr

structure FodderDef where
  name : String
  says : String
  deriving BEq, DecidableEq, Repr

structure IconImage where
  webp : ByteArray
  deriving BEq, DecidableEq

structure Icons where
  images : List IconImage
  items : List (Nat × Nat)
  creatures : List (Nat × Nat)
  deriving BEq, DecidableEq

structure Lore where
  items : List (Nat × String)
  places : List (Nat × String)
  creatures : List CreatureLore
  fodder : List FodderDef
  icons : Icons
  deriving BEq, DecidableEq

structure View where
  worldFingerprint : ByteArray
  lore : Lore
  budget : Decode.St
  deriving DecidableEq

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

private def u16 : Parser Nat := withCall (rawVarint 16)

-- Transparent ID newtypes delegate directly to their u16 field in Serde.
private def id16 : Parser Nat := u16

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

private def byteBuffer : Parser ByteArray := withCall do
  let state ← get
  match Pack.string state.bytes state.position with
  | none => throw .decode
  | some (length, start, next) =>
    set { state with position := next }
    charge (.bytes length)
    pure (state.bytes.extract start next)

private def optionText : Parser (Option String) := withCall do
  match ← rawByte with
  | 0 => pure none
  | 1 => return some (← text)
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

-- Postcard parses the variant index before Serde calls the transient identifier seed.
private def readEaten : Parser Eaten := withCall do
  let tag ← rawVarint 32
  let tag ← withCall (pure tag)
  match tag with
  | 0 => return .creature (← id16)
  | 1 => return .item (← id16)
  | 2 => return .fodder (← u16)
  | _ => throw .decode

private def readCreature : Parser CreatureLore := withContainer do
  charge .item
  let monster ← id16
  charge .item
  let says ← text
  charge .item
  let sign ← optionText
  charge .item
  let eats ← vector readEaten
  charge .item
  let eatsNothing ← boolean
  pure { monster, says, sign, eats, eatsNothing }

private def readFodder : Parser FodderDef := withContainer do
  charge .item
  let name ← text
  charge .item
  let says ← text
  pure { name, says }

private def readIconImage : Parser IconImage := withContainer do
  charge .item
  let webp ← byteBuffer
  pure { webp }

private def readIcons : Parser Icons := withContainer do
  charge .item
  let images ← vector readIconImage
  charge .item
  let items ← vector (pair id16 u16)
  charge .item
  let creatures ← vector (pair id16 u16)
  pure { images, items, creatures }

private def readLore : Parser Lore := withContainer do
  charge .item
  let items ← vector (pair id16 text)
  charge .item
  let places ← vector (pair id16 text)
  charge .item
  let creatures ← vector readCreature
  charge .item
  let fodder ← vector readFodder
  charge .item
  let icons ← readIcons
  pure { items, places, creatures, fodder, icons }

private def header (bytes : ByteArray) : Except ReadError (ByteArray × Nat) := do
  -- The standalone Codex decoder checks magic before format; Release checks format first.
  if bytes.extract 0 4 != (Pack.magic .codex).toUTF8 then
    .error .decode
  else
    match Pack.formatOf bytes with
    | none => .error .decode
    | some format =>
      if format != Role.format .codex then .error (.unsupportedFormat format)
      else if bytes.size < Pack.headerLen .codex then .error .decode
      else .ok (bytes.extract 8 40, Pack.headerLen .codex)

/-- Read one complete format-4 pack. The incoming totals permit a caller to continue a
shared budget; per-container counts and active depth must be empty between pack roots. -/
def read (bytes : ByteArray) (limits : Decode.Limits) (initial : Decode.St) : Except ReadError View := do
  let (worldFingerprint, bodyStart) ← header bytes
  if initial.depth != 0 || !initial.counts.isEmpty || initial.total > limits.total ||
      initial.strings > limits.strings then
    .error .invalidBudget
  let cursor : Cursor := { bytes, position := bodyStart, limits, budget := initial }
  let (lore, final) ← readLore.run cursor
  if final.position != bytes.size then
    .error (.trailing (bytes.size - final.position))
  else if final.budget.depth != 0 || !final.budget.counts.isEmpty then
    .error .decode
  else
    .ok { worldFingerprint, lore, budget := final.budget }

end Aincrad.Content.Codex
