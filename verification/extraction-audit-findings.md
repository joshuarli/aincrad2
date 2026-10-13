# Release extraction audit

The release census contains 6,490 rows: 63 modeled, 6,003 parsed-but-unmodeled, and 424 omitted. Of the 2,748 safety-tagged rows, 2,747 are parsed-but-unmodeled and one is omitted. The audit checks these counts and requires a typed contract for every modeled row; it does not promote the remaining rows into the transition model.

The new adapter checker records source, Lean-reader, and transition-projection shapes for each modeled row. Shapes include numeric width, unit, identity, optionality, collection order, enum set, and generation. Compile-time Rust field references cover the declared production fields and widths; exhaustive Rust token matches require roster updates when a production enum grows. The Lean probe exercises the actual reader's role roster and ordering, authored-origin closure, build-input and calibration numeric bounds, subsystem tokens, UTF-8 byte length, pack frame magic/format and role-specific fingerprint presence, plus `u16` body IDs and dense graph IDs.

Named boundaries worth keeping visible:

| Source field | Transition representation | Finding |
|---|---|---|
| `PayloadEntry.role`, `length_decimal`, `blake3` | Ordered role token, canonical decimal byte length, digest value | Exact field values; a digest does not prove payload contents |
| `ReleaseManifest.release_id` | Release identity digest | Exact digest value; the audit does not rederive it from artifact bytes |
| `EffectiveCalibration.world_fingerprint`, `battle_fingerprint` | Corresponding pack identity digests | Exact identity values |
| `EdgeDef.from`, `EdgeDef.to` | Ordered endpoint-pair BLAKE3 | Summary; individual endpoints are not recoverable |
| `EdgeDef.id`, `LocationDef.id` | Edge/location counts | Summary; dense identifiers are not recoverable |
| `EffectiveCalibration.calibration_description` | UTF-8 byte length | Summary; text is not retained |
| `pack-frame.magic+format` | Six pack-frame magics and `u32` formats | Exact header fields; pack bodies are outside this profile |

## Checker boundary

`extraction_audit::check` is pure policy: the caller supplies census rows, the current Rust projection claims, typed path observations, and enum evidence after any reads or subprocess work have completed. It reports census drift, missing or stale field contracts, reader-name mismatches, missing/false/path-mismatched projection claims, mismatched summaries, source/reader/projection shape mismatches, and enum-set/order drift.

The module is not wired into `main.rs` in this lane. The CLI seam is to translate `ops::release::extraction_projection` into `ProjectionClaim`s, provide observed output paths with shapes derived from the actual projection, collect reader enum evidence, then call `check` and render its `CheckReport`. The focused Rust fixture test currently seeds a clean policy input from the declared contracts; it tests the checker and all negative cases, but it does not prove that the live `extraction_projection` map already matches the table. That comparison belongs at the CLI seam.

The `stale-generation` case tests the generic shape comparator because this release profile currently has no generation-bearing field. The frame reader's type is optional across roles, but the Story/Codex/Telling fingerprints are required after role selection; the probe checks that role refinement. The source/reader shape table remains an explicit audit profile: code-level identity distinctions and some decoded body details are manually recorded, not inferred from BLAKE3. In particular, retained payload hashes do not establish content or mathematical equivalence, and the independent body reader validates only the fields it decodes.

## Focused hard checks

From `verification/adapter/` run `cargo test --test extraction_audit`. From `verification/lean/` run `lake build Aincrad.Content.ExtractionAudit`. These checks avoid the workspace-wide simulation and determinism gates.
