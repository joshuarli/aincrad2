# World format 85 reader: independent adversarial review

Review scope: the manually stated Lean World pack reader and its focused tests.
Native authority: `Content::from_bytes_bounded`, the reachable Rust wire types,
`a2_base::decode`, and slice-backed Postcard 1.1.3. This is bounded development
evidence, not a universal reader proof, release admission, full extraction,
shared six-pack budget qualification, or current-engine qualification.

## Native contract checked independently

`Content` has 115 serialized root fields in declaration order. `runtime` is
skipped by Serde. Comparing every ordered root field name against the Lean draft
produced an empty diff; the earlier 113-field estimate was wrong. A source-only
type traversal recognized ordinary declarations and the `definition!`,
`spelled!`, `listed!`, `multipliers!`, and `define_id!` macros and closed 298
reachable nominal types without unresolved type references. This traversal is a
review aid, not a schema consumed by the Lean reader.

The native phase order is:

1. Require four magic bytes and `A2PK`; require four little-endian format bytes
   and format 85. There is no inline fingerprint.
2. Decode the complete bounded Postcard `Content` value. Custom deserializers
   enforce `Permille`, `Signed`, `NonZeroU16`, and `Curve` invariants here.
3. Reject trailing bytes, then compare embedded `meta.format` with 85.
4. Validate integrity, numeric rules, armor slots, dwelling capacities and
   public briefings; resolve runtime references; conditionally run full runtime
   validation when sources are nonempty and retired IDs are empty.

The Lean body reader must preserve phases 1–3 and state phase 4 as outside its
claim. Comparing all Rust `Content` equality would incorrectly include derived
runtime caches that are absent from the wire.

Transparent IDs and checked scalar wrappers make one scalar deserializer call.
Ordinary records, tuples and fixed arrays make one enclosing call; their actual
fields/elements charge items before the nested call. Enum tag bytes are read
before the identifier's bounded call. Enum tuple and record payloads contribute
their item container without an additional bounded call for that container.
`RngTag` uses declaration indices 0–32 in Postcard, despite Rust discriminants
1–33 and `repr(u64)`.

## Executed native adversarial probes

The small probe linked the already-built matched `.rlib` and `.rmeta` pairs for
content `6790bd9d60b0e8b1`, base `46019f7f75857bfe`, and Postcard
`6dedba8966a32183`, resolving dependencies only under the existing `check`
worktree's `verification/adapter/target/verif/build/*/out` directories. It used
the `kache` wrapper and created no Cargo build or production change. The source
diff for `crates/base` and `crates/content` across `1c3c0076..359dbe47` was empty.
The subsequent comparison through `c3940348` found only a prose-formatting
helper and removal of one required telling-template name in those crates. No
World wire type, bounded-decoder implementation, framing or custom-deserializer
source changed. This source check transfers the reviewed wire contract; it
does not identify an old cached executable with the current engine.

| Input and bound | Native result |
|---|---|
| `LocationId(1)`, depth 1 | accepted; zero items and string bytes |
| `Permille(1000)`, depth 1 | accepted |
| `Permille(1001)`, `Signed(1001)`, zero `NonZeroU16` | decode error, no limit failure |
| raw `i8` byte `ff` | `-1`, not zigzag `-128` |
| invalid UTF-8 `01 ff`, string budget 0 | decode error; zero string bytes and no limit failure |
| valid UTF-8 `01 61`, string budget 0 | `StringBytes` limit |
| vector count 100 with no elements, container budget 0 | `ContainerItems` before EOF |
| one vector element, item and container budgets exactly 1 | accepted; final `None` charges nothing |
| fixed `[u8;2]`, depth 2 | accepted; two items |
| fixed array with no bytes, container budget 0 | `ContainerItems` before EOF |
| truncated enum tag `80`, depth 1 | decode error before identifier depth |
| valid or unknown enum tag, depth 1 | `Depth` before payload/tag validation |
| `RetiredId::Location(LocationId(1))`, depth 2 | accepted |
| `Option::None`, depth 1 | accepted |
| `Some(RetiredId::Location(...))`, depth 2 | `Depth` |
| unit enum, depth 2 | accepted; zero items |
| record enum payloads with one/two fields, depth 2 | accepted; exactly one/two items |
| padded u16 varint `81 00` | accepted as 1 |
| overflowing u16 varint `ff ff 04` | decode error |
| RngTag bytes 0, 32, 33 | `Spawn`, `Garden`, decode error |
| Sheet with one trait, depth 4 | all five fields and the trait tuple accepted; eight items |
| `Some(ConditionSlot::Meal)`, depth 3 | accepted; zero items |
| Curve length 0 or two equal x values | decode error after 26 items |
| two ascending active Curve points | accepted after 26 items |
| Curve interior product overflowing i64 | decode error after 26 items |
| Curve invalid unused points after its active length | accepted; inactive tail is ignored |
| `Content::empty("strict")` | 874 bytes; 828 items; six UTF-8 bytes; minimum depth 4 |
| empty pack minimum container budget | 115 |
| empty pack total budget 828/827 | accepted / `TotalItems` |
| empty pack string budget 6/5 | accepted / `StringBytes` |
| valid pack after a failed total budget | retains the first `TotalItems` failure |
| bad magic after a failed budget | `NotAPack` before decoding |
| bad magic and bad header format together | `NotAPack` |
| embedded format 84 | `Format` |
| embedded format 84 and one trailing byte | `TrailingBytes` first |

## Reader and focused-test disposition

The initial draft double-counted container depth, applied zigzag to raw i8, and
rejected large declared vectors by remaining-byte size before charging actual
elements. These were reported for correction. Transparent-ID call depth and
the four custom-deserializer invariants were separately identified from native
source and exercised by the probes above.

