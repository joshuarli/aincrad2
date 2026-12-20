Prefix: AINC
Next: 15

### AINC-9 · P2 · Batch measurement expands the sealed chronicle and copies it again for stories

- **Area:** Simulation scaling
- **Where:** `crates/worldlab/src/main.rs:1554-1567`, `crates/model/src/chronicle.rs:190-215`, `crates/analysis/src/stories.rs:128`, `crates/story/src/recognize.rs:536`
- **Problem:** Full measurement, including --screen, unseals the full chronicle before metrics and story recognition. unseal collects owned events while the previous log remains alive; typed_events then constructs another full event representation for the story index. The existing backlog recorded a 3.3 GiB simulation / 8.6 GiB measurement peak for a 10,000-person, 20-floor, 100-day run; those historical measurements were not rerun and the current peak and proposed savings are unproven. The source path still scales its end-of-run working set with all events, limiting long screens even though simulation sealing and the per-batch two-measurement concurrency cap are implemented.
- **Recommendation:** Make batch metrics and story recognition consume ChronicleLog::held segment by segment, retaining only the indices their consumers require and using bounded event lookup where necessary. Do not simply delete unseal while readers still use resident-only iteration, or drop story evidence to meet a memory target. Require identical semantic metrics, stories, event references and final hash against the existing path, then measure the end-of-run RSS and wall time under the shared worker budget before claiming savings.
- **Fix with:** make-it-fast
- **Effort:** L
- **Design:** docs/rfc/AINC-9-stream-batch-evaluation.md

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

### AINC-13 · P3 · Five tests fail on the single-player baseline outside the routine gates

- **Area:** Verification
- **Where:** `crates/sim/src/barrier.rs:1489`, `crates/worldlab/src/main.rs:2478`, `crates/worldlab/src/main.rs:2508`, `crates/worldlab/src/main.rs:2587`, `crates/worldlab/src/experiments.rs:364`
- **Problem:** `cargo test --profile iteration-test --workspace --all-features` fails these at `5d808356` and after the scope cleanup. The parked barrier mode's delayed tell never reaches the inbox. With the audit features on, gross allocation counts differ between identical runs, and the memory-audit fixture ends without an open fight. The screen and ablation tests pass without the audit features.
- **Recommendation:** Establish whether gross allocation counts depend on state retained between runs in one process, then compare only counters that are deterministic. Give the memory audit a fixture that holds a fight. Decide the barrier test with the mode itself ([D226](docs/DECISIONS.md#d226--close-the-streaming-world-campaign-on-the-serial-path)).
- **Fix with:** root-cause
- **Effort:** M

### AINC-14 · P2 · A live session can admit a body to two encounters and panic

- **Area:** Live sessions
- **Where:** `crates/sim/src/encounters.rs:411`, `crates/runtime/src/lib.rs:519`
- **Problem:** `GameSession` over the shipped pack on seed 51, with nobody controlled, panics at minute 1088 with "body already belongs to an encounter" when advanced one work unit at a time. Seeds 1 and 2 reach day 3. Live mode keeps fights open while the world moves on, so a second episode can reach someone still fighting. `worldlab game` and every batch command run the lockstep and are unaffected; `session run` is exposed.
- **Recommendation:** Find which admission misses the open encounter (group travel, a joined party and walking into a place are the candidates) and defer or refuse it there. Add the seed as a session regression.
- **Fix with:** root-cause
- **Effort:** M
