# REL-07 re-review

## Previous findings

Earlier verdict `says-the-contract`, 3 low findings.

1. Register text inaccurate about BLAKE3 as "an abstract function (`Aincrad.Content.Hash`)" (low). **Not addressed
   for REL-07.** The REL-07 assumption still reads "the model treats the hash as an abstract function
   (Aincrad.Content.Hash) and never derives a content equality from a digest equality
   (digest_equality_is_not_content_equality)"; the identical sentence is in six register entries (REL-04, 05, 07,
   08, 11, 12). Only REL-09's text was corrected (`readPayloadWith H`, "instantiates it with BLAKE3"). `inspect`
   and `readPayload` still use the concrete `Blake3.hex`, `Hash` and `CollisionResistantOn` are used by nothing,
   and `Blake3.lean` still cites a non-existent `Hash.CollisionResistant`. `digest_equality_is_not_content_equality`
   still states `∃ H a b, a ≠ b ∧ H.digest a = H.digest b` and constrains nothing.
2. No mutation for the length/digest binding (low). **Not addressed.** `cases` lists only
   `release-extra-file-accepted` and `stale-release-id-accepted`; there is no `payload-digest-unchecked` or
   `payload-length-unchecked`. The recipes `payload-*`, `swap-packs-*` still exercise the bindings (all pass in
   my `release-corpus` run).
3. Non-UTF-8 entry names (low). **Not addressed**; the register gaps are unchanged and do not mention them.

## Contract

"The loader enforces the exact role and file roster and the length and digest bindings of every payload."
(missing/extra, symlinks, swapped pack, changed manifest)

## Statement

```
checkRoster_ok_iff : ∀ l, checkRoster l = ok () ↔ (∀ e ∈ l, e.1 ∈ rosterNames ∧ e.2 = Kind.file) ∧ (∀ n ∈ rosterNames, ∃ e ∈ l, e.1 = n)
readPayloadWith_ok : ∀ H s en b, readPayloadWith H s en = ok b → ∃ size, s.obs en.role.filename = regular size b ∧ b.size = decimalValue en.length ∧ H b = en.digest
readPayload_ok / readPayloads_ok (Nodup roles → ∀ e ∈ es, ∃ b size, ps.lookup e.role = some b ∧ obs = regular size b ∧ b.size = decimalValue e.length ∧ hex b = e.digest)
inspect_accepted : ∀ s a, inspect s = ok a → a.manifest.format = releaseFormat ∧ validateCore a.manifest = ok () ∧
    releaseId a.manifest = ok a.manifest.id ∧ (∃ l, s.listing = some l ∧ checkRoster l = ok ()) ∧
    ∀ e ∈ a.manifest.entries, ∃ b size, a.retained.lookup e.role = some b ∧ s.obs e.role.filename = regular size b ∧ b.size = decimalValue e.length ∧ hex b = e.digest
validateCore_ok (see REL-05) ; roster_witness ; core_witness
```
Axioms: standard three at most; `checkRoster_ok_iff` uses `propext`, `Quot.sound`.

## Verdict

`says-the-contract`. The roster is an iff over the listing (names and kinds, both directions). The role roster comes
through `validateCore_ok` (eight roles once each, canonical order, role path, role format number, canonical decimal
length within its limit, total ≤ 128 MiB). The bindings are stated on the retained bytes as a conjunction of the
observed regular size, declared length and `hex b = e.digest`. "Changed manifest" is the `releaseId a.manifest = ok
a.manifest.id` clause. The digest is a check, never used to infer content equality.

## Preconditions

`readPayloads_ok` needs the roles Nodup: discharged inside `inspect_accepted` by `decide` on `Role.all`.
`inspect_accepted`'s hypothesis `inspect s = ok a` has **no Lean-level inhabitant**: there is no kernel-checked
accepted `Snapshot` (BLAKE3 digests of real payloads would be required). Non-vacuity of the accepted branch rests
on `control-shipped` and the 100+ applied recipes run through the compiled oracle (checker-run/conformance), plus the
kernel witnesses `roster_witness` and `core_witness` of the two sub-checks. This applies to REL-08 and REL-09 as
well.

## Weakened model

`lenient_roster_accepts_extra_file` (real, plausible, equal in class to the injected mutation
`release-extra-file-accepted`, detected by the roster recipes). None for the binding half of the contract.

## Implementation mapping

`check_roster` (loader.rs:154), `read_payload` (:170), `read_bounded` (:183), `ReleaseManifest::validate`
(schema.rs:136), `inspect` (:137). Re-read: roster test order (name before kind), payload read order
(path, declared length, role limit, bounded read, observed ≠ declared, digest), `validate` before roster.
`recipes roster-*, swap-packs-*, payload-*, entry-*, manifest-id-mismatch, manifest-missing, manifest-oversize`
all answered as written in this review's `release-corpus` run (108 recipes, 0 wrong).

## Findings

1. Stale and unused hash model (low). Either delete `Hash`/`CollisionResistantOn`/`digest_equality_is_not_content_equality`
   and the six register sentences, or state `inspect_accepted` over `H : Hash` where a content equality is used.
   `digest_equality_is_not_content_equality` should not be cited as evidence anywhere (REL-12 still does).
2. Binding half has recipes and no mutation (low): add `payload-digest-unchecked` and `payload-length-unchecked`.
3. Non-UTF-8 names are unrepresentable in `Snapshot` and unlisted in gaps (low).
4. No kernel-level accepted snapshot (low, systemic): the accepting branch of every `inspect` theorem is inhabited only
   by the oracle's evaluation. A small Lean-built snapshot with empty-ish payloads cannot pass the pack header
   checks; a bundled byte literal of the shipped release would be the instance.
