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

## Autonomous supply follow-up

The three current 200-player, three-floor native runs clear Floor 3 on days
31, 28 and 26. The current pack format is 51. The first audit label mistakenly
declared format 50; aggregation rejected it. A corrected run reproduced every
floor and final hash, and its version constants, source, executable, library
inputs and saved files were verified together. An older release run with a
different pack fingerprint is not a meal-only counterfactual.

Recorded native deposits total 4, 7 and 0 across seeds 1, 2 and 42. The final
sixteen-entry company ledgers omit their earlier food history. Retained daily
and floor checkpoints establish eight named food takings with matching actual
consumption; seven improve ordinary members' fed conditions, including six
contributions consumed by someone other than their supplier. Seed 42 still has
no stocking evidence.

One complete paid chain is verified by a bounded native replay and exact
borrowed/owned decision parity. Yulier buys one extra porridge serving for two
col at minute 20,340, taking personal provisions from two to three. At 21,660,
she deposits one, retaining two and spending no further money. Sho consumes
that named common-store serving at 25,920 and gains fed and savour conditions
for 600 minutes. Yulier's authored combat multiplier is one. The original
native travel action at the deposit fails for insufficient col; the successful
storage act and that failure are both retained. No new input was imposed in the
native replay, whose complete following world hash matches the saved run.

This proves an autonomous paid supply chain and table service benefit. It does
not prove boss victory dependence on guilds or a qualified campaign.
