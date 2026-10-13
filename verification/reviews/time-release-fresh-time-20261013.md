# Fresh time statement review

Reviewer: fresh X12 lane `review-time-release`, pinned input `de85239d8b14701f183a30fc926c7421a12b908f`.

Independent inputs: the campaign's public TIM-01 through TIM-12 contracts, `contracts/time.json`, and the elaborated source definitions in `Time.Admission`, `Time.Boundary`, and `Time.Session`. No Rust, corpus, generators, or prior reviews informed these findings.

Disposition: approve the exact 28 entries below as mathematical slices. This is not approval of whole TIM-08 or TIM-11, GameSession refinement, queue ordering, world or encounter restoration, or TIM-01 through TIM-07/09/10/12. Their existing evidence statuses are not promoted.

Admission distinguishes lexicographic minute/millisecond time from server order. Accepted timestamps have uint32 minutes and milliseconds below 60000; accepted orders have uint32 bounds and strictly increase. Equal instants can accept distinct increasing orders. Opportunity endpoints are inclusive; plan expiry is exclusive. The expiry predicate alone does not enforce timestamp validity, so its use at the actual public boundary remains an assumption. No counter overflow, plan removal transition, or server order allocation is proved here.

Generation change invalidates the prior generation and revoke disables authority. These transitions require a strictly higher supplied generation; allocation, exhaustion, per-actor uniqueness, and interference between duplicated control entries remain outside the slice. `canQueueAct` checks actor, generation, opportunity identity and its window. The order check is only `request.order ≤ lastOrder`; it does not establish that the request was admitted, that its order is unique, or that pending inputs were sorted.

`applyAct_stores_newest` means the most recently applied request. It does not mean greatest server order. A lower-order request applied later replaces a higher-order one; the retained witness below establishes this. `applyAct_removes_superseded` excludes the old value when opportunity IDs agree and orders differ; equal-order/different-payload requests are not its hypothesis. Neither theorem proves pending-input ordering. Settlement removes all matching slots and intentions, refuses subsequent Acts for that ID, and preserves the counter; no opportunity allocation or complete resolution is modeled.

Checkpoint and restore copy all ten fields of the declared SessionFrame. The suffix theorem applies one caller-selected input and is a consequence of frame equality, not a proof of scheduler selection or a whole session trace. It is noncircular as a roundtrip of separately defined records and constructors, but completeness is limited to the declared fields: full world state, retained encounters, active plans, fame, payload semantics and other future-causal fields are absent. Dropping pending inputs changes both frame and its selected continuation in the controls below.

The hypotheses have positive witnesses: same-instant next order; exact millisecond cutoff; one millisecond before expiry; accepted Act under current generation; take grants the new generation; selected pending input advances position. Paired controls reject duplicate order, exclusive opportunity cutoff, wrong actor/generation/opportunity, expired instant, and omitted pending state. The validator conclusions expose arithmetic bounds and identity checks rather than merely restating an uninterpreted validity proposition.

Exact approved fingerprints (the final four replace stale shared-registry values):

