# REL-07 review

## 1. Contract

"The loader enforces the exact role and file roster and the length and digest bindings of every payload."
Campaign table: missing/extra, symlinks, swapped pack, changed manifest.

## 2. Statement

```
checkRoster_ok_iff : ∀ l, checkRoster l = ok () ↔
    (∀ e ∈ l, e.1 ∈ rosterNames ∧ e.2 = Kind.file) ∧ (∀ n ∈ rosterNames, ∃ e ∈ l, e.1 = n)
readPayload_ok : ∀ s en b, readPayload s en = ok b →
    ∃ size, s.obs en.role.filename = Obs.regular size b ∧ b.size = decimalValue en.length ∧ hex b = en.digest
readPayloads_ok : ∀ s es ps, (es.map (·.role)).Nodup → readPayloads s es = ok ps →
    ∀ e ∈ es, ∃ b size, ps.lookup e.role = some b ∧ s.obs e.role.filename = regular size b ∧
      b.size = decimalValue e.length ∧ hex b = e.digest
inspect_accepted : ∀ s a, inspect s = ok a →
    a.manifest.format = releaseFormat ∧ validateCore a.manifest = ok () ∧ releaseId a.manifest = ok a.manifest.id ∧
    (∃ l, s.listing = some l ∧ checkRoster l = ok ()) ∧
    ∀ e ∈ a.manifest.entries, ∃ b size, a.retained.lookup e.role = some b ∧
      s.obs e.role.filename = regular size b ∧ b.size = decimalValue e.length ∧ hex b = e.digest
validateCore_ok : (see REL-05)
roster_witness : checkRoster (rosterNames.map fun n => (n, Kind.file)) = ok ()
core_witness : (see REL-05)
```
`rosterNames` = `release.json` plus the eight role file names. Axioms: standard three at most; no `sorryAx`.

## 3. Verdict

`says-the-contract`.

- Roster: `checkRoster_ok_iff` is an iff, so it is exact in both directions (no extra name, no non-regular entry, none missing). Names are the nine of `PayloadRole::filename` and `release.json`.
- Role roster: `validateCore_ok` gives `entries.map role = Role.all` (eight roles, once each, in order), path = role filename, role's format number, canonical decimal length within the role limit, sum within 128 MiB. It matches `ReleaseCore::validate` in order (engine, duplicate role, path, format, canonical length, u64, role limit, checked total, missing role, canonical order).
- Bindings: `inspect_accepted` states, for every entry of an accepted manifest, that the retained bytes are those of a regular file with exactly the declared size and `hex b = e.digest`. The digest is a *check* (`hex b = digest`); it is never used to conclude content equality. The model uses the concrete Lean BLAKE3 (`Blake3.hex`); the register's "abstract function (`Aincrad.Content.Hash`)" is not accurate: `Hash` is not used by `inspect`, and `Blake3.lean`'s comment cites a non-existent `Hash.CollisionResistant`. This is harmless to REL-07 (the conclusions mention only digest equations and no proof uses collision resistance), but the assumption is not "explicit": it is absent, and `digest_equality_is_not_content_equality` is an existence statement about a constant function that constrains nothing in the model (it does not mention `hex`).
- Order of checks and class: `inspect` mirrors the loader (root, manifest read, typed parse, `validateManifest`, listing, `checkRoster`, payloads in manifest order, then the later stages). `rosterOffence` checks name then kind in listing order like `check_roster`; `readPayload` reproduces `read_payload` plus `read_bounded` (missing → missing-payload, irregular → unsafe-path, size > declared or ≠ declared → length-mismatch, digest → digest-mismatch).

`inspect` versus `into_execution`: `inspect` has no host argument; this is the loader's `inspect(root)` that `load` follows with `into_execution`. Correct.

## 4. Preconditions

