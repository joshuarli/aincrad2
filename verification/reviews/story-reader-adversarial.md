# Story format 9 independent reader review

Subjects: standalone `fae84962`, then EventId correction `123bb32c`.
Verdict: the original 42 controls reproduced four mismatches from one depth
defect; all original 42 and the expanded 151 finite controls pass after the
correction. The 42 are a subset of the 151, not additional coverage. No reader,
production source, registry, routing, or corpus was edited by this reviewer.

## Reference and serialized scope

The executable reference is actual cached `a2_story::StoryPack::to_bytes` and
`from_bytes_bounded`, not a copied decoder or a nominated executable. The narrow
probe links these matched iteration-test artifacts:

```text
target/iteration-test/build/a2-story/3a8f9d8d0d316ddc/out/liba2_story-3a8f9d8d0d316ddc.{rmeta,rlib}
target/iteration-test/build/a2-base/76978f3329d5b804/out/liba2_base-76978f3329d5b804.{rmeta,rlib}
```

The dependency fingerprint identifies that exact base artifact; the cached
Serde dependency's source paths identify version `1.0.229`, matching the root
lockfile. Both `.rmeta` and `.rlib` are supplied because this cache separates
metadata from linkable code. Only the small probe was compiled through `kache`,
with overflow checks and `mold`; no Cargo or native crate rebuild was run.

`crates/story/src/model.rs` and `lib.rs`, and `crates/base/src/ids.rs` and
`decode.rs`, were read and explicitly compared with the frozen subject from
both the review worktree and primary checkout. Those serialization/decoder
sources are unchanged. Other engine changes receive no parity or qualification
credit from these cached, source-scoped probes.

The wire is `A2ST`, little-endian u32 format 9, a raw 32-byte world fingerprint,
then Postcard ProgramDef. The fingerprint is retained exactly and incurs no
body item/string charge. The complete body inventory is:

| Area | Traversed types and boundaries |
|---|---|
| Root | domains, constants, schemas, tables, patterns, glue, in declared field order |
| Schemas | SchemaDef and FieldDef; all four ValueType variants, including Group's two struct-variant fields |
| Values | all six Value variants; signed i32 zigzag, bool, EntityId, transparent u32 EventId, recursive Fact, Group |
| IDs | EntityId's two struct fields; nontransparent DomainId(u16) adds a newtype call; EventId does not |
| Pattern stages | all eleven StageDef fields; BindDef, PairDef fixed two-element arrays, all four LinkKind and seven Phase tags |
| Other pattern fields | NegativeDef, TallyDef, CastDef, ToldDef, all five Chapter tags, three Form tags, RoleDef, identity and timing fields |
| Episode | all eight EpisodeDef fields; BeatDef, all three WhyKind tags, all three OutcomeWhen variants |
| Glue | all ten fields, including `(raw u8, String)` day-part tuples |

This is the transitive ProgramDef encoding, not every Serde type in the crate.
Event, Fold and StoryMatch are not fields of this format-9 body. Fixed arrays
carry no encoded collection length. Strings must be valid UTF-8; Option and
bool tags are raw 0/1 bytes. Varints allow padding within their width. Field
references, table alignment, authored expressions, day-hour ranges and tokens
are decoded here, not semantically validated.

## Original finding and correction

The independent minimal constructor was:

```rust
ProgramDef {
    tables: vec![TableDef { name: "".into(), values: vec![Value::Event(EventId(0))] }],
    ..ProgramDef::default()
}
```

With fingerprint `[11;32]` and limits container 10 / total 20 / string bytes 0 /
depth 6, actual Rust accepts and charges 20 items, zero bytes. Original Lean
returns `limit depth 6`. Exact buffer:

```text
41325354090000000b0b0b0b0b0b0b0b0b0b0b0b0b0b0b0b0b0b0b0b0b0b0b0b0b0b0b0b0b0b0b0b00000001000103000000000000000000000000
```

Replacing event zero with maximum u32 produces the same mismatch. An absent
event payload or overflowing u32 payload at depth 6 returns Rust Decode but
original Lean Depth. At depth 5 both fail Depth; at depth 7 the valid values
succeed and malformed values fail Decode in both. The separate DomainId control
needs depth 8 in both, so removing its newtype wrapper would be incorrect.

`EventId` has `#[serde(transparent)]`; its payload deserializes directly as u32.
The original helper wrapped u32 in an extra call. The full sample did not expose
this because deeper nested DomainId values already required depth 11.
Correction `123bb32c` changes only the EventId payload to the direct u32 reader
and removes that unused helper, with retained minimized regression guards.
The four failing controls were reported before the correction; no production
defect was inferred.

## Verification and limits

All 151 cases pass against the corrected reader. They include the original
42 event/domain/variant depth controls; all 55 proper prefixes of an empty pack;
bad magic/version combinations, short headers and trailing bytes; hostile and
malformed counts; invalid UTF-8, truncated text, bool/Option tags and u16/u32
widths; and reached-limit precedence controls.

The full positive fixture reuses the owner's native constructor and literal
typed expectation, after independently checking every field and variant against
the actual Rust definitions. Actual returned Rust ProgramDef is compared by
structural equality with that constructor's definition; Lean compares its entire
typed ProgramDef with the corresponding typed expectation. It includes every
body field, all enum variants, recursive values, signed i32 endpoints, unsigned
endpoints, Some/None, fixed pairs, UTF-8 and all glue fields. This is a reused
positive fixture, not an independently generated corpus or universal extraction
proof.

The full fixture costs exactly 383 items and 740 bytes, with container limit 17
and depth 11. Exact limits pass; one less container, item, byte or depth limit
fails with the corresponding kind in both. Two successful full decodes against
one actual budget reach 766 items and 1,480 bytes; aggregate item 765 or byte
1,479 fails. Empty-then-full reaches 399 items and 740 bytes. These are specified
standalone continuations, not a six-pack shared-budget result.

The harness compares exact limit kind/maximum, format numbers and trailing
counts. Rust bad magic and truncated header normalize only to the reader's
explicit Decode surface. Successful counters, fingerprint and closed active
depth/container state are compared. Failure-state counters are unavailable in
the Lean Except result and receive no paired credit. A poisoned Rust budget is
not represented by Decode.St, so resuming failed budgets is outside this scope.

The original outputs remain under the primary `.work/tmp/review-story-probe`:
`rust-controls.txt` and `paired-minimal-original.txt`. Corrected 42 results are
`paired-42-corrected.txt`; expanded data is `rust-controls-expanded.txt`.
`main.rs`, `build.sh`, `Minimal.lean`, and frozen full-fixture helpers reproduce
the narrow probes. The reader and corrected owner guards compile. These scratch
files are disposable review material, not a dossier or committed corpus.

The parser reuses Decode.step for charges but supplies private, partial grammar
traversal. Sampled matching does not prove correspondence to Decode.run,
termination, allocation/heap bounds, or universal Rust-to-Lean refinement.
There is no new registered Story-reader correctness theorem, and no exact
theorem-fingerprint approval is issued by this standalone review.

No Program::build, recognition semantics, actual release, whole six-pack run,
production build, broad native gate, whole-package/kernel gate, mutation campaign,
database, or performance measurement was run. This is bounded game-content
serialization evidence only; it does not qualify the changed engine or close R7.
