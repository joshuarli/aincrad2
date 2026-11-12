# AINC-12: Report bundle prices without inventing fact proceeds

Status: draft

## Summary

Treat a recorded fact-sale price as the price of its exchange, linked by commitment.
Show that a fact participated in that sale. Report individual fact proceeds only if
an explicit allocation rule is adopted. This work stays deferred with the history page.

## Motivation

The exchange recorder emits the full payment on each fact-sale event in a bundle
([social.rs](../../crates/sim/src/social.rs)). The existing multi-good exchange test
records the same 13-col payment for its fact and guide legs. That is sufficient to
describe the transaction; it does not say how much each fact earned.

`Travel::col` sums those amounts per fact, and fact sheets display prices as an amount
each. The report selects fact sheets by those sums; the knowledge board uses them as
a tie-break after sale count. Person-level totals already deduplicate commitments and
are not inflated by this path. The issue was recorded in the old backlog and remains
visible in source; this review did not render a current saved-world report.

## Design

Resolve each sale through its commitment and keep the full transaction amount once at
that level. A fact's sale history can show the buyer, seller, time and the bundle in
which it participated. Label the amount as the exchange price and provide enough
context to distinguish a sole-fact sale from a sale containing several facts or goods.

Keep sale participation counts as such. Do not sum the repeated transaction value and
label it individual fact proceeds. Remove proceeds-based fact ranking unless it is
explicitly renamed and explained as bundle participation value; prefer ranking by
distinct sale count and existing stable tie rules while allocation is undefined.
Person-level totals should continue to deduplicate by commitment.

This is an analysis and presentation change. Preserve the exchange ledger and existing
event meaning, including historical saved runs; do not alter prices, resolver behavior
or money conservation. If a transaction cannot be resolved, show the limitation rather
than inventing an allocation from repeated event amounts.

Verification should include one paid bundle containing multiple facts and another good,
a sole-fact sale, repeated sales of the same fact, and a barter with no cash price.
Check the labels, ranking and sale counts, and require unchanged transaction and person
totals. A rendered fact sheet should make the unit of its money amount unambiguous.

## Alternatives considered

- Divide payment equally among fact events. This invents prices, ignores other goods,
  and depends on how an exchange happens to be represented as events.
- Attribute the full price to every fact as revenue. Those amounts cannot be added
  across facts and do not represent an allocation of the payment.
- Record negotiated allocations in new exchange data. This can support true per-fact
  proceeds, but it changes the domain contract and historical-data treatment.

## Open questions

Does the product need per-fact proceeds, or only evidence that knowledge trades?
Prefer transaction-level prices and fact participation now. If per-fact proceeds are
required later, specify the allocation, treatment of other goods, rounding and historical
unknown values before changing the event contract.

Should a fact ranking use sale count or clearly labeled bundle participation value?
Prefer distinct sale count: it is directly observed and does not imply an allocation.
Keep any money-based ranking behind an explicit explanation of its unit.

## Decision

Pending. No exchange economics or history-page implementation changes in this review.
