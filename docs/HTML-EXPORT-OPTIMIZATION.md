# HTML export: size and scaling

Status: **steps 1 and part of 4 are built; steps 2, 3 and 5 are not.** The 500-player,
3-floor, 90-day history went from 117.7 MB to 9.9 MB as one file. Bytes still grow with
floors, at about 1.5 to 2 MB per tab, so a run of 100 floors is not yet a file a browser
should open. See "Results" for what was done and "What remains".

The history export (`worldlab history`, the `history.html` beside a run) is one
self-contained file. That is fine for tens of players and a few floors and does not
scale to the runs we want: 10,000 players over 100 floors. This document records
where the bytes go, why compression is not the answer, and the order in which to
change the export.

## What has already changed

- **Floor tabs are scoped to their own window.** A floor tab holds the world as it
  stood when that floor fell, and used to list the whole history to that point. Groups,
  bands, the kitchen and the line, small wonders, economy, knowledge, registries and
  the crime ledger now cover only the stretch since the floor before fell, and only the
  floor's own places. An earlier tab's households and hunting parties no longer appear
  on a later floor. Fame and karma remain standings at the tab's moment.
- **Gzip packing is gone.** The export used to gzip its inert template regions, base64
  them into JSON script elements and inflate them in the page with
  `DecompressionStream`. It cost 33% base64 overhead, decoded the whole payload eagerly
  at startup, and its validating regex overflowed V8's stack on a chunk of 8 million
  characters, which left the page unstyled. Removing it traded a 14.5 MB file for a
  103 MB one on the run below.

## Results

Measured on `make run PLAYERS=500 FLOORS=3 DAYS=90` (four tabs: the world and three floors),
rendered with `worldlab history`. The first row is the export with the tab scoping above and
nothing else.

| Change | File |
|---|---|
| Tab scoping only | 117.7 MB |
| Per-tab budgets for facts and kept fights | 76.2 MB |
| Full player sheets only for those the page names among the first `FULL_SHEETS`; timelines trimmed | 43.1 MB |
| Brief sheets drop the lifeline drawings, then the life story | 20.7 MB |
| Anchors say only their key; the script restores class and kind | 18.7 MB |
| Step paths without redundant segments; tighter budgets | 14.8 MB |
| Brief sheets do not link band history; icon shapes rounded and thinned; base 36 fragment markers | 12.6 MB |
| Players listed per tab (`LISTED_PLAYERS`); band and expedition budgets | **9.9 MB** (a 12x cut) |

A 1000-player, 2-floor, 40-day run is 8.8 MB, so players no longer set the size; tabs do.
Each floor tab costs 1.2 to 1.8 MB stored beyond a fixed 2.3 MB (the page, the icons, the
terms every tab shares).

### What the budgets are

All are constants in `report/sheets.rs`, per tab. The directory, the knowledge section, a
fight chip list and a long timeline say how much they left out; a band, outing or person
past its budget is only named in plain words.

- `FULL_SHEETS` (unbounded; 20 was the budget measured above): people who get the full sheet, by
  place in the standings, when the page names them and the world has more people than this.
  Everyone else listed has a brief sheet of who they are and their figures. Unbounded, every
  listed person has a full sheet and the page is correspondingly larger.
- `LISTED_PLAYERS` (200): people a tab lists in its directory and gives any sheet. The rest
  are named in plain words, and the directory says how many are not listed.
- `FACT_SHEETS` (16), `FIGHT_SHEETS` (5), `BAND_SHEETS` (24), `EXPEDITION_SHEETS` (24): the
  top of each category by a stated rank (every attempt on a boss besides, so a boss's sheet links all of them) (sales then hearers; raids, bosses, fatal then hard
  fights; band size; raids, then outings someone did not come back from, then the rest by fights). A mention of something with
  no sheet is plain text; a chip list says how many kept fights it left out.
- `STORY_HEAD` and `STORY_TAIL` (8 and 16): a dated timeline longer than 25 lines tells its
  first eight, its last sixteen, and how many came between. The cut is made before the cut
  lines are written, so they queue no entries of their own.
