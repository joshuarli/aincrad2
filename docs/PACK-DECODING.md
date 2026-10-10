# Pack decoding

All six release payload owners expose the same bounded entry point:

```rust
Type::from_bytes_bounded(bytes: &[u8], budget: &mut a2_base::decode::DecodeBudget)
```

`Type` is `Content`, `BattlePack`, `NarrationPack`, `StoryPack`, `CodexPack`, or
`TellingPack`. The result retains that owner's existing load-error type.
`from_bytes` and `from_bytes_bounded` require one complete buffer: appended data
returns `TrailingBytes { remaining }`. Malformed encoding returns the existing
`Decode` error, while an exhausted budget returns `Limit(LimitExceeded)`.
The shared battle `unframe` helper also gives scenario packs strict buffer
consumption. Valid serialized bytes, fingerprints, and pack format versions are
unchanged.

Construct a budget with `DecodeBudget::new(DecodeLimits { .. })`. Its limits are:

- `max_container_items`: elements in any one sequence, tuple or struct, or
  entries in any one map. A map entry counts once; its key and value still recurse.
- `max_total_items`: those items summed across nested containers and every decode
  call using the same budget. Fixed arrays and struct fields also contribute.
- `max_string_bytes`: aggregate UTF-8 text bytes and explicit Serde byte buffers.
  Ordinary `Vec<u8>` uses the sequence item budgets.
- `max_depth`: active Serde deserializer calls, including scalar leaves and
  option/newtype contents. The root starts at depth one.

`LimitKind` distinguishes `ContainerItems`, `TotalItems`, `StringBytes`, and
`Depth`. `LimitExceeded` carries the kind and the configured limit. The first
limit failure is retained by `budget.failure()`; that budget cannot resume
successful decoding. `total_items()` and `string_bytes()` expose cumulative use.
A successful payload does not reset the budget before the next payload.

The Serde adapter suppresses sequence and map allocation hints at every nested
boundary. It charges actual elements inside the wrapped seed, so the final
`None` after an exact-limit collection succeeds. Slice-backed Postcard presents
text and bytes before the owned destination is constructed; their byte charges
precede that construction. Options, newtypes and all enum variant forms retain
the same budget. Floating-point pack values are unsupported.

`from_bytes` uses `DecodeLimits::UNLIMITED` for compatibility with ordinary
codec callers. Release loading supplies finite limits shared across its six
verified payload buffers. File-size limits and decoded-cardinality limits are
separate contracts.

Decoding a value does not authorize execution. Battle codecs accept partial and
empty values; `LoadedPacks` must apply full battle runtime validation before
bridge or runtime indexing. The content codec reconstructs indexed caches, so
it always runs structural `validate_integrity` first, including packs without
source metadata or with retired IDs. It preserves its other existing owner
checks. Release loading additionally validates the complete pack set, links,
programs and execution requirements before constructing a world.
