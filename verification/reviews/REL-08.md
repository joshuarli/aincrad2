# REL-08 review

## 1. Contract

"Verification, decoding, execution and the archival copy use the same retained bytes."
Campaign table: no re-open-and-replace gap.

## 2. Statement

```
inspect_accepted : (see REL-07)
afterPayloads_ok : ∀ m mb ps a, afterPayloads m mb ps = ok a → a.manifest = m ∧ a.retained = ps ∧ a.manifestDigest = hex mb
readPayloads_ok : (see REL-07)
```
`Accepted` holds `retained : List (Role × ByteArray)`; `Snapshot` is an immutable value (`listing`, `files : List (String × Obs)`), and `inspect : Snapshot → Except Err Accepted`.

## 3. Verdict

`weaker-than-the-contract`.

What is stated: the bytes recorded in `a.retained` are the bytes of the observation whose size and digest were checked (`inspect_accepted` last clause), and the manifest digest recorded is the digest of the manifest bytes that were parsed (`afterPayloads_ok`).

What is not stated:
- Decoding. `afterPayloads` reads `bytesOf .buildInputs` etc. from its `payloads` argument by definition, but no theorem says that every later stage (`parseInputs`, `parseCalibration`, `headerFault`, `linkFault`, `metadataCheck`) takes bytes from `a.retained`; this is true by reading the function body only.
- Execution and the archival copy. The model has neither a `load`/`into_execution` with a result carrying the packs nor a `write_to`; `Accepted` is the end of the model. Nothing says an execution or an archive reads `a.retained`.
- The "no re-open-and-replace gap". `Snapshot` is a pure value, so a second read of a changed file is not representable in `inspect`; "one read" holds by construction and the theorem is true for any implementation shape. `Weakened.second_read_escapes_verification` is a counterexample about a *separate* function (`verifyThenReadAgain`) that is not related to `inspect` by any theorem; it shows that two-read functions can disagree, not that the registered statement excludes them. The gap is named in the register (`the model has one snapshot`).
- Fingerprint versus retained bytes. `linkFault` equates a pack's fingerprint with `hex` of its retained bytes (comment: "under the assumption that a retained pack is its canonical encoding"). Production binds `BLAKE3(to_bytes())` of the decoded value; a non-canonical but decodable pack (padded varint, recipe `debt-padded-varint-world`) has digest ≠ fingerprint, and the model's `inspect` then refuses what production accepts (reader `pack-link-mismatch-story`, production `applied`). This is recorded as debt R-F3, but it is not a hypothesis of any theorem: the statement quantifies over the model's accepted set, which excludes such releases.

BLAKE3: used only as the check `hex b = digest`; no content equality is derived. `inspect` versus `into_execution`: model `inspect` has no host; the loader's `into_execution(self, host)` consumes the inspected value and cannot reopen files (`LoadedRelease(InspectedRelease)`), which is by inspection only.

## 4. Preconditions

`afterPayloads_ok` has only the hypothesis `= ok a`; `inspect_accepted` has `inspect s = ok a`, inhabited by the control recipes through the reader (the Lean `core_witness` does not reach `inspect`; there is no Lean-level accepted snapshot).

## 5. Weakened model

`second_read_escapes_verification`: `verifyThenReadAgain verify first second` returns `second` when `first` verifies; with `first = empty`, `second = #[1]` the used bytes fail the check. As a counterexample it is real for the plausible bug (verify one read, decode another), but it is not a counterexample to the model's theorem (it is not a model of `inspect`). A model-faithful version would make the filesystem a function of a step counter and show `inspect` over a two-state sequence.

## 6. Implementation mapping

Symbols: `InspectedRelease::payload_bytes` (loader.rs:66), `write_to` (:74), `into_execution` (:68), `decode_packs(&payloads)` (:210), `inspect` (:137).

Reading the code: `inspect` reads each payload once into `Arc<[u8]>`, digest-checks that `Vec`, parses the JSON from the same `Arc`, `decode_packs` decodes from the same `Arc`s, and `InspectedRelease` keeps them; `write_to` writes `payload_bytes(role)` and `manifest_bytes` with `create_new`; `into_execution` moves the value. There is no second open of the release directory after `read_payload`. This is what the model's single-snapshot shape expresses.

Exercised: `retain-after-change` (execute, drift a source file, archive, relocate the directory, archive, execute; archives compare with the manifest digests), `changed-before-verification`, `payload-grown-world`, `roster-symlink-payload`, `stale-attestation-reformatted-manifest`.

Sampled: `changed-before-verification` → file changed before inspection: length differs → `LengthMismatch` (rust and reader agree); `payload-grown-world` → `read_bounded` limit = declared length, observed > limit → `LengthMismatch {expected, observed}`; `retain-after-change` → `InspectedRelease` holds the `Arc`s, archive writes them; the drifted file is never read again. All consistent with the code.

Not covered: concurrent replacement between `symlink_metadata`/`open`/`read` of one payload (immutable-buffer assumption, `O_NOFOLLOW` Linux only); `LoadedRelease::from_packs` re-encodes the packs (`to_bytes`) so its retained bytes are the re-encoded canonical ones, not any original file.

## 7. Findings

1. The statement does not cover decode, execution or archive (medium). Correction: (a) add `afterPayloads_reads_retained : afterPayloads m mb ps = ok a → a.inputs = decode (ps.lookup buildInputs)` and the same for calibration and the six frames (state each stage's input as a function of `a.retained`); (b) add `Accepted.archive : List (String × ByteArray) := (retained mapped to filenames) ++ [(manifestName, mb)]` and `archive_eq_retained`, and `Accepted.execute (host)` with `execute_ok_iff : executes ...` returning the same `Accepted`; (c) model the filesystem as `Nat → Snapshot` and give `inspect` one read index, so that the two-read function is a different (rejected) type, not a stray definition.
2. Fingerprint/bytes caveat is not a hypothesis (low). Add the premise "every retained pack is its own canonical re-encoding" explicitly to the link clause (a theorem of the form `inspect s = ok a → CanonicalPacks a → links hold`) so the relationship to debt R-F3 is visible in the statement, not only in a comment.
