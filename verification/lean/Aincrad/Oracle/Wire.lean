import Aincrad.Semantics

/-!
Verification wire v1, the Lean side: a strict JSON Lines reader and the response
encoder. The grammar and the order in which faults are reported are fixed by the
protocol specification; this reader is written separately from the Rust one and both
are held to the same literal fixtures.
-/

namespace Aincrad.Oracle

open Aincrad.Semantics

inductive ErrorCode where
  | oversized | emptyRecord | malformedJson | malformedNumber | tooDeep | extraRecord
  | duplicateKey | wrongType | missingKey | unknownKey | keyOrder | unknownVersion
  | badId | unknownProfile | unknownOp | outOfRange
  deriving DecidableEq, Repr

def ErrorCode.id : ErrorCode → String
  | .oversized => "oversized"
  | .emptyRecord => "empty-record"
  | .malformedJson => "malformed-json"
  | .malformedNumber => "malformed-number"
  | .tooDeep => "too-deep"
  | .extraRecord => "extra-record"
  | .duplicateKey => "duplicate-key"
  | .wrongType => "wrong-type"
  | .missingKey => "missing-key"
  | .unknownKey => "unknown-key"
  | .keyOrder => "key-order"
  | .unknownVersion => "unknown-version"
  | .badId => "bad-id"
  | .unknownProfile => "unknown-profile"
  | .unknownOp => "unknown-op"
  | .outOfRange => "out-of-range"

inductive J where
  | null
  | bool (b : Bool)
  | num (digits : String)
  | str (s : String)
  | arr (items : List J)
  | obj (members : List (String × J))

instance : Inhabited J := ⟨.null⟩

abbrev P := Except ErrorCode

def maxLineBytes : Nat := 4096
def maxDepth : Nat := 8

private partial def skipWs (s : ByteArray) (i : Nat) : Nat :=
  if i < s.size && (s.get! i == 32 || s.get! i == 9) then skipWs s (i + 1) else i

private def slice (s : ByteArray) (a b : Nat) : String := String.fromUTF8! (s.extract a b)

private def isDigit (c : UInt8) : Bool := 48 ≤ c && c ≤ 57

private partial def scanDigits (s : ByteArray) (i : Nat) : Nat :=
  if i < s.size && isDigit (s.get! i) then scanDigits s (i + 1) else i

private def scanString (s : ByteArray) (i : Nat) : P (String × Nat) :=
  let rec go (j fuel : Nat) : P (String × Nat) :=
    match fuel with
    | 0 => .error .malformedJson
    | fuel + 1 =>
      if j < s.size then
        let c := s.get! j
        if c == 34 then .ok (slice s i j, j + 1)
        else if (0x20 ≤ c && c ≤ 0x7e) && c != 92 then go (j + 1) fuel
        else .error .malformedJson
      else .error .malformedJson
  go i s.size

private def scanNumber (s : ByteArray) (i : Nat) : P (J × Nat) := do
  let start := i
  let mut j := i
  if j < s.size && s.get! j == 45 then j := j + 1
  if j < s.size && s.get! j == 48 then
    j := j + 1
    if j < s.size && isDigit (s.get! j) then throw .malformedNumber
  else if j < s.size && 49 ≤ s.get! j && s.get! j ≤ 57 then
    j := scanDigits s j
  else throw .malformedNumber
  if j < s.size && (s.get! j == 46 || s.get! j == 101 || s.get! j == 69) then
    throw .malformedNumber
  return (.num (slice s start j), j)

private def literal (s : ByteArray) (i : Nat) (word : String) (v : J) : P (J × Nat) :=
  let w := word.toUTF8
  if s.size ≥ i + w.size && s.extract i (i + w.size) == w then .ok (v, i + w.size)
  else .error .malformedJson

mutual
/-- One value starting at `i`; `depth` counts the containers already entered. -/
partial def parseValue (s : ByteArray) (i depth : Nat) : P (J × Nat) := do
  let i := skipWs s i
  if i ≥ s.size then throw .malformedJson
  let c := s.get! i
  if c == 123 then parseObject s i (depth + 1)
  else if c == 91 then parseArray s i (depth + 1)
  else if c == 34 then
    let (str, j) ← scanString s (i + 1)
    return (.str str, j)
  else if c == 45 || isDigit c then scanNumber s i
  else if c == 116 then literal s i "true" (.bool true)
  else if c == 102 then literal s i "false" (.bool false)
  else if c == 110 then literal s i "null" .null
  else throw .malformedJson

partial def parseArray (s : ByteArray) (i depth : Nat) : P (J × Nat) := do
    if depth > maxDepth then throw .tooDeep
    let mut j := skipWs s (i + 1)
    if j < s.size && s.get! j == 93 then return (.arr [], j + 1)
    let mut items : Array J := #[]
    repeat
      let (v, k) ← parseValue s j depth
      items := items.push v
      j := skipWs s k
      if j < s.size && s.get! j == 44 then j := j + 1
      else if j < s.size && s.get! j == 93 then return (.arr items.toList, j + 1)
      else throw .malformedJson
    throw .malformedJson
