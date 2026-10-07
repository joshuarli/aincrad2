# Economy diagnostic evidence

These 30-day runs began before the staged day-7 contract update. They are diagnostics only. No candidate is recommended for adoption; all baseline and candidate seeds failed to clear any floor. Subsequent work must begin with the complete marker readers and the day-7 feasibility/capacity audit.

All runs used the frozen mimalloc binary, frozen content for world/battle/text, 1,000 players, three floors, no exercise profile, and A2_WORKERS=1. Commands and failed starts are in plan.json. Per-run code, content, battle, and final hashes are in results.json. Concurrent timings do not establish performance.

| Seed 1 screen | Deaths at D30 | Town stayers | Living rank II+ | Living rank V | Raid calls | Attempts |
|---|---:|---:|---:|---:|---:|---:|
| keep-one-day-s1 | 8 | 905 | 52 | 0 | 0 | 0 |
| preparation-share-600-s1-retry | 10 | 904 | 61 | 0 | 0 | 0 |
| f1-gear-half-price-s1 | 8 | 901 | 65 | 2 | 0 | 0 |

Ranks above are horizon observations. With no clears, the at-clear rank target is unobserved. Larger remedy spending buys more remedies while reducing equipment spending and does not produce a call. Halved shelf prices were selected for a three-seed diagnostic repeat solely because they modestly increased leaving town in seed 1.

| Seed | Baseline D30 deaths | Half-price deaths | Baseline town stayers | Half-price town stayers | Half-price calls / musters / attempts |
|---|---:|---:|---:|---:|---|
| 1 | 6 | 8 | 883 | 901 | 0 / 0 / 0 |
| 2 | 8 | 3 | 908 | 913 | 0 / 0 / 0 |
| 42 | 10 | 4 | 910 | 898 | 1 / 0 / 0 |

Health found no mechanical failures or invariant errors in completed candidates. Behavioral review candidates remain saved in health.json. The first failed transition remains preparation/discovery and calls; price changes do not establish a causal repair.

| Seed | Baseline D7 inflow / outflow | Half-price D7 inflow / outflow | Baseline wallet p50 | Half-price wallet p50 |
|---|---|---|---:|---:|
| 1 | 40,776 / 259,846 | 42,564 / 245,431 | 66 | 80 |
| 2 | 41,292 / 258,527 | 41,707 / 245,242 | 66 | 77 |
| 42 | 40,845 / 259,477 | 37,254 / 246,706 | 66 | 78 |

The seven-day cash window excludes initial wallets. Baseline seed 1 loses 259,846 col against 40,776 entering: 637.2%, versus the authored 60–100% watch band. Food (42,598) plus beds (45,110) alone exceed twice the inflow. Pastimes consume 48,104, gear 47,226, remedies 23,310, and rent 11,083. Half-price gear reduces the gear sink to 23,983 but total outflow remains 245,431 against 42,564 entering (576.6%). Day-7 casualties worsen from two to six. Starting wealth is being spent down; this is not an income-balancing repair.

At D30 baseline seed 1, wallet p50 is 1 col; 822 of 994 living people have under 10 col and 916 have under 100. Wallet measurements include every living player sheet, including brief sheets. Equipment type counts, actual held item kinds, and purchases are retained in results.json; held goods include unworn items and estates and must not be mislabeled as equipped gear.

## Authored bounds and population capacity

- Level 8 requires 7,000 XP at the default XP rate. XP and coins are separate constraints; learning agent owns the full XP bound.
- A neutral-price optional preparation package costs 2,172 col: a 900-col iron weapon, 700-col vest, 20-col bandage, 90-col medkit, seven 60-col Tolbana bunks, and fourteen 3-col meals. Two arrival draughts are already free in the starting kit. This needs 1,872 col beyond the initial 300, before repairs, injury treatment or tempering. These upgrades are not legal raid admission requirements, and this package alone does not prove the raid impossible.
- The 39 Floor 1 encounter groups refill only at DayStart, despite 58/hour authored respawn totals. There are seven dawn refills plus the initial fill before minute 10,080: at most 312 ordinary groups. The corrected day-3 bound is initial plus three refills, 156 groups. These exclude non-pool ambushes and other mechanisms; neither proves impossibility.
- Even selecting every largest encounter group and maximum coin roll, one fill yields at most 14,300 direct monster col, or 114,400 through day 7. This excludes loot, stock/item sales, quests and fortune income; realistic routes and encounter weights reduce it.
- F1 authored dwellings total 146 beds: Town of Beginnings 71, Horunka 27, Tolbana 48. That is 73% of 200 people but 14.6% of 1,000. Inn bunks/rooms have no occupancy limit. Vendor shelf quantity is unlimited; affordability and backpack space constrain purchases. Tavern attendance has no global seat limit; conversation capacity is per attendee.
- Provisions use money left after keep-days reserves. Equipment and remedies use uncommitted col directly; reducing keep-days does not directly release their spending budget. A starting wallet covers seven Town bunks and two cheap meals/day (112 col), but not seven Tolbana bunks/meals (462). Housing savings and sharing are economically relevant.

The finest next experiments are population-scaled encounter and dwelling capacity ablations at seven days, paired against a frozen baseline, after every gate reader exists. Shelf-price halving has no adoption claim.

## Execution failure

The first preparation-share start was interrupted with exit 130 after being launched prematurely while the preceding batch finished reporting. Its partial output remains saved. The retry completed after the earlier process exited. No failed run is counted as a completed candidate.
