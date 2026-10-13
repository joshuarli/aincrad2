# WLD-03 independent first review

X12 review at `02d2eda1`, limited to the public contract, register, and Lean statements/definitions.

Contract: transfers conserve currency, with sources/sinks recorded exactly once; accounting includes wallets, purses, stores, lots, crime holdings, fees, refunds, and rewards.

Verdict: **partial**. `transfer_conserves` proves unchanged total holdings and accounting counters, conditional on `MoneyOk` and a successful transfer. The transfer definition debits then credits, handling equal source/destination correctly. `mint_moneyOk`/`sink_moneyOk` and their validity theorems preserve accounting. `mint_counts_once`/`sink_counts_once` prove the corresponding aggregate counter increases by exactly the amount on one successful invocation. `WithinLimits` guards each modeled holder's representable amount.

The modeled holders are wallet, purse, hearth money, and aggregate bounty. Theorems do not enumerate source/sink categories, fees/refunds/rewards, or classified ledger records. “Exactly once” here is a counter update per invocation; there is no receipt identity or uniqueness theorem for individual source/sink records. The register explicitly states classified counters are unprojected and nonzero sources/sinks undriven. Those declarations do not close the broader public obligation.

Positive preconditions are satisfiable: the registered purse gift is a real debit/credit witness. Review checks also successfully mint and sink one unit, mint to an empty dwelling hearth and bounty holder, and run a two-effect mint/sink trace. `ValidB` holds in their starting worlds. Thus the model does not prove conservation by refusing all money effects. The register's sole gift witness does not itself witness mint, sink, hearth, or bounty.

Cheapest weakened counterexamples are already concrete: credit five units without debit/source record (`weakCredit_breaks_money`), or debit four units and abandon the credit (`weakPartialTransfer_breaks_money`). Both violate the accounting identity. A separate weakened source recorder could increment its category twice while leaving the aggregate correct; the present state cannot express that discrepancy.

Verification: elaborated `transfer_conserves` and kernel-checked the additional positive cases. No implementation mapping, nonzero-source conformance, classified-ledger checks, or full proof replay was performed. Keep the aggregate-accounting proof and explicitly leave classified and causal recording claims open.
