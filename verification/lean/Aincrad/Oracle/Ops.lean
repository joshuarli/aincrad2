import Aincrad.Oracle.Ops.Arith

/-!
The one table of pure operations the oracle answers. A domain adds one import and one
`++` line here.
-/

namespace Aincrad.Oracle

def pureOps : List OpEntry :=
  Ops.Arith.entries

def findPure (name : String) : Option OpEntry :=
  pureOps.find? (·.name == name)

end Aincrad.Oracle
