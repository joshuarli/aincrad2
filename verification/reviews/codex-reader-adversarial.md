# Codex format 4 independent adversarial review

Status: scoped review completed against `f122974b`, `bdff92ac`, and correction
`4e1cfde3`. All 127 independently constructed paired controls and seven focused
Lean routing controls pass. Nineteen changed registered theorem closures are
individually approved below; no registered reader-correctness theorem exists.
Complete R7 extraction and release qualification remain open.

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

## Paired review and reproduced corrections

The first stable checkpoint ran the same 110 Rust buffers through the independent
Lean reader. It matched 109 and differed on the combined bad-magic/bad-format
case. Fifteen additional enum-depth controls exposed three more mismatches from
one second cause. Both findings were reported to the coordinator before any
correction. No production defect or production fix was inferred.

1. **Standalone header precedence.** An otherwise complete empty codex with
   byte 0 changed to zero and byte 4 changed to 5 returned Rust
   `NotACodexPack` but Lean `unsupportedFormat 5`. The valid-magic control
   returned format 5 in both. Codex had reused the release's format-first
   header helper. The correction restores magic-first standalone decoding;
   the release precheck intentionally remains format-first.
2. **Enum tag versus identifier depth.** A valid 40-byte header followed by
   body `[0,0,1,0,0,0,1]`, with limits `(5,100,0,5)`, returned Rust `Decode`
   but Lean `limit depth 5`. This body has one creature and one eaten entry,
   ending immediately before its tag. Truncated continuation `[128]` and
   out-of-range u32 tag `[128,128,128,128,16]` had the same difference.
   Controls at depth 4 failed depth in both; at depth 6 they failed decode in
   both. A valid tag at depth 5 also failed depth in both. The correction
   parses the raw discriminant before the transient identifier call.

Correction `4e1cfde3` contains retained regression controls. Recompiling it and
rerunning all 125 existing paired controls produced zero mismatches. Two further
controls closed the uncovered nonzero initial byte-budget boundary: one 32-byte
icon decoded after another icon succeeds at aggregate bytes 64 and fails
StringBytes at 63. Final result: **127 paired controls, zero mismatches**.

Rust `NotACodexPack` and header `Truncated` normalize to Lean `ReadError.decode`,
because that is the reader's explicit error surface. Format number, limit kind
and maximum, trailing-byte count, and other Decode results are compared without
normalization. Every successful control compares aggregate items/bytes and a
closed depth/container state. The all-field controls also compare every decoded
Lore field and the exact embedded fingerprint; icon controls compare exact
payload bytes. This is sampled executable parity, not a universal reader proof.

Seven focused Lean `headerFault` controls pass: accepted empty codex, trailing
byte, body EOF, bad magic, simultaneous bad magic/format, a 65,537-entry container,
and an earlier battle decode failure paired with codex trailing data. They verify
the new `trailing-pack-data-codex` and `decode-limit-exceeded-codex` routes and
the existing decode order. The other bodies use explicit header framing, an
opaque retired-world branch, and one retained battle buffer to reach the codex
route. This is Lean routing evidence, not an actual Rust release-loader run.

The codex route starts `Decode.releaseLimits {}`. Previous pack charges are not
threaded into it. It therefore does **not** establish release-wide shared-budget
parity; the standalone paired controls establish only continuation from the
specified successful prior codex budgets. A poisoned Rust budget cannot be
represented by `Decode.St`; post-failure resumption is outside this reader's
successful-state interface.

## Exact changed-closure approvals

The scoped registry audit contains all 38 existing `Content.Release` and
`Content.Decode` rows. Nineteen fingerprints changed: two Decode and seventeen
Release. Every changed elaborated statement and its affected definitions were
read individually. The nineteen unchanged fingerprints were compared and remain
unchanged; they are not newly approved here. No registry was edited.

`Schema.Err` adds two role-bearing rejection categories without changing any
existing successful manifest, roster, payload, bridge, or execution predicate.
Its inductive closure reaches many conditional theorems even where no success
predicate changes. The reader/routing change additionally reaches the seven
acceptance/order closures listed separately below. The Decode changes substitute
`releaseLimits`, definitionally the same four integers, for the previous literals.

The precise approved scopes and controls are:

