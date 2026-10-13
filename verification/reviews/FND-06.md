# FND-06 review (SimTime, SimInstant, tick conversions)

## Contract
"SimTime arithmetic is exact u32 minutes and an advance past the end of the clock is an integrity failure,
never a clamp. SimInstant::new and its deserializer accept exactly sub-minute fractions below 60000;
checked_add_millis is exact on the millisecond axis, always yields a canonical instant and refuses exactly
when the sum leaves the u32-minute clock. Because the fields are public, a struct literal can hold a fraction
of 60000 or more: such a value is outside the canonical set, aliases the next minute on the time axis and
sorts before it under the derived order."

## Statement
(`F` = `Aincrad.Foundation`; `RawInstant = {minute sub : Int}`, `Canonical i := RawFits i ∧ i.sub < 60000`)
- `F.plusMinutes_exact`, `plusMinutes_overflow : u32Max < t+m → plusMinutes t m = .integrityFailure
  .simulationTimeOverflow`, `plusMinutes_never_clamps : … = .applied v → v = t+m`.
- `F.day_minute_reconstruct : FitsU32 t → simDay t * 1440 + simMinuteOfDay t = t + 1080 ∧ … ∧ FitsU32 (simDay t)`.
- `F.instantNew_canonical`, `instantNew_refuses : 60000 ≤ sub → … .refused .subminuteOutOfRange`,
  `instantNew_applied_canonical`, `fromSimTime_canonical`.
- `F.canonical_order_agrees : Canonical a → Canonical b → (lexLt a b ↔ fine a < fine b)`.
- `F.literal_bypass : RawFits ⟨5,60000⟩ ∧ ¬Canonical ⟨5,60000⟩ ∧ fine ⟨5,60000⟩ = fine ⟨6,0⟩ ∧ ⟨5,60000⟩ ≠ ⟨6,0⟩
  ∧ lexLt ⟨5,60000⟩ ⟨6,0⟩ ∧ …`.
- `F.checkedAddMillis_contract : RawFits i → FitsU32 ms → (fine i + ms < 60000*(u32Max+1) → ∃ r,
  checkedAddMillis i ms = .applied r ∧ Canonical r ∧ fine r = fine i + ms) ∧ (60000*(u32Max+1) ≤ fine i + ms →
  checkedAddMillis i ms = .refused .fineClockOverflow)`.
- `F.tickInstant_contract` (anchor `Canonical`; applied and canonical with exact `fine`, else `∃ why, refused why`),
  `tickInstant_minutes_can_exceed_u32`, `horizonTick_difference`.

## Verdict
`says-the-contract` for the text; two mapped symbols are not specified (Findings 1).

The model matches `time.rs`: `plus_minutes` is `checked_add` with a panic; `day`/`minute_of_day` are computed in
`u64` with the `as u32` cast, and `day_minute_reconstruct` shows the cast cannot truncate; `new` is the single
`>= 60_000` test; `checked_add_millis` computes `total = sub + ms` in `u64`, the minute carry through
`u32::try_from` then `checked_add`, then `new`. `checkedAddMillis_contract` is stated over any stored pair
(literal included) and both directions are present, so "refuses exactly when" holds; the first guard
(`u32::try_from(total/60000)`) is proved unreachable for `u16` sub and `u32` millis
(`checkedAddMillis_minutes_fit`), matching what I derive by hand (max carry 71,583). `Canonical` assumes the
derived `Ord` is lexicographic on `(minute, subminute_millis)`, which it is for that field order
(`#[derive(PartialOrd, Ord)]`, `minute` first). `tick_instant` matches `tickInstant` step for step (u64
`elapsed`, two guards, then `checked_add_millis` on a literal built from the anchor).

## Preconditions
Satisfiable: `checkedAddMillis_contract ⟨5,60000⟩ 0 …` and `tickInstant_contract ⟨0,59999⟩ 3 60000 …`
instantiate by `decide`. Witnesses `plusMinutes_end_of_time`, `checkedAddMillis_witnesses` (including
`⟨5,60000⟩ + 0 = ⟨6,0⟩`), `literal_bypass`.

## Weakened model
`not_plus_minutes_total` (a saturating clock cannot be "total" with an error branch: `u32Max + 1` must fail),
`not_every_stored_instant_canonical` (the literal), `not_order_agrees_on_stored`, `not_fine_injective`,
`not_tick_minutes_fit` (`u32::MAX` ticks of 65,535 ms exceed `u32` minutes, so the first `tick_instant` guard
is reachable from valid input). The saturating-add reading is also refuted by `plusMinutes_overflow`, the
`plus-minutes-saturates` mutation is its implementation form. All real.

## Implementation mapping
Driven: `plus-minutes`, `sim-day`, `sim-minute-of-day`, `instant-new`, `instant-decode`, `instant-add-millis`
(including literal starts, `E-time-fine-clock` 1,835,008 cases). The test
`a_literal_fraction_of_sixty_thousand_serializes_but_does_not_restore` exercises the F-03 bypass in Rust.
**Not driven**: `tick_instant` and `horizon_tick` are private; the 32 `tick-instant` corpus lines have
model-expected values and no executor (manifest `undriven_ops`), yet `cases` lists `tick-instant` as evidence.
Not covered: the sub-minute conversions at `verbs.rs`, `life/nerve.rs`, `server/main.rs` (in `gaps`).

## Findings
1. (medium, coverage) `horizon_tick` is in `symbols` and `formal` but nothing is proved about it.
   `horizonTick` returns `Option Int` (collapsing Rust's three failures: `millis == 0`, `horizon < anchor`,
   `u32` overflow), and `horizonTick_difference` is an identity of Int arithmetic, not a property of
   `horizon_tick`. The precedes test in Rust uses the derived `Ord`; for the very literal instants this
   contract warns about it disagrees with time: `#eval horizonTick ⟨6,0⟩ ⟨5,60000⟩ 100` is `some 0`, while
   Rust returns `Err("encounter horizon precedes admission")` (lexicographic `⟨5,60000⟩ < ⟨6,0⟩`).
   Correction: model the three guards in `horizonTick` with refusal classes and prove (a) refusal on
   `millis = 0`, (b) refusal iff `lexLt horizon anchor` (stated on the lexicographic order), (c) for canonical
   anchor and horizon the value is `⌊(fine h - fine a)/millis⌋` with `u32` narrowing. Owner: found lane.
2. (low, register) `cases` for FND-06 lists the `tick-instant` op as evidence although it is undriven; status
   `conformance: inconclusive` is honest, the case list is not. Reword to "ops … (tick-instant: model-only)".
3. (low) stale line hints: `tick_instant`/`horizon_tick` are at `encounters.rs:264,271` (register: 202, 209);
   `foundation-findings.md` F-03 cites `encounters.rs:206`. Update on the next register pass.
4. (low) `tickInstant_contract` states the overflow side only as `∃ why, refused why`; the class
   (`timelineOverflow` versus `fineClockOverflow`) is not pinned, so an implementation that returns the wrong
   class passes the theorem. Pin it: refused with `timelineOverflow` iff the whole-minute carry or the minute
   sum leaves `u32`, else `fineClockOverflow`.
