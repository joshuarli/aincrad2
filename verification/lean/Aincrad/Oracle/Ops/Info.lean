import Aincrad.Oracle.Registry
import Aincrad.Information.Policy
import Aincrad.Information.Disclosure

/-!
The oracle side of the information domain. It states, from the policy and nothing else,
whether two worlds that differ in one nominated secret must give an observer the same
view. The adapter's driver builds the worlds, compares the real views and judges them
against this answer; it never states the expectation itself.

Arguments, canonical key order: `change` (`within-band` | `beyond-band`), `class` (the
class tokens of the surface register), `disclosed` (boolean), `precision` (`exact` | `banded` |
`presence` | `count`, the field's declared precision), `relation` (`holder` | `perceiver` |
`recipient` | `stranger`).
-/

namespace Aincrad.Oracle.Ops.Info

open Aincrad.Information

private def classOf : String → Option InfoClass
  | "public-rules" => some .publicRules
  | "own-state" => some .ownState
  | "authorized-perception" => some .authorizedPerception
  | "remembered-observation" => some .rememberedObservation
  | "sourced-belief" => some .sourcedBelief
  | "explicitly-shared" => some .explicitlyShared
  | "consequence-disclosure" => some .consequenceDisclosure
  | "privileged-diagnostic" => some .privilegedDiagnostic
  | _ => none

private def relationOf : String → Option Relation
  | "holder" => some .holder
  | "perceiver" => some .perceiver
  | "recipient" => some .recipient
  | "stranger" => some .stranger
  | _ => none

private def precisionOf : String → Option Precision
  | "exact" => some .exact
  | "banded" => some .banded
  | "presence" => some .presence
  | "count" => some .count
  | _ => none

private def changeOf : String → Option Change
  | "within-band" => some .withinBand
  | "beyond-band" => some .beyondBand
  | _ => none

private def expect (args : J) : P ResultClass := do
  let J.obj ms := args | throw .wrongType
  keysExact ms ["change", "class", "disclosed", "precision", "relation"]
  let [(_, J.str ch), (_, J.str cl), (_, J.bool d), (_, J.str pr), (_, J.str rel)] := ms
    | throw .wrongType
  let some prec := precisionOf pr | throw .outOfRange
  let some change := changeOf ch | throw .outOfRange
  let some cls := classOf cl | throw .outOfRange
  let some r := relationOf rel | throw .outOfRange
  return .applied (.obj [("must-agree", .bool (mustAgree cls r d prec change))])

private def basisOf : String → Option Basis
  | "took-part" => some .tookPart
  | "saw" => some .saw
  | "told" => some (.told 0)
  | "read" => some .read
  | "board" => some .board
  | _ => none

/-- How the holder stands to an act they hold an incident of: is the incident held as the
act? Arguments: `basis`. -/
private def heldAsAct (args : J) : P ResultClass := do
  let J.obj ms := args | throw .wrongType
  keysExact ms ["basis"]
  let [(_, J.str b)] := ms | throw .wrongType
  let some basis := basisOf b | throw .outOfRange
  return .applied (.obj [("held-as-act", .bool (Incident.mk 0 0 basis 0).heldAsAct)])

/-- How many independent pieces of evidence the roots give. Arguments: `roots`, decimal
strings of at most nine digits. -/
private def evidence (args : J) : P ResultClass := do
  let J.obj ms := args | throw .wrongType
  keysExact ms ["roots"]
  let [(_, J.arr items)] := ms | throw .wrongType
  let mut roots : List Nat := []
  for item in items do
    let J.str s := item | throw .wrongType
    if s.isEmpty || s.length > 9 || !s.all Char.isDigit then throw .malformedNumber
    roots := roots ++ [s.toNat!]
  return .applied (.obj [("count", .num (toString (pieces (gather roots))))])

def entries : List OpEntry :=
  [ { name := "info-expect", run := expect }
  , { name := "info-held-as-act", run := heldAsAct }
  , { name := "info-evidence", run := evidence } ]

end Aincrad.Oracle.Ops.Info
