# REL-05 re-review

## Previous findings

Earlier verdict `weaker-than-the-contract`, 4 findings (2 medium).

1. `-0` divergence (medium). **Addressed.** `Json.readNumber` now throws `.syntax` when `neg && mag == 0`.
   Re-evaluated `Json.parse` (scratch `.work/tmp/rr-release/chk.lean`): `{"release_format":-0}`, `[-0]`, `[-0 ]`
   are all `syntax`; `[0]`, `[-1]`, `[18446744073709551615]`, `[-9223372036854775808]` are `ok`;
   `[-00]`, `[-]`, `[1.0]`, `[1e2]`, `[0e0]`, `[-0.0]`, `[18446744073709551616]`, `[-9223372036854775809]`
   are `syntax`. Recipe `json-negative-zero` exists (`"players":-0`); my run of `release-corpus` gives production
   `invalid-json-build-inputs`, reader `invalid-json-build-inputs`. The mapping is to `UniqueKeys` having no
   `visit_f64`, so serde_json's float reading of `-0` is refused in the prepass. The `controls` position is
   covered by the same reader path (a single `readNumber`), not by its own recipe.
2. Statement is helper-level (medium). **Partly addressed.** The register now says exactly what is proved
   (`validateCore_ok`, `closed`, `uint`, `parse_whole_document`, `checkFresh` iff, `buildMembers` no duplicates),
   states "the reader's refusal of duplicates is NOT proved of the reader", lists what is checker-run only, and
   sets `model-proof: inconclusive` (was `pass`). That is the "narrow the register" alternative and it is
   honest. None of the composition theorems asked for exists: no token grammar of `readNumber`, no theorem that
   `decodeManifest/Inputs/Calibration` apply `closed` at every level, no relation of `readObject` to
   `buildMembers`, no format theorem for `validateInputs`, `validateCalibration`, `Pack.headerError`.
3. Two-pass equivalence by inspection (low). **Addressed as a labelled conformance claim**: the register gap says
   production's two-pass order is "reproduced for the faults of the corpus".
4. Pack-body and trailing-pack faults (low). **Partially addressed**: Release admission now decodes
   World once, applies its selected graph checks, and carries the resulting budget through the other
   five readers. Retained real-pack guards show pooled total refusals at Telling and string-byte
   refusals at Narration even though each pack succeeds under the same limits on its own; a wire-valid
   invalid World graph precedes later Battle EOF, trailing, and budget refusals. This is model-route
   evidence only: the corpus and native loader were not rerun here, and World phase-four/runtime
   validation remains outside the slice.

## Contract

"Decoding and manifest parsing refuse wrong formats, duplicate and unknown fields, malformed integers and
trailing bytes." (duplicate keys after escape decoding; full signed/unsigned ranges)

## Statement

```
Json.parse_whole_document : ∀ d v, parse d = ok v → ∃ i, readValue d 0 0 = ok (v, i) ∧ ¬ skipWs d i < d.size       [propext]
Json.checkFresh_ok_iff : ∀ seen key, checkFresh seen key = ok () ↔ key ∉ seen.toList.map (·.1)
Json.buildMembers_nodup : ∀ kvs seen out, (seen.map (·.1)).Nodup → buildMembers seen kvs = ok out → (out.map (·.1)).Nodup
closed_rejects_unknown : ∀ ms allowed k, k ∈ ms.map (·.1) → k ∉ allowed → closed (obj ms) allowed = none
closed_accepts_known   : ∀ ms allowed, (∀ k ∈ ms.map (·.1), k ∈ allowed) → closed (obj ms) allowed = some ms
uint_domain : ∀ bound n v, uint bound v = some n ↔ v = JV.int ↑n ∧ n < bound
validateCore_ok : ∀ m, validateCore m = ok () → m.entries.map (·.role) = Role.all ∧ (∀ e ∈ m.entries, path/format/canonical length/limit) ∧ sum ≤ maxTotalBytes ∧ engineError m.engine = none
core_witness : validateCore {format := 1, ..., entries := Role.all.map ...} = ok ()
```
Standard axioms only; no `sorryAx`.

## Verdict

`weaker-than-the-contract`. The register is now honest about it (model-proof `inconclusive`); the theorems are
unchanged and are lemmas about helpers, not about the refusals the sentence names. The reader (`readValue`,
`readArray`, `readObject`) is `partial` and opaque to every theorem; `readString` and `readNumber` are total and have
no theorem. Specifically unstated: integer token syntax and range ("full signed/unsigned ranges" has no
statement; signed values appear only as decimal strings), escape decoding, duplicate refusal as the reader
performs it, unknown-field refusal at every object level, trailing data other than whitespace after one JSON value,
and the format checks of the two JSON documents and the six pack headers. Those are checker-run through the
corpus and the model/production agreement on about fifty recipes.

## Preconditions

`closed_rejects_unknown`: `k` an actual key not in `allowed` (instantiated by `open_object_accepts_unknown_field`).
`uint_domain`: unconditional iff. `validateCore_ok`: hypothesis inhabited by `core_witness`; the witness has
`digest := ""` and `semantics := ""`, so it shows only that `validateCore` does not itself check digest form.
`buildMembers_nodup` needs a Nodup accumulator (the empty one).

## Weakened model

`last_wins_hides_repeated_key` refutes the shadow fold `buildMembers`, not the reader; `open_object_accepts_unknown_field`
is real. No weakened variant for integer syntax, trailing data, format checks, or `-0` (the exact bug found
earlier is guarded by a recipe only).

## Implementation mapping

`a2_release::strict_json` (json.rs:35): serde_json prepass `UniqueKeys` (duplicate keys by decoded `String`,
`BTreeSet::insert`), `scanner.end()`, then the typed pass with `deny_unknown_fields` on every schema struct, then
`typed.end()`. `ReleaseCore::validate`, `PayloadEntry::length`, `BuildInputs::validate`,
`EffectiveCalibration::validate` (schema.rs). Re-read against `Schema.lean`: `closed` key lists, `uint` widths
(u32 → 2^32, players u16, floors u8), optional keys defaulted to null, subsystem list, `class = "authored"` all
match. Accept set of the reader is larger in one declared place: `profile.controls` is an untyped tree to the
reader (production: typed `CalibrationProfile`, `deny_unknown_fields`, invalid-json on an unknown or out-of-range
control). No recipe records this divergence (no entry of `recipes.jsonl` mentions controls; the corpus has no
operation that recomputes the profile digest after editing controls).

## Findings

1. Statements remain helper-level (medium; honestly labelled). Composition theorems as listed above; the
   cheapest first is the token grammar of the already total `readNumber` and a theorem that `readObject` fails
   with `.duplicate` exactly when `checkFresh` does (make it call `buildMembers`).
2. Reader accepts what production refuses for `controls`, unrecorded (low). Add a recipe (needs a profile-digest
   rebind op) with an unknown control, expected `rust: invalid-json-effective-calibration`, `reader: applied`.
3. "Full signed ranges" in the contract has no statement (low): only unsigned bounds are proved; the signed i64
   range lives in `readNumber` and a typed field `value_decimal` (a string) parsed by `parseI64`.
4. Statement quality (info): the register `formal` list still places `validateCore_ok` and `core_witness` under
   REL-05 and REL-07 both; only the former concerns this contract.
