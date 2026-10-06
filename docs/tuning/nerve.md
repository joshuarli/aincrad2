# Nerve tuning

These authored settings are **unmeasured**. Compiler and resolver tests establish
contracts, not population balance. The existing generated inventory is a frozen
baseline and predates these tables.

| Source | Settings | Readers |
|---|---|---|
| `rules/world/nerve.kdl`: `nerve` | Five thresholds, standing stat modifiers and shaken entry morale | `World::nerve_threshold`, shared `nerve_stat_of` |
| `nerve`: hold odds, resolve step, mark penalty | Crossing chance | `World::nerve_test`, authored `nerve-hold` chance |
| `nerve-entry` | Weight, circumstance, trait leans, mark, effect amount and days, relationship rule | `nerve_eligible`, `nerve_test`, `nerve_outcome` |
| `nerve`: reprieve minutes | Prevent recursive strain cascades | `strain_by_caused` |
| `nerve`: comfort easing, bath share, drink return | Existing home/bath/drink relief and rebound | home recovery, pastime completion, `daily_nerve` |
| `nerve`: confide easing/days/trust, wake cost | Shared social relief, cooldown and price | confiding and wake validation/completion |
| `nerve`: witness strain, quiet/camp easing | Witness and underground relief | `trap_nerve`, `camp_nerve` |
| `rules/world/leisure.kdl`: cause amounts | Sickness, time below, dark, traps and rebound sources | `daily_nerve`, `dungeon_nerve`, `trap_nerve` |
| `floors/1/items.kdl`: tools | Light fuel and burn minutes | shared `Light` resolver, dungeon clock |

Counters are authored in `experiments/exercise-counters.kdl`. Current metrics
include levels, tests, retests, mark deepening, source relief split and deaths
within one day of a break. Those rows are observability, not evidence that the
exercise run has reached every authored outcome.
