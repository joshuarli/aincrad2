/-!
The result of one step of the specified model.

`Refused` is a defined, ordinary rejection of an input: the model says what it
returns. `IntegrityFailure` is where the implementation's own contract was
violated (a production panic or an assertion): it is never a refusal, a wait or a
stalemate, and an implementation that panics where the model says `Refused` is a
disagreement, not an agreement.
-/

namespace Aincrad.Semantics

/-- Result classes of one step. `ρ` classifies a refusal, `ι` an integrity failure,
`α` is the value an applied step produces. -/
inductive Outcome (α ρ ι : Type) where
  | applied (value : α)
  | refused (reason : ρ)
  | yielded
  | ended
  | integrityFailure (failure : ι)
  deriving Repr, DecidableEq

end Aincrad.Semantics
