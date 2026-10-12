import Aincrad.Oracle.Ops

/-!
Verification wire version 2, the Lean side: records of state-bearing domains. The
rules are in the protocol specification; the Rust adapter implements them separately.
-/

namespace Aincrad.Oracle

open Aincrad.Semantics

inductive Kind where
  | init | validate | transition
  deriving DecidableEq

def Kind.id : Kind → String
  | .init => "init"
  | .validate => "validate"
  | .transition => "transition"

def Kind.ofId? : String → Option Kind
  | "init" => some .init
  | "validate" => some .validate
  | "transition" => some .transition
  | _ => none

def Kind.requestKeys : Kind → List String
  | .init => ["v", "kind", "id", "profile", "domain", "params"]
  | .validate => ["v", "kind", "id", "profile", "domain", "state"]
  | .transition => ["v", "kind", "id", "profile", "domain", "pre", "input", "random"]

/-- True when every object at any depth lists its keys in strictly ascending byte order. -/
partial def canonical : J → Bool
  | .obj ms =>
    let rec sorted : List (String × J) → Bool
      | a :: b :: rest => decide (a.1.toUTF8.toList < b.1.toUTF8.toList) && sorted (b :: rest)
      | _ => true
    sorted ms && ms.all (canonical ·.2)
  | .arr xs => xs.all canonical
  | _ => true

private def lower (c : Char) : Bool := 'a' ≤ c && c ≤ 'z'
private def digit (c : Char) : Bool := '0' ≤ c && c ≤ '9'

def domainToken (s : String) : Bool :=
  match s.toList with
  | c :: rest => lower c && s.utf8ByteSize ≤ 64 && rest.all fun c => lower c || digit c || c == '-'
  | [] => false

def validSchema (s : String) : Bool :=
  match s.splitOn "/" with
  | [name, version] =>
    s.utf8ByteSize ≤ 64 &&
    (match name.toList with
      | c :: rest => lower c && rest.all fun c => lower c || digit c || c == '-' || c == '.'
      | [] => false) &&
    (match version.toList with
      | c :: rest => ('1' ≤ c && c ≤ '9') && rest.all digit
      | [] => false)
  | _ => false

/-- A versioned projection: an object with canonical key order and a `schema` member
`<name>/<version>`. -/
def checkProjection (j : J) : P Unit := do
  let J.obj ms := j | throw .wrongType
  unless canonical j do throw .keyOrder
  match ms.find? (·.1 == "schema") with
  | none => throw .missingKey
  | some (_, .str s) => unless validSchema s do throw .badSchema
  | some _ => throw .wrongType

/-- A normalized input: a one-key object `{name: {args}}`, canonical throughout. -/
def checkInput (j : J) : P Unit := do
  let J.obj [(_, J.obj _)] := j | throw .wrongType
  unless canonical j do throw .keyOrder

/-- Exact decimal u64: `0` or `[1-9][0-9]*`. -/
def parseU64 (s : String) : P Nat := do
  let wellFormed :=
    match s.toList with
    | ['0'] => true
    | c :: rest => ('1' ≤ c && c ≤ '9') && rest.all digit
    | [] => false
  unless wellFormed do throw .malformedNumber
  match s.toNat? with
  | some n => if n < 2 ^ 64 then return n else throw .outOfRange
  | none => throw .malformedNumber

/-- The record announces version 2: `{`, then the key `v` first, with the number `2`. -/
def announcesV2 (line : String) : Bool :=
  let b := line.toUTF8
  let ws (i : Nat) : Nat := skipWs b i
  let lit (i : Nat) (w : String) : Option Nat :=
    let w := w.toUTF8
    if b.size ≥ i + w.size && b.extract i (i + w.size) == w then some (i + w.size) else none
  match lit (ws 0) "{" with
  | none => false
  | some i =>
    match lit (ws i) "\"v\"" with
    | none => false
    | some j =>
      match lit (ws j) ":" with
      | none => false
      | some k =>
        let k := ws k
        k < b.size && b.get! k == 50 && !(k + 1 < b.size && 48 ≤ b.get! (k + 1) && b.get! (k + 1) ≤ 57)

/-- One answered call, ready to encode. -/
structure Record where
  kind : Kind
  id : String
  profile : Profile
  domain : String
  pre : J
  input : J
  result : ResultClass
  events : List J
  random : List (J × Nat)
  post : J

def Record.encode (r : Record) : String :=
  let draws := r.random.map fun (req, v) =>
    "{\"request\":" ++ encodeJ req ++ ",\"value\":\"" ++ toString v ++ "\"}"
  "{\"v\":2,\"kind\":\"" ++ r.kind.id ++ "\",\"id\":\"" ++ r.id ++ "\",\"profile\":\"" ++
    r.profile.id ++ "\",\"impl\":\"lean-oracle\",\"domain\":\"" ++ r.domain ++ "\",\"pre\":" ++
    encodeJ r.pre ++ ",\"input\":" ++ encodeJ r.input ++ ",\"result\":" ++ r.result.encode ++
    ",\"events\":[" ++ ",".intercalate (r.events.map encodeJ) ++ "],\"random\":[" ++
    ",".intercalate draws ++ "],\"post\":" ++ encodeJ r.post ++ "}"

/-- Parses a version 2 request and answers it from the model. -/
def answerV2 (line : String) : P Record := do
  let J.obj top ← parseRecordWith v2Limits line | throw .wrongType
  match top.find? (·.1 == "v") with
  | none => throw .missingKey
  | some (_, .num "2") => pure ()
  | some (_, .num _) => throw .unknownVersion
  | some _ => throw .wrongType
  let kind ← match top.find? (·.1 == "kind") with
    | none => throw .missingKey
    | some (_, .str s) => match Kind.ofId? s with
      | some k => pure k
      | none => throw .unknownKind
    | some _ => throw .wrongType
  keysExact top kind.requestKeys
  let J.str id := top[2]!.2 | throw .wrongType
  unless validId id do throw .badId
  let J.str profile := top[3]!.2 | throw .wrongType
  let some prof := Profile.ofId? profile | throw .unknownProfile
  let J.str domainName := top[4]!.2 | throw .wrongType
  let some dom := if domainToken domainName then findDomain domainName else none
    | throw .unknownDomain
  match kind with
  | .init =>
    let params := top[5]!.2
    checkProjection params
    let a ← dom.init params
    return { kind, id, profile := prof, domain := domainName, pre := .null, input := a.input,
             result := a.result, events := a.events, random := a.random, post := a.post }
  | .validate =>
    let state := top[5]!.2
    checkProjection state
    let r ← dom.validate state
    return { kind, id, profile := prof, domain := domainName, pre := state, input := .null,
             result := r, events := [], random := [], post := .null }
  | .transition =>
    let pre := top[5]!.2
    let input := top[6]!.2
    checkProjection pre
    checkInput input
    let J.arr items := top[7]!.2 | throw .wrongType
    let mut supply : Array Nat := #[]
    for item in items do
      let J.str t := item | throw .wrongType
      supply := supply.push (← parseU64 t)
    let a ← dom.step pre input supply.toList
    return { kind, id, profile := prof, domain := domainName, pre, input := a.input,
             result := a.result, events := a.events, random := a.random, post := a.post }

end Aincrad.Oracle
