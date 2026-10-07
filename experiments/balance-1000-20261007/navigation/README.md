# Navigation study, 2026-10-07

These runs were launched under the earlier 30-day diagnostic instructions. The
owner subsequently required B0 coverage for every balance marker before opening
B1, then staged caps of 7, 14 and 30. These results are diagnostic history only:
no content change is adopted and no stage gate is claimed.

Frozen program: `/home/josh/d/a2-perf-evidence-2026-10-07/mimalloc-program/worldlab`.
Frozen world, battle and text content: its sibling `content/` directory.
No exercise profile; 1,000 players, three floors, day cap 30. Each command has
`A2_WORKERS=1`; this study runs one Worldlab process at a time. Simulation timings
include contention from the other independent studies and are not performance evidence.

Saved code identity: `83a555d35ee13fe54185eb0afca0cfd451cba66dfc53550c3417a9db45b31910`.
Battle fingerprint throughout:
`d61ab5d052b0ed722bb697bbe462b1137d1206e9f92aa2853b2c075f3ba9bdbb`.
World fingerprints:

- Shorter uncertainty: `16dea3bd15bce76f45dc8f7f091c743984b73ef276d672cfcee56d1dadd28f4d`.
- Danger retention: `206dd7a7d03f19250c4cbf11a916edf664104361733c8bc87b28b528a28c6aaf`.
- Discovery priority: `cfbf8e1688a79db616ca8f1e5f54bde644cf1d33ffc0f09b4291bda01bc6e0bf`.

Screen seed 1 for `shorter-uncertainty.kdl`, `danger-retention.kdl`, and
`discovery-priority.kdl`. Repeat the strongest transition improvement with seeds
1, 2 and 42. Results go under
`/home/josh/d/a2-balance-1000-2026-10-07/navigation/<variant>`.

```sh
A2_WORKERS=1 /home/josh/d/a2-perf-evidence-2026-10-07/mimalloc-program/worldlab batch \
  --content /home/josh/d/a2-perf-evidence-2026-10-07/mimalloc-program/content \
  --battle-content /home/josh/d/a2-perf-evidence-2026-10-07/mimalloc-program/content \
  --battle-text /home/josh/d/a2-perf-evidence-2026-10-07/mimalloc-program/content \
  --players 1000 --floors 3 --seeds 1,2,42 --day-cap 30 \
  --overlay /home/josh/d/aincrad2/experiments/balance-1000-20261007/navigation/danger-retention.kdl \
  -o /home/josh/d/a2-balance-1000-2026-10-07/navigation/danger-retention-three
```

The three seed-1 screens use the same command, replace `--seeds` with `1`, and
replace overlay/output with `<variant>.kdl` and `<variant>-s1` respectively.

No overlay grants truth, changes a starting player, or adds a controller exception.
No teleport rules are included. A later Floor 2/3 combined candidate must include
the separately requested unlocked-floor travel feature.

## Diagnostic results

Every run below ended `Stalled` at day 30 with zero Floor 1, 2 or 3 clears and zero
boss attempts. Failed clears remain in the denominator. No clear-time rank
observation exists.

| Seed-1 variant | Deaths | Low-risk town stayers | Explore receipts | F1 raid calls | F1 musters | Simulation seconds |
|---|---:|---:|---:|---:|---:|---:|
| Shorter uncertainty | 7 | 768 | 882 | 0 | 0 | 18.034 |
| Danger retention | 4 | 911 | 587 | 3 | 0 | 21.208 |
| Discovery priority | 10 | 896 | 618 | 0 | 0 | 18.672 |

`town_stayers` is the pre-existing low-risk population statistic: actors who had
not acted outside safe ground or the lowest field after day 3 and were still on
that ground. It is not the new sleeping-location marker or a count currently in
the Town of Beginnings.

Danger retention was repeated as a smoke diagnostic because it moved the first
downstream transition. It does not improve route timing consistently and is not
an adoption candidate.

| Seed | Deaths | Town stayers | F1 calls / musters / attempts | Living II+ at day 30 | Living V+ at day 30 | First eligible usable boss route, sampled absolute minutes | First call absolute minute |
|---|---:|---:|---|---:|---:|---|---|
| 1 | 4 | 911 | 3 / 0 / 0 | 51 | 0 | 12960–14400 | 35280 |
| 2 | 5 | 917 | 2 / 1 / 0 | 74 | 0 | 21600–23040 | 37560 |
| 42 | 8 | 892 | 0 / 0 / 0 | 89 | 0 | 12960–14400 | absent |

The baseline's corresponding first usable-route sample bounds are 10080–11520,
14400–15840 and 14400–15840. Baseline deaths are 6, 8 and 10; living II+ at the
horizon is 64, 78 and 75; living V+ is 1, 0 and 1. None of these horizon ranks
stands in for the missing clear-time ranks. Seed 1's repeated diagnostic final
hash matches its screen's `4deaths/911stayers/3calls` outcome; no full determinism
gate was run.

