# Foundation findings (lane `found`, tranche 1)

Every finding is read from the code at the lane's base commit and, where a model theorem backs
it, names that theorem (all under `Aincrad.Foundation`). Nothing under `crates/` was changed.

Classes: `safety` (a panic, overflow, violated invariant or corrupted save/restore is reachable
or one latent step away), `behavior` (the engine's output could change silently or two readings
of a rule diverge), `observed` (true of the code, worth recording, no defect on any path found).
Per decision X7 and O1 an `observed` or `behavior` item is recorded, not fixed.

## P0 findings

### F-01 battle `RngTag` discriminants are not pinned (`behavior`)
`crates/battle/src/num.rs:32-41`: nine variants with `#[repr(u64)]` and no test that fixes
their values or order. The world enum has `rng_tags_keep_the_append_only_stream_keys`; the battle
one only has `a_draw_in_one_stream_leaves_every_other_stream_unchanged`, which compares
streams to each other, not to numbers. Reordering or inserting a variant renumbers every
battle stream (`BATTLE_SPACE | tag`) without any test failing, and `make determinism` compares a
build with itself so it passes too.
Model: `AppendOnly`, `renumbering_is_not_append_only`, `battleTags_dense_from_one`.
Reproducer idea: swap `Aim` and `MarginPerturbation`, run `battlelab` scenario hashes against the
previous build; only a cross-version hash comparison notices. A pin test of the same shape as the
world one closes it.

### F-02 raw tag `0x686974` is in neither enum (`behavior`)
`crates/battle/src/effects.rs:16`: `stream_key(ctx.counter, 0x686974, hit, 0)`. The value is ASCII
"hit" and derives each effect's counter. It cannot collide with a world tag (1..=33) or a
battle tag (`0xBA771E01..=09`) by value (`tag_value_spaces_disjoint`), but it is neither named
nor pinned, so changing the literal changes every multi-effect hit silently.
Reproducer idea: change the literal to `0x686975`; every scenario with a multi-effect action
changes while the unit tests stay green.

### F-03 `SimInstant` struct-literal bypass (`safety`, latent)
`crates/base/src/time.rs:42`: `pub minute`, `pub subminute_millis: u16`. `new` and the
deserializer reject `>= 60_000`; a literal does not, and `Serialize` is derived, so such a value
serializes but cannot be deserialized: a snapshot holding one cannot be restored. It also aliases
the next minute on the millisecond axis and sorts before it under the derived `Ord`.
Model: `literal_bypass`, `instantNew_refuses_59999_60000`, `canonical_order_agrees` (canonical
only), `checkedAddMillis_contract` (renormalizes any stored pair). The only production literal is
`encounters.rs:268`, built from a canonical anchor, so no live path produces one.
Reproducer idea: `serde_json::to_string(&SimInstant { minute: SimTime(5), subminute_millis: 60000 })`
then `from_str` it; assert the round trip fails and `a < SimInstant::new(SimTime(6), 0)`.
Fix shape (not applied): make the field private with a getter, or validate in `Serialize`.

### F-04 `Score` has no range check on deserialize (`observed`)
`crates/base/src/fixed.rs:87`: derived `Deserialize` on `pub i32`; `Add` saturates, nothing else
is defined. Any `i32` decodes; there is no semantic range to violate. Recorded because FND-04
names it: `scoreDecode_accepts_every_i32`, `scoreAdd_saturates`.
Reproducer idea: `serde_json::from_str::<Score>("-2147483648")` succeeds; `Score(i32::MAX) + Score(1)`.

### F-05 unchecked `+= 1` counters with generic panic messages (`observed`; `safety` if
overflow checks were ever turned off)
Production sites (all `u32`; each panics only because `overflow-checks = true` in
`profile.dev` and `profile.release`, with the generic "attempt to add with overflow"):
`battle/src/engine.rs:380` (`next_event`), `:399` (queue `seq`, the tie-break key),
`:687`, `:863`, `:1069` (per-actor `counter`, which is also an RNG stream coordinate),
`:913` and `battle/src/anatomy.rs:250` (clock `generation`), `battle/src/statuses.rs:105`
(`next_uid`), `battle/src/nerve.rs:16` (`nerve_counter`, an RNG stream coordinate), and
`sim/src/social.rs:1292`, `:1391`, `:1529` (`wake_gen`).
The same counters elsewhere use `checked_add(1).expect(..)` with a named message, and the
messages differ between checked sites: "wake generations exhausted" at `verbs.rs:108,515` and
`life/leisure.rs:677` (the one the production test expects, `numeric_envelope_tests.rs:67`),
"wake generation fits" at `verbs.rs:592`, `relationships.rs:93,173`, `combat.rs:586`,
`encounters.rs:631` and `life/rituals.rs:25`.
A wake generation or a clock generation wrapping would make a stale event match a live owner:
that is why the checked form is the contract. Model: `bump_kinds_agree`,
`bump_invalidates_old_events`, `bump_at_maximum_fails`, `allocRun_fails_when_exhausted`.
Reproducer idea: set `players[0].wake_gen = u32::MAX`, finish a party wait through `social.rs:1292`,
and assert the panic text (today the generic one); same for `st.next_event = u32::MAX`.

