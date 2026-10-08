# Guild meals and carrying capacity, 2026-10-08

A saved 200-player, three-floor seed-42 diagnostic reproduced the native buyer's
exact decision and following complete world hash before branching. At minute
40,303, a paid extra serving of Barley Porridge cost three col and was deposited
by player 61 in company 20. Both instant acts succeeded, the buyer retained two
personal meals, and physical ledger validation passed. At the 40,320 service,
member 63 was alive, present and unfed, but their full nine-place pack prevented
the new food stack from being received. The serving remained stored. This trial
proved a paid deposit, not a meal benefit or autonomous procurement.

## Resolver change

A Mess serving is received and immediately eaten in the same resolver
transaction. Its final state contains no extra carried food. Carrying capacity
therefore no longer prevents table service. The temporary pantry entry and
quantity must still fit their bounds. Real store withdrawal, contributor and
recipient attribution, food loss accounting, ordinary meal effects, attendance,
maintenance and refusal to feed someone already fed remain enforced.

The focused regression starts with a full pack and a different personally held
dish. A real stored serving is eaten, personal provisions and final pack usage
are unchanged, and the named taking, one Eaten loss, physical ledger and world
invariants are checked. Before the resolver change it failed at ate_today.
All eleven guild service tests then passed, including pantry quantity bounds,
absent members, dark works and real Quartermaster transfers.

This establishes table service behavior. It does not establish autonomous guild
stocking, population-level benefit or a qualified campaign.
