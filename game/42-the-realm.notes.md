# 42 The realm: the world at a glance, as a person may know it

**Decides.** Nothing: it is the one read-only screen, and it carries no rust accent because nothing here needs the person. It answers "what is the state of Aincrad?" strictly from what this person has seen or been told.

**Pattern.** Four figures (day, floors walked, bosses heard fallen, people known who have fallen), then the boss still to fall with the raid calls heard, the people known who are gone, the floors, and a link into the history page. What the person has not heard is a muted sentence, never a guess ("You have heard no word of how any of them ended").

**Colors that carry meaning.** Boss kind red, place green, tier dots, daggers on the fallen.

**Cut.** Any count of the living, the dead or the floors built; the other bosses; every distant place. The Observation carries none of them, and the truth is in the history page.

**Data.** Same run and snapshot as 41 (`worldlab player .work/vis/runs/30d-fixed 58 --at d20`). Mio holds eight `raid-meeting` beliefs on boss 0 (Illfang the Kobold Lord), the latest learned on day 18, one told by Kaito Hashimoto (51), and no `boss-fallen` belief (kind 26): in the same run the boss fell on day 18 (`worldlab summary`), so the screen shows the boss as still to fall, which is exactly what this person knows. `relationships[].dead` is true for 42 and 51; their last-seen places and days come from the same records.

**Bet.** The realm screen shows the gap between the world and the person's knowledge instead of hiding it: the boss is still to fall for Mio although he has fallen, and the screen says what she has heard, not that.

**Questions.** (1) The link into the history page is the observer's page, which spoils everything above; the owner should decide whether it opens only after the person's death. (2) The Observation has no realm summary; this screen is assembled from `beliefs` (kinds `raid-meeting`, `boss-fallen`), `relationships` and `map`, which is enough but should be named as the contract. (3) "Floors walked 1" and "you know no way up" are read from the map; the count of floors in the pack is deliberately not shown.
