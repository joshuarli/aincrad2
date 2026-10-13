# Telling format 5 independent adversarial review

Subjects: original standalone reader `cecd3034`, correction `ba414183`, and
routing `079090b7` / `bc796b34`, with proof closures compared to frozen root
baseline `bd652fe9`. Status: the original 264-case run exposed two mismatches;
the corrected 264-case run and six minimal controls pass. Seven exact changed
Release closures are approved below. No new reader correctness theorem exists.
The reviewer authored only this document and disposable probes; feature
checkpoints were merged solely to inspect their combined behavior.

## Reference and contract inventory

The executable reference is the actual `a2-content::telling::TellingPack`, with
actual `TellingPack::new(...).to_bytes()` and `from_bytes_bounded()` calls in a
small scratch executable. It links the primary repository's
`crates/content/Cargo.toml` and `crates/base/Cargo.toml`, both version `0.0.0`.
Locked metadata confirms Serde, serde_core, and serde_derive `1.0.229` and
Postcard `1.1.3`, matching the root lockfile. The relevant production source
files are unchanged from the review baseline; the primary HEAD at this identity
check was `359dbe471256168521aa12d6612ea3e94bb8fceb`. No enum or decoder was
copied into the reference probe. This is a library execution subject, not a
nominated executable or release qualification.

Reference definitions read: `crates/content/src/telling.rs`, the
`TemplateDef` definition macro in `crates/content/src/definitions.rs`,
`crates/base/src/decode.rs`, and the standalone loader's tests. The separate
release presentation checks in `crates/release/src/presentation.rs` were read
to establish the boundary, not executed.

Format 5 contains `A2TL`, a little-endian u32 version equal to 5, a 32-byte
world fingerprint, then Postcard Words. Its five fields, in order, are:

| Field | Encoded shape |
|---|---|
| templates | Vec of three-field structs: name String, text String, many Option<String> |
| sentences | Vec<String> |
| stakes | Vec<u16> |
| families | Vec<String> |
| frames | Vec<Frame>, unit-enum u32 varint tags 0 through 5 |

Frame tags are Chose, Acted, Answered, Reacted, Befell, Settled in that order.
Option tags are raw bytes 0/1. Strings require valid UTF-8. Padded varints are
accepted when their maximum width and last-byte range are respected. The
standalone decoder checks magic before version, then header completeness;
body errors precede trailing-byte rejection. It retains the fingerprint without
checking a world. The derived template index is not serialized.

Every active deserializer call counts depth. Actual vector elements and struct
fields count items before the child's deserializer starts; text charges UTF-8
bytes after complete framing and UTF-8 validation. Container exhaustion
precedes aggregate-item exhaustion at the same charge. Empty Words still costs
its five struct fields. A successful decode does not reset the supplied budget.

Standalone decoding preserves vector order, duplicate names, empty text, and
unequal parallel-table lengths. Release template requirements, token validation,
uniqueness, and matching world table lengths are separate checks. The full sample
deliberately exercises these accepted standalone states.

## Reproduced original finding: unknown Frame depth

The minimal pack is the actual writer's 40-byte header with fingerprint `[9;32]`,
followed by body `[0,0,0,0,1,6]`: the first four vectors are empty and the frames
vector has one unknown tag. Limits are container 6, aggregate items 100, string
bytes 100, depth 4, with a fresh budget.

```text
actual Rust: Decode
Lean cecd3034: limit depth 4
```

Exact bytes:

```text
4132544c050000000909090909090909090909090909090909090909090909090909090909090909000000000106
```

The minimally different valid control replaces tag 6 with tag 0; it is accepted
at depth 4 and costs 6 items, zero bytes. At depth 3 both unknown and known tags
fail Depth. At depth 5 the unknown tag fails Decode in both. Unknown maximum-u32
tag `[255,255,255,255,15]` produces the same mismatch at depth 4. Malformed u32
tag `[128,128,128,128,16]` produces Decode in both at depth 3, because Postcard
validates the raw tag before entering the transient identifier call.

