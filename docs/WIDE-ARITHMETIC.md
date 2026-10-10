# Wide floor arithmetic

Audited against source `2899eab9` and the numeric handoff changes on top of it.
The source contains 43 production lines with 45 wide floor quotients: 14 game-rule
calls, 30 ordinary reporting calls and one Gini call. This is one more production
line/call than the earlier handoff inventory because table markers now use a wide
fraction. Test oracles and host `u128` nanosecond arithmetic are excluded.

## Primitive contracts

- `fixed::mul_div` still requires a checked i64 product and a positive i64 divisor.
- `fixed::mul_div_wide(i64, i64, i64)` floors the full product, requires a positive
  divisor, and panics if the result does not fit i64. Every i64 product fits i128;
  with a positive divisor neither the multiplication nor division can overflow
  i128. `try_mul_div_wide` shares that implementation and returns the original
  `TryFromIntError` on result overflow, for the two fallible benchmark readings.
- `fixed::mul_div_wide_u64(i64, i64, u64)` supplies the positive unsigned divisor
  needed by Gini, with the same exact signed floor and checked i64 result.

The helpers are exported from `a2_base::fixed` and the crate root. No stored width,
RNG behavior or rounding stage changes. Inputs already narrowed from unsigned
ledgers/counts keep their original checked i64 ingress. Crime retains its u32
result narrowing; Gini retains its u16 result narrowing. Existing earlier checked
sums/products, independent chart floors and post-quotient caps retain their order.
Caller-specific quotient-overflow panic text becomes the helper's named diagnostic;
benchmark result overflow remains an error. Nonpositive divisors now fail the
helper's explicit assertion. These are diagnostic/API changes, not successful
supported-domain outcome changes.

## Divisor audit

Paths below are relative to `crates/`. The call counts sum to 45. Zero-denominator
reports already represented absent evidence or deliberately used a minimum of one;
those decisions are retained. No previously unguarded report zero was found.

