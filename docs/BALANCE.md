# Combat and crafting tuning

Combat now uses 50% stronger power scaling, with ordinary creature weapon power
raised approximately 15%. Boss weapon definitions retain their previous values.
The blunt sever threshold rises with power so blunt and edged injury profiles
remain distinct. Timings and telegraphs are unchanged.

Daily encounter pools are approximately one sixth of their previous capacities,
with positive pools retaining at least one encounter. Respawn timing is unchanged.
Encounter XP, coins and bulk material drops rise fivefold; boss XP and coins rise
50%. Keys, trophies and other discrete rewards retain their quantities. Combat
and searching practice bases compensate for the increased XP danger weighting.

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
batch: 23.7%. The current one-sixth capacities target approximately 20%, but that
final three-seed comparison remains to be run. These are whole-run fight counts,
not candidate evaluations or hunts.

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

The owner explicitly deferred final calibration and instrumentation follow-up after
the story merge and documentation cleanup. Those tasks have not resumed.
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
