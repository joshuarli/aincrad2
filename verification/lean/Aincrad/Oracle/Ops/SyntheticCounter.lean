import Aincrad.Oracle.Registry
import Aincrad.Semantics.SyntheticCounter

/-!
The oracle side of the synthetic counter domain: JSON codecs around the model in
`Aincrad.Semantics.SyntheticCounter`. A worked example of a stateful domain.
-/

namespace Aincrad.Oracle.Ops.SyntheticCounter

open Aincrad.Semantics.SyntheticCounter

private def paramsSchema := "synthetic-counter.params/1"
private def stateSchema := "synthetic-counter/1"

private def project (c : Counter) : J :=
  .obj [("count", .str (toString c.count)), ("limit", .str (toString c.limit)),
        ("log", .num (toString c.log)), ("schema", .str stateSchema)]

private def decStr (j : J) : P Int := do
  let J.str s := j | throw .wrongType
  parseI64 s

/-- A projection of the state schema, or `none` for another schema version. -/
private def loadState (j : J) : P (Option Counter) := do
  let J.obj ms := j | throw .wrongType
  match ms.find? (·.1 == "schema") with
  | some (_, .str s) =>
    if s != stateSchema then return none
    keysExact ms ["count", "limit", "log", "schema"]
    let [(_, c), (_, l), (_, .num g), _] := ms | throw .wrongType
    let some log := g.toNat? | throw .outOfRange
    return some { count := ← decStr c, limit := ← decStr l, log }
  | _ => throw .wrongType

private def eventJ : Event → J
  | .added c n => .obj [("count", .str (toString c)), ("kind", .str "added"), ("n", .str (toString n))]
  | .reset => .obj [("kind", .str "reset")]
  | .finished => .obj [("kind", .str "finished")]
  | .checkpoint => .obj [("kind", .str "checkpoint")]

private def decodeInput (j : J) : P Input := do
  let J.obj [(name, J.obj args)] := j | throw .wrongType
  match name with
  | "add" =>
    keysExact args ["n"]
    let [(_, n)] := args | throw .wrongType
    return .add (← decStr n)
  | "roll" =>
    keysExact args ["bound"]
    let [(_, b)] := args | throw .wrongType
    return .roll (← decStr b)
  | "reset" => keysExact args []; return .reset
  | "wait" => keysExact args []; return .wait
  | "finish" => keysExact args []; return .finish
  | "checkpoint" => keysExact args []; return .checkpoint
  | _ => throw .unknownOp

private def unsupportedSchema (input : J) : Answer :=
  { input, result := .unsupported "schema-version", events := [], random := [], post := .null }

private def initOp (params : J) : P Answer := do
  let J.obj ms := params | throw .wrongType
  match ms.find? (·.1 == "schema") with
  | some (_, .str s) =>
    if s != paramsSchema then return unsupportedSchema params
    keysExact ms ["limit", "schema", "start"]
    let [(_, l), _, (_, st)] := ms | throw .wrongType
    match Aincrad.Semantics.SyntheticCounter.init (← decStr l) (← decStr st) with
    | .error r =>
      return { input := params, result := .refused r.id, events := [], random := [], post := .null }
    | .ok c =>
      return { input := params, result := .applied (.obj []), events := [], random := [],
               post := project c }
  | _ => throw .wrongType

private def validateOp (state : J) : P ResultClass := do
  match ← loadState state with
  | none => return .unsupported "schema-version"
  | some c => return if c.valid then .applied (.obj []) else .refused "count-out-of-range"

private def stepOp (pre input : J) (supply : List Nat) : P Answer := do
  let some c ← loadState pre | return unsupportedSchema input
  let i ← decodeInput input
  match Aincrad.Semantics.SyntheticCounter.step c i supply with
  | none =>
    return { input, result := .unsupported "random-supply", events := [], random := [],
             post := .null }
  | some out =>
    let result : ResultClass :=
      match out.outcome with
      | .applied (some v) => .applied (.obj [("count", .str (toString v))])
      | .applied none => .applied (.obj [])
      | .refused r => .refused r.id
      | .yielded => .yielded
      | .ended => .ended
      | .integrityFailure e => nomatch e
    return { input, result, events := out.events.map eventJ,
             random := out.draws.map fun (b, v) =>
               (.obj [("bound", .str (toString b)), ("tag", .str "roll")], v),
             post := project out.state }

def domain : Domain :=
  { name := "synthetic-counter", init := initOp, validate := validateOp, step := stepOp }

end Aincrad.Oracle.Ops.SyntheticCounter
