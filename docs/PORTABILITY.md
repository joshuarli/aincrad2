# Rust reference before the Goose port

The Rust simplification preserves supported game results, canonical serialization,
keyed randomness and subjective decision boundaries. It does not implement the port.
The tested portability reference is commit `3c3daa9e`, compared against the frozen
owner revision `a6838097`. Later cooking and battle changes need their own checks.

## Numeric contract

`fixed::mul_div(a,b,c)` requires `c > 0` and a checked signed 64-bit product. It
returns `floor(a*b/c)` and panics on an unsupported product. Its former promise of
arbitrary wide products is intentionally removed. Supported products retain a wide
test oracle; overflow and nonpositive divisors have separate regressions.

The envelope includes 100 floors, 10,000 people and years of play, within the full
existing `u16` population, `u32` wallets/time and `u64` seeds/lifetime ledgers.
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

Genuine wide intermediates remain inside their domain calculations: successive
relief/weather and fishing valuation, commercial surplus, composed doctrine
utility, theft notice, caused strain, recovery and paced fatigue, Gini, and
lifetime reporting ratios. There is no generic replacement wide helper. Every
existing stage floor and earlier checked sum/product retains its order. Infection
keeps its original checked severity product, then implements the existing
probability cap with an exact certainty threshold before fouling multiplication.
Persistence statistics retain causal day rows in their original order, including
repeated days from shared episode completion; their count ratio uses local wide
arithmetic instead of imposing calendar ordering on those records.

These are native API/accepted-domain changes. Valid Curve storage retains all eight
point pairs and its length, including unused decoded padding. Pack, snapshot,
protocol and run layouts are unchanged by portability; their version constants
remain those of the pulled source.
Fresh compilation changes the existing calibration provenance stamp because it
hashes the compiler source. That stamp is the only changed payload in each pack;
the fingerprint algorithm is unchanged. Existing packs retain their original
bytes and fingerprints when loaded and replayed.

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

Recorded battle choices use the actor in `view.me.id` for queue lookup and the first
waiting request. The redundant private actor latch is removed. Frozen native
perception, borrowed self state, owned external observations, optimized battle
run/pause behavior and the truth boundary remain intact.

## Verification record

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
class on seed 3. The decision-loop repair belongs to the remaining battle gate.

Compilation and execution are measured separately using the existing optimized
`iteration` and assertion-enabled `iteration-test` profiles. LTO was already off
for iteration. Parallel battle work and the intervening pull must be accounted for
before comparing timings; no speedup is claimed from unmatched measurements.
