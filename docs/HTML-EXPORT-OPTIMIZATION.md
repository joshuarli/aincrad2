# HTML export: size and scaling

Status: **proposal.** Nothing here is built except the two changes listed under
"What has already changed".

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

## Where the bytes are

Measured on a 500-player, 3-floor, 90-day run (`make run PLAYERS=500 FLOORS=3
DAYS=90`), before the tab scoping above. The unpacked file is 101 MB of page plus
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

1. **Measure the scoped export, then add budgets.** Sheets are written only for the
   entities a tab mentions. With tabs scoped to their window, a later floor mentions
   far fewer entities, so regenerate a run and see how much the scoping already saves.
   Then give each category a budget that scales with the run, not with the world:
   top K per category per floor, facts of note only (7,172 fact sheets is not "of
   note"), and narration only for notable fights. A budget is a content or code
   constant to be argued for, not a silent cutoff: a section that is cut says how many
   it omitted.
2. **Stop copying whole sheets per tab.** Store each entity once with its history, and
   let a tab's "as of floor N" be a lookup or a small difference from the entity's
   latest state, not a full copy. This changes the cost from players × floors to players
   plus changes.
3. **Write a directory, not one file, if 1, 2 and 4 are not enough.** An index page (story, guides, map, search) plus
   per-floor shards of entries loaded on demand when a tab is opened. Shards are
   `<script src>` files, not `fetch`, because `fetch` fails from `file://` and `script`
   tags do not. A tab then loads only its own shard, so the cost of viewing is bounded
   by one floor. The disk total is still large, which is why steps 1 and 2 come first.
   This gives up the single-file, nothing-fetches promise; that is a decision to
   make before starting, not a side effect.
4. **Store data and render in the page.** Ship structured records (references, a shared
   string table, beats as tagged tuples) and one template per kind, instead of rendered
   HTML. The repeated anchors and beat wrappers become code, once. This is likely
   5 to 10 times smaller before any compression, and it makes step 2 easier because a
   difference between two tabs is data, not markup.
5. **Compress per shard, lazily, if at all.** Once shards are small, decode one on
   demand. Prefer no base64 at all (a binary `.js` shard cannot be loaded by
   `<script src>`, so this needs either a static server doing gzip or a text encoding
   with less overhead than base64). A static server's gzip on the directory is free and
   needs no code. Do not reintroduce eager whole-page decoding.

## Not in scope

- Changing what the simulation records or how it is saved. The saved run is the source;
  the export only chooses what to show and how to ship it.
- Making the page work offline from a single email attachment at scale. At 10,000 players
  that is not a goal; a directory served locally is.

## Open decisions

- Whether the size reached after steps 1, 2 and 4 is acceptable as a single file at the
  target scale. If not, whether to give up the single-file export for runs above a size
  or for all runs; a small run could keep emitting one file by inlining every shard.
- What the per-category budgets are, and whether they are one constant per category or
  derived from the run's size.
- Whether the search index stays in the index page (it must, to find entries in
  unloaded shards) and what it costs at 10,000 players.
