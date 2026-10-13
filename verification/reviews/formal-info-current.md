# Current information formal review

Reviewer: `formal-info-current`. Contract/model basis: `2ddd85ad`.
The five approval candidates are INF-02, INF-04, INF-05, INF-06 and INF-13.
This is a fresh review of the current statements, profiles, listed formal declarations,
definition dependencies, assumptions, witnesses, negatives and gaps. Register statuses,
history, evidence explanations, prior reviews, implementation reports and Native Rust
were not used as semantic evidence. Source commentary is not proof of policy.

The decision concerns the entire current claim under its recorded model assumptions.
INF-02, INF-04 and INF-13 are approved in that scope. INF-05 and INF-06 are rejected:
their accepted theorem slices do not establish their public sentences. No finding
here qualifies Native privacy, a production executable, or the reference profile.

| Contract | Whole current formal claim | Reason |
|---|---|---|
| INF-02 | Approved, abstract policy world | Authorization and precision are stated independently of projection; equality covers every modeled field cell. |
| INF-04 | Approved, borrowed belief model | Held value, absence, confidence and provenance remain faithful; truth is separate and unused. |
| INF-05 | Rejected | Fixed-senses noninterference and two hearing cases do not state general sensory-loss behavior. |
| INF-06 | Rejected | Equality begins at an already-equal complete permitted request; hidden-to-request construction remains unproved. |
| INF-13 | Approved, supplied claims and capped roots | Truth and real knowledge do not repair claims; repeated roots add no evidence in well-formed arrival states. |

## INF-02

Frozen sentence: “Authorized-state equivalence, written from the classification and
not from the projector, implies an equal observation, rows included.”

`LowEquivalent fs b a w1 w2` requires equal authorization for each registered field,
then equal underlying state at that field's precision. `AgreeAt` separately states
the value/band, presence and count equations. Neither definition calls `observe`.
`observe_noninterference` quantifies over the full field list and proves equality of
the complete `Nat → Option Cell` output, including both absence and all emitted shape.
This proves the whole sentence for the explicitly recorded scalar policy world.

The exact, presence and count sensitivity lemmas keep the same authorization and
require a genuine visible change. Their premises are inhabited: the registered
five-field witness contains own exact state, a perceived band, a privileged secret,
unattended shared presence and perceived count. The two distinct equivalent worlds
change hidden truth and an authorized value within its band. The controls separately
move own value, count and band. An empty projector fails sensitivity; exposing all
fields, exposing banded values exactly and ignoring disclosure each fail an appropriate
registered control type in the weakened model.

The remaining listed declarations were checked: reflexivity, symmetry,
`lowEquivalent_not_relation_and_observation`, `mustAgree_sound`,
`lowEquivalent_update_value`, `step_preserves`, `trace_preserves` and
`consequence_discloses`. The trace premises exclude events carrying distinct hidden
causes into observable state. They are conditional preservation results, and the
positive consequence theorem deliberately permits the authorized divergence.

“Rows” means the cells indexed by the modeled field list. There is no proof here of
production collection-row payloads, ordering, extraction or authorization enforcement.
`ordering` and `provenance` are strings, not interpreted rules. The declared mapping
gap therefore remains open. `BandWidth` also admits zero; the noninterference theorem
still states equality at its defined precision, while its meaningful band witness uses
25. This approval does not validate every classification or settle candidate leaks.

## INF-04

Frozen sentence: “Belief projection preserves belief: a held claim is shown as held,
never replaced by the truth, and changing the truth moves no belief.”

`BeliefWorld` separates `truth` from `held`, `share` and `itemAuthor`.
`BeliefFaithful` specifies absence, held value, retained confidence, scaled confidence
and projected provenance. `projectBelief_faithful` satisfies every clause;
`belief_value_preserved` independently preserves the held value.
`belief_independent_of_truth` and `belief_event_independent_of_truth` keep held
claims, retrieval share and author lookup equal, allow arbitrary truth differences,
and never replace a supplied learned claim with truth.

The confidence bound is explicitly conditional on retrieval share at most 1000.
It is a feasible permille restriction, not a hypothesis excluding every useful belief.
The false-belief witness stores value 2 while truth is 1, with retained confidence
700, share 500 and recalled confidence 350. Returning no beliefs, replacing them by
truth, dropping scaling and erasing authored-book provenance each violate faithfulness
in the named weakened models.

This approval covers the whole borrowed belief projection claim with the register's
scope. Authorless books become observed provenance by definition; authored books use
the same supplied author lookup in both worlds. Owned observation confidence scaling,
malformed item maps and production book lookup remain outside the theorem.

