Prefix: AINC
Next: 13

### AINC-9 · P2 · Batch measurement expands the sealed chronicle and copies it again for stories

- **Area:** Simulation scaling
- **Where:** `crates/worldlab/src/main.rs:1554-1567`, `crates/model/src/chronicle.rs:190-215`, `crates/analysis/src/stories.rs:128`, `crates/story/src/recognize.rs:536`
- **Problem:** Every batch scope, including --screen, unseals the full chronicle before metrics and story recognition. unseal collects owned events while the previous log remains alive; typed_events then constructs another full event representation for the story index. The existing backlog recorded a 3.3 GiB simulation / 8.6 GiB measurement peak for a 10,000-person, 20-floor, 100-day run; those historical measurements were not rerun and the current peak and proposed savings are unproven. The source path still scales its end-of-run working set with all events, limiting long screens even though simulation sealing and the per-batch two-measurement concurrency cap are implemented.
- **Recommendation:** Make batch metrics and story recognition consume ChronicleLog::held segment by segment, retaining only the indices their consumers require and using bounded event lookup where necessary. Do not simply delete unseal while readers still use resident-only iteration, or drop story evidence to meet a memory target. Require identical semantic metrics, stories, event references and final hash against the existing path, then measure the end-of-run RSS and wall time under the shared worker budget before claiming savings. The fusion pass now exists and was measured: every measurement-path walk reads through the preconstructed batch view on a sealed log's reconstructed (held-exact) sequence (`b0e51efed`, `park/ainc9-shared-view`), parity-exact at 2,000 people but runtime-neutral, so the 2k screen still fails the predeclared 1% investigation stop rule; the five pairs were not earned and AINC-9 remains open. The candidate is parked and unmerged. Profiling attributes the acceptance-blocking delta to the batch-view machinery itself (`SealedSegment::open` +923, `ZSTD_decompressSequences` +441, `+569` alloc/memmove; postcard/snapshot frames match between arms; an earlier "snapshot serialization" attribution was retracted), so the acceptance effort is retired: no further measurement spend on this rejected candidate without new causal evidence from the campaign or owner. Under D255, agents may obtain that evidence and choose a materially different implementation autonomously; this parked P2 does not block independent balance work.
- **Fix with:** make-it-fast
- **Effort:** L
- **Design:** docs/rfc/AINC-9-stream-batch-evaluation.md

### AINC-6 · P3 · Migrate the parked Tolbana MVP client from Phaser 3 to Phaser 4

- **Area:** Dependencies
- **Where:** `client/package.json`, `client/package-lock.json`, `client/src/main.ts`, `client/src/town.ts`, `client/src/textures.ts`, `client/vite.config.ts`, `client/tsconfig.json`
- **Problem:** The client remains pinned to phaser 3.90.0. The earlier ticket recorded a 2026-11-05 trial of Phaser 4.2.1 that failed typechecking because map.createLayer returned a layer union incompatible with Phaser.Tilemaps.TilemapLayer | null. The relevant declaration and call now sit at client/src/town.ts:127 and :324; that trial was not rerun and no current upstream-version claim is made here. The MVP remains parked, so migration is deferred compatibility work for TownScene, bootstrap and dynamic texture/graphics usage.
- **Recommendation:** When the client returns to scope, choose a supported Phaser 4 release and fix createLayer typing to its actual return/base type without blind casts. Audit moved Phaser.Types, Scale and input APIs; verify tilemap, camera centering/anchor/zoom, wheel/keyboard/pointer input, lighting and texture generation. Keep the migration narrow to compatibility and check typechecking, the production build and local client behavior against the gateway.
- **Fix with:** correct
- **Effort:** M

### AINC-7 · P3 · Screen batches lose completed seed measurements when a later seed fails

- **Area:** Experiment reliability
- **Where:** `crates/worldlab/src/main.rs:1501-1513`, `crates/worldlab/src/main.rs:1528-1542`, `crates/worldlab/src/main.rs:967-1016`, `crates/base/src/native_parallel.rs:33-52`
- **Problem:** Screen mode supplies output=None, so no seed checkpoints or saved runs exist, and holds every measured BatchRow in memory until the whole kernel succeeds. A seed error propagates before write_batch_metrics, or an interruption before the kernel returns discards earlier completed measurements, forcing expensive multi-seed screens to repeat work. This is a source-traced retention gap, not a broken promise of resumability; after metrics writing begins, a CSV error may still leave complete metrics.json. Failure injection was not run because the review environment has no Rust toolchain.
- **Recommendation:** Persist the frozen request and requested slots before launch, then atomically publish each completed seed row with an explicit outcome as the job finishes. Preserve failed and unfinished slots and a nonzero exit; publish the existing aggregate files only with an explicit completeness verdict. Reuse release_experiments identity/status and atomic-write conventions. Verify an early completed seed survives a later seed error and termination, and reject reuse under a mismatched identity; automatic resume is a separate choice.
- **Fix with:** durable-state
- **Effort:** M
- **Design:** docs/rfc/AINC-7-screen-result-retention.md
- **Campaign mitigation (2026-11-20):** `experiments/bench.py` freezes the paired request, runs one native screen per seed, and retains/revalidates completed slots across interruption and explicit diagnosed retries. Its boundary suite covers retention, corrupted evidence, timeout and SIGTERM cleanup. Native multi-seed `batch --screen` still has the retention gap above; this does not close the engine ticket.


### AINC-8 · P3 · A singleton paired sample can be labeled as exceeding noise

