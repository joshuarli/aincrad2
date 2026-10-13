# Telling format 5 independent adversarial review

Subject: standalone reader checkpoint `cecd3034`, reviewed over baseline
`bec16675`. Status: 264 independently constructed paired controls ran; 262
matched and two expose one blocking error-precedence defect. No reader,
routing, extraction map, corpus, or registry was edited by this reviewer.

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

## Reproduced blocking finding: unknown Frame depth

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
| Unknown Frame tags at depth 4 | the two mismatches recorded above |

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

The standalone Telling module and the owner's focused guards compile. Compilation
is not a parity pass: the original paired command exits 1 with two mismatches.

## Relationship to existing Decode proofs and remaining scope

`charge` delegates individual charges to `Decode.step`. Container calls, vector
element traversal, text/option parsing, and enum call placement are private
grammar duplicated with the codex reader. Reusing one charge operation does not
prove that this grammar emits the same calls as Rust, preserves limits globally,
or is equivalent to `Decode.run` over a reference event stream. The unknown-tag
finding is a concrete example of the remaining call-placement gap.

`readElements` is partial executable code. This checkpoint supplies no registered
reader-correctness, termination, extraction-completeness, or validator-soundness
theorem. No theorem registry or previously approved semantic closure changed in
this standalone checkpoint; no new exact theorem approval is issued here.

Incoming states are restricted to successful between-root counters with depth
zero, empty container counts, and totals within limits. A poisoned Rust budget
has no counterpart in `Decode.St`; post-failure resumption is not covered.
Options, names, and strings are decoded, not template-language validated.

No actual release, six-pack shared-budget run, full corpus, whole-package/kernel
gate, production/workspace/release build, database, mutation campaign, or
performance measurement was run. Complete six-pack extraction and universal
Rust-to-Lean refinement remain open. Corrective checkpoint review is pending.