The reference reads the enum index, wraps the identifier seed once, and rejects
an unknown index inside that visitor. The reader's unknown branch adds
`withCall (withCall (throw .decode))`, inventing two extra calls after the
identifier returned. Its adjacent comment claims those calls come from Serde,
but the actual linked reference contradicts that claim. The owner's focused
guard passes because it expects the same incorrect Depth result; it does not
establish reference parity. The counterexample was run and reported to the
coordinator before any proposed correction. It is a verification-reader defect,
not an inferred production defect.

Correction `ba414183` removes only the two invented calls and preserves the
reference's raw-tag-before-identifier order. It retains minimized known-tag,
unknown-tag, maximum-u32-tag, and malformed-u32 controls. The original 264 inputs
were rerun unchanged: **264 cases, zero mismatches**. The six explicit minimal
known/unknown controls at depths 3/4/5 also pass. Three unknown-tag controls
repeat original cases; three known-tag controls are additional inputs, so this
does not mean 270 distinct cases. The original two failures remain recorded.

## Finite positive and negative controls

| Control | Actual reference result and comparison |
|---|---|
| Empty Words | 5 items, 0 bytes; depth 2 sufficient, depth 1 insufficient |
| Every field populated; all six Frame tags; None, Some(empty), Some(nonempty); UTF-8 in names, text, options, sentences; stakes 0/127/128/65535 | 31 items, 33 bytes, depth 5; full decoded value and embedded fingerprint match |
| Same full sample at exact container 6 / total 31 / bytes 33 / depth 5 | accepted |
| Same sample one below each limit | corresponding ContainerItems, TotalItems, StringBytes, or Depth in both |
| Same full sample following an actual successful first decode | aggregate 62 items / 66 bytes accepted; total 61 or bytes 65 refused in both |
| Two empty Words decodes | shared total 10 accepted; total 9 refused in both |
| Only all six frames | 11 items, 0 bytes, depth 4 |
| Padded count, string length, u16 and known-u32 tags | accepted without canonicalizing decoded values |
| All 45 proper prefixes of empty pack, and 66 proper body prefixes of the full pack | corresponding header refusal or Decode matches |
| Complete empty pack followed by three bytes | TrailingBytes remaining 3 in both |
| Bad magic plus bad version; valid magic plus bad version with only eight bytes | magic first in the combined case; format before fingerprint truncation in the latter |
| Huge count, malformed u64/u16/u32 widths, invalid Option tags, truncated text, invalid/overlong/surrogate UTF-8 | Decode or earlier reached limit matches |
| Malformed bodies with zero total budget | TotalItems before body parsing in both |
| Malformed/truncated text with zero string budget | Decode before byte charging in both |
| Unknown Frame tags at depth 4 | the original two mismatches; corrected reader returns Decode in both |

The paired harness normalizes only Rust bad-magic and truncated-header errors to
Lean's explicit `ReadError.decode` surface. It compares exact format numbers,
limit kind and maximum, and trailing counts. Direct assertions first verify the
entire actual returned Rust Words value and fingerprint for every successful
case; those assertions pass and reproduce the original output byte for byte.
Lean compares that same entire Words value, exact fingerprint, aggregate
counters, and cleared active depth/container state. Failure counters are observable in Rust but unavailable
in the reader's Except result; they are not claimed as paired coverage.

The 264-case reference output and original two-mismatch output remain in the
primary repository under `.work/tmp/review-telling-probe/rust-controls.txt`
and `paired-original.txt`. The value-asserting rerun is retained separately as
`rust-controls-projection.txt`; the six minimal tag/depth controls are
`frame-controls.txt`. Sources are `src/main.rs` and `Paired.lean` there.
These are disposable review probes, not a committed conformance corpus.

The narrow Rust command uses `cargo run --quiet --offline` with that
scratch manifest, `RUSTC_WRAPPER=kache`, and the reused primary
`.work/tmp/cargo-target`. The Lean paired command is:

