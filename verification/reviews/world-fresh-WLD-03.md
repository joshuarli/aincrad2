# WLD-03 fresh review

Verdict: conservation/counter-update slice accepted; full obligation unsupported. See [scope and verification](world-fresh-SUMMARY.md).

`transfer_conserves` assumes initial `MoneyOk` and an actual successful transfer; it preserves the identity, holdings and all accounting counters. `mint_moneyOk` and `sink_moneyOk` preserve accounting by changing the source/sink counter by precisely the committed amount. Their counts-once statements quantify one invocation, not a request or causal identity.

The independent valid setup has a real successful debit/credit, an insufficient-funds refusal, and a weakening where an unmatched credit breaks accounting. Repeating the same transfer twice succeeds and pays twice. The algebra has no deduplication key, so request-level exactly-once must remain a separate durability obligation. This is ordinary action repetition, not an incorrect retry policy proved by this model.

`TransferFrame` now preserves every nonbalance field, including time, rules, populations and commitments. It intentionally excludes wallet, purse, hearth and bounty fields. Conservation plus this frame does not certify the exact endpoints or untouched balances: the independent three-player witness redistributes an unrelated wallet while satisfying both properties. Actual `transfer` is defined by two targeted point updates; no counterexample to that definition is alleged.

Production fees/refunds/rewards, classified ledger counters and all inventoried monetary mechanisms are not connected by these theorems. The model's explicit holder sums and supplied limits must not be presented as a verified complete production census.
