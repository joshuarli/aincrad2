# REL-08 re-review

## Previous findings

Earlier verdict `weaker-than-the-contract`, 2 findings.

1. The statement does not cover decode, execution or archive (medium). **Partly addressed.**
   - Decode: addressed. `afterPayloads_ok` and `inspect_uses_one_read` now state that `a.inputs`, `a.calibration`
     are the parse of `retainedBytes a.retained _` and `a.frames = framesOf (retainedBytes a.retained)`.
   - Archive: addressed in the model. `archive a` exists; the theorem states `(archive a).lookup e.role.filename =
     some (retainedBytes ...)` for every entry, `(archive a).lookup manifestName = some a.manifestBytes` and
     `hex a.manifestBytes = a.manifestDigest`.
   - Execution: **not addressed.** The execution leg is `a.manifest.engine`, which `load` reads. Nothing in
     `inspect_uses_one_read`, `afterPayloads_ok` or `inspect_accepted` says the manifest is the parse of
     `a.manifestBytes`, and nothing says `a.manifestBytes` is the snapshot's `release.json`. Checked by proof
     (scratch `.work/tmp/rr-release/m.lean`, `m2.lean`): for any accepted `a`, the record `{a with manifest :=
     {a.manifest with engine := E}}` for an arbitrary engine `E` satisfies the entire conclusion of
     `inspect_uses_one_read` (proved by the theorem itself, term `inspect_uses_one_read s a h`), and so does
     `{a with manifestBytes := ByteArray.empty, manifestDigest := hex ByteArray.empty}` (proved with `simp`).
     The register gap text ("execution requirement (read from the manifest parsed from the read bytes) ... all
     take one list (inspect_uses_one_read)") therefore overclaims. The missing clause is
     `parseManifest a.manifestBytes = ok a.manifest ∧ s.obs manifestName = regular _ a.manifestBytes`
     (provable by unfolding `inspect`; `inspect_ok_parts` exposes `afterPayloads m mb ps` but drops the link).
   - No-gap shape (point c of the correction, filesystem as a step function): not done; see Findings 2.
2. Fingerprint/bytes caveat is not a hypothesis (low). **Not addressed.** `linkFault` keeps the comment "under
   the assumption that a retained pack is its canonical encoding"; the register entry for REL-08 does not name it
   (REL-03's gap does). Model `inspect` refuses `debt-padded-varint-world`, production applies it; the statement
   is about the model's smaller accepted set.

## Contract

"Verification, decoding, execution and the archival copy use the same retained bytes." (no re-open-and-replace gap)

## Statement

```
Aincrad.Content.afterPayloads_ok : ∀ m mb ps a, afterPayloads m mb ps = ok a →
    a.manifest = m ∧ a.retained = ps ∧ a.manifestDigest = hex mb ∧ a.manifestBytes = mb ∧
    parseInputs (retainedBytes ps buildInputs) = ok a.inputs ∧ parseCalibration (retainedBytes ps effectiveCalibration) = ok a.calibration ∧
    a.frames = framesOf (retainedBytes ps)
Aincrad.Content.inspect_uses_one_read : ∀ s a, inspect s = ok a →
    parseInputs (retainedBytes a.retained buildInputs) = ok a.inputs ∧ parseCalibration (retainedBytes a.retained effectiveCalibration) = ok a.calibration ∧
    a.frames = framesOf (retainedBytes a.retained) ∧
    (∀ e ∈ a.manifest.entries, ∃ size, s.obs e.role.filename = regular size (retainedBytes a.retained e.role) ∧
        hex (retainedBytes a.retained e.role) = e.digest ∧ (archive a).lookup e.role.filename = some (retainedBytes a.retained e.role)) ∧
    (archive a).lookup manifestName = some a.manifestBytes ∧ hex a.manifestBytes = a.manifestDigest
readPayloadWith_ok, inspect_accepted, readPayloads_ok (see REL-07)
Weakened.reread_retains_the_second_read : ∀ verified used b, inspectReread verified used = ok b → b.retained = rereadAll used b.manifest.entries
```

## Verdict

`weaker-than-the-contract` (improved from the earlier review). Verification, decoding of the two JSON
documents, the pack frames, and the archive copy of the payloads are now tied to one retained list inside the
model. Not tied: execution and the archived manifest. The "no re-open-and-replace gap" half still holds by the
shape of the model (a pure `Snapshot`; `inspect` has one) and not by a theorem about implementations: the
weakened variant `inspectReread` is a different function, `reread_retains_the_second_read` is true of it by its
definition, and it does not contradict any registered statement. A genuine counterexample would be
`∃ verified used b, inspectReread verified used = ok b ∧ b.retained ≠ the verified bytes`, which needs an accepted
snapshot in Lean (none exists, see REL-07 Preconditions).

## Preconditions

`inspect s = ok a` is inhabited only by the oracle's run of the shipped release and the applied recipes
(`retain-after-change`: 6 of 6 steps pass in my `release-corpus` run: execute, drift, archive, relocate, archive,
execute). No kernel witness.

## Weakened model

`reread_retains_the_second_read`: real for a plausible bug (verify one read, retain another) as a statement
about `inspectReread`, vacuous as a counterexample to `inspect_uses_one_read` for want of an inhabitant.
`second_read_escapes_verification` still concerns `readPayloadWith` with a length-only digest function and is
unrelated to `inspect`; it shows that a bad digest function cannot detect a swap, a different fact.

## Implementation mapping

`InspectedRelease::payload_bytes`, `write_to` (loader.rs:66-77), `inspect` (:137), `decode_packs` (:210).
Re-read: payloads read once into `Arc<[u8]>`, digest-checked, `strict_json` and `decode_packs` take the same
`Arc`s, `InspectedRelease` keeps them, `write_to` writes `payload_bytes(role)` and `manifest_bytes` with
`create_new`; no `open` of the release directory after `read_payload`. `LoadedRelease::from_packs` (compiler
path) re-encodes the packs with `to_bytes`, so its retained bytes are canonical re-encodings rather than any
source file: different shape, not modelled. Not covered: replacement between `symlink_metadata`, `open` and
`read_to_end` of one file (immutable-buffer assumption; `O_NOFOLLOW` on Linux only).

## Findings

1. Archived manifest and execution requirement are not tied to the bytes read (medium). Add
   `parseManifest a.manifestBytes = ok a.manifest` and `s.obs manifestName = regular size a.manifestBytes` to
   `inspect_uses_one_read`, or state `load` over `parseManifest a.manifestBytes`. Until then the register gap text
   must say the execution leg is by reading `into_execution`.
2. "No re-open gap" rests on the `Snapshot` being a value (medium-low). State it as such in the register
   assumption (it is: "one snapshot is one read") and drop the implication that `reread_*` refutes a statement,
   or model the filesystem as `Nat → Snapshot` with `inspect` fixing one index.
3. Canonical-encoding caveat is not a premise (low); name it in this entry as REL-03 does.
4. Stale hash text (low): see REL-07 Finding 1; this entry repeats it.