partial def parseObject (s : ByteArray) (i depth : Nat) : P (J × Nat) := do
    if depth > maxDepth then throw .tooDeep
    let mut j := skipWs s (i + 1)
    if j < s.size && s.get! j == 125 then return (.obj [], j + 1)
    let mut members : Array (String × J) := #[]
    repeat
      j := skipWs s j
      unless j < s.size && s.get! j == 34 do throw .malformedJson
      let (key, k) ← scanString s (j + 1)
      j := skipWs s k
      unless j < s.size && s.get! j == 58 do throw .malformedJson
      let (v, k2) ← parseValue s (j + 1) depth
      members := members.push (key, v)
      j := skipWs s k2
      if j < s.size && s.get! j == 44 then j := j + 1
      else if j < s.size && s.get! j == 125 then return (.obj members.toList, j + 1)
      else throw .malformedJson
    throw .malformedJson
end

private partial def hasDuplicate : J → Bool
  | .obj ms =>
    let rec dupIn : List (String × J) → Bool
      | [] => false
      | (k, _) :: rest => rest.any (·.1 == k) || dupIn rest
    dupIn ms || ms.any (hasDuplicate ·.2)
  | .arr xs => xs.any hasDuplicate
  | _ => false

/-- Size, emptiness, syntax, trailing records and duplicate keys. -/
def parseRecord (line : String) : P J := do
  let s := line.toUTF8
  if s.size > maxLineBytes then throw .oversized
  if skipWs s 0 ≥ s.size then throw .emptyRecord
  let (v, j) ← parseValue s 0 0
  let j := skipWs s j
  if j < s.size then
    if s.get! j == 123 then throw .extraRecord else throw .malformedJson
  if hasDuplicate v then throw .duplicateKey
  return v

structure Request where
  id : String
  profile : Profile
  op : String
  a : Int
  b : Int
  c : Int

private def keysExact (ms : List (String × J)) (expected : List String) : P Unit := do
  if ms.any (fun (k, _) => !expected.contains k) then throw .unknownKey
  if expected.any (fun e => !ms.any (·.1 == e)) then throw .missingKey
  if ms.map (·.1) != expected then throw .keyOrder

private def validId (s : String) : Bool :=
  !s.isEmpty && s.utf8ByteSize ≤ 64 &&
    s.all fun c => c.isAlphanum && c.toNat < 128 || c == '.' || c == '_' || c == '-'

/-- Exact decimal within the i64 range. -/
private def parseI64 (s : String) : P Int := do
  let digits := if s.startsWith "-" then (s.drop 1).toString else s
  let cs := digits.toList
  let wellFormed :=
    match cs with
    | ['0'] => s == "0"
    | c :: rest => ('1' ≤ c && c ≤ '9') && rest.all Char.isDigit
    | [] => false
  unless wellFormed do throw .malformedNumber
  match s.toInt? with
  | none => throw .malformedNumber
  | some n =>
    if i64Min ≤ n && n ≤ i64Max then return n else throw .outOfRange

def parseRequest (line : String) : P Request := do
  let J.obj top ← parseRecord line | throw .wrongType
  match top.find? (·.1 == "v") with
  | none => throw .missingKey
  | some (_, .num "1") => pure ()
  | some (_, .num _) => throw .unknownVersion
  | some _ => throw .wrongType
  keysExact top ["v", "id", "profile", "op"]
  let [_, (_, J.str id), (_, J.str profile), (_, opv)] := top | throw .wrongType
  unless validId id do throw .badId
  let some prof := Profile.ofId? profile | throw .unknownProfile
  let J.obj [(name, body)] := opv | throw .wrongType
  unless ["mul-div", "mul-div-wide", "try-mul-div-wide"].contains name do throw .unknownOp
  let J.obj args := body | throw .wrongType
  keysExact args ["a", "b", "c"]
  let [(_, J.str sa), (_, J.str sb), (_, J.str sc)] := args | throw .wrongType
  let a ← parseI64 sa
  let b ← parseI64 sb
  let c ← parseI64 sc
  return { id, profile := prof, op := name, a, b, c }

def encodeOutcome : ArithOutcome → String
  | .applied v => s!"\{\"applied\":\{\"value\":\"{v}\"}}"
  | .refused .quotientOverflow => "{\"refused\":{\"class\":\"quotient-overflow\"}}"
  | .yielded => "{\"yielded\":{}}"
  | .ended => "{\"ended\":{}}"
  | .integrityFailure .divisorNotPositive =>
    "{\"integrity-failure\":{\"class\":\"divisor-not-positive\"}}"
  | .integrityFailure .productOverflow =>
    "{\"integrity-failure\":{\"class\":\"product-overflow\"}}"
  | .integrityFailure .quotientOverflow =>
    "{\"integrity-failure\":{\"class\":\"quotient-overflow\"}}"

def encodeError (code : ErrorCode) (line : Nat) : String :=
  s!"\{\"v\":1,\"error\":\{\"code\":\"{code.id}\",\"line\":{line}}}"

/-- The model's answer to a parsed request. -/
def evaluate (r : Request) : ArithOutcome :=
  match r.op with
  | "mul-div" => mulDiv r.a r.b r.c
  | "mul-div-wide" => mulDivWide r.a r.b r.c
  | _ => tryMulDivWide r.a r.b r.c

def encodeResponse (r : Request) : String :=
  s!"\{\"v\":1,\"id\":\"{r.id}\",\"profile\":\"{r.profile.id}\",\"impl\":\"lean-oracle\",\"result\":{encodeOutcome (evaluate r)}}"

end Aincrad.Oracle
