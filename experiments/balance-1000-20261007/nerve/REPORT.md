# Nerve and social friction diagnostics, 2026-10-07

No candidate is recommended for adoption. These runs were launched under the original D30 instruction and completed before the revised B1-first instruction. The owner now requires B1 capped at day 7, three seeds only for smoke, eight paired for screening, twenty for the stage gate and unresolved subsystem findings closed. No subsequent simulation run was launched. All entries below are diagnostic failures; no F1 clear or F3 evidence exists.

Frozen executable: `/home/josh/d/a2-perf-evidence-2026-10-07/mimalloc-program/worldlab`. All content facets came from its sibling `content`. Explicit population 1000, floors 3, day cap 30, A2_WORKERS=1. No profile. Commands are recorded in `commands.sh`; read-only diagnostics in `inspect.sh`. Outputs: `/home/josh/d/a2-balance-1000-2026-10-07/nerve`. Every run completed with terminal reason Stalled at D30. Code identity `83a555d35ee13fe54185eb0afca0cfd451cba66dfc53550c3417a9db45b31910`; exact content/battle identity and final hash are retained per run in meta.json and summary.json. Simulation times include concurrent agent contention and establish no performance claim.

| Variant | Seeds | Calls | Signup requests passed | Arrival duties passed | Muster | Room / attempt | Deaths | Living II+ / V at D30 |
|---|---|---|---|---|---|---|---|---|
| frozen baseline | 1 / 2 / 42 | 0 / 0 / 1 | — | 0 / 0 / 0 | 0 / 0 / 0 | 0 / 0 all | 6 / 8 / 10 | 64/1, 78/0, 75/1 |
| recurring strain | 1 | 8 | 38 | 11 | 2 | 0 / 0 | 5 | 72 / 0 |
| local relief | 1 | 3 | 14 | 2 | 0 | 0 / 0 | 10 | 68 / 0 |
| renown failure strain 5 | 1 / 2 / 42 | 6 / 8 / 5 | 44 / 42 / 22 | 10 / 11 / 16 | 3 / 3 / 4 | 0 / 0 all | 7 / 7 / 14 | 68/0, 71/1, 86/0 |

Baseline rows came from root's saved baseline health.json. Counts are gate evaluations, not distinct people. Rank counts above are distinct living people by their highest skill at D30. Clear-time II+/V remains unavailable in every run. The frozen health footer still encodes old clear-day23–37 and canonical200 targets; its classification is not the owner's current target.

The three patches preserve Nerve outcomes and all combat difficulty. Recurring strain changes debt10→4, rough sleep5→2, unfed5→2, alone6→2, dungeon2→1, dark4→2. Relief increases home comfort3→6, bath share500→750, confiding24→36, quiet20→30, camp6→12, clear day2→4. Failure strain changes Renown's damaging witnessed deed strain20→5; it leaves actual betrayal's15 and all refusal/karma/social rules in place. These are pacing/social economy diagnostics, not mechanical fixes.

Failure strain is the strongest D30 coordination response among these three, but is a negative B1 result. Its betrayed ledger totals69,022 /69,333 /69,150 and living nerve IV/V counts12 /10 /12. Recurring strain s1 has betrayed131,907 and IV/V30; relief s1 betrayed120,450 and IV/V35. Reduced social strain changes later discovery/muster, but all formed companies fail the room/attempt transition. Combat difficulty cannot repair a gate before combat. Native raid announcement disallows levelIV+; permanent done-dungeon marks block labyrinth routes. However announcement evaluations overwhelmingly report unknown-room, so those nerve gates are secondary here.

The failure-strain s1 day7 snapshot gives the B1 diagnosis directly: 997 living,16 level8+,1 clear-boss-ready,zero raid calls,zero usable boss routes among the16,zero people free of activity/pending promise/raid,15 injured or below full HP. All15,655 boss-call-candidate evaluations refuse unknown-room. There is no evidence that reducing failure strain repairs B1; do not combine it merely because it improves late muster.

A bounded baseline sample illustrates why waiting needs causal investigation: actor0 at minute10080 is alive level1 in Horunka, fullHP240, fatigue60, stress48, holding eight retained commitmentIDs. His current scout-frontier intention started at9000 and still asks travel to location3. Trace9720–10080 chooses Wait/Wait/Fish/Wait, retaining that intention at utility3285. All four scoring records have no scored obligations. Therefore retained promise count alone does not prove promise waiting. The nerve ledger has two Betrayed increments18 at9780; those cause real social damage, but do not prove the current travel blockage. One sample supplies no population rate or Town retention count.

