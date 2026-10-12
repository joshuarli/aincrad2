# INF-03 review

## 1. Contract
A decision depends only on the permitted view, the permitted static knowledge, the controller's memory and explicit randomness: changing hidden content moves no decision (hidden reads through content, caches, helpers, globals; X9).

## 2. Statement
Registered: `decision_noninterference`, `decision_ignores_hidden_content`, `decision_noninterference_content`, `decision_depends_on_authorized_datum`.

```
Decide Permitted Memory Random Result := (Key → Option Int) → Permitted → Memory → Random → Result
structure Content (Permitted Hidden : Type) where permitted : Permitted; hidden : Hidden
decision_noninterference : ∀ (decide : Decide P M R Res) p l a w1 w2, LowEquivalent p l a w1 w2 →
  ∀ s m r, decide (observe p l a w1) s m r = decide (observe p l a w2) s m r
decision_ignores_hidden_content : ∀ decide v (c1 c2 : Content P H), c1.permitted = c2.permitted → ∀ m r,
  decide v c1.permitted m r = decide v c2.permitted m r
decision_noninterference_content : (both) decide (observe … w1) c1.permitted m r = decide (observe … w2) c2.permitted m r
decision_depends_on_authorized_datum : ∃ decide : Decide Unit Unit Unit Int,
  decide (observe witnessPrecision witnessLayout 0 (witnessWorld 7 40 100)) () () ()
    ≠ decide (observe … 0 (witnessWorld 8 40 100)) () () ()
```

## 3. Verdict: vacuous
- The first three theorems hold for every function whatsoever of that type: they are congruence (`rw [observe_noninterference]`, `rw [hp]`). The argument types make the decision function unable to read hidden content or world state, so the statement is a restatement of the type signature. The statement itself says it is "the obligation the implementation must meet, not a property of one decision procedure". That obligation is not discharged by any theorem.
- Production's real inputs (read in `crates/agent`): `decide_view(view: &AgentView<'_>, content: &Content) -> Turn` (agent/actions.rs:1119), and `decide_counted_view` also takes `&DecisionTallies` (a write-only side channel). It takes the whole `Content`, not a "permitted" part; a split `Content{permitted,hidden}` does not exist in production. X9 and surfaces-findings F04 list hidden reads (`BossDef.location` ungated at guild_works.rs:43, `phases.len()`, encounter table of own location, untaught recipes). The theorem was already true when production violated it (I-F04), so it cannot detect the failure it is named for.
- Inputs missing from the model's list: the borrowed `AgentView` is not only the observation; it holds references to `Content`, `items: &[ItemInstance]`, `chronicle: &[ChronicleEvent]` and player stores and reads them lazily (`Relationships` borrowed memory projection reads `chronicle[event].time`, `Beliefs` reads `items[item].author`). The model flattens all of this into `Key → Option Int`. Inputs in the model that production does not have: `Random` (the production decision takes no random stream; no `rng::stream` outside tests in a2-agent), and `Memory` as a separate argument (production memory is `view.mind`, inside the view).
- Memory as a free hypothesis: "same controller memory" is assumed, but memory is itself derived from earlier observations; the single-step theorem does not say memory is equal in two low-equivalent histories (that is INF-12's trace statement, not model-proved).
- Disclosure: `Disclosure.lean` models disclosure events for observation, but no decision theorem uses them. `decision_noninterference` is one step with no events, so outcome disclosures cannot make decisions differ in the model.
- The non-vacuity theorem `decision_depends_on_authorized_datum` is a real (if trivial) control: a decision may depend on an authorized datum.

## 4. Preconditions
Satisfiable: `LowEquivalent` witnessed by `witness_equivalent_but_distinct`; `c1.permitted = c2.permitted` is satisfiable for any pair. Nothing about `Hidden` is required, so a `Hidden` type that differs is satisfiable, but also `Hidden` empty/unit is.

## 5. Weakened model
None registered ("negatives: none yet" in the register) and none in `Weakened.lean`. The wrong reading "the decision reads hidden content" cannot be refuted by any Lean theorem because such a function is not of type `Decide`. The only refuting evidence is the Rust content-mutation pairs (`content-boss-phase-thresholds`, `content-recipe-the-observer-was-not-taught`, `boss-room-unknown-to-the-guild-marshal`), of which 3 of 30 enumerated reads are driven.

## 6. Implementation mapping
`a2_agent::decide`, `decide_view`. Constrains: nothing in production. Model fields: observation (flattened), permitted content, memory, randomness. Not covered: `Content` reads (30 listed in `transitions/info.json`, 3 driven), `DecisionTallies`, `Deliberation` per-decision answer cache, any world-derived state in the borrowed view.

## 7. Findings
1. (high) The model-proof is a tautology about a function type and should not stand as evidence for INF-03; the contract is only evidenced by `conformance`. Correction: mark `model-proof` `not-applicable` for INF-03, or model the production dependency: a `Content` with a per-read `permitted : ReadSite → Bool` and a decision defined by a trace of reads, with a theorem that a decision whose read set is within permitted sites is invariant under hidden-content change (and the read set audited against `transitions/info.json`).
2. (high) The `Content` split is the model's own choice; production passes the whole `Content`. State the permitted subset as a property of production reads (an allowlist by field), not as a type.
3. (medium) `Random` is vacuous (no randomness in production decisions); drop it or note it, and add the borrowed chronicle/items reads to the input list.
4. (medium) Memory equality is assumed, not derived; add a statement over two histories with equal observation sequence.