## INF-05

Frozen sentence: “Sensory loss reduces only the channels and precision the policy
removes.”

The two noninterference theorems compare two targets at one identical `Senses` value.
`Equivalent` requires equal identity, side, species, threat and detection, and equal
visual fields when vision is enabled. These are inhabited conditions, but neither
theorem compares a sense configuration before loss with one after loss. The remaining
three lemmas establish species/threat retention on detected targets, detection by
hearing at distance one, and nondetection there when every detecting channel is off.

`projectTarget` provides a useful one-target policy definition: vision exposes
health, posture, band, distance, anatomy, clock and telegraph; engagement can preserve
contact band/distance; a detected unseen target retains identity, side, species and
threat. The definition and these slices do not supply a general relation describing
which channel or precision the policy removes for arbitrary sensory loss. Facts and
patterns are supplied unchanged rather than generated. The recorded omissions of
memory, status, target restrictions and serialization remain omissions.

The public sentence cannot receive a whole-claim certificate on these statements.
This rejection identifies missing proof scope, not a Native counterexample, and does
not authorize concealment of species, side or threat. Their retention stays observed.

## INF-06

Frozen sentence: “Legal-choice presentation leaks nothing through membership, count
or target detail.”

`Choices.equivalent left right` is exactly `left.request = right.request`.
The request already contains self health, complete source records, ordered target
records and visible anatomy. `legalOffer` depends only on it; full list equality
therefore preserves modeled source fields, order, target membership and anatomical
detail, and list length follows. The hidden world fields are never read.

This is valid conditional model noninterference after request construction. The
separate `BattlePolicy.legal_target_noninterference` covers one projected target at
fixed senses, and `blindness_masks_part_rejection` suppresses anatomical distinctions
during blind rejection. Both are useful slices. The own-health control changes an
authorized choice; the hidden-health mutation changes a forbidden offer. A fresh
probe confirms the ordinary hidden-health request offers one choice, so the model
does not pass by refusing every action.

No listed declaration connects hidden state to an independently permitted complete
request. For example, a builder could omit a source when a hidden target's health is
low; the resulting requests would differ and the equality premise would cease to
apply. The mutation control can detect its particular faulty offer, but is not a
universal construction theorem. Current assumptions expressly leave that construction
unproved, and full external serialization and additional target/source variants stay
open. Those limitations cannot be promoted to the unconditional public no-leak
sentence; this whole-claim review is rejected.

## INF-13

Frozen sentence: “A told incident, an impression and a presumed entry are the holder's
claim and never reveal the act's truth or another's real knowledge; copies of one
root are one piece of evidence.”

`ClaimWorld` separates true doers and actual knowledge from held incidents,
presumptions and answer counts. `applyClaim` records the supplied incident with
`Basis.told` and records the supplied presumption, rather than fetching either truth
store. `told_is_held_as_a_claim` proves the telling is not held as a witnessed act.
`truth_changes_leave_claims` preserves all claim stores under truth-only events.
`same_event_preserves_claim_stores` allows different truth/real-knowledge stores
before any same supplied event; its claim-store equality premise is inhabited.
`impressionOf` filters the holder's incidents and takes at most four, and
`impression_depends_only_on_held` plus `impression_support_bounded` cover the modeled
impression. `another_answer_leaves_the_pair` confines the answer update to its pair.

Root evidence is modeled separately. `arrive` refuses the existing origin or an
existing supporting root and admits a new root below the four-support cap.
`copy_of_a_held_root_adds_nothing` needs the well-formed condition that no origin
implies no supporting roots; this is satisfied by the empty gather origin and its
arrivals. `a_new_root_adds_one` requires a distinct root below that cap.
`pieces_at_most_five` applies to `gather` from empty evidence, not arbitrary malformed
`Evidence` records. The explicit witness gives one piece, one after a duplicate,
two after another root, and at most five after six roots. Fresh probes also check
three copies of root 7 give one piece and six distinct roots give five.

The weakened telling model that reads the true doer fails same-event independence,
so the negative addresses the actual epistemic boundary. This approves the full
current sentence within the recorded supplied-event/root model: validating events,
nearer-source origin replacement, impression weighting and whole production stores
remain excluded exactly as recorded. A claim coincidentally matching truth is allowed;
the theorem prohibits dependence on truth, not all true beliefs.

## Other current INF claims

These IDs are outside the five certificate candidates; their definitions and listed
formal declarations were still examined for connected limitations.