### F-06 signed `ceil_div` has no full-width test and no test of its assertion (`observed`)
`crates/base/src/fixed.rs:134`. Tests cover `0/7, 1/7, 14/7, 15/7, i64::MAX/1` only; the
`a >= 0 && b > 0` assertion has no `should_panic` test. The unsigned form has a full-width
test. The contract is proved (`ceilDiv_fits_i64`, `ceilDiv_domain`); its implementation needs the
vectors in `corpus/foundation/boundary.jsonl` (`ceil-div` over `i64::MAX`, `i64::MAX-1`, `-1`, `0`).
Callers pass values that rely on content validation for `b > 0`
(`agent/src/agent/craft.rs:110,202,316`, `life.rs:282`, `making.rs:209`); whether every pack
path guarantees it is not shown here.
Reproducer idea: `ceil_div(i64::MAX, i64::MAX) == 1`, `ceil_div(i64::MAX, 2) == 1 << 62`,
`ceil_div(-1, 1)` panics with the documented text.

### F-07 `try_mul_div_wide` still panics on `c <= 0` (`observed`)
`crates/base/src/fixed.rs:116-118`: a `Result` return type but an `assert!(c > 0)`. The two
callers (`worldlab/src/main.rs:938-939`) guard `elapsed > 0` and `decisions > 0`, so no live
path panics. Model: `tryMulDivWide_contract` (c <= 0 is an integrity failure, only a quotient
outside `i64` is the ordinary error), `Weakened.not_try_total_error`.
Reproducer idea: `try_mul_div_wide(1, 1, 0)` panics instead of returning `Err`.

## Other findings

### F-08 `Curve` accepts arbitrary values in unused slots on decode (`observed`)
`crates/base/src/fixed.rs:163-180`: `Curve` stores `[(i32, i32); 8]` plus `len`; the deserializer
validates `points[..len]` only. Two decoded curves that evaluate identically can compare unequal and
encode differently; `Curve::new` zeroes the tail. Content packs are written by the compiler,
so the tail is zero in shipped packs; a hand-built pack is not canonicalized.
Reproducer idea: decode `{"points":[[0,0],[1,1],[9,9],...],"len":2}` and compare with
`Curve::new(&[(0,0),(1,1)])`: unequal, `eval` equal.

### F-09 `stream_key` aliases across coordinates (`observed`)
Key uniqueness holds one coordinate at a time (`streamKey_seed_injective`,
`streamKey_tag_injective`, `streamKey_a_injective`, `streamKey_b_injective`, built on
`splitmix64_injective` and the rotation inverses) and is false across coordinates:
`streamKey_seed_tag_alias` constructs `key(seed, t, a, b) == key(seed ^ sm(t) ^ sm(t'), t', a, b)`.
Across runs this means seeds that differ by `sm(t) ^ sm(t')` run purposes `t` and `t'` on identical
streams. Within one run four 64-bit coordinates fold into one 64-bit key, so collisions exist by
counting; none is known for realistic identity ranges, and none is claimed absent.
Seeding: `Pcg32::new(key, sm(key))` is injective on the key (`stream_state_separation`), i.e.
distinct keys start in distinct states; overlap of long sequences and statistical independence
are not claimed and not provable from this model.
Reproducer idea: `stream(0, 1, 7, 9)` and `stream(sm(1) ^ sm(2), 2, 7, 9)` produce the same draws.

### F-10 counter-shaped allocation never issues the maximum identity (`observed`)
`let id = Id(self.next); self.next = self.next.checked_add(1).expect(..)` fails at
`next == u32::MAX`, so `u32::MAX` is never issued; `ItemId` is `items.len()` and does issue it.
Model: `last_counter_identity`, `last_length_identity`. Unreachable in practice (4.29e9
allocations); recorded so FND-07 witnesses use the right last value.

### F-11 `checked_add_millis` has two unreachable error branches (`observed`)
`crates/base/src/time.rs:50-55`: `u32::try_from(total / 60_000)` cannot fail for a `u16`
fraction plus `u32` millis (`checkedAddMillis_minutes_fit`) and `expect("fraction fits")` cannot
fail; only the `minute` addition can overflow. Harmless; a coverage tool will show them red.

