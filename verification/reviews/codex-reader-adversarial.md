# Codex format 4 independent adversarial review

Status: reference inventory and 110 actual Rust controls completed; independent
Lean checkpoint, paired comparison, and release-routing review pending. This
record approves no Lean theorem fingerprint and gives no completed R7 credit.

The reference inspected is `f62b6e55`, principally
`crates/content/src/codex.rs`, `crates/base/src/decode.rs`, and
`crates/release/src/loader.rs`. The review is restricted to the forthcoming
manual Lean codex reader and its release routing. No production, corpus,
profile, proof registry, or extraction registry was changed.

## Contract independently inventoried

Codex format 4 starts with `A2CX`, a little-endian u32 format equal to 4,
and a 32-byte world fingerprint. Its body is Postcard `Lore`, in this order:
items, places, creatures, fodder, and icons. The icons struct contains images,
item assignments, and creature assignments. Image payloads use Serde byte
buffers; every byte contributes to the string-byte budget, and individual image
bytes do not contribute sequence items.

Items and places contain `(transparent u16 ID, String)` tuples. Creature fields
are transparent u16 monster ID, String, Option<String>, Vec<Eaten>, and bool.
The three Eaten variants have u32 varint discriminants 0/1/2 and u16 payloads.
Fodder contains name and description strings. Icon assignments contain two
u16 fields. Strings must be valid UTF-8. Bool and Option tags are single bytes
0/1, with no continuation encoding.

The bounded wrapper charges actual sequence elements, tuple fields, and struct
fields before entering each child. Every deserializer entry point contributes
depth, including scalars, option contents, and enum identifiers. Transparent
IDs deserialize directly as u16; they do not introduce a newtype depth level.
Container exhaustion precedes total exhaustion at the same item charge.
Failed budgets retain their first limit failure.

Postcard reads and validates an enum discriminant varint before the bounded
transient identifier call. A malformed discriminant can therefore precede an
identifier-depth failure. A valid unknown variant reaches that depth charge
before the variant is rejected. Text framing and UTF-8 validation precede the
byte-budget charge; malformed/truncated text cannot become a byte-limit error.

Standalone codex decoding checks magic before format, then the complete
fingerprint header, body decoding, and exact body consumption. It retains the
world fingerprint without comparing it to any world. Release decoding prechecks
the codex format before its standalone magic check, decodes the six packs in
world/battle/narration/story/codex/telling order against one budget, then validates
runtime content and cross-pack fingerprints. Codex body failures precede those
fingerprint checks. Decode limits and trailing bytes must retain their distinct
release error categories and codex role.

## Actual reference controls

An independent scratch Cargo executable constructs accepted bodies with actual
`CodexPack::to_bytes` and calls actual `CodexPack::from_bytes_bounded` on every
buffer. It does not reproduce Rust deserialization. Literal malformed bodies
are prefixed with the actual writer's header. The probe uses cached debug
artifacts through `kache`, under the primary repository's `.work/tmp`.

| Control | Actual Rust result |
|---|---|
| Empty Lore, exact limits container 5 / total 8 / strings 0 / depth 3 | accepted, 8 items and 0 bytes |
| Same empty body, container 4 / total 7 / depth 2, individually | corresponding ContainerItems / TotalItems / Depth |
| Two empty codex decodes, shared total 16 versus 15 | accepted at 16; second fails TotalItems at 15 |
| Every Lore field populated, all Eaten variants, Some/None, multibyte UTF-8, maximum u16 values | accepted, 40 items and 26 bytes; requires depth 6 |
| Same all-field body at exact container 5 / total 40 / strings 26 / depth 6 | accepted |
| Same body with total 39 / strings 25 / container 4 / depth 5, individually | corresponding limit error |
| One 32-byte icon, exact total 10 / strings 32 / depth 5 | accepted, 10 items and 32 bytes |
| Same icon with string limit 31 or item limit 9 | StringBytes or TotalItems, respectively |
| Padded u16 and padded string-length varints | accepted, 11 items and 0 bytes |
| All 47 proper prefixes of the empty pack | bad magic below length 4; truncated header at lengths 4–39; Decode at lengths 40–46 |
| Complete body followed by one zero byte | TrailingBytes with remaining 1 |
| Bad magic and bad format together | standalone NotACodexPack |
| Bad format with valid magic | Format, found 5 and expected 4 |
| Maximum u64 sequence hint with no element | Decode; no allocation from the hint |
| Out-of-range u64 length or u16 varint, invalid UTF-8, truncated string, invalid Option/enum/bool tags | Decode |
| Those malformed bodies with total budget zero | TotalItems before the malformed body is reached |
| Invalid UTF-8 or truncated text with zero string budget | Decode before byte accounting |

The all-field sample deliberately includes IDs and icon assignments that cannot
be valid against a small real world. Its success proves the standalone wire
decoder does not substitute release semantic validation. The sample is not a
release acceptance control.

The narrow command run was:

```sh
PATH=/home/josh/.cargo/bin:$PATH \
TMPDIR=/home/josh/d/aincrad2/.work/tmp RUSTC_WRAPPER=kache \
CARGO_TARGET_DIR=/home/josh/d/aincrad2/.work/tmp/cargo-target \
cargo run --quiet --offline \
  --manifest-path /home/josh/d/aincrad2/.work/tmp/review-codex-probe/Cargo.toml
```

The scratch source and exact output are available at
`.work/tmp/review-codex-probe/src/main.rs` and
`.work/tmp/review-codex-probe/rust-controls.txt` in the primary repository.
They are disposable pending paired review; this document does not claim they
constitute committed, reproducible qualification evidence.

## Pending independent review

The coordinator has not relayed a stable Lean reader checkpoint. No moving
writer source was used as a review subject. The paired comparison must check
all decoded fields, successful item/byte totals, failure categories, exact
limits, and existing-budget input against the same buffers above. Release
routing and role error tokens require their own stable checkpoint.

No accepted theorem closures, axiom audit, or fresh kernel replay has been
reviewed here. A changed reader, Schema error type, or Release definition may
change existing closure fingerprints; previous approvals cannot be reused as
a blanket approval.

This slice cannot establish complete six-pack shared-budget correspondence,
the 6,490-field extraction map, release-wide projection parity, presentation
validity, or a closing release instance proof. No full corpus, production or
workspace build, release build, database drill, mutation campaign, or performance
measurement was run. The campaign remains open without a nominated closing
release.
