# Rust reference before the Goose port

The Rust simplification preserves supported game results, canonical serialization,
keyed randomness and subjective decision boundaries. It does not implement the port.
The historical tested portability reference is commit `3c3daa9e`, compared against
the frozen owner revision `a6838097`. The current numeric/capacity follow-up is
recorded in [PORTABILITY-HANDOFF.md](PORTABILITY-HANDOFF.md); its focused checks
do not requalify the historical world comparisons below.

## Numeric contract

`fixed::mul_div(a,b,c)` requires `c > 0` and a checked signed 64-bit product. It
returns `floor(a*b/c)` and panics on an unsupported product. Its former promise of
arbitrary wide products is intentionally removed. Supported products retain a wide
test oracle; overflow and nonpositive divisors have separate regressions.

The operational envelope includes 100 floors and 10,000 people, while arithmetic
boundaries retain the full existing `u16` population, `u32` wallets/time and `u64`
seeds/lifetime ledgers. [NUMERIC-ENVELOPE.md](NUMERIC-ENVELOPE.md) enumerates
owner fields, bounds, derivations, saturation and named failures. The full minute
clock is 4,294,967,295 minutes; narrower calendar and trip-identity fields can
stop a run earlier. This is not proof of an 8,171-year campaign.
Wallets, IDs, counters and keyed RNG state have their original widths. Existing
wrapping RNG constants, rotations, rejection and draw order are unchanged.

| Boundary | Enforced domain |
|---|---|
| Curve construction and every serde decode | 2–8 strictly ascending active points; `dy * (span - 1)` fits `i64`. Flat extreme spans and clamped endpoint queries remain supported. |
| Gini and rarity population | At most `u16::MAX` people, including every `u32` wallet. |
| Rarity weight/count/limit | Nonnegative `u16` significance plus an `i32` curve; up to `u32::MAX + 1` events; limit derived from the population. |
| Pastime occasion | Enjoyment 0–`i32::MAX`, freshness 0–`u16::MAX`, matching their real input sources. |
| Alcohol tolerance | 0–140735340806, the maximum personal `i32` stat adjusted by a `u16` habit coefficient. |
| Direct doctrine views and viewed pantry | Existing actor identity range and 24-entry pantry capacity. |
| Decoded/direct content | Existing authored angling odds/order, catch weights totaling 1000, deed regard and draw-lean bounds. |
| Restored state | Existing roster, activity duration, rest hours, raid-signup and expedition-log invariants. Paced crafting keeps its longer duration. |
| Native stress history | Complete readings fit their existing `u16` meter; signed changes and reasons keep their domains. |
| Imported marker minutes | Full `u32` simulation time. |

Genuine wide intermediates use `fixed::mul_div_wide(a,b,c)`: positive signed
divisor, exact floor rounding and a checked signed quotient. Its fallible form
preserves error propagation in timing reports. Gini uses `mul_div_wide_u64` for
a lawful denominator above `i64::MAX`. [WIDE-ARITHMETIC.md](WIDE-ARITHMETIC.md)
records all 45 migrated production quotient sites and their divisor proofs.
Every existing stage floor and earlier checked sum/product retains its order. Infection
keeps its original checked severity product, then implements the existing
probability cap with an exact certainty threshold before fouling multiplication.
Persistence statistics retain causal day rows in their original order, including
repeated days from shared episode completion; their count ratio uses the shared
wide helper rather than imposing calendar ordering on those records.

`SimTime::plus_minutes` now checks addition and panics with `simulation time
overflow`; ordinary healing and trap deadlines no longer bypass it through
saturation. RNG state has a read-only diagnostic accessor and its append-only
name/discriminant table is tested without changing constants or draw order.
[FIXED-CAPACITIES.md](FIXED-CAPACITIES.md) derives every remaining inline bound
and records the growable historical-participant repair. Trip identities fail
before recycling; oversized legacy market prices fail before becoming signed
beliefs. Per-field supported domains and intentional saturations remain explicit.

