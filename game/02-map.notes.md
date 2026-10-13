# 02 Map: what the person has seen

**Decides.** Nothing yet: it is where the person reads the floor and chooses where to look next. Protocol: `map` (places stood in, ways with minutes and open/barred), `beliefs` (`zone-danger`), `here.routes` (fees), `here.barred`.

**Shows.** Four places on a line, drawn only as far as the map goes: stood-in places filled, places a way leads to hollow and dashed, the place you are in in the accent. Danger is the held `zone-danger` belief, or "not known". Below: the ways walkable now (five rows rule) and the nine barred gates, three and "and 6 more".

**Cut.** Any place not on the map; East Hills' and Horunka's danger (no belief); a fee on the barred gates (the map carries none); coordinates (the map has none, so the line is a layout, not a geography).

**Color.** Accent for "you are here" only; place green for names.

**Data.** Mio (58, seed 1), West Field, day 0 18:10: "2 places stood in, 12 ways known", Town to West Field 10 min, West Field to Horunka 12, Town to East Hills 12, nine 0-minute ways "barred when last seen". Reproduce: `printf "travel 1\\nhunt 1\\nquit\\n" | target/debug/worldlab play --as 58 --seed 1 --players 100 --floors 5 --day-cap 9` (add `--json` for the Observation; ids are looked up in content/). Locations take ids (`travel 1`), not names.

**Bet.** An honest map is mostly blank: unknown is left unknown and a place a way leads to but you have not stood in is drawn hollow.