- `readPayloads_ok` needs `Nodup` roles: provided by `validateCore_ok` inside `inspect_accepted` (`decide` on `Role.all`), so it is satisfied on every accepted manifest.
- `roster_witness` and `core_witness` show both accepting branches are inhabited.
- The model's `Snapshot` has `listing` and `files` as independent fields; a snapshot where they disagree is representable, and `inspect_accepted` then reports both views. This does not weaken the theorem (it exposes the two facts separately) but a witness of an accepted *whole* snapshot with real digests is not given in Lean (the `control-shipped` recipe is the witness).

## 5. Weakened model

`lenient_roster_accepts_extra_file`: a roster that checks kinds only accepts the tenth file `notes.txt`, `checkRoster` refuses it. A real counterexample to a plausible bug, and it is what the mutation `release-extra-file-accepted` injects (`continue` instead of `UnexpectedPayload`; detector `recipe-class-mismatch` on `roster-extra-file`, `roster-extra-hidden-file`, `roster-extra-directory`). The lenient function differs slightly from the mutation (an unexpected directory is `unsafePath` in the lenient model and accepted in the mutated loader); same class.

There is no weakened variant or mutation for the other half of the contract (length and digest bindings): `read_payload` without the digest compare, or without the length compare, is not detected by a named mutation; only the recipes `payload-flipped-battle`, `payload-grown-world`, `payload-truncated-world`, `swap-packs-stale` exercise them.

## 6. Implementation mapping

Symbols: `check_roster` (loader.rs:154), `read_payload` (:170), `read_bounded` (:183), `ReleaseManifest::validate` (schema.rs:136), `ReleaseCore::validate` (:113), `inspect` (:137).

Negative recipes sampled against the real code:
- `roster-extra-hidden-file` (`.hidden`): `read_dir` yields it, `expected.contains(".hidden")` false → `UnexpectedPayload` (before the kind test). Confirmed.
- `roster-symlink-payload`: `DirEntry::file_type()` is the link's own type, `!is_file()` → `UnsafePath`; the `O_NOFOLLOW` open is the second guard. Confirmed `unsafe-path`.
- `swap-packs-stale` (codex and telling swapped): `read_payload` for codex: file longer or shorter than the declared length → `LengthMismatch`/`read_bounded` observed > limit; length is tested before digest. Confirmed `length-mismatch-codex`.
- `entry-order-swapped`: the manifest is not rebound, so `core.identity()` calls `validate()` first and the failure is `InvalidManifest("... canonical role order")`, not `ReleaseIdentityMismatch`; the model's `validateManifest` calls `validateCore` before `releaseId`. Confirmed `invalid-manifest-entry-order`.

Not covered: the host's directory order for multiple faults (single-fault fixtures); non-UTF-8 entry names (Rust: `UnsafePath`; the model's names are `String`, so they are not representable); the symlink race (filesystem assumption, `O_NOFOLLOW` Linux only; macOS relies on the preceding `symlink_metadata`); a file that changes between the length check and `read_to_end` (immutable-buffer assumption).

## 7. Findings

1. Register text inaccurate (low). Assumption "BLAKE3 ... the model treats the hash as an abstract function (`Aincrad.Content.Hash`)" does not describe the model: `hex` is the concrete `Blake3.hex`, `Hash` and `CollisionResistantOn` are unused, and `Blake3.lean` cites `Hash.CollisionResistant`, which does not exist. Correction: state "BLAKE3 is implemented in Lean (`Blake3.lean`), checked by known-answer vectors and by every recipe digest; no theorem uses collision resistance" and delete or make use of `Hash` (e.g. state `inspect_accepted` over `H : Hash` and put `CollisionResistantOn` as a hypothesis only where a content equality is claimed).
2. No mutation for the length/digest binding (low). Add `payload-digest-unchecked` (drop the `DigestMismatch` branch in `read_payload`) with detector `payload-flipped-battle`, and `payload-length-unchecked` with `payload-grown-world`/`payload-truncated-world`.
3. Non-UTF-8 entry names (low). Either add a `Kind`-like marker `nonUtf8` to the model's listing (refused with `unsafePath` before the name test) and a recipe on Linux, or list it in `gaps`.
