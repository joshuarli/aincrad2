# INF-01 review

## 1. Contract
Every controller-visible field has a policy class, provenance, precision and ordering rule; a field or variant added to a registered type fails coverage until it is classified.

## 2. Statement
Registered `formal`: `Aincrad.Information.mustAgree_sound`, `mustAgree_complete` (depends: `visibility`, `InfoClass`, `Relation`, `mustAgree`). `#check` of the elaborated types:

```
mustAgree_sound : ∀ (p : Precision) (c : InfoClass) (r : Relation) (d : Bool) (ch : Change) (v1 v2 : Int),
  ChangedBy p ch v1 v2 → mustAgree c r d ch = true →
  LowEquivalent p (oneLayout c) 0 (oneWorld r d v1) (oneWorld r d v2) ∧
  observe p (oneLayout c) 0 (oneWorld r d v1) = observe p (oneLayout c) 0 (oneWorld r d v2)
mustAgree_complete : ∀ p c r d ch v1 v2, ChangedBy p ch v1 v2 → v1 ≠ v2 → mustAgree c r d ch = false →
  observe p (oneLayout c) 0 (oneWorld r d v1) ≠ observe p (oneLayout c) 0 (oneWorld r d v2)
```
Axioms: `propext`, `Quot.sound` only.

## 3. Verdict: weaker-than-the-contract
- The theorems are about one-datum layouts (`oneLayout c`, key 0) and say that the model's expectation function `mustAgree` agrees with the model's projector. Nothing in them mentions fields, a registered type, coverage, provenance, ordering or a new variant failing coverage. "Every key has a class" holds by the type of `Layout.cls : Key → InfoClass`, so the only totality content is the exhaustive `match` in `visibility` over eight classes, which is totality over classes, not over fields.
- Precision and ordering are not representable: `Precision` is one `width` for the whole layout, there is no per-key precision, no ordering rule, no provenance. `surfaces.json` has per-field precision (exact 1713, banded 27, count 17, presence 18) and about 75 distinct ordering strings. The Lean model cannot even say "count" or "presence".
- `mustAgree` is defined from `visibility`, exactly as `observe` and `LowEquivalent` are. Soundness and completeness are therefore the same table read twice (see INF-02 verdict). They validate the driver's expectation oracle against the model projector, not the register.
- The real evidence for this contract is `checker-run` (coverage). The `model-proof: pass` adds nothing to it and should not be cited for "every field classified".

## 4. Preconditions
Satisfiable (checked in scratch): `ChangedBy ⟨25⟩ .withinBand 0 1`, `ChangedBy ⟨25⟩ .beyondBand 0 25`, `mustAgree .privilegedDiagnostic .stranger false .beyondBand = true`, `mustAgree .ownState .holder false .beyondBand = false`. Caveat: with `Precision.width = 0`, `ChangedBy _ .beyondBand` is unsatisfiable (every value is band 0), so for width 0 the `beyondBand` rows are vacuous; the registered cases use width 25 so this is harmless.

## 5. Weakened model
No `Weakened.lean` theorem targets INF-01 (the registry lists none). A wrong reading "classes exist but a field may be unclassified" has no model refutation, only the Rust coverage check. The positive control is the `complete` half: `mustAgree=false` forces a moving observation, which is real for the model projector.

## 6. Implementation mapping
Surface intended: all of `surfaces.json` (274 types, about 1,700 fields). The Lean statement constrains none of these directly. The register has eight classes, which match the eight `InfoClass` names one to one, but the (class, precision) pairs in the register do not map to the Lean `visibility` table:
- 239 of 276 `authorized-perception` fields are `exact`; Lean shows `authorizedPerception` at most `banded`.
- 341 of 342 `explicitly-shared` fields are `exact` and are shown to any attended person (`PerceivedPlayer.spouse/group/rank/party/raid`, "Public marriage", "Badge seen"); Lean shows `explicitlyShared` only to `holder` or `recipient` and hides it from a `perceiver`.
- 90 `consequence-disclosure` fields (all of `ActionOutcome`, `failures`) are always shown to their holder; Lean shows them only after a `disclose` event.
So the register's classification and the model's policy are two different tables sharing class names. Sample checks against Rust: `PerceivedPlayer.asked_turnback` (protocol/src/observation.rs `pub asked_turnback:bool`, filled from `p.nerve.course.asked_turnback` at sim/src/observation.rs:146) is classed `authorized-perception`/`exact` while its own note says LEAK-CANDIDATE and it is not perceivable (misclassification, see Findings). `Incident.doer` (`sourced-belief`/`exact`) matches the Rust `Incident` struct (holder's own claim; no `learned_event` field). `ReasonRef::Event` is `remembered-observation` although its note records it can cite an event the viewer is not party to (F07).

## 7. Findings
1. (high) Register classes and Lean policy disagree on precision and relation for the largest classes (above). Correction: either give `Layout` a per-key `Visibility` ceiling taken from the register (so `authorizedPerception`/`exact` is expressible), or restrict the model claim to the nominated secrets and say it does not cover the rest.
2. (high) The model-proof does not state field coverage. Correction: drop `model-proof` from INF-01's `evidence` (keep `checker-run`), or add a theorem over a `Layout` built from the register: every key has `(class, precision, ordering, provenance)` and `visibility` is a function of those.
3. (medium) 36 non-privileged fields carry LEAK-CANDIDATE notes while classed as authorized; per R9 this is "classifying a visible leak as authorized to pass". Correction: reclassify `asked_turnback`, `weapon` durability and `Event._0` as `privileged-diagnostic` (turning them into open findings) or remove the leak note with evidence.
4. (low) `ChangedBy .beyondBand` is unsatisfiable at width 0; require `0 < width` in `Precision`.
