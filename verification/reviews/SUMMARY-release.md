# Release domain review summary (tranche R1a, lane RV-release)

Scope: the six contracts with `model-proof: pass` (REL-04 to REL-09). REL-01..03 and REL-10 are `not-run`; REL-11 and REL-12 are `inconclusive` and were not reviewed (note: `digest_equality_is_not_content_equality`, cited by REL-12, is an existence statement about a constant function and constrains nothing in the model; it should not be counted as REL-12 evidence).
All listed theorems elaborate against the committed sources, depend only on `propext`/`Classical.choice`/`Quot.sound`, and none uses `sorryAx` or `ofReduceBool`.

| Contract | Verdict | Findings | Note |
|---|---|---|---|
| REL-04 | says-the-contract | 4 | accounting machine matches `decode.rs`; conformance covers `Vec<()>` only, no loader-level limit case |
| REL-05 | weaker-than-the-contract | 4 | theorems are helper lemmas over `partial` reader; `-0` accepted by the model, refused by production |
| REL-06 | says-the-contract | 3 | UTF-16 order and ±(2^53−1) match the Rust; typed-to-JSON translation unproved |
| REL-07 | says-the-contract | 3 | iff roster; bindings stated; no mutation for digest/length |
| REL-08 | weaker-than-the-contract | 2 | verified→retained only; decode, execute, archive and re-read not expressible |
| REL-09 | weaker-than-the-contract | 3 | `executes_iff` is a definition unfolding; no `load`, no "inspection is not approval" statement |

Totals: 3 says-the-contract, 3 weaker-than-the-contract, 0 stronger, 0 vacuous, 0 unclear. 19 findings (3 medium, 16 low or informational).

## Three most serious concerns

1. REL-05, model accepts what production refuses. `Json.readNumber` reads `-0` as the integer 0; serde_json 1.0.151 (the locked line) parses `-0` as a float, so the production prepass refuses it anywhere in a document. Evaluated: `Json.parse "{\"release_format\":-0}"` is `ok`. The reader's docstring claims to state what production accepts, and no recipe covers it. Fix in `readNumber` plus two recipes.
2. REL-05 and REL-08, register `model-proof: pass` is broader than the theorems. REL-05's proofs are about `closed`, `uint`, `checkFresh`, and a shadow `buildMembers` that the `partial` reader does not call; duplicate-key refusal, integer syntax, trailing data and the build-inputs/calibration/pack-header format checks are not proved. REL-08 proves only that the retained list equals the verified bytes; decode, execution, archive and the two-read gap are defined away by a pure `Snapshot`, and its weakened theorem is a free-standing function.
3. REL-09, the statement is `r == h`. Nothing states that an inspected release can fail execution, nor that content and time compatibility are required by the combined load; the model has no `load`. Together with the unconnected `Hash` (the register calls BLAKE3 "abstract", the model uses the concrete `Blake3.hex`) the "exact approved engine, inspection is not approval" reading rests on code inspection.

Also noted: REL-04's conformance reaches the decoder only through a unit-element `Vec<()>`; no recipe makes `inspect` return `DecodeLimitExceeded`, and `manifest-oversize` and `entry-length-over-limit` listed under REL-04 are byte limits. Enum variants cost one more transient depth level than `nest` models (scratch run: chain boundary 126/127, model 128/129).

Method: statements read from `#check`/`#print axioms`; `Json.parse` and `encode` evaluated on adversarial inputs and compared with serde_json 1.0.151 and the Rust canonical sort; the production `a2_base::decode::bounded` wrapper exercised with scratch programs over postcard. Scratch lives under `.work/tmp/rv-release`; no tracked file other than these reviews was changed.
