# Floor 3 raid retention repair — 2026-10-08

## Candidate and scope

Implementation: `b821aa48`, following expanded-content baseline `f7c739e0`. The screen uses 200 players, three floors, a 90-day cap and shipped content without overlays. Seeds are 1, 2, 7, 17, 42, 99, 314 and 2718. Seeds 1/2/42 are the tuning smoke; this is an eight-pair screen, not fresh-seed qualification.

The same repair was subsequently rebased as `e88f5b94` while storytelling work
`ad7a9055` was integrated. All four repaired Rust files and the scouting method,
consideration and ID lock match the tested hashes. The saved screen predates that
storytelling merge; its frozen producer and source identities remain authoritative.
The merged branch separately passes the 348 agent tests and documentation test,
the authored-pack regression, the worldlab/cardinal build, world/battle/narration
compilation and bridge validation. The eight campaigns were not rerun after the merge.

## Demonstrated causes and repairs

Four seed-2 baseline raids formed with 3, 3, 6 and 5 members, then dissolved before attacking. Four bounded native replays reproduce their following daily checkpoints; thirteen exact decision captures match native Turns/scoring and borrowed/owned views.

- **Mechanical correction:** accepted unfinished quests with a future turn-in step blocked all method reconsideration, even with expired protection and stronger allowed raid continuation. Quest goal cleanup still preserves return/turn-in work; methods now compete by the existing utility margin after their protection expires. Discovery cleanup retains its previous behavior.
- **Navigation correction:** boss-route scouting rewarded generic frontier information even after the actor knew a complete usable boss route. The new zero-weight `boss-navigation-needed` gate limits that method to an unmet subjective route need. Independent discovery keeps its information-gain input. Current perceptions, map and beliefs remain the only route evidence.

No boss strength, reward, route, encounter or calibration values changed. Battle fingerprints match in every pair. The additive input changes content vocabulary; pack49/protocol26/battle14/save46/run14 layouts are unchanged.

## Paired outcomes

| Seed | Control F1 | Candidate F1 | Control F2 | Candidate F2 | Control F3 | Candidate F3 |
|---|---:|---:|---:|---:|---:|---:|
| 1 | 5 | 5 | 78 | 54 | not cleared | 66 |
| 2 | 7 | 4 | 52 | 40 | not cleared | 60 |
| 7 | 6 | 4 | not cleared | 34 | not cleared | 46 |
| 17 | 5 | 6 | 77 | 25 | not cleared | not cleared |
| 42 | 6 | 11 | 73 | 27 | not cleared | 41 |
| 99 | 9 | 6 | 75 | 42 | not cleared | 65 |
| 314 | 6 | 6 | 51 | 35 | not cleared | 51 |
| 2718 | 6 | 5 | 55 | 24 | 85 | 38 |

**Floor 3 clears improve from 1/8 to 7/8.** Six pairs change from no clear to clear; the one control clear also clears under the candidate, and seed 17 misses on both sides. Floor 2 clears improve from 7/8 to 8/8. The three repaired smoke seeds clear Floor 3 on days 66/60/41.

Among the seven pairs with Floor 2 clears on both sides, the paired median clear-day difference is −31 days; the repository bootstrap interval is [−46, −16]. Floor 3 clear-day comparison has only one common clear pair (85→38); its degenerate bootstrap result does not establish a population timing effect. The seven candidate Floor 3 clear days range 38–66, with conditional median 51. Those observations are not a qualification rate.

## Cooperation and cost

All seven Floor 3 clears are actual shared fights with three or four same-side players: 22 clearing participants, all active survivors, no flights. Four clear worlds carry same-guild standards with typed receipt/setup provenance; three mixed-company raids carry no entering guild combat statuses. Standards have conditional activation rules, so their presence does not establish that every effect fired or that a guild buff caused the win. In seed 42 the carried discipline status lacks the active same-company leader it requires.

