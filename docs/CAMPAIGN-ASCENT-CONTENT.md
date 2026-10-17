# Ascent content: floors 11 to 100

Status: **ready to execute** (preflight 2026-10-16, base commit `2d6b25b2` plus the uncommitted docs of this change). The campaign writes
the content of floors 11 to 100 from [CASTLE.md](CASTLE.md), by the process of [CONTENT.md §2](CONTENT.md#2-how-a-floor-is-made),
and ends by delivering the prompts that ask for their icons. The simulation does not read it: floors stay out of `pack.kdl`
(`floors 1 … 10`).

Deliverables:

1. **Ladder and widening.** One source for the level, money and growth ladder of floors 11 to 100, and the money fields of the content
   schema widened from `u16` to `u32`.
2. **Tooling.** `a2-cards` checks floors 11 to 100 against that ladder; `scripts/floor-check.sh N` proves a floor complete.
3. **The spine.** `docs/floors/SPINE.md`: the interface table of all 100 floors.
4. **Nine strata of ten floors** (Marches 11 to 20 through the Crown 91 to 100): each a stratum sketch, shared arsenal and rules, and for every
   floor a book, words, cards and KDL in `content/floors/<n>/`, reviewed.
5. **Icon prompts.** The template [content/icon-prompt.template.md](content/icon-prompt.template.md), an `a2-cards` command that fills it
   from the codex of a stratum, and the prompts for floors 11 to 100 written to `.work/icons/`. Drawing icons is not part of it.

## Charter

- **Content standard.** The best of floors 1 to 10 is the floor, not the ceiling: every floor lane reads the books and codex of floors 5, 8 and 10 before writing, and a floor that reads thinner than them is rejected. The fortieth entry is written as well as the fourth.
  No filler, no sentence a neighbour could share, no padding to reach a count (a count below the volume table is better than a weak entry), no invented fact that contradicts the spine or CASTLE. REV-f may send a floor back twice; after the second return the integrator rewrites or reassigns the weak parts rather than lowering the bar.
- Decide, log the call in the decision log, keep going. Run until every deliverable is met or every remaining item is parked.
- **Authority granted by the owner:** commit to local branches; merge the campaign branch `ascent-content` into `main` (local only) at the close of each
  stratum and at the end, after its checks pass. **Never push.** Never `git reset --hard`, force-delete a branch or rewrite history.
- Hard stops, each parks the item: any action outside the repo or `.work/`; a change to the value of any content of floors 1 to 10 (types and
  tests of the widening are allowed; prices, pay and levels stay as written); listing a floor above 10 in `pack.kdl`; adding a dependency; changing
  the pinned Rust nightly; CI or workflow edits; running a formatter.
- Fix on the way, in its own commit: a command over 5 minutes that has a faster narrow form; a baseline-red test that blocks an item. Record anything else seen.
- Parity before polish: P4 does not start while a floor of P2 or P3 lacks a passing `floor-check`.
- No bookkeeping beyond the two logs. No provenance, hashes or registers.
- Width: at most 12 lanes, at most 10 floor lanes. Budget 2 GB a lane; a content lane runs no `cargo` (code lanes FND-1, FND-2 and ICN-1 may build and run tests by name in their own worktree): the integrator builds `a2-cardinal` and `a2-cards`
  from the campaign branch into `.work/bin/` and lanes use those. Read load and memory after the first lanes start, then set the width.
- Worktrees at `.work/wt/<lane>`, scratch at `.work/tmp`, never `/tmp`. Follow `orchestrate`'s worktree lifecycle. A lane that stops is replaced in the
  same turn; the next wave starts from the unintegrated branch; integrate in small groups while the next lanes run.
- Every commit is a Conventional Commit scoped to the area (`content`, `cards`, `docs`, `base`), item ID in the body only. Code comments never cite this doc.
- A failing item gets 3 attempts with the cause found before each retry, then is parked with a finding while independent items continue.
- Follow AGENTS.md: no code comments, no CI work, narrow checks, a contract change listed for the owner and its code, tests and docs changed together.

## Decisions

**Owner-decided (2026-10-16).**
- Commits and merge to `main` as in the Charter; no push.
- The `u32` widening of the money fields is approved.
- The executor picks the ladder numbers inside the bounds below and records them in `docs/DECISIONS.md`.
- Icon prompt templates are the last stage; no image work is in the campaign.

**Prescribed.**
- *Ladder bounds* (reason: measured envelope). Creature and boss levels stay at most 105 (`xp_to_next` panics past level 110 at `xp-growth` 1150).
  Level equals the floor number to floor 10, as in the tree (floor 10: levels 10 and 11, boss `raid-min-level` 11), then about 1.2 a floor to floor 75
  (about 88), flattening to about 100 on floor 100. Money growth after floor 10 is between 1.03 and 1.08 a floor, and the kill pay of floor 100 is under 10% of
  the `u32` wallet. Floor 10 anchors it: kill pay 17,315 to 18,265, weapons to 12,370, an inn bed 1,718. The ladder lives in one place read by `frontier_check`, the
  card prompt and the lanes.
- *The scale reference is the tree*, not the old `bounds` table in `crates/cards/src/frontier_check.rs` (floor 2 top level 15) and not the retired scale in
  `docs/content/pack-prompt.template.md`. Both are rewritten from the ladder. Reverse only if FND-1 finds the tree itself inconsistent.
- *Route:* cards (`a2-cards check-cards` and `import-cards`) for bestiary, country and places; hand KDL for the rest. Lanes write the cards; no external service.
- *Floors live in `content/floors/<n>/`*, unlisted in `pack.kdl`. The tree allows this and `import-cards` builds with every floor the tree holds.
- *Volume (ordinary creatures a floor):* 11 to 30: 13; 31 to 50: 12; 51 to 60: 11; 61 to 70: 10; 71 to 80: 8; 81 to 90: 5 and one hamlet; 91 to 99: 6, the finest branch of each
  lineage of the stratum kept; 100: the palace guard and its boss. A field boss and a floor boss on each floor unless CASTLE says otherwise.
- *No battle sweep scenarios.* They cannot build while their floor is unlisted and calibration is deferred; they are written when a floor is listed.
- *Canon:* use CASTLE §11's anchors; marks † are unchecked, so choose plainly and claim no canon (CONTENT §3). Web reads for the real country of a floor are allowed; nothing is downloaded or run.
- *Name uniqueness* is enforced by building with every floor held (duplicate names are compile errors) and by `rg` over the books before naming.
- *The ninth of the First Company and floor 100's boss* are the Crown lane's call inside CASTLE §8: it rewards nothing, starts no quest chain, claims no whole account.

**Delegated** (inside bounds, log each): the exact ladder numbers; creature counts within the volume table; which new lineages a stratum adds (added to CASTLE §5 first); the order of floors inside a stratum after the pilot.

## Baseline

At `2d6b25b2`, macOS, 10 CPUs, 32 GB:

- Known red: `a2-cards check-cards content/cards/pack-01 content/cards/pack-04/corrected content/cards/pack-05/corrected --world content --battle content` reports 36 problems
  (63 superseded, 1 allowed) on the old packs, so it is not an acceptance command. New cards are checked as their own directory.
- Timings: cold `cargo build --profile iteration -p a2-cardinal -p a2-cards` 1 m 44 s, then cached by `kache`; `a2-cardinal build` of a tree 0.25 s; `check-bridge` 0.47 s;
  `codex-gaps` 0.31 s; old-pack `check-cards` 2.5 s; `make check` 13 s. `make quick` is stated by the Makefile as about 2 minutes and was not run.
- Proved: a copy of `content/` without `icons/` builds, bridges and reports `0 unsaid`; an empty listed floor 11 also compiles, so a successful build says nothing about completeness (hence
  `floor-check.sh`); an unlisted floor directory leaves `make check` green.
- Not proved: that `make quick` and the worldlab fixtures (`crates/worldlab/src/test_support.rs` reads every directory under `floors/`) stay green with unlisted floors. FND-3 proves it with a stub floor and each CLOSE-n repeats it.
- Template dry run: `docs/content/icon-prompt.template.md` filled with the 100 rows of atlas board 001 is 29,593 characters, leaves no placeholder and contains no project words. Whether a board drawn from it
  cuts cleanly with `~/d/icons/scripts/decompose.py` is unproven and needs an image.
- Performance gates: the widening changes struct sizes. Measure pack size and binary size before and after (always). Time gates run only when `perf-gate-ready` exits 0; if the host is busy write
  "perf gate deferred: host busy" in the report, which blocks calling FND-1 done.

## Sequence

An item is delivered end to end by one lane: code, tests, docs. Prerequisites across workstreams are written on the item.

### P0 Ground (integrator)
- **G0** Create branch `ascent-content`; commit this doc, the icon template and the `AGENTS.md` and `CONTENT.md` links as `docs(campaign): …`. Build `.work/bin/`.

### P1 Foundation (four disjoint lanes, run together)
- **FND-1** (owns `crates/content`, `crates/cardinal`, `crates/release`, docs `NUMERIC-ENVELOPE`, `RELEASE-FORMAT`, `STRUCTURE`, `DECISIONS`). Settle the ladder and write its single source. Widen monster
  `col_min` and `col_max`, item `buy_price` and `sell_price`, `VendorStockDef.price`, `inn_price` and every other money field the ladder reaches to `u32`, following the format-version checklist in `docs/STRUCTURE.md`.
  Tests: `xp_to_next` fits at the top level; the ladder at floor 100 fits every field; floors 1 to 10 compile to the same values. Merge the ladder function first as the seam for FND-2.
- **FND-2** (owns `crates/cards/src/frontier*.rs`, `import_floors.rs`, `docs/content/pack-prompt.template.md`; needs the FND-1 seam). Replace the hard-coded `bounds` table and the floors-1-to-10 and six-level assumptions
  with the ladder and three labyrinth levels; floors 1 to 10 keep behaving as now; the template's inventory section works for any floor.
- **FND-3** (owns `scripts/floor-check.sh`). `floor-check.sh N`: copy `content/` minus `icons/` to `.work/validate/`, list floors 1 to N in its `pack.kdl`, run build, `check-bridge` and `codex-gaps` (fail unless `0 unsaid` and no gaps), and
  compare floor N's files with the floor lane file set below. Prove it on a stub floor in the real tree (it must fail), then run `make quick` once with the stub present to settle the open baseline question.
- **SPN-1** (owns `docs/floors/SPINE.md`, `CASTLE.md`). Extend the table of `docs/floors/01-10-stratum.md` to floors 11 to 100: water in, what falls over the rim, what the tower shows of the floor above,
  the day of the year, the First Company trace, quiet or feared or rich, the one sound, the edge. Water runs down, so each floor's water comes from the floor above. Lanes read the spine as law.

### P2 Pilot (needs FND-1 to FND-3 and SPN-1)
- **STR-M** Marches sketch (`docs/floors/11-20-stratum.md`) and the shared pieces of the stratum (weapon types, statuses, doctrines, body plans, natural weapons) as cards. Then **FLA-11**: book, `codex.kdl`, bestiary, country and places cards, world,
  boss, field boss, labyrinth, town, dwellings, lodgings, items, workshop, making, shelf, waters. Then **FLB-11**: larder, whimsy larder and codex, moments, library, quests, gardens, game, dungeon. Then **REV-11**: a fresh reviewer with only the book and the gates below.
- The pilot ends with `floor-check.sh 11` green. If the process changed, update the lane brief and CONTENT.md §2 before fan-out.

### P3 Strata (after the pilot; the next stratum's sketch and shared lane may start while this stratum's floor lanes run)
Order: Marches 11 to 20, Lakes and North 21 to 30, Deep Woods 31 to 40, Bloom 41 to 50, Iron and Ice 51 to 60, Old Works 61 to 70, Last Charted 71 to 80, Islands 81 to 90, Crown 91 to 100. For each:
- **STR-n** sketch and shared lane (owns `docs/floors/NN-NN-stratum.md`, `arsenal/`, shared rules, CASTLE §5). Runs before the stratum's floor lanes.
- **FLA-f**, **FLB-f**, **REV-f** for every floor f. A floor's lanes own only `content/floors/f/`, `content/cards/pack-<f>/` and `docs/floors/<f>-*.md`. FLB-f starts the moment FLA-f merges. A lane needing a shared thing the stratum lane lacks reports it and the integrator has STR-n add it.
- **CLOSE-n:** `floor-check.sh` on every floor of the stratum, `make quick`, merge to `main`.
- The Crown is written after every other stratum's books exist: each of 91 to 99 reads its stratum's books and keeps their finest branches; 100 is the palace.

### P4 Hardening (after P3)
- **HRD-1** One lane reads the finished books against CASTLE's laws: the water chain, what falls, what each tower shows, the First Company traces and their counts by floor, names, one quiet, one feared and one rich floor per stratum. Fixes go in books, not the spine.
- **HRD-2** Reconcile docs: CONTENT.md §1 and §4, CASTLE §12, ROADMAP "The full castle", `docs/STRUCTURE.md`, the AGENTS.md topic table.

### P5 Optimization
None. The content is read by nothing yet. The one measured item is the widening's size and speed (Baseline).

### P6 Close
- **ICN-1** (owns `crates/cards`, `docs/content/icon-prompt.template.md`). `a2-cards icon-prompts --world W --stratum S --template T --out DIR`: for a stratum of ten floors, one prompt per board of 100 icons. Rows are the item and creature
  codex entries of the stratum's floors in floor then codex order, `number,name,kind,description` with the kind from the template's closed list. A name whose icon slug already has a file in `content/icons/` is skipped, and two names with one slug are one row.
  The last board may be short and its `{{COUNT}}` is truthful. Reuse `icon_slug` of `crates/cardinal/src/codex.rs`; do not copy it. Tests: a 250-name fixture gives three boards, skips an existing slug, merges a shared slug, leaves no placeholder, and fails on an entry with no description.
- **ICN-2** Run it for floors 11 to 100 into `.work/icons/<stratum>/board-NNN.md` and report the board counts. No images are made.
- **FIN-1** `code-review` at high effort on the Rust changes; fix P1 and P2 findings. Run full `make test` and `make determinism` once (report before running; expensive) and the perf gate per Baseline. Delete dead code. Final report.

## Acceptance

| Deliverable | Proof |
|---|---|
| 1 | `cargo test -p a2-content -p a2-cardinal -p a2-cards -p a2-release`; `a2-cardinal build content` and `check-bridge` pass; the DECISIONS entry exists; pack and binary sizes before and after are in the report |
| 2 | `a2-cards check-cards` on the old packs still gives the 36-problem baseline set, and on a new floor's cards gives none; `scripts/floor-check.sh 11` exits 0, and non-zero when a required file is removed |
| 3 | `rg` finds a row for every floor 11 to 100 with every column filled; `mdtool check --untracked docs/floors/SPINE.md` is clean |
| 4 | For each floor f: `scripts/floor-check.sh f` exits 0; its cards pass `check-cards`; REV-f lists no failed gate (each failure fixed and re-reviewed); `make quick` passes at each CLOSE-n; `git diff main -- content/floors/1 … content/floors/10` shows no value change |
| 5 | The ICN-1 tests pass; `.work/icons/` holds a prompt set per stratum and `rg -l '\{\{' .work/icons` finds none |

Nothing waits on the owner.

## Gates for every floor (REV-f applies these)

- The floor reads as well as the best of floors 5, 8 and 10: the reviewer quotes the weakest three entries and each must stand beside theirs.
- A sentence of the book could not move to another floor and stay true.
- Every creature, plant, dish and material comes from a named animal or place on this floor or below; every `eats` names only what this floor or a lower one names.
- Two creatures do not fight or read alike; entries do not share one sentence shape.
- A scarce floor grows only what its book says; a creature's taste follows its `eats` line.
- One trace of the First Company and one of what falls over the rim appear in a moment, without foretelling, naming a day of the year, or saying what the floor has wrong.
- The book answers CASTLE §3, names the one flower, the edge, the night, the day of the year and the unnamed things, and says where it departs from canon and from its real country.
- `docs/ingredient-judgement.tsv` has a row for each new ingredient and fish.

## Execution boundary

Authorized: local commits and merges to `main` as in the Charter; builds into `.work/`; web reads for facts. Forbidden: pushing; effects outside the repo; changing floors 1 to 10 values; listing floors; dependencies; CI; formatters.
**Contract changes this campaign makes, for the owner at the close:** the `u32` money fields of the content schema and release format; the ladder source and `a2-cards` bounds; new shared arsenal types, statuses and doctrines per stratum; new lineages in CASTLE §5; the `a2-cards icon-prompts` command.

## Non-goals

Drawing icons or cutting boards; listing floors in `pack.kdl`; battle sweeps and world-batch calibration; engine behavior beyond FND-1; changing the content of floors 1 to 10; new gameplay systems for the frontier (ROADMAP); optimization.

## Reference

**What the code says** (verified at `2d6b25b2`):
- Money widths are `u16`: `MonsterDef.col_min` and `col_max`, `ItemKindDef.buy_price` and `sell_price`, `VendorStockDef.price`, `inn_price` (`crates/content/src/definitions.rs`). The XP cost is a `u32` with checked growth in `xp_to_next`.
- Icons are keyed by item and creature name (`icon_slug`, `read_icons` in `crates/cardinal/src/codex.rs`). A picture whose name matches no built thing is refused, so icon files for unlisted floors cannot sit in `content/icons/`.
- `import-cards` builds the tree with every floor it holds (`floors_held`, `crates/cards/src/import.rs`).
- A floor is about 200 KB of KDL in 23 files plus a 220 to 430 line book; floors 1 to 10 are `content/floors/1` to `10`.

**Floor lane file set** (floor 10 is the reference): `world.kdl boss.kdl field-boss.kdl labyrinth.kdl dungeon.kdl codex.kdl whimsy-codex.kdl whimsy-larder.kdl moments.kdl larder.kdl items.kdl
town.kdl dwellings.kdl lodgings.kdl workshop.kdl making.kdl shelf.kdl waters.kdl game.kdl gardens.kdl library.kdl quests.kdl bestiary/<creature>.kdl`.

**Icon pipeline** (outside the repo): `~/d/icons` holds the atlas, `manifest.csv` and `scripts/decompose.py`. The template is built to the layout that cutter expects: a 10 by 10 grid, the label under the icon and clear lanes between cells.

## Decision log

(one line per judgment call: the call and why)

## Campaign log

(one line per phase end)

## For the owner afterwards

- Read each stratum sketch and the spine first, then one floor book per stratum.
- Draw one board from `.work/icons/` and run it through `decompose.py` before trusting the template at scale.
- The contract changes above.
