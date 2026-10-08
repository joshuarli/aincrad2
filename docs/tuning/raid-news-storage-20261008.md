# Raid news, unloading and history storage — 2026-10-08

The owner authorizes repairing stale raid news and notice revisions, checking
actual guild command delivery, and balancing historical fidelity against storage
cost. The owner also requests stronger Kirito and Asuna with mutual affinity,
and shorter, varied floor graphs. The repair screen deliberately precedes those
content changes.

## Changes and contracts

- Raid calls tell confident held news of earlier boss falls through the ordinary
  `Tell` verb. Unknown and uncertain falls remain unsaid.
- A trusted direct raid owner can revise their own meeting or location notice.
  Equal-minute causal revisions work; indirect reports and unrelated sources
  retain the existing confidence rules.
- A full pack returns to a known place that can accept spare goods. It continues
  through incapable safe stops and prepares before returning to held fieldwork,
  including exploration after an unloading detour. A capable current place wins
  ties with instant hub travel.
- Native propagation records shrink from 36 to 32 bytes. Rust callers use
  `key()` and `source()`; typed values, provenance and serialized fields remain
  exact. No canonical World or controller format changes for this representation.
- Run format 15 stores one lossless encoded chronicle, including every event,
  reason, weight and name. Daily, floor and final checkpoints share verified
  prefixes. The new `chronicle_storage_bytes` metrics measure complete encoded
  files; existing raw chronicle metrics retain their meaning. Earlier run formats
  require their frozen reader.
- Pack format 50 adds authored cast combat multipliers and initial directed
  affinities. Kirito and Asuna receive fivefold maximum HP and five primary battle
  attributes, with ordinary derived caps, and reciprocal +800 affinity. Ordinary
  consent and relationship evolution apply. This is an intentional difficulty
  change, excluded from the repair screen.
- The [layout record](compact-varied-floor-layouts-20261008.md) gives all ten maps,
  distinct topology signatures and 30–74% shorter boss approaches. Field gates,
  ordered dungeon tiers and content IDs remain intact. This is a pacing change,
  also excluded from the repair screen.

The [fidelity principle](../VISION.md) permits deterministic grouping or lossy
retention with explicit summaries and preserved consequential causal anchors.
This implementation meets the storage target without discarding historical detail.

## Eight paired repair seeds

Both producers use 200 players, three floors, a 90-day cap, shipped content and
the same eight seeds. World and battle fingerprints match across every pair.
There are no overlays. The control source is `5524cb37`; the repair source is
`747a9044`, retained as `raid-news-screen-20261008`.

| Seed | Control F1 / F2 / F3 day | Repaired F1 / F2 / F3 day |
|---:|---|---|
| 1 | 5 / 54 / 66 | 5 / 20 / 30 |
| 2 | 4 / 40 / 60 | 6 / 20 / 33 |
| 7 | 4 / 34 / 46 | 5 / 23 / 31 |
| 17 | 6 / 25 / no clear | 5 / 21 / 34 |
| 42 | 11 / 27 / 41 | 5 / 17 / 27 |
| 99 | 6 / 42 / 65 | 6 / 29 / 40 |
| 314 | 6 / 35 / 51 | 5 / 24 / 37 |
| 2718 | 5 / 24 / 38 | 5 / 22 / 30 |

The repaired screen clears Floor 3 in **8/8 seeds, days 27–40**, against 7/8
controls. Replay, native duplicate runs and saved daily invariants pass. A second
native process for seed 7 matches the final hash and all 47 saved simulation
files byte for byte. This remains a screen over familiar seeds.

| Storage measure | Control | Repaired |
|---|---:|---:|
| Maximum sampled owned allocation bound per player, excluding chronicle backing | 397,226 B | 268,747 B |
| Maximum complete encoded chronicle per player per day | not stored | 1,906 B |
| Total retained batch files | 6,062,238,010 B | 1,807,783,400 B |

The owned allocation bound is below 393,216 B and encoded history is below
2,048 B/player/day. Shorter runs, the native record layout and persistence changes
all contribute to the batch savings; this comparison does not isolate their
individual memory contributions. It does not measure temporary allocations,
allocator overhead or every intra-day peak. Release speed remains unmeasured.

