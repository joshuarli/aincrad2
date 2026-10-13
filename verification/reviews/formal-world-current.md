# Current World formal statement review

This independent review evaluates the current public statements and assumptions in
`contracts/world.json` and the World `reference-v1` profile against their elaborated
Lean types and semantic definitions. Its candidates are WLD-01, WLD-02, WLD-03,
WLD-05, WLD-06 and WLD-12: the six entries with a passing model-proof or
instance-proof status. The other WLD entries receive no approval here; their
definitions were read only where the candidate proofs depend on them.

No previous World review, author correction note, Native implementation, conformance
result or historical approval was used as evidence. An agent-status listing exposed
unrelated completed summaries; none informed the World verdicts. The review changed
no statement, hypothesis, definition, profile, registry or evidence status.

The verdicts distinguish the whole registered mathematical statement from Native
execution. A model approval is never a claim about Rust, extraction fidelity, an
actual release, snapshot correctness or a production mutation path. Closed witnesses
do not prove a universal registered obligation by themselves.

| Contract | Whole model statement verdict | Reason |
|---|---|---|
| WLD-01 | unsupported | Exact validation and rejection of `Spec.build` establish the seven predicates of `Valid`; they do not establish every registered World invariant or acceptance of arbitrary content and inventory. |
| WLD-02 | approved at model scope | The five owner variants, disjoint containers, equipment validity, exact move and complete non-item frame cover the stated ownership contract under its explicit location assumptions. |
| WLD-03 | approved at model scope | The statement explicitly asks for aggregate currency accounting across four holder families and exact source/sink counter increments; all eleven declarations support that statement. |
| WLD-05 | unsupported | Validity and the six-act recursion prove a useful transaction slice, not the exact full effect and failure contract of every atomic primitive. |
| WLD-06 | unsupported | Dead-actor refusal and absence of revival are proved; the death model omits the required inheritance, released effects, settlement and history lifecycle. |
| WLD-12 | unsupported | Composition and whole-field footprints cover thirteen effects and the seven `Valid` predicates; indexed unrelated state and every inventoried constructor are not proved. |

## WLD-01

All eight declarations were inspected: `init_valid`, `init_exact`, `init_rejects`,
`valid_iff`, `violation_none_iff`, `valid_locations`,
`init_rejects_missing_start` and `init_rejects_start_at_bound`.

`Spec.init` checks `ValidB s.build`, returning exactly `s.build` or `none`
(`World/Init.lean:82`). Its exactness and rejection theorems have the right
quantifiers and do not repair a refused specification. `valid_iff` and
`violation_none_iff` correctly connect the bounded checker to `Valid`
(`World/Check.lean:232`, `World/Check.lean:258`). Player positions and band
addresses are included in `LocationsOk`; the two registered location refusals
are concrete instances, not universal rejection theorems for every malformed
location arrangement.

The accepted postcondition is precisely `MoneyOk`, `ItemsOk`, `EquipOk`,
`WithinLimits`, `GroupsOk`, `CommitmentsOk` and `EpisodesOk`
(`World/Effects.lean:15`). `Spec` constructs people, unique arrival items and
bands. It cannot represent stack inventories, physiology/body validity, retained
encounter ownership, scheduled state or complete lifecycle history. The profile's
restore clause also requires pending battle identity, consent/debit cardinality,
scheduler bounds and live-encounter validation; none is part of `Valid`.
Consequently the universal phrase "all registered invariants" cannot be replaced
silently by this conjunction. The useful initialization model proof and the
accepted/rejected witnesses remain valid, but no certificate approves the larger
registered subject.

## WLD-02

All eight declarations were inspected: `moveItem_itemsOk`, `moveItem_equipOk`,
`location_unique`, `carried_owner`, `itemAt_unique`, `equipped_is_owned`,
`moveItem_effect` and `moveItem_frame`.

`ItemsOk` requires every in-range item to satisfy `ItemAt w i (w.owner i)`, with
ordered or duplicate-free bounded containers containing only real item IDs
(`World/Ownership.lean:25`, `World/Ownership.lean:42`). The player, group and
dwelling cases require presence in the designated container, absence from the
other container families, and uniqueness within the designated family. The
location and destroyed cases require no container. A location additionally names
existing content. The unique owner field distinguishes these last two cases.

