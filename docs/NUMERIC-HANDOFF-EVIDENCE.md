# Numeric handoff execution evidence

Initial inspected baseline: `2899eab993644e93631bc9e9b0aa050eaeb733ab`.
Owner changes advanced the shared branch during implementation; the integrated
handoff commit is `7170a141`, whose actual parent is `f2b0d3e4`. The bounded
qualification uses that combined revision rather than the initial baseline.
The implementation is committed with this register; its commit is recorded in the
Aincrad3 closure record. Commands ran in Aincrad2 on 2026-10-10 using the pinned
Rust toolchain and ordinary debug profile, with overflow checks enabled.

## Scope and contracts

All eight requested implementation items are closed; see
[PORTABILITY-HANDOFF.md](PORTABILITY-HANDOFF.md) for dispositions and
[WIDE-ARITHMETIC.md](WIDE-ARITHMETIC.md),
[NUMERIC-ENVELOPE.md](NUMERIC-ENVELOPE.md),
[FIXED-CAPACITIES.md](FIXED-CAPACITIES.md), and
[TEMPLATE-NUMBERS.md](TEMPLATE-NUMBERS.md) for source proofs and boundaries.

World pack format changes from 64 to 65 and story pack from 5 to 6. Save format
59 and protocol 38 remain unchanged; content fingerprint validation still rejects
old snapshots bound to changed packs. Historical participant receipt groups grow
to the roster bound. Raid hunts no longer count or record a suspended party hunt.
Checked clock/trip exhaustion and unrepresentable legacy market means stop with
named integrity diagnostics. Wide quotient helpers preserve successful results
and introduce shared diagnostic/API contracts.

## Focused checks

The component evidence records 47 base tests, two Gini tests, two relief tests,
one composed doctrine utility test, 27 numeric-envelope/normal-trip tests, and
33 distinct capacity tests (plus nine story tests repeated after the hunt repair).
The renderer commands below are the actual executed debug commands; they replace
an earlier proposed iteration-test invocation.

The coordinator additionally ran
`cargo test -p a2-sim --lib world::handoff_boundary_tests`: **6 passed**. These
cover exact last-minute deadlines, overflow, shared same-minute decision budget
and reentry, malformed restored raid rosters and oversized restored receipt actors.
The integration log is `.work/numeric-handoff/root-final.log`.

| Additional command | Result |
|---|---|
| `cargo test -p a2-content --lib infection_numeric_tests` | 1 passed |
| `cargo test -p a2-analysis --lib rarity_numeric_tests` | 1 passed |
| `cargo test -p a2-analysis --lib persistence_shares_preserve_full_native_sample_counts` | 1 passed |
| `cargo test -p a2-analysis --lib accumulated_waking_shares_keep_wide_counter_products_exact` | 1 passed |
| `cargo test -p a2-battle-text --lib explanation_templates::tests::margin_explanations_preserve_full_unsigned_stream_counters` | 1 passed |
| `cargo test -p a2-worldlab --lib report::assets::tests` | 10 passed |
| `cargo test -p a2-worldlab --lib report::economy::numeric_boundary_tests` | 1 passed |
| `cargo test -p a2-worldlab --bin worldlab meal_shares_preserve_wide_counter_products_and_unsigned_empty_counts` | 1 passed |
| `cargo test -p a2-worldlab --bin worldlab marker_tables::tests` | 1 passed |
| `cargo test -p a2-agent --lib successive_instant_hub_journeys_finish_without_replaying_the_previous_destination` | 1 passed |
| `cargo test -p a2-agent --lib unload_full_pack_keeps_a_capable_current_market_across_instant_hub_ties` | 1 passed |

Exact arguments, status and wall time are retained in
`.work/numeric-handoff/focused-results.json`; each command has its own log there.
Counts above describe distinct component sets and additional executions, not a
claim that every repeated execution is a new test.

## Reproductions and corrections

Before fixes, regressions reproduced saturated ordinary deadlines, trip identity
wrapping, signed legacy-market truncation, historical raid-signup receipt overflow,
single-person story bindings incorrectly refused by the combination budget, and
raid hunts overflowing a six-person party receipt. Corrected restored-state
fixtures reproduced acceptance of oversized raid/receipt data before the guards.
Component documents retain exact baseline commands and diagnostic evidence.

The coordinator's first progress fixture lacked policy curves and its first actor
fixture lacked a required deciding actor. Both fixtures were corrected before
claiming the relevant production reproduction. The corrected actor test was run
with only the new actor guard temporarily removed, then that guard was restored.
No test expectation was weakened to accept a production failure.

## Remaining qualification

These are focused behavioral checks, not whole-world parity or campaign success.
The owner subsequently authorized seven-day native/owned-controller comparisons
and snapshot/replay checks before the release-artifact milestone. Those results
will be recorded separately against the committed revision. Full-year verification
remains excluded; full CI, complete battle/balance qualification and performance
qualification have not been run by this change. No benchmark improvement is claimed.
