# 05 What happened: the result of the last action

**Decides.** What next, after the realm has answered. Protocol: `last_outcome` (minutes, encounters_won, damage_taken, col, xp, loot, learned, events), `failures`, `self.injuries`.

**Shows.** A headline sentence, four facts (XP, col, damage, loot) in the `.facts` strip, the one thing that needs you in the accent (the wound and its mending), then what the hour taught (learned beliefs, with icons) and what it cost.

**Cut.** Events list (internal names), any fight narration (belongs to 07), the pre-hunt numbers. A refusal uses the same screen: see 03 (route-barred), where the failure takes the accent and replaces the headline.

**Data.** `hunt 1` at West Field: "took 1 hour, 1 encounter won, 4 damage taken, +26 col, +400 XP", learned zone-material x3 and monster-technique(Frenzy Boar) "leaning"; injury torso, mends day 2. Later hours in the same run paid loot "Boar Hide x10" and "Wolf Pelt x10", level 2 on the third hunt. Reproduce: `printf "travel 1\\nhunt 1\\nquit\\n" | target/debug/worldlab play --as 58 --seed 1 --players 100 --floors 5 --day-cap 9` (add `--json` for the Observation; ids are looked up in content/). Locations take ids (`travel 1`), not names.

**Bet.** A result is a short account and one consequence, not a log.

**Notes.** The play text prints the injury as "the torso gone (part 0)", although it is severity 1, not permanent, not severable; the mock says "hurt". A text bug to look at. +400 XP an hour at level 1 looks generous against "no grind".
