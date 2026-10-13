# Narration format 16 independent adversarial review

Status: scoped standalone reader approval for `30bd7680`. All 1,932 independent
paired controls pass, including 22 complete successful projections. The reviewer
owns this document and disposable probes only. No production, extraction
registry, proof registry, release routing,
or writer file is changed by this review.

## Authority and complete serialized graph

The native reference is actual `NarrationPack::to_bytes()` and
`NarrationPack::from_bytes_bounded()`, linked from one retained verification
target family under `.work/wt/dossier/verification/adapter/target/verif`.
The exact paired rlib/rmeta identities are battle-text `1f477b0ff493c1ad`,
battle `4c459b25c9eee2f3`, base `2746a6ca4a1fa040`, and content
`0e54a62b1add6aa0`. Dependency searches remain inside that family. The probe
build uses `kache rustc`; no Cargo build or native suite is run.

The complete reachable serialization definitions and helper implementations were
read in battle-text `pack.rs`, `storylet.rs`, and `tempo.rs`; battle `ids.rs`,
`record.rs`, `tempo.rs`, `state.rs`, and `pack.rs`; base `decode.rs`; and
Postcard 1.1.3's actual deserializer. Serde, serde_core, and serde_derive are
1.0.229. Their source/manifests/lockfile diff from frozen `1c3c0076` to main
`359dbe47` is empty for this graph. The dossier source tree's `5ce31d1e` also
has no differences in those files. This establishes source equivalence for the
serialization boundary; it does not equate the retained cache with a nominated
current engine or qualify a release.

Framing is `A2BN`, little-endian u32 version 16, then Postcard NarrationPack.
Its twelve fields, in order, are name, sources, battle, line_threshold,
promote_threshold, weights, keys, phrases, verbs, terms, storylets, and ranks.
Sources are `(String, [u8;32])` tuples; battle is `[u8;32]`. These arrays count
32 sequence items each, and no string bytes. Thresholds, weights, and storylet
weight are signed i32 zigzag varints.

| Owner | Complete encoded shape |
|---|---|
| Phrase | KeyId, Vec<Cond>, Vec<Template>, Vec<MechanicalClaim> |
| Template / Piece | Vec<Piece>; Text(String) or Hole(Hole) |
| Cond | 50 ordered variants; bool, u8, u16, transparent ID, closed enum, or InterruptionReason payload |
| Hole | Person(Role, Form), then 50 unit variants |
| VerbTable | String, Vec<FamilyId>, Vec<ChannelId>, Vec<AbilityId>, [Vec<String>;4], Vec<String>, Vec<MechanicalClaim> |
| Term | Option<String>, Vec<MechanicalClaim>, TermKind, u16, String, Option<String>, Option<String> |
| Storylet | String, StoryletKind, Pattern, Vec<CastRole>, Vec<Require>, Vec<Temporal>, i32, KeyId, Vec<u16> |
| Pattern / CastRole | u8, Option<Qualifier>, Option<TagId>; String and RoleSource |
| Require | 31 ordered variants, including tuple pairs and triples |
| Temporal | Relation, Option<u32>, Pattern, Option<u8>, Option<u8>, u16, bool |
| Ranks | Four Option<TagId> fields |

ChannelId, FamilyId, WoundId, and PartId are transparent u8; AbilityId,
TagId, StatusId, and SpeciesId are transparent u16. KeyId is an ordinary
newtype struct over u16 and adds depth. InterruptionReason has four variants,
including Control(ControlScope), whose two variants are Body and Part(PartId).
Other enum cardinalities are Deed 14, TideBand 5, Shape 7, NerveBreak 5,
OpeningKind 4, Degree 4, Condition 4, GuardKind 2, Ending 6, Role 4, Form 7,
MechanicalClaim 5, TermKind 14, StoryletKind 1, Qualifier 7, RoleSource 8,
and Relation 4.

Actual fields/elements count before child calls; container exhaustion precedes
total exhaustion. Scalar leaves, options, nontransparent newtypes, enums, and
transient enum identifiers contribute depth. Enum tuple payloads charge their
fields without an additional deserializer call for the tuple. Text framing and
UTF-8 validation precede string-byte charging. Postcard reads and validates the
raw u32 enum discriminant before invoking the bounded identifier seed. Header
magic precedes format; body decoding precedes trailing-byte refusal.

The standalone codec accepts partial packs, duplicate keys, arbitrary role
indices, out-of-range semantic thresholds, inverted degree ranges, and unmatched
battle fingerprints. The release's link and presentation checks are distinct
and were inspected only to establish that boundary.

## Native controls and complete positive projection

The independent scratch probe constructs native typed values, serializes them
with the actual writer, and asserts full equality with every accepted returned
native value before emitting a comparison row. Literal malformed bytes are
separate controls. Final retained set: 1,932 paired cases in
`.work/tmp/review-narration/rust-controls.tsv` in the primary repository.