| Source and calculation | Calls | Positive divisor proof or guard |
|---|---:|---|
| `agent/src/agent/life/leisure.rs`, weather-adjusted relief | 1 | Constant 1000. |
| `agent/src/agent/life/water.rs`, catch cash and each contest share | 2 | Constant 1000; each existing contest round remains a distinct floor. |
| `agent/src/agent/life/water.rs`, travel-adjusted fishing value | 1 | `bout_hours` clamps to 1–255; bout is at least 60 minutes, walk is a u32 route duration. Their sum fits i64 and is positive. |
| `agent/src/agent/social.rs`, commercial surplus | 1 | `surrendered.max(1)`. |
| `battle/src/decide.rs`, situation, cautious-defense and low-resource utility | 3 | Constant 1000 at every stage. Cautious coefficient is a u16 baseline minus clamped 0–1000 boldness, calculated in i64. |
| `model/src/reckon.rs`, successive pastime shares | 1 | Constant 1000 inside the share loop; the later division by 60 remains its original separate narrow operation. |
| `sim/src/crime.rs`, theft notice | 1 | Agility rate is clamped with `max(1)` before its existing checked multiplication by 1000. |
| `sim/src/life/leisure.rs`, personal then caused strain | 2 | Constant 1000; personal floor still precedes caused floor. |
| `sim/src/verbs.rs`, rest healing | 1 | Existing assertion `rest_full_hp_minutes * 1000 > 0`; its u16 source product fits i64. |
| `sim/src/verbs.rs`, episode fatigue | 1 | Constant 60,000. |
| `analysis/src/statistics.rs`, Gini | 1 | Empty/zero-total wealth returns 0 before division. Otherwise `n > 0`, `sum > 0`; `n <= 65535`, `sum <= n * (2^32 - 1)`, so `n * sum <= 65535^2 * (2^32 - 1) < 2^64`. The divisor can exceed i64 and therefore stays u64. |
| `analysis/src/trait_value.rs`, the two pooled cohort means | 2 | Both sample-count totals must be greater than zero before the lazy mean calculation. |
| `analysis/src/metrics.rs`, campaign and per-boss gate shares | 2 | Campaign `attempts > 0`; per-boss zero attempts continue before quotient. Checked conversion to i64 retains positivity. |
| `analysis/src/metrics.rs`, raids formed per call | 1 | `called > 0` guard, then checked i64 conversion. |
| `analysis/src/metrics.rs`, voluntary switches per player-day | 1 | Nonempty roster and `world.time.0 > 0`; accepted roster is at most u16::MAX and time u32, so the count-minute product is positive and fits i64. |
| `analysis/src/metrics.rs`, aligned waking share | 1 | `waking > 0`. |
| `analysis/src/metrics.rs`, the two chronicle byte rates | 2 | Same nonempty-roster/nonzero-time guard and bounded roster-minute product as switch rate. |
| `analysis/src/metrics.rs`, rent and inn spending shares | 2 | `money_sinks > 0`, followed by its existing checked i64 conversion. |
| `analysis/src/metrics.rs`, maker-price share | 1 | `shop > 0`. |
| `analysis/src/metrics.rs`, persistence share | 1 | Existing assertion `total > 0 && above <= total`, then checked i64 sample-count conversion. |
| `worldlab/src/main.rs`, decisions per second and nanoseconds per decision | 2 | Separate `elapsed > 0` and `decisions > 0` guards; both retain fallible result narrowing. |
| `worldlab/src/anomalies.rs`, count share | 1 | Zero unsigned denominator returns `None`; checked i64 conversion otherwise retains positivity. |
| `worldlab/src/health.rs`, health ratio | 1 | Match only enters quotient for `Some(d)` with `d > 0`; other rows have no value. |
| `worldlab/src/marker_life.rs`, life reading | 1 | `valid` requires a present denominator greater than zero; invalid rows remain unobserved. |
| `worldlab/src/marker_combat.rs`, combat reading | 1 | `observed` requires a present denominator greater than zero; other rows remain unobserved. |
| `worldlab/src/marker_economy.rs`, economy/trade fraction | 1 | Denominator at most zero returns an unobserved row first. |
| `worldlab/src/marker_tables.rs`, house/table fraction | 1 | Denominator at most zero returns an unobserved row first. |
| `worldlab/src/marker_mind.rs`, mind reading | 1 | `denominator > 0`; otherwise no observed value. |
| `worldlab/src/meal_share.rs`, meal share | 1 | Zero unsigned denominator returns a null value before checked count conversion. |
| `worldlab/src/stage_health.rs`, stage share | 1 | Zero total returns unread first. Accepted counts (roster, trace minutes/XP and storage) fit i64; existing usize-to-i64 representation remains. |
| `worldlab/src/stuck.rs`, evaluated-gate share | 1 | Zero attempts writes “not evaluated” and returns before the checked i64 conversion. |
| `worldlab/src/subsystem_health.rs`, hourly vendor margin | 1 | Checked unsigned-minutes conversion, then lazy quotient only for `denominator > 0`; zero yields unavailable. Signed negative margins still floor downward. |
| `worldlab/src/report/economy.rs`, col share | 1 | `total.max(1)` before checked i64 conversion, preserving the report's existing empty-total policy. |
| `worldlab/src/report/economy.rs`, chart height | 1 | Maximum plotted wealth is clamped with `max(1)` before checked i64 conversion. |
| `worldlab/src/report/economy.rs`, flow thickness and slice | 2 | Larger total incoming/outgoing flow is clamped with `max(1)` before checked i64 conversion; the two pixel quotients remain independent. |

For Gini, sum is at most 281,470,681,677,825. In the ordered weight sum, each
term has magnitude at most 65534 * u32::MAX; the total positive coefficients are
at most `floor(n^2 / 4)` and negatives are accumulated first. Thus both partial
and final weighted sums fit i64 (their magnitude is at most
`floor(65535^2 / 4) * u32::MAX = 4,611,545,279,865,323,520`). Multiplying by 1000
needs the wide helper. Sorting, accumulation order and the final floor are unchanged.

## Verification scope

The helper tests enumerate signed endpoint products, negative fractional floors,
i64 quotient boundaries and full-u64 divisors against i128 arithmetic. Dedicated
rejections cover nonpositive divisors and results above/below the i64 range.
Gini tests retain the complete 65,535-wallet cases and add a nonzero 249-permille
case with a divisor above i64::MAX. Existing exact relief, doctrine, persistence,
ledger-ratio and report boundary expectations are retained.

Focused commands/results and the final change pin are recorded in the task's
numeric handoff evidence. The seven-day source comparison is authorized as a separate check before the
release-artifact milestone; this audit does not claim its success. Full-year
verification remains excluded.
