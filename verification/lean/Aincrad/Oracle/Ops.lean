import Aincrad.Oracle.Ops.Arith
import Aincrad.Oracle.Ops.Foundation
import Aincrad.Oracle.Ops.Info
import Aincrad.Oracle.Ops.SyntheticCounter
import Aincrad.Oracle.Ops.Release
import Aincrad.Oracle.Ops.World
import Aincrad.Oracle.Ops.Time
import Aincrad.Oracle.Ops.Battle
import Aincrad.Oracle.Ops.BattleFight

/-!
The one table of pure operations the oracle answers. A domain adds one import and one
`++` line here.
-/

namespace Aincrad.Oracle

def pureOps : List OpEntry :=
  Ops.Arith.entries ++ Ops.Foundation.entries ++ Ops.Info.entries ++ Ops.Release.entries

def findPure (name : String) : Option OpEntry :=
  pureOps.find? (·.name == name)

/-- Every stateful domain the oracle answers, in one table. -/
def domains : List Domain :=
  [
    Ops.SyntheticCounter.domain,
    Ops.Release.domain,
    Ops.WorldOps.domain,
    Ops.TimeOps.domain,
    Ops.Battle.domain,
    Ops.BattleFight.domain,
  ]

def findDomain (name : String) : Option Domain :=
  domains.find? (·.name == name)

end Aincrad.Oracle
