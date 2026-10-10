# Template number boundary

Audit basis: Aincrad2 `2899eab993644e93631bc9e9b0aa050eaeb733ab`,
MiniJinja 3.0.0 from `Cargo.lock`, with the numeric handoff changes in progress.
This audits the actual worldlab report, battle sheet and explanation context
builders, rather than inferring their domains from recorded small-seed runs.

## Fields and current representation

| Runtime source | Template/context field | Representation and status |
|---|---|---|
| `SavedRun.meta.seed: u64` | `document.html`: `seed` | Raw unsigned integer. The full seed domain is supported, including `9223372036854775808` and `18446744073709551615`. The template only prints it in the title. |
| `Detail::Margin.stream: (u8, u16, u64)` | Explanation `detail/margin`: `stream`, `actor`, `counter` | `counter` is a raw `u64`; `stream` and `actor` are narrow unsigned integers. The counter is only printed in `[stream …/actor …/counter …]`. Its representation admits the full unsigned domain; this is not a claim that a normal fight reaches the maximum draw count. |
| `Economy.began_with`, `held`, `estates_held`, `earned.total`, `spent.total`: `u64` | `economy.html`: `began_with`, `held`, `estates`, `earned`, `spent` | Already ordinary decimal strings with comma grouping, produced by `report::grouped`. No raw lifetime money is passed to these fields. |
| `Economy` flow parts and tally lines: `Count.amount: u64` | `economy.html`: `flow.ins/outs[].amount`, `tallies[].lines[].amount`; chart `lines[].now`, `rules[].col` | Already grouped decimal strings. `share`, plot coordinates and path strings are computed before rendering; the unsigned lifetime amount is not handed to template arithmetic. |
| Report `Standing.xp: u64` and analysis field figures | Person `facts.html` rows and directory `scores` | Already formatted strings: grouped XP, or the analysis figure's text. `Facts::add` wraps its formatted value as explicit safe markup. Ranking remains native arithmetic over exact values before rendering. |
| Crime values, bounty totals, knowledge sale totals, fight counts and other report aggregates held as `u64` | Fact values, figures, timeline notes and prose | Converted by `grouped`, `format!` or `Display::to_string` before entering their display fields. Hashes used for fragment deduplication never enter a numeric template context. |
| Battle sheet inputs in `sheet.rs` | `battle/*.html`, including serialized gauge groups and orders | No seed or lifetime ledger enters the sheet context. Numeric fields are IDs, counts, ticks, damage, gauges or order authority; their declared integer types fit signed 64 bits. Explanation HTML arrives as already rendered safe text. |

The two raw full-unsigned display fields are therefore `document.seed` and
`detail/margin.counter`. Rust MiniJinja preserves both as unsigned values and
prints their exact base-10 digits. There is no reason to narrow their source
types or stringify every numeric context in Rust.

## Goose adapter policy

At a deliberate template re-pin, encode `document.seed` and
`detail/margin.counter` as ordinary decimal strings in the Goose presentation
adapter. Use unsigned base-10 formatting with no sign, commas, exponent or float
conversion. This preserves the Rust output for the complete `u64` domain even
though Goose's template integers are signed 64 bits. Use the same string
representation for each of these fields at small and large values. Normal HTML
escaping is sufficient for decimal digits; these fields need no safe-markup flag.

Keep existing grouped strings, explicit safe markup and all other integer fields
as their current contracts specify. This is a display boundary only: seeds,
RNG counters, lifetime ledgers, ranking and saved state retain their original
unsigned widths and arithmetic. If a future template needs numeric operations
on a full unsigned value, provide an explicit supported operation or stop with an
unsupported-capability diagnostic. Do not cast, clamp, wrap, substitute zero or
silently use floating point.

## Upstream reporting limits

Exact text formatting does not establish full-domain economy chart support.
`report/economy.rs` currently checks lifetime col against `i64` in `share`,
`col_chart` and `col_flow`; col beyond that bound panics with `col fits` before a
template receives it. Tally bar computation also checks `held.amount * 100`
through Rust's enabled overflow checks. These pre-existing arithmetic limits
are separate from MiniJinja's ability to print `u64`; this handoff does not
change them or replace their failures with a rendering fallback.

## Regression evidence and pins

The focused regressions cover both boundary values (`i64::MAX + 1`, `u64::MAX`):

- Raw unsigned values, ordinary decimal strings and safe decimal strings produce
  identical digits through the report HTML formatter.
- The actual built-in document title and grouped `Facts` sheet value preserve
  all digits.
- The actual plain margin explanation prints the full unsigned counter and the
  proposed decimal-string context produces identical text and empty mention spans.

Focused commands and actual results on 2026-10-10, using cached debug artifacts:

```
cargo test -p a2-worldlab --lib report::assets::tests
# 10 passed, including both new unsigned boundary regressions.
cargo test -p a2-battle-text --lib explanation_templates::tests::margin_explanations_preserve_full_unsigned_stream_counters
# 1 passed.
```

Aincrad3's template source/recording pin remains
`7854546c678bfc939127c9167e0517bf0cc68310`. No corpus was re-recorded and no
template pin was moved by this audit. Boundary regressions are not a claim of
complete application rendering or full MiniJinja language-feature coverage.
