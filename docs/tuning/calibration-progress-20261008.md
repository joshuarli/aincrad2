# Calibration and qualification checkpoint — 2026-10-08

This is an implementation checkpoint, not a qualified simulation candidate.

## Implemented and checked

- Central calibration contains 818 audited controls. Compiler application,
  persisted effective values, native readers and identity accounting have been
  reviewed. World and battle pack versions are 48 and 14; incompatible older
  packs are rejected.
- Focused checks include Content 19/19, Agent 329/329, memory 22/22, the live
  peak-component regression and the three coordination settings' regression.
  The approved codec declaration subsequently resolved offline; no compressed
  storage implementation is included in this checkpoint.
- Full daily fame coverage and parity pass on the three protected feature
  exercise runs, including bounded reproduction of the early-clear tails.
- Recent optimizations reproduce all 265 world checkpoints across the three
  neutral smoke seeds byte for byte. All 263 tuning sample/final frames also
  match; the three tuning headers differ only in producer code identity, with
  their required checksum changes. All frame checksums were verified.

## Current paired smoke

Shipped content, 200 players, three floors, a 90-day cap, seeds 1/2/42. The
neutral and coordination builds differ only in `calibration.rs`; all other 415
source paths match. The pilot doubles raid notice and coordination weights and
sets raid grace to 180 minutes.

| Seed | Neutral F1 / F2 | Pilot F1 / F2 | F3 |
|---|---|---|---|
| 1 | day 10 / 58 | day 6 / 63 | uncleared on both |
| 2 | day 7 / uncleared | day 5 / 56 | uncleared on both |
| 42 | day 10 / uncleared | day 15 / 82 | uncleared on both |

Both sides retain 575 living players out of 600. Registered guild boss companies
increase from one to two, and entering standard receipts from three to seventeen.
Entering scoped guild commands remain absent: authorized issuers are outside the
boss rosters. Generic orders during battle execution are a separate observation.
Ordinary registered guild cooperation declines from 23.38 to 13.08 per thousand
NPC fights, and wounds rise from 13.26 to 13.90 per thousand participant
encounters. Different terminal times and floor exposures limit generalization.

## Outstanding work

- Floor 3 has not cleared. Saved evidence identifies three formed Nerius raids
  in seed 2 that lose a member before fighting. Exact pre-decision observations
  reproduce the original turns and scoring. One departure is associated with a
  due guild location order; the other two with disagreement over the leader's
  exploration or leisure episode. No departure repair is included yet.
- The feature exercise still misses the required two-of-three seeds with broken
  dues: typed counts are 3/0/0, with abundant paid dues in all three seeds.
- Five performance rows exceed stop, and kept-fight time exceeds target. The
  corrected 100-day live peak is 128,777,626 bytes, including observer state.
- The standalone compact propagation prototype preserves all records and wire
  bytes, but is not adopted. Its longest-history backing is 60.06 MB versus
  148.67 MB for native append output; serialization/hash is about 20% slower
  and full scans about 26 times slower. Those are micro measurements, not live
  memory or campaign acceptance.
- The owner approved pinned `miniz_oxide` 0.8.8 for lossless compression. Native
  integration, corruption checks, full capacity accounting and performance
  measurement remain. Acceptance budgets are unchanged.
- The 500-player/Floor-5 and 1,000-player/Floor-10 fresh qualifications have not
  started. Full `make ci` remains after balance and feature acceptance are ready.

## Evidence and retention

Detailed source manifests, frozen producers, saved runs, strict comparisons and
diagnostics are retained under `.work/calibration-campaign-20261008`; fame and
dues evidence is under `.work/acceptance-inventory-20261008`. These local
artifacts are not included in the source commit. The strict paired summary is
`coordination-strict-pair.json`; the departure diagnostic is
`f3-transition-diagnostic/REPORT.md`.

Finished-experiment cleanup removed 1,107 uncited interior daily snapshots,
accounting for 13,329,240,064 allocated bytes. All 311 remaining non-snapshot
files and 140 retained checkpoints were verified unchanged. Raw histories,
packs, inputs, final worlds, floor transitions and cited checkpoints remain.
The removal manifest and reduced direct-checkpoint availability are recorded
under `.work/disk-cleanup`.
