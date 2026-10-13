# 04 Hunt: how many hours

**Decides.** Hours (1 to 6; the sim refuses 0 and more than 6). Protocol: `hunt {hours}`; beliefs `zone-danger` and `zone-material`; `self.fatigue`; policy.

**Shows.** The ask in the accent with hour buttons (1 hour is the one ink button: the shortest, so the next decision comes soonest). The fatigue line is the person's own account: the last hour cost 198, so two near 396 and three near 594, labelled as "if every hour costs as much". Left, what is believed (danger 1 vs your level 1, three materials with yield 10, the Frenzy Boar technique as "and..."); right, what is not known, left blank in dashed rows.

**Vision.** No number is shown for ground left, refill, or whether a win still pays: the Observation carries none, and the pack's truth (pool, respawn, encounters an hour) must not leak. The screen says the only teacher is the person's own hours.

**Data.** After `travel 1`, `hunt 1` (day 0 19:10): fatigue 198, hp 476/480, 326 col, 480 XP. Belief value 10 is the pack's "yield" (loot came as x10). Reproduce: `printf "travel 1\\nhunt 1\\nquit\\n" | target/debug/worldlab play --as 58 --seed 1 --players 100 --floors 5 --day-cap 9` (add `--json` for the Observation; ids are looked up in content/). Locations take ids (`travel 1`), not names.

**Bet.** What the person does not know is a first-class column, so "no grind, grounds run dry" is felt as uncertainty rather than shown as a gauge.

**Protocol questions.** (1) In `worldlab play` a `hunt 2` to `hunt 6` came back invalid-params while `hunt 1` worked (it should be valid under 1..6): worth checking. (2) No ground-left signal exists for hunting (waters have "160 fish left today"); a believed one would be needed to show runs-dry honestly.
