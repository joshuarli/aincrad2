import Aincrad.Oracle.Ops

/-!
Verification wire, the Lean side: the request record, dispatch through the operation
table, and the response encoder.
-/

namespace Aincrad.Oracle

open Aincrad.Semantics

structure Request where
  id : String
  profile : Profile
  op : String
  result : ResultClass

/-- Parses a request line, decodes the operation's arguments and evaluates the model. -/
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
  let some entry := findPure name | throw .unknownOp
  let J.obj _ := body | throw .wrongType
  let result ← entry.run body
  return { id, profile := prof, op := name, result }

def encodeResponse (r : Request) : String :=
  s!"\{\"v\":1,\"id\":\"{r.id}\",\"profile\":\"{r.profile.id}\",\"impl\":\"lean-oracle\",\"result\":{r.result.encode}}"

def encodeError (code : ErrorCode) (line : Nat) : String :=
  s!"\{\"v\":1,\"error\":\{\"code\":\"{code.id}\",\"line\":{line}}}"

end Aincrad.Oracle
