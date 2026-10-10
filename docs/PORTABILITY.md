# Portability contracts

The Rust code is the reference for a port. Supported game results, canonical
serialization, keyed randomness and the subjective decision boundary must survive
it. This document holds the arithmetic, parsing, capacity and presentation contracts
that code enforces; [NUMERIC-ENVELOPE.md](NUMERIC-ENVELOPE.md) holds the per-field
widths, bounds and overflow policy. Overflow checks are on in every build profile:
an overflow is an integrity failure with a named message, never wraparound.

## Arithmetic

| Helper (`a2_base::fixed`) | Contract |
|---|---|
| `mul_div(a,b,c)` | `floor(a*b/c)`; `c > 0` and a checked `i64` product, else panic. |
| `mul_div_wide(a,b,c)` | Exact floor over the full `i128` product; `c > 0`; quotient must fit `i64`. |
| `try_mul_div_wide` | Same, returning the `TryFromIntError` on quotient overflow (benchmark readings that must not panic). |
| `mul_div_wide_u64(a,b,c: u64)` | Same with an unsigned divisor above `i64::MAX`; used by Gini, whose `n*sum` reaches 1.8e19. |
| `ceil_div`, `ceil_div_u64` | Ceiling division without forming `a + b - 1`; a positive amount of work never rounds to zero time. |

- Use `mul_div_wide*` only where the product can exceed `i64`. Each call site must
  guarantee a positive divisor by constant, clamp (`max(1)`) or an earlier guard; a
  zero denominator in a report is "absent evidence", handled before the call.
  Earlier checked sums and products and later caps keep their order.
- `Score` addition saturates. Every other `i32` utility sum is checked.
- `Curve` holds 2 to 8 strictly ascending points; construction and every decode
  require `dy * (span - 1)` to fit `i64`. Endpoint queries clamp.
- `SimTime::plus_minutes` is checked (`simulation time overflow`). The clock is a `u32`
  of minutes starting at 18:00.
- `RngTag` discriminants are append-only (`RngTag::ALL` is tested against names and
  values). `Pcg32::state()` is a read-only diagnostic accessor; wrapping RNG
  constants, rotations, rejection and draw order never change.
- The envelope covers 100 floors and 10,000 people but keeps the storage widths of
  the full `u16` roster, `u32` wallets and minutes, and `u64` seeds and lifetime ledgers.
  Narrower calendar fields can stop a run earlier than the clock does.

## Compiler integers

The KDL value type is `Integer(i64)` or `UnsignedInteger(u64)`; a decimal outside
`i64::MIN..=u64::MAX` is rejected at the token. Full unsigned scenario seeds and
exercise budgets are accepted. Gameplay fields use checked signed extraction: a present
unsigned value is an error, never an optional default. Source spans, Unicode columns
and CRLF normalization are part of the parser contract.

## Bounded sequences

`FixedVec<T, N>` is the inline sequence used in protocol observations, chronicle
receipts and instrumentation. `push`, `insert`, `extend`, collection and array
conversion panic past `N`; `try_push` returns the rejected element; `TryFrom<Vec>`
returns the vector intact; serde decode rejects an oversized sequence rather than
truncating. The wire form is the plain ordered sequence (JSON and postcard), so
capacity is not serialized. A failure means a producer broke its invariant or the
input is unsupported; no game action silently drops an actor.

| N | Owners | Bound |
|---|---|---|
| 3 | `MindStatus.goals`, `Mind.goals`; `IntentionStatus.reasons`; `StoryletOffer.cast` | three concurrent goals; three largest utility contributions; three authored storylet roles besides the anchor. |
| 4 | `IntentionStatus.assumptions`; `SecretSlipped.listeners`; `CookOffWon.rivals` | four plan assumptions; `MAX_SLIP_WITNESSES`; winner plus next four ranked. |
| 6 | `PartyFormed.members`, `PartyHunt.members` | party limit, enforced by `validate_party_join` and on restore. |
| 7 | `FeastShared.cooks` | one named cook plus seven contributors. |
| 8 | `IntentionStatus.steps` | `MAX_INTENTION_STEPS`, including expanded submethods; the compiler checks it. |
| 16 | `HouseEventHeld.patrons` | first sixteen named patrons. |
| 32 | instrumentation `Touched.inline` | storage choice only: further keys spill to a `Vec` in insertion order. |
| 47 | `FloorReached.companions`, `BossCleared.raiders` | raid limit of 48 minus the separately recorded leader. |
| 48 | fight, raid, hunt, explore, rest and travel receipt lists | raid limit of 48 pending signers including the organizer. |
| 63 | household receipt lists, `StoreEmptied.owners`, `ExpeditionEnded.members` | 64 beds (`DwellingDef::validate_beds`) minus the primary tenant; expeditions keep the same spare room. |
| 64 | dungeon and countryside receipt lists | authored actor-group limit of 64. |
| growable | `CommitmentBroken.wronged`, `CommitmentKept.beneficiaries`, `CommitmentVoid.participants`, `CommitmentWithdrawn.participants` | withdrawn signers make history larger than a raid, so these hold up to 65,534 distinct other people; schema maxima are `u16`. |

The `FixedVec<PlayerId, N>` fields in `crates/content/src/native_chronicles.rs` are
the complete inventory; the compiler checks each authored schema against it. A raid
hunt records `HuntEpisode` with its full roster and does not count a hunt for a
suspended party (`PartyHunt` stays at six). Single-member story bindings traverse every
member linearly; multi-member bindings keep a named refusal when their combinations
exceed 64.

## Presentation numbers

Worldlab reports and battle sheets share strict MiniJinja (3.0) evaluation,
streaming escaping of five characters, explicit safe markup and lowercase Booleans.
Two template fields carry a raw full-`u64`: `document.seed` and the margin
explanation `counter`. Rust prints exact digits. A port whose template integers are
signed 64-bit must pass both as plain unsigned decimal strings (no sign, commas,
exponent or float) and must not cast, clamp, wrap or substitute zero. Lifetime money
and other `u64` ledger values already reach templates as grouped strings; economy
charts check them against `i64` (`col fits`) before rendering, which is a reporting
limit, not a rendering fallback.

## Formats and compatibility

Pack, save, run, session and protocol versions are the `*_FORMAT` and
`PROTOCOL_VERSION` constants in their crates (`PACK_FORMAT` in `a2-content`,
`SAVE_FORMAT` in `a2-sim`, `PROTOCOL_VERSION` in `a2-protocol`). A breaking change
bumps the constant; a snapshot never binds to a different content fingerprint, and
packs must be rebuilt. Pack decoding limits are in [PACK-DECODING.md](PACK-DECODING.md);
the release layout is in [RELEASE-FORMAT.md](RELEASE-FORMAT.md).
