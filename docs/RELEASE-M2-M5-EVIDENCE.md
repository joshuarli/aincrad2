# Release/runtime engineering evidence

The owner approved M1 and authorized M2–M5 on 2026-10-10. This packet records
local engineering verification; it does not approve a content rebalance or public
deployment. M2–M5 engineering work is complete. Two complete integration gates
ran; their new defects are fixed and final artifact/recovery checks and isolated
cost measurements pass. The inherited morale gate remains failed.
The work-package register is
[the campaign status](../aincrad2-release-runtime-campaign-status.md).

## Artifact binding

The checked-in baseline profile has digest
`7d22df75396ad3ee98a70f5339a30d118fe6141ecd76626352bbe81b00132b4f`.
The diagnostic candidate changes `world_physics.treatment_min_time_share` from
100 to 500 and identifies that baseline as its parent. It is not adopted.

| Artifact | Identity |
|---|---|
| Baseline release | `3825f8c43ed4aaa2b9c9885303b4ab0ece7fd5f9833e9cb0802e72024c62988e` |
| Candidate release | `7572ab8e77c7fa54dda0c9e773250e46cfb894864330cb110bfdc01d6d1c5416` |
| Causal source | `015d0d6f3537d160b5759424b9a3794cd121e024874e40e639ec48ebf5c0c810` |
| Frozen experiment plan | `7930131d52ef6d53def558670dd0d67fd38c69028aa7cfa0caa836bcefbb03a5` |
| Compiler-free experiment consumer | `6e0dbe59fbbcf14f9bef362b6df7088ad5c05db5bf20ced242368a58c5d0fe82` |

Both releases contain six players and floor one. World pack format is 66, world
save format 62, complete session format 2, and effective calibration report
format 2. Protocol version remains 38: the existing observation/turn wire shape
is unchanged, and the session interface is additional. The fine time contract is
`checked-u32-minutes-subminute-millis-v2`. Incompatible previous packs and saves
are rejected; retained old runs use their preserved executable.

## Calibration and artifacts

Complete profiles, required optional values, signed offsets, schema bounds,
parent digests and the bounded grid have focused tests. Explicitly importing
the baseline and using the default produce equal six-pack bytes within the new
producer. The final archived-producer comparison preserves every original
gameplay field and all three complete exported legacy states (seeds 1/2/3). Its
194 changed leaves are exactly 64 calibration-source stamp bytes, 128 dependent
fingerprint-binding bytes, world format 65→66 and the added 1000ms tick.
The complete [leaf diff](../.work/release-runtime-m2-m5/complete-semantic-leaf-diff.json)
retains each difference. The JSON wire correction changes no pack bytes or
legacy state. Result tags are strict lowercase `ok`/`err`; the existing Rust API
and postcard encoding are preserved by focused compatibility checks.

The [release diff](../.work/release-runtime-m2-m5/profile-release-complete-diff.json)
retains every changed compiled leaf: one gameplay value, 64 calibration-source
stamp bytes and 128 dependent fingerprint-binding bytes. It also records the
parent profile and recipe provenance. No authored declarations, definitions,
formats or engine requirements differ between baseline and candidate.

The [frozen experiment report](../.work/release-runtime-m2-m5/m2-experiment-complete/REPORT.md)
records selection seeds 1/2/3 separately from confirmation seeds 101/102/103.
Both the first artifact-only execution and its relocated offline repetition
completed all 12 requested runs, with no invalid, failed, timed-out or missing
runs. Identities, state hashes, invariants, patterns and non-timing metrics match.
Four mortality guardrails pass; 18 unmeasured quality gates remain incomplete.
This proves the experiment pipeline, not balance qualification. The compiler-free
runtime records no enabled features. Its relocated session archive verifies at
4:0 with complete digest
`02369037fced5357d798f5a8e30bad576d024130c32b9e14a3887edb3d3ad681`.

## Sessions and retained encounters

Sixteen runtime tests cover delayed/absent control, cutoff ordering, takeover,
consent, resource and gross-spending ceilings, safe fallback, complete snapshots
and different work budgets. A malformed native plan time fails before recording
or consuming its input order. The relocated virtual-session archive verifies
fresh replay, restored continuation and its final checkpoint.

Seven encounter tests and 17 live integration tests cover bounded native stepping,
two concurrent fights with an unrelated trader, PvP, dungeon continuations, boss
frontier behavior, immediate death, typed condition/medical inputs and replay.
Thirteen bridge tests cover stress ownership and source-preserving publication;
native nerve and leisure suites pass 40 and 32 tests respectively. Retained
failing reproductions show the corrected world/engine stress mismatch and a
cross-fight boundary assigned to an earlier fine instant. No live choice clones
the world. Live reprieve conversions preserve imported deadlines and retain exact
crossing instants under the selected tick policy. Between-tick boundaries retain
a fine encounter frontier; boundary receipts distinguish silent native work by
both event and occurrence watermarks. Restore, sliced execution and exact fight
replay pass for the 2048ms diagnostic policy, and protected positive stress
records a replayable zero effect.

