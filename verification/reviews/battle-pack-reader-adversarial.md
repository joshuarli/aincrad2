# BattlePack format 17 independent adversarial review

Status: standalone reader `faf384b3` is approved within the bounded scope
below and matches all 1,343 independent paired
controls. The original enum-container defect is independently reproduced
in scratch and corrected in that checkpoint. The ten retained owner guards
at `fe286447` are independently audited and pass. This is a review of the standalone wire
reader, not battle execution, release qualification, or a universal reader theorem.

## Authority and scope

The authority is `crates/battle/src/pack.rs`, together with its reachable
Serde types in `expr.rs`, `work.rs`, `ids.rs`, `tempo.rs`, and the
`BattlePhysics` and `DoctrineScoring` definitions in
`crates/base/src/calibration.rs`. The bounded wrapper is
`crates/base/src/decode.rs`; Postcard 1.1.3 supplies actual primitive and enum
decoding. These sources were compared against the cached native artifact
family's source tree before using that family. No differences were found in
the seven relevant files. The same seven-file graph has zero changes between
main `359dbe47` and `c3940348`; the cached source tree also matches the latter
for those files. This narrowly establishes cache applicability to this wire
review, not qualification of a current engine executable or release.

The independent executable calls actual `BattlePack::to_bytes` and
`BattlePack::from_bytes_bounded`; it does not reimplement native deserialization.
Successful projections come from actual `serde_json::to_value` of the native
decoded pack. The independent Lean comparison checks every projected field,
aggregate item and text-byte use, and a closed final depth/container state.
Object member order alone is normalized; sequence and tuple order are retained.
All native `Decode` subvariants normalize to the reader's single `decode`
variant. Magic, found/expected format, trailing-byte count, and limit kind and
maximum are compared exactly.

The approval covers `Aincrad/Content/BattlePackReader.lean` at `faf384b3` and
the retained `BattlePackReaderTests.lean` guards at `fe286447` within the
specific scopes below. This review owns only this Markdown document.
It does not approve existing release routing or change any registry, contract,
profile, production source, or corpus.

## Independently inventoried wire contract

The frame is eight bytes: `A2BP`, then little-endian u32 format 17. It has
no embedded world fingerprint. Fewer than eight bytes is `Magic`, including
the correct four-byte magic with a truncated format. Bad magic precedes bad
format. Body decoding starts at offset eight, and every unconsumed body byte
contributes to `TrailingBytes.remaining`.

The root contains exactly 32 fields in native declaration order. The
41 separately named records match the manually written reader's field names
and order, including six physics fields, 33 doctrine-scoring fields,
131 rules fields, 48 core fields, 17 work-profile fields, and 22 bridge fields.
The nested weapon and armor records were separately read. Core has fixed
arrays of eight optional tags and five optional u8 ground states. Source
fingerprints are fixed 32-byte arrays; their bytes charge items, not the text
budget. All battle identifiers are Serde-transparent: their underlying u8 or
u16 is read without another newtype call. `StatDef.stage_cap` is signed i8
encoded as one raw byte; signed i32 is zigzag-encoded in a u32 varint.

Every reachable closed enum was checked against native order and payload
shape. Recursive principal vocabularies contain 34 effects, 21 quantities,
17 predicates, and 15 selectors. A unit variant projects to a JSON string;
newtype, tuple, and struct variants retain their distinct JSON payload shapes.
Box does not introduce a deserializer call. Variant tuple/struct members
charge against their own container without adding a second deserializer
depth level. The transient enum identifier charges depth after the raw
discriminant varint has been parsed. Valid unknown tags therefore can fail
identifier depth before rejection; malformed tags cannot.

Actual collection elements and record/tuple/array fields charge before
entering their child. Container exhaustion precedes aggregate exhaustion.
Option and enum tags are not items. Options charge a call for the option and,
only for `Some`, the content. UTF-8 and string framing must succeed before
the text-byte charge. Strings retain duplicate and empty values; no source
ordering or dense-ID checks are silently imposed. Runtime validation is a
separate authority and is outside this review.

## Independent native controls

