# Release body-reader integration seams

This is an integration map, not release qualification. All six complete bounded body readers are routed in `Release.lean`; their model projections are not runtime validation. World additionally retains only selected location-graph checks.

## Native authority and order

The reference is `crates/release/src/loader.rs::decode_packs` and its `LoadedPacks::new` call. The loader shares one `DecodeBudget` across the six decoders, in this order: World, BattlePack, Narration, Story, Codex, Telling. For BattlePack, Narration, Story, Codex and Telling, the release wrapper checks bytes 4–8 when present and refuses an unexpected format before the decoder checks magic. World is the exception: it is passed directly to `Content::from_bytes_bounded`, which checks magic before format. Each decoder then decodes the body and refuses trailing bytes. World is decoded and validated before BattlePack; the other five bodies are decoded before set-level validation.

After all six decodes, `LoadedPacks::new` validates World, BattlePack and their bridge; checks Narration's BattlePack fingerprint, then Story/Codex/Telling world fingerprints; validates presentation; and finally builds the Story program. Keep body-decode refusals ahead of these later checks. Story's `from_bytes_bounded` only decodes its definition; program construction is a later runtime-content check.

| Role | Native decoder and distinct failures | Minimal reader route in `Release.lean` |
|---|---|---|
| World | `Content::from_bytes_bounded`: magic, frame format, decode/limit, trailing, decoded `meta.format`, then runtime/content validation. There is no release-wrapper format-first check for World. | At the World position, the independent full-body reader preserves magic-before-frame-format, decodes to exact EOF, then checks embedded `meta.format`. Map decode to `packDecode`, limit to `decodeLimitExceeded`, trailing to `trailingPackData`, and embedded `meta.format` to `unsupportedPackFormat`; after success, retain only selected location-graph runtime checks. The local body budget is not shared across packs. |
| BattlePack | `BattlePack::from_bytes_bounded` via `a2_battle::pack::unframe_bounded`: magic, format, decode, limit, trailing. | At the BattlePack position, run the release format-first header check, then the complete format-17 body reader with a local budget. Map decode, limit and trailing distinctly. The projection is not runtime validation; keep `crossFault`/bridge validation after body routing. |
| Narration | `NarrationPack::from_bytes_bounded` uses the same `LoadError` as BattlePack: magic, format, decode, limit, trailing. | At the Narration position, distinguish decode, limit and trailing. Leave the battle-fingerprint check to the later link stage. |
| Story | `StoryPack::from_bytes_bounded`: magic, format, 32-byte world fingerprint, decode, limit, trailing. `WorldFingerprint` is a later set-level link failure, not a body-reader failure. | At the Story position, distinguish decode, limit and trailing; keep the world-fingerprint link after all pack decodes. Do not add program construction to this route. |

For ordinary pack-reader errors, the release mapping is: `unsupportedFormat` → `unsupportedPackFormat`; `decode` or `invalidBudget` → `packDecode`; `trailing` → `trailingPackData`; `limit` → `decodeLimitExceeded`. World has its native magic-first header order and selected runtime category; `worldPackFault` handles both explicitly. For BattlePack, Narration, Story, Codex and Telling, keep the release-level format precheck before each reader; Story's standalone reader checks magic before format, but the wrapper wins when the payload has eight header bytes.

## Budget boundary

Native loading passes one finite budget through all six readers (`crates/release/src/lib.rs::DECODE_LIMITS`). All six Lean readers accept an initial `Decode.St` and return final counters, but `headerFault` starts each at `Decode.releaseLimits {}`; that is a per-reader bound, not the native shared-budget contract. Route guards may establish each reader's local refusal categories only. They must not claim six-pack cumulative budget parity unless the route threads state from every earlier decoder, including World.

## Focused input set for route work

Use each reader's smallest complete fixture as its positive control. The retained World guards use empty and populated complete frames, assert local budget outcomes, pin magic/format and trailing/embedded-format precedence, and show that World failures precede Battle while accepted frames reach Battle. The retained Battle guards cover complete-body success and trailing-byte refusal at the integrated route. For other roles, use same-header variants for a truncated body, one appended byte, and a body that hits a deliberately small local budget; add a format/magic collision to pin format-first release precedence. At the integrated `headerFault` seam, make every earlier role body valid so the target role is first, then assert the role-specific error token. Keep a separate linked-fingerprint mismatch behind a valid body to check it remains later than body decoding. No shared-budget negative is a local-route pass.

Native evidence anchors: `crates/release/src/loader.rs` (decoder sequence and loader tests), `crates/release/src/error.rs` (release categories), `crates/content/src/lib.rs::LoadError`, `crates/battle/src/pack.rs::LoadError`, `crates/battle-text/src/pack.rs`, and `crates/story/src/lib.rs::StoryLoadError`.