### F-12 `tick_instant` first guard is reachable from valid inputs (`observed`)
`crates/sim/src/encounters.rs:264-269`: `tick * millis / 60_000` for `u32` ticks and `u16`
milliseconds reaches 4.69e9 minutes, above `u32::MAX`
(`tickInstant_minutes_can_exceed_u32`). It is an `Err`, not a panic, and no battle runs 4.3e9
ticks; the guard is not dead code.

### F-13 `PartId(part as u8)` relies on a validator bound (`observed`)
`crates/battle/src/contracts.rs:19,28,31,56,84`: unchecked `as u8`. Safe because
`pack_validation.rs:156` requires 1..=64 parts per body (`castU8_identity_on_validated_bodies`);
part 256 would alias part 0 (`castU8_aliases_at_256`). A pack built without the validator, or a
future body limit raised past 256, silently aliases.

## Corrections to the campaign document, section 4

- "Unchecked `+= 1`: `encounters.rs:69`, `bridge/nerve.rs:187,288`, `combat.rs:747`": these four
  are inside `#[cfg(test)]` code (`encounters.rs:54`, `nerve.rs:166`, `combat.rs:602`); three are
  `world.next_episode += 1` in test fixtures and `combat.rs:747` is a plain `+ 1` in a test helper.
  They are not production counters.
- The production unchecked set is larger than listed: add `engine.rs:399` (`seq`),
  `engine.rs:687,863,1069` and `nerve.rs:16` (counters that are RNG stream coordinates) and
  `social.rs:1292,1391,1529` (`wake_gen`, which section 4 lists only as a checked counter).
  `statuses.rs:104-105` is one increment (`:105`).
- "No test pins `mul_div(-1,1,1000)`": true literally, but
  `mul_div_agrees_with_the_wide_oracle_for_checked_products` compares it (edges include `-1`, `1`
  and `c = 1000`) against the `i128` floor, and `mul_div_floors_toward_negative_infinity` pins
  `mul_div(-7, 1, 2) == -4`. Floor semantics are tested; only that exact triple is not asserted.
- "signed `ceil_div` is only tested at `i64::MAX / 1`": it is also tested at `0/7`, `1/7`,
  `14/7`, `15/7`; the finding stands for full-width divisors and for the assertion.
- Everything else read in the Numbers, Time, Identities and RNG bullets matches the code,
  including `SimTime(u32::MAX)` day `2,982,616` and minute of day `1,335`
  (`day_at_end_of_time` against `docs/NUMERIC-ENVELOPE.md`).

## Drivers tranche (F2 to F5)

Production panic messages the adapter maps to a contract class (a message that names none is
`unclassified` and never agrees; none occurred in 1,255 vector cases or in the exhaustive runs):

| operation | production message | class |
|---|---|---|
| `mul-div-wide-u64` | `mul_div_wide_u64 divisor must be positive`, `mul_div_wide_u64 quotient overflows i64` | `divisor-not-positive`, `quotient-overflow` |
| `ceil-div` | `ceil_div needs a non-negative dividend and a positive divisor` | `domain-violated` |
| `ceil-div-u64` | `ceil_div_u64 divisor must be positive` | `divisor-not-positive` |
| `scaled` | `a rate must be positive`, `scaled duration fits` | `rate-not-positive`, `duration-overflow` |
| `pm`, `share` | `permille product fits`, `share fits` | `narrowing-overflow` |
| `plus-minutes` | `simulation time overflow` | `simulation-time-overflow` |
| `stream-range` | `empty range` | `empty-range` |
| `fixed-vec-*` | `fixed vector capacity exceeded` | `capacity-exceeded` |

Not driven, because production offers no public pure entry point: the counter allocation
shapes (private `+= 1` on `World` and `Battle` state, F-05, F-10), `encounters::tick_instant`
and `horizon_tick` (private functions, F-12), and the raw tag of F-02 (a literal inside
`apply_effects`). Their model contracts stand as proofs only; the corpus keeps the model's
expected vectors for them (`alloc-counter`, `alloc-by-length`, `tick-instant`) for the day a
hook exists.

Disagreements between production and the model in this tranche: none (R9 has nothing to
classify). `rng-tag-entry` checks the build's world and battle tag tables entry by entry,
one past the end, against the recorded tables in `Aincrad.Foundation.Rng`; a changed
discriminant or name, or an added tag, is a mismatch to be reviewed and (for an addition)
recorded by appending to the Lean table.
