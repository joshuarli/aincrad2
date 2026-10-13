# INF-13 re-review

Re-review lane (decision X12) after `1e8e91e6`. Elaborated with `lake env lean`; production read at `crates/model/src/incident.rs:77-125`, `crates/model/src/impression.rs:20-70`, `crates/sim/src/impressions.rs`, `crates/sim/src/minds.rs`, `crates/protocol/src/{impression,observation}.rs`. Scratch mutants are in `.work/tmp/rr-info/B.lean` (not committed).

## 0. Previous findings

| # | Earlier finding | Status | Evidence |
|---|---|---|---|
| 1 | (high) Impression has no model | partly addressed | `impressionOf held about = ((held.filter (doer = about)).map key).take 4`, with `impression_depends_only_on_held` and `impression_support_bounded` (cap `impressionSupport = 4` matches `IMPRESSION_SUPPORT = 4`, `protocol/src/impression.rs:8`). But it is a stand-in: production's reading is driven by authored `ImpressionDef`s (kinds, source distance, `min_confidence`, `within_days`, target holder/friend, `at_least`, `roots`, `then`/`unless` clauses), the holder's friends and today's date, bounded by `impression_limit`; the cap of four applies to one impression's support, not to the number of impressions. `impression_depends_only_on_held` is true because `impressionOf` is a function of its argument. |
| 2 | (high) The independence theorems are definitional | partly addressed | `truth_changes_leave_claims` is now about an event step `applyClaim`, which is real progress, but it covers only truth events (`actDoneBy`, `otherLearns`). A step that reads the truth when a claim event arrives satisfies it (see 3). |
| 3 | (medium) `evidenceCount` uncapped vs production's four supporting roots | addressed | `arrive`/`gather`/`pieces` with `supportCap = 4`; `pieces_at_most_five` (proved by induction, axioms propext/Quot.sound) and `told_twice_then_second_root` (`[7]`:1, `[7,7]`:1, `[9,7,7]`:2, six distinct: 5, by `decide`). Against production: `support:[Option<EvidenceId>;4]`, `repeated` is true when the root is absent, equals `known_origin`, is in `support`, or `support.iter().all(is_some)` (`incident.rs:89`), which is `root = o ∨ root ∈ support ∨ 4 ≤ support.length`; pieces equal `known_origin` (0 or 1) plus filled support slots. The case "origin absent, a root arrives" differs in where the root is stored (support slot 0 in production, origin in Lean) but not in the count. |
| 4 | (medium) `Basis` loses payloads | partly addressed | Still `told (by_ : Observer)`, `read`, `board` with no item or location. The "two tellers, one root" point is fine: `arrive` ignores the teller, as `take_in` keys the root by `EvidenceId`. |
| 5 | (low) No positive control | partly addressed | `told_is_held_as_a_claim` shows a telling puts the incident at the head of the hearer's list with basis `told` and `heldAsAct = false`; there is no theorem that a differing teller content moves the hearer's incident, nor a negative. `negatives` is still `[]`. |

## 1. Contract
A told incident, an impression and a presumed entry are the holder's claim and never reveal the act's truth or another's real knowledge; copies of one root are one piece of evidence; the holder's presumption is never corrected from truth. (The register statement drops the last clause; `truth_changes_leave_claims` covers it for truth events.)

## 2. Statement
```
truth_changes_leave_claims : ∀ w e, ((∃ act doer, e = actDoneBy act doer) ∨ (∃ who k v, e = otherLearns who k v)) →
  (applyClaim w e).held = w.held ∧ (applyClaim w e).presumed = w.presumed ∧ (applyClaim w e).answers = w.answers
told_is_held_as_a_claim : ∀ w teller hearer i, ∃ held,
  (applyClaim w (told teller hearer i)).held hearer = held :: w.held hearer ∧ held.basis = .told teller ∧ held.heldAsAct = false
impression_depends_only_on_held : w1.held holder = w2.held holder → impressionOf (w1.held holder) about = impressionOf (w2.held holder) about
impression_support_bounded : (impressionOf held about).length ≤ impressionSupport
another_answer_leaves_the_pair : ¬(p = f ∧ q = t) → (applyClaim w (answered f t accepted)).answers p q = w.answers p q
copy_of_a_held_root_adds_nothing : (e.origin = none → e.support = []) → (e.origin = some r ∨ r ∈ e.support) → arrive e r = e
a_new_root_adds_one : e.origin = some o → r ≠ o → r ∉ e.support → e.support.length < supportCap → pieces (arrive e r) = pieces e + 1
pieces_at_most_five : ∀ roots, pieces (gather roots) ≤ 5
told_twice_then_second_root : pieces (gather [7]) = 1 ∧ … [7,7] = 1 ∧ … [9,7,7] = 2 ∧ … [1,2,3,4,5,6] = 5
```