Six of seven clear fights create wounds. Three participants carry permanent injuries: seed 1 loses a right hand; seed 2 has a permanent right-leg wound; seed 2718 loses a right arm. The remaining overall populations at clear contain 182–198 survivors. These counts do not establish every surviving frontliner is fit, or qualify a functioning society.

Entering scoped guild commands are empty in these fights. Later generic battle orders were not replayed and remain unobserved. Actual shared-guild combat authority delivery remains a separate qualification item.

## The remaining miss

Seed17 opens Floor 3 on day 25 and its field boss falls on day 37, but its sixteen Nerius calls begin around day 79. Fourteen completed calls fail the minimum signed roster; the last two end before muster. No floor-boss raid forms.

One bounded 24-hour replay (21 actors, 1,059 native decisions) reproduces its saved checkpoint; four exact captures also pass borrowed/owned and counted-observer parity. Direct keyed hearing is observed, so the aggregate UnknownMeeting counter does not prove a local delivery failure. Some renewed-call beliefs retain expired dates under the generic conflicting-evidence rule. A representative actor first refuses on negative held reputation; another first lacks sufficient notice confidence, then becomes eligible but chooses stronger private scouting. Both hold stale earlier-boss progress; the caller knows those falls but its recruitment packet does not include that context.

No contact or resolver bug is established for this miss. The next bounded coordination questions are how prerequisite-clear news reaches potential recruits, why navigation discovery delays the first calls, and how renewed notices should interact with existing belief confidence. Changes must preserve skeptical refusal, private purposes and incomplete subjective knowledge. No extra threshold, compulsory signup or belief override was adopted.

## Verification and remaining gates

- Agent: 348 unit tests and one documentation test pass. Both cause regressions reproduced before repair; existing quest return/turn-in assertions remain intact.
- Authored-pack scouting check, world/battle/narration compilation and bridge validation pass; dense world IDs regenerated.
- All eight candidate worlds pass invariants, saved replay and duplicate native-run hashes. A separate process also rebuilds and replays seed 2 from its fresh seeded world to the exact final hash `68a7a17d4bec86e52c26f4773a9826c990520fae40806682fe17bdd8c39355ed`. Empty external input logs do not qualify external replay.
- The three-seed sampled memory gate passes at 352,620 bytes/player; the five additional seeds include a peak 397,225 against 393,216, so the eight-seed memory gate still fails. Early clears shorten storage horizons; this is not a storage implementation improvement.
- Chronicle maximum 5,437 bytes/player/day exceeds 2,048. Speed remains pending a release measurement. Full workspace CI was not run.

The screen supports retaining the repair. Full balance, performance, external replay, guild-command and fresh-seed qualification remain open before widening to five floors.

## Retained evidence

Local evidence is under `.work/floor3-diagnostic-20261008/` and `.work/floor3-repair-screen-20261008/`:

- Baseline and candidate executable/source/calibration/authored-content freezes; all per-seed metadata and saved-file hashes.
- `paired-control/pairing.json`, `paired-candidate/pairing.json`, `paired-outcomes.json` and `paired-compare.txt`; the initial three runs are reused within each eight-seed set with identical producer/content identities.
- `raid-trace/REPORT.md`: baseline chronology, four checkpoint reproductions and thirteen exact decision captures.
- `clear-evidence/REPORT.md`: actual rosters, entering membership reconstructed before casualty mutations, typed standard receipts, outcomes, injury carry and 623 unchanged candidate saved files.
- `miss17/REPORT.md`: all calls/signups, the bounded native replay, four exact observations and 392 unchanged saved files.

Baseline producer: `3326facfaa7f0570bf9aa21e6eb17305a1c94892bdb9154a15b3d95ac7e9edd8`.
Candidate producer: `13e6a4f4471dd00aa1f9f9900a7537c74b24637a787a018ea2f15eeb1d0f7bad`.