`itemAt_unique` deliberately concludes `o1 = o2` **or** that both descriptions are
unlisted. This is compatible with the entry's explicit assumption: two hypothetical
unlisted descriptions cannot be disambiguated by containers alone. It is not an
unconditional equality theorem about arbitrary `ItemAt` witnesses. The actual
world still has one `owner i`, and `ItemsOk` ties the container facts to it.

`EquipOk` requires in-range weapons and armor to be owned by the wearer, to exist,
and to fit the weapon classification or armor slot (`World/Ownership.lean:56`).
The weapon ownership theorem assumes a valid world and an in-range wearer; armor
ownership is present directly in `EquipOk`, and `moveItem_equipOk` preserves both
equipment forms. These hypotheses describe a valid pre-state and are inhabited;
they do not assume the requested post-state result.

`moveItem` refuses nonexistent/destroyed items and destinations without room. It
checks room after detachment, so moving within an already-full container does not
manufacture an extra item. Detachment removes the old listing and clears matching
equipment; attachment inserts exactly the destination listing and updates the
owner. `moveItem_effect` establishes the requested owner and every other owner,
while `moveItem_itemsOk` and `moveItem_equipOk` establish the full postconditions.
`Frame` covers every field except the six item/container/equipment fields the
operation can write (`World/Effects.lean:104`). Refusal returns no successor;
there is no intermediate committed world in this pure primitive.

The positive controls inhabit a valid world with three players, three weapons,
one band and money. Independent closed probes move an equipped weapon to another
player, a band store, a content location and a dwelling; the first explicitly
checks that the old weapon and carried reference disappear. A group-to-player
move removes the stored listing. Armor creation, fitting and subsequent move
controls check that the former wearer's slot clears. A nonexistent dwelling refuses.
`weakMove_breaks_ownership` retains the negative control: changing only owner and
destination listing violates `ItemsOk` because the old listing survives.

Historical owner records are excluded from location predicates and state, as the
registered contract requires; no claim about preserving their contents follows.
The approval covers the ownership mathematical statement with the entry's
explicit assumptions. Dwelling-driver coverage and Native ownership preservation
remain unverified.

## WLD-03

All eleven declarations were inspected: `transfer_conserves`, `mint_moneyOk`,
`sink_moneyOk`, `holdings_set`, `transfer_valid`, `mint_valid`, `sink_valid`,
`valid_money_identity`, `mint_counts_once`, `sink_counts_once` and `transfer_frame`.

`holdings` sums wallets, all indexed group purses, dwelling hearth money and
bounties (`World/Economy.lean:21`). Dissolved groups have zero purses under
`GroupsOk`. `MoneyOk` is exactly the registered aggregate equation. The holder
range predicates and amount bounds prevent nonexistent holder writes, underflow
and out-of-envelope successful balances. A self-transfer reads its destination
after debit, so it conserves the original balance.

`transfer_conserves` assumes `MoneyOk w` and an actual successful `transfer`, and
proves `MoneyOk w'`, unchanged aggregate holdings, and all three unchanged
accounting counters. `holdings_set` proves the summation update equation for
every holder family. The mint/sink validity theorems preserve the other predicates;
their counting theorems assert that one successful invocation increments its own
counter by exactly its named amount and preserves the initial and opposite
counter. They do not assert replay idempotence or an event-identity ledger; neither
appears in WLD-03's statement. Ordinary money operations may execute repeatedly.

Closed positive probes cover a transfer, self-transfer, wallet mint and sink,
dwelling mint and bounty mint. Insufficient transfer/sink and an overflowing mint
refuse. The weak-credit and partial-debit controls violate the money equation,
showing that it detects value introduced without a source or removed without a
sink.

The equal-and-opposite mutation in `unrelated_balance_mutation_passes_transfer_frame`
is retained: wallet 2 rises from 20 to 21 while the band purse falls from 5 to 4,
and `ValidB` and the nonbalance `TransferFrame` still hold. This is a counterexample
to using aggregate validity and the nonbalance frame as a per-holder transfer
specification. It is not a counterexample to `transfer_conserves`, whose antecedent
requires the actual `transfer` function. WLD-03 expressly states aggregate
accounting, so approving that exact mathematical statement does not approve an
unwritten indexed frame or financial-event identity theorem. No Native accounting,
dwelling projection or actual-source completeness is certified.

