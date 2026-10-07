# Economy and trade reader definitions

Implementation: `crates/worldlab/src/marker_economy.rs`. No simulation rule, authored number, dependency, controller contract or causal state changes. All 31 assigned row names are emitted for each requested day or floor; unobserved rows retain a specific reason.

The three economy gates read:

- Better weapon: living front at the fixed stage level (8/13/17), currently equipped weapon with positive durability, attack plus authored upgrade power and crafting quality strictly above that same player's initial weapon. A stronger repaired starter without an upgrade does not qualify.
- Smith upgrade share: successful positive-value `upgrade` receipts divided by successful player plus NPC upgrade receipts through the snapshot. Failed upgrades do not enter either count.
- Poorest tenth bed and meal: living players ordered by end-day wallet then ascending player ID, rounded up to one tenth. Count the people who have both an actual counted bed-night `Slept {bed:true}` and a proper Food `Consumed` in the final day. Complete trace coverage and the explicit new-record capability are required; no record means observed zero only when capability and coverage establish observation. Legacy records are unobserved.

Other available rows use exact weekly ledger deltas and fulfilled-payment obligation transitions, personal living purse concentration, estate coin share, worn armor purchase/maker evidence, fish physical consumption under validated catch-only ingress, actual trade slots/careers, fishing emptiness, craft grade counters, repair receipts, authored unlimited-shop availability, and per-town stock prices. Weekly counters need the exact start snapshot (0/7/23 for normal 7/14/30 reads). Arrival wallets are outside the first weekly flow window. Zero denominators and percentage growth from a zero starting purse remain unobserved.

Per-item rows retain strata. Practitioner share uses the minimum of all eight trades. Bulk deviation uses the maximum absolute deviation. Material spreads provide both minimum and maximum across stocks; both must satisfy the band, and scalar maximum is display only. No missing authored trade or absent market is assigned a default.

Raid weapon-plus median follows the boss clear's causal boss-attempt receipt, including raiders killed during that fight, and their equipped item plus at the clear snapshot. A missing clear, missing participant receipt, or participant without a weapon is unobserved.

Remaining gaps are explicit: first affordability of an upgrade; ordinary make-to-use and meal maker provenance; full-time maker income cohorts and per-actor net cash; inventory at departure; field-day earnings and the next-boss equipment package; parts' makers on consumption; complete graded-sale clientele; main-trade work-time attribution; and trade adoption/abandonment across career and slots. Notable lots, generic episodes, current snapshots and a subset of unique sales are not treated as complete coverage of those populations.

Inline focused tests cover poorest-cohort tie ordering, same-person bed/meal conjunction and strict day windows, true observed zero versus legacy/partial traces, working weapon progression and broken/missing weapons, actual payment completion versus pending promises, direct gifts versus goods payments, and prevention of repeated payment counting. Generic observed/missing ratio cases cover zero denominators. The parent runs compiler and focused tests centrally; no Cargo command was run by this agent.
