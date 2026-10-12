# Information domain review summary (X12 lane rv-info)

Reviewed from the plain contracts, the elaborated statements (`lake env lean` on scratch files importing `Aincrad`), the Lean sources, `surfaces.json`, `surfaces-findings.md` and the Rust types. No Lean, register or Rust file was changed. Contracts with `model-proof: pass` are reviewed; INF-08, INF-09 and INF-10 have `model-proof` not-run or not-applicable (conformance only) and are not reviewed here.

| Contract | Verdict | Findings |
|---|---|---|
| INF-01 | weaker-than-the-contract | 4 |
| INF-02 | circular | 5 |
| INF-03 | vacuous | 4 |
| INF-04 | circular | 4 |
| INF-13 | weaker-than-the-contract | 5 |

No statement is `says-the-contract`. None is false or has unsatisfiable preconditions: every positive witness elaborates, and the weakened projectors named in `Weakened.lean` are refuted. The problem is what the statements are about, not that they fail.

## Three most serious concerns

1. **The noninterference theorem is true by construction (INF-02, INF-04, INF-13).** `LowEquivalent` does not mention `observe`, but both unfold the same `visibility` match. I proved in scratch `LowEquivalent ↔ (rel/disclosed equal) ∧ observe w1 = observe w2`, so the theorem is half of a definitional equivalence; a wrong `visibility` table would leave it true. INF-04 and INF-13 projectors are defined as field identity and proved by `rfl`. All production content sits in the paired-world conformance cases and the nominated secrets, not in Lean.
2. **The model policy is not the registered classification (INF-01, INF-02).** The Lean table shows `authorizedPerception` at most banded and `explicitlyShared` only to holder or recipient, with one global precision. The register has 239 of 276 `authorized-perception` fields `exact` and 341 of 342 `explicitly-shared` fields `exact` and shown to any attendee. Per-field precision, ordering and provenance are not representable; presence, count and key set are outside `World`, so presence/order/id-density leaks (F06, F13) cannot be stated. 36 non-privileged fields carry LEAK-CANDIDATE notes while classed as authorized (for example `PerceivedPlayer.asked_turnback` from another person's private nerve course, R9 "classifying a leak as authorized").
3. **INF-03 is a statement about a function type (vacuous).** `decision_noninterference` holds for every function of type `Decide`; the hidden/permitted content split is the model's own, while `decide_view` takes the whole `&Content` and borrows chronicle, items and stores through the view. It was true while production read hidden boss-room data (I-F04). The 30 content reads are 3 driven. Memory equality is assumed rather than derived from equal histories, and `Random` does not exist in production.

Smaller points: INF-13 has no model of impressions; `evidenceCount` is uncapped while production caps support at four roots; INF-01's `model-proof` does not state field coverage (its evidence is `checker-run`); `ChangedBy .beyondBand` is unsatisfiable at width 0; `Weakened.lean` lacks a banded-leak and a disclosure-ignoring mutant (I checked both are refuted in scratch).