## WLD-05

All eight declarations were inspected: `apply_valid`, `run_valid`,
`runPrefix_valid`, `stepAct_valid`, `runActs_valid`, `applyTurn_valid`,
`failed_act_changes_nothing` and `committed_act_persists`.

The first six preserve `Valid`. The last two are the exact recursive equations
for error/success branches of `runActs` (`World/Contracts.lean:109`). They prove
that the caller resumes a refused act from its old world and continues a successful
act from its returned world. The concrete purse witness is satisfiable: a transfer
of 3 survives the subsequent failed transfer of 100, yielding wallet 7, purse 8,
failure at act 1 and a successfully started wait.

The pure `Option World` primitive convention excludes exposing an intermediate
post-state on `none`; the bundle fold discards its successor on error. This does
not prove the requested exact full effect and failure contract of every atomic
primitive. The model has thirteen effect constructors, six instant acts and five
refusal classes; its registered lemmas do not characterize arbitrary expected
effects, failure precedence, integrity failures or each inventoried inventory
primitive. The public profile explicitly distinguishes refusals, integrity panics,
saturation and clamping. Validity is compatible with many incorrect effects.
Accept the model transaction convention and the non-atomic turn witness only as
smaller results; leave the whole subject unsupported.

## WLD-06

All seven declarations were inspected: `dead_cannot_start`, `busy_cannot_start`,
`dead_turn_refused`, `die_effect`, `die_valid`, `apply_alive` and `run_alive`.

The dead-actor guard returns the original world with no act failures or events and
the specific `invalidParams` action failure. `beginEpisode` refuses a dead or busy
actor. `apply_alive` and `run_alive` prove that no successful effect trace makes a
previously dead player alive; they do not depend on `Valid`.

`die_effect` says exactly that membership becomes absent, life becomes false and
the episode becomes absent. `die` leaves the band and calls `markDead`
(`World/Algebra.lean:36`). It has no heirs argument, released-attack state,
encounter settlement or history. The independent closed death probe keeps weapon
0 carried and owned by player 0 after that player is dead. Thus this death model
does not express the profile's item inheritance/location release sequence,
pending-obligation settlement or complete history. The named profile death clauses
also include wake invalidation and body/life coherence that are outside these
postconditions. Dead-actor and no-revival results are valid, but they cannot approve
the remaining clauses of the registered subject.

## WLD-12

All twenty declarations were inspected: `apply_valid`, `run_valid`,
`runPrefix_valid`, `run_append`, `transfer_frame`, `moveItem_frame`, `apply_alive`,
`run_alive`, `createItem_valid`, `leave_valid`, `die_valid`, `stepAct_valid`,
`runActs_valid`, `applyTurn_valid`, `transfer_preserves_time`, `valid_locations`,
`transfer_trace_frame`, `apply_footprint`, `run_footprint` and
`runPrefix_footprint`.

The successful-trace lemmas require an actual successful `run`; the prefix lemmas
cover the state retained on refusal. `run_append` composes through `Option.bind`
and makes no false rollback claim. Invariant and no-revival composition is proved
for arbitrary finite lists of the thirteen modeled effects.

`EffectField` represents all 35 top-level World fields. `Effect.writesField`
computes conservative static write sets, and `EffectFootprint` preserves exactly
fields whose write bit is false (`World/Footprints.lean:12`). The trace lemmas
compose the union of those write sets. The transfer frame now contains time and
every nonbalance field; the item frame contains every field outside its six item
fields. These are useful and correctly quantified composition theorems.

However, a transfer between wallets marks the entire wallet function writable.
Consequently the generic footprint says nothing about wallet 2 when wallets 0
and 1 are the endpoints. The inhabited equal-and-opposite corruption described
above preserves aggregate validity and the nonbalance transfer frame while changing
an unrelated holder. It must not be dismissed as Native-only debt or erased by a
new assumption. The wallet-omission negative also correctly shows why removing
wallets from the write set would be false.