- INF-01 has no formal coverage declaration. Table counts are not field enforcement.
  The elaborated table states 1775 rows and 43 flagged candidates; the current contract
  gap says 36 candidates. That discrepancy is retained, and no policy approval of those
  fields follows from either number.
- INF-03 has no listed formal declaration. Its decision-input interface models a
  function of already-permitted inputs; it does not constrain hidden static content
  reads or resolve the recorded static-knowledge policy questions.
- INF-07 has no listed formal declaration and retains the purse-preflight and
  fallen-boss disclosure policy questions. This review does not choose their policy.
- INF-08, INF-09 and INF-10 have no listed formal declarations for their public claims.
  Known-event provenance, controller-kind validation parity and read purity receive
  no formal approval from this review.
- INF-11's connected publication theorems tie published events to validated reachable
  journal records and source identities. Current projection authority checks realm,
  principal, actor and generation. It does not check that its input reference is a
  committed event: in the reachable `Connected.applied` store at position 2,
  `readProjection` accepts `⟨⟨0,999,17⟩,.projection 0 ⟨0,1,true⟩⟩`, although that
  event is absent from `outbox applied`. A fresh Lean probe checks both facts.
  This is a limitation of arbitrary model reference resolution, not evidence of
  a Native defect. Historical receipts surviving revocation remain intentional.
- INF-12's only theorem proves equality on quiet set/consequence/disclose traces.
  Its event type has no restore or control-change operation. The quiet premise
  excludes distinguishing consequences; the theorem cannot prove the complete
  action/restore/control trace sentence.

## Verification and certificate boundary

Ran `lake env lean` against the read-only frozen artifact in
`.work/wt/review-codex/verification/lean`, with the absolute scratch probe
`.work/wt/formal-info/.work/tmp/formal-info-probes.lean`. The final invocation exited 0:
all 57 current listed formal declarations elaborated, each transitive axiom set used
only `propext`, `Classical.choice`, `Quot.sound` or no axioms, the named weakened-model
negative types elaborated, and the constructive controls and INF-11 limitation compiled.
An initial scratch-only ambiguous `Event` annotation was made fully qualified before
that successful run; it changed no reviewed source or statement.

No private Lake/Cargo build, fresh-kernel replay, Native suite, timing gate or full-profile
qualification was run by this reviewer. No statement, profile, model, status, registry,
surface classification or implementation was changed. Approved certificates, when
issued, must use only the exact tool-exported current ReviewSubject for INF-02, INF-04
and INF-13. INF-05 and INF-06 receive no approved certificate.

## Exact current certificate subjects

The current root claim at `6e89d148` adds four required evidence classes to INF-02:
`bounded-exhaustive`, `checker-run`, `instance-proof` and `recovery-drill`. A direct
comparison of INF-02, INF-04 and INF-13 confirms their statements, profiles, formal
lists, dependencies, assumptions, witnesses, negatives, cases and gaps equal the
reviewed versions. Their information/durability model sources and profile fragments
are also unchanged. The additional requirements do not weaken the claim or its
formal obligations, so the model approval remains valid. Their results are separate
requirements; this review does not assert that those evidence classes pass.

Issued `INF-02.json`, `INF-04.json` and `INF-13.json` with reviewer
`formal-info-current` and the exact subjects exported in the
`a2-verification-review-subjects/1` artifact at
`.work/evidence/review-subjects-current/subjects.json`. Certificate subjects were
selected directly with `jaq`, then compared with the same export. No hashes were
reconstructed and no previous certificates were reused. These approvals retain all
model assumptions, exclusions and unresolved policy questions above; they do not
approve Native behavior or completion of the profile. INF-05 and INF-06 remain
rejected, with no certificate issued.

## Exact rejected subjects

At the current root `f1d820cf`, the INF-05 and INF-06 statements, profiles, formal
lists, dependencies, assumptions, witnesses, negatives, cases and gaps still equal
the independently reviewed versions. Their whole-claim rejections above remain
unchanged. Issued `INF-05.json` and `INF-06.json` with reviewer
`formal-info-current`, decision `rejected`, and the exact subjects selected with
`jaq` from `.work/evidence/review-subjects-retention-7086cc69/subjects.json`.
Both subject objects were compared directly with that export. No hashes were
reconstructed, and no earlier certificate supplied either subject.

The canonical INF-05 and INF-06 Markdown files were absent in the current root,
so minimal rejection records now link to this full review. These records make the
existing rejection explicit instead of leaving certificate evidence absent. They
approve no formal or Native claim, change no obligation or status, and retain the
missing general sensory-loss relation and hidden-to-request construction proof.