```sh
LEAN_PATH=/home/josh/d/aincrad2/.work/tmp/review-codex-probe/lean:/home/josh/d/aincrad2/verification/lean/.lake/build/lib/lean \
lean --run /home/josh/d/aincrad2/.work/tmp/review-telling-probe/Paired.lean \
  /home/josh/d/aincrad2/.work/tmp/review-telling-probe/rust-controls.txt
```

The corrected standalone Telling module and the owner's focused guards compile.
The original paired command exited 1 with two mismatches; the corrected command
exits 0. `paired-corrected.txt` retains the latter result separately.

## Independent routing review

`tellingPackFault` checks the release-level `Pack.headerError` first, then maps
the standalone reader's result. This correctly preserves the release's
format-first precedence when both magic and version are wrong, while standalone
decoding stays magic-first. The actual Rust release macro and its error mapping
were inspected directly; no actual release was loaded or executed.

The same 264 reference outcomes were independently mapped to expected Telling
role tokens, applying the native release format precheck before standalone
decoding. All 264 mappings pass. These reuse the existing buffers and do not
increase the corpus count. Decoding limits remain the same named fields as the
actual Rust budget: container, aggregate items, aggregate string bytes, and
depth. Limits map to `decode-limit-exceeded-telling`, exact trailing data to
`trailing-pack-data-telling`, and malformed bodies to `pack-decode-telling`.

Six additional pure model controls exercise `headerFault`: all considered
frames accepted; Telling body EOF; Telling trailing data; combined bad
magic/version; Codex trailing data before Telling trailing data; and battle
decode failure before Telling trailing data. They pass. Their earlier bodies
are explicitly constructed from the existing framing/layout definitions,
including an opaque retired-world branch and a minimal zero-valued battle
body. They establish model routing order, not native release acceptance.

The caller uses `Decode.releaseLimits {}` for Telling. It does not carry charges
from the other five pack readers. Successful standalone accumulated-budget
controls are valid evidence for the specified prior Telling counters only;
neither helper reuse nor role-token mapping establishes a complete release-wide
shared budget.

The routing branch had an independently committed copy of the original
standalone reader, `5191c6e5`. Its add/add merge conflict was resolved by retaining
the exact corrected `ba414183` reader and combining the owner's corrected
standalone guards with the owner's routing guards. No further reader semantics
were authored. Independent reproduction must include the correction alongside
the routing checkpoint.

## Exact changed-closure approvals against bd652fe9

All 38 registered Content.Release/Content.Decode rows were audited against the
frozen root registry. Exactly **seven Release fingerprints changed**, not the
three reported against the owner's older baseline. All 14 Decode and the other
17 Release fingerprints remain identical to `bd652fe9`; they receive no new
approval here. No registry was edited by this reviewer.

Each changed elaborated statement and its affected definitions was inspected
individually. Adding the Telling branch introduces another refusal before an
Accepted value is constructed; it does not change retained-buffer construction,
descriptor equality, or the preceding world/battle branches. Its new parser and
helper definitions are nevertheless part of the transitive type closure, so
the exact replacement fingerprints require fresh review.

| Changed theorem | Approved scope and cheapest weakening |
|---|---|
| `afterPayloads_ok` | Conditional successful modeled processing retains precisely the supplied payloads and manifest bytes and derives documents/frames from them. The new Telling refusal occurs before construction. Substituting a different payload on construction breaks the conclusion. |
| `inspect_accepted` | Conditional modeled acceptance entails the existing manifest/core identity, roster and verified retained-buffer facts. No complete decoder soundness or actual accepted release is concluded. Bypassing payload verification is the weakening. |
| `inspect_uses_one_read` | Documents, frames, digests and archival values of a modeled accepted snapshot use retained buffers; Telling now reads those same buffers. Reopening or replacing a buffer breaks it. Trusted-parent and immutable-buffer assumptions remain. |
| `load_ok_iff` | Modeled load succeeds exactly when modeled inspection succeeds and the full host descriptor equals the requirement. Telling refusal stays within the inspection premise. Comparing only pack versions breaks equivalence. |
| `inspected_is_not_approved` | Modeled inspection plus a different host descriptor yields engine mismatch without changing inspection. The mismatch premise is satisfiable by explicit differing descriptors; full release acceptance was not independently executed here. Skipping the host comparison breaks it. |
| `load_requires_exact_compatibility` | Conditional successful modeled load entails the known contract/time and exact source/features. Telling introduces no new execution-authority condition. Comparing only contract/time is the weakening. |
| `headerFault_battle_decode_precedes_links` | Given accepted world framing/body and battle framing, unreadable battle body is refused before later packs. The final pure header-order control concretely satisfies those premises. Moving Telling ahead of battle breaks the claimed order. |

