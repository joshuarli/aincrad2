# REL-05 review

## 1. Contract

"Decoding and manifest parsing refuse wrong formats, duplicate and unknown fields, malformed integers and trailing bytes."
Campaign table: duplicate keys after escape decoding; full signed/unsigned ranges.

## 2. Statement

```
Json.parse_whole_document : ∀ d v, parse d = ok v → ∃ i, readValue d 0 0 = ok (v, i) ∧ ¬ skipWs d i < d.size
Json.checkFresh_ok_iff : ∀ seen key, checkFresh seen key = ok () ↔ key ∉ seen.toList.map (·.1)
Json.buildMembers_nodup : ∀ kvs seen out, (seen.map (·.1)).Nodup → buildMembers seen kvs = ok out → (out.map (·.1)).Nodup
closed_rejects_unknown : ∀ ms allowed k, k ∈ ms.map (·.1) → k ∉ allowed → closed (obj ms) allowed = none
closed_accepts_known   : ∀ ms allowed, (∀ k ∈ ms.map (·.1), k ∈ allowed) → closed (obj ms) allowed = some ms
uint_domain : ∀ bound n v, uint bound v = some n ↔ v = JV.int ↑n ∧ n < bound
validateCore_ok : ∀ m, validateCore m = ok () → m.entries.map (·.role) = Role.all ∧
    (∀ e ∈ m.entries, e.path = e.role.filename ∧ e.format = e.role.format ∧ isCanonicalDecimal e.length = true ∧
        decimalValue e.length ≤ e.role.limit) ∧ (m.entries.map (decimalValue ∘ length)).sum ≤ maxTotalBytes ∧ engineError m.engine = none
core_witness : validateCore {format := 1, ..., entries := Role.all.map fun r => ⟨r, r.filename, "0", "", r.format⟩} = ok ()
```
Axioms: standard three at most; no `sorryAx`.

## 3. Verdict

`weaker-than-the-contract`.

The register says `model-proof: pass` for the whole sentence, but the theorems prove properties of helper functions, not of the refusals the sentence names:

- `Json.readValue/readArray/readObject` are `partial def`, so the reader as a whole is opaque to the prover; `readString` and `readNumber` are fuel-bounded and total but have no theorem. The only statement about `parse` is `parse_whole_document`, which unfolds the top-level `parse` (trailing whitespace only). It covers "trailing bytes" for JSON documents only.
- Duplicate fields: `buildMembers_nodup` is about `buildMembers`, a separate fold that the reader does not call (the reader inlines `checkFresh` in `readObject`; the register itself says "by inspection ... not proved of the partial reader"). `checkFresh_ok_iff` is a true iff for the helper. Nothing proves that `parse` returns `error (duplicate _)` for a document with a repeated key, after escape decoding.
- Unknown fields: `closed_rejects_unknown` is a lemma about the helper. No theorem says `decodeManifest`/`decodeInputs`/`decodeCalibration` apply `closed` at every object level; that is by reading `Schema.lean`.
- Malformed integers: `uint_domain` states the typed range (`0 ≤ n < bound`) for an already-parsed `JV.int`. Token syntax (leading zero, fraction, exponent, sign, range of i64/u64) is in `readNumber` only, without any theorem. "Full signed ranges" has no statement at all (signed values appear only as the decimal string of `value_decimal`, `parseI64`).
- Wrong formats: only the manifest entries (`validateCore_ok`) and, in REL-07's `inspect_accepted`, `release_format`. The build-inputs, effective-calibration and development-variant format checks (`validateInputs`, `validateCalibration`) and the six pack header checks (`Pack.headerError`) are not covered by any listed theorem.

Unlisted but important: the model's accept set is larger than production's. `Json.parse` accepts `-0` as the integer 0; production refuses it (see Findings 1).

BLAKE3: not used by this contract. `inspect` versus `into_execution`: not involved.

## 4. Preconditions

- `closed_rejects_unknown`: `k` among the object's keys and not allowed: satisfiable, `Weakened.open_object_accepts_unknown_field` instantiates it with `extra`.
- `uint_domain`: unconditional iff; `validateCore_ok`: hypothesis `validateCore m = ok ()` is inhabited by `core_witness`. The witness carries `digest := ""` and `id := ""`, so it shows only that `validateCore` does not check digest well-formedness (that happens in `decodeEntry`); acceptable as a witness of this function.

## 5. Weakened model

- `last_wins_hides_repeated_key`: a last-wins reader gives `[("k",1),("k",2)]` and `[("k",2)]` the same reading. Real, plausible bug (the `serde_json::Value` route that the production prepass exists to avoid). It is a counterexample to `buildMembers`, so it refutes the shadow fold, not the reader.
- `open_object_accepts_unknown_field`: `closed` with the allow-list check removed; real and plausible (`deny_unknown_fields` dropped).
- No weakened variant for integer syntax, trailing data, or the format checks.

