Prefix: AINC
Next: 16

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

### AINC-15 · P3 · No version output to name the installed build

- **Area:** Owned-tool CLI
- **Where:** `crates/help/src/lib.rs`; `crates/help/src/contract.rs`; https://github.com/joshuarli/usr/blob/728d4a2b/dotfiles/base/.agents/standards/design-cli.md#owned-tools
- **Problem:** `a2-cardinal`, `a2-cards`, `a2-gateway`, `a2-server`, `battlelab` and `worldlab` have no `--version`, so nothing on the command line says which build is installed. They share one help crate, so one change can cover all six.
- **Recommendation:** Print the name, the version and the source revision embedded at build time for `--version`, and end it with the maintainer footer once when stdout is a terminal. Keep the redirected output one plain line. Test both on a PTY and redirected.
- **Acceptance:** A PTY test and a redirected test cover the version output, and the next release prints it.
- **Fix with:** none
- **Effort:** S

