/-!
A semantic profile names the exact set of rules a result is stated under. The wire
carries the profile by its kebab-case identifier; an identifier that is not listed
here is unknown and must be refused, never defaulted.
-/

namespace Aincrad.Semantics

inductive Profile where
  | referenceV1
  deriving Repr, DecidableEq

namespace Profile

def id : Profile → String
  | referenceV1 => "reference-v1"

def ofId? : String → Option Profile
  | "reference-v1" => some referenceV1
  | _ => none

theorem ofId?_id (p : Profile) : ofId? p.id = some p := by
  cases p; rfl

end Profile
end Aincrad.Semantics
