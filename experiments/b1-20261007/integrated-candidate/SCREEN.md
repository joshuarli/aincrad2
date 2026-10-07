# Integrated first-floor screen, source 2dcaf63

## Producer and scope

The frozen candidate is `.work/native-integration-program/`, source commit `2dcaf633e6c6127cdd12ef5f22110b445533be92`, executable SHA256 `1483ae7ac2537b0e821c6913ca2cc700549d7bf478740fc4c68fb53cb215ee3d`, code identity `79a14d17c14826231cb45bfd3f850f79a72b38dbd93c99fb42557bdebf7c5424` and world fingerprint `eb46def0f3e2ee8430d495d3b2c0127f23052c552f87b920e65ce90328c46d41`. The archive includes the source, content files and their hashes.

The paired control is archived source `112572288f03616ba4c9a46356cc699cfa2d1364`, executable SHA256 `7ffdb654b09263560ba189daf832a44b8440761d2c101fe5fb30c777ed36363c`, code identity `304f8013702ee03b5603ff9b279872de90d67c42f89957b52fa87c77d2fe7996` and world fingerprint `ab12caff3ade9605898283ff1fce759fae86ccdf1db1dd78ede5fe78f36c819f`. Each side uses its matching executable to read its saved layouts.

Both sides retain battle fingerprint `a4df61a657e78195a258c6f0f8eea7c3131ee9d6936a298fb14642bdaaec7843`. The prepared battle references, boss admission and engine parameters remain unchanged.

All runs use 1,000 players, three built floors, seven elapsed days, no overlay or profile and `A2_WORKERS=1`. Seeds are 1, 2, 42, 3, 4, 5, 6 and 7. The initial three-seed candidate smoke and existing three-seed corrected control are reused in the paired screen; those artifacts are counted once. Ten additional worlds supply the remaining five pairs. Raw runs, requested seed lists, execution logs and each side's `health.json` are under `.work/integrated-b1-screen/`; the smoke is `.work/integrated-b1-smoke/`.

## Outcomes

Eight of eight requested worlds are valid on each side. There are no execution failures, invariant breaks, passive mechanical failures or missing runs. Every world reaches the seven-day cap; each ends Stalled without any floor clear. The candidate fails the screen. A twenty-seed acceptance run is deferred while its earliest demonstrated failures are repaired.

| Seed | Control Front | Candidate Front | Candidate hurt-ready (resolver) | Candidate usable route | Candidate deaths | Candidate Rank II | Candidate living level median |
|---|---:|---:|---:|---:|---:|---:|---:|
| 1 | 17 | 184 | 170 | 0 | 14 | 109 | 1 |
| 2 | 13 | 175 | 163 | 0 | 18 | 71 | 1 |
| 42 | 14 | 205 | 183 | 0 | 27 | 74 | 1 |
| 3 | 19 | 188 | 171 | 0 | 14 | 110 | 1 |
| 4 | 16 | 226 | 204 | 0 | 14 | 51 | 3 |
| 5 | 19 | 189 | 170 | 0 | 25 | 72 | 3 |
| 6 | 16 | 190 | 172 | 1 | 27 | 96 | 3 |
| 7 | 12 | 243 | 226 | 0 | 17 | 74 | 3 |

The resolver hurt-ready column uses the existing progression check. The stricter clear-time fitness marker remains unobserved because no clear snapshot exists. Its threshold must not be inferred from this column.

## Gate readings

The existing 28 gate readers are implemented. For the relevant day-seven and Floor 1 columns, missing evidence remains a miss; Floor 1's previous-floor survivor column is not required. The compound judgment requires both an in-band batch median and misses in at most a quarter of requested seeds.