- Directory rows leave out the fields a person has no place in, and the script reads a
  missing field as unranked.

### What changed in how the page is stored

- **Anchors.** `<a class="ref" data-ref="p3" data-kind="player">` is stored as
  `<a data-ref="p3">` whenever the class and kind are those the key's first letter implies.
  The table rides on `#page` as `data-anchor-kinds` and the script puts the attributes back
  when it expands fragments, so nothing else reads a shortened anchor. `anchors.rs` is the
  single source of the table.
- **Fragment markers** name their fragment in base 36.
- **Icon shapes** have whole-number path data and every third vertex of a hatching stroke.
- **Step paths** skip a step that lands on the height already held.

### Tests

The `report::` tests that were failing before this work (37 of them) now pass, together with
the rest of the crate's, apart from two in `tuning_catalogue` that this work does not touch.
Most were stale in the same few ways: a fixture that recorded a boss's fall without ending
what a fall ends, anchors renamed for tabs, assertions about one page-wide copy of an entry
that is now one per tab, and expectations of deaths and full sheets for everyone. Two found
real faults: a fight's roster left out the guard the fight called in, and a trait's prose had
a doubled space. One prose line said "permille" to the reader and now says a percentage.

### Contract changes

- A tab no longer has a sheet for everything it mentions: see the budgets. A reader who
  followed a link to a fight, fact, band, outing or person in an earlier version will find
  plain text.
- A brief sheet no longer carries a lifeline or a life story, and no link to band history.
- A shortened anchor needs the script to be complete. `*.test.cjs` and the Rust tests that
  read the page through `expand_for_test` restore them the way the script does.

## Where the bytes were


Measured on a 500-player, 3-floor, 90-day run (`make run PLAYERS=500 FLOORS=3
DAYS=90`), before the tab scoping above and before any of the budgets. The unpacked file is 101 MB of page plus
inert templates.

| What | Size | Count | Average |
|---|---|---|---|
| Player sheets | 17.7 MB | 1,656 | 10.7 KB |
| Fact sheets ("a fact that travelled") | 12.1 MB | 7,172 | 1.7 KB |
| Fight narration fragments | 43.9 MB | 97,474 | 450 B |
| Floor guide directories | 2.6 MB | 3 | 857 KB |
| Hard and fatal battle sheets | 3.6 MB | 130 | 28 KB |
| "Why" sheets | 2.1 MB | 20,532 | 100 B |
| Bands, expeditions, ways of life, other | about 8 MB | | |

Two things stand out:

- **A sheet exists once per tab that mentions it, and it differs by tab.** There are
  28,906 distinct sheet keys but 48,318 sheets; 3,614 keys have more than one variant.
  Players are the worst case: 500 players became 1,656 sheets, about 3.3 variants each,
  because a player's sheet says how things stood when each floor fell. Identical
  variants are already stored once, so the existing dedupe is working. The multiplier
  is in what differs, not in what repeats.
- **The markup is far larger than the information.** Gzip took the whole page from
  101 MB to 12.6 MB, 8 times. Each fragment spells out
  `<a class="ref" data-ref="p24" data-kind="player">…</a>` and the same `beat`
  structure thousands of times.

## Why compression is not the answer

Extrapolating the player sheets alone: 17.7 MB × 20 (10,000 players) × 33 (100 floors,
at about one variant per floor instead of per three) is on the order of 12 GB. That is
a rough upper bound, but the shape is the point: bytes grow with players × floors. An
8x factor leaves gigabytes. Eager decoding also means the browser holds everything in
memory at once. A zip cannot be opened by a browser, so "self-extracting" means a script
stub plus `DecompressionStream`, which is what was removed. Compression is worth
having only per shard, applied lazily (see step 5), or for free from a static server's
gzip.

## Plan, in order of value

Each step is measured against the same 200-player, 3-floor run before the next is
started, since each changes what the next one needs.

