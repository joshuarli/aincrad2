import Aincrad.Content.Decode
import Aincrad.Content.Pack

/-!
The frozen TellingPack format 5 reader. It traverses every encoded word field,
including the closed frame tags, while charging the bounded decode structure.
-/

namespace Aincrad.Content.Telling

open Aincrad.Content

inductive Frame where
  | chose | acted | answered | reacted | befell | settled
  deriving BEq, DecidableEq, Repr

structure TemplateDef where
  name : String
  text : String
  many : Option String
  deriving BEq, DecidableEq, Repr

structure Words where
  templates : List TemplateDef
  sentences : List String
  stakes : List Nat
  families : List String
  frames : List Frame
  deriving BEq, DecidableEq, Repr

structure View where
  worldFingerprint : ByteArray
  words : Words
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

private def readFrame : Parser Frame := withCall do
  -- Postcard reads the u32 variant index before Serde requests its identifier seed.
  let tag ← rawVarint 32
  let tag ← withCall (pure tag)
  match tag with
  | 0 => pure .chose
  | 1 => pure .acted
  | 2 => pure .answered
  | 3 => pure .reacted
  | 4 => pure .befell
  | 5 => pure .settled
  -- The Serde unit-enum visitor takes two nested bounded calls before refusing an unknown tag.
  | _ => withCall (withCall (throw .decode))

private def readTemplate : Parser TemplateDef := withContainer do
  charge .item
  let name ← text
  charge .item
  let text ← text
  charge .item
  let many ← optionText
  pure { name, text, many }

private def readWords : Parser Words := withContainer do
  charge .item
  let templates ← vector readTemplate
  charge .item
  let sentences ← vector text
  charge .item
  let stakes ← vector u16
  charge .item
  let families ← vector text
  charge .item
  let frames ← vector readFrame
  pure { templates, sentences, stakes, families, frames }

private def header (bytes : ByteArray) : Except ReadError (ByteArray × Nat) := do
  -- The standalone Telling loader checks magic before format, then checks truncation.
  if bytes.extract 0 4 != (Pack.magic .telling).toUTF8 then
    .error .decode
  else
    match Pack.formatOf bytes with
    | none => .error .decode
    | some format =>
      if format != Role.format .telling then .error (.unsupportedFormat format)
      else if bytes.size < Pack.headerLen .telling then .error .decode
      else .ok (bytes.extract 8 40, Pack.headerLen .telling)

/-- Read one complete format-5 pack. Initial totals carry work from earlier pack bodies;
active depth and container counts must be clear between roots. -/
def read (bytes : ByteArray) (limits : Decode.Limits) (initial : Decode.St) : Except ReadError View := do
  let (worldFingerprint, bodyStart) ← header bytes
  if initial.depth != 0 || !initial.counts.isEmpty || initial.total > limits.total ||
      initial.strings > limits.strings then
    .error .invalidBudget
  let cursor : Cursor := { bytes, position := bodyStart, limits, budget := initial }
  let (words, final) ← readWords.run cursor
  if final.position != bytes.size then
    .error (.trailing (bytes.size - final.position))
  else if final.budget.depth != 0 || !final.budget.counts.isEmpty then
    .error .decode
  else
    .ok { worldFingerprint, words, budget := final.budget }

end Aincrad.Content.Telling