The original simplification retained Curve padding and pack/snapshot/protocol/run
layouts. The follow-up widens group schema maxima and bumps world pack format to
65 and story pack format to 6. Historical commitment participants use growable
actor lists; event encoding, protocol 38 and world save 59 remain unchanged.
Compiled packs must be rebuilt, and old snapshots cannot bind to a different
content fingerprint. Calibration provenance still changes with compiler source;
new group schema differences are substantive payload changes and are not
normalized away as provenance-only differences.

## Compiler integers

The KDL AST stores `Integer(i64)` and an explicit unsigned `u64` variant. Decimal
values below `i64::MIN` or above `u64::MAX` are rejected at the token start. Full
unsigned scenario seeds and native exercise budgets remain accepted. Gameplay
fields use checked signed extraction; a present unsigned value never becomes an
optional default. `NumericDeclared.value` and `as_integer()` now use `i64`.

Unicode columns, CRLF normalization, source spans and mutable AST behavior remain
part of the parser contract. Story fixture time uses checked signed intermediates;
malformed present time fields now error, and arbitrary wide cancellation is no
longer promised. Sweep overflow means passing the requested signed endpoint.

## Semantic boundaries

HTML sheets and reports share strict MiniJinja evaluation, streaming five-character
escaping, explicit safe markup and lowercase Booleans. Existing scalar templates,
asset ownership, line joining and plain explanation spans remain intact.
[TEMPLATE-NUMBERS.md](TEMPLATE-NUMBERS.md) identifies the two raw full-`u64`
display fields and the future Goose adapter's exact decimal-string policy.

Recorded battle choices use the actor in `view.me.id` for queue lookup and the first
waiting request. The redundant private actor latch is removed. Frozen native
perception, borrowed self state, owned external observations, optimized battle
run/pause behavior and the truth boundary remain intact.

## Historical verification record

Current basis: `a6838097`, after the owner's pull. The earlier `898521c0` evidence is
retained separately and is not presented as evidence for changed cooking content.
Exact executables, source manifests, inputs, packs, saved state and transcripts are
under `.work/portability-resume/`, with refreshed material in `post-pull/`.

- Seeds 1, 2 and 42, 200 people and three floors, seven days: the candidate replays
  every frozen baseline to its exact complete world hash. Fresh native runs also
  match every daily/final state payload, full chronicle, fight records, propagation,
  story log and inputs after accounting explicitly for compiler provenance and
  the checkpoint hashes derived from it. All seven pack payloads match under
  that same provenance comparison.
- All marked seed-1 battle digests match exactly. Snapshot resume passes for 95
  battles; view isolation passes across 219 decisions in 40 twin duels.
- Rendering the same frozen seed-1 run produces byte-identical complete HTML.
- Focused arithmetic, parser, content, presentation and controller regressions
  cover the changed contracts. The full-`u32` meal-week regression passes; it is
  ignored by default because it allocates approximately 1.3 GB.

These runs establish portability equivalence within their recorded scope. The
319 bounded checks pass. They are not a campaign qualification or a complete CI
gate. The full-year native/owned comparison failed after 782 seconds when seed 42
made 12,801 decisions at minute 293,688 without advancing time. It did not reach
the final controller comparison; no hash or controller mismatch was established.
The frozen earlier baseline separately reproduces the same execution-failure
class on seed 3. Specific instant-journey/supplier repairs and diagnostic
improvements have since landed. The counter's shared, local, unsaved stop contract
is documented and has focused regressions; the final full-year rerun remains
explicitly deferred. No ceiling-stopped run is a completed comparison.

Compilation and execution are measured separately using the existing optimized
`iteration` and assertion-enabled `iteration-test` profiles. LTO was already off
for iteration. Parallel battle work and the intervening pull must be accounted for
before comparing timings; no speedup is claimed from unmatched measurements.