Steps 1, 2 and 4 keep the export a single file: they change what is stored and how it
is represented, not where it lives. Only step 3 (and step 5, which is only worth doing
on shards) needs more than one file. A single file still loads everything at once, so
memory stays proportional to the whole run and a floor cannot be loaded on its own. The
intended order is therefore 1, 2 and 4, then measure at the target size (10,000 players,
100 floors), and only then decide whether 3 is worth giving up the single file.

1. **Done: measure the scoped export, then add budgets.** Sheets are written only for the
   entities a tab mentions. With tabs scoped to their window, a later floor mentions
   far fewer entities, so regenerate a run and see how much the scoping already saves.
   Then give each category a budget that scales with the run, not with the world:
   top K per category per floor, facts of note only (7,172 fact sheets is not "of
   note"), and narration only for notable fights. A budget is a content or code
   constant to be argued for, not a silent cutoff: a section that is cut says how many
   it omitted.
2. **Not started: stop copying whole sheets per tab.** Store each entity once with its history, and
   let a tab's "as of floor N" be a lookup or a small difference from the entity's
   latest state, not a full copy. This changes the cost from players × floors to players
   plus changes.
3. **Not started: write a directory, not one file, if 1, 2 and 4 are not enough.** An index page (story, guides, map, search) plus
   per-floor shards of entries loaded on demand when a tab is opened. Shards are
   `<script src>` files, not `fetch`, because `fetch` fails from `file://` and `script`
   tags do not. A tab then loads only its own shard, so the cost of viewing is bounded
   by one floor. The disk total is still large, which is why steps 1 and 2 come first.
   This gives up the single-file, nothing-fetches promise; that is a decision to
   make before starting, not a side effect.
4. **Started: store data and render in the page.** (Anchors are stored as a key and rebuilt by the script; nothing else yet.) Ship structured records (references, a shared
   string table, beats as tagged tuples) and one template per kind, instead of rendered
   HTML. The repeated anchors and beat wrappers become code, once. This is likely
   5 to 10 times smaller before any compression, and it makes step 2 easier because a
   difference between two tabs is data, not markup.
5. **Not started: compress per shard, lazily, if at all.** Once shards are small, decode one on
   demand. Prefer no base64 at all (a binary `.js` shard cannot be loaded by
   `<script src>`, so this needs either a static server doing gzip or a text encoding
   with less overhead than base64). A static server's gzip on the directory is free and
   needs no code. Do not reintroduce eager whole-page decoding.

## What remains

- The remaining cost is per tab, and it is now mostly sheets that differ in what they say
  about a person or place at that moment: the twenty full player sheets (their timeline
  plots, relationships and ego graph are most of a sheet), place sheets, and the
  stress, karma and fame dots with their "why" sheets. Step 2 needs these as data first
  (step 4), because a difference between two tabs is a handful of numbers and not markup.
- At 100 floors the current budgets give roughly 150 to 250 MB. That is one decision away
  from the directory export in step 3: the index page, plus one script shard per tab.
- A cheaper relief is to derive the per-tab budgets from the number of tabs (fewer full
  sheets per tab as tabs increase), which is a content decision more than an engineering one.
- Not done and worth trying: minifying the stylesheet and scripts (about 250 KB), sharing
  the sheet heads' `data-tip`, `data-title` and `data-eyebrow` with the sheet body, and
  trimming the world tab, which repeats most of the last floor's tab.

## Not in scope

- Changing what the simulation records or how it is saved. The saved run is the source;
  the export only chooses what to show and how to ship it.
- Making the page work offline from a single email attachment at scale. At 10,000 players
  that is not a goal; a directory served locally is.

## Open decisions

- Whether the size reached is acceptable as a single file at the target scale. At 500
  players and 3 floors the single file is 9.9 MB and fine; the open part is 100 floors. If not, whether to give up the single-file export for runs above a size
  or for all runs; a small run could keep emitting one file by inlining every shard.
- What the per-category budgets are, and whether they are one constant per category or
  derived from the run's size.
- Whether the search index stays in the index page (it must, to find entries in
  unloaded shards) and what it costs at 10,000 players.