The first structural comparison matched 241 reachable native records and enums
with their ordered fields, scalar widths, fixed-array lengths, option/vector
boundaries and enum payloads. It found missing `Sheet` and `ConditionSlot`
schemas, reachable through `CastDef.sheet` and `ConditionDef.slot`. These are
real nonempty-body gaps: native decoding accepts a Sheet with one trait at
depth 4 and `Some(ConditionSlot::Meal)` at depth 3. The reviewer reported both
omissions for correction; absence from an empty fixture cannot establish parity.

Both missing schemas are present in the subsequent draft. A repeated comparison
matches all 243 reachable records and enums, including `Content` and `Curve`'s
encoded record. All 52 reachable ID types resolve to their transparent u16
representation; `Permille`, `Signed`, and `NonZeroU16` use the checked scalar
branches, while `Curve` uses its decode-time invariant branch. These account for
the full 298-type source closure. Direct and transitive reader imports contain
no generated layout module or Rust-decoder call. This is a structural source
check; executed Lean behavior remains a separate requirement.

The initial draft was not approved: its empty-pack tests checked root names and
completed depth/container state without decoded values or cumulative accounting.
Those assertions could not detect wrong nonempty payload decoding. Its fixed
fresh release budget also prevented narrow configurable-boundary tests.

## Stable revision recheck

The reader and strengthened tests at `68242ea3` close those findings. The public
`read(bytes, limits, initial)` accepts a valid caller budget, and its machinery
is private. Tests assert 115 root names, empty accounting 828 items/four string
bytes, and selected nonempty values with 915 items/94 string bytes. They include
all four budget categories, cumulative initial-state use, malformed initial
states and combined invalid-UTF-8/zero-string-budget precedence. The subsequent
`29219404` change moves the test file to the package root without changing its
bytes or the reader.

The reviewer consumed `68242ea3` in the isolated review worktree and passed the
focused command:

```text
lake --dir <owner>/verification/lean env lean <review>/verification/lean/Aincrad/Content/WorldPackReaderTests.lean
```

The owner’s already-built dependencies were reused; a byte comparison confirmed
that the imported reader source matched the review revision. No wider Lake gate
is implied by this focused check.

An independent paired corpus passed **58/58 cases: 22 accepted body values and
36 refusals**, with zero mismatches. Each native body was actually deserialized
into `Content` through `a2_base::decode::bounded`; it was not merely constructed
and serialized. Every accepted decoded field was compared against the entire
Lean `Value` projection, plus exact cumulative item and UTF-8 byte accounting.
Native derived runtime caches are skipped by serialization, as required.

The comparison uses native Serde JSON as its value representation. The Lean
projection reproduces native enum-name renames and JSON object/sequence shapes;
it does not discard values. Integer widths, array/tuple/vector kinds, enum
declaration order and every record field order are checked separately against
the native source graph. Canonical key sorting uses `jaq`. A negative control
changed the decoded trait weight from -7 to -6 for one accepted input; the same
whole-value comparison rejected it.

The paired cases include:

- Exact and one-under container, total, string and depth bounds; ordinary and
  nonempty values; a real prior native decode charging 17 items/three string
  bytes, followed by exact successful accounting of 932 items/97 string bytes.
- Raw i8 values -128, -1, 0, 1 and 127; valid Signed endpoints ±1000; Permille
  endpoints 0 and 1000; the maximum NonZeroU16; transparent retired-ID payloads.
- Permille 1001, Signed ±1001, zero NonZeroU16, Curve lengths 1/9, equal active x
  values and an overflowing interior product, all refused during decoding.
  An extreme unused Curve tail remains accepted and is compared in full.
- Nonempty Sheet trait tuples, `Some(ConditionSlot::Meal)`, nested enum payloads,
  optional enum contents, and record enum variants with nested optional fields.
- Malformed UTF-8 before a zero string budget, valid UTF-8 reaching that budget,
  truncated enum tags before identifier depth, identifier depth before an
  unknown tag, vector item limits before missing elements, bad vector prefixes
  before item charging, and fixed hash-array item limits before missing bytes.
- Bad magic combined with bad format, unsupported header format, embedded
  format mismatch, truncated bodies, trailing bytes, embedded-format mismatch
  combined with trailing bytes, and a checked-scalar defect combined with
  trailing bytes.

All 36 native refusals were also checked through the actual
`Content::from_bytes_bounded` owner entry point; their pre-validation error
classes, limits and ordering agree. For accepted body values, the actual owner
agreed on accounting and, when accepted, every serialized value. Five deliberately
partial inputs reached later `Runtime` errors: the metadata-source fixture lacks
a runtime commitment, a retired location ID names no table entry, a populated
Sheet violates its budget, and the nested-consequence fixture (including its
depth-8 control) names roles outside an empty role table. These are explicit
phase-4 refusals, not reader discrepancies, and are outside the body-reader
claim. They establish no authorization to execute those partial values.

**Final disposition: approved for this bounded implementation review.** The
source closure is complete, the earlier decoding defects and schema omissions
are corrected, the focused tests pass, and the genuine native/Lean paired corpus
has no discrepancy. This is not universal reader correctness, execution
validation, full extraction, a shared-six-pack budget result, a formal review
certificate, release admission, or current-engine qualification. Most unused
schema branches and arbitrary combinations of malformed inputs remain outside
the executed corpus; the full schema comparison is structural evidence.

No formatter, broad native build/test suite, release build, performance gate,
PostgreSQL workflow, mutation qualification or six-pack release check was run.