## 6. Implementation mapping

Symbols: `a2_release::decode_json`/`strict_json` (json.rs:35, duplicate-key prepass then typed pass), `ReleaseCore::validate` (schema.rs:113), `PayloadEntry::length` (:88), `BuildInputs::validate` (:201), `EffectiveCalibration::validate` (:260), pack `from_bytes_bounded` for formats and `TrailingBytes`.

Exercised: about fifty recipes `json-*`, `entry-length-*`, `manifest-release-format-2`, `calibration-format-3`, `recipe-format-2`, `variant-*`, `pack-bad-*`; reader and production agree on class for all except the recorded `pack-trailing-*`, `pack-body-truncated-codex`, `pack-hostile-count-codex`, `calibration-players/floors-changed`, where the reader frames only.

Reader versus serde_json 1.0.151 (checked with scratch programs): invalid UTF-8 in strings, overlong and surrogate encodings, `\u0000`, lone and doubled surrogate escapes, `\/`, DEL, BOM, trailing commas, leading zeros, 2^63..2^64-1 as integers, 2^64 and below -2^63 as floats, nesting 127 accepted / 128 refused: the model and production agree. They disagree on `-0`.

Negative recipes sampled:
- `json-float-format-version` (`"format_version":1.0`): prepass `deserialize_any` → `visit_f64`, not implemented by `UniqueKeys` → `invalid_type`, `duplicate` is `None` → `InvalidJson{payload: "release.json"}` = `invalid-json-manifest`. Confirmed.
- `json-duplicate-escaped-build-inputs`: keys `"a"` and `"a"` decode to equal `String`s in `visit_map`, `BTreeSet::insert` fails → `DuplicateField`. Confirmed (reader and production agree).
- `entry-length-over-u64`: `length()` passes the canonical-decimal check, `parse::<u64>()` fails → `InvalidManifest("... exceeds u64")`, model reason `length-exceeds-u64`. Confirmed.

## 7. Findings

1. `-0` divergence (medium, behaviour). `serde_json` 1.0.151 parses `-0` as a float (`-0.0`; confirmed with `from_str::<u32>`, `<i64>`, `<Value>`), so the production prepass refuses any document containing it, in any position, as `invalid-json-<payload>`. `Json.readNumber` computes `v = -(0 : Int) = 0` and accepts it. `Json.parse "{\"release_format\":-0}"` evaluates to `ok (obj [("release_format", int 0)])`. Consequences (predicted from the model and from serde_json's behaviour, not run through the adapter): `"players": -0` is `invalid-manifest-selection-zero` in the reader and `invalid-json-build-inputs` in production; `-0` inside `profile.controls` is accepted by the reader (and canonicalised to `0` in the profile digest) and refused by production. The docstring "the reader states what the production reader accepts" is false at this edge, and no recipe covers it (`json-negative-unsigned` uses -1). Correction: in `readNumber` throw `.syntax` when `neg && mag = 0`; add recipes `json-negative-zero-manifest` (`release_format` -0) and `json-negative-zero-controls`; state in `readNumber`'s comment that serde_json turns `-0` and any integer outside i64/u64 into a float.
2. Statement is helper-level (medium). Either narrow the register `formal`/`status.model-proof` to "helper lemmas", or add composition theorems: (a) prove the integer token grammar of `readNumber` (it is already total) (`readNumber d i = ok (v, k)` iff the bytes are `-?(0|[1-9][0-9]*)` not followed by `.eE`, `v ≠ -0`, in range); (b) prove `decodeManifest v = some m → ` every object reached from `v` is `closed` (or a recursion on `JV` shape), and the same for the other two documents; (c) prove `parse` refuses a document whose object has two equal decoded keys by relating `readObject`'s accumulator to `buildMembers` (make `readObject` call `buildMembers`, or prove the fold equality); (d) add format theorems for `validateInputs`, `validateCalibration`, `Pack.headerError`.
3. Two-pass equivalence is by inspection (low). Production reports a duplicate or syntax fault of the whole document before any typed fault; the model's `parseDoc` then `decode*` orders the same way. State it as a theorem on `inspect` (every `invalidJson`/`duplicateField` outcome precedes any typed outcome) or keep it labelled as a conformance claim.
4. Pack-body and trailing-pack faults are not in the model (declared); the contract sentence says "trailing bytes". Correction: say "trailing bytes after a JSON document" in the model clause and keep pack trailing bytes as production-only (`pack-trailing-*` rows already show the class difference).
