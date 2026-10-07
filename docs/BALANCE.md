# Combat and crafting tuning

Combat now uses 50% stronger power scaling, with ordinary creature weapon power
raised approximately 15%. Boss weapon definitions retain their previous values.
The blunt sever threshold rises with power so blunt and edged injury profiles
remain distinct. Timings and telegraphs are unchanged.

The historical calibration reduced daily encounter pools to approximately one
sixth of their previous capacities. The current unaccepted 1,000-player Floor 1
candidate instead provides 830 initial groups across eight zones and daily
replenishment capped by those same stocks. Its first six-hour refill supplies at
most 228 groups; generous all-zones-accessible bounds are 2,718 groups by day three
and 6,038 by day seven. Replenishment remains daily, not hourly.

The existing global party XP table is doubled to
2000/1500/1200/1000/900/800 for parties of one through six. Level costs, danger
weighting and combat/searching practice bases are unchanged. Hunt duration is
capped at one hour; Floor 1 keeps two encounters per hour, preserving forage risk.
Level XP per hour doubles for equal successful encounters; fewer victories are
needed for progression, with more decisions between fights. Floors 2 and 3 need
rechecking at their later stages. These are pacing changes; battle definitions,
prepared reference scenarios and boss admission requirements are unchanged.

Earlier encounter XP, coins and bulk material drops rose fivefold; boss XP and
coins rose 50%. Keys, trophies and other discrete rewards retained their quantities.
The current candidate retains those definitions and their skill-practice policy.

Only actual rare-or-better output at quality V produces a masterwork event.
Quality V is called “superb” for all items. Craft practice is reduced from 20 to
8, then scaled by tier: poor 125, common 250, uncommon 500, rare+ 1000 permille.
Training ceilings are respectively 200, 400, 650 and 1000. Existing proficiency
above a work item's ceiling is preserved, but earns no more from that work.
Repair, tempering, disassembly and ordinary making share this policy. Pack format
32 requires the authored policy curves; rebuild older compiled packs.

## Evidence and remaining validation

The first pool candidate (one fifth of previous capacities) produced 14,738
distinct fights across seeds 1, 2 and 42, against 62,165 in the previous world
batch: 23.7%. Those historical pool candidates do not establish the current
finite-stock candidate's delivery or reliability. These are whole-run fight counts,
not candidate evaluations or hunts. Current evaluation follows the staged
[1,000-player contract](tuning/b1-2026-10-07.md): three-seed smoke, eight paired
seeds, then twenty-seed judgment with marker and ablation requirements.

Initial battle sweeps showed shorter fights and more injuries. The narration
compression regression has been fixed without weakening its coverage assertion.
The wolf casualty bound was updated in its own evidence-bearing commit: on seeds
1..2000 the party won 1,598 then 1,230 fights, lost 895 then 1,821 of 6,000 members,
and used 664,974 then 498,486 ticks, with no timeouts. The win band is unchanged;
the casualty upper bound is now 350 permille. The full battle gate still needs
rerunning, and the wrong-briefing scenario's second-fight timing needs investigation.
Do not treat the complete calibration as accepted. Focused craft policy tests
passed before story integration, including invalid authored curves.

The instrumentation workspace gate passed before these balance changes.
Following the story integration and documentation cleanup, rerun the workspace,
determinism and battle gates, evaluate the final three-seed balance comparison,
and refresh inspection evidence for the integrated story code. The generated
tuning catalogue remains a frozen pre-balance inventory, not current defaults.

## Integration handoff

This section retains the historical story-merge handoff. Calibration has since
resumed under the staged 1,000-player contract above; these earlier checks and
failures are not evidence of acceptance for the current candidate. Full CI remains
deferred until balance and the following implementation waves are complete.
The combined workspace compiler and static determinism bans passed, as did world,
battle, narration and story pack compilation and the world/battle bridge check.
The complete test gate did **not** pass. Its outstanding observed failures are:

- Battle fixtures: technique-name sentence identity, ultimate/basic rendering,
  storylet ordering corpus coverage, and the fast health-suite assertion. The
  health checks include the unresolved wrong-briefing timing described above.
- World reports: named-weapon links in a fight summary; a timeline fixture needing
  a death after the first floor clear; and summary coverage of weighty events
  (878 permille across 31 retained fights).

That run also exposed the stale snapshot-version assertion and card imports
overwriting tuned floor sources. Both were corrected, as was a reaction test
reading the emptied live recorder instead of the completed outcome. These last
corrections still need their focused checks rerun. No assertion was weakened to
hide the outstanding failures. Broader fixture expansion was left unapplied.

## Authorized easier candidate

The owner requested faster progress and explicitly allowed generally easier play.
The next candidate lowers hostile weapon powers across Floors 1–3 to
`max(1, floor(old × 3 / 4))`: 46 natural/carried weapons in 35 bestiary/boss files,
with integer transitions 3→2, 4→3, 5→3, 6→4 and 7→5. Player arsenal is unchanged.
Lit/dark dungeon strain changes from 2/4 to 1/2 per depth-hour; trap and active-idol
strain changes from 12 to 4. The current raid notice is 720 minutes, following the initial 120-minute candidate.

These are deliberate difficulty and scheduling changes. Prepared battle scenario
setups remain reproducible, but their outcomes can change and need fresh evidence.
Determinism, subjective knowledge, shared verbs, permanent injuries and boss
admission remain intact. The candidate also repairs proven native planning gaps
for lazy earning steps, instant actions during recovery, avoidance receipts and
configured living reserves. The prior failed screen remains frozen.

## Larger difficulty cut and parallel waves

The owner rejected incremental pacing and authorized further broad cuts. The new
combined candidate uses one fifth of the previous level XP cost (200), twice
player base and per-level HP (400/80), three times fatigue recovery (450/hour),
and full HP recovery in two hours. Wound mending takes one fifth of its earlier
course; permanent wounds close in two days without restoring lost parts. Healer
visit and staunch fees are ten Col; NPC repair/upgrade fees are twenty/fifty.

All three built bosses admit one person at levels 3/6/9. Their world phase HP,
recommended power and battle vitality/blood/shock/poise scales are quartered.
All 46 hostile weapon definitions are halved again, with a minimum of one.
The six main dungeon stairs on each of Floors 2 and 3 become visible through
ordinary adjacent perception, matching the already visible first-floor route.
These are shared authored difficulty and admission changes for every controller.

Reliable clears now unblock feature waves by explicit owner decision. Detailed
economy and role-distribution calibration continues alongside wave work, and its
misses remain reported. Parallel Relationships implementation is authorized now.

The same admission, weapon and resilience cuts also apply to the required
Bullbous Bow and Nephila Regina field bosses. Their earlier three-person roster
and levels 11/15 blocked the easier completion bosses behind them. They now
admit one at levels 6/9 with quarter resilience and halved weapon power.
