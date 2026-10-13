import Aincrad.Foundation.Rng

/-!
A transition's explicit random-request schedule. Each request opens its own keyed
stream and carries its own raw-draw count; evaluating a neighboring request does
not thread or mutate that stream. This does not select which requests gameplay
code makes or model recorder behavior.
-/

namespace Aincrad.Foundation

structure TransitionRequest where
  request : Request
  rawDraws : Nat

def transitionRequestReply (seed : UInt64) (request : TransitionRequest) : List UInt32 :=
  reply seed request.rawDraws request.request

def transitionReplies (seed : UInt64) (requests : List TransitionRequest) : List (List UInt32) :=
  requests.map (transitionRequestReply seed)

theorem transition_replies_reproducible (seed seed' : UInt64)
    (requests requests' : List TransitionRequest) (hSeed : seed = seed')
    (hRequests : requests = requests') :
    transitionReplies seed requests = transitionReplies seed' requests' := by
  subst hSeed
  subst hRequests
  rfl

theorem transition_request_reply_is_independent_of_neighbors
    (seed : UInt64) (before after : List TransitionRequest)
    (request : TransitionRequest) :
    (transitionReplies seed (before ++ request :: after))[before.length]? =
      some (transitionRequestReply seed request) := by
  simp [transitionReplies]

theorem inserting_a_request_does_not_advance_a_repeated_key
    (seed : UInt64) (first unrelated : TransitionRequest) :
    (transitionReplies seed [first, unrelated, first])[2]? =
      (transitionReplies seed [first])[0]? := by
  simp [transitionReplies]

theorem transition_reply_uses_the_request_key_from_position_zero
    (seed : UInt64) (request : TransitionRequest) :
    transitionRequestReply seed request =
      (openStream seed request.request.1 request.request.2.1 request.request.2.2).take
        request.rawDraws := by
  rfl

end Aincrad.Foundation