| Gate | Median in thousandths of its unit | Band | Misses / requested | Compound result |
|---|---:|---|---:|---|
| Front | 194 | 5–10% | 8/8 | miss |
| Field | 198 | 40–55% | 8/8 | miss |
| Support | 14 | 15–25% | 8/8 | miss |
| Sheltering | 571 | 10–20% | 8/8 | miss |
| Sleep in the Town of Beginnings | 416 | at most 70% | 0/8 | met |
| Any one gathering or making trade (fishing, foraging, cooking, mixing, tailoring, carpentry) as a person's main work | 320 | at most 5% | 8/8 | miss |
| Waking hours spent waiting with no step that can bind | 43 | at most 8% | 0/8 | met |
| Living people meeting the boss's level ask on the day of the clear | unobserved | at least 60 | 8/8 | miss |
| Of those, fit to fight (above 80% health, no serious wound, nerve not in its two worst levels, a working weapon) | unobserved | at least 70% | 8/8 | miss |
| Raiders killed in the clear | unobserved | at most a tenth | 8/8 | miss |
| Survivors of the previous floor's clear who meet this floor's ask within five days of that clear | unobserved | n/a | n/a/8 | not required |
| First person meets the level ask | unobserved | by day 3 | 8/8 | miss |
| First usable route to the boss room known | unobserved | by day 4 | 8/8 | miss |
| Half the front knows that route | unobserved | within 2 days of it | 8/8 | miss |
| The floor falls | unobserved | by day 7 | 8/8 | miss |
| Front carrying a weapon better than the one they started with | 62 | at least 60% | 8/8 | miss |
| Upgrades done by player smiths | 500 | at least 15% | 1/8 | met |
| The poorest tenth who slept in a bed and ate that day | 80 | at least 85% | 8/8 | miss |
| Death rate per fight alone, against in a group, at the same level difference | unobserved | at least twice | 8/8 | miss |
| Dead, of the initial 1,000 | 17 | 2–6% | 5/8 | miss |
| Worn down or broken | 47 | at most 5% | 3/8 | miss |
| Days for someone who reached shaken to be back below strained, median | unobserved | at most 2 | 8/8 | miss |
| Front person-days at worn down or broken | 25 | at most 8% | 0/8 | met |
| Level of the living, median | 2000 | 3–5 | 4/8 | miss |
| Rank II or above in any skill | 75 | 1–3% | 8/8 | miss |
| Rank V | 0 | none | 0/8 | met |
| Mechanical failures and invariant breaks | 0 | none | 0/8 | met |
| Living people who went a day without a decision | 0 | none | 0/8 | met |

## Earliest findings and next bounded repairs

The candidate greatly enlarges the Front and reduces sheltering, but overshoots the Front band. The living-level median is one in the original three smoke seeds, and the eight-seed batch median is two against the day-seven band of three to five. Both marker distributions and causal work delivery need repair; higher top-end progress alone does not meet this contract.

Across the original three seeds, nearly all Rank II holders have Fishing II: 108, 68 and 73 living fishers, versus 1, 3 and 1 First Aid holders. No Rank V is observed. Most qualified fishers remain level one and sheltered; fishing grants hourly practice without character-level XP. The exact delivery, empty-work and role cohorts are being examined from the captured records.

The positive route contrast is seed 6: actor 178 completes the Depths exploration at minute 9000 and later holds an organize-raid plan. Its selected instant announcement remains suppressed while serious-wound bed rest returns before ordinary plan actions. The announcement's existing meeting window starts at minute 12450, beyond this cap, so releasing the instant act alone does not establish a timely clear.

Additional source/cohort findings require focused regressions: lazy Pending earning steps are absent from the poverty-work earnings classifier; an actual `slipped-past` receipt is absent from the empty-training exclusions; book/material selection does not consistently honor configured living reserves and combined queued bills. The full-purse book fixture disables the reserve and remains valid. These repairs change native planning behavior; no new numerical tuning, battle change or acceptance is attributed to this screen.

The frozen screen remains intact. Further candidates need a new producer identity, focused checks, another smoke and paired screen. Twenty-seed judgment, watch responses, component ablations, the later floor stages and subsequent implementation waves remain outstanding. Full CI remains deferred under the owner's workflow.
