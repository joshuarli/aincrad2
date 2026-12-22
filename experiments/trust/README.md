# Does an accelerated run predict what a change does?

The roadmap's [trust rule](../../docs/roadmap.md#trusting-a-cheaper-profile), made exact. This page was written before
the first run it judges. The rule may be tightened later, not loosened.

**Worlds.** 500 people, 10 floors, 15 days. Seeds 1 to 4 are for building and tuning the accelerated profile and are never
judged. Seeds 201 to 208 confirm. Every arm runs every confirmation seed under the reference profile and under the accelerated
one, so each effect is a paired difference from the unchanged arm of its own profile.

**Interventions.** `interventions.tsv` holds them, each a patch of tuning: helpful, harmful and one that should do nothing.

**Measures.** One a domain, read from `batch --screen`:

| Domain | Measure |
|---|---|
| Progression | Levels held by the living, summed |
| Mortality | `deaths` |
| Economy | `ledger.col.held`, all the money people hold |
| Commitments | `commitments.*.kept`, summed |
| Careers | `career_changes_per_player_permille` |

**Clear.** A reference effect is clear when its paired differences over the eight seeds have a two-sided 95 percent interval
that excludes zero: |mean| at least 2.365 standard errors. Effects that are not clear judge nothing.

**Verdict, a domain at a time.** The accelerated profile is trusted in a domain when at least five interventions have a clear
effect on it, the accelerated effect has the same sign in at least 80 percent of them, and none is a *false promotion*: a clear
change for the worse on the reference (fewer levels, more deaths, less money, fewer promises kept) that comes out clearly
for the better. Fewer than five clear effects is *not tested*, which is not trust. The size of the error and rank agreement are
reported and decide nothing.

`scripts/trust.sh` runs the arms one at a time, keeps every finished one, and prints the table.

**Results.** `results-20261222.tsv`: `scripts/trust.sh OUT experiments/accelerated-profile.kdl` on E2, read in
[PERF](../../docs/PERF.md#the-accelerated-profile-2026-12-22).
`results-20261222-town.tsv`: the same for [town days](../../docs/PERF.md#town-days-2026-12-22), on the same reference arms.