The 1,343 native controls include all proper prefixes of the empty pack and a
single-byte replacement at every body position of the populated pack. Every
successful replacement compares the entire typed projection, rather than
merely checking acceptance. The populated pack exercises every root field,
work phases, sources, weapon and armor payloads, status triggers and biases,
recursive expressions and effects, bridge attributes/searching, retention
weights, and boss phases/patterns/drops. It deliberately contains runtime
invalid IDs; standalone wire acceptance does not imply runtime admission.

| Control | Actual native result |
|---|---|
| Empty default pack | accepted, 263 items / 0 text bytes; minimum depth 4 |
| Empty pack at exact `(131,263,0,4)` and total 262 | accepted versus TotalItems 262 |
| Populated pack | accepted, 737 items / 68 text bytes; minimum depth 11 |
| Populated pack at exact limits `(131,737,68,11)` | accepted |
| Container 130, total 736, or strings 67 individually | corresponding exact limit error |
| Two populated packs on one successful budget, exact total 1474 / strings 136 | accepted |
| Second decode at total 1473 or strings 135 | respective aggregate limit error |
| Distinct physics, scoring, rules, and present core-option sentinels | accepted, 739 items / 68 text bytes |
| Every Effect, Quantity, Predicate, Selector, and IntentKind variant | accepted, 1183 items / 68 text bytes |
| 123 nested Not wrappers at depth 128 versus 124 | accepted, 293 items / 0 bytes, versus Depth 128 |
| Unknown work-kind tag with depth 4 versus 5 | Depth 4 versus Decode |
| EOF, truncated, or overflowing work-kind varint at depth 4 | Decode before identifier depth |
| Padded legal work-kind/u16 varints | same legal primitive or enum decoding |
| Invalid, overlong, surrogate UTF-8 or truncated text with zero text budget | Decode before byte charge |
| Hostile u64 collection hint without its first entry | Decode; no hint allocation |
| Overflowing u64 collection hint | Decode before entering an element |
| Bad magic and bad format together | Magic |
| Valid magic with format 18 | found 18, expected 17 |
| Populated body followed by three bytes | TrailingBytes, remaining 3 |

The controls run on the current 64-bit Linux native artifact family. Cached
`.rlib` and full `.rmeta` paths are passed together for each direct dependency,
and every dependency search directory belongs to that same family. The family
is `verification/adapter/target/verif` under the `dossier` worktree: battle
`4c459b25c9eee2f3`, base `2746a6ca4a1fa040`, and serde_json
`a76d983b6934fc94`. Compilation uses `kache rustc`; no Cargo build or native
test suite is run. Scratch and `TMPDIR` are under the primary repository's
ignored `.work/tmp`.

The disposable independent probe, control buffers and full native projections
are in `.work/tmp/review-battle-pack/`. They are diagnostic review inputs, not
committed qualification fixtures. Reusable owner regression controls belong
in the owner test file.

## Bounds of this review

### Retained guard addendum

The separate guard checkpoint `fe286447` adds only
`verification/lean/BattlePackReaderTests.lean`; the previously approved reader
is unchanged. All six literal frames were independently extracted and compared
byte for byte with the existing actual-native control rows: `full-exact`,
Strain vectors of 44/131/132 entries, and Cmp vectors of 131/132 entries.
Every literal matches. No native execution or full paired-corpus rerun was
needed for this guard-only change.

All ten assertions were read with their helpers and expected native rows.
The accepted full frame requires exact limits `(131,737,68,11)`, charges
737 items and 68 text bytes, and returns no active call or container. The
individual total/string/depth decrements reject with the correct limit kind
and configured maximum. The work-table assertion checks that its decoded
array has one row. The struct regressions accept 44 and 131 Strain effects
at container limit 131 with 425 and 686 items, respectively; 132 rejects.
The tuple counterpart accepts 131 Cmp predicates with 817 items and rejects
132. Every accepted case also checks zero string bytes where expected and a
closed final budget. These guards are retained: they detect concrete wire,
accounting, and rejection changes rather than restating a reader declaration.

The focused reader module build and direct retained guard run both pass:

```sh
lake -d /home/josh/d/aincrad2/.work/wt/battle-pack-reader/verification/lean \
  build Aincrad.Content.BattlePackReader
lake -d /home/josh/d/aincrad2/.work/wt/battle-pack-reader/verification/lean \
  env lean verification/lean/BattlePackReaderTests.lean
```

