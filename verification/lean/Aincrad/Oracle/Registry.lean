import Aincrad.Oracle.Json

/-!
The operation registry: how a domain adds wire operations without touching shared code.

A pure operation is an `OpEntry`: it receives its argument object, decodes it (a
malformed argument is a wire `ErrorCode`, never a result) and answers a `ResultClass`.
Add `Aincrad/Oracle/Ops/<Domain>.lean` with its entries and list them once in
`Aincrad/Oracle/Ops.lean`. Stateful domains use `Domain` (see `Aincrad.Oracle.Domain`).
-/

namespace Aincrad.Oracle

/-- The result classes of one step of the model. `applied` carries an object the
operation owns; `unsupported` names a feature the model does not state, and can
never agree with an implementation's refusal. -/
inductive ResultClass where
  | applied (body : J)
  | refused (cls : String)
  | yielded
  | ended
  | integrityFailure (cls : String)
  | unsupported (feature : String)

def ResultClass.encode : ResultClass → String
  | .applied body => "{\"applied\":" ++ encodeJ body ++ "}"
  | .refused c => "{\"refused\":{\"class\":\"" ++ c ++ "\"}}"
  | .yielded => "{\"yielded\":{}}"
  | .ended => "{\"ended\":{}}"
  | .integrityFailure c => "{\"integrity-failure\":{\"class\":\"" ++ c ++ "\"}}"
  | .unsupported f => "{\"unsupported\":{\"feature\":\"" ++ f ++ "\"}}"

/-- A pure operation. `name` is the kebab-case wire name, unique across the table;
`run` receives the operation's argument object. -/
structure OpEntry where
  name : String
  run : J → P ResultClass

/-- What a stateful domain states for an `init` or a `transition` call. `post` is
`J.null` when the call left no state to continue from. -/
structure Answer where
  /-- The input as the model understood it, normalized. -/
  input : J
  result : ResultClass
  events : List J
  /-- Each draw: the request object the domain describes, and the value. -/
  random : List (J × Nat)
  post : J

/-- A stateful domain. States travel as the domain's own versioned projections
(`J` objects), so the model is stateless between calls and a trace is a chain of
transitions each starting from the model's previous post-state.

* `init` builds the initial state from the parameters object.
* `validate` states whether a projection satisfies the domain's validity rules:
  `applied {}` or `refused <violated rule>`.
* `step` applies a normalized input (a one-key object) to a projection with the
  ordered supply of injected random values. A malformed argument is a wire
  `ErrorCode`; a projection of a schema version the model does not state is
  `unsupported`, never a refusal. -/
structure Domain where
  name : String
  init : J → P Answer
  validate : J → P ResultClass
  step : J → J → List Nat → P Answer

end Aincrad.Oracle
