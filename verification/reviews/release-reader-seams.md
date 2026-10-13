# Release body-reader integration seams

This is an integration map, not reader approval or release qualification. Story format 9 (`fae84962`) remains under independent review; route it only after that review accepts the reader. Narration, BattlePack and World full readers are still in flight.

## Native authority and order

The reference is `crates/release/src/loader.rs::decode_packs` and its `LoadedPacks::new` call. The loader shares one `DecodeBudget` across the six decoders, in this order: World, BattlePack, Narration, Story, Codex, Telling. For BattlePack, Narration, Story, Codex and Telling, the release wrapper checks bytes 4–8 when present and refuses an unexpected format before the decoder checks magic. World is the exception: it is passed directly to `Content::from_bytes_bounded`, which checks magic before format. Each decoder then decodes the body and refuses trailing bytes. World is decoded and validated before BattlePack; the other five bodies are decoded before set-level validation.

After all six decodes, `LoadedPacks::new` validates World, BattlePack and their bridge; checks Narration's BattlePack fingerprint, then Story/Codex/Telling world fingerprints; validates presentation; and finally builds the Story program. Keep body-decode refusals ahead of these later checks. Story's `from_bytes_bounded` only decodes its definition; program construction is a later runtime-content check.

| Role | Native decoder and distinct failures | Minimal reader route in `Release.lean` |
|---|---|---|
| World | `Content::from_bytes_bounded`: magic, frame format, decode/limit, trailing, decoded `meta.format`, then runtime/content validation. There is no release-wrapper format-first check for World. | At the World position, preserve magic-before-frame-format; map decode to `packDecode`, limit to `decodeLimitExceeded`, trailing to `trailingPackData`, internal `meta.format` to `unsupportedPackFormat`, and runtime validation to `invalidRuntimeContent .world`. Preserve trailing-before-internal-format/runtime precedence. |
| BattlePack | `BattlePack::from_bytes_bounded` via `a2_battle::pack::unframe_bounded`: magic, format, decode, limit, trailing. | At the BattlePack position, distinguish decode, limit and trailing. Keep `crossFault`/bridge validation after all pack bodies decode. |
| Narration | `NarrationPack::from_bytes_bounded` uses the same `LoadError` as BattlePack: magic, format, decode, limit, trailing. | At the Narration position, distinguish decode, limit and trailing. Leave the battle-fingerprint check to the later link stage. |
| Story | `StoryPack::from_bytes_bounded`: magic, format, 32-byte world fingerprint, decode, limit, trailing. `WorldFingerprint` is a later set-level link failure, not a body-reader failure. | At the Story position, distinguish decode, limit and trailing; keep the world-fingerprint link after all pack decodes. Do not add program construction to this route. |

For ordinary pack-reader errors, the existing release mapping is: `unsupportedFormat` → `unsupportedPackFormat`; `decode` or `invalidBudget` → `packDecode`; `trailing` → `trailingPackData`; `limit` → `decodeLimitExceeded`. World also needs its native runtime category and a different frame-header order. `Pack.headerError` currently checks format before magic for every role, so World bad-magic plus bad-format bytes expose a pre-existing model/native mismatch: native World reports bad magic (`packDecode-world`), while the current generic frame check reports unsupported format. Resolve that at the World seam rather than letting the new reader silently inherit it. For the four ordinary pack routes, keep the release-level format precheck before each reader; Story's standalone reader checks magic before format, but the wrapper wins when the payload has eight header bytes.

## Budget boundary

Native loading passes one finite budget through all six readers (`crates/release/src/lib.rs::DECODE_LIMITS`). Story, Codex and Telling Lean readers accept an initial `Decode.St` and return final counters, but the current release body routes start each at `Decode.releaseLimits {}`; that is a per-reader bound, not the native shared-budget contract. New route guards may establish each reader's local refusal categories only. They must not claim six-pack cumulative budget parity unless the route threads state from every earlier decoder, including the existing World/Battle/Narration paths.

## Focused input set for route work

Use each reader's smallest complete fixture as its positive control. For each role, prepare same-header variants for a truncated body, one appended byte, and a body that hits a deliberately small local budget; add a format/magic collision to pin format-first release precedence. At the integrated `headerFault` seam, make every earlier role body valid so the target role is first, then assert the role-specific error token. For World, pair an otherwise runtime-invalid complete body with an appended byte: native exact-consumption failure precedes its runtime validation. Keep a separate linked-fingerprint mismatch behind a valid body to check it remains later than body decoding. No shared-budget negative is a local-route pass.

Native evidence anchors: `crates/release/src/loader.rs` (decoder sequence and loader tests), `crates/release/src/error.rs` (release categories), `crates/content/src/lib.rs::LoadError`, `crates/battle/src/pack.rs::LoadError`, `crates/battle-text/src/pack.rs`, and `crates/story/src/lib.rs::StoryLoadError`.