Furthermore these lemmas establish only the seven named predicates of `Valid`
and the model constructors. Inventory stack, stock, part and dwelling-store
transformations, the full death lifecycle and retained-body ownership are absent
from the effect type and invariant conjunction. Neither whole-field footprints
nor the universal finite-list quantifier close those omitted obligations. The
registered "unrelated state" and "every inventoried in-scope constructor" clauses
therefore remain unsupported. No whole-subject certificate is approved.

## Verification and limits

The review inspected the elaborated types of all 62 registered declaration
references for these candidates, comprising 50 distinct declarations, and the
transitive World semantic definitions in `State`, `Ownership`, `Economy`,
`Commitments`, `Lifecycle`, `Effects`, `Bands`, `Algebra`, `Footprints`, `Trace`,
`Acts`, `Check` and `Init`. Concrete definitions and controls in `Witnesses`,
`Weakened` and registered `ReviewRegressions` were inspected as Lean evidence,
without reading the earlier review documents.

The focused command passed on the coordinator's frozen read-only artifact:

```sh
cd /home/josh/d/aincrad2/.work/wt/review-codex/verification/lean
TMPDIR=/home/josh/d/aincrad2/.work/wt/formal-world/.work/tmp \
  lake env lean \
  /home/josh/d/aincrad2/.work/wt/formal-world/.work/tmp/formal-world/Types.lean
```

The probe printed every candidate type and checked 22 additional closed examples
with ordinary kernel-reduced `decide` or explicit proofs. An initial probe failed
because its unused pretty-printer option was unavailable; removing that option
made the same semantic checks pass. No source theorem or definition changed.

This lane ran no Lake build, fresh kernel replay, audit executable, Rust build,
Native test, conformance suite, benchmark or release gate. The coordinator's proof
artifact was used for elaboration; this command does not replace the separate
whole-closure axiom and fresh-replay gates. Exact review-subject identity binding
and reviewer admission are separate follow-up work, required before any approval
certificate is written.

## Exact subject binding

The follow-up binds the approvals above to the current exported WLD-02 and WLD-03
subjects under reviewer `formal-world-current`. The exporter supplied the complete
subject objects in `a2-verification-review-subjects/1`; each certificate copies its
object exactly, including the ordered eight or eleven formal declarations and
their semantic registry fingerprints. No identity was reconstructed manually and
no historical approval was reused.

The current contract statements, assumptions, declaration lists, dependencies,
profile IDs and implementation-symbol mappings were compared with the reviewed
worktree using `jaq`; both candidate records were equal. Exact subject equality,
reviewer identity and the `a2-verification-review/1` certificate shape were checked
with `jaq`. The only new certificates are `WLD-02.json` and `WLD-03.json`.

This binding changes no verdict, claim or evidence status. In particular WLD-03's
registered model-proof status remains unsupported, while its instance-proof status
is the existing candidate basis. Approval of its literal aggregate mathematical
statement does not certify an indexed frame, Native source completeness or any
release. WLD-01, WLD-05, WLD-06 and WLD-12 still receive no approval certificate.

## Retained rejected decisions

WLD-01, WLD-05, WLD-06 and WLD-12 now each have an exact-subject decision record
under reviewer `formal-world-current`, with `decision: rejected`. These records
retain the unsupported whole-statement verdicts and their reasons above; they
grant no model approval, Native credit or qualification. A matching rejected
record is a completed rejection and intentionally fails an approval requirement,
rather than reporting that the independent review has not run.

Their subject objects were copied exactly from the current retained-subject export
in `a2-verification-review-subjects/1`. All four objects equal the same subjects in
the earlier current-subject export, and the current statement, assumptions,
declarations, dependencies, profile and implementation-symbol fields equal the
reviewed fields. No hash was reconstructed or historical decision reused. The
export's old reviewer metadata does not supply this decision: the fresh reviewer
is explicitly `formal-world-current`.

`jaq` checks exact subject equality, certificate shape, decision, reviewer and
ordered theorem names for all four records. Their canonical ID Markdown paths
already exist in both the review worktree and the current root; none was read,
overwritten or used as evidence. This follow-up changes only the four new JSON
records and this binding explanation. No status, claim, source, proof, profile or
registry changed, and no build or qualification check was run.
