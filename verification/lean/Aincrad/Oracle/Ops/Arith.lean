import Aincrad.Oracle.Registry

/-!
The worked example of a pure operation: the three fixed-point helpers, stated by
`Aincrad.Semantics.Arith`. The answer comes from the model; nothing here computes it.
-/

namespace Aincrad.Oracle.Ops.Arith

open Aincrad.Semantics

private def classId : ArithFailure → String
  | .divisorNotPositive => "divisor-not-positive"
  | .productOverflow => "product-overflow"
  | .quotientOverflow => "quotient-overflow"

private def lift : ArithOutcome → ResultClass
  | .applied v => .applied (.obj [("value", .str (toString v))])
  | .refused .quotientOverflow => .refused "quotient-overflow"
  | .yielded => .yielded
  | .ended => .ended
  | .integrityFailure f => .integrityFailure (classId f)

private def decodeAbc (args : J) : P (Int × Int × Int) := do
  let J.obj ms := args | throw .wrongType
  keysExact ms ["a", "b", "c"]
  let [(_, J.str sa), (_, J.str sb), (_, J.str sc)] := ms | throw .wrongType
  return (← parseI64 sa, ← parseI64 sb, ← parseI64 sc)

private def op (name : String) (f : Int → Int → Int → ArithOutcome) : OpEntry :=
  { name, run := fun args => do
      let (a, b, c) ← decodeAbc args
      return lift (f a b c) }

def entries : List OpEntry :=
  [ op "mul-div" mulDiv
  , op "mul-div-wide" mulDivWide
  , op "try-mul-div-wide" tryMulDivWide ]

end Aincrad.Oracle.Ops.Arith