A separate production codec proof uses all eight **unchanged control histories**.
Every typed event and canonical byte round-trips exactly. Repeated encoding is
identical, and complete production files use 1,431–1,816 B/player/day, including
the envelope and dictionaries. This isolates compression from campaign pacing.

## Actual guild command delivery

All 23 control boss fights and all 24 repaired boss fights reproduce their saved
state digests and exactly matching ordinary and stepped full battle logs. Every
boss-attempt receipt has a retained fight; there are no coverage gaps.

The control delivers no scoped guild commands. The repaired runs deliver 12
entering recipient rows in six fights; commands appear in 107 decision views,
including 32 with positive authority. Nonself recipients appear in four fights;
positive nonself views occur in seed 17's Floor 3 fight and seed 42's Floor 2
fight. Nine entering rows have zero authority. Generic Side commands are counted
separately: 12 direct order events and 314 views. Publication alone is never
treated as delivery evidence.

These observations establish real delivery. They do not establish how much
guild commands contributed to victory or qualify the wider campaign.

## Regression evidence and retained artifacts

The first repaired screen exposed a same-minute loop in seed 7. Exact native
replay matched the saved day-20 hash, then reproduced 12,800 successful instant
trips between Zumfut and the Town of Beginnings. The agent's current exploration
step was returning to its prior fieldwork site; packing recognized only current
travel steps and skipped unloading. The minimal fieldwork regression and a
separate instant-hub tie regression failed before their fixes. All 359 agent tests
and the agent doctest now pass. The failed attempt remains retained.

Focused analysis verification passes all 127 tests, including five codec tests.
Nine stale analysis fixtures failed identically against the frozen control;
their authored location, progression and injury assumptions were corrected while
retaining behavior assertions. Save checks cover exact external input replay,
daily retention followed by explicit sparse gaps, shared history, tampering,
failed writes and exact floor-completion minutes. The storage fixture resolves
runtime content before comparing restored content. No full CI or formatter run.

Artifacts are under `.work/floor3-raid-news-20261008/`: `control/`, the failed
`candidate/`, `candidate-fixed/`, per-producer verified library inputs,
`guild-command-audit/`, `guild-command-candidate/`, `production-codec-proof/`,
`unload-loop-diagnostic/` and `determinism-s7-proof.json`. Producer manifests seal
executable, source, authored content and saved files. Older inputs remain intact.

## Combined cast and layout smoke

The separate frozen `fun-layout-smoke/` producer includes all repairs, Pack 50's
cast fields and the new graphs. It runs the same 200-player, three-floor, 90-day
parameters with seeds 1, 2 and 42. All three clear Floor 3, on days 26, 25 and 28.
Native duplicate runs, replay and saved invariants pass. Encoded storage peaks at
1,662 B/player/day; sampled owned allocation peaks at 186,048 B/player.

The saved initial snapshots verify 2,400 HP against an ordinary baseline of 480,
fivefold Might, Agility, Endurance, Perception and Will after personal modifiers,
and reciprocal +800 affinity with zero initial trust, familiarity and respect,
no friendship flag and no romantic agreement. The birth-only comparison changes
only cast multipliers to one and is never advanced. All other players match their
ordinary birth state.

| Seed | Kirito / Asuna fights | Kirito / Asuna boss clears | Final directed affinity, Kirito / Asuna |
|---:|---|---|---|
| 1 | 54 / 52 | 1 / 1 | +871 / +874 |
| 2 | 67 / 56 | 0 / 1 | +998 / +998 |
| 42 | 64 / 86 | 0 / 1 | +922 / +994 |

Both survive at level 6 and visit all three floors in every smoke seed. Counts
come from the complete chronicle; retained detailed fights are labeled as a
bounded selection. Participation and affinity are observed consequences, without
attributing the clears to either lead or separating buffs from topology changes.
The exact initial proofs and observed histories are in `fun-layout-evidence/`.

These frozen campaigns preceded the later storytelling pull through `f8380a8e`.
The rebase preserves that pull's outing teller and telling packs together with
lossless storage. Its focused integration checks are separate from the historical
campaign results; no campaign result is relabeled as a run of the rebased source.

Twenty fresh seeds,
cooperative strength attribution, broader society checks and release performance
remain before wider qualification. No 500-player five-floor batch is started.
