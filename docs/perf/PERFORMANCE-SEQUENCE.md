# Execution sequence

Owner instruction, 2026-10-07. Complete and record each stage before starting
the next. The first three stages concern individual simulations and complete
history generation, not just running independent seeds in parallel.

| Stage | Population | Floors | Days | Objective |
|---|---:|---:|---:|---|
| 1 | 1,000 | 3 | 3 | Tight feedback loop; target at least threefold faster simulation and much faster `make run`. |
| 2 | 1,000 | 3 | 30 | Remove costs that grow quadratically with history, relationships, commitments and bookkeeping. |
| 3 | 200 | 3 | 90 | Make the ordinary campaign and its history fast. |
| 4 | 200 | 3 | 180 | Resume canonical balance: about 90% reach Floor 3; Floor 1 median clear days 23–37; about four distinct living rank-II+ players at Floor 1 clear; effectively absent early rank V. |
| 5 | As specified | As specified | As specified | Finish waves two and three in the roadmap, in their documented dependency order. |
| 6 | 1,000 | 10 | 180 | Finish the frontier with respectable measured speed; target the Floor 9 clear time's 90th percentile at or below day 180. |

The final target is interpreted as 90% of runs clearing at least Floor 9 by day
180. Confirm any different interpretation before judging frontier acceptance.

## Optimization policy

- Work on several independent improvements together. Profile real runs; pursue
  numerical techniques, integer portable SIMD, compact layouts, unnecessary
  cloning and allocations, and coarse independent parallel work when they help.
- Prefer fast repeated arithmetic and simple local reuse to intricate caches.
- Bounded loss of fidelity is authorized for large performance gains. State the
  changed behavior and measure outcomes alongside speed.
- Preserve deterministic reproduction for a fixed version, pack, seed and input
  log; subjective native and external observations; ownership; truth validation;
  and the established order of causal transactions and scheduler events.
- Use focused tests and the requested small run while iterating. Reuse build
  artifacts. Do not run full CI by default, add dependencies without permission,
  run formatters, or git push.

## Evidence and continuation

Record warm command wall time separately from simulation time, CPU time and
peak memory. Record content fingerprints, seed, final hash, population and day
cap. Compare equivalent profiles and account for deliberate fidelity changes.
Keep stage status, verified changes, unsuccessful trials and the next concrete
action in checkpoints. A shorter day cap is not a throughput speedup.

## Current status

Stage 1 is complete. [Three quiet unprofiled pairs](single-run-1000-3d-2026-10-07.json)
measure median native time 14.455583 → 3.396864 seconds (4.26×),
and complete default history wall time 35.99 → 8.99 seconds (4.00×).
The actual candidate `make run PLAYERS=1000 FLOORS=3 DAYS=3` also took 8.98 seconds.
Each version reproduced its own final hash in all three separate processes.

This combines scalar nerve arithmetic reuse, bounded stranger attention and
explicitly requested alternative decision scoring. The world pack format is 40;
old packs must be rebuilt. Default histories retain causes and reasons;
`worldlab keep-decisions RUN` recovers detailed choice scores and refreshes HTML.

The fidelity change shifts the seed-1 smoke from 67 to 71 fights and 2 to 3
combat deaths. Peak memory rises from a median 782,960 to 1,000,668 KiB, and
chronicle and snapshot sizes grow. These outcomes judge neither balance nor
long-run scaling. Portable integer SIMD was tried in isolation; its default
target improvement was modest and was not shipped.

Stage 2 is active. [The 30-day profile](commitment-validation-1000-30d-2026-10-07.json)
found repeated commitment-cause validation consuming 63% of CPU samples. One
ordered pass reduces complete command wall time from 229.09 to 87.69 seconds
(both profiled single samples), with byte-identical saved history and HTML.
Native time remains approximately 43 seconds. Continue with the runtime receipt
writer and report scans; peak memory remains approximately 6.4 GiB. Stages 3–6 have not started.