## Scout discovery and factual handoff

Baseline seed 1 reaches the authored level-8 ask at absolute minute 3630 through
actor 333. Scout Akira Yamada (382) first has a usable route to Illfang's Chamber
in the sampled interval 10080–11520, remains level 12 and alive at minute 43200,
and has explored Town Watch Beat, Kobold Warrens, Sunken Spider Den and Burrow
Depths. Their only current goal is discovery. Their biography records 279
conversations and one knowledge sale. Yet all 68872 raid-call evaluations refuse
unknown room; no call forms. Terminal readiness is 46 level-qualified people,
18 with the clear-boss goal, and one with a usable route. These are current-state
counts, not a historical knowledge cohort.

The source exposes a mechanical handoff omission. Walking charts a route and its
places on the player's permanent subjective map, then removes the corresponding
belief entries. Explicit telling, fact payment and guide writing use the map-aware
knowledge lookup. Tavern gossip froze only the raw belief vector, so a scout
could talk all month without ever offering a charted route as a topic. Social
relationship news carries occupation, sightings and deaths, not route knowledge.

The smallest reproduction adds one hidden, charted way to the speaker's map,
with no belief entries, and gives them one open-sharing tavern listener. Before
the fix the listener hears no route. The mechanical fix freezes charted places
and open ways together with beliefs before pairing. Existing topic scoring,
secrecy, trust, confidence loss and ascending-ID ties still govern transmission.
Heard routes remain beliefs on the listener; their unvisited map is unchanged.

The ordered-map resolver comparison now uses the same corrected frozen knowledge;
its original raw-belief snapshot encoded the omission. Its pairing and causal
mutation oracle remains. Separate regressions cover map-only handoff, barred
ways, secrecy and disabled gossip, and no relay within the same session.

This change alters seeded social knowledge histories, with no public API, protocol,
pack format or saved-state schema change. It is a mechanical fix; all numeric
overlays above remain unadopted diagnostics. Campaign benefit is unmeasured until
the owner's B0 marker readers are complete.

## Feasibility notes

The frozen Floor 1 ordinary encounter pools sum to 39. Initial capacity plus
DayStart refills at absolute minutes 360, 1800 and 3240 supply at most 156 ordinary
encounter groups by elapsed minute 4320. Destination travel spends the same pool.
Reaching 750 distinct people through those groups needs at least 4.81 distinct
participants per group, even before repeat participants and casualties. This is
not an impossibility bound: alarms and other encounter channels must also be
counted. Startup time and day labels must not replace absolute elapsed timestamps.

## Focused verification

```sh
PATH=/home/josh/.cargo/bin:$PATH cargo test --profile iteration-test -p a2-sim \
  gossip_hands_on_a_charted_route_without_charting_the_listeners_map --lib
PATH=/home/josh/.cargo/bin:$PATH cargo test --profile iteration-test -p a2-sim gossip --lib
PATH=/home/josh/.cargo/bin:$PATH cargo test --profile iteration-test -p a2-sim map::tests --lib
```

The first command reproduced the missing charted route before the fix (one
failing test, expected assertion). After the fix, 12 gossip tests and 5 map tests
passed. Existing dead-field warnings remain. Full CI remains deferred as instructed.

## Remaining coordination watch readers

The route reader now implements First raid call, First muster, Calls that muster,
Signers who arrive, and the longest stretch with fit qualifiers, a known route
and no open call. This is observer work only; it changes no simulation or content.

Calls are retained `RaidSignup` commitments against the floor's completion boss.
Each commitment is counted once, and each accepted person within it once,
including the caller. Musters are linked through `raid-formed` receipts with that
commitment ID. A kept presence obligation proves attendance even when the person
subsequently dies or leaves the raid. Withdrawn, broken and void signups remain
in the arrival denominator; pending attendance censors the reading.

Floor-column readers use the verified floor-clear world, so later signups,
formations and attendance outcomes cannot rewrite the clear's reading. Calls
whose formation remains unresolved at that point also censor the muster rate.
An uncleared floor remains unobserved, with its horizon call evidence explicitly
marked censored. The three saved B0 seeds have no floor clear by day 30; this
reader does not invent one or treat the absent outcomes as successful readings.

For the longest readiness gap, the reader reuses the existing fitness definition
and prints sampled fit qualifiers, subjective routes and open calls. It leaves
the continuous duration unobserved: matching daily endpoints cannot establish
that the condition held between them. Exact measurement needs an initial
readiness state and timestamped updates at every fitness, level, route-knowledge
and call-phase transition, with complete capture through the clear.

Four focused regressions were prepared: unique call/person counting and unrelated
boss filtering, corrupt muster links, preventing later successes from replacing
pending clear-time outcomes, and keeping sampled readiness distinct from a
continuous interval. Cargo was not launched while the recruitment component held
the compiler; root runs the integrated focused checks.