- **Area:** Experiment statistics
- **Where:** `crates/worldlab/src/experiments.rs:73-147`, `crates/worldlab/src/main.rs:1715-1718`, `docs/TUNING.md:287-290`
- **Problem:** paired filters to values available on both sides and unconditionally derives exceeds_noise from whether the bootstrap interval excludes zero. With one observed difference of -10, every resample is -10, so the displayed 95% interval is [-10,-10] and exceeds_noise is true while the independent pilot estimate says fewer than three pairs is inconclusive. Clear-day filtering is documented and the observed pair count is printed; the defect is the affirmative uncertainty label despite unmeasured seed-population noise, not a claim that the conditional estimand is hidden. This counterexample is derived from source, not an executed Rust reproduction.
- **Recommendation:** Give the uncertainty verdict an explicit unavailable/inconclusive state for insufficient observations or a degenerate pilot under one policy shared with sensitivity, while retaining the descriptive median difference and observed count. Expose requested/available counts and per-side non-clears so the existing reporting rule can be met without reconstructing coverage; keep missing values distinct from zero. Verify singleton, constant small pilot, one-sided non-clear and no-available-pair cases, without turning the selection screen into an acceptance gate.
- **Fix with:** correct
- **Effort:** S


### AINC-10 · P3 · Roster diagnostic can credit a choice against a rival whose steps cannot bind

- **Area:** Agent instrumentation
- **Where:** `crates/agent/src/agent/methods.rs:556-560`, `crates/agent/src/agent/methods.rs:620-635`, `crates/agent/src/agent/methods.rs:952-975`, `docs/agents.md:378-381`
- **Problem:** RankedMethods marks a scored candidate allowed before binding. The real selector skips candidates whose steps fail to bind, but the roster-weighed diagnostic compares the selected utility without its roster contribution against the next merely allowed score. A selected score of 110 with a roster contribution of 20 and an unbindable rival at 100 therefore records a pass even if every viable alternative is below 90 and the choice would stay the same without the contribution. The diagnostic also keeps rivals' roster contributions. This concerns causal attribution in the funnel, not a demonstrated gameplay-selection bug; its frequency in campaign runs is unproven.
- **Recommendation:** Use the real binding and ordering rules to find the best viable rival, and apply the held-intention threshold and tie policy to the selected score with its contribution removed. Document that this tests removal of the selected contribution; withholding the input from all alternatives is a separate experiment. Add a focused case with a higher-scored unbindable rival and a lower viable rival, plus ties and a retained intention; require instrumentation to leave the actual decision and state hash unchanged.
- **Fix with:** single-source-of-truth
- **Effort:** M


### AINC-11 · P3 · Known-craft metrics rescan every observer's relations for each maker

- **Area:** Metrics performance
- **Where:** `crates/analysis/src/metrics.rs:661-662`, `crates/analysis/src/metrics.rs:787-792`, `crates/worldlab/src/main.rs:1554-1567`
- **Problem:** For every living craft maker, making scans all other living players and searches each relation list, then counts all matches even though only KNOWN_BY=3 matters. The work grows with makers times observers times relation-list length and runs during every batch's metric extraction, including --screen. The repeated scan is source-proven, but its share of current 10,000-person wall time and any speedup are unmeasured; it is a bounded optimization opportunity, not a claim that this is the dominant bottleneck.
- **Recommendation:** Measure this phase, then tally qualifying observers in one pass over living players' relations, capped at KNOWN_BY per eligible maker. Preserve distinct observers, exclude self/dead players, require the maker's actual craft career and matching observed occupation, and avoid double-counting duplicate relation entries. Keep counts local to this measurement. Verify exact known.<career> values on boundary cases and a representative saved world, and report extraction time and allocation before and after.
- **Fix with:** make-it-fast
- **Effort:** M


### AINC-12 · P3 · Fact sheets and rankings present bundle prices as individual fact proceeds

- **Area:** Knowledge reporting
- **Where:** `crates/sim/src/social.rs:1608-1614`, `crates/analysis/src/knowledge.rs:78`, `crates/analysis/src/knowledge.rs:161-162`, `crates/analysis/src/knowledge.rs:236-237`, `crates/worldlab/src/report/knowledge.rs:114-140`, `crates/worldlab/src/report/sheets.rs:509-520`
- **Problem:** The sale recorder emits the full exchange payment for every fact in a bundle. Travel::col sums those transaction amounts per fact, fact sheets describe the price as an amount each, and report selection ranks facts by that sum; the knowledge board also uses it as a tie-break after sale count. This does not establish an allocation of proceeds to individual facts. Person-level totals already deduplicate commitments and are not the defect. This reverified issue was already in docs/BACKLOG.md; no current rendered report was produced, and the history page remains parked.
- **Recommendation:** Group sale evidence by commitment and describe a fact's participation in a priced bundle. Retain transaction-level money totals, but stop presenting or ranking the repeated bundle price as per-fact proceeds until an explicit allocation rule is adopted. Do not invent equal shares or change exchange economics as a reporting fix. Verify one priced bundle containing multiple facts and another good, repeated sales, and unaffected person totals when history work returns to scope.
- **Fix with:** correct
- **Effort:** M
- **Design:** docs/rfc/AINC-12-bundled-fact-prices.md


### AINC-3 · P4 · Gateway closes excess connections without a busy reply or a count while an overload reply is in flight

- **Area:** Concurrency
- **Where:** `crates/gateway/src/server.rs:120-128`
- **Problem:** At capacity (`connections.len() >= MAX_BRIDGE_REQUESTS`), only one `overloaded` reply task runs at a time. A connection accepted while it runs is dropped by the `continue`, so the client sees an immediate close rather than a 503, and the operator has no count of refusals. It does not hang. The gateway is a trusted-local operator tool, so more than 64 concurrent connections is unlikely.
- **Recommendation:** Answer each overloaded connection with the existing busy reply (bounded), and count refusals.
- **Fix with:** lifecycle-concurrency
- **Effort:** S