| Changed theorem | Scope, satisfiable premises, and cheapest weakening |
|---|---|
| `depth_128_allowed_129_refused` | The modeled wrapper event stream accepts 128 and rejects 129 at the unchanged depth constant. Both concrete branches were checked. Permitting one extra enter breaks the negative branch. |
| `variant_chain_126_allowed_127_refused` | The modeled enum event stream includes the transient identifier level: 126 wrappers fit and 127 fail. Both concrete branches were checked. Removing identifier depth breaks the negative branch. This does not prove every malformed enum error order. |
| `validateCore_ok` | Accepted cores have role order, prescribed paths/formats, canonical lengths and bounds, aggregate byte bound, and accepted engine envelope. `core_witness` supplies a satisfying core. Removing the path or length check is the minimal weakening. It does not claim payload validity. |
| `checkRoster_ok_iff` | The snapshot listing contains only regular roster names and contains every roster name. The ordinary roster passes; symlink, extra-name, and missing-manifest controls fail. Duplicate listings are not excluded by this statement. |
| `readPayload_ok` | Successful reads retain a regular snapshot buffer with declared length and BLAKE3 digest. The single-buffer control supplies the premises. Skipping the digest check permits its altered-digest counterpart. No hash injectivity or live filesystem race safety is claimed. |
| `readPayloadWith_ok` | The same retained-buffer claim for an arbitrary explicit digest function. A constant function with a matching entry succeeds, its different expected digest fails. The theorem is intentionally conditional and does not authenticate the function. |
| `readPayloads_ok` | Under the explicit distinct-role premise, every entry has its verified retained buffer. A one-entry list satisfies the premise. Dropping an absent payload would violate the conclusion. |
| `readPayloads_missing_file_refuses` | An absent entry belonging to that distinct-role list rules out successful full reading. The one-entry missing-world control makes all premises satisfiable. Substituting an empty buffer would break refusal. |
| `roster_witness` | The fixed ordinary roster is accepted by the roster checker. This concrete witness does not establish a complete inspected release. |
| `core_witness` | The fixed eight-role empty-payload core passes core validation. It does not pass pack decoding or inspection. |
| `minimal_release_instance` | Exactly the conjunction of that core check, roster check, and a two-location graph check. No actual `inspect` acceptance or codex instance proof is added by its title. |
| `crossFault_none_requires_battle_bridge` | Given a decoded battle view and no cross fault, its bridge-boss fault is absent. The unchanged bridge predicate is reached from a retained valid battle view. Dropping the boss-fault branch is the weakening. The other bridge checks are not conclusions of this theorem. |
| `headerFault_battle_decode_precedes_links` | Under accepted world framing/body and battle framing, an unreadable battle body is reported before later pack processing. The seventh routing control satisfies these premises. Moving codex ahead of battle breaks it. |
| `afterPayloads_ok` | Successful modeled post-payload processing retains exactly the input buffers and manifest bytes, parses its documents from those bytes, and obtains frames from those buffers. The new codex branch is an additional refusal before construction. Reopening or substituting buffers is the weakening. It is not decoder soundness. |
| `inspect_accepted` | Successful modeled inspection entails core/identity, roster, and per-payload retained-buffer checks. The extra codex refusal does not weaken those conclusions. Bypassing the verified read stage is the weakening. Actual full-release acceptance is not independently witnessed in this review. |
| `inspect_uses_one_read` | Under that same modeled acceptance premise, later documents, frames, digests, and archive buffers use the retained values. The new reader takes those same immutable bytes. Changing the archive source is the weakening. No stronger OS confinement premise is silently added. |
| `load_ok_iff` | Successful modeled load is precisely modeled inspection plus complete engine equality. Changing the descriptor comparison to format equality breaks it. The new codex refusal remains inside the inspection premise. |
| `inspected_is_not_approved` | Modeled inspection and a differing host descriptor give engine mismatch while preserving inspection. The model's explicit incompatible descriptors are satisfiable; an actual accepted-release antecedent is not independently executed here. Skipping the execution check is the weakening. |
| `load_requires_exact_compatibility` | Successful modeled load entails the known contract/time and exact source/features named by the accepted manifest. Acceptance definitions gained codex refusal; the execution requirement did not change. Comparing only contract/time is the weakening. |

The approval of acceptance implications is conditional. New codex-local success
and route premises were concretely witnessed; complete `inspect` acceptance was
not requalified. An optional probe of one retained development release included
an 11 MB codex and was stopped when it exceeded the narrow loop. It contributes
no pass or closing-instance evidence.

Approved replacement rows, **only for these exact fingerprints**:

```text
Aincrad.Content.Decode Aincrad.Content.Decode.depth_128_allowed_129_refused b48d8afcb4a9a15d201b40745a0bcd7161a0acaa005053a7dc0704230aa914f7
Aincrad.Content.Decode Aincrad.Content.Decode.variant_chain_126_allowed_127_refused ac89f9559dd47a0f88ccad8302d1dfab4ca6bd4dc1c4789ada7e52096faed7fe
Aincrad.Content.Release Aincrad.Content.validateCore_ok fe16392b42ffbe64a069b9709a764e2a843e99be9f69a5fde77e5b85620a417f
Aincrad.Content.Release Aincrad.Content.checkRoster_ok_iff ce474b9f278a5bbb1307140878bb7f0caca751a0e9cfd3331d4b3e4ad6f83506
Aincrad.Content.Release Aincrad.Content.readPayload_ok a2ccc0f6efbe4b98ef19b7ac72ba786bb177e243a74366dd24c5513080481b56
Aincrad.Content.Release Aincrad.Content.readPayloadWith_ok d81e5279e819f8e7358e253298262b7580cdc5b30933a1471c3547f7dd8e81bf
Aincrad.Content.Release Aincrad.Content.readPayloads_ok 774214ec315222a7cf3a1bbeda43112416f97b66113ab0d695e702aab69c6fc3
Aincrad.Content.Release Aincrad.Content.readPayloads_missing_file_refuses d6b75527d129b475b58b7cb33af6205e326bb3d0a45e3fffed4a5882d6d9360f
Aincrad.Content.Release Aincrad.Content.roster_witness d2691d7bd0df8aaf652d8e4b33e3d4e119e9ae4e04a6069a2b6aac39ab6c4aa5
Aincrad.Content.Release Aincrad.Content.core_witness bc8c5fec74af9c98137b6f4a2255ce75a29f58363a78ff6422937c7384e07791
Aincrad.Content.Release Aincrad.Content.minimal_release_instance 69c6485d1fdbd8222b23ed595ed8b739d686259e882cb92a5f0d01a6d9fd3ec7
Aincrad.Content.Release Aincrad.Content.crossFault_none_requires_battle_bridge 3f4e00362c06d35ce504ee73ec0bed50c2338b8b1234031a8d7a724179abfe94
Aincrad.Content.Release Aincrad.Content.headerFault_battle_decode_precedes_links c93ff6d2f21b98771a3be813dd2215023181b06b5bd1bc015ba826b89ccc9e47
Aincrad.Content.Release Aincrad.Content.afterPayloads_ok 894fee92f6fb7a7d3159c977da637d8223aaec8126c406e36c03a14a08aa2411
Aincrad.Content.Release Aincrad.Content.inspect_accepted 4d2fe70bf49c26309eae77a234611cd0315104151d15798fefd9720a2dab0ac2
Aincrad.Content.Release Aincrad.Content.inspect_uses_one_read 455eddcfd9ae6b5cd3d1e6274e7c42f86fbf296021b83456eb20bbbc344eb2d3
Aincrad.Content.Release Aincrad.Content.load_ok_iff ba4fcade31d0a310ee2f6acc6c8a60300c3046ef0e63a2154e844a42df64e32e
Aincrad.Content.Release Aincrad.Content.inspected_is_not_approved fc3341caeaf3e0f3b2d1ed3cbc6ed731a55352356f5797c2533921547dc8cb99
Aincrad.Content.Release Aincrad.Content.load_requires_exact_compatibility 73d06b6f832874a5445249dd9776569c22d13034b63c22b55cd8f6e5bbfcac5a
```

Both corrected modules built. The final 38-row fingerprint/axiom audit passes,
with no axioms outside `propext`, `Classical.choice`, and `Quot.sound`.
`leanchecker --fresh Aincrad.Content.Decode` and
`leanchecker --fresh Aincrad.Content.Release`, with stdin closed, both exit 0.
The writer's focused guards and twelve independent constant/depth/roster/payload
witnesses pass. The fresh kernel review concerns these existing registered
claims and their imported declarations; it is not a proof of the executable
partial reader's correctness. `Codex.read` has no newly registered theorem.

The scratch paired, routing, and witness commands use the newly compiled
checkpoint modules at `.work/tmp/review-codex-probe/lean`, preceding the reused
baseline dependency path in `LEAN_PATH`. Their sources are `Paired.lean`,
`Routing.lean`, and `Witnesses.lean` beside the Rust probe. The approved exact
rows are retained above; the disposable scratch results are not a dossier.

## Remaining assurance boundaries

This slice cannot establish complete six-pack shared-budget correspondence,
the 6,490-field extraction map, release-wide projection parity, presentation
validity, or a closing release instance proof. No full corpus, production or
workspace build, release build, database drill, mutation campaign, or performance
measurement was completed. The campaign remains open without a nominated
closing release.