## 3. Verdict: weaker-than-the-contract
- Evidence limb: says the contract (and matches production's cap) at the incident level.
- Claim limb: the statement does not exclude a claim step that reads the truth. In scratch I defined `applyClaimLeaky`, identical to `applyClaim` except that `told` stores `{ i with doer := w.actDoer i.key, basis := .told teller }` (the hearer's incident corrected from the true doer). Kernel-checked: (a) the leaky step satisfies the `truth_changes_leave_claims` conclusion for every truth event; (b) it satisfies the `told_is_held_as_a_claim` conclusion (basis `told`, `heldAsAct = false`); (c) two worlds with equal `held` and different `actDoer` hold different incidents after one `told` (`leaky_reveals_truth`). The statement that does separate the real step from the leak holds of `applyClaim` and is one line (`real_told_independent_of_truth : w1.held = w2.held → (applyClaim w1 (told …)).held = (applyClaim w2 (told …)).held`, proved in scratch) but is not registered. The same hole exists for `presumes` (a step that sets the entry from `knows`).
- Impression limb: a toy reading; no statement ties it to production's clauses, and the independence statement is a function-of-its-argument fact.
- Presumed limb: the model is one `Option Int` per (holder, other, key) with an arbitrary `presumes` event. Production keeps a ring of `Presumed{what: Fact|Incident, when}` bounded by `presumed_limit`, written on both sides of a telling (`presume_told`) and from witnessing (`presume_from_witnessing`). None of that is in the model.
- "Root" has two meanings in production: `take_in` keys a root by `EvidenceId{actor, at}`, while an impression's `met` dedups roots by `actor` only; the model has one `root : Nat`.

## 4. Preconditions
Satisfiable: `copy_of_a_held_root_adds_nothing` needs a held root (`[7,7]`); `a_new_root_adds_one` needs `r ∉ support` and room (`[9,7,7]`), kernel-checked by `decide`. `truth_changes_leave_claims` quantifies over truth events, which exist; `leaky_reveals_truth` also supplies two worlds with equal `held`. `copy_of_a_held_root_adds_nothing` assumes `origin = none → support = []`, an invariant the model's `arrive` preserves.

## 5. Weakened model
None registered (`negatives: []`). My scratch mutant `applyClaimLeaky` survives every registered theorem, which is the cheapest counterexample to the claim limb. Rust side: `told-incident-held-as-act` (register: `mutation-detection` pass); no injected mutation counts a copy twice or corrects a presumption from truth.

## 6. Implementation mapping
`a2_model::incident::IncidentStore::take_in`, `a2_model::impression::Reading`, `World::read_impressions`, `World::presume_told`, `World::note_answer`. Surfaces: `Incident` (sourced-belief/exact), `Impression.support`, `Presumed.what/when`, `answers`, `ReasonRef::Impression/ExpectedAnswer`. Not constrained: `confidence`, `hops`, `evidence.prior_receipts`, `repetitions`, `learned`, `status`, the nearer-source root swap, the impression clauses, the presumed ring and its limit, per-proposal-class answer counts with `answer_prior`, and `ReasonRef::Event` causal pointers (F07).

## 7. Findings
1. (high) Register `truth_changes_leave_claims` as it stands but add and register `told`/`presumes` independence: for two worlds with equal claim stores (`held`, `presumed`, `answers`) and any non-truth event, the resulting stores are equal; add `applyClaimLeaky` to `Weakened.lean` and refute it. Today a truth-reading claim step passes all registered theorems.
2. (medium) Impression model is a stand-in; either model one clause (kinds, at_least, roots, limit) from production or say that the limb is conformance only (owner-crate paired tests).
3. (medium) Presumed ring, `presumed_limit`, `when`, the incident variant and the two-sided write are not modeled; record them as assumptions.
4. (medium) Two notions of root (EvidenceId vs actor); name them in the assumptions.
5. (low) The register statement dropped R1's last clause ("the holder's presumption is never corrected from truth").
6. (low) `Basis.read`/`board` drop their payload.
