# Hornet Cave: location sheet, round 3 (before: accepted after/ mock 696 px; after 798 px)

**Bet:** a place is told by when it was used and who died there, on the same day axis as the front page, not by tables.

## What changed

- **Added: a day strip** of hunts per day (84 in all), 0 to 30. Hunting here starts on day 18 and peaks on days 19 to 23 (9, 10, 9, 9, 10). The two who fell stand on their days with their names above (Akari Yamamoto day 19, Keiko Mori day 24). This **replaces "Fell here"** entirely: the section, its days and the "and 72 more things of weight" link are gone, and the route diagram's daggers are cut (everyone listed on a place's sheet fell there, so a dagger on its own node says nothing).
  - *Data*: the sheet does not carry hunts by day. The counts are from the run's own chronicle (`worldlab chronicle runs/ref/30d --kind hunt`, hunts at Hornet Cave: 4, 9, 10, 9, 9, 10, 9, 3, 5, 7, 2, 3, 4 on days 18 to 30; total 84 agrees with the fact). Building it for real needs the report to pass a per-day count.
- **Spawn sizes as a tiny distribution**: design.css's `.phases`, one segment per pack size, as wide as its share (the ×3 stronger, "most often"); the percentages are the hover.
- **Hunters as dots**: one dot a person (43), one row for each number of hunts: 4 hunts 3 people, 3 hunts 4, 2 hunts 30, 1 hunt 6 (counted from the same hunts). The three at the top are named. This replaces the five-name run and "and 38 more", and says the real thing: nearly everyone came about twice.
- The route diagram is kept, moved to the foot, smaller, no daggers.

## Colors

Day bars `--c-place`; the dead muted with dagger and hollow dot; pack strip `--c-creature`; hunter dots `--c-player`.

## Token proposals

`.daybars`/`.dayaxis` (the day strip, drawn first as `.days`/`.axis`), `.hist` (dots by count), `.trail` (places in order). All in design.css.

## Owner review (round 3, item 35)

Accepted. Owner: very nice.