New Telling-local success, format and routing premises are concretely witnessed
by the focused probes. The six acceptance implications remain conditional: no
complete actual or modeled inspected-release instance was newly qualified here.
No stronger universal refinement or current-engine execution claim follows.

Only these exact replacement rows are approved:

```text
Aincrad.Content.Release Aincrad.Content.afterPayloads_ok bd465f5ec17509d2a356a12d761db0b038a9ec4b6ddfaf08d450c683260a16ed
Aincrad.Content.Release Aincrad.Content.inspect_accepted 5159a842e7ad8f8a22f630406b307f1d9d7a3a74955c285d6a34993c60ef7aa1
Aincrad.Content.Release Aincrad.Content.inspect_uses_one_read ba33782f382d6e4c8e4d5d67ed797e45a7f9d6ed1ec35f069737d86aa137bec5
Aincrad.Content.Release Aincrad.Content.load_ok_iff 701fbac1ea2fa7333288a741a3ffb79d3cfbf67bdbfa50674c0501b4a11fb8c6
Aincrad.Content.Release Aincrad.Content.inspected_is_not_approved 1261e26c6d65b37cb8756cf4ed929c90ea8228db86004777a4924f345386d2da
Aincrad.Content.Release Aincrad.Content.load_requires_exact_compatibility 436a7f3029543140f57bf8cba467a4114b27b8dddf53072bad005ae1974ea1c4
Aincrad.Content.Release Aincrad.Content.headerFault_battle_decode_precedes_links 8776f6900ffcb4bb74949d4b01b85dbdb9290666eebbc9226b8dcfb7f08696b4
```

The focused Telling/Release builds and owner guards pass. The final 38-row
fingerprint/axiom audit passes, with no axioms beyond `propext`,
`Classical.choice`, and `Quot.sound`. A fresh kernel replay of
`Aincrad.Content.Release`, stdin closed, exits 0. This is a scoped module replay,
not the whole-package/kernel gate and not a proof of the partial reader's
correctness. The source changes elsewhere in the causal engine do not affect
this frozen-format probe: Telling, TemplateDef, and the base decoder sources
were explicitly compared and are unchanged for this review.

Additional disposable sources are `Routing.lean` and `HeaderOrder.lean` in the
same scratch directory. The final 38-row candidate registry is
`registered-final.registry` there; exact approvals are committed above.

## Relationship to existing Decode proofs and remaining scope

`charge` delegates individual charges to `Decode.step`. Container calls, vector
element traversal, text/option parsing, and enum call placement are private
grammar duplicated with the codex reader. Reusing one charge operation does not
prove that this grammar emits the same calls as Rust, preserves limits globally,
or is equivalent to `Decode.run` over a reference event stream. The unknown-tag
finding is a concrete example of the remaining call-placement gap.

`readElements` is partial executable code. This checkpoint supplies no registered
reader-correctness, termination, extraction-completeness, or validator-soundness
theorem. The standalone checkpoint adds no registered theorem; the seven
existing Release closures approved above changed only when routing was added.
Renaming or copying a module does not create additional field coverage or proof
credit.

Incoming states are restricted to successful between-root counters with depth
zero, empty container counts, and totals within limits. A poisoned Rust budget
has no counterpart in `Decode.St`; post-failure resumption is not covered.
Options, names, and strings are decoded, not template-language validated.

No actual release, six-pack shared-budget run, full corpus, whole-package/kernel
gate, production/workspace/release build, database, mutation campaign, or
performance measurement was run. Complete six-pack extraction and universal
Rust-to-Lean refinement remain open. The scoped corrective finding is closed.