Day7/sample read commands:

```
A2_WORKERS=1 FROZEN/worldlab stuck OUTPUT/failure-strain-s1/s1 --at 7
A2_WORKERS=1 FROZEN/worldlab player BASELINE/s1 0 --at 10080
A2_WORKERS=1 FROZEN/worldlab trace BASELINE/s1 --player 0 --from 9720 --to 10080
```

Here FROZEN is the frozen directory named above, OUTPUT is the nerve output root, BASELINE is `/home/josh/d/a2-balance-1000-2026-10-07/baseline`. `stuck --at` takes days; `player --at` and trace times take minutes. Health/stuck/weekly JSON/text and the sample player/trace are saved. Town retention, D7 cohort shares and recovering-time markers need the root's planned census; existing weekly series has floor aggregates, not town residency. No ablation, 180-day run, build, test, dependency, production edit, formatter, push or commit was performed.

## Marker reader handoff

The later B0 instruction superseded additional cohort sampling. `crates/worldlab/src/marker_life.rs` implements the 31 Nerve, Body/food/medicine, Home/leisure rows at days7/14/30. Snapshot rows count living people once; `Have broken` means reached bandV, and lasting marks include held gifts still present among nerve-earned traits. Chronicle stress changes reconstruct actual relief from the verified initial state; category gaps remain explicit. Raw bounded recent ledgers are never mistaken for lifetime history.

The three Nerve gates now read snapshot bands and passive `NerveState` intervals. Historical gates require verified trace capability and capture from0. Front person-minutes count qualification at the fixed stage ask8/13/17 at each minute while alive. Recovery begins on entry into bandIII+ and ends below bandII. Dead and unrecovered cases remain right censored; a median or p90 is observed only if censoring cannot change that order statistic. Reads on an early completed campaign carry actual minute and final-state substitution flags. Missing verified days remain unobserved.

Watch rows with unavailable exact data retain specific reasons and measured subsets: old wound records cannot join all wounds to first treatment/outside return; specialised leisure episodes lack purpose/pastime identity; generic relief sources are not assigned to one of seven named groups; comfort payments between players are unclassified. Existing medicine/larder counters and complete lifestyle earning coverage provide exact dressing, fed/no-meal, habit and tried-pastime readings where supported. No present-state cause count is claimed.

Inline focused tests cover observed and absent rates, zero denominators, living band counts, recovery censoring, front/death interval boundaries and incomplete capture. Parent runs centralized verification; this agent did not run Cargo or change simulation/content.

## Relief reader correction after the first B0 baseline

The first B0 health pass exposed an incorrect read-side assumption in the relief reader: nerve-strained/eased receipts do not exhaustively record stress changes. Saved seed1 actor73 (Aoi Sasaki) last recorded stress73 in event156646 at minute3400, died in event156651, and later had eased-to84 receipt212145 at minute4680. Fatal combat carry changed actual stress73→94 before death but skips the ordinary change receipt. The dead slot still receives fade; its recent ledger and passive state record show the actual94→84 change of10. A reader comparing consecutive receipt values incorrectly saw73→84 as increasing relief.

The corrected reader pairs every decreasing ordered NerveState observation with its exact relief receipt by actor, minute and resulting stress, in occurrence order. It validates the initial state against the verified initial snapshot, chronology, source identity and unmatched observations/receipts. Corpse changes are validated but excluded from living-person relief totals. Legacy relief amount/source rows explicitly require the absent before-state capture; other supported rows continue to read. No causal simulation change or world rerun was required.

A minimal permanent regression preserves the real73→94dead→84dead sequence and receipt IDs, asserts that the paired delta is10, and asserts that corpse fade contributes nothing to living relief. A second regression rejects an omitted fatal-carry observation. The original path failed this fixture before the fix (relief-minimal-red.log). A temporary saved-run investigation also reproduced the exact failure and then passed on all three existing B0 saved runs after the fix; it was removed from production test sources. Focused final verification is recorded in relief-final-tests.log. Parent owns the separate lifetime metadata validator and complete health report rerun.