The full sample populates every field and every reachable enum variant. It
includes all 50 Cond variants, all 51 Hole variants, all 28 Person(role,form)
combinations, both Piece variants, all 31 Require variants, all eight RoleSource
variants, all nested unit enums, both control scopes, all interruption variants,
all term kinds, option None/Some(empty)/Some(nonempty), multibyte UTF-8,
maximum u8/u16/u32 values, signed i32 extremes, four unequal tier vectors,
two source fingerprints, and empty and duplicate textual entries. All three
fingerprint arrays vary by position so a reordered array fails equality.

| Native control | Actual result |
|---|---|
| Empty pack at container 32 / total 48 / strings 0 / depth 3 | accepted, 48 items and zero bytes |
| Full sample at container 109 / total 762 / strings 142 / depth 10 | accepted, exact 762 items and 142 bytes |
| Full sample one below each limit | corresponding ContainerItems / TotalItems / StringBytes / Depth |
| Actual successful full decode followed by another full decode | 1,524 items / 284 bytes accepted; total 1,523 or bytes 283 refused |
| KeyId-only phrase versus bool Cond phrase | first requires depth 5 and 53 items; second depth 6 and 54 items |
| Padded string/count, KeyId, and enum varints | accepted with unchanged entire decoded values |
| Proper prefixes of empty and full sample | header refusal or Decode |
| Appended three bytes | TrailingBytes with remaining 3 |
| Simultaneous bad magic and bad version | Magic before Format |
| Huge and overflowing count; malformed enum tags; invalid bool/Option tags; truncated, invalid, overlong and surrogate UTF-8 | Decode or an earlier reached limit |
| Malformed/truncated UTF-8 with zero string budget | Decode before byte charging |

The whole Lean Pack expectation is independently constructed in
`.work/tmp/review-narration/Paired.lean`. It imports the reader only, not its
tests. The paired command compares exact complete values and cleared
depth/container state for successful cases, plus aggregate accounting. Native
Magic normalizes to the reader's explicit Decode surface; format number,
limit category and configured maximum, and trailing counts are exact.

The reader and `NarrationReaderTests.lean` compile with the existing dependency
oleans, without a broad Lake build. Four further native checks confirm the
owner's literal fixture is accepted at its exact 686-item / 389-byte budget,
and its three mutated UTF-8, Cond-tag, and overflowing-KeyId inputs return
Decode. They are fixture audits, not four additional paired cases. The full
literal-value guard detects omitted or changed fields; the retained malformed
tag guard detects NR1. Both are retained.

The commands used are `bash .work/tmp/review-narration/run-rust.sh`, direct
`lean -o` for the standalone reader, direct `lean` for its focused tests, and
`lean --run .work/tmp/review-narration/Paired.lean
.work/tmp/review-narration/rust-controls.tsv` with the scratch module directory
in `LEAN_PATH`. `paired-stable.txt` records
`cases=1932 projections=22 failures=0`. These disposable probes provide bounded
developmental evidence; they are not a committed qualification corpus.

## NR1: raw enum tag must precede identifier depth

The draft's `closedEnum` and `enumPayload` wrap `rawVarint 32` directly in
`withCall`. At the enum's identifier-depth boundary this rejects malformed
tag bytes for depth before parsing them. Actual Postcard parses the tag first.

The minimal native fixture has 49 bytes: the eight-byte valid header, 38 zero
bytes, then `[1,0,1]`. It contains one phrase, KeyId zero, and one Cond whose
tag is absent. Fresh limits `(10000,10000,10000,5)` return native Decode.
Appending `[128]` or `[128,128,128,128,16]` also returns native Decode at
depth five. The exact retained rows are `cond-tag--d5`, `cond-tag-80-d5`, and
`cond-tag-8080808010-d5`; the hex is cell two. Valid unknown tags reach the
identifier-depth check first. Controls at adjacent depths distinguish this
from an extra enum-payload depth error.

This source finding was reported with its actual native counterexample before
the stable checkpoint. `30bd7680` adds `enumTag`, which reads the raw varint
before charging identifier depth, and retains the exact 49-byte regression.
All malformed and valid/unknown adjacent-depth controls match the native
decoder after this correction. NR1 is closed; no production defect is inferred.

An independent scratch copy deliberately restores the draft ordering. It
compiles, produces 68 mismatches on the same 1,932 inputs, and fails the retained
owner guard at `NarrationReaderTests.lean:231`. All 22 positive projections still
pass against that mutant. This demonstrates the negative controls detect the
actual precedence defect. `paired-order-mutant.txt` records those failures;
no writer file was edited.

## Approval boundary

Approved: the exact `30bd7680` standalone format-16 reader's complete serialized
shape, fixed-length fingerprint/tier projections, and behavior exercised above.
No reader-correctness theorem, changed registered theorem closure, or release
route is approved by this review. No universal refinement, full R7
extraction, shared six-pack budget, poisoned-budget resumption, runtime narrative
semantics, native release-loader execution, performance gate, or qualification
is claimed. Error-side native counters are not exposed by the Lean Except
result and are outside paired projection coverage. Only successfully reachable
initial budget states are paired; Lean's invalidBudget surface has no native
construction counterpart.