The isolated [cost summary](../.work/release-runtime-m2-m5/encounter-benchmark-complete-summary.json)
binds the final release and measurement executable. Three seeds, six players and
six simulated hours produced 24 requested retained-engine fixtures: 24 complete,
none incomplete, with exact terminal digest and duration agreement. The 52
completed fights lasted 8–335 ticks, or 8–335 seconds under the packed 1000ms
policy. All 24 sampled original activity budgets had zero deadline overruns and
no fight exceeding its full activity budget.

Peak retained encounter context was 93,320 B with at most three active encounters;
frames alone were 88,200 B and retained snapshot capacity was 33,280 B. A single
materialized engine had a 750,782 B allocation upper bound. Snapshot plus
materialization traffic reached 853,773 B; the conservative runtime context plus
step traffic bound was 16,067,200 B. These requested-allocation/capacity bounds
exclude allocator overhead and fragmentation; they are not RSS.

Weighted current-thread CPU cost was 12,278,308ns per real runtime engine
occurrence across 3,328 occurrences. Isolated retained-engine replay measured
902,237ns per occurrence across 1,480 occurrences, or 396,000ns per recorded
engine event across 3,372 records, including restore and snapshot publication.
The [methodology](../.work/release-runtime-m2-m5/encounter-benchmark-methodology.md)
records exclusions and limits. No other build/test workload ran during measurement.
These fixture observations do not qualify production population capacity; the
runtime/engine cost difference and transient traffic remain visible for later
performance work.

## PostgreSQL durability

[All 15 database drills pass](../.work/release-runtime-m2-m5/server-postgres-complete-tests.log)
against local PostgreSQL 18.6. They exercise real lost COMMIT acknowledgement,
atomic journal/receipt/outbox rollback, live stale-writer fencing, corrupt or
missing recovery evidence, delayed cutoffs, actor-scoped publication, queue
backpressure, drain and pacing pause. The initial queue-fixture SQL integer type
error is retained separately; the fix changes only the test SQL literal.

The separate [mid-combat process test](../.work/release-runtime-m2-m5/server-live-recovery-complete.log)
kills the writer with an actual retained fight in its checkpoint. Takeover stays
at the last committed instant and matches uninterrupted virtual execution over
three subsequent horizons and another restore. Outage time causes no catch-up.
Both checks use the final release above. The 15 drills finished in 17.91 seconds;
the process-kill test finished in 3.87 seconds. The nominated server executable
has build digest `fc5eb362f95264e418a537e7dba7303554c62338e2cd14ba8260795b502b2522`.

## Integration gate

`make ci` ran because the changes cross causal execution, pack and storage
contracts. The full output is retained in
[make-ci.log](../.work/release-runtime-m2-m5/make-ci.log).
Separate-process native and battle determinism passed. The run also exposed a
legacy scheduler reentry regression, latent report fact/grief-wording mismatches, and
a saved-run test fixture that discarded its required release envelope. Focused
reproductions and fixes pass, preserving the original assertions. A second full
gate against the frozen corrected source finished in
[make-ci-verified.log](../.work/release-runtime-m2-m5/make-ci-verified.log).
That gate used causal source
`651b347f0b2e2c43ba6e2c2f3b1667707d47b6f8ed064f7b5f6b1dcf718bb52e`,
before the final legacy-wrapper fix. The final source above has its own repeated
artifact-only runs, replay checks and PostgreSQL drills; prior evidence is retained.
Its native and battle determinism stage passes (1218.60 seconds); the final
battle checks retain only the inherited 54.7% morale-cascade failure. Workspace
tests finished in 1908.02 seconds. Simulation and report-library suites pass;
the final new failure was the saved-run reproduction test. A legacy no-op call
reset serialized scheduler diagnostics at an exact checkpoint. The retained
[field diff](../.work/release-runtime-m2-m5/world-guard-field-diff.log) proves
that only those guard fields differed; adjusting them made the complete snapshots
byte-identical. The fix preserves the guard on idle, ended and blocked legacy
calls. All nine scheduler tests and the unchanged
[saved-run reproduction test](../.work/release-runtime-m2-m5/worldlab-replay-green.log)
pass afterward. Direct bounded execution is unchanged. This focused check covers
the final legacy-wrapper edit; the complete gate is not rerun or claimed green.
The battle-library consolidator also reports the inherited morale failure.
The release-crate layout omission is fixed and the documentation check passes;
the production dependency check passes after fetching existing locked packages.
The owner previously accepted the existing 54.7% morale-cascade failure for
proceeding; its threshold remains unchanged. No full-gate success is claimed.
