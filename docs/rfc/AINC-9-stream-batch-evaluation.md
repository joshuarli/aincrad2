# AINC-9: Measure batches without expanding the whole chronicle

Status: landed 2026-12-21 in `8fa731490`

## Summary

Keep the chronicle sealed during batch measurement and read it a segment at a time.
Preserve metric values, story evidence, event identities and the final world hash.
Measure the resulting working set before changing the shared worker allocation.

## Motivation

The log abstraction and simulation sealing already exist. `ChronicleLog::held` reads
events in ID order, borrowing resident events and decoding sealed segments as needed
([chronicle.rs](../../crates/model/src/chronicle.rs)). The remaining batch problem is
`measure_batch_run`: it calls `unseal`, recognizes stories, then measures metrics
([main.rs](../../crates/worldlab/src/main.rs)). Unsealing collects owned events while
the old log is still alive; `typed_events` constructs a second representation for story
recognition, whose `Index::build` adds its own indices.

The retired backlog recorded these observations; this review did not rerun them:

| Population, floors, days | Simulation resident size | Measurement peak |
|---|---:|---:|
| 2,000 people, 10 floors, 60 days | about 1.1 GiB | about 2.3 GiB |
| 10,000 people, 20 floors, 100 days | about 3.3 GiB | about 8.6 GiB |

