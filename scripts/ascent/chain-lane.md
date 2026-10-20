# CHAIN lane brief: make floors 52, 56, 60, 65 and 67 import so the tree builds to floor 70

Run this lane as a Codex subagent using `gpt-6-luna` with high reasoning. Do not switch models or providers, and do not delegate further. If the assigned model or effort is unavailable, report the blocker.

The tree builds through floor 51. Floors 52 and 60 have only a bestiary draft and hand files; 56 and 65 have complete cards that were never imported; 67 has complete cards but the card check refuses it (nine creatures where the ladder for 61 to 70 asks ten creatures and 34 moves). Decision already taken: keep the checker, add the tenth creature and its two moves to floor 67 from its own food web in the book (floors 62, 68 and 70 did the same); say so in the book's last section.

Work in `git worktree add .work/wt/chain -b lane/chain ascent-content`. Tools: `export A2_BIN=/Users/josh/d/aincrad2/.work/bin TMPDIR=$PWD/.work/tmp`; `mkdir -p .work/tmp`. Run no cargo. Rules: `scripts/ascent/floor-lane.md`.

For each of 52, 60, 67 in order (then 56, 65): write the missing card halves (`floor-N-country.json` with 5 open zones plus the boss-room zone, shop weapons, armors, the boss trophy; `floor-N-places.json` with 3 labyrinth levels, 5 zone-grounds, the creature-kinds card, 4 remedies, 2 field tools, 12 dwellings) from the floor's book, hand files and bestiary draft, matching the finished floors 53 and 62 as templates; run `check-cards` over the shared dirs and packs 11 to N (0 problems); import with `scripts/ascent/step-import.sh N` in floor order (51 is already imported), revert every path but floor N's, commit. Make each stair `from` equal the exact boss-room name the floor below builds (`rg -B3 'kind "boss"' content/floors/<N-1>/world.kdl`); fix the stair, not the room. When all five import, `scripts/floor-check.sh 70 --own` must reach codex-gaps with a clean build and bridge (the unsaid counts of other floors are theirs); fix any duplicate-entity or unknown-location error in the floor that causes it (rename the later floor's thing).

Report: commits, the build/bridge result for `floor-check.sh 70`, departures, unverified.
