import Aincrad.Durability.Protocol

open Aincrad.Durability

-- Deliberately false: an unknown response is compatible with a committed transaction.
theorem unknown_is_rollback : AtomicStorage initial { initial with position := 1 }
    { initial with position := 1 } .unknown →
    ({ initial with position := 1 } : Durable) = initial := by
  unfold AtomicStorage
  decide