The smaller run's seed 601 ended with hash prefix `3bf207ec87a30dbe`. The larger
measurement phase was recorded at about two minutes. The old proposal's 1.5-GiB peak
was an estimate, not a result. Its six-worker host-fit calculation and projection above
40 GiB for longer histories were workload-specific estimates, not current limits.
The [current host budget](../../AGENTS.md#memory) governs the active campaign.

Each batch invocation permits at most two simultaneous measurements; the coordinator
still owns the host-wide limit. That cap limits concurrency rather than one worker's
history-dependent expansion. Sealed segments themselves remain resident;
streaming evaluation alone does not make an indefinitely long world use bounded memory.
The candidate's long-run peak and achievable savings remain unproven.

The sealed batch candidate preserves the measured outputs but fails the runtime gate.
Five alternating release pairs at 2,000 people, ten floors, seed 601 and a 60-day cap
had median CPU times of 102.72 s for the whole-log baseline and 106.46 s for the latest
candidate; the paired increase was 3.44–3.71%, with a median of 3.64%. Earlier
candidates measured median increases of 14.87%, 13.28%, 12.29%, 7.70%, 6.27%, 5.21%, 4.88%, 4.10% and 3.88%. All fifty pairs agreed on
the final hash, invariants, story counts, unavailable fields and non-timing metrics.
The candidate is not accepted
while that regression remains. A separate 10,000-person whole-log diagnostic
peaked at 4.2 GiB during simulation and 14.4 GiB during measurement; its timing overlapped
other work and does not satisfy a speed gate.
The same five pairs recorded median story-recognition wall times of 0.557 s for the
whole-log path and 1.607 s for the candidate; the paired increase ranged from 1.027 s
to 1.066 s. This timer excludes the baseline's preceding unseal and does not measure
the rest of batch processing or CPU time.
An instrumented 2,000-person diagnostic pair, with readiness checks before and after
each run, matched non-timing outputs. Batch measurement wall time was 8.20 s whole-log
and 11.45 s sealed. Biography construction took 1.12 s and 3.09 s respectively;
the whole-log interval includes significance-score construction, which the sealed path
does earlier. These single-pair stage timings locate further investigation; they are
not a replacement for the five-pair CPU gate.
A second single-run diagnostic split the sealed biography time into 1.08 s for
cognition and life-context finishing, 0.48 s for outings, 0.50 s for candidates,
0.44 s for inputs, 0.27 s for couples, and 0.19 s for selection. The final
opening, closing and nerve-chapter work took 0.006 s. These wall times are nested
in biography construction and are not independent speedup measurements.
The intermediate sealed run exhausted its 256 MiB projection budget at 148 of 242
columns and was stopped during measurement after repeated segment reads were sampled;
its 5.2 GiB measurement peak is partial. With a fixed 1 GiB cap, a later intermediate
candidate completed the same large seed with all 242 columns retained, 767,641,304 bytes
charged, and no field-lookup fallback. Its sampled simulation and measurement peaks were
4.2 GiB and 7.2 GiB respectively; the final hash, invariants, story counts, unavailable
fields and non-timing metrics matched the whole-log baseline. Follow-up intermediates
with shared analysis also matched; their measurement peaks were 7.16 GiB and, with
floor and recall collection fused, 6.84 GiB. The frame-buffer candidate also matched,
with a 6.90 GiB measurement peak; adding goal collection matched at 6.85 GiB.
The latest candidate also matched on that seed, with a 4.19 GiB simulation peak and
6.85 GiB measurement peak, 52.5% below the whole-log measurement peak. This is one
large seed, and its timing overlapped other work; it is not a speed gate.
That candidate was a patch beside this document until it landed by hand; Git history keeps it.

## Design

Make the sealed-log reader the source for batch metrics, story recognition and fight
recollection. Inventory every reader reached by `measure_batch_run` before removing
`unseal`: ordinary iteration over a sealed log sees only resident events. Replacing the
call without replacing those assumptions would silently change results.

Stream recognition input from `held` and retain only the event fields and indices needed
by recognition. Where a consumer follows an older event ID, use stable IDs and bounded
segment lookup rather than retaining borrowed references beyond a decoded segment's
lifetime. Define the cache bound explicitly and include it in measurement. Avoid a second
full typed-event vector that merely moves the same peak into another abstraction.

Metrics that need multiple passes may reopen segments. Share compatible passes where
that is simpler, but do not build one universal cache of all events. Story recognition,
metrics and causal references must continue to refer to the same event sequence.
`Teller::lines`, `Reader` and `Causes::new` also have direct-indexing assumptions relevant
to a broader history-reader conversion; they must use the same event identity rules when
that work returns to scope. The parked report need not be redesigned to land a batch fix.

Keep the current path as an equivalence oracle while developing. Compare complete and
sealed logs, including event IDs on segment boundaries and events retained by live state.
Require equal semantic metric values and unavailable fields, recognized stories and their
evidence, fight-recollection results, and final world hashes. Timing and allocation
measurements naturally differ and must be reported separately.

Measure the simulation and measurement phases separately on a frozen executable, packs
and seed. Start with a retained representative run, then a long run large enough to expose
the expansion, within the shared host budget. Record peak RSS, elapsed time and any cache
bound. Do not promise a numerical saving or increase worker slots before this evidence.

## Alternatives considered

- Keep whole-log materialization and lower concurrency. The existing two-measurement cap
  already does this; it cannot bound a single long run's expansion.
- Omit stories from `--screen`. This would change the metric and pattern contract and
  could hide evidence that existing comparisons expect.
- Keep a disk-backed event index for every reader. This may suit larger histories but
  introduces storage, cleanup and random-access costs beyond the first batch change.
- Count postcard chronicle bytes while encoding storage. The length formula matches
  successful ordinary serialization, but interleaving the passes changes serializer
  walk side effects and can change which malformed input fails first.
- Reuse a hash computed during snapshot-length counting. Skipping the later hash walk
  changes serializer observations and the commitment store's decoded-page cache state.
- Lower sealed-segment zstd compression from level 3 to 1. Five alternating comparisons
  against the current candidate showed a median CPU change of −0.08% (−0.29% to +0.05%);
  this did not establish a useful benefit, so the existing level remains.
- Collect couple histories during cognition. Five alternating pairs saved a median 0.23%
  CPU (0.03–0.38%), while moving potentially large evidence allocations earlier into
  other live biography state. That small saving did not justify the unmeasured overlap.
- Inline actor and reason collections in every event. This would change public Rust
  field types and affect snapshot decoding; the allocation share and memory impact are
  unmeasured, so the compatibility cost is not justified by the available profile.
- Reserve the full sealed-segment event count while decoding. The profile showed few
  vector-growth samples, and preserving failure behavior for malformed segments would
  require additional decoding logic. No material benefit has been established.
- Replace the craft-knowledge relation scan to recover batch time. An instrumented
  2,000-person run spent 60 ms in that scan for 188 living makers; its complete
  non-timing metrics matched the baseline. This diagnostic overlapped other work, and
  even eliminating the whole scan would not close the observed paired CPU gap.
- Skip biography sections unused by the metric. The final sections took 6 ms in the
  2,000-person diagnostic, and skipping them can suppress failures on malformed worlds
  or presentation templates. The metric retains the complete biography path.

## Open questions

Should batch and history readers migrate together, or should the first implementation
cover only the batch call graph? Prefer the batch path first, with a reusable ID-based
reader, because experiment turnaround is active work and history presentation is parked.

What lookup/cache budget should readers guarantee? Choose it from representative event
and recognition access patterns; prefer an explicit segment bound over a population-
dependent cache. Preserve correctness when the cache evicts a segment.

## Decision

Landed. `measure_batch_run` recognises stories with `recognise_held` and reads metrics inside
`a2_analysis::frozen::scoped`, so a batch no longer unseals its chronicle. The test
`sealed_batch_reading_matches_the_whole_chronicle` is the equivalence oracle. At 500 people, ten
floors and 20 days, peak resident size fell from 380.4 to 304.4 MiB with every non-timing metric and
story equal ([PERF](../PERF.md)). The 10,000-person peak has not been measured since it landed, and
sealed segments still stay in memory for the whole run.
