# Ascent content: floors 11 to 100

Status: **authored and independently validated 2026-10-21**. This campaign authored floors 11 to 100 from [CASTLE.md](CASTLE.md), following [CONTENT.md §2](CONTENT.md#2-how-a-floor-is-made), and made the icon and soundtrack prompts reproducible. The simulation does not read these floors; they remain out of `pack.kdl` (`floors 1 … 10`). Runtime integration and gameplay calibration remain deferred.

## Current integration handoff (2026-10-21)

The campaign branch has been merged into local `main`. No push was made.

- During the final audit, `make check`, `make quick`, `make test` and `make determinism` passed. After the final OST edit, `cargo test --profile iteration-test -p a2-cards` passed 199 tests and the old-pack integration test. Strict OST generation, floor-check fixtures and `scripts/floor-check.sh 100 --all-held` passed on the current sources.
- Individual floor checks passed for 11–92; 93–100 require `--all-held` because Floor 93's tower refers forward to Floor 94's native Seed Ape. The final all-held check validates every frontier floor, then builds and bridges floors 1–100, reports `0 unsaid`, and checks legacy plus frontier cards.
- The 118 icon boards regenerated twice from checked-in sources with identical bytes and no placeholders. Strict OST generation validated all 848 tracks, including 48 global tracks, and produced byte-identical mega-prompts and 11-file splits; the mega-prompt is 654,820 characters.
- The content pack format is 94 and the battle pack format is 18. Older packs must be rebuilt. Gateway dependencies now use published `h12tiny 0.4.0` and `laputa-hyper-futures-lite 1.12.0-beta.0`; local path overrides were removed, and an isolated archive resolves the lockfile without the sibling checkout.
- The final size comparison is recorded below. Source discovery now skips floor directories absent from the pack manifest; measured compiler timings and the residual effect of the added shared source files are also recorded below.
- No owner decisions remain open. Optional reading points and the contract changes are listed below.

Deliverables:

1. **Ladder and widening.** One source for the level, money and growth ladder of floors 11 to 100, and the money fields of the content
   schema widened from `u16` to `u32`.
2. **Tooling.** `a2-cards` checks floors 11 to 100 against that ladder; `scripts/floor-check.sh N` checks a floor's required source files, card parts and compiler invariants. It does not prove full gameplay.
3. **The spine.** `docs/floors/SPINE.md`: the interface table of all 100 floors.
4. **Nine strata of ten floors** (Marches 11 to 20 through the Crown 91 to 100): each a stratum sketch, shared arsenal and rules, and for every
   floor a book, words, cards and 22 common KDL modules in `content/floors/<n>/`, reviewed.
5. **Icon prompts.** The template [content/icon-prompt.template.md](content/icon-prompt.template.md), an `a2-cards` command that fills it
   from the codex of a stratum, and reproducible prompts for floors 11 to 100. Generated boards stay under `.work/`; drawing icons is not part of it.
6. **Soundtrack mega-prompt.** The authored track list of the whole game (floors 1 to 100 and the global set, about 850 tracks), a style bible, and one command that
   assembles them into a single prompt with a prescribed filename for every track. Generated prompts stay under `.work/`; generating audio is not part of it.

## Charter

- **Content standard.** The best of floors 1 to 10 is the floor, not the ceiling: every floor lane reads the books and codex of floors 5, 8 and 10 before writing, and a floor that reads thinner than them is rejected. The fortieth entry is written as well as the fourth.
  No filler, no sentence a neighbour could share, no padding to reach a count (a count below the volume table is better than a weak entry), no invented fact that contradicts the spine or CASTLE. REV-f may send a floor back twice; after the second return the integrator rewrites or reassigns the weak parts rather than lowering the bar.
- Decide, log the call in the decision log, keep going. Run until every deliverable is met or every remaining item is parked.
- Run the campaign in Codex. Use only `gpt-6-luna` with high reasoning for the lead session and every Codex subagent. If that model or effort is unavailable, stop and report the blocker. Do not switch models or providers.
- The lead Codex agent owns integration and verification. Codex subagents use the model and effort above, receive disjoint worktrees, and do not delegate further.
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
- Worktrees at `.work/wt/<lane>`, scratch at `.work/tmp`. Keep campaign files under `.work/`. Follow `orchestrate`'s worktree lifecycle. A lane that stops is replaced in the
  same turn; the next wave starts from the unintegrated branch; integrate in small groups while the next lanes run.
- Every commit is a Conventional Commit scoped to the area (`content`, `cards`, `docs`, `base`), item ID in the body only. Do not add an AI coauthor trailer. Code comments never cite this doc.
- A failing item gets 3 attempts with the cause found before each retry, then is parked with a finding while independent items continue.
- Follow AGENTS.md: no code comments, no CI work, narrow checks, a contract change listed for the owner and its code, tests and docs changed together.

## Decisions

**Owner-decided (2026-10-16).**
- Commits and merge to `main` as in the Charter; no push.
- The `u32` widening of the money fields is approved.
- The executor picks the ladder numbers inside the bounds below and records them in `docs/DECISIONS.md`.
- Icon prompt templates are the last stage; no image work is in the campaign.
- Soundtrack (added 2026-10-16): the music generator is Suno-style text-to-music; the album is fully instrumental (no lyrics, no voice); about 8 tracks a floor plus a global set; everything in one mega-prompt file.

**Prescribed.**
- *Ladder bounds* (reason: measured envelope). Creature and boss levels stay at most 105 (`xp_to_next` panics past level 110 at `xp-growth` 1150).
  Level equals the floor number to floor 10, as in the tree (floor 10: levels 10 and 11, boss `raid-min-level` 11), then about 1.2 a floor to floor 75
  (about 88), flattening to about 100 on floor 100. Money growth after floor 10 is between 1.03 and 1.08 a floor, and the kill pay of floor 100 is under 10% of
  the `u32` wallet. Floor 10 anchors it: kill pay 17,315 to 19,110, weapons to 12,885, an inn bed 1,718. The ladder lives in one place read by `frontier_check`, the
  card prompt and the lanes.
- *The scale reference is the tree*, not the old `bounds` table in `crates/cards/src/frontier_check.rs` (floor 2 top level 15) and not the retired scale in
  `docs/content/pack-prompt.template.md`. Both are rewritten from the ladder. Reverse only if FND-1 finds the tree itself inconsistent.
- *Route:* cards (`a2-cards check-cards` and `import-cards`) for bestiary, country and places; hand KDL for the rest. Lanes write the cards; no external service.
- *Floors live in `content/floors/<n>/`*, unlisted in `pack.kdl`. The tree allows this and `import-cards` builds with every floor the tree holds.
- *Volume (species cards per floor):* 11 to 30: 13; 31 to 50: 12; 51 to 60: 11; 61 to 70: 10; 71 to 80: 8; 81: 5; 82 to 83: 3; 84 to 85: 2; 86 to 87: 3; 88 to 89: 2; 90: 3; 91 to 100: 7, 4, 3, 4, 4, 2, 3, 4, 3 and 3. Floors 91 and 98 count their tower strays; Floor 93's three species are noncombat `game-species` cards.
  Floors 81 to 90 each have one hamlet. Crown floors have three zones. Floor 100 has no field boss. A field boss and a floor boss appear on each other floor unless CASTLE says otherwise.
- *No battle sweep scenarios.* They cannot build while their floor is unlisted and calibration is deferred; they are written when a floor is listed.
- *Canon:* use CASTLE §11's anchors; marks † are unchecked, so choose plainly and claim no canon (CONTENT §3). Web reads for the real country of a floor are allowed; nothing is downloaded or run.
- *Name uniqueness* is enforced by building with every floor held (duplicate names are compile errors) and by `rg` over the books before naming.
- *The ninth of the First Company and floor 100's boss* are the Crown lane's call inside CASTLE §8: it rewards nothing, starts no quest chain, claims no whole account.

- *Soundtrack vibe* (the owner's brief): intimate, lyrical and a little austere, warm in small things, and about time passing. Four registers, named here by their musical traits and never by artist or work in any track prompt:
  (a) quiet chamber orchestra, solo piano, harp, flute, oboe and warm strings, nostalgic and restrained, the music of a long journey remembered; (b) the original castle's register: wordless layered choir, dramatic strings,
  minor-key pathos with a touch of Celtic modal colour, and guitar-and-orchestra drive in battle; (c) pastoral whimsy: pizzicato, accordion, clarinet, bassoon, piano ostinato and small waltzes; (d) tender, sweeping romantic piano and strings, a music box, long melodic lines.
  Composer and work names appear only in the style bible's reference note for the owner, not in any prompt line the generator is fed.
- *Tracks per floor, fixed roles in this order:* `town`, `day`, `night`, `labyrinth`, `field-boss`, `boss-1`, `boss-2`, `quiet`. The roles map to the floor's book: the town; the country by day and its one sound; the night the book names; the tower; the field boss; the floor boss in two phases; and one small moment (the edge, the flower or the day of the year). The quiet floor of a stratum keeps all eight but its `boss-*` tracks are the only ones above a walking tempo; a feared floor leads with its ground or dark before any creature.
- *Global set* (48, spelled out in `docs/content/ost/STYLE.md`): `g-title`, `g-menu`, `g-login`, `g-gate`, `g-inn`, `g-tavern`, `g-raid-gather`, `g-boss-clear`, `g-loss`, `g-nerve`, `g-feast-<day>` (five), `g-season-<name>` (four), `g-rain`, `g-snow`, `g-battle-<kind>` for each kind of encounter the battle pack has (ordinary, elite, ambush, duel, flight, victory), `g-stratum-<n>` an overture for each of the nine strata and the Lowlands, `g-company-<k>` a motif for the First Company in nine variations (one per figure: scoring thins as floors climb, so a listener can count the figures left), `g-finale` and `g-credits`.
- *Motifs.* One theme for the castle, one for the First Company (carried by solo instruments, one fewer voice at each stratum), each stratum's theme named in its sketch. Floor tracks quote them; no track states an outcome.
- *Filenames.* Each track has an `id` (`f<FF>-<role>` with FF the floor number to two digits, or the `g-…` forms above), unique, lowercase, hyphenated. The file is `<NNN>_<id>.mp3`, NNN the track's place in album order, three digits from 001. Album order: the global set by section, then floors 1 to 100 in role order. The generator assigns NNN; nobody types it. Any file maps back by its id alone.
- *Track prompt shape* (Suno-style): a title (at most 6 words, concrete, in the repo's voice), a style prompt of at most 900 characters naming instrumentation, tempo in BPM, key or mode, mood and arc in plain musical words and one image drawn from the floor's book, an `instrumental` marker, a short exclude list (`vocals, lyrics, electronic drums, synth leads`), a length target in minutes and whether it loops. No artist, composer, work or character names in any prompt line.
- *Mega-prompt size.* About 860 rows at about 800 characters is roughly 700 KB. The owner asked for a single file; the generator writes one by default and, with `--split stratum`, writes the identical preamble with one section per stratum as a fallback if the agent's context cannot take the whole.

**Delegated** (inside bounds, log each): the exact ladder numbers; creature counts within the volume table; which new lineages a stratum adds (added to CASTLE §5 first); the order of floors inside a stratum after the pilot.

## Baseline

At `2d6b25b2`, macOS, 10 CPUs, 32 GB:

- At preflight, `a2-cards check-cards content/cards/pack-01 content/cards/pack-04/corrected content/cards/pack-05/corrected --world content --battle content` reported 36 problems on old packs. The compiled-labyrinth location rule fixed the cause; the final command passes with 0 problems (63 superseded, 1 allowed).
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
- **FND-3** (owns `scripts/floor-check.sh`). Require a nonempty floor book, the required KDL modules, nonempty bestiary/country/places card parts and a moment declaration; parse every floor card part and require `shelf.kdl` when remedy or field-tool cards need it. Copy `content/` minus `icons/` to `.work/tmp/`, rewrite only the copy's manifest to list floor N or all floors 1 to 100, then run build, `check-bridge`, `codex-gaps` and `check-cards`; every nonzero exit fails. Keep source validation deterministic and read-only. Exercise missing books, malformed card parts, missing moments and false-success exit codes in temporary fixtures.
- **SPN-1** (owns `docs/floors/SPINE.md`, `CASTLE.md`). Extend the table of `docs/floors/01-10-stratum.md` to floors 11 to 100: water in, what falls over the rim, what the tower shows of the floor above,
  the day of the year, the First Company trace, quiet or feared or rich, the one sound, the edge. Water runs down, so each floor's water comes from the floor above. Lanes read the spine as law.

### P2 Pilot (needs FND-1 to FND-3 and SPN-1)
- **PIPE-1** (added at execution; owns `crates/cards` apart from the prompt commands, `docs/content-cardinal.md`). Make the card pipeline take new floors: derive the closed lists, let shared cards add statuses and body plans, allow a frontier-only floor, prove it on the prompt example, document the workflow. Cards for shared pieces and floors start after it merges.
- **STR-M** Marches sketch (`docs/floors/11-20-stratum.md`) and the shared pieces of the stratum (weapon types, statuses, doctrines, body plans, natural weapons) as cards. Then **FLA-11**: book, `codex.kdl`, bestiary, country and places cards, world,
  boss, field boss, labyrinth, town, dwellings, lodgings, items, workshop, making, shelf, waters. Then **FLB-11**: larder, whimsy larder and codex, moments, library, quests, gardens, game, dungeon. Then **REV-11**: a fresh reviewer with only the book and the gates below.
- The pilot ends with `floor-check.sh 11` green. If the process changed, update the lane brief and CONTENT.md §2 before fan-out.

### P3 Strata (after the pilot; the next stratum's sketch and shared lane may start while this stratum's floor lanes run)
Order: Marches 11 to 20, Lakes and North 21 to 30, Deep Woods 31 to 40, Bloom 41 to 50, Iron and Ice 51 to 60, Old Works 61 to 70, Last Charted 71 to 80, Islands 81 to 90, Crown 91 to 100. For each:
- **STR-n** sketch and shared lane (owns `docs/floors/NN-NN-stratum.md`, `arsenal/`, shared rules, CASTLE §5). Runs before the stratum's floor lanes.
- **FLA-f**, **FLB-f**, **REV-f** for every floor f. A floor's lanes own only that floor's KDL and book, its card pack under `content/cards/pack-<f>/`, and `docs/floors/<f>-*.md`. FLB-f starts the moment FLA-f merges. A lane needing a shared thing the stratum lane lacks reports it and the integrator has STR-n add it.
- **CLOSE-n:** `floor-check.sh` on every floor of the stratum, `make quick`, merge to `main`.
- The Crown is written after every other stratum's books exist: each of 91 to 99 reads its stratum's books and keeps their finest branches; 100 is the palace.

### P4 Hardening (after P3)
- **HRD-1** The final quality and coherence pass over everything the campaign wrote (owner request, 2026-10-16). It runs after P3 and the OST rows exist, as fresh lanes with no memory of writing any of it, in three layers; each reports findings and fixes the ones that are plainly defects, in the files they belong to, never in the spine:
  1. *Per stratum, a quality reader* (nine lanes, one per stratum): read the stratum's sketch, every book, and a sample of the KDL and codex (the first, the fortieth and the last entry of each floor's codex, three moments, the larder and the quests) as a stranger and as a veteran. Hold it to the content standard: reject filler, a shared sentence shape, a generic description, a creature that fights like its neighbour, a book that has grown past reason, a moment that foretells. Fix or send back the weakest three entries of every floor.
  2. *Across the castle, a coherence lane per law* (six laws and the First Company, in parallel): the water chain and what falls over each rim (floor N+1 to N, every floor); what each tower shows of the floor above; lineage continuity (the same creature on neighbouring floors changes in the way CASTLE §5 says, and no creature repeats a role); names unique across floors, strata, items, creatures and places (build with every floor held: duplicates fail); trade directions and stair counts; the First Company's figures and traces by floor against the settled arithmetic; quiet, feared and rich once per stratum; the ladder (levels, money) and the volume table; trade and what each floor must buy (law 5); and the cross-stratum pairs the sketches logged (Plug Lizard, the Clinker Kobold and Coppice Boar strays, kin-column differences, the tower of 50 and 51, the Crown's kept branches against the strata they keep).
  3. *The music and icon rows*: every OST row reads true of its floor and no two tracks could swap prompts; the icon prompts' first sentences each describe a look.
  Finish with `scripts/floor-check.sh` on every floor 11 to 100 and `a2-cardinal build` of a copy that lists floors 1 to 100 (not the real pack), `check-bridge` and `codex-gaps` clean. The pass is done when each layer's findings are fixed or logged with a reason in the decision log and the owner's reading list names what remains.
- **HRD-2** Reconcile docs: CONTENT.md §1 and §4, CASTLE §12, ROADMAP "The full castle", `docs/STRUCTURE.md`, the AGENTS.md topic table.

### P5 Optimization
No engine optimization work was planned. Source discovery skips unlisted floor directories; measured compiler and bridge-check effects are in the closeout log.

### P6 Close
- **ICN-1** (owns `crates/cards`, `docs/content/icon-prompt.template.md`). `a2-cards icon-prompts --world W --stratum S --template T --out DIR`: for a stratum of ten floors, one prompt per board of 100 icons. Rows are the item and creature
  codex entries of the stratum's floors in floor then codex order, `number,name,kind,description` with the kind from the template's closed list. A name whose icon slug already has a file in `content/icons/` is skipped, and two names with one slug are one row.
  The last board may be short and its `{{COUNT}}` is truthful. Reuse `icon_slug` of `crates/cardinal/src/codex.rs`; do not copy it. Tests: a 250-name fixture gives three boards, skips an existing slug, merges a shared slug, leaves no placeholder, and fails on an entry with no description.
- **ICN-2** Run it for floors 11 to 100 into `.work/icons/<stratum>/board-NNN.md` and report the board counts. No images are made.
- **OST-1** (owns `docs/content/ost/STYLE.md`, `docs/content/ost-prompt.template.md`; may start any time after SPN-1, since it needs only CASTLE and the spine). The style bible and the self-contained preamble of the mega-prompt, for an agent that knows nothing of the project:
  what is being made, the four registers above with their instruments and the shared palette per stratum (a stratum's instruments follow its materials and its one sound, as the spine records), the motif system, loop and length rules, the filename rule, the row format, and what not to write. Include a table that gives each stratum's palette and tempo range.
- **OST-2** Track rows, one lane per stratum, after that stratum's books exist (the global set and the Lowlands rows after the strata they overture; the Crown's after all): `docs/content/ost/<stratum>.csv` with columns `id,floor,role,title,minutes,loop,bpm,prompt,exclude`. Every row is written from its floor's book, codex and spine row, so the instruments, the hour and the image are true of that floor and no other. A reviewer lane per file applies the content standard: read the rows as a listener would, reject any pair of tracks that could swap their prompts, and any stock phrase ("epic", "cinematic journey") used in place of an image.
- **OST-3** (owns `crates/cards`). `a2-cards ost-prompt --template T --tracks DIR --out FILE [--split stratum]`: assemble the preamble and all rows, assign NNN, print each row with its filename. It fails loudly on a duplicate id, a prompt over 900 characters, a missing role on any floor, a floor with other than eight tracks, an unfilled placeholder, or any denied name (`rg`-style list in the template's source: the composers, works and characters named in the owner's brief and in CASTLE §10 and §11). Tests on a fixture of two floors and three global rows.
- **OST-4** Run it into `.work/ost/OST-MEGA-PROMPT.md` and report the track count, size in characters and the per-stratum counts.
- **FIN-1** `code-review` at high effort on the Rust changes; fix P1 and P2 findings. Run full `make test` and `make determinism` once (report before running; expensive) and the perf gate per Baseline. Delete dead code. Final report.

## Acceptance

| Deliverable | Proof |
|---|---|
| 1 | `cargo test -p a2-content -p a2-cardinal -p a2-cards -p a2-release`; `a2-cardinal build content` and `check-bridge` pass; the DECISIONS entry exists; pack and binary sizes before and after are in the report |
| 2 | `a2-cards check-cards` reports no problems on the old packs after recognizing compiled labyrinth locations, and on new floor cards; `scripts/ascent/test-floor-check.sh` rejects missing books, malformed parts, missing required KDL modules and declarations, and false-success validation exits |
| 3 | `rg` finds a row for every floor 11 to 100 with every column filled; `mdtool check --untracked docs/floors/SPINE.md` reports 0 errors and 0 warnings, with 3 overlap notes |
| 4 | `scripts/floor-check.sh` passed individually for 11–92 and with `--all-held` for 93–100; the checker requires all 22 common KDL modules, with only book-justified empty modules excepted, and checks every frontier card part. The all-held build checks duplicate names and returns `0 unsaid`. |
| 5 | The icon writer regression tests cover shrinking, zero boards and failure rollback. Two generations of each frontier stratum compare byte-for-byte: 16, 16, 15, 15, 15, 15, 13, 8 and 5 boards; 118 total, no placeholders. |
| 6 | `a2-cards ost-prompt --require-all` validates 848 tracks, 48 global and eight roles on each floor, unique ids, denied names and prompt bounds. Two mega-prompts and all 11 stratum-split outputs compare byte-for-byte; generated files remain under `.work/`. |
| pass | The book-to-KDL audit, soundtrack review and per-floor matrix below record completed repairs and book-justified absence. Floors 1–10 retain their original semantic values; only formatting/comments differ in 18 generated source files. Runtime playability and battle calibration remain deferred. |

No owner decisions remain open. Optional reading points are listed under “For the owner afterwards”; contract decisions are recorded in `docs/DECISIONS.md`.

## Final acceptance

This audit separates authored content, validation and playability. Floors 11–100 are authored and validated below; they remain unlisted in `content/pack.kdl`, so this campaign does not claim that they are playable.

The final checker passed in default mode for floors 11–92 and with `--all-held` for floors 93–100. The latter is required because Floor 93's tower references Floor 94's Seed Ape. Its all-held closure checks all 22 common KDL modules on floors 11–100, validates every card part with the legacy packs, builds and bridges floors 1–100 in a scratch copy, and reports `0 unsaid`. The `--own` filtering path is not part of final acceptance. Negative fixtures cover a missing book, malformed cards, missing moments, empty required modules, nonzero validation exits, refusal of a partial Floor 93 check, and source-tree immutability.

### Per-floor matrix

Each `floor:count` is the number of authored moment declarations in that floor's KDL. Counts show the actual content volume; they are not minimums. “Default” means the floor passed its individual `floor-check.sh N`; “all-held” means checked as part of the required 93–100 closure.

| Stratum | Floors and authored moments | Check |
|---|---|---|
| Marches | 11:24, 12:24, 13:24, 14:24, 15:24, 16:24, 17:24, 18:24, 19:24, 20:24 | default, each |
| Lakes and North | 21:24, 22:24, 23:24, 24:24, 25:24, 26:24, 27:24, 28:24, 29:24, 30:25 | default, each |
| Deep Woods | 31:24, 32:25, 33:24, 34:24, 35:25, 36:25, 37:24, 38:26, 39:25, 40:24 | default, each |
| Bloom | 41:12, 42:16, 43:24, 44:24, 45:24, 46:13, 47:16, 48:25, 49:24, 50:24 | default, each |
| Iron and Ice | 51:22, 52:25, 53:14, 54:12, 55:12, 56:13, 57:18, 58:11, 59:12, 60:12 | default, each |
| Old Works | 61:14, 62:14, 63:24, 64:12, 65:24, 66:24, 67:24, 68:24, 69:24, 70:24 | default, each |
| Last Charted | 71:24, 72:24, 73:18, 74:24, 75:24, 76:24, 77:21, 78:24, 79:17, 80:19 | default, each |
| Islands | 81:24, 82:4, 83:24, 84:24, 85:24, 86:24, 87:4, 88:26, 89:3, 90:5 | default, each |
| Crown | 91:2, 92:4, 93:3, 94:2, 95:2, 96:4, 97:25, 98:6, 99:5, 100:2 | 91–92 default; 93–100 all-held |

`floor-check.sh` treats pack-only files and empty `world` or `battle` wrappers as empty modules. It permits only the book-justified cases below. `dungeon.kdl` holds chest rewards; hidden places and labyrinth grounds belong in country and labyrinth records. `lodgings.kdl` holds separate dwelling offers; an inn is priced on its town or world location. Vendor shelves may be recorded in `stock.kdl`. Every common module exists, and every empty module is listed here.

| Floor | Empty modules | Book-based reason |
|---|---|---|
| 82 | `library`, `quests` | The book offers no findable reading or request. |
| 87 | `library`, `lodgings`, `making`, `quests`, `shelf` | The book gives no separate tenancy, item-making recipe, request, shelf remedies or tools, or readable book. The shared inn uses its location's `inn-price`. |
| 88 | `dungeon`, `dwellings`, `quests` | No chest reward, private home or errand is described. The inn uses its location's `inn-price`. The Wool Camp price book is a library item. |
| 89 | `dungeon`, `quests`, `whimsy-codex` | No chest reward, request or special codex find is described. |
| 90 | `library`, `quests`, `whimsy-codex` | No readable item, request or special codex find is described. |
| 91 | `dungeon`, `dwellings`, `library`, `lodgings`, `making`, `quests`, `shelf` | Root Clamp and Windlass Room are hidden country and labyrinth places, with no chest reward. The household bays have no separate tenure; Cowmen's Loft uses the town location's `inn-price`. The three remedies remain prose; weapon and armor shelves are in `stock.kdl`. |
| 92 | `dungeon`, `dwellings`, `lodgings`, `quests` | Hidden garden rooms are represented in the country and labyrinth; no chest reward is described. The Setting Loft uses its location's `inn-price`; there is no separate home offer or request. |
| 93 | `dungeon`, `dwellings`, `lodgings`, `making`, `quests`, `shelf` | Hart Hollow and Tracker's End are hidden country places, with no chest reward. Residents do not start fights. The Book of Tracks and Ground Book are library entries. The Beaters' Loft uses its location's `inn-price`. The remedies remain prose because no card effect matches them. |
| 94 | `dungeon`, `dwellings`, `lodgings`, `making`, `quests`, `shelf`, `whimsy-codex`, `whimsy-larder` | The Catalogue is a library entry. No chest reward, separate home offer, item-making recipe, request or additional whimsy find is described. The Seed Loft uses its town location's `inn-price`. Vendor gear shelves are in `stock.kdl`. |
| 95 | `dungeon`, `dwellings`, `library`, `lodgings`, `quests`, `whimsy-larder` | The Forcing Dark and Dead Cistern are hidden country places, with no chest reward. No home offer, readable book, request or larder find is described. The Warm Shelf uses its location's `inn-price`. |
| 96 | `dwellings`, `lodgings`, `quests`, `whimsy-larder` | No separate home offer, request or larder find is described. The Rack Book is a library entry. The Shed Loft uses its town location's `inn-price`. |
| 97 | `dwellings`, `library`, `lodgings`, `quests`, `whimsy-codex` | No separate home offer, readable book, request or additional codex find is described. The Moulding Loft uses its town location's `inn-price`. |
| 98 | `dwellings`, `lodgings`, `quests`, `whimsy-codex`, `whimsy-larder` | Key Room ledgers are a counted chest reward and library entry. No separate home offer, request or further whimsy find is described. The Bedding Loft uses its location's `inn-price`. |
| 99 | `dwellings`, `lodgings`, `whimsy-codex` | No separate home offer or special codex find is described. The Mews Loft uses its town location's `inn-price`. |
| 100 | `dungeon`, `dwellings`, `field-boss`, `game`, `gardens`, `larder`, `library`, `lodgings`, `making`, `quests`, `shelf`, `waters`, `whimsy-codex`, `whimsy-larder` | The palace has no field boss, chest reward, homes, inn, shop, ordinary country, food, water activity, game, gardens, requests or extra finds. |

### Fidelity repairs and limits

- Floors 82 and 89 now distinguish forage, game and garden sources according to where each find comes from. Forage finds no longer require a food effect. An unsupported Crowfoot garden source was removed.
- Floor 88's Wool Camp price book, Floor 93's two physical books, Floor 94's Catalogue, Floor 96's Rack Book, and Floor 98's Key Room ledgers are findable through library or chest records. Floor 93's additional moments and whimsy records reflect its book; its three noncombat residents remain game species and contribute zero combat monsters.
- The floor books and KDL were cross-read for creature moves and rewards, ecology, food and material sources, shops and trade direction, water and rim continuity, towers, lineages, named routes and First Company traces.
- Moment days count from the run start, so moments cannot recur on each floor's annual observance. The recurring `feast_days` data drives feast cooking and tavern gatherings, not these floor-specific world changes.
- The books retain annual observances as narrative context: Floor 82's Nest Day, Floor 87's cave rain, Floor 88's salt-lifting, Floor 89's first water, Floor 90's rain, Floor 91's last sheaf, Floor 92's first fruit, Floor 93's thaw, Floor 94's turning, Floor 95's swarm, Floor 96's ice cutting, Floor 97's opening, Floor 98's feeding, Floor 99's moult and Floor 100's red dawn.
- Three moments for Nest Day, Floor 90's rain and Floor 94's turning used all run-day bounds and could appear outside their annual observance. I removed them; the books still describe those events.
- An exact-name audit of every `ingredient` and `fish` declaration on floors 11–100 found 16 missing `docs/ingredient-judgement.tsv` rows. The rows and book tables now cover all 16, including Floor 83's two bait items; the raw Wallow Larva hazard is stated in both the card and codex. Apple Cheese is grouped as fruit, matching its apple-only source. The repeat comparison found no unmatched declarations, and every TSV row has eight columns.
- Floor 89's request now asks for one remedy and no field tools. Its felt bandage maps to the supported bleeding treatment; the salt-water eye wash, seed balm and coney snare remain book practices because the engine has no eye-grit, cracked-skin or hunting-item effect. Stream Mat soup stays a food recipe rather than a battle remedy. Floor 94's bell glasses have no item representation, and its nine Scion Tree limbs do not act as separate combatants. These limits remain authored context, not delivered gameplay.
- Floor 99's swing-cord and cadge-pole are world-only utility tools; the engine has no hunting-tool action, so they no longer apply invented smoke-blind or netted battle effects. The Furniture Room is the recorded seller for its named shop goods, and the three medicines remain craftable without an unmentioned apothecary stock.
- Floors 1–10 were compared with `2d6b25b2`: the 18 changed KDL files differ only by comments or whitespace, and `content/pack.kdl` is unchanged. Floor 10's verified maximum kill pay and weapon price are 19,110 Col and 12,885 Col; the charter's former values were stale.

### Reproducibility and test evidence

Run these commands from the repository root after building `a2-cards` with the `iteration-test` profile. They generate two copies under `.work/tmp` and compare each output tree.

```sh
set -eu
mkdir -p .work/tmp
BIN=target/iteration-test/a2-cards
ICON_TEMPLATE=docs/content/icon-prompt.template.md
OST_TEMPLATE=docs/content/ost-prompt.template.md
TRACKS=docs/content/ost
DENY=docs/content/ost/denied-names.txt
A=$(mktemp -d .work/tmp/ascent-a.XXXXXX)
B=$(mktemp -d .work/tmp/ascent-b.XXXXXX)
for OUT in "$A" "$B"; do
  ICONS="$OUT/icons"
  OST="$OUT/ost"
  mkdir -p "$ICONS" "$OST"
  for STRATUM in 2 3 4 5 6 7 8 9 10; do
    "$BIN" icon-prompts \
      --world content --stratum "$STRATUM" \
      --template "$ICON_TEMPLATE" --out "$ICONS/$STRATUM"
  done
  "$BIN" ost-prompt \
    --template "$OST_TEMPLATE" --tracks "$TRACKS" --deny "$DENY" \
    --out "$OST/OST-MEGA-PROMPT.md" --require-all
  "$BIN" ost-prompt \
    --template "$OST_TEMPLATE" --tracks "$TRACKS" --deny "$DENY" \
    --out "$OST/OST-SPLIT-PROMPT.md" --split stratum --require-all
done
diff -rq "$A/icons" "$B/icons"
diff -rq "$A/ost" "$B/ost"
if rg -n '\{\{[^}]*\}\}' "$A/icons" "$A/ost"; then
  exit 1
fi
```

- Icon prompts were generated twice for strata 2–10 with `a2-cards icon-prompts`; recursive byte comparison passed and found no `{{...}}` placeholders. Board counts are Marches 16, Lakes and North 16, Deep Woods 15, Bloom 15, Iron and Ice 15, Old Works 15, Last Charted 13, Islands 8 and Crown 5: 118 total. The writer removes only stale generated `board-NNN.md` files, preserves unrelated output, and restores the old set after a failed generation; its tests cover 3-to-2, zero-board, render-error and install-error cases.
- OST generation used `a2-cards ost-prompt --require-all` with the checked-in template, all CSVs and denied-name list. It validated 848 rows (48 global and 80 per floor), generated the 654,820-character mega-prompt and 11 stratum-split files twice, and byte comparison passed. Crown's nine day cues now specify floor-specific instrument entrances. A regression test guards the repeated Crown boilerplate without rejecting musical motifs.
- The focused `a2-content`, `a2-cardinal`, `a2-cards` and `a2-release` tests, `make check`, `make quick` and `make determinism` passed during the audit. After Floor 89's correction, `TMPDIR=$PWD/.work/tmp make test` passed with all workspace features; database integration tests remained ignored by their explicit environment guards. The gateway resolves published `h12tiny` 0.4.0 crates, and its check and six unit tests passed. An isolated archive passed offline Cargo metadata resolution without the sibling checkout. Seven release-artifact tests requiring `A2_RELEASE_FIXTURE` were ignored by their harnesses.
- After Floor 89's inventory correction, `cargo test --profile iteration-test -p a2-cards` passed 199 unit tests and the old-pack integration test. The full shared and pack card check covered 270 parts and 7,667 cards with 0 problems; `scripts/floor-check.sh 89` and the default `scripts/floor-check.sh 100 --all-held` both exited 0.
- After Floor 99's tool and shop correction, the full `a2-cards` suite passed 199 tests and `scripts/floor-check.sh 99 --all-held` exited 0, covering the all-held 11–100 closure. An earlier attempt used a stale `target/iteration/a2-cards`; the final check used a rebuild from the current source.
- The final post-Floor-99 run passed `make check`, `make quick`, `make test` with all workspace features, `make determinism`, and `scripts/floor-check.sh 100 --all-held`. Seven release-fixture tests and database integration tests without their required environment remained explicitly ignored. The determinism release link warned about missing cached object members, but the build and seeded replay checks exited 0.
- `tools/protocol-export` now resolves the published `h12tiny` 0.4.0 crates and `laputa-hyper-futures-lite` from crates.io; its separate lockfile records registry checksums instead of a sibling path. With `A2_PROTOCOL_EXPORT_ROOT=$PWD` and `TMPDIR=$PWD/.work/tmp`, its `cargo test` passed 4 tests; the explicit fixture-refresh test remained ignored.
- The floor-check fixture suite passed with negative cases for missing books, invalid cards, absent moments and declarations, pack-only files, empty `world` and `battle` wrappers, nonzero validator exits and partial Floor 93 checks. It also confirms the source tree stays unchanged.
- The final no-override run, `env -u A2_BIN TMPDIR=.work/tmp scripts/floor-check.sh 100 --all-held`, passed. The first run selected a stale `.work/bin` compiler and failed. The checker and fixture runner now prefer `target/iteration` when present, honor `A2_BIN`, and otherwise use `.work/bin`. The fixture runner resolves a relative explicit `A2_BIN` before entering its temporary repository.
- The focused OST regression passed. `mdtool check` reported 0 findings across 9,025 files, and shell syntax plus `git diff --check` passed. PostgreSQL integration tests without a configured database remained ignored.
- Measured iteration binaries are `a2-cards` 8,364,640 bytes and `a2-cardinal` 14,093,248 bytes. The pre-follow-up iteration artifacts were 8,367,856 and 14,026,320 bytes respectively. The icon generator's measured maximum resident size for the 16-board Marches output was 70,156,288 bytes. No new dependency was added; the existing gateway dependency now resolves from crates.io. The authoring-tool sizes are separate from the gateway's release-size gate.

### Scope still deferred

- The real manifest still lists floors 1–10 only. The frontier is authored and structurally validated, not runtime-playable; combat scenario sweeps, progression/economy calibration and full-castle simulation remain outside this campaign.
- The gateway's 30 MiB release-size gate is for Linux x86_64 musl. This macOS host cannot run that artifact gate; the focused iteration-test gateway executable is 7,394,192 bytes, and its check and tests pass.
- Generated icon and OST documents live in ignored `.work/` scratch space and are reproducible from checked-in sources; they are not committed deliverables. Image drawing and audio generation remain outside scope.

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
**Contract changes this campaign makes, for the owner at the close:**

- Content data uses `u32` money fields and one ladder source. `a2-cards` checks those bounds. Content `PACK_FORMAT` is 94 and battle `BATTLE_PACK_FORMAT` is 18; older packs must be rebuilt.
- Food and trade support the `nut` group, `Preparation::CookThrough`, wild finds without a small item effect, poisonous non-edible look-alikes, non-edible fish key catches, counted chest rewards, named material errand needs and material fishing bait.
- Frontier cards support head, torso, outer-torso and shield armor, quiet book-authored zones, boss-gated connections, game species, material sources and world-only utility tools. They also mark interaction-triggered creatures and species-specific boss reinforcements.
- World and battle authoring support `Ground::Broken`, `Ground::Slick`, `dim` phase ground, new body plans and the lineage rules in `CASTLE.md` §5.
- `a2-cards` provides `icon-prompts` and `ost-prompt` commands.

## Non-goals

Drawing icons or cutting boards; generating, mixing or naming audio beyond the filename rule; listing floors in `pack.kdl`; battle sweeps and world-batch calibration; engine behavior beyond FND-1; changing the content of floors 1 to 10; new gameplay systems for the frontier (ROADMAP); optimization.

## Reference

**What the code says** (verified at `2d6b25b2`):
- Money widths are `u16`: `MonsterDef.col_min` and `col_max`, `ItemKindDef.buy_price` and `sell_price`, `VendorStockDef.price`, `inn_price` (`crates/content/src/definitions.rs`). The XP cost is a `u32` with checked growth in `xp_to_next`.
- Icons are keyed by item and creature name (`icon_slug`, `read_icons` in `crates/cardinal/src/codex.rs`). A picture whose name matches no built thing is refused, so icon files for unlisted floors cannot sit in `content/icons/`.
- `import-cards` builds the tree with every floor it holds (`floors_held`, `crates/cards/src/import.rs`).
- A floor is about 200 KB of KDL in 23 files plus a 220 to 430 line book; floors 1 to 10 are `content/floors/1` to `10`.

**Floor lane file set** (floor 10 is the reference): `world.kdl boss.kdl field-boss.kdl labyrinth.kdl dungeon.kdl codex.kdl whimsy-codex.kdl whimsy-larder.kdl moments.kdl larder.kdl items.kdl
town.kdl dwellings.kdl lodgings.kdl workshop.kdl making.kdl shelf.kdl waters.kdl game.kdl gardens.kdl library.kdl quests.kdl bestiary/<creature>.kdl`.

**Icon pipeline** (outside the repo): `~/d/icons` holds the atlas, manifest and board cutter. The template is built to the cutter's layout: a 10 by 10 grid, the label under the icon and clear lanes between cells.

## Decision log

(one line per judgment call: the call and why)

- 2026-10-16: Plug Lizard is a native of floor 69 (Old Works sketch) and of floor 77 (Last Charted sketch) with the same tail-first fight; the Last Charted entry is to be redesigned and renamed in its floor lane or in HRD-1. Done: book 77 replaced it with the Midden Lizard, a shell-cracker that breaks armour, and the 71-80 sketch now says so. Rain Leech on floor 70 is a tower stray of floor 71's native (kept: the tower leaks). Clinker Kobold and Coppice Boar on 50 and 51 are the same stray pair (kept).
- 2026-10-16: sketches asked one piece under two ids (doctrine `lurk` and `lurker`; natural weapon `tongue` and `lash`, where `lash` already exists as a whip; body plan `amphibian` and `frog`). Canonical ids: `lurk`, `tongue`, `amphibian`; the shared-pieces step uses them and the sketches are edited to match when their stratum's shared lane runs.
- 2026-10-16: FND-2 found the card pipeline cannot yet take a new floor (closed lists of weapon types, natural weapons, doctrines and creature kinds; hand-kept statuses and body plans; a floor needs an arsenal `floor` card). Added item PIPE-1 (crates/cards) and held the Marches shared-pieces cards and FLA-11's cards until it merges; BOOK-11 and the sketches are prose and go ahead. Floors 2 to 10 keep six labyrinth levels in the checker (their cards have six); floors 11 to 100 ask for three.
- 2026-10-16: OST-1 followed the spine's company count (voices drop at the eight stopper floors), not 'one fewer per stratum'; kept `g-battle-victory` as a sting although the battle pack has no victory encounter kind; the album is 848 tracks (48 global).
- 2026-10-16: a commit `begin` landed on `ascent-content` before G0 and holds the planning docs; kept, history is not rewritten.
- 2026-10-16: SPN-1 read CASTLE §8's nine stoppers plus the one who went on as one more than nine; it counts one figure left from floor 73 to 86 and "1, as told" above; CASTLE §12 item 4 records it. The Crown lane settles it (Decisions), the spine stands.
- 2026-10-16: floor 88 is "the Salar" in the spine because "Salt" is an item name already.
- 2026-10-17: the Crown lane (book 100) settled the company: nine stoppers and no tenth; "the ninth" of the Decisions is read as the last to stop, the one who went on alone and sat down on 86, since the fountain's ninth is the boatwright of 7. Floor 100 has no household and no teller, so its trace has no telling; floor 100's boss is the Usher, a made keeper that holds no account of anyone, drops only its own iron, and starts or ends no chain. The spine's stale note above 86 was corrected.

## Campaign log

(one line per phase end)

- 2026-10-18: the previous run wound down after its floor 88 worker reported a weekly API limit at 08:47 UTC. Floors 85 and 86 merged; floors 82 and 87 to 89 remain on four parked branches. Integrated checks stop because floor 82 has not imported `The Nests`.
- 2026-10-20: owner approved two Floor 82 card-contract extensions: the Waterhole Monitor's `On the Plain` phase carries soft battle ground, and source kinds distinguish forage fields, game animals and garden crops. The card contract keeps world zone ground separate from battle ground; garden sources name no id because crops define their yield.
- 2026-10-20: owner approved multiple species-specific reinforcements per boss phase for Floor 91. `The Yard` opens with Plough Team, Bell Hounds and Hurdle Kobold, so the first phase's entries join encounter setup; later-phase entries keep their threshold trigger.
- 2026-10-20: Crown country and ground request counts now follow the named non-boss zones; labyrinth levels carry their own ground. Floor 98's Dung Yard is authored from its book. The exact monster request counts the two tower strays, while Floor 93's three quiet animals remain game-species only.
- 2026-10-20: owner approved a poisonous, non-edible look-alike outcome for Floor 87. It has no cooked dish counterpart and cannot be named directly or through a food group in any food or drink recipe.
- 2026-10-20: owner approved world-only utility tools for Floor 88, noncombat game-species cards for Floor 93, and the `scion-tree` body plan for Floor 94. Floors with explicitly quiet labyrinth levels or open country zones accept zero encounters and rates; safe town or village zones may also be empty.
- 2026-10-20: owner approved `dim` battle ground for Floor 97. Floor 87's commons gardens and the corresponding pack-format changes follow the book's location-bound plots.
- 2026-10-20: Floor 88's Wool Camp beds grow Fringe Aconite among Frost Potatoes; the content model links the garden crop to its poisonous stray without making it a forage source or assigning it a small food effect.
- 2026-10-20: owner approved `broken` as a world ground value for the split pavement and undermined flags on Floors 89 and 90. It remains distinct from the battle phase's ground value.
- 2026-10-20: owner approved errands that require named material items without bulk-stock mappings; Floor 89's grit and whetstones use this item path while gathering and bulk trade remain unmapped.
- 2026-10-21: Floor 98 connects the Keeper's Gallery to the Winch Loft through a Tiger-Gated country route. The Gallery Tiger opens the shortcut after defeat; the normal tower path remains the route to the boss room (D184).
- 2026-10-21: the Crown adds four Floor 98 body plans for book-named breakable parts; frontier recipes may use ingredients from lower floors; Floor 98 cards now include the quiet hidden Key Room; and the checker recognizes matching compiled labyrinth locations as legacy level rewrites (D185–D188).
- 2026-10-21: Floor 99's Weathering Ground now spans levels 99–100 to hold the Roof Tortoise the book places there (D189).
- 2026-10-21: battle pack format 18 now records the `BossPhase` reinforcement list and optional ground; format 17 packs must be rebuilt (D190). Opening-phase guards restored from a prior attempt are no longer spawned twice.
- 2026-10-21: poisonous look-alikes have no food group, so they cannot enter recipes through an `AnyOf` group; ordinary ingredients still require one (D191; `PACK_FORMAT` 94).
- 2026-10-21: Floor 89's battle inventory now follows supported behavior: the felt bandage is its only remedy card, while eye wash, seed balm, coney snaring and the soup remain their book or food uses. The fabricated grit pot and quota-driven combat effects were removed; the card request is one remedy and zero field tools.
- 2026-10-21: Floor 99's swing-cord and cadge-pole became world-only utility tools because the simulation has no hunting-tool action. Their battle status effects were removed, shop goods now name the book's Furniture Room, and the medicines are no longer assigned to an unnamed apothecary.
- 2026-10-21: the protocol exporter no longer patches a local `h12tiny` checkout; its lockfile resolves the published 0.4.0 release.
- 2026-10-20: owner approved a fourth Floor 88 shop weapon, the book's Wool-Sling. The country-card target now follows the four shop weapons the book names.
- 2026-10-20: owner approved torso and shield armor cards for Floor 88's felt coat and bone-hoop shield, raising its shop armor count from two to four.
- 2026-10-20: Floor 97's frontier request follows its book: five shop weapons, no trophy gear, and no dwelling offers where the book gives no rent or lease terms (D155).
- 2026-10-20: Floor 97 reuses Floor 58's `Hung Stockfish`; Haulout on 83 does not trade it, and the existing item judgement avoids a duplicate ingredient (D156).
- 2026-10-20: Floor 97's dust veil is named `Cutters' Dust Veil` to distinguish it from Floor 5's item of the same name (D157).
- 2026-10-20: `slick` is a world-ground value for slippery surfaces on Floors 97 and 99, distinct from loose or unstable footing (D158; `PACK_FORMAT` 91).
- 2026-10-20: owner approved `nut` as Floor 98's Walk Walnut food group. It is distinct from fruit and is not a dish savour (D159; `PACK_FORMAT` 92). The first import after this change exposed the missing Dung Yard; that zone is now authored, and the current trial reaches Floor 99's chest item fields without writing files.
- 2026-10-20: restored the reviewed Crown and Islands soundtrack rows; the full album prompt assembles 848 tracks. Icon prompts are generated for floors 11–90 while Crown awaits the Floor 91 import.
- 2026-10-20: the 848-track soundtrack prompt regenerates cleanly. The direct `BossReward` worldlab wording and its focused test pass. The workspace `make test` had not yet been rerun after the Nut change.

- 2026-10-21: the full workspace test, determinism and static checks passed; after the final source-reader change, 279 `a2-cardinal` tests, 192 `a2-cards` tests, `make check`, and the 100-floor all-held check passed. The optimized reader produces a byte-identical pack for the existing manifest. The importer dry run reports 2,062 files to write and 3,079 notes. No dependency was added.
- 2026-10-21: final size comparison against local pre-campaign `main`: pack +1,007 B (+0.20%), `a2-cardinal` +66,928 B (+0.48%), `a2-cards` +1,508,656 B (+22.01%). One `time -l` run measured peak resident memory of 37,699,584 to 38,158,336 bytes for pack build and 40,370,176 to 41,910,272 bytes for bridge check.
- 2026-10-21: with `perf-gate-ready` passing before and after, five interleaved CPU runs measured pack-build medians of 0.1335 s before and 0.1378 s after (ranges 0.1313–0.1349 and 0.1368–0.1396), and bridge-check medians of 0.2446 s before and 0.2757 s after (ranges 0.2443–0.2561 and 0.2735–0.2807). Pruning unlisted floor directories reduced full-tree medians from 0.166 to 0.138 s for build and 0.357 to 0.276 s for bridge check. The remaining increase tracks the added shared KDL source set; these are build-tool timings, not simulation-runtime measurements. The old card-check timing was excluded because the pre-campaign checker returns its known 36 findings. The branch was merged locally to `main`; no push was made.

## For the owner afterwards

No decision or action is required to close the campaign. Optional review:

- Read one stratum sketch and floor book, then the spine, if you want a final continuity pass. Floor 39's Hollin detail and Floor 42's Wedge Eagle line are resolved; the latter describes a past event, not a forecast. The 31–40 wolf and hound classifications and Floor 84's species taxonomy are reconciled.
- Before any external art or audio generation, inspect one board prompt and read a few soundtrack prompts, such as a town, a boss and `g-company-9`. Image and audio generation remain outside this campaign.
- The local remote-tracking reflog does not identify who updated `origin/ascent-content` on October 17. This closeout made no push.
