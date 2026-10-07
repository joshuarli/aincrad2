# Integrated life economy candidate

Classification: mechanical purchase/fee correctness, native economic decisions and targeted Economy content. This is a source candidate for the root agent's integrated screen; no new campaign run, adoption, stage pass or reliability claim is made here.

## Production changes

- `agent/life.rs`: instant purchases and the chosen timed fee share a purse. The fee sees the proposed candidate's own acts, is recomputed when later acts change it, and rental entry can replace an inn reservation with a free home rest. Station fees use paced whole billed hours. Missing purchase/service/rent quotes fail loudly. `discretionary_col` protects living costs and subtracts queued charges; `upkeep_reserving` protects a chosen medical/nerve action's fee while applying instant care. Navigation owns its core call sites and essential-versus-optional equipment paths.
- `agent/life/apothecary.rs`: nonurgent remedies and departure purchases use living-cost spare, with queued spending removed before preparation.
- `agent/life/home.rs`: room affordability keeps the same day's board as bunk affordability. Inn prices, rental capacity and rents are unchanged.
- `agent/life/water.rs`: planning values known eligible catch tables as expected integer graded payout per hour, normalized by weights, with existing skill/yield, rare weighting, grade luck, named-fish contest and replacement bait cost. Only local observed stock discounts depletion; remote stock uses the explicitly documented authored full-stock estimate. A known local water with no positive net payout is not selected for earning a living. Future weather, other people's depletion and random draws keep this a planning estimate.
- `agent/life/medicine.rs`: closed serious injuries receive a first supporting course only from an actual self prognosis or an available patient's practitioner quote. An untrained self can choose useful paid care; already-treated/permanent/no-benefit injuries need recovery. Paid support preserves tonight's bed and board and queued spending. Bleed/infection urgency retains its separate budget contract. Nerve owns resolver benefit/exclusivity; navigation owns the protocol24 projections and RestUntilMend recovery policy. No private skill, hidden world state or raw healing constant is inferred in the chooser.

## Exact content prices

Only these prices change in `content/floors/1/{waters,larder,town}.kdl`:

| Item | Buy before → after | Sell before → after |
|---|---:|---:|
| Mud Minnow | 1 → 5 | 1 → 5 |
| Pond Loach | 2 → 10 | 2 → 10 |
| Silver Sardine | 3 → 15 | 3 → 15 |
| River Dace | 4 → 20 | 4 → 20 |
| Brown Perch | 6 → 30 | 6 → 30 |
| Pond Carp | 7 → 35 | 7 → 35 |
| Crayfish | 5 → 25 | 5 → 25 |
| Sardines on Toast | 25 → 150 | 6 → 65 |
| Fisherman's Chowder | 0 → 120 | 0 → 45 |

Toast's authored dish/menu and sole explicit vendor price also become150. Higher rarity/named fish, stocks, restrictions, practice, recipe ingredients/servings, food effects, NPC service fees, keep-days3, starting money, HP, boss asks and battle definitions are unchanged in this lane.

At neutral novice full stock, Mere gross estimate becomes3.860 col/hour, about30.88 for eight hours, against Town basic16/day. This is a finite authored work payment, not an arrival cash grant. It does not claim a novice covers Horunka36 or Tolbana66, nor that depletion disappears. Other lanes integrate field access/income, party XP and navigation independently.

## Quote and cooking audit

`price-audit.json` records nine changed item strata, every actual F1 meal shelf source (24), all positive/negative authored Haggle values and30 recipe grade×town margin rows. Basic neutral meal remains3 everywhere; bed plus two meals remains16/36/66. No ordinary fish is an IngredientDef fromShop(None) or an actual VendorStock. Card generation stocks shared shop Ingredient cards, not Fish cards; runtime purchase requires real stock. Item buy_price does not generate a runtime fish shelf.

Toast's actual house purchase is gradeIII. With both positive Haggle traits at maximum (10points,20%), it costs120 and resells for100. No free gradeV purchase exists: higher crafted grades need timed processing and consumed ingredients. Chowder has no actual shop source or house designation; its reference buy120 is also above resale at the existing purchase grades.

Recipes are preserved. At gradeI, Toast pays90 for two servings versus60 raw fish +15 bought flour/butter/salt +maximum12 kitchen fee: minimum3 processing col. Chowder pays186 versus128 raw fish +16 bought milk/butter +maximum24 kitchen fee: minimum18. Margins remain positive across all five equal-grade strata and all three kitchen fees. These are neutral-speed/yield, known-recipe calculations; personal modifiers and input caps can change actual batches. Higher-priced speciality fare is explicitly a discretionary need-cost change; cheap proper meals are untouched. Cooking/recipient use, trade concentration, gear, poverty and casualty gates still require the integrated batch.

## Focused verification and retained failures

Assertion-enabled `iteration-test`: agent life87 passed; core action37 passed, including navigation's latest recovery/fee integration; shipped-content market regression1 passed with full world invariants. Final actual market regression uses compiled shipped world/battle, legal maximum-Haggle sheet/lifestyle, observed local stock, purchased pantry grade, actual Buy→Sell wallet change and world invariants. It also checks all F1 town meal minima and actual absence of fish stock.

`focused-checks.json` records exact commands, TMPDIR under this directory and logs. The initial profile iteration life run passed86/87; its new rental/refund fixture never offered rental because native door search requires a paid bed or rough lodging. The corrected regression directly supplies the two legal quoted choices to the shared budget chooser, without changing tenancy policy. `agent-life-iteration-first.log` is preserved.

The new market test was first placed in a sibling module and could not see the existing act helper; it was moved into table_tests without a new helper or production seam. `sim-market-compile-red.log` is retained. Its next run reached all price/grade/wallet assertions, then caught an unnecessary fixture queue clear removing arrival-condition expiration events. The invariant assertion stayed; only that fixture queue clear was removed. `sim-market-invariant-red.log` is retained. The following run rejected a manually held level-five market-regular trait without its earned count. The test now backs that maximum state with the authored first + four subsequent level thresholds in sorted Earning state; the lifestyle and world invariant assertions remain. `sim-market-lifestyle-red.log` is retained. Final result is recorded in sim-market.log; no failed canonical run exists because no campaign was launched in this phase.

All scratch, logs and audit output live under gitignored `.work/b1-economy-integration/`. No dependency, formatter, push or full CI was run. Root owns the source commit, host build, integrated smoke and paired screen.
