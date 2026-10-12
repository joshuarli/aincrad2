# INF-13 review

## 1. Contract
A told incident, an impression and a presumed entry are the holder's claim and never reveal the act's truth or another's real knowledge; copies of one root are one piece of evidence; the holder's presumption is never corrected from truth.

## 2. Statement
Registered: `incident_claim_independent_of_act`, `presumed_independent_of_real_knowledge`, `told_incident_is_not_the_act`, `read_and_posted_incidents_are_not_the_act`, `copy_of_one_root_adds_no_evidence`, `second_root_adds_one`, `told_twice_then_second_root`, `expectation_ignores_other_pairs`.

```
projectIncident w holder act := w.heldIncident holder act ; projectPresumed w holder other k := w.presumed holder other k
incident_claim_independent_of_act : ∀ w1 w2, w1.heldIncident = w2.heldIncident → ∀ holder act, projectIncident w1 holder act = projectIncident w2 holder act
presumed_independent_of_real_knowledge : ∀ w1 w2, w1.presumed = w2.presumed → ∀ holder other k, projectPresumed w1 holder other k = projectPresumed w2 holder other k
told_incident_is_not_the_act : ∀ doer by_ root, (Incident.mk doer (.told by_) root).heldAsAct = false     -- rfl
copy_of_one_root_adds_no_evidence : ∀ r rs, r ∈ rs → evidenceCount (r :: rs) = evidenceCount rs
second_root_adds_one : ∀ r rs, ¬ r ∈ rs → evidenceCount (r :: rs) = evidenceCount rs + 1
told_twice_then_second_root : evidenceCount [7] = 1 ∧ evidenceCount [7,7] = 1 ∧ evidenceCount [9,7,7] = 2
expectation_ignores_other_pairs : ∀ w1 w2 proposer addressee, w1.answers proposer addressee = w2.answers proposer addressee → expectedAnswer w1 proposer addressee = expectedAnswer w2 proposer addressee
```

## 3. Verdict: weaker-than-the-contract (and circular where it is strong)
- The three "independent of" theorems are definitional: `projectIncident`, `projectPresumed` and `expectedAnswer` are field projections of the holder's own store, and the truth fields (`actDoer`, `knows`) are never mentioned. Hypotheses `heldIncident`/`presumed`/`answers` equal are the conclusion. `expectation_ignores_other_pairs` has its hypothesis as its proof (`:= h`). They cannot fail for any definition of these structures.
- `heldAsAct` is the author's own table (`told/read/board ↦ false`); `rfl` proofs only restate it. Production's counterpart is `IncidentSource::distance()` (protocol/src/incident.rs: TookPart 0, Saw 1, Told 2, Read 3, Board 4) and the Lean `Basis` drops the `Read{item}`/`Board{location}`/`Told{by}` payload fields. The driver cross-checks the table by an oracle call (`info-held-as-act`), which is the only link.
- "Impression" is in the contract and in the register's symbols but has no Lean definition at all (grep: only a comment); "Impressions and presumed entries are covered by owner-crate tests; the adapter does not construct them". So one of three limbs is unmodelled.
- `evidenceCount` is the one theorem with content: a list-distinct count. It is compared to production's `known_origin + support` by `evidence-roots-0..4`, which is meaningful. Stated assumption: production caps supporting roots at four; `evidenceCount` is uncapped, so for more than five roots the model and production disagree and the statement would be false of production. The cases stay under it.
- Does not state that an incident's `doer`/`kind` fields in the view are unaffected by the true doer when the teller lied or the holder was told a different act; that is the paired-world test (`told-incident-is-not-the-act`, `another_persons_incidents_*` in sim/blindness_tests.rs), not a theorem.

## 4. Preconditions
Satisfiable: `copy_of_one_root_adds_no_evidence` needs `r ∈ rs` (`told_twice_then_second_root` is the concrete witness: `[7,7]`); `second_root_adds_one` needs `r ∉ rs` (`[9,7,7]`). Both kernel-checked by `decide`. For the independence theorems, any pair of `ClaimWorld`s with equal `heldIncident` and different `actDoer` is a witness (not constructed in Lean; trivially exists).

## 5. Weakened model
None registered (negatives "none yet"). A wrong reading "the view corrects a told incident from the true doer" would be a projector `fun w h a => (w.heldIncident h a).map (fun i => {i with doer := w.actDoer a})`; it contradicts `incident_claim_independent_of_act` only because `projectIncident` is defined as the identity, as in INF-04. No positive control exists for this domain in Lean (an authorized change moving the view is shown only in the Rust mutation cases). Mutation-detection is `pass` in the register for the Rust side.

## 6. Implementation mapping
`a2_model::incident::IncidentStore::take_in`, `a2_sim::World::apply`. Surfaces: `Incident` (all 11 fields `sourced-belief`/`exact`), `IncidentStatus`, `Presumed.what/when`, `RelationshipView.presumed`, `answers` (`remembered-observation`/`count`), `ReasonRef::Impression/ExpectedAnswer`. Sampled against Rust: `Incident{kind,doer,target,day,place,source,evidence,confidence,hops,learned,status}` has no learned-event field, consistent with the register; `IncidentSource::{Told,Read,Board}` exist as the register says. Fields not constrained by the theorems: `confidence`, `hops`, `evidence.support`/`prior_receipts`/`repetitions`, `learned`, `status`, `target`, `place`, `Presumed.when`, the `ReasonRef::Event` causal pointers (F07).

## 7. Findings
1. (high) Impression has no model: add `Impression` to the claim world with `support` incident keys and a statement that the view of an impression is a function of the holder's own incidents only.
2. (high) The independence theorems are definitional. Correction: define the projector over the full world (`actDoer`, `knows` as inputs of an update step) and state that the held store after a telling is a function of the telling and the holder's prior store only.
3. (medium) `evidenceCount` uncapped vs production cap at four supporting roots: state the cap (`min 5 …`) or bound roots in the hypothesis, so the model cannot disagree with production.
4. (medium) `Basis` loses `Read.item`, `Board.location`, `Told.by` equality (two tellers vs one root); copies "of one root" are modelled as equal `root : Nat` with no tie to a teller identity.
5. (low) No positive control: add a theorem that a teller's change of what they tell moves the hearer's incident.
