**/yea items — what changed this round**

1. **Predeclared select-4/8 holdout screen — done, and it rejected the mechanism.** Gate committed before launch (`4e121d981`); all 12 arms (seeds 605–610 both arms, 601/603 reused) ran under the watchdog harness, ~2,800–3,500 s each, two concurrent jobs, ~19 GB peak per arm, all exit 0, invariants clean. Against the frozen original-release control:
   - Frontier floors 22–25 cleared by day 150, totals across 8 seeds: **candidate 12 vs control 16** (seed 606 −4, seed 609 −3)
   - Floors ≤20 got slower by ≥5 days in seed 608 (19/20, +6/+6) and seed 610 (13/17/19/20, +5/+5/+7/+11)
   - Frontier boss attempts 12 vs 18; deaths fine everywhere (per D249 no collapse)
   - **Four of six predeclared conditions failed → lane parked permanently.** No reruns, no retune, no further screens of any variant of this mechanism, per the committed gate.
   - Post-hoc only, not admissible: the candidate cleared floor 22 in 6 of 8 seeds vs 5 for control; losses are all in floors 23–25. Recorded in `packet.md` as an observation, nothing more.
   - Evidence: `experiments/rapid-results/20261113-raid-friends-accepted-select8/{gate.json,packet.json,packet.md}`; records in `rapid-tuning.json`, `docs/ROADMAP.md`, prior `plan.json` all updated; pushed as `2f31cf972`. Nothing merged; the branch stays parked.
2. **Demand-side utility wall (10,386/16,664 utility refusals in boss-qualification)** — skipped with reason: a world-wide mechanism with no owner-scoped arm or gate; cannot be responsibly designed or screened in this turn without that scoping. It is written into the records as the open deliberate direction, explicitly owner-decision-required.
3. **No merge without owner review** — done; nothing merged anywhere.

**Objective status: not met.** The stall is now precisely characterized (announce→bind→accept funnel; caller accept rule was the localized bug) but the one mechanism that survived to scratch a frontier win failed the predeclared bar at the scales that protect against noise; `main` keeps docs and evidence only. Not published/promoted anything; no runs are outstanding.

**Needs you**
1. Whether to go at the stall from the **demand-side utility wall** — I recommend it as the only live direction (the funnel is now measured; utility is where calls die once they're allowed to reach anyone), but it is a world-wide change and needs explicit approval of scope, arm design and gate *before* implementation.
2. Whether to authorize any **exploratory arm on the floor-22-vs-23+ asymmetry** noted above — it is not promoted by anything in evidence, and it exists only as a recorded observation; treat it as a fresh decision, not a continuation of the rejected lane.
3. Otherwise, this campaign's measured answer to the stall is: two arms screened and rejected, no mechanism landed, stall unresolved.