```text
Aincrad.Time.Admission Aincrad.Time.ingress_order_is_monotone 124117d1e761cf340a0a2adfee2b221f686923cea8ffe1b32b1c7e9d22b72318
Aincrad.Time.Admission Aincrad.Time.ingress_before_committed_time_rejected 43e51c087fa5487114a45e3661a52f01540d26dde585bc14e5801208add02eed
Aincrad.Time.Admission Aincrad.Time.nonincreasing_ingress_order_rejected ad9b41fcd4fa80b6e98eee8f94f50d5596555f6c68dbbc2f31afeb12be0683e1
Aincrad.Time.Admission Aincrad.Time.window_cutoff_is_inclusive c5edd518c38eda71dab1b92615392c89ad2be852f17258882daa42931c555028
Aincrad.Time.Admission Aincrad.Time.instant_after_window_cutoff_rejected c591b2522512f77842fadf8b058d95b8e68812715dcafa49b7d786b09438c61b
Aincrad.Time.Admission Aincrad.Time.invalid_subminute_fraction_rejected eaab3412dcd471c8871250dbf25b0d57f755d655324212a0961eae9979ce2dbf
Aincrad.Time.Admission Aincrad.Time.plan_expiry_is_exclusive d7b210654e5394672ba3c9bd168f7fc7c62fc641f8e64cf491b608b2d48a1faf
Aincrad.Time.Admission Aincrad.Time.expired_plan_authority_ends_once 2bcd781c08f09a499db6902b33225c698b5ccc018eea80ac326fc81f38035e2c
Aincrad.Time.Admission Aincrad.Time.same_instant_next_order_positive_witness 5a035bb393d9bf19e24a27c402a36fc72f7d84b440d0669c982b36714fb3bc7e
Aincrad.Time.Admission Aincrad.Time.duplicate_order_weak_control_fails ef24453d25e1d8bbbc76d0871f1d22d8a6e78fcbe6ee39cbb3c5713c06882f92
Aincrad.Time.Admission Aincrad.Time.fine_cutoff_positive_witness f573cb52bd6e39c0db97de4bcdcb7c08cae57afc0ba8cbfa81bcb56701520f40
Aincrad.Time.Admission Aincrad.Time.exclusive_cutoff_weak_control_fails b4d335f0f430fa2200e102c7ba1bea67c6f82bb8b7967cc439d3477810a0337e
Aincrad.Time.Admission Aincrad.Time.one_millisecond_before_expiry_authorized f1af3da60ea2e6b49ae6deec8083533aba33de637c9c65720ea81c23f42363f2
Aincrad.Time.Boundary Aincrad.Time.take_invalidates_prior_generation 36cb6e74dc74a1fb1a47b6bd41604e16515c3eeea22e12c5b8446040cbac8a8d
Aincrad.Time.Boundary Aincrad.Time.revoke_removes_current_authority 1c8d189a8e6f13d23ee235063381327e3e865d2b201c4cce7c76488705e7b424
Aincrad.Time.Boundary Aincrad.Time.applyAct_stores_newest b05034fcf7728cfb12a99d7528ad553855c87e10ffb4b6bb6daea1148236eb9d
Aincrad.Time.Boundary Aincrad.Time.applyAct_removes_superseded cd47f4a5cab95be3ae41302ea77c52cc33650ce2d31346faeec86a37cd6827cb
Aincrad.Time.Boundary Aincrad.Time.settle_removes_slot 8c9af96726f88e2db42269a2d26a78799c248d22ab61fa7691398b5390c1fcc7
Aincrad.Time.Boundary Aincrad.Time.settle_removes_turn d5035c9620b70e33b544f5866f0fd5f204d9ea9b02e61f780208914078d5b05f
Aincrad.Time.Boundary Aincrad.Time.settled_opportunity_refuses_act 524e3898c3c366dfd97c58605d68e1acde4f2c5a1972e5638758d806775dc5da
Aincrad.Time.Boundary Aincrad.Time.settle_preserves_opportunity_counter 4a4dfb02fdfeba73896473c5d3679082556edd14b5fbabdd59a92e9bfb74a13c
Aincrad.Time.Boundary Aincrad.Time.checkpoint_restore_frame 4c2886b22fa61a800904f84de5b4d8ae86c135ad8253632598bee56bff3febdc
Aincrad.Time.Boundary Aincrad.Time.checkpoint_restore_selected_suffix 1465a87814b60f2b91ff958a611c1b44c1fc8ede75179c8120066a934806d06e
Aincrad.Time.Boundary Aincrad.Time.dropping_pending_inputs_breaks_restore_frame 990cf889a07600a5e416b343e3c60640cb21acc8d19a00d04a8206d514dc2b88
Aincrad.Time.Session Aincrad.Time.admitted_orders_increase 368aae8aaf967e6af810b4701c713400f4980f187dc0825d5157dbb86151382f
Aincrad.Time.Session Aincrad.Time.outside_window_refused 37537fff05987457bd72643785c0999b1499fd2e9b0a6791738b81aae89b4722
Aincrad.Time.Session Aincrad.Time.expiry_is_exclusive ddbf5ee8924f7ad2fa8e982bc84b6ffe6a9845cdbf3585daf1d63b006ead0fea
Aincrad.Time.Session Aincrad.Time.authority_ends_once 9fa0f4c2e7d88678845b69dd8da32c1911439258632ae7c23fb035437ec5316c
```

Retained independent controls, outside the accepted import and registry closure:

```lean
import Aincrad.Time.Session
open Aincrad.Time
namespace FreshTimeReview
def request : ActRequest := ⟨⟨8, 59999⟩, 20, 4, 3, 9, 42⟩
def frame : SessionFrame :=
  { frameWithPending with
    admission := ⟨⟨8, 0⟩, 100⟩
    controls := [⟨4, 3, true⟩]
    slots := [⟨9, 4, 3, exactCutoffWindow⟩] }
theorem positive : frame.canQueueAct request := by decide
theorem wrong_actor : ¬ frame.canQueueAct { request with actor := 5 } := by decide
theorem wrong_generation : ¬ frame.canQueueAct { request with generation := 2 } := by decide
theorem wrong_opportunity : ¬ frame.canQueueAct { request with opportunity := 10 } := by decide
theorem before_window : ¬ frame.canQueueAct { request with instant := ⟨7, 59999⟩ } := by decide
theorem after_window : ¬ frame.canQueueAct { request with instant := ⟨9, 0⟩ } := by decide
theorem supersession_is_application_order :
    ((frame.applyAct request).applyAct { request with order := 19, payload := 43 }).turns =
      [{ request with order := 19, payload := 43 }] := by decide
theorem take_positive :
    ((ControlGeneration.take ⟨4, 3, true⟩ 4).getD ⟨0, 0, false⟩).authorizes 4 4 := by decide
theorem selected_pending_positive :
    (frameWithPending.consumeSelectedInput ⟨⟨0, 0⟩, 1, 0⟩).position = 1 := by decide
theorem forgotten_pending_changes_suffix :
    (SessionFrame.restore (SessionCheckpoint.dropPendingInputs frameWithPending.checkpoint)).consumeSelectedInput
        ⟨⟨0, 0⟩, 1, 0⟩ ≠
      frameWithPending.consumeSelectedInput ⟨⟨0, 0⟩, 1, 0⟩ := by decide
theorem unbounded_expiry_is_outside_admission :
    authorizes ⟨4294967296, 0⟩ ⟨4294967295, 59999⟩ ∧
      ¬ SessionInstant.Valid ⟨4294967296, 0⟩ := by decide
end FreshTimeReview
```

Verification: targeted Lake build succeeded. Scoped `lake exe audit --registry ../contracts/time-contracts.registry` passed: 28 theorems, three modules, no axioms outside `propext`, `Classical.choice`, `Quot.sound`. `leanchecker --fresh Aincrad.Time.Session` exited 0 and replayed Admission and Boundary through Session's imports. The independent control block above passed `lake env lean --stdin`, extracted by `awk` from this document. All controls use ordinary kernel-checked `decide`; no axioms or native evaluator were introduced. The four old shared fingerprints are stale and must be replaced only with the four reviewed values above. Parked candidate Queue proofs were not retried. No native build, conformance, corpus, or broad suite was run.