These commands ran from the isolated review worktree, where the exact guard
checkpoint was cherry-picked unchanged, with `TMPDIR` under the primary
repository's `.work/tmp`. The module check reuses the owner's existing cache;
its earlier Decode/Json linter warnings replay without a new reader failure.

An unchanged scratch copy of the retained guard file, redirected only to the
already compiled scratch reader with the original payload-counter behavior,
fails exactly the acceptance guards for Strain 44, Strain 131, and Cmp 131
(original file lines 376, 377, and 380). All other guards pass. The result
is three evaluated assertions returning false, with no import, type, or
compilation failure. Thus the retained regressions independently catch the
actual reviewed defect; no owner source or test was edited for this check.

The retained guard file does not assert every decoded field, shared initial
counters, header precedence, or every malformed primitive. Its single decoded
shape assertion is narrower than full projection equality. The earlier
independent 1,343-control review supports those sampled behaviors, including
306 complete projections; this addendum does not promote the ten retained
guards to that broader coverage or to release qualification.

Source review found a variant-container accounting defect before the owner
checkpoint. `tupleValue` and `structValue` parse fields without opening a fresh
container. Native `BoundedVariant` presents its payload with a new `SeqAccess`
counter; the Lean code instead charges these fields to the enclosing vector or
record. For example, actual native decoding accepts a default pack with one
default ability containing 44 `Strain { amount: 1, who: Actor }` effects at
limits `(131,10000,0,128)`, charging 425 items. The original reader structure
charges three entries per effect to the same vector and therefore reaches 132.
The native 131-effect control succeeds at 686 items; its 132-effect counterpart
fails the container limit. The tuple counterpart uses an `And` vector of 33
`Cmp(Const(0), Lt, Const(1))` predicates: native decoding succeeds at 425
items, while four entries charged to the enclosing vector reach 132.
The native 131-Cmp control succeeds at 817 items, and 132 fails.
The coordinator received the finding before any writer
changes. The required repair opens/closes a payload container without adding
another deserializer call. Executable Lean reproduction and the committed
correction were then checked against `faf384b3`.

The corrected reader passes all 1,343 paired controls: 306 successful complete
projections and 1,037 error controls, including both
131-entry payload-container positives and their 132-entry negatives. A scratch
copy reverts only `tupleValue` and `structValue` to the original member-parsing
behavior, using a separate namespace and module. It compiles successfully and
fails four of eight selected container controls: 44 and 131 Strain effects,
and 33 and 131 Cmp predicates. Its small positives and 132-entry negatives
still match. This is a real acceptance discrepancy, not a compile failure.
No owner source file was changed for this check.

A separate comparator control changes only the native expected full-pack
name while preserving the bytes, expected acceptance, and accounting. The
paired checker rejects that one-field difference. Thus complete projection
comparison detects a wrong decoded value even when acceptance and counters
match. These scratch controls are bounded review diagnostics, not registered
mutation evidence.

The focused paired command, run with the owner's existing compiled Lean
package, was:

```sh
TMPDIR=/home/josh/d/aincrad2/.work/tmp \
lake -d /home/josh/d/aincrad2/.work/wt/battle-pack-reader/verification/lean \
  env lean --run /home/josh/d/aincrad2/.work/tmp/review-battle-pack/Paired.lean \
  /home/josh/d/aincrad2/.work/tmp/review-battle-pack/controls.jsonl
```

The result is `paired: 1343 controls, 0 mismatches`. Successful cases compare
the complete JSON value and exact item/text-byte counters, with zero depth and
no open container at return. No workspace-wide Lake build or native suite was
run.

The successful-state reader interface does not represent a poisoned native
budget's retained first failure. Error-path budget counters are also not
returned by its `StateT ... (Except ...)` result. Consequently paired error
controls compare error classes and payloads, while exact counter comparisons
apply only to successful decodes. This is an explicit projection boundary,
not a claim of post-failure resumption parity.

No game rules, pack-set runtime validation, release routing, six-payload
shared-budget operation, registered proof closure, exhaustive completion,
performance gate, or release qualification is approved here.
