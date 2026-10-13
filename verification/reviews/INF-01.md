# INF-01 re-review

Re-review lane (decision X12) after the owning lane's correction in `1e8e91e6`. Written from the plain contract, the elaborated Lean (`lake env lean` on scratch files importing `Aincrad`), `surfaces.json`, the generator and the Rust types. No Lean, register or Rust file was changed.

## 0. Previous findings

| # | Earlier finding | Status | Evidence |
|---|---|---|---|
| 1 | (high) The register's classes and the Lean policy disagree on precision and relation for the largest classes | addressed | `Field` rows now carry the register's class and precision per field; `authorizes` shows `authorizedPerception` to holder and perceiver and `explicitlyShared` to everyone but a stranger; `cell` shows a field at its declared precision (exact fields are exact). Table.lean is generated from `surfaces.json`: my independent regeneration (python over `surfaces.json` and the Lean rows) gave 1775 rows each, 0 mismatches of (surface, type, name, class, precision, leak); the generator's own `a2-verification info-table check` printed "is what the register generates" (exit 0); the class/precision counts in the `count_*` theorems equal a `jaq` group-by of the register (e.g. 239 exact authorized-perception, 341 exact explicitly-shared). Ten sampled fields across classes (`SelfStatus.col/hp/stress` own-state/exact, `PerceivedPlayer.nerve_band` authorized/banded, `.missing_parts` authorized/presence, `.spouse` shared/exact, `Incident.doer`, `BeliefStatus.confidence` sourced/exact, `GameHere.head` authorized/exact leak, `Receipt.position` privileged/exact, `ActionOutcome.encounters_won` disclosure/count) match their Rust definitions in `crates/protocol/src/observation.rs` and `crates/sim/src/observation.rs`. |
| 2 | (high) The model-proof does not state field coverage | addressed | `model-proof` is `not-applicable`, `formal` is empty, evidence is `checker-run`. I ran `a2-verification info-coverage` (274 types, 1775 fields, 0 gaps) and then added a field to `NerveStatus` and a variant to `ReasonRef` in a scratch copy of `crates/` (`--root`): two `GAP ... not classified` lines, exit 1. |
| 3 | (medium) LEAK-CANDIDATE fields classed as authorized (R9 "classifying a visible leak as authorized") | not addressed | 43 fields carry the note, 39 of them non-privileged (the earlier count was 36): e.g. `PerceivedPlayer.asked_turnback`, `.weapon`, `EquipmentStatus.durability`, `GameHere.head`, `TheftChoice.good`, `CombatView.Perceived.species/side`, every `EventId`/`CommitmentId` of F06. They are now flagged `leak := true` in the table and counted by `leak_candidates`, which keeps them visible, but no definition reads `leak`: `authorizes` treats them as authorized, so the model declares them shown and cannot fail on them. Nothing was reclassified or turned into an open finding. |
| 4 | (low) `ChangedBy .beyondBand` unsatisfiable at width 0 | not addressed | `BandWidth` has no positivity field; `ChangedBy` for banded beyond-band is `band v1 ≠ band v2`, unsatisfiable at width 0. The adapter uses 25, so it is harmless, and the hypothesis only guards a case the model answers conservatively. |

## 1. Contract
Every controller-visible field has a policy class, provenance, precision and ordering rule; a field or variant added to a registered type fails coverage until it is classified.

## 2. Statement
Registered `formal`: none. Evidence is `checker-run` (`info-coverage`, `info-table check`, the headline-types test); `model-proof` is `not-applicable`. The Lean artifact is the generated table:

```
table : List Field                          -- 1775 rows, generated
structure Field where surface type name : String; cls : InfoClass; precision : Precision;
                      ordering provenance : String; leak : Bool
table_length : table.length = 1775 := by decide
leak_candidates : (table.filter (fun f => f.leak)).length = 43
count_<class>_<precision> : ... = n          -- 20 theorems, equal the register's counts
```
No theorem relates the table to `authorizes`, `observe` or `LowEquivalent`; the INF-02 theorems quantify over any field list.

## 3. Verdict: honest-not-applicable
- The statement is a coverage property of the code against the register. A kernel theorem cannot state it, and the register no longer claims one. The `checker-run` evidence does what it says: it fails on an unclassified field or variant (shown by mutation), and Table.lean cannot drift from the register (the check fails otherwise; it is also a cargo test).
- What the checker does not establish is the correctness of the classification. The register says so (`gaps`: precision/ordering "present for every field but their content is not reviewed").
- `ordering` is a free string. 1332 of 1775 rows say `none`, including collection fields (`LocalPerception.vendors/routes/barred`, `SelfStatus.conditions/habits/injuries/skills/inventory`, `AgentView.Own.beliefs/incidents`); a "rule" of `none` for an `exact` list is not an ordering rule. No Lean definition reads `ordering` or `provenance`.

## 4. Preconditions
Nothing to satisfy: no theorem. The scratch mutation shows the check is not vacuous (it fails on a new field and a new variant). `witnesses` in the register still names `witness_equivalent_but_distinct`, which belongs to INF-02; with `formal` empty it witnesses nothing for INF-01.

## 5. Weakened model
Negatives: the register lists the historical `Receipt.item_kind` omission; my scratch field/variant additions are the live negative. Not covered: a field classed into the wrong class, a wrong precision, or an `ordering` of `none` on a list (none of these fails any gate).

## 6. Implementation mapping
`a2-verification info-coverage` (source scan plus exhaustive destructuring for ten headline types) over 274 types, 1775 fields; `info-table check`. The scanner reads source text, so a field added through a macro or generated type would be missed; the destructuring covers only the ten headline types.

## 7. Findings
1. (medium) 39 non-privileged leak candidates stay classed as authorized and are shown by the policy. Reclassify them as open findings (privileged or a narrower relation) or keep them off the "policy says shown" side; `authorizes` could read `leak` so the model is not silent.
2. (medium) `ordering` is `none` for collections; the "ordering rule" requirement is satisfied by a placeholder. Require a non-`none` ordering for every collection field, or state that order is not constrained.
3. (low) `witnesses` lists a Lean witness with no `formal` theorem; drop it from INF-01.
4. (low) `BandWidth` has no `0 < width` guard.
5. (low) `info-table check` is a cargo test and a command but is not part of `contracts check`; a stale table is caught only if that test or command is run.
