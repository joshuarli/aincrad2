# 03 Travel: choosing a way, and a refusal

**Decides.** Which way to walk. Protocol: the `travel` action; `here.routes` (minutes, fee), `here.barred`, `zone-danger` beliefs, and the `route-barred` failure ("the way is there and has not opened").

**Shows.** The refusal first, in the accent (the person tried Urbus; it is barred, still 18:00, nothing spent), then the ways as rows: where, danger as believed, minutes, fee, button. A barred gate has a dashed disabled button. Standing-policy clock as in 01. No ink button: nothing recommends a way.

**Cut.** A recommended way; East Hills' danger (unknown, said so); the other eight gates ("and N more"); fees on gates (not carried).

**Data.** Day 0 18:00 in the town: `travel 10` returns "Did not happen: route-barred"; Routes West Field 10 min and East Hills 12, fee 0 both. Reproduce: `printf "travel 1\\nhunt 1\\nquit\\n" | target/debug/worldlab play --as 58 --seed 1 --players 100 --floors 5 --day-cap 9` (add `--json` for the Observation; ids are looked up in content/). Locations take ids (`travel 1`), not names. (use `travel 10`).

**Bet.** A refusal is the news and the choice follows it; the barred way stays in the list rather than vanishing.
