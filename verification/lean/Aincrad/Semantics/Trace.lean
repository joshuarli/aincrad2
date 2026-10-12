import Aincrad.Semantics.Outcome

/-!
A trace is the ordered list of step results a run produced, together with the
events each step emitted. Events are opaque here; each domain supplies its own
event type. Nothing in a trace is reordered or deduplicated.
-/

namespace Aincrad.Semantics

structure Step (α ρ ι ε : Type) where
  outcome : Outcome α ρ ι
  events : List ε

abbrev Trace (α ρ ι ε : Type) := List (Step α ρ ι ε)

end Aincrad.Semantics
